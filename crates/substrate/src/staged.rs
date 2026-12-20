//! The staged job of a product upgrade over the cap (D-DS-16, WG-5472): the approved stages are
//! committed one at a time under the approving owner's recorded approval, which is bounded in the
//! number of stages and in time by the tenant's configuration; a stopped job is resumed only by an
//! owner with step-up; each stage re-checks the remaining plan against the approved diff; and a
//! job is abandoned by its owner (step-up), by a pre-authorisation for a security upgrade, or
//! automatically once its approval period has passed. Abandon removes what the stages created,
//! the staging role included, and restores the record at the version installed before the job.
//!
//! This module decides and orders; the backend supplies the commits, the stored job and the
//! notifications. The job is held in memory here and is serialised by its caller.
//!
//! Implements: D-DS-16, WG-5472.

use crate::product::{
    run_planned, BundleError, BundleErrorKind, InstalledRecord, Planned, ProductInstall,
    ProductInstallError, ProductTarget,
};
use crate::stages::{plan_stages, Stage, StagePlan};
use strata_kernel::*;

/// The approval an owner records for a staged job: who approved it, for how many stages and until
/// when. The tenant's configuration bounds both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub owner: String,
    pub stages_allowed: usize,
    pub valid_until: i64,
}

/// The tenant's configuration of staged jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StagingPolicy {
    /// The most stages one approval covers.
    pub max_stages: usize,
    /// How long an approval stands, in milliseconds from the approval.
    pub approval_period_ms: i64,
    /// Whether the owner has pre-authorised "abandon then apply" for security upgrades.
    pub abandon_security_upgrades: bool,
}

/// Where a job is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobState {
    /// Committing stages under an approval.
    Running,
    /// The approval ran out of stages or time before the plan ended; only a resume continues it.
    Stopped { since: i64 },
    /// The last stage committed; the product records the target version.
    Done,
    /// Abandoned: what the stages created is removed and the record restored.
    Abandoned { reason: String },
}

/// A staged job for one product.
#[derive(Clone, Debug, PartialEq)]
pub struct StagedJob {
    pub product: String,
    /// The record installed before the job, or none for a first install: abandon restores it, or
    /// removes the product when there was none.
    pub installed: Option<InstalledRecord>,
    /// The approved plan. Its last stage records the target version.
    pub plan: StagePlan,
    /// Whether the upgrade is tagged security (pre-authorised abandon applies to it).
    pub security: bool,
    /// How many stages have committed.
    pub committed: usize,
    pub approval: Approval,
    pub state: JobState,
}

/// Who asks for something: the owner, with a session that has authenticated recently, or no one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Authority {
    pub principal: String,
    pub is_owner: bool,
    pub stepped_up: bool,
}

/// What a commit of one stage reports when it fails.
#[derive(Debug, PartialEq, Eq)]
pub enum StepFailure {
    /// Another change committed first: the stage is planned again once.
    SchemaConflict,
    /// The kernel refused the stage.
    Refused(String),
}

/// Why a staged step did not happen.
#[derive(Debug, PartialEq, Eq)]
pub enum StagedError {
    /// `product.base-moved`: the remaining plan no longer matches the approved diff.
    BaseMoved(String),
    /// `upgrade.in-progress`: the product has a staged job, which only its owner may abandon.
    InProgress(String),
    /// The caller may not resume or abandon the job (not an owner, or no step-up).
    NotAllowed(String),
    /// A stage the kernel refused.
    Refused(String),
    /// The job is not in the state the call needs.
    WrongState(String),
}

impl StagedError {
    /// The error as the bundle error the routes answer with, when there is one.
    pub fn bundle_error(&self) -> Option<BundleError> {
        match self {
            StagedError::BaseMoved(m) => Some(BundleError {
                kind: BundleErrorKind::BaseMoved,
                message: format!("product.base-moved: {m}"),
            }),
            StagedError::InProgress(m) => Some(BundleError {
                kind: BundleErrorKind::InProgress,
                message: format!("upgrade.in-progress: {m}"),
            }),
            _ => None,
        }
    }
}

/// What a finished call tells its caller to record and to notify.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub product: String,
    pub detail: String,
}

/// Starts a job for an approved plan. The plan's stages are the approved diff.
pub fn start(
    product: &str,
    plan: StagePlan,
    installed: Option<InstalledRecord>,
    approval: Approval,
    security: bool,
) -> StagedJob {
    StagedJob {
        product: product.to_string(),
        installed,
        plan,
        security,
        committed: 0,
        approval,
        state: JobState::Running,
    }
}

/// Refuses a change to a product that has a staged job still open (`upgrade.in-progress`). An
/// abandon is not refused by this; it is the way out.
pub fn refuse_while_staging(job: Option<&StagedJob>) -> Result<(), StagedError> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nms_app::nm_export_staged__refuse_while_staging(crate::nm_bridge::to(&job))
    }))
}

