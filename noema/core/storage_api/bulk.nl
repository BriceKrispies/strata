module strata.storage_api.bulk.

type $BulkSource :: BulkSource(total: arrow(unit, [], u64), items: arrow(u64, [], arrow(u32, [], array(adt(strata.types.Intent, []))))).
note $BulkSource :: doc("rust crates/storage-api/src/bulk.rs:46 bulk::BulkSource -- The intents of a job, by batch: deterministic, so a resumed job sees the same batches.").
type $RecordIndexes :: RecordIndexes().
note $RecordIndexes :: doc("rust crates/storage-api/src/bulk.rs:90 bulk::RecordIndexes -- The record index of a type: equality, range and pair pages.").
type $Summaries :: Summaries().
note $Summaries :: doc("rust crates/storage-api/src/bulk.rs:119 bulk::Summaries -- The maintained summaries over a type (D-8707). Every batch's commits carry their summary changes, and summary deltas commute, so a job withdraws nothing; the rebuild step recounts each ready summary over the type from every record and refuses the job's end on a difference.").
type $Phase :: Withdrawing() | Batches() | Rebuilding() | Done() | Failed(batch: u64, reason: str).
derive $Phase :: [eq].
note $Phase :: doc("rust crates/storage-api/src/bulk.rs:183 bulk::Phase -- Where a job is.").
type $Progress :: Progress(job: str, spec: adt(strata.kernel.bulk.BatchSpec, []), total: u64, phase: adt(strata.storage_api.bulk.Phase, []), next_batch: u64, done: u64, withdrawn: array(str), rebuilt: array(str), skipped: u64).
derive $Progress :: [eq].
note $Progress :: doc("rust crates/storage-api/src/bulk.rs:197 bulk::Progress -- The progress record of a job.").
type $Point :: Withdrawn() | BeforeCommit(u64) | AfterCommit(u64) | Rebuilt(int) | Failed().
derive $Point :: [eq].
note $Point :: doc("rust crates/storage-api/src/bulk.rs:221 bulk::Point -- The points a test may stop a job at, to stand for a crash there.").
type $BulkError :: Store(adt(strata.storage_api.StoreError, [])) | Refused(batch: u64, error: adt(strata.types.DomainError, [])) | Invalid(str) | Stopped(adt(strata.storage_api.bulk.Point, [])).
note $BulkError :: doc("rust crates/storage-api/src/bulk.rs:236 bulk::BulkError -- Why a job did not finish.").
type $BatchOutcome :: Committed() | Found() | Refused(adt(strata.types.DomainError, [])).
note $BatchOutcome :: doc("rust crates/storage-api/src/bulk.rs:560 bulk::BatchOutcome").

def $BATCH_KEY_RETENTION_MS :: arrow(unit, [], i64).
$BATCH_KEY_RETENTION_MS(Unit) := lit(i64(2592000000)).
note $BATCH_KEY_RETENTION_MS :: doc("rust crates/storage-api/src/bulk.rs:40-40 bulk::BATCH_KEY_RETENTION_MS [rules: const-as-unit-arrow] -- How long a batch's idempotency key is kept: long enough for any resume to find it.").

def $BulkError.display.fmt :: arrow(adt(strata.storage_api.bulk.BulkError, []), [], str).
$BulkError.display.fmt(Self_) := case(Self_, [[E] => app(ref(strata.storage_api.StoreError.display.fmt), E), [B, E] => prim(strAppend, [lit(str("batch ")), prim(strAppend, [prim(strOfInt, [prim(u64ToInt, [B])]), prim(strAppend, [lit(str(" refused: ")), app(ref(strata.kernel.intent.DomainError.describe), E)])])]), [W] => W, [P] => prim(strAppend, [lit(str("stopped at ")), app(ref(strata.storage_api.debug.bulk.Point), P)])]).
note $BulkError.display.fmt :: doc("rust crates/storage-api/src/bulk.rs:256-265 bulk::BulkError::fmt [rules: display-as-str]").

def $BulkError.from_store_error.from :: arrow(adt(strata.storage_api.StoreError, []), [], adt(strata.storage_api.bulk.BulkError, [])).
$BulkError.from_store_error.from(Error) := con(strata.storage_api.bulk.BulkError, [], 'Store', [Error]).
note $BulkError.from_store_error.from :: doc("rust crates/storage-api/src/bulk.rs:250-252 bulk::BulkError::from [rules: std-trait-as-functions]").

