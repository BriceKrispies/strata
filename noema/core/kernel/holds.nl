module strata.kernel.holds.

def $DECIDED_RETENTION_MS :: arrow(unit, [], i64).
$DECIDED_RETENTION_MS(Unit) := hole(i64, "crates/kernel/src/holds.rs:64").
note $DECIDED_RETENTION_MS :: doc("rust crates/kernel/src/holds.rs:64-64 holds::DECIDED_RETENTION_MS [rules: const-as-unit-arrow] -- How long a decided hold is kept, in milliseconds: ninety days. The audit log keeps what it said; the tenant keeps the record to show an approver what was decided.").

def $HOLDS_DEFINE :: arrow(unit, [], str).
$HOLDS_DEFINE(Unit) := hole(str, "crates/kernel/src/holds.rs:57").
note $HOLDS_DEFINE :: doc("rust crates/kernel/src/holds.rs:57-57 holds::HOLDS_DEFINE [rules: const-as-unit-arrow] -- The capability that defines and removes hold rules (D-8400).").

def $HOLD_LIFETIME_MS :: arrow(unit, [], i64).
$HOLD_LIFETIME_MS(Unit) := hole(i64, "crates/kernel/src/holds.rs:60").
note $HOLD_LIFETIME_MS :: doc("rust crates/kernel/src/holds.rs:60-60 holds::HOLD_LIFETIME_MS [rules: const-as-unit-arrow] -- How long a hold waits for its decision, in milliseconds: seven days (ADM-1603).").

