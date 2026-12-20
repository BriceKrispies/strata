//! Maintained summaries (D-8707, D-8708, SCL-022 to SCL-030, SCL-049).
//!
//! An aggregate of a named query may be declared `maintained`. Every commit then carries, beside
//! its record writes, the change each write makes to the summary ([`maintain`]): the contribution
//! of the record as it is after the commit less its contribution before it. A contribution depends
//! on the record alone (the query filter of a maintained aggregate may name only the record's own
//! fields), so the changes of different commits add up in any order and the summary equals the
//! aggregate recomputed without a bound over the records ([`Recount`]).
//!
//! Counts and sums are exact (a sum is kept in 128 bits and narrowed when read, as
//! [`crate::aggregates`] narrows its own); a minimum or maximum is kept as a counted multiset of the
//! values, so removing the record that holds it leaves the next one without a rescan (SCL-025).
//!
//! A summary is served ([`answer`]) only to a reader who holds a role of its audience or the owner
//! role, and only while the audience is [`eligibility`]-clean: every role of it reads every
//! record of the type through read policies free of conditions and no field the summary names has a
//! read rule. Such a reader may read every record and every named field, so the aggregate they
//! would compute over what they may read is the aggregate over all the records (D-8708).
//!
//! The summary never takes part in a decision: [`maintain`] reads a summary only to rebuild one
//! that is not ready (SCL-024), and the only refusal it adds is the fan-out cap the summary
//! declares (SCL-023).

use crate::aggregates::{self, walk};
use crate::expr::{self, Env, Expr};
use crate::intent::{Check, CheckExt, Context, DomainError, DomainErrorExt, ErrorKind};
use crate::rules::{insufficient, roles_of, Lookup};
use crate::schema::{
    Action, FieldType, Grant, ObjectAction, Resource, TenantSchema, TenantSchemaExt,
};
use crate::state::{Principal, Record, RecordExt, State, StateNeed, TenantState};
use crate::types::{
    owner_role, AggregateDef, AggregateGroup, AggregateKind, AggregateRequest, AggregateResult,
    DeltaOp, FieldId, FieldTypeExt, ObjectTypeId, QueryDef, RecordId, SchemaVersion, SummaryChange,
    SummaryCount, SummaryDecl, SummaryDelta, SummaryGroup, SummaryState, TimeBucket,
    TimeBucketUnit, Transition, Value, ValueExt,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The rule a write is refused with when a record would count toward more parents of a roll-up
/// than the summary's fan-out cap (SCL-027).
pub const FAN_OUT_EXCEEDED: &str = "summary-fan-out-exceeded";
/// The rule a schema change is refused with when it declares a summary its audience cannot share.
pub const NOT_ELIGIBLE: &str = "summary-not-eligible";

const DAY_MS: i64 = 86_400_000;

/// The key of a summary in the tenant state and in the stores: `query.aggregate`.
pub fn key(query: &str, aggregate: &str) -> String {
    format!("{query}.{aggregate}")
}

/// One maintained aggregate of a schema.
#[derive(Clone, Copy)]
pub struct Declared<'a> {
    pub query: &'a QueryDef,
    pub agg: &'a AggregateDef,
    pub decl: &'a SummaryDecl,
}

impl Declared<'_> {
    pub fn key(&self) -> String {
        key(self.query.id.as_str(), self.agg.id.as_str())
    }
}

