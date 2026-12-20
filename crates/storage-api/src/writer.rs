//! The batch of a tenant's writer (D-PERF-1, TWR-002, TWR-003, TWR-004, TWR-012).
//!
//! One writer decides a tenant's intents in the order it receives them. It takes everything that
//! waited while it was busy as one batch: it loads, in one generation of the tenant, the union of
//! what the intents of the batch need, decides each intent with the kernel on the state the ones
//! before it leave (each accepted delta laid over the loaded state, as a bulk job's batch is,
//! [`strata_kernel::bulk`]), and applies the commits of the batch in one write transaction
//! ([`Store::commit_batch`]). Every intent of the batch is answered only once that transaction is
//! durable, and a batch is applied whole or not at all.
//!
//! **What a batch may hold.** The overlay of the deltas is exact for records: a record a delta
//! puts or deletes is in the state the next decision reads. It is not for what is derived from
//! records the state does not hold: a page of records in index order (a delete can pull a record
//! that was not loaded into it), a maintained summary, the header (schema, members, settings,
//! ledger), and the idempotency record of a key. So an intent whose decision reads one of those,
//! when an earlier intent of the batch wrote it, closes the batch: it is decided first in the next
//! one, on the state the committed batch left. An intent is never refused or answered for that,
//! and no decision that is answered was made on anything but the state every intent before it
//! left. What a batch cannot lay over the state is decided alone, by the path one intent takes
//! ([`execute_admitting`]): a schema change (it reads the archive), a decision that creates jobs
//! (their admission reads the tenant's job counts), and every intent of a tenant that has
//! segments (their membership is decided on the stored state).
//!
//! **Failures.** A batch whose transaction fails with a conflict was decided on a generation
//! another commit replaced (a writer outside this one, such as a job worker): it is decided again
//! from a fresh load, and nothing of it was applied. A conflict that names another nonce is a
//! fence: another writer took the tenant over ([`Store::rotate_nonce`]) and every intent of the
//! batch is answered as not committed, for the caller to send to the tenant's writer. Any other
//! failure may have been written with its acknowledgement lost: the writer reads the tenant's
//! head, and answers the batch as committed when the head is the one the batch leaves, else as
//! not committed (TWR-004).

use crate::admission::JobAdmission;
use crate::{
    canon, execute_admitting, idempotency_scope_for, scope, segments, valid_idempotency_key,
    Commit, ExecuteError, Executed, Generation, Receipt, Store, StoreError,
    MAX_IDEMPOTENCY_KEY_LEN,
};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;
use strata_kernel::ext::*;
use strata_kernel::{
    apply_delta, Context, DomainError, ErrorKind, Intent, StateNeed, TenantId, Transition,
};

/// The most intents one batch decides.
pub const MAX_BATCH: usize = 256;
/// How often a batch is decided again after a commit outside the writer replaced its generation.
const MAX_ATTEMPTS: usize = 8;
/// How many rounds of loading what a decision found missing one batch may take.
const MAX_NEED_ROUNDS: usize = 32;

/// One intent the writer was given.
#[derive(Clone, Copy)]
pub struct Job<'a> {
    pub intent: &'a Intent,
    pub ctx: &'a Context,
    /// Past this instant the intent is not committed (see [`crate::execute_by`]).
    pub deadline: Option<Instant>,
}

/// What [`execute_batch`] did with the jobs it was given, in their order.
pub struct Outcome {
    pub results: Vec<Result<Executed, ExecuteError>>,
    /// A commit was refused because another writer took the tenant over.
    pub fenced: bool,
    /// The number of write transactions the jobs took.
    pub transactions: usize,
}

/// The refusal of an intent that was not committed because another writer now holds the tenant.
pub fn fenced_error() -> ExecuteError {
    ExecuteError::Store(StoreError::Unavailable(FENCED.into()))
}

const FENCED: &str =
    "the tenant is now written by another writer; nothing was committed, send the request again";

/// Whether `error` is [`fenced_error`]: the intent was certainly not committed, so a writer that
/// takes the tenant back may decide it again.
pub fn is_fenced(error: &ExecuteError) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nma_app::nm_export_writer__is_fenced(crate::nm_bridge::to(error))
    }))
}

