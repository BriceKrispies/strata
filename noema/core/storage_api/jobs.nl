module strata.storage_api.jobs.

type $JobState :: Waiting() | Leased() | Completed() | Failed() | Cancelled().
derive $JobState :: [eq, cmp].
note $JobState :: doc("rust crates/storage-api/src/jobs.rs:50 jobs::JobState -- Where a job is (spec type `job-state`, without `unscheduled`, which this slice does not use).").
type $RetryPolicy :: RetryPolicy(attempts: u32, first_delay_ms: i64, max_delay_ms: i64, lease_ms: i64).
derive $RetryPolicy :: [eq].
note $RetryPolicy :: doc("rust crates/storage-api/src/jobs.rs:96 jobs::RetryPolicy -- How the attempts of a job are retried and how long one may hold its lease (D-6529).").
type $JobWork :: StartRun(trigger: option(adt(strata.types.TriggerId, [])), automation: adt(strata.types.WorkflowId, []), event_seq: option(u64), hop: u64, params: map(str, adt(strata.types.Value, [])), caused_by: option(adt(strata.types.PrincipalId, [])), on_behalf_of: option(adt(strata.types.PrincipalId, [])), definition_version: option(adt(strata.types.SchemaVersion, [])), run_key: option(str)) | Step(run: str, automation: adt(strata.types.WorkflowId, []), step: adt(strata.types.StepName, []), sequence: u64) | ExpireLedgerCredits() | Segment(adt(strata.storage_api.segment_jobs.SegmentWork, [])) | ScheduleDue(schedule: str, due: adt(strata.types.Timestamp, [])) | ApprovalTimeout(run: str, automation: adt(strata.types.WorkflowId, []), step: adt(strata.types.StepName, []), sequence: u64) | Compensate(run: str, automation: adt(strata.types.WorkflowId, []), step: adt(strata.types.StepName, []), of_sequence: u64) | Deliver(subscription: str, delivery: str, body: str, automation: option(adt(strata.types.WorkflowId, [])), run: option(str), step: option(adt(strata.types.StepName, []))) | Mail(request: adt(strata.types.Json, [])) | NoticeBatch(key: str, sender: adt(strata.types.PrincipalId, []), segment: adt(strata.types.SegmentId, []), after: option(adt(strata.types.PrincipalId, [])), notice: adt(strata.types.Json, []), number: u64) | Digest(step: u64) | ScanFile(file: str) | Rendition(file: str, rendition: str) | Retention(step: u64, object: option(adt(strata.types.ObjectTypeId, [])), after: option(adt(strata.types.IndexPosition, []))) | SubjectExport(export: str, subject: adt(strata.types.PrincipalId, []), seq: u64, cursor: adt(strata.kernel.subject_export.ExportCursor, [])).
derive $JobWork :: [eq].
note $JobWork :: doc("rust crates/storage-api/src/jobs.rs:128 jobs::JobWork -- What a job does. The store keeps it as it was given and never reads it.").
type $NewJob :: NewJob(key: str, work: adt(strata.storage_api.jobs.JobWork, []), due_at: adt(strata.types.Timestamp, []), policy: adt(strata.storage_api.jobs.RetryPolicy, [])).
derive $NewJob :: [eq].
note $NewJob :: doc("rust crates/storage-api/src/jobs.rs:274 jobs::NewJob -- A job to create: its key, what it does, when it is due and how it is retried.").
type $Job :: Job(id: str, key: str, work: adt(strata.storage_api.jobs.JobWork, []), state: adt(strata.storage_api.jobs.JobState, []), due_at: adt(strata.types.Timestamp, []), created_at: adt(strata.types.Timestamp, []), attempt: u32, policy: adt(strata.storage_api.jobs.RetryPolicy, []), lease_token: u64, worker: option(str), errors: array(str), ended_at: option(adt(strata.types.Timestamp, [])), reason: option(str), seq: u64).
derive $Job :: [eq].
note $Job :: doc("rust crates/storage-api/src/jobs.rs:285 jobs::Job -- One job of a tenant.").
type $Lease :: Lease(job: adt(strata.storage_api.jobs.Job, []), token: u64, expires_at: adt(strata.types.Timestamp, []), exhausted: bool).
derive $Lease :: [eq].
note $Lease :: doc("rust crates/storage-api/src/jobs.rs:319 jobs::Lease -- A lease on a job.").
type $JobReport :: Succeeded() | Failed(error: str, retry: bool) | Deferred(until: adt(strata.types.Timestamp, [])).
derive $JobReport :: [eq].
note $JobReport :: doc("rust crates/storage-api/src/jobs.rs:332 jobs::JobReport -- The outcome of one attempt, as the worker reports it (spec type `job-outcome`).").
type $Reported :: Recorded(adt(strata.storage_api.jobs.Job, [])) | Refused(str).
derive $Reported :: [eq].
note $Reported :: doc("rust crates/storage-api/src/jobs.rs:349 jobs::Reported -- What became of a report.").
type $JobChange :: NotFound() | Unchanged(adt(strata.storage_api.jobs.Job, [])) | Changed(adt(strata.storage_api.jobs.Job, [])).
derive $JobChange :: [eq].
note $JobChange :: doc("rust crates/storage-api/src/jobs.rs:358 jobs::JobChange -- What a cancel or a retry did.").
type $RunState :: Running() | Waiting() | AwaitingApproval() | Compensating() | Completed() | Failed() | Cancelled().
derive $RunState :: [eq, cmp].
note $RunState :: doc("rust crates/storage-api/src/jobs.rs:368 jobs::RunState -- Where a run is (a subset of spec type `run-state`).").
type $RunRecord :: RunRecord(run: str, automation: adt(strata.types.WorkflowId, []), trigger: option(adt(strata.types.TriggerId, [])), event_seq: option(u64), state: adt(strata.storage_api.jobs.RunState, []), step: option(adt(strata.types.StepName, [])), steps: u64, hop: u64, caused_by: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), started_by: option(adt(strata.types.PrincipalId, [])), params: map(str, adt(strata.types.Value, [])), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), error: option(str), seq: u64, definition_version: option(adt(strata.types.SchemaVersion, [])), definition: option(adt(strata.types.AutomationDef, []))).
derive $RunRecord :: [eq].
note $RunRecord :: doc("rust crates/storage-api/src/jobs.rs:418 jobs::RunRecord -- One run of an automation (rec-workflow-run, automation-run-summary, WFL-1530, WFL-1531).").
type $StepState :: Due() | Leased() | Waiting() | Completed() | Failed() | Compensated() | Cancelled().
derive $StepState :: [eq, cmp].
note $StepState :: doc("rust crates/storage-api/src/jobs.rs:470 jobs::StepState -- Where one step of a run is (spec type `step-run-state`, without `compensated`).").
type $ApprovalRecord :: ApprovalRecord(policy: str, roles: array(str), requested_at: adt(strata.types.Timestamp, []), deadline: adt(strata.types.Timestamp, []), started_by: option(adt(strata.types.PrincipalId, [])), decision: option(adt(strata.storage_api.jobs.ApprovalDecision, []))).
derive $ApprovalRecord :: [eq].
note $ApprovalRecord :: doc("rust crates/storage-api/src/jobs.rs:485 jobs::ApprovalRecord -- The approval a waiting request-approval step asks for, and the decision that ends the wait (approval-flow, WFL-006). Kept in the step record, so it is recorded once: a step whose `decision` is set takes no second one (WFL-2683).").
type $ApprovalDecision :: ApprovalDecision(approved: bool, by: option(adt(strata.types.PrincipalId, [])), comment: option(str), at: adt(strata.types.Timestamp, []), timed_out: bool).
derive $ApprovalDecision :: [eq].
note $ApprovalDecision :: doc("rust crates/storage-api/src/jobs.rs:502 jobs::ApprovalDecision -- One decision on an approval.").
type $StepRecord :: StepRecord(run: str, sequence: u64, step: adt(strata.types.StepName, []), state: adt(strata.storage_api.jobs.StepState, []), attempts: u32, job: option(str), idempotency_key: str, result: option(adt(strata.types.Json, [])), errors: array(str), approval: option(adt(strata.storage_api.jobs.ApprovalRecord, [])), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, []))).
derive $StepRecord :: [eq].
note $StepRecord :: doc("rust crates/storage-api/src/jobs.rs:515 jobs::StepRecord -- One step of a run (rec-workflow-step-run, automation-step-summary, WFL-1531).").
type $ExceptionKind :: Declined() | Held() | Parked() | DeadLettered().
derive $ExceptionKind :: [eq, cmp].
note $ExceptionKind :: doc("rust crates/storage-api/src/jobs.rs:544 jobs::ExceptionKind -- The kind of an exception record (spec type `automation-exception-kind`).").
type $ExceptionRecord :: ExceptionRecord(id: str, kind: adt(strata.storage_api.jobs.ExceptionKind, []), reason: str, trigger: option(adt(strata.types.TriggerId, [])), automation: option(adt(strata.types.WorkflowId, [])), run: option(str), step: option(adt(strata.types.StepName, [])), event_seq: option(u64), job: option(str), hop: option(u64), at: adt(strata.types.Timestamp, []), detail: str, settled: bool, seq: u64).
derive $ExceptionRecord :: [eq].
note $ExceptionRecord :: doc("rust crates/storage-api/src/jobs.rs:580 jobs::ExceptionRecord -- Declined, held, parked or dead-lettered work (rec-automation-exception, SCH-1532).").
type $WorkerWrites :: WorkerWrites(only_if_awaiting: option(adt(strata.storage_api.jobs.StepGuard, [])), runs: array(adt(strata.storage_api.jobs.RunRecord, [])), steps: array(adt(strata.storage_api.jobs.StepRecord, [])), exceptions: array(adt(strata.storage_api.jobs.ExceptionRecord, [])), jobs: array(adt(strata.storage_api.jobs.NewJob, [])), run_keys: array(adt(strata.storage_api.jobs.RunKeyClaim, [])), run_keys_released: array(adt(strata.types.WorkflowId, [])), schedule_advance: option(adt(strata.storage_api.schedules.ScheduleAdvance, []))).
derive $WorkerWrites :: [eq].
note $WorkerWrites :: doc("rust crates/storage-api/src/jobs.rs:613 jobs::WorkerWrites -- What a report writes beside the job's outcome, in the same transaction: the run and step records it changes, exception records, and the jobs that follow (the next step, the resumption of a wait). A job of `jobs` whose key exists already is not created again.").
type $StepGuard :: StepGuard(run: str, sequence: u64).
derive $StepGuard :: [eq].
note $StepGuard :: doc("rust crates/storage-api/src/jobs.rs:643 jobs::StepGuard -- A step that a write is conditional on (`WorkerWrites::only_if_awaiting`).").
type $RunKeyClaim :: RunKeyClaim(automation: adt(strata.types.WorkflowId, []), key: str, run: str).
derive $RunKeyClaim :: [eq].
note $RunKeyClaim :: doc("rust crates/storage-api/src/jobs.rs:668 jobs::RunKeyClaim -- The claim of a run key by the run that started for it (rec-automation-run-key, D-6534).").
type $Settled :: NotFound() | Conflict(str) | Done(job: option(str)).
derive $Settled :: [eq].
note $Settled :: doc("rust crates/storage-api/src/jobs.rs:678 jobs::Settled -- What settling an exception did (contract settle-automation-exception).").

