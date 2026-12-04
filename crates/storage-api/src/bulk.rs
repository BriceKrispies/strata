//! Bulk jobs: batched load, update and delete with idempotency keys and progress records (D-8712,
//! SCL-040, SCL-041, SCH-150).
//!
//! A job is a list of record intents of one kind on one object type, taken from a [`BulkSource`]
//! in batches of at most the job's bound. The kernel decides a batch ([`strata_kernel::bulk`]); the
//! commits of its intents are applied in one transaction ([`Store::commit_batch`]) whose last
//! commit records the batch's idempotency key, `bulk:<job>:<batch>`, in the job's own scope
//! ([`job_scope`]): whoever resumes the job finds the batches committed before. Progress is a
//! document of the tenant (kind [`PROGRESS_KIND`]) written after each batch.
//!
//! **Resuming.** A job that stopped anywhere is run again with the same id and source. A batch
//! whose key is recorded was committed whole and is skipped; any other batch was not committed at
//! all, and is decided again. So a crash costs at most the batch in flight, and no record is
//! created twice. The progress document may lag the commits by one batch; the keys decide.
//!
//! **Maintained structures.** The first step of a job withdraws, in a step of its own, the upkeep
//! of every structure kept over the job's object type ([`Maintained`]): commits of the job do not
//! maintain it, and reads take the scan path. The last step rebuilds each one, and its ready
//! commit is the tenant's revision then. Record indexes ([`RecordIndexes`]) are wired here; a
//! maintained summary or a projection registers its own [`Maintained`].
//!
//! **A job that stops for good** (a refused batch, or [`abandon`] by an operator) rebuilds what it
//! withdrew before it is left `Failed`; a crash during that rebuild is finished by the next run.

