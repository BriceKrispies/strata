//! Bulk jobs and the archive tier, for every adapter (D-8712, D-8713). Not rows of the conformance
//! table: the adapters' tests call each case by name.

use super::Pair;
use crate::archive::{self, ArchiveRule};
use crate::bulk::{self, BatchSpec, BulkJob, BulkKind, Phase, Point};
use crate::{execute, query, Store};
use std::collections::{BTreeMap, BTreeSet};
use strata_kernel::query_plan::{IndexBound, IndexPosition};
use strata_kernel::testkit::*;
use strata_kernel::*;

const DAY: i64 = 86_400_000;

fn writer() -> Principal {
    user("alpha:writer1")
}

fn owner() -> Principal {
    Principal::User(principal_id("alpha:owner"))
}

fn notes(n: usize, tag: &str) -> Vec<Intent> {
    (0..n)
        .map(|i| new_note(&format!("{tag} {i}"), &format!("{tag}-{i}")))
        .collect()
}

fn slugs(store: &dyn Store) -> Vec<String> {
    let state = store.load_complete(&tenant_id("alpha")).unwrap();
    state
        .tenant
        .unwrap()
        .records_of(&object("note"))
        .map(|record| match record.get(&field("slug")) {
            Value::Str(slug) => slug.clone(),
            other => panic!("a note without a slug: {other:?}"),
        })
        .collect()
}

fn job<'a>(store: &'a dyn Store, id: &str, hook: Option<&'a dyn Fn(Point) -> bool>) -> BulkJob<'a> {
    BulkJob {
        store,
        id: id.into(),
        spec: BatchSpec {
            kind: BulkKind::Load,
            object: object("note"),
            bound: 10,
        },
        ctx: ctx("alpha", writer(), 50_000),
        maintained: bulk::standard_maintained(),
        hook,
    }
}

/// A bulk load of 25 notes in batches of 10, stopped at every point a crash can come and resumed:
/// every note is created exactly once, a batch is committed whole or not at all, the index is
/// withdrawn while the job runs and ready after it, and a lookup by the unique slug finds each
/// note the whole time.
// Verifies: SCL-040
pub fn bulk_load_resumes_after_a_stop_at_every_point(make: &dyn Fn() -> Box<dyn Store>) {
    let points = [
        Point::Withdrawn,
        Point::BeforeCommit(0),
        Point::AfterCommit(0),
        Point::BeforeCommit(1),
        Point::AfterCommit(1),
        Point::BeforeCommit(2),
        Point::AfterCommit(2),
        Point::Rebuilt(0),
    ];
    for point in points {
        let store = make();
        let store = store.as_ref();
        Pair::new(store);
        let before = slugs(store).len();
        let items = notes(25, "bulk");
        let stop = move |at: Point| at != point;
        let stopped = job(store, "load", Some(&stop))
            .run(&items)
            .expect_err("the hook stops the job");
        assert!(matches!(stopped, bulk::BulkError::Stopped(at) if at == point));
        // A batch is all or nothing: the notes are a whole number of batches.
        let created = slugs(store).len() - before;
        assert!(
            created % 10 == 0 || created == 25,
            "{point:?}: {created} notes"
        );
        if !matches!(point, Point::Rebuilt(_)) {
            assert_eq!(
                store.index_withdrawn(&tenant_id("alpha")).unwrap(),
                vec![object("note")],
                "{point:?}: the index is withdrawn while the job runs"
            );
        }
        // While withdrawn, a lookup by slug is answered from the records.
        if created > 0 {
            let need = StateNeed::ByField {
                object: object("note"),
                field: field("slug"),
                value: text("bulk-0"),
            };
            let found = store.load(&tenant_id("alpha"), &[need]).unwrap();
            assert_eq!(found.tenant.unwrap().records_of(&object("note")).count(), 1);
        }
        let done = job(store, "load", None)
            .run(&items)
            .expect("the job resumes");
        assert_eq!(done.phase, Phase::Done, "{point:?}");
        assert_eq!(done.done, 25);
        let all = slugs(store);
        let distinct: BTreeSet<&String> = all.iter().collect();
        assert_eq!(all.len(), before + 25, "{point:?}: each note once");
        assert_eq!(distinct.len(), all.len(), "{point:?}: no slug twice");
        assert!(store
            .index_withdrawn(&tenant_id("alpha"))
            .unwrap()
            .is_empty());
        // Ready again: the index answers a lookup of every slug.
        for i in 0..25 {
            let need = StateNeed::ByField {
                object: object("note"),
                field: field("slug"),
                value: text(&format!("bulk-{i}")),
            };
            let found = store.load(&tenant_id("alpha"), &[need]).unwrap();
            assert_eq!(found.tenant.unwrap().records_of(&object("note")).count(), 1);
        }
        // A finished job run again changes nothing.
        let again = job(store, "load", None).run(&items).unwrap();
        assert_eq!(again, done);
        assert_eq!(slugs(store).len(), before + 25);
    }
}

