//! The tenant writers of the process (D-PERF-1).
//!
//! Every intent a request commits goes through the writer of its tenant. A writer is not a
//! thread: the callers of a tenant put their intents in its queue, and one of them at a time
//! leads (flat combining). The leader takes everything queued as one batch, decides and commits
//! it ([`strata_storage_api::writer::execute_batch`]), hands each caller its answer, and goes on
//! while intents keep arriving or until its own is answered; then the next caller leads. Intents
//! that arrive while a batch is being written wait and become the next batch, so the durable
//! writes of a busy tenant are shared (group commit), and two intents of a tenant are never
//! decided at once, so neither is refused or decided again because of the other (TWR-012).
//!
//! **Taking a tenant over.** The first batch a process leads for a tenant rotates the tenant's
//! nonce ([`strata_storage_api::Store::rotate_nonce`]) and keeps the new one as its epoch. Every commit decided by a
//! writer before it, in this process or another, names the old nonce and is refused by the
//! store's generation check (TWR-001). A writer that finds another nonce has been taken over: it
//! commits nothing, and decides the fenced intents again in its next batch. For [`YIELD`] after
//! that it does not take the tenant back: its batches are decided on the state they load and
//! committed only if no commit landed since (the optimistic guard, without an epoch), so two
//! processes that both serve a tenant for a while (a deployment that replaces one by the other)
//! answer every request instead of fencing each other off in turn. A request is
//! routed to the cell that holds its tenant (the gateway's cell directory), so two processes
//! taking turns at one tenant is a routing fault, and safe.
//!
//! `STRATA_TENANT_WRITER=off` decides each intent on its own with the optimistic path instead.

use crate::app::App;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex, TryLockError};
use std::time::{Duration, Instant};
use strata_kernel::{Context, Intent, TenantId};
use strata_storage_api::writer::{
    execute_batch, expired, is_fenced, outcome_unknown, Job, MAX_BATCH,
};
use strata_storage_api::{ExecuteError, Executed, StoreError};

/// How many times an intent fenced off by another writer is decided again before it is answered
/// as not committed.
const RETAKES: u8 = 2;

/// How long a writer that was fenced off leaves the tenant to the other writer before it takes
/// it back.
pub const YIELD: Duration = Duration::from_millis(500);

/// How many tenant writers the process keeps before it forgets the idle ones.
const KEPT: usize = 4096;

/// How long a waiting caller sleeps at most before it looks again whether it should lead. A
/// leader that lets go wakes the caller at the front of the queue itself; this is the backstop.
const POLL: Duration = Duration::from_millis(20);

/// One intent waiting for its writer.
struct Slot {
    intent: Intent,
    ctx: Context,
    deadline: Option<Instant>,
    /// How many times this intent was fenced off and queued again.
    retakes: std::sync::atomic::AtomicU8,
    answer: Mutex<Option<Result<Executed, ExecuteError>>>,
    ready: Condvar,
}

impl Slot {
    fn answer(&self, result: Result<Executed, ExecuteError>) {
        let mut answer = self.answer.lock().unwrap_or_else(|p| p.into_inner());
        *answer = Some(result);
        self.ready.notify_all();
    }

    fn take(&self) -> Option<Result<Executed, ExecuteError>> {
        self.answer.lock().unwrap_or_else(|p| p.into_inner()).take()
    }
}

/// The writer of one tenant: its queue, and the leader's epoch.
#[derive(Default)]
struct TenantWriter {
    queue: Mutex<VecDeque<Arc<Slot>>>,
    /// Held by the caller that leads.
    lead: Mutex<Lead>,
}

/// What the leader of a tenant's writer keeps from one batch to the next.
#[derive(Default)]
struct Lead {
    /// The nonce this process drew when it took the tenant over.
    epoch: Option<u128>,
    /// Until when it leaves the tenant to the writer that fenced it off.
    yielded_until: Option<Instant>,
}

/// The counters of the writers, for the diagnostics.
#[derive(Default, Debug, Clone, Copy, serde::Serialize)]
pub struct WriterStats {
    pub batches: u64,
    pub intents: u64,
    pub transactions: u64,
    pub takeovers: u64,
    pub fenced: u64,
}

/// The tenant writers of the process.
pub struct Writers {
    enabled: bool,
    tenants: Mutex<HashMap<TenantId, Arc<TenantWriter>>>,
    stats: Mutex<WriterStats>,
}