/// Every maintained aggregate of a schema, by key.
pub fn declared(schema: &TenantSchema) -> BTreeMap<String, Declared<'_>> {
    let mut out = BTreeMap::new();
    for query in schema.queries.values() {
        for agg in query.aggregates.as_deref().unwrap_or_default() {
            if let Some(decl) = &agg.maintained {
                let d = Declared { query, agg, decl };
                out.insert(d.key(), d);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Group keys and contributions
// ---------------------------------------------------------------------------------------------

fn floor_div(a: i64, b: i64) -> i64 {
    a.div_euclid(b)
}

/// Days since 1970-01-01 of a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = floor_div(y, 400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The civil year and month of a day number.
fn civil_from_days(z: i64) -> (i64, i64) {
    let z = z + 719_468;
    let era = floor_div(z, 146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m)
}

/// The start, in UTC milliseconds, of the bucket a time falls in.
pub fn bucket_start(bucket: &TimeBucket, at: i64) -> i64 {
    let offset = bucket.offset_minutes.unwrap_or(0).clamp(-24 * 60, 24 * 60) * 60_000;
    let local = at.saturating_add(offset);
    let day = floor_div(local, DAY_MS);
    let start_day = match bucket.unit {
        TimeBucketUnit::Day => day,
        TimeBucketUnit::Week => {
            // 1970-01-01 was a Thursday: day 0 is weekday 3 counting Monday as 0.
            let start = i64::from(bucket.week_start.unwrap_or(0).min(6));
            day - (day + 3 - start).rem_euclid(7)
        }
        TimeBucketUnit::Month => {
            let (y, m) = civil_from_days(day);
            days_from_civil(y, m, 1)
        }
    };
    start_day.saturating_mul(DAY_MS).saturating_sub(offset)
}

/// The types of the fields an aggregate names.
fn types_of(
    schema: &TenantSchema,
    def: &QueryDef,
    agg: &AggregateDef,
) -> BTreeMap<FieldId, FieldType> {
    let mut out = BTreeMap::new();
    if let Some(object) = schema.objects.get(&def.object) {
        for field in agg
            .field
            .iter()
            .chain(agg.group_by.iter())
            .chain(agg.group_by_second.iter())
        {
            if let Some(f) = object.fields.get(field) {
                out.insert(field.clone(), f.ty.clone());
            }
        }
    }
    out
}

/// The value a record holds in a field when its declared type admits it, as
/// [`crate::aggregates`] reads it.
fn admitted(
    record: &Record,
    field: &FieldId,
    types: &BTreeMap<FieldId, FieldType>,
) -> Option<Value> {
    let value = record.get(field);
    if value.is_null() || !types.get(field)?.admits(value) {
        return None;
    }
    Some(value.clone())
}

#[cfg(feature = "planted-bugs")]
thread_local! {
    static PLANTED_KEY_BUG: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Testkit only: while `on`, this thread's [`group_keys`] puts a time on the last local day of its
/// bucket into the next bucket, so a test can show the Verify recount does not share the bug.
#[cfg(feature = "planted-bugs")]
pub fn plant_key_bug(on: bool) {
    PLANTED_KEY_BUG.with(|planted| planted.set(on));
}

/// Whether this thread's key bug is planted: the switch of the Rust below and of the planted Noema
/// definition (`noema/core/kernel/planted/summary.nl`), which the swapped functions that reach
/// `keyed_time` call while it is on (`crate::nm_bridge::planted`).
#[cfg(feature = "planted-bugs")]
pub(crate) fn key_bug_planted() -> bool {
    PLANTED_KEY_BUG.with(std::cell::Cell::get)
}

fn keyed_time(t: i64) -> i64 {
    #[cfg(feature = "planted-bugs")]
    if key_bug_planted() {
        return t.saturating_add(DAY_MS);
    }
    t
}

/// The group keys of a record under an aggregate, a null standing for no value. One key, except
/// for a roll-up grouped by a list of references, where each distinct reference is a key.
pub fn group_keys(
    record: &Record,
    agg: &AggregateDef,
    types: &BTreeMap<FieldId, FieldType>,
) -> Vec<Vec<Value>> {
    let mut keys: Vec<Vec<Value>> = vec![Vec::new()];
    for (at, field) in agg
        .group_by
        .iter()
        .chain(agg.group_by_second.iter())
        .enumerate()
    {
        let options: Vec<Value> = match admitted(record, field, types) {
            None => vec![Value::Null],
            Some(Value::List(items)) => {
                let distinct: BTreeSet<Value> =
                    items.into_iter().filter(|v| !v.is_null()).collect();
                if distinct.is_empty() {
                    vec![Value::Null]
                } else {
                    distinct.into_iter().collect()
                }
            }
            Some(Value::Time(t)) if at == 0 && agg.bucket.is_some() => {
                let bucket = agg.bucket.as_ref().expect("checked");
                vec![Value::Time(bucket_start(bucket, keyed_time(t)))]
            }
            Some(value) => vec![value],
        };
        keys = keys
            .into_iter()
            .flat_map(|key| {
                options.iter().map(move |option| {
                    let mut next = key.clone();
                    next.push(option.clone());
                    next
                })
            })
            .collect();
    }
    keys
}

/// Whether a record is selected by the query of a maintained aggregate. The filter names only the
/// record's own fields ([`eligibility`]), so it is decided on the record alone.
fn selected(def: &QueryDef, record: &Record) -> bool {
    let Some(filter) = &def.filter else {
        return true;
    };
    let no_params = BTreeMap::new();
    let no_roles = BTreeSet::new();
    let env = Env {
        record: Some(record),
        old: Some(record),
        new: Some(record),
        params: &no_params,
        now: crate::types::Timestamp(0),
        principal: &Principal::System,
        roles: &no_roles,
        lookup: None,
    };
    expr::holds(filter, &env).unwrap_or(false)
}

/// The exact state of one group while it is computed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Acc {
    pub count: i128,
    pub valued: i128,
    pub sum: i128,
    pub values: BTreeMap<Value, i128>,
}

impl Acc {
    fn is_zero(&self) -> bool {
        self.count == 0 && self.valued == 0 && self.sum == 0 && self.values.is_empty()
    }

    fn add(&mut self, other: &Acc) {
        self.count += other.count;
        self.valued += other.valued;
        self.sum += other.sum;
        for (value, n) in &other.values {
            let entry = self.values.entry(value.clone()).or_insert(0);
            *entry += n;
            if *entry == 0 {
                self.values.remove(value);
            }
        }
    }

    fn of(group: &SummaryGroup) -> Acc {
        Acc {
            count: i128::from(group.count),
            valued: i128::from(group.valued),
            sum: group.sum.parse().unwrap_or(0),
            values: group
                .values
                .iter()
                .map(|c| (c.value.clone(), i128::from(c.count)))
                .collect(),
        }
    }

    fn group(&self, key: Vec<Value>) -> SummaryGroup {
        let narrow = |n: i128| i64::try_from(n).unwrap_or(if n < 0 { i64::MIN } else { i64::MAX });
        SummaryGroup {
            key,
            count: narrow(self.count),
            valued: narrow(self.valued),
            sum: self.sum.to_string(),
            values: self
                .values
                .iter()
                .map(|(value, n)| SummaryCount {
                    value: value.clone(),
                    count: narrow(*n),
                })
                .collect(),
        }
    }
}

/// The groups of a summary while they are computed, by key.
pub type Groups = BTreeMap<Vec<Value>, Acc>;

/// The groups a selected record counts toward; 0 for a record the query does not select.
fn fan_out_of(d: &Declared<'_>, types: &BTreeMap<FieldId, FieldType>, record: &Record) -> usize {
    if selected(d.query, record) {
        group_keys(record, d.agg, types).len()
    } else {
        0
    }
}

/// Add a record's contribution to `groups`, times `sign` (1 or -1). A record added over the fan-out
/// cap is refused only when it counts toward more groups than it did `before`: an update that does
/// not raise the fan-out, an erasure among them, is never blocked by the cap.
fn contribute(
    groups: &mut Groups,
    d: &Declared<'_>,
    types: &BTreeMap<FieldId, FieldType>,
    record: &Record,
    sign: i128,
    before: usize,
) -> Result<(), DomainError> {
    if !selected(d.query, record) {
        return Ok(());
    }
    let keys = group_keys(record, d.agg, types);
    if let Some(cap) = d.decl.fan_out {
        if sign > 0 && keys.len() > cap as usize && keys.len() > before {
            // Refused before anything is counted.
            let message = format!(
                "record {} counts toward {} groups of summary {}, more than its fan-out cap of {cap}",
                record.id.0,
                keys.len(),
                d.key()
            );
            return Err(DomainError::new(ErrorKind::LimitExceeded, message.clone())
                .with(vec![Check::fail(FAN_OUT_EXCEEDED, message)]));
        }
    }
    count_in(groups, d.agg, types, record, keys, sign);
    Ok(())
}

/// Add a selected record's contribution under the given keys, times `sign`.
fn count_in(
    groups: &mut Groups,
    agg: &AggregateDef,
    types: &BTreeMap<FieldId, FieldType>,
    record: &Record,
    keys: Vec<Vec<Value>>,
    sign: i128,
) {
    let value = agg.field.as_ref().and_then(|f| admitted(record, f, types));
    for key in keys {
        let acc = groups.entry(key).or_default();
        acc.count += sign;
        if let Some(value) = &value {
            acc.valued += sign;
            match (agg.kind, value) {
                (AggregateKind::Sum | AggregateKind::Average, Value::Int(n)) => {
                    acc.sum += sign * i128::from(*n)
                }
                (AggregateKind::Minimum | AggregateKind::Maximum, _) => {
                    let entry = acc.values.entry(value.clone()).or_insert(0);
                    *entry += sign;
                    if *entry == 0 {
                        acc.values.remove(value);
                    }
                }
                _ => {}
            }
        }
    }
}

fn to_groups(groups: Groups) -> Vec<SummaryGroup> {
    groups
        .into_iter()
        .filter(|(_, acc)| !acc.is_zero())
        .map(|(key, acc)| acc.group(key))
        .collect()
}

/// The canonical text of a group key, the key a store keeps the group under.
pub fn group_id(key: &[Value]) -> String {
    crate::canon::canonical_json(&key)
}

// ---------------------------------------------------------------------------------------------
// Eligibility
// ---------------------------------------------------------------------------------------------

/// Why an expression cannot be decided on the record alone, if it cannot.
fn non_local(expr: &Expr) -> Option<&'static str> {
    let mut why = None;
    walk(expr, &mut |node| {
        let found = match node {
            Expr::Principal => Some("it names the principal"),
            Expr::Now => Some("it names the clock"),
            Expr::Param(_) => Some("it names a parameter"),
            Expr::HasRole(_) => Some("it tests a role of the reader"),
            Expr::Through(..) | Expr::AncestorOf(..) => Some("it follows a reference"),
            _ => None,
        };
        if why.is_none() {
            why = found;
        }
    });
    why
}

/// The fields of the record an expression reads.
fn fields_read(expr: &Expr, out: &mut BTreeSet<String>) {
    walk(expr, &mut |node| {
        if let Expr::Var(_, name) | Expr::Through(_, name, _) = node {
            out.insert(name.clone());
        }
    });
}

/// Whether the summary may be held for its audience, and if not why (D-8708, SCL-049): its query
/// filter is decided on the record alone, and each role of the audience reads every record of the
/// object type through Read permissions or policies free of conditions, and every field the
/// summary names (measure, groups, the filter's and the query's declared fields) has no read rule.
pub fn eligibility(schema: &TenantSchema, d: &Declared<'_>) -> Result<(), String> {
    let object_id = &d.query.object;
    let object = schema
        .objects
        .get(object_id)
        .ok_or_else(|| format!("no object type {object_id}"))?;
    if d.agg.kind == AggregateKind::Top {
        return Err("a top list is not maintained".into());
    }
    if !d.query.params.is_empty() {
        return Err(format!("query {} takes parameters", d.query.id));
    }
    let mut named: BTreeSet<String> = BTreeSet::new();
    if let Some(filter) = &d.query.filter {
        if let Some(why) = non_local(filter) {
            return Err(format!("the filter of query {} {why}", d.query.id));
        }
        fields_read(filter, &mut named);
    }
    for field in d
        .agg
        .field
        .iter()
        .chain(d.agg.group_by.iter())
        .chain(d.agg.group_by_second.iter())
        .chain(d.query.declared_fields.as_deref().unwrap_or_default())
    {
        named.insert(field.as_str().to_string());
    }
    for name in &named {
        let Some(field) = FieldId::new(name.clone())
            .ok()
            .and_then(|id| object.fields.get(&id))
        else {
            continue;
        };
        if let Some(rule) = &field.read {
            if *rule != Expr::Lit(Value::Bool(true)) {
                return Err(format!(
                    "field {name} has a read rule, so readers of the class may see different records"
                ));
            }
        }
    }
    // A group key or a minimum or maximum is a field value kept in the clear for many subjects at
    // once: it cannot be sealed to one subject, so a personal field is not kept there (PRV-353).
    let kept =
        d.agg
            .group_by
            .iter()
            .chain(d.agg.group_by_second.iter())
            .chain(
                d.agg.field.iter().filter(|_| {
                    matches!(d.agg.kind, AggregateKind::Minimum | AggregateKind::Maximum)
                }),
            );
    for field in kept {
        if object
            .fields
            .get(field)
            .is_some_and(|f| f.personal.is_some())
        {
            return Err(format!(
                "field {field} is personal, and a summary keeps its group keys and its minimum or \
                 maximum as plain values that cannot be sealed to one subject"
            ));
        }
    }
    if d.decl.audience.is_empty() {
        return Err("the audience names no role".into());
    }
    let owner = owner_role();
    for role in &d.decl.audience {
        let mut reads = *role == owner
            || schema
                .grants_of(role)
                .contains(&Grant::Object(object_id.clone(), ObjectAction::Read));
        for policy in schema.policies.values() {
            let reaches = match &policy.resource {
                Resource::AnyObject => true,
                Resource::Object(named) => named == object_id,
                _ => false,
            };
            if policy.role != *role || !reaches || !policy.actions.contains(&Action::Read) {
                continue;
            }
            match &policy.condition {
                None => reads = true,
                Some(_) => {
                    return Err(format!(
                        "read policy {} of role {role} has a condition",
                        policy.id
                    ))
                }
            }
        }
        if !reads {
            return Err(format!(
                "role {role} may not read every record of {object_id}"
            ));
        }
    }
    Ok(())
}

/// Whether a reader is one the summary is served to: the owner, or a holder of a role of its
/// audience. The system reads records by the policies like any reader, so it is not served one.
pub fn in_audience(tenant: &TenantState, decl: &SummaryDecl, principal: &Principal) -> bool {
    let roles = roles_of(tenant, principal);
    roles.contains(&owner_role()) || decl.audience.iter().any(|role| roles.contains(role))
}

/// Whether a reader may see the state of a summary and recount it: only a reader it is served to,
/// while its audience is eligible, so the reader may read every record the recount reads.
pub fn may_see(tenant: &TenantState, key: &str, principal: &Principal) -> Result<(), String> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_summary__may_see(
            crate::nm_bridge::to(tenant),
            crate::nm_bridge::to(key),
            crate::nm_bridge::to(principal),
        )
    }))
}