/// A batch whose commits do not all apply is applied not at all, and a batch that breaks a rule
/// stops its job, which says which batch and why.
// Verifies: SCL-040
pub fn a_batch_is_committed_whole_or_not_at_all(store: &dyn Store) {
    Pair::new(store);
    let alpha = tenant_id("alpha");
    let items = notes(3, "whole");
    let loaded = store.load_at(&alpha, &[]).unwrap();
    let generation = loaded.generation.unwrap();
    let revision = loaded.state.tenant.as_ref().unwrap().revision;
    let spec = BatchSpec {
        kind: BulkKind::Load,
        object: object("note"),
        bound: 3,
    };
    let state = store.load(&alpha, &bulk_needs(store, &items)).unwrap();
    let ctx = ctx("alpha", writer(), 60_000);
    let decided = strata_kernel::bulk::decide_batch(&state, &ctx, &spec, &items).unwrap();
    let mut commits = bulk::commits_of(&items, &ctx, &decided, generation, "x", "bulk:whole:0");
    commits[2].events.clear();
    assert!(store.commit_batch(&commits).is_err());
    let after = store.load_at(&alpha, &[]).unwrap();
    assert_eq!(
        after.state.tenant.unwrap().revision,
        revision,
        "nothing applied"
    );
    assert_eq!(after.generation, Some(generation));
    // A duplicate slug in batch 1 stops the job there, with the first batch committed.
    let mut clash = notes(12, "clash");
    clash[11] = new_note("again", "clash-0");
    let error = job(store, "clash", None)
        .run(&clash)
        .expect_err("a duplicate slug");
    assert!(
        matches!(error, bulk::BulkError::Refused { batch: 1, .. }),
        "{error}"
    );
    let progress = bulk::progress(store, &alpha, "clash").unwrap().unwrap();
    assert!(matches!(progress.phase, Phase::Failed { batch: 1, .. }));
    assert_eq!(
        slugs(store)
            .iter()
            .filter(|s| s.starts_with("clash-"))
            .count(),
        10
    );
}

/// A job stopped after its first batch and resumed by another principal who may create the same
/// records commits each batch once: the batch keys belong to the job, not to who runs it.
// Verifies: SCL-040
pub fn a_job_resumed_by_another_principal_commits_each_batch_once(
    make: &dyn Fn() -> Box<dyn Store>,
) {
    for point in [Point::AfterCommit(0), Point::AfterCommit(1)] {
        let store = make();
        let store = store.as_ref();
        Pair::new(store);
        let before = slugs(store).len();
        let items = notes(25, "handover");
        let stop = move |at: Point| at != point;
        job(store, "handover", Some(&stop))
            .run(&items)
            .expect_err("the hook stops the job");
        let mut resumed = job(store, "handover", None);
        resumed.ctx = ctx("alpha", user("alpha:editor"), 60_000);
        let done = resumed.run(&items).expect("the editor resumes the job");
        assert_eq!(done.phase, Phase::Done, "{point:?}");
        assert_eq!(done.done, 25);
        assert_eq!(slugs(store).len(), before + 25, "{point:?}: each note once");
    }
    // A type with no unique field, where only the batch keys stop a batch from being created twice.
    let store = make();
    let store = store.as_ref();
    let mut pair = Pair::new(store);
    with_events(&mut pair);
    pair.ok(
        "alpha",
        owner(),
        Intent::ChangeSchema {
            changes: vec![SchemaChange::DefinePolicy(PolicyDef {
                id: PolicyId::new("editors_manage_events").unwrap(),
                role: role("editor"),
                resource: Resource::Object(object("event")),
                actions: [Action::Read, Action::Create].into_iter().collect(),
                condition: None,
            })],
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    let items: Vec<Intent> = (0..25)
        .map(|i| Intent::CreateRecord {
            object: object("event"),
            fields: BTreeMap::from([(field("kind"), text("load")), (field("at"), Value::Time(i))]),
        })
        .collect();
    let stop = |at: Point| at != Point::AfterCommit(0);
    events_job(store, owner(), Some(&stop))
        .run(&items)
        .expect_err("the hook stops the job");
    let done = events_job(store, user("alpha:editor"), None)
        .run(&items)
        .expect("the editor resumes the job");
    assert_eq!(done.phase, Phase::Done);
    let events = store
        .load_complete(&tenant_id("alpha"))
        .unwrap()
        .tenant
        .unwrap()
        .records_of(&object("event"))
        .count();
    assert_eq!(events, 25, "each event once");
}

fn events_job<'a>(
    store: &'a dyn Store,
    principal: Principal,
    hook: Option<&'a dyn Fn(Point) -> bool>,
) -> BulkJob<'a> {
    BulkJob {
        store,
        id: "events".into(),
        spec: BatchSpec {
            kind: BulkKind::Load,
            object: object("event"),
            bound: 10,
        },
        ctx: ctx("alpha", principal, 60_000),
        maintained: bulk::standard_maintained(),
        hook,
    }
}

