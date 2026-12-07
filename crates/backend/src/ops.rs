//! The operations the backend performs for a caller. Each one loads state through the storage
//! contract, lets the kernel decide, and reports. No domain rule is written here.

use crate::app::{ApiError, App, LOG};
use crate::auth::Identity;
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use strata_kernel::editor_rules::record_rules as editor_record_rules;
use strata_kernel::ext::*;
use strata_kernel::refs_in;
use strata_kernel::rules::Lookup;
use strata_kernel::{
    visible, Check, Context, DomainError, ErrorKind, Expr, FieldId, Intent, InvitationId,
    ObjectTypeId, Output, PageCursor, Principal, PrincipalId, QueryId, ReadRequest, ReadResult,
    Record, RecordId, RoleId, SettingId, State, StateNeed, StateRevision, TeamId, TenantId,
    TenantState, Value, ViewSection,
};
use strata_protocol::api::{
    ErrorCode, MembersReply, MembersRequest, Mutation, MutationReply, ViewRequest, MAX_VIEW_LIMIT,
};
use strata_storage_api::{execute_admitting, execute_at, ExecuteError, Executed, StoreError};
use strata_substrate::affordance::{row_affordances, SESSION_BUDGET};
use strata_substrate::plain::coerce_fields;
use strata_substrate::project::{
    aggregate_request_with, argument_values, decode_cursor, encode_cursor, groups_by_row,
    included_refs, lookup_by_rows, match_route, name_for_reader, principal_value,
    resolved_settings, section_order, section_request_with, select_fields, title_of,
    view_reads_reader, with_page, PersonInfo, RefTargets, SectionData, ViewData,
    MEMBER_NAMES_SETTING,
};
use strata_substrate::ui::{screen_view_access, Viewer};

/// The tenant's schema, members and counters, without records.
pub fn header(app: &App, identity: &Identity) -> Result<Arc<TenantState>, ApiError> {
    app.store
        .load(&identity.tenant, &[])?
        .tenant
        .ok_or_else(|| ApiError::new(ErrorCode::NotFound, format!("no site {}", identity.tenant)))
}

/// The refusal of a change that was decided on a site at one revision when the site has moved
/// on: a conflict that names the revision the site is at now, and the kind `StaleRevision` that
/// the Impact Lab's own refusal of a stale projection carries.
pub fn stale_revision(at: StateRevision, found: Option<StateRevision>) -> ApiError {
    let now = found.map_or_else(|| "unknown".to_string(), |revision| revision.0.to_string());
    let mut error = ApiError::new(
        ErrorCode::Conflict,
        format!("The site is at revision {now}, not {}: it changed since this projection was taken. Project again.", at.0),
    );
    error.0.kind = Some("StaleRevision".to_string());
    error
}

/// Decide and commit one intent, with logging and counters around it.
pub fn run_intent(
    app: &App,
    ctx: &Context,
    intent: &Intent,
    anonymous: bool,
) -> Result<Executed, ApiError> {
    run_intent_at(app, ctx, intent, anonymous, None)
}

/// [`run_intent`] for a change decided on the site at revision `at`: committed only while the
/// site is still at it, and a conflict that names the site's revision otherwise, without deciding
/// again on the newer state ([`strata_storage_api::execute_at`]).
///
/// A change of configuration or of roles is an audit entry with the previous and the new value
/// ([`crate::change_audit`], OPS-329).
pub fn run_intent_at(
    app: &App,
    ctx: &Context,
    intent: &Intent,
    anonymous: bool,
    at: Option<StateRevision>,
) -> Result<Executed, ApiError> {
    run_intent_by(app, ctx, intent, anonymous, at, None)
}

/// [`run_intent`] for a change an identity provider makes: the kernel decides it as `ctx` (the
/// authority the platform acts with), and the audit names the provider and its provisioning token
/// as the actor, never the person `ctx` stands for (OBS-3127).
pub fn run_intent_attributed(
    app: &App,
    ctx: &Context,
    intent: &Intent,
    attribution: &crate::authz_audit::Attribution,
) -> Result<Executed, ApiError> {
    run_intent_by(app, ctx, intent, false, None, Some(attribution))
}

fn run_intent_by(
    app: &App,
    ctx: &Context,
    intent: &Intent,
    anonymous: bool,
    at: Option<StateRevision>,
    by: Option<&crate::authz_audit::Attribution>,
) -> Result<Executed, ApiError> {
    let prior = crate::change_audit::before(app, ctx, intent);
    let done = match run_intent_unaudited_by(app, ctx, intent, anonymous, at, by) {
        Ok(done) => done,
        Err(error) => {
            crate::change_audit::refused(app, ctx, intent, &error);
            return Err(error);
        }
    };
    crate::change_audit::record(app, ctx, intent, prior, &done, by);
    Ok(done)
}

/// [`run_intent`] for the installation of a tenant, which leaves no change audit entries: a tenant
/// that is being installed has no earlier configuration to change.
pub fn run_intent_unaudited(
    app: &App,
    ctx: &Context,
    intent: &Intent,
    anonymous: bool,
) -> Result<Executed, ApiError> {
    run_intent_unaudited_by(app, ctx, intent, anonymous, None, None)
}

