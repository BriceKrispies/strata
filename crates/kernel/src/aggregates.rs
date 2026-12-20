//! Aggregates of named queries (D-5060 to D-5067, AGG-001 to AGG-042): counts, sums, minimums,
//! maximums and top lists over the records of a named query, optionally grouped by one field.
//!
//! An aggregate is a read. It examines exactly the records that a named query examines for the
//! same reader, and leaves out every record the reader may not read in whole: the record itself
//! (the Read policies, [`visible_in`]), the query filter, and every field the aggregate names (the
//! field it reads, the field it groups by and the fields the request filters on). A record the
//! reader may read in part is left out rather than counted with a hidden value (D-5061, AGG-017),
//! so the answer is what the same computation gives one record at a time over what the reader
//! may read (AGG-016), and a count, a sum, a group or a place in a top list never reveals a
//! record the reader may not read.
//!
//! The records the kernel examines are those the query filter may select. When the filter is
//! index-answerable (AGG-2326, [`filter_access`]) they are the records the record index holds for
//! its values, loaded through `StateNeed::ByField`, and a type of any size is read only as far as those
//! go. Otherwise the work is a scan: the records of the object type, in id order, up to a window
//! of [`limits::MAX_SCAN_RECORDS`] + 1 loaded through one `StateNeed::PageOf` ([`needs`]); a smaller
//! window cannot serve a count, because a count has to see every record the reader may read. Of
//! the records examined, the ones the reader may read and the filter selects are counted against
//! the scan bound the aggregate declares (D-5062): more than the bound is refused with the rule
//! `scan-bound-exceeded` and no result at all (AGG-020, AGG-021). A scan of an object type that
//! holds more records than the window is refused whatever the reader may read of them (AGG-2324),
//! since the records beyond the window cannot be examined and not examining them would answer in
//! part.
//!
//! The result names the object types it depends on ([`dependencies`], AGG-042), and the audience
//! class of a reader for it is derived by [`crate::audience`]. `run` is a pure computation for the
//! principal of its context; a result may be stored for one audience class and served to the
//! readers of that class under a key holding the revision of each of those object types (D-5064,
//! D-5065, AGG-030 to AGG-034), which is the work of the shell (`strata-backend`).
//!
//! The definition-time checks ([`problems`]) are run by `TenantSchemaExt::problems`, so a query or
//! a view section that declares something this module refuses is refused when it is defined.

use crate::expr::Expr;
use crate::intent::{Context, DomainError};
use crate::limits;
use crate::schema::{Action, FieldType, ObjectTypeDef, Resource, TenantSchema};
use crate::state::{State, StateNeed};
use crate::types::{
    AggregateDef, AggregateId, AggregateKind, AggregateRequest, AggregateResult, ArgSource,
    FieldId, FieldTypeExt, ObjectTypeId, QueryDef,
};
use std::collections::{BTreeMap, BTreeSet};

/// The rule a refusal names when an aggregate would examine more records than its bound (AGG-020).
pub const SCAN_BOUND_EXCEEDED: &str = "scan-bound-exceeded";
/// The rule a refusal names when a sum does not fit the type of its field (AGG-022).
pub const SUM_OVERFLOW: &str = "sum-overflow";
/// The rule a refusal names when an aggregate has more groups than the maximum (AGG-2323).
pub const GROUP_BOUND_EXCEEDED: &str = "group-bound-exceeded";

/// The aggregates a query declares; none for a query stored before aggregates.
pub(crate) fn aggregates_of(def: &QueryDef) -> &[AggregateDef] {
    def.aggregates.as_deref().unwrap_or_default()
}

/// The fields a query declares that a request filter or an aggregate may name.
pub(crate) fn declared_of(def: &QueryDef) -> &[FieldId] {
    def.declared_fields.as_deref().unwrap_or_default()
}

/// The state an aggregate is expected to need: the records the record index holds for the values
/// its filter names (AGG-2326), or else one window of the object type of the query, the same window
/// a scan of a named query loads. A request the kernel will refuse needs nothing.
pub fn needs(schema: &TenantSchema, request: &AggregateRequest) -> Vec<StateNeed> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_aggregates__needs(
            crate::nm_bridge::to(schema),
            crate::nm_bridge::to(request),
        )
    }))
}

