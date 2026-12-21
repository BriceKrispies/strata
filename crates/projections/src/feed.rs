//! The warehouse feed: one row per committed change of a tenant, written to a sink (D-8711,
//! SCL-037, SCL-038, SCL-039, SCL-052).
//!
//! **Sequence.** A row's sequence is (epoch, revision, index). The epoch rises with every restore
//! the publisher sees (a new generation nonce), so a sequence issued after a restore orders after
//! every sequence issued before it. Within a commit, the tombstone of an erasure comes first
//! (index 0), then the commit's record changes in event order.
//!
//! **Restore.** The publisher keeps the events hash of every revision it published. After a
//! restore it finds the last revision whose hash the store's journal still holds, the restored
//! position, and emits a marker naming it before any row of the new epoch. A consumer removes the
//! rows of earlier epochs above that position. The marker is followed by a snapshot of every
//! record at the store's head, since a tombstone of the abandoned history may have removed rows
//! the restored state holds again; a consumer therefore drops every row of an earlier epoch.
//!
//! **Erasure.** Personal cells are sealed under the subject's key and name the subject only by its
//! blind hash (D-8711, PRV-358), so the erasure that destroys the key leaves nothing of the value
//! readable in the sink, in a consumer, or in a snapshot re-emitted after a restore: a cell whose
//! subject has no live key, or that the store could not open because the key it was sealed under
//! is destroyed, is published empty (SCL-057). The sink is append-only and need not be rewritten.
//! An erasure commit is also a tombstone of its subject: a consumer removes the rows that carry
//! the subject in a cell and whose sequence is below the tombstone's; the erased images of the
//! same commit, and a subject created again later, order after it and survive.
//!
//! **Schema.** Each row is labelled with, and its personal cells decided by, the schema in force
//! at its own commit, as noted in the commit path. A commit the publisher did not see there is
//! not guessed at: the publisher moves to a new epoch and publishes the store at its head.
//!
//! **Delivery.** The publisher writes a batch to the sink before it records its progress, so a
//! crash between the two delivers the batch again. A consumer applies rows in sequence order and
//! ignores a row at or below its cursor, so a redelivered row changes nothing.
//!
//! Cross-tenant reporting does not read this feed: it is one tenant's, written under the tenant's
//! own path, and fleet reports still read only published summaries (D-101).

use crate::typed::{Row, Shape};
use crate::{parse_nonce, projection::ProjectionDb, Error, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use strata_kernel::{
    canon, DataSubject, DeltaOp, DomainEvent, EventBody, FieldId, Intent, ObjectTypeId,
    PrincipalId, Record, RecordId, TenantId, TenantSchema, Timestamp, Value,
};
use strata_storage_api::sealed::{format_token, is_sealed, parse_token, CipherSession};
use strata_storage_api::{Commit, JournalEntry, Receipt, Store};

/// The version of the row format. A consumer decodes a row under the version it carries.
pub const FEED_SCHEMA_VERSION: u32 = 1;

/// The order of the feed: an epoch per restore, then the revision, then the place in the commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FeedSeq {
    pub epoch: u64,
    pub revision: u64,
    pub index: u32,
}

