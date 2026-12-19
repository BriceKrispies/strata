module strata.substrate.staged.

type $Approval :: Approval(owner: str, stages_allowed: int, valid_until: i64).
derive $Approval :: [eq].
note $Approval :: doc("rust crates/substrate/src/staged.rs:24 staged::Approval -- The approval an owner records for a staged job: who approved it, for how many stages and until when. The tenant's configuration bounds both.").
type $StagingPolicy :: StagingPolicy(max_stages: int, approval_period_ms: i64, abandon_security_upgrades: bool).
derive $StagingPolicy :: [eq].
note $StagingPolicy :: doc("rust crates/substrate/src/staged.rs:32 staged::StagingPolicy -- The tenant's configuration of staged jobs.").
type $JobState :: Running() | Stopped(since: i64) | Done() | Abandoned(reason: str).
derive $JobState :: [eq].
note $JobState :: doc("rust crates/substrate/src/staged.rs:43 staged::JobState -- Where a job is.").
type $StagedJob :: StagedJob(product: str, installed: option(adt(strata.substrate.product.InstalledRecord, [])), plan: adt(strata.substrate.stages.StagePlan, []), security: bool, committed: int, approval: adt(strata.substrate.staged.Approval, []), state: adt(strata.substrate.staged.JobState, [])).
derive $StagedJob :: [eq].
note $StagedJob :: doc("rust crates/substrate/src/staged.rs:56 staged::StagedJob -- A staged job for one product.").
type $Authority :: Authority(principal: str, is_owner: bool, stepped_up: bool).
derive $Authority :: [eq].
note $Authority :: doc("rust crates/substrate/src/staged.rs:73 staged::Authority -- Who asks for something: the owner, with a session that has authenticated recently, or no one.").
type $StepFailure :: SchemaConflict() | Refused(str).
derive $StepFailure :: [eq].
note $StepFailure :: doc("rust crates/substrate/src/staged.rs:81 staged::StepFailure -- What a commit of one stage reports when it fails.").
type $StagedError :: BaseMoved(str) | InProgress(str) | NotAllowed(str) | Refused(str) | WrongState(str).
derive $StagedError :: [eq].
note $StagedError :: doc("rust crates/substrate/src/staged.rs:90 staged::StagedError -- Why a staged step did not happen.").
type $Notice :: Notice(product: str, detail: str).
derive $Notice :: [eq].
note $Notice :: doc("rust crates/substrate/src/staged.rs:122 staged::Notice -- What a finished call tells its caller to record and to notify.").
type $AbandonBy :: Owner(adt(strata.substrate.staged.Authority, [])) | PreAuthorised() | Expired().
derive $AbandonBy :: [eq].
note $AbandonBy :: doc("rust crates/substrate/src/staged.rs:271 staged::AbandonBy -- Why an abandon happens.").

def $DEFAULT_APPROVAL_PERIOD_MS :: arrow(unit, [], i64).
$DEFAULT_APPROVAL_PERIOD_MS(Unit) := lit(i64(604800000)).
note $DEFAULT_APPROVAL_PERIOD_MS :: doc("rust crates/substrate/src/staged.rs:420-420 staged::DEFAULT_APPROVAL_PERIOD_MS [rules: const-as-unit-arrow] -- How long an approval of a staged job stands when the caller gives no period (7 days).").

def $StagedError.bundle_error :: arrow(adt(strata.substrate.staged.StagedError, []), [], option(adt(strata.substrate.product.BundleError, []))).
$StagedError.bundle_error(BaseMoved(F1)) := hole(option(adt(strata.substrate.product.BundleError, [])), "crates/substrate/src/staged.rs:107 BaseMoved").
$StagedError.bundle_error(InProgress(F1)) := hole(option(adt(strata.substrate.product.BundleError, [])), "crates/substrate/src/staged.rs:111 InProgress").
$StagedError.bundle_error(NotAllowed(F1)) := hole(option(adt(strata.substrate.product.BundleError, [])), "crates/substrate/src/staged.rs:115 NotAllowed").
$StagedError.bundle_error(Refused(F1)) := hole(option(adt(strata.substrate.product.BundleError, [])), "crates/substrate/src/staged.rs:115 Refused").
$StagedError.bundle_error(WrongState(F1)) := hole(option(adt(strata.substrate.product.BundleError, [])), "crates/substrate/src/staged.rs:115 WrongState").
note $StagedError.bundle_error :: doc("rust crates/substrate/src/staged.rs:105-117 staged::StagedError::bundle_error -- The error as the bundle error the routes answer with, when there is one.").

def $abandon_plan :: arrow(adt(strata.substrate.staged.StagedJob, []), [], arrow(adt(strata.substrate.staged.AbandonBy, []), [], adt(strata.types.Result, [array(array(adt(strata.types.SchemaChange, []))), adt(strata.substrate.staged.StagedError, [])]))).
$abandon_plan(Job, By) := hole(adt(strata.types.Result, [array(array(adt(strata.types.SchemaChange, []))), adt(strata.substrate.staged.StagedError, [])]), "crates/substrate/src/staged.rs:284").
note $abandon_plan :: doc("rust crates/substrate/src/staged.rs:284-379 staged::abandon_plan [rules: loop-as-recursion] [loops: L314 for carries removals: array(tuple(str, adt(strata.types.SchemaChange, []))); exits exhausted, ? | L347 for carries owned: array(adt(strata.substrate.product.OwnedEntity, [])), commits: array(array(adt(strata.types.SchemaChange, []))); exits exhausted, ?] -- The schema changes that abandon a job, in commits of at most the cap. Each commit removes some of what the stages created, in dependency order (operations, then queries, views, workflows and templates, then object types and the staging role); the last commit restores the record at the version installed before the job. Intermediate records are at `<target>-abandon.<n>`.").

