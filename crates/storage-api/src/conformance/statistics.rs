//! Field statistics kept in the commit (D-8705, ST-4): after every kind of write, and after a
//! restore, a store's statistics of a type equal a recount of the records it holds, and a named
//! query read is served by the plan they choose, with the rows a scan of the snapshot gives.
//! Not a row of the conformance table: the adapters' tests call [`statistics_follow_commits`].

use super::Pair;
use crate::{query_planned, Store};
use std::collections::BTreeMap;
use strata_kernel::query_plan::{chosen_plan, plan_query, type_stats, QueryPlan};
use strata_kernel::testkit::*;
use strata_kernel::*;

fn recount(store: &dyn Store, tenant: &TenantId, object: &ObjectTypeId) -> query_plan::TypeStats {
    let state = store.load_complete(tenant).unwrap();
    let tenant = state.tenant.expect("the tenant exists");
    type_stats(tenant.records_of(object).map(|r| r.as_ref()))
}

fn agree(store: &dyn Store, what: &str) {
    let alpha = tenant_id("alpha");
    for name in ["note", "person"] {
        let kept = store
            .field_stats(&alpha, &object(name))
            .unwrap()
            .expect("the store keeps statistics");
        assert_eq!(
            kept,
            recount(store, &alpha, &object(name)),
            "{name} after {what}"
        );
    }
}