def $MAX_ATTEMPTS :: arrow(unit, [], u32).
$MAX_ATTEMPTS(Unit) := lit(u32(16)).
note $MAX_ATTEMPTS :: doc("rust crates/storage-api/src/bulk.rs:43-43 bulk::MAX_ATTEMPTS [rules: const-as-unit-arrow] -- The most times a batch is decided again after a lost race or a need it lacked.").

def $PROGRESS_KIND :: arrow(unit, [], str).
$PROGRESS_KIND(Unit) := lit(str("bulk-job")).
note $PROGRESS_KIND :: doc("rust crates/storage-api/src/bulk.rs:37-37 bulk::PROGRESS_KIND [rules: const-as-unit-arrow] -- The document kind of a job's progress record.").

def $Progress.batches :: arrow(adt(strata.storage_api.bulk.Progress, []), [], u64).
$Progress.batches(Self) := case(Self, [[_, Spec, Total, _, _, _, _, _, _] => (Bd is case(Spec, [[_, _, B] => B]), (prim(iCmp(eq, u32), [Bd, lit(u32(0))]) -> fail(u64, "attempt to divide by zero") ; (B64 is prim(iConv(u32, u64), [Bd]), D is prim(iBin(div, u64), [Total, B64]), R is prim(iBin(rem, u64), [Total, B64]), (prim(iCmp(gt, u64), [R, lit(u64(0))]) -> prim(iBin(add, u64), [D, lit(u64(1))]) ; D))))]).
note $Progress.batches :: doc("rust crates/storage-api/src/bulk.rs:214-216 bulk::Progress::batches").

def $RECOUNT_PAGE :: arrow(unit, [], u32).
$RECOUNT_PAGE(Unit) := lit(u32(5000)).
note $RECOUNT_PAGE :: doc("rust crates/storage-api/src/bulk.rs:122-122 bulk::RECOUNT_PAGE [rules: const-as-unit-arrow] -- The records one recount page reads.").

def $Vec.items :: arrow(array(adt(strata.types.Intent, [])), [], arrow(u64, [], arrow(u32, [], array(adt(strata.types.Intent, []))))).
$Vec.items(Self, Start, Count) := (StartI is prim(u64ToInt, [Start]), CountI is prim(iToInt(u32), [Count]), Len is prim(arrLen(adt(strata.types.Intent, [])), [Self]), Sx is (prim(intLt, [StartI, Len]) -> StartI ; Len), Rem is prim(intSub, [Len, Sx]), Take is (prim(intLt, [CountI, Rem]) -> CountI ; Rem), prim(arrSlice(adt(strata.types.Intent, [])), [Self, Sx, Take])).
note $Vec.items :: doc("rust crates/storage-api/src/bulk.rs:59-65 bulk::Vec::items [rules: dyn-trait-as-record]").

def $Vec.total :: arrow(array(adt(strata.types.Intent, [])), [], u64).
$Vec.total(Self) := prim(u64OfInt, [prim(arrLen(adt(strata.types.Intent, [])), [Self])]).
note $Vec.total :: doc("rust crates/storage-api/src/bulk.rs:55-57 bulk::Vec::total [rules: dyn-trait-as-record]").

def $batch_key :: arrow(str, [], arrow(u64, [], str)).
$batch_key(Id, N) := prim(strAppend, [lit(str("bulk:")), prim(strAppend, [Id, prim(strAppend, [lit(str(":")), prim(strOfInt, [prim(u64ToInt, [N])])])])]).
note $batch_key :: doc("rust crates/storage-api/src/bulk.rs:282-284 bulk::batch_key -- The idempotency key of batch `n` of job `id`.").

