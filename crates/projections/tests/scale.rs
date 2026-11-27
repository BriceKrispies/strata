//! Scale: a report over a million projected rows completes in pages, and a build copies tens of
//! thousands of records page by page. Prints the numbers it measures.

use crate::common::*;
use std::collections::BTreeMap;
use std::time::Instant;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::projection::BuildProgress;
use strata_projections::report::*;
use strata_projections::typed::Cell;
use strata_projections::Mode;

const DAY: i64 = 24 * 60 * 60 * 1000;

fn rows() -> i64 {
    std::env::var("STRATA_REPORT_ROWS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1_000_000)
}

/// Paging alone at a million projected rows: they are written to the table, not committed. The
/// run through store commits below is the end-to-end case.
#[test]
fn a_report_over_a_million_rows_completes_in_pages() {
    let n = rows();
    let mut f = Fixture::new();
    let people: Vec<RecordId> = (0..20).map(|i| f.person(&format!("p{i}"))).collect();
    f.ready("people", "person", Mode::InCommit);
    f.ready("notes", "note", Mode::InCommit);
    // The rows are written into the projection's table directly: a million kernel commits would
    // measure the memory store, not the report. The store's stamp is unchanged, so the
    // projection serves them as it would a built table.
    let build = f.db.active("notes").unwrap().unwrap();
    let shape = build.shape.clone();
    let started = Instant::now();
    {
        let tx = f.db.connection().unchecked_transaction().unwrap();
        let cols: Vec<String> = (0..shape.width()).map(|p| shape.column_name(p)).collect();
        let marks: Vec<String> = (1..=cols.len()).map(|i| format!("?{i}")).collect();
        let mut st = tx
            .prepare(&format!(
                "INSERT INTO {} ({}) VALUES ({})",
                build.table(),
                cols.join(","),
                marks.join(",")
            ))
            .unwrap();
        for i in 0..n {
            let rec = Record {
                id: RecordId(1_000_000 + i as u64),
                object: object("note"),
                version: 1,
                created_by: None,
                created_at: Timestamp(i),
                updated_at: Timestamp(i),
                fields: BTreeMap::from([
                    (field("title"), text("t")),
                    (field("slug"), Value::Str(format!("s{i}"))),
                    (field("rank"), Value::Int(i % 1000 - 10)),
                    (
                        field("status"),
                        text(if i % 3 == 0 { "published" } else { "draft" }),
                    ),
                    (field("published_at"), Value::Time((i % 360) * DAY)),
                    (field("author"), Value::Ref(people[(i % 20) as usize])),
                ]),
            };
            st.execute(rusqlite::params_from_iter(shape.row(&rec).iter()))
                .unwrap();
        }
        drop(st);
        tx.commit().unwrap();
    }
    let load_ms = started.elapsed().as_millis();
    let def = ReportDef {
        id: "big".into(),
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
                kind: MeasureKind::Max,
                column: Some("published_at".into()),
            },
        ],
        window: Some(Window {
            column: "published_at".into(),
            start: 0,
            end: 366 * DAY,
        }),
        readers: vec![role("editor")],
        retention_ms: DAY,
        page_rows: Some(10_000),
    };
    f.db.define_report(&def).unwrap();
    let started = Instant::now();
    let run = f.db.start_run(&f.store, "big", &SYS, f.now).unwrap();
    let pin_ms = started.elapsed().as_millis();
    let mut slowest = 0u128;
    let pages = loop {
        let t = Instant::now();
        let p = f.db.step_run(&f.store, run, 1, f.now).unwrap();
        slowest = slowest.max(t.elapsed().as_millis());
        match p {
            RunProgress::Running { .. } => {}
            RunProgress::Done { pages, groups } => {
                assert_eq!(groups, 40);
                break pages;
            }
            other => panic!("{other:?}"),
        }
    };
    let total_ms = started.elapsed().as_millis();
    let r = f.db.fetch_result(&f.store, run, &SYS, f.now).unwrap();
    let counted: i64 = r.rows.iter().map(|x| x.measures[0].as_int().unwrap()).sum();
    // rank = i % 1000 - 10 >= 0 keeps 990 of every 1000.
    let want = (0..n).filter(|i| i % 1000 >= 10).count() as i64;
    assert_eq!(counted, want);
    let filtered = want as u64;
    assert!(pages <= filtered.div_ceil(10_000));
    println!(
        "SCALE report rows={n} matched={want} load_ms={load_ms} pin_ms={pin_ms} pages={pages} \
         slowest_page_ms={slowest} total_ms={total_ms}"
    );
}

