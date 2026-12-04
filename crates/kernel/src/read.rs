//! Authorized reads. A read never changes state and never returns a record the principal's
//! policies do not grant.

use crate::expr::{self, Env};
use crate::intent::{Context, DomainError, DomainErrorExt, ErrorKind, ReadRequest, ReadResult};
use crate::limits;
use crate::rules::{
    authorize, authorize_needing, insufficient, missing_error, roles_of, Lookup, Subject,
};
use crate::schema::{Action, Resource, TenantSchema};
use crate::state::{Principal, Record, RecordExt, State, StateNeed, TenantState};
use crate::types::{FieldId, FieldTypeExt, RoleId, Timestamp, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// What a reader receives of a record: the record without the fields whose `read` condition
/// does not hold for them. A condition that cannot be evaluated hides the field, unless it
/// failed because the snapshot lacks a record it follows: that is `InsufficientState`, so the
/// shell loads the record and asks again. The system reads everything. Policy conditions, query filters and constraints see the whole record,
/// because they run inside the kernel; only what leaves it is trimmed.
pub(crate) fn redact(
    lookup: Lookup<'_>,
    principal: &Principal,
    roles: &BTreeSet<RoleId>,
    now: Timestamp,
    record: &Arc<Record>,
) -> Result<Arc<Record>, DomainError> {
    if matches!(principal, Principal::System) {
        return Ok(record.clone());
    }
    let Some(def) = lookup.tenant.schema.objects.get(&record.object) else {
        return Ok(record.clone());
    };
    let params: BTreeMap<String, Value> = BTreeMap::new();
    let env = Env {
        record: Some(record),
        old: Some(record),
        new: Some(record),
        params: &params,
        now,
        principal,
        roles,
        lookup: Some(lookup),
    };
    let mut hidden = Vec::new();
    for field in def.fields.values() {
        let Some(rule) = field.read.as_ref() else {
            continue;
        };
        if !record.fields.contains_key(&field.id) {
            continue;
        }
        let shown = expr::holds(rule, &env);
        if shown.is_err() {
            if let Some(missing) = missing_error(rule, &env) {
                return Err(missing);
            }
        }
        if !shown.unwrap_or(false) {
            hidden.push(field.id.clone());
        }
    }
    if hidden.is_empty() {
        return Ok(record.clone());
    }
    let mut shown = Record::clone(record);
    for field in &hidden {
        shown.fields.remove(field);
    }
    Ok(Arc::new(shown))
}

/// Whether a principal may read a record. The same decision `read` makes per row; the shell
/// uses it to decide who receives an event about the record.
pub fn visible(
    tenant: &TenantState,
    principal: &Principal,
    record: &Record,
    now: Timestamp,
) -> bool {
    authorize(
        tenant,
        &tenant.schema,
        principal,
        now,
        Action::Read,
        &Resource::Object(record.object.clone()),
        Subject::stored(record),
        None,
    )
    .0
}

/// [`visible`] with the snapshot's lookup, so a Read policy that follows a reference is decided
/// on the record it reaches. A policy that needs a record the snapshot does not hold is
/// `InsufficientState` naming it, not a denial.
pub fn visible_in(
    lookup: Lookup<'_>,
    principal: &Principal,
    record: &Record,
    now: Timestamp,
) -> Result<bool, DomainError> {
    let (allowed, _, needed) = authorize_needing(
        lookup.tenant,
        &lookup.tenant.schema,
        principal,
        now,
        Action::Read,
        &Resource::Object(record.object.clone()),
        Subject::stored(record),
        Some(lookup),
    );
    if !allowed {
        if let Some(need) = needed {
            return Err(insufficient(need));
        }
    }
    Ok(allowed)
}

/// The state a read is expected to need. A named query needs a bounded window of its object
/// type, never the whole of it (KRN-1286); a request the kernel will refuse needs nothing.
pub fn read_needs(schema: &TenantSchema, request: &ReadRequest) -> Vec<StateNeed> {
    read_needs_with_stats(schema, request, None)
}

/// [`read_needs`] for a read planned with the store's statistics of the query's object type.
pub fn read_needs_with_stats(
    schema: &TenantSchema,
    request: &ReadRequest,
    stats: Option<&crate::query_plan::TypeStats>,
) -> Vec<StateNeed> {
    match request {
        ReadRequest::Named {
            query,
            params,
            page_size,
            cursor,
        } => {
            let Some(def) = schema.queries.get(query) else {
                return Vec::new();
            };
            crate::query_plan::named_needs(schema, def, params, *page_size, cursor.as_ref(), stats)
        }
        ReadRequest::Records { object, ids } if ids.len() <= limits::MAX_READ_IDS => ids
            .iter()
            .map(|id| StateNeed::Record {
                object: object.clone(),
                id: *id,
            })
            .collect(),
        ReadRequest::Records { .. } => Vec::new(),
    }
}

/// Answer a read request against a snapshot.
pub fn read(
    state: &State,
    request: &ReadRequest,
    ctx: &Context,
) -> Result<ReadResult, DomainError> {
    read_with_stats(state, request, ctx, None)
}

/// [`read`] with a named query served by the plan the store's statistics of its object type
/// choose among the sound plans ([`crate::query_plan::chosen_plan`]): the same rows (SCL-018).
pub fn read_with_stats(
    state: &State,
    request: &ReadRequest,
    ctx: &Context,
    stats: Option<&crate::query_plan::TypeStats>,
) -> Result<ReadResult, DomainError> {
    if state.tenant_id != ctx.tenant {
        return Err(DomainError::new(
            ErrorKind::TenantMismatch,
            "snapshot is of another tenant",
        ));
    }
    let tenant = state
        .tenant
        .as_deref()
        .filter(|tenant| tenant.id == ctx.tenant)
        .ok_or_else(|| DomainError::new(ErrorKind::TenantNotFound, "no such tenant"))?;
    let lookup = Lookup {
        tenant,
        coverage: &state.coverage,
    };
    let schema = &tenant.schema;

    let next = None;
    let rows: Vec<Arc<Record>> = match request {
        ReadRequest::Records { object, ids } => {
            if ids.len() > limits::MAX_READ_IDS {
                return Err(DomainError::new(
                    ErrorKind::LimitExceeded,
                    format!(
                        "{} ids in one read is more than the maximum of {}",
                        ids.len(),
                        limits::MAX_READ_IDS
                    ),
                ));
            }
            if !schema.objects.contains_key(object) {
                return Err(DomainError::new(
                    ErrorKind::UnknownObject,
                    format!("no object type {object}"),
                ));
            }
            let mut rows = Vec::new();
            for id in ids {
                if let Some(record) = lookup.record(object, *id)? {
                    if visible_in(lookup, &ctx.principal, record, ctx.now)? {
                        rows.push(record.clone());
                    }
                }
            }
            rows
        }
        // Named queries are planned, read and redacted in `query_plan` (KRN-2520).
        ReadRequest::Named {
            query,
            params,
            page_size,
            cursor,
        } => {
            return crate::query_plan::read_named(
                lookup,
                query,
                params,
                *page_size,
                cursor.as_ref(),
                ctx,
                stats,
            );
        }
    };
    let roles = roles_of(tenant, &ctx.principal);
    let rows: Vec<Arc<Record>> = rows
        .iter()
        .map(|record| redact(lookup, &ctx.principal, &roles, ctx.now, record))
        .collect::<Result<_, _>>()?;
    Ok(ReadResult {
        rows,
        revision: tenant.revision,
        schema_version: schema.version,
        next,
        depths: None,
    })
}

/// The records a decision of who may read `record` can follow references into: for each reference
/// field that a Read policy of the record's object type follows (`through`), the record the field
/// refers to. A live delivery path loads these before it asks [`visible_in`] for every subscriber
/// (D-8402), so that an audience stated through a reference, such as "the author of the content
/// this engagement is about", is decided on the record it reaches and never for lack of it.
pub fn audience_needs(schema: &TenantSchema, record: &Record) -> Vec<StateNeed> {
    let Some(def) = schema.objects.get(&record.object) else {
        return Vec::new();
    };
    let mut followed = BTreeSet::new();
    for policy in schema.policies.values() {
        let reads_here = policy.actions.contains(&Action::Read)
            && match &policy.resource {
                Resource::AnyObject => true,
                Resource::Object(object) => *object == record.object,
                _ => false,
            };
        if let (true, Some(condition)) = (reads_here, &policy.condition) {
            crate::aggregates::walk(condition, &mut |expr| {
                if let crate::expr::Expr::Through(_, field, _) = expr {
                    followed.insert(field.clone());
                }
            });
        }
    }
    // D-8403: the scope of a role assigned to some person on this object type decides whether
    // that person reads the record, so what it follows is needed too.
    for scoped in schema.scoped_roles.iter().flatten() {
        if scoped.object == record.object {
            crate::aggregates::walk(&scoped.scope, &mut |expr| {
                if let crate::expr::Expr::Through(_, field, _) = expr {
                    followed.insert(field.clone());
                }
            });
        }
    }
    let mut needs = Vec::new();
    for name in followed {
        let Ok(id) = FieldId::new(name) else {
            continue;
        };
        let (Some(field), Value::Ref(target)) = (def.fields.get(&id), record.get(&id)) else {
            continue;
        };
        if let Some((object, _, _)) = field.ty.ref_target() {
            needs.push(StateNeed::Record {
                object: object.clone(),
                id: *target,
            });
        }
    }
    needs
}
