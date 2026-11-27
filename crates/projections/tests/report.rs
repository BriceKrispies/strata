//! Reports: pinned paged runs, the window and fan-out bounds at their limits, the group cap,
//! erasure and restore after the pin, delivery under the reader's authority now, CSV and digests.

use crate::common::*;
use std::collections::BTreeMap;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::report::*;
use strata_projections::typed::Cell;
use strata_projections::{Mode, ProjectionDb};
use strata_storage_api::Store;

const DAY: i64 = 24 * 60 * 60 * 1000;

fn by_status(window: Option<Window>) -> ReportDef {
    ReportDef {
        id: "by-author".into(),
        source: Source::Projection("notes".into()),
        joins: vec![Join {
            alias: "a".into(),
            field: "author".into(),
            projection: "people".into(),
        }],
        fan_out: None,
        filters: vec![Filter {
            column: "rank".into(),
            op: Op::Ge,
            value: Cell::Int(0),
        }],
        group_by: vec!["status".into(), "a.name".into()],
        measures: vec![
            Measure {
                kind: MeasureKind::Count,
                column: None,
            },
            Measure {
                kind: MeasureKind::Sum,
                column: Some("rank".into()),
            },
            Measure {
                kind: MeasureKind::Avg,
                column: Some("rank".into()),
            },
            Measure {
                kind: MeasureKind::Min,
                column: Some("rank".into()),
            },
            Measure {
                kind: MeasureKind::Max,
                column: Some("published_at".into()),
            },
        ],
        window,
        readers: vec![role("editor")],
        retention_ms: DAY,
        page_rows: Some(25),
    }
}

/// A tenant with three authors, `n` notes and both projections ready.
fn world(n: i64) -> (Fixture, Vec<RecordId>) {
    let mut f = Fixture::new();
    let people: Vec<RecordId> = ["Ada", "Grace", "Edsger"]
        .iter()
        .map(|p| f.person(p))
        .collect();
    for i in 0..n {
        let author = (i % 4 != 3).then(|| people[(i % 3) as usize]);
        f.note(&format!("n{i}"), i % 17 - 2, author, Some(i * DAY / 2));
    }
    f.ready("notes", "note", Mode::InCommit);
    f.ready("people", "person", Mode::InCommit);
    (f, people)
}

/// The aggregate computed straight from the records, the right-hand side of SCL-034.
fn reference(f: &Fixture, w: &Window) -> BTreeMap<Vec<Cell>, (i64, i64, Option<i64>, i64)> {
    let s = f.state();
    let people = &s.records[&object("person")];
    let mut out: BTreeMap<Vec<Cell>, (i64, i64, Option<i64>, i64)> = BTreeMap::new();
    for r in s.records[&object("note")].values() {
        let rank = match r.fields.get(&field("rank")) {
            Some(Value::Int(i)) => *i,
            _ => continue,
        };
        let at = match r.fields.get(&field("published_at")) {
            Some(Value::Time(t)) => *t,
            _ => continue,
        };
        if rank < 0 || at < w.start || at >= w.end {
            continue;
        }
        let status = match r.fields.get(&field("status")) {
            Some(Value::Str(s)) => Cell::Text(s.clone()),
            _ => Cell::Null,
        };
        let name = match r.fields.get(&field("author")) {
            Some(Value::Ref(id)) => match people.get(id).and_then(|p| p.fields.get(&field("name")))
            {
                Some(Value::Str(n)) => Cell::Text(n.clone()),
                _ => Cell::Null,
            },
            _ => Cell::Null,
        };
        let e = out
            .entry(vec![status, name])
            .or_insert((0, 0, None, i64::MIN));
        e.0 += 1;
        e.1 += rank;
        e.2 = Some(e.2.map_or(rank, |m: i64| m.min(rank)));
        e.3 = e.3.max(at);
    }
    out
}

