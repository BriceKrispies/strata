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
$BulkError.display.fmt(Self_) := hole(str, "crates/storage-api/src/bulk.rs:256").
note $BulkError.display.fmt :: doc("rust crates/storage-api/src/bulk.rs:256-265 bulk::BulkError::fmt [rules: display-as-str]").

def $BulkError.from_store_error.from :: arrow(adt(strata.storage_api.StoreError, []), [], adt(strata.storage_api.bulk.BulkError, [])).
$BulkError.from_store_error.from(Error) := hole(adt(strata.storage_api.bulk.BulkError, []), "crates/storage-api/src/bulk.rs:250").
note $BulkError.from_store_error.from :: doc("rust crates/storage-api/src/bulk.rs:250-252 bulk::BulkError::from [rules: std-trait-as-functions]").

def $MAX_ATTEMPTS :: arrow(unit, [], u32).
$MAX_ATTEMPTS(Unit) := lit(u32(16)).
note $MAX_ATTEMPTS :: doc("rust crates/storage-api/src/bulk.rs:43-43 bulk::MAX_ATTEMPTS [rules: const-as-unit-arrow] -- The most times a batch is decided again after a lost race or a need it lacked.").

def $PROGRESS_KIND :: arrow(unit, [], str).
$PROGRESS_KIND(Unit) := lit(str("bulk-job")).
note $PROGRESS_KIND :: doc("rust crates/storage-api/src/bulk.rs:37-37 bulk::PROGRESS_KIND [rules: const-as-unit-arrow] -- The document kind of a job's progress record.").

def $Progress.batches :: arrow(adt(strata.storage_api.bulk.Progress, []), [], u64).
$Progress.batches(Self) := hole(u64, "crates/storage-api/src/bulk.rs:214").
note $Progress.batches :: doc("rust crates/storage-api/src/bulk.rs:214-216 bulk::Progress::batches").

def $RECOUNT_PAGE :: arrow(unit, [], u32).
$RECOUNT_PAGE(Unit) := lit(u32(5000)).
note $RECOUNT_PAGE :: doc("rust crates/storage-api/src/bulk.rs:122-122 bulk::RECOUNT_PAGE [rules: const-as-unit-arrow] -- The records one recount page reads.").

def $Vec.items :: arrow(array(adt(strata.types.Intent, [])), [], arrow(u64, [], arrow(u32, [], array(adt(strata.types.Intent, []))))).
$Vec.items(Self, Start, Count) := hole(array(adt(strata.types.Intent, [])), "crates/storage-api/src/bulk.rs:59").
note $Vec.items :: doc("rust crates/storage-api/src/bulk.rs:59-65 bulk::Vec::items [rules: dyn-trait-as-record]").

def $Vec.total :: arrow(array(adt(strata.types.Intent, [])), [], u64).
$Vec.total(Self) := hole(u64, "crates/storage-api/src/bulk.rs:55").
note $Vec.total :: doc("rust crates/storage-api/src/bulk.rs:55-57 bulk::Vec::total [rules: dyn-trait-as-record]").

def $batch_key :: arrow(str, [], arrow(u64, [], str)).
$batch_key(Id, N) := hole(str, "crates/storage-api/src/bulk.rs:282").
note $batch_key :: doc("rust crates/storage-api/src/bulk.rs:282-284 bulk::batch_key -- The idempotency key of batch `n` of job `id`.").

def $commits_of :: arrow(array(adt(strata.types.Intent, [])), [], arrow(adt(strata.types.Context, []), [], arrow(array(adt(strata.types.TransitionResult, [])), [], arrow(adt(strata.storage_api.generation.Generation, []), [], arrow(str, [], arrow(str, [], array(adt(strata.storage_api.Commit, [])))))))).
$commits_of(Items, Ctx, Transitions, Generation, Scope, Key) := hole(array(adt(strata.storage_api.Commit, [])), "crates/storage-api/src/bulk.rs:568").
note $commits_of :: doc("rust crates/storage-api/src/bulk.rs:568-606 bulk::commits_of -- The commits of a decided batch: one per intent, each naming the generation the one before it leaves, the last one recording the batch's key.").

def $job_scope :: arrow(str, [], str).
$job_scope(Id) := hole(str, "crates/storage-api/src/bulk.rs:288").
note $job_scope :: doc("rust crates/storage-api/src/bulk.rs:288-290 bulk::job_scope -- The scope a job's batch keys are recorded in: the job's, not the principal's, so a job resumed by another principal finds its committed batches (SCL-040). No principal scope starts so.").

def $Vec.as_bulk_source :: arrow(array(adt(strata.types.Intent, [])), [], adt(strata.storage_api.bulk.BulkSource, [])).
$Vec.as_bulk_source(S) := con(strata.storage_api.bulk.BulkSource, [], 'BulkSource', [fn(_, U, unit, [], u64, app(ref(strata.storage_api.bulk.Vec.total), S)), app(ref(strata.storage_api.bulk.Vec.items), S)]).
note $Vec.as_bulk_source :: doc("rule dyn-trait-as-record: the impl of strata.storage_api.bulk.BulkSource for Vec as the record of its methods").