// ---------------------------------------------------------------------------------------------
// The commit
// ---------------------------------------------------------------------------------------------

/// A canonical text of what decides a summary's values: its query's object and filter, the
/// aggregate without its audience, and the types of the fields it reads.
fn fingerprint(schema: &TenantSchema, d: &Declared<'_>) -> String {
    let mut agg = d.agg.clone();
    if let Some(decl) = agg.maintained.as_mut() {
        decl.audience.clear();
    }
    let types = types_of(schema, d.query, d.agg);
    crate::canon::canonical_json(&(
        &d.query.object,
        &d.query.filter,
        &agg,
        types.into_iter().collect::<Vec<_>>(),
    ))
}

/// The needs of a schema change for the summaries it declares: the whole object type of each new
/// or changed summary, and of each that becomes eligible again, so the commit builds it (as a pair
/// index is built in the change that defines it, D-7920); and the state of every summary, so the
/// commit rebuilds one left not ready (SCL-024), asking for its type when it finds one.
pub fn schema_change_needs(old: &TenantSchema, new: &TenantSchema, out: &mut BTreeSet<StateNeed>) {
    let before = declared(old);
    for (key, d) in declared(new) {
        out.insert(StateNeed::Summary(key.clone()));
        let same = before.get(&key).is_some_and(|o| {
            fingerprint(old, o) == fingerprint(new, &d) && eligibility(old, o).is_ok()
        });
        if !same {
            out.insert(StateNeed::AllOf(d.query.object.clone()));
        }
    }
}