impl Default for Writers {
    fn default() -> Self {
        Writers::new(strata_runtime::server::env_var("STRATA_TENANT_WRITER", "on") != "off")
    }
}

impl Writers {
    pub fn new(enabled: bool) -> Self {
        Writers {
            enabled,
            tenants: Mutex::new(HashMap::new()),
            stats: Mutex::new(WriterStats::default()),
        }
    }

    /// Whether intents go through the tenant writers.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn stats(&self) -> WriterStats {
        *self.stats.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn writer(&self, tenant: &TenantId) -> Arc<TenantWriter> {
        let mut tenants = self.tenants.lock().unwrap_or_else(|p| p.into_inner());
        tenants.entry(tenant.clone()).or_default().clone()
    }

    /// Decide and commit `intent` through its tenant's writer, and wait for the answer: given
    /// only once the commit is durable, or once it is known not to have been made.
    pub fn submit(
        &self,
        app: &App,
        intent: &Intent,
        ctx: &Context,
        deadline: Option<Instant>,
    ) -> Result<Executed, ExecuteError> {
        let writer = self.writer(&ctx.tenant);
        let slot = Arc::new(Slot {
            intent: intent.clone(),
            ctx: ctx.clone(),
            deadline,
            retakes: Default::default(),
            answer: Mutex::new(None),
            ready: Condvar::new(),
        });
        writer
            .queue
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push_back(slot.clone());
        let answer = loop {
            if let Some(answer) = slot.take() {
                break answer;
            }
            match writer.lead.try_lock() {
                Ok(mut lead) => {
                    self.lead(app, &ctx.tenant, &writer, &mut lead, &slot);
                    drop(lead);
                    Self::hand_over(&writer);
                }
                // A leader panicked (its batch was answered as of unknown outcome): the epoch it
                // kept is only a hint, since the store checks the generation of every commit, so
                // the tenant is led again from a fresh start.
                Err(TryLockError::Poisoned(poisoned)) => {
                    let mut lead = poisoned.into_inner();
                    writer.lead.clear_poison();
                    *lead = Lead::default();
                    self.lead(app, &ctx.tenant, &writer, &mut lead, &slot);
                    drop(lead);
                    Self::hand_over(&writer);
                }
                Err(TryLockError::WouldBlock) => {
                    // A caller whose deadline passed while it waited leaves the queue, unless a
                    // leader has taken its intent already (then it waits for that answer).
                    if deadline.is_some_and(|at| Instant::now() >= at)
                        && Self::withdraw(&writer, &slot)
                    {
                        break Err(expired());
                    }
                    let answer = slot.answer.lock().unwrap_or_else(|p| p.into_inner());
                    // Looked at again under the answer lock: a leader lets go of `lead` before it
                    // wakes the front caller under that caller's answer lock, so a caller that
                    // still sees the lead held here is waiting when the wake comes.
                    let held = matches!(writer.lead.try_lock(), Err(TryLockError::WouldBlock));
                    if answer.is_none() && held {
                        let _ = slot.ready.wait_timeout(answer, POLL);
                    }
                }
            }
        };
        self.release(&ctx.tenant, &writer);
        answer
    }

    /// Take `slot` out of the queue, if no leader has taken it yet.
    fn withdraw(writer: &TenantWriter, slot: &Arc<Slot>) -> bool {
        let mut queue = writer.queue.lock().unwrap_or_else(|p| p.into_inner());
        match queue.iter().position(|queued| Arc::ptr_eq(queued, slot)) {
            Some(at) => {
                queue.remove(at);
                true
            }
            None => false,
        }
    }

    /// Wake the caller at the front of the queue, which leads the rest. Called once `lead` is let
    /// go, under that caller's answer lock.
    fn hand_over(writer: &TenantWriter) {
        let next = writer
            .queue
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .front()
            .cloned();
        if let Some(next) = next {
            let _answer = next.answer.lock().unwrap_or_else(|p| p.into_inner());
            next.ready.notify_all();
        }
    }

