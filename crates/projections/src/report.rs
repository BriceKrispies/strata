//! Reports: tenant metadata over projections, run as paged jobs pinned to one stamp (D-8710,
//! D-8443, SCL-034, SCL-035, SCL-036, SCL-047, SCL-050, SCL-051).
//!
//! A definition names a source (a projection, the records of a type, or a summary once
//! summaries exist), joins along declared references (to one, or to many under a fan-out cap),
//! filters, up to two group fields, measures, and a time window of at most 366 days when the
//! source has a time field.
//!
//! A run pins the stamp of its source and copies the joined, filtered and windowed rows into a
//! snapshot table in one statement, so every page reads the same revision whatever is committed
//! meanwhile, and the run ends. It then aggregates the snapshot page by page, writing its
//! position and accumulators in the same transaction as each page (a checkpoint), so a run
//! interrupted at any point resumes. The finished result is stored with an expiry and exported
//! as CSV. A restore or an erasure committed after the pin, or the one-hour deadline, abandons
//! the run and removes its result; a result is delivered only to a principal who may read the
//! report at the moment of delivery. Digests run a report on a schedule with the owner's
//! authority and deliver to each recipient under the same rule.

use crate::access::Access;
use crate::projection::{BuildStatus, ProjectionDb, BUILD_PAGE};
use crate::typed::{Cell, ColumnKind, Row, Shape};
use crate::{parse_nonce, Error, Result, Stamp};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use strata_kernel::{Intent, ObjectTypeId, Principal, RecordId, RoleId, StateNeed, StateRevision};
use strata_storage_api::{archive, Store};

/// The longest window a report may declare: 366 days of 24 hours (SCL-035).
pub const MAX_WINDOW_MS: i64 = 366 * 24 * 60 * 60 * 1000;

/// The most groups a report's result holds (D-8443).
pub const MAX_GROUPS: usize = 1000;

/// The highest fan-out cap a definition may declare.
pub const MAX_FANOUT: u32 = 100;

/// How long a run may take from its pin (D-8710).
pub const RUN_DEADLINE_MS: i64 = 60 * 60 * 1000;

/// Rows of the snapshot aggregated per page unless the definition says otherwise.
pub const DEFAULT_PAGE_ROWS: u32 = 10_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Projection(String),
    /// The records of a type, copied page by page at one revision.
    Records(ObjectTypeId),
    /// A maintained summary: the seam for summaries, refused until they exist here.
    Summary(String),
}

/// A join to one record along a reference field of the source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Join {
    pub alias: String,
    /// A reference field of the source.
    pub field: String,
    /// The projection of the referenced type.
    pub projection: String,
}

/// A join to the records of another projection that refer to the source, at most `cap` each.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FanOut {
    pub alias: String,
    pub projection: String,
    /// A reference field of that projection's type pointing at the source's type.
    pub field: String,
    pub cap: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    /// `field` of the source, or `alias.field` of a join.
    pub column: String,
    pub op: Op,
    pub value: Cell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeasureKind {
    Count,
    Sum,
    Avg,
    Min,
    Max,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Measure {
    pub kind: MeasureKind,
    /// `None` only for a count of rows.
    pub column: Option<String>,
}

/// `[start, end)` on a time column, in milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    pub column: String,
    pub start: i64,
    pub end: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportDef {
    pub id: String,
    pub source: Source,
    #[serde(default)]
    pub joins: Vec<Join>,
    #[serde(default)]
    pub fan_out: Option<FanOut>,
    #[serde(default)]
    pub filters: Vec<Filter>,
    #[serde(default)]
    pub group_by: Vec<String>,
    pub measures: Vec<Measure>,
    #[serde(default)]
    pub window: Option<Window>,
    /// The roles that may receive the result. The system principal always may.
    pub readers: Vec<RoleId>,
    /// How long a result is kept.
    pub retention_ms: i64,
    #[serde(default)]
    pub page_rows: Option<u32>,
}

pub(crate) fn layout(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS report_def (id TEXT PRIMARY KEY, def TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS report_run (
             id INTEGER PRIMARY KEY AUTOINCREMENT, report TEXT NOT NULL, status TEXT NOT NULL,
             reason TEXT, pin_nonce TEXT NOT NULL, pin_revision INTEGER NOT NULL,
             started_at INTEGER NOT NULL, deadline INTEGER NOT NULL, total INTEGER NOT NULL,
             position INTEGER NOT NULL, pages INTEGER NOT NULL, acc TEXT NOT NULL,
             finished_at INTEGER, expires_at INTEGER, readers TEXT NOT NULL DEFAULT '[]'
         );
         CREATE TABLE IF NOT EXISTS report_result (
             run INTEGER NOT NULL, n INTEGER NOT NULL, g TEXT NOT NULL, m TEXT NOT NULL,
             PRIMARY KEY (run, n)
         );
         CREATE TABLE IF NOT EXISTS digest (
             id INTEGER PRIMARY KEY AUTOINCREMENT, report TEXT NOT NULL, owner TEXT NOT NULL,
             recipients TEXT NOT NULL, every_ms INTEGER NOT NULL, next_at INTEGER NOT NULL
         );",
    )?;
    Ok(())
}

/// Where a run is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunProgress {
    Running {
        pages: u64,
        position: u64,
        total: u64,
    },
    Done {
        pages: u64,
        groups: usize,
    },
    Abandoned {
        reason: String,
    },
}

/// One group of a result: its key cells and one cell per measure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultRow {
    pub group: Vec<Cell>,
    pub measures: Vec<Cell>,
}