def $DEFAULT_ATTEMPTS :: arrow(unit, [], u32).
$DEFAULT_ATTEMPTS(Unit) := lit(u32(5)).
note $DEFAULT_ATTEMPTS :: doc("rust crates/storage-api/src/jobs.rs:33-33 jobs::DEFAULT_ATTEMPTS [rules: const-as-unit-arrow] -- The attempts of a policy when the definition names none (D-6529).").

def $DEFAULT_FIRST_DELAY_MS :: arrow(unit, [], i64).
$DEFAULT_FIRST_DELAY_MS(Unit) := lit(i64(10000)).
note $DEFAULT_FIRST_DELAY_MS :: doc("rust crates/storage-api/src/jobs.rs:35-35 jobs::DEFAULT_FIRST_DELAY_MS [rules: const-as-unit-arrow] -- The delay before the second attempt when the definition names none: ten seconds (D-6529).").

def $DEFAULT_LEASE_MS :: arrow(unit, [], i64).
$DEFAULT_LEASE_MS(Unit) := lit(i64(60000)).
note $DEFAULT_LEASE_MS :: doc("rust crates/storage-api/src/jobs.rs:40-40 jobs::DEFAULT_LEASE_MS [rules: const-as-unit-arrow] -- How long one attempt may hold its lease when the definition names no timeout: sixty seconds (D-6529).").

