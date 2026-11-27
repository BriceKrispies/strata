//! The report of Demo 1 (D-8707): a query over the corpus's orders that declares the same aggregates
//! twice, once computed from the records on every read and once maintained as a summary. Over an
//! XLarge corpus the first is refused with `scan-bound-exceeded` and the second is answered; the
//! [`recount`] reads every order, page by page and without a bound, and must equal the summary.

use crate::CorpusError;
use std::collections::BTreeSet;
use strata_kernel::summary;
use strata_kernel::{
    AggregateDef, AggregateId, AggregateKind, Context, ExistingData, Intent, Principal,
    PrincipalId, QueryDef, QueryId, RoleId, SchemaChange, SummaryDecl, TenantId, TimeBucket,
    TimeBucketUnit, Timestamp,
};
pub use strata_storage_api::summaries::Recounted;
use strata_storage_api::{execute, Store};

/// The query of the report.
pub const QUERY: &str = "orders_report";
/// The object type it reads.
pub const OBJECT: &str = "commerce__order";
/// The role, besides the owner, the summaries are shared with: it reads every order through a read
/// policy with no condition.
pub const AUDIENCE: &str = "commerce__finance_reviewer";
/// The records one recount page reads.
pub const PAGE: u32 = 5_000;

/// The aggregates of the report: `(id, kind, measure, group, second group, monthly)`. Each is
/// declared maintained, and again with `_live` appended, computed from the records.
pub const AGGREGATES: &[(
    &str,
    AggregateKind,
    Option<&str>,
    Option<&str>,
    Option<&str>,
    bool,
)] = &[
    ("orders", AggregateKind::Count, None, None, None, false),
    (
        "orders_by_region",
        AggregateKind::Count,
        None,
        Some("region"),
        None,
        false,
    ),
    (
        "revenue_by_month",
        AggregateKind::Sum,
        Some("total_minor"),
        Some("placed_at"),
        Some("currency"),
        true,
    ),
    (
        "average_by_currency",
        AggregateKind::Average,
        Some("total_minor"),
        Some("currency"),
        None,
        false,
    ),
    (
        "largest_by_region",
        AggregateKind::Maximum,
        Some("total_minor"),
        Some("region"),
        None,
        false,
    ),
    (
        "smallest_order",
        AggregateKind::Minimum,
        Some("total_minor"),
        None,
        None,
        false,
    ),
];

fn id(name: &str) -> AggregateId {
    AggregateId::new(name).expect("an aggregate id")
}

fn field(name: &str) -> strata_kernel::FieldId {
    strata_kernel::FieldId::new(name).expect("a field id")
}

/// The report query, its maintained aggregates and their twins.
pub fn query() -> QueryDef {
    let mut aggregates = Vec::new();
    for (name, kind, measure, group, second, monthly) in AGGREGATES {
        for maintained in [true, false] {
            aggregates.push(AggregateDef {
                id: id(&if maintained {
                    name.to_string()
                } else {
                    format!("{name}_live")
                }),
                kind: *kind,
                field: measure.map(field),
                group_by: group.map(field),
                group_by_second: second.map(field),
                n: None,
                descending: false,
                scan_bound: 10_000,
                bucket: monthly.then_some(TimeBucket {
                    unit: TimeBucketUnit::Month,
                    offset_minutes: None,
                    week_start: None,
                }),
                maintained: maintained.then(|| SummaryDecl {
                    audience: BTreeSet::from([RoleId::new(AUDIENCE).expect("role")]),
                    fan_out: None,
                }),
            });
        }
    }
    QueryDef {
        id: QueryId::new(QUERY).expect("query id"),
        object: strata_kernel::ObjectTypeId::new(OBJECT).expect("object"),
        filter: None,
        params: BTreeSet::new(),
        order: vec![],
        limit: None,
        aggregates: Some(aggregates),
        declared_fields: Some(
            ["region", "currency", "total_minor", "placed_at"]
                .iter()
                .map(|f| field(f))
                .collect(),
        ),
        tree: None,
    }
}

fn context(tenant: &TenantId, owner: &PrincipalId, at: i64) -> Context {
    Context {
        tenant: tenant.clone(),
        principal: Principal::User(owner.clone()),
        session: None,
        now: Timestamp(at),
        correlation: "corpus:report".into(),
        verified_address: None,
        idempotency_key: None,
        language: None,
        hop: None,
        agent: None,
    }
}

/// Declare the report on the tenant. Declared before the orders exist, its summaries start ready and
/// empty; declared after, the schema change builds them from the orders in its own commit.
pub fn declare(
    store: &dyn Store,
    tenant: &TenantId,
    owner: &PrincipalId,
    at: i64,
) -> Result<(), CorpusError> {
    let intent = Intent::ChangeSchema {
        changes: vec![SchemaChange::DefineQuery(query())],
        expected_version: None,
        existing: ExistingData::Reject,
    };
    execute(store, &intent, &context(tenant, owner, at))
        .map(|_| ())
        .map_err(|e| CorpusError::new(format!("declaring the report: {e}")))
}

/// Recount one maintained summary of the report from every order, `PAGE` at a time, with no bound,
/// beside the summary the store holds.
pub fn recount(store: &dyn Store, tenant: &TenantId, name: &str) -> Result<Recounted, CorpusError> {
    let key = summary::key(QUERY, name);
    strata_storage_api::summaries::recount(store, tenant, &key, PAGE)
        .map_err(CorpusError::from_display)?
        .ok_or_else(|| CorpusError::new(format!("{key} is not a maintained summary")))
}
