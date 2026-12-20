//! Typed projections (D-8709, D-8701, SCL-031, SCL-032, SCL-033, SCL-046, SCL-053, SCL-054).
//!
//! A projection maps one object type to a typed table ([`crate::typed::Shape`]). Each version of
//! it is a *build*, a table of its own. A build is made beside the one in service: it copies the
//! records page by page, recording its position in the same transaction as each page, then
//! applies the events committed since it started, and only when it has reached the head with no
//! gap does a *ready commit* switch the projection to it and drop the old table.
//!
//! A build is stamped with the generation nonce and the revision it reflects, and advances only
//! by a commit whose base is its stamp, or by events applied in sequence with no gap:
//!
//! - **in-commit** ([`Mode::InCommit`]): [`ProjectionDb::apply_commit`] applies each commit's
//!   delta right after the store accepts it. A read is answered only at the store's current
//!   stamp: if a crash left the build behind, the read applies the missing events first, so an
//!   answer is always exact.
//! - **fed** ([`Mode::Fed`]): [`ProjectionDb::feed_step`] applies events from the log. A read is
//!   answered only while the build caught up with the head within its lag bound, and the answer
//!   carries the stamp it reflects.
//!
//! A restore (a new nonce) makes every build of the tenant stale, and a schema change that
//! changes the type's shape abandons an unfinished build and makes a ready one stale: a stale
//! projection refuses reads until a new build is ready. A cursor names its build, and a cursor of
//! a build that is no longer in service is refused, always.

use crate::access::Access;
use crate::typed::{Cell, Row, Shape, FIXED};
use crate::{parse_nonce, Error, Result, Stamp};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::path::Path;
use strata_kernel::{
    DeltaOp, DomainEvent, EventBody, ObjectTypeId, Principal, Record, StateNeed, StateRevision,
    TenantId,
};
use strata_storage_api::{Commit, Receipt, Store};

/// Records per page of a build, the store's page bound.
pub const BUILD_PAGE: u32 = 200;

/// Events applied per catch-up round.
pub const CATCH_UP_BATCH: usize = 1000;

/// How a projection is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// Applied in the commit's own path; answers are exact.
    InCommit,
    /// Applied from the event log; answers are at most `lag_ms` behind the head.
    Fed { lag_ms: i64 },
}

/// An index of a projection: an equality field and an optional order field, the pair index of
/// KRN-2920. More fields are refused here; the n-field composite (D-8706) plugs in at
/// [`ProjectionDb::index_sql`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexSpec {
    pub fields: Vec<String>,
}

/// The most fields an index of a projection has until composite indexes land.
pub const MAX_INDEX_FIELDS: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectionDef {
    pub name: String,
    pub object: ObjectTypeId,
    pub mode: Mode,
    pub indexes: Vec<IndexSpec>,
}

/// Where a build is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildStatus {
    Building,
    Ready,
    /// Was ready; a restore or a schema change left it behind. Refuses reads.
    Stale,
    Retired,
    Abandoned,
}

impl BuildStatus {
    pub fn as_str(self) -> &'static str {
        let r = crate::nm_bridge::call(|| {
            nmj_app::nm_export_projection__BuildStatus__as_str(crate::nm_bridge::to(&self))
        });
        let mut places = crate::nm_bridge::Places::new(vec![], true);
        places.add("abandoned");
        places.add("building");
        places.add("ready");
        places.add("retired");
        places.add("stale");
        crate::nm_bridge::resolve::<String, _, _>(&mut places, &r)
    }
    fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "building" => BuildStatus::Building,
            "ready" => BuildStatus::Ready,
            "stale" => BuildStatus::Stale,
            "retired" => BuildStatus::Retired,
            "abandoned" => BuildStatus::Abandoned,
            other => return Err(Error::Corrupt(format!("build status {other}"))),
        })
    }
}

/// One build of a projection, as recorded.
#[derive(Clone, Debug)]
pub struct Build {
    pub id: i64,
    pub name: String,
    pub shape: Shape,
    pub shape_hash: String,
    pub status: BuildStatus,
    pub reason: Option<String>,
    pub base_nonce: u128,
    /// The last record id copied, `None` before the first page.
    pub position: Option<u64>,
    pub copied_all: bool,
    pub stamp: Stamp,
    /// The last event sequence applied.
    pub stamp_seq: u64,
    /// Whether the table holds exactly the stamp's revision. False while a commit larger than a
    /// catch-up round is part applied: the table is then ahead of the stamp and answers nothing.
    pub whole: bool,
    /// When the build was last seen at the head of the log.
    pub caught_up_at: Option<i64>,
    pub started_at: i64,
    pub ready_at: Option<i64>,
    pub pages: u64,
}

impl Build {
    pub fn table(&self) -> String {
        format!("pt_{}", self.id)
    }
}

/// What a call to [`ProjectionDb::build_step`] did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildProgress {
    /// Copied pages; more remain.
    Copying { position: Option<u64>, pages: u64 },
    /// Copy done; events still to apply.
    CatchingUp { stamp_seq: u64, head_seq: u64 },
    /// The ready commit switched the projection to this build.
    Ready { build: i64, stamp: Stamp },
    /// The build was abandoned, for the reason given.
    Abandoned { reason: String },
}