/// Commits the approved stages in order, while the approval stands. `replan` plans the upgrade
/// again against the current tenant (`None` when it now fits one commit); `commit` runs one stage.
/// Each stage first checks that the remaining plan matches the approved one. A `SchemaConflict` is
/// planned again once; a second conflict, or a different plan, is `product.base-moved`.
pub fn run(
    job: &mut StagedJob,
    now: i64,
    replan: &mut dyn FnMut(&StagedJob) -> Result<Option<StagePlan>, BundleError>,
    commit: &mut dyn FnMut(&Stage) -> Result<(), StepFailure>,
) -> Result<(), StagedError> {
    if !matches!(job.state, JobState::Running) {
        return Err(StagedError::WrongState(format!(
            "the job of {} is not running",
            job.product
        )));
    }
    while job.committed < job.plan.stages.len() {
        if now > job.approval.valid_until {
            job.state = JobState::Stopped { since: now };
            return Ok(());
        }
        if job.committed >= job.approval.stages_allowed {
            job.state = JobState::Stopped { since: now };
            return Ok(());
        }
        check_remaining(job, replan)?;
        let stage = job.plan.stages[job.committed].clone();
        match commit(&stage) {
            Ok(()) => {}
            Err(StepFailure::SchemaConflict) => {
                check_remaining(job, replan)?;
                match commit(&stage) {
                    Ok(()) => {}
                    Err(StepFailure::SchemaConflict) => {
                        return Err(StagedError::BaseMoved(format!(
                            "the stage {} conflicted twice; the upgrade is planned again",
                            stage.version
                        )))
                    }
                    Err(StepFailure::Refused(m)) => return Err(StagedError::Refused(m)),
                }
            }
            Err(StepFailure::Refused(m)) => return Err(StagedError::Refused(m)),
        }
        job.committed += 1;
    }
    job.state = JobState::Done;
    Ok(())
}

/// The re-check of a stage: the plan made now must hold the same stages from the next one on as
/// the approved plan does (`product.base-moved` otherwise).
fn check_remaining(
    job: &StagedJob,
    replan: &mut dyn FnMut(&StagedJob) -> Result<Option<StagePlan>, BundleError>,
) -> Result<(), StagedError> {
    let fresh = replan(job).map_err(|e| StagedError::BaseMoved(e.message))?;
    let Some(fresh) = fresh else {
        return Err(StagedError::BaseMoved(
            "the upgrade fits one commit now, so it is not the approved plan".to_string(),
        ));
    };
    let approved = &job.plan.stages[job.committed..];
    let now = &fresh.stages[job.committed.min(fresh.stages.len())..];
    if approved.len() != now.len()
        || approved
            .iter()
            .zip(now)
            .any(|(a, b)| a.version != b.version || a.changes != b.changes)
    {
        return Err(StagedError::BaseMoved(format!(
            "the remaining stages of {} differ from the approved diff",
            job.product
        )));
    }
    Ok(())
}

/// Resumes a stopped job under a new approval. Only an owner with step-up may resume it.
pub fn resume(
    job: &mut StagedJob,
    authority: &Authority,
    approval: Approval,
    now: i64,
) -> Result<(), StagedError> {
    let r = crate::nm_bridge::call(|| {
        nms_app::nm_export_staged__resume(
            crate::nm_bridge::to(job),
            crate::nm_bridge::to(authority),
            crate::nm_bridge::to(&approval),
            crate::nm_bridge::to(&now),
        )
    });
    *job = crate::nm_bridge::of(&r.f_1);
    crate::nm_bridge::of(&r.f_0)
}

/// Why an abandon happens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbandonBy {
    /// The owner asked for it, with step-up (exempt from `upgrade.in-progress`).
    Owner(Authority),
    /// A security upgrade arrived while the job was stopped, under a pre-authorisation.
    PreAuthorised,
    /// The approval period passed while the job was stopped.
    Expired,
}

/// The schema changes that abandon a job, in commits of at most the cap. Each commit removes some
/// of what the stages created, in dependency order (operations, then queries, views, workflows and
/// templates, then object types and the staging role); the last commit restores the record at the
/// version installed before the job. Intermediate records are at `<target>-abandon.<n>`.
pub fn abandon_plan(
    job: &StagedJob,
    by: &AbandonBy,
) -> Result<Vec<Vec<SchemaChange>>, StagedError> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nms_app::nm_export_staged__abandon_plan(crate::nm_bridge::to(job), crate::nm_bridge::to(by))
    }))
}

/// How long an approval of a staged job stands when the caller gives no period (7 days).
pub const DEFAULT_APPROVAL_PERIOD_MS: i64 = 7 * 86_400_000;

