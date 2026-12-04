//! Bulk jobs and the archive tier on SQLite (D-8712, D-8713): the conformance cases on a file, and a
//! bulk load whose process is stopped or killed and then resumed.
//!
//! The crash cases run this test binary again as a child (`bulk_child`, ignored unless the
//! parent names its file): the child runs the job and exits at a point, or is killed by the parent
//! while it commits. The parent then reopens the file and resumes. `STRATA_BULK_RECORDS` sets the
//! size of the load: 2,000 records by default, which is what the test suite runs. A million-record
//! crash run happens only when `STRATA_BULK_RECORDS=1000000` is set by hand.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_storage_api::bulk::{self, BatchSpec, BulkJob, BulkKind, BulkSource, Phase, Point};
use strata_storage_api::{conformance, execute, Store};
use strata_storage_sqlite::{default_tenants_dir, SqliteStore};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn fresh_path(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let path = dir.join(format!(
        "{name}-{}-{}.db",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    let _ = std::fs::remove_dir_all(default_tenants_dir(&path));
    path
}

fn memory() -> Box<dyn Store> {
    Box::new(SqliteStore::open_in_memory(Timestamp(1)).unwrap())
}

/// The bulk cases on SQLite files: a job stopped at every point resumes, a batch is whole, and a
/// withdrawn index answers from the records.
// Verifies: SCL-040
#[test]
fn sqlite_runs_bulk_jobs() {
    conformance::bulk_load_resumes_after_a_stop_at_every_point(&|| {
        Box::new(SqliteStore::open(&fresh_path("bulk"), Timestamp(1)).unwrap()) as Box<dyn Store>
    });
    conformance::a_batch_is_committed_whole_or_not_at_all(memory().as_ref());
    conformance::a_withdrawn_index_answers_from_the_records(memory().as_ref());
    conformance::bulk_jobs_keep_maintained_summaries(&|| {
        Box::new(SqliteStore::open(&fresh_path("bulk-summaries"), Timestamp(1)).unwrap())
            as Box<dyn Store>
    });
}

/// The archive cases on SQLite, and through the resident store, whose cached records must not
/// outlive a move.
// Verifies: SCL-043
#[test]
fn sqlite_keeps_archived_records_out_of_synchronous_reads() {
    conformance::archived_records_leave_every_synchronous_read(memory().as_ref());
    let inner = std::sync::Arc::new(SqliteStore::open_in_memory(Timestamp(1)).unwrap());
    let resident = strata_storage_api::ResidentStore::new(inner, 1 << 22);
    conformance::archived_records_leave_every_synchronous_read(&resident);
}

// Verifies: SCL-044
#[test]
fn sqlite_erases_and_expires_archived_records() {
    conformance::erasure_reaches_archived_records(memory().as_ref());
    conformance::the_archive_follows_retention(memory().as_ref());
}

// ---------------------------------------------------------------------------------------------
// A bulk load across a crash of its process
// ---------------------------------------------------------------------------------------------

const JOB: &str = "readings";

fn owner() -> Principal {
    Principal::User(principal_id("t:owner"))
}

fn records() -> u64 {
    std::env::var("STRATA_BULK_RECORDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(2_000)
}

/// One batch per 1000 records at scale, ten batches below it.
fn bound(total: u64) -> u32 {
    (total / 10).clamp(1, 1_000) as u32
}

/// Reading `i`: a sensor of eight, a value and a time. `seq` is unique to the reading, so a
/// reading created twice is seen.
struct Readings(u64);

impl BulkSource for Readings {
    fn total(&self) -> u64 {
        self.0
    }

    fn items(&self, start: u64, count: u32) -> Vec<Intent> {
        (start..start + u64::from(count))
            .map(|i| Intent::CreateRecord {
                object: object("reading"),
                fields: BTreeMap::from([
                    (field("seq"), Value::Int(i as i64)),
                    (field("sensor"), text(&format!("s{}", i % 8))),
                    (field("at"), Value::Time(i as i64 * 1_000)),
                ]),
            })
            .collect()
    }
}

fn job<'a>(
    store: &'a dyn Store,
    total: u64,
    hook: Option<&'a dyn Fn(Point) -> bool>,
) -> BulkJob<'a> {
    BulkJob {
        store,
        id: JOB.into(),
        spec: BatchSpec {
            kind: BulkKind::Load,
            object: object("reading"),
            bound: bound(total),
        },
        ctx: ctx("t", owner(), 1_000_000),
        maintained: bulk::standard_maintained(),
        hook,
    }
}

/// A tenant with the reading type (no unique field) and a query by sensor ordered by time, so the
/// type has a pair index as well as the record index.
fn setup(path: &Path) {
    let store = SqliteStore::open(path, Timestamp(1)).unwrap();
    execute(
        &store,
        &Intent::CreateTenant {
            name: "t".into(),
            owner: principal_id("t:owner"),
        },
        &ctx("t", Principal::System, 10),
    )
    .unwrap();
    let field_of = |name: &str, ty| SchemaChange::DefineField {
        object: object("reading"),
        field: field_def(name, ty, true),
    };
    execute(
        &store,
        &Intent::ChangeSchema {
            changes: vec![
                SchemaChange::DefineObject {
                    id: object("reading"),
                    label: "Reading".into(),
                },
                field_of("seq", FieldType::Int),
                field_of("sensor", FieldType::Str),
                field_of("at", FieldType::Time),
                SchemaChange::DefineQuery(QueryDef {
                    id: QueryId::new("by_sensor").unwrap(),
                    object: object("reading"),
                    filter: Some(eq(var(Scope::Record, "sensor"), Expr::Param("s".into()))),
                    params: ["s".to_string()].into(),
                    order: vec![OrderKey {
                        field: "at".into(),
                        descending: true,
                    }],
                    limit: None,
                    aggregates: None,
                    declared_fields: None,
                    tree: None,
                }),
            ],
            expected_version: None,
            existing: ExistingData::Reject,
        },
        &ctx("t", owner(), 20),
    )
    .unwrap();
}

/// The child: runs the job on the file the parent names and stops the process where it says,
/// printing each committed batch.
#[test]
#[ignore = "run by bulk_loads_resume_after_the_process_dies"]
fn bulk_child() {
    let Ok(path) = std::env::var("STRATA_BULK_FILE") else {
        return;
    };
    let stop_at = std::env::var("STRATA_BULK_EXIT").unwrap_or_default();
    let store = SqliteStore::open(Path::new(&path), Timestamp(1)).unwrap();
    let hook = |point: Point| {
        if let Point::AfterCommit(n) = point {
            println!("committed {n}");
        }
        if format!("{point:?}") == stop_at {
            std::process::exit(3);
        }
        true
    };
    let total = records();
    job(&store, total, Some(&hook))
        .run(&Readings(total))
        .unwrap();
    println!("done");
}

enum Death {
    /// The child exits at this point.
    Exit(Point),
    /// The parent kills the child as soon as it has seen this batch committed, while it works on
    /// the next one.
    KillAfter(u64),
}

/// The `seq` of every reading in the file, read a page at a time.
fn seqs(store: &dyn Store) -> Vec<i64> {
    let tenant = tenant_id("t");
    let mut out = Vec::new();
    let mut after = None;
    loop {
        let state = store
            .load(
                &tenant,
                &[StateNeed::PageOf {
                    object: object("reading"),
                    after,
                    limit: 5_000,
                }],
            )
            .unwrap();
        let page: Vec<_> = state
            .tenant
            .unwrap()
            .records_of(&object("reading"))
            .cloned()
            .collect();
        for record in &page {
            match record.get(&field("seq")) {
                Value::Int(n) => out.push(*n),
                other => panic!("a reading without seq: {other:?}"),
            }
        }
        match page.last() {
            Some(last) if page.len() == 5_000 => after = Some(last.id),
            _ => return out,
        }
    }
}

/// A bulk load whose process exits before and after a commit, after withdrawing the index and
/// after rebuilding it, or is killed in the middle of a batch, resumes from its last committed
/// batch: every reading is created exactly once, and the indexes are ready and right at the end.
/// 2,000 readings unless `STRATA_BULK_RECORDS` says otherwise.
// Verifies: SCL-040
#[test]
fn bulk_loads_resume_after_the_process_dies() {
    let total = records();
    let batches = total.div_ceil(u64::from(bound(total)));
    let deaths = [
        Death::Exit(Point::Withdrawn),
        Death::Exit(Point::BeforeCommit(3)),
        Death::Exit(Point::AfterCommit(3)),
        Death::Exit(Point::AfterCommit(batches - 1)),
        Death::Exit(Point::Rebuilt(0)),
        Death::KillAfter(1),
        Death::KillAfter(batches / 2),
    ];
    let exe = std::env::current_exe().unwrap();
    for death in deaths {
        let path = fresh_path("bulk-crash");
        setup(&path);
        let started = Instant::now();
        let mut child = Command::new(&exe)
            .args([
                "tiers::bulk_child",
                "--exact",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("STRATA_BULK_FILE", &path)
            .env(
                "STRATA_BULK_EXIT",
                match &death {
                    Death::Exit(point) => format!("{point:?}"),
                    Death::KillAfter(_) => String::new(),
                },
            )
            .env("STRATA_BULK_RECORDS", total.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut committed_before_death = None;
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        for line in lines {
            let line = line.unwrap();
            if let Some(n) = line.strip_prefix("committed ") {
                let n: u64 = n.trim().parse().unwrap();
                committed_before_death = Some(n);
                if matches!(death, Death::KillAfter(k) if k == n) {
                    child.kill().unwrap();
                    break;
                }
            }
        }
        let status = child.wait().unwrap();
        assert!(!status.success(), "the child died before the end");
        let died = started.elapsed();

        let store = SqliteStore::open(&path, Timestamp(1)).unwrap();
        let tenant = tenant_id("t");
        let found = store
            .segment_subject_count(&tenant, &object("reading"))
            .unwrap();
        // A batch is whole or absent: what the crash left is a whole number of batches.
        assert!(
            found % u64::from(bound(total)) == 0 || found == total,
            "{found} readings after the crash"
        );
        let resumed_at = Instant::now();
        let done = job(&store, total, None).run(&Readings(total)).unwrap();
        let resumed = resumed_at.elapsed();
        assert_eq!(done.phase, Phase::Done);
        assert_eq!(done.done, total);
        let mut seen = seqs(&store);
        assert_eq!(seen.len() as u64, total, "each reading exactly once");
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len() as u64, total, "no reading twice");
        assert!(store.index_withdrawn(&tenant).unwrap().is_empty());
        // The rebuilt indexes answer: readings of one sensor by the record index, and the newest
        // of it by the pair index.
        let by_sensor = store
            .load(
                &tenant,
                &[StateNeed::ByField {
                    object: object("reading"),
                    field: field("sensor"),
                    value: text("s3"),
                }],
            )
            .unwrap();
        let expected = (0..total).filter(|i| i % 8 == 3).count();
        assert_eq!(
            by_sensor
                .tenant
                .unwrap()
                .records_of(&object("reading"))
                .count(),
            expected
        );
        let newest = store
            .load(
                &tenant,
                &[StateNeed::PairPage {
                    object: object("reading"),
                    field: field("sensor"),
                    value: text("s3"),
                    order: "at".into(),
                    descending: true,
                    after: None,
                    limit: 1,
                }],
            )
            .unwrap();
        let top: Vec<_> = newest
            .tenant
            .unwrap()
            .records_of(&object("reading"))
            .map(|r| r.get(&field("seq")).clone())
            .collect();
        let last = (0..total).filter(|i| i % 8 == 3).max().unwrap() as i64;
        assert_eq!(top, vec![Value::Int(last)]);
        eprintln!(
            "bulk {total} records in {batches} batches: died at {} after {:.1}s with {found} \
             readings and batch {committed_before_death:?} committed; resumed {} batches found \
             committed, finished in {:.1}s",
            match death {
                Death::Exit(point) => format!("{point:?}"),
                Death::KillAfter(n) => format!("a kill after batch {n}"),
            },
            died.as_secs_f64(),
            done.skipped,
            resumed.as_secs_f64(),
        );
        drop(store);
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
        let _ = std::fs::remove_dir_all(default_tenants_dir(&path));
    }
}

/// A job resumed by another principal commits each batch once, and a job that stops for good
/// rebuilds the index it withdrew.
// Verifies: SCL-040
#[test]
fn sqlite_resumes_a_job_run_by_another_principal() {
    conformance::a_job_resumed_by_another_principal_commits_each_batch_once(&|| {
        Box::new(SqliteStore::open(&fresh_path("handover"), Timestamp(1)).unwrap())
            as Box<dyn Store>
    });
    conformance::a_stopped_job_restores_what_it_withdrew(&memory);
}

/// A schema change does not leave archived records out of erasure and retention.
// Verifies: SCL-044
#[test]
fn sqlite_keeps_archived_records_through_schema_changes() {
    conformance::schema_changes_do_not_strand_archived_records(memory().as_ref());
}
