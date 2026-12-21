//! The warehouse feed through the kernel and a memory store: personal cells sealed under subject
//! keys, erasure as tombstones and destroyed keys, restores as markers and new epochs, redelivery,
//! idempotent sequences, the schema of each commit, replay into a projection, and a property test
//! over random histories.

use crate::common::hooked::Hooked;
use crate::common::*;
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::feed::*;
use strata_projections::typed::Shape;
use strata_projections::Mode;
use strata_storage_api::sealed::{is_sealed, SealedStore};
use strata_storage_api::Store;

/// The notes tenant with a `profile` type whose `name` is personal to the principal named in
/// `person`. Put into the schema directly: a schema change cannot declare personal data.
fn personal_fixture() -> Fixture {
    let mut f = Fixture::new();
    let schema = personal_schema(&f.state().schema);
    f.put_schema(schema);
    f
}

/// `base` with the `profile` type and the editors' policy over it.
fn personal_schema(base: &TenantSchema) -> TenantSchema {
    let mut schema = TenantSchema::clone(base);
    let mut name = field_def("name", FieldType::Str, false);
    name.personal = Some(PersonalDeclaration {
        kind: PersonalKind::Name,
        subject: DataSubject::Field {
            field: field("person"),
        },
        searchable: false,
    });
    schema.objects.insert(
        object("profile"),
        ObjectTypeDef {
            id: object("profile"),
            label: "Profile".into(),
            fields: [
                (field("person"), field_def("person", FieldType::Str, true)),
                (field("name"), name),
                (field("plan"), field_def("plan", FieldType::Str, false)),
            ]
            .into_iter()
            .collect(),
            constraints: BTreeMap::new(),
            retention: Some(RetentionRule {
                days: 30,
                from: RetentionStart::Created,
            }),
            publication: None,
            language_field: None,
            translation_group: None,
            unique: None,
            searchable: None,
            append_only: None,
        },
    );
    schema.version = SchemaVersion(schema.version.0 + 1);
    let id = PolicyId::new("editors_profiles").unwrap();
    schema.policies.insert(
        id.clone(),
        PolicyDef {
            id,
            role: role("editor"),
            resource: Resource::Object(object("profile")),
            actions: BTreeSet::from([Action::Read, Action::Create, Action::Update, Action::Delete]),
            condition: None,
        },
    );
    schema
}

/// A profile of `who`, whose key is made as the sealed store makes it on write.
fn profile(f: &mut Fixture, keys: &mut TestKeys, who: &str, name: &str) -> RecordId {
    profile_planned(f, keys, who, name, "basic")
}

fn profile_planned(
    f: &mut Fixture,
    keys: &mut TestKeys,
    who: &str,
    name: &str,
    plan: &str,
) -> RecordId {
    keys.ensure(&format!("{T}:{who}"));
    let (_, _, t) = f.step_as(editor(), new_profile(who, name, plan));
    created_id(&t)
}

fn new_profile(who: &str, name: &str, plan: &str) -> Intent {
    Intent::CreateRecord {
        object: object("profile"),
        fields: BTreeMap::from([
            (field("person"), text(&format!("{T}:{who}"))),
            (field("name"), text(name)),
            (field("plan"), text(plan)),
        ]),
    }
}

fn erase_one(who: &str) -> Intent {
    Intent::EraseSubject {
        subject: principal_id(&format!("{T}:{who}")),
        resume_object: None,
        resume_after: None,
        held_objects: vec![],
        addressed_invitations: vec![],
    }
}

/// Erase `who` to the end, then destroy the subject key, as the backend's erasure does.
fn erase_all(f: &mut Fixture, keys: &mut TestKeys, who: &str) -> i64 {
    let at = erase_to_end(f, who);
    keys.destroy(&format!("{T}:{who}"));
    at
}

/// Commit the erasure of `who` to the end, without destroying the key.
fn erase_to_end(f: &mut Fixture, who: &str) -> i64 {
    let mut resume: (Option<ObjectTypeId>, Option<RecordId>) = (None, None);
    loop {
        let (_, _, t) = f.step_as(
            owner(),
            Intent::EraseSubject {
                subject: principal_id(&format!("{T}:{who}")),
                resume_object: resume.0.clone(),
                resume_after: resume.1,
                held_objects: vec![],
                addressed_invitations: vec![],
            },
        );
        let Output::Erased {
            more,
            next_object,
            next_after,
            ..
        } = t.output
        else {
            panic!("not an erasure")
        };
        if !more {
            break;
        }
        resume = (next_object, next_after);
    }
    f.now
}