/// Runs a planned product change the way the platform installs and upgrades a product. A change
/// that fits one commit runs as [`run_planned`] runs it. A change over the cap is planned in stages
/// ([`plan_stages`]) and run as a staged job whose approval covers all of its stages, under the
/// target's principal. The stages commit one after another through `execute`; nothing else commits
/// between them on this path, so the approved plan is the plan the commits make. The backend's job
/// runner, which shares the tenant with others, re-plans before each stage instead.
pub fn run_planned_staged<E: std::fmt::Display>(
    planned: Planned,
    target: &ProductTarget<'_>,
    execute: &mut dyn FnMut(Context, Intent) -> Result<Output, E>,
) -> Result<ProductInstall, ProductInstallError<E>> {
    let change = match &planned {
        Planned::Change(change) => change.as_ref().clone(),
        Planned::Unchanged { .. } => return run_planned(planned, target, execute),
    };
    let Some(record) = change.record.clone() else {
        return run_planned(planned, target, execute);
    };
    let product = record.product.clone();
    let installed = target
        .installed
        .filter(|held| held.product == product)
        .cloned()
        .or_else(|| InstalledRecord::of(target.schema, &product));
    let plan = match plan_stages(&change, &product, installed.as_ref(), target.schema) {
        Ok(None) => return run_planned(planned, target, execute),
        Ok(Some(plan)) => plan,
        Err(error) => return Err(ProductInstallError::Refused(error)),
    };
    let approved = plan.clone();
    let owner = match &target.principal {
        Principal::User(id) => id.0.clone(),
        other => format!("{other:?}"),
    };
    let mut job = start(
        &product,
        plan,
        installed,
        Approval {
            owner,
            stages_allowed: approved.stages.len(),
            valid_until: target.now.saturating_add(DEFAULT_APPROVAL_PERIOD_MS),
        },
        false,
    );
    let first = approved.stages.first().map(|s| s.version.clone());
    let mut failure: Option<E> = None;
    let mut schema_version: Option<u64> = None;
    let result = run(
        &mut job,
        target.now,
        &mut |_| Ok(Some(approved.clone())),
        &mut |stage| {
            let ctx = Context {
                tenant: target.tenant.clone(),
                principal: target.principal.clone(),
                session: None,
                now: Timestamp(target.now),
                // The history shows the version the product reaches, not its internal stages.
                correlation: format!("{}:{}", change.step, change.version),
                verified_address: None,
                // A repeat of the key answers the first stage, so only the first stage carries it.
                idempotency_key: if first.as_deref() == Some(stage.version.as_str()) {
                    target.idempotency_key.clone()
                } else {
                    None
                },
                language: None,
                hop: None,
                agent: None,
            };
            let expected = if first.as_deref() == Some(stage.version.as_str()) {
                target.expected_version
            } else {
                None
            };
            let intent = Intent::ChangeSchema {
                changes: stage.changes.clone(),
                expected_version: expected,
                existing: ExistingData::Reject,
            };
            match execute(ctx, intent) {
                Ok(Output::Schema { version }) => {
                    schema_version = Some(version.0);
                    Ok(())
                }
                Ok(other) => Err(StepFailure::Refused(format!(
                    "{}: the executor returned {other:?}, not a schema version",
                    stage.version
                ))),
                Err(error) => {
                    let message = error.to_string();
                    failure = Some(error);
                    Err(StepFailure::Refused(message))
                }
            }
        },
    );
    match result {
        Ok(()) if matches!(job.state, JobState::Done) => Ok(ProductInstall::Applied {
            schema_version: schema_version.unwrap_or(target.schema.version.0),
            record: change.record.clone(),
        }),
        Ok(()) => Err(ProductInstallError::Refused(BundleError {
            kind: BundleErrorKind::InvalidBundle,
            message: format!("the staged upgrade of {product} stopped before its last stage"),
        })),
        Err(StagedError::Refused(message)) => match failure {
            Some(error) => Err(ProductInstallError::Step {
                step: change.step.clone(),
                error,
            }),
            None => Err(ProductInstallError::Refused(BundleError {
                kind: BundleErrorKind::InvalidBundle,
                message,
            })),
        },
        Err(other) => Err(ProductInstallError::Refused(
            other.bundle_error().unwrap_or(BundleError {
                kind: BundleErrorKind::InvalidBundle,
                message: format!("{other:?}"),
            }),
        )),
    }
}

/// Whether a job approved under `policy` is abandoned by a pre-authorisation for an arriving
/// upgrade: a stopped security job, when the owner pre-authorised it.
pub fn pre_authorised_abandon(
    job: &StagedJob,
    policy: &StagingPolicy,
    incoming_security: bool,
) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nms_app::nm_export_staged__pre_authorised_abandon(
            crate::nm_bridge::to(job),
            crate::nm_bridge::to(policy),
            crate::nm_bridge::to(&incoming_security),
        )
    }))
}

/// Abandons a stopped job whose approval period has passed (`Expired`). Returns whether it did.
pub fn expire(job: &StagedJob, now: i64) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nms_app::nm_export_staged__expire(crate::nm_bridge::to(job), crate::nm_bridge::to(&now))
    }))
}

/// Marks a job abandoned once its commits have run, with what it recorded and whom to notify.
pub fn mark_abandoned(job: &mut StagedJob, by: &AbandonBy) -> Notice {
    let r = crate::nm_bridge::call(|| {
        nms_app::nm_export_staged__mark_abandoned(
            crate::nm_bridge::to(job),
            crate::nm_bridge::to(by),
        )
    });
    *job = crate::nm_bridge::of(&r.f_1);
    crate::nm_bridge::of(&r.f_0)
}
