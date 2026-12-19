module strata.storage_api.segments.

type $SegmentCommit :: SegmentCommit(tenant: adt(strata.types.TenantId, []), revision: adt(strata.types.StateRevision, []), write: adt(strata.kernel.segments.SegmentWrite, []), work: adt(strata.storage_api.jobs.WorkerWrites, []), now: adt(strata.types.Timestamp, [])).
derive $SegmentCommit :: [eq].
note $SegmentCommit :: doc("rust crates/storage-api/src/segments.rs:36 segments::SegmentCommit -- A segment write that no transition carries, applied while the tenant is at `revision`.").
type $ChangeDecision :: ChangeDecision(write: adt(strata.kernel.segments.SegmentWrite, []), failures: array(adt(strata.types.Check, []))).
derive $ChangeDecision :: [eq].
note $ChangeDecision :: doc("rust crates/storage-api/src/segments.rs:59 segments::ChangeDecision -- What [`decide_change`] decided for a transition.").
type $DefineOutcome :: DefineOutcome(segment: adt(strata.kernel.segments.Segment, []), batches: u32).
derive $DefineOutcome :: [eq].
note $DefineOutcome :: doc("rust crates/storage-api/src/segments.rs:253 segments::DefineOutcome -- What a definition did (CT-290).").
type $BatchOutcome :: BatchOutcome(written: int, next: option(adt(strata.kernel.segments.Batch, []))).
derive $BatchOutcome :: [eq].
note $BatchOutcome :: doc("rust crates/storage-api/src/segments.rs:296 segments::BatchOutcome -- What one batch did.").

def $MAX_RETRIES :: arrow(unit, [], int).
$MAX_RETRIES(Unit) := lit(int(8)).
note $MAX_RETRIES :: doc("rust crates/storage-api/src/segments.rs:54-54 segments::MAX_RETRIES [rules: const-as-unit-arrow, usize-as-int] -- How often a segment write is decided again after losing a race, and how many rounds a decision may spend loading the records it names.").

def $MAX_ROUNDS :: arrow(unit, [], int).
$MAX_ROUNDS(Unit) := lit(int(4)).
note $MAX_ROUNDS :: doc("rust crates/storage-api/src/segments.rs:55-55 segments::MAX_ROUNDS [rules: const-as-unit-arrow, usize-as-int]").

def $by_principal :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(array(adt(strata.kernel.segments.Membership, [])), [], array(adt(strata.types.StateNeed, [])))).
$by_principal(Segment, People) := prim(arrMap(adt(strata.kernel.segments.Membership, []), adt(strata.types.StateNeed, [])), [People, fn(_, M, adt(strata.kernel.segments.Membership, []), [], adt(strata.types.StateNeed, []), case(Segment, [[_, _, Sub, _, _, _, _, _, _, PF, _, _, _, _] => case(M, [[_, Person, _, _] => con(strata.types.StateNeed, [], 'ByField', [Sub, PF, con(strata.types.Value, [], 'Str', [case(Person, [[PS] => PS])])])])]))]).
note $by_principal :: doc("rust crates/storage-api/src/segments.rs:548-557 segments::by_principal").

def $conflict :: arrow(option(adt(strata.types.StateRevision, [])), [], arrow(option(adt(strata.types.StateRevision, [])), [], adt(strata.storage_api.ExecuteError, []))).
$conflict(Found, Expected) := con(strata.storage_api.ExecuteError, [], 'Store', [con(strata.storage_api.StoreError, [], 'Conflict', [Expected, Found, con(std.Option, [adt(strata.storage_api.generation.Generation, [])], 'None', [])])]).
note $conflict :: doc("rust crates/storage-api/src/segments.rs:69-75 segments::conflict").

def $domain :: arrow(adt(strata.types.DomainError, []), [], adt(strata.storage_api.ExecuteError, [])).
$domain(Error) := con(strata.storage_api.ExecuteError, [], 'Domain', [Error]).
note $domain :: doc("rust crates/storage-api/src/segments.rs:65-67 segments::domain").