/// Visit every node of an expression.
pub(crate) fn walk(expr: &Expr, visit: &mut impl FnMut(&Expr)) {
    visit(expr);
    match expr {
        Expr::Lit(_)
        | Expr::Var(..)
        | Expr::Through(..)
        | Expr::Param(_)
        | Expr::Now
        | Expr::Principal
        | Expr::HasRole(_) => {}
        Expr::Not(a)
        | Expr::IsNull(a)
        | Expr::Len(a)
        | Expr::Lower(a)
        | Expr::IsSlug(a)
        | Expr::Graphemes(a)
        | Expr::IsEmoji(a)
        | Expr::Duration(_, a)
        | Expr::Text(a) => walk(a, visit),
        Expr::And(items) | Expr::Or(items) => items.iter().for_each(|e| walk(e, visit)),
        Expr::AncestorOf(a, b, c, d) => {
            walk(a, visit);
            walk(b, visit);
            walk(c, visit);
            walk(d, visit);
        }
        Expr::Cmp(_, a, b)
        | Expr::In(a, b)
        | Expr::Contains(a, b)
        | Expr::StartsWith(a, b)
        | Expr::Arith(_, a, b)
        | Expr::MsBetween(a, b)
        | Expr::Concat(a, b) => {
            walk(a, visit);
            walk(b, visit);
        }
        Expr::If(a, b, c) => {
            walk(a, visit);
            walk(b, visit);
            walk(c, visit);
        }
    }
}

/// The object types an aggregate depends on (AGG-042): the object type of its query, and every
/// object type that something the result is made of follows a reference into. That is the query
/// filter, the Read policies of the object type (the ones that name Read on it or on every object
/// type, so a change to a record that a policy follows changes who may be counted) and the read
/// rules of the fields the aggregate can name: the one it reads, the one it groups by and every
/// field its query declares. The set depends on neither the reader nor the request.
fn depends_on(schema: &TenantSchema, def: &QueryDef, agg: &AggregateDef) -> BTreeSet<ObjectTypeId> {
    let mut found = BTreeSet::from([def.object.clone()]);
    let Some(object) = schema.objects.get(&def.object) else {
        return found;
    };
    let mut follow = |expr: &Expr| {
        if let Expr::Through(_, field, _) = expr {
            let target = FieldId::new(field.clone())
                .ok()
                .and_then(|id| object.fields.get(&id))
                .and_then(|f| f.ty.ref_target());
            if let Some((target, _, _)) = target {
                found.insert(target.clone());
            }
        }
    };
    if let Some(filter) = &def.filter {
        walk(filter, &mut follow);
    }
    for policy in schema.policies.values() {
        let reaches = match &policy.resource {
            Resource::AnyObject => true,
            Resource::Object(named) => *named == def.object,
            Resource::Schema | Resource::Members | Resource::Ledger { .. } => false,
        };
        if reaches && policy.actions.contains(&Action::Read) {
            if let Some(condition) = &policy.condition {
                walk(condition, &mut follow);
            }
        }
    }
    let named: BTreeSet<&FieldId> = declared_of(def)
        .iter()
        .chain(agg.field.iter())
        .chain(agg.group_by.iter())
        .chain(agg.group_by_second.iter())
        .collect();
    for field in named {
        if let Some(rule) = object.fields.get(field).and_then(|f| f.read.as_ref()) {
            walk(rule, &mut follow);
        }
    }
    found
}

/// The object types the aggregate `aggregate` of the query `query` depends on under `schema`
/// (AGG-042), or `None` when the query or the aggregate does not exist. A stored result is keyed by
/// the revision of each of them (D-5064), so this is asked before the result is computed; it is
/// the set that a result of the same aggregate names in `depends_on`.
pub fn dependencies(
    schema: &TenantSchema,
    query: &crate::types::QueryId,
    aggregate: &AggregateId,
) -> Option<BTreeSet<ObjectTypeId>> {
    let def = schema.queries.get(query)?;
    let agg = aggregates_of(def).iter().find(|a| a.id == *aggregate)?;
    Some(depends_on(schema, def, agg))
}

