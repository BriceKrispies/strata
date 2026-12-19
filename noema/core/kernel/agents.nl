module strata.kernel.agents.

type $Gate :: Pass() | Hold(approver: adt(strata.types.CapabilityName, [])).
derive $Gate :: [eq].
note $Gate :: doc("rust crates/kernel/src/agents.rs:75 agents::Gate -- What the gate decided about a call.").

def $ADMIN_CAPABILITIES :: arrow(unit, [], array(str)).
$ADMIN_CAPABILITIES(Unit) := hole(array(str), "crates/kernel/src/agents.rs:57").
note $ADMIN_CAPABILITIES :: doc("rust crates/kernel/src/agents.rs:57-66 agents::ADMIN_CAPABILITIES [rules: const-as-unit-arrow] -- The capabilities that are administration powers, which no agent holds (D-8424): defining holds, settings, automations, segments, ledger declarations and products, and deciding what is held.").

def $AGENT_APPROVE :: arrow(unit, [], str).
$AGENT_APPROVE(Unit) := hole(str, "crates/kernel/src/agents.rs:53").
note $AGENT_APPROVE :: doc("rust crates/kernel/src/agents.rs:53-53 agents::AGENT_APPROVE [rules: const-as-unit-arrow] -- The capability whose holder decides the held operation of an agent's call when no hold rule names another approver (ADM-1606).").

def $AGENT_PREFIX :: arrow(unit, [], str).
$AGENT_PREFIX(Unit) := hole(str, "crates/kernel/src/agents.rs:49").
note $AGENT_PREFIX :: doc("rust crates/kernel/src/agents.rs:49-49 agents::AGENT_PREFIX [rules: const-as-unit-arrow] -- The prefix of the principal that stands for an agent. A person never holds an id that starts with it, and a principal that does is held to the rules of this module wherever it is found.").

def $admin_powers :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], set(str)))).
$admin_powers(Members, Schema, Principal) := hole(set(str), "crates/kernel/src/agents.rs:121").
note $admin_powers :: doc("rust crates/kernel/src/agents.rs:121-148 agents::admin_powers -- The administration powers a principal holds, each as a short phrase: the owner role, a policy of one of its roles that manages members or the schema, and a capability of [`ADMIN_CAPABILITIES`] one of its roles names.").

def $admin_scope :: arrow(array(str), [], option(str)).
$admin_scope(Scopes) := hole(option(str), "crates/kernel/src/agents.rs:93").
note $admin_scope :: doc("rust crates/kernel/src/agents.rs:93-103 agents::admin_scope -- The scope of a token that is not one of the four record actions, or `None`: such a scope is an administration power the token cannot carry (ADM-1607).").

def $agent_named :: arrow(adt(strata.types.PrincipalId, []), [], option(str)).
$agent_named(Id) := hole(option(str), "crates/kernel/src/agents.rs:69").
note $agent_named :: doc("rust crates/kernel/src/agents.rs:69-71 agents::agent_named -- The agent a principal id names, when it starts with the reserved prefix.").

def $agents_of :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], set(adt(strata.types.PrincipalId, [])))).
$agents_of(Members, Schema) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/agents.rs:152").
note $agents_of :: doc("rust crates/kernel/src/agents.rs:152-165 agents::agents_of -- The principals that are agents among those that hold anything: members, team members and holders of a scoped role.").

def $approver_of :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.HeldChange, []), [], adt(strata.types.CapabilityName, [])))).
$approver_of(Tenant, Ctx, Change) := hole(adt(strata.types.CapabilityName, []), "crates/kernel/src/agents.rs:336").
note $approver_of :: doc("rust crates/kernel/src/agents.rs:336-340 agents::approver_of -- The approver of a call whose policy is approval: the one the first hold rule that names the change gives, else [`AGENT_APPROVE`].").

def $ceiling_problem :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.Intent, []), [], option(str)))).
$ceiling_problem(Tenant, Agent, Intent) := hole(option(str), "crates/kernel/src/agents.rs:244").
note $ceiling_problem :: doc("rust crates/kernel/src/agents.rs:244-295 agents::ceiling_problem -- Why a call is outside the ceiling of `agent`, ignoring the scope of any token: the sentence, or `None` when the agent's own roles allow it. The first term of the intersection of ADM-1605.").