def $DEFAULT_MAX_DELAY_MS :: arrow(unit, [], i64).
$DEFAULT_MAX_DELAY_MS(Unit) := lit(i64(3600000)).
note $DEFAULT_MAX_DELAY_MS :: doc("rust crates/storage-api/src/jobs.rs:37-37 jobs::DEFAULT_MAX_DELAY_MS [rules: const-as-unit-arrow] -- The longest delay between attempts when the definition names none: one hour (D-6529).").

def $ExceptionKind.as_str :: arrow(adt(strata.storage_api.jobs.ExceptionKind, []), [], str).
$ExceptionKind.as_str(Declined()) := hole(str, "crates/storage-api/src/jobs.rs:554 Declined").
$ExceptionKind.as_str(Held()) := hole(str, "crates/storage-api/src/jobs.rs:555 Held").
$ExceptionKind.as_str(Parked()) := hole(str, "crates/storage-api/src/jobs.rs:556 Parked").
$ExceptionKind.as_str(DeadLettered()) := hole(str, "crates/storage-api/src/jobs.rs:557 DeadLettered").
note $ExceptionKind.as_str :: doc("rust crates/storage-api/src/jobs.rs:552-559 jobs::ExceptionKind::as_str").

def $ExceptionKind.parse :: arrow(str, [], option(adt(strata.storage_api.jobs.ExceptionKind, []))).
$ExceptionKind.parse(Text) := hole(option(adt(strata.storage_api.jobs.ExceptionKind, [])), "crates/storage-api/src/jobs.rs:561").
note $ExceptionKind.parse :: doc("rust crates/storage-api/src/jobs.rs:561-569 jobs::ExceptionKind::parse").

