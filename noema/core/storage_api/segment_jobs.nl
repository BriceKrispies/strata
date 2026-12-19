module strata.storage_api.segment_jobs.

type $SegmentWork :: Batch(segment: adt(strata.types.SegmentId, []), scope: str, version: u64, after: option(adt(strata.types.RecordId, []))) | Refresh(segment: adt(strata.types.SegmentId, []), due: adt(strata.types.Timestamp, [])) | Events() | FanOut(run: str, automation: adt(strata.types.WorkflowId, []), step: adt(strata.types.StepName, []), sequence: u64, after: option(adt(strata.types.PrincipalId, [])), batch: u32, members: u64).
derive $SegmentWork :: [eq].
note $SegmentWork :: doc("rust crates/storage-api/src/segment_jobs.rs:35 segment_jobs::SegmentWork -- What a segment job does. The store keeps it as it was given and never reads it.").

def $DAY_MS :: arrow(unit, [], i64).
$DAY_MS(Unit) := lit(i64(86400000)).
note $DAY_MS :: doc("rust crates/storage-api/src/segment_jobs.rs:30-30 segment_jobs::DAY_MS [rules: const-as-unit-arrow] -- One quota day, in milliseconds: the daily job quota of a plan counts the jobs created from 00:00 UTC to 24:00 UTC (D-6533).").

def $batch_job :: arrow(adt(strata.kernel.segments.Batch, []), [], arrow(str, [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.NewJob, [])))).
$batch_job(Batch, Salt, Due) := hole(adt(strata.storage_api.jobs.NewJob, []), "crates/storage-api/src/segment_jobs.rs:85").
note $batch_job :: doc("rust crates/storage-api/src/segment_jobs.rs:85-97 segment_jobs::batch_job -- The job that runs a continuation, due at `due`.").

def $batch_key :: arrow(adt(strata.kernel.segments.Batch, []), [], arrow(str, [], str)).
$batch_key(Batch, Salt) := hole(str, "crates/storage-api/src/segment_jobs.rs:73").
note $batch_key :: doc("rust crates/storage-api/src/segment_jobs.rs:73-82 segment_jobs::batch_key -- The key of the batch job of a continuation as one decision left it (`salt` is the correlation of the decision).").

def $day_start :: arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Timestamp, [])).
$day_start(Now) := hole(adt(strata.types.Timestamp, []), "crates/storage-api/src/segment_jobs.rs:163").
note $day_start :: doc("rust crates/storage-api/src/segment_jobs.rs:163-165 segment_jobs::day_start -- The start of the quota day that holds `now`.").

def $events_job :: arrow(str, [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.NewJob, []))).
$events_job(Tag, Due) := hole(adt(strata.storage_api.jobs.NewJob, []), "crates/storage-api/src/segment_jobs.rs:110").
note $events_job :: doc("rust crates/storage-api/src/segment_jobs.rs:110-117 segment_jobs::events_job -- The job that hands the event log on, named by `tag`: one job for each tag.").

def $interval_ms :: arrow(adt(strata.kernel.segments.Segment, []), [], option(i64)).
$interval_ms(Segment) := hole(option(i64), "crates/storage-api/src/segment_jobs.rs:121").
note $interval_ms :: doc("rust crates/storage-api/src/segment_jobs.rs:121-126 segment_jobs::interval_ms -- The refresh interval of a segment in milliseconds, when it refreshes on a schedule: a time-dependent segment that declares one (SEG-017).").

def $next_day :: arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Timestamp, [])).
$next_day(Now) := hole(adt(strata.types.Timestamp, []), "crates/storage-api/src/segment_jobs.rs:169").
note $next_day :: doc("rust crates/storage-api/src/segment_jobs.rs:169-171 segment_jobs::next_day -- The start of the quota day after the one that holds `now`: when a job past the quota is due (D-6533).").

def $next_refresh :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.types.Timestamp, []), [], option(adt(strata.types.Timestamp, [])))).
$next_refresh(Segment, Now) := hole(option(adt(strata.types.Timestamp, [])), "crates/storage-api/src/segment_jobs.rs:130").
note $next_refresh :: doc("rust crates/storage-api/src/segment_jobs.rs:130-132 segment_jobs::next_refresh -- The first due time of the schedule of `segment` after `now`: the next multiple of its refresh interval. `None` for a segment that does not refresh.").

def $of_write :: arrow(adt(strata.kernel.segments.SegmentWrite, []), [], arrow(str, [], arrow(adt(strata.types.Timestamp, []), [], array(adt(strata.storage_api.jobs.NewJob, []))))).
$of_write(Write, Salt, Now) := hole(array(adt(strata.storage_api.jobs.NewJob, [])), "crates/storage-api/src/segment_jobs.rs:144").
note $of_write :: doc("rust crates/storage-api/src/segment_jobs.rs:144-160 segment_jobs::of_write [rules: loop-as-recursion] [loops: L146 for carries jobs: array(adt(strata.storage_api.jobs.NewJob, [])); exits exhausted | L151 for carries jobs: array(adt(strata.storage_api.jobs.NewJob, [])); exits exhausted] -- The jobs a segment write asks for, as it is committed at `now` under `salt` (the correlation of the decision, or a tag that names the write): - a batch job for each continuation it leaves ([`BatchChange::Put`]); - the first refresh of each time-dependent segment it defines, due at the next multiple of the refresh interval; asking again for a schedule that runs creates nothing; - an events job when it writes entry or exit events. The jobs are created in the transaction of the write ([`crate::Commit::jobs`], [`crate::segments::SegmentCommit::work`]), due now.").

def $refresh_job :: arrow(adt(strata.types.SegmentId, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.NewJob, []))).
$refresh_job(Segment, Due) := hole(adt(strata.storage_api.jobs.NewJob, []), "crates/storage-api/src/segment_jobs.rs:100").
note $refresh_job :: doc("rust crates/storage-api/src/segment_jobs.rs:100-107 segment_jobs::refresh_job -- The refresh job of `segment` due at `due`: one job for each segment and due time.").

def $short :: arrow(str, [], str).
$short(Text) := hole(str, "crates/storage-api/src/segment_jobs.rs:64").
note $short :: doc("rust crates/storage-api/src/segment_jobs.rs:64-69 segment_jobs::short -- The first 16 hex digits of a SHA-256 of `text`: a salt short enough for a job key.").