/// The summary computed in a schema-change commit from the records of its type as the commit leaves
/// them, with the widest fan-out of a record, or `None` when the snapshot does not hold the whole
/// type.
fn build_in_commit(
    lookup: Lookup<'_>,
    schema: &TenantSchema,
    key: &str,
    written: &BTreeMap<(ObjectTypeId, RecordId), Option<Arc<Record>>>,
) -> Option<(SummaryState, usize)> {
    let mut recount = Recount::new(schema, key)?;
    let object = recount.object().clone();
    let stored = lookup.all_of(&object).ok()?;
    let kept = stored
        .into_iter()
        .filter(|r| !written.contains_key(&(object.clone(), r.id)));
    let put = written
        .iter()
        .filter(|((o, _), _)| *o == object)
        .filter_map(|(_, r)| r.as_ref());
    recount.add(kept.chain(put));
    let widest = recount.widest;
    Some((recount.finish(schema.version), widest))
}

/// Add to an accepted transition the summary changes of its writes (D-8707).
///
/// A commit that changes the schema resets each summary whose definition it changes, or whose
/// object type it writes, drops each that is gone or whose audience is no longer eligible, and
/// refuses a new or changed summary whose audience is not eligible. Any other commit adds, for each
/// record it writes, the record's contribution after the commit less its contribution before.
pub fn maintain(state: &State, transition: &mut Transition) -> Result<(), DomainError> {
    let Some(tenant) = state.tenant.as_deref() else {
        return Ok(());
    };
    let lookup = Lookup {
        tenant,
        coverage: &state.coverage,
    };
    let old_schema = &tenant.schema;
    let new_schema = transition.delta.ops.iter().rev().find_map(|op| match op {
        DeltaOp::PutSchema(schema) => Some(schema.clone()),
        _ => None,
    });
    let before = declared(old_schema);
    let schema = new_schema.as_deref().unwrap_or(old_schema);
    let after = declared(schema);
    if before.is_empty() && after.is_empty() {
        return Ok(());
    }

    // The net change of each record the commit writes: as it was, and as it is after.
    let mut written: BTreeMap<(ObjectTypeId, RecordId), Option<Arc<Record>>> = BTreeMap::new();
    for op in &transition.delta.ops {
        match op {
            DeltaOp::PutRecord(record) => {
                written.insert((record.object.clone(), record.id), Some(record.clone()));
            }
            DeltaOp::DeleteRecord { object, id } => {
                written.insert((object.clone(), *id), None);
            }
            _ => {}
        }
    }
    let written_objects: BTreeSet<&ObjectTypeId> = written.keys().map(|(o, _)| o).collect();

    let mut ops = Vec::new();
    if let Some(new_schema) = &new_schema {
        let version = new_schema.version;
        for key in before.keys() {
            if !after.contains_key(key) {
                ops.push(drop_op(key, version));
            }
        }
        for (key, d) in &after {
            let eligible = eligibility(new_schema, d);
            let old = before.get(key);
            let same_definition =
                old.is_some_and(|o| fingerprint(old_schema, o) == fingerprint(new_schema, d));
            let same_decl = old.is_some_and(|o| o.decl == d.decl && same_definition);
            match eligible {
                Err(reason) if !same_decl => {
                    let message = format!("summary {key} cannot be maintained: {reason}");
                    return Err(DomainError::new(ErrorKind::InvalidSchema, message.clone())
                        .with(vec![Check::fail(NOT_ELIGIBLE, message)]));
                }
                // SCL-029: a change of policy or field rules that makes the class unable to
                // share the summary drops it in the same commit.
                Err(_) => ops.push(drop_op(key, version)),
                Ok(()) => {
                    let was_eligible = old.is_some_and(|o| eligibility(old_schema, o).is_ok());
                    let touched = written_objects.contains(&d.query.object);
                    let stale = unready(state, tenant, key);
                    let whole = StateNeed::AllOf(d.query.object.clone());
                    if stale && !crate::state::CoverageExt::covers(&state.coverage, &whole) {
                        return Err(insufficient(whole));
                    }
                    if !same_definition || !was_eligible || touched || stale {
                        let change = match build_in_commit(lookup, new_schema, key, &written) {
                            // A cap lowered below a record's fan-out would leave that record unwritable.
                            Some((_, widest))
                                if !same_definition
                                    && d.decl.fan_out.is_some_and(|c| widest > c as usize) =>
                            {
                                let message = format!(
                                    "summary {key} declares a fan-out cap of {}, but a record counts toward {widest} of its groups",
                                    d.decl.fan_out.unwrap_or_default()
                                );
                                return Err(DomainError::new(
                                    ErrorKind::LimitExceeded,
                                    message.clone(),
                                )
                                .with(vec![Check::fail(FAN_OUT_EXCEEDED, message)]));
                            }
                            Some((state, _)) => SummaryChange::Replace(Arc::new(state)),
                            None => SummaryChange::Reset { ready: false },
                        };
                        ops.push(DeltaOp::Summary(SummaryDelta {
                            summary: key.clone(),
                            version,
                            change,
                        }));
                    }
                }
            }
        }
        transition.delta.ops.extend(ops);
        return Ok(());
    }

    let version = old_schema.version;
    for (key, d) in &after {
        // A commit that holds a summary not ready and its whole type rebuilds it (SCL-024).
        if unready(state, tenant, key) {
            if let Some((rebuilt, _)) = build_in_commit(lookup, schema, key, &written) {
                ops.push(rebuild_op(key, rebuilt));
                continue;
            }
        }
        let types = types_of(schema, d.query, d.agg);
        let mut groups = Groups::new();
        for ((object, id), now) in &written {
            if *object != d.query.object {
                continue;
            }
            // A created record (version 1) had no contribution; any other must have been loaded.
            let created = now.as_ref().is_some_and(|r| r.version == 1);
            let was = match lookup.record(object, *id) {
                Ok(found) => found,
                Err(_) if created => None,
                Err(error) => return Err(error),
            };
            let before = was.map_or(0, |w| fan_out_of(d, &types, w));
            if let Some(was) = was {
                contribute(&mut groups, d, &types, was, -1, 0)?;
            }
            if let Some(now) = now {
                contribute(&mut groups, d, &types, now, 1, before)?;
            }
        }
        let groups = to_groups(groups);
        if !groups.is_empty() {
            ops.push(DeltaOp::Summary(SummaryDelta {
                summary: d.key(),
                version,
                change: SummaryChange::Groups(groups),
            }));
        }
    }
    transition.delta.ops.extend(ops);
    Ok(())
}

