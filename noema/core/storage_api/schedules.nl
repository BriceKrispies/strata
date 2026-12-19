module strata.storage_api.schedules.

type $AutomationRetention :: AutomationRetention(jobs_ms: i64, runs_ms: i64, exceptions_ms: i64).
derive $AutomationRetention :: [eq].
note $AutomationRetention :: doc("rust crates/storage-api/src/schedules.rs:38 schedules::AutomationRetention -- How long the records of the automation worker are kept past the end of their work, as milliseconds ([`crate::Store::purge_automation`]).").
type $AutomationPurged :: AutomationPurged(jobs: u64, runs: u64, steps: u64, exceptions: u64).
derive $AutomationPurged :: [eq].
note $AutomationPurged :: doc("rust crates/storage-api/src/schedules.rs:60 schedules::AutomationPurged -- What a purge of the worker's records removed.").
type $Schedule :: Schedule(id: str, rule: str, anchor: adt(strata.types.Timestamp, []), paused: bool, next_due: adt(strata.types.Timestamp, []), created: u64, completions: u64, created_at_pause: u64, defined_at: adt(strata.types.Timestamp, [])).
derive $Schedule :: [eq].
note $Schedule :: doc("rust crates/storage-api/src/schedules.rs:75 schedules::Schedule -- One schedule of a tenant.").
type $ScheduleSet :: ScheduleSet(id: str, rule: str, paused: bool, anchor: adt(strata.types.Timestamp, []), due: option(adt(strata.types.Timestamp, []))).
derive $ScheduleSet :: [eq].
note $ScheduleSet :: doc("rust crates/storage-api/src/schedules.rs:106 schedules::ScheduleSet -- What `define-schedule` asks the store to hold: the rule, whether it is paused, and the due time of its next occurrence, which the worker has computed from the rule (none when the rule has no occurrence left).").
type $ScheduleAdvance :: ScheduleAdvance(schedule: str, next_due: option(adt(strata.types.Timestamp, []))).
derive $ScheduleAdvance :: [eq].
note $ScheduleAdvance :: doc("rust crates/storage-api/src/schedules.rs:118 schedules::ScheduleAdvance -- The completion of a schedule's job, as the worker reports it in [`crate::jobs::WorkerWrites`].").
type $SetOutcome :: SetOutcome(schedule: adt(strata.storage_api.schedules.Schedule, []), create: option(adt(strata.storage_api.jobs.NewJob, [])), replace_open: bool).
derive $SetOutcome :: [eq].
note $SetOutcome :: doc("rust crates/storage-api/src/schedules.rs:146 schedules::SetOutcome -- What a definition does to the store.").

def $AutomationPurged.total :: arrow(adt(strata.storage_api.schedules.AutomationPurged, []), [], u64).
$AutomationPurged.total(Self) := hole(u64, "crates/storage-api/src/schedules.rs:68").
note $AutomationPurged.total :: doc("rust crates/storage-api/src/schedules.rs:68-70 schedules::AutomationPurged::total").

def $AutomationRetention.default.default :: arrow(unit, [], adt(strata.storage_api.schedules.AutomationRetention, [])).
$AutomationRetention.default.default(Unit) := hole(adt(strata.storage_api.schedules.AutomationRetention, []), "crates/storage-api/src/schedules.rs:49").
note $AutomationRetention.default.default :: doc("rust crates/storage-api/src/schedules.rs:49-55 schedules::AutomationRetention::default [rules: std-trait-as-functions]").

def $DAY_MS :: arrow(unit, [], i64).
$DAY_MS(Unit) := lit(i64(86400000)).
note $DAY_MS :: doc("rust crates/storage-api/src/schedules.rs:33-33 schedules::DAY_MS [rules: const-as-unit-arrow]").

def $EXCEPTION_RETENTION_MS :: arrow(unit, [], i64).
$EXCEPTION_RETENTION_MS(Unit) := hole(i64, "crates/storage-api/src/schedules.rs:31").
note $EXCEPTION_RETENTION_MS :: doc("rust crates/storage-api/src/schedules.rs:31-31 schedules::EXCEPTION_RETENTION_MS [rules: const-as-unit-arrow] -- How long an exception record is kept: ninety days from the time it was written. A parked or dead-lettered one is kept until the tenant owner settles it, and only then counts (OPS-348).").