/// A stored result, labelled with the stamp it answers at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportResult {
    pub run: i64,
    pub report: String,
    pub pin: Stamp,
    pub pages: u64,
    pub rows: Vec<ResultRow>,
    pub expires_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Acc {
    count: i64,
    /// Non-null values per measure column.
    n: Vec<i64>,
    sum: Vec<i128>,
    min: Vec<Option<i64>>,
    max: Vec<Option<i64>>,
}

struct Run {
    report: String,
    status: String,
    pin: Stamp,
    deadline: i64,
    total: u64,
    position: u64,
    pages: u64,
    acc: Vec<(Vec<Cell>, Acc)>,
    /// The principals the snapshot was cut to.
    readers: Vec<Principal>,
}

fn read_run(conn: &Connection, id: i64) -> Result<Run> {
    let r = conn
        .query_row(
            "SELECT report, status, pin_nonce, pin_revision, deadline, total, position, pages, acc,
                    readers
             FROM report_run WHERE id = ?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, String>(9)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| Error::refused("unknown-run", format!("no run {id}")))?;
    Ok(Run {
        report: r.0,
        status: r.1,
        pin: Stamp {
            nonce: parse_nonce(&r.2)?,
            revision: StateRevision(r.3 as u64),
        },
        deadline: r.4,
        total: r.5 as u64,
        position: r.6 as u64,
        pages: r.7 as u64,
        acc: serde_json::from_str(&r.8)?,
        readers: serde_json::from_str(&r.9)?,
    })
}

/// A column of the snapshot query: its SQL expression and kind.
struct Resolved {
    sql: String,
    kind: ColumnKind,
    time: bool,
}

/// One source of a run as served: its alias, table, stamp and shape.
struct Part {
    alias: String,
    table: String,
    stamp: Stamp,
    shape: Shape,
}

/// The tables a definition reads and how to name their columns.
struct Plan {
    from: String,
    shapes: BTreeMap<String, Shape>,
    /// The table of each joined alias.
    tables: BTreeMap<String, String>,
    pin: Stamp,
}

impl Plan {
    fn column(&self, name: &str) -> Result<Resolved> {
        let (alias, field) = match name.split_once('.') {
            Some((a, f)) => (a, f),
            None => ("b", name),
        };
        let shape = self
            .shapes
            .get(alias)
            .ok_or_else(|| Error::refused("unknown-column", format!("no join {alias}")))?;
        let p = shape
            .position(field)
            .ok_or_else(|| Error::refused("unknown-column", format!("no column {name}")))?;
        let col = shape
            .column(field)
            .ok_or_else(|| Error::refused("unknown-column", format!("no column {name}")))?;
        Ok(Resolved {
            sql: format!("{alias}.{}", shape.column_name(p)),
            kind: col.kind,
            time: col.time,
        })
    }
}

fn op_sql(op: Op) -> &'static str {
    match op {
        Op::Eq => "=",
        Op::Ne => "<>",
        Op::Lt => "<",
        Op::Le => "<=",
        Op::Gt => ">",
        Op::Ge => ">=",
    }
}

impl ProjectionDb {
    /// Store a report definition after checking it against the projections it reads.
    pub fn define_report(&self, def: &ReportDef) -> Result<()> {
        self.check_report(def)?;
        self.conn.execute(
            "INSERT INTO report_def(id, def) VALUES (?1, ?2)
             ON CONFLICT(id) DO UPDATE SET def = ?2",
            params![def.id, serde_json::to_string(def)?],
        )?;
        Ok(())
    }