    /// Forget the writer of a tenant nobody is writing to, once the map is large, so it holds
    /// the tenants in use and not every tenant ever written. A writer still leaving the tenant to another one
    /// ([`YIELD`]) is kept, or the back-off would be lost. Every clone of a writer is made under
    /// the map's lock, so the count read under it is exact: the map's and this caller's.
    fn release(&self, tenant: &TenantId, writer: &Arc<TenantWriter>) {
        let mut tenants = self.tenants.lock().unwrap_or_else(|p| p.into_inner());
        // A writer forgotten loses its epoch, and the tenant's next batch takes it over again
        // (one more nonce rotation): only a map past `KEPT` writers forgets idle ones.
        if tenants.len() <= KEPT || Arc::strong_count(writer) != 2 {
            return;
        }
        if !writer
            .queue
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_empty()
        {
            return;
        }
        let idle = match writer.lead.try_lock() {
            Ok(lead) => !lead
                .yielded_until
                .is_some_and(|until| Instant::now() < until),
            Err(_) => false,
        };
        if idle {
            tenants.remove(tenant);
        }
    }

    /// Lead the tenant's writer: commit what is queued, batch after batch, until the queue is
    /// empty or `mine` is answered.
    fn lead(
        &self,
        app: &App,
        tenant: &TenantId,
        writer: &TenantWriter,
        lead: &mut Lead,
        mine: &Slot,
    ) {
        loop {
            let batch: Vec<Arc<Slot>> = {
                let mut queue = writer.queue.lock().unwrap_or_else(|p| p.into_inner());
                let n = queue.len().min(MAX_BATCH);
                queue.drain(..n).collect()
            };
            if batch.is_empty() {
                return;
            }
            let yielding = lead
                .yielded_until
                .is_some_and(|until| Instant::now() < until);
            if lead.epoch.is_none() && !yielding {
                lead.yielded_until = None;
                match app.store.rotate_nonce(tenant) {
                    Ok(generation) => {
                        lead.epoch = Some(generation.nonce);
                        self.count(|s| s.takeovers += 1);
                    }
                    // A tenant that does not exist yet is created without an epoch, and taken
                    // over by the next batch.
                    Err(StoreError::NotFound(_)) => {}
                    // The nonce could not be drawn now: the batch is decided without an epoch
                    // (the optimistic guard), and the next batch tries again.
                    Err(_) => {}
                }
            }
            let unwinding = Unanswered(&batch);
            let jobs: Vec<Job<'_>> = batch
                .iter()
                .map(|slot| Job {
                    intent: &slot.intent,
                    ctx: &slot.ctx,
                    deadline: slot.deadline,
                })
                .collect();
            let admitter = crate::quota::JobAdmitter { app };
            let outcome = execute_batch(app.store.as_ref(), &jobs, Some(&admitter), lead.epoch);
            if outcome.fenced {
                lead.epoch = None;
                lead.yielded_until = Some(Instant::now() + YIELD);
            }
            self.count(|s| {
                s.batches += 1;
                s.intents += batch.len() as u64;
                s.transactions += outcome.transactions as u64;
                s.fenced += u64::from(outcome.fenced);
            });
            let mut again = Vec::new();
            for (slot, result) in batch.iter().zip(outcome.results) {
                // Not committed: decide it again in the next batch, ahead of what arrived since,
                // so the tenant's order is kept.
                let retry = matches!(&result, Err(error) if is_fenced(error))
                    && slot
                        .retakes
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                        < RETAKES;
                if retry {
                    again.push(slot.clone());
                } else {
                    slot.answer(result);
                }
            }
            std::mem::forget(unwinding);
            if !again.is_empty() {
                let mut queue = writer.queue.lock().unwrap_or_else(|p| p.into_inner());
                for slot in again.into_iter().rev() {
                    queue.push_front(slot);
                }
            }
            if mine
                .answer
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .is_some()
            {
                // The caller hands over once it has let go of `lead` (`hand_over`).
                return;
            }
        }
    }

    fn count(&self, f: impl FnOnce(&mut WriterStats)) {
        f(&mut self.stats.lock().unwrap_or_else(|p| p.into_inner()));
    }
}

/// The intents of a batch while it is decided. If the leader panics they are answered as of
/// unknown outcome: an earlier transaction of the batch may have committed some of them, so they
/// are neither decided again nor answered as not committed.
struct Unanswered<'a>(&'a [Arc<Slot>]);

impl Drop for Unanswered<'_> {
    fn drop(&mut self) {
        for slot in self.0 {
            let mut answer = slot.answer.lock().unwrap_or_else(|p| p.into_inner());
            if answer.is_none() {
                *answer = Some(Err(outcome_unknown()));
                slot.ready.notify_all();
            }
        }
    }
}