/// A read of a projection: an optional equality, an optional order, a cursor and a limit.
#[derive(Clone, Debug, Default)]
pub struct ProjectionQuery {
    pub eq: Option<(String, Cell)>,
    /// A column of integers or times, and whether descending. `None`: by id.
    pub order: Option<(String, bool)>,
    pub after: Option<Cursor>,
    pub limit: u32,
}

/// A position in one build. A cursor of a build no longer in service is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor {
    pub build: i64,
    pub key: i64,
    pub id: i64,
}

/// A stamped answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub stamp: Stamp,
    pub build: i64,
    pub rows: Vec<Row>,
    pub next: Option<Cursor>,
}

/// The state of the store a build is compared with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Head {
    pub stamp: Stamp,
    pub seq: u64,
}

/// The projections of one tenant, in a SQLite database of their own beside the tenant store.
pub struct ProjectionDb {
    pub(crate) conn: Connection,
    pub(crate) tenant: TenantId,
}

const LAYOUT: &str = "
CREATE TABLE IF NOT EXISTS proj_def (
    name TEXT PRIMARY KEY, object TEXT NOT NULL, mode TEXT NOT NULL, indexes TEXT NOT NULL,
    active INTEGER
);
CREATE TABLE IF NOT EXISTS proj_build (
    id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, shape TEXT NOT NULL,
    shape_hash TEXT NOT NULL, status TEXT NOT NULL, reason TEXT, base_nonce TEXT NOT NULL,
    position INTEGER, copied_all INTEGER NOT NULL DEFAULT 0, stamp_nonce TEXT NOT NULL,
    stamp_revision INTEGER NOT NULL, stamp_seq INTEGER NOT NULL, caught_up_at INTEGER,
    started_at INTEGER NOT NULL, ready_at INTEGER, pages INTEGER NOT NULL DEFAULT 0,
    whole INTEGER NOT NULL DEFAULT 1
);
";

/// The key an order column sorts by: `null` first, as the pair index orders it.
const NULL_KEY: i64 = i64::MIN;

