//! Per-tenant query budgets (SCL-042, D-8712): scan, time and plan cost per minute, refused at the
//! bound with `throttled`, naming when the next read is permitted.

use std::path::PathBuf;
use std::sync::Arc;
use strata_backend::app::{App, Config};
use strata_backend::query_budget::{
    self, plan_budget, view_charge, BoundCost, Charge, CostModel, Meter, Spent,
};
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_protocol::api::ErrorCode;
use strata_storage_api::memory::MemoryStore;

fn config() -> Config {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        service_token: "test-service-token-0123456789abcdef".into(),
        dev: true,
        tenants_dir: root.join("tenants"),
        lean_dir: root.join("lean"),
        session_ttl_ms: 3_600_000,
        session_idle_ms: 3_600_000,
        throttle: Default::default(),
        passkey_challenge_ttl_ms: 300_000,
        link_ttl_ms: 900_000,
        mail: Arc::new(strata_backend::mail::DevSink::memory()),
        federation: Arc::new(strata_backend::signin::oidc::Federation::none()),
        factors: Default::default(),
        limits: Default::default(),
    }
}

/// A minute starts at 120000 ms; the next at 180000 ms.
const MINUTE: i64 = 120_000;

/// Five reads of a fifth of the standard plan's plan-cost budget each are admitted
/// in a minute, the sixth is refused as spent plan cost with the start of the next minute, and is
/// admitted then.
// Verifies: SCL-042
#[test]
fn a_read_past_the_plan_cost_budget_is_refused_until_the_next_minute() {
    let meter = Meter::default();
    let budget = plan_budget("standard");
    let alpha = tenant_id("alpha");
    let charge = Charge {
        scan: 1,
        cost: budget.cost.unwrap() / 5,
    };
    for i in 0..5 {
        meter
            .admit(&alpha, &budget, charge, Timestamp(MINUTE + i))
            .expect("within the budget");
    }
    let refused = meter
        .admit(&alpha, &budget, charge, Timestamp(MINUTE + 59_999))
        .expect_err("the sixth is past the budget");
    assert_eq!(refused.spent, Spent::Cost);
    assert_eq!(refused.retry_at, Some(Timestamp(180_000)));
    // Nothing was charged for the refusal: the same read is refused for the same reason.
    let again = meter.admit(&alpha, &budget, charge, Timestamp(MINUTE + 59_999));
    assert_eq!(again.unwrap_err().spent, Spent::Cost);
    // Another tenant has a budget of its own, inside the minute alpha has spent.
    for i in 0..5 {
        meter
            .admit(
                &tenant_id("beta"),
                &budget,
                charge,
                Timestamp(MINUTE + 59_999 - i),
            )
            .expect("beta's own budget");
    }
    meter
        .admit(&alpha, &budget, charge, Timestamp(180_000))
        .expect("a new minute, a new budget");
}

/// A refused read leaves the window as it was: four reads of a fifth of the budget and a refused
/// one of two fifths leave room for exactly one more fifth.
// Verifies: SCL-042
#[test]
fn a_refused_read_is_not_charged() {
    let meter = Meter::default();
    let budget = plan_budget("standard");
    let alpha = tenant_id("alpha");
    let cost = |cost| Charge { scan: 0, cost };
    let fifth = budget.cost.unwrap() / 5;
    for i in 0..4 {
        meter
            .admit(&alpha, &budget, cost(fifth), Timestamp(MINUTE + i))
            .expect("within the budget");
    }
    let refused = meter
        .admit(&alpha, &budget, cost(2 * fifth), Timestamp(MINUTE + 10))
        .expect_err("past the budget");
    assert_eq!(refused.spent, Spent::Cost);
    meter
        .admit(&alpha, &budget, cost(fifth), Timestamp(MINUTE + 11))
        .expect("the refusal took nothing from the window");
    meter
        .admit(&alpha, &budget, cost(1), Timestamp(MINUTE + 12))
        .expect_err("the window is now exactly spent");
}

/// At the bound from both sides: a charge that brings the scan to exactly its allowance is
/// admitted, and one more record is refused.
// Verifies: SCL-042
#[test]
fn the_scan_budget_admits_exactly_its_bound() {
    let meter = Meter::default();
    let budget = plan_budget("standard");
    let alpha = tenant_id("alpha");
    meter
        .admit(
            &alpha,
            &budget,
            Charge {
                scan: budget.scan.unwrap() - 1,
                cost: 0,
            },
            Timestamp(MINUTE),
        )
        .unwrap();
    meter
        .admit(
            &alpha,
            &budget,
            Charge { scan: 1, cost: 0 },
            Timestamp(MINUTE + 1),
        )
        .expect("exactly the bound");
    let refused = meter
        .admit(
            &alpha,
            &budget,
            Charge { scan: 1, cost: 0 },
            Timestamp(MINUTE + 2),
        )
        .expect_err("one past the bound");
    assert_eq!(refused.spent, Spent::Scan);
    assert_eq!(refused.retry_at, Some(Timestamp(180_000)));
}

