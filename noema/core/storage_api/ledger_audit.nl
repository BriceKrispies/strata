module strata.storage_api.ledger_audit.

type $Header :: Header(operation: str, key: option(str), acted_for: option(str)).
note $Header :: doc("rust crates/storage-api/src/ledger_audit.rs:34 ledger_audit::Header -- The header of a transaction as the intent that made it states it: the operation, the idempotency key and the principal acted for.").

def $EXPIRY :: arrow(unit, [], str).
$EXPIRY(Unit) := lit(str("ledger.expiry")).
note $EXPIRY :: doc("rust crates/storage-api/src/ledger_audit.rs:28-28 ledger_audit::EXPIRY [rules: const-as-unit-arrow] -- The `event` of the expiry of credit.").

def $KIND :: arrow(unit, [], str).
$KIND(Unit) := lit(str("audit")).
note $KIND :: doc("rust crates/storage-api/src/ledger_audit.rs:22-22 ledger_audit::KIND [rules: const-as-unit-arrow] -- The audit `kind` of a ledger line.").

def $POSTING :: arrow(unit, [], str).
$POSTING(Unit) := lit(str("ledger.posting")).
note $POSTING :: doc("rust crates/storage-api/src/ledger_audit.rs:24-24 ledger_audit::POSTING [rules: const-as-unit-arrow] -- The `event` of a posting.").

def $REVERSAL :: arrow(unit, [], str).
$REVERSAL(Unit) := lit(str("ledger.reversal")).
note $REVERSAL :: doc("rust crates/storage-api/src/ledger_audit.rs:26-26 ledger_audit::REVERSAL [rules: const-as-unit-arrow] -- The `event` of a reversal.").

def $VERIFICATION :: arrow(unit, [], str).
$VERIFICATION(Unit) := lit(str("ledger.verification")).
note $VERIFICATION :: doc("rust crates/storage-api/src/ledger_audit.rs:30-30 ledger_audit::VERIFICATION [rules: const-as-unit-arrow] -- The `event` of a verification of a journal (LDG-2928).").

def $anchors :: arrow(array(adt(strata.storage_api.AuditEntry, [])), [], map(str, tuple(u64, str))).
$anchors(Lines) := hole(map(str, tuple(u64, str)), "crates/storage-api/src/ledger_audit.rs:152").
note $anchors :: doc("rust crates/storage-api/src/ledger_audit.rs:152-181 ledger_audit::anchors [rules: iterator-as-array, loop-as-recursion] [loops: L156 for carries found: map(str, tuple(u64, str)); exits exhausted, continue | L166 for (nested 1) carries found: map(str, tuple(u64, str)); exits exhausted, continue] -- The newest anchor of each account the lines name: the number and hash of its last entry at the newest commit that changed it. `lines` are in the order they were written.").

def $header_of :: arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.storage_api.ledger_audit.Header, []))).
$header_of(CreateTenant(Name, Owner), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 CreateTenant").
$header_of(ChangeSchema(Changes, ExpectedVersion, Existing), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 ChangeSchema").
$header_of(AssignRole(Principal, Role), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 AssignRole").
$header_of(AssignScopedRole(Principal, Role, Object, Scope), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 AssignScopedRole").
$header_of(RevokeRole(Principal, Role), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 RevokeRole").
$header_of(DefineTeam(Team, Label), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 DefineTeam").
$header_of(AssignTeamRole(Team, Role), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 AssignTeamRole").
$header_of(RevokeTeamRole(Team, Role), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 RevokeTeamRole").
$header_of(AddTeamMember(Team, Principal), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 AddTeamMember").
$header_of(RemoveTeamMember(Team, Principal), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 RemoveTeamMember").
$header_of(CreateInvitation(Invitation, Address, Roles), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 CreateInvitation").
$header_of(RedeemInvitation(Invitation), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 RedeemInvitation").
$header_of(RevokeInvitation(Invitation), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 RevokeInvitation").
$header_of(CreateRecord(Object, Fields), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 CreateRecord").
$header_of(UpdateRecord(Object, Id, Fields, ExpectedVersion), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 UpdateRecord").
$header_of(DeleteRecord(Object, Id, ExpectedVersion), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 DeleteRecord").
$header_of(EraseSubject(Subject, ResumeObject, ResumeAfter, HeldObjects, AddressedInvitations), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 EraseSubject").
$header_of(WriteSetting(Setting, Level, Team, Value, ExpectedRevision), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 WriteSetting").
$header_of(InvokeOperation(Operation, Inputs, IdempotencyKey), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:51 InvokeOperation").
$header_of(PostLedger(Postings), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 PostLedger").
$header_of(PostLedgerTransaction(Transaction), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:42 PostLedgerTransaction").
$header_of(ExpireLedger(Unit, Cutoff), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 ExpireLedger").
$header_of(ExpireRecords(Object, Ids), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 ExpireRecords").
$header_of(RefreshComputed(Object, After), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 RefreshComputed").
$header_of(FileHold(Change, Approver, OnBehalfOf), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 FileHold").
$header_of(DecideHold(Hold, Decision, ReadRevision, Reason), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 DecideHold").
$header_of(RevokeScopedRole(Principal, Role, Object), Ctx) := hole(adt(strata.storage_api.ledger_audit.Header, []), "crates/storage-api/src/ledger_audit.rs:56 RevokeScopedRole").
note $header_of :: doc("rust crates/storage-api/src/ledger_audit.rs:40-62 ledger_audit::header_of").

def $lines :: arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.StateDelta, []), [], array(adt(strata.storage_api.AuditEntry, []))))).
$lines(Intent, Ctx, Delta) := hole(array(adt(strata.storage_api.AuditEntry, [])), "crates/storage-api/src/ledger_audit.rs:65").
note $lines :: doc("rust crates/storage-api/src/ledger_audit.rs:65-148 ledger_audit::lines [rules: loop-as-recursion] [loops: L79 for carries groups: array(tuple(option(str), array(adt(strata.types.LedgerEntry, [])))); exits exhausted | L105 for carries heads: map(str, tuple(u64, str)); exits exhausted] -- The audit lines of the ledger entries a delta appends, in the order of their first entry.").

def $verification_line :: arrow(adt(strata.types.Context, []), [], arrow(str, [], arrow(u64, [], arrow(u64, [], arrow(option(tuple(str, u64, str)), [], adt(strata.storage_api.AuditEntry, [])))))).
$verification_line(Ctx, Scope, Accounts, Entries, FirstBreak) := hole(adt(strata.storage_api.AuditEntry, []), "crates/storage-api/src/ledger_audit.rs:184").
note $verification_line :: doc("rust crates/storage-api/src/ledger_audit.rs:184-215 ledger_audit::verification_line -- The line that records a verification of a journal and its result (LDG-2928).").