/// A job that stops for good gives back what it withdrew: a refused batch, a principal who may not
/// make the changes, a crash while the index is rebuilt after a refusal, and a job an operator
/// abandons each leave the index ready, answering lookups again.
pub fn a_stopped_job_restores_what_it_withdrew(make: &dyn Fn() -> Box<dyn Store>) {
    let alpha = tenant_id("alpha");
    let ready = |store: &dyn Store, stage: &str| {
        assert!(
            store.index_withdrawn(&alpha).unwrap().is_empty(),
            "{stage}: the index is ready again"
        );
    };
    // A duplicate slug in batch 1.
    let store = make();
    let store = store.as_ref();
    Pair::new(store);
    let mut clash = notes(12, "clash");
    clash[11] = new_note("again", "clash-0");
    job(store, "clash", None).run(&clash).expect_err("refused");
    ready(store, "refused batch");
    let need = StateNeed::ByField {
        object: object("note"),
        field: field("slug"),
        value: text("clash-3"),
    };
    let found = store.load(&alpha, &[need]).unwrap();
    assert_eq!(found.tenant.unwrap().records_of(&object("note")).count(), 1);
    // A principal with no right to create notes.
    let mut stranger = job(store, "stranger", None);
    stranger.ctx = ctx("alpha", user("alpha:nobody"), 60_000);
    stranger
        .run(&notes(3, "stranger"))
        .expect_err("unauthorized");
    ready(store, "unauthorized");
    // A crash after a refusal, before the rebuild: the next run rebuilds.
    let store = make();
    let store = store.as_ref();
    Pair::new(store);
    let crash = |at: Point| at != Point::Failed;
    let stopped = job(store, "clash", Some(&crash))
        .run(&clash)
        .expect_err("stopped before the rebuild");
    assert!(matches!(stopped, bulk::BulkError::Stopped(Point::Failed)));
    assert_eq!(store.index_withdrawn(&alpha).unwrap(), vec![object("note")]);
    let again = job(store, "clash", None).run(&clash).unwrap();
    assert!(matches!(again.phase, Phase::Failed { batch: 1, .. }));
    assert_eq!(
        again.rebuilt,
        vec!["record-index".to_string(), "summaries".to_string()]
    );
    ready(store, "resumed rebuild");
    // An operator abandons a job stopped between batches.
    let stop = |at: Point| at != Point::BeforeCommit(1);
    job(store, "left", Some(&stop))
        .run(&notes(25, "left"))
        .expect_err("stopped");
    assert_eq!(store.index_withdrawn(&alpha).unwrap(), vec![object("note")]);
    let abandoned = bulk::abandon(
        store,
        &ctx("alpha", owner(), 70_000),
        "left",
        bulk::standard_maintained(),
        "abandoned by an operator",
    )
    .unwrap();
    assert!(matches!(abandoned.phase, Phase::Failed { batch: 1, .. }));
    ready(store, "abandoned");
    let rerun = job(store, "left", None).run(&notes(25, "left")).unwrap();
    assert_eq!(rerun, abandoned, "an abandoned job stays abandoned");
    assert!(bulk::abandon(
        store,
        &ctx("alpha", owner(), 70_000),
        "none",
        bulk::standard_maintained(),
        "x"
    )
    .is_err());
}

fn bulk_needs(store: &dyn Store, items: &[Intent]) -> Vec<StateNeed> {
    let header = store.load(&tenant_id("alpha"), &[]).unwrap();
    strata_kernel::bulk::batch_needs(header.tenant.as_deref().map(|t| t.schema.as_ref()), items)
}

