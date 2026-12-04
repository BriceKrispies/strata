//! Guarded state access, authorization and record validation. These are the rules every
//! transition and read is built from.

use crate::expr::{self, Env};
use crate::intent::{Check, CheckExt, DomainError, DomainErrorExt, ErrorKind, SchemaChange};
use crate::limits;
use crate::schema::{
    Action, Grant, ObjectAction, ObjectActionExt, ObjectTypeDef, PermissionExt, Resource,
    TenantSchema, TenantSchemaExt, WorkflowDefExt,
};
use crate::state::{
    Coverage, CoverageExt, Principal, Record, RecordExt, StateNeed, TenantState, TenantStateExt,
};
use crate::types::{
    owner_role, public_role, refs_in, FieldId, FieldTypeExt, ObjectTypeId, PolicyId, PrincipalId,
    RecordId, RoleId, Timestamp, Value, ValueExt,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// State access that refuses to answer from a snapshot that does not cover the question.
///
/// Every record the kernel looks at goes through here, so a decision can never rest on a
/// record that was simply not loaded.
#[derive(Clone, Copy)]
pub struct Lookup<'a> {
    pub tenant: &'a TenantState,
    pub coverage: &'a Coverage,
}

pub(crate) fn insufficient(need: StateNeed) -> DomainError {
    let mut error = DomainError::new(
        ErrorKind::InsufficientState,
        format!("the snapshot does not cover {need:?}"),
    );
    error
        .evidence
        .push(Check::fail("coverage", format!("{need:?}")));
    error.missing = Some(need);
    error
}

/// `InsufficientState` naming the record a failed evaluation of `expr` could not follow a
/// reference into because the snapshot does not cover it, or `None` when every reference the
/// expression follows is covered and the evaluation failed for another reason.
pub(crate) fn missing_error(rule: &expr::Expr, env: &Env<'_>) -> Option<DomainError> {
    expr::missing(rule, env).map(insufficient)
}

impl<'a> Lookup<'a> {
    pub fn record(
        &self,
        object: &ObjectTypeId,
        id: RecordId,
    ) -> Result<Option<&'a Arc<Record>>, DomainError> {
        let need = StateNeed::Record {
            object: object.clone(),
            id,
        };
        if !self.coverage.covers(&need) {
            return Err(insufficient(need));
        }
        Ok(self.tenant.record(object, id))
    }

    /// Records of `object` whose `field` equals `value`, or contains it when the field is a list.
    pub fn by_field(
        &self,
        object: &ObjectTypeId,
        field: &FieldId,
        value: &Value,
    ) -> Result<Vec<&'a Arc<Record>>, DomainError> {
        let need = StateNeed::ByField {
            object: object.clone(),
            field: field.clone(),
            value: value.clone(),
        };
        if !self.coverage.covers(&need) {
            return Err(insufficient(need));
        }
        Ok(self
            .tenant
            .records_of(object)
            .filter(|record| match record.get(field) {
                Value::List(items) => items.contains(value),
                other => other == value,
            })
            .collect())
    }

    /// Records of `object` whose every field in `fields` equals its value: the lookup of a
    /// composite unique constraint (D-6558), one need however many fields it names.
    pub fn by_fields(
        &self,
        object: &ObjectTypeId,
        fields: &BTreeMap<FieldId, Value>,
    ) -> Result<Vec<&'a Arc<Record>>, DomainError> {
        let need = StateNeed::ByFields {
            object: object.clone(),
            fields: fields.clone(),
        };
        if !self.coverage.covers(&need) {
            return Err(insufficient(need));
        }
        Ok(self
            .tenant
            .records_of(object)
            .filter(|record| {
                fields
                    .iter()
                    .all(|(field, value)| record.get(field) == value)
            })
            .collect())
    }

    /// At most `limit` records of `object` with an id above `after`, in id order.
    pub fn page_of(
        &self,
        object: &ObjectTypeId,
        after: Option<RecordId>,
        limit: u32,
    ) -> Result<Vec<&'a Arc<Record>>, DomainError> {
        let need = StateNeed::PageOf {
            object: object.clone(),
            after,
            limit,
        };
        if !self.coverage.covers(&need) {
            return Err(insufficient(need));
        }
        Ok(self
            .tenant
            .records_of(object)
            .filter(|record| after.is_none_or(|a| record.id > a))
            .take(limit as usize)
            .collect())
    }

    pub fn all_of(&self, object: &ObjectTypeId) -> Result<Vec<&'a Arc<Record>>, DomainError> {
        let need = StateNeed::AllOf(object.clone());
        if !self.coverage.covers(&need) {
            return Err(insufficient(need));
        }
        Ok(self.tenant.records_of(object).collect())
    }
}