impl ProjectionDb {
    /// Open (or create) the projection database of `tenant` at `path`.
    pub fn open(path: &Path, tenant: TenantId) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "FULL")?;
        Self::with(conn, tenant)
    }

    pub fn in_memory(tenant: TenantId) -> Result<Self> {
        Self::with(Connection::open_in_memory()?, tenant)
    }

    fn with(conn: Connection, tenant: TenantId) -> Result<Self> {
        conn.execute_batch(LAYOUT)?;
        crate::report::layout(&conn)?;
        crate::feed::layout(&conn)?;
        Ok(ProjectionDb { conn, tenant })
    }

    pub fn tenant(&self) -> &TenantId {
        &self.tenant
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Declare a projection. Its first build starts with [`ProjectionDb::begin_build`].
    pub fn define(&self, def: &ProjectionDef) -> Result<()> {
        for ix in &def.indexes {
            if ix.fields.is_empty() || ix.fields.len() > MAX_INDEX_FIELDS {
                return Err(Error::refused(
                    "index-too-wide",
                    format!(
                        "an index of a projection has 1 to {MAX_INDEX_FIELDS} fields, not {}",
                        ix.fields.len()
                    ),
                ));
            }
        }
        let (mode, lag) = match def.mode {
            Mode::InCommit => ("in-commit".to_string(), None),
            Mode::Fed { lag_ms } => ("fed".to_string(), Some(lag_ms)),
        };
        let mode = match lag {
            Some(l) => format!("{mode}:{l}"),
            None => mode,
        };
        self.conn.execute(
            "INSERT INTO proj_def(name, object, mode, indexes) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(name) DO UPDATE SET object = ?2, mode = ?3, indexes = ?4",
            params![
                def.name,
                def.object.as_str(),
                mode,
                serde_json::to_string(&def.indexes)?
            ],
        )?;
        Ok(())
    }

    pub fn def(&self, name: &str) -> Result<ProjectionDef> {
        let row: Option<(String, String, String)> = self
            .conn
            .query_row(
                "SELECT object, mode, indexes FROM proj_def WHERE name = ?1",
                [name],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((object, mode, indexes)) = row else {
            return Err(Error::refused(
                "unknown-projection",
                format!("no projection {name}"),
            ));
        };
        let mode = match mode.split_once(':') {
            Some(("fed", lag)) => Mode::Fed {
                lag_ms: lag.parse().map_err(|_| Error::Corrupt(mode.clone()))?,
            },
            _ if mode == "in-commit" => Mode::InCommit,
            _ => return Err(Error::Corrupt(format!("mode {mode}"))),
        };
        Ok(ProjectionDef {
            name: name.to_string(),
            object: ObjectTypeId::new(&object).map_err(|e| Error::Corrupt(format!("{e:?}")))?,
            mode,
            indexes: serde_json::from_str(&indexes)?,
        })
    }

    pub fn names(&self) -> Result<Vec<String>> {
        let mut st = self
            .conn
            .prepare("SELECT name FROM proj_def ORDER BY name")?;
        let names = st
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(names)
    }

    /// The build in service, if any.
    pub fn active(&self, name: &str) -> Result<Option<Build>> {
        let id: Option<Option<i64>> = self
            .conn
            .query_row("SELECT active FROM proj_def WHERE name = ?1", [name], |r| {
                r.get(0)
            })
            .optional()?;
        match id.flatten() {
            Some(id) => self.build(id).map(Some),
            None => Ok(None),
        }
    }

    /// The unfinished build of a projection, if any.
    pub fn building(&self, name: &str) -> Result<Option<Build>> {
        let id: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM proj_build WHERE name = ?1 AND status = 'building'",
                [name],
                |r| r.get(0),
            )
            .optional()?;
        match id {
            Some(id) => self.build(id).map(Some),
            None => Ok(None),
        }
    }

    pub fn build(&self, id: i64) -> Result<Build> {
        read_build(&self.conn, id)
    }

    /// Every build of a projection, oldest first.
    pub fn builds(&self, name: &str) -> Result<Vec<Build>> {
        let mut st = self
            .conn
            .prepare("SELECT id FROM proj_build WHERE name = ?1 ORDER BY id")?;
        let ids = st
            .query_map([name], |r| r.get(0))?
            .collect::<rusqlite::Result<Vec<i64>>>()?;
        ids.into_iter().map(|id| self.build(id)).collect()
    }

    /// The shape the store's schema gives a projection's type now, or `None` when the type is gone.
    pub(crate) fn current_shape(
        &self,
        store: &dyn Store,
        object: &ObjectTypeId,
    ) -> Result<(Head, Option<Shape>)> {
        let loaded = store.load_at(&self.tenant, &[])?;
        let (Some(tenant), Some(generation)) = (loaded.state.tenant, loaded.generation) else {
            return Err(Error::refused(
                "unknown-tenant",
                format!("tenant {} does not exist", self.tenant.as_str()),
            ));
        };
        let head = Head {
            stamp: Stamp {
                nonce: generation.nonce,
                revision: tenant.revision,
            },
            seq: tenant.event_seq,
        };
        Ok((head, tenant.schema.objects.get(object).map(Shape::of)))
    }

    /// Start a new build of `name` beside the one in service. An unfinished build is abandoned.
    pub fn begin_build(&self, store: &dyn Store, name: &str, now: i64) -> Result<i64> {
        let def = self.def(name)?;
        let (head, shape) = self.current_shape(store, &def.object)?;
        let Some(shape) = shape else {
            return Err(Error::refused(
                "unknown-object",
                format!("the schema has no type {}", def.object.as_str()),
            ));
        };
        for ix in &def.indexes {
            for f in &ix.fields {
                if shape.position(f).is_none() {
                    return Err(Error::refused(
                        "unknown-field",
                        format!("{} has no field {f}", def.object.as_str()),
                    ));
                }
            }
        }
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE proj_build SET status = 'abandoned', reason = 'superseded'
             WHERE name = ?1 AND status = 'building'",
            [name],
        )?;
        drop_abandoned(&tx, name)?;
        tx.execute(
            "INSERT INTO proj_build(name, shape, shape_hash, status, base_nonce, stamp_nonce,
                 stamp_revision, stamp_seq, started_at)
             VALUES (?1, ?2, ?3, 'building', ?4, ?4, ?5, ?6, ?7)",
            params![
                name,
                serde_json::to_string(&shape)?,
                shape.hash(),
                head.stamp.nonce_text(),
                head.stamp.revision.0 as i64,
                head.seq as i64,
                now
            ],
        )?;
        let id = tx.last_insert_rowid();
        let build = read_build(&tx, id)?;
        create_table(&tx, &build, &def)?;
        tx.commit()?;
        Ok(id)
    }

    /// One step of the unfinished build of `name`: up to `max_pages` pages of records, or once
    /// they are copied one round of events, and the ready commit when the build reaches the head.
    /// A build whose store was restored, or whose type changed shape, is abandoned (SCL-053,
    /// SCL-054). Every page is committed with the position it reached, so a build interrupted at
    /// any point resumes from its recorded position.
    pub fn build_step(
        &self,
        store: &dyn Store,
        name: &str,
        max_pages: u32,
        now: i64,
    ) -> Result<BuildProgress> {
        let Some(build) = self.building(name)? else {
            return Err(Error::refused(
                "no-build",
                format!("{name} has no unfinished build"),
            ));
        };
        let def = self.def(name)?;
        let (head, shape) = self.current_shape(store, &def.object)?;
        if let Some(reason) = self.invalid(&build, &head, shape.as_ref()) {
            self.abandon(&build, &reason)?;
            return Ok(BuildProgress::Abandoned { reason });
        }
        if !build.copied_all {
            let mut position = build.position;
            let mut pages = build.pages;
            for _ in 0..max_pages.max(1) {
                let loaded = store.load_at(
                    &self.tenant,
                    &[StateNeed::PageOf {
                        object: def.object.clone(),
                        after: position.map(strata_kernel::RecordId),
                        limit: BUILD_PAGE,
                    }],
                )?;
                if loaded.generation.map(|g| g.nonce) != Some(build.base_nonce) {
                    let reason = "restored".to_string();
                    self.abandon(&build, &reason)?;
                    return Ok(BuildProgress::Abandoned { reason });
                }
                let records: Vec<std::sync::Arc<Record>> = loaded
                    .state
                    .tenant
                    .as_ref()
                    .and_then(|t| t.records.get(&def.object))
                    .map(|m| {
                        m.range(
                            position
                                .map(|p| strata_kernel::RecordId(p + 1))
                                .unwrap_or(strata_kernel::RecordId(0))..,
                        )
                        .take(BUILD_PAGE as usize)
                        .map(|(_, r)| r.clone())
                        .collect()
                    })
                    .unwrap_or_default();
                let last = records.last().map(|r| r.id.0);
                let done = records.len() < BUILD_PAGE as usize;
                let tx = self.conn.unchecked_transaction()?;
                for r in &records {
                    upsert(&tx, &build, &build.shape.row(r), true)?;
                }
                position = last.or(position);
                pages += 1;
                tx.execute(
                    "UPDATE proj_build SET position = ?2, copied_all = ?3, pages = ?4 WHERE id = ?1",
                    params![build.id, position.map(|p| p as i64), done as i64, pages as i64],
                )?;
                tx.commit()?;
                if done {
                    return Ok(BuildProgress::CatchingUp {
                        stamp_seq: build.stamp_seq,
                        head_seq: head.seq,
                    });
                }
            }
            return Ok(BuildProgress::Copying { position, pages });
        }
        let build = catch_up(&self.conn, store, &self.tenant, &build, &head, now)?;
        if build.whole && build.stamp_seq == head.seq && build.stamp == head.stamp {
            self.ready_commit(&build, now)?;
            return Ok(BuildProgress::Ready {
                build: build.id,
                stamp: build.stamp,
            });
        }
        Ok(BuildProgress::CatchingUp {
            stamp_seq: build.stamp_seq,
            head_seq: head.seq,
        })
    }

    /// Run the unfinished build to its ready commit or abandonment, `max_rounds` steps at most.
    pub fn build_to_ready(
        &self,
        store: &dyn Store,
        name: &str,
        now: i64,
        max_rounds: u32,
    ) -> Result<BuildProgress> {
        let mut last = None;
        for _ in 0..max_rounds {
            let p = self.build_step(store, name, 16, now)?;
            if matches!(
                p,
                BuildProgress::Ready { .. } | BuildProgress::Abandoned { .. }
            ) {
                return Ok(p);
            }
            last = Some(p);
        }
        last.ok_or_else(|| Error::refused("no-build", "no step taken"))
    }

    fn invalid(&self, build: &Build, head: &Head, shape: Option<&Shape>) -> Option<String> {
        if head.stamp.nonce != build.base_nonce || head.stamp.nonce != build.stamp.nonce {
            return Some("restored".into());
        }
        match shape {
            None => Some("type-removed".into()),
            Some(s) if s.hash() != build.shape_hash => Some("schema-changed".into()),
            _ => None,
        }
    }

    fn abandon(&self, build: &Build, reason: &str) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE proj_build SET status = 'abandoned', reason = ?2 WHERE id = ?1",
            params![build.id, reason],
        )?;
        drop_abandoned(&tx, &build.name)?;
        tx.commit()?;
        Ok(())
    }

    /// The ready commit: in one transaction the build becomes the one in service and the one it
    /// replaces is retired and dropped.
    fn ready_commit(&self, build: &Build, now: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        let old: Option<Option<i64>> = tx
            .query_row(
                "SELECT active FROM proj_def WHERE name = ?1",
                [&build.name],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(old) = old.flatten() {
            tx.execute(
                "UPDATE proj_build SET status = 'retired' WHERE id = ?1",
                [old],
            )?;
            tx.execute_batch(&format!("DROP TABLE IF EXISTS pt_{old}"))?;
        }
        tx.execute(
            "UPDATE proj_build SET status = 'ready', ready_at = ?2 WHERE id = ?1",
            params![build.id, now],
        )?;
        tx.execute(
            "UPDATE proj_def SET active = ?2 WHERE name = ?1",
            params![build.name, build.id],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Withdraw the ready commit of a projection (D-8712: the first batch of a bulk job): reads
    /// refuse until a new build is ready.
    pub fn withdraw(&self, name: &str, reason: &str) -> Result<()> {
        if let Some(b) = self.active(name)? {
            self.conn.execute(
                "UPDATE proj_build SET status = 'stale', reason = ?2 WHERE id = ?1",
                params![b.id, reason],
            )?;
        }
        Ok(())
    }

    /// Apply an accepted commit to every in-commit projection of the tenant whose stamp is the
    /// commit's base (SCL-031). A projection at another stamp is left where it is and catches up
    /// from the log before its next answer.
    pub fn apply_commit(&self, commit: &Commit, receipt: &Receipt) -> Result<()> {
        if commit.delta.tenant != self.tenant {
            return Ok(());
        }
        self.note_commit(commit, receipt)?;
        let (Some(base), Some(expected)) = (commit.delta.base_revision, commit.expected_generation)
        else {
            return Ok(());
        };
        let base = Stamp {
            nonce: expected.nonce,
            revision: base,
        };
        let after = Stamp {
            nonce: receipt.generation.nonce,
            revision: receipt.revision,
        };
        for name in self.names()? {
            let def = self.def(&name)?;
            if def.mode != Mode::InCommit {
                continue;
            }
            let Some(build) = self.active(&name)? else {
                continue;
            };
            if build.status != BuildStatus::Ready || !build.whole || build.stamp != base {
                continue;
            }
            let tx = self.conn.unchecked_transaction()?;
            let mut stale = false;
            for op in &commit.delta.ops {
                match op {
                    DeltaOp::PutRecord(r) if r.object == def.object => {
                        upsert(&tx, &build, &build.shape.row(r), false)?;
                    }
                    DeltaOp::DeleteRecord { object, id } if *object == def.object => {
                        tx.execute(
                            &format!("DELETE FROM {} WHERE id = ?1", build.table()),
                            [id.0 as i64],
                        )?;
                    }
                    DeltaOp::PutSchema(schema) => {
                        let now = schema.objects.get(&def.object).map(Shape::of);
                        if now.map(|s| s.hash()) != Some(build.shape_hash.clone()) {
                            stale = true;
                        }
                    }
                    _ => {}
                }
            }
            if stale {
                tx.execute(
                    "UPDATE proj_build SET status = 'stale', reason = 'schema-changed' WHERE id = ?1",
                    [build.id],
                )?;
            } else {
                set_stamp(&tx, build.id, &after, commit.delta.event_seq, None, true)?;
            }
            tx.commit()?;
        }
        Ok(())
    }

    /// One round of the fed projection `name`: apply the events committed since its stamp.
    pub fn feed_step(&self, store: &dyn Store, name: &str, now: i64) -> Result<Stamp> {
        let def = self.def(name)?;
        let Some(build) = self.active(name)? else {
            return Err(not_ready(name));
        };
        let (head, shape) = self.current_shape(store, &def.object)?;
        if build.status != BuildStatus::Ready {
            return Err(stale(&build));
        }
        if let Some(reason) = self.invalid(&build, &head, shape.as_ref()) {
            self.mark_stale(&build, &reason)?;
            return Err(Error::refused("projection-stale", reason));
        }
        let build = catch_up(&self.conn, store, &self.tenant, &build, &head, now)?;
        Ok(build.stamp)
    }

    /// One bounded round of catch-up for the build in service of `name`: at most
    /// [`CATCH_UP_BATCH`] events, in one transaction. For a worker that spreads catch-up over
    /// calls; a read catches up in full.
    pub fn catch_up_round(&self, store: &dyn Store, name: &str, now: i64) -> Result<Build> {
        let def = self.def(name)?;
        let Some(build) = self.active(name)? else {
            return Err(not_ready(name));
        };
        if build.status != BuildStatus::Ready {
            return Err(stale(&build));
        }
        let (head, shape) = self.current_shape(store, &def.object)?;
        if let Some(reason) = self.invalid(&build, &head, shape.as_ref()) {
            self.mark_stale(&build, &reason)?;
            return Err(Error::refused("projection-stale", reason));
        }
        round(&self.conn, store, &self.tenant, &build, &head, now)?;
        read_build(&self.conn, build.id)
    }

    fn mark_stale(&self, build: &Build, reason: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE proj_build SET status = 'stale', reason = ?2 WHERE id = ?1",
            params![build.id, reason],
        )?;
        Ok(())
    }

    /// The build that may answer a read of `name` now, brought to the stamp it answers at:
    /// in-commit at the store's head, fed within its lag bound. Otherwise a refusal; never a
    /// stale answer (SCL-032, SCL-046).
    pub fn serving(&self, store: &dyn Store, name: &str, now: i64) -> Result<Build> {
        let def = self.def(name)?;
        let Some(build) = self.active(name)? else {
            return Err(not_ready(name));
        };
        if build.status != BuildStatus::Ready {
            return Err(stale(&build));
        }
        // A restore or a shape change makes any build stale, whatever its mode or lag.
        let (head, shape) = self.current_shape(store, &def.object)?;
        if let Some(reason) = self.invalid(&build, &head, shape.as_ref()) {
            self.mark_stale(&build, &reason)?;
            return Err(Error::refused("projection-stale", reason));
        }
        match def.mode {
            Mode::InCommit => {
                let build = if build.whole && build.stamp == head.stamp {
                    build
                } else {
                    catch_up(&self.conn, store, &self.tenant, &build, &head, now)?
                };
                if build.status != BuildStatus::Ready {
                    return Err(stale(&build));
                }
                if !build.whole || build.stamp != head.stamp {
                    return Err(Error::refused(
                        "projection-behind",
                        format!(
                            "{name} is at revision {} and the store at {}",
                            build.stamp.revision.0, head.stamp.revision.0
                        ),
                    ));
                }
                Ok(build)
            }
            Mode::Fed { .. } if !build.whole => Err(Error::refused(
                "projection-behind",
                format!("{name} is part way through the commit after its stamp"),
            )),
            Mode::Fed { lag_ms } => match build.caught_up_at {
                Some(at) if now.saturating_sub(at) <= lag_ms => Ok(build),
                at => Err(Error::refused(
                    "projection-lagging",
                    format!(
                        "{name} last reached the head at {at:?}, more than {lag_ms} ms before {now}"
                    ),
                )),
            },
        }
    }

    /// A stamped page of a projection, as `principal` may read it: rows of records the kernel
    /// would not show it are left out and fields it may not read are null. A page can therefore
    /// hold fewer rows than the limit while `next` is still given.
    pub fn read(
        &self,
        store: &dyn Store,
        name: &str,
        q: &ProjectionQuery,
        principal: &Principal,
        now: i64,
    ) -> Result<Answer> {
        let build = self.serving(store, name, now)?;
        let access = Access::load(store, &self.tenant, std::slice::from_ref(principal), now)?;
        if let Some(a) = &access {
            for f in
                q.eq.iter()
                    .map(|e| &e.0)
                    .chain(q.order.iter().map(|o| &o.0))
            {
                if !a.may_filter(&build.shape, f) {
                    return Err(Error::refused(
                        "field-not-filterable",
                        format!("{f} has a read rule; only the system may filter or order by it"),
                    ));
                }
            }
        }
        if let Some(c) = &q.after {
            if c.build != build.id {
                return Err(Error::refused(
                    "stale-cursor",
                    format!(
                        "the cursor is of build {} and {name} is served by build {}",
                        c.build, build.id
                    ),
                ));
            }
        }
        let shape = &build.shape;
        let col = |name: &str| -> Result<String> {
            shape
                .position(name)
                .map(|p| shape.column_name(p))
                .ok_or_else(|| Error::refused("unknown-field", format!("no column {name}")))
        };
        let key = match &q.order {
            Some((f, _)) => format!("IFNULL({}, {NULL_KEY})", col(f)?),
            None => "id".to_string(),
        };
        let desc = q.order.as_ref().map(|o| o.1).unwrap_or(false);
        let mut sql = format!("SELECT *, {key} FROM {} WHERE 1", build.table());
        let mut args: Vec<Cell> = Vec::new();
        if let Some((f, v)) = &q.eq {
            sql.push_str(&format!(" AND {} = ?", col(f)?));
            args.push(v.clone());
        }
        if let Some(c) = &q.after {
            let op = if desc { "<" } else { ">" };
            sql.push_str(&format!(" AND ({key} {op} ? OR ({key} = ? AND id > ?))"));
            args.extend([Cell::Int(c.key), Cell::Int(c.key), Cell::Int(c.id)]);
        }
        sql.push_str(&format!(
            " ORDER BY {key} {}, id ASC LIMIT {}",
            if desc { "DESC" } else { "ASC" },
            q.limit.clamp(1, BUILD_PAGE)
        ));
        let width = shape.width();
        let mut st = self.conn.prepare(&sql)?;
        let mut rows = Vec::new();
        let mut keys = Vec::new();
        let mut it = st.query(rusqlite::params_from_iter(args.iter()))?;
        while let Some(r) = it.next()? {
            let mut row = Vec::with_capacity(width);
            for i in 0..width {
                row.push(Cell::from_sql(r.get_ref(i)?));
            }
            keys.push(r.get::<_, i64>(width)?);
            rows.push(row);
        }
        let next = if rows.len() == q.limit.clamp(1, BUILD_PAGE) as usize {
            let last = rows.last().and_then(|r| r[0].as_int()).unwrap_or(0);
            Some(Cursor {
                build: build.id,
                key: *keys.last().unwrap_or(&0),
                id: last,
            })
        } else {
            None
        };
        let rows = match &access {
            None => rows,
            Some(a) => {
                let mut shown = Vec::with_capacity(rows.len());
                for r in rows {
                    if let Some(r) = a.row(shape, r)? {
                        shown.push(r);
                    }
                }
                shown
            }
        };
        Ok(Answer {
            stamp: build.stamp,
            build: build.id,
            rows,
            next,
        })
    }

    /// Every row of the build in service, by id, whatever its freshness: for tests and replay.
    pub fn rows(&self, name: &str) -> Result<Vec<Row>> {
        let Some(build) = self.active(name)? else {
            return Err(not_ready(name));
        };
        table_rows(&self.conn, &build)
    }

    /// The SQL that creates an index of a build's table: the seam where composite indexes of
    /// more fields plug in.
    pub fn index_sql(build: &Build, n: usize, ix: &IndexSpec) -> Result<String> {
        let cols = ix
            .fields
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let p = build
                    .shape
                    .position(f)
                    .ok_or_else(|| Error::refused("unknown-field", format!("no column {f}")))?;
                let c = build.shape.column_name(p);
                Ok(if i == 0 {
                    c
                } else {
                    format!("IFNULL({c}, {NULL_KEY})")
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(format!(
            "CREATE INDEX IF NOT EXISTS {t}_ix{n} ON {t}({}, id)",
            cols.join(", "),
            t = build.table()
        ))
    }
}

fn not_ready(name: &str) -> Error {
    Error::refused(
        "projection-not-ready",
        format!("{name} has no build with a ready commit"),
    )
}

fn stale(build: &Build) -> Error {
    Error::refused(
        "projection-stale",
        build.reason.clone().unwrap_or_else(|| "withdrawn".into()),
    )
}

fn read_build(conn: &Connection, id: i64) -> Result<Build> {
    let b = conn.query_row(
        "SELECT name, shape, shape_hash, status, reason, base_nonce, position, copied_all,
                stamp_nonce, stamp_revision, stamp_seq, caught_up_at, started_at, ready_at, pages,
                whole
         FROM proj_build WHERE id = ?1",
        [id],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, Option<i64>>(6)?,
                r.get::<_, i64>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, i64>(9)?,
                r.get::<_, i64>(10)?,
                r.get::<_, Option<i64>>(11)?,
                r.get::<_, i64>(12)?,
                r.get::<_, Option<i64>>(13)?,
                r.get::<_, i64>(14)?,
                r.get::<_, i64>(15)?,
            ))
        },
    )?;
    Ok(Build {
        id,
        name: b.0,
        shape: serde_json::from_str(&b.1)?,
        shape_hash: b.2,
        status: BuildStatus::parse(&b.3)?,
        reason: b.4,
        base_nonce: parse_nonce(&b.5)?,
        position: b.6.map(|p| p as u64),
        copied_all: b.7 != 0,
        stamp: Stamp {
            nonce: parse_nonce(&b.8)?,
            revision: StateRevision(b.9 as u64),
        },
        stamp_seq: b.10 as u64,
        whole: b.15 != 0,
        caught_up_at: b.11,
        started_at: b.12,
        ready_at: b.13,
        pages: b.14 as u64,
    })
}

