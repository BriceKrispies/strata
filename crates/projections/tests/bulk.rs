//! A bulk job over a type with a projection (D-8712 with D-8709): the job withdraws the
//! projection, so reads refuse while its batches run, and its last step builds it again, after
//! which it holds every record the job created.

use crate::common::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::projection::ProjectionQuery;
use strata_projections::{Mode, ProjectionDb, ProjectionDef};
use strata_storage_api::bulk::{BatchSpec, BulkJob, BulkKind, Phase, Point};
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::Store;

fn rows(db: &Mutex<ProjectionDb>, store: &dyn Store) -> Result<usize, String> {
    let db = db.lock().unwrap();
    let mut q = ProjectionQuery {
        limit: 50,
        ..Default::default()
    };
    let mut n = 0;
    loop {
        let a = db
            .read(store, "notes", &q, &Principal::System, 20_000)
            .map_err(|e| e.code().unwrap_or("error").to_string())?;
        n += a.rows.len();
        match a.next {
            Some(c) => q.after = Some(c),
            None => return Ok(n),
        }
    }
}

/// Verifies: SCL-040, SCL-031
#[test]
fn a_bulk_job_withdraws_and_rebuilds_the_projections_of_its_type() {
    let store = MemoryStore::new();
    let db = ProjectionDb::in_memory(tenant()).unwrap();
    let mut now = 10_000;
    setup_tenant(&store, &db, &mut now);
    db.define(&ProjectionDef {
        name: "notes".into(),
        object: object("note"),
        mode: Mode::InCommit,
        indexes: Vec::new(),
    })
    .unwrap();
    db.begin_build(&store, "notes", now).unwrap();
    db.build_to_ready(&store, "notes", now, 1_000).unwrap();
    let db = Arc::new(Mutex::new(db));
    assert_eq!(rows(&db, &store), Ok(0));

    let items: Vec<Intent> = (0..12)
        .map(|i| Intent::CreateRecord {
            object: object("note"),
            fields: BTreeMap::from([
                (field("title"), text(&format!("bulk {i}"))),
                (field("slug"), text(&format!("bulk-{i}"))),
                (field("rank"), Value::Int(i)),
            ]),
        })
        .collect();
    let job = |hook| notes_job(&store, &db, hook);
    let stop = |at: Point| at != Point::AfterCommit(0);
    job(Some(&stop)).run(&items).expect_err("stopped");
    assert_eq!(
        rows(&db, &store),
        Err("projection-stale".to_string()),
        "a withdrawn projection refuses reads while the job runs"
    );
    let done = job(None).run(&items).expect("the job ends");
    assert_eq!(done.phase, Phase::Done);
    assert!(done.rebuilt.iter().any(|n| n == "projections"), "{done:?}");
    assert_eq!(
        rows(&db, &store),
        Ok(12),
        "the rebuilt projection holds every note"
    );
}

fn notes_job<'a>(
    store: &'a dyn Store,
    db: &Arc<Mutex<ProjectionDb>>,
    hook: Option<&'a dyn Fn(Point) -> bool>,
) -> BulkJob<'a> {
    BulkJob {
        store,
        id: "notes".into(),
        spec: BatchSpec {
            kind: BulkKind::Load,
            object: object("note"),
            bound: 5,
        },
        ctx: ctx(T, editor(), 30_000),
        maintained: strata_projections::bulk::maintained(db.clone()),
        hook,
    }
}