/// One cell of a record row: its value and, for a personal field, the subject whose key seals it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedCell {
    pub value: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FeedBody {
    Upsert {
        object: ObjectTypeId,
        id: u64,
        version: u64,
        created_by: Option<String>,
        created_at: i64,
        updated_at: i64,
        cells: BTreeMap<String, FeedCell>,
    },
    Delete {
        object: ObjectTypeId,
        id: u64,
    },
    Tombstone {
        subject: String,
    },
    /// The store was restored: rows of earlier epochs above `restored` are of an abandoned history.
    Restore {
        restored: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedRow {
    pub schema_version: u32,
    pub tenant: String,
    pub seq: FeedSeq,
    /// The tenant schema version the row was written under.
    pub tenant_schema: u64,
    pub body: FeedBody,
}

impl FeedRow {
    /// The subjects named in the row's personal cells.
    pub fn subjects(&self) -> Vec<&str> {
        match &self.body {
            FeedBody::Upsert { cells, .. } => cells
                .values()
                .filter_map(|c| c.subject.as_deref())
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The record an upsert row carries.
    pub fn record(&self) -> Option<Record> {
        match &self.body {
            FeedBody::Upsert {
                object,
                id,
                version,
                created_by,
                created_at,
                updated_at,
                cells,
            } => Some(Record {
                id: RecordId(*id),
                object: object.clone(),
                version: *version,
                created_by: created_by.as_ref().and_then(|p| PrincipalId::new(p).ok()),
                created_at: Timestamp(*created_at),
                updated_at: Timestamp(*updated_at),
                fields: cells
                    .iter()
                    .filter_map(|(f, c)| Some((FieldId::new(f).ok()?, c.value.clone())))
                    .collect(),
            }),
            _ => None,
        }
    }
}

/// Where the feed's rows go. A local file here; an object store later.
pub trait FeedSink {
    /// Write a batch durably, in order. On error nothing is recorded as published.
    fn write(&mut self, rows: &[FeedRow]) -> Result<()>;
}

/// Rows kept in memory, for tests.
#[derive(Default, Debug)]
pub struct MemorySink {
    pub batches: Vec<Vec<FeedRow>>,
}

impl FeedSink for MemorySink {
    fn write(&mut self, rows: &[FeedRow]) -> Result<()> {
        self.batches.push(rows.to_vec());
        Ok(())
    }
}

/// JSON lines under `<root>/<tenant>/feed.jsonl`, appended and synced per batch. DuckDB reads it
/// with `read_json_auto`.
pub struct FileSink {
    root: PathBuf,
}

impl FileSink {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        FileSink { root: root.into() }
    }

    pub fn path(&self, tenant: &str) -> PathBuf {
        self.root.join(tenant).join("feed.jsonl")
    }
}

impl FeedSink for FileSink {
    fn write(&mut self, rows: &[FeedRow]) -> Result<()> {
        let Some(first) = rows.first() else {
            return Ok(());
        };
        let path = self.path(&first.tenant);
        let io = |e: std::io::Error| Error::Corrupt(format!("{}: {e}", path.display()));
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(io)?;
        }
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(io)?;
        let mut text = String::new();
        for r in rows {
            text.push_str(&serde_json::to_string(r)?);
            text.push('\n');
        }
        f.write_all(text.as_bytes()).map_err(io)?;
        f.sync_all().map_err(io)?;
        Ok(())
    }
}

/// Every row of a JSON lines feed file, in file order.
pub fn read_jsonl(path: &Path) -> Result<Vec<FeedRow>> {
    let f = std::fs::File::open(path)
        .map_err(|e| Error::Corrupt(format!("{}: {e}", path.display())))?;
    let mut out = Vec::new();
    for line in std::io::BufReader::new(f).lines() {
        let line = line.map_err(|e| Error::Corrupt(e.to_string()))?;
        if !line.trim().is_empty() {
            out.push(serde_json::from_str(&line)?);
        }
    }
    Ok(out)
}

pub(crate) fn layout(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS feed_state (
             one INTEGER PRIMARY KEY CHECK (one = 1), epoch INTEGER NOT NULL, nonce TEXT NOT NULL,
             revision INTEGER NOT NULL, seq INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS feed_published (
             revision INTEGER PRIMARY KEY, events_hash TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS feed_schema (
             nonce TEXT NOT NULL, revision INTEGER NOT NULL, schema TEXT NOT NULL,
             PRIMARY KEY (nonce, revision)
         );
         CREATE TABLE IF NOT EXISTS feed_erased (subject TEXT PRIMARY KEY, at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS feed_seen (
             one INTEGER PRIMARY KEY CHECK (one = 1), nonce TEXT NOT NULL, revision INTEGER NOT NULL
         );",
    )?;
    Ok(())
}

/// Where the publisher is: the feed-status contract's answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedStatus {
    pub epoch: u64,
    /// The last revision published.
    pub revision: u64,
    /// The store's revision now.
    pub head: u64,
    /// Commits not yet published.
    pub pending: u64,
}

struct State {
    epoch: u64,
    nonce: u128,
    revision: u64,
    seq: u64,
}

fn read_state(conn: &Connection) -> Result<Option<State>> {
    let s: Option<(i64, String, i64, i64)> = conn
        .query_row(
            "SELECT epoch, nonce, revision, seq FROM feed_state WHERE one = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    s.map(|(epoch, nonce, revision, seq)| {
        Ok(State {
            epoch: epoch as u64,
            nonce: parse_nonce(&nonce)?,
            revision: revision as u64,
            seq: seq as u64,
        })
    })
    .transpose()
}

fn write_state(conn: &Connection, s: &State) -> Result<()> {
    conn.execute(
        "INSERT INTO feed_state(one, epoch, nonce, revision, seq) VALUES (1, ?1, ?2, ?3, ?4)
         ON CONFLICT(one) DO UPDATE SET epoch = ?1, nonce = ?2, revision = ?3, seq = ?4",
        params![
            s.epoch as i64,
            format!("{:032x}", s.nonce),
            s.revision as i64,
            s.seq as i64
        ],
    )?;
    Ok(())
}

/// The last revision of generation `nonce` up to which every commit was seen in the commit path,
/// so the schema of each is known.
fn read_seen(conn: &Connection) -> Result<Option<(u128, u64)>> {
    let s: Option<(String, i64)> = conn
        .query_row(
            "SELECT nonce, revision FROM feed_seen WHERE one = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    s.map(|(n, r)| Ok((parse_nonce(&n)?, r as u64))).transpose()
}

fn write_seen(conn: &Connection, nonce: u128, revision: u64) -> Result<()> {
    conn.execute(
        "INSERT INTO feed_seen(one, nonce, revision) VALUES (1, ?1, ?2)
         ON CONFLICT(one) DO UPDATE SET nonce = ?1, revision = ?2",
        params![format!("{nonce:032x}"), revision as i64],
    )?;
    Ok(())
}

fn put_schema(conn: &Connection, nonce: u128, revision: u64, schema: &TenantSchema) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO feed_schema(nonce, revision, schema) VALUES (?1, ?2, ?3)",
        params![
            format!("{nonce:032x}"),
            revision as i64,
            serde_json::to_string(schema)?
        ],
    )?;
    Ok(())
}

/// The schema in force after commit `revision` of generation `nonce`, when every commit up to it
/// was seen.
fn schema_at(conn: &Connection, nonce: u128, revision: u64) -> Result<Option<TenantSchema>> {
    match read_seen(conn)? {
        Some((n, seen)) if n == nonce && revision <= seen => {}
        _ => return Ok(None),
    }
    let text: Option<String> = conn
        .query_row(
            "SELECT schema FROM feed_schema WHERE nonce = ?1 AND revision <= ?2
             ORDER BY revision DESC LIMIT 1",
            params![format!("{nonce:032x}"), revision as i64],
            |r| r.get(0),
        )
        .optional()?;
    text.map(|t| serde_json::from_str(&t).map_err(Error::from))
        .transpose()
}

/// The scope a feed cell is sealed under: its own, so a feed token never opens as a store one.
fn seal_scope(object: &ObjectTypeId) -> String {
    format!("feed/{}", object.as_str())
}

/// The erasures the publisher has seen: each subject's blind name and the time of its last
/// erasure. Kept across epochs, since a restore can bring back what an erasure removed.
type Erased = BTreeMap<String, i64>;

fn read_erased(conn: &Connection) -> Result<Erased> {
    let mut st = conn.prepare("SELECT subject, at FROM feed_erased")?;
    let rows = st
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<Erased>>()?;
    Ok(rows)
}

/// Add the erasures of `journal` to `erased`.
fn note_erasures(
    erased: &mut Erased,
    journal: &[JournalEntry],
    keys: &mut dyn CipherSession,
) -> Result<()> {
    for j in journal {
        if let Intent::EraseSubject { subject, .. } = &j.intent {
            let at = erased
                .entry(subject_name(keys, subject.as_str())?)
                .or_default();
            *at = (*at).max(j.context.now.0);
        }
    }
    Ok(())
}

/// The cells of a record. A personal value is sealed under its subject's key (D-8711, PRV-358)
/// and the subject is named by its blind hash, never its id: once the key is destroyed nothing
/// of the value is readable in any copy of the feed. A value is published empty when its subject
/// has no live key, when the store could not open it (the key it was sealed under is destroyed,
/// whatever key the subject has now), or when the record was last written no later than the
/// subject's erasure: a late pump of pre-erasure events, or a snapshot after a restore, must not
/// seal an erased value again under a key the subject was given since.
fn cells(
    schema: &TenantSchema,
    r: &Record,
    keys: &mut dyn CipherSession,
    erased: &Erased,
) -> Result<BTreeMap<String, FeedCell>> {
    let def = schema.objects.get(&r.object);
    let mut out = BTreeMap::new();
    for (f, v) in &r.fields {
        let personal = def
            .and_then(|d| d.fields.get(f))
            .and_then(|fd| fd.personal.as_ref());
        let cell = match (personal, v) {
            (None, _) | (_, Value::Null) => FeedCell {
                value: v.clone(),
                subject: None,
            },
            // Still a token: the store could not open it, so a key it was sealed under is gone
            // (a restore brings such values back, D-7727). Published empty like any erased value:
            // the dead token, and the blind hashes it carries, never reach the sink (SCL-057).
            (Some(_), v) if is_sealed(v) => FeedCell {
                value: Value::Null,
                subject: None,
            },
            (Some(p), v) => {
                let subject = match &p.subject {
                    DataSubject::Creator => r.created_by.clone(),
                    DataSubject::Field { field } => match r.fields.get(field) {
                        Some(Value::Str(s)) => PrincipalId::new(s).ok(),
                        _ => None,
                    },
                };
                let mut sealed = None;
                if let Some(s) = &subject {
                    let name = subject_name(keys, s.as_str())?;
                    let gone = erased.get(&name).is_some_and(|at| r.updated_at.0 <= *at);
                    if !gone {
                        let plain = serde_json::to_string(v)?;
                        sealed = keys
                            .seal_one(s, &seal_scope(&r.object), f.as_str(), &plain, "", false)?
                            .map(|(key, payload)| (format_token(&key, "", &payload), name));
                    }
                }
                match sealed {
                    Some((token, name)) => FeedCell {
                        value: Value::Str(token),
                        subject: Some(name),
                    },
                    None => FeedCell {
                        value: Value::Null,
                        subject: None,
                    },
                }
            }
        };
        out.insert(f.as_str().to_string(), cell);
    }
    Ok(out)
}

fn upsert_body(
    schema: &TenantSchema,
    r: &Record,
    keys: &mut dyn CipherSession,
    erased: &Erased,
) -> Result<FeedBody> {
    Ok(FeedBody::Upsert {
        object: r.object.clone(),
        id: r.id.0,
        version: r.version,
        created_by: r.created_by.as_ref().map(|p| p.as_str().to_string()),
        created_at: r.created_at.0,
        updated_at: r.updated_at.0,
        cells: cells(schema, r, keys, erased)?,
    })
}

/// The events of `tenant` after sequence `after`, up to `last`.
fn events_between(
    store: &dyn Store,
    tenant: &TenantId,
    mut after: u64,
    last: u64,
) -> Result<Vec<DomainEvent>> {
    let mut events = Vec::new();
    while after < last {
        let batch = store.events_after(tenant, after, 1000)?;
        let Some(tail) = batch.last() else { break };
        after = tail.seq;
        events.extend(batch.into_iter().filter(|e| e.seq <= last));
    }
    Ok(events)
}

/// The blind name of a subject in the feed.
pub fn subject_name(keys: &mut dyn CipherSession, subject: &str) -> Result<String> {
    keys.blind("feed", "subject", subject, true)?
        .ok_or_else(|| Error::refused("no-tenant-key", "the tenant has no key to blind with"))
}

impl ProjectionDb {
    /// Note an accepted commit for the feed: the schema it leaves, so each published row is
    /// labelled with the schema in force at its own commit. Called with
    /// [`ProjectionDb::apply_commit`]; a commit not seen here (a crash between the store and
    /// this call) makes the next pump publish a snapshot instead of guessing a schema.
    pub(crate) fn note_commit(&self, commit: &Commit, receipt: &Receipt) -> Result<()> {
        let contiguous = match (read_seen(&self.conn)?, commit.delta.base_revision) {
            (None, None) => true,
            (Some((nonce, rev)), Some(base)) => {
                commit.expected_generation.map(|g| g.nonce) == Some(nonce) && rev == base.0
            }
            _ => false,
        };
        if !contiguous {
            return Ok(());
        }
        let nonce = receipt.generation.nonce;
        let schema = commit.delta.ops.iter().rev().find_map(|op| match op {
            DeltaOp::PutSchema(s) => Some(s.clone()),
            _ => None,
        });
        let tx = self.conn.unchecked_transaction()?;
        if let Some(s) = schema {
            put_schema(&tx, nonce, receipt.revision.0, &s)?;
        }
        write_seen(&tx, nonce, receipt.revision.0)?;
        tx.commit()?;
        Ok(())
    }

    /// The feed-status contract: where the publisher is against the store.
    /// Implements: H-059
    pub fn feed_status(&self, store: &dyn Store) -> Result<FeedStatus> {
        let loaded = store.load_at(&self.tenant, &[])?;
        let head = loaded.state.tenant.map(|t| t.revision.0).unwrap_or(0);
        let s = read_state(&self.conn)?;
        let (epoch, revision) = s.map(|s| (s.epoch, s.revision)).unwrap_or((0, 0));
        Ok(FeedStatus {
            epoch,
            revision,
            head,
            pending: head.saturating_sub(revision),
        })
    }

    /// Publish up to `max_commits` commits to `sink`, sealing personal cells with `keys`.
    /// Returns the rows written. Commits landing while it runs are left for the next call.
    pub fn pump_feed(
        &self,
        store: &dyn Store,
        keys: &mut dyn CipherSession,
        sink: &mut dyn FeedSink,
        max_commits: usize,
    ) -> Result<Vec<FeedRow>> {
        self.pump_feed_with(store, store, keys, sink, max_commits)
    }

    /// [`ProjectionDb::pump_feed`] through a store that opens what it stores (the sealed store):
    /// `stored` is the store beneath it, whose events are in the form the journal's events hash
    /// was taken over, so a commit's events are found in their stored form and published opened.
    pub fn pump_feed_with(
        &self,
        store: &dyn Store,
        stored: &dyn Store,
        keys: &mut dyn CipherSession,
        sink: &mut dyn FeedSink,
        max_commits: usize,
    ) -> Result<Vec<FeedRow>> {
        let loaded = store.load_at(&self.tenant, &[])?;
        let (Some(tenant), Some(generation)) = (loaded.state.tenant, loaded.generation) else {
            return Err(Error::refused("unknown-tenant", self.tenant.as_str()));
        };
        let tname = self.tenant.as_str().to_string();
        let row = |seq: FeedSeq, schema: u64, body: FeedBody| FeedRow {
            schema_version: FEED_SCHEMA_VERSION,
            tenant: tname.clone(),
            seq,
            tenant_schema: schema,
            body,
        };
        let mut rows = Vec::new();
        let mut published: Vec<(u64, String)> = Vec::new();
        let mut erased = read_erased(&self.conn)?;
        let prior = read_state(&self.conn)?;
        let mut state = match &prior {
            Some(s) => State {
                epoch: s.epoch,
                nonce: s.nonce,
                revision: s.revision,
                seq: s.seq,
            },
            None => State {
                epoch: 1,
                nonce: generation.nonce,
                revision: 0,
                seq: 0,
            },
        };
        // A restore, or a commit whose schema was not seen in the commit path: publish the store
        // at its head instead of rows whose schema would be guessed.
        let restored = state.nonce != generation.nonce;
        let unseen = state.revision < tenant.revision.0
            && schema_at(&self.conn, generation.nonce, state.revision + 1)?.is_none();
        if restored || unseen {
            let from = if restored {
                // Where the store's history and the published one part.
                self.restored_position(store, state.revision)?
            } else {
                state.revision
            };
            let all = store.load_complete_at(&self.tenant)?;
            let (Some(head), Some(g)) = (all.state.tenant, all.generation) else {
                return Err(Error::refused("unknown-tenant", self.tenant.as_str()));
            };
            if prior.is_some() {
                // The consumer drops every row of an earlier epoch: the snapshot replaces them.
                state.epoch += 1;
                rows.push(row(
                    FeedSeq {
                        epoch: state.epoch,
                        revision: from,
                        index: 0,
                    },
                    head.schema.version.0,
                    FeedBody::Restore { restored: from },
                ));
            }
            let mut after = from;
            while after < head.revision.0 {
                let js = store.journal_after(&self.tenant, after, 1000)?;
                let Some(last) = js.last() else { break };
                after = last.revision.0;
                let js: Vec<JournalEntry> = js
                    .into_iter()
                    .filter(|j| j.revision <= head.revision)
                    .collect();
                note_erasures(&mut erased, &js, keys)?;
                published.extend(js.into_iter().map(|j| (j.revision.0, j.events_hash)));
            }
            for (index, r) in (1..).zip(head.records.values().flat_map(|m| m.values())) {
                rows.push(row(
                    FeedSeq {
                        epoch: state.epoch,
                        revision: head.revision.0,
                        index,
                    },
                    head.schema.version.0,
                    upsert_body(&head.schema, r, keys, &erased)?,
                ));
            }
            state.nonce = g.nonce;
            state.revision = head.revision.0;
            state.seq = head.event_seq;
            // The head's schema is known from here on.
            put_schema(&self.conn, g.nonce, head.revision.0, &head.schema)?;
            match read_seen(&self.conn)? {
                Some((n, r)) if n == g.nonce && r >= head.revision.0 => {}
                _ => write_seen(&self.conn, g.nonce, head.revision.0)?,
            }
        } else {
            // Only commits at or below the head read above: their events are all in the log by
            // then, so a commit landing meanwhile cannot leave one without its events.
            let journal: Vec<JournalEntry> = store
                .journal_after(&self.tenant, state.revision, max_commits)?
                .into_iter()
                .filter(|j| j.revision <= tenant.revision)
                .collect();
            note_erasures(&mut erased, &journal, keys)?;
            let (mut events, mut raw) = (Vec::new(), Vec::new());
            if !journal.is_empty() {
                events = events_between(store, &self.tenant, state.seq, tenant.event_seq)?;
                raw = if std::ptr::addr_eq(store, stored) {
                    events.clone()
                } else {
                    events_between(stored, &self.tenant, state.seq, tenant.event_seq)?
                };
                if raw.iter().map(|e| e.seq).ne(events.iter().map(|e| e.seq)) {
                    return Err(Error::Corrupt(
                        "the stored and the opened event logs differ".into(),
                    ));
                }
            }
            // Runs of consecutive events with one revision, as index ranges. After a restore a
            // revision can have events in each history; the journal's events hash picks the
            // commit's own.
            let mut runs: Vec<(usize, usize)> = Vec::new();
            let mut start = 0;
            for i in 1..=raw.len() {
                if i == raw.len() || raw[i].revision != raw[start].revision {
                    runs.push((start, i));
                    start = i;
                }
            }
            let none = canon::hash_of(&Vec::<DomainEvent>::new());
            for j in &journal {
                let rev = j.revision.0;
                // Stop before a commit whose schema is not known; the next pump snapshots.
                let Some(schema) = schema_at(&self.conn, generation.nonce, rev)? else {
                    break;
                };
                let mut index = 1;
                if let Intent::EraseSubject { subject, .. } = &j.intent {
                    rows.push(row(
                        FeedSeq {
                            epoch: state.epoch,
                            revision: rev,
                            index: 0,
                        },
                        schema.version.0,
                        FeedBody::Tombstone {
                            subject: subject_name(keys, subject.as_str())?,
                        },
                    ));
                }
                // The commit's events end its run: an abandoned history's events of the same
                // revision, if any, come before them.
                let run: &[DomainEvent] = match runs
                    .iter()
                    .rev()
                    .filter(|(s, _)| raw[*s].revision.0 == rev)
                    .find_map(|&(s, e)| {
                        (s..e)
                            .find(|&k| canon::hash_of(&raw[k..e].to_vec()) == j.events_hash)
                            .map(|k| &events[k..e])
                    }) {
                    Some(r) => r,
                    None if j.events_hash == none => &[],
                    None => {
                        return Err(Error::Corrupt(format!(
                            "no events of revision {rev} match its journal entry"
                        )))
                    }
                };
                for e in run {
                    let body = match &e.body {
                        EventBody::RecordCreated { record } => {
                            Some(upsert_body(&schema, record, keys, &erased)?)
                        }
                        EventBody::RecordUpdated { after, .. } => {
                            Some(upsert_body(&schema, after, keys, &erased)?)
                        }
                        EventBody::RecordDeleted { before } => Some(FeedBody::Delete {
                            object: before.object.clone(),
                            id: before.id.0,
                        }),
                        _ => None,
                    };
                    if let Some(body) = body {
                        rows.push(row(
                            FeedSeq {
                                epoch: state.epoch,
                                revision: rev,
                                index,
                            },
                            schema.version.0,
                            body,
                        ));
                        index += 1;
                    }
                    state.seq = state.seq.max(e.seq);
                }
                state.revision = rev;
                published.push((rev, j.events_hash.clone()));
            }
        }
        sink.write(&rows)?;
        let tx = self.conn.unchecked_transaction()?;
        for (rev, hash) in published {
            tx.execute(
                "INSERT OR REPLACE INTO feed_published(revision, events_hash) VALUES (?1, ?2)",
                params![rev as i64, hash],
            )?;
        }
        tx.execute(
            "DELETE FROM feed_published WHERE revision > ?1",
            [state.revision as i64],
        )?;
        for (subject, at) in &erased {
            tx.execute(
                "INSERT OR REPLACE INTO feed_erased(subject, at) VALUES (?1, ?2)",
                params![subject, at],
            )?;
        }
        write_state(&tx, &state)?;
        tx.commit()?;
        Ok(rows)
    }

    /// The last revision at or below `from` whose published events hash the store's journal
    /// still holds: the shared prefix of the two histories.
    fn restored_position(&self, store: &dyn Store, from: u64) -> Result<u64> {
        let mut rev = from;
        while rev > 0 {
            let mine: Option<String> = self
                .conn
                .query_row(
                    "SELECT events_hash FROM feed_published WHERE revision = ?1",
                    [rev as i64],
                    |r| r.get(0),
                )
                .optional()?;
            let theirs = store.journal_after(&self.tenant, rev - 1, 1)?;
            let theirs = theirs
                .first()
                .filter(|j| j.revision.0 == rev)
                .map(|j| j.events_hash.clone());
            if mine.is_some() && mine == theirs {
                return Ok(rev);
            }
            rev -= 1;
        }
        Ok(0)
    }
}

/// A consumer's copy of a tenant's feed: the rows it holds, its cursor and the tombstones seen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Consumer {
    pub cursor: Option<FeedSeq>,
    /// Every surviving row, by sequence.
    pub rows: BTreeMap<FeedSeq, FeedRow>,
    pub tombstones: BTreeMap<String, FeedSeq>,
}