/// Whether the commit's snapshot holds the summary `key` and it is not ready.
fn unready(state: &State, tenant: &TenantState, key: &str) -> bool {
    crate::state::CoverageExt::covers(&state.coverage, &StateNeed::Summary(key.to_string()))
        && tenant
            .summaries
            .as_ref()
            .and_then(|s| s.get(key))
            .is_some_and(|held| !held.ready)
}

fn drop_op(key: &str, version: SchemaVersion) -> DeltaOp {
    DeltaOp::Summary(SummaryDelta {
        summary: key.to_string(),
        version,
        change: SummaryChange::Drop,
    })
}

/// Apply one summary change to a tenant state whose schema is at `in_force` (the version of the
/// schema as the ops before it in the same delta left it). A change of groups computed under
/// another version leaves the summary not ready (SCL-024).
pub fn apply(tenant: &mut TenantState, delta: &SummaryDelta, in_force: SchemaVersion) {
    let summaries = tenant.summaries.get_or_insert_with(BTreeMap::new);
    match &delta.change {
        SummaryChange::Drop => {
            summaries.remove(&delta.summary);
        }
        SummaryChange::Reset { ready } => {
            summaries.insert(
                delta.summary.clone(),
                Arc::new(SummaryState {
                    version: in_force,
                    ready: *ready,
                    groups: BTreeMap::new(),
                }),
            );
        }
        SummaryChange::Replace(state) => {
            let mut state = SummaryState::clone(state);
            state.ready = state.ready && state.version == in_force;
            summaries.insert(delta.summary.clone(), Arc::new(state));
        }
        SummaryChange::Groups(groups) => {
            let Some(held) = summaries.get_mut(&delta.summary) else {
                return;
            };
            let state = Arc::make_mut(held);
            if delta.version != in_force {
                state.ready = false;
                return;
            }
            merge(state, groups);
        }
    }
    if summaries.is_empty() {
        tenant.summaries = None;
    }
}

