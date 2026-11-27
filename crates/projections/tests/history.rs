//! Random histories of creates, updates, deletes, erasures, restores, schema changes and feed
//! rounds: every projection read and every report result equals a direct computation over the
//! store's records at the stamp it answers at.

use crate::common::*;
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::projection::ProjectionQuery;
use strata_projections::report::*;
use strata_projections::typed::{Cell, Row, Shape};
use strata_projections::{Mode, Stamp};
use strata_storage_api::Store;

/// The lag bound of the fed projection, in the fixture's milliseconds (one per commit).
const LAG: i64 = 4;

const NAMES: [&str; 3] = ["notes", "people", "fed"];

#[derive(Clone, Debug)]
enum Step {
    Note(i64, u8),
    Rank(u8, i64),
    Delete(u8),
    Person,
    Rename(u8),
    Erase(u8),
    Snapshot,
    Restore,
    Schema(bool),
    Feed,
    StartRun,
    StepRun,
    Check,
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        4 => (-2i64..9, any::<u8>()).prop_map(|(r, a)| Step::Note(r, a)),
        2 => (any::<u8>(), -2i64..9).prop_map(|(i, r)| Step::Rank(i, r)),
        1 => any::<u8>().prop_map(Step::Delete),
        1 => Just(Step::Person),
        1 => any::<u8>().prop_map(Step::Rename),
        1 => (0u8..2).prop_map(Step::Erase),
        1 => Just(Step::Snapshot),
        1 => Just(Step::Restore),
        1 => any::<bool>().prop_map(Step::Schema),
        2 => Just(Step::Feed),
        2 => Just(Step::StartRun),
        3 => Just(Step::StepRun),
        3 => Just(Step::Check),
    ]
}

fn head(f: &Fixture) -> Stamp {
    let l = f.store.load_at(&tenant(), &[]).unwrap();
    Stamp {
        nonce: l.generation.unwrap().nonce,
        revision: l.state.tenant.unwrap().revision,
    }
}

/// The typed rows of `object_name` in `state`: what a projection answering at its stamp holds.
fn mapping(state: &TenantState, object_name: &str) -> Vec<Row> {
    let shape = Shape::of(&state.schema.objects[&object(object_name)]);
    state
        .records
        .get(&object(object_name))
        .map(|m| m.values().map(|r| shape.row(r)).collect())
        .unwrap_or_default()
}

/// Every row of a projection as the system reads it, or the refusal's code.
fn read_all(f: &Fixture, name: &str) -> Result<(Vec<Row>, Stamp), &'static str> {
    let mut q = ProjectionQuery {
        limit: 5,
        ..Default::default()
    };
    let mut rows = Vec::new();
    loop {
        let a =
            f.db.read(&f.store, name, &q, &SYS, f.now)
                .map_err(|e| e.code().unwrap_or("error"))?;
        rows.extend(a.rows);
        match a.next {
            Some(c) => q.after = Some(c),
            None => return Ok((rows, a.stamp)),
        }
    }
}

fn report() -> ReportDef {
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
            value: Cell::Int(1),
        }],
        group_by: vec!["a.name".into()],
        measures: [
            (MeasureKind::Count, None),
            (MeasureKind::Sum, Some("rank")),
            (MeasureKind::Min, Some("rank")),
            (MeasureKind::Max, Some("rank")),
        ]
        .into_iter()
        .map(|(kind, c)| Measure {
            kind,
            column: c.map(String::from),
        })
        .collect(),
        window: Some(Window {
            column: "$created_at".into(),
            start: 0,
            end: 300 * 24 * 60 * 60 * 1000,
        }),
        readers: vec![role("editor")],
        retention_ms: 1_000_000,
        page_rows: Some(3),
    }
}