def $find :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.types.SegmentId, []), [], adt(strata.types.Result, [adt(strata.kernel.segments.Segment, []), adt(strata.storage_api.ExecuteError, [])]))).
$find(Catalog, Id) := (Found is prim(arrFold(adt(strata.kernel.segments.Segment, []), option(adt(strata.kernel.segments.Segment, []))), [Catalog, con(std.Option, [adt(strata.kernel.segments.Segment, [])], 'None', []), fn(_, Acc, option(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.kernel.segments.Segment, []), [], option(adt(strata.kernel.segments.Segment, []))), fn(_, Sg, adt(strata.kernel.segments.Segment, []), [], option(adt(strata.kernel.segments.Segment, [])), case(Acc, [[] => case(Sg, [[Sid, _, _, _, _, _, _, _, _, _, _, _, _, _] => ( app(app(eq(adt(strata.types.SegmentId, [])), Sid), Id) -> con(std.Option, [adt(strata.kernel.segments.Segment, [])], 'Some', [Sg]) ; con(std.Option, [adt(strata.kernel.segments.Segment, [])], 'None', []) )]), [_] => Acc])))]), case(Found, [[] => con(strata.types.Result, [adt(strata.kernel.segments.Segment, []), adt(strata.storage_api.ExecuteError, [])], 'Err', [con(strata.storage_api.ExecuteError, [], 'Domain', [app(app(ref(strata.kernel.intent.DomainError.new), con(strata.types.ErrorKind, [], 'UnknownRecord', [])), prim(strAppend, [lit(str("no segment ")), case(Id, [[U] => case(U, [[Sx] => Sx])])]))])]), [Fs] => con(strata.types.Result, [adt(strata.kernel.segments.Segment, []), adt(strata.storage_api.ExecuteError, [])], 'Ok', [Fs])])).
note $find :: doc("rust crates/storage-api/src/segments.rs:539-546 segments::find").

def $schema_after :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.TransitionResult, []), [], adt(strata.types.TenantSchema, []))).
$schema_after(Header, Transition) := case(Transition, [[Delta, _, _, _, _] => case(Delta, [[_, _, _, _, _, Ops] => (Last is prim(arrFold(adt(strata.types.DeltaOp, []), option(adt(strata.types.TenantSchema, []))), [Ops, con(std.Option, [adt(strata.types.TenantSchema, [])], 'None', []), fn(_, Acc, option(adt(strata.types.TenantSchema, [])), [], arrow(adt(strata.types.DeltaOp, []), [], option(adt(strata.types.TenantSchema, []))), fn(_, Op, adt(strata.types.DeltaOp, []), [], option(adt(strata.types.TenantSchema, [])), case(Op, [[_] => Acc, [Sch] => con(std.Option, [adt(strata.types.TenantSchema, [])], 'Some', [Sch]), [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_, _, _] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc])))]), case(Last, [[] => case(Header, [[_, _, _, _, _, Hs, _, _, _, _, _] => Hs]), [Fo] => Fo]))])]).
note $schema_after :: doc("rust crates/storage-api/src/segments.rs:78-89 segments::schema_after -- The schema a transition leaves.").

def $write_conflict :: arrow(unit, [], adt(strata.storage_api.StoreError, [])).
$write_conflict(Unit) := con(strata.storage_api.StoreError, [], 'Conflict', [con(std.Option, [adt(strata.types.StateRevision, [])], 'None', []), con(std.Option, [adt(strata.types.StateRevision, [])], 'None', []), con(std.Option, [adt(strata.storage_api.generation.Generation, [])], 'None', [])]).
note $write_conflict :: doc("rust crates/storage-api/src/segments.rs:722-728 segments::write_conflict -- The conflict a store answers when a segment write no longer rests on what it holds. A conflict carries no revisions here (the tenant did not move); the caller decides again.").