/// The standard plan's time budget is 60000 ms a minute: reads that took 59999 ms leave room for
/// another, and once 60000 ms are spent the next read is refused until the next minute.
// Verifies: SCL-042
#[test]
fn the_time_budget_refuses_once_spent() {
    let meter = Meter::default();
    let budget = plan_budget("standard");
    let alpha = tenant_id("alpha");
    let none = Charge::default();
    meter.spend_time(&alpha, 59_999, Timestamp(MINUTE));
    meter
        .admit(&alpha, &budget, none, Timestamp(MINUTE + 1))
        .expect("time left");
    meter.spend_time(&alpha, 1, Timestamp(MINUTE + 2));
    let refused = meter
        .admit(&alpha, &budget, none, Timestamp(MINUTE + 3))
        .expect_err("the time is spent");
    assert_eq!(refused.spent, Spent::Time);
    assert_eq!(refused.retry_at, Some(Timestamp(180_000)));
    meter
        .admit(&alpha, &budget, none, Timestamp(180_000))
        .unwrap();
    // An enterprise plan has no query budget.
    let unlimited = plan_budget("enterprise");
    meter.spend_time(&alpha, 10_000_000, Timestamp(180_001));
    meter
        .admit(
            &alpha,
            &unlimited,
            Charge {
                scan: u64::MAX / 2,
                cost: 0,
            },
            Timestamp(180_002),
        )
        .unwrap();
}

/// Through the application: a tenant that has spent its budget is refused with `throttled`, and
/// the message names the time the next read is permitted.
// Verifies: SCL-042
#[test]
fn the_application_refuses_a_spent_budget_with_throttled_and_the_time() {
    let app = App::new(config(), Arc::new(MemoryStore::new()));
    app.set_clock(Arc::new(|| Timestamp(MINUTE + 30_000)));
    let alpha = tenant_id("alpha");
    let half = Charge {
        scan: 0,
        cost: plan_budget("standard").cost.unwrap() / 2,
    };
    drop(query_budget::admit(&app, &alpha, half).unwrap());
    drop(query_budget::admit(&app, &alpha, half).unwrap());
    let refused = match query_budget::admit(&app, &alpha, half) {
        Err(error) => error,
        Ok(_) => panic!("the budget is spent"),
    };
    assert_eq!(refused.0.code, ErrorCode::Throttled);
    assert!(
        refused.0.message.contains("plan cost") && refused.0.message.contains("180000"),
        "{}",
        refused.0.message
    );
}

/// A charge is a function of the schema and the request, decided before any record is read: the
/// same for an empty tenant and a full one, and higher for a scan than for an index plan.
#[test]
fn a_charge_is_computed_from_the_schema_alone() {
    let world = notes_world();
    let schema = world
        .state(&tenant_id("alpha"))
        .tenant
        .unwrap()
        .schema
        .clone();
    let by_slug = QueryDef {
        id: QueryId::new("by_slug").unwrap(),
        object: object("note"),
        filter: Some(eq(var(Scope::Record, "slug"), Expr::Param("s".into()))),
        params: ["s".to_string()].into(),
        order: Vec::new(),
        limit: None,
        aggregates: None,
        declared_fields: None,
        tree: None,
    };
    let scan = QueryDef {
        id: QueryId::new("not_slug").unwrap(),
        filter: Some(Expr::Cmp(
            CmpOp::Ne,
            Box::new(var(Scope::Record, "slug")),
            Box::new(Expr::Param("s".into())),
        )),
        ..by_slug.clone()
    };
    let indexed = BoundCost.charge(&schema, &by_slug);
    let scanned = BoundCost.charge(&schema, &scan);
    assert_eq!(
        indexed,
        Charge {
            scan: 1_600,
            cost: 1_600
        }
    );
    assert_eq!(
        scanned,
        Charge {
            scan: 10_000,
            cost: 20_000
        }
    );
    let view = ViewDef {
        id: ViewId::new("notes").unwrap(),
        route: "/notes".into(),
        title: "Notes".into(),
        sections: Default::default(),
    };
    assert_eq!(view_charge(&schema, &view, &BoundCost), Charge::default());
}