/// The report computed straight from the records of `state`.
fn direct(state: &TenantState) -> BTreeMap<Vec<Cell>, Vec<Cell>> {
    let people = state.records.get(&object("person"));
    let mut acc: BTreeMap<Vec<Cell>, (i64, i64, i64, i64)> = BTreeMap::new();
    for r in state
        .records
        .get(&object("note"))
        .into_iter()
        .flat_map(|m| m.values())
    {
        let Some(Value::Int(rank)) = r.fields.get(&field("rank")) else {
            continue;
        };
        if *rank < 1 {
            continue;
        }
        let name = match r.fields.get(&field("author")) {
            Some(Value::Ref(id)) => match people
                .and_then(|p| p.get(id))
                .and_then(|p| p.fields.get(&field("name")))
            {
                Some(Value::Str(n)) => Cell::Text(n.clone()),
                _ => Cell::Null,
            },
            _ => Cell::Null,
        };
        let e = acc.entry(vec![name]).or_insert((0, 0, i64::MAX, i64::MIN));
        e.0 += 1;
        e.1 += rank;
        e.2 = e.2.min(*rank);
        e.3 = e.3.max(*rank);
    }
    acc.into_iter()
        .map(|(g, (n, s, lo, hi))| {
            (
                g,
                vec![Cell::Int(n), Cell::Int(s), Cell::Int(lo), Cell::Int(hi)],
            )
        })
        .collect()
}

/// Rebuild a projection: a new build beside the one in service, run to its ready commit.
fn rebuild(f: &Fixture, name: &str) {
    f.db.begin_build(&f.store, name, f.now).unwrap();
    let p = f.db.build_to_ready(&f.store, name, f.now, 1_000).unwrap();
    assert!(
        matches!(
            p,
            strata_projections::projection::BuildProgress::Ready { .. }
        ),
        "{p:?}"
    );
}

/// What the test knows of the projections: which may be stale, when the fed one last reached
/// the head.
struct Expect {
    stale: BTreeMap<&'static str, bool>,
    fed_at: i64,
}

impl Expect {
    fn heal(&mut self, f: &Fixture) {
        for name in NAMES {
            if self.stale[name] {
                rebuild(f, name);
                self.stale.insert(name, false);
                if name == "fed" {
                    self.fed_at = f.now;
                }
            }
        }
    }
}