def $ExceptionKind.settled_by_owner :: arrow(adt(strata.storage_api.jobs.ExceptionKind, []), [], bool).
$ExceptionKind.settled_by_owner(Declined()) := lit(bool(false)).
$ExceptionKind.settled_by_owner(Held()) := lit(bool(false)).
$ExceptionKind.settled_by_owner(Parked()) := lit(bool(true)).
$ExceptionKind.settled_by_owner(DeadLettered()) := lit(bool(true)).
note $ExceptionKind.settled_by_owner :: doc("rust crates/storage-api/src/jobs.rs:573-575 jobs::ExceptionKind::settled_by_owner -- Whether the owner settles it (parked and dead-lettered); a declined or held record is settled when it is written (D-6530).").

def $JobState.as_str :: arrow(adt(strata.storage_api.jobs.JobState, []), [], str).
$JobState.as_str(Waiting()) := hole(str, "crates/storage-api/src/jobs.rs:65 Waiting").
$JobState.as_str(Leased()) := hole(str, "crates/storage-api/src/jobs.rs:66 Leased").
$JobState.as_str(Completed()) := hole(str, "crates/storage-api/src/jobs.rs:67 Completed").
$JobState.as_str(Failed()) := hole(str, "crates/storage-api/src/jobs.rs:68 Failed").
$JobState.as_str(Cancelled()) := hole(str, "crates/storage-api/src/jobs.rs:69 Cancelled").
note $JobState.as_str :: doc("rust crates/storage-api/src/jobs.rs:63-71 jobs::JobState::as_str -- The state as the specification writes it.").