// Verifies: SCL-018
pub fn statistics_follow_commits(store: &dyn Store) {
    let mut pair = Pair::new(store);
    let alpha = tenant_id("alpha");
    let editor = || user("alpha:editor");
    agree(store, "the fixture");
    // A query whose statistics' plan is not the default one (checked after the restore).
    let filter = Expr::And(vec![
        eq(var(Scope::Record, "status"), lit("draft")),
        eq(var(Scope::Record, "slug"), Expr::Param("slug".into())),
    ]);
    let def = QueryDef {
        id: QueryId::new("draft_by_slug").unwrap(),
        object: object("note"),
        filter: Some(filter),
        params: ["slug".to_string()].into(),
        order: vec![],
        limit: None,
        aggregates: None,
        declared_fields: None,
        tree: None,
    };
    pair.ok(
        "alpha",
        user("alpha:owner"),
        Intent::ChangeSchema {
            changes: vec![SchemaChange::DefineQuery(def)],
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    let mut ids = Vec::new();
    for n in 0..12 {
        ids.push(pair.note("alpha", &format!("Note {n}"), &format!("slug-{n}")));
    }
    pair.ok(
        "alpha",
        editor(),
        Intent::CreateRecord {
            object: object("person"),
            fields: BTreeMap::from([(field("name"), text("Ada"))]),
        },
    );
    agree(store, "creates");
    for (n, id) in ids.iter().enumerate().take(6) {
        pair.ok(
            "alpha",
            editor(),
            Intent::UpdateRecord {
                object: object("note"),
                id: *id,
                fields: BTreeMap::from([
                    (field("rank"), Value::Int((n % 3) as i64)),
                    (
                        field("body"),
                        text(&"b".repeat(if n == 0 { 400 } else { 3 })),
                    ),
                ]),
                expected_version: None,
            },
        );
    }
    agree(store, "updates");
    let snapshot = store
        .create_snapshot(&alpha, "stats", Timestamp(pair.clock))
        .unwrap();
    for id in &ids[8..] {
        pair.ok(
            "alpha",
            editor(),
            Intent::DeleteRecord {
                object: object("note"),
                id: *id,
                expected_version: None,
            },
        );
    }
    agree(store, "deletes");
    let kept = store.field_stats(&alpha, &object("note")).unwrap().unwrap();
    assert_eq!(kept.records, 8);
    assert_eq!(kept.fields[&field("rank")].common[0], (Value::Int(0), 2));
    store.restore_snapshot(&alpha, snapshot.id, None).unwrap();
    agree(store, "a restore");
    assert_eq!(
        store
            .field_stats(&alpha, &object("note"))
            .unwrap()
            .unwrap()
            .records,
        12
    );

    // A read is served by the plan the kept statistics choose, with the rows of the snapshot.
    let schema = store
        .load(&alpha, &[])
        .unwrap()
        .tenant
        .unwrap()
        .schema
        .clone();
    let complete = store.load_complete(&alpha).unwrap();
    for (query, params) in [
        ("notes_by_rank", BTreeMap::new()),
        (
            "note_by_slug",
            BTreeMap::from([("slug".to_string(), text("slug-3"))]),
        ),
    ] {
        let Some(def) = schema.queries.get(&QueryId::new(query).unwrap()) else {
            continue;
        };
        let request = ReadRequest::Named {
            query: QueryId::new(query).unwrap(),
            params,
            page_size: Some(50),
            cursor: None,
        };
        let context = ctx("alpha", editor(), pair.clock);
        let (read, plan) = query_planned(store, &request, &context).unwrap();
        let kept = store.field_stats(&alpha, &def.object).unwrap();
        assert_eq!(plan, Some(chosen_plan(&schema, def, kept.as_ref())));
        let expected = strata_kernel::read(&complete, &request, &context).unwrap();
        assert_eq!(read.rows, expected.rows, "{query}");
    }

    // Every note is a draft and each slug is held once, so the slug's index serves the read,
    // not the status's the default plan takes.
    let def = &schema.queries[&QueryId::new("draft_by_slug").unwrap()];
    let by = |name: &str, value: Expr| match plan_query(
        &schema,
        &QueryDef {
            filter: Some(eq(var(Scope::Record, name), value)),
            ..def.clone()
        },
    ) {
        QueryPlan::Index(index) => QueryPlan::Index(index),
        other => panic!("{name} has an index plan, not {other:?}"),
    };
    assert_eq!(
        plan_query(&schema, def),
        by("status", lit("draft")),
        "the default plan"
    );
    let request = ReadRequest::Named {
        query: QueryId::new("draft_by_slug").unwrap(),
        params: BTreeMap::from([("slug".to_string(), text("slug-3"))]),
        page_size: Some(50),
        cursor: None,
    };
    let context = ctx("alpha", editor(), pair.clock);
    let (read, plan) = query_planned(store, &request, &context).unwrap();
    assert_eq!(
        plan,
        Some(by("slug", Expr::Param("slug".into()))),
        "the statistics' plan served the read"
    );
    let complete = store.load_complete(&alpha).unwrap();
    let expected = strata_kernel::read(&complete, &request, &context).unwrap();
    assert_eq!(read.rows, expected.rows);
    assert_eq!(read.rows.len(), 1);
}

fn operation(id: &str, input: (&str, FieldType), steps: Vec<TenantOperationStep>) -> SchemaChange {
    SchemaChange::DefineOperation(TenantOperationDef {
        id: TenantOperationId::new(id).unwrap(),
        label: id.into(),
        inputs: vec![TenantOperationInput {
            name: input.0.into(),
            ty: input.1,
            required: true,
            label: None,
        }],
        invokers: TenantOperationInvokers {
            signed_in: true,
            roles: Default::default(),
        },
        subject: None,
        conditions: vec![],
        steps,
        agent_policy: None,
    })
}

fn create(slug: Expr) -> TenantOperationStep {
    TenantOperationStep::CreateRecord {
        id: "made".into(),
        object: object("note"),
        fields: BTreeMap::from([(field("title"), lit("Made")), (field("slug"), slug)]),
    }
}

fn update(step: &str, record: &str, rank: i64) -> TenantOperationStep {
    TenantOperationStep::UpdateRecord {
        id: step.into(),
        object: object("note"),
        record: Expr::Param(record.into()),
        fields: BTreeMap::from([(field("rank"), Expr::Lit(Value::Int(rank)))]),
    }
}

fn delete(record: &str) -> TenantOperationStep {
    TenantOperationStep::DeleteRecord {
        id: "gone".into(),
        object: object("note"),
        record: Expr::Param(record.into()),
    }
}

/// A commit that writes one record more than once (an operation's steps) leaves the statistics
/// of the record's last state, each write counted against the one before it.
// Verifies: SCL-018
pub fn statistics_follow_multi_write_commits(store: &dyn Store) {
    let mut pair = Pair::new(store);
    let note_ref = FieldType::Ref {
        target: object("note"),
        on_delete: OnDelete::Restrict,
    };
    let slug = || Expr::Param("slug".into());
    pair.ok(
        "alpha",
        user("alpha:owner"),
        Intent::ChangeSchema {
            changes: vec![
                operation(
                    "create_update",
                    ("slug", FieldType::Str),
                    vec![create(slug()), update("ranked", "made", 7)],
                ),
                operation(
                    "create_delete",
                    ("slug", FieldType::Str),
                    vec![create(slug()), delete("made")],
                ),
                operation(
                    "update_update",
                    ("note", note_ref.clone()),
                    vec![update("first", "note", 1), update("second", "note", 2)],
                ),
                operation(
                    "update_delete",
                    ("note", note_ref),
                    vec![update("first", "note", 3), delete("note")],
                ),
            ],
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    let ids: Vec<RecordId> = (0..4)
        .map(|n| pair.note("alpha", &format!("Note {n}"), &format!("slug-{n}")))
        .collect();
    agree(store, "the notes");
    let invoke = |operation: &str, input: (&str, Value), key: &str| Intent::InvokeOperation {
        operation: TenantOperationId::new(operation).unwrap(),
        inputs: BTreeMap::from([(input.0.to_string(), input.1)]),
        idempotency_key: key.into(),
    };
    for (n, (operation, input)) in [
        ("create_update", ("slug", text("made-1"))),
        ("create_update", ("slug", text("made-2"))),
        ("update_update", ("note", Value::Ref(ids[0]))),
        ("update_update", ("note", Value::Ref(ids[1]))),
        ("update_delete", ("note", Value::Ref(ids[2]))),
        ("create_delete", ("slug", text("made-3"))),
    ]
    .into_iter()
    .enumerate()
    {
        pair.ok(
            "alpha",
            user("alpha:editor"),
            invoke(operation, input, &format!("k-{n}")),
        );
        agree(store, operation);
    }
    let kept = store
        .field_stats(&tenant_id("alpha"), &object("note"))
        .unwrap()
        .unwrap();
    assert_eq!(kept.records, 5);
    assert_eq!(kept.fields[&field("rank")].common[0], (Value::Int(2), 2));
}