use crate::{canon, Commit, Generation, IdempotencyEntry, Store, StoreError, StoreResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use strata_kernel::bulk::{batch_needs, decide_batch};
pub use strata_kernel::bulk::{BatchSpec, BulkKind, MAX_BATCH_CHANGES};
use strata_kernel::ext::*;
use strata_kernel::{
    Context, DomainError, ErrorKind, Intent, ObjectTypeId, StateDelta, StateNeed, TenantId,
    Transition,
};

/// The document kind of a job's progress record.
pub const PROGRESS_KIND: &str = "bulk-job";

/// How long a batch's idempotency key is kept: long enough for any resume to find it.
pub const BATCH_KEY_RETENTION_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// The most times a batch is decided again after a lost race or a need it lacked.
const MAX_ATTEMPTS: u32 = 16;

/// The intents of a job, by batch: deterministic, so a resumed job sees the same batches.
pub trait BulkSource {
    /// How many intents the job has.
    fn total(&self) -> u64;
    /// The intents `start .. start + count` of the job.
    fn items(&self, start: u64, count: u32) -> Vec<Intent>;
}

/// A list of intents held in memory.
impl BulkSource for Vec<Intent> {
    fn total(&self) -> u64 {
        self.len() as u64
    }

    fn items(&self, start: u64, count: u32) -> Vec<Intent> {
        self.iter()
            .skip(start as usize)
            .take(count as usize)
            .cloned()
            .collect()
    }
}

/// A structure kept over the records of an object type, whose upkeep a bulk job defers: record
/// indexes now, maintained summaries and projections when they register one.
pub trait Maintained: Send + Sync {
    /// The name the progress record keeps.
    fn name(&self) -> &str;
    /// Stop keeping the structure over `object`; reads that would use it take the scan path.
    fn withdraw(
        &self,
        store: &dyn Store,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<()>;
    /// Build the structure over `object` from the records and make it ready again.
    fn rebuild(
        &self,
        store: &dyn Store,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<()>;
}

/// The record index of a type: equality, range and pair pages.
pub struct RecordIndexes;

impl Maintained for RecordIndexes {
    fn name(&self) -> &str {
        "record-index"
    }

    fn withdraw(
        &self,
        store: &dyn Store,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<()> {
        store.index_withdraw(tenant, object)
    }

    fn rebuild(
        &self,
        store: &dyn Store,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<()> {
        store.index_rebuild(tenant, object).map(|_| ())
    }
}

/// The maintained summaries over a type (D-8707). Every batch's commits carry their summary
/// changes, and summary deltas commute, so a job withdraws nothing; the rebuild step recounts each
/// ready summary over the type from every record and refuses the job's end on a difference.
pub struct Summaries;

/// The records one recount page reads.
const RECOUNT_PAGE: u32 = 5_000;

impl Maintained for Summaries {
    fn name(&self) -> &str {
        "summaries"
    }

    fn withdraw(
        &self,
        _store: &dyn Store,
        _tenant: &TenantId,
        _object: &ObjectTypeId,
    ) -> StoreResult<()> {
        Ok(())
    }

    fn rebuild(
        &self,
        store: &dyn Store,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<()> {
        let Some(held) = store.load(tenant, &[])?.tenant else {
            return Ok(());
        };
        let keys: Vec<String> = strata_kernel::summary::declared(&held.schema)
            .into_iter()
            .filter(|(_, d)| d.query.object == *object)
            .map(|(key, _)| key)
            .collect();
        for key in keys {
            // A commit landing between pages is a conflict: count again, a few times.
            let mut tries = 0;
            let found = loop {
                match crate::summaries::recount(store, tenant, &key, RECOUNT_PAGE) {
                    Err(StoreError::Conflict { .. }) if tries < 4 => tries += 1,
                    other => break other?,
                }
            };
            let Some(found) = found else { continue };
            // A summary not ready rebuilds itself on the next commit that holds its type.
            if found.held.as_ref().is_some_and(|h| h.ready) && !found.equal() {
                return Err(StoreError::Corrupt(format!(
                    "summary {key} differs from its recount after a bulk job: {:?}",
                    found.differences()
                )));
            }
        }
        Ok(())
    }
}

/// The structures every job defers: the record indexes and the maintained summaries. A tenant
/// with projections adds them (`strata_projections::bulk::maintained`).
pub fn standard_maintained() -> Vec<Box<dyn Maintained>> {
    vec![Box::new(RecordIndexes), Box::new(Summaries)]
}

/// Where a job is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Withdrawing,
    Batches,
    Rebuilding,
    Done,
    /// A change was refused; the job stops at the batch that holds it.
    Failed {
        batch: u64,
        reason: String,
    },
}

/// The progress record of a job.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub job: String,
    pub spec: BatchSpec,
    pub total: u64,
    pub phase: Phase,
    /// The first batch not known to be committed.
    pub next_batch: u64,
    /// The intents of the committed batches.
    pub done: u64,
    /// The structures withdrawn, and those rebuilt, by name.
    pub withdrawn: Vec<String>,
    pub rebuilt: Vec<String>,
    /// Batches found committed when the job was resumed: work a crash did not lose.
    pub skipped: u64,
}

impl Progress {
    pub fn batches(&self) -> u64 {
        self.total.div_ceil(u64::from(self.spec.bound))
    }
}

/// The points a test may stop a job at, to stand for a crash there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    /// Every structure withdrawn, the progress record not yet written.
    Withdrawn,
    /// Batch `n` decided, not committed.
    BeforeCommit(u64),
    /// Batch `n` committed, its progress not yet written.
    AfterCommit(u64),
    /// Structure `n` of the list rebuilt, the progress record not yet written.
    Rebuilt(usize),
    /// A batch refused and the job recorded as failed, nothing rebuilt yet.
    Failed,
}

/// Why a job did not finish.
#[derive(Debug)]
pub enum BulkError {
    Store(StoreError),
    /// A change of a batch, or the batch itself, was refused by the kernel.
    Refused {
        batch: u64,
        error: DomainError,
    },
    /// The job cannot run: the reason says why.
    Invalid(String),
    /// The hook stopped the job at this point.
    Stopped(Point),
}

impl From<StoreError> for BulkError {
    fn from(error: StoreError) -> Self {
        BulkError::Store(error)
    }
}

impl std::fmt::Display for BulkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BulkError::Store(error) => write!(f, "{error}"),
            BulkError::Refused { batch, error } => {
                write!(f, "batch {batch} refused: {}", error.describe())
            }
            BulkError::Invalid(why) => write!(f, "{why}"),
            BulkError::Stopped(point) => write!(f, "stopped at {point:?}"),
        }
    }
}

