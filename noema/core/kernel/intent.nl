module strata.kernel.intent.

type $IntentExt :: IntentExt(name: arrow(unit, [], str)).
note $IntentExt :: doc("rust crates/kernel/src/intent.rs:11 intent::IntentExt -- What the kernel asks of an [`Intent`].").

def $Check.fail :: arrow(str, [], arrow(str, [], adt(strata.types.Check, []))).
$Check.fail(Rule, Detail) := con(strata.types.Check, [], 'Check', [Rule, lit(bool(false)), Detail]).
note $Check.fail :: doc("rust crates/kernel/src/intent.rs:68-74 intent::Check::fail [rules: extension-trait-as-functions, into-string-as-str]").

def $Check.pass :: arrow(str, [], arrow(str, [], adt(strata.types.Check, []))).
$Check.pass(Rule, Detail) := con(strata.types.Check, [], 'Check', [Rule, lit(bool(true)), Detail]).
note $Check.pass :: doc("rust crates/kernel/src/intent.rs:60-66 intent::Check::pass [rules: extension-trait-as-functions, into-string-as-str]").

def $DomainError.describe :: arrow(adt(strata.types.DomainError, []), [], str).
$DomainError.describe(Self) := case(Self, [[K, M, _, _] => prim(strAppend, [prim(strAppend, [app(ref(strata.kernel.debug.types.ErrorKind), K), lit(str(": "))]), M])]).
note $DomainError.describe :: doc("rust crates/kernel/src/intent.rs:102-104 intent::DomainError::describe [rules: extension-trait-as-functions]").

def $DomainError.new :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], adt(strata.types.DomainError, []))).
$DomainError.new(Kind, Message) := con(strata.types.DomainError, [], 'DomainError', [Kind, Message, prim(arrEmpty(adt(strata.types.Check, [])), []), con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]).
note $DomainError.new :: doc("rust crates/kernel/src/intent.rs:88-95 intent::DomainError::new [rules: extension-trait-as-functions, into-string-as-str]").

def $DomainError.with :: arrow(adt(strata.types.DomainError, []), [], arrow(array(adt(strata.types.Check, [])), [], adt(strata.types.DomainError, []))).
$DomainError.with(Self, Evidence) := case(Self, [[K, M, _, Mi] => con(strata.types.DomainError, [], 'DomainError', [K, M, Evidence, Mi])]).
note $DomainError.with :: doc("rust crates/kernel/src/intent.rs:97-100 intent::DomainError::with [rules: extension-trait-as-functions]").

def $Intent.name :: arrow(adt(strata.types.Intent, []), [], str).
$Intent.name(CreateTenant(Name, Owner)) := lit(str("create_tenant")).
$Intent.name(ChangeSchema(Changes, ExpectedVersion, Existing)) := lit(str("change_schema")).
$Intent.name(AssignRole(Principal, Role)) := lit(str("assign_role")).
$Intent.name(AssignScopedRole(Principal, Role, Object, Scope)) := lit(str("assign_scoped_role")).
$Intent.name(RevokeRole(Principal, Role)) := lit(str("revoke_role")).
$Intent.name(DefineTeam(Team, Label)) := lit(str("define_team")).
$Intent.name(AssignTeamRole(Team, Role)) := lit(str("assign_team_role")).
$Intent.name(RevokeTeamRole(Team, Role)) := lit(str("revoke_team_role")).
$Intent.name(AddTeamMember(Team, Principal)) := lit(str("add_team_member")).
$Intent.name(RemoveTeamMember(Team, Principal)) := lit(str("remove_team_member")).
$Intent.name(CreateInvitation(Invitation, Address, Roles)) := lit(str("create_invitation")).
$Intent.name(RedeemInvitation(Invitation)) := lit(str("redeem_invitation")).
$Intent.name(RevokeInvitation(Invitation)) := lit(str("revoke_invitation")).
$Intent.name(CreateRecord(Object, Fields)) := lit(str("create_record")).
$Intent.name(UpdateRecord(Object, Id, Fields, ExpectedVersion)) := lit(str("update_record")).
$Intent.name(DeleteRecord(Object, Id, ExpectedVersion)) := lit(str("delete_record")).
$Intent.name(EraseSubject(Subject, ResumeObject, ResumeAfter, HeldObjects, AddressedInvitations)) := lit(str("erase_subject")).
$Intent.name(WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) := lit(str("write_setting")).
$Intent.name(InvokeOperation(Operation, Inputs, IdempotencyKey)) := lit(str("invoke_operation")).
$Intent.name(PostLedger(Postings)) := lit(str("post_ledger")).
$Intent.name(PostLedgerTransaction(Transaction)) := lit(str("post_ledger_transaction")).
$Intent.name(ExpireLedger(Unit, Cutoff)) := lit(str("expire_ledger")).
$Intent.name(ExpireRecords(Object, Ids)) := lit(str("expire_records")).
$Intent.name(RefreshComputed(Object, After)) := lit(str("refresh_computed")).
$Intent.name(FileHold(Change, Approver, OnBehalfOf)) := lit(str("file_hold")).
$Intent.name(DecideHold(Hold, Decision, ReadRevision, Reason)) := lit(str("decide_hold")).
$Intent.name(RevokeScopedRole(Principal, Role, Object)) := lit(str("revoke_scoped_role")).
note $Intent.name :: doc("rust crates/kernel/src/intent.rs:17-47 intent::Intent::name [rules: dyn-trait-as-record]").

def $Intent.as_intent_ext :: arrow(adt(strata.types.Intent, []), [], adt(strata.kernel.intent.IntentExt, [])).
$Intent.as_intent_ext(S) := con(strata.kernel.intent.IntentExt, [], 'IntentExt', [fn(_, U, unit, [], str, app(ref(strata.kernel.intent.Intent.name), S))]).
note $Intent.as_intent_ext :: doc("rule dyn-trait-as-record: the impl of strata.kernel.intent.IntentExt for Intent as the record of its methods").