def $JobState.ended :: arrow(adt(strata.storage_api.jobs.JobState, []), [], bool).
$JobState.ended(Waiting()) := lit(bool(false)).
$JobState.ended(Leased()) := lit(bool(false)).
$JobState.ended(Completed()) := lit(bool(true)).
$JobState.ended(Failed()) := lit(bool(true)).
$JobState.ended(Cancelled()) := lit(bool(true)).
note $JobState.ended :: doc("rust crates/storage-api/src/jobs.rs:74-79 jobs::JobState::ended -- Whether the job has its one outcome (SCH-012).").

def $JobState.parse :: arrow(str, [], option(adt(strata.storage_api.jobs.JobState, []))).
$JobState.parse(Text) := hole(option(adt(strata.storage_api.jobs.JobState, [])), "crates/storage-api/src/jobs.rs:82").
note $JobState.parse :: doc("rust crates/storage-api/src/jobs.rs:82-91 jobs::JobState::parse -- The state named by `text`, as [`JobState::as_str`] writes it.").

def $MAX_ERROR_LEN :: arrow(unit, [], int).
$MAX_ERROR_LEN(Unit) := lit(int(512)).
note $MAX_ERROR_LEN :: doc("rust crates/storage-api/src/jobs.rs:45-45 jobs::MAX_ERROR_LEN [rules: const-as-unit-arrow, usize-as-int] -- The longest error text kept for one attempt, in bytes. Longer text is cut at a character boundary.").

def $MAX_JOB_KEY_LEN :: arrow(unit, [], int).
$MAX_JOB_KEY_LEN(Unit) := lit(int(255)).
note $MAX_JOB_KEY_LEN :: doc("rust crates/storage-api/src/jobs.rs:42-42 jobs::MAX_JOB_KEY_LEN [rules: const-as-unit-arrow, usize-as-int] -- The longest a job key may be, in bytes.").

def $RetryPolicy.default.default :: arrow(unit, [], adt(strata.storage_api.jobs.RetryPolicy, [])).
$RetryPolicy.default.default(Unit) := hole(adt(strata.storage_api.jobs.RetryPolicy, []), "crates/storage-api/src/jobs.rs:106").
note $RetryPolicy.default.default :: doc("rust crates/storage-api/src/jobs.rs:106-113 jobs::RetryPolicy::default [rules: std-trait-as-functions]").

def $RunState.as_str :: arrow(adt(strata.storage_api.jobs.RunState, []), [], str).
$RunState.as_str(Running()) := hole(str, "crates/storage-api/src/jobs.rs:385 Running").
$RunState.as_str(Waiting()) := hole(str, "crates/storage-api/src/jobs.rs:386 Waiting").
$RunState.as_str(AwaitingApproval()) := hole(str, "crates/storage-api/src/jobs.rs:387 AwaitingApproval").
$RunState.as_str(Compensating()) := hole(str, "crates/storage-api/src/jobs.rs:388 Compensating").
$RunState.as_str(Completed()) := hole(str, "crates/storage-api/src/jobs.rs:389 Completed").
$RunState.as_str(Failed()) := hole(str, "crates/storage-api/src/jobs.rs:390 Failed").
$RunState.as_str(Cancelled()) := hole(str, "crates/storage-api/src/jobs.rs:391 Cancelled").
note $RunState.as_str :: doc("rust crates/storage-api/src/jobs.rs:383-393 jobs::RunState::as_str").

def $RunState.ended :: arrow(adt(strata.storage_api.jobs.RunState, []), [], bool).
$RunState.ended(Running()) := lit(bool(false)).
$RunState.ended(Waiting()) := lit(bool(false)).
$RunState.ended(AwaitingApproval()) := lit(bool(false)).
$RunState.ended(Compensating()) := lit(bool(false)).
$RunState.ended(Completed()) := lit(bool(true)).
$RunState.ended(Failed()) := lit(bool(true)).
$RunState.ended(Cancelled()) := lit(bool(true)).
note $RunState.ended :: doc("rust crates/storage-api/src/jobs.rs:408-413 jobs::RunState::ended").