/// One bulk job over a store.
pub struct BulkJob<'a> {
    pub store: &'a dyn Store,
    /// Letters, digits, `-` and `_`: it is part of every batch's idempotency key.
    pub id: String,
    pub spec: BatchSpec,
    /// The tenant, the principal the changes are decided for, and the time they are made at.
    pub ctx: Context,
    pub maintained: Vec<Box<dyn Maintained>>,
    /// Called at each [`Point`]; `false` stops the job there.
    pub hook: Option<&'a dyn Fn(Point) -> bool>,
}

/// The idempotency key of batch `n` of job `id`.
pub fn batch_key(id: &str, n: u64) -> String {
    format!("bulk:{id}:{n}")
}

/// The scope a job's batch keys are recorded in: the job's, not the principal's, so a job resumed
/// by another principal finds its committed batches (SCL-040). No principal scope starts so.
pub fn job_scope(id: &str) -> String {
    format!("bulk-job:{id}")
}

/// The progress record of job `id`, if it has one.
pub fn progress(store: &dyn Store, tenant: &TenantId, id: &str) -> StoreResult<Option<Progress>> {
    match store.doc_get(tenant, PROGRESS_KIND, id)? {
        None => Ok(None),
        Some(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| StoreError::Corrupt(format!("bulk job {id}: {e}"))),
    }
}