fn create_table(tx: &Transaction<'_>, build: &Build, def: &ProjectionDef) -> Result<()> {
    let mut cols = vec![
        "id INTEGER PRIMARY KEY".to_string(),
        "version INTEGER NOT NULL".into(),
        "created_at INTEGER NOT NULL".into(),
        "updated_at INTEGER NOT NULL".into(),
        "created_by TEXT".into(),
    ];
    for (i, c) in build.shape.columns.iter().enumerate() {
        let ty = match c.kind {
            crate::typed::ColumnKind::Int => "INTEGER",
            _ => "TEXT",
        };
        cols.push(format!("c{i} {ty}"));
    }
    tx.execute_batch(&format!(
        "CREATE TABLE {} ({})",
        build.table(),
        cols.join(", ")
    ))?;
    for (n, ix) in def.indexes.iter().enumerate() {
        tx.execute_batch(&ProjectionDb::index_sql(build, n, ix)?)?;
    }
    Ok(())
}

fn drop_abandoned(tx: &Transaction<'_>, name: &str) -> Result<()> {
    let mut st =
        tx.prepare("SELECT id FROM proj_build WHERE name = ?1 AND status = 'abandoned'")?;
    let ids = st
        .query_map([name], |r| r.get(0))?
        .collect::<rusqlite::Result<Vec<i64>>>()?;
    for id in ids {
        tx.execute_batch(&format!("DROP TABLE IF EXISTS pt_{id}"))?;
    }
    Ok(())
}