def $RunState.parse :: arrow(str, [], option(adt(strata.storage_api.jobs.RunState, []))).
$RunState.parse(Text) := hole(option(adt(strata.storage_api.jobs.RunState, [])), "crates/storage-api/src/jobs.rs:395").
note $RunState.parse :: doc("rust crates/storage-api/src/jobs.rs:395-406 jobs::RunState::parse").

def $apply_cancel :: arrow(adt(strata.storage_api.jobs.Job, []), [], arrow(str, [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.JobChange, [])))).
$apply_cancel(Job, Reason, Now) := hole(adt(strata.storage_api.jobs.JobChange, []), "crates/storage-api/src/jobs.rs:874").
note $apply_cancel :: doc("rust crates/storage-api/src/jobs.rs:874-884 jobs::apply_cancel -- Cancel a job at `now` with `reason`: no later attempt happens (SCH-006). An ended job is left as it is.").

def $apply_lease :: arrow(adt(strata.storage_api.jobs.Job, []), [], arrow(str, [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.Lease, [])))).
$apply_lease(Job, Worker, Now) := hole(adt(strata.storage_api.jobs.Lease, []), "crates/storage-api/src/jobs.rs:775").
note $apply_lease :: doc("rust crates/storage-api/src/jobs.rs:775-798 jobs::apply_lease -- Lease a leasable job to `worker` at `now`: a new attempt, the next token, the expiry of the policy's lease. A lease that expired counts as a failed attempt (SCH-1526); when it was the last attempt the lease is marked exhausted, and the worker fails the job for good.").

def $apply_report :: arrow(adt(strata.storage_api.jobs.Job, []), [], arrow(u64, [], arrow(adt(strata.storage_api.jobs.JobReport, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.storage_api.jobs.Job, []), str]))))).
$apply_report(Job, Token, Report, Now) := hole(adt(strata.types.Result, [adt(strata.storage_api.jobs.Job, []), str]), "crates/storage-api/src/jobs.rs:812").
note $apply_report :: doc("rust crates/storage-api/src/jobs.rs:812-870 jobs::apply_report -- Record the outcome of an attempt, or refuse it: a token other than the current lease's, a job that is not leased (cancelled, ended, released) and a lease that expired before `now` are refused, and nothing changes (SCH-011, SCH-1526).").

def $apply_retry :: arrow(adt(strata.storage_api.jobs.Job, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.JobChange, []))).
$apply_retry(Job, Now) := hole(adt(strata.storage_api.jobs.JobChange, []), "crates/storage-api/src/jobs.rs:889").
note $apply_retry :: doc("rust crates/storage-api/src/jobs.rs:889-900 jobs::apply_retry -- Give a failed job one more attempt, due at `now`, keeping the outcomes of the earlier ones (AGT-418, SCH-1524: its work, and so its step key, is unchanged). Any other job is left as it is.").

def $awaits_decision :: arrow(adt(strata.storage_api.jobs.StepRecord, []), [], bool).
$awaits_decision(Step) := hole(bool, "crates/storage-api/src/jobs.rs:649").
note $awaits_decision :: doc("rust crates/storage-api/src/jobs.rs:649-655 jobs::awaits_decision -- Whether `step` still waits for an approval that nobody decided: the state a decision reads.").

def $clip_error :: arrow(str, [], str).
$clip_error(Error) := hole(str, "crates/storage-api/src/jobs.rs:714").
note $clip_error :: doc("rust crates/storage-api/src/jobs.rs:714-723 jobs::clip_error [rules: loop-as-recursion] [loops: L719 while carries end: ?; exits condition] -- Error text as kept for one attempt: at most [`MAX_ERROR_LEN`] bytes.").

def $decision_conflict :: arrow(unit, [], adt(strata.storage_api.StoreError, [])).
$decision_conflict(Unit) := hole(adt(strata.storage_api.StoreError, []), "crates/storage-api/src/jobs.rs:658").
note $decision_conflict :: doc("rust crates/storage-api/src/jobs.rs:658-664 jobs::decision_conflict -- The refusal of a write whose guard no longer holds.").