/// The roles a person holds through the table of members and the teams of a schema: the roles
/// assigned to it directly and the roles of each team it belongs to, and no other.
pub fn assigned_roles(
    members: &BTreeMap<PrincipalId, BTreeSet<RoleId>>,
    schema: &TenantSchema,
    id: &PrincipalId,
) -> BTreeSet<RoleId> {
    let mut roles = members.get(id).cloned().unwrap_or_default();
    for team in schema.all_teams() {
        if team.members.contains(id) {
            roles.extend(team.roles.iter().cloned());
        }
    }
    roles
}

/// The principals who hold the `owner` role in effect, directly or through a team (ADM-1081,
/// ADM-1624): what a path that disables an owner outside the kernel counts.
pub fn owners_of(tenant: &TenantState) -> BTreeSet<PrincipalId> {
    let mut candidates: BTreeSet<&PrincipalId> = tenant.members.keys().collect();
    for team in tenant.schema.all_teams() {
        candidates.extend(team.members.iter());
    }
    candidates
        .into_iter()
        .filter(|p| assigned_roles(&tenant.members, &tenant.schema, p).contains(&owner_role()))
        .cloned()
        .collect()
}

/// The roles a principal holds in a tenant, directly or through a team. Everyone but the
/// system holds `public`, except an automation principal, which holds the run-as roles of its
/// automation and no other ([`crate::automation`]).
pub fn roles_of(tenant: &TenantState, principal: &Principal) -> BTreeSet<RoleId> {
    match principal {
        Principal::System => BTreeSet::new(),
        Principal::Anonymous => BTreeSet::from([public_role()]),
        Principal::User(id) => {
            // An automation principal holds its run-as roles and nothing else (WFL-1527).
            if let Some(roles) = crate::automation::automation_roles(&tenant.schema, id) {
                return roles;
            }
            let mut roles = assigned_roles(&tenant.members, &tenant.schema, id);
            roles.insert(public_role());
            roles
        }
    }
}

/// The permissions a principal holds (ADM-151): exactly the union of the permissions of every
/// role in [`roles_of`], that is of each role assigned to it directly and of each role of each
/// team it belongs to. The `owner` role is built in and also holds every permission; that is
/// decided by [`holds_any`], not listed here.
pub fn effective_permissions(tenant: &TenantState, principal: &Principal) -> BTreeSet<Grant> {
    roles_of(tenant, principal)
        .iter()
        .flat_map(|role| tenant.schema.grants_of(role))
        .collect()
}

/// Whether the principal holds at least one of `wanted`. The owner holds all of them.
pub fn holds_any(tenant: &TenantState, principal: &Principal, wanted: &BTreeSet<Grant>) -> bool {
    roles_of(tenant, principal).contains(&owner_role())
        || !effective_permissions(tenant, principal).is_disjoint(wanted)
}

/// The grants of `wanted` the principal does not hold. The owner holds every one, so for the
/// owner this is empty.
pub fn missing_grants(
    tenant: &TenantState,
    principal: &Principal,
    wanted: &BTreeSet<Grant>,
) -> BTreeSet<Grant> {
    if roles_of(tenant, principal).contains(&owner_role()) {
        return BTreeSet::new();
    }
    let held = effective_permissions(tenant, principal);
    wanted.difference(&held).cloned().collect()
}

/// A grant as a sentence fragment: `capability <name>` or `<object>:<verb>`.
fn describe_grant(grant: &Grant) -> String {
    match grant {
        Grant::Capability(name) => format!("capability {name}"),
        Grant::Object(object, verb) => {
            let verb = format!("{verb:?}").to_lowercase();
            format!("{object}:{verb}")
        }
    }
}

/// Whether a policy resource `held` reaches `wanted`: the same resource, or `AnyObject` over an
/// object type or over `AnyObject`.
fn resource_covers(held: &Resource, wanted: &Resource) -> bool {
    match (held, wanted) {
        (Resource::AnyObject, Resource::Object(_) | Resource::AnyObject) => true,
        (a, b) => a == b,
    }
}