impl BulkJob<'_> {
    fn stop(&self, point: Point) -> Result<(), BulkError> {
        match self.hook {
            Some(hook) if !hook(point) => Err(BulkError::Stopped(point)),
            _ => Ok(()),
        }
    }

    fn save(&self, progress: &Progress) -> StoreResult<()> {
        let text = serde_json::to_string(progress)
            .map_err(|e| StoreError::Invalid(format!("bulk progress: {e}")))?;
        self.store
            .doc_put(&self.ctx.tenant, PROGRESS_KIND, &self.id, &text, false)
            .map(|_| ())
    }

    /// Run the job to its end, or resume it from its progress record and the recorded batch keys.
    pub fn run(&self, source: &dyn BulkSource) -> Result<Progress, BulkError> {
        let tenant = &self.ctx.tenant;
        if self.id.is_empty()
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(BulkError::Invalid(format!(
                "a bulk job id is letters, digits, - and _, not {:?}",
                self.id
            )));
        }
        strata_kernel::bulk::check_batch(&self.spec, &[])
            .map_err(|error| BulkError::Refused { batch: 0, error })?;
        let segmented = self
            .store
            .segment_catalog(tenant)?
            .into_iter()
            .any(|segment| segment.subject == self.spec.object);
        if segmented {
            return Err(BulkError::Invalid(format!(
                "{} is the subject type of a segment, whose memberships a bulk job does not move",
                self.spec.object
            )));
        }
        let mut progress = match progress(self.store, tenant, &self.id)? {
            Some(held) => {
                if held.spec != self.spec || held.total != source.total() {
                    return Err(BulkError::Invalid(format!(
                        "bulk job {} was started with another declaration or source",
                        self.id
                    )));
                }
                held
            }
            None => {
                let fresh = Progress {
                    job: self.id.clone(),
                    spec: self.spec.clone(),
                    total: source.total(),
                    phase: Phase::Withdrawing,
                    next_batch: 0,
                    done: 0,
                    withdrawn: Vec::new(),
                    rebuilt: Vec::new(),
                    skipped: 0,
                };
                self.save(&fresh)?;
                fresh
            }
        };
        if progress.phase == Phase::Done {
            return Ok(progress);
        }
        if matches!(progress.phase, Phase::Failed { .. }) {
            self.restore(&mut progress)?;
            return Ok(progress);
        }
        if progress.phase == Phase::Withdrawing {
            // Withdrawing twice changes nothing, so a crash here only repeats it.
            for structure in &self.maintained {
                structure.withdraw(self.store, tenant, &self.spec.object)?;
            }
            self.stop(Point::Withdrawn)?;
            progress.withdrawn = self.maintained.iter().map(|m| m.name().into()).collect();
            progress.phase = Phase::Batches;
            self.save(&progress)?;
        }
        if progress.phase == Phase::Batches {
            let bound = u64::from(self.spec.bound);
            while progress.next_batch < progress.batches() {
                let n = progress.next_batch;
                let start = n * bound;
                let count = bound.min(progress.total - start) as u32;
                match self.batch(source, n, start, count)? {
                    BatchOutcome::Committed => {}
                    BatchOutcome::Found => progress.skipped += 1,
                    BatchOutcome::Refused(error) => {
                        progress.phase = Phase::Failed {
                            batch: n,
                            reason: error.describe(),
                        };
                        self.save(&progress)?;
                        self.stop(Point::Failed)?;
                        self.restore(&mut progress)?;
                        return Err(BulkError::Refused {
                            batch: n,
                            error: *error,
                        });
                    }
                }
                progress.next_batch += 1;
                progress.done += u64::from(count);
                self.save(&progress)?;
            }
            progress.phase = Phase::Rebuilding;
            self.save(&progress)?;
        }
        if progress.phase == Phase::Rebuilding {
            self.restore(&mut progress)?;
            progress.phase = Phase::Done;
            self.save(&progress)?;
        }
        Ok(progress)
    }

    /// Rebuild every structure not yet rebuilt, recording each as it is done.
    fn restore(&self, progress: &mut Progress) -> Result<(), BulkError> {
        for (index, structure) in self.maintained.iter().enumerate() {
            if progress.rebuilt.iter().any(|name| name == structure.name()) {
                continue;
            }
            structure.rebuild(self.store, &self.ctx.tenant, &self.spec.object)?;
            self.stop(Point::Rebuilt(index))?;
            progress.rebuilt.push(structure.name().into());
            self.save(progress)?;
        }
        Ok(())
    }

    /// Commit batch `n`, or find it committed.
    fn batch(
        &self,
        source: &dyn BulkSource,
        n: u64,
        start: u64,
        count: u32,
    ) -> Result<BatchOutcome, BulkError> {
        let tenant = &self.ctx.tenant;
        let key = batch_key(&self.id, n);
        let scope = job_scope(&self.id);
        let items = source.items(start, count);
        let request_hash = canon::hash_of(&items);
        let mut extra: BTreeSet<StateNeed> = BTreeSet::new();
        for _ in 0..MAX_ATTEMPTS {
            if let Some(first) = self
                .store
                .idempotent_result(tenant, &scope, &key, self.ctx.now)?
            {
                if first.request_hash != request_hash {
                    return Err(BulkError::Invalid(format!(
                        "batch {n} of bulk job {} was committed with other changes",
                        self.id
                    )));
                }
                return Ok(BatchOutcome::Found);
            }
            let header = self.store.load_at(tenant, &[])?;
            let Some(generation) = header.generation else {
                return Err(BulkError::Invalid(format!(
                    "tenant {tenant} does not exist"
                )));
            };
            let schema = header.state.tenant.as_deref().map(|t| t.schema.clone());
            let mut wanted: BTreeSet<StateNeed> =
                batch_needs(schema.as_deref(), &items).into_iter().collect();
            wanted.extend(extra.iter().cloned());
            let list: Vec<StateNeed> = wanted.iter().cloned().collect();
            let loaded = self.store.load_at(tenant, &list)?;
            if loaded.generation != Some(generation) {
                continue;
            }
            let more: BTreeSet<StateNeed> = items
                .iter()
                .flat_map(|item| strata_kernel::refine_needs(&loaded.state, item))
                .filter(|need| !wanted.contains(need))
                .collect();
            if !more.is_empty() {
                extra.extend(more);
                continue;
            }
            let ctx = Context {
                idempotency_key: None,
                ..self.ctx.clone()
            };
            let transitions = match decide_batch(&loaded.state, &ctx, &self.spec, &items) {
                Ok(transitions) => transitions,
                Err(DomainError {
                    kind: ErrorKind::InsufficientState,
                    missing: Some(need),
                    ..
                }) if !extra.contains(&need) => {
                    extra.insert(need);
                    continue;
                }
                Err(error) => return Ok(BatchOutcome::Refused(Box::new(error))),
            };
            let commits = commits_of(&items, &ctx, &transitions, generation, &scope, &key);
            self.stop(Point::BeforeCommit(n))?;
            match self.store.commit_batch(&commits) {
                Ok(_) => {
                    self.stop(Point::AfterCommit(n))?;
                    return Ok(BatchOutcome::Committed);
                }
                Err(StoreError::Conflict { .. }) => continue,
                Err(error) => return Err(error.into()),
            }
        }
        Err(BulkError::Store(StoreError::Unavailable(format!(
            "batch {n} of bulk job {} lost {MAX_ATTEMPTS} races",
            self.id
        ))))
    }
}