/// Add group changes to a summary state.
pub fn merge(state: &mut SummaryState, groups: &[SummaryGroup]) {
    for change in groups {
        let id = group_id(&change.key);
        let mut acc = state.groups.get(&id).map(Acc::of).unwrap_or_default();
        acc.add(&Acc::of(change));
        if acc.is_zero() {
            state.groups.remove(&id);
        } else {
            state.groups.insert(id, acc.group(change.key.clone()));
        }
    }
}

/// Merge one group change into a stored group, for a store that keeps groups one row each:
/// `None` when the group is left empty and is removed.
pub fn merge_group(held: Option<&SummaryGroup>, change: &SummaryGroup) -> Option<SummaryGroup> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_summary__merge_group(
            crate::nm_bridge::to(&held),
            crate::nm_bridge::to(change),
        )
    }))
}

// ---------------------------------------------------------------------------------------------
// Reading, and the recount
// ---------------------------------------------------------------------------------------------

/// The summary a request would be served from: a maintained aggregate asked with no parameters and
/// no filter.
pub fn served_key(schema: &TenantSchema, request: &AggregateRequest) -> Option<String> {
    let def = schema.queries.get(&request.query)?;
    let agg = def
        .aggregates
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|a| a.id == request.aggregate)?;
    agg.maintained.as_ref()?;
    (request.params.is_empty() && request.filter.is_empty())
        .then(|| key(request.query.as_str(), request.aggregate.as_str()))
}