    pub fn report(&self, id: &str) -> Result<ReportDef> {
        let text: Option<String> = self
            .conn
            .query_row("SELECT def FROM report_def WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .optional()?;
        let text =
            text.ok_or_else(|| Error::refused("unknown-report", format!("no report {id}")))?;
        Ok(serde_json::from_str(&text)?)
    }

    fn shape_of_projection(&self, name: &str) -> Result<Shape> {
        let def = self.def(name)?;
        match self.active(name)? {
            Some(b) => Ok(b.shape),
            None => Err(Error::refused(
                "projection-not-ready",
                format!("{name} ({}) has no ready build", def.object.as_str()),
            )),
        }
    }

    fn check_report(&self, def: &ReportDef) -> Result<()> {
        if let Source::Summary(s) = &def.source {
            return Err(Error::refused(
                "summary-source-unavailable",
                format!("summary {s}: reports read projections and records until summaries land"),
            ));
        }
        check_bounds(def)?;
        self.check_window(def, None)?;
        let Source::Projection(p) = &def.source else {
            // A records source has no shape until it runs: its columns are checked then, against
            // the schema, by the same `check_columns`.
            return Ok(());
        };
        let mut shapes = BTreeMap::from([("b".to_string(), self.shape_of_projection(p)?)]);
        for j in &def.joins {
            shapes.insert(j.alias.clone(), self.shape_of_projection(&j.projection)?);
        }
        if let Some(f) = &def.fan_out {
            shapes.insert(f.alias.clone(), self.shape_of_projection(&f.projection)?);
        }
        self.check_columns(def, shapes)
    }

    /// The checks that need the shapes of the source and its joins: references, columns, measure
    /// kinds and the window's column.
    fn check_columns(&self, def: &ReportDef, shapes: BTreeMap<String, Shape>) -> Result<()> {
        let base = &shapes["b"];
        for j in &def.joins {
            let col = base.column(&j.field).ok_or_else(|| {
                Error::refused("unknown-column", format!("no column {}", j.field))
            })?;
            let target = &shapes[&j.alias];
            if col.target.as_ref() != Some(&target.object) {
                return Err(Error::refused(
                    "not-a-reference",
                    format!("{} does not refer to {}", j.field, target.object.as_str()),
                ));
            }
        }
        if let Some(f) = &def.fan_out {
            let target = &shapes[&f.alias];
            let col = target.column(&f.field).ok_or_else(|| {
                Error::refused("unknown-column", format!("no column {}", f.field))
            })?;
            if col.target.as_ref() != Some(&base.object) {
                return Err(Error::refused(
                    "not-a-reference",
                    format!("{} does not refer to {}", f.field, base.object.as_str()),
                ));
            }
        }
        let plan = Plan {
            from: String::new(),
            shapes,
            tables: BTreeMap::new(),
            pin: Stamp {
                nonce: 0,
                revision: StateRevision(0),
            },
        };
        for c in def
            .group_by
            .iter()
            .chain(def.filters.iter().map(|f| &f.column))
        {
            plan.column(c)?;
        }
        for m in &def.measures {
            match (&m.kind, &m.column) {
                (MeasureKind::Count, _) => {}
                (_, None) => {
                    return Err(Error::refused(
                        "measure-column",
                        "the measure needs a column",
                    ))
                }
                (_, Some(c)) => {
                    if plan.column(c)?.kind != ColumnKind::Int {
                        return Err(Error::refused(
                            "measure-column",
                            format!("{c} is not a number or a time"),
                        ));
                    }
                }
            }
        }
        self.check_window(def, Some(&plan))
    }

    fn check_window(&self, def: &ReportDef, plan: Option<&Plan>) -> Result<()> {
        if let Some(w) = &def.window {
            if w.end <= w.start {
                return Err(Error::refused(
                    "window-empty",
                    "the window ends before it starts",
                ));
            }
            // Checked: a span past i64 would wrap to a short one and pass.
            match w.end.checked_sub(w.start) {
                Some(span) if span <= MAX_WINDOW_MS => {}
                span => {
                    return Err(Error::refused(
                        "window-too-long",
                        format!(
                            "the window is {} ms; at most 366 days ({MAX_WINDOW_MS} ms)",
                            span.map_or_else(|| "more than i64::MAX".into(), |s| s.to_string())
                        ),
                    ))
                }
            }
            if let Some(p) = plan {
                if !p.column(&w.column)?.time {
                    return Err(Error::refused(
                        "window-column",
                        format!("{} is not a time field", w.column),
                    ));
                }
            }
        } else if let Some(p) = plan {
            let base = &p.shapes["b"];
            if let Some(t) = base.columns.iter().find(|c| c.time) {
                return Err(Error::refused(
                    "window-required",
                    format!(
                        "the source has the time field {}: declare a window of at most 366 days",
                        t.field.as_str()
                    ),
                ));
            }
        }
        Ok(())
    }

    /// May `principal` receive results of `def` now? The system may; anyone else must hold one
    /// of its reader roles, directly or through a team, as the kernel decides roles.
    pub fn may_read_report(
        &self,
        store: &dyn Store,
        def: &ReportDef,
        principal: &Principal,
    ) -> Result<bool> {
        if matches!(principal, Principal::System) {
            return Ok(true);
        }
        let roles = crate::access::roles(store, &self.tenant, principal)?;
        Ok(def.readers.iter().any(|r| roles.contains(r)))
    }

    /// Pin the report's sources and copy their rows, as `reader` may read them, into the run's
    /// snapshot. Returns the run id.
    /// Implements: H-057
    pub fn start_run(
        &self,
        store: &dyn Store,
        report: &str,
        reader: &Principal,
        now: i64,
    ) -> Result<i64> {
        self.start_run_for(store, report, std::slice::from_ref(reader), now)
    }

    /// [`ProjectionDb::start_run`] cut to what every one of `readers` may read.
    fn start_run_for(
        &self,
        store: &dyn Store,
        report: &str,
        readers: &[Principal],
        now: i64,
    ) -> Result<i64> {
        let def = self.report(report)?;
        self.check_report(&def)?;
        for r in readers {
            if !self.may_read_report(store, &def, r)? {
                return Err(Error::refused(
                    "report-not-permitted",
                    format!("the principal may not read report {}", def.id),
                ));
            }
        }
        let access = Access::load(store, &self.tenant, readers, now)?;
        let result = self
            .plan(store, &def, access.as_ref(), now)
            .and_then(|plan| {
                self.check_columns(&def, plan.shapes.clone())?;
                self.snapshot(&def, &plan, report, readers, now)
            });
        self.conn
            .execute_batch("DROP TABLE IF EXISTS temp.src; DROP TABLE IF EXISTS temp.v_b")?;
        for alias in def
            .joins
            .iter()
            .map(|j| &j.alias)
            .chain(def.fan_out.iter().map(|f| &f.alias))
        {
            self.conn
                .execute_batch(&format!("DROP TABLE IF EXISTS temp.\"v_{alias}\""))?;
        }
        result
    }

    fn snapshot(
        &self,
        def: &ReportDef,
        plan: &Plan,
        report: &str,
        readers: &[Principal],
        now: i64,
    ) -> Result<i64> {
        let mut select = Vec::new();
        for (i, g) in def.group_by.iter().enumerate() {
            select.push(format!("{} AS g{i}", plan.column(g)?.sql));
        }
        for (i, m) in def.measures.iter().enumerate() {
            if let Some(c) = &m.column {
                select.push(format!("{} AS m{i}", plan.column(c)?.sql));
            }
        }
        if select.is_empty() {
            select.push("1 AS one".into());
        }
        let mut wh = vec!["1".to_string()];
        let mut args: Vec<Cell> = Vec::new();
        for f in &def.filters {
            wh.push(format!(
                "{} {} ?",
                plan.column(&f.column)?.sql,
                op_sql(f.op)
            ));
            args.push(f.value.clone());
        }
        if let Some(w) = &def.window {
            let c = plan.column(&w.column)?.sql;
            wh.push(format!("{c} >= ? AND {c} < ?"));
            args.extend([Cell::Int(w.start), Cell::Int(w.end)]);
        }
        let tx = self.conn.unchecked_transaction()?;
        if let Some(f) = &def.fan_out {
            let worst: Option<i64> = tx.query_row(
                &format!(
                    "SELECT max(n) FROM (SELECT count(*) AS n FROM {} GROUP BY {})",
                    plan.shapes_table(&f.alias)?,
                    plan.shapes[&f.alias]
                        .column_name(plan.shapes[&f.alias].position(&f.field).unwrap_or(0))
                ),
                [],
                |r| r.get(0),
            )?;
            if worst.unwrap_or(0) > f.cap as i64 {
                return Err(Error::refused(
                    "fan-out-exceeded",
                    format!(
                        "a record of the source has {} records in {}; the cap is {}",
                        worst.unwrap_or(0),
                        f.projection,
                        f.cap
                    ),
                ));
            }
        }
        tx.execute(
            "INSERT INTO report_run(report, status, pin_nonce, pin_revision, started_at, deadline,
                 total, position, pages, acc, readers)
             VALUES (?1, 'running', ?2, ?3, ?4, ?5, 0, 0, 0, '[]', ?6)",
            params![
                report,
                plan.pin.nonce_text(),
                plan.pin.revision.0 as i64,
                now,
                now + RUN_DEADLINE_MS,
                serde_json::to_string(readers)?
            ],
        )?;
        let run = tx.last_insert_rowid();
        tx.execute(
            &format!(
                "CREATE TABLE rs_{run} AS SELECT {} FROM {} WHERE {}",
                select.join(", "),
                plan.from,
                wh.join(" AND ")
            ),
            rusqlite::params_from_iter(args.iter()),
        )?;
        let total: i64 =
            tx.query_row(&format!("SELECT count(*) FROM rs_{run}"), [], |r| r.get(0))?;
        tx.execute(
            "UPDATE report_run SET total = ?2 WHERE id = ?1",
            params![run, total],
        )?;
        tx.commit()?;
        Ok(run)
    }