fn run_intent_unaudited_by(
    app: &App,
    ctx: &Context,
    intent: &Intent,
    anonymous: bool,
    at: Option<StateRevision>,
    by: Option<&crate::authz_audit::Attribution>,
) -> Result<Executed, ApiError> {
    // A file attached to a record must be one the caller may attach (w5fileref).
    crate::files::attach::check_intent(app, ctx, intent)?;
    // A write past the tenant's stored-bytes allowance is refused, naming the quota (BIL-151).
    crate::quota::check_write(app, ctx, intent)?;
    // A change of someone's roles ends their sessions in the commit itself. The ones that are
    // live now are noted first, to be announced and to have their sockets closed.
    let affected = match intent {
        Intent::AssignRole { principal, .. }
        | Intent::RevokeRole { principal, .. }
        | Intent::EraseSubject {
            subject: principal, ..
        } => app
            .store
            .live_sessions_of(&ctx.tenant, Some(principal), ctx.now)?,
        _ => Vec::new(),
    };
    app.stats.in_flight.fetch_add(1, Ordering::Relaxed);
    // The request's deadline: a change that was not committed by the time the caller was told
    // "timed out" is not committed afterwards; a retry with the same key learns the outcome.
    // The jobs the commit creates are held to the tenant's allowance, never refusing the change
    // (D-6533).
    let deadline = strata_runtime::server::work_deadline();
    let result = match at {
        Some(at) => execute_at(app.store.as_ref(), intent, ctx, deadline, at),
        None if app.writers.enabled() => app.writers.submit(app, intent, ctx, deadline),
        None => execute_admitting(
            app.store.as_ref(),
            intent,
            ctx,
            deadline,
            Some(&crate::quota::JobAdmitter { app }),
        ),
    };
    app.stats.in_flight.fetch_sub(1, Ordering::Relaxed);
    match &result {
        Ok(done) => {
            app.stats
                .record(ctx.tenant.as_str(), intent.name(), None, done.conflicts);
            LOG.info(
                "kernel.accepted",
                &ctx.correlation,
                json!({
                    "tenant": ctx.tenant.as_str(),
                    "intent": intent.name(),
                    "revision": done.receipt.revision.0,
                    "events": done.transition.events.len(),
                    "checks": done.transition.evidence.len(),
                    "conflicts_retried": done.conflicts,
                }),
            );
            app.hub.committed();
            crate::projections::committed(app, ctx, intent, done);
            let by = match by {
                Some(provider) => provider.fields(),
                None => crate::authz_audit::actor_fields(&ctx.principal),
            };
            crate::auth::announce_ended(app, affected, &ctx.correlation, &by);
        }
        Err(ExecuteError::Domain(error)) => {
            app.stats
                .record(ctx.tenant.as_str(), intent.name(), Some(error.kind), 0);
            let failed: Vec<&str> = error
                .evidence
                .iter()
                .filter(|c| !c.passed)
                .map(|c| c.rule.as_str())
                .collect();
            let line = json!({
                "at": ctx.now.0,
                "tenant": ctx.tenant.as_str(),
                "intent": intent.name(),
                "kind": format!("{:?}", error.kind),
                "failed": failed,
                "correlation": ctx.correlation,
            });
            LOG.info("kernel.rejected", &ctx.correlation, line.clone());
            // A write to a view is refused and audited (D-8404, ADM-1612).
            if error.kind == ErrorKind::ViewReadOnly {
                app.audit("view.write_refused", &ctx.correlation, line.clone());
            }
            audit_separation_refusal(app, ctx, intent, error);
            app.stats.recent_rejections.push(line);
        }
        Err(ExecuteError::Store(error)) => {
            LOG.error(
                "store.failed",
                &ctx.correlation,
                json!({ "intent": intent.name(), "error": error.to_string() }),
            );
        }
    }
    result.map_err(|error| match (&error, at) {
        (ExecuteError::Store(StoreError::Conflict { found, .. }), Some(at)) => {
            stale_revision(at, *found)
        }
        _ => ApiError::execute(error, anonymous),
    })
}

/// ADM-1605, ADM-1606, ADM-1607: a refusal of an agent's call (outside its ceiling, to an operation
/// whose policy is deny, or for an administration power) is audited too, naming the agent and the
/// person it acted for as `actor`.
///
/// ADM-1613, ADM-1624, ADM-1629, ADM-1630, ADM-1611: a refusal for acting on oneself, for leaving
/// the tenant without an owner, for giving one person two duties the platform keeps apart, and
/// for a scope that names a field the object type does not have is an audit entry of the tenant,
/// naming the actor, the intent, the kind and the checks that failed, on top of the line the
/// kernel's rejection already writes to the log.
fn audit_separation_refusal(
    app: &App,
    ctx: &Context,
    intent: &Intent,
    error: &strata_kernel::DomainError,
) {
    let event = match error.kind {
        ErrorKind::SelfAction => "refused.self_action",
        ErrorKind::LastOwner => "refused.last_owner",
        ErrorKind::ConflictingRoles => "refused.conflicting_roles",
        ErrorKind::AgentCeilingDenies => "refused.agent_ceiling_denies",
        ErrorKind::AgentDenied => "refused.agent_denied",
        ErrorKind::AgentAdminPower => "refused.agent_admin_power",
        ErrorKind::ScopeUnknownField => "refused.scope_unknown_field",
        // An update or a delete of a record of an append-only type, by any path (OBS-3128).
        ErrorKind::AppendOnly => "refused.append_only",
        // ADM-1648: every other refusal of a scoped assignment or of taking one away is audited
        // too, whatever its kind.
        _ if is_scoped_role_intent(intent) => "refused.scoped_role",
        _ => return,
    };
    let failed: Vec<&str> = error
        .evidence
        .iter()
        .filter(|check| !check.passed)
        .map(|check| check.rule.as_str())
        .collect();
    app.audit(
        event,
        &ctx.correlation,
        json!({
            "tenant": ctx.tenant.as_str(),
            "intent": intent.name(),
            "kind": format!("{:?}", error.kind),
            "actor": match &ctx.principal {
                strata_kernel::Principal::User(id) => json!(id.as_str()),
                other => json!(format!("{other:?}").to_lowercase()),
            },
            "agent": ctx.agent.as_ref().map(|call| call.agent.as_str()),
            "failed": failed,
            "message": error.message,
        }),
    );
}

/// Whether an intent makes or takes away a scoped role assignment (ADM-1648).
fn is_scoped_role_intent(intent: &Intent) -> bool {
    matches!(
        intent,
        Intent::AssignScopedRole { .. } | Intent::RevokeScopedRole { .. }
    )
}

fn object_id(name: &str) -> Result<ObjectTypeId, ApiError> {
    ObjectTypeId::new(name)
        .map_err(|_| ApiError::new(ErrorCode::NotFound, format!("no object type {name}")))
}

/// Apply a record mutation given as plain JSON.
///
/// The caller's idempotency key, when it sent one, is in the identity and so in the context of
/// the intent: repeating the request with the same key returns the first reply and changes
/// nothing.
pub fn mutate(
    app: &App,
    identity: &Identity,
    mutation: &Mutation,
) -> Result<MutationReply, ApiError> {
    let tenant = header(app, identity)?;
    let fields_of = |object: &ObjectTypeId, fields: &serde_json::Map<String, Json>| {
        let Some(def) = tenant.schema.objects.get(object) else {
            // A write that names a view is the kernel's to refuse with `ViewReadOnly` (ADM-1612).
            if strata_kernel::ViewId::new(object.as_str())
                .is_ok_and(|view| tenant.schema.views.contains_key(&view))
            {
                return Ok(BTreeMap::new());
            }
            return Err(ApiError::new(
                ErrorCode::NotFound,
                format!("no object type {object}"),
            ));
        };
        coerce_fields(def, fields, &|_| None).map_err(|problem| {
            let mut error = ApiError::new(ErrorCode::Invalid, problem.clone());
            let field = problem.split(':').next().unwrap_or("").trim().to_string();
            error.0.failed.push(strata_kernel::Check::fail(
                format!("input:{object}.{field}"),
                problem,
            ));
            error
        })
    };
    let intent = match mutation {
        Mutation::Create { object, fields } => {
            let object = object_id(object)?;
            Intent::CreateRecord {
                fields: fields_of(&object, fields)?,
                object,
            }
        }
        Mutation::Update {
            object,
            id,
            fields,
            expected_version,
        } => {
            let object = object_id(object)?;
            Intent::UpdateRecord {
                fields: fields_of(&object, fields)?,
                object,
                id: RecordId(*id),
                expected_version: *expected_version,
            }
        }
        Mutation::Delete {
            object,
            id,
            expected_version,
        } => Intent::DeleteRecord {
            object: object_id(object)?,
            id: RecordId(*id),
            expected_version: *expected_version,
        },
    };
    // A key is scoped by principal. Every anonymous caller is the same principal, so one of them
    // could read another's first result under a key they both chose: a key needs a signed-in
    // caller.
    if identity.idempotency_key.is_some() && identity.anonymous() {
        return Err(ApiError::new(
            ErrorCode::Unauthenticated,
            "Sign in to use an idempotency key.",
        ));
    }
    let ctx = identity.context(app);
    let done = match run_intent(app, &ctx, &intent, identity.anonymous()) {
        Err(error) if error.0.kind.as_deref() == Some("Unauthorized") => {
            return Err(hide_unreadable(app, identity, &intent).unwrap_or(error))
        }
        other => other?,
    };
    let (object, id, version) = match &done.transition.output {
        Output::Record {
            object,
            id,
            version,
        } => (object, id, Some(*version)),
        Output::Deleted { object, id } => (object, id, None),
        other => {
            return Err(ApiError::new(
                ErrorCode::Internal,
                format!("unexpected output {other:?}"),
            ))
        }
    };
    Ok(MutationReply {
        object: object.as_str().to_string(),
        id: id.0,
        version,
        revision: done.receipt.revision.0,
        event_seq: done.transition.delta.event_seq,
        checks_passed: done.transition.evidence.len(),
        fields: match mutation {
            Mutation::Create { fields, .. } | Mutation::Update { fields, .. } => {
                Some(fields.clone())
            }
            Mutation::Delete { .. } => None,
        },
    })
}