impl Consumer {
    /// Apply one delivered row. A row at or below the cursor was applied already and changes
    /// nothing (SCL-037).
    pub fn apply(&mut self, row: &FeedRow) -> Result<()> {
        if row.schema_version != FEED_SCHEMA_VERSION {
            return Err(Error::refused(
                "feed-version",
                format!(
                    "row version {} is not {FEED_SCHEMA_VERSION}",
                    row.schema_version
                ),
            ));
        }
        if self.cursor.is_some_and(|c| row.seq <= c) {
            return Ok(());
        }
        match &row.body {
            FeedBody::Restore { .. } => {
                // The rows of earlier epochs above the restored position are of an abandoned
                // history, and a snapshot of the whole store follows the marker, so every row of
                // an earlier epoch goes.
                let epoch = row.seq.epoch;
                self.rows.retain(|s, _| s.epoch >= epoch);
            }
            FeedBody::Tombstone { subject } => {
                // SCL-038: only the subject's rows below the tombstone.
                let at = row.seq;
                self.rows
                    .retain(|s, r| !(*s < at && r.subjects().contains(&subject.as_str())));
                self.tombstones.insert(subject.clone(), at);
            }
            FeedBody::Upsert { .. } | FeedBody::Delete { .. } => {
                self.rows.insert(row.seq, row.clone());
            }
        }
        self.cursor = Some(row.seq);
        Ok(())
    }