/// Decide and commit `jobs`, intents of one tenant in the order they were received, in as few
/// write transactions as the rules above allow. `epoch` is the nonce the writer drew when it took
/// the tenant over ([`Store::rotate_nonce`]): a tenant found under another nonce has been taken
/// over by another writer, and nothing is committed (TWR-001).
pub fn execute_batch(
    store: &dyn Store,
    jobs: &[Job<'_>],
    admission: Option<&dyn JobAdmission>,
    epoch: Option<u128>,
) -> Outcome {
    let mut results: Vec<Option<Result<Executed, ExecuteError>>> = vec![None; jobs.len()];
    let mut fenced = false;
    let mut transactions = 0;
    let mut next = 0;
    while next < jobs.len() {
        if fenced {
            results[next] = Some(Err(fenced_error()));
            next += 1;
            continue;
        }
        let round = round(store, &jobs[next..], admission, epoch);
        fenced |= round.fenced;
        transactions += round.transactions;
        debug_assert!(
            !round.results.is_empty(),
            "a round answers at least one job"
        );
        for result in round.results {
            results[next] = Some(result);
            next += 1;
        }
    }
    Outcome {
        results: results
            .into_iter()
            .map(|r| r.expect("every job is answered"))
            .collect(),
        fenced,
        transactions,
    }
}

/// The answers of one round: for a prefix of the jobs, at least one.
struct Round {
    results: Vec<Result<Executed, ExecuteError>>,
    fenced: bool,
    transactions: usize,
}

impl Round {
    fn one(result: Result<Executed, ExecuteError>, transactions: usize) -> Self {
        Round {
            results: vec![result],
            fenced: false,
            transactions,
        }
    }
}

/// What a job of a batch came to before the commit.
enum Decided {
    /// Accepted: committed with the batch.
    Member(Box<Transition>, Box<Commit>),
    /// Answered without a commit: a refusal by the kernel, or the result recorded under its key.
    Answered(Box<Result<Executed, ExecuteError>>),
}

fn invalid_key() -> ExecuteError {
    ExecuteError::Domain(DomainError::new(
        ErrorKind::InvalidIntent,
        format!("an idempotency key is 1 to {MAX_IDEMPOTENCY_KEY_LEN} visible ASCII characters"),
    ))
}

pub fn expired() -> ExecuteError {
    ExecuteError::Store(StoreError::Unavailable(
        "the request's deadline passed before the change was committed; nothing was committed"
            .into(),
    ))
}

/// The keys a decision reads that the overlay of earlier deltas cannot stand in for: an earlier
/// write to one of them closes the batch.
fn hazards(needs: &BTreeSet<StateNeed>, intent: &Intent, ctx: &Context) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    keys.insert(scope::HEADER.to_string());
    keys.insert(scope::EVERYTHING.to_string());
    for need in needs {
        match need {
            StateNeed::PageOf { object, .. }
            | StateNeed::IndexPage { object, .. }
            | StateNeed::PairPage { object, .. } => {
                keys.insert(scope::type_key(object));
            }
            StateNeed::Summary(name) => {
                keys.insert(scope::summary_key(name));
            }
            StateNeed::Ledger(_) => {
                keys.insert(scope::HEADER.to_string());
            }
            _ => {}
        }
    }
    if let Some(key) = &ctx.idempotency_key {
        keys.insert(scope::idempotency_key(
            &idempotency_scope_for(intent, ctx),
            key,
        ));
    }
    keys
}

/// The commit of one intent decided alone, by the path of a single request.
fn alone(store: &dyn Store, job: &Job<'_>, admission: Option<&dyn JobAdmission>) -> Round {
    Round::one(
        execute_admitting(store, job.intent, job.ctx, job.deadline, admission),
        1,
    )
}

/// [`alone`] for a writer that holds `epoch`: a writer whose tenant was taken over (the nonce is
/// no longer its own) commits nothing and learns it is fenced, as a batch does. The commit itself
/// is guarded by the generation the single path loaded, so one decided before a later takeover is
/// refused by the store as a conflict.
fn fenced_alone(
    store: &dyn Store,
    job: &Job<'_>,
    admission: Option<&dyn JobAdmission>,
    epoch: Option<u128>,
) -> Round {
    if let Some(epoch) = epoch {
        match store.load_at(&job.ctx.tenant, &[]) {
            Ok(head) if head.generation.is_some_and(|g| g.nonce != epoch) => {
                return Round {
                    results: vec![Err(fenced_error())],
                    fenced: true,
                    transactions: 0,
                };
            }
            Ok(_) => {}
            Err(error) => return Round::one(Err(error.into()), 0),
        }
    }
    alone(store, job, admission)
}