def $gate :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.AgentCall, []), [], arrow(adt(strata.types.Intent, []), [], adt(strata.types.Result, [adt(strata.kernel.agents.Gate, []), adt(strata.types.DomainError, [])]))))).
$gate(Tenant, Ctx, Call, Intent) := hole(adt(strata.types.Result, [adt(strata.kernel.agents.Gate, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/agents.rs:343").
note $gate :: doc("rust crates/kernel/src/agents.rs:343-444 agents::gate -- The gate every call of an agent passes before it is decided (ADM-1605 to ADM-1607).").

def $made_by :: arrow(tuple(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), adt(strata.types.TenantSchema, [])), [], arrow(tuple(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), adt(strata.types.TenantSchema, [])), [], option(str))).
$made_by(Before, After) := hole(option(str), "crates/kernel/src/agents.rs:170").
note $made_by :: doc("rust crates/kernel/src/agents.rs:170-186 agents::made_by -- The first administration power the state after a change gives an agent that the state before it did not, as a sentence, or `None` (ADM-1607). A power an agent already held is not made worse by an unrelated change; the gate refuses the agent's own calls while it holds one.").

def $may_invoke :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.TenantOperationDef, []), [], bool))).
$may_invoke(Tenant, Agent, Op) := hole(bool, "crates/kernel/src/agents.rs:238").
note $may_invoke :: doc("rust crates/kernel/src/agents.rs:238-240 agents::may_invoke -- Whether the agent's own roles let it invoke an operation: the invokers name every signed-in person or one of the agent's roles.").