/// Run one aggregate of a named query for the principal of `ctx`.
///
/// Refused with `UnknownQuery` when the query or the aggregate does not exist (AGG-003) and
/// `InvalidIntent` when the request names a parameter the query lacks or filters on a field the
/// query does not declare (AGG-004), and with `LimitExceeded` carrying the rule
/// [`SCAN_BOUND_EXCEEDED`], [`SUM_OVERFLOW`] or [`GROUP_BOUND_EXCEEDED`]; no result, whole or in
/// part, comes with a refusal (AGG-021). `InsufficientState` names a record the snapshot lacks, as
/// for every read.
pub fn run(
    state: &State,
    request: &AggregateRequest,
    ctx: &Context,
) -> Result<AggregateResult, DomainError> {
    #[cfg(feature = "planted-bugs")]
    if crate::summary::key_bug_planted() {
        return crate::nm_bridge::of(&crate::nm_bridge::planted::call(|| {
            nmkp_app::nm_export_aggregates__run(
                crate::nm_bridge::to(state),
                crate::nm_bridge::to(request),
                crate::nm_bridge::to(ctx),
            )
        }));
    }
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_aggregates__run(
            crate::nm_bridge::to(state),
            crate::nm_bridge::to(request),
            crate::nm_bridge::to(ctx),
        )
    }))
}

/// A maintained summary grouped by a list of references, one group per parent (SCL-027).
fn roll_up(agg: &AggregateDef) -> bool {
    agg.maintained.as_ref().is_some_and(|d| d.fan_out.is_some())
}

/// The type of a field is one a minimum, a maximum or a top list can order.
fn orderable(ty: &FieldType) -> bool {
    matches!(ty, FieldType::Int | FieldType::Str | FieldType::Time)
}

/// The type of a field is one a group can be made of: a single scalar value.
fn groupable(ty: &FieldType) -> bool {
    matches!(
        ty,
        FieldType::Int
            | FieldType::Str
            | FieldType::Bool
            | FieldType::Time
            | FieldType::Ref { .. }
            | FieldType::Language
    )
}

/// A field an aggregate names exists, is declared by the query, and has a type the aggregate
/// admits.
fn named_field(
    problems: &mut Vec<String>,
    at: &str,
    declared: &[FieldId],
    object: &ObjectTypeDef,
    what: &str,
    field: &FieldId,
    admits: fn(&FieldType) -> bool,
) {
    if !declared.contains(field) {
        problems.push(format!("{at}: {what} {field} is not a declared field"));
    }
    match object.fields.get(field) {
        None => problems.push(format!("{at}: {what} {field}, which {} lacks", object.id)),
        Some(def) if !admits(&def.ty) => problems.push(format!(
            "{at}: {what} {field} of type {} is not one this aggregate admits",
            def.ty.name()
        )),
        Some(_) => {}
    }
}