/// A refused change to a record the caller cannot even read answers exactly as a change to a
/// record that does not exist: "not allowed" would tell them it is there. Returns the reply to
/// send instead, or `None` when the record is readable and the refusal may stand.
fn hide_unreadable(app: &App, identity: &Identity, intent: &Intent) -> Option<ApiError> {
    let (Intent::UpdateRecord { object, id, .. } | Intent::DeleteRecord { object, id, .. }) =
        intent
    else {
        return None;
    };
    let need = StateNeed::Record {
        object: object.clone(),
        id: *id,
    };
    let readable = app
        .store
        .load(&identity.tenant, &[need])
        .ok()
        .and_then(|state| state.tenant)
        .and_then(|tenant| {
            tenant
                .record(object, *id)
                .map(|record| visible(&tenant, &identity.principal, record, app.now()))
        })
        .unwrap_or(false);
    if readable {
        return None;
    }
    // The kernel's own reply for a record that is not there.
    let message = format!("no {object} {id}");
    let missing = DomainError::new(ErrorKind::UnknownRecord, message.clone())
        .with(vec![Check::fail("intent:unknown_record", message)]);
    Some(ApiError::domain(missing, identity.anonymous()))
}

/// Who created a record is told only to its creator. Principal ids are login identities, so
/// anyone else would learn the sign-in name of every author.
fn without_others_authorship(principal: &Principal, record: &Arc<Record>) -> Arc<Record> {
    let own = matches!(principal, Principal::User(id) if record.created_by.as_ref() == Some(id));
    if own || record.created_by.is_none() {
        return record.clone();
    }
    let mut shown = Record::clone(record);
    shown.created_by = None;
    Arc::new(shown)
}

/// Parse a name the browser sent into a kernel identifier, or refuse the request as invalid.
fn named<T, E: std::fmt::Display>(what: &str, parsed: Result<T, E>) -> Result<T, ApiError> {
    parsed.map_err(|problem| ApiError::new(ErrorCode::Invalid, format!("{what}: {problem}")))
}

/// The scope of a scoped role assignment: the kernel's expression as JSON, or text of the tenant
/// rule language, which a person writing a request by hand finds easier to get right.
fn scope_of(scope: &Json) -> Result<Expr, ApiError> {
    match scope {
        Json::String(text) => named("scope", strata_kernel::expr::parse(text)),
        other => named("scope", serde_json::from_value::<Expr>(other.clone())),
    }
}

/// Change who holds which role: assign or revoke a role, add or remove a team member, invite and
/// redeem, and revoke an invitation (ADM-150 to ADM-153, ADM-1083). Each is one kernel intent,
/// decided by the kernel as the signed-in person. The address an invitation is redeemed with is
/// never read from the request: it is the verified address of the signed-in account, which
/// `Identity::context` puts in the context.
///
/// Implements: ADM-1083
pub fn members(
    app: &App,
    identity: &Identity,
    request: &MembersRequest,
) -> Result<MembersReply, ApiError> {
    let intent = match intent_of_members(request) {
        Ok(intent) => intent,
        Err(error) => {
            // A scoped role request that names no valid intent is a refusal too (ADM-1648).
            if matches!(
                request,
                MembersRequest::AssignScopedRole { .. } | MembersRequest::RevokeScopedRole { .. }
            ) {
                let ctx = identity.context(app);
                app.audit(
                    "refused.scoped_role",
                    &ctx.correlation,
                    json!({
                        "tenant": ctx.tenant.as_str(),
                        "kind": "InvalidIntent",
                        "actor": match &ctx.principal {
                            Principal::User(id) => json!(id.as_str()),
                            other => json!(format!("{other:?}").to_lowercase()),
                        },
                        "message": error.describe(),
                    }),
                );
            }
            return Err(error);
        }
    };
    let ctx = identity.context(app);
    let done = run_intent(app, &ctx, &intent, identity.anonymous())?;
    Ok(MembersReply {
        revision: done.receipt.revision.0,
        event_seq: done.transition.delta.event_seq,
        checks_passed: done.transition.evidence.len(),
        held: crate::holds::notice_of(&done.transition.output),
    })
}

/// The kernel intent a members request names.
fn intent_of_members(request: &MembersRequest) -> Result<Intent, ApiError> {
    Ok(match request {
        MembersRequest::AssignRole { principal, role } => Intent::AssignRole {
            principal: named("principal", PrincipalId::new(principal.as_str()))?,
            role: named("role", RoleId::new(role.as_str()))?,
        },
        MembersRequest::RevokeRole { principal, role } => Intent::RevokeRole {
            principal: named("principal", PrincipalId::new(principal.as_str()))?,
            role: named("role", RoleId::new(role.as_str()))?,
        },
        MembersRequest::AssignScopedRole {
            principal,
            role,
            object,
            scope,
        } => Intent::AssignScopedRole {
            principal: named("principal", PrincipalId::new(principal.as_str()))?,
            role: named("role", RoleId::new(role.as_str()))?,
            object: named("object", ObjectTypeId::new(object.as_str()))?,
            scope: scope_of(scope)?,
        },
        MembersRequest::RevokeScopedRole {
            principal,
            role,
            object,
        } => Intent::RevokeScopedRole {
            principal: named("principal", PrincipalId::new(principal.as_str()))?,
            role: named("role", RoleId::new(role.as_str()))?,
            object: named("object", ObjectTypeId::new(object.as_str()))?,
        },
        MembersRequest::AddTeamMember { team, principal } => Intent::AddTeamMember {
            team: named("team", TeamId::new(team.as_str()))?,
            principal: named("principal", PrincipalId::new(principal.as_str()))?,
        },
        MembersRequest::RemoveTeamMember { team, principal } => Intent::RemoveTeamMember {
            team: named("team", TeamId::new(team.as_str()))?,
            principal: named("principal", PrincipalId::new(principal.as_str()))?,
        },
        MembersRequest::Invite {
            invitation,
            address,
            roles,
        } => Intent::CreateInvitation {
            invitation: named("invitation", InvitationId::new(invitation.as_str()))?,
            address: address.clone(),
            roles: roles
                .iter()
                .map(|role| named("role", RoleId::new(role.as_str())))
                .collect::<Result<BTreeSet<_>, _>>()?,
        },
        MembersRequest::Redeem { invitation } => Intent::RedeemInvitation {
            invitation: named("invitation", InvitationId::new(invitation.as_str()))?,
        },
        MembersRequest::RevokeInvitation { invitation } => Intent::RevokeInvitation {
            invitation: named("invitation", InvitationId::new(invitation.as_str()))?,
        },
    })
}

