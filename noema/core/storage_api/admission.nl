module strata.storage_api.admission.

type $Placement :: Placement(day: i64, minute: i64).
derive $Placement :: [eq].
note $Placement :: doc("rust crates/storage-api/src/admission.rs:30 admission::Placement -- The quota day and the admission minute a job was counted against.").
type $JobLimits :: JobLimits(per_day: option(u64), per_minute: option(u64), used_in_day: arrow(i64, [], u64), used_in_minute: arrow(i64, [], u64)).
note $JobLimits :: doc("rust crates/storage-api/src/admission.rs:38 admission::JobLimits -- What a tenant may create, and what it has used.").

def $DAY_MS :: arrow(unit, [], i64).
$DAY_MS(Unit) := lit(i64(86400000)).
note $DAY_MS :: doc("rust crates/storage-api/src/admission.rs:19-19 admission::DAY_MS [rules: const-as-unit-arrow] -- Milliseconds in a quota day.").

def $MAX_PERIODS_AHEAD :: arrow(unit, [], i64).
$MAX_PERIODS_AHEAD(Unit) := lit(i64(4000)).
note $MAX_PERIODS_AHEAD :: doc("rust crates/storage-api/src/admission.rs:26-26 admission::MAX_PERIODS_AHEAD [rules: const-as-unit-arrow] -- How many days or minutes ahead a job is looked for room. A tenant that fills every one of them has its job placed at the last.").

def $MINUTE_MS :: arrow(unit, [], i64).
$MINUTE_MS(Unit) := lit(i64(60000)).
note $MINUTE_MS :: doc("rust crates/storage-api/src/admission.rs:21-21 admission::MINUTE_MS [rules: const-as-unit-arrow] -- Milliseconds in the window of the per-minute admission rate.").

def $REASON_JOB_QUOTA :: arrow(unit, [], str).
$REASON_JOB_QUOTA(Unit) := lit(str("job-quota")).
note $REASON_JOB_QUOTA :: doc("rust crates/storage-api/src/admission.rs:23-23 admission::REASON_JOB_QUOTA [rules: const-as-unit-arrow] -- The reason of the exception record a held job writes (spec type `automation-exception-reason`).").

def $held_record :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.storage_api.jobs.NewJob, []), [], arrow(i64, [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.ExceptionRecord, []))))).
$held_record(Tenant, Job, Day, Now) := hole(adt(strata.storage_api.jobs.ExceptionRecord, []), "crates/storage-api/src/admission.rs:100").
note $held_record :: doc("rust crates/storage-api/src/admission.rs:100-125 admission::held_record -- The held exception record of a job moved to the quota day `day`. Its id is derived from the tenant and the job's key, so a commit decided again writes it once.").

def $place_jobs :: arrow(adt(strata.types.TenantId, []), [], arrow(array(adt(strata.storage_api.jobs.NewJob, [])), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.storage_api.admission.JobLimits, []), [], tuple(tuple(array(adt(strata.storage_api.admission.Placement, [])), array(adt(strata.storage_api.jobs.ExceptionRecord, []))), array(adt(strata.storage_api.jobs.NewJob, []))))))).
$place_jobs(Tenant, Jobs, Now, Limits) := hole(tuple(tuple(array(adt(strata.storage_api.admission.Placement, [])), array(adt(strata.storage_api.jobs.ExceptionRecord, []))), array(adt(strata.storage_api.jobs.NewJob, []))), "crates/storage-api/src/admission.rs:52").
note $place_jobs :: doc("rust crates/storage-api/src/admission.rs:52-96 admission::place_jobs [rules: loop-as-recursion, mut-threading] [loops: L63 for carries day_added: map(i64, u64), held: ?, minute_added: map(i64, u64), placements: ?; exits exhausted | L67 while (nested 1) carries day: ?; exits condition | L82 while (nested 1) carries minute: ?; exits condition] -- Decide when each of `jobs` is due, in order, and which are held. A job is changed only in its `due_at`. Returns where each job was counted and the held exception record of each job moved to a later quota day.").