/// What is wrong with the aggregates and declared fields of the queries of a schema, and with the
/// view sections that name an aggregate, added to `problems`. Run by
/// `TenantSchemaExt::problems`, so each is a refusal of the change that makes it (AGG-002,
/// AGG-023, AGG-2320 to AGG-2322).
pub fn problems(schema: &TenantSchema, problems: &mut Vec<String>) {
    for query in schema.queries.values() {
        let aggregates = aggregates_of(query);
        let declared = declared_of(query);
        if aggregates.is_empty() && declared.is_empty() {
            continue;
        }
        let at = format!("query {}", query.id);
        // An unknown object type is reported with the query.
        let Some(object) = schema.objects.get(&query.object) else {
            continue;
        };
        let mut seen = BTreeSet::new();
        for field in declared {
            if !object.fields.contains_key(field) {
                problems.push(format!("{at}: declares {field}, which {} lacks", object.id));
            }
            if !seen.insert(field) {
                problems.push(format!("{at}: declares {field} twice"));
            }
        }
        if aggregates.len() > limits::MAX_AGGREGATES_PER_QUERY {
            problems.push(format!(
                "limit: {at} declares {} aggregates, more than the maximum of {}",
                aggregates.len(),
                limits::MAX_AGGREGATES_PER_QUERY
            ));
        }
        let mut ids = BTreeSet::new();
        for agg in aggregates {
            let at = format!("{at}.{}", agg.id);
            if !ids.insert(&agg.id) {
                problems.push(format!("{at}: aggregate declared twice"));
            }
            if agg.scan_bound == 0 || agg.scan_bound > limits::MAX_SCAN_RECORDS {
                problems.push(format!(
                    "limit: {at}: a scan bound of {} is outside 1 to {}",
                    agg.scan_bound,
                    limits::MAX_SCAN_RECORDS
                ));
            }
            match (agg.kind, &agg.field) {
                (AggregateKind::Count, None) => {}
                (AggregateKind::Count, Some(field)) => {
                    problems.push(format!("{at}: a count names no field, not {field}"))
                }
                (AggregateKind::Sum | AggregateKind::Average, Some(field)) => {
                    let admits: fn(&FieldType) -> bool = |ty| matches!(ty, FieldType::Int);
                    named_field(problems, &at, declared, object, "sum field", field, admits)
                }
                (_, Some(field)) => {
                    named_field(problems, &at, declared, object, "field", field, orderable)
                }
                (kind, None) => problems.push(format!("{at}: a {} names a field", kind.as_str())),
            }
            if let Some(field) = &agg.group_by {
                // A roll-up with a fan-out cap may group by a list of references.
                let admits: fn(&FieldType) -> bool = if roll_up(agg) {
                    |ty| matches!(ty, FieldType::List(item) if item.ref_target().is_some())
                } else if agg.bucket.is_some() {
                    |ty| matches!(ty, FieldType::Time)
                } else {
                    groupable
                };
                named_field(
                    problems,
                    &at,
                    declared,
                    object,
                    "group field",
                    field,
                    admits,
                );
            } else if agg.bucket.is_some() {
                problems.push(format!("{at}: a time bucket needs a group field"));
            }
            if let Some(decl) = &agg.maintained {
                if agg.kind == AggregateKind::Top {
                    problems.push(format!("{at}: a top list is not maintained"));
                }
                if decl.audience.is_empty() {
                    problems.push(format!("{at}: a maintained summary names its audience"));
                }
                match decl.fan_out {
                    Some(cap) if cap == 0 || cap > limits::MAX_SUMMARY_FAN_OUT => {
                        problems.push(format!(
                            "limit: {at}: a fan-out cap of {cap} is outside 1 to {}",
                            limits::MAX_SUMMARY_FAN_OUT
                        ))
                    }
                    Some(_) if agg.group_by_second.is_some() => problems.push(format!(
                        "{at}: a roll-up groups by its list of references alone"
                    )),
                    _ => {}
                }
            }
            if roll_up(agg) && agg.bucket.is_some() {
                problems.push(format!("{at}: a roll-up has no time bucket"));
            }
            if let Some(field) = &agg.group_by_second {
                if agg.group_by.is_none() {
                    problems.push(format!("{at}: a second group field needs a first one"));
                } else if agg.group_by.as_ref() == Some(field) {
                    problems.push(format!("{at}: the group fields are both {field}"));
                }
                named_field(
                    problems,
                    &at,
                    declared,
                    object,
                    "group field",
                    field,
                    groupable,
                );
            }
            match (agg.kind, agg.n) {
                (AggregateKind::Top, Some(n)) if (1..=limits::MAX_TOP_LEN).contains(&n) => {}
                (AggregateKind::Top, n) => problems.push(format!(
                    "{at}: a top list is of 1 to {} records, not {n:?}",
                    limits::MAX_TOP_LEN
                )),
                (_, Some(n)) => {
                    problems.push(format!("{at}: only a top list states a length, not {n}"))
                }
                (_, None) => {}
            }
        }
    }
    for view in schema.views.values() {
        for (name, section) in &view.sections {
            let Some(wanted) = &section.aggregate else {
                continue;
            };
            let at = format!("view {}.{name}", view.id);
            let Some(query) = schema.queries.get(&section.query) else {
                continue;
            };
            if !aggregates_of(query).iter().any(|a| a.id == *wanted) {
                problems.push(format!(
                    "{at}: query {} declares no aggregate {wanted}",
                    query.id
                ));
            }
            if !section.include.is_empty() || !section.markdown.is_empty() || section.single {
                problems.push(format!(
                    "{at}: a section that names an aggregate delivers no rows, so it includes \
                     and renders no field and is not single"
                ));
            }
        }
    }
}