#[test]
fn a_build_copies_tens_of_thousands_of_records_in_pages() {
    let n: u64 = std::env::var("STRATA_BUILD_ROWS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50_000);
    let mut f = Fixture::new();
    bulk_notes(&mut f, n, 5_000);
    f.define("notes", "note", Mode::InCommit);
    let started = Instant::now();
    f.db.begin_build(&f.store, "notes", f.now).unwrap();
    let mut steps = 0;
    loop {
        steps += 1;
        let p = f.db.build_step(&f.store, "notes", 50, f.now).unwrap();
        if matches!(p, BuildProgress::Ready { .. }) {
            break;
        }
        // Writes keep landing during the build.
        bulk_notes(&mut f, 100, 100);
    }
    let ms = started.elapsed().as_millis();
    assert_eq!(f.db.rows("notes").unwrap(), f.expected("note"));
    println!("SCALE build records={n} steps={steps} build_ms={ms}");
}

/// Verifies: SCL-036
#[test]
fn a_report_over_records_committed_through_the_store_completes_in_pages() {
    // A million commits take about 110 s, past the gate's 90 s cap for one binary: the gate
    // runs 200,000, and STRATA_REPORT_COMMIT_ROWS=1000000 runs the million.
    let n: u64 = std::env::var("STRATA_REPORT_COMMIT_ROWS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(200_000);
    let mut f = Fixture::new();
    f.ready("notes", "note", Mode::InCommit);
    // Every record is a store commit of 5,000 records with its events, applied to the in-commit
    // projection in the commit path.
    let started = Instant::now();
    bulk_notes(&mut f, n, 5_000);
    let load_ms = started.elapsed().as_millis();
    let def = ReportDef {
        id: "committed".into(),
        source: Source::Projection("notes".into()),
        joins: vec![],
        fan_out: None,
        filters: vec![Filter {
            column: "rank".into(),
            op: Op::Ge,
            value: Cell::Int(10),
        }],
        group_by: vec!["status".into()],
        measures: vec![
            Measure {
                kind: MeasureKind::Count,
                column: None,
            },
            Measure {
                kind: MeasureKind::Sum,
                column: Some("rank".into()),
            },
        ],
        window: Some(Window {
            column: "$created_at".into(),
            start: 0,
            end: 366 * DAY,
        }),
        readers: vec![role("editor")],
        retention_ms: DAY,
        page_rows: Some(10_000),
    };
    f.db.define_report(&def).unwrap();
    let started = Instant::now();
    let run = f.db.start_run(&f.store, "committed", &SYS, f.now).unwrap();
    let pin_ms = started.elapsed().as_millis();
    let pages = loop {
        match f.db.step_run(&f.store, run, 1, f.now).unwrap() {
            RunProgress::Running { .. } => {}
            RunProgress::Done { pages, .. } => break pages,
            other => panic!("{other:?}"),
        }
    };
    let total_ms = started.elapsed().as_millis();
    let r = f.db.fetch_result(&f.store, run, &SYS, f.now).unwrap();
    let ids = f.state().records[&object("note")]
        .keys()
        .filter(|id| id.0 % 97 >= 10)
        .count() as i64;
    assert_eq!(r.rows[0].measures[0], Cell::Int(ids));
    assert!(pages <= (ids as u64).div_ceil(10_000));
    assert_eq!(r.pin.revision, f.state().revision);
    println!(
        "SCALE committed report records={n} matched={ids} commit_ms={load_ms} pin_ms={pin_ms} \
         pages={pages} total_ms={total_ms}"
    );
}