def $declined_record :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.AutomationDecline, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.ExceptionRecord, [])))).
$declined_record(Tenant, Decline, Now) := hole(adt(strata.storage_api.jobs.ExceptionRecord, []), "crates/storage-api/src/jobs.rs:1019").
note $declined_record :: doc("rust crates/storage-api/src/jobs.rs:1019-1051 jobs::declined_record -- The declined exception record of a trigger the kernel declined; the id is derived from the tenant, the trigger, the event and the reason, so a decision made again writes it once.").

def $derived_uuid :: arrow(str, [], str).
$derived_uuid(Seed) := hole(str, "crates/storage-api/src/jobs.rs:696").
note $derived_uuid :: doc("rust crates/storage-api/src/jobs.rs:696-711 jobs::derived_uuid -- A UUID in text form derived from `seed` (version 8, variant RFC 9562).").

def $exception_expired :: arrow(adt(strata.storage_api.jobs.ExceptionRecord, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.storage_api.schedules.AutomationRetention, []), [], bool))).
$exception_expired(Record, Now, Retention) := hole(bool, "crates/storage-api/src/jobs.rs:930").
note $exception_expired :: doc("rust crates/storage-api/src/jobs.rs:930-937 jobs::exception_expired -- Whether an exception record is past its retention at `now`: a declined or held record ninety days after it was written, a parked or dead-lettered one only once the tenant owner has settled it and ninety days have passed; an unsettled one never (OPS-348).").

def $job_expired :: arrow(adt(strata.storage_api.jobs.Job, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.storage_api.schedules.AutomationRetention, []), [], bool))).
$job_expired(Job, Now, Retention) := hole(bool, "crates/storage-api/src/jobs.rs:903").
note $job_expired :: doc("rust crates/storage-api/src/jobs.rs:903-912 jobs::job_expired -- Whether an ended job is past its retention at `now`: thirty days after its outcome (rec-job).").

def $job_id :: arrow(adt(strata.types.TenantId, []), [], arrow(str, [], str)).
$job_id(Tenant, Key) := hole(str, "crates/storage-api/src/jobs.rs:691").
note $job_id :: doc("rust crates/storage-api/src/jobs.rs:691-693 jobs::job_id -- The id of the job of `key` in `tenant`: the first 128 bits of a SHA-256 of both, written as a UUID (version 8, RFC 9562), so that a repeat of a key names the same job.").

def $job_problem :: arrow(adt(strata.storage_api.jobs.NewJob, []), [], option(str)).
$job_problem(Job) := hole(option(str), "crates/storage-api/src/jobs.rs:727").
note $job_problem :: doc("rust crates/storage-api/src/jobs.rs:727-744 jobs::job_problem -- Why a job cannot be created, or `None` when it can: its key is 1 to [`MAX_JOB_KEY_LEN`] bytes and its policy allows at least one attempt and a positive lease.").

def $leasable :: arrow(adt(strata.storage_api.jobs.Job, []), [], arrow(adt(strata.types.Timestamp, []), [], bool)).
$leasable(Job, Now) := hole(bool, "crates/storage-api/src/jobs.rs:768").
note $leasable :: doc("rust crates/storage-api/src/jobs.rs:768-770 jobs::leasable -- Whether a job may be leased at `now`: waiting and due, or leased with its lease expired (SCH-001, SCH-010).").

def $new_job :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.storage_api.jobs.NewJob, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.Job, [])))).
$new_job(Tenant, Job, Now) := hole(adt(strata.storage_api.jobs.Job, []), "crates/storage-api/src/jobs.rs:747").
note $new_job :: doc("rust crates/storage-api/src/jobs.rs:747-764 jobs::new_job -- The job a [`NewJob`] becomes in `tenant` at `now`.").