/// The aggregate a view section names, when its query declares it.
pub fn section_aggregate<'a>(
    schema: &'a TenantSchema,
    query: &crate::types::QueryId,
    aggregate: &AggregateId,
) -> Option<&'a AggregateDef> {
    let r = crate::nm_bridge::call(|| {
        nmk_app::nm_export_aggregates__section_aggregate(
            crate::nm_bridge::to(schema),
            crate::nm_bridge::to(query),
            crate::nm_bridge::to(aggregate),
        )
    });
    let mut places =
        crate::nm_bridge::Places::new(vec![std::any::TypeId::of::<AggregateDef>()], false);
    places.add(schema);
    crate::nm_bridge::resolve::<Option<AggregateDef>, _, _>(&mut places, &r)
}

/// What is wrong with a row mark or a row join of a view section (WG-5599), added to `problems`.
/// The query must declare the aggregate and the list parameter `key` the section's row ids are
/// given in; the aggregate groups by a reference field of the query's object that points at the
/// section's object (the row), and a mark counts, grouped by that field alone, while a join groups
/// by a second field as well. Each argument is a parameter of the query and not another section's
/// attribute, which a row lookup does not read.
pub fn row_lookup_problems(
    schema: &TenantSchema,
    at: &str,
    section_object: &ObjectTypeId,
    lookup: (
        &crate::types::QueryId,
        &AggregateId,
        &str,
        Option<&BTreeMap<String, ArgSource>>,
    ),
    mark: bool,
    problems: &mut Vec<String>,
) {
    let (query_id, aggregate_id, key, args) = lookup;
    let Some(query) = schema.queries.get(query_id) else {
        problems.push(format!("{at}: unknown query {query_id}"));
        return;
    };
    if !query.params.contains(key) {
        problems.push(format!(
            "{at}: query {query_id} has no list parameter {key} for the rows"
        ));
    }
    for (param, source) in args.into_iter().flatten() {
        if !query.params.contains(param) {
            problems.push(format!("{at}: query {query_id} has no parameter {param}"));
        }
        if param == key {
            problems.push(format!("{at}: {key} is given the rows, not an argument"));
        }
        if matches!(source, ArgSource::Section { .. }) {
            problems.push(format!(
                "{at}: {param} reads a section, which a row lookup does not"
            ));
        }
    }
    let Some(agg) = aggregates_of(query).iter().find(|a| a.id == *aggregate_id) else {
        problems.push(format!(
            "{at}: query {query_id} declares no aggregate {aggregate_id}"
        ));
        return;
    };
    let points_at_rows = match (&agg.group_by, schema.objects.get(&query.object)) {
        (Some(field), Some(object)) => object
            .fields
            .get(field)
            .and_then(|f| f.ty.ref_target())
            .is_some_and(|(target, _, _)| target == section_object),
        _ => false,
    };
    if !points_at_rows {
        problems.push(format!(
            "{at}: aggregate {aggregate_id} must group by a reference field to {section_object}"
        ));
    }
    if mark {
        if agg.kind != AggregateKind::Count || agg.group_by_second.is_some() {
            problems.push(format!(
                "{at}: a mark is a count grouped by the row reference alone"
            ));
        }
    } else if agg.group_by_second.is_none() {
        problems.push(format!(
            "{at}: a join groups by the row reference and a second field"
        ));
    }
}