def $expire :: arrow(adt(strata.substrate.staged.StagedJob, []), [], arrow(i64, [], bool)).
$expire(Job, Now) := hole(bool, "crates/substrate/src/staged.rs:561").
note $expire :: doc("rust crates/substrate/src/staged.rs:561-563 staged::expire -- Abandons a stopped job whose approval period has passed (`Expired`). Returns whether it did.").

def $mark_abandoned :: arrow(adt(strata.substrate.staged.StagedJob, []), [], arrow(adt(strata.substrate.staged.AbandonBy, []), [], tuple(adt(strata.substrate.staged.Notice, []), adt(strata.substrate.staged.StagedJob, [])))).
$mark_abandoned(Job, By) := hole(tuple(adt(strata.substrate.staged.Notice, []), adt(strata.substrate.staged.StagedJob, [])), "crates/substrate/src/staged.rs:566").
note $mark_abandoned :: doc("rust crates/substrate/src/staged.rs:566-581 staged::mark_abandoned [rules: mut-threading] -- Marks a job abandoned once its commits have run, with what it recorded and whom to notify.").

def $pre_authorised_abandon :: arrow(adt(strata.substrate.staged.StagedJob, []), [], arrow(adt(strata.substrate.staged.StagingPolicy, []), [], arrow(bool, [], bool))).
$pre_authorised_abandon(Job, Policy, IncomingSecurity) := hole(bool, "crates/substrate/src/staged.rs:550").
note $pre_authorised_abandon :: doc("rust crates/substrate/src/staged.rs:550-558 staged::pre_authorised_abandon -- Whether a job approved under `policy` is abandoned by a pre-authorisation for an arriving upgrade: a stopped security job, when the owner pre-authorised it.").

def $refuse_while_staging :: arrow(option(adt(strata.substrate.staged.StagedJob, [])), [], adt(strata.types.Result, [unit, adt(strata.substrate.staged.StagedError, [])])).
$refuse_while_staging(Job) := hole(adt(strata.types.Result, [unit, adt(strata.substrate.staged.StagedError, [])]), "crates/substrate/src/staged.rs:148").
note $refuse_while_staging :: doc("rust crates/substrate/src/staged.rs:148-158 staged::refuse_while_staging -- Refuses a change to a product that has a staged job still open (`upgrade.in-progress`). An abandon is not refused by this; it is the way out.").

def $removal_of :: arrow(adt(strata.substrate.product.OwnedEntity, []), [], adt(strata.types.Result, [adt(strata.types.SchemaChange, []), adt(strata.substrate.staged.StagedError, [])])).
$removal_of(Entity) := hole(adt(strata.types.Result, [adt(strata.types.SchemaChange, []), adt(strata.substrate.staged.StagedError, [])]), "crates/substrate/src/staged.rs:381").
note $removal_of :: doc("rust crates/substrate/src/staged.rs:381-404 staged::removal_of").

def $removal_rank :: arrow(str, [], u8).
$removal_rank(Kind) := hole(u8, "crates/substrate/src/staged.rs:407").
note $removal_rank :: doc("rust crates/substrate/src/staged.rs:407-417 staged::removal_rank -- Removal order: what refers to others first.").

def $resume :: arrow(adt(strata.substrate.staged.StagedJob, []), [], arrow(adt(strata.substrate.staged.Authority, []), [], arrow(adt(strata.substrate.staged.Approval, []), [], arrow(i64, [], tuple(adt(strata.types.Result, [unit, adt(strata.substrate.staged.StagedError, [])]), adt(strata.substrate.staged.StagedJob, [])))))).
$resume(Job, Authority, Approval, Now) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.substrate.staged.StagedError, [])]), adt(strata.substrate.staged.StagedJob, [])), "crates/substrate/src/staged.rs:239").
note $resume :: doc("rust crates/substrate/src/staged.rs:239-267 staged::resume [rules: mut-threading] -- Resumes a stopped job under a new approval. Only an owner with step-up may resume it.").

def $start :: arrow(str, [], arrow(adt(strata.substrate.stages.StagePlan, []), [], arrow(option(adt(strata.substrate.product.InstalledRecord, [])), [], arrow(adt(strata.substrate.staged.Approval, []), [], arrow(bool, [], adt(strata.substrate.staged.StagedJob, [])))))).
$start(Product, Plan, Installed, Approval, Security) := hole(adt(strata.substrate.staged.StagedJob, []), "crates/substrate/src/staged.rs:128").
note $start :: doc("rust crates/substrate/src/staged.rs:128-144 staged::start -- Starts a job for an approved plan. The plan's stages are the approved diff.").