def $commits_of :: arrow(array(adt(strata.types.Intent, [])), [], arrow(adt(strata.types.Context, []), [], arrow(array(adt(strata.types.TransitionResult, [])), [], arrow(adt(strata.storage_api.generation.Generation, []), [], arrow(str, [], arrow(str, [], array(adt(strata.storage_api.Commit, [])))))))).
$commits_of(Items, Ctx, Transitions, Generation, Scope, Key) := (LI is prim(arrLen(adt(strata.types.Intent, [])), [Items]), LT is prim(arrLen(adt(strata.types.TransitionResult, [])), [Transitions]), N is (prim(intLt, [LI, LT]) -> LI ; LT), Folded is prim(arrFold(int, adt(std.Tuple2, [adt(strata.storage_api.generation.Generation, []), array(adt(strata.storage_api.Commit, []))])), [app(app(ref(std.array.range), lit(int(0))), N), con(std.Tuple2, [adt(strata.storage_api.generation.Generation, []), array(adt(strata.storage_api.Commit, []))], 'Mk', [Generation, prim(arrEmpty(adt(strata.storage_api.Commit, [])), [])]), fn(_, Acc, adt(std.Tuple2, [adt(strata.storage_api.generation.Generation, []), array(adt(strata.storage_api.Commit, []))]), [], arrow(int, [], adt(std.Tuple2, [adt(strata.storage_api.generation.Generation, []), array(adt(strata.storage_api.Commit, []))])), fn(_, I, int, [], adt(std.Tuple2, [adt(strata.storage_api.generation.Generation, []), array(adt(strata.storage_api.Commit, []))]), case(Acc, [[Exp, Cs] => (It is prim(arrGet(adt(strata.types.Intent, [])), [Items, I]), Tr is prim(arrGet(adt(strata.types.TransitionResult, [])), [Transitions, I]), C is app(app(app(app(ref(strata.storage_api.Commit.of), It), Ctx), Tr), con(std.Option, [adt(strata.storage_api.generation.Generation, [])], 'Some', [Exp])), con(std.Tuple2, [adt(strata.storage_api.generation.Generation, []), array(adt(strata.storage_api.Commit, []))], 'Mk', [app(ref(strata.storage_api.generation.Generation.raised), Exp), prim(arrPush(adt(strata.storage_api.Commit, [])), [Cs, C])]))])))]), case(Folded, [[_, Cs] => (prim(intLt, [lit(int(0)), N]) -> (LastIx is prim(intSub, [N, lit(int(1))]), LastC is prim(arrGet(adt(strata.storage_api.Commit, [])), [Cs, LastIx]), Dec is prim(arrGet(adt(strata.types.TransitionResult, [])), [Transitions, prim(intSub, [LT, lit(int(1))])]), Rq is app(ref(strata.kernel.canon.hash_of), app(app(ref(strata.kernel.json.array, [adt(strata.types.Intent, [])]), ref(strata.kernel.json.types.Intent)), Items)), IE is con(strata.storage_api.IdempotencyEntry, [], 'IdempotencyEntry', [Scope, Key, Rq, case(Ctx, [[_, _, _, Now, _, _, _, _, _, _] => Now]), app(ref(strata.storage_api.bulk.BATCH_KEY_RETENTION_MS), lit(unit)), case(Dec, [[DD, _, _, _, Out] => con(strata.types.TransitionResult, [], 'TransitionResult', [case(DD, [[T, B, Nw, Nr, Es, _] => con(strata.types.StateDelta, [], 'StateDelta', [T, B, Nw, Nr, Es, prim(arrEmpty(adt(strata.types.DeltaOp, [])), [])])]), prim(arrEmpty(adt(strata.types.DomainEvent, [])), []), prim(arrEmpty(adt(strata.types.Effect, [])), []), prim(arrEmpty(adt(strata.types.Check, [])), []), Out])])]), NewLast is case(LastC, [[D0, Ev, J, Rs, _, Jb, Ex, Au, Eg] => con(strata.storage_api.Commit, [], 'Commit', [D0, Ev, J, Rs, con(std.Option, [adt(strata.storage_api.IdempotencyEntry, [])], 'Some', [IE]), Jb, Ex, Au, Eg])]), prim(arrPush(adt(strata.storage_api.Commit, [])), [prim(arrSlice(adt(strata.storage_api.Commit, [])), [Cs, lit(int(0)), LastIx]), NewLast])) ; Cs)])).
note $commits_of :: doc("rust crates/storage-api/src/bulk.rs:568-606 bulk::commits_of -- The commits of a decided batch: one per intent, each naming the generation the one before it leaves, the last one recording the batch's key.").

def $job_scope :: arrow(str, [], str).
$job_scope(Id) := prim(strAppend, [lit(str("bulk-job:")), Id]).
note $job_scope :: doc("rust crates/storage-api/src/bulk.rs:288-290 bulk::job_scope -- The scope a job's batch keys are recorded in: the job's, not the principal's, so a job resumed by another principal finds its committed batches (SCL-040). No principal scope starts so.").

def $Vec.as_bulk_source :: arrow(array(adt(strata.types.Intent, [])), [], adt(strata.storage_api.bulk.BulkSource, [])).
$Vec.as_bulk_source(S) := con(strata.storage_api.bulk.BulkSource, [], 'BulkSource', [fn(_, U, unit, [], u64, app(ref(strata.storage_api.bulk.Vec.total), S)), app(ref(strata.storage_api.bulk.Vec.items), S)]).
note $Vec.as_bulk_source :: doc("rule dyn-trait-as-record: the impl of strata.storage_api.bulk.BulkSource for Vec as the record of its methods").

