//! The warehouse feed through the kernel and a memory store: erasure as tombstones, restores as
//! markers and new epochs, redelivery, idempotent sequences, replay into a projection, and a
//! property test over random histories.

use crate::common::*;
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::feed::*;
use strata_projections::typed::Shape;
use strata_projections::Mode;
use strata_storage_api::Store;

/// The notes tenant with a `profile` type whose `name` is personal to the principal named in
/// `person`. Put into the schema directly: a schema change cannot declare personal data.
fn personal_fixture() -> Fixture {
    let mut f = Fixture::new();
    let mut schema = TenantSchema::clone(&f.state().schema);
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
    f.put_schema(schema);
    f
}

fn profile(f: &mut Fixture, who: &str, name: &str) -> RecordId {
    let (_, _, t) = f.step_as(
        editor(),
        Intent::CreateRecord {
            object: object("profile"),
            fields: BTreeMap::from([
                (field("person"), text(&format!("{T}:{who}"))),
                (field("name"), text(name)),
                (field("plan"), text("basic")),
            ]),
        },
    );
    created_id(&t)
}

fn erase_all(f: &mut Fixture, who: &str) {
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
            return;
        }
        resume = (next_object, next_after);
    }
}

/// Every record of the tenant, keyed as the consumer keys them.
fn store_records(f: &Fixture) -> BTreeMap<(ObjectTypeId, u64), Record> {
    f.state()
        .records
        .iter()
        .flat_map(|(o, m)| {
            m.values()
                .map(move |r| ((o.clone(), r.id.0), Record::clone(r)))
        })
        .collect()
}

fn pump(f: &Fixture, sink: &mut MemorySink) -> Vec<FeedRow> {
    f.db.pump_feed(&f.store, sink, 10_000).unwrap()
}

/// Verifies: SCL-038
#[test]
fn a_tombstone_removes_only_the_subjects_rows_below_it() {
    let mut f = personal_fixture();
    let mut sink = MemorySink::default();
    profile(&mut f, "writer1", "Wanda One");
    profile(&mut f, "writer2", "Walt Two");
    f.note("n", 1, None, None);
    let before = pump(&f, &mut sink);
    erase_all(&mut f, "writer1");
    // The subject is created again after the erasure.
    let again = profile(&mut f, "writer1", "Wanda Again");
    let after = pump(&f, &mut sink);
    let tomb = after
        .iter()
        .find(|r| matches!(&r.body, FeedBody::Tombstone { subject } if subject == "alpha:writer1"))
        .expect("a tombstone")
        .seq;
    let mut c = Consumer::default();
    c.apply_all(before.iter().chain(after.iter())).unwrap();
    for (seq, row) in &c.rows {
        if row.subjects().contains(&"alpha:writer1") {
            assert!(
                *seq > tomb,
                "a row of the subject below the tombstone survived: {row:?}"
            );
        }
    }
    let cur = c.current();
    assert_eq!(cur, store_records(&f));
    let recreated = &cur[&(object("profile"), again.0)];
    assert_eq!(recreated.fields[&field("name")], text("Wanda Again"));
    // Writer two's rows were not touched.
    assert!(cur
        .values()
        .any(|r| r.fields.get(&field("name")) == Some(&text("Walt Two"))));
    // Erasure race: the pre-erasure row of the subject delivered again after the tombstone.
    let stale = before
        .iter()
        .find(|r| r.subjects().contains(&"alpha:writer1"))
        .unwrap()
        .clone();
    c.apply(&stale).unwrap();
    assert_eq!(c.current(), store_records(&f));
    assert!(!c
        .current()
        .values()
        .any(|r| r.fields.get(&field("name")) == Some(&text("Wanda One"))));
}

/// Verifies: SCL-037
#[test]
fn delivering_rows_again_leaves_the_consumer_unchanged() {
    let mut f = personal_fixture();
    let mut sink = MemorySink::default();
    let p = profile(&mut f, "writer1", "Wanda");
    let n = f.note("n", 1, None, None);
    pump(&f, &mut sink);
    f.update_rank(n, 7);
    f.delete("profile", p);
    erase_all(&mut f, "writer2");
    pump(&f, &mut sink);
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
    assert_eq!(once.current(), store_records(&f));
}

#[test]
fn a_publisher_that_lost_its_progress_issues_the_same_sequences_again() {
    let mut f = personal_fixture();
    profile(&mut f, "writer1", "Wanda");
    f.note("n", 1, None, None);
    let mut sink = MemorySink::default();
    let first = pump(&f, &mut sink);
    // A crash after the sink's write and before the progress was recorded.
    f.db.connection()
        .execute_batch("DELETE FROM feed_state; DELETE FROM feed_published")
        .unwrap();
    let second = pump(&f, &mut sink);
    assert_eq!(first, second);
}