/// The fields a view declares: those of the object of each section's query and of the objects its
/// included references lead to.
fn declared_fields(
    schema: &strata_kernel::TenantSchema,
    def: &strata_kernel::ViewDef,
) -> BTreeSet<FieldId> {
    let mut declared = BTreeSet::new();
    for section in def.sections.values() {
        let Some(query) = schema.queries.get(&section.query) else {
            continue;
        };
        let Some(object) = schema.objects.get(&query.object) else {
            continue;
        };
        declared.extend(object.fields.keys().cloned());
        for field in &section.include {
            if let Some((target, _, _)) = object.fields.get(field).and_then(|f| f.ty.ref_target()) {
                if let Some(target) = schema.objects.get(target) {
                    declared.extend(target.fields.keys().cloned());
                }
            }
        }
    }
    declared
}

/// The field selection of a delivery request, checked against the fields the view declares
/// (CMS-163): at least one name, each a field of the view. A name the view does not declare is
/// refused, not ignored, so that a misspelt field is not mistaken for one that is empty.
fn field_selection(
    schema: &strata_kernel::TenantSchema,
    def: &strata_kernel::ViewDef,
    names: &[String],
) -> Result<BTreeSet<FieldId>, ApiError> {
    if names.is_empty() {
        return Err(ApiError::new(
            ErrorCode::Invalid,
            "A field selection names at least one field.",
        ));
    }
    let declared = declared_fields(schema, def);
    let mut selected = BTreeSet::new();
    for name in names {
        let field = named("fields", FieldId::new(name.as_str()))?;
        if !declared.contains(&field) {
            return Err(ApiError::new(
                ErrorCode::Invalid,
                format!("view {} has no field {name}", def.id.as_str()),
            ));
        }
        selected.insert(field);
    }
    Ok(selected)
}

/// The page of a delivery request: the size, and the section its cursor continues with that
/// cursor. A cursor is `<section>:<position>`, as [`view`] answered it in `next`.
fn page_of_request(
    def: &strata_kernel::ViewDef,
    request: &ViewRequest,
) -> Result<(Option<u32>, Option<(String, PageCursor)>), ApiError> {
    let limit = match request.limit {
        Some(0) => {
            return Err(ApiError::new(ErrorCode::Invalid, "A limit is at least 1."));
        }
        Some(n) if n > MAX_VIEW_LIMIT => {
            return Err(ApiError::new(
                ErrorCode::Invalid,
                format!("A limit is at most {MAX_VIEW_LIMIT}."),
            ));
        }
        other => other,
    };
    let Some(text) = request.cursor.as_deref() else {
        return Ok((limit, None));
    };
    let wrong = || {
        ApiError::new(
            ErrorCode::Invalid,
            "The cursor is not one this view issued.",
        )
    };
    let (section, position) = text.rsplit_once(':').ok_or_else(wrong)?;
    let listed = def.sections.get(section).is_some_and(|s| !s.single);
    let cursor = decode_cursor(position)
        .filter(|_| listed)
        .ok_or_else(wrong)?;
    Ok((limit, Some((section.to_string(), cursor))))
}

/// Answer one read against the snapshot, loading what the read needs when the snapshot does not
/// cover it and what it reports missing after: a section loads the window of its page, never
/// every record of its type.
#[allow(clippy::too_many_arguments)]
fn read_loaded(
    app: &App,
    tenant: &TenantId,
    schema: &strata_kernel::TenantSchema,
    state: &mut State,
    needs: &mut BTreeSet<StateNeed>,
    request: &ReadRequest,
    ctx: &Context,
    anonymous: bool,
) -> Result<ReadResult, ApiError> {
    let reload = |state: &mut State, needs: &BTreeSet<StateNeed>| -> Result<(), ApiError> {
        let wanted: Vec<StateNeed> = needs.iter().cloned().collect();
        *state = app.store.load(tenant, &wanted)?;
        Ok(())
    };
    // A named query is served by the plan the store's statistics choose (D-8705).
    let stats = match request {
        ReadRequest::Named { query, .. } => match schema.queries.get(query) {
            Some(def) => app.store.field_stats(tenant, &def.object)?,
            None => None,
        },
        ReadRequest::Records { .. } => None,
    };
    // The view's snapshot (`view_load`) normally covers the read already; only a read it does not
    // cover loads, and then everything this view has had to load so far.
    let wanted = strata_kernel::read_needs_with_stats(schema, request, stats.as_ref());
    if wanted.iter().any(|need| !state.coverage.covers(need)) {
        needs.extend(wanted);
        reload(state, needs)?;
    }
    // A policy that follows a reference names the record it lacks; it is loaded and the read made
    // again, a bounded number of times.
    for _ in 0..32 {
        let started = std::time::Instant::now();
        let result = strata_kernel::read_with_stats(state, request, ctx, stats.as_ref());
        if let Some(line) = slow_query_entry(
            schema,
            request,
            ctx,
            started.elapsed(),
            &result,
            stats.as_ref(),
        ) {
            LOG.warn("query.slow", &ctx.correlation, line);
        }
        let missing = match &result {
            Err(error) if error.kind == ErrorKind::InsufficientState => error.missing.clone(),
            _ => None,
        };
        match missing {
            Some(need) if !needs.contains(&need) => {
                needs.insert(need);
                reload(state, needs)?;
            }
            _ => return result.map_err(|error| ApiError::domain(error, anonymous)),
        }
    }
    Err(ApiError::new(
        ErrorCode::Internal,
        "A read kept asking for more state than it was given.",
    ))
}

/// A named query read slower than this is a line in the operator's log.
pub const SLOW_QUERY_MS: u128 = 250;