/// One round: decide a prefix of `jobs` as a batch and commit it, or decide the first alone.
fn round(
    store: &dyn Store,
    jobs: &[Job<'_>],
    admission: Option<&dyn JobAdmission>,
    epoch: Option<u128>,
) -> Round {
    let first = &jobs[0];
    if first.deadline.is_some_and(|at| Instant::now() >= at) {
        return Round::one(Err(expired()), 0);
    }
    let tenant: &TenantId = &first.ctx.tenant;
    if matches!(first.intent, Intent::ChangeSchema { .. }) {
        return fenced_alone(store, first, admission, epoch);
    }
    // A tenant with segments decides every intent alone (see the module comment).
    match store.segment_catalog(tenant) {
        Ok(catalog) if !catalog.is_empty() => return fenced_alone(store, first, admission, epoch),
        Ok(_) => {}
        Err(error) => return Round::one(Err(error.into()), 0),
    }
    let mut conflicts = 0;
    'attempt: loop {
        let head = match store.load_at(tenant, &[]) {
            Ok(head) => head,
            Err(error) => return Round::one(Err(error.into()), 0),
        };
        let generation = head.generation;
        // A tenant being created, or one without a generation, is decided alone.
        let (Some(generation), Some(_)) = (generation, head.state.tenant.as_deref()) else {
            return alone(store, first, admission);
        };
        if epoch.is_some_and(|epoch| epoch != generation.nonce) {
            return Round {
                results: vec![Err(fenced_error())],
                fenced: true,
                transactions: 0,
            };
        }
        let schema = head.state.tenant.as_deref().map(|t| t.schema.clone());
        let mut wanted: BTreeSet<StateNeed> = BTreeSet::new();
        for job in jobs.iter().take(MAX_BATCH) {
            if job.ctx.tenant == *tenant {
                wanted.extend(strata_kernel::needs(schema.as_deref(), job.intent));
            }
        }
        let mut rounds = 0;
        let (decided, stop) = 'decide: loop {
            let list: Vec<StateNeed> = wanted.iter().cloned().collect();
            let loaded = match store.load_at(tenant, &list) {
                Ok(loaded) => loaded,
                Err(error) => return Round::one(Err(error.into()), 0),
            };
            if loaded.generation != Some(generation) {
                // A commit outside the writer landed between the two loads.
                conflicts += 1;
                if conflicts > MAX_ATTEMPTS {
                    return Round::one(
                        Err(ExecuteError::Store(StoreError::Conflict {
                            expected: head.state.tenant.as_deref().map(|t| t.revision),
                            found: loaded.state.tenant.as_deref().map(|t| t.revision),
                            found_generation: loaded.generation,
                        })),
                        0,
                    );
                }
                continue 'attempt;
            }
            let mut state = loaded.state;
            let mut written: BTreeSet<String> = BTreeSet::new();
            let mut decided: Vec<Decided> = Vec::new();
            let mut expected = generation;
            let mut stop = jobs.len().min(MAX_BATCH);
            for (k, job) in jobs.iter().enumerate().take(MAX_BATCH) {
                if job.ctx.tenant != *tenant || matches!(job.intent, Intent::ChangeSchema { .. }) {
                    stop = k;
                    break;
                }
                if job.deadline.is_some_and(|at| Instant::now() >= at) {
                    // Answered as not committed; the jobs after it are decided without it.
                    decided.push(Decided::Answered(Box::new(Err(expired()))));
                    continue;
                }
                let mut needs: BTreeSet<StateNeed> = strata_kernel::needs(
                    state.tenant.as_deref().map(|t| t.schema.as_ref()),
                    job.intent,
                )
                .into_iter()
                .collect();
                needs.extend(strata_kernel::refine_needs(&state, job.intent));
                if !needs.is_subset(&wanted) {
                    if rounds >= MAX_NEED_ROUNDS {
                        // It cannot be loaded with the batch: decided alone.
                        stop = k;
                        break;
                    }
                    wanted.extend(needs);
                    rounds += 1;
                    continue 'decide;
                }
                if k > 0 && scope::conflicts(&written, &hazards(&needs, job.intent, job.ctx)) {
                    stop = k;
                    break;
                }
                if let Some(key) = &job.ctx.idempotency_key {
                    if !valid_idempotency_key(key) {
                        decided.push(Decided::Answered(Box::new(Err(invalid_key()))));
                        continue;
                    }
                    let key_scope = idempotency_scope_for(job.intent, job.ctx);
                    match store.idempotent_result(tenant, &key_scope, key, job.ctx.now) {
                        Ok(Some(first)) => {
                            let answer = if first.request_hash != canon::hash_of(job.intent) {
                                Err(ExecuteError::Domain(DomainError::new(
                                    ErrorKind::IdempotencyMismatch,
                                    "the idempotency key was used with another request".to_string(),
                                )))
                            } else {
                                Ok(Executed {
                                    transition: first.result,
                                    receipt: first.receipt,
                                    conflicts,
                                    rebased: 0,
                                    replayed: true,
                                })
                            };
                            decided.push(Decided::Answered(Box::new(answer)));
                            continue;
                        }
                        Ok(None) => {}
                        Err(error) => {
                            decided.push(Decided::Answered(Box::new(Err(error.into()))));
                            continue;
                        }
                    }
                }
                match strata_kernel::transition(&state, job.intent, job.ctx) {
                    Err(DomainError {
                        kind: ErrorKind::InsufficientState,
                        missing: Some(need),
                        ..
                    }) if rounds < MAX_NEED_ROUNDS && !wanted.contains(&need) => {
                        wanted.insert(need);
                        rounds += 1;
                        continue 'decide;
                    }
                    Err(error) => decided.push(Decided::Answered(Box::new(Err(
                        ExecuteError::Domain(error),
                    )))),
                    Ok(mut transition) => {
                        let hop = u64::from(job.ctx.hop.unwrap_or(0));
                        // The tenant has no segments (checked above): no membership moves.
                        match segments::decide_change(store, &transition, job.ctx, hop) {
                            Ok(change) if change.write.is_empty() => {
                                transition.evidence.extend(change.failures)
                            }
                            Ok(_) => {
                                stop = k;
                                break;
                            }
                            Err(error) => {
                                decided.push(Decided::Answered(Box::new(Err(error))));
                                continue;
                            }
                        }
                        let commit = Commit::of(job.intent, job.ctx, &transition, Some(expected));
                        if !commit.jobs.is_empty() || !commit.exceptions.is_empty() {
                            // Jobs are admitted against the tenant's job counts: decided alone.
                            stop = k;
                            break;
                        }
                        let next = match state.tenant.as_deref() {
                            Some(tenant_state) => {
                                apply_delta(Some(tenant_state), &transition.delta)
                            }
                            None => Err(DomainError::new(
                                ErrorKind::TenantNotFound,
                                "the tenant has no state",
                            )),
                        };
                        match next {
                            Ok(next) => state.tenant = Some(Arc::new(next)),
                            Err(_) => {
                                // The overlay could not take the delta: decided alone.
                                stop = k;
                                break;
                            }
                        }
                        written.extend(scope::commit_written_keys(&commit));
                        expected = expected.raised();
                        decided.push(Decided::Member(Box::new(transition), commit.into()));
                    }
                }
            }
            break 'decide (decided, stop);
        };
        if decided.is_empty() {
            // The first job cannot be decided with a batch.
            return alone(store, first, admission);
        }
        // The last look at the clock: a member whose deadline passed while the batch was decided
        // ends the batch before it, and the jobs from it on are decided in the next round.
        let mut decided = decided;
        let mut stop = stop;
        if let Some(late) = decided.iter().zip(jobs).position(|(d, job)| {
            matches!(d, Decided::Member(..)) && job.deadline.is_some_and(|at| Instant::now() >= at)
        }) {
            decided.truncate(late);
            stop = late;
            if decided.is_empty() {
                return Round::one(Err(expired()), 0);
            }
        }
        let commits: Vec<Commit> = decided
            .iter()
            .filter_map(|d| match d {
                Decided::Member(_, commit) => Some(commit.as_ref().clone()),
                Decided::Answered(_) => None,
            })
            .collect();
        let applied = match commits.len() {
            0 => Ok(Vec::new()),
            1 => store.commit(&commits[0]).map(|receipt| vec![receipt]),
            _ => store.commit_batch(&commits),
        };
        let transactions = usize::from(!commits.is_empty());
        let receipts = match applied {
            Ok(receipts) => receipts,
            Err(StoreError::Conflict {
                found_generation, ..
            }) => {
                if found_generation.is_some_and(|g| g.nonce != generation.nonce) {
                    // Another writer rotated the nonce between the load and the commit.
                    return Round {
                        results: up_to_first_member(decided, fenced_error()),
                        fenced: true,
                        transactions,
                    };
                }
                conflicts += 1;
                if conflicts > MAX_ATTEMPTS {
                    return Round::one(
                        Err(ExecuteError::Store(StoreError::Conflict {
                            expected: commits.first().and_then(|c| c.delta.base_revision),
                            found: None,
                            found_generation,
                        })),
                        transactions,
                    );
                }
                // Pause before reloading, longer on each retry, as the single path does, so that
                // the commit which won can finish.
                crate::pause::pause(std::time::Duration::from_millis(5 * conflicts as u64));
                continue 'attempt;
            }
            Err(error) => {
                // Only a store that could not finish (`Unavailable`) may have written the batch;
                // a refused commit (malformed, missing, unreadable) changed nothing.
                let outcome = match &error {
                    StoreError::Unavailable(_) => {
                        written_anyway(store, tenant, &commits, generation)
                    }
                    _ => Written::No,
                };
                match outcome {
                    Written::Yes(receipts) => receipts,
                    // Not written: the first member fails, and what follows it is decided again,
                    // on the state as it is, by the next round.
                    Written::No => {
                        return Round {
                            results: up_to_first_member(
                                decided,
                                ExecuteError::Store(error.clone()),
                            ),
                            fenced: false,
                            transactions,
                        };
                    }
                    // Perhaps written: no member is decided again (it could apply twice), and an
                    // answer decided on the members' uncommitted state is not given as final.
                    Written::Unknown => {
                        let mut results: Vec<Result<Executed, ExecuteError>> = Vec::new();
                        let mut after_member = false;
                        for d in decided {
                            results.push(match d {
                                Decided::Member(..) => {
                                    after_member = true;
                                    Err(outcome_unknown())
                                }
                                Decided::Answered(_) if after_member => Err(outcome_unknown()),
                                Decided::Answered(answer) => *answer,
                            });
                        }
                        return Round {
                            results,
                            fenced: false,
                            transactions,
                        };
                    }
                }
            }
        };
        let mut receipts = receipts.into_iter();
        let mut results = Vec::with_capacity(decided.len());
        for d in decided {
            results.push(match d {
                Decided::Member(transition, _) => match receipts.next() {
                    Some(receipt) => Ok(Executed {
                        transition: *transition,
                        receipt,
                        conflicts,
                        rebased: 0,
                        replayed: false,
                    }),
                    None => Err(ExecuteError::Store(StoreError::Corrupt(
                        "the store answered a batch with fewer receipts than commits".into(),
                    ))),
                },
                Decided::Answered(answer) => *answer,
            });
        }
        debug_assert!(results.len() <= stop.max(1));
        return Round {
            results,
            fenced: false,
            transactions,
        };
    }
}

