//! Typed projections: exact in-commit answers, lag-bounded fed answers, builds beside the one in
//! service switched by a ready commit, and builds interrupted by crashes, restores and schema
//! changes.

use crate::common::*;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::projection::{BuildProgress, BuildStatus, ProjectionQuery};
use strata_projections::typed::{Cell, Row};
use strata_projections::{Mode, ProjectionDb};
use strata_storage_api::Store;

fn read_all(f: &Fixture, name: &str) -> (Vec<Row>, strata_projections::Stamp) {
    let mut q = ProjectionQuery {
        limit: 7,
        ..Default::default()
    };
    let mut rows = Vec::new();
    loop {
        let a = f.db.read(&f.store, name, &q, &SYS, f.now).expect("read");
        rows.extend(a.rows);
        match a.next {
            Some(c) => q.after = Some(c),
            None => return (rows, a.stamp),
        }
    }
}

fn head(f: &Fixture) -> strata_projections::Stamp {
    let l = f.store.load_at(&tenant(), &[]).expect("load");
    strata_projections::Stamp {
        nonce: l.generation.expect("gen").nonce,
        revision: l.state.tenant.expect("tenant").revision,
    }
}

/// Verifies: SCL-031
#[test]
fn an_in_commit_projection_equals_the_typed_mapping_after_every_commit() {
    let mut f = Fixture::new();
    let ada = f.person("Ada");
    f.ready("notes", "note", Mode::InCommit);
    let mut ids = Vec::new();
    for i in 0..40 {
        let author = if i % 3 == 0 { Some(ada) } else { None };
        ids.push(f.note(&format!("n{i}"), i * 7 % 11, author, Some(1_000 + i)));
        if i % 4 == 1 {
            f.update_rank(ids[ids.len() / 2], 100 + i);
        }
        if i % 9 == 8 {
            f.delete("note", ids.remove(0));
        }
        // After every commit the build in service holds exactly the typed mapping, stamped by
        // the store's generation nonce and revision.
        assert_eq!(f.db.rows("notes").expect("rows"), f.expected("note"));
        let b = f.db.active("notes").expect("active").expect("build");
        assert_eq!(b.stamp, head(&f));
        let (rows, stamp) = read_all(&f, "notes");
        assert_eq!(rows, f.expected("note"));
        assert_eq!(stamp, head(&f));
    }
}

#[test]
fn a_crash_between_the_store_commit_and_the_projection_is_caught_up_before_answering() {
    let mut f = Fixture::new();
    f.ready("notes", "note", Mode::InCommit);
    f.note("a", 1, None, None);
    // The store accepts two commits the projection never saw.
    let r = f.step_unapplied(editor(), new_note("b", "b"));
    f.step_unapplied(editor(), new_note("c", "c"));
    let before = f.db.active("notes").unwrap().unwrap();
    assert!(before.stamp.revision < r.revision);
    // The next commit's base is not the stamp: it is not applied over the gap.
    f.note("d", 4, None, None);
    let still = f.db.active("notes").unwrap().unwrap();
    assert_eq!(still.stamp, before.stamp);
    let (rows, stamp) = read_all(&f, "notes");
    assert_eq!(rows, f.expected("note"));
    assert_eq!(stamp, head(&f));
}

/// Verifies: SCL-032
#[test]
fn a_fed_projection_is_never_served_older_than_its_lag_bound() {
    let mut f = Fixture::new();
    f.note("a", 1, None, None);
    f.ready("fed", "note", Mode::Fed { lag_ms: 100 });
    let at_ready = head(&f);
    f.note("b", 2, None, None);
    // Within the bound the answer is the one it reflects, stamped so.
    let a =
        f.db.read(
            &f.store,
            "fed",
            &ProjectionQuery {
                limit: 50,
                ..Default::default()
            },
            &SYS,
            f.now,
        )
        .expect("within the bound");
    assert_eq!(a.stamp, at_ready);
    assert_eq!(a.rows.len(), 1);
    // Past the bound without a feed round: refused, never a stale answer.
    f.now += 1_000;
    let err =
        f.db.read(
            &f.store,
            "fed",
            &ProjectionQuery {
                limit: 50,
                ..Default::default()
            },
            &SYS,
            f.now,
        )
        .expect_err("past the bound");
    assert_eq!(err.code(), Some("projection-lagging"));
    // A feed round brings it to the head.
    f.db.feed_step(&f.store, "fed", f.now).expect("feed");
    let (rows, stamp) = read_all(&f, "fed");
    assert_eq!(stamp, head(&f));
    assert_eq!(rows, f.expected("note"));
}