/// Insert or replace a row. With `guarded`, a row already at a higher version is kept: a build's
/// pages are read at later revisions than the events it applies after them.
fn upsert(tx: &Connection, build: &Build, row: &Row, guarded: bool) -> Result<()> {
    let width = build.shape.width();
    let names: Vec<String> = (0..width).map(|p| build.shape.column_name(p)).collect();
    let marks: Vec<String> = (1..=width).map(|i| format!("?{i}")).collect();
    let sets: Vec<String> = names
        .iter()
        .skip(1)
        .map(|n| format!("{n} = excluded.{n}"))
        .collect();
    let guard = if guarded {
        format!(" WHERE excluded.version > {}.version", build.table())
    } else {
        String::new()
    };
    let sql = format!(
        "INSERT INTO {t} ({}) VALUES ({}) ON CONFLICT(id) DO UPDATE SET {}{guard}",
        names.join(", "),
        marks.join(", "),
        sets.join(", "),
        t = build.table()
    );
    tx.prepare_cached(&sql)?
        .execute(rusqlite::params_from_iter(row.iter()))?;
    Ok(())
}

fn set_stamp(
    tx: &Connection,
    id: i64,
    stamp: &Stamp,
    seq: u64,
    caught_up_at: Option<i64>,
    whole: bool,
) -> Result<()> {
    tx.execute(
        "UPDATE proj_build SET stamp_nonce = ?2, stamp_revision = ?3, stamp_seq = ?4,
             caught_up_at = COALESCE(?5, caught_up_at), whole = ?6 WHERE id = ?1",
        params![
            id,
            stamp.nonce_text(),
            stamp.revision.0 as i64,
            seq as i64,
            caught_up_at,
            whole as i64
        ],
    )?;
    Ok(())
}