/// While a type's index is withdrawn, and after it is rebuilt, every need that reads the index is
/// answered as the kernel defines it over the complete state.
pub fn a_withdrawn_index_answers_from_the_records(store: &dyn Store) {
    let mut pair = Pair::new(store);
    let alpha = tenant_id("alpha");
    for i in 0..6 {
        pair.note(
            "alpha",
            if i % 2 == 0 { "A" } else { "B" },
            &format!("w{i}"),
        );
    }
    let needs = vec![
        StateNeed::ByField {
            object: object("note"),
            field: field("title"),
            value: text("A"),
        },
        StateNeed::ByFields {
            object: object("note"),
            fields: BTreeMap::from([(field("title"), text("B")), (field("slug"), text("w3"))]),
        },
        StateNeed::IndexPage {
            object: object("note"),
            field: field("title"),
            lower: IndexBound {
                value: text("A"),
                inclusive: true,
            },
            upper: IndexBound {
                value: text("A"),
                inclusive: true,
            },
            descending: false,
            after: None,
            limit: 2,
        },
        StateNeed::PairPage {
            object: object("note"),
            field: field("title"),
            value: text("B"),
            order: "$created_at".into(),
            descending: true,
            after: None,
            limit: 10,
        },
    ];
    let agree = |stage: &str| {
        let all = store.load_complete(&alpha).unwrap().tenant.unwrap();
        let records: Vec<_> = all.records_of(&object("note")).cloned().collect();
        for need in &needs {
            let expected: BTreeSet<RecordId> = crate::need_by_scan(&records, need)
                .into_iter()
                .map(|r| r.id)
                .collect();
            let got: BTreeSet<RecordId> = store
                .load(&alpha, std::slice::from_ref(need))
                .unwrap()
                .tenant
                .unwrap()
                .records_of(&object("note"))
                .map(|r| r.id)
                .collect();
            assert_eq!(got, expected, "{stage}: {need:?}");
        }
    };
    agree("ready");
    let generation = store.generation(&alpha).unwrap();
    store.index_withdraw(&alpha, &object("note")).unwrap();
    assert_eq!(
        store.generation(&alpha).unwrap(),
        generation,
        "no load result changed"
    );
    // Writes while withdrawn: a create, an update of the indexed field, a delete.
    let id = pair.note("alpha", "A", "w6");
    pair.ok(
        "alpha",
        writer(),
        Intent::UpdateRecord {
            object: object("note"),
            id,
            fields: BTreeMap::from([(field("title"), text("B"))]),
            expected_version: None,
        },
    );
    agree("withdrawn");
    let ready = store.index_rebuild(&alpha, &object("note")).unwrap();
    assert_eq!(
        ready,
        Some(store.load(&alpha, &[]).unwrap().tenant.unwrap().revision),
        "the ready commit is the revision the rebuild ran at"
    );
    assert!(store.index_withdrawn(&alpha).unwrap().is_empty());
    agree("rebuilt");
}