def $JOB_RETENTION_MS :: arrow(unit, [], i64).
$JOB_RETENTION_MS(Unit) := hole(i64, "crates/storage-api/src/schedules.rs:25").
note $JOB_RETENTION_MS :: doc("rust crates/storage-api/src/schedules.rs:25-25 schedules::JOB_RETENTION_MS [rules: const-as-unit-arrow] -- How long an ended job is kept after its outcome: thirty days (rec-job, OPS-348 family).").

def $RUN_RETENTION_MS :: arrow(unit, [], i64).
$RUN_RETENTION_MS(Unit) := hole(i64, "crates/storage-api/src/schedules.rs:28").
note $RUN_RETENTION_MS :: doc("rust crates/storage-api/src/schedules.rs:28-28 schedules::RUN_RETENTION_MS [rules: const-as-unit-arrow] -- How long a run is kept after it ends, and its steps with it: ninety days (rec-workflow-run, rec-workflow-step-run).").

def $Schedule.has_open_job :: arrow(adt(strata.storage_api.schedules.Schedule, []), [], bool).
$Schedule.has_open_job(Self) := hole(bool, "crates/storage-api/src/schedules.rs:97").
note $Schedule.has_open_job :: doc("rust crates/storage-api/src/schedules.rs:97-99 schedules::Schedule::has_open_job -- A job of the schedule is open: created and not yet completed.").

def $apply_completion :: arrow(adt(strata.storage_api.schedules.Schedule, []), [], arrow(adt(strata.storage_api.schedules.ScheduleAdvance, []), [], tuple(adt(strata.storage_api.schedules.Schedule, []), option(adt(strata.storage_api.jobs.NewJob, []))))).
$apply_completion(Schedule, Advance) := hole(tuple(adt(strata.storage_api.schedules.Schedule, []), option(adt(strata.storage_api.jobs.NewJob, []))), "crates/storage-api/src/schedules.rs:221").
note $apply_completion :: doc("rust crates/storage-api/src/schedules.rs:221-236 schedules::apply_completion -- Count the completion of a job of `schedule` and decide the next one: none when the schedule is paused (SCH-005) or its rule has no occurrence left, else the job of the next occurrence (SCH-003). The caller writes the schedule and creates the job in the transaction that records the completion.").

def $apply_set :: arrow(option(adt(strata.storage_api.schedules.Schedule, [])), [], arrow(adt(strata.storage_api.schedules.ScheduleSet, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.schedules.SetOutcome, [])))).
$apply_set(Existing, Set, Now) := hole(adt(strata.storage_api.schedules.SetOutcome, []), "crates/storage-api/src/schedules.rs:164").
note $apply_set :: doc("rust crates/storage-api/src/schedules.rs:164-215 schedules::apply_set -- Define a schedule at `now`: create it, change its rule, pause it or resume it. - A new schedule that is not paused has its first job; a new paused one has none (SCH-005). - A changed rule replaces the open job: the old one is cancelled, counted as done, and a new one is created at the due time of the new rule, unless the schedule is paused. - Pausing keeps an open job and records `created_at_pause`; the job completes without a successor. - Resuming creates a job only when none is open (`created == completions`).").

def $job_key :: arrow(str, [], arrow(u64, [], str)).
$job_key(Schedule, N) := hole(str, "crates/storage-api/src/schedules.rs:127").
note $job_key :: doc("rust crates/storage-api/src/schedules.rs:127-129 schedules::job_key -- The key of the `n`th job of `schedule`, counted from one: one job for each count, so a job that is created again by a repeat is the same job, and a job that replaces a cancelled one of the same time is a new one.").

def $new_schedule_job :: arrow(str, [], arrow(u64, [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.NewJob, [])))).
$new_schedule_job(Schedule, N, Due) := hole(adt(strata.storage_api.jobs.NewJob, []), "crates/storage-api/src/schedules.rs:132").
note $new_schedule_job :: doc("rust crates/storage-api/src/schedules.rs:132-142 schedules::new_schedule_job -- The `n`th job of `schedule`, for the occurrence due at `due`.").

