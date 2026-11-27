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
//! **Erasure.** An erasure commit is a tombstone of its subject. A consumer removes the rows that
//! carry the subject in a cell and whose sequence is below the tombstone's; the erased images of
//! the same commit, and a subject created again later, order after it and survive.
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
    canon, DataSubject, DomainEvent, EventBody, FieldId, Intent, ObjectTypeId, PrincipalId, Record,
    RecordId, TenantSchema, Timestamp, Value,
};
use strata_storage_api::Store;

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

/// The cells of a record, each personal one with its subject.
fn cells(schema: &TenantSchema, r: &Record) -> BTreeMap<String, FeedCell> {
    let def = schema.objects.get(&r.object);
    r.fields
        .iter()
        .map(|(f, v)| {
            let subject = def
                .and_then(|d| d.fields.get(f))
                .and_then(|fd| fd.personal.as_ref())
                .and_then(|p| match &p.subject {
                    DataSubject::Creator => r.created_by.as_ref().map(|c| c.as_str().to_string()),
                    DataSubject::Field { field } => match r.fields.get(field) {
                        Some(Value::Str(s)) if !s.is_empty() => Some(s.clone()),
                        _ => None,
                    },
                });
            (
                f.as_str().to_string(),
                FeedCell {
                    value: v.clone(),
                    subject: if matches!(v, Value::Null) {
                        None
                    } else {
                        subject
                    },
                },
            )
        })
        .collect()
}

fn upsert_body(schema: &TenantSchema, r: &Record) -> FeedBody {
    FeedBody::Upsert {
        object: r.object.clone(),
        id: r.id.0,
        version: r.version,
        created_by: r.created_by.as_ref().map(|p| p.as_str().to_string()),
        created_at: r.created_at.0,
        updated_at: r.updated_at.0,
        cells: cells(schema, r),
    }
}

impl ProjectionDb {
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

    /// Publish up to `max_commits` commits to `sink`. Returns the rows written.
    pub fn pump_feed(
        &self,
        store: &dyn Store,
        sink: &mut dyn FeedSink,
        max_commits: usize,
    ) -> Result<Vec<FeedRow>> {
        let loaded = store.load_at(&self.tenant, &[])?;
        let (Some(tenant), Some(generation)) = (loaded.state.tenant, loaded.generation) else {
            return Err(Error::refused("unknown-tenant", self.tenant.as_str()));
        };
        let schema = tenant.schema.clone();
        let tname = self.tenant.as_str().to_string();
        let row = |seq: FeedSeq, body: FeedBody| FeedRow {
            schema_version: FEED_SCHEMA_VERSION,
            tenant: tname.clone(),
            seq,
            tenant_schema: schema.version.0,
            body,
        };
        let mut rows = Vec::new();
        let mut snapshotted: Vec<(u64, String)> = Vec::new();
        let mut state = match read_state(&self.conn)? {
            Some(s) => s,
            None => State {
                epoch: 1,
                nonce: generation.nonce,
                revision: 0,
                seq: 0,
            },
        };
        if state.nonce != generation.nonce {
            // A restore: find where the store's history and the published one part.
            let restored = self.restored_position(store, state.revision)?;
            state.epoch += 1;
            state.nonce = generation.nonce;
            // Event sequences are never reused, so the events of the new history all come after
            // the last one consumed; the abandoned history's are told apart by their hash.
            state.revision = restored;
            rows.push(row(
                FeedSeq {
                    epoch: state.epoch,
                    revision: restored,
                    index: 0,
                },
                FeedBody::Restore { restored },
            ));
            // A snapshot of the store at its head follows the marker: a tombstone of the
            // abandoned history may have removed rows the restored state holds again.
            let all = store.load_complete(&self.tenant)?;
            let Some(head) = all.tenant else {
                return Err(Error::refused("unknown-tenant", self.tenant.as_str()));
            };
            for (index, r) in (1..).zip(head.records.values().flat_map(|m| m.values())) {
                rows.push(row(
                    FeedSeq {
                        epoch: state.epoch,
                        revision: head.revision.0,
                        index,
                    },
                    upsert_body(&schema, r),
                ));
            }
            let mut after = restored;
            while after < head.revision.0 {
                let js = store.journal_after(&self.tenant, after, 1000)?;
                let Some(last) = js.last() else { break };
                after = last.revision.0;
                snapshotted.extend(
                    js.into_iter()
                        .filter(|j| j.revision <= head.revision)
                        .map(|j| (j.revision.0, j.events_hash)),
                );
            }
            state.revision = head.revision.0;
            state.seq = head.event_seq;
        }
        let journal = store.journal_after(&self.tenant, state.revision, max_commits)?;
        let mut events: Vec<DomainEvent> = Vec::new();
        if !journal.is_empty() {
            let mut after = state.seq;
            while after < tenant.event_seq {
                let batch = store.events_after(&self.tenant, after, 1000)?;
                let Some(tail) = batch.last() else { break };
                after = tail.seq;
                events.extend(batch);
            }
        }
        // Runs of consecutive events with one revision. After a restore a revision can have
        // events in each history; the journal's events hash picks the commit's own.
        let mut runs: Vec<&[DomainEvent]> = Vec::new();
        let mut start = 0;
        for i in 1..=events.len() {
            if i == events.len() || events[i].revision != events[start].revision {
                runs.push(&events[start..i]);
                start = i;
            }
        }
        let none = canon::hash_of(&Vec::<DomainEvent>::new());
        let mut published = snapshotted;
        for j in &journal {
            let rev = j.revision.0;
            let mut index = 1;
            if let Intent::EraseSubject { subject, .. } = &j.intent {
                rows.push(row(
                    FeedSeq {
                        epoch: state.epoch,
                        revision: rev,
                        index: 0,
                    },
                    FeedBody::Tombstone {
                        subject: subject.as_str().to_string(),
                    },
                ));
            }
            // The commit's events end its run: an abandoned history's events of the same
            // revision, if any, come before them.
            let run: &[DomainEvent] = match runs
                .iter()
                .rev()
                .filter(|r| r[0].revision.0 == rev)
                .find_map(|r| {
                    (0..r.len())
                        .map(|k| &r[k..])
                        .find(|tail| canon::hash_of(&tail.to_vec()) == j.events_hash)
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
                    EventBody::RecordCreated { record } => Some(upsert_body(&schema, record)),
                    EventBody::RecordUpdated { after, .. } => Some(upsert_body(&schema, after)),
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
                        body,
                    ));
                    index += 1;
                }
                state.seq = state.seq.max(e.seq);
            }
            state.revision = rev;
            published.push((rev, j.events_hash.clone()));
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
        )
        .ok();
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
        self.current()
            .into_iter()
            .filter(|((o, _), _)| *o == shape.object)
            .map(|(_, r)| shape.row(&r))
            .collect()
    }
}

/// A canonical text of a consumer's current records, for comparisons in tests and the demo.
pub fn digest(records: &BTreeMap<(ObjectTypeId, u64), Record>) -> String {
    canon::hash_of(&records.values().collect::<Vec<_>>())
}