/// Whether `principal` holds the power one policy of a role confers: `action` on `resource` under
/// `condition`. The owner holds every power. Otherwise the principal holds it through a role
/// permission on the object type, or through a policy of one of its roles that names the action,
/// reaches the resource and is either unconditional or carries the very same condition (two
/// different conditions cannot be compared, so the wider one is not assumed to include the other).
fn holds_policy_power(
    tenant: &TenantState,
    principal: &Principal,
    action: Action,
    resource: &Resource,
    condition: &Option<crate::types::Expr>,
) -> bool {
    let roles = roles_of(tenant, principal);
    if roles.contains(&owner_role()) {
        return true;
    }
    if let (Resource::Object(object), Some(verb)) = (resource, ObjectAction::of(action)) {
        if effective_permissions(tenant, principal).contains(&Grant::Object(object.clone(), verb)) {
            return true;
        }
    }
    tenant.schema.policies.values().any(|policy| {
        roles.contains(&policy.role)
            && policy.actions.contains(&action)
            && resource_covers(&policy.resource, resource)
            && (policy.condition.is_none() || policy.condition == *condition)
    })
}

/// Whether `principal` holds `action` on `resource` without a condition: the owner does, a role
/// permission on the object type gives it, and so does a policy of one of its roles that names the
/// action, reaches the resource and has no condition. What a tenant operation's steps use must be
/// held this way by its definer (D-6547).
pub fn holds_power(
    tenant: &TenantState,
    principal: &Principal,
    action: Action,
    resource: &Resource,
) -> bool {
    holds_policy_power(tenant, principal, action, resource, &None)
}

/// The powers the policies of `role` confer, as `(count, the ones `principal` does not hold)`,
/// each described as a sentence fragment. `authorize` grants through `schema.policies` as well as
/// through role permissions, so a role is as strong as both together (ADM-152).
fn missing_policy_powers(
    tenant: &TenantState,
    principal: &Principal,
    role: &RoleId,
) -> (usize, Vec<String>) {
    let mut total = 0;
    let mut missing = Vec::new();
    for policy in tenant.schema.policies.values().filter(|p| p.role == *role) {
        for action in &policy.actions {
            total += 1;
            if !holds_policy_power(
                tenant,
                principal,
                *action,
                &policy.resource,
                &policy.condition,
            ) {
                missing.push(format!(
                    "policy {}: {action:?} on {:?}",
                    policy.id, policy.resource
                ));
            }
        }
    }
    (total, missing)
}

/// ADM-152: whether `principal` may confer `role`, which it may only when it holds **every**
/// permission and capability the role grants (a strict superset, not an overlap), whether the role
/// grants it through its permissions or through a policy of the schema. A role that grants
/// nothing has nothing to over-grant, except the built-in `owner`, which only an owner confers.
/// The check names the rule and the role; a refusal names what the principal lacks. Taking a role
/// away asks the same (ADM-1080).
pub fn may_confer(tenant: &TenantState, principal: &Principal, role: &RoleId) -> Check {
    let rule = format!("permission:confer:{role}");
    if *role == owner_role() {
        return if roles_of(tenant, principal).contains(&owner_role()) {
            Check::pass(rule, "an owner confers owner")
        } else {
            Check::fail(rule, "only an owner confers the owner role")
        };
    }
    let grants = tenant.schema.grants_of(role);
    let (policy_total, policy_missing) = missing_policy_powers(tenant, principal, role);
    if grants.is_empty() && policy_total == 0 {
        return Check::pass(rule, format!("role {role} grants no permission"));
    }
    let missing = missing_grants(tenant, principal, &grants);
    if missing.is_empty() && policy_missing.is_empty() {
        Check::pass(
            rule,
            format!("holds every permission that role {role} grants"),
        )
    } else {
        let mut lacking: Vec<String> = missing.iter().map(describe_grant).collect();
        lacking.extend(policy_missing.iter().cloned());
        Check::fail(
            rule,
            format!(
                "lacks {} of the {} permissions that role {role} grants: {}",
                lacking.len(),
                grants.len() + policy_total,
                lacking.join(", ")
            ),
        )
    }
}