    /// The sources' tables and the one stamp they are all read at (SCL-034). Every source and
    /// join is served and must answer at the same stamp; a commit landing between two of them is
    /// met by serving them all again, and sources that still disagree (a fed join behind an
    /// in-commit source) refuse the run rather than mix revisions under one pin.
    fn plan(
        &self,
        store: &dyn Store,
        def: &ReportDef,
        access: Option<&Access>,
        now: i64,
    ) -> Result<Plan> {
        let mut last = None;
        for _ in 0..3 {
            let (pin, parts) = self.serve_sources(store, def, now)?;
            match parts.iter().map(|p| p.stamp).find(|s| *s != pin) {
                Some(other) => last = Some((pin, other)),
                None => return self.join_plan(def, pin, parts, access),
            }
        }
        let (pin, other) = last.expect("three attempts");
        Err(Error::refused(
            "sources-disagree",
            format!(
                "the source is at revision {} and a join at {}: a run reads every source at one revision",
                pin.revision.0, other.revision.0
            ),
        ))
    }

    /// Each source served now, and the pin of the base.
    fn serve_sources(
        &self,
        store: &dyn Store,
        def: &ReportDef,
        now: i64,
    ) -> Result<(Stamp, Vec<Part>)> {
        let mut parts = Vec::new();
        let pin = match &def.source {
            Source::Summary(s) => {
                return Err(Error::refused("summary-source-unavailable", s.clone()))
            }
            Source::Projection(p) => {
                let b = self.serving(store, p, now)?;
                parts.push(Part {
                    alias: "b".into(),
                    table: b.table(),
                    stamp: b.stamp,
                    shape: b.shape,
                });
                b.stamp
            }
            Source::Records(object) => {
                let (shape, stamp) = self.copy_records(store, object)?;
                parts.push(Part {
                    alias: "b".into(),
                    table: "temp.src".into(),
                    stamp,
                    shape,
                });
                stamp
            }
        };
        let joins = def
            .joins
            .iter()
            .map(|j| (&j.alias, &j.projection))
            .chain(def.fan_out.iter().map(|f| (&f.alias, &f.projection)));
        for (alias, projection) in joins {
            let b = self.serving(store, projection, now)?;
            parts.push(Part {
                alias: alias.clone(),
                table: b.table(),
                stamp: b.stamp,
                shape: b.shape,
            });
        }
        Ok((pin, parts))
    }

    fn join_plan(
        &self,
        def: &ReportDef,
        pin: Stamp,
        parts: Vec<Part>,
        access: Option<&Access>,
    ) -> Result<Plan> {
        let mut shapes = BTreeMap::new();
        let mut tables = BTreeMap::new();
        for p in parts {
            let table = match access {
                Some(a) => self.redacted_copy(a, &p.table, &p.shape, &p.alias)?,
                None => p.table,
            };
            tables.insert(p.alias.clone(), table);
            shapes.insert(p.alias, p.shape);
        }
        let base = &shapes["b"];
        let mut from = format!("{} b", tables["b"]);
        for j in &def.joins {
            let p = base
                .position(&j.field)
                .ok_or_else(|| Error::refused("unknown-column", j.field.clone()))?;
            from.push_str(&format!(
                " LEFT JOIN {} {a} ON {a}.id = b.{}",
                tables[&j.alias],
                base.column_name(p),
                a = j.alias
            ));
        }
        if let Some(f) = &def.fan_out {
            let shape = &shapes[&f.alias];
            let p = shape
                .position(&f.field)
                .ok_or_else(|| Error::refused("unknown-column", f.field.clone()))?;
            from.push_str(&format!(
                " JOIN {} {a} ON {a}.{} = b.id",
                tables[&f.alias],
                shape.column_name(p),
                a = f.alias
            ));
        }
        Ok(Plan {
            from,
            shapes,
            tables,
            pin,
        })
    }