pub(crate) fn table_rows(conn: &Connection, build: &Build) -> Result<Vec<Row>> {
    let width = build.shape.width();
    let mut st = conn.prepare(&format!("SELECT * FROM {} ORDER BY id", build.table()))?;
    let mut out = Vec::new();
    let mut it = st.query([])?;
    while let Some(r) = it.next()? {
        let mut row = Vec::with_capacity(width);
        for i in 0..width {
            row.push(Cell::from_sql(r.get_ref(i)?));
        }
        out.push(row);
    }
    Ok(out)
}

/// Apply the events after the build's stamp, up to the head read before, in one transaction per
/// round, until the build reaches the head or stops at a gap.
fn catch_up(
    conn: &Connection,
    store: &dyn Store,
    tenant: &TenantId,
    build: &Build,
    head: &Head,
    now: i64,
) -> Result<Build> {
    let mut build = build.clone();
    while let Some(next) = round(conn, store, tenant, &build, head, now)? {
        build = next;
    }
    read_build(conn, build.id)
}

/// One round of [`catch_up`]: `None` once the build is at the head or stopped at a gap. The stamp
/// advances only to the end of a whole commit (all events of its revision), and to the head's
/// revision only when every event up to the head's sequence is applied. A commit larger than the
/// round is applied in parts with the stamp held back and the build marked not whole.
fn round(
    conn: &Connection,
    store: &dyn Store,
    tenant: &TenantId,
    build: &Build,
    head: &Head,
    now: i64,
) -> Result<Option<Build>> {
    if build.stamp_seq >= head.seq {
        if build.stamp_seq == head.seq && (build.stamp != head.stamp || !build.whole) {
            // Every event up to the head is applied: the stamp is the head's.
            set_stamp(conn, build.id, &head.stamp, head.seq, Some(now), true)?;
        } else {
            conn.execute(
                "UPDATE proj_build SET caught_up_at = ?2 WHERE id = ?1",
                params![build.id, now],
            )?;
        }
        return Ok(None);
    }
    let events = store.events_after(tenant, build.stamp_seq, CATCH_UP_BATCH)?;
    let events: Vec<DomainEvent> = events.into_iter().filter(|e| e.seq <= head.seq).collect();
    if events.is_empty() || events[0].seq != build.stamp_seq + 1 {
        // A gap: the log no longer holds what the stamp needs. Never advance across it.
        conn.execute(
            "UPDATE proj_build SET status = CASE status WHEN 'building' THEN 'abandoned' ELSE 'stale' END,
                 reason = 'event-gap' WHERE id = ?1",
            [build.id],
        )?;
        return Ok(None);
    }
    // Apply whole commits only: drop a trailing commit the batch did not end, unless the batch
    // reached the head.
    let reached = events.last().map(|e| e.seq) == Some(head.seq);
    let mut end = events.len();
    if !reached {
        let last_rev = events[end - 1].revision;
        while end > 0 && events[end - 1].revision == last_rev {
            end -= 1;
        }
    }
    let partial = end == 0;
    if partial {
        end = events.len();
    }
    let tx = conn.unchecked_transaction()?;
    for e in &events[..end] {
        apply_event(&tx, build, e)?;
    }
    let last = &events[end - 1];
    let (stamp, at, whole) = if reached {
        (head.stamp, Some(now), true)
    } else if partial {
        // Part of one commit: the stamp stays at the last whole commit.
        (build.stamp, None, false)
    } else {
        (
            Stamp {
                nonce: build.stamp.nonce,
                revision: last.revision,
            },
            None,
            true,
        )
    };
    set_stamp(&tx, build.id, &stamp, last.seq, at, whole)?;
    tx.commit()?;
    read_build(conn, build.id).map(Some)
}

fn apply_event(tx: &Connection, build: &Build, e: &DomainEvent) -> Result<()> {
    let object = &build.shape.object;
    match &e.body {
        EventBody::RecordCreated { record, .. } if &record.object == object => {
            upsert(tx, build, &build.shape.row(record), true)
        }
        EventBody::RecordUpdated { after, .. } if &after.object == object => {
            upsert(tx, build, &build.shape.row(after), true)
        }
        EventBody::RecordDeleted { before, .. } if &before.object == object => {
            tx.execute(
                &format!("DELETE FROM {} WHERE id = ?1", build.table()),
                [before.id.0 as i64],
            )?;
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The fixed column names, for callers that print rows.
pub fn fixed_columns() -> &'static [&'static str] {
    &FIXED
}