/// Verifies: SCL-039
#[test]
fn a_restore_starts_a_new_epoch_after_a_marker_naming_the_restored_position() {
    let mut f = personal_fixture();
    let mut sink = MemorySink::default();
    let a = f.note("a", 1, None, None);
    pump(&f, &mut sink);
    let snap = f
        .store
        .create_snapshot(&tenant(), "s", Timestamp(f.now))
        .unwrap();
    let restored = f.state().revision.0;
    f.update_rank(a, 50);
    f.note("lost", 2, None, None);
    pump(&f, &mut sink);
    let g = f.store.generation(&tenant()).unwrap();
    f.store
        .restore_snapshot(&tenant(), snap.id, g.as_ref())
        .unwrap();
    f.note("new-history", 3, None, None);
    let rows = pump(&f, &mut sink);
    // SCL-052: the marker comes first and names the restored position.
    assert_eq!(rows[0].body, FeedBody::Restore { restored });
    assert_eq!(rows[0].seq.epoch, 2);
    let all: Vec<FeedRow> = sink.batches.concat();
    for w in all.windows(2) {
        assert!(w[0].seq < w[1].seq, "{:?} then {:?}", w[0].seq, w[1].seq);
    }
    let mut c = Consumer::default();
    c.apply_all(&all).unwrap();
    assert_eq!(c.current(), store_records(&f));
    assert_eq!(
        c.current()[&(object("note"), a.0)].fields[&field("rank")],
        Value::Int(1)
    );
    assert_eq!(f.db.feed_status(&f.store).unwrap().epoch, 2);
}

#[test]
fn replaying_the_feed_file_rebuilds_the_projection() {
    let mut f = personal_fixture();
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
    f.db.pump_feed(&f.store, &mut sink, 25).unwrap();
    f.delete("note", ids[5]);
    while f.db.feed_status(&f.store).unwrap().pending > 0 {
        f.db.pump_feed(&f.store, &mut sink, 25).unwrap();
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
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, .. ProptestConfig::default() })]

    /// Random histories of writes, erasures, snapshots, restores and pumps, delivered with
    /// random redelivery: the consumer's copy is the store's records, sequences only rise, and
    /// no erased value survives its tombstone.
    #[test]
    fn the_consumer_copy_is_the_store_under_redelivery(steps in prop::collection::vec(step(), 1..28), redeliver in prop::collection::vec(any::<u16>(), 0..8)) {
        let mut f = personal_fixture();
        let mut sink = MemorySink::default();
        let mut snaps = Vec::new();
        let who = ["writer1", "writer2"];
        for s in steps {
            let live: Vec<(ObjectTypeId, RecordId)> = store_records(&f).keys().map(|(o, i)| (o.clone(), RecordId(*i))).collect();
            match s {
                Step::Profile(k) => { let nm = format!("name-{k}-{}", f.now); profile(&mut f, who[k as usize], &nm); }
                Step::Note(r) => { let s = format!("s{}", f.now); f.note(&s, r, None, None); }
                Step::Rank(i, r) => {
                    let notes: Vec<RecordId> = live.iter().filter(|(o, _)| *o == object("note")).map(|(_, i)| *i).collect();
                    if !notes.is_empty() { f.update_rank(notes[i as usize % notes.len()], r); }
                }
                Step::Delete(i) => {
                    if !live.is_empty() { let (o, id) = &live[i as usize % live.len()]; f.delete(o.as_str(), *id); }
                }
                Step::Erase(k) => erase_all(&mut f, who[k as usize]),
                Step::Snapshot => snaps.push(f.store.create_snapshot(&tenant(), "p", Timestamp(f.now)).unwrap().id),
                Step::Restore => {
                    if let Some(id) = snaps.last() {
                        let g = f.store.generation(&tenant()).unwrap();
                        f.store.restore_snapshot(&tenant(), *id, g.as_ref()).unwrap();
                    }
                }
                Step::Pump => { pump(&f, &mut sink); }
            }
        }
        pump(&f, &mut sink);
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
        prop_assert_eq!(c.current(), store_records(&f));
        for (seq, row) in &c.rows {
            for s in row.subjects() {
                if let Some(t) = c.tombstones.get(s) { prop_assert!(seq > t); }
            }
        }
        let _ = Arc::new(());
    }
}