/// The slow-query log line (D-8703): the tenant, the query, the plan that served it, the time
/// and the row count, for a named query read that took at least [`SLOW_QUERY_MS`]. It goes to the
/// operator's log only, and names no parameter, field value, record id or principal, so it tells
/// nobody what a reader may not see (SCL-011).
pub fn slow_query_entry(
    schema: &strata_kernel::TenantSchema,
    request: &ReadRequest,
    ctx: &Context,
    took: std::time::Duration,
    result: &Result<ReadResult, DomainError>,
    stats: Option<&strata_kernel::query_plan::TypeStats>,
) -> Option<Json> {
    let ReadRequest::Named { query, .. } = request else {
        return None;
    };
    if took.as_millis() < SLOW_QUERY_MS {
        return None;
    }
    let def = schema.queries.get(query)?;
    Some(json!({
        "tenant": ctx.tenant.as_str(),
        "query": query.as_str(),
        "plan": strata_kernel::query_plan::plan_name(schema, def, stats),
        "ms": took.as_millis() as u64,
        "rows": result.as_ref().map_or(0, |r| r.rows.len()),
    }))
}

/// explain-query for the platform operator (D-8703, SCL-011): the plan statistics choose for a
/// named query of a tenant, the sound plans with their estimates, and the field statistics. The
/// caller is the system principal; the route checks the operator credential first.
pub fn platform_explain_query(app: &App, tenant: &str, query: &str) -> Result<Json, ApiError> {
    let tenant = TenantId::new(tenant)
        .map_err(|_| ApiError::new(ErrorCode::Invalid, "tenant is not a tenant id"))?;
    let query = QueryId::new(query)
        .map_err(|_| ApiError::new(ErrorCode::Invalid, "query is not a query id"))?;
    let state = app.store.load_complete(&tenant)?;
    let object = state
        .tenant
        .as_deref()
        .and_then(|t| t.schema.queries.get(&query))
        .map(|def| def.object.clone());
    let kept = match object {
        Some(object) => app.store.field_stats(&tenant, &object)?,
        None => None,
    };
    let explained =
        strata_kernel::query_plan::explain_query(&state, &query, &Principal::System, kept.as_ref())
            .map_err(|error| ApiError::domain(error, false))?;
    serde_json::to_value(explained)
        .map_err(|e| ApiError::hidden(ErrorCode::Internal, format!("explain: {e}")))
}

/// Answer one aggregate against the snapshot, as [`read_loaded`] answers a read: load what the
/// aggregate needs first and each record it reports missing after (D-5067).
#[allow(clippy::too_many_arguments)]
fn aggregate_loaded(
    app: &App,
    tenant: &TenantId,
    schema: &strata_kernel::TenantSchema,
    state: &mut State,
    needs: &mut BTreeSet<StateNeed>,
    request: &strata_kernel::AggregateRequest,
    ctx: &Context,
    anonymous: bool,
) -> Result<strata_kernel::AggregateResult, ApiError> {
    let reload = |state: &mut State, needs: &BTreeSet<StateNeed>| -> Result<(), ApiError> {
        let wanted: Vec<StateNeed> = needs.iter().cloned().collect();
        *state = app.store.load(tenant, &wanted)?;
        Ok(())
    };
    let wanted = strata_kernel::aggregates::needs(schema, request);
    if wanted.iter().any(|need| !state.coverage.covers(need)) {
        needs.extend(wanted);
        reload(state, needs)?;
    }
    for _ in 0..32 {
        let result = strata_kernel::aggregates::run(state, request, ctx);
        let missing = match &result {
            Err(error) if error.kind == ErrorKind::InsufficientState => error.missing.clone(),
            _ => None,
        };
        match missing {
            Some(need) if !needs.contains(&need) => {
                needs.insert(need);
                reload(state, needs)?;
            }
            _ => return result.map_err(|error| ApiError::domain(error, anonymous)),
        }
    }
    Err(ApiError::new(
        ErrorCode::Internal,
        "An aggregate kept asking for more state than it was given.",
    ))
}

/// Evaluate the view whose route matches a path. Every section is read from one snapshot, and
/// every row and every included record passes through the kernel's read authorization.
///
/// A section loads and answers one page of its query (the request's `limit`, else the query's own
/// size), with the cursor of the page after it in `next`; a request `cursor` continues one section.
/// A field selection narrows each row and included record to the fields it names after the read,
/// so it can only take away from what the reader may see (CMS-163, CMS-164).
///
/// Implements: CT-093
/// The sessions the process keeps a preflight budget for (WG-5466). Past this many, the table starts
/// again: memory is bounded, and a session that spent its budget may get a fresh one after the
/// table is cleared.
const MAX_BUDGET_SESSIONS: usize = 100_000;

/// The preflight answers each session has left, by session, as the impure shell keeps them. The
/// substrate takes the budget in and gives the rest back; this table is where it is held.
fn preflight_budgets() -> &'static std::sync::Mutex<BTreeMap<String, u32>> {
    static BUDGETS: std::sync::OnceLock<std::sync::Mutex<BTreeMap<String, u32>>> =
        std::sync::OnceLock::new();
    BUDGETS.get_or_init(|| std::sync::Mutex::new(BTreeMap::new()))
}

/// What is left of `session`'s preflight budget: the full budget for a session new to the table.
fn preflight_budget_left(session: &str) -> u32 {
    let table = preflight_budgets()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    table.get(session).copied().unwrap_or(SESSION_BUDGET)
}

/// Keep what is left of `session`'s preflight budget after a reply.
fn keep_preflight_budget(session: &str, left: u32) {
    let mut table = preflight_budgets()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if table.len() >= MAX_BUDGET_SESSIONS && !table.contains_key(session) {
        table.clear();
    }
    table.insert(session.to_string(), left);
}