/// The answer of a maintained aggregate from its summary, or `None` when it is not served from it:
/// the request has parameters or a filter, the reader is not of its audience, the audience is no
/// longer eligible, or the summary has no ready state. Refusals are those of
/// [`crate::aggregates::run`] for the same records: a sum that does not fit, too many groups.
pub fn answer(
    state: &State,
    request: &AggregateRequest,
    ctx: &Context,
) -> Option<Result<AggregateResult, DomainError>> {
    let tenant = state.tenant.as_deref()?;
    let schema = &tenant.schema;
    let key = served_key(schema, request)?;
    let d = *declared(schema).get(&key)?;
    if !in_audience(tenant, d.decl, &ctx.principal) || eligibility(schema, &d).is_err() {
        return None;
    }
    let need = StateNeed::Summary(key.clone());
    if !crate::state::CoverageExt::covers(&state.coverage, &need) {
        return Some(Err(insufficient(need)));
    }
    let held = tenant.summaries.as_ref()?.get(&key)?;
    if !held.ready || held.version > schema.version {
        return None;
    }
    Some(result_of(schema, &d, held, tenant.revision))
}

/// The groups a ready summary is served as, by key: what [`answer`] serves its audience.
pub fn served_groups(
    schema: &TenantSchema,
    key: &str,
    held: &SummaryState,
) -> Option<Result<Vec<AggregateGroup>, DomainError>> {
    let d = *declared(schema).get(key)?;
    Some(result_of(schema, &d, held, crate::types::StateRevision(0)).map(|r| r.groups))
}

fn result_of(
    schema: &TenantSchema,
    d: &Declared<'_>,
    held: &SummaryState,
    revision: crate::types::StateRevision,
) -> Result<AggregateResult, DomainError> {
    let ungrouped = d.agg.group_by.is_none();
    // Groups in the order of `aggregates::run`: by value, the records with none last.
    let mut ordered: Vec<(Vec<(u8, Value)>, &SummaryGroup)> = held
        .groups
        .values()
        .filter(|g| g.count > 0)
        .map(|g| {
            let tagged = g
                .key
                .iter()
                .map(|v| {
                    if v.is_null() {
                        (1, Value::Null)
                    } else {
                        (0, v.clone())
                    }
                })
                .collect();
            (tagged, g)
        })
        .collect();
    ordered.sort_by(|a, b| a.0.cmp(&b.0));
    let empty = SummaryGroup {
        key: Vec::new(),
        count: 0,
        valued: 0,
        sum: "0".into(),
        values: Vec::new(),
    };
    if ungrouped && ordered.is_empty() {
        ordered.push((Vec::new(), &empty));
    }
    let mut groups = Vec::new();
    for (tagged, group) in &ordered {
        let at = |i: usize| {
            tagged
                .get(i)
                .filter(|(tag, _)| *tag == 0)
                .map(|(_, v)| v.clone())
        };
        groups.push(AggregateGroup {
            key: at(0),
            key_second: at(1),
            value: value_of(d.agg.kind, &Acc::of(group))?,
            rows: Vec::new(),
        });
    }
    if groups.len() > crate::limits::MAX_AGGREGATE_GROUPS {
        let message = format!(
            "aggregate {} of query {} has {} groups, more than the maximum of {}",
            d.agg.id,
            d.query.id,
            groups.len(),
            crate::limits::MAX_AGGREGATE_GROUPS
        );
        return Err(DomainError::new(ErrorKind::LimitExceeded, message.clone())
            .with(vec![Check::fail(aggregates::GROUP_BOUND_EXCEEDED, message)]));
    }
    Ok(AggregateResult {
        query: d.query.id.clone(),
        aggregate: d.agg.id.clone(),
        groups,
        scanned: 0,
        depends_on: aggregates::dependencies(schema, &d.query.id, &d.agg.id).unwrap_or_default(),
        revision,
        schema_version: schema.version,
        maintained: Some(true),
    })
}

/// The value of one group, narrowed as [`crate::aggregates`] narrows it.
pub fn value_of(kind: AggregateKind, acc: &Acc) -> Result<Option<Value>, DomainError> {
    let overflow = |what: &str| {
        let message = format!("{what} does not fit the type of its field");
        DomainError::new(ErrorKind::LimitExceeded, message.clone())
            .with(vec![Check::fail(aggregates::SUM_OVERFLOW, message)])
    };
    Ok(match kind {
        AggregateKind::Count => Some(Value::Int(
            i64::try_from(acc.count).map_err(|_| overflow("a count"))?,
        )),
        AggregateKind::Sum => Some(Value::Int(
            i64::try_from(acc.sum).map_err(|_| overflow("a sum"))?,
        )),
        AggregateKind::Average => {
            if acc.valued == 0 {
                None
            } else {
                Some(Value::Int(
                    i64::try_from(acc.sum / acc.valued).map_err(|_| overflow("an average"))?,
                ))
            }
        }
        AggregateKind::Minimum => acc.values.keys().next().cloned(),
        AggregateKind::Maximum => acc.values.keys().next_back().cloned(),
        AggregateKind::Top => None,
    })
}

