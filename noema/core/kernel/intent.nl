module strata.kernel.intent.

def $Check.fail :: arrow(str, [], arrow(str, [], adt(strata.types.Check, []))).
$Check.fail(Rule, Detail) := hole(adt(strata.types.Check, []), "crates/kernel/src/intent.rs:68").
note $Check.fail :: doc("rust crates/kernel/src/intent.rs:68-74 intent::Check::fail [rules: extension-trait-as-functions, into-string-as-str]").

def $Check.pass :: arrow(str, [], arrow(str, [], adt(strata.types.Check, []))).
$Check.pass(Rule, Detail) := hole(adt(strata.types.Check, []), "crates/kernel/src/intent.rs:60").
note $Check.pass :: doc("rust crates/kernel/src/intent.rs:60-66 intent::Check::pass [rules: extension-trait-as-functions, into-string-as-str]").

def $DomainError.describe :: arrow(adt(strata.types.DomainError, []), [], str).
$DomainError.describe(Self) := hole(str, "crates/kernel/src/intent.rs:102").
note $DomainError.describe :: doc("rust crates/kernel/src/intent.rs:102-104 intent::DomainError::describe [rules: extension-trait-as-functions]").

def $DomainError.new :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], adt(strata.types.DomainError, []))).
$DomainError.new(Kind, Message) := con(strata.types.DomainError, [], 'DomainError', [Kind, Message, prim(arrEmpty(adt(strata.types.Check, [])), []), con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]).
note $DomainError.new :: doc("rust crates/kernel/src/intent.rs:88-95 intent::DomainError::new [rules: extension-trait-as-functions, into-string-as-str]").

def $DomainError.with :: arrow(adt(strata.types.DomainError, []), [], arrow(array(adt(strata.types.Check, [])), [], adt(strata.types.DomainError, []))).
$DomainError.with(Self, Evidence) := case(Self, [[K, M, _, Mi] => con(strata.types.DomainError, [], 'DomainError', [K, M, Evidence, Mi])]).
note $DomainError.with :: doc("rust crates/kernel/src/intent.rs:97-100 intent::DomainError::with [rules: extension-trait-as-functions]").

def $Intent.name :: arrow(adt(strata.types.Intent, []), [], str).
$Intent.name(CreateTenant(Name, Owner)) := hole(str, "crates/kernel/src/intent.rs:19 CreateTenant").
$Intent.name(ChangeSchema(Changes, ExpectedVersion, Existing)) := hole(str, "crates/kernel/src/intent.rs:20 ChangeSchema").
$Intent.name(AssignRole(Principal, Role)) := hole(str, "crates/kernel/src/intent.rs:21 AssignRole").
$Intent.name(AssignScopedRole(Principal, Role, Object, Scope)) := hole(str, "crates/kernel/src/intent.rs:22 AssignScopedRole").
$Intent.name(RevokeRole(Principal, Role)) := hole(str, "crates/kernel/src/intent.rs:24 RevokeRole").
$Intent.name(DefineTeam(Team, Label)) := hole(str, "crates/kernel/src/intent.rs:25 DefineTeam").
$Intent.name(AssignTeamRole(Team, Role)) := hole(str, "crates/kernel/src/intent.rs:26 AssignTeamRole").
$Intent.name(RevokeTeamRole(Team, Role)) := hole(str, "crates/kernel/src/intent.rs:27 RevokeTeamRole").
$Intent.name(AddTeamMember(Team, Principal)) := hole(str, "crates/kernel/src/intent.rs:28 AddTeamMember").
$Intent.name(RemoveTeamMember(Team, Principal)) := hole(str, "crates/kernel/src/intent.rs:29 RemoveTeamMember").
$Intent.name(CreateInvitation(Invitation, Address, Roles)) := hole(str, "crates/kernel/src/intent.rs:30 CreateInvitation").
$Intent.name(RedeemInvitation(Invitation)) := hole(str, "crates/kernel/src/intent.rs:31 RedeemInvitation").
$Intent.name(RevokeInvitation(Invitation)) := hole(str, "crates/kernel/src/intent.rs:32 RevokeInvitation").
$Intent.name(CreateRecord(Object, Fields)) := hole(str, "crates/kernel/src/intent.rs:33 CreateRecord").
$Intent.name(UpdateRecord(Object, Id, Fields, ExpectedVersion)) := hole(str, "crates/kernel/src/intent.rs:34 UpdateRecord").
$Intent.name(DeleteRecord(Object, Id, ExpectedVersion)) := hole(str, "crates/kernel/src/intent.rs:35 DeleteRecord").
$Intent.name(EraseSubject(Subject, ResumeObject, ResumeAfter, HeldObjects, AddressedInvitations)) := hole(str, "crates/kernel/src/intent.rs:36 EraseSubject").
$Intent.name(WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) := hole(str, "crates/kernel/src/intent.rs:39 WriteSetting").
$Intent.name(InvokeOperation(Operation, Inputs, IdempotencyKey)) := hole(str, "crates/kernel/src/intent.rs:40 InvokeOperation").
$Intent.name(PostLedger(Postings)) := hole(str, "crates/kernel/src/intent.rs:41 PostLedger").
$Intent.name(PostLedgerTransaction(Transaction)) := hole(str, "crates/kernel/src/intent.rs:42 PostLedgerTransaction").
$Intent.name(ExpireLedger(Unit, Cutoff)) := hole(str, "crates/kernel/src/intent.rs:43 ExpireLedger").
$Intent.name(ExpireRecords(Object, Ids)) := hole(str, "crates/kernel/src/intent.rs:37 ExpireRecords").
$Intent.name(RefreshComputed(Object, After)) := hole(str, "crates/kernel/src/intent.rs:38 RefreshComputed").
$Intent.name(FileHold(Change, Approver, OnBehalfOf)) := hole(str, "crates/kernel/src/intent.rs:44 FileHold").
$Intent.name(DecideHold(Hold, Decision, ReadRevision, Reason)) := hole(str, "crates/kernel/src/intent.rs:45 DecideHold").
$Intent.name(RevokeScopedRole(Principal, Role, Object)) := hole(str, "crates/kernel/src/intent.rs:23 RevokeScopedRole").
note $Intent.name :: doc("rust crates/kernel/src/intent.rs:17-47 intent::Intent::name [rules: extension-trait-as-functions]").