pub fn view(app: &App, identity: &Identity, request: &ViewRequest) -> Result<ViewData, ApiError> {
    let tenant = header(app, identity)?;
    let schema = &tenant.schema;
    let nothing = || ApiError::new(ErrorCode::NotFound, format!("nothing at {}", request.path));
    let (def, route) = match_route(schema, &request.path).ok_or_else(nothing)?;
    // Decided on the view the address matched, so `//desk` needs what `/desk` needs.
    crate::precheck::admit_view(app, identity, &def.route)?;
    // A view a tenant screen shows answers only as that screen is served to the caller (D1).
    let viewer = Viewer {
        tenant: &tenant,
        principal: &identity.principal,
        signed_in: !identity.anonymous(),
        agent: identity.agent.as_ref().map(|call| &call.agent),
    };
    let readable = match screen_view_access(&viewer, &def.id) {
        None => None,
        Some(Some(readable)) => Some(readable),
        Some(None) if identity.anonymous() => {
            return Err(ApiError::new(
                ErrorCode::Unauthenticated,
                "Sign in to see this.",
            ))
        }
        Some(None) => return Err(nothing()),
    };
    let (limit, continued) = page_of_request(def, request)?;
    let selected = request
        .fields
        .as_ref()
        .map(|names| field_selection(schema, def, names))
        .transpose()?;

    let mut depends_on = BTreeSet::new();
    for section in def.sections.values() {
        let Some(query) = schema.queries.get(&section.query) else {
            continue;
        };
        depends_on.insert(query.object.clone());
        // A row mark or join reads the records of its own query, which can change the view too.
        for lookup in section
            .marks
            .iter()
            .flatten()
            .map(|(_, m)| &m.query)
            .chain(section.joins.iter().flatten().map(|(_, j)| &j.query))
        {
            if let Some(other) = schema.queries.get(lookup) {
                depends_on.insert(other.object.clone());
            }
        }
        if let Some(object) = schema.objects.get(&query.object) {
            for field in &section.include {
                if let Some((target, _, _)) =
                    object.fields.get(field).and_then(|f| f.ty.ref_target())
                {
                    depends_on.insert(target.clone());
                }
            }
        }
    }
    // Each section loads only the page its query reads (WG-5104, KRN-2526). The snapshot is found
    // with the very requests the sections below make: the page and cursor of the request included.
    let page_of = |section: &ViewSection| -> (Option<u32>, Option<PageCursor>) {
        if section.single {
            return (None, None);
        }
        let cursor = continued
            .as_ref()
            .filter(|(name, _)| {
                def.sections
                    .get(name)
                    .is_some_and(|held| std::ptr::eq(held, section))
            })
            .map(|(_, cursor)| cursor.clone());
        (limit, cursor)
    };
    // The arguments that come from a setting, resolved for this reader (SET-1540).
    let settings = resolved_settings(&tenant, &identity.principal, def);
    // The reader's own principal, for an argument that names the reader (WG-5599).
    let reader = principal_value(&identity.principal);
    let request_of = |section: &ViewSection, done: &BTreeMap<String, Option<Arc<Record>>>| {
        let (size, cursor) = page_of(section);
        with_page(
            section_request_with(section, &route, &request.request, done, &settings, &reader),
            size,
            cursor,
        )
    };
    let ctx = identity.context(app);
    // The view's reads are charged to the tenant's query budget before any record is read.
    let charge = crate::query_budget::view_charge(schema, def, &crate::query_budget::BoundCost);
    let _spending = crate::query_budget::admit(app, &identity.tenant, charge)?;
    let mut state = crate::view_load::load_view_state(app, &ctx, def, &depends_on, request_of)?;
    let anonymous = identity.anonymous();
    // A restricted person's personal fields are not shown (PRV-352, subject_rights).
    let restrictions = crate::subject_rights::Rights::load_restrictions(app, &identity.tenant)?;
    let shown = |record: &Arc<Record>| {
        let record = &restrictions.hide(schema, record);
        let trimmed = without_others_authorship(&identity.principal, record);
        match &selected {
            Some(fields) => select_fields(&trimmed, fields),
            None => trimmed,
        }
    };

    let mut needs = BTreeSet::new();
    let mut done = BTreeMap::new();
    let mut sections = BTreeMap::new();
    let mut revision = tenant.revision;
    for name in section_order(def) {
        let section = &def.sections[name];
        // A section that names an aggregate delivers its result in place of rows (D-5067); the
        // kernel decides it for this reader like any other read of the same snapshot.
        if let Some(aggregate) = &section.aggregate {
            let ask = aggregate_request_with(
                section,
                aggregate,
                &route,
                &request.request,
                &done,
                &settings,
                &reader,
            );
            let result = aggregate_loaded(
                app,
                &identity.tenant,
                schema,
                &mut state,
                &mut needs,
                &ask,
                &ctx,
                anonymous,
            )?;
            revision = result.revision;
            sections.insert(
                name.clone(),
                SectionData {
                    single: false,
                    rows: Vec::new(),
                    included: BTreeMap::new(),
                    markdown: Vec::new(),
                    ref_targets: BTreeMap::new(),
                    next: None,
                    aggregate: Some(result),
                    depths: None,
                    marks: BTreeMap::new(),
                    joins: BTreeMap::new(),
                },
            );
            continue;
        }
        let wanted = request_of(section, &done);
        let result = read_loaded(
            app,
            &identity.tenant,
            schema,
            &mut state,
            &mut needs,
            &wanted,
            &ctx,
            anonymous,
        )?;
        revision = result.revision;
        let object = &schema.queries[&section.query].object;
        let mut included: BTreeMap<FieldId, BTreeMap<RecordId, Arc<Record>>> = BTreeMap::new();
        for (field, (target, ids)) in included_refs(schema, object, section, &result.rows) {
            let found = read_loaded(
                app,
                &identity.tenant,
                schema,
                &mut state,
                &mut needs,
                &ReadRequest::Records {
                    object: target,
                    ids,
                },
                &ctx,
                anonymous,
            )?;
            included.insert(
                field,
                found
                    .rows
                    .iter()
                    .map(|record| (record.id, shown(record)))
                    .collect(),
            );
        }
        // Later sections may read this one's row, authorship and every field included; only what
        // is sent is trimmed and narrowed.
        if section.single {
            done.insert(name.clone(), result.rows.first().cloned());
        }
        let rows: Vec<Arc<Record>> = result.rows.iter().map(&shown).collect();
        // Every reference field the rows send: where it points and the title of each target the
        // reader may read. A target the kernel does not hand this reader is not in the table.
        let mut ref_targets = BTreeMap::new();
        for (field, def) in schema
            .objects
            .get(object)
            .into_iter()
            .flat_map(|o| &o.fields)
        {
            let Some((target, _, _)) = def.ty.ref_target() else {
                continue;
            };
            let ids: BTreeSet<RecordId> = rows
                .iter()
                .flat_map(|row| refs_in(row.get(field)))
                .collect();
            if ids.is_empty() {
                continue;
            }
            let readable: Vec<Arc<Record>> = match included.get(field) {
                Some(held) => held.values().cloned().collect(),
                None => read_loaded(
                    app,
                    &identity.tenant,
                    schema,
                    &mut state,
                    &mut needs,
                    &ReadRequest::Records {
                        object: target.clone(),
                        ids: ids.iter().copied().collect(),
                    },
                    &ctx,
                    anonymous,
                )?
                .rows
                .iter()
                .map(&shown)
                .collect(),
            };
            let target_def = schema.objects.get(target);
            let target_presentation = strata_kernel::ui::presentation_of(schema, target);
            ref_targets.insert(
                field.clone(),
                RefTargets {
                    object: target.clone(),
                    titles: readable
                        .iter()
                        .filter(|record| ids.contains(&record.id))
                        .map(|record| {
                            (
                                record.id,
                                target_def
                                    .and_then(|def| title_of(def, target_presentation, record)),
                            )
                        })
                        .collect(),
                },
            );
        }
        // The row marks and joins of the section (WG-5599): each is one aggregate per batch of the
        // section's rows, answered for this reader like any other read of the snapshot. A name the
        // section declares is always present, even when no row holds it.
        let row_ids: Vec<RecordId> = result.rows.iter().map(|row| row.id).collect();
        let no_args = BTreeMap::new();
        let mut marks = BTreeMap::new();
        for (mark, lookup) in section.marks.iter().flatten() {
            let params = argument_values(
                lookup.args.as_ref().unwrap_or(&no_args),
                &route,
                &request.request,
                &done,
                &settings,
                &reader,
            );
            let found = lookup_by_rows(
                &lookup.query,
                &lookup.aggregate,
                &lookup.key,
                &params,
                &row_ids,
                |ask| {
                    aggregate_loaded(
                        app,
                        &identity.tenant,
                        schema,
                        &mut state,
                        &mut needs,
                        ask,
                        &ctx,
                        anonymous,
                    )
                },
            )?;
            marks.insert(
                mark.clone(),
                found.into_iter().map(|(id, _)| id).collect::<BTreeSet<_>>(),
            );
        }
        let mut joins = BTreeMap::new();
        for (join, lookup) in section.joins.iter().flatten() {
            let params = argument_values(
                lookup.args.as_ref().unwrap_or(&no_args),
                &route,
                &request.request,
                &done,
                &settings,
                &reader,
            );
            let found = lookup_by_rows(
                &lookup.query,
                &lookup.aggregate,
                &lookup.key,
                &params,
                &row_ids,
                |ask| {
                    aggregate_loaded(
                        app,
                        &identity.tenant,
                        schema,
                        &mut state,
                        &mut needs,
                        ask,
                        &ctx,
                        anonymous,
                    )
                },
            )?;
            joins.insert(join.clone(), groups_by_row(found));
        }
        sections.insert(
            name.clone(),
            SectionData {
                single: section.single,
                rows,
                marks,
                joins,
                included,
                markdown: section
                    .markdown
                    .iter()
                    .filter(|field| {
                        selected
                            .as_ref()
                            .is_none_or(|fields| fields.contains(*field))
                    })
                    .cloned()
                    .collect(),
                ref_targets,
                next: result
                    .next
                    .as_ref()
                    .filter(|_| !section.single)
                    .map(|cursor| format!("{name}:{}", encode_cursor(cursor))),
                aggregate: None,
                depths: result.depths.clone(),
            },
        );
    }
    // A screen's view keeps only the sections, and names only the record types, its screen does.
    if let Some(readable) = &readable {
        sections.retain(|name, _| readable.contains(name));
        depends_on.retain(|object| viewer.may_read(object));
    }
    // The record types the reader asked about (`rules=post`): the kernel's own account of what it
    // will check on them, for this reader and trimmed to what they may read (WG-5143). Asked for
    // by a signed-in reader; the record being edited is the one a single section holds.
    let mut record_rules = BTreeMap::new();
    if let (false, Some(asked), Some(held)) = (
        anonymous,
        request.request.get("rules"),
        state.tenant.as_deref(),
    ) {
        let lookup = Lookup {
            tenant: held,
            coverage: &state.coverage,
        };
        for name in asked.split(',').take(8) {
            let Ok(id) = object_id(name.trim()) else {
                continue;
            };
            let Some(object) = schema.objects.get(&id) else {
                continue;
            };
            let stored = done
                .values()
                .flatten()
                .find(|row| row.object == id)
                .and_then(|row| held.record(&id, row.id));
            if let Some(rules) =
                editor_record_rules(lookup, &identity.principal, ctx.now, object, stored)
            {
                record_rules.insert(id.as_str().to_string(), rules);
            }
        }
    }
    // The row actions' answers (WG-5466): what preflight says of each row for this reader, drawn
    // from the session's budget of answers.
    let (affordances, individual) = match state.tenant.as_deref() {
        Some(held) => {
            let session = identity
                .session
                .as_ref()
                .map_or_else(|| "no-session".to_string(), |s| s.id.0.clone());
            let left = preflight_budget_left(&session);
            let (answered, individual, spent) = row_affordances(
                held,
                &state.coverage,
                &ctx,
                &def.id,
                &sections,
                strata_kernel::operations::PreflightBudget::new(left),
            );
            keep_preflight_budget(&session, spent.remaining());
            (answered, individual)
        }
        None => (Default::default(), false),
    };
    let person_fields = strata_kernel::ui::person_fields(schema);
    let people = people_of(app, identity, &tenant, &sections, &person_fields);
    Ok(ViewData {
        view: def.id.clone(),
        title: def.title.clone(),
        params: route,
        sections,
        depends_on,
        settings: settings.keys().cloned().collect(),
        revision,
        schema_version: schema.version,
        record_rules,
        people,
        tenant_theme: strata_substrate::theme::tenant_theme(&tenant).map(str::to_string),
        person_fields,
        affordances,
        // A view that reads the reader (an argument or a mark or join for them) is never shared.
        individual: individual || view_reads_reader(def),
    })
}