/// Verifies: SCL-046
#[test]
fn a_projection_without_a_ready_commit_serves_nothing() {
    let mut f = Fixture::new();
    for i in 0..450 {
        f.note(&format!("n{i}"), i, None, None);
    }
    f.define("notes", "note", Mode::InCommit);
    let q = ProjectionQuery {
        limit: 10,
        ..Default::default()
    };
    assert_eq!(
        f.db.read(&f.store, "notes", &q, &SYS, f.now)
            .unwrap_err()
            .code(),
        Some("projection-not-ready")
    );
    f.db.begin_build(&f.store, "notes", f.now).unwrap();
    f.db.build_step(&f.store, "notes", 1, f.now).unwrap();
    assert_eq!(
        f.db.read(&f.store, "notes", &q, &SYS, f.now)
            .unwrap_err()
            .code(),
        Some("projection-not-ready")
    );
}

#[test]
fn a_new_build_runs_beside_the_old_and_a_ready_commit_switches_reads() {
    let mut f = Fixture::new();
    let ada = f.person("Ada");
    for i in 0..500 {
        f.note(&format!("n{i}"), i % 13, (i % 2 == 0).then_some(ada), None);
    }
    f.ready("notes", "note", Mode::InCommit);
    let old = f.db.active("notes").unwrap().unwrap().id;
    let q = ProjectionQuery {
        eq: Some(("author".into(), Cell::Int(ada.0 as i64))),
        order: Some(("rank".into(), true)),
        after: None,
        limit: 20,
    };
    let first = f.db.read(&f.store, "notes", &q, &SYS, f.now).unwrap();
    // A second build starts and copies part of the type; reads are still served by the old one
    // and answer the same (Readiness: a non-refused answer is unchanged).
    f.db.begin_build(&f.store, "notes", f.now).unwrap();
    f.db.build_step(&f.store, "notes", 1, f.now).unwrap();
    let during = f.db.read(&f.store, "notes", &q, &SYS, f.now).unwrap();
    assert_eq!(during, first);
    let p = f.db.build_to_ready(&f.store, "notes", f.now, 1000).unwrap();
    let BuildProgress::Ready { build, .. } = p else {
        panic!("{p:?}")
    };
    assert_ne!(build, old);
    let after = f.db.read(&f.store, "notes", &q, &SYS, f.now).unwrap();
    assert_eq!(after.rows, first.rows);
    assert_eq!(after.stamp, first.stamp);
    // A cursor of the retired build is refused, every time.
    let mut q2 = q.clone();
    q2.after = first.next.clone();
    for _ in 0..2 {
        let e = f.db.read(&f.store, "notes", &q2, &SYS, f.now).unwrap_err();
        assert_eq!(e.code(), Some("stale-cursor"));
    }
    assert_eq!(f.db.build(old).unwrap().status, BuildStatus::Retired);
    // The ordered pages of the new build concatenate to the whole ordered selection.
    let mut q3 = q.clone();
    let mut got = Vec::new();
    loop {
        let a = f.db.read(&f.store, "notes", &q3, &SYS, f.now).unwrap();
        got.extend(a.rows);
        match a.next {
            Some(c) => q3.after = Some(c),
            None => break,
        }
    }
    let mut want: Vec<Row> = f
        .expected("note")
        .into_iter()
        .filter(|r| r[f.shape_pos("author")] == Cell::Int(ada.0 as i64))
        .collect();
    let rank = f.shape_pos("rank");
    want.sort_by(|a, b| b[rank].cmp(&a[rank]).then(a[0].cmp(&b[0])));
    assert_eq!(got, want);
}