    /// A temporary copy of `table` holding only the rows the readers may read, with the fields
    /// they may not read set to null.
    fn redacted_copy(
        &self,
        access: &Access,
        table: &str,
        shape: &Shape,
        alias: &str,
    ) -> Result<String> {
        let name = format!("temp.\"v_{alias}\"");
        let cols: Vec<String> = (0..shape.width()).map(|p| shape.column_name(p)).collect();
        self.conn.execute_batch(&format!(
            "DROP TABLE IF EXISTS {name}; CREATE TEMP TABLE \"v_{alias}\" ({})",
            cols.join(", ")
        ))?;
        let marks: Vec<String> = (1..=cols.len()).map(|i| format!("?{i}")).collect();
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut ins = tx.prepare(&format!(
                "INSERT INTO {name} ({}) VALUES ({})",
                cols.join(", "),
                marks.join(", ")
            ))?;
            let mut st = tx.prepare(&format!("SELECT {} FROM {table}", cols.join(", ")))?;
            let mut it = st.query([])?;
            while let Some(r) = it.next()? {
                let row: Row = (0..cols.len())
                    .map(|i| r.get_ref(i).map(Cell::from_sql))
                    .collect::<rusqlite::Result<_>>()?;
                if let Some(row) = access.row(shape, row)? {
                    ins.execute(rusqlite::params_from_iter(row.iter()))?;
                }
            }
        }
        tx.commit()?;
        Ok(name)
    }

    fn copy_records(&self, store: &dyn Store, object: &ObjectTypeId) -> Result<(Shape, Stamp)> {
        for _attempt in 0..3 {
            let first = store.load_at(&self.tenant, &[])?;
            let (Some(t), Some(g)) = (first.state.tenant, first.generation) else {
                return Err(Error::refused("unknown-tenant", self.tenant.as_str()));
            };
            let Some(def) = t.schema.objects.get(object) else {
                return Err(Error::refused("unknown-object", object.as_str()));
            };
            let shape = Shape::of(def);
            let pin = Stamp {
                nonce: g.nonce,
                revision: t.revision,
            };
            let cols: Vec<String> = (0..shape.width()).map(|p| shape.column_name(p)).collect();
            self.conn.execute_batch(&format!(
                "DROP TABLE IF EXISTS temp.src; CREATE TEMP TABLE src ({})",
                cols.iter()
                    .enumerate()
                    .map(|(i, c)| if i == 0 {
                        format!("{c} INTEGER PRIMARY KEY")
                    } else {
                        c.clone()
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            ))?;
            let marks: Vec<String> = (1..=cols.len()).map(|i| format!("?{i}")).collect();
            let insert = format!("INSERT INTO temp.src VALUES ({})", marks.join(", "));
            let mut after: Option<u64> = None;
            let mut moved = false;
            loop {
                let page = store.load_at(
                    &self.tenant,
                    &[StateNeed::PageOf {
                        object: object.clone(),
                        after: after.map(RecordId),
                        limit: BUILD_PAGE,
                    }],
                )?;
                let (Some(pt), Some(pg)) = (page.state.tenant, page.generation) else {
                    return Err(Error::refused("unknown-tenant", self.tenant.as_str()));
                };
                if pg.nonce != pin.nonce || pt.revision != pin.revision {
                    moved = true;
                    break;
                }
                let start = RecordId(after.map(|a| a + 1).unwrap_or(0));
                let recs: Vec<_> = pt
                    .records
                    .get(object)
                    .map(|m| {
                        m.range(start..)
                            .take(BUILD_PAGE as usize)
                            .map(|(_, r)| r.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                let tx = self.conn.unchecked_transaction()?;
                {
                    let mut st = tx.prepare_cached(&insert)?;
                    for r in &recs {
                        st.execute(rusqlite::params_from_iter(shape.row(r).iter()))?;
                    }
                }
                tx.commit()?;
                if recs.len() < BUILD_PAGE as usize {
                    break;
                }
                after = recs.last().map(|r| r.id.0);
            }
            // The archived records of the type are records of the source too (D-8713): read
            // through the archive's report path. A move during the copy raises the generation.
            if !moved {
                let mut next = None;
                loop {
                    let page = archive::report_page(
                        store,
                        &self.tenant,
                        object,
                        next,
                        archive::ARCHIVE_BATCH,
                    )?;
                    let tx = self.conn.unchecked_transaction()?;
                    {
                        let mut st = tx.prepare_cached(&insert)?;
                        for r in &page.records {
                            st.execute(rusqlite::params_from_iter(shape.row(r).iter()))?;
                        }
                    }
                    tx.commit()?;
                    match page.next {
                        Some(id) => next = Some(id),
                        None => break,
                    }
                }
                moved = store.generation(&self.tenant)? != Some(g);
            }
            if !moved {
                return Ok((shape, pin));
            }
        }
        Err(Error::refused(
            "source-busy",
            format!("{} changed during each of three copies", object.as_str()),
        ))
    }

    /// Has a restore or an erasure been committed since `pin`? Then the run, or its result, is
    /// of an abandoned or erased history (SCL-050).
    fn pin_broken(&self, store: &dyn Store, pin: &Stamp) -> Result<Option<String>> {
        let g = store.generation(&self.tenant)?;
        if g.map(|g| g.nonce) != Some(pin.nonce) {
            return Ok(Some("restored".into()));
        }
        let mut after = pin.revision.0;
        loop {
            let js = store.journal_after(&self.tenant, after, 500)?;
            let Some(last) = js.last() else {
                return Ok(None);
            };
            if js
                .iter()
                .any(|j| matches!(j.intent, Intent::EraseSubject { .. }))
            {
                return Ok(Some("erased".into()));
            }
            after = last.revision.0;
        }
    }

    fn abandon_run(&self, run: i64, reason: &str) -> Result<RunProgress> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE report_run SET status = 'abandoned', reason = ?2, acc = '[]' WHERE id = ?1",
            params![run, reason],
        )?;
        tx.execute("DELETE FROM report_result WHERE run = ?1", [run])?;
        tx.execute_batch(&format!("DROP TABLE IF EXISTS rs_{run}"))?;
        tx.commit()?;
        Ok(RunProgress::Abandoned {
            reason: reason.to_string(),
        })
    }

    /// Aggregate up to `max_pages` pages of the run's snapshot, each page committed with its
    /// checkpoint. The last page stores the result with its expiry.
    pub fn step_run(
        &self,
        store: &dyn Store,
        run: i64,
        max_pages: u32,
        now: i64,
    ) -> Result<RunProgress> {
        let mut r = read_run(&self.conn, run)?;
        match r.status.as_str() {
            "done" => {
                let groups = r.acc.len();
                return Ok(RunProgress::Done {
                    pages: r.pages,
                    groups,
                });
            }
            "abandoned" => {
                return Ok(RunProgress::Abandoned {
                    reason: "abandoned".into(),
                })
            }
            _ => {}
        }
        if now > r.deadline {
            return self.abandon_run(run, "deadline");
        }
        if let Some(reason) = self.pin_broken(store, &r.pin)? {
            return self.abandon_run(run, &reason);
        }
        let def = self.report(&r.report)?;
        let page = def.page_rows.unwrap_or(DEFAULT_PAGE_ROWS).max(1) as u64;
        let groups = def.group_by.len();
        let mcols: Vec<(usize, MeasureKind)> = def
            .measures
            .iter()
            .enumerate()
            .filter(|(_, m)| m.column.is_some())
            .map(|(i, m)| (i, m.kind))
            .collect();
        let mut acc: BTreeMap<Vec<Cell>, Acc> = r.acc.drain(..).collect();
        for _ in 0..max_pages.max(1) {
            if r.position >= r.total {
                break;
            }
            let gsel: Vec<String> = (0..groups).map(|i| format!("g{i}")).collect();
            let mut sel = gsel.clone();
            sel.push("count(*)".into());
            for (i, _) in &mcols {
                sel.push(format!("count(m{i}), sum(m{i}), min(m{i}), max(m{i})"));
            }
            let group_sql = if groups == 0 {
                String::new()
            } else {
                format!(" GROUP BY {}", gsel.join(", "))
            };
            let sql = format!(
                "SELECT {} FROM rs_{run} WHERE rowid > ?1 AND rowid <= ?2{group_sql}",
                sel.join(", ")
            );
            let end = (r.position + page).min(r.total);
            {
                let mut st = self.conn.prepare_cached(&sql)?;
                let mut it = st.query(params![r.position as i64, end as i64])?;
                while let Some(row) = it.next()? {
                    let key: Vec<Cell> = (0..groups)
                        .map(|i| row.get_ref(i).map(Cell::from_sql))
                        .collect::<rusqlite::Result<_>>()?;
                    let a = acc.entry(key).or_insert_with(|| Acc {
                        count: 0,
                        n: vec![0; mcols.len()],
                        sum: vec![0; mcols.len()],
                        min: vec![None; mcols.len()],
                        max: vec![None; mcols.len()],
                    });
                    a.count += row.get::<_, i64>(groups)?;
                    for k in 0..mcols.len() {
                        let base = groups + 1 + 4 * k;
                        a.n[k] += row.get::<_, i64>(base)?;
                        // SQLite's sum is i64 and fails on overflow; a page's sum fits, the
                        // run's is kept in 128 bits.
                        let s: Option<i64> = row.get(base + 1)?;
                        a.sum[k] += s.unwrap_or(0) as i128;
                        let lo: Option<i64> = row.get(base + 2)?;
                        let hi: Option<i64> = row.get(base + 3)?;
                        a.min[k] = match (a.min[k], lo) {
                            (Some(x), Some(y)) => Some(x.min(y)),
                            (x, y) => x.or(y),
                        };
                        a.max[k] = match (a.max[k], hi) {
                            (Some(x), Some(y)) => Some(x.max(y)),
                            (x, y) => x.or(y),
                        };
                    }
                }
            }
            if acc.len() > MAX_GROUPS {
                return self.abandon_run(run, "too-many-groups");
            }
            r.position = end;
            r.pages += 1;
            let snapshot: Vec<(&Vec<Cell>, &Acc)> = acc.iter().collect();
            self.conn.execute(
                "UPDATE report_run SET position = ?2, pages = ?3, acc = ?4 WHERE id = ?1",
                params![
                    run,
                    r.position as i64,
                    r.pages as i64,
                    serde_json::to_string(&snapshot)?
                ],
            )?;
        }
        if r.position < r.total {
            return Ok(RunProgress::Running {
                pages: r.pages,
                position: r.position,
                total: r.total,
            });
        }
        if groups == 0 && acc.is_empty() {
            acc.insert(
                Vec::new(),
                Acc {
                    count: 0,
                    n: vec![0; mcols.len()],
                    sum: vec![0; mcols.len()],
                    min: vec![None; mcols.len()],
                    max: vec![None; mcols.len()],
                },
            );
        }
        let tx = self.conn.unchecked_transaction()?;
        for (n, (g, a)) in acc.iter().enumerate() {
            let mut k = 0;
            let measures: Vec<Cell> = def
                .measures
                .iter()
                .map(|m| {
                    if m.column.is_none() {
                        return Cell::Int(a.count);
                    }
                    let out = match m.kind {
                        MeasureKind::Count => Cell::Int(a.n[k]),
                        MeasureKind::Sum => narrow(a.sum[k]),
                        MeasureKind::Avg => avg(a.sum[k], a.n[k]),
                        MeasureKind::Min => a.min[k].map(Cell::Int).unwrap_or(Cell::Null),
                        MeasureKind::Max => a.max[k].map(Cell::Int).unwrap_or(Cell::Null),
                    };
                    k += 1;
                    out
                })
                .collect();
            tx.execute(
                "INSERT INTO report_result(run, n, g, m) VALUES (?1, ?2, ?3, ?4)",
                params![
                    run,
                    n as i64,
                    serde_json::to_string(g)?,
                    serde_json::to_string(&measures)?
                ],
            )?;
        }
        tx.execute(
            "UPDATE report_run SET status = 'done', finished_at = ?2, expires_at = ?3, acc = '[]'
             WHERE id = ?1",
            params![run, now, now + def.retention_ms],
        )?;
        tx.execute_batch(&format!("DROP TABLE IF EXISTS rs_{run}"))?;
        tx.commit()?;
        Ok(RunProgress::Done {
            pages: r.pages,
            groups: acc.len(),
        })
    }

    /// Run a report to its end as `reader` may read it: the run id and its last progress.
    pub fn run_report(
        &self,
        store: &dyn Store,
        report: &str,
        reader: &Principal,
        now: i64,
    ) -> Result<(i64, RunProgress)> {
        self.run_report_for(store, report, std::slice::from_ref(reader), now)
    }

    fn run_report_for(
        &self,
        store: &dyn Store,
        report: &str,
        readers: &[Principal],
        now: i64,
    ) -> Result<(i64, RunProgress)> {
        let run = self.start_run_for(store, report, readers, now)?;
        loop {
            let p = self.step_run(store, run, 64, now)?;
            if !matches!(p, RunProgress::Running { .. }) {
                return Ok((run, p));
            }
        }
    }

    /// The fetch-report contract: the stored result of a run, for a principal who may read the
    /// report now and whose reads the run was cut to (or the system). An expired result, or one
    /// an erasure or restore since its pin has made unsafe, is removed and refused.
    /// Implements: H-058
    pub fn fetch_result(
        &self,
        store: &dyn Store,
        run: i64,
        principal: &Principal,
        now: i64,
    ) -> Result<ReportResult> {
        let r = read_run(&self.conn, run)?;
        let def = self.report(&r.report)?;
        let cut_for = matches!(principal, Principal::System) || r.readers.contains(principal);
        if !cut_for || !self.may_read_report(store, &def, principal)? {
            return Err(Error::refused(
                "report-not-permitted",
                format!("the principal may not read report {}", def.id),
            ));
        }
        if r.status != "done" {
            return Err(Error::refused("result-not-ready", r.status));
        }
        let expires: i64 = self.conn.query_row(
            "SELECT expires_at FROM report_run WHERE id = ?1",
            [run],
            |x| x.get(0),
        )?;
        if now >= expires {
            self.abandon_run(run, "expired")?;
            return Err(Error::refused("result-expired", format!("run {run}")));
        }
        if let Some(reason) = self.pin_broken(store, &r.pin)? {
            self.abandon_run(run, &reason)?;
            return Err(Error::refused("result-removed", reason));
        }
        let mut st = self
            .conn
            .prepare("SELECT g, m FROM report_result WHERE run = ?1 ORDER BY n")?;
        let rows = st
            .query_map([run], |x| {
                Ok((x.get::<_, String>(0)?, x.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter()
            .map(|(g, m)| {
                Ok(ResultRow {
                    group: serde_json::from_str(&g)?,
                    measures: serde_json::from_str(&m)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(ReportResult {
            run,
            report: r.report,
            pin: r.pin,
            pages: r.pages,
            rows,
            expires_at: expires,
        })
    }

    /// The stamp a run is pinned to.
    pub fn run_pin(&self, run: i64) -> Result<Stamp> {
        Ok(read_run(&self.conn, run)?.pin)
    }

    /// Schedule a digest of `report`, run with `owner`'s authority every `every_ms`.
    pub fn schedule_digest(
        &self,
        report: &str,
        owner: &Principal,
        recipients: &[Principal],
        every_ms: i64,
        first_at: i64,
    ) -> Result<i64> {
        self.report(report)?;
        if every_ms <= 0 {
            return Err(Error::refused(
                "digest-interval",
                "the interval must be positive",
            ));
        }
        self.conn.execute(
            "INSERT INTO digest(report, owner, recipients, every_ms, next_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                report,
                serde_json::to_string(owner)?,
                serde_json::to_string(recipients)?,
                every_ms,
                first_at
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Run every digest due at `now`: each runs only while its owner may read the report, and is
    /// delivered to each recipient who may read it at delivery (D-8710).
    pub fn run_due_digests(&self, store: &dyn Store, now: i64) -> Result<Vec<Delivery>> {
        let mut st = self
            .conn
            .prepare("SELECT id, report, owner, recipients, every_ms, next_at FROM digest WHERE next_at <= ?1 ORDER BY id")?;
        let due = st
            .query_map([now], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, i64>(5)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(st);
        let mut out = Vec::new();
        for (id, report, owner, recipients, every, next_at) in due {
            let owner: Principal = serde_json::from_str(&owner)?;
            let recipients: Vec<Principal> = serde_json::from_str(&recipients)?;
            let def = self.report(&report)?;
            let mut next = next_at;
            while next <= now {
                next += every;
            }
            self.conn.execute(
                "UPDATE digest SET next_at = ?2 WHERE id = ?1",
                params![id, next],
            )?;
            if !self.may_read_report(store, &def, &owner)? {
                continue;
            }
            // One run per recipient, cut to what both the owner and the recipient may read.
            for who in recipients {
                if !self.may_read_report(store, &def, &who)? {
                    continue;
                }
                let readers = [owner.clone(), who.clone()];
                let (run, progress) = self.run_report_for(store, &report, &readers, now)?;
                if !matches!(progress, RunProgress::Done { .. }) {
                    continue;
                }
                if let Ok(result) = self.fetch_result(store, run, &who, now) {
                    out.push(Delivery {
                        digest: id,
                        recipient: who,
                        csv: csv(&def, &result),
                        run,
                    });
                }
            }
        }
        Ok(out)
    }
}

impl Plan {
    fn shapes_table(&self, alias: &str) -> Result<String> {
        self.tables
            .get(alias)
            .cloned()
            .ok_or_else(|| Error::refused("unknown-column", alias.to_string()))
    }
}

/// One digest delivered to one recipient.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub digest: i64,
    pub recipient: Principal,
    pub run: i64,
    pub csv: String,
}

/// A 128-bit sum narrowed to a cell: a sum outside i64 is given as text, never wrapped.
fn narrow(s: i128) -> Cell {
    match i64::try_from(s) {
        Ok(v) => Cell::Int(v),
        Err(_) => Cell::Text(s.to_string()),
    }
}

/// An average to four decimals, rounded half to even, from the exact sum and count.
fn avg(sum: i128, n: i64) -> Cell {
    if n == 0 {
        return Cell::Null;
    }
    let scaled = sum * 10_000;
    let n = n as i128;
    let (q, r) = (scaled.div_euclid(n), scaled.rem_euclid(n));
    let q = match (2 * r).cmp(&n) {
        std::cmp::Ordering::Greater => q + 1,
        std::cmp::Ordering::Equal if q % 2 != 0 => q + 1,
        _ => q,
    };
    let sign = if q < 0 { "-" } else { "" };
    let a = q.abs();
    Cell::Text(format!("{sign}{}.{:04}", a / 10_000, a % 10_000))
}

/// The CSV export of a result: a header of the group and measure names, one line per group.
pub fn csv(def: &ReportDef, result: &ReportResult) -> String {
    let mut out = String::new();
    let mut head: Vec<String> = def.group_by.clone();
    for m in &def.measures {
        let k = format!("{:?}", m.kind).to_lowercase();
        head.push(match &m.column {
            Some(c) => format!("{k}({c})"),
            None => k,
        });
    }
    out.push_str(&head.iter().map(|h| field(h)).collect::<Vec<_>>().join(","));
    out.push_str("\r\n");
    for r in &result.rows {
        let cells: Vec<String> = r
            .group
            .iter()
            .chain(r.measures.iter())
            .map(|c| match c {
                Cell::Null => String::new(),
                Cell::Int(i) => i.to_string(),
                Cell::Text(t) => field(t),
            })
            .collect();
        out.push_str(&cells.join(","));
        out.push_str("\r\n");
    }
    out
}

/// One CSV field, quoted when it holds a comma, a quote or a line break (RFC 4180). Text a
/// spreadsheet would run as a formula is prefixed with `'` and quoted; a plain number is not.
fn field(s: &str) -> String {
    let formula = s.starts_with(['=', '+', '-', '@', '\t', '\r']) && !is_number(s);
    if formula {
        format!("\"'{}\"", s.replace('"', "\"\""))
    } else if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// `-?digits(.digits)?`: the averages and wide sums a result writes as text.
fn is_number(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    let (int, frac) = s.split_once('.').unwrap_or((s, "0"));
    !int.is_empty()
        && !frac.is_empty()
        && int.bytes().all(|b| b.is_ascii_digit())
        && frac.bytes().all(|b| b.is_ascii_digit())
}

/// Is a build in service? For callers that report status.
pub fn is_ready(status: BuildStatus) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmj_app::nm_export_report__is_ready(crate::nm_bridge::to(&status))
    }))
}

/// The bounds every definition is held to whatever its source: at most two group fields, at least
/// one measure, the fan-out cap and the window's length.
fn check_bounds(def: &ReportDef) -> Result<()> {
    if def.group_by.len() > 2 {
        return Err(Error::refused(
            "too-many-group-fields",
            format!("{} group fields; at most 2", def.group_by.len()),
        ));
    }
    if def.measures.is_empty() {
        return Err(Error::refused("no-measures", "a report needs a measure"));
    }
    if let Some(f) = &def.fan_out {
        if f.cap == 0 || f.cap > MAX_FANOUT {
            return Err(Error::refused(
                "fan-out-cap",
                format!("the cap is 1 to {MAX_FANOUT}, not {}", f.cap),
            ));
        }
    }
    Ok(())
}