/// What the reader may know of each principal the sections of a view name (as the author of a
/// row or of an included record): a display name from the principal's account, only as far as the
/// tenant's member-name setting allows, and no avatar yet. The principals are those of records the
/// reader was already given (a record's authorship is withheld from other readers before this),
/// so nothing is named that the reader could not already read.
fn people_of(
    app: &App,
    identity: &Identity,
    tenant: &TenantState,
    sections: &BTreeMap<String, SectionData>,
    person_fields: &BTreeMap<ObjectTypeId, BTreeSet<FieldId>>,
) -> BTreeMap<String, PersonInfo> {
    let mut named: BTreeSet<PrincipalId> = BTreeSet::new();
    for section in sections.values() {
        let included = section.included.values().flat_map(|held| held.values());
        for record in section.rows.iter().chain(included) {
            named.extend(record.created_by.clone());
            for field in person_fields.get(&record.object).into_iter().flatten() {
                if let Value::Str(principal) = record.get(field) {
                    named.extend(PrincipalId::new(principal.as_str()).ok());
                }
            }
        }
    }
    let mode = SettingId::new(MEMBER_NAMES_SETTING)
        .ok()
        .and_then(|id| strata_kernel::settings::resolve(tenant, &identity.principal, &id).ok())
        .and_then(|found| match found.value {
            Value::Str(mode) => Some(mode),
            _ => None,
        })
        .unwrap_or_else(|| "members".to_string());
    let signed_in = !identity.anonymous();
    named
        .into_iter()
        .map(|principal| {
            let principal = &principal;
            let reader = matches!(&identity.principal, Principal::User(me) if me == principal);
            let account = app
                .store
                .account_of(&identity.tenant, principal)
                .ok()
                .flatten()
                .map(|account| account.display_name);
            (
                principal.as_str().to_string(),
                PersonInfo {
                    name: name_for_reader(&mode, signed_in, reader, account),
                    avatar: None,
                    reader,
                },
            )
        })
        .collect()
}

fn session_line(s: &strata_storage_api::SessionRecord) -> Json {
    json!({
        "id": s.id.as_str(),
        "tenant": s.tenant.as_str(),
        "principal": s.principal.as_str(),
        "created_at": s.created_at.0,
        "last_seen_at": s.last_seen_at.0,
        "expires_at": s.expires_at.0,
    })
}