def $MAX_PENDING_HOLDS :: arrow(unit, [], int).
$MAX_PENDING_HOLDS(Unit) := hole(int, "crates/kernel/src/holds.rs:67").
note $MAX_PENDING_HOLDS :: doc("rust crates/kernel/src/holds.rs:67-67 holds::MAX_PENDING_HOLDS [rules: const-as-unit-arrow, usize-as-int] -- The most holds a tenant keeps waiting for a decision.").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, DefineObject(Id, Label)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineObject").
$apply(Schema, DefineField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineField").
$apply(Schema, DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineRelationship").
$apply(Schema, RemoveField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveField").
$apply(Schema, DefineConstraint(Object, Constraint)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineConstraint").
$apply(Schema, RemoveConstraint(Object, Constraint)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveConstraint").
$apply(Schema, DefineRole(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineRole").
$apply(Schema, DefineRolePermissions(Role, Permissions)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineRolePermissions").
$apply(Schema, DefinePolicy(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefinePolicy").
$apply(Schema, RemovePolicy(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemovePolicy").
$apply(Schema, DefineWorkflow(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineWorkflow").
$apply(Schema, RemoveWorkflow(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveWorkflow").
$apply(Schema, DefineQuery(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineQuery").
$apply(Schema, RemoveQuery(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveQuery").
$apply(Schema, DefineView(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineView").
$apply(Schema, RemoveView(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveView").
$apply(Schema, DefineTrigger(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineTrigger").
$apply(Schema, RemoveTrigger(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveTrigger").
$apply(Schema, DefineAutomation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineAutomation").
$apply(Schema, RemoveAutomation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveAutomation").
$apply(Schema, DefineOperation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineOperation").
$apply(Schema, RemoveOperation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveOperation").
$apply(Schema, DefineUnique(Object, Unique)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineUnique").
$apply(Schema, RemoveUnique(Object, Unique)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveUnique").
$apply(Schema, DefineSetting(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineSetting").
$apply(Schema, RemoveSetting(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveSetting").
$apply(Schema, DefineCapability(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineCapability").
$apply(Schema, RemoveCapability(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveCapability").
$apply(Schema, DeclareLedgerUnit(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DeclareLedgerUnit").
$apply(Schema, DeclareLedgerPool(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DeclareLedgerPool").
$apply(Schema, SetLedgerLimit(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 SetLedgerLimit").
$apply(Schema, RemoveLedgerDefinition(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveLedgerDefinition").
$apply(Schema, SetRetention(Object, Retention)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 SetRetention").
$apply(Schema, ClearRetention(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 ClearRetention").
$apply(Schema, SetPublication(Object, Publication)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 SetPublication").
$apply(Schema, ClearPublication(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 ClearPublication").
$apply(Schema, SetLanguageField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 SetLanguageField").
$apply(Schema, ClearLanguageField(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 ClearLanguageField").
$apply(Schema, SetTranslationGroup(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 SetTranslationGroup").
$apply(Schema, ClearTranslationGroup(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 ClearTranslationGroup").
$apply(Schema, RemoveObject(Id, DeleteRecords)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveObject").
$apply(Schema, RemoveRole(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveRole").
$apply(Schema, DefineMailTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineMailTemplate").
$apply(Schema, RemoveMailTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveMailTemplate").
$apply(Schema, DefineNoticeTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineNoticeTemplate").
$apply(Schema, RemoveNoticeTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveNoticeTemplate").
$apply(Schema, DefineToken(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineToken").
$apply(Schema, RemoveToken(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveToken").
$apply(Schema, RecordProduct(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RecordProduct").
$apply(Schema, RemoveProduct(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveProduct").
$apply(Schema, SetSearchable(Object, Fields)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 SetSearchable").
$apply(Schema, ClearSearchable(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 ClearSearchable").
$apply(Schema, SetAppendOnly(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 SetAppendOnly").
$apply(Schema, RenameField(Object, From, To)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RenameField").
$apply(Schema, MoveField(Object, Field, Via, ToField)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 MoveField").
$apply(Schema, RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RetypeField").
$apply(Schema, DefineUiElement(Id, Element)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineUiElement").
$apply(Schema, RemoveUiElement(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveUiElement").
$apply(Schema, DefineHoldRule(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:838 DefineHoldRule").
$apply(Schema, RemoveHoldRule(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:845 RemoveHoldRule").
$apply(Schema, DefineSeparation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 DefineSeparation").
$apply(Schema, RemoveSeparation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/holds.rs:858 RemoveSeparation").
note $apply :: doc("rust crates/kernel/src/holds.rs:836-860 holds::apply [rules: mut-threading] -- Define (or replace) or remove a hold rule on a working copy of the schema, and describe it.").

def $approver_problem :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(str))).
$approver_problem(Schema, Approver) := hole(option(str), "crates/kernel/src/holds.rs:864").
note $approver_problem :: doc("rust crates/kernel/src/holds.rs:864-876 holds::approver_problem -- The reason a capability cannot be the approver of a hold: a capability of the product form that nobody declared. A capability of the platform form is the platform's.").

def $change_of :: arrow(adt(strata.types.Intent, []), [], option(adt(strata.types.HeldChange, []))).
$change_of(Intent) := hole(option(adt(strata.types.HeldChange, [])), "crates/kernel/src/holds.rs:88").
note $change_of :: doc("rust crates/kernel/src/holds.rs:88-147 holds::change_of -- The frozen form of an intent a hold can hold, or `None` for an intent no rule holds.").

def $condition_params :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.HoldTarget, []), [], set(str))).
$condition_params(Schema, Target) := hole(set(str), "crates/kernel/src/holds.rs:879").
note $condition_params :: doc("rust crates/kernel/src/holds.rs:879-902 holds::condition_params -- The parameters a rule's condition may name, by the kind of its target.").

def $decide :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.types.HeldOperationId, []), [], arrow(adt(strata.types.HoldDecision, []), [], arrow(u64, [], arrow(option(str), [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]))))))))).
$decide(State, Tenant, Ctx, Pins, Hold, Decision, ReadRevision, Reason) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/holds.rs:588").
note $decide :: doc("rust crates/kernel/src/holds.rs:588-811 holds::decide -- Decide `hold` (D-8400, D-8406, ADM-1602 to ADM-1604, ADM-1614).").

def $file :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.types.HeldChange, []), [], arrow(adt(strata.types.CapabilityName, []), [], arrow(option(adt(strata.types.HoldRuleId, [])), [], arrow(option(adt(strata.types.PrincipalId, [])), [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]))))))))).
$file(State, Tenant, Ctx, Pins, Change, Approver, Rule, OnBehalfOf) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/holds.rs:440").
note $file :: doc("rust crates/kernel/src/holds.rs:440-553 holds::file -- File `change` as a held operation (D-8400, ADM-1601). The change must be one the requester would be allowed to make now: it is decided as it would be directly, and refused as it would be if it fails, so that nothing that could never apply is ever waiting. Nothing the change does is kept from that decision.").

def $holds_ledger_transaction :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.HeldChange, []), [], bool)).
$holds_ledger_transaction(Tenant, Change) := hole(bool, "crates/kernel/src/holds.rs:556").
note $holds_ledger_transaction :: doc("rust crates/kernel/src/holds.rs:556-566 holds::holds_ledger_transaction -- Whether the held change is an invocation of a tenant operation that posts a ledger transaction.").

def $input_hash :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.HeldChange, []), [], adt(strata.types.Result, [str, adt(strata.types.DomainError, [])]))).
$input_hash(Lookup, Change) := hole(adt(strata.types.Result, [str, adt(strata.types.DomainError, [])]), "crates/kernel/src/holds.rs:394").
note $input_hash :: doc("rust crates/kernel/src/holds.rs:394-399 holds::input_hash -- The hash a hold records for `change`, with the state it reads.").

def $intent_name :: arrow(adt(strata.types.HeldChange, []), [], str).
$intent_name(InvokeOperation(Operation, Inputs, IdempotencyKey)) := hole(str, "crates/kernel/src/holds.rs:570 InvokeOperation").
$intent_name(AssignRole(Principal, Role)) := hole(str, "crates/kernel/src/holds.rs:571 AssignRole").
$intent_name(RevokeRole(Principal, Role)) := hole(str, "crates/kernel/src/holds.rs:572 RevokeRole").
$intent_name(AssignTeamRole(Team, Role)) := hole(str, "crates/kernel/src/holds.rs:573 AssignTeamRole").
$intent_name(RevokeTeamRole(Team, Role)) := hole(str, "crates/kernel/src/holds.rs:574 RevokeTeamRole").
$intent_name(AddTeamMember(Team, Principal)) := hole(str, "crates/kernel/src/holds.rs:575 AddTeamMember").
$intent_name(RemoveTeamMember(Team, Principal)) := hole(str, "crates/kernel/src/holds.rs:576 RemoveTeamMember").
$intent_name(CreateInvitation(Invitation, Address, Roles)) := hole(str, "crates/kernel/src/holds.rs:577 CreateInvitation").
$intent_name(WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) := hole(str, "crates/kernel/src/holds.rs:578 WriteSetting").
note $intent_name :: doc("rust crates/kernel/src/holds.rs:568-580 holds::intent_name").

def $intent_of :: arrow(adt(strata.types.HeldChange, []), [], adt(strata.types.Intent, [])).
$intent_of(InvokeOperation(Operation, Inputs, IdempotencyKey)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:156 InvokeOperation").
$intent_of(AssignRole(Principal, Role)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:161 AssignRole").
$intent_of(RevokeRole(Principal, Role)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:165 RevokeRole").
$intent_of(AssignTeamRole(Team, Role)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:169 AssignTeamRole").
$intent_of(RevokeTeamRole(Team, Role)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:173 RevokeTeamRole").
$intent_of(AddTeamMember(Team, Principal)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:177 AddTeamMember").
$intent_of(RemoveTeamMember(Team, Principal)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:181 RemoveTeamMember").
$intent_of(CreateInvitation(Invitation, Address, Roles)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:189 CreateInvitation").
$intent_of(WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) := hole(adt(strata.types.Intent, []), "crates/kernel/src/holds.rs:200 WriteSetting").
note $intent_of :: doc("rust crates/kernel/src/holds.rs:150-208 holds::intent_of -- The intent a frozen change stands for.").

def $is_hold_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_hold_change(DefineObject(Id, Label)) := lit(bool(false)).
$is_hold_change(DefineField(Object, Field)) := lit(bool(false)).
$is_hold_change(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_hold_change(RemoveField(Object, Field)) := lit(bool(false)).
$is_hold_change(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_hold_change(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_hold_change(DefineRole(Value)) := lit(bool(false)).
$is_hold_change(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_hold_change(DefinePolicy(Value)) := lit(bool(false)).
$is_hold_change(RemovePolicy(Value)) := lit(bool(false)).
$is_hold_change(DefineWorkflow(Value)) := lit(bool(false)).
$is_hold_change(RemoveWorkflow(Value)) := lit(bool(false)).
$is_hold_change(DefineQuery(Value)) := lit(bool(false)).
$is_hold_change(RemoveQuery(Value)) := lit(bool(false)).
$is_hold_change(DefineView(Value)) := lit(bool(false)).
$is_hold_change(RemoveView(Value)) := lit(bool(false)).
$is_hold_change(DefineTrigger(Value)) := lit(bool(false)).
$is_hold_change(RemoveTrigger(Value)) := lit(bool(false)).
$is_hold_change(DefineAutomation(Value)) := lit(bool(false)).
$is_hold_change(RemoveAutomation(Value)) := lit(bool(false)).
$is_hold_change(DefineOperation(Value)) := lit(bool(false)).
$is_hold_change(RemoveOperation(Value)) := lit(bool(false)).
$is_hold_change(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_hold_change(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_hold_change(DefineSetting(Value)) := lit(bool(false)).
$is_hold_change(RemoveSetting(Value)) := lit(bool(false)).
$is_hold_change(DefineCapability(Value)) := lit(bool(false)).
$is_hold_change(RemoveCapability(Value)) := lit(bool(false)).
$is_hold_change(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_hold_change(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_hold_change(SetLedgerLimit(Value)) := lit(bool(false)).
$is_hold_change(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_hold_change(SetRetention(Object, Retention)) := lit(bool(false)).
$is_hold_change(ClearRetention(Object)) := lit(bool(false)).
$is_hold_change(SetPublication(Object, Publication)) := lit(bool(false)).
$is_hold_change(ClearPublication(Object)) := lit(bool(false)).
$is_hold_change(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_hold_change(ClearLanguageField(Object)) := lit(bool(false)).
$is_hold_change(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_hold_change(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_hold_change(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_hold_change(RemoveRole(Value)) := lit(bool(false)).
$is_hold_change(DefineMailTemplate(Value)) := lit(bool(false)).
$is_hold_change(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_hold_change(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_hold_change(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_hold_change(DefineToken(Value)) := lit(bool(false)).
$is_hold_change(RemoveToken(Value)) := lit(bool(false)).
$is_hold_change(RecordProduct(Value)) := lit(bool(false)).
$is_hold_change(RemoveProduct(Value)) := lit(bool(false)).
$is_hold_change(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_hold_change(ClearSearchable(Object)) := lit(bool(false)).
$is_hold_change(SetAppendOnly(Object)) := lit(bool(false)).
$is_hold_change(RenameField(Object, From, To)) := lit(bool(false)).
$is_hold_change(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_hold_change(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_hold_change(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_hold_change(RemoveUiElement(Value)) := lit(bool(false)).
$is_hold_change(DefineHoldRule(Value)) := lit(bool(true)).
$is_hold_change(RemoveHoldRule(Value)) := lit(bool(true)).
$is_hold_change(DefineSeparation(Value)) := lit(bool(false)).
$is_hold_change(RemoveSeparation(Value)) := lit(bool(false)).
note $is_hold_change :: doc("rust crates/kernel/src/holds.rs:828-833 holds::is_hold_change -- Whether a schema change defines or removes a hold rule.").

def $names :: arrow(adt(strata.types.HoldTarget, []), [], arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.HeldChange, []), [], bool))).
$names(Target, Tenant, Change) := hole(bool, "crates/kernel/src/holds.rs:297").
note $names :: doc("rust crates/kernel/src/holds.rs:297-309 holds::names -- Whether the target of a rule names the change.").

def $needs_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.HeldOperationId, []), [], option(adt(strata.types.Intent, [])))).
$needs_of(Schema, Hold) := hole(option(adt(strata.types.Intent, [])), "crates/kernel/src/holds.rs:815").
note $needs_of :: doc("rust crates/kernel/src/holds.rs:815-821 holds::needs_of -- What an intent that `decide` or `file` runs needs loaded, besides what the hold's own change names: the records of the change it applies.").

def $number_of :: arrow(adt(strata.types.HeldOperationId, []), [], u64).
$number_of(Id) := hole(u64, "crates/kernel/src/holds.rs:406").
note $number_of :: doc("rust crates/kernel/src/holds.rs:406-411 holds::number_of -- The number a hold id `h-<n>` carries.").

def $params_of :: arrow(adt(strata.types.HeldChange, []), [], map(str, adt(strata.types.Value, []))).
$params_of(Change) := hole(map(str, adt(strata.types.Value, [])), "crates/kernel/src/holds.rs:216").
note $params_of :: doc("rust crates/kernel/src/holds.rs:216-271 holds::params_of -- The roles a change grants or takes away, and what it reads as parameters of a rule's condition. A change of a team's membership counts as a change of every role the team holds.").

def $pending_for :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.Timestamp, []), [], array(adt(strata.types.HeldOperation, []))))).
$pending_for(Tenant, Principal, Now) := hole(array(adt(strata.types.HeldOperation, [])), "crates/kernel/src/holds.rs:967").
note $pending_for :: doc("rust crates/kernel/src/holds.rs:967-989 holds::pending_for -- The holds a principal may decide now: pending, not expired, whose approver capability the principal holds, and that the principal neither filed nor is the person acted for. The list an approvals screen reads.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/holds.rs:907").
note $problems :: doc("rust crates/kernel/src/holds.rs:907-962 holds::problems [rules: mut-threading] -- The problems of the hold rules a schema declares (D-8400): the key is the id, the label is there, the target exists, the condition checks as a truth value over the parameters of its target, and the approver is a capability that exists.").

def $refuse :: arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))))).
$refuse(Evidence, Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/holds.rs:71").
note $refuse :: doc("rust crates/kernel/src/holds.rs:71-81 holds::refuse [rules: into-string-as-str] -- The error kind for each way a decision on a hold is refused is the one the requirement names; the rule of the failed check says which check.").

def $roles_touched :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.HeldChange, []), [], set(adt(strata.types.RoleId, [])))).
$roles_touched(Tenant, InvokeOperation(Operation, Inputs, IdempotencyKey)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:292 InvokeOperation").
$roles_touched(Tenant, AssignRole(Principal, Role)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:281 AssignRole").
$roles_touched(Tenant, RevokeRole(Principal, Role)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:281 RevokeRole").
$roles_touched(Tenant, AssignTeamRole(Team, Role)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:281 AssignTeamRole").
$roles_touched(Tenant, RevokeTeamRole(Team, Role)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:281 RevokeTeamRole").
$roles_touched(Tenant, AddTeamMember(Team, Principal)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:282 AddTeamMember").
$roles_touched(Tenant, RemoveTeamMember(Team, Principal)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:282 RemoveTeamMember").
$roles_touched(Tenant, CreateInvitation(Invitation, Address, Roles)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:291 CreateInvitation").
$roles_touched(Tenant, WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/holds.rs:292 WriteSetting").
note $roles_touched :: doc("rust crates/kernel/src/holds.rs:276-294 holds::roles_touched -- The roles of the tenant a change confers or takes away: the one it names, the ones an invitation offers, and the ones of the team a person joins or leaves. A rule whose target is one of these roles holds the change.").

def $rule_holding :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.HeldChange, []), [], option(adt(strata.types.HoldRule, []))))).
$rule_holding(Tenant, Ctx, Change) := hole(option(adt(strata.types.HoldRule, [])), "crates/kernel/src/holds.rs:314").
note $rule_holding :: doc("rust crates/kernel/src/holds.rs:314-345 holds::rule_holding -- The rule that holds `change` for the principal of `ctx`, if one does: the first by rule id whose target names the change and whose condition is not false. A condition that is null or cannot be evaluated holds the change: a hold fails closed.").

def $schema_transition :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.Output, []), [], adt(strata.types.TransitionResult, []))))).
$schema_transition(Tenant, Schema, Evidence, Output) := hole(adt(strata.types.TransitionResult, []), "crates/kernel/src/holds.rs:414").
note $schema_transition :: doc("rust crates/kernel/src/holds.rs:414-434 holds::schema_transition -- A transition of the schema alone: one revision on, the schema replaced.").

def $text :: arrow(str, [], adt(strata.types.Value, [])).
$text(Value) := hole(adt(strata.types.Value, []), "crates/kernel/src/holds.rs:210").
note $text :: doc("rust crates/kernel/src/holds.rs:210-212 holds::text").

def $witness :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.HeldChange, []), [], adt(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])]))).
$witness(Lookup, Change) := hole(adt(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/holds.rs:355").
note $witness :: doc("rust crates/kernel/src/holds.rs:355-391 holds::witness -- The state `change` reads, as the hash of the hold records it: what the roles of a person or a team are, what the operation is and the version of the record it acts on, and nothing the change itself checks (a setting write carries the revision it read in its own fields, and the store refuses it when that has moved, which is a stale hold when it is applied).").