/// The recount of a summary: the same aggregate computed again, without a bound, over every record
/// of its object type, fed one page at a time.
pub struct Recount<'a> {
    d: Declared<'a>,
    types: BTreeMap<FieldId, FieldType>,
    groups: Groups,
    /// Records examined.
    pub examined: u64,
    /// The most groups one record counts toward.
    pub widest: usize,
}

impl<'a> Recount<'a> {
    pub fn new(schema: &'a TenantSchema, key: &str) -> Option<Recount<'a>> {
        let d = *declared(schema).get(key)?;
        Some(Recount {
            d,
            types: types_of(schema, d.query, d.agg),
            groups: Groups::new(),
            examined: 0,
            widest: 0,
        })
    }

    pub fn object(&self) -> &ObjectTypeId {
        &self.d.query.object
    }

    /// Count one page of records. The fan-out cap is not applied: every record here was accepted.
    pub fn add<'r>(&mut self, records: impl IntoIterator<Item = &'r Arc<Record>>) {
        for record in records {
            self.examined += 1;
            if !selected(self.d.query, record) {
                continue;
            }
            let keys = group_keys(record, self.d.agg, &self.types);
            self.widest = self.widest.max(keys.len());
            count_in(&mut self.groups, self.d.agg, &self.types, record, keys, 1);
        }
    }

    /// The summary state the recount gives, at schema version `version`.
    pub fn finish(self, version: SchemaVersion) -> SummaryState {
        let groups = to_groups(self.groups)
            .into_iter()
            .map(|g| (group_id(&g.key), g))
            .collect();
        SummaryState {
            version,
            ready: true,
            groups,
        }
    }
}

/// Whether a maintained summary holds exactly the groups of a recount.
pub fn same_groups(a: &SummaryState, b: &SummaryState) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_summary__same_groups(crate::nm_bridge::to(a), crate::nm_bridge::to(b))
    }))
}

/// The groups on which two states differ, by group id, for a report of a failed recount.
pub fn differences(a: &SummaryState, b: &SummaryState) -> Vec<String> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_summary__differences(crate::nm_bridge::to(a), crate::nm_bridge::to(b))
    }))
}

/// The change of a rebuild: the recount of the records as the commit leaves them replaces the
/// summary, ready when computed under the schema in force.
pub fn rebuild_op(key: &str, state: SummaryState) -> DeltaOp {
    DeltaOp::Summary(SummaryDelta {
        summary: key.to_string(),
        version: state.version,
        change: SummaryChange::Replace(Arc::new(state)),
    })
}

/// How an aggregate request is answered, one line per step: from the summary, or from the records
/// and why not from the summary. A seam for explain-query (ST-4), which states the plan in full.
pub fn plan(state: &State, request: &AggregateRequest, ctx: &Context) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(tenant) = state.tenant.as_deref() else {
        return vec!["no such tenant".into()];
    };
    let schema = &tenant.schema;
    let Some(def) = schema.queries.get(&request.query) else {
        return vec![format!("no query {}", request.query)];
    };
    let declared_here = declared(schema);
    let key = key(request.query.as_str(), request.aggregate.as_str());
    match declared_here.get(&key) {
        None => lines.push(format!("{key} is not a maintained summary")),
        Some(d) => {
            let held = tenant.summaries.as_ref().and_then(|s| s.get(&key));
            let why_not = if served_key(schema, request).is_none() {
                Some("the request has parameters or a filter".to_string())
            } else if !in_audience(tenant, d.decl, &ctx.principal) {
                Some("the reader holds no role of its audience".to_string())
            } else if let Err(reason) = eligibility(schema, d) {
                Some(format!("its audience is not eligible: {reason}"))
            } else {
                match held {
                    None => Some("the store holds no state for it".to_string()),
                    Some(h) if !h.ready => Some("it has no ready commit".to_string()),
                    Some(_) => None,
                }
            };
            match (why_not, held) {
                (None, Some(h)) => {
                    lines.push(format!(
                        "read summary {key}: ready, built at schema version {}, {} groups",
                        h.version.0,
                        h.groups.len()
                    ));
                    lines.push("records read: 0".into());
                    return lines;
                }
                (Some(why), _) => lines.push(format!("summary {key} not used: {why}")),
                (None, None) => {}
            }
        }
    }
    match crate::query_plan::filter_access(schema, def, &request.params, Some(&ctx.principal)) {
        crate::query_plan::FilterAccess::Values { field, values } => lines.push(format!(
            "read the records the index of {field} holds for {} value(s)",
            values.len()
        )),
        _ => {
            lines.push(format!(
                "scan {} in id order: one window of {} records",
                def.object,
                crate::limits::MAX_SCAN_RECORDS + 1
            ));
            lines.push(format!(
                "refused with {} when the type holds more than {} records",
                aggregates::SCAN_BOUND_EXCEEDED,
                crate::limits::MAX_SCAN_RECORDS
            ));
        }
    }
    lines
}