/// What a tenant's own diagnostics report: its sessions, connections, counters, events,
/// rejections and runs, and the store's general condition. Nothing of any other tenant.
/// Machine-readable, no secrets, no record contents.
pub fn diagnostics(app: &App, tenant: &TenantId) -> Result<Json, ApiError> {
    let now = app.now();
    let name = tenant.as_str();
    let sessions: Vec<Json> = app
        .store
        .live_sessions_of(tenant, None, now)?
        .iter()
        .map(session_line)
        .collect();
    let connections = app
        .hub
        .connections
        .lock()
        .map(|c| {
            json!(c
                .iter()
                .filter(|(_, connection)| connection.tenant == name)
                .collect::<BTreeMap<_, _>>())
        })
        .unwrap_or(Json::Null);
    // Liveness and this tenant's own backlog only: the integrity check of every tenant file is
    // the operator's (platform diagnostics), and it names other tenants.
    app.store.liveness()?;
    let outbox_pending = app.store.outbox_pending_of(tenant)?;
    let outbox_faults: Vec<_> = app
        .store
        .outbox_faults()
        .into_iter()
        .filter(|fault| fault.tenant == *tenant)
        .collect();
    let counters = app.stats.of(name);
    let mine = |line: &Json| line["tenant"] == name;
    Ok(json!({
        "service": "backend",
        "kernel_version": strata_kernel::KERNEL_VERSION,
        "started_at": app.started_at,
        "now": now.0,
        "store": {
            "capabilities": app.store.capabilities(),
            "health": { "ok": true, "outbox_pending": outbox_pending, "outbox_faults": outbox_faults },
            "migrations": app.store.migrations()?,
        },
        "tenants": app.store.tenant_summary(tenant)?.into_iter().collect::<Vec<_>>(),
        "sessions": sessions,
        "connections": connections,
        "transitions": counters.transitions,
        "rejections_by_kind": counters.rejections,
        "conflicts_retried": counters.conflicts_retried,
        "recent_events": app.stats.recent_events.list().into_iter().filter(mine).collect::<Vec<_>>(),
        "recent_rejections": app.stats.recent_rejections.list().into_iter().filter(mine).collect::<Vec<_>>(),
        "recent_runs": app.lab.recent().into_iter().filter(mine).collect::<Vec<_>>(),
    }))
}

/// Everything the platform diagnostics report, every tenant included, with the audit entries.
/// Served only on the backend's internal route, and only in development: no operator identity
/// exists to hold it to outside it. The BFF never relays it to a browser.
pub fn platform_diagnostics(app: &App) -> Result<Json, ApiError> {
    let now = app.now();
    // One tenant at a time, so a tenant that cannot be read hides nobody else's sessions.
    let mut sessions: Vec<Json> = Vec::new();
    for summary in app.store.tenants()? {
        if let Ok(found) = app.store.live_sessions_of(&summary.id, None, now) {
            sessions.extend(found.iter().map(session_line));
        }
    }
    let connections = app
        .hub
        .connections
        .lock()
        .map(|c| json!(*c))
        .unwrap_or(Json::Null);
    // Sign-in saturation: the verifications running against the pool and the sign-ins refused as
    // busy since start (WG-6322).
    let stats = app.admission.hashing_stats();
    let sign_in_hashing = json!({
        "permits": stats.permits,
        "in_use": stats.in_use,
        "busy_refusals": stats.busy_refusals,
        "per_tenant": stats.per_tenant,
        "wait_ms": stats.wait_ms,
    });
    Ok(json!({
        "service": "backend",
        "kernel_version": strata_kernel::KERNEL_VERSION,
        "started_at": app.started_at,
        "now": now.0,
        "store": {
            "capabilities": app.store.capabilities(),
            "health": app.store.health()?,
            "outbox_faults": app.store.outbox_faults(),
            "migrations": app.store.migrations()?,
        },
        "tenants": app.store.tenants()?,
        "sessions": sessions,
        "connections": connections,
        "sign_in_hashing": sign_in_hashing,
        "pending_operations": app.stats.in_flight.load(Ordering::Relaxed),
        "writers": { "enabled": app.writers.enabled(), "stats": app.writers.stats() },
        "machine_store": app.hub.outbox.get().map(|outbox| outbox.held()),
        "counters": app.stats.counters.lock().map(|c| json!(*c)).unwrap_or(Json::Null),
        "recent_events": app.stats.recent_events.list(),
        "recent_rejections": app.stats.recent_rejections.list(),
        "recent_runs": app.lab.recent(),
        "audit": app.audit.list(),
        "decisions": app.decisions.list(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::time::Duration;
    use strata_kernel::testkit::*;

    /// The slow-query line (D-8703): written from the threshold on and not below it, with the
    /// tenant, query, plan, time and row count only: no parameter, field value, record id or
    /// principal.
    // Verifies: SCL-011
    #[test]
    fn a_slow_query_line_names_no_value_id_or_principal() {
        let world = notes_world();
        let tenant = world.tenants[&tenant_id("alpha")].clone();
        let schema = tenant.schema.clone();
        let request = ReadRequest::Named {
            query: QueryId::new("note_by_slug").unwrap(),
            params: BTreeMap::from([("slug".to_string(), text("secret-slug-7781"))]),
            page_size: None,
            cursor: None,
        };
        let ctx = ctx("alpha", user("alpha:writer-zed"), 5);
        let row = Record {
            id: RecordId(424_242),
            object: object("note"),
            version: 1,
            created_by: Some(principal_id("alpha:writer-zed")),
            created_at: strata_kernel::Timestamp(0),
            updated_at: strata_kernel::Timestamp(0),
            fields: BTreeMap::from([(field("title"), text("hidden-title-9137"))]),
        };
        let result = Ok(ReadResult {
            rows: vec![std::sync::Arc::new(row)],
            revision: tenant.revision,
            schema_version: schema.version,
            next: Some(PageCursor::After(RecordId(424_242))),
            depths: None,
        });
        let fast = Duration::from_millis(SLOW_QUERY_MS as u64 - 1);
        assert!(slow_query_entry(&schema, &request, &ctx, fast, &result, None).is_none());
        let slow = Duration::from_millis(SLOW_QUERY_MS as u64);
        let line = slow_query_entry(&schema, &request, &ctx, slow, &result, None)
            .expect("a read at the threshold is logged");
        let keys: Vec<&str> = line
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["ms", "plan", "query", "rows", "tenant"]);
        assert_eq!(line["rows"], 1);
        assert_eq!(line["query"], "note_by_slug");
        let text = line.to_string();
        for leak in [
            "secret-slug",
            "424242",
            "writer-zed",
            "hidden-title",
            "slug\":",
        ] {
            assert!(!text.contains(leak), "{leak} in {text}");
        }
        // A read of records by id is never a slow-query line.
        let by_id = ReadRequest::Records {
            object: object("note"),
            ids: vec![RecordId(424_242)],
        };
        assert!(slow_query_entry(&schema, &by_id, &ctx, slow, &result, None).is_none());
    }
}