def $policy_of :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Intent, []), [], adt(strata.types.AgentPolicy, []))).
$policy_of(Tenant, CreateTenant(Name, Owner)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 CreateTenant").
$policy_of(Tenant, ChangeSchema(Changes, ExpectedVersion, Existing)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 ChangeSchema").
$policy_of(Tenant, AssignRole(Principal, Role)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 AssignRole").
$policy_of(Tenant, AssignScopedRole(Principal, Role, Object, Scope)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 AssignScopedRole").
$policy_of(Tenant, RevokeRole(Principal, Role)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 RevokeRole").
$policy_of(Tenant, DefineTeam(Team, Label)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 DefineTeam").
$policy_of(Tenant, AssignTeamRole(Team, Role)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 AssignTeamRole").
$policy_of(Tenant, RevokeTeamRole(Team, Role)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 RevokeTeamRole").
$policy_of(Tenant, AddTeamMember(Team, Principal)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 AddTeamMember").
$policy_of(Tenant, RemoveTeamMember(Team, Principal)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 RemoveTeamMember").
$policy_of(Tenant, CreateInvitation(Invitation, Address, Roles)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 CreateInvitation").
$policy_of(Tenant, RedeemInvitation(Invitation)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 RedeemInvitation").
$policy_of(Tenant, RevokeInvitation(Invitation)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 RevokeInvitation").
$policy_of(Tenant, CreateRecord(Object, Fields)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:199 CreateRecord").
$policy_of(Tenant, UpdateRecord(Object, Id, Fields, ExpectedVersion)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:199 UpdateRecord").
$policy_of(Tenant, DeleteRecord(Object, Id, ExpectedVersion)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:199 DeleteRecord").
$policy_of(Tenant, EraseSubject(Subject, ResumeObject, ResumeAfter, HeldObjects, AddressedInvitations)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 EraseSubject").
$policy_of(Tenant, WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:203 WriteSetting").
$policy_of(Tenant, InvokeOperation(Operation, Inputs, IdempotencyKey)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:192 InvokeOperation").
$policy_of(Tenant, PostLedger(Postings)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 PostLedger").
$policy_of(Tenant, PostLedgerTransaction(Transaction)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 PostLedgerTransaction").
$policy_of(Tenant, ExpireLedger(Unit, Cutoff)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 ExpireLedger").
$policy_of(Tenant, ExpireRecords(Object, Ids)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 ExpireRecords").
$policy_of(Tenant, RefreshComputed(Object, After)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 RefreshComputed").
$policy_of(Tenant, FileHold(Change, Approver, OnBehalfOf)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 FileHold").
$policy_of(Tenant, DecideHold(Hold, Decision, ReadRevision, Reason)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 DecideHold").
$policy_of(Tenant, RevokeScopedRole(Principal, Role, Object)) := hole(adt(strata.types.AgentPolicy, []), "crates/kernel/src/agents.rs:204 RevokeScopedRole").
note $policy_of :: doc("rust crates/kernel/src/agents.rs:190-206 agents::policy_of -- What an operation does for an agent. A tenant operation declares it and is `deny` when it declares none; the other intents have the platform's table (ADM-1606).").

def $recheck :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.Intent, []), [], option(str)))).
$recheck(Tenant, Agent, Intent) := hole(option(str), "crates/kernel/src/agents.rs:448").
note $recheck :: doc("rust crates/kernel/src/agents.rs:448-454 agents::recheck -- Why a held change of an agent no longer applies: the agent now holds an administration power, or its ceiling no longer allows the change. Asked again when the hold is approved.").

def $refuse :: arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))))).
$refuse(Evidence, Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/agents.rs:85").
note $refuse :: doc("rust crates/kernel/src/agents.rs:85-89 agents::refuse").

def $roles_held :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], set(adt(strata.types.RoleId, []))))).
$roles_held(Members, Schema, Principal) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/agents.rs:108").
note $roles_held :: doc("rust crates/kernel/src/agents.rs:108-116 agents::roles_held -- The roles a principal holds for this module: those assigned to it directly or through a team, and those it holds narrowed by a scope (a narrower scope is still a power on the records it reaches).").

def $scope_covers :: arrow(array(str), [], arrow(str, [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], bool))).
$scope_covers(Scopes, Action, Object) := hole(bool, "crates/kernel/src/agents.rs:209").
note $scope_covers :: doc("rust crates/kernel/src/agents.rs:209-215 agents::scope_covers -- Whether the scopes of a token cover `action` on `object`: the same scope, or the action on `*`.").

def $scope_problem :: arrow(adt(strata.types.TenantState, []), [], arrow(array(str), [], arrow(adt(strata.types.Intent, []), [], option(str)))).
$scope_problem(Tenant, Scopes, Intent) := hole(option(str), "crates/kernel/src/agents.rs:298").
note $scope_problem :: doc("rust crates/kernel/src/agents.rs:298-332 agents::scope_problem -- Why a call is outside the scope of the token, or `None`: the second term of the intersection.").

def $scope_writes :: arrow(array(str), [], bool).
$scope_writes(Scopes) := hole(bool, "crates/kernel/src/agents.rs:218").
note $scope_writes :: doc("rust crates/kernel/src/agents.rs:218-224 agents::scope_writes -- Whether the scopes hold some scope that writes, on whatever object.").

def $setting_capability :: arrow(adt(strata.types.SettingLevel, []), [], option(str)).
$setting_capability(Platform()) := hole(option(str), "crates/kernel/src/agents.rs:229 Platform").
$setting_capability(Tenant()) := hole(option(str), "crates/kernel/src/agents.rs:230 Tenant").
$setting_capability(Team()) := hole(option(str), "crates/kernel/src/agents.rs:231 Team").
$setting_capability(Person()) := hole(option(str), "crates/kernel/src/agents.rs:232 Person").
note $setting_capability :: doc("rust crates/kernel/src/agents.rs:227-234 agents::setting_capability -- The capability a write of a setting at a level needs.").

def $visible_operations :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.PrincipalId, []), [], array(tuple(adt(strata.types.TenantOperationId, []), adt(strata.types.AgentPolicy, []))))).
$visible_operations(Tenant, Agent) := hole(array(tuple(adt(strata.types.TenantOperationId, []), adt(strata.types.AgentPolicy, []))), "crates/kernel/src/agents.rs:459").
note $visible_operations :: doc("rust crates/kernel/src/agents.rs:459-478 agents::visible_operations -- The operations an agent may see, with the policy of each: those whose policy is not `deny` and that the agent's own roles let it invoke (ADM-1606). An agent that holds an administration power sees none.").