impl Fixture {
    fn shape_pos(&self, field_name: &str) -> usize {
        let s = strata_projections::typed::Shape::of(&self.state().schema.objects[&object("note")]);
        s.position(field_name).unwrap()
    }
}

/// Verifies: SCL-053
#[test]
fn a_build_interrupted_by_a_crash_resumes_from_its_position_and_is_whole() {
    let dir = std::env::temp_dir().join(format!("strata-proj-crash-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("alpha.db");
    let _ = std::fs::remove_file(&path);
    let mut f = Fixture::with_db(ProjectionDb::open(&path, tenant()).unwrap());
    let mut ids = Vec::new();
    for i in 0..1_100 {
        ids.push(f.note(&format!("n{i}"), i, None, None));
    }
    f.define("notes", "note", Mode::InCommit);
    f.db.begin_build(&f.store, "notes", f.now).unwrap();
    f.db.build_step(&f.store, "notes", 2, f.now).unwrap();
    let pos = f.db.building("notes").unwrap().unwrap().position;
    assert_eq!(pos, Some(ids[399].0));
    // Writes land between the pages, on both sides of the position.
    f.update_rank(ids[3], -5);
    f.update_rank(ids[900], -6);
    f.delete("note", ids[10]);
    f.delete("note", ids[1000]);
    f.note("late", 77, None, None);
    // Crash: the projection database is dropped mid-build and opened again.
    let crate::common::Fixture { store, db, now } = f;
    drop(db);
    let db = ProjectionDb::open(&path, tenant()).unwrap();
    let f = Fixture { store, db, now };
    let b = f.db.building("notes").unwrap().expect("the build survived");
    assert_eq!(b.position, pos);
    assert_eq!(b.pages, 2);
    let p = f.db.build_to_ready(&f.store, "notes", f.now, 1000).unwrap();
    assert!(matches!(p, BuildProgress::Ready { .. }), "{p:?}");
    // Six more pages from the recorded position, not eight from the start.
    let b = f.db.active("notes").unwrap().unwrap();
    assert_eq!(b.pages, 6);
    assert_eq!(f.db.rows("notes").unwrap(), f.expected("note"));
    drop(f);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Verifies: SCL-053
#[test]
fn a_build_across_a_restore_is_abandoned_and_a_ready_one_goes_stale() {
    let mut f = Fixture::new();
    for i in 0..450 {
        f.note(&format!("n{i}"), i, None, None);
    }
    let snap = f
        .store
        .create_snapshot(&tenant(), "before", Timestamp(f.now))
        .unwrap();
    f.note("after", 1, None, None);
    f.ready("ready", "note", Mode::InCommit);
    f.define("notes", "note", Mode::InCommit);
    f.db.begin_build(&f.store, "notes", f.now).unwrap();
    f.db.build_step(&f.store, "notes", 1, f.now).unwrap();
    let g = f.store.generation(&tenant()).unwrap();
    f.store
        .restore_snapshot(&tenant(), snap.id, g.as_ref())
        .unwrap();
    let p = f.db.build_step(&f.store, "notes", 1, f.now).unwrap();
    assert_eq!(
        p,
        BuildProgress::Abandoned {
            reason: "restored".into()
        }
    );
    let q = ProjectionQuery {
        limit: 5,
        ..Default::default()
    };
    let e = f.db.read(&f.store, "ready", &q, &SYS, f.now).unwrap_err();
    assert_eq!(e.code(), Some("projection-stale"));
    // A new build reaches ready on the restored history.
    f.db.begin_build(&f.store, "ready", f.now).unwrap();
    f.db.build_to_ready(&f.store, "ready", f.now, 100).unwrap();
    assert_eq!(f.db.rows("ready").unwrap(), f.expected("note"));
}

/// Verifies: SCL-054
#[test]
fn a_schema_change_abandons_an_unfinished_build() {
    let mut f = Fixture::new();
    for i in 0..450 {
        f.note(&format!("n{i}"), i, None, None);
    }
    f.ready("ready", "note", Mode::InCommit);
    f.define("notes", "note", Mode::InCommit);
    f.db.begin_build(&f.store, "notes", f.now).unwrap();
    f.db.build_step(&f.store, "notes", 1, f.now).unwrap();
    f.step_as(
        owner(),
        Intent::ChangeSchema {
            changes: vec![SchemaChange::DefineField {
                object: object("note"),
                field: field_def("mood", FieldType::Str, false),
            }],
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    let p = f.db.build_step(&f.store, "notes", 1, f.now).unwrap();
    assert_eq!(
        p,
        BuildProgress::Abandoned {
            reason: "schema-changed".into()
        }
    );
    let q = ProjectionQuery {
        limit: 5,
        ..Default::default()
    };
    assert_eq!(
        f.db.read(&f.store, "ready", &q, &SYS, f.now)
            .unwrap_err()
            .code(),
        Some("projection-stale")
    );
}

/// Verifies: SCL-033
#[test]
fn a_build_under_a_bounded_write_rate_reaches_its_ready_commit_in_bounded_steps() {
    // T = 200 records per step, R = 50 writes between steps: the bound is N/(T-R) steps plus a
    // constant for the catch-up rounds and the ready commit.
    let mut f = Fixture::new();
    let n = 1_500;
    for i in 0..n {
        f.note(&format!("n{i}"), i, None, None);
    }
    f.define("notes", "note", Mode::InCommit);
    f.db.begin_build(&f.store, "notes", f.now).unwrap();
    let (t, r) = (200i64, 50i64);
    let bound = (n + (t - r) - 1) / (t - r) + 3;
    let mut steps = 0;
    let mut k = 0;
    loop {
        steps += 1;
        let p = f.db.build_step(&f.store, "notes", 1, f.now).unwrap();
        if matches!(p, BuildProgress::Ready { .. }) {
            break;
        }
        assert!(steps <= bound, "{steps} steps, bound {bound}: {p:?}");
        for _ in 0..r {
            k += 1;
            f.note(&format!("w{k}"), k, None, None);
        }
    }
    assert!(steps <= bound);
    let (rows, _) = read_all(&f, "notes");
    assert_eq!(rows, f.expected("note"));
}

#[test]
fn an_index_of_more_fields_than_the_pair_is_refused_until_composites_land() {
    let f = Fixture::new();
    let e =
        f.db.define(&strata_projections::ProjectionDef {
            name: "wide".into(),
            object: object("note"),
            mode: Mode::InCommit,
            indexes: vec![strata_projections::projection::IndexSpec {
                fields: vec!["author".into(), "status".into(), "rank".into()],
            }],
        })
        .unwrap_err();
    assert_eq!(e.code(), Some("index-too-wide"));
}

/// Verifies: SCL-032
#[test]
fn a_fed_projection_within_its_lag_refuses_after_a_restore_or_a_shape_change() {
    let mut f = Fixture::new();
    f.note("a", 1, None, None);
    let snap = f
        .store
        .create_snapshot(&tenant(), "s", Timestamp(f.now))
        .unwrap();
    f.note("b", 2, None, None);
    f.ready("fed", "note", Mode::Fed { lag_ms: 100_000 });
    let q = ProjectionQuery {
        limit: 50,
        ..Default::default()
    };
    assert_eq!(
        f.db.read(&f.store, "fed", &q, &SYS, f.now)
            .unwrap()
            .rows
            .len(),
        2
    );
    let g = f.store.generation(&tenant()).unwrap();
    f.store
        .restore_snapshot(&tenant(), snap.id, g.as_ref())
        .unwrap();
    // Well inside the lag bound, but of an abandoned history.
    let e = f.db.read(&f.store, "fed", &q, &SYS, f.now).unwrap_err();
    assert_eq!(e.code(), Some("projection-stale"));

    let mut f = Fixture::new();
    f.note("a", 1, None, None);
    f.ready("fed", "note", Mode::Fed { lag_ms: 100_000 });
    f.step_as(
        owner(),
        Intent::ChangeSchema {
            changes: vec![SchemaChange::DefineField {
                object: object("note"),
                field: field_def("mood", FieldType::Str, false),
            }],
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    let e = f.db.read(&f.store, "fed", &q, &SYS, f.now).unwrap_err();
    assert_eq!(e.code(), Some("projection-stale"));
}

/// Verifies: SCL-031
#[test]
fn a_commit_larger_than_a_catch_up_round_is_never_served_part_applied() {
    let mut f = Fixture::new();
    f.note("a", 1, None, None);
    f.ready("notes", "note", Mode::InCommit);
    f.ready("fed", "note", Mode::Fed { lag_ms: 100_000 });
    let before = f.db.active("notes").unwrap().unwrap().stamp;
    // One commit of 1,500 events, which the projections do not see in the commit path.
    bulk_notes_with(&mut f, 1_500, 1_500, false);
    for name in ["notes", "fed"] {
        let b = f.db.catch_up_round(&f.store, name, f.now).unwrap();
        assert!(!b.whole, "{name}: 1,000 of 1,500 events applied");
        assert_eq!(
            b.stamp, before,
            "{name}: the stamp stays at the last whole commit"
        );
    }
    let q = ProjectionQuery {
        limit: 200,
        ..Default::default()
    };
    // The fed build answers nothing part way through a commit, even inside its lag bound.
    let e = f.db.read(&f.store, "fed", &q, &SYS, f.now).unwrap_err();
    assert_eq!(e.code(), Some("projection-behind"));
    // The in-commit build catches up the rest before it answers, at the head.
    let (rows, stamp) = read_all(&f, "notes");
    assert_eq!(rows, f.expected("note"));
    assert_eq!(stamp, head(&f));
    let b = f.db.catch_up_round(&f.store, "fed", f.now).unwrap();
    assert!(b.whole);
    assert_eq!(b.stamp, head(&f));
    assert_eq!(f.db.rows("fed").unwrap(), f.expected("note"));
}

/// Verifies: SCL-008
#[test]
fn a_reader_receives_only_the_rows_and_fields_the_kernel_shows_it() {
    let mut f = viewer_fixture();
    for i in 0..12 {
        f.note(&format!("n{i}"), i, None, None);
    }
    f.ready("notes", "note", Mode::InCommit);
    let viewer = user(&format!("{T}:viewer1"));
    let q = ProjectionQuery {
        limit: 200,
        ..Default::default()
    };
    let a = f.db.read(&f.store, "notes", &q, &viewer, f.now).unwrap();
    let rank = f.shape_pos("rank");
    let secret = f.shape_pos("secret");
    let ranks: Vec<Cell> = a.rows.iter().map(|r| r[rank].clone()).collect();
    assert_eq!(ranks, (5..12).map(Cell::Int).collect::<Vec<_>>());
    assert!(a.rows.iter().all(|r| r[secret] == Cell::Null));
    let all = f.db.read(&f.store, "notes", &q, &SYS, f.now).unwrap();
    assert_eq!(all.rows.len(), 12);
    assert!(all.rows.iter().all(|r| r[secret] != Cell::Null));
    // Filtering on the ruled field would tell the viewer about it.
    let by_secret = ProjectionQuery {
        eq: Some(("secret".into(), Cell::Text("s3".into()))),
        ..q.clone()
    };
    let e =
        f.db.read(&f.store, "notes", &by_secret, &viewer, f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("field-not-filterable"));
}