    /// [`Consumer::current`] with each sealed cell opened by `keys`: a cell whose key was
    /// destroyed reads as null.
    pub fn opened(
        &self,
        keys: &mut dyn CipherSession,
    ) -> Result<BTreeMap<(ObjectTypeId, u64), Record>> {
        let mut out = self.current();
        for ((object, _), r) in out.iter_mut() {
            for (f, v) in r.fields.iter_mut() {
                let Value::Str(text) = &*v else { continue };
                let Some(t) = parse_token(text) else { continue };
                let plain = keys.open_one(
                    &seal_scope(object),
                    f.as_str(),
                    t.key_id,
                    t.blinds,
                    t.payload,
                )?;
                *v = match plain {
                    Some(p) => serde_json::from_str(&p)?,
                    None => Value::Null,
                };
            }
        }
        Ok(out)
    }

    pub fn apply_all<'a>(&mut self, rows: impl IntoIterator<Item = &'a FeedRow>) -> Result<()> {
        for r in rows {
            self.apply(r)?;
        }
        Ok(())
    }

    /// The current records: for each record the last surviving row, when it is not a delete.
    pub fn current(&self) -> BTreeMap<(ObjectTypeId, u64), Record> {
        let mut out: BTreeMap<(ObjectTypeId, u64), Option<Record>> = BTreeMap::new();
        for r in self.rows.values() {
            match &r.body {
                FeedBody::Upsert { object, id, .. } => {
                    out.insert((object.clone(), *id), r.record());
                }
                FeedBody::Delete { object, id } => {
                    out.insert((object.clone(), *id), None);
                }
                _ => {}
            }
        }
        out.into_iter()
            .filter_map(|(k, v)| v.map(|v| (k, v)))
            .collect()
    }

    /// The typed rows of one type rebuilt from the feed: what the projection of the type holds.
    pub fn typed_rows(&self, shape: &Shape) -> Vec<Row> {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nmj_app::nm_export_feed__Consumer__typed_rows(
                crate::nm_bridge::to(self),
                crate::nm_bridge::to(shape),
            )
        }))
    }
}

/// A canonical text of a consumer's current records, for comparisons in tests and the demo.
pub fn digest(records: &BTreeMap<(ObjectTypeId, u64), Record>) -> String {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmj_app::nm_export_feed__digest(crate::nm_bridge::to(records))
    }))
}