/// The answers of a round whose commit was not made: those decided before the first member (on
/// committed state, so they stand), and `failed` for the first member. What came after it was
/// decided on that member's uncommitted change, so it is left to the next round.
fn up_to_first_member(
    decided: Vec<Decided>,
    failed: ExecuteError,
) -> Vec<Result<Executed, ExecuteError>> {
    let mut results = Vec::new();
    for d in decided {
        match d {
            Decided::Answered(answer) => results.push(*answer),
            Decided::Member(..) => {
                results.push(Err(failed));
                break;
            }
        }
    }
    results
}

/// What a failed write transaction did, as the tenant's journal tells it.
enum Written {
    /// The batch was written: its receipts.
    Yes(Vec<Receipt>),
    /// Something else holds the revisions the batch would have taken, or nothing does yet.
    No,
    /// The journal could not be read.
    Unknown,
}

/// The answer to an intent whose commit may or may not have been made: the store failed while
/// writing it and could not then be read. A retry with the same idempotency key is answered with
/// the first result if there was one.
pub fn outcome_unknown() -> ExecuteError {
    ExecuteError::Store(StoreError::Corrupt(
        "the store failed while writing this change and could not be read back; it may or may not have been committed (send it again with the same idempotency key)".into(),
    ))
}

/// After a failed write transaction: whether `commits` were written, by their content. The
/// journal entries at the revisions the batch would have taken are read and compared with the
/// batch's own (intent, context and delta hash), so a batch is never confirmed by another
/// writer's commits that happen to leave the same revision and generation counter.
fn written_anyway(
    store: &dyn Store,
    tenant: &TenantId,
    commits: &[Commit],
    generation: Generation,
) -> Written {
    let Some(first) = commits.first() else {
        return Written::No;
    };
    let after = first.delta.base_revision.map_or(0, |r| r.0);
    let found = match store.journal_after(tenant, after, commits.len()) {
        Ok(found) => found,
        Err(_) => return Written::Unknown,
    };
    let ours = found.len() == commits.len()
        && found
            .iter()
            .zip(commits)
            .all(|(entry, commit)| *entry == commit.journal);
    if !ours {
        return Written::No;
    }
    let mut at = generation;
    Written::Yes(
        commits
            .iter()
            .map(|commit| {
                at = at.raised();
                Receipt {
                    revision: commit.delta.new_revision,
                    // The outbox position is not known without the store's answer.
                    last_position: None,
                    generation: at,
                }
            })
            .collect(),
    )
}