/// The schema of the archive cases: events that a rule archives a day after their time, each
/// naming the person it is about, whose address is personal to them; and three queries, one per
/// plan.
fn with_events(pair: &mut Pair) {
    let personal = FieldDef {
        personal: Some(PersonalDeclaration {
            kind: PersonalKind::EmailAddress,
            subject: DataSubject::Field {
                field: field("who"),
            },
            searchable: false,
        }),
        ..field_def("email", FieldType::Str, false)
    };
    let query = |id: &str, filter: Option<Expr>, params: &[&str], order: Vec<OrderKey>| {
        SchemaChange::DefineQuery(QueryDef {
            id: QueryId::new(id).unwrap(),
            object: object("event"),
            filter,
            params: params.iter().map(|p| p.to_string()).collect(),
            order,
            limit: None,
            aggregates: None,
            declared_fields: None,
            tree: None,
        })
    };
    pair.ok(
        "alpha",
        owner(),
        Intent::ChangeSchema {
            changes: vec![
                SchemaChange::DefineObject {
                    id: object("event"),
                    label: "Event".into(),
                },
                SchemaChange::DefineField {
                    object: object("event"),
                    field: field_def("kind", FieldType::Str, true),
                },
                SchemaChange::DefineField {
                    object: object("event"),
                    field: field_def("at", FieldType::Time, true),
                },
                SchemaChange::DefineField {
                    object: object("event"),
                    field: field_def("who", FieldType::Str, false),
                },
                SchemaChange::DefineField {
                    object: object("event"),
                    field: personal,
                },
                SchemaChange::SetRetention {
                    object: object("event"),
                    retention: RetentionRule {
                        days: 3650,
                        from: RetentionStart::Field { field: field("at") },
                    },
                },
                query(
                    "events_of_kind",
                    Some(eq(var(Scope::Record, "kind"), Expr::Param("k".into()))),
                    &["k"],
                    Vec::new(),
                ),
                query(
                    "events_since",
                    Some(Expr::Cmp(
                        CmpOp::Ge,
                        Box::new(var(Scope::Record, "at")),
                        Box::new(Expr::Param("t".into())),
                    )),
                    &["t"],
                    vec![OrderKey {
                        field: "at".into(),
                        descending: false,
                    }],
                ),
                query(
                    "events_not_of_kind",
                    Some(Expr::Cmp(
                        CmpOp::Ne,
                        Box::new(var(Scope::Record, "kind")),
                        Box::new(Expr::Param("k".into())),
                    )),
                    &["k"],
                    Vec::new(),
                ),
                query("events", None, &[], Vec::new()),
                SchemaChange::DefineQuery(QueryDef {
                    id: QueryId::new("event_counts").unwrap(),
                    object: object("event"),
                    filter: None,
                    params: Default::default(),
                    order: Vec::new(),
                    limit: None,
                    aggregates: Some(vec![AggregateDef {
                        id: AggregateId::new("count_all").unwrap(),
                        kind: AggregateKind::Count,
                        field: None,
                        group_by: None,
                        group_by_second: None,
                        n: None,
                        descending: false,
                        scan_bound: 100,
                        bucket: None,
                        maintained: None,
                    }]),
                    declared_fields: None,
                    tree: None,
                }),
            ],
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
}

fn event(pair: &mut Pair, kind: &str, at: i64, who: &str) -> RecordId {
    let transition = pair.ok(
        "alpha",
        owner(),
        Intent::CreateRecord {
            object: object("event"),
            fields: BTreeMap::from([
                (field("kind"), text(kind)),
                (field("at"), Value::Time(at)),
                (field("who"), text(who)),
                (field("email"), text(&format!("{who}@example.test"))),
            ]),
        },
    );
    match transition.output {
        Output::Record { id, .. } => id,
        other => panic!("unexpected output {other:?}"),
    }
}

fn rule() -> ArchiveRule {
    RetentionRule {
        days: 1,
        from: RetentionStart::Field { field: field("at") },
    }
}

/// Five old events and five new ones; the old ones archived. Returns the archived ids.
fn archived_events(store: &dyn Store) -> BTreeSet<RecordId> {
    let mut pair = Pair::new(store);
    with_events(&mut pair);
    let mut old = BTreeSet::new();
    for i in 0..5 {
        old.insert(event(
            &mut pair,
            "k",
            i,
            if i % 2 == 0 { "alpha:writer1" } else { "x" },
        ));
        event(&mut pair, "k", 10 * DAY + i, "x");
    }
    let alpha = tenant_id("alpha");
    archive::set_rule(store, &alpha, &object("event"), &rule()).unwrap();
    let before = store.generation(&alpha).unwrap();
    let moved = archive::run(
        store,
        &alpha,
        &object("event"),
        &rule(),
        Timestamp(10 * DAY),
    )
    .unwrap();
    assert_eq!(moved.moved.iter().copied().collect::<BTreeSet<_>>(), old);
    assert_ne!(
        store.generation(&alpha).unwrap(),
        before,
        "loads changed: a new generation"
    );
    old
}

fn named(query_id: &str, params: &[(&str, Value)]) -> ReadRequest {
    ReadRequest::Named {
        query: QueryId::new(query_id).unwrap(),
        params: params
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect(),
        page_size: Some(200),
        cursor: None,
    }
}

/// Archived records leave every synchronous read: no load (complete, by id, by page, by field,
/// by index or pair page) returns one, no named query's plan (index, range, scan, window) sees
/// one, and a read by id finds nothing. The report path reads exactly them.
// Verifies: SCL-043
pub fn archived_records_leave_every_synchronous_read(store: &dyn Store) {
    let old = archived_events(store);
    let alpha = tenant_id("alpha");
    let event_ids = |state: &State| -> BTreeSet<RecordId> {
        state
            .tenant
            .as_deref()
            .map(|t| t.records_of(&object("event")).map(|r| r.id).collect())
            .unwrap_or_default()
    };
    let complete = store.load_complete(&alpha).unwrap();
    assert_eq!(event_ids(&complete).len(), 5);
    assert!(event_ids(&complete).is_disjoint(&old));
    let mut needs: Vec<StateNeed> = old
        .iter()
        .map(|id| StateNeed::Record {
            object: object("event"),
            id: *id,
        })
        .collect();
    needs.extend([
        StateNeed::AllOf(object("event")),
        StateNeed::PageOf {
            object: object("event"),
            after: None,
            limit: 200,
        },
        StateNeed::ByField {
            object: object("event"),
            field: field("kind"),
            value: text("k"),
        },
        StateNeed::ByFields {
            object: object("event"),
            fields: BTreeMap::from([(field("kind"), text("k")), (field("who"), text("x"))]),
        },
        StateNeed::IndexPage {
            object: object("event"),
            field: field("at"),
            lower: IndexBound {
                value: Value::Time(i64::MIN),
                inclusive: true,
            },
            upper: IndexBound {
                value: Value::Time(i64::MAX),
                inclusive: true,
            },
            descending: false,
            after: None::<IndexPosition>,
            limit: 200,
        },
        StateNeed::PairPage {
            object: object("event"),
            field: field("kind"),
            value: text("k"),
            order: "$created_at".into(),
            descending: false,
            after: None,
            limit: 200,
        },
    ]);
    for need in &needs {
        let state = store.load(&alpha, std::slice::from_ref(need)).unwrap();
        assert!(
            event_ids(&state).is_disjoint(&old),
            "{need:?} returned an archived record"
        );
    }
    let reader = ctx("alpha", owner(), 20 * DAY);
    let requests = [
        named("events_of_kind", &[("k", text("k"))]),
        named("events_since", &[("t", Value::Time(i64::MIN + 1))]),
        named("events_not_of_kind", &[("k", text("none"))]),
        named("events", &[]),
        ReadRequest::Records {
            object: object("event"),
            ids: old.iter().copied().collect(),
        },
    ];
    for request in &requests {
        let rows: BTreeSet<RecordId> = match query(store, request, &reader) {
            Ok(result) => result.rows.iter().map(|r| r.id).collect(),
            Err(_) => BTreeSet::new(),
        };
        assert!(
            rows.is_disjoint(&old),
            "{request:?} returned an archived record"
        );
        if !matches!(request, ReadRequest::Records { .. }) {
            assert_eq!(
                rows.len(),
                5,
                "{request:?} returns the five records in the state"
            );
        }
    }
    // Counts and aggregates see the records in the state only.
    assert_eq!(
        store
            .segment_subject_count(&alpha, &object("event"))
            .unwrap(),
        5,
        "the subjects a predicate evaluates leave out archived records"
    );
    let request = AggregateRequest {
        query: QueryId::new("event_counts").unwrap(),
        aggregate: AggregateId::new("count_all").unwrap(),
        params: BTreeMap::new(),
        filter: BTreeMap::new(),
    };
    let header = store.load(&alpha, &[]).unwrap();
    let wanted = aggregates::needs(&header.tenant.as_deref().unwrap().schema, &request);
    let state = store.load(&alpha, &wanted).unwrap();
    let counted = aggregates::run(&state, &request, &reader).unwrap();
    assert_eq!(
        counted.groups.first().and_then(|group| group.value.clone()),
        Some(Value::Int(5)),
        "an aggregate counts the records in the state"
    );
    // An update of an archived record finds no record to update.
    let update = execute(
        store,
        &Intent::UpdateRecord {
            object: object("event"),
            id: *old.iter().next().unwrap(),
            fields: BTreeMap::from([(field("kind"), text("j"))]),
            expected_version: None,
        },
        &reader,
    );
    assert!(update.is_err());
    // The report path reads the archived records, in pages, and nothing else.
    let mut seen = BTreeSet::new();
    let mut after = None;
    loop {
        let page = archive::report_page(store, &alpha, &object("event"), after, 2).unwrap();
        seen.extend(page.records.iter().map(|r| r.id));
        match page.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    assert_eq!(seen, old);
    assert_eq!(
        store.archive_counts(&alpha).unwrap(),
        vec![(object("event"), 5)]
    );
}

/// An erasure reaches archived records: the subject's personal field is removed from each archived
/// record that names them, as the kernel removes it from a stored record, others are untouched, and
/// a second erasure changes nothing.
// Verifies: SCL-044
pub fn erasure_reaches_archived_records(store: &dyn Store) {
    let old = archived_events(store);
    let alpha = tenant_id("alpha");
    let subject = principal_id("alpha:writer1");
    // The subject has no stored record, only archived ones: those are evidence enough.
    assert!(archive::holds_subject(store, &alpha, &subject).unwrap());
    let nobody = principal_id("alpha:nobody");
    assert!(!archive::holds_subject(store, &alpha, &nobody).unwrap());
    assert!(!archive::holds_subject(store, &tenant_id("beta"), &subject).unwrap());
    let exported = archive::subject_records(store, &alpha, &subject).unwrap();
    assert_eq!(
        exported.iter().map(|r| r.id).collect::<BTreeSet<_>>().len(),
        3,
        "the export holds the three archived events of the subject"
    );
    assert!(exported
        .iter()
        .all(|r| r.fields.get(&field("email")) == Some(&text("alpha:writer1@example.test"))));
    let changed =
        archive::erase_subject(store, &alpha, &subject, &[], Timestamp(11 * DAY)).unwrap();
    assert_eq!(
        changed, 3,
        "the three archived events that name the subject"
    );
    let page = archive::report_page(store, &alpha, &object("event"), None, 100).unwrap();
    assert_eq!(page.records.len(), old.len());
    for record in &page.records {
        let names_subject = record.get(&field("who")) == &text("alpha:writer1");
        assert_eq!(
            record.get(&field("email")).is_null(),
            names_subject,
            "record {}: the address is gone exactly when it was the subject's",
            record.id
        );
        if names_subject {
            assert_eq!(record.version, 2, "an erased record's version is raised");
        }
    }
    assert_eq!(
        archive::erase_subject(store, &alpha, &subject, &[], Timestamp(12 * DAY)).unwrap(),
        0,
        "nothing is left to erase"
    );
    assert!(
        archive::subject_records(store, &alpha, &subject)
            .unwrap()
            .is_empty(),
        "the export of an erased subject holds nothing of the archive"
    );
    // A legal hold on the type keeps its archived records as they are.
    let other = principal_id("x");
    assert_eq!(
        archive::erase_subject(
            store,
            &alpha,
            &other,
            &[object("event")],
            Timestamp(12 * DAY)
        )
        .unwrap(),
        0,
        "a held type is not erased"
    );
    assert_eq!(
        archive::erase_subject(store, &alpha, &other, &[], Timestamp(12 * DAY)).unwrap(),
        2,
        "the two archived events of the other person, once the hold is gone"
    );
}

/// A schema change cannot leave archived records behind: a change to the shape of a type with
/// archived records (rename, remove, move or retype a field, a new unique rule) is refused with
/// the reason, so erasure and retention still read them with the type's definition; and removing
/// the type with its records deletes its archived records too.
// Verifies: SCL-044
pub fn schema_changes_do_not_strand_archived_records(store: &dyn Store) {
    let old = archived_events(store);
    let alpha = tenant_id("alpha");
    let change = |changes: Vec<SchemaChange>| {
        execute(
            store,
            &Intent::ChangeSchema {
                changes,
                expected_version: None,
                existing: ExistingData::Reject,
            },
            &ctx("alpha", owner(), 11 * DAY),
        )
    };
    let refused = [
        SchemaChange::RenameField {
            object: object("event"),
            from: field("email"),
            to: field("contact"),
        },
        SchemaChange::RemoveField {
            object: object("event"),
            field: field("email"),
        },
        SchemaChange::RetypeField {
            object: object("event"),
            field: field("who"),
            ty: FieldType::Str,
            encode: var(Scope::Record, "who"),
            decode: var(Scope::Record, "who"),
            deprecation_ends: None,
        },
        SchemaChange::DefineField {
            object: object("event"),
            field: FieldDef {
                unique: true,
                ..field_def("who", FieldType::Str, false)
            },
        },
        // A redefinition that changes only the type, not uniqueness.
        SchemaChange::DefineField {
            object: object("event"),
            field: field_def("who", FieldType::Int, false),
        },
        SchemaChange::MoveField {
            object: object("event"),
            field: field("email"),
            via: field("who"),
            to_field: field("email"),
        },
        SchemaChange::DefineUnique {
            object: object("event"),
            unique: UniqueDef {
                id: ConstraintId::new("one_per_kind_and_time").unwrap(),
                fields: vec![field("kind"), field("at")],
                message: "one event of a kind at a time".into(),
            },
        },
        SchemaChange::RemoveObject {
            id: object("event"),
            delete_records: false,
        },
    ];
    for refused in refused {
        let error = change(vec![refused.clone()]).expect_err("an archived type keeps its shape");
        assert!(
            error.to_string().contains("archived record(s)"),
            "{refused:?}: {error}"
        );
    }
    // A change of another type, and a new field of this one, are made.
    change(vec![SchemaChange::DefineField {
        object: object("event"),
        field: field_def("place", FieldType::Str, false),
    }])
    .expect("a new field leaves the archived records as they are");
    // Erasure still reaches the archived records under the definition they were archived with.
    let subject = principal_id("alpha:writer1");
    assert_eq!(
        archive::erase_subject(store, &alpha, &subject, &[], Timestamp(11 * DAY)).unwrap(),
        3
    );
    // Removing the type with its records deletes the archived ones.
    let mut removal: Vec<SchemaChange> = [
        "events_of_kind",
        "events_since",
        "events_not_of_kind",
        "events",
        "event_counts",
    ]
    .iter()
    .map(|id| SchemaChange::RemoveQuery(QueryId::new(*id).unwrap()))
    .collect();
    removal.push(SchemaChange::RemoveObject {
        id: object("event"),
        delete_records: true,
    });
    change(removal).expect("the type goes with its records");
    assert!(store.archive_counts(&alpha).unwrap().is_empty());
    let page = archive::report_page(store, &alpha, &object("event"), None, 100).unwrap();
    assert!(
        page.records.is_empty(),
        "{} archived records left",
        old.len()
    );
}

/// The archive is tied to retention: a rule is refused for a type deleted before the rule would
/// move it, for a type with a unique field, for a type another refers to, and for a type with a
/// file field; and the retention of a type deletes its archived records when it ends.
pub fn the_archive_follows_retention(store: &dyn Store) {
    let alpha = tenant_id("alpha");
    let old = archived_events(store);
    let long = |days| RetentionRule {
        days,
        from: RetentionStart::Field { field: field("at") },
    };
    let unique = archive::set_rule(store, &alpha, &object("note"), &long(1)).unwrap_err();
    assert!(unique.to_string().contains("unique"), "{unique}");
    // Retention of 30 days from the event's time: the old events are past it at day 31.
    execute(
        store,
        &Intent::ChangeSchema {
            changes: vec![SchemaChange::SetRetention {
                object: object("event"),
                retention: long(30),
            }],
            expected_version: None,
            existing: ExistingData::Reject,
        },
        &ctx("alpha", owner(), 20 * DAY),
    )
    .unwrap();
    let shorter = archive::set_rule(store, &alpha, &object("event"), &long(40)).unwrap_err();
    assert!(
        shorter.to_string().contains("deleted after 30 days"),
        "{shorter}"
    );
    assert_eq!(
        archive::expire(store, &alpha, Timestamp(20 * DAY), &|_, _| false).unwrap(),
        0
    );
    // A hold on a person keeps their archived records past retention; the others go.
    let held =
        |_: &ObjectTypeDef, record: &Record| record.get(&field("who")) == &text("alpha:writer1");
    assert_eq!(
        archive::expire(store, &alpha, Timestamp(31 * DAY), &held).unwrap(),
        2
    );
    assert_eq!(
        store.archive_counts(&alpha).unwrap(),
        vec![(object("event"), 3)]
    );
    let left = archive::report_page(store, &alpha, &object("event"), None, 100).unwrap();
    assert!(left
        .records
        .iter()
        .all(|record| record.get(&field("who")) == &text("alpha:writer1")));
    assert_eq!(
        archive::expire(store, &alpha, Timestamp(31 * DAY), &|_, _| false).unwrap(),
        3,
        "released, they go too"
    );
    assert_eq!(old.len(), 5);
    assert!(store.archive_counts(&alpha).unwrap().is_empty());
    // A type with a file field is not archived: a person's files are erased, and a file's
    // references found, through the records loads return.
    execute(
        store,
        &Intent::ChangeSchema {
            changes: vec![SchemaChange::DefineField {
                object: object("event"),
                field: field_def(
                    "photo",
                    FieldType::File {
                        media_types: vec!["image/png".into()],
                        max_bytes: 1 << 20,
                        renditions: Vec::new(),
                    },
                    false,
                ),
            }],
            expected_version: None,
            existing: ExistingData::Reject,
        },
        &ctx("alpha", owner(), 32 * DAY),
    )
    .unwrap();
    let files = archive::set_rule(store, &alpha, &object("event"), &rule()).unwrap_err();
    assert!(files.to_string().contains("holds files"), "{files}");
    let run = archive::run(
        store,
        &alpha,
        &object("event"),
        &rule(),
        Timestamp(40 * DAY),
    );
    assert!(run.is_err(), "a rule kept before the field moves nothing");
}

/// A bulk job over a type with maintained summaries (D-8712 with D-8707): the summaries are among
/// what the job defers, every batch keeps them, and after the job each equals its recount from
/// every record, stopped and resumed or not. A summary that a batch could not keep fails the job's
/// rebuild step.
// Verifies: SCL-040, SCL-022
pub fn bulk_jobs_keep_maintained_summaries(make: &dyn Fn() -> Box<dyn Store>) {
    for stop_at in [None, Some(Point::AfterCommit(1))] {
        let store = make();
        let store = store.as_ref();
        let mut pair = Pair::new(store);
        let query = QueryDef {
            id: QueryId::new("note_stats").unwrap(),
            object: object("note"),
            filter: None,
            params: Default::default(),
            order: vec![],
            limit: None,
            aggregates: Some(vec![AggregateDef {
                id: AggregateId::new("count_by_status").unwrap(),
                kind: AggregateKind::Count,
                field: None,
                group_by: Some(field("status")),
                group_by_second: None,
                n: None,
                descending: false,
                scan_bound: 10_000,
                bucket: None,
                maintained: Some(SummaryDecl {
                    audience: BTreeSet::from([role("writer")]),
                    fan_out: None,
                }),
            }]),
            declared_fields: Some(vec![field("status")]),
            tree: None,
        };
        pair.note("alpha", "Before", "before");
        pair.ok(
            "alpha",
            owner(),
            Intent::ChangeSchema {
                changes: vec![SchemaChange::DefineQuery(query)],
                expected_version: None,
                existing: ExistingData::Reject,
            },
        );
        let items = notes(25, "summed");
        if let Some(point) = stop_at {
            let stop = move |at: Point| at != point;
            job(store, "summed", Some(&stop))
                .run(&items)
                .expect_err("the hook stops the job");
        }
        let done = job(store, "summed", None)
            .run(&items)
            .expect("the job ends");
        assert_eq!(done.phase, Phase::Done, "{stop_at:?}");
        assert!(done.withdrawn.iter().any(|n| n == "summaries"), "{done:?}");
        assert!(done.rebuilt.iter().any(|n| n == "summaries"), "{done:?}");
        let key = strata_kernel::summary::key("note_stats", "count_by_status");
        let found = crate::summaries::recount(store, &tenant_id("alpha"), &key, 7)
            .unwrap()
            .expect("declared");
        assert_eq!(found.examined, 26, "{stop_at:?}");
        assert!(found.equal(), "{stop_at:?}: {:?}", found.differences());
    }
}

/// A type with a maintained summary takes no archive rule (D-8713 with D-8707): a move takes
/// records out of the state without a commit, so the summary would keep counting them.
// Verifies: SCL-043, SCL-022
pub fn archive_rules_refuse_types_with_summaries(store: &dyn Store) {
    let mut pair = Pair::new(store);
    with_events(&mut pair);
    let held = store
        .load(&tenant_id("alpha"), &[])
        .unwrap()
        .tenant
        .unwrap();
    let mut schema = TenantSchema::clone(&held.schema);
    assert_eq!(archive::refusal(&schema, &object("event"), &rule()), None);
    let mut counted = schema.queries[&QueryId::new("event_counts").unwrap()].clone();
    for agg in counted.aggregates.iter_mut().flatten() {
        agg.maintained = Some(SummaryDecl {
            audience: BTreeSet::from([role("writer")]),
            fan_out: None,
        });
    }
    schema.queries.insert(counted.id.clone(), counted);
    let why = archive::refusal(&schema, &object("event"), &rule()).expect("refused");
    assert!(why.contains("event_counts.count_all"), "{why}");
}