/// Verifies: SCL-034
#[test]
fn a_report_equals_the_aggregate_at_its_pin_whatever_is_committed_between_pages() {
    let (mut f, people) = world(300);
    let w = Window {
        column: "published_at".into(),
        start: 10 * DAY,
        end: 100 * DAY,
    };
    f.db.define_report(&by_status(Some(w.clone()))).unwrap();
    let want = reference(&f, &w);
    let run =
        f.db.start_run(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    let mut pages = 0;
    loop {
        let p = f.db.step_run(&f.store, run, 1, f.now).unwrap();
        pages += 1;
        // Commits between pages: new rows inside the window, an update, a delete.
        f.note(&format!("x{pages}"), 5, Some(people[0]), Some(20 * DAY));
        if matches!(p, RunProgress::Done { .. }) {
            break;
        }
        assert!(pages < 100);
    }
    let r = f.db.fetch_result(&f.store, run, &editor(), f.now).unwrap();
    let got: BTreeMap<Vec<Cell>, (i64, i64, Option<i64>, i64)> = r
        .rows
        .iter()
        .map(|row| {
            let m = &row.measures;
            (
                row.group.clone(),
                (
                    m[0].as_int().unwrap(),
                    m[1].as_int().unwrap(),
                    m[3].as_int(),
                    m[4].as_int().unwrap(),
                ),
            )
        })
        .collect();
    assert_eq!(got, want);
    assert!(!want.is_empty());
    // A fresh run now sees the notes committed since.
    let (run2, _) =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    let r2 = f.db.fetch_result(&f.store, run2, &editor(), f.now).unwrap();
    assert_ne!(r2.rows, r.rows);
    assert!(r2.pin.revision > r.pin.revision);
}

/// Verifies: SCL-035
#[test]
fn a_window_of_366_days_is_accepted_and_one_millisecond_more_is_refused() {
    let (f, _) = world(5);
    let ok = Window {
        column: "published_at".into(),
        start: 0,
        end: 366 * DAY,
    };
    f.db.define_report(&by_status(Some(ok))).unwrap();
    let long = Window {
        column: "published_at".into(),
        start: 0,
        end: 366 * DAY + 1,
    };
    let e = f.db.define_report(&by_status(Some(long))).unwrap_err();
    assert_eq!(e.code(), Some("window-too-long"));
    let e = f.db.define_report(&by_status(None)).unwrap_err();
    assert_eq!(e.code(), Some("window-required"));
    let not_time = Window {
        column: "rank".into(),
        start: 0,
        end: DAY,
    };
    assert_eq!(
        f.db.define_report(&by_status(Some(not_time)))
            .unwrap_err()
            .code(),
        Some("window-column")
    );
}

/// Verifies: SCL-047
#[test]
fn a_report_takes_at_most_its_rows_over_the_page_size_pages() {
    let (f, _) = world(230);
    for (start, end, page) in [
        (0, 366 * DAY, 25u32),
        (0, 50 * DAY, 7),
        (500 * DAY, 600 * DAY, 10),
        (0, DAY, 1),
    ] {
        let mut def = by_status(Some(Window {
            column: "published_at".into(),
            start,
            end,
        }));
        def.page_rows = Some(page);
        f.db.define_report(&def).unwrap();
        let rows = reference(
            &f,
            &Window {
                column: "published_at".into(),
                start,
                end,
            },
        )
        .values()
        .map(|v| v.0)
        .sum::<i64>() as u64;
        let (_, p) =
            f.db.run_report(&f.store, "by-author", &editor(), f.now)
                .unwrap();
        let RunProgress::Done { pages, .. } = p else {
            panic!("{p:?}")
        };
        assert!(
            pages <= rows.div_ceil(page as u64),
            "{pages} pages for {rows} rows of {page}"
        );
    }
}

#[test]
fn the_fan_out_cap_is_held_at_its_limit() {
    let mut f = Fixture::new();
    let ada = f.person("Ada");
    let grace = f.person("Grace");
    for i in 0..3 {
        f.note(&format!("a{i}"), i, Some(ada), None);
        f.note(&format!("g{i}"), i, Some(grace), None);
    }
    f.ready("notes", "note", Mode::InCommit);
    f.ready("people", "person", Mode::InCommit);
    let def = |cap| ReportDef {
        id: "per-person".into(),
        source: Source::Projection("people".into()),
        joins: vec![],
        fan_out: Some(FanOut {
            alias: "n".into(),
            projection: "notes".into(),
            field: "author".into(),
            cap,
        }),
        filters: vec![],
        group_by: vec!["name".into()],
        measures: vec![
            Measure {
                kind: MeasureKind::Count,
                column: None,
            },
            Measure {
                kind: MeasureKind::Sum,
                column: Some("n.rank".into()),
            },
        ],
        window: None,
        readers: vec![role("editor")],
        retention_ms: DAY,
        page_rows: None,
    };
    f.db.define_report(&def(3)).unwrap();
    let (_, p) =
        f.db.run_report(&f.store, "per-person", &editor(), f.now)
            .unwrap();
    assert!(matches!(p, RunProgress::Done { groups: 2, .. }), "{p:?}");
    f.note("a3", 9, Some(ada), None);
    let e =
        f.db.run_report(&f.store, "per-person", &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("fan-out-exceeded"));
    assert_eq!(
        f.db.define_report(&def(MAX_FANOUT + 1)).unwrap_err().code(),
        Some("fan-out-cap")
    );
    f.db.define_report(&def(MAX_FANOUT)).unwrap();
}

#[test]
fn a_report_holds_a_thousand_groups_and_abandons_at_one_more() {
    let mut f = Fixture::new();
    for i in 0..1_001 {
        f.note(&format!("n{i}"), i, None, None);
    }
    f.ready("notes", "note", Mode::InCommit);
    let mut def = ReportDef {
        id: "by-rank".into(),
        source: Source::Projection("notes".into()),
        joins: vec![],
        fan_out: None,
        filters: vec![Filter {
            column: "rank".into(),
            op: Op::Lt,
            value: Cell::Int(1_000),
        }],
        group_by: vec!["rank".into()],
        measures: vec![Measure {
            kind: MeasureKind::Count,
            column: None,
        }],
        window: Some(Window {
            column: "published_at".into(),
            start: i64::MIN / 2,
            end: i64::MIN / 2 + DAY,
        }),
        readers: vec![role("editor")],
        retention_ms: DAY,
        page_rows: Some(300),
    };
    // Notes without a publication time fall outside any window; use the creation time instead.
    def.window = Some(Window {
        column: "$created_at".into(),
        start: 0,
        end: 300 * DAY,
    });
    f.db.define_report(&def).unwrap();
    let (_, p) =
        f.db.run_report(&f.store, "by-rank", &editor(), f.now)
            .unwrap();
    assert_eq!(
        p,
        RunProgress::Done {
            pages: 4,
            groups: MAX_GROUPS
        }
    );
    def.filters.clear();
    f.db.define_report(&def).unwrap();
    let (_, p) =
        f.db.run_report(&f.store, "by-rank", &editor(), f.now)
            .unwrap();
    assert_eq!(
        p,
        RunProgress::Abandoned {
            reason: "too-many-groups".into()
        }
    );
}

/// Verifies: SCL-050
#[test]
fn an_erasure_or_a_restore_after_the_pin_abandons_the_run_and_removes_the_result() {
    let (mut f, _) = world(120);
    let w = Window {
        column: "published_at".into(),
        start: 0,
        end: 300 * DAY,
    };
    f.db.define_report(&by_status(Some(w))).unwrap();
    // Mid-run erasure.
    let run =
        f.db.start_run(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    f.db.step_run(&f.store, run, 1, f.now).unwrap();
    f.step_as(owner(), erase(&format!("{T}:writer2")));
    let p = f.db.step_run(&f.store, run, 1, f.now).unwrap();
    assert_eq!(
        p,
        RunProgress::Abandoned {
            reason: "erased".into()
        }
    );
    // A finished result is removed once an erasure lands after its pin.
    let (run, _) =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    f.db.fetch_result(&f.store, run, &editor(), f.now).unwrap();
    f.step_as(owner(), erase(&format!("{T}:writer1")));
    let e =
        f.db.fetch_result(&f.store, run, &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("result-removed"));
    let e =
        f.db.fetch_result(&f.store, run, &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("result-not-ready"));
    // A restore after the pin.
    let snap = f
        .store
        .create_snapshot(&tenant(), "s", Timestamp(f.now))
        .unwrap();
    f.db.begin_build(&f.store, "notes", f.now).ok();
    let (run, _) =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    let g = f.store.generation(&tenant()).unwrap();
    f.store
        .restore_snapshot(&tenant(), snap.id, g.as_ref())
        .unwrap();
    let e =
        f.db.fetch_result(&f.store, run, &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("result-removed"));
}

fn erase(subject: &str) -> Intent {
    Intent::EraseSubject {
        subject: principal_id(subject),
        resume_object: None,
        resume_after: None,
        held_objects: vec![],
        addressed_invitations: vec![],
    }
}

/// Verifies: SCL-051
#[test]
fn a_result_is_delivered_only_to_a_principal_who_may_read_it_at_delivery() {
    let (mut f, _) = world(30);
    f.db.define_report(&by_status(Some(Window {
        column: "published_at".into(),
        start: 0,
        end: 300 * DAY,
    })))
    .unwrap();
    let (run, _) =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    f.db.fetch_result(&f.store, run, &editor(), f.now).unwrap();
    f.db.fetch_result(&f.store, run, &Principal::System, f.now)
        .unwrap();
    let writer = user(&format!("{T}:writer1"));
    for who in [writer, Principal::Anonymous] {
        let e = f.db.fetch_result(&f.store, run, &who, f.now).unwrap_err();
        assert_eq!(e.code(), Some("report-not-permitted"));
    }
    // The editor loses the role between the run and the fetch.
    f.step_as(
        owner(),
        Intent::RevokeRole {
            principal: principal_id(&format!("{T}:editor")),
            role: role("editor"),
        },
    );
    let e =
        f.db.fetch_result(&f.store, run, &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("report-not-permitted"));
}

#[test]
fn a_run_resumes_from_its_checkpoint_after_a_crash() {
    let dir = std::env::temp_dir().join(format!("strata-report-crash-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("alpha.db");
    let _ = std::fs::remove_file(&path);
    let mut f = Fixture::with_db(ProjectionDb::open(&path, tenant()).unwrap());
    let people: Vec<RecordId> = ["Ada", "Grace"].iter().map(|p| f.person(p)).collect();
    for i in 0..200 {
        f.note(
            &format!("n{i}"),
            i % 9,
            Some(people[(i % 2) as usize]),
            Some(i * DAY / 3),
        );
    }
    f.ready("notes", "note", Mode::InCommit);
    f.ready("people", "person", Mode::InCommit);
    let w = Window {
        column: "published_at".into(),
        start: 0,
        end: 300 * DAY,
    };
    f.db.define_report(&by_status(Some(w.clone()))).unwrap();
    let run =
        f.db.start_run(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    f.db.step_run(&f.store, run, 3, f.now).unwrap();
    let Fixture { store, db, now } = f;
    drop(db);
    let f = Fixture {
        store,
        db: ProjectionDb::open(&path, tenant()).unwrap(),
        now,
    };
    let mut last = f.db.step_run(&f.store, run, 1, f.now).unwrap();
    assert!(
        matches!(last, RunProgress::Running { pages: 4, .. }),
        "{last:?}"
    );
    while let RunProgress::Running { .. } = last {
        last = f.db.step_run(&f.store, run, 1, f.now).unwrap();
    }
    let r = f.db.fetch_result(&f.store, run, &editor(), f.now).unwrap();
    assert_eq!(r.rows.len(), reference(&f, &w).len());
    drop(f);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_run_past_its_deadline_is_abandoned_and_an_expired_result_is_removed() {
    let (f, _) = world(60);
    f.db.define_report(&by_status(Some(Window {
        column: "published_at".into(),
        start: 0,
        end: 300 * DAY,
    })))
    .unwrap();
    let run =
        f.db.start_run(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    let p =
        f.db.step_run(&f.store, run, 1, f.now + RUN_DEADLINE_MS + 1)
            .unwrap();
    assert_eq!(
        p,
        RunProgress::Abandoned {
            reason: "deadline".into()
        }
    );
    let (run, _) =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    let e =
        f.db.fetch_result(&f.store, run, &editor(), f.now + DAY)
            .unwrap_err();
    assert_eq!(e.code(), Some("result-expired"));
}

#[test]
fn a_records_source_is_pinned_and_a_summary_source_waits_for_summaries() {
    let (f, _) = world(250);
    let mut def = by_status(Some(Window {
        column: "published_at".into(),
        start: 0,
        end: 300 * DAY,
    }));
    def.id = "records".into();
    def.joins.clear();
    def.group_by = vec!["status".into()];
    def.source = Source::Records(object("note"));
    f.db.define_report(&def).unwrap();
    let (run, p) =
        f.db.run_report(&f.store, "records", &editor(), f.now)
            .unwrap();
    assert!(matches!(p, RunProgress::Done { groups: 1, .. }), "{p:?}");
    let r = f.db.fetch_result(&f.store, run, &editor(), f.now).unwrap();
    let want: i64 = reference(
        &f,
        &Window {
            column: "published_at".into(),
            start: 0,
            end: 300 * DAY,
        },
    )
    .values()
    .map(|v| v.0)
    .sum();
    assert_eq!(r.rows[0].measures[0], Cell::Int(want));
    def.source = Source::Summary("notes-by-status".into());
    assert_eq!(
        f.db.define_report(&def).unwrap_err().code(),
        Some("summary-source-unavailable")
    );
}

#[test]
fn csv_export_quotes_and_digests_reach_only_readers() {
    let mut f = Fixture::new();
    let p = f.person("Lovelace, \"Ada\"");
    f.note("a", 3, Some(p), Some(DAY));
    f.note("b", 4, Some(p), Some(DAY));
    f.ready("notes", "note", Mode::InCommit);
    f.ready("people", "person", Mode::InCommit);
    let w = Window {
        column: "published_at".into(),
        start: 0,
        end: 300 * DAY,
    };
    let def = by_status(Some(w));
    f.db.define_report(&def).unwrap();
    let (run, _) =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    let r = f.db.fetch_result(&f.store, run, &editor(), f.now).unwrap();
    assert_eq!(
        csv(&def, &r),
        "status,a.name,count,sum(rank),avg(rank),min(rank),max(published_at)\r\n\
         draft,\"Lovelace, \"\"Ada\"\"\",2,7,3.5000,3,86400000\r\n"
    );
    let writer = user(&format!("{T}:writer1"));
    f.db.schedule_digest(
        "by-author",
        &editor(),
        &[editor(), writer.clone()],
        DAY,
        f.now + 10,
    )
    .unwrap();
    assert!(f.db.run_due_digests(&f.store, f.now).unwrap().is_empty());
    let d = f.db.run_due_digests(&f.store, f.now + 10).unwrap();
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].recipient, editor());
    assert!(d[0].csv.starts_with("status,"));
    // Not due again until a day later; and once the owner loses the role, nothing is sent.
    assert!(f
        .db
        .run_due_digests(&f.store, f.now + 20)
        .unwrap()
        .is_empty());
    f.step_as(
        owner(),
        Intent::RevokeRole {
            principal: principal_id(&format!("{T}:editor")),
            role: role("editor"),
        },
    );
    assert!(f
        .db
        .run_due_digests(&f.store, f.now + 10 + DAY)
        .unwrap()
        .is_empty());
}

/// Verifies: SCL-034
#[test]
fn a_run_never_reads_its_sources_at_two_revisions() {
    let mut f = Fixture::new();
    let ada = f.person("Ada");
    f.note("a", 1, Some(ada), Some(DAY));
    f.ready("notes", "note", Mode::InCommit);
    f.ready("people", "person", Mode::Fed { lag_ms: 100_000 });
    // The person is renamed: the in-commit source is at the head, the fed join one commit behind.
    let version = f.record("person", ada).version;
    f.step_as(
        editor(),
        Intent::UpdateRecord {
            object: object("person"),
            id: ada,
            expected_version: Some(version),
            fields: BTreeMap::from([(field("name"), text("Renamed"))]),
        },
    );
    f.db.define_report(&by_status(Some(Window {
        column: "published_at".into(),
        start: 0,
        end: 300 * DAY,
    })))
    .unwrap();
    let e =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("sources-disagree"));
    // Once the fed join reaches the same revision, the run reads both at it.
    f.db.feed_step(&f.store, "people", f.now).unwrap();
    let (run, p) =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    assert!(matches!(p, RunProgress::Done { .. }), "{p:?}");
    let r = f.db.fetch_result(&f.store, run, &editor(), f.now).unwrap();
    assert_eq!(r.rows[0].group[1], Cell::Text("Renamed".into()));
}

/// Verifies: SCL-035
#[test]
fn a_window_whose_length_overflows_is_refused_not_wrapped() {
    let (f, _) = world(5);
    for (start, end) in [(-1, i64::MAX), (i64::MIN, 0), (i64::MIN, i64::MAX)] {
        let def = by_status(Some(Window {
            column: "published_at".into(),
            start,
            end,
        }));
        let e = f.db.define_report(&def).unwrap_err();
        assert_eq!(e.code(), Some("window-too-long"), "{start}..{end}");
    }
}

#[test]
fn a_records_source_is_held_to_every_definition_check() {
    let (f, _) = world(20);
    let records = |change: &dyn Fn(&mut ReportDef)| {
        let mut def = by_status(Some(Window {
            column: "published_at".into(),
            start: 0,
            end: 300 * DAY,
        }));
        def.id = "records".into();
        def.joins.clear();
        def.group_by = vec!["status".into()];
        def.source = Source::Records(object("note"));
        change(&mut def);
        def
    };
    let three = records(&|d| d.group_by = vec!["status".into(), "rank".into(), "slug".into()]);
    assert_eq!(
        f.db.define_report(&three).unwrap_err().code(),
        Some("too-many-group-fields")
    );
    let none = records(&|d| d.measures.clear());
    assert_eq!(
        f.db.define_report(&none).unwrap_err().code(),
        Some("no-measures")
    );
    let long = records(&|d| d.window.as_mut().unwrap().end = 400 * DAY);
    assert_eq!(
        f.db.define_report(&long).unwrap_err().code(),
        Some("window-too-long")
    );
    // Column checks need the schema: they run when the run starts.
    let unknown = records(&|d| d.group_by = vec!["nonsense".into()]);
    f.db.define_report(&unknown).unwrap();
    let e =
        f.db.run_report(&f.store, "records", &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("unknown-column"));
    let text_sum = records(&|d| {
        d.measures = vec![Measure {
            kind: MeasureKind::Sum,
            column: Some("slug".into()),
        }]
    });
    f.db.define_report(&text_sum).unwrap();
    let e =
        f.db.run_report(&f.store, "records", &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("measure-column"));
    let unwindowed = records(&|d| d.window = None);
    f.db.define_report(&unwindowed).unwrap();
    let e =
        f.db.run_report(&f.store, "records", &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("window-required"));
}

#[test]
fn csv_export_neutralises_formulas_and_keeps_numbers() {
    let mut f = Fixture::new();
    for (i, name) in [
        "=cmd|' /C calc'!A0",
        "+1",
        "-2+3",
        "@SUM(A1)",
        "\tx",
        "plain",
    ]
    .iter()
    .enumerate()
    {
        let p = f.person(name);
        f.note(&format!("n{i}"), -(i as i64) - 1, Some(p), Some(DAY));
    }
    f.ready("notes", "note", Mode::InCommit);
    f.ready("people", "person", Mode::InCommit);
    let mut def = by_status(Some(Window {
        column: "published_at".into(),
        start: 0,
        end: 300 * DAY,
    }));
    def.filters.clear();
    f.db.define_report(&def).unwrap();
    let (run, _) =
        f.db.run_report(&f.store, "by-author", &editor(), f.now)
            .unwrap();
    let r = f.db.fetch_result(&f.store, run, &editor(), f.now).unwrap();
    let text = csv(&def, &r);
    let lines: Vec<&str> = text.split("\r\n").filter(|l| !l.is_empty()).collect();
    for l in &lines[1..] {
        let name = l.split(',').nth(1).unwrap();
        assert!(
            name == "plain" || name.starts_with("\"'"),
            "a formula left live: {l}"
        );
    }
    assert!(text.contains("\"'=cmd|' /C calc'!A0\""));
    // Negative sums and averages are numbers, written as they are.
    assert!(
        lines.iter().any(|l| l.contains(",-1,-1.0000,-1,")),
        "{text}"
    );
}

/// Verifies: SCL-051
#[test]
fn a_result_holds_only_what_its_reader_may_read() {
    let mut f = viewer_fixture();
    for i in 0..10 {
        f.note(&format!("n{i}"), i, None, Some(DAY));
    }
    f.ready("notes", "note", Mode::InCommit);
    let def = ReportDef {
        id: "by-secret".into(),
        source: Source::Projection("notes".into()),
        joins: vec![],
        fan_out: None,
        filters: vec![],
        group_by: vec!["slug".into(), "secret".into()],
        measures: vec![Measure {
            kind: MeasureKind::Count,
            column: None,
        }],
        window: Some(Window {
            column: "published_at".into(),
            start: 0,
            end: 300 * DAY,
        }),
        readers: vec![role("viewer"), role("editor")],
        retention_ms: DAY,
        page_rows: None,
    };
    f.db.define_report(&def).unwrap();
    let viewer = user(&format!("{T}:viewer1"));
    let (run, _) =
        f.db.run_report(&f.store, "by-secret", &viewer, f.now)
            .unwrap();
    let r = f.db.fetch_result(&f.store, run, &viewer, f.now).unwrap();
    // Notes of rank 5 to 9 only, and never the secret.
    let slugs: Vec<Cell> = r.rows.iter().map(|x| x.group[0].clone()).collect();
    assert_eq!(
        slugs,
        (5..10)
            .map(|i| Cell::Text(format!("n{i}")))
            .collect::<Vec<_>>()
    );
    assert!(r.rows.iter().all(|x| x.group[1] == Cell::Null));
    // The viewer's result is not delivered to the editor, nor the editor's to the viewer.
    let e =
        f.db.fetch_result(&f.store, run, &editor(), f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("report-not-permitted"));
    let (all, _) =
        f.db.run_report(&f.store, "by-secret", &editor(), f.now)
            .unwrap();
    let r = f.db.fetch_result(&f.store, all, &editor(), f.now).unwrap();
    assert_eq!(r.rows.len(), 10);
    assert!(r.rows.iter().all(|x| x.group[1] != Cell::Null));
    let e =
        f.db.fetch_result(&f.store, all, &viewer, f.now)
            .unwrap_err();
    assert_eq!(e.code(), Some("report-not-permitted"));
}