struct InFlight {
    run: i64,
    pin: Stamp,
    broken: bool,
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 32, .. ProptestConfig::default() })]

    /// Verifies: SCL-031, SCL-032, SCL-034
    #[test]
    fn projections_and_reports_equal_the_records_at_their_stamp(steps in prop::collection::vec(step(), 1..40)) {
        let mut f = Fixture::new();
        let mut people = vec![f.person("Ada"), f.person("Grace")];
        f.ready("notes", "note", Mode::InCommit);
        f.ready("people", "person", Mode::InCommit);
        f.ready("fed", "note", Mode::Fed { lag_ms: LAG });
        f.db.define_report(&report()).unwrap();
        let mut ex = Expect {
            stale: NAMES.iter().map(|n| (*n, false)).collect(),
            fed_at: f.now,
        };
        let mut states: BTreeMap<Stamp, Arc<TenantState>> = BTreeMap::new();
        states.insert(head(&f), f.state());
        let mut snaps = Vec::new();
        let mut run: Option<InFlight> = None;
        for s in steps {
            let notes: Vec<RecordId> = f.state().records.get(&object("note")).map(|m| m.keys().copied().collect()).unwrap_or_default();
            match s {
                Step::Note(rank, a) => {
                    let author = (a as usize % (people.len() + 1)).checked_sub(1).map(|i| people[i]);
                    f.note(&format!("n{}", f.now), rank, author, None);
                }
                Step::Rank(i, r) => {
                    if !notes.is_empty() { f.update_rank(notes[i as usize % notes.len()], r); }
                }
                Step::Delete(i) => {
                    // Notes mostly; a person still referred to may be refused.
                    let (o, id) = if i % 4 == 0 && !people.is_empty() {
                        ("person", people[i as usize % people.len()])
                    } else if !notes.is_empty() {
                        ("note", notes[i as usize % notes.len()])
                    } else {
                        continue;
                    };
                    let version = f.record(o, id).version;
                    let done = f.try_step(editor(), Intent::DeleteRecord { object: object(o), id, expected_version: Some(version) });
                    if done.is_ok() && o == "person" {
                        people.retain(|p| *p != id);
                    }
                }
                Step::Person => people.push(f.person(&format!("p{}", f.now))),
                Step::Rename(i) => {
                    if !people.is_empty() {
                        let id = people[i as usize % people.len()];
                        let version = f.record("person", id).version;
                        f.step_as(editor(), Intent::UpdateRecord {
                            object: object("person"),
                            id,
                            expected_version: Some(version),
                            fields: BTreeMap::from([(field("name"), text(&format!("r{}", f.now)))]),
                        });
                    }
                }
                Step::Erase(k) => {
                    f.step_as(owner(), Intent::EraseSubject {
                        subject: principal_id(&format!("{T}:writer{}", k + 1)),
                        resume_object: None,
                        resume_after: None,
                        held_objects: vec![],
                        addressed_invitations: vec![],
                    });
                    if let Some(r) = run.as_mut() { r.broken = true; }
                }
                Step::Snapshot => snaps.push((f.store.create_snapshot(&tenant(), "p", Timestamp(f.now)).unwrap().id, people.clone())),
                Step::Restore => {
                    if let Some((id, kept)) = snaps.last() {
                        let g = f.store.generation(&tenant()).unwrap();
                        f.store.restore_snapshot(&tenant(), *id, g.as_ref()).unwrap();
                        people = kept.clone();
                        for name in NAMES { ex.stale.insert(name, true); }
                        if let Some(r) = run.as_mut() { r.broken = true; }
                    }
                }
                Step::Schema(on_notes) => {
                    let o = if on_notes { "note" } else { "person" };
                    let mut schema = TenantSchema::clone(&f.state().schema);
                    let id = format!("x{}", f.now);
                    schema.objects.get_mut(&object(o)).unwrap().fields.insert(field(&id), field_def(&id, FieldType::Int, false));
                    schema.version = SchemaVersion(schema.version.0 + 1);
                    f.put_schema(schema);
                    let changed: &[&'static str] = if on_notes { &["notes", "fed"] } else { &["people"] };
                    for name in changed { ex.stale.insert(name, true); }
                }
                Step::Feed => {
                    match f.db.feed_step(&f.store, "fed", f.now) {
                        Ok(stamp) => {
                            prop_assert!(!ex.stale["fed"]);
                            prop_assert_eq!(stamp, head(&f));
                            ex.fed_at = f.now;
                        }
                        Err(e) => {
                            prop_assert!(ex.stale["fed"], "{e}");
                            prop_assert_eq!(e.code(), Some("projection-stale"));
                        }
                    }
                }
                Step::StartRun => {
                    if run.is_none() {
                        ex.heal(&f);
                        let id = f.db.start_run(&f.store, "by-author", &editor(), f.now).unwrap();
                        run = Some(InFlight { run: id, pin: head(&f), broken: false });
                    }
                }
                Step::StepRun => {
                    if let Some(r) = &run {
                        match f.db.step_run(&f.store, r.run, 1, f.now).unwrap() {
                            RunProgress::Running { .. } => {}
                            RunProgress::Done { .. } => {
                                prop_assert!(!r.broken);
                                let got = f.db.fetch_result(&f.store, r.run, &editor(), f.now).unwrap();
                                prop_assert_eq!(got.pin, r.pin);
                                let got: BTreeMap<Vec<Cell>, Vec<Cell>> = got.rows.into_iter().map(|x| (x.group, x.measures)).collect();
                                prop_assert_eq!(got, direct(&states[&r.pin]));
                                run = None;
                            }
                            RunProgress::Abandoned { reason } => {
                                prop_assert!(r.broken, "abandoned: {reason}");
                                run = None;
                            }
                        }
                    }
                }
                Step::Check => {
                    let now = head(&f);
                    for name in ["notes", "people"] {
                        match read_all(&f, name) {
                            Ok((rows, stamp)) => {
                                prop_assert!(!ex.stale[name], "{name} answered while stale");
                                prop_assert_eq!(stamp, now);
                                let o = if name == "notes" { "note" } else { "person" };
                                prop_assert_eq!(rows, mapping(&states[&stamp], o));
                            }
                            Err(code) => {
                                prop_assert!(ex.stale[name], "{name}: {code}");
                                prop_assert_eq!(code, "projection-stale");
                            }
                        }
                    }
                    match read_all(&f, "fed") {
                        Ok((rows, stamp)) => {
                            prop_assert!(!ex.stale["fed"]);
                            prop_assert!(f.now - ex.fed_at <= LAG);
                            prop_assert_eq!(stamp.nonce, now.nonce);
                            prop_assert!(stamp.revision <= now.revision);
                            prop_assert_eq!(rows, mapping(&states[&stamp], "note"));
                        }
                        Err(code) if ex.stale["fed"] => prop_assert_eq!(code, "projection-stale"),
                        Err(code) => {
                            prop_assert_eq!(code, "projection-lagging");
                            prop_assert!(f.now - ex.fed_at > LAG);
                        }
                    }
                    ex.heal(&f);
                }
            }
            states.insert(head(&f), f.state());
        }
    }
}