/// One power a role holds: a grant of its permissions, or a power that one of its policies gives it
/// (ADM-1085). A policy power is what [`holds_policy_power`] reads: the action on the resource under
/// the condition, as the policy names them.
pub enum RolePower {
    Grant(Grant),
    Policy {
        policy: PolicyId,
        action: Action,
        resource: Resource,
        condition: Option<crate::types::Expr>,
    },
}

/// The powers a schema change adds to the roles it names, each with its role. A permission the
/// role already grants, and a policy power the same policy already gives the same role, is not
/// added again. A change that names no role adds nothing here.
pub fn powers_added(schema: &TenantSchema, change: &SchemaChange) -> Vec<(RoleId, RolePower)> {
    match change {
        SchemaChange::DefineRolePermissions { role, permissions } => {
            if !schema.roles.contains_key(role) {
                return Vec::new();
            }
            let held = schema.grants_of(role);
            permissions
                .iter()
                .flat_map(PermissionExt::grants)
                .filter(|grant| !held.contains(grant))
                .map(|grant| (role.clone(), RolePower::Grant(grant)))
                .collect()
        }
        SchemaChange::DefinePolicy(def) => {
            let previous = schema.policies.get(&def.id);
            def.actions
                .iter()
                .filter(|action| {
                    !previous.is_some_and(|old| {
                        old.role == def.role
                            && old.resource == def.resource
                            && old.condition == def.condition
                            && old.actions.contains(action)
                    })
                })
                .map(|action| {
                    (
                        def.role.clone(),
                        RolePower::Policy {
                            policy: def.id.clone(),
                            action: *action,
                            resource: def.resource.clone(),
                            condition: def.condition.clone(),
                        },
                    )
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Whether `principal` holds one power: a capability or an object permission, as a role grants it
/// (through its permissions, or through a policy without a condition), or a policy power under its
/// condition. The owner holds every power.
pub fn holds_role_power(tenant: &TenantState, principal: &Principal, power: &RolePower) -> bool {
    match power {
        RolePower::Grant(Grant::Capability(name)) => holds_any(
            tenant,
            principal,
            &BTreeSet::from([Grant::Capability(name.clone())]),
        ),
        RolePower::Grant(Grant::Object(object, verb)) => holds_power(
            tenant,
            principal,
            verb.action(),
            &Resource::Object(object.clone()),
        ),
        RolePower::Policy {
            action,
            resource,
            condition,
            ..
        } => holds_policy_power(tenant, principal, *action, resource, condition),
    }
}

/// A role power as a sentence fragment: `capability <name>`, `<object>:<verb>`, or the policy that
/// gives it with its action and resource.
pub fn describe_role_power(power: &RolePower) -> String {
    match power {
        RolePower::Grant(grant) => describe_grant(grant),
        RolePower::Policy {
            policy,
            action,
            resource,
            ..
        } => format!("policy {policy}: {action:?} on {resource:?}"),
    }
}

/// The capabilities a role names among its permissions: its capability strings, and nothing of
/// its object-type permissions.
pub fn role_capabilities(schema: &TenantSchema, role: &RoleId) -> BTreeSet<String> {
    schema
        .grants_of(role)
        .into_iter()
        .filter_map(|grant| match grant {
            Grant::Capability(name) => Some(name),
            Grant::Object(..) => None,
        })
        .collect()
}

/// The tenant capabilities a principal holds (ADM-151): those named by a role assigned to it
/// directly or by a role of a team it belongs to, and no other. This is what the generated
/// authorizer's `AuthHoles::holding` fills a principal's tenant roles and teams from; a
/// capability is never held because of a role's name, only because a role names it. The owner
/// holds what its own role names, like any role.
pub fn held_capabilities(tenant: &TenantState, principal: &Principal) -> BTreeSet<String> {
    roles_of(tenant, principal)
        .iter()
        .flat_map(|role| role_capabilities(&tenant.schema, role))
        .collect()
}

/// The records a policy condition may read.
#[derive(Clone, Copy, Default)]
pub struct Subject<'a> {
    pub old: Option<&'a Record>,
    pub new: Option<&'a Record>,
}

impl<'a> Subject<'a> {
    pub fn stored(record: &'a Record) -> Self {
        Subject {
            old: Some(record),
            new: Some(record),
        }
    }

    fn record(&self) -> Option<&'a Record> {
        self.old.or(self.new)
    }
}

/// Decide whether `principal` may perform `action` on `resource`.
///
/// Default deny. The `owner` role is allowed everything in its tenant. Otherwise at least one
/// policy must match role, resource and action, and its condition must evaluate to `true`. A
/// condition that fails to evaluate denies. `lookup` lets a condition follow a reference into
/// another record; without it, following one is an evaluation error and so denies.
pub fn authorize(
    tenant: &TenantState,
    schema: &TenantSchema,
    principal: &Principal,
    now: Timestamp,
    action: Action,
    resource: &Resource,
    subject: Subject<'_>,
    lookup: Option<Lookup<'_>>,
) -> (bool, Vec<Check>) {
    let (allowed, checks, _) = authorize_needing(
        tenant, schema, principal, now, action, resource, subject, lookup,
    );
    (allowed, checks)
}

/// [`authorize`], also naming the first record a condition that failed to evaluate could not
/// follow a reference into because the snapshot does not cover it. A caller that is refused
/// and gets a need answers `InsufficientState` for it, so a decision never rests on a record
/// that was merely not loaded.
pub(crate) fn authorize_needing(
    tenant: &TenantState,
    schema: &TenantSchema,
    principal: &Principal,
    now: Timestamp,
    action: Action,
    resource: &Resource,
    subject: Subject<'_>,
    lookup: Option<Lookup<'_>>,
) -> (bool, Vec<Check>, Option<StateNeed>) {
    let roles = roles_of(tenant, principal);
    let what = format!("{action:?} on {resource:?}");
    if roles.contains(&owner_role()) {
        return (true, vec![Check::pass("policy:builtin_owner", what)], None);
    }
    if let (Resource::Object(object), Some(verb)) = (resource, ObjectAction::of(action)) {
        let grant = Grant::Object(object.clone(), verb);
        if effective_permissions(tenant, principal).contains(&grant) {
            return (true, vec![Check::pass("permission:role", what)], None);
        }
    }
    let no_params = BTreeMap::new();
    let env = Env {
        record: subject.record(),
        old: subject.old,
        new: subject.new,
        params: &no_params,
        now,
        principal,
        roles: &roles,
        lookup,
    };
    let mut checks = Vec::new();
    let mut needed = None;
    for policy in schema.policies.values() {
        let applies = roles.contains(&policy.role)
            && policy.actions.contains(&action)
            && match (&policy.resource, resource) {
                (Resource::AnyObject, Resource::Object(_)) => true,
                (a, b) => a == b,
            };
        if !applies {
            continue;
        }
        let rule = format!("policy:{}", policy.id);
        match &policy.condition {
            None => return (true, vec![Check::pass(rule, what)], None),
            Some(condition) => match expr::eval(condition, &env) {
                Ok(Value::Bool(true)) => {
                    return (
                        true,
                        vec![Check::pass(rule, format!("{what} where {condition}"))],
                        None,
                    )
                }
                Ok(other) => checks.push(Check::fail(
                    rule,
                    format!(
                        "{} is {}",
                        condition,
                        if other.is_null() { "null" } else { "false" }
                    ),
                )),
                Err(e) => {
                    if needed.is_none() {
                        needed = expr::missing(condition, &env);
                    }
                    checks.push(Check::fail(rule, format!("{condition}: {e}")));
                }
            },
        }
    }
    // D-8403, ADM-1611: the roles the principal holds only through a scope (crate::scoped) give
    // their permissions and policies on this object type where the scope holds on the record. The
    // scope is ANDed into the condition of each policy, so a scoped role never reaches a record
    // the role itself would not, and these roles are read nowhere else.
    if let (Principal::User(id), Resource::Object(object)) = (principal, resource) {
        for scoped in crate::scoped::of(schema, id).filter(|s| s.object == *object) {
            let rule = format!("scope:{}", scoped.role);
            match expr::eval(&scoped.scope, &env) {
                Ok(Value::Bool(true)) => {}
                Ok(other) => {
                    checks.push(Check::fail(
                        rule,
                        format!(
                            "{} is {}",
                            scoped.scope,
                            if other.is_null() { "null" } else { "false" }
                        ),
                    ));
                    continue;
                }
                Err(e) => {
                    if needed.is_none() {
                        needed = expr::missing(&scoped.scope, &env);
                    }
                    checks.push(Check::fail(rule, format!("{}: {e}", scoped.scope)));
                    continue;
                }
            }
            if let Some(verb) = ObjectAction::of(action) {
                if schema
                    .grants_of(&scoped.role)
                    .contains(&Grant::Object(object.clone(), verb))
                {
                    return (
                        true,
                        vec![Check::pass(
                            format!("permission:scoped:{}", scoped.role),
                            format!("{what} where {}", scoped.scope),
                        )],
                        None,
                    );
                }
            }
            for policy in schema.policies.values() {
                let applies = policy.role == scoped.role
                    && policy.actions.contains(&action)
                    && match (&policy.resource, resource) {
                        (Resource::AnyObject, Resource::Object(_)) => true,
                        (a, b) => a == b,
                    };
                if !applies {
                    continue;
                }
                let rule = format!("policy:{}:scoped:{}", policy.id, scoped.role);
                match &policy.condition {
                    None => {
                        return (
                            true,
                            vec![Check::pass(rule, format!("{what} where {}", scoped.scope))],
                            None,
                        )
                    }
                    Some(condition) => match expr::eval(condition, &env) {
                        Ok(Value::Bool(true)) => {
                            return (
                                true,
                                vec![Check::pass(
                                    rule,
                                    format!("{what} where {condition} and {}", scoped.scope),
                                )],
                                None,
                            )
                        }
                        Ok(other) => checks.push(Check::fail(
                            rule,
                            format!(
                                "{condition} is {}",
                                if other.is_null() { "null" } else { "false" }
                            ),
                        )),
                        Err(e) => {
                            if needed.is_none() {
                                needed = expr::missing(condition, &env);
                            }
                            checks.push(Check::fail(rule, format!("{condition}: {e}")));
                        }
                    },
                }
            }
        }
    }
    if checks.is_empty() {
        checks.push(Check::fail(
            "policy:none",
            format!("no policy grants {what}"),
        ));
    }
    (false, checks, needed)
}

/// Whether some policy could grant the action, ignoring conditions. For user interfaces that
/// need to know what to offer; the real decision is always `authorize`.
pub fn may_attempt(
    tenant: &TenantState,
    principal: &Principal,
    action: Action,
    resource: &Resource,
) -> bool {
    let roles = roles_of(tenant, principal);
    let granted = match (resource, ObjectAction::of(action)) {
        (Resource::Object(object), Some(verb)) => {
            effective_permissions(tenant, principal).contains(&Grant::Object(object.clone(), verb))
        }
        _ => false,
    };
    roles.contains(&owner_role())
        || granted
        || tenant.schema.policies.values().any(|policy| {
            roles.contains(&policy.role)
                && policy.actions.contains(&action)
                && match (&policy.resource, resource) {
                    (Resource::AnyObject, Resource::Object(_)) => true,
                    (a, b) => a == b,
                }
        })
        || may_attempt_through_a_scope(tenant, principal, action, resource)
}

/// D-8403: whether a role the principal holds only through a scope on this object type could grant
/// the action on some record of it, the scope and the conditions aside. A reader who holds a role
/// through a scope is admitted to what the role reads, and the real decision on each record is
/// still [`authorize`].
fn may_attempt_through_a_scope(
    tenant: &TenantState,
    principal: &Principal,
    action: Action,
    resource: &Resource,
) -> bool {
    let (Principal::User(id), Resource::Object(object)) = (principal, resource) else {
        return false;
    };
    crate::scoped::of(&tenant.schema, id)
        .filter(|scoped| scoped.object == *object)
        .any(|scoped| {
            ObjectAction::of(action).is_some_and(|verb| {
                tenant
                    .schema
                    .grants_of(&scoped.role)
                    .contains(&Grant::Object(object.clone(), verb))
            }) || tenant.schema.policies.values().any(|policy| {
                policy.role == scoped.role
                    && policy.actions.contains(&action)
                    && match &policy.resource {
                        Resource::AnyObject => true,
                        other => other == resource,
                    }
            })
        })
}

/// A failed check together with the error it maps to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub check: Check,
    pub kind: ErrorKind,
}

/// The outcome of validating one record against a schema.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Validation {
    pub passed: Vec<Check>,
    pub failed: Vec<Failure>,
}

impl Validation {
    fn pass(&mut self, rule: String, detail: impl Into<String>) {
        self.passed.push(Check::pass(rule, detail));
    }

    fn fail(&mut self, kind: ErrorKind, rule: String, detail: impl Into<String>) {
        self.failed.push(Failure {
            check: Check::fail(rule, detail),
            kind,
        });
    }

    /// Turn the outcome into an error if anything failed. The first failure names the kind.
    pub fn into_result(self, evidence: &mut Vec<Check>) -> Result<(), DomainError> {
        evidence.extend(self.passed);
        let Some(first) = self.failed.first() else {
            return Ok(());
        };
        let kind = first.kind;
        let message = format!("{}: {}", first.check.rule, first.check.detail);
        evidence.extend(self.failed.into_iter().map(|f| f.check));
        Err(DomainError::new(kind, message).with(evidence.clone()))
    }
}

/// Validate a whole candidate record: known fields, types, required fields, workflow state,
/// constraints, uniqueness and references.
///
/// `old` is the stored record on update, `None` on create and when re-validating existing data
/// against a proposed schema.
pub fn validate_record(
    lookup: Lookup<'_>,
    schema: &TenantSchema,
    object: &ObjectTypeDef,
    candidate: &Record,
    old: Option<&Record>,
    principal: &Principal,
    now: Timestamp,
) -> Result<Validation, DomainError> {
    let mut out = Validation::default();
    let name = &object.id;

    let record_bytes = serde_json::to_vec(candidate).map_or(usize::MAX, |bytes| bytes.len());
    if record_bytes > limits::MAX_RECORD_BYTES {
        out.fail(
            ErrorKind::LimitExceeded,
            format!("limit:record:{name}"),
            format!(
                "a record of {record_bytes} bytes is larger than the maximum of {}",
                limits::MAX_RECORD_BYTES
            ),
        );
    }

    for field in candidate.fields.keys() {
        if !object.fields.contains_key(field) {
            out.fail(
                ErrorKind::UnknownField,
                format!("field:{name}.{field}"),
                "no such field",
            );
        }
    }

    for field in object.fields.values() {
        let value = candidate.get(&field.id);
        let at = format!("{name}.{}", field.id);
        if value.is_null() {
            if field.required {
                out.fail(
                    ErrorKind::MissingRequired,
                    format!("required:{at}"),
                    "a value is required",
                );
            }
            continue;
        }
        if field.required {
            out.pass(format!("required:{at}"), "present");
        }
        if let Some(problem) = limits::value_problem(value) {
            out.fail(ErrorKind::LimitExceeded, format!("limit:{at}"), problem);
            continue;
        }
        if field.unique && limits::encoded_len(value) > limits::MAX_UNIQUE_BYTES {
            out.fail(
                ErrorKind::LimitExceeded,
                format!("limit:unique:{at}"),
                format!(
                    "a value in a unique field is at most {} bytes encoded",
                    limits::MAX_UNIQUE_BYTES
                ),
            );
            continue;
        }
        if !field.ty.admits(value) {
            out.fail(
                ErrorKind::TypeMismatch,
                format!("type:{at}"),
                format!("expected {}, found {}", field.ty.name(), value.kind()),
            );
            continue;
        }
        out.pass(format!("type:{at}"), field.ty.name());

        if field.unique {
            let clash = lookup
                .by_field(name, &field.id, value)?
                .into_iter()
                .find(|other| other.id != candidate.id);
            match clash {
                // The clashing record is named only to someone who may read it: anyone else
                // would learn that a hidden record exists and what its identifier is.
                Some(other) if crate::read::visible(lookup.tenant, principal, other, now) => out
                    .fail(
                        ErrorKind::UniqueViolated,
                        format!("unique:{at}"),
                        format!("record {} already has this value", other.id),
                    ),
                Some(_) => out.fail(
                    ErrorKind::UniqueViolated,
                    format!("unique:{at}"),
                    "another record already has this value",
                ),
                None => out.pass(format!("unique:{at}"), "no other record has this value"),
            }
        }

        if let Some((target, _, _)) = field.ty.ref_target() {
            for id in refs_in(value) {
                if lookup.record(target, id)?.is_some() {
                    out.pass(format!("reference:{at}"), format!("{target} {id} exists"));
                } else {
                    out.fail(
                        ErrorKind::DanglingReference,
                        format!("reference:{at}"),
                        format!("{target} {id} does not exist"),
                    );
                }
            }
        }
    }

    // D-6558, CMS-1554, CMS-1555: a composite unique constraint holds over the records whose
    // every field of it has a value; one lookup per constraint (CMS-1557).
    for unique in crate::definitions::uniques(object) {
        let wanted: Option<BTreeMap<FieldId, Value>> = unique
            .fields
            .iter()
            .map(|field| {
                let value = candidate.get(field);
                (!value.is_null()).then(|| (field.clone(), value.clone()))
            })
            .collect();
        let Some(wanted) = wanted else {
            continue;
        };
        let rule = format!("unique:{name}.{}", unique.id);
        let clash = lookup
            .by_fields(name, &wanted)?
            .into_iter()
            .find(|other| other.id != candidate.id);
        match clash {
            Some(other) if crate::read::visible(lookup.tenant, principal, other, now) => out.fail(
                ErrorKind::UniqueViolated,
                rule,
                format!(
                    "{}: record {} already has these values",
                    unique.message, other.id
                ),
            ),
            Some(_) => out.fail(
                ErrorKind::UniqueViolated,
                rule,
                format!(
                    "{}: another record already has these values",
                    unique.message
                ),
            ),
            None => out.pass(rule, "no other record has these values"),
        }
    }

    for workflow in schema.workflows_of(name) {
        if let Value::Str(state) = candidate.get(&workflow.field) {
            let rule = format!("workflow_state:{}", workflow.id);
            if workflow.states().contains(state.as_str()) {
                out.pass(rule, format!("{state} is a state"));
            } else {
                out.fail(
                    ErrorKind::WorkflowViolation,
                    rule,
                    format!("{state} is not a state"),
                );
            }
        }
    }

    // Constraints read typed fields, so they are only meaningful on a record whose fields
    // already passed the checks above.
    if out.failed.is_empty() {
        let roles = roles_of(lookup.tenant, principal);
        let no_params = BTreeMap::new();
        let env = Env {
            record: Some(candidate),
            old,
            new: Some(candidate),
            params: &no_params,
            now,
            principal,
            roles: &roles,
            lookup: Some(lookup),
        };
        for constraint in object.constraints.values() {
            let rule = format!("constraint:{name}.{}", constraint.id);
            let outcome = expr::eval(&constraint.expr, &env);
            if outcome.is_err() {
                if let Some(missing) = missing_error(&constraint.expr, &env) {
                    return Err(missing);
                }
            }
            match outcome {
                Ok(Value::Bool(false)) => out.fail(
                    ErrorKind::ConstraintViolated,
                    rule,
                    format!("{} [{}]", constraint.message, constraint.expr),
                ),
                Ok(_) => out.pass(rule, constraint.expr.to_string()),
                Err(e) => out.fail(
                    ErrorKind::Evaluation,
                    rule,
                    format!("{}: {e}", constraint.expr),
                ),
            }
        }
    }
    Ok(out)
}

/// Whether one constraint of `object` fails on `candidate`: a constraint that is `false` or cannot
/// be evaluated (WG-5664). `null` and `true` do not fail. This is the test a delete applies to each
/// record its clearing of a set-null reference rewrites: the delete is refused rather than leave
/// a stored record violating a constraint. A missing record that the snapshot does not cover is
/// the need it names, as in [`validate_record`].
pub(crate) fn constraint_breaks(
    lookup: Lookup<'_>,
    object: &ObjectTypeDef,
    candidate: &Record,
    principal: &Principal,
    now: Timestamp,
) -> Result<bool, DomainError> {
    let roles = roles_of(lookup.tenant, principal);
    let no_params = BTreeMap::new();
    let env = Env {
        record: Some(candidate),
        old: None,
        new: Some(candidate),
        params: &no_params,
        now,
        principal,
        roles: &roles,
        lookup: Some(lookup),
    };
    for constraint in object.constraints.values() {
        match expr::eval(&constraint.expr, &env) {
            Ok(Value::Bool(false)) => return Ok(true),
            Ok(_) => {}
            Err(_) => {
                if let Some(missing) = missing_error(&constraint.expr, &env) {
                    return Err(missing);
                }
                return Ok(true);
            }
        }
    }
    Ok(false)
}