def $report_fails_job :: arrow(adt(strata.storage_api.jobs.Job, []), [], arrow(adt(strata.storage_api.jobs.JobReport, []), [], bool)).
$report_fails_job(Job, Succeeded()) := hole(bool, "crates/storage-api/src/jobs.rs:804 Succeeded").
$report_fails_job(Job, Failed(Error, Retry)) := hole(bool, "crates/storage-api/src/jobs.rs:805 Failed").
$report_fails_job(Job, Deferred(Until)) := hole(bool, "crates/storage-api/src/jobs.rs:804 Deferred").
note $report_fails_job :: doc("rust crates/storage-api/src/jobs.rs:802-807 jobs::report_fails_job -- Whether reporting `report` for the job as leased ends it as failed: a failure without retry, or one on the last attempt of its policy.").

def $retry_delay_ms :: arrow(adt(strata.storage_api.jobs.RetryPolicy, []), [], arrow(u32, [], i64)).
$retry_delay_ms(Policy, Attempt) := hole(i64, "crates/storage-api/src/jobs.rs:118").
note $retry_delay_ms :: doc("rust crates/storage-api/src/jobs.rs:118-123 jobs::retry_delay_ms -- The delay before the attempt after attempt `attempt` (counted from one) failed: the first delay, doubled for each attempt after the first, never more than the maximum delay (SCH-013).").

def $run_expired :: arrow(adt(strata.storage_api.jobs.RunRecord, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.storage_api.schedules.AutomationRetention, []), [], bool))).
$run_expired(Run, Now, Retention) := hole(bool, "crates/storage-api/src/jobs.rs:916").
note $run_expired :: doc("rust crates/storage-api/src/jobs.rs:916-925 jobs::run_expired -- Whether an ended run is past its retention at `now`: ninety days after it ended (rec-workflow-run); its steps go with it.").

def $settle_problem :: arrow(adt(strata.storage_api.jobs.ExceptionRecord, []), [], arrow(bool, [], option(str))).
$settle_problem(Record, Release) := hole(option(str), "crates/storage-api/src/jobs.rs:943").
note $settle_problem :: doc("rust crates/storage-api/src/jobs.rs:943-960 jobs::settle_problem -- Why an exception record cannot be settled, or `None` when it can (contract settle-automation-exception): only a parked or dead-lettered record that is not settled yet, and only one that names a job when it is released. Releasing a parked event offers the event again, which this worker does not do: nothing parks events yet (D-519), so it is refused.").

def $start_job :: arrow(adt(strata.types.AutomationStart, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.storage_api.jobs.NewJob, []))).
$start_job(Start, Now) := hole(adt(strata.storage_api.jobs.NewJob, []), "crates/storage-api/src/jobs.rs:994").
note $start_job :: doc("rust crates/storage-api/src/jobs.rs:994-1015 jobs::start_job -- The job that starts the run a trigger asked for. Each event of each trigger has its job, with a run key or without: the worker, not the key of the job, decides that a repeated run key starts no run and writes a declined record (SCH-1536, D-6534), and that the runs of one key start in the order of their events (SCH-1534, D-6532).").

def $trigger_intake :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.TransitionResult, []), [], arrow(adt(strata.types.Timestamp, []), [], tuple(array(adt(strata.storage_api.jobs.NewJob, [])), array(adt(strata.storage_api.jobs.ExceptionRecord, [])))))).
$trigger_intake(Tenant, Transition, Now) := hole(tuple(array(adt(strata.storage_api.jobs.NewJob, [])), array(adt(strata.storage_api.jobs.ExceptionRecord, []))), "crates/storage-api/src/jobs.rs:971").
note $trigger_intake :: doc("rust crates/storage-api/src/jobs.rs:971-988 jobs::trigger_intake [rules: loop-as-recursion] [loops: L978 for carries jobs: ?, exceptions: ?; exits exhausted] -- The jobs and exception records a decided transition asks for: the hand-off from the kernel's trigger decision (SCH-004, D-6524, D-7200). This is the one place that reads it. Each trigger that starts a run for an event of the transition is an [`Effect::StartAutomation`]: it becomes one job, keyed by its run key when the automation has one (one run per key, WFL-1522) and else by its trigger and event, due now. Each trigger the kernel declined (the hop limit, a condition that could not be evaluated, a suspended or removed automation) is an [`Effect::DeclineAutomation`]: it becomes one declined exception record. [`crate::Commit::of`] writes both in the transaction of the transition.").