/// The operator's way out of a job that will not be run to its end: it is left `Failed` with
/// `reason`, and every structure it withdrew is rebuilt, so reads use them again. A finished job is
/// left as it is. Running the job again afterwards changes nothing.
pub fn abandon(
    store: &dyn Store,
    ctx: &Context,
    id: &str,
    maintained: Vec<Box<dyn Maintained>>,
    reason: &str,
) -> Result<Progress, BulkError> {
    let Some(mut held) = progress(store, &ctx.tenant, id)? else {
        return Err(BulkError::Invalid(format!("no bulk job {id}")));
    };
    let job = BulkJob {
        store,
        id: id.to_string(),
        spec: held.spec.clone(),
        ctx: ctx.clone(),
        maintained,
        hook: None,
    };
    if held.phase == Phase::Done {
        return Ok(held);
    }
    if !matches!(held.phase, Phase::Failed { .. }) {
        held.phase = Phase::Failed {
            batch: held.next_batch,
            reason: reason.to_string(),
        };
        job.save(&held)?;
    }
    job.restore(&mut held)?;
    Ok(held)
}

enum BatchOutcome {
    Committed,
    Found,
    Refused(Box<DomainError>),
}

/// The commits of a decided batch: one per intent, each naming the generation the one before it
/// leaves, the last one recording the batch's key.
pub fn commits_of(
    items: &[Intent],
    ctx: &Context,
    transitions: &[Transition],
    generation: Generation,
    scope: &str,
    key: &str,
) -> Vec<Commit> {
    let mut expected = generation;
    let mut commits: Vec<Commit> = items
        .iter()
        .zip(transitions)
        .map(|(intent, transition)| {
            let commit = Commit::of(intent, ctx, transition, Some(expected));
            expected = expected.raised();
            commit
        })
        .collect();
    if let (Some(last), Some(decided)) = (commits.last_mut(), transitions.last()) {
        last.idempotency = Some(IdempotencyEntry {
            principal: scope.to_string(),
            key: key.to_string(),
            request_hash: canon::hash_of(&items),
            recorded_at: ctx.now,
            retention_ms: BATCH_KEY_RETENTION_MS,
            result: Transition {
                delta: StateDelta {
                    ops: Vec::new(),
                    ..decided.delta.clone()
                },
                events: Vec::new(),
                effects: Vec::new(),
                evidence: Vec::new(),
                output: decided.output.clone(),
            },
        });
    }
    commits
}

/// Check that `commits` chain: one tenant, each based on the revision the one before it makes,
/// naming the generation the one before it leaves. Shared by the adapters' [`Store::commit_batch`].
pub fn check_chain(commits: &[Commit]) -> StoreResult<()> {
    for pair in commits.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let chained = a.delta.tenant == b.delta.tenant
            && b.delta.base_revision == Some(a.delta.new_revision)
            && match (a.expected_generation, b.expected_generation) {
                (Some(x), Some(y)) => y == x.raised(),
                _ => false,
            };
        if !chained {
            return Err(StoreError::Invalid(
                "the commits of a batch do not follow one another".into(),
            ));
        }
    }
    Ok(())
}