/// Every record of the tenant as a consumer may read it: a personal value whose subject has no
/// live key, or last written no later than an erasure of its subject the feed saw, reads as null.
///
/// A model for a store that holds personal values in the clear, so it cannot tell which key a
/// value was written under: it holds only while no subject is given a new key after a restore
/// brought back values sealed under a destroyed one (D-7727, PRV-2727). Histories that do that
/// are checked through the sealed store, against [`opened_records`].
fn readable_records(
    f: &Fixture,
    keys: &TestKeys,
    erased: &BTreeMap<String, i64>,
) -> BTreeMap<(ObjectTypeId, u64), Record> {
    let state = f.state();
    state
        .records
        .iter()
        .flat_map(|(o, m)| {
            let def = state.schema.objects.get(o);
            m.values().map(move |r| {
                let mut r = Record::clone(r);
                let personal: Vec<FieldId> = def
                    .map(|d| {
                        d.fields
                            .values()
                            .filter(|fd| fd.personal.is_some())
                            .map(|fd| fd.id.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                let subject = match r.fields.get(&field("person")) {
                    Some(Value::Str(s)) => Some(s.clone()),
                    _ => None,
                };
                for p in personal {
                    let live = subject.as_deref().is_some_and(|s| {
                        keys.is_live(s) && erased.get(s).is_none_or(|t| r.updated_at.0 > *t)
                    });
                    if let Some(v) = r.fields.get_mut(&p) {
                        if !live {
                            *v = Value::Null;
                        }
                    }
                }
                ((o.clone(), r.id.0), r)
            })
        })
        .collect()
}

/// Every record of the tenant as the sealed store opens it with the keys alive now: a personal
/// cell it cannot open, because the key it was sealed under is destroyed, reads as null. The
/// key a value was written under decides, not whether its subject has a key now (D-7727).
fn opened_records(f: &Fixture) -> BTreeMap<(ObjectTypeId, u64), Record> {
    let state = f.state();
    state
        .records
        .iter()
        .flat_map(|(o, m)| {
            m.values().map(move |r| {
                let mut r = Record::clone(r);
                for v in r.fields.values_mut() {
                    if is_sealed(v) {
                        *v = Value::Null;
                    }
                }
                ((o.clone(), r.id.0), r)
            })
        })
        .collect()
}

/// [`personal_fixture`] in a memory store behind the sealed store, as every tenant's store is
/// (PRV-358), with the store beneath the sealing.
fn sealed_personal_fixture(keys: &SharedKeys) -> (Fixture, Arc<dyn Store>) {
    let stored: Arc<dyn Store> = Arc::new(strata_storage_api::memory::MemoryStore::with_nonces(
        Arc::new(strata_storage_api::SeededNonces::new(7)),
    ));
    let store = Hooked::new(Arc::new(SealedStore::new(
        stored.clone(),
        Arc::new(keys.clone()),
    )));
    let db = strata_projections::ProjectionDb::in_memory(tenant()).unwrap();
    let mut now = 10_000;
    setup_tenant(&store, &db, &mut now);
    let mut f = Fixture { store, db, now };
    let schema = personal_schema(&f.state().schema);
    f.put_schema(schema);
    (f, stored)
}

fn pump(f: &Fixture, keys: &mut TestKeys, sink: &mut MemorySink) -> Vec<FeedRow> {
    f.db.pump_feed(&f.store, keys, sink, 10_000).unwrap()
}

fn text_of(rows: &[FeedRow]) -> String {
    rows.iter()
        .map(|r| serde_json::to_string(r).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Verifies: SCL-038
#[test]
fn a_tombstone_removes_only_the_subjects_rows_below_it() {
    let mut f = personal_fixture();
    let mut keys = TestKeys::default();
    let mut sink = MemorySink::default();
    profile(&mut f, &mut keys, "writer1", "Wanda One");
    profile(&mut f, &mut keys, "writer2", "Walt Two");
    f.note("n", 1, None, None);
    let before = pump(&f, &mut keys, &mut sink);
    erase_all(&mut f, &mut keys, "writer1");
    // The subject is created again after the erasure.
    let again = profile(&mut f, &mut keys, "writer1", "Wanda Again");
    let after = pump(&f, &mut keys, &mut sink);
    let blind = subject_name(&mut keys, "alpha:writer1").unwrap();
    let tomb = after
        .iter()
        .find(|r| matches!(&r.body, FeedBody::Tombstone { subject } if *subject == blind))
        .expect("a tombstone")
        .seq;
    let mut c = Consumer::default();
    c.apply_all(before.iter().chain(after.iter())).unwrap();
    for (seq, row) in &c.rows {
        if row.subjects().contains(&blind.as_str()) {
            assert!(
                *seq > tomb,
                "a row of the subject below the tombstone survived: {row:?}"
            );
        }
    }
    let cur = c.opened(&mut keys).unwrap();
    assert_eq!(cur, readable_records(&f, &keys, &BTreeMap::new()));
    let recreated = &cur[&(object("profile"), again.0)];
    assert_eq!(recreated.fields[&field("name")], text("Wanda Again"));
    // Writer two's rows were not touched.
    assert!(cur
        .values()
        .any(|r| r.fields.get(&field("name")) == Some(&text("Walt Two"))));
    // Erasure race: the pre-erasure row of the subject delivered again after the tombstone.
    let stale = before
        .iter()
        .find(|r| r.subjects().contains(&blind.as_str()))
        .unwrap()
        .clone();
    c.apply(&stale).unwrap();
    assert_eq!(
        c.opened(&mut keys).unwrap(),
        readable_records(&f, &keys, &BTreeMap::new())
    );
}

/// Verifies: SCL-038
#[test]
fn erased_values_are_never_readable_in_the_sink_even_after_a_restore() {
    let mut f = personal_fixture();
    let mut keys = TestKeys::default();
    let dir = std::env::temp_dir().join(format!("strata-feed-erase-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut sink = FileSink::new(&dir);
    profile(&mut f, &mut keys, "writer1", "Wanda One");
    profile(&mut f, &mut keys, "writer2", "Walt Two");
    f.db.pump_feed(&f.store, &mut keys, &mut sink, 100).unwrap();
    let snap = f
        .store
        .create_snapshot(&tenant(), "s", Timestamp(f.now))
        .unwrap();
    // Neither the value nor the subject's id is written in the clear, even before the erasure.
    let file = std::fs::read_to_string(sink.path(T)).unwrap();
    assert!(!file.contains("Wanda One") && !file.contains("Walt Two"));
    let subject_cells: Vec<String> = read_jsonl(&sink.path(T))
        .unwrap()
        .iter()
        .flat_map(|r| {
            r.subjects()
                .into_iter()
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(!subject_cells.is_empty());
    assert!(subject_cells.iter().all(|s| !s.contains("writer")));
    erase_all(&mut f, &mut keys, "writer1");
    f.db.pump_feed(&f.store, &mut keys, &mut sink, 100).unwrap();
    // The store is restored to before the erasure: its snapshot is published again.
    let g = f.store.generation(&tenant()).unwrap();
    f.store
        .restore_snapshot(&tenant(), snap.id, g.as_ref())
        .unwrap();
    let rows = f.db.pump_feed(&f.store, &mut keys, &mut sink, 100).unwrap();
    assert!(matches!(rows[0].body, FeedBody::Restore { .. }));
    let all = read_jsonl(&sink.path(T)).unwrap();
    // Whoever holds the feed and every live key reads nothing of the erased subject.
    let mut opened = Vec::new();
    for r in &all {
        if let Some(rec) = r.record() {
            let mut c = Consumer::default();
            c.apply(r).unwrap();
            opened.extend(c.opened(&mut keys).unwrap().into_values());
            assert_eq!(rec.id, opened.last().unwrap().id);
        }
    }
    let names: Vec<&Value> = opened
        .iter()
        .filter_map(|r| r.fields.get(&field("name")))
        .collect();
    assert!(names.contains(&&text("Walt Two")));
    assert!(!names.contains(&&text("Wanda One")), "{names:?}");
    // The consumer's copy after the restore holds the restored records, the erased value empty.
    let mut c = Consumer::default();
    c.apply_all(&all).unwrap();
    assert_eq!(
        c.opened(&mut keys).unwrap(),
        readable_records(&f, &keys, &BTreeMap::new())
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Verifies: SCL-037
#[test]
fn delivering_rows_again_leaves_the_consumer_unchanged() {
    let mut f = personal_fixture();
    let mut keys = TestKeys::default();
    let mut sink = MemorySink::default();
    let p = profile(&mut f, &mut keys, "writer1", "Wanda");
    let n = f.note("n", 1, None, None);
    pump(&f, &mut keys, &mut sink);
    f.update_rank(n, 7);
    f.delete("profile", p);
    erase_all(&mut f, &mut keys, "writer2");
    pump(&f, &mut keys, &mut sink);
    let all: Vec<FeedRow> = sink.batches.concat();
    let mut once = Consumer::default();
    once.apply_all(&all).unwrap();
    // Every batch delivered twice, and the whole feed again at the end.
    let mut twice = Consumer::default();
    for b in &sink.batches {
        twice.apply_all(b).unwrap();
        twice.apply_all(b).unwrap();
    }
    twice.apply_all(&all).unwrap();
    assert_eq!(once, twice);
    assert_eq!(
        once.opened(&mut keys).unwrap(),
        readable_records(&f, &keys, &BTreeMap::new())
    );
}

#[test]
fn a_publisher_that_lost_its_progress_issues_the_same_sequences_again() {
    let mut f = personal_fixture();
    let mut keys = TestKeys::default();
    profile(&mut f, &mut keys, "writer1", "Wanda");
    f.note("n", 1, None, None);
    let mut sink = MemorySink::default();
    let first = pump(&f, &mut keys, &mut sink);
    // A crash after the sink's write and before the progress was recorded.
    f.db.connection()
        .execute_batch("DELETE FROM feed_state; DELETE FROM feed_published")
        .unwrap();
    let second = pump(&f, &mut keys, &mut sink);
    assert_eq!(first, second);
}

/// Verifies: SCL-039
#[test]
fn a_restore_starts_a_new_epoch_after_a_marker_naming_the_restored_position() {
    let mut f = personal_fixture();
    let mut keys = TestKeys::default();
    let mut sink = MemorySink::default();
    let a = f.note("a", 1, None, None);
    pump(&f, &mut keys, &mut sink);
    let snap = f
        .store
        .create_snapshot(&tenant(), "s", Timestamp(f.now))
        .unwrap();
    let restored = f.state().revision.0;
    f.update_rank(a, 50);
    f.note("lost", 2, None, None);
    pump(&f, &mut keys, &mut sink);
    let g = f.store.generation(&tenant()).unwrap();
    f.store
        .restore_snapshot(&tenant(), snap.id, g.as_ref())
        .unwrap();
    f.note("new-history", 3, None, None);
    let rows = pump(&f, &mut keys, &mut sink);
    // SCL-052: the marker comes first and names the restored position.
    assert_eq!(rows[0].body, FeedBody::Restore { restored });
    assert_eq!(rows[0].seq.epoch, 2);
    let all: Vec<FeedRow> = sink.batches.concat();
    for w in all.windows(2) {
        assert!(w[0].seq < w[1].seq, "{:?} then {:?}", w[0].seq, w[1].seq);
    }
    let mut c = Consumer::default();
    c.apply_all(&all).unwrap();
    assert_eq!(
        c.opened(&mut keys).unwrap(),
        readable_records(&f, &keys, &BTreeMap::new())
    );
    assert_eq!(
        c.current()[&(object("note"), a.0)].fields[&field("rank")],
        Value::Int(1)
    );
    assert_eq!(f.db.feed_status(&f.store).unwrap().epoch, 2);
}

#[test]
fn each_row_carries_the_schema_of_its_own_commit() {
    let mut f = Fixture::new();
    let mut keys = TestKeys::default();
    let mut sink = MemorySink::default();
    let v0 = f.state().schema.version.0;
    let early = f.note("early", 1, None, None);
    // A field is made personal after the first note; the feed publishes both commits later.
    let mut schema = TenantSchema::clone(&f.state().schema);
    let note = schema.objects.get_mut(&object("note")).unwrap();
    let mut body = field_def("body", FieldType::Str, false);
    body.personal = Some(PersonalDeclaration {
        kind: PersonalKind::Name,
        subject: DataSubject::Creator,
        searchable: false,
    });
    note.fields.insert(field("body"), body);
    schema.version = SchemaVersion(v0 + 1);
    f.put_schema(schema);
    let late = f.note("late", 2, None, None);
    let rows = pump(&f, &mut keys, &mut sink);
    let version_of = |id: RecordId| {
        rows.iter()
            .find(|r| matches!(&r.body, FeedBody::Upsert { id: i, .. } if *i == id.0))
            .unwrap()
            .tenant_schema
    };
    assert_eq!(version_of(early), v0);
    assert_eq!(version_of(late), v0 + 1);
}

#[test]
fn a_pump_racing_concurrent_commits_never_fails() {
    let mut f = personal_fixture();
    let mut keys = TestKeys::default();
    let mut sink = MemorySink::default();
    f.note("a", 1, None, None);
    pump(&f, &mut keys, &mut sink);
    let (tx, rx) = std::sync::mpsc::channel();
    let store = &f.store;
    let start = f.now;
    let n = 300;
    std::thread::scope(|s| {
        // A writer commits notes while the pump runs; the commit path is told of each later.
        s.spawn(move || {
            for i in 0..n {
                let loaded = store.load_complete_at(&tenant()).unwrap();
                let context = ctx(T, editor(), start + 1 + i);
                let intent = new_note(&format!("r{i}"), &format!("r{i}"));
                let decided = transition(&loaded.state, &intent, &context).unwrap();
                let commit =
                    strata_storage_api::Commit::of(&intent, &context, &decided, loaded.generation);
                let receipt = store.commit(&commit).unwrap();
                tx.send((commit, receipt)).unwrap();
            }
        });
        let mut done = 0;
        while done < n {
            for (c, r) in rx.try_iter() {
                f.db.apply_commit(&c, &r).unwrap();
                done += 1;
            }
            f.db.pump_feed(store, &mut keys, &mut sink, 10_000)
                .expect("a busy tenant does not fail the pump");
        }
    });
    pump(&f, &mut keys, &mut sink);
    let all = sink.batches.concat();
    for w in all.windows(2) {
        assert!(w[0].seq < w[1].seq);
    }
    let mut c = Consumer::default();
    c.apply_all(&all).unwrap();
    assert_eq!(
        c.opened(&mut keys).unwrap(),
        readable_records(&f, &keys, &BTreeMap::new())
    );
}

#[test]
fn replaying_the_feed_file_rebuilds_the_projection() {
    let mut f = personal_fixture();
    let mut keys = TestKeys::default();
    let ada = f.person("Ada");
    let mut ids = Vec::new();
    for i in 0..60 {
        ids.push(f.note(
            &format!("n{i}"),
            i % 5,
            (i % 2 == 0).then_some(ada),
            Some(i),
        ));
    }
    f.update_rank(ids[3], 99);
    f.delete("note", ids[4]);
    f.ready("notes", "note", Mode::InCommit);
    let dir = std::env::temp_dir().join(format!("strata-feed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut sink = FileSink::new(&dir);
    f.db.pump_feed(&f.store, &mut keys, &mut sink, 25).unwrap();
    f.delete("note", ids[5]);
    while f.db.feed_status(&f.store).unwrap().pending > 0 {
        f.db.pump_feed(&f.store, &mut keys, &mut sink, 25).unwrap();
    }
    let rows = read_jsonl(&sink.path(T)).unwrap();
    let mut c = Consumer::default();
    c.apply_all(&rows).unwrap();
    let shape = Shape::of(&f.state().schema.objects[&object("note")]);
    assert_eq!(c.typed_rows(&shape), f.db.rows("notes").unwrap());
    let _ = std::fs::remove_dir_all(&dir);
}

#[derive(Clone, Debug)]
enum Step {
    Profile(u8),
    Note(i64),
    Rank(u8, i64),
    Delete(u8),
    Erase(u8),
    Snapshot,
    Restore,
    Pump,
    Schema(u8),
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        3 => (0u8..2).prop_map(Step::Profile),
        3 => (0i64..9).prop_map(Step::Note),
        2 => (any::<u8>(), 0i64..9).prop_map(|(i, r)| Step::Rank(i, r)),
        1 => any::<u8>().prop_map(Step::Delete),
        1 => (0u8..2).prop_map(Step::Erase),
        1 => Just(Step::Snapshot),
        1 => Just(Step::Restore),
        2 => Just(Step::Pump),
        2 => (0u8..5).prop_map(Step::Schema),
    ]
}

/// The extra field of people the schema steps add, rename, retype and remove, if there is one.
/// People are never updated, so a value a change left behind its schema is never decided again.
fn extra_field(schema: &TenantSchema) -> Option<FieldDef> {
    schema.objects[&object("person")]
        .fields
        .values()
        .find(|d| d.id.as_str().starts_with('x'))
        .cloned()
}

fn plan_is_personal(schema: &TenantSchema) -> bool {
    schema.objects[&object("profile")].fields[&field("plan")]
        .personal
        .is_some()
}

/// One schema change put into the store: the extra field of people added, renamed, retyped or
/// removed, or the profile's plan made personal to its person.
fn change_schema(f: &mut Fixture, k: u8) {
    let mut schema = TenantSchema::clone(&f.state().schema);
    let extra = extra_field(&schema);
    let person = schema.objects.get_mut(&object("person")).unwrap();
    match (k, extra) {
        (1, Some(x)) => {
            let mut d = person.fields.remove(&x.id).unwrap();
            d.id = field(&format!("x{}", f.now));
            person.fields.insert(d.id.clone(), d);
        }
        (2, Some(x)) => {
            let d = person.fields.get_mut(&x.id).unwrap();
            d.ty = match d.ty {
                FieldType::Str => FieldType::Int,
                _ => FieldType::Str,
            };
        }
        (3, Some(x)) => {
            person.fields.remove(&x.id);
        }
        (4, _) => {
            let profile = schema.objects.get_mut(&object("profile")).unwrap();
            profile.fields.get_mut(&field("plan")).unwrap().personal = Some(PersonalDeclaration {
                kind: PersonalKind::Name,
                subject: DataSubject::Field {
                    field: field("person"),
                },
                searchable: false,
            });
        }
        _ => {
            let id = format!("x{}", f.now);
            person
                .fields
                .insert(field(&id), field_def(&id, FieldType::Str, false));
        }
    }
    schema.version = SchemaVersion(schema.version.0 + 1);
    f.put_schema(schema);
}

/// A note, and a person with a value of the extra field in the type it has now.
fn note_with_extra(f: &mut Fixture, rank: i64) {
    f.note(&format!("s{}", f.now), rank, None, None);
    if let Some(x) = extra_field(&f.state().schema) {
        let value = match x.ty {
            FieldType::Int => Value::Int(rank),
            _ => text(&format!("x-{rank}")),
        };
        f.step_as(
            editor(),
            Intent::CreateRecord {
                object: object("person"),
                fields: BTreeMap::from([(field("name"), text("someone")), (x.id, value)]),
            },
        );
    }
}

/// Schema version and whether the plan is personal, after each step, by the revision it ended at.
type Schemas = BTreeMap<u64, (u64, bool)>;

fn note_schema(f: &Fixture, schemas: &mut Schemas) {
    let s = f.state();
    schemas.insert(
        s.revision.0,
        (s.schema.version.0, plan_is_personal(&s.schema)),
    );
}

/// Each row is labelled with the schema in force at its own commit, and its plan cell is sealed
/// exactly when the plan was personal then.
fn check_labels(rows: &[FeedRow], schemas: &Schemas) -> Result<(), TestCaseError> {
    for r in rows {
        if matches!(r.body, FeedBody::Restore { .. }) {
            continue;
        }
        let (version, personal) = *schemas
            .range(r.seq.revision..)
            .next()
            .expect("a revision of this history")
            .1;
        prop_assert_eq!(r.tenant_schema, version, "{:?}", r.seq);
        if let FeedBody::Upsert {
            object: o, cells, ..
        } = &r.body
        {
            let Some(plan) = cells.get("plan").filter(|c| c.value != Value::Null) else {
                continue;
            };
            let clear = matches!(&plan.value, Value::Str(s) if s.starts_with("plan-"));
            if *o == object("profile") {
                prop_assert_eq!(clear, !personal, "{:?}", r);
                prop_assert_eq!(plan.subject.is_some(), personal, "{:?}", r);
            }
        }
    }
    Ok(())
}

/// `records` without the plan field.
fn without_plan(
    mut records: BTreeMap<(ObjectTypeId, u64), Record>,
) -> BTreeMap<(ObjectTypeId, u64), Record> {
    for r in records.values_mut() {
        r.fields.remove(&field("plan"));
    }
    records
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, .. ProptestConfig::default() })]

    /// Random histories of writes, schema changes, erasures, snapshots, restores and pumps,
    /// through the sealed store as a tenant's store is, delivered with random redelivery: the
    /// consumer's copy is the store's records as a key holder may read them, sequences only rise,
    /// each row carries the schema of its own commit, no erased value survives its tombstone, and
    /// no value of a subject whose key was destroyed is readable anywhere in the feed, a value a
    /// restore brought back included, after the subject was given a new key (D-7727, SCL-054).
    #[test]
    fn the_consumer_copy_is_the_store_under_redelivery(steps in prop::collection::vec(step(), 1..28), redeliver in prop::collection::vec(any::<u16>(), 0..8)) {
        let mut keys = SharedKeys::default();
        let (mut f, stored) = sealed_personal_fixture(&keys);
        let pump = |f: &Fixture, keys: &mut SharedKeys, sink: &mut MemorySink| {
            f.db.pump_feed_with(&f.store, stored.as_ref(), keys, sink, 10_000).unwrap()
        };
        let mut sink = MemorySink::default();
        let mut snaps = Vec::new();
        let mut schemas = Schemas::new();
        note_schema(&f, &mut schemas);
        // Once the plan was personal, a value written before then is published in the clear by
        // a commit row and sealed by a snapshot row; the consumer's plan is then checked row by
        // row (`check_labels`) rather than against the store.
        let mut plan_was_personal = false;
        // The values of the erasures the feed saw. One a restore abandons before a pump is kept
        // erased by its destroyed key, which the model reads from the sealed store.
        let mut erased_values: Vec<String> = Vec::new();
        let mut pending: Vec<(i64, Vec<String>)> = Vec::new();
        let mut values: BTreeMap<u8, Vec<String>> = BTreeMap::new();
        let who = ["writer1", "writer2"];
        let seen = |pending: &mut Vec<(i64, Vec<String>)>, values: &mut Vec<String>| {
            for (_, n) in pending.drain(..) {
                values.extend(n);
            }
        };
        for s in steps {
            let live: Vec<(ObjectTypeId, RecordId)> = f.state().records.iter().flat_map(|(o, m)| m.keys().map(move |i| (o.clone(), *i))).collect();
            match s {
                Step::Profile(k) => {
                    let nm = format!("name-{k}-{}", f.now);
                    let plan = format!("plan-{}", f.now);
                    let personal = plan_is_personal(&f.state().schema);
                    // The sealed store makes the subject's key on write.
                    f.step_as(editor(), new_profile(who[k as usize], &nm, &plan));
                    let written = values.entry(k).or_default();
                    written.push(nm);
                    if personal {
                        written.push(plan);
                    }
                }
                Step::Note(r) => note_with_extra(&mut f, r),
                Step::Rank(i, r) => {
                    let notes: Vec<RecordId> = live.iter().filter(|(o, _)| *o == object("note")).map(|(_, i)| *i).collect();
                    if !notes.is_empty() { f.update_rank(notes[i as usize % notes.len()], r); }
                }
                Step::Delete(i) => {
                    if !live.is_empty() { let (o, id) = &live[i as usize % live.len()]; f.delete(o.as_str(), *id); }
                }
                Step::Erase(k) => {
                    let at = erase_to_end(&mut f, who[k as usize]);
                    keys.0.lock().unwrap().destroy(&format!("{T}:{}", who[k as usize]));
                    pending.push((at, values.remove(&k).unwrap_or_default()));
                }
                Step::Snapshot => snaps.push((f.store.create_snapshot(&tenant(), "p", Timestamp(f.now)).unwrap().id, f.now)),
                Step::Restore => {
                    if let Some((id, taken)) = snaps.last() {
                        let g = f.store.generation(&tenant()).unwrap();
                        f.store.restore_snapshot(&tenant(), *id, g.as_ref()).unwrap();
                        pending.retain(|p| p.0 <= *taken);
                        let head = f.state().revision.0;
                        schemas.retain(|r, _| *r <= head);
                    }
                }
                Step::Pump => {
                    let rows = pump(&f, &mut keys, &mut sink);
                    check_labels(&rows, &schemas)?;
                    seen(&mut pending, &mut erased_values);
                }
                Step::Schema(k) => {
                    plan_was_personal |= k == 4;
                    change_schema(&mut f, k);
                }
            }
            note_schema(&f, &mut schemas);
        }
        let rows = pump(&f, &mut keys, &mut sink);
        check_labels(&rows, &schemas)?;
        seen(&mut pending, &mut erased_values);
        let all: Vec<FeedRow> = sink.batches.concat();
        for w in all.windows(2) {
            prop_assert!(w[0].seq < w[1].seq);
        }
        let mut c = Consumer::default();
        for (n, b) in sink.batches.iter().enumerate() {
            c.apply_all(b).unwrap();
            // Redeliver an earlier batch now and then.
            for r in &redeliver {
                if (*r as usize) % 3 == 0 && n > 0 {
                    c.apply_all(&sink.batches[(*r as usize) % n]).unwrap();
                }
            }
        }
        let (got, want) = (c.opened(&mut keys).unwrap(), opened_records(&f));
        if plan_was_personal {
            prop_assert_eq!(without_plan(got), without_plan(want));
        } else {
            prop_assert_eq!(got, want);
        }
        for (seq, row) in &c.rows {
            for s in row.subjects() {
                if let Some(t) = c.tombstones.get(s) { prop_assert!(seq > t); }
            }
        }
        // Every row of the feed, opened one by one with the keys alive now.
        let text = text_of(&all);
        for v in &erased_values {
            prop_assert!(!text.contains(v.as_str()));
        }
        for r in &all {
            let mut one = Consumer::default();
            one.apply(r).unwrap();
            for rec in one.opened(&mut keys).unwrap().values() {
                for fld in ["name", "plan"] {
                    if let Some(Value::Str(v)) = rec.fields.get(&field(fld)) {
                        prop_assert!(!erased_values.contains(v), "{v} readable after its erasure");
                    }
                }
            }
        }
    }
}

/// Every sealed cell of `rows` is the feed's own, naming its subject: none is a token the store
/// could not open (SCL-057).
fn assert_no_dead_tokens(rows: &[FeedRow]) {
    for r in rows {
        if let FeedBody::Upsert { cells, .. } = &r.body {
            for (name, c) in cells {
                assert!(
                    !is_sealed(&c.value) || c.subject.is_some(),
                    "{name} of {:?} is a token the store could not open: {c:?}",
                    r.seq
                );
            }
        }
    }
}

/// Verifies: SCL-057
#[test]
fn a_restored_value_sealed_under_a_destroyed_key_stays_erased_after_the_subject_is_keyed_again() {
    // The shrunk history of the property test below: written, snapshotted, erased with its key
    // destroyed, restored to the snapshot before the feed saw the erasure, pumped, and the subject
    // written again under a new key.
    let mut keys = SharedKeys::default();
    let (mut f, stored) = sealed_personal_fixture(&keys);
    let mut sink = MemorySink::default();
    let mut pump = |f: &Fixture, keys: &mut SharedKeys| {
        f.db.pump_feed_with(&f.store, stored.as_ref(), keys, &mut sink, 10_000)
            .unwrap()
    };
    let (_, _, t) = f.step_as(editor(), new_profile("writer2", "Walt One", "basic"));
    let old = created_id(&t);
    let snap = f
        .store
        .create_snapshot(&tenant(), "p", Timestamp(f.now))
        .unwrap();
    erase_to_end(&mut f, "writer2");
    keys.0.lock().unwrap().destroy(&format!("{T}:writer2"));
    let g = f.store.generation(&tenant()).unwrap();
    f.store
        .restore_snapshot(&tenant(), snap.id, g.as_ref())
        .unwrap();
    let mut rows = pump(&f, &mut keys);
    let (_, _, t) = f.step_as(editor(), new_profile("writer2", "Walt Two", "basic"));
    let new = created_id(&t);
    rows.extend(pump(&f, &mut keys));
    assert_no_dead_tokens(&rows);
    assert!(!text_of(&rows).contains("Walt One"));
    let mut c = Consumer::default();
    c.apply_all(&rows).unwrap();
    let got = c.opened(&mut keys).unwrap();
    // The key the value was sealed under decides, not whether the subject has a key now.
    assert_eq!(got, opened_records(&f));
    let name = |id: RecordId| got[&(object("profile"), id.0)].fields[&field("name")].clone();
    assert_eq!(name(old), Value::Null);
    assert_eq!(name(new), text("Walt Two"));
}

/// Verifies: SCL-057
#[test]
fn a_late_pump_publishes_a_value_the_store_cannot_open_empty() {
    // The events of a write the feed had not published when the erasure destroyed the key: the
    // store returns their personal cells as tokens it cannot open.
    let mut keys = SharedKeys::default();
    let (mut f, stored) = sealed_personal_fixture(&keys);
    let mut sink = MemorySink::default();
    f.step_as(editor(), new_profile("writer2", "Walt One", "basic"));
    erase_to_end(&mut f, "writer2");
    keys.0.lock().unwrap().destroy(&format!("{T}:writer2"));
    f.step_as(editor(), new_profile("writer1", "Wanda One", "basic"));
    let rows =
        f.db.pump_feed_with(&f.store, stored.as_ref(), &mut keys, &mut sink, 10_000)
            .unwrap();
    assert_no_dead_tokens(&rows);
    let mut c = Consumer::default();
    c.apply_all(&rows).unwrap();
    assert_eq!(c.opened(&mut keys).unwrap(), opened_records(&f));
}

/// Verifies: SCL-038, SCL-057
#[test]
fn an_erasure_a_restore_abandoned_unseen_stays_erased_through_the_sealed_store() {
    // The store seals personal fields under subject keys (PRV-358), as a tenant's store does.
    let keys = SharedKeys::default();
    let inner: std::sync::Arc<dyn Store> =
        std::sync::Arc::new(strata_storage_api::memory::MemoryStore::with_nonces(
            std::sync::Arc::new(strata_storage_api::SeededNonces::new(7)),
        ));
    let store =
        strata_storage_api::sealed::SealedStore::new(inner, std::sync::Arc::new(keys.clone()));
    let db = strata_projections::ProjectionDb::in_memory(tenant()).unwrap();
    let mut now = 10_000;
    setup_tenant(&store, &db, &mut now);
    let base = store
        .load_complete(&tenant())
        .unwrap()
        .tenant
        .unwrap()
        .schema
        .clone();
    now += 1;
    put_schema_into(&store, &db, now, personal_schema(&base));
    let mut step = |who: Principal, intent: Intent| {
        now += 1;
        step_into(&store, &db, now, who, intent)
            .expect("accepted")
            .2
    };
    let new_profile = |who: &str, name: &str| Intent::CreateRecord {
        object: object("profile"),
        fields: BTreeMap::from([
            (field("person"), text(&format!("{T}:{who}"))),
            (field("name"), text(name)),
            (field("plan"), text("basic")),
        ]),
    };
    step(editor(), new_profile("writer1", "Wanda One"));
    step(editor(), new_profile("writer2", "Walt Two"));
    let snap = store
        .create_snapshot(&tenant(), "s", Timestamp(20_000))
        .unwrap();
    step(
        owner(),
        Intent::EraseSubject {
            subject: principal_id(&format!("{T}:writer1")),
            resume_object: None,
            resume_after: None,
            held_objects: vec![],
            addressed_invitations: vec![],
        },
    );
    keys.0.lock().unwrap().destroy(&format!("{T}:writer1"));
    // Restored before the feed ever saw the erasure, and the subject given a new key since.
    let g = store.generation(&tenant()).unwrap();
    store
        .restore_snapshot(&tenant(), snap.id, g.as_ref())
        .unwrap();
    step(editor(), new_profile("writer1", "Wanda Again"));
    let mut sink = MemorySink::default();
    let mut feed_keys = keys.clone();
    let rows = db
        .pump_feed(&store, &mut feed_keys, &mut sink, 10_000)
        .unwrap();
    assert!(!text_of(&rows).contains("Wanda One"));
    let mut names = Vec::new();
    for r in &rows {
        let mut one = Consumer::default();
        one.apply(r).unwrap();
        for rec in one.opened(&mut feed_keys).unwrap().into_values() {
            names.extend(rec.fields.get(&field("name")).cloned());
        }
    }
    assert!(names.contains(&text("Walt Two")) && names.contains(&text("Wanda Again")));
    assert!(!names.contains(&text("Wanda One")), "{names:?}");
}

/// Verifies: SCL-037
#[test]
fn a_commit_landing_after_the_pump_reads_the_head_waits_for_the_next_pump() {
    let dir = std::env::temp_dir().join(format!("strata-feed-cut-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("alpha.db");
    let _ = std::fs::remove_file(&path);
    let mut f = Fixture::with_db(strata_projections::ProjectionDb::open(&path, tenant()).unwrap());
    let mut keys = TestKeys::default();
    let mut sink = MemorySink::default();
    f.note("a", 1, None, None);
    pump(&f, &mut keys, &mut sink);
    f.note("b", 2, None, None);
    let head = f.state().revision.0;
    // Another request's commit path, on its own connection: it records the commit's schema
    // before the pump reads the journal.
    let other = strata_projections::ProjectionDb::open(&path, tenant()).unwrap();
    let mut fired = false;
    let now = f.now + 1;
    f.store.set_hook(move |call, inner| {
        if call == "load_at" && !fired {
            fired = true;
            step_into(inner, &other, now, editor(), new_note("late", "late")).unwrap();
        }
    });
    let rows = f.db.pump_feed(&f.store, &mut keys, &mut sink, 10_000);
    f.store.clear_hook();
    f.now = now;
    let rows = rows.expect("a commit past the head read is not the pump's to publish");
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|r| r.seq.revision <= head), "{rows:?}");
    let next = pump(&f, &mut keys, &mut sink);
    assert!(next
        .iter()
        .all(|r| r.seq.revision == head + 1 && r.seq.epoch == 1));
    assert_eq!(next.len(), 1);
    let mut c = Consumer::default();
    c.apply_all(&sink.batches.concat()).unwrap();
    assert_eq!(
        c.opened(&mut keys).unwrap(),
        readable_records(&f, &keys, &BTreeMap::new())
    );
    drop(f);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Verifies: SCL-038
#[test]
fn a_value_written_at_the_instant_of_its_erasure_is_never_sealed_again() {
    let mut f = personal_fixture();
    let mut keys = TestKeys::default();
    let mut sink = MemorySink::default();
    // The profile and its erasure share one instant.
    let at = f.now + 1;
    keys.ensure(&format!("{T}:writer1"));
    step_into(
        &f.store,
        &f.db,
        at,
        editor(),
        new_profile("writer1", "Wanda One", "basic"),
    )
    .unwrap();
    let (_, _, t) = step_into(&f.store, &f.db, at, owner(), erase_one("writer1")).unwrap();
    assert!(matches!(t.output, Output::Erased { more: false, .. }));
    keys.destroy(&format!("{T}:writer1"));
    f.now = at;
    // The subject is given a key again before the feed sees either commit.
    profile(&mut f, &mut keys, "writer1", "Wanda Again");
    let rows = pump(&f, &mut keys, &mut sink);
    let mut names = Vec::new();
    for r in &rows {
        let mut one = Consumer::default();
        one.apply(r).unwrap();
        for rec in one.opened(&mut keys).unwrap().into_values() {
            names.extend(rec.fields.get(&field("name")).cloned());
        }
    }
    assert!(names.contains(&text("Wanda Again")), "{names:?}");
    assert!(!names.contains(&text("Wanda One")), "{names:?}");
}

/// Verifies: SCL-037, SCL-038
#[test]
fn a_feed_through_the_sealed_store_finds_each_commit_by_its_stored_events() {
    // The journal's events hash is over the sealed events; the rows are published opened.
    let keys = SharedKeys::default();
    let inner: std::sync::Arc<dyn Store> =
        std::sync::Arc::new(strata_storage_api::memory::MemoryStore::with_nonces(
            std::sync::Arc::new(strata_storage_api::SeededNonces::new(7)),
        ));
    let store = strata_storage_api::sealed::SealedStore::new(
        inner.clone(),
        std::sync::Arc::new(keys.clone()),
    );
    let db = strata_projections::ProjectionDb::in_memory(tenant()).unwrap();
    let mut now = 10_000;
    setup_tenant(&store, &db, &mut now);
    let base = store
        .load_complete(&tenant())
        .unwrap()
        .tenant
        .unwrap()
        .schema
        .clone();
    now += 1;
    put_schema_into(&store, &db, now, personal_schema(&base));
    let mut sink = MemorySink::default();
    let mut feed_keys = keys.clone();
    let mut pump = |sink: &mut MemorySink| {
        db.pump_feed_with(&store, inner.as_ref(), &mut feed_keys, sink, 10_000)
            .unwrap()
    };
    pump(&mut sink);
    for (who, name) in [("writer1", "Wanda One"), ("writer2", "Walt Two")] {
        now += 1;
        step_into(&store, &db, now, editor(), new_profile(who, name, "basic")).unwrap();
    }
    let rows = pump(&mut sink);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows.iter().all(|r| r.seq.epoch == 1));
    assert!(!text_of(&rows).contains("Wanda One"));
    now += 1;
    step_into(&store, &db, now, owner(), erase_one("writer1")).unwrap();
    keys.0.lock().unwrap().destroy(&format!("{T}:writer1"));
    let rows = pump(&mut sink);
    assert!(rows
        .iter()
        .any(|r| matches!(r.body, FeedBody::Tombstone { .. })));
    let mut c = Consumer::default();
    c.apply_all(&sink.batches.concat()).unwrap();
    let mut open_keys = keys.clone();
    let names: Vec<Value> = c
        .opened(&mut open_keys)
        .unwrap()
        .into_values()
        .filter_map(|r| r.fields.get(&field("name")).cloned())
        .collect();
    assert!(names.contains(&text("Walt Two")), "{names:?}");
    assert!(!names.contains(&text("Wanda One")), "{names:?}");
}
