//! Field statistics kept in the commit (D-8705, ST-4): after every kind of write, and after a
//! restore, a store's statistics of a type equal a recount of the records it holds, and a named
//! query read is served by the plan they choose, with the rows a scan of the snapshot gives.
//! Not a row of the conformance table: the adapters' tests call [`statistics_follow_commits`].

use super::Pair;
use crate::{query_planned, Store};
use std::collections::BTreeMap;
use strata_kernel::query_plan::{chosen_plan, type_stats};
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
}