/// A charge past the whole budget is refused in every minute, also an empty one, and never with a
/// retry time: a view of one scan section more than the standard cost allowance holds is refused
/// as invalid, while one of exactly the allowance is admitted.
// Verifies: SCL-042
#[test]
fn a_read_costing_more_than_the_whole_budget_is_refused_without_a_retry_time() {
    let meter = Meter::default();
    let budget = plan_budget("standard");
    let alpha = tenant_id("alpha");
    let charge_of = |sections: u64| Charge {
        scan: 10_000 * sections,
        cost: 20_000 * sections,
    };
    let whole = budget.cost.unwrap() / 20_000;
    for minute in [MINUTE, MINUTE + 60_000, MINUTE + 120_000] {
        let refused = meter
            .admit(&alpha, &budget, charge_of(whole + 1), Timestamp(minute))
            .expect_err("past the whole budget");
        // Its scan and its cost are both past their allowances (a scan costs twice its records).
        assert!(
            matches!(refused.spent, Spent::Scan | Spent::Cost),
            "{:?}",
            refused.spent
        );
        assert_eq!(refused.retry_at, None, "no minute admits it");
    }
    meter
        .admit(
            &alpha,
            &budget,
            charge_of(whole),
            Timestamp(MINUTE + 120_001),
        )
        .expect("exactly the whole budget");
    let api = query_budget::Refusal {
        spent: Spent::Cost,
        retry_at: None,
    }
    .into_api(Timestamp(MINUTE));
    assert_eq!(api.0.code, ErrorCode::Invalid);
    assert!(api.0.message.contains("every minute"), "{}", api.0.message);
}

/// A view refused for its budget reads no record: the budget is charged before the view's state is
/// loaded, so the refusal makes the loads of a request that finds no view at all.
// Verifies: SCL-042
#[test]
fn a_view_refused_for_its_budget_loads_no_state() {
    use std::sync::atomic::{AtomicI64, Ordering};
    use strata_backend::auth::Identity;
    use strata_protocol::api::ViewRequest;
    use strata_protocol::ws::SessionState;
    use strata_storage_api::execute;

    let store = Arc::new(MemoryStore::new());
    let app = App::new(config(), store.clone());
    let now = Arc::new(AtomicI64::new(MINUTE));
    let clock = now.clone();
    app.set_clock(Arc::new(move || Timestamp(clock.load(Ordering::SeqCst))));
    let alpha = tenant_id("alpha");
    let owner = principal_id("alpha:owner");
    execute(
        store.as_ref(),
        &Intent::CreateTenant {
            name: "alpha".into(),
            owner: owner.clone(),
        },
        &ctx("alpha", Principal::System, 1_000),
    )
    .unwrap();
    let mut changes = notes_schema();
    changes.push(SchemaChange::DefineView(ViewDef {
        id: ViewId::new("notes").unwrap(),
        route: "/notes".into(),
        title: "Notes".into(),
        sections: [(
            "list".to_string(),
            ViewSection {
                query: QueryId::new("notes_by_rank").unwrap(),
                args: Default::default(),
                include: Vec::new(),
                markdown: Vec::new(),
                single: false,
                aggregate: None,
                marks: None,
                joins: None,
            },
        )]
        .into(),
    }));
    execute(
        store.as_ref(),
        &Intent::ChangeSchema {
            changes,
            expected_version: None,
            existing: ExistingData::Reject,
        },
        &ctx("alpha", Principal::User(owner.clone()), 1_001),
    )
    .unwrap();
    let identity = Identity {
        tenant: alpha.clone(),
        principal: Principal::User(owner),
        session: None,
        state: SessionState::Anonymous,
        correlation: "t-view-budget".into(),
        verified_address: None,
        idempotency_key: None,
        agent: None,
    };
    let view = |path: &str| {
        strata_backend::ops::view(
            &app,
            &identity,
            &ViewRequest {
                path: path.into(),
                request: Default::default(),
                fields: None,
                cursor: None,
                limit: None,
            },
        )
    };
    view("/notes").expect("within the budget");
    // The next minute, spent whole by another read.
    now.store(MINUTE + 60_000, Ordering::SeqCst);
    drop(
        query_budget::admit(
            &app,
            &alpha,
            Charge {
                scan: 0,
                cost: plan_budget("standard").cost.unwrap(),
            },
        )
        .unwrap(),
    );
    let before = store.loads();
    assert!(view("/nowhere").is_err());
    let no_view = store.loads() - before;
    let before = store.loads();
    let refused = view("/notes").expect_err("the budget is spent");
    assert_eq!(refused.0.code, ErrorCode::Throttled);
    assert_eq!(
        store.loads() - before,
        no_view,
        "a refused view loads nothing past its header"
    );
}
