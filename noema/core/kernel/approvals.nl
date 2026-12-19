module strata.kernel.approvals.

type $Refusal :: NotAPerson() | MissingCapability() | NotNamedByPolicy(roles: set(adt(strata.types.RoleId, []))) | SeparationOfDuties() | PastDeadline().
derive $Refusal :: [eq].
note $Refusal :: doc("rust crates/kernel/src/approvals.rs:34 approvals::Refusal -- Why a decision on an approval is refused.").

def $Refusal.describe :: arrow(adt(strata.kernel.approvals.Refusal, []), [], str).
$Refusal.describe(NotAPerson()) := hole(str, "crates/kernel/src/approvals.rs:51 NotAPerson").
$Refusal.describe(MissingCapability()) := hole(str, "crates/kernel/src/approvals.rs:52 MissingCapability").
$Refusal.describe(NotNamedByPolicy(Roles)) := hole(str, "crates/kernel/src/approvals.rs:55 NotNamedByPolicy").
$Refusal.describe(SeparationOfDuties()) := hole(str, "crates/kernel/src/approvals.rs:62 SeparationOfDuties").
$Refusal.describe(PastDeadline()) := hole(str, "crates/kernel/src/approvals.rs:65 PastDeadline").
note $Refusal.describe :: doc("rust crates/kernel/src/approvals.rs:49-70 approvals::Refusal::describe -- The refusal as a sentence for the caller.").

def $Refusal.forbidden :: arrow(adt(strata.kernel.approvals.Refusal, []), [], bool).
$Refusal.forbidden(Self) := hole(bool, "crates/kernel/src/approvals.rs:74").
note $Refusal.forbidden :: doc("rust crates/kernel/src/approvals.rs:74-76 approvals::Refusal::forbidden -- Whether the caller is refused for what they are (forbidden) and not for the state of the approval (a conflict).").

def $WORKFLOW_APPROVE :: arrow(unit, [], str).
$WORKFLOW_APPROVE(Unit) := hole(str, "crates/kernel/src/approvals.rs:30").
note $WORKFLOW_APPROVE :: doc("rust crates/kernel/src/approvals.rs:30-30 approvals::WORKFLOW_APPROVE [rules: const-as-unit-arrow] -- The capability that approving a waiting step needs, besides the role the policy names.").

def $decide :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(option(adt(strata.types.PrincipalId, [])), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.types.PrincipalId, []), adt(strata.kernel.approvals.Refusal, [])]))))))).
$decide(Tenant, Approver, Roles, StartedBy, Deadline, Now) := hole(adt(strata.types.Result, [adt(strata.types.PrincipalId, []), adt(strata.kernel.approvals.Refusal, [])]), "crates/kernel/src/approvals.rs:90").
note $decide :: doc("rust crates/kernel/src/approvals.rs:90-122 approvals::decide -- Decide whether `approver` may decide an approval that names `roles`, was started by `started_by` and is due at `deadline`, at time `now`. The approver's id is returned for the record of the decision.").

def $policy_roles :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PolicyId, []), [], option(set(adt(strata.types.RoleId, []))))).
$policy_roles(Schema, Policy) := hole(option(set(adt(strata.types.RoleId, []))), "crates/kernel/src/approvals.rs:80").
note $policy_roles :: doc("rust crates/kernel/src/approvals.rs:80-85 approvals::policy_roles -- The roles whose holders the policy names, or `None` when the schema holds no such policy.").

