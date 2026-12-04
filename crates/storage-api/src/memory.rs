//! The reference adapter: everything in memory, behind one lock.
//!
//! It exists to state the contract in the simplest possible code, to back tests, and to show
//! that the rest of the system does not depend on SQLite. It is not durable and says so.

use crate::jobs::{
    self, ExceptionKind, ExceptionRecord, Job, JobChange, JobReport, JobWork, Lease, NewJob,
    Reported, RunRecord, RunState, Settled, StepRecord, WorkerWrites,
};
use crate::schedules::{self, AutomationPurged, AutomationRetention, Schedule, ScheduleSet};
use crate::{
    check_event_sequence, partial_state, random_nonces, throttle_refund, throttle_step, Account,
    AuditEntry, Capabilities, Commit, FederatedIdentity, Generation, Health, IdempotencyEntry,
    IdempotentResult, JournalEntry, Loaded, NonceSource, OidcFlow, OutboxEntry, PasskeyChallenge,
    PasskeyRecord, PendingSignIn, PlatformSetting, PlatformWrite, PrincipalRemoval, Receipt,
    RecoveryRequest, SamlRequest, SessionRecord, SignInLink, SnapshotInfo, StorageMigration, Store,
    StoreError, StoreResult, TenantSummary, ThrottleRow, ThrottleRule, ThrottleSettle,
    ThrottleVerdict, TotpRecord,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use strata_kernel::ext::*;
use strata_kernel::segments as seg;
use strata_kernel::{
    apply_delta, canon, DomainEvent, FieldId, ObjectTypeId, PrincipalId, Record, RecordId,
    SessionId, SettingId, State, StateNeed, TenantId, TenantState, Timestamp, Value, WorkflowId,
};

#[derive(Default)]
struct Inner {
    tenants: BTreeMap<TenantId, Arc<TenantState>>,
    /// The generation of each tenant, in a row of its own ([`crate::generation`]).
    generations: BTreeMap<TenantId, Generation>,
    /// The change counter of each object type of each tenant ([`Store::object_revisions`]).
    object_revisions: BTreeMap<(TenantId, ObjectTypeId), u64>,
    /// The generation counter that last wrote each scope key of each tenant ([`crate::scope`]).
    marks: BTreeMap<(TenantId, String), u64>,
    /// The field statistics of each tenant ([`crate::stats`]), maintained by every commit.
    stats: BTreeMap<TenantId, crate::stats::Counts>,
    /// Every event in commit order, with its position in its tenant's outbox and whether it was
    /// published.
    events: Vec<(u64, DomainEvent, bool)>,
    /// The last outbox position given out, per tenant.
    positions: BTreeMap<TenantId, u64>,
    journal: Vec<JournalEntry>,
    sessions: BTreeMap<SessionId, SessionRecord>,
    accounts: BTreeMap<(TenantId, String), Account>,
    throttle: BTreeMap<(TenantId, String), ThrottleRow>,
    passkeys: BTreeMap<(TenantId, String), PasskeyRecord>,
    challenges: BTreeMap<(TenantId, String), PasskeyChallenge>,
    links: BTreeMap<(TenantId, String), SignInLink>,
    flows: BTreeMap<(TenantId, String), OidcFlow>,
    saml_requests: BTreeMap<(TenantId, String), SamlRequest>,
    saml_assertions: BTreeMap<(TenantId, String, String), Timestamp>,
    identities: BTreeMap<(TenantId, String, String), FederatedIdentity>,
    totp: BTreeMap<(TenantId, PrincipalId), TotpRecord>,
    recovery_codes: BTreeMap<(TenantId, PrincipalId), BTreeSet<String>>,
    pending: BTreeMap<(TenantId, String), PendingSignIn>,
    recoveries: BTreeMap<(TenantId, String), RecoveryRequest>,
    docs: BTreeMap<(TenantId, String, String), String>,
    /// The plan of each tenant that has had one set; the others hold `standard`.
    plans: BTreeMap<TenantId, String>,
    /// Each tenant's audit trail in order, each line with its chain value (crate::audit_chain).
    audit: BTreeMap<TenantId, Vec<(AuditEntry, String)>>,
    /// The last anchor of each tenant's audit chain, kept apart from the tenant's own data
    /// (D-8423).
    audit_anchors: BTreeMap<TenantId, crate::audit_chain::AuditAnchor>,
    snapshots: BTreeMap<(TenantId, u64), (SnapshotInfo, Arc<TenantState>)>,
    /// Results by tenant, principal scope and key, with the receipt of the commit.
    idempotency: BTreeMap<(TenantId, String, String), (IdempotencyEntry, Receipt)>,
    /// The segment block of each tenant (SEG-001 to SEG-038).
    segments: BTreeMap<TenantId, seg::SegmentTables>,
    /// Jobs of the automation worker per tenant, in creation order: a job's `seq` is one more
    /// than the greatest before it (a purge removes ended jobs, so it is not the index).
    jobs: BTreeMap<TenantId, Vec<Job>>,
    /// Runs per tenant, in the order they were first written: a run's `seq` is its index plus one.
    runs: BTreeMap<TenantId, Vec<RunRecord>>,
    /// Steps by tenant, run and position.
    steps: BTreeMap<(TenantId, String, u64), StepRecord>,
    /// Exception records per tenant, in the order they were written: `seq` is the index plus one.
    exceptions: BTreeMap<TenantId, Vec<ExceptionRecord>>,
    /// Schedules by tenant and identifier.
    schedules: BTreeMap<(TenantId, String), Schedule>,
    /// The run that holds each run key, by tenant, automation and key hash.
    run_keys: BTreeMap<(TenantId, String, String), String>,
    /// The platform level of the settings that have one (CT-303), by setting name.
    platform_settings: BTreeMap<SettingId, PlatformSetting>,
    /// Archived records per tenant and type (D-8713): out of every load.
    archive: BTreeMap<(TenantId, ObjectTypeId), BTreeMap<RecordId, Arc<Record>>>,
    /// Types whose record index a bulk job withdrew (D-8712). This adapter answers every need
    /// from the records, so only the flag is kept.
    withdrawn: BTreeSet<(TenantId, ObjectTypeId)>,
}

impl Inner {
    /// Create the jobs whose keys the tenant does not hold yet; the ids of all, in order.
    fn add_jobs(&mut self, tenant: &TenantId, new: &[NewJob], now: Timestamp) -> Vec<String> {
        let list = self.jobs.entry(tenant.clone()).or_default();
        new.iter()
            .map(|wanted| {
                let id = jobs::job_id(tenant, &wanted.key);
                if !list.iter().any(|job| job.id == id) {
                    let mut job = jobs::new_job(tenant, wanted, now);
                    job.seq = list.iter().map(|held| held.seq).max().unwrap_or(0) + 1;
                    list.push(job);
                }
                id
            })
            .collect()
    }

    /// Exception records whose ids the tenant does not hold yet.
    fn add_exceptions(&mut self, tenant: &TenantId, records: &[ExceptionRecord]) {
        let list = self.exceptions.entry(tenant.clone()).or_default();
        for record in records {
            if !list.iter().any(|held| held.id == record.id) {
                let mut record = record.clone();
                record.seq = list.iter().map(|held| held.seq).max().unwrap_or(0) + 1;
                list.push(record);
            }
        }
    }

    /// Everything of `writes`, as [`crate::Store::automation_write`] states.
    fn write(&mut self, tenant: &TenantId, writes: &WorkerWrites, now: Timestamp) {
        let runs = self.runs.entry(tenant.clone()).or_default();
        for run in &writes.runs {
            match runs.iter_mut().find(|held| held.run == run.run) {
                Some(held) => {
                    let seq = held.seq;
                    *held = run.clone();
                    held.seq = seq;
                }
                None => {
                    let mut run = run.clone();
                    run.seq = runs.iter().map(|held| held.seq).max().unwrap_or(0) + 1;
                    runs.push(run);
                }
            }
        }
        for step in &writes.steps {
            self.steps.insert(
                (tenant.clone(), step.run.clone(), step.sequence),
                step.clone(),
            );
        }
        self.add_exceptions(tenant, &writes.exceptions);
        self.add_jobs(tenant, &writes.jobs, now);
        for claim in &writes.run_keys {
            self.run_keys
                .entry((
                    tenant.clone(),
                    claim.automation.as_str().to_string(),
                    claim.key.clone(),
                ))
                .or_insert_with(|| claim.run.clone());
        }
        for automation in &writes.run_keys_released {
            self.run_keys
                .retain(|(t, a, _), _| !(t == tenant && a == automation.as_str()));
        }
        if let Some(advance) = &writes.schedule_advance {
            let key = (tenant.clone(), advance.schedule.clone());
            if let Some(held) = self.schedules.get(&key) {
                let (next, create) = schedules::apply_completion(held, advance);
                self.schedules.insert(key, next);
                if let Some(job) = create {
                    self.add_jobs(tenant, &[job], now);
                }
            }
        }
    }

    fn job_mut(&mut self, tenant: &TenantId, id: &str) -> Option<&mut Job> {
        self.jobs
            .get_mut(tenant)
            .and_then(|list| list.iter_mut().find(|job| job.id == id))
    }
}

/// The first problem of a list of jobs to create, as a refusal.
fn check_jobs(new: &[NewJob]) -> StoreResult<()> {
    match new.iter().find_map(jobs::job_problem) {
        Some(problem) => Err(StoreError::Invalid(problem)),
        None => Ok(()),
    }
}

pub struct MemoryStore {
    inner: Mutex<Inner>,
    /// Where the nonce of a new generation comes from.
    nonces: Arc<dyn NonceSource>,
    loads: AtomicUsize,
    /// Added to every object type's counter, and raised when a snapshot is restored or a tenant
    /// is reset, so that no counter repeats a value for different records.
    epoch: AtomicU64,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::with_nonces(random_nonces())
    }
}

impl MemoryStore {
    /// A store whose nonces come from the operating system's random source.
    pub fn new() -> Self {
        Self::default()
    }

    /// A store that draws the nonces of its generations from `nonces`: a seeded source in tests
    /// and in the simulator.
    pub fn with_nonces(nonces: Arc<dyn NonceSource>) -> Self {
        MemoryStore {
            inner: Mutex::default(),
            nonces,
            loads: AtomicUsize::default(),
            epoch: AtomicU64::default(),
        }
    }

    /// How many times `load` has been called, for tests that bound the loads of one decision.
    pub fn loads(&self) -> usize {
        self.loads.load(Ordering::Relaxed)
    }

    /// Change one line of a tenant's audit trail in place and leave its chain value as it was: what
    /// someone with write access to the storage does. For tests of the chain check
    /// ([`crate::audit_chain`]). `index` counts from 0; the answer is whether the line existed.
    pub fn tamper_audit_line(
        &self,
        tenant: &TenantId,
        index: usize,
        change: impl FnOnce(&mut AuditEntry),
    ) -> bool {
        let Ok(mut inner) = self.lock() else {
            return false;
        };
        match inner
            .audit
            .get_mut(tenant)
            .and_then(|lines| lines.get_mut(index))
        {
            Some((entry, _)) => {
                change(entry);
                true
            }
            None => false,
        }
    }

    /// Remove one line of a tenant's audit trail and keep the others as they were, for tests of
    /// the chain check. `index` counts from 0; the answer is whether the line existed.
    pub fn remove_audit_line(&self, tenant: &TenantId, index: usize) -> bool {
        let Ok(mut inner) = self.lock() else {
            return false;
        };
        match inner.audit.get_mut(tenant) {
            Some(lines) if index < lines.len() => {
                lines.remove(index);
                true
            }
            _ => false,
        }
    }

    fn lock(&self) -> StoreResult<MutexGuard<'_, Inner>> {
        self.inner
            .lock()
            .map_err(|_| StoreError::Unavailable("a writer panicked".into()))
    }
}

impl Store for MemoryStore {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            adapter: "memory".into(),
            durable: false,
            isolation: "serialisable: one lock around every operation".into(),
            read_consistency: "a load sees only whole commits".into(),
            notes: vec!["all data is lost when the process exits".into()],
        }
    }

    fn health(&self) -> StoreResult<Health> {
        let inner = self.lock()?;
        Ok(Health {
            ok: true,
            detail: "in memory".into(),
            tenants: inner.tenants.len() as u64,
            outbox_pending: inner
                .events
                .iter()
                .filter(|(_, _, published)| !published)
                .count() as u64,
        })
    }

    fn liveness(&self) -> StoreResult<()> {
        self.lock().map(|_| ())
    }

    fn migrations(&self) -> StoreResult<Vec<StorageMigration>> {
        Ok(Vec::new())
    }

    fn tenants(&self) -> StoreResult<Vec<TenantSummary>> {
        Ok(self
            .lock()?
            .tenants
            .values()
            .map(|t| TenantSummary {
                id: t.id.clone(),
                name: t.name.clone(),
                revision: t.revision,
                schema_version: t.schema.version.0,
                event_seq: t.event_seq,
                records: t.record_count() as u64,
            })
            .collect())
    }

    fn tenant_summary(&self, tenant: &TenantId) -> StoreResult<Option<TenantSummary>> {
        Ok(self.lock()?.tenants.get(tenant).map(|t| TenantSummary {
            id: t.id.clone(),
            name: t.name.clone(),
            revision: t.revision,
            schema_version: t.schema.version.0,
            event_seq: t.event_seq,
            records: t.record_count() as u64,
        }))
    }

    fn field_stats(
        &self,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<Option<strata_kernel::query_plan::TypeStats>> {
        let inner = self.lock()?;
        Ok(Some(
            inner
                .stats
                .get(tenant)
                .map(|counts| counts.stats(object))
                .unwrap_or_default(),
        ))
    }

    fn object_revisions(
        &self,
        tenant: &TenantId,
        objects: &[ObjectTypeId],
    ) -> StoreResult<BTreeMap<ObjectTypeId, u64>> {
        let inner = self.lock()?;
        let epoch = self.epoch.load(Ordering::Relaxed);
        Ok(objects
            .iter()
            .map(|object| {
                let counter = inner
                    .object_revisions
                    .get(&(tenant.clone(), object.clone()))
                    .copied()
                    .unwrap_or(0);
                (object.clone(), epoch + counter)
            })
            .collect())
    }

    fn tenant_plan(&self, tenant: &TenantId) -> StoreResult<Option<String>> {
        let inner = self.lock()?;
        Ok(inner.tenants.contains_key(tenant).then(|| {
            inner
                .plans
                .get(tenant)
                .cloned()
                .unwrap_or_else(|| "standard".to_string())
        }))
    }

    fn set_tenant_plan(&self, tenant: &TenantId, plan: &str) -> StoreResult<()> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(tenant) {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        }
        inner.plans.insert(tenant.clone(), plan.to_string());
        Ok(())
    }

    /// An estimate, since nothing is stored: 512 bytes a record and the size of the documents.
    /// It is cheap, so that a write is not measured by encoding the whole tenant.
    fn stored_bytes(&self, tenant: &TenantId) -> StoreResult<u64> {
        let inner = self.lock()?;
        let state = inner
            .tenants
            .get(tenant)
            .map_or(0, |held| held.record_count() as u64 * 512);
        let docs: usize = inner
            .docs
            .range((tenant.clone(), String::new(), String::new())..)
            .take_while(|((owner, _, _), _)| owner == tenant)
            .map(|((_, kind, key), value)| kind.len() + key.len() + value.len())
            .sum();
        Ok(state + docs as u64)
    }

    fn load_at(&self, tenant: &TenantId, needs: &[StateNeed]) -> StoreResult<Loaded> {
        self.loads.fetch_add(1, Ordering::Relaxed);
        let inner = self.lock()?;
        Ok(Loaded {
            state: match inner.tenants.get(tenant) {
                Some(found) => partial_state(found, needs),
                None => State::absent(tenant.clone()),
            },
            generation: inner.generations.get(tenant).copied(),
        })
    }

    fn load_complete_at(&self, tenant: &TenantId) -> StoreResult<Loaded> {
        let inner = self.lock()?;
        Ok(Loaded {
            state: match inner.tenants.get(tenant) {
                Some(found) => State::complete(found.clone()),
                None => State::absent(tenant.clone()),
            },
            generation: inner.generations.get(tenant).copied(),
        })
    }

    fn load_at_held(
        &self,
        tenant: &TenantId,
        needs: &[StateNeed],
        _held: Option<&crate::resident::HeldHeader>,
    ) -> StoreResult<crate::resident::HeldLoad> {
        // The header is kept decoded and shared: there is nothing to skip.
        Ok(crate::resident::HeldLoad {
            loaded: self.load_at(tenant, needs)?,
            header_decoded: false,
        })
    }

    fn load_complete_at_held(
        &self,
        tenant: &TenantId,
        _held: Option<&crate::resident::HeldHeader>,
    ) -> StoreResult<crate::resident::HeldLoad> {
        Ok(crate::resident::HeldLoad {
            loaded: self.load_complete_at(tenant)?,
            header_decoded: false,
        })
    }

    fn generation(&self, tenant: &TenantId) -> StoreResult<Option<Generation>> {
        Ok(self.lock()?.generations.get(tenant).copied())
    }

    fn rotate_nonce(&self, tenant: &TenantId) -> StoreResult<Generation> {
        let mut inner = self.lock()?;
        let held = inner
            .generations
            .get(tenant)
            .copied()
            .ok_or_else(|| StoreError::NotFound(format!("tenant {tenant}")))?;
        let next = held.rotated(self.nonces.draw(tenant));
        inner.generations.insert(tenant.clone(), next);
        Ok(next)
    }

    fn commit(&self, commit: &Commit) -> StoreResult<Receipt> {
        let mut inner = self.lock()?;
        commit_in(&mut inner, commit, None, &*self.nonces)
    }

    fn commit_with_segments(
        &self,
        commit: &Commit,
        write: &seg::SegmentWrite,
    ) -> StoreResult<Receipt> {
        let mut inner = self.lock()?;
        commit_in(&mut inner, commit, Some(write), &*self.nonces)
    }

    fn commit_scoped(
        &self,
        commit: &Commit,
        scope: &crate::scope::CommitScope,
        rebase: &crate::scope::Rebase<'_>,
    ) -> StoreResult<Receipt> {
        let mut inner = self.lock()?;
        let tenant = &commit.delta.tenant;
        let current = inner.tenants.get(tenant).cloned();
        let found = current.as_ref().map(|t| t.revision);
        let held = inner.generations.get(tenant).copied();
        let verdict = crate::scope::verdict(commit, scope, found, held, |key| {
            Ok(inner
                .marks
                .get(&(tenant.clone(), key.to_string()))
                .copied()
                .unwrap_or(0))
        })?;
        match (verdict, current, held) {
            (crate::scope::Verdict::Apply, _, _) => {
                commit_in(&mut inner, commit, None, &*self.nonces)
            }
            (crate::scope::Verdict::Rebase, Some(current), Some(held)) => {
                let base = crate::scope::RebaseBase {
                    revision: current.revision,
                    next_record: current.next_record,
                    event_seq: current.event_seq,
                    generation: held,
                };
                let rebased = rebase(&base)?;
                crate::scope::check_rebased(&rebased, &base)?;
                commit_in(&mut inner, &rebased, None, &*self.nonces)
            }
            _ => Err(crate::scope::conflict(commit, found, held)),
        }
    }

    fn commit_segments(&self, commit: &crate::segments::SegmentCommit) -> StoreResult<Receipt> {
        let mut inner = self.lock()?;
        let found = inner.tenants.get(&commit.tenant).map(|t| t.revision);
        let held = inner.generations.get(&commit.tenant).copied();
        if found != Some(commit.revision) {
            return Err(StoreError::Conflict {
                expected: Some(commit.revision),
                found,
                found_generation: held,
            });
        }
        check_jobs(&commit.work.jobs)?;
        let tables = inner.segments.entry(commit.tenant.clone()).or_default();
        tables
            .apply(&commit.write)
            .map_err(|_| crate::segments::write_conflict())?;
        // The jobs and records of the write are part of it: created under the same lock.
        inner.write(&commit.tenant, &commit.work, commit.now);
        // No record changed: the generation is not raised.
        Ok(Receipt {
            revision: commit.revision,
            last_position: None,
            generation: held.ok_or_else(|| {
                StoreError::Corrupt(format!("tenant {} has no generation", commit.tenant))
            })?,
        })
    }

    fn commit_batch(&self, commits: &[Commit]) -> StoreResult<Vec<Receipt>> {
        crate::bulk::check_chain(commits)?;
        let mut inner = self.lock()?;
        // Every commit is checked on the state the ones before it leave before any is applied,
        // so the batch is applied whole or not at all.
        if let Some(first) = commits.first() {
            let tenant = &first.delta.tenant;
            let mut state = inner.tenants.get(tenant).cloned();
            let mut held = inner.generations.get(tenant).copied();
            for commit in commits {
                if commit.delta.base_revision != state.as_ref().map(|t| t.revision)
                    || commit.expected_generation != held
                {
                    return Err(StoreError::Conflict {
                        expected: commit.delta.base_revision,
                        found: state.as_ref().map(|t| t.revision),
                        found_generation: held,
                    });
                }
                check_event_sequence(commit, state.as_ref().map_or(0, |t| t.event_seq))?;
                check_jobs(&commit.jobs)?;
                let next = apply_delta(state.as_deref(), &commit.delta).map_err(|e| {
                    StoreError::Invalid(strata_kernel::ext::DomainErrorExt::describe(&e))
                })?;
                state = Some(Arc::new(next));
                held = held.map(Generation::raised);
            }
            for commit in commits {
                let Some(entry) = &commit.idempotency else {
                    continue;
                };
                let now = commit.journal.context.now.0;
                let scope = (tenant.clone(), entry.principal.clone(), entry.key.clone());
                if inner
                    .idempotency
                    .get(&scope)
                    .is_some_and(|(held, _)| held.recorded_at.0 >= now - held.retention_ms)
                {
                    return Err(StoreError::Invalid(
                        "the idempotency key is already recorded".into(),
                    ));
                }
            }
        }
        commits
            .iter()
            .map(|commit| commit_in(&mut inner, commit, None, &*self.nonces))
            .collect()
    }

    fn index_withdrawn(&self, tenant: &TenantId) -> StoreResult<Vec<ObjectTypeId>> {
        let inner = self.lock()?;
        Ok(inner
            .withdrawn
            .iter()
            .filter(|(t, _)| t == tenant)
            .map(|(_, object)| object.clone())
            .collect())
    }

    fn index_withdraw(&self, tenant: &TenantId, object: &ObjectTypeId) -> StoreResult<()> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(tenant) {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        }
        inner.withdrawn.insert((tenant.clone(), object.clone()));
        Ok(())
    }

    fn index_rebuild(
        &self,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<Option<strata_kernel::StateRevision>> {
        let mut inner = self.lock()?;
        inner.withdrawn.remove(&(tenant.clone(), object.clone()));
        Ok(inner.tenants.get(tenant).map(|t| t.revision))
    }

    fn archive_move(
        &self,
        tenant: &TenantId,
        object: &ObjectTypeId,
        ids: &[RecordId],
        expected: Generation,
    ) -> StoreResult<Vec<RecordId>> {
        let mut inner = self.lock()?;
        guard(&inner, tenant, Some(&expected))?;
        let Some(current) = inner.tenants.get(tenant).cloned() else {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        };
        let mut next = TenantState::clone(&current);
        let mut taken = Vec::new();
        if let Some(records) = next.records.get_mut(object) {
            for id in ids {
                if let Some(record) = records.remove(id) {
                    taken.push(record);
                }
            }
            if records.is_empty() {
                next.records.remove(object);
            }
        }
        if taken.is_empty() {
            return Ok(Vec::new());
        }
        inner.tenants.insert(tenant.clone(), Arc::new(next));
        inner.generations.insert(tenant.clone(), expected.raised());
        // A scoped decision that read the type conflicts with the move, and the type's statistics
        // count live records only (ST-4).
        inner.marks.insert(
            (tenant.clone(), crate::scope::type_key(object)),
            expected.raised().counter,
        );
        let counts = inner.stats.entry(tenant.clone()).or_default();
        for record in &taken {
            let _ = crate::stats::apply(counts, Some(record.as_ref()), None);
        }
        *inner
            .object_revisions
            .entry((tenant.clone(), object.clone()))
            .or_insert(0) += 1;
        let cold = inner
            .archive
            .entry((tenant.clone(), object.clone()))
            .or_default();
        let moved = taken.iter().map(|record| record.id).collect();
        for record in taken {
            cold.insert(record.id, record);
        }
        Ok(moved)
    }

    fn archived(
        &self,
        tenant: &TenantId,
        object: &ObjectTypeId,
        after: Option<RecordId>,
        limit: usize,
    ) -> StoreResult<Vec<Arc<Record>>> {
        let inner = self.lock()?;
        Ok(inner
            .archive
            .get(&(tenant.clone(), object.clone()))
            .map(|records| {
                records
                    .values()
                    .filter(|record| after.is_none_or(|a| record.id > a))
                    .take(limit)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    fn archive_counts(&self, tenant: &TenantId) -> StoreResult<Vec<(ObjectTypeId, u64)>> {
        let inner = self.lock()?;
        Ok(inner
            .archive
            .iter()
            .filter(|((t, _), records)| t == tenant && !records.is_empty())
            .map(|((_, object), records)| (object.clone(), records.len() as u64))
            .collect())
    }

    fn archive_replace(&self, tenant: &TenantId, records: &[Arc<Record>]) -> StoreResult<()> {
        let mut inner = self.lock()?;
        for record in records {
            let held = inner
                .archive
                .get(&(tenant.clone(), record.object.clone()))
                .is_some_and(|cold| cold.contains_key(&record.id));
            if !held {
                return Err(StoreError::Invalid(format!(
                    "record {} of {} is not archived",
                    record.id, record.object
                )));
            }
        }
        for record in records {
            if let Some(cold) = inner
                .archive
                .get_mut(&(tenant.clone(), record.object.clone()))
            {
                cold.insert(record.id, record.clone());
            }
        }
        Ok(())
    }

    fn archive_delete(
        &self,
        tenant: &TenantId,
        object: &ObjectTypeId,
        ids: &[RecordId],
    ) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let Some(cold) = inner.archive.get_mut(&(tenant.clone(), object.clone())) else {
            return Ok(0);
        };
        Ok(ids.iter().filter(|id| cold.remove(id).is_some()).count() as u64)
    }

    fn search_candidates(
        &self,
        tenant: &TenantId,
        probe: &strata_kernel::search::Probe,
    ) -> StoreResult<Vec<strata_kernel::search::Candidate>> {
        let inner = self.lock()?;
        let Some(state) = inner.tenants.get(tenant) else {
            return Ok(Vec::new());
        };
        let Some(def) = state.schema.objects.get(&probe.object) else {
            return Ok(Vec::new());
        };
        Ok(strata_kernel::search::candidates_in(
            state.records_of(&probe.object),
            def,
            probe,
        ))
    }

    fn segment_cursor(&self, tenant: &TenantId) -> StoreResult<u64> {
        Ok(self
            .lock()?
            .segments
            .get(tenant)
            .map_or(0, |tables| tables.published))
    }

    fn segment_catalog(&self, tenant: &TenantId) -> StoreResult<Vec<seg::Segment>> {
        Ok(self
            .lock()?
            .segments
            .get(tenant)
            .map(seg::SegmentTables::catalog)
            .unwrap_or_default())
    }

    fn segment_rows(
        &self,
        tenant: &TenantId,
        pairs: &[(seg::SegmentId, PrincipalId)],
    ) -> StoreResult<seg::Rows> {
        let inner = self.lock()?;
        Ok(match inner.segments.get(tenant) {
            Some(tables) => tables.rows(pairs),
            None => seg::SegmentTables::default().rows(pairs),
        })
    }

    fn segment_members(
        &self,
        tenant: &TenantId,
        segment: seg::SegmentId,
        after: Option<&PrincipalId>,
        limit: usize,
    ) -> StoreResult<Vec<seg::Membership>> {
        Ok(self
            .lock()?
            .segments
            .get(tenant)
            .map(|tables| tables.members_after(segment, after, limit))
            .unwrap_or_default())
    }

    fn segment_memberships_of(
        &self,
        tenant: &TenantId,
        person: &PrincipalId,
    ) -> StoreResult<Vec<seg::Membership>> {
        Ok(self
            .lock()?
            .segments
            .get(tenant)
            .map(|tables| tables.memberships_of(person))
            .unwrap_or_default())
    }

    fn segment_wakes_of(
        &self,
        tenant: &TenantId,
        person: &PrincipalId,
    ) -> StoreResult<Vec<seg::Wake>> {
        Ok(self
            .lock()?
            .segments
            .get(tenant)
            .map(|tables| {
                tables
                    .wakes
                    .iter()
                    .filter(|((_, p), _)| p == person)
                    .map(|((s, p), at)| seg::Wake {
                        segment: *s,
                        person: p.clone(),
                        at: *at,
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    fn segment_due(
        &self,
        tenant: &TenantId,
        segment: seg::SegmentId,
        at: Timestamp,
        limit: usize,
    ) -> StoreResult<Vec<seg::Wake>> {
        Ok(self
            .lock()?
            .segments
            .get(tenant)
            .map(|tables| tables.due(segment, at, limit))
            .unwrap_or_default())
    }

    fn segment_batches(&self, tenant: &TenantId) -> StoreResult<Vec<seg::Batch>> {
        Ok(self
            .lock()?
            .segments
            .get(tenant)
            .map(|tables| tables.batches.values().cloned().collect())
            .unwrap_or_default())
    }

    fn segment_referencing(
        &self,
        tenant: &TenantId,
        object: &ObjectTypeId,
        field: &FieldId,
        record: RecordId,
        after: Option<RecordId>,
        limit: usize,
    ) -> StoreResult<Vec<Arc<Record>>> {
        let inner = self.lock()?;
        let wanted = Value::Ref(record);
        Ok(inner
            .tenants
            .get(tenant)
            .map(|t| {
                t.records_of(object)
                    .filter(|r| crate::field_matches(r, field, &wanted))
                    .filter(|r| after.is_none_or(|a| r.id > a))
                    .take(limit)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    fn segment_subject_count(&self, tenant: &TenantId, object: &ObjectTypeId) -> StoreResult<u64> {
        Ok(self
            .lock()?
            .tenants
            .get(tenant)
            .map_or(0, |t| t.records_of(object).count() as u64))
    }

    fn segment_events_after(
        &self,
        tenant: &TenantId,
        after: u64,
        limit: usize,
    ) -> StoreResult<Vec<(u64, seg::SegmentEvent)>> {
        Ok(self
            .lock()?
            .segments
            .get(tenant)
            .map(|tables| tables.events_after(after, limit))
            .unwrap_or_default())
    }

    fn idempotent_result(
        &self,
        tenant: &TenantId,
        principal: &str,
        key: &str,
        now: Timestamp,
    ) -> StoreResult<Option<IdempotentResult>> {
        let inner = self.lock()?;
        let current = inner.generations.get(tenant).copied();
        Ok(inner
            .idempotency
            .get(&(tenant.clone(), principal.to_string(), key.to_string()))
            .filter(|(held, _)| held.recorded_at.0 >= now.0 - held.retention_ms)
            .map(|(held, receipt)| IdempotentResult {
                request_hash: held.request_hash.clone(),
                result: held.result.clone(),
                // The generation the tenant holds now, as the other adapters answer: what the
                // first commit produced is not kept.
                receipt: Receipt {
                    generation: current.unwrap_or(receipt.generation),
                    ..receipt.clone()
                },
            }))
    }

    fn events_after(
        &self,
        tenant: &TenantId,
        after: u64,
        limit: usize,
    ) -> StoreResult<Vec<DomainEvent>> {
        Ok(self
            .lock()?
            .events
            .iter()
            .filter(|(_, event, _)| event.tenant == *tenant && event.seq > after)
            .take(limit)
            .map(|(_, event, _)| event.clone())
            .collect())
    }

    fn outbox(&self, limit: usize) -> StoreResult<Vec<OutboxEntry>> {
        // Round-robin over the tenants, so a long backlog does not hold back another tenant.
        let inner = self.lock()?;
        let mut queues: BTreeMap<&TenantId, std::collections::VecDeque<OutboxEntry>> =
            BTreeMap::new();
        for (position, event, published) in inner.events.iter() {
            if !published {
                queues
                    .entry(&event.tenant)
                    .or_default()
                    .push_back(OutboxEntry {
                        position: *position,
                        event: event.clone(),
                    });
            }
        }
        let mut out = Vec::new();
        while out.len() < limit && queues.values().any(|q| !q.is_empty()) {
            for queue in queues.values_mut() {
                if out.len() >= limit {
                    break;
                }
                if let Some(entry) = queue.pop_front() {
                    out.push(entry);
                }
            }
        }
        Ok(out)
    }

    fn outbox_pending_of(&self, tenant: &TenantId) -> StoreResult<u64> {
        Ok(self
            .lock()?
            .events
            .iter()
            .filter(|(_, event, published)| !published && event.tenant == *tenant)
            .count() as u64)
    }

    fn mark_published(&self, tenant: &TenantId, position: u64) -> StoreResult<()> {
        for entry in self
            .lock()?
            .events
            .iter_mut()
            .filter(|(p, event, _)| event.tenant == *tenant && *p <= position)
        {
            entry.2 = true;
        }
        Ok(())
    }

    fn journal_after(
        &self,
        tenant: &TenantId,
        after: u64,
        limit: usize,
    ) -> StoreResult<Vec<JournalEntry>> {
        Ok(self
            .lock()?
            .journal
            .iter()
            .filter(|entry| entry.tenant == *tenant && entry.revision.0 > after)
            .take(limit)
            .cloned()
            .collect())
    }

    fn journal_count(&self, tenant: &TenantId) -> StoreResult<u64> {
        Ok(self
            .lock()?
            .journal
            .iter()
            .filter(|entry| entry.tenant == *tenant)
            .count() as u64)
    }

    fn put_session(&self, session: &SessionRecord) -> StoreResult<()> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(&session.tenant) {
            return Err(StoreError::NotFound(format!("tenant {}", session.tenant)));
        }
        let clash = inner
            .sessions
            .values()
            .any(|s| s.token_hash == session.token_hash && s.id != session.id);
        if clash {
            return Err(StoreError::Invalid(
                "session token is already in use".into(),
            ));
        }
        inner.sessions.insert(session.id.clone(), session.clone());
        Ok(())
    }

    fn session_seen(&self, id: &SessionId, at: Timestamp) -> StoreResult<()> {
        if let Some(s) = self.lock()?.sessions.get_mut(id) {
            s.last_seen_at = at;
        }
        Ok(())
    }

    fn session_authenticated(
        &self,
        id: &SessionId,
        at: Timestamp,
        network: Option<&str>,
    ) -> StoreResult<()> {
        if let Some(s) = self.lock()?.sessions.get_mut(id) {
            s.authenticated_at = at;
            s.network = network.map(str::to_string);
        }
        Ok(())
    }

    fn session_by_token(&self, token_hash: &str) -> StoreResult<Option<SessionRecord>> {
        Ok(self
            .lock()?
            .sessions
            .values()
            .find(|s| s.token_hash == token_hash)
            .cloned())
    }

    fn session(&self, id: &SessionId) -> StoreResult<Option<SessionRecord>> {
        Ok(self.lock()?.sessions.get(id).cloned())
    }

    fn live_sessions(&self, now: Timestamp) -> StoreResult<Vec<SessionRecord>> {
        Ok(self
            .lock()?
            .sessions
            .values()
            .filter(|s| s.revoked_at.is_none() && s.expires_at > now)
            .cloned()
            .collect())
    }

    fn live_sessions_of(
        &self,
        tenant: &TenantId,
        principal: Option<&strata_kernel::PrincipalId>,
        now: Timestamp,
    ) -> StoreResult<Vec<SessionRecord>> {
        Ok(self
            .lock()?
            .sessions
            .values()
            .filter(|s| {
                s.tenant == *tenant
                    && principal.is_none_or(|p| s.principal == *p)
                    && s.revoked_at.is_none()
                    && s.expires_at > now
            })
            .cloned()
            .collect())
    }

    fn purge_sessions(&self, before: Timestamp) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let count = inner.sessions.len();
        inner
            .sessions
            .retain(|_, s| s.expires_at >= before && s.revoked_at.is_none_or(|at| at >= before));
        Ok((count - inner.sessions.len()) as u64)
    }

    fn throttle_reserve(
        &self,
        tenant: &TenantId,
        rules: &[ThrottleRule],
        now: Timestamp,
    ) -> StoreResult<ThrottleVerdict> {
        let mut inner = self.lock()?;
        let mut next = Vec::with_capacity(rules.len());
        let mut until: Option<i64> = None;
        for rule in rules {
            let row = inner
                .throttle
                .get(&(tenant.clone(), rule.key.clone()))
                .copied();
            match throttle_step(row, rule, now.0) {
                Ok(row) => next.push((rule.key.clone(), row)),
                Err(locked) => until = Some(until.map_or(locked, |u| u.max(locked))),
            }
        }
        if let Some(until) = until {
            return Ok(ThrottleVerdict::Refused {
                until: Timestamp(until),
            });
        }
        for (key, row) in next {
            inner.throttle.insert((tenant.clone(), key), row);
        }
        Ok(ThrottleVerdict::Allowed)
    }

    fn throttle_settle(
        &self,
        tenant: &TenantId,
        key: &str,
        max: u32,
        how: ThrottleSettle,
    ) -> StoreResult<()> {
        let mut inner = self.lock()?;
        let slot = (tenant.clone(), key.to_string());
        match how {
            ThrottleSettle::Clear => {
                inner.throttle.remove(&slot);
            }
            ThrottleSettle::Refund => {
                if let Some(row) = inner.throttle.get_mut(&slot) {
                    *row = throttle_refund(*row, max);
                }
            }
        }
        Ok(())
    }

    fn purge_throttle(&self, now: Timestamp) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let count = inner.throttle.len();
        inner.throttle.retain(|_, row| row.expires_at > now.0);
        Ok((count - inner.throttle.len()) as u64)
    }

    fn account_of(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
    ) -> StoreResult<Option<Account>> {
        Ok(self
            .lock()?
            .accounts
            .values()
            .find(|account| account.tenant == *tenant && account.principal == *principal)
            .cloned())
    }

    fn put_passkey(&self, passkey: &PasskeyRecord) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        let slot = (passkey.tenant.clone(), passkey.id.clone());
        if inner.passkeys.contains_key(&slot) {
            return Ok(false);
        }
        inner.passkeys.insert(slot, passkey.clone());
        Ok(true)
    }

    fn passkey(&self, tenant: &TenantId, id: &str) -> StoreResult<Option<PasskeyRecord>> {
        Ok(self
            .lock()?
            .passkeys
            .get(&(tenant.clone(), id.to_string()))
            .cloned())
    }

    fn passkeys(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
    ) -> StoreResult<Vec<PasskeyRecord>> {
        let mut found: Vec<PasskeyRecord> = self
            .lock()?
            .passkeys
            .values()
            .filter(|p| p.tenant == *tenant && p.principal == *principal)
            .cloned()
            .collect();
        found.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
        Ok(found)
    }

    fn update_passkey(
        &self,
        tenant: &TenantId,
        id: &str,
        credential: &str,
        used_at: Timestamp,
    ) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        match inner.passkeys.get_mut(&(tenant.clone(), id.to_string())) {
            Some(record) => {
                record.credential = credential.to_string();
                record.last_used_at = Some(used_at);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    fn remove_passkey(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
        id: &str,
    ) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        let slot = (tenant.clone(), id.to_string());
        if inner
            .passkeys
            .get(&slot)
            .is_some_and(|p| p.principal == *principal)
        {
            inner.passkeys.remove(&slot);
            return Ok(true);
        }
        Ok(false)
    }

    fn put_passkey_challenge(&self, challenge: &PasskeyChallenge) -> StoreResult<()> {
        self.lock()?.challenges.insert(
            (challenge.tenant.clone(), challenge.id_hash.clone()),
            challenge.clone(),
        );
        Ok(())
    }

    fn take_passkey_challenge(
        &self,
        tenant: &TenantId,
        id_hash: &str,
        now: Timestamp,
    ) -> StoreResult<Option<PasskeyChallenge>> {
        let taken = self
            .lock()?
            .challenges
            .remove(&(tenant.clone(), id_hash.to_string()));
        Ok(taken.filter(|challenge| challenge.expires_at > now))
    }

    fn purge_passkey_challenges(&self, now: Timestamp) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let count = inner.challenges.len();
        inner.challenges.retain(|_, c| c.expires_at > now);
        Ok((count - inner.challenges.len()) as u64)
    }

    fn put_sign_in_link(&self, link: &SignInLink) -> StoreResult<()> {
        self.lock()?
            .links
            .insert((link.tenant.clone(), link.id_hash.clone()), link.clone());
        Ok(())
    }

    fn take_sign_in_link(
        &self,
        tenant: &TenantId,
        id_hash: &str,
    ) -> StoreResult<Option<SignInLink>> {
        Ok(self
            .lock()?
            .links
            .remove(&(tenant.clone(), id_hash.to_string())))
    }

    fn purge_sign_in_links(&self, now: Timestamp) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let count = inner.links.len();
        inner.links.retain(|_, link| link.expires_at >= now);
        Ok((count - inner.links.len()) as u64)
    }

    fn put_oidc_flow(&self, flow: &OidcFlow) -> StoreResult<()> {
        self.lock()?
            .flows
            .insert((flow.tenant.clone(), flow.id_hash.clone()), flow.clone());
        Ok(())
    }

    fn take_oidc_flow(&self, tenant: &TenantId, id_hash: &str) -> StoreResult<Option<OidcFlow>> {
        Ok(self
            .lock()?
            .flows
            .remove(&(tenant.clone(), id_hash.to_string())))
    }

    fn purge_oidc_flows(&self, now: Timestamp) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let count = inner.flows.len();
        inner.flows.retain(|_, flow| flow.expires_at >= now);
        Ok((count - inner.flows.len()) as u64)
    }

    fn put_saml_request(&self, request: &SamlRequest) -> StoreResult<()> {
        self.lock()?.saml_requests.insert(
            (request.tenant.clone(), request.id_hash.clone()),
            request.clone(),
        );
        Ok(())
    }

    fn take_saml_request(
        &self,
        tenant: &TenantId,
        id_hash: &str,
    ) -> StoreResult<Option<SamlRequest>> {
        Ok(self
            .lock()?
            .saml_requests
            .remove(&(tenant.clone(), id_hash.to_string())))
    }

    fn purge_saml_requests(&self, now: Timestamp) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let count = inner.saml_requests.len();
        inner
            .saml_requests
            .retain(|_, request| request.expires_at >= now);
        Ok((count - inner.saml_requests.len()) as u64)
    }

    fn put_saml_assertion(
        &self,
        tenant: &TenantId,
        provider: &str,
        id_hash: &str,
        expires_at: Timestamp,
    ) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(tenant) {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        }
        let slot = (tenant.clone(), provider.to_string(), id_hash.to_string());
        if inner.saml_assertions.contains_key(&slot) {
            return Ok(false);
        }
        inner.saml_assertions.insert(slot, expires_at);
        Ok(true)
    }

    fn purge_saml_assertions(&self, now: Timestamp) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let count = inner.saml_assertions.len();
        inner
            .saml_assertions
            .retain(|_, expires_at| *expires_at >= now);
        Ok((count - inner.saml_assertions.len()) as u64)
    }

    fn put_identity(&self, identity: &FederatedIdentity) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(&identity.tenant) {
            return Err(StoreError::NotFound(format!("tenant {}", identity.tenant)));
        }
        let slot = (
            identity.tenant.clone(),
            identity.provider.clone(),
            identity.subject.clone(),
        );
        if inner.identities.contains_key(&slot) {
            return Ok(false);
        }
        inner.identities.insert(slot, identity.clone());
        Ok(true)
    }

    fn identity(
        &self,
        tenant: &TenantId,
        provider: &str,
        subject: &str,
    ) -> StoreResult<Option<FederatedIdentity>> {
        Ok(self
            .lock()?
            .identities
            .get(&(tenant.clone(), provider.to_string(), subject.to_string()))
            .cloned())
    }

    fn put_totp(&self, totp: &TotpRecord) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        let slot = (totp.tenant.clone(), totp.principal.clone());
        if inner.totp.get(&slot).is_some_and(|held| held.confirmed) {
            return Ok(false);
        }
        inner.totp.insert(slot, totp.clone());
        Ok(true)
    }

    fn totp(&self, tenant: &TenantId, principal: &PrincipalId) -> StoreResult<Option<TotpRecord>> {
        Ok(self
            .lock()?
            .totp
            .get(&(tenant.clone(), principal.clone()))
            .cloned())
    }

    fn confirm_totp(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
        step: i64,
    ) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        match inner.totp.get_mut(&(tenant.clone(), principal.clone())) {
            Some(record) if !record.confirmed => {
                record.confirmed = true;
                record.last_step = step;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn use_totp_step(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
        step: i64,
    ) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        match inner.totp.get_mut(&(tenant.clone(), principal.clone())) {
            Some(record) if record.confirmed && record.last_step < step => {
                record.last_step = step;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn remove_totp(&self, tenant: &TenantId, principal: &PrincipalId) -> StoreResult<bool> {
        Ok(self
            .lock()?
            .totp
            .remove(&(tenant.clone(), principal.clone()))
            .is_some())
    }

    fn replace_recovery_codes(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
        hashes: &[String],
        _at: Timestamp,
    ) -> StoreResult<()> {
        self.lock()?.recovery_codes.insert(
            (tenant.clone(), principal.clone()),
            hashes.iter().cloned().collect(),
        );
        Ok(())
    }

    fn spend_recovery_code(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
        hash: &str,
    ) -> StoreResult<bool> {
        Ok(self
            .lock()?
            .recovery_codes
            .get_mut(&(tenant.clone(), principal.clone()))
            .is_some_and(|codes| codes.remove(hash)))
    }

    fn recovery_codes_left(&self, tenant: &TenantId, principal: &PrincipalId) -> StoreResult<u32> {
        Ok(self
            .lock()?
            .recovery_codes
            .get(&(tenant.clone(), principal.clone()))
            .map_or(0, |codes| codes.len() as u32))
    }

    fn put_pending(&self, pending: &PendingSignIn) -> StoreResult<()> {
        self.lock()?.pending.insert(
            (pending.tenant.clone(), pending.id_hash.clone()),
            pending.clone(),
        );
        Ok(())
    }

    fn attempt_pending(
        &self,
        tenant: &TenantId,
        id_hash: &str,
        now: Timestamp,
        max: u32,
    ) -> StoreResult<Option<PendingSignIn>> {
        let mut inner = self.lock()?;
        let slot = (tenant.clone(), id_hash.to_string());
        let Some(held) = inner.pending.get_mut(&slot) else {
            return Ok(None);
        };
        if held.expires_at <= now || held.attempts >= max {
            inner.pending.remove(&slot);
            return Ok(None);
        }
        held.attempts += 1;
        Ok(Some(held.clone()))
    }

    fn take_pending(
        &self,
        tenant: &TenantId,
        id_hash: &str,
        now: Timestamp,
    ) -> StoreResult<Option<PendingSignIn>> {
        let taken = self
            .lock()?
            .pending
            .remove(&(tenant.clone(), id_hash.to_string()));
        Ok(taken.filter(|pending| pending.expires_at > now))
    }

    fn put_recovery(&self, request: &RecoveryRequest) -> StoreResult<()> {
        let mut inner = self.lock()?;
        inner
            .recoveries
            .retain(|(t, _), r| !(t == &request.tenant && r.principal == request.principal));
        inner.recoveries.insert(
            (request.tenant.clone(), request.id_hash.clone()),
            request.clone(),
        );
        Ok(())
    }

    fn recovery(&self, tenant: &TenantId, id_hash: &str) -> StoreResult<Option<RecoveryRequest>> {
        Ok(self
            .lock()?
            .recoveries
            .get(&(tenant.clone(), id_hash.to_string()))
            .cloned())
    }

    fn take_recovery(
        &self,
        tenant: &TenantId,
        id_hash: &str,
    ) -> StoreResult<Option<RecoveryRequest>> {
        Ok(self
            .lock()?
            .recoveries
            .remove(&(tenant.clone(), id_hash.to_string())))
    }

    fn cancel_recovery(
        &self,
        tenant: &TenantId,
        id_hash: &str,
        cancel_hash: &str,
    ) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        let slot = (tenant.clone(), id_hash.to_string());
        if inner
            .recoveries
            .get(&slot)
            .is_some_and(|r| r.cancel_hash == cancel_hash)
        {
            inner.recoveries.remove(&slot);
            return Ok(true);
        }
        Ok(false)
    }

    fn purge_factor_challenges(&self, now: Timestamp) -> StoreResult<u64> {
        let mut inner = self.lock()?;
        let count = inner.pending.len() + inner.recoveries.len();
        inner.pending.retain(|_, p| p.expires_at > now);
        inner.recoveries.retain(|_, r| r.expires_at > now);
        Ok((count - inner.pending.len() - inner.recoveries.len()) as u64)
    }

    fn put_account(&self, account: &Account) -> StoreResult<()> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(&account.tenant) {
            return Err(StoreError::NotFound(format!("tenant {}", account.tenant)));
        }
        inner.accounts.insert(
            (account.tenant.clone(), account.login.clone()),
            account.clone(),
        );
        Ok(())
    }

    fn create_account(&self, account: &Account) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(&account.tenant) {
            return Err(StoreError::NotFound(format!("tenant {}", account.tenant)));
        }
        let key = (account.tenant.clone(), account.login.clone());
        if inner.accounts.contains_key(&key) {
            return Ok(false);
        }
        inner.accounts.insert(key, account.clone());
        Ok(true)
    }

    fn update_account(&self, expected: &Account, replacement: &Account) -> StoreResult<bool> {
        if expected.tenant != replacement.tenant || expected.login != replacement.login {
            return Err(StoreError::Invalid(
                "an account update keeps its tenant and login".into(),
            ));
        }
        let mut inner = self.lock()?;
        let key = (expected.tenant.clone(), expected.login.clone());
        match inner.accounts.get_mut(&key) {
            Some(current) if current == expected => {
                *current = replacement.clone();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn account(&self, tenant: &TenantId, login: &str) -> StoreResult<Option<Account>> {
        Ok(self
            .lock()?
            .accounts
            .get(&(tenant.clone(), login.to_string()))
            .cloned())
    }

    fn remove_account(&self, tenant: &TenantId, login: &str) -> StoreResult<bool> {
        Ok(self
            .lock()?
            .accounts
            .remove(&(tenant.clone(), login.to_string()))
            .is_some())
    }

    fn anonymise_ledger_principal(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
        expected: Option<&Generation>,
    ) -> StoreResult<strata_kernel::ledger::Anonymised> {
        let mut inner = self.lock()?;
        let held = inner.generations.get(tenant).copied();
        guard(&inner, tenant, expected)?;
        let Some(state) = inner.tenants.get_mut(tenant) else {
            return Ok(Default::default());
        };
        let state = Arc::make_mut(state);
        let done = match state.ledger.as_mut() {
            Some(ledger) => strata_kernel::ledger::anonymise(ledger, principal),
            None => Default::default(),
        };
        // The counter is raised when, and only when, the clearing changed what a load returns.
        if done != Default::default() {
            if let Some(held) = held {
                inner.generations.insert(tenant.clone(), held.raised());
                inner.marks.insert(
                    (tenant.clone(), crate::scope::HEADER.to_string()),
                    held.raised().counter,
                );
            }
        }
        Ok(done)
    }

    fn remove_principal(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
    ) -> StoreResult<PrincipalRemoval> {
        // Everything is removed under the one lock, so no sign-in sees half of it.
        let mut inner = self.lock()?;
        let inner = &mut *inner;
        let mut removed = PrincipalRemoval::default();
        fn drop_where<K: Ord + Clone, V>(
            rows: &mut BTreeMap<K, V>,
            doomed: impl Fn(&K, &V) -> bool,
        ) -> u64 {
            let before = rows.len();
            rows.retain(|key, value| !doomed(key, value));
            (before - rows.len()) as u64
        }
        removed.accounts = drop_where(&mut inner.accounts, |(t, _), a| {
            t == tenant && a.principal == *principal
        });
        removed.passkeys = drop_where(&mut inner.passkeys, |(t, _), p| {
            t == tenant && p.principal == *principal
        });
        removed.passkey_challenges = drop_where(&mut inner.challenges, |(t, _), c| {
            t == tenant && c.principal.as_ref() == Some(principal)
        });
        removed.provider_flows = drop_where(&mut inner.flows, |(t, _), f| {
            t == tenant && f.principal.as_ref() == Some(principal)
        }) + drop_where(&mut inner.saml_requests, |(t, _), r| {
            t == tenant && r.principal.as_ref() == Some(principal)
        });
        removed.identities = drop_where(&mut inner.identities, |(t, _, _), i| {
            t == tenant && i.principal == *principal
        });
        removed.totp_factors =
            drop_where(&mut inner.totp, |(t, p), _| t == tenant && p == principal);
        removed.recovery_codes = inner
            .recovery_codes
            .remove(&(tenant.clone(), principal.clone()))
            .map_or(0, |codes| codes.len() as u64);
        removed.pending_sign_ins = drop_where(&mut inner.pending, |(t, _), p| {
            t == tenant && p.principal == *principal
        });
        removed.sign_in_links = drop_where(&mut inner.links, |(t, _), l| {
            t == tenant && l.principal == *principal
        });
        removed.recovery_requests = drop_where(&mut inner.recoveries, |(t, _), r| {
            t == tenant && r.principal == *principal
        });
        Ok(removed)
    }

    fn doc_put(
        &self,
        tenant: &TenantId,
        kind: &str,
        key: &str,
        value: &str,
        create_only: bool,
    ) -> StoreResult<bool> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(tenant) {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        }
        let slot = (tenant.clone(), kind.to_string(), key.to_string());
        if create_only && inner.docs.contains_key(&slot) {
            return Ok(false);
        }
        inner.docs.insert(slot, value.to_string());
        Ok(true)
    }

    fn doc_get(&self, tenant: &TenantId, kind: &str, key: &str) -> StoreResult<Option<String>> {
        Ok(self
            .lock()?
            .docs
            .get(&(tenant.clone(), kind.to_string(), key.to_string()))
            .cloned())
    }

    fn doc_list(&self, tenant: &TenantId, kind: &str) -> StoreResult<Vec<(String, String)>> {
        Ok(self
            .lock()?
            .docs
            .iter()
            .filter(|((t, k, _), _)| t == tenant && k == kind)
            .map(|((_, _, key), value)| (key.clone(), value.clone()))
            .collect())
    }

    fn doc_remove(&self, tenant: &TenantId, kind: &str, key: &str) -> StoreResult<bool> {
        Ok(self
            .lock()?
            .docs
            .remove(&(tenant.clone(), kind.to_string(), key.to_string()))
            .is_some())
    }

    fn audit_append(&self, tenant: &TenantId, entry: &AuditEntry) -> StoreResult<()> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(tenant) {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        }
        let lines = inner.audit.entry(tenant.clone()).or_default();
        let previous = lines.last().map(|(_, chain)| chain.as_str()).unwrap_or("");
        let chain = crate::audit_chain::audit_link(previous, entry);
        lines.push((entry.clone(), chain));
        Ok(())
    }

    fn audit_list(
        &self,
        tenant: &TenantId,
        kind: Option<&str>,
        limit: usize,
    ) -> StoreResult<Vec<AuditEntry>> {
        let inner = self.lock()?;
        let mut lines: Vec<AuditEntry> = inner
            .audit
            .get(tenant)
            .map(|lines| {
                lines
                    .iter()
                    .map(|(line, _)| line)
                    .filter(|line| kind.is_none_or(|k| line.kind == k))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let excess = lines.len().saturating_sub(limit);
        lines.drain(..excess);
        Ok(lines)
    }

    fn audit_anchor(
        &self,
        tenant: &TenantId,
    ) -> StoreResult<Option<crate::audit_chain::AuditAnchor>> {
        Ok(self.lock()?.audit_anchors.get(tenant).cloned())
    }

    fn audit_anchor_advance(
        &self,
        tenant: &TenantId,
        at: i64,
    ) -> StoreResult<Option<crate::audit_chain::AuditAnchor>> {
        let mut inner = self.lock()?;
        let head = inner
            .audit
            .get(tenant)
            .and_then(|lines| lines.last().map(|(_, chain)| (lines.len() as u64, chain)))
            .map(|(seq, chain)| (seq, chain.clone()));
        let held = inner.audit_anchors.get(tenant).cloned();
        // An anchor that the chain no longer holds stays as it is: a chain cut or rewritten behind
        // it is not anchored over, so the verification still finds it.
        if let Some(anchor) = &held {
            let at_anchor = inner
                .audit
                .get(tenant)
                .and_then(|lines| lines.get((anchor.seq as usize).checked_sub(1)?))
                .map(|(_, chain)| chain);
            if at_anchor != Some(&anchor.chain) {
                return Ok(held);
            }
        }
        match (head, held) {
            (Some((seq, chain)), held) if held.as_ref().is_none_or(|a| a.seq < seq) => {
                let anchor = crate::audit_chain::AuditAnchor { seq, chain, at };
                inner.audit_anchors.insert(tenant.clone(), anchor.clone());
                Ok(Some(anchor))
            }
            (_, held) => Ok(held),
        }
    }

    fn audit_chain(
        &self,
        tenant: &TenantId,
        after: u64,
        limit: usize,
    ) -> StoreResult<Vec<crate::audit_chain::ChainedAuditEntry>> {
        let inner = self.lock()?;
        Ok(inner
            .audit
            .get(tenant)
            .map(|lines| {
                lines
                    .iter()
                    .enumerate()
                    .map(
                        |(index, (entry, chain))| crate::audit_chain::ChainedAuditEntry {
                            seq: index as u64 + 1,
                            entry: entry.clone(),
                            chain: Some(chain.clone()),
                        },
                    )
                    .filter(|line| line.seq > after)
                    .take(limit)
                    .collect()
            })
            .unwrap_or_default())
    }

    fn verified_address(
        &self,
        tenant: &TenantId,
        principal: &PrincipalId,
    ) -> StoreResult<Option<String>> {
        Ok(self
            .lock()?
            .accounts
            .values()
            .find(|account| account.tenant == *tenant && account.principal == *principal)
            .and_then(|account| account.verified_email.clone()))
    }

    fn create_snapshot(
        &self,
        tenant: &TenantId,
        label: &str,
        at: Timestamp,
    ) -> StoreResult<SnapshotInfo> {
        let mut inner = self.lock()?;
        let state = inner
            .tenants
            .get(tenant)
            .cloned()
            .ok_or_else(|| StoreError::NotFound(format!("tenant {tenant}")))?;
        let id = inner
            .snapshots
            .keys()
            .filter(|(t, _)| t == tenant)
            .map(|(_, id)| *id)
            .max()
            .unwrap_or(0)
            + 1;
        let info = SnapshotInfo {
            tenant: tenant.clone(),
            id,
            label: label.to_string(),
            revision: state.revision,
            hash: canon::hash_of(&*state),
            created_at: at,
        };
        inner
            .snapshots
            .insert((tenant.clone(), id), (info.clone(), state));
        Ok(info)
    }

    fn snapshots(&self, tenant: &TenantId) -> StoreResult<Vec<SnapshotInfo>> {
        Ok(self
            .lock()?
            .snapshots
            .iter()
            .filter(|((t, _), _)| t == tenant)
            .map(|(_, (info, _))| info.clone())
            .collect())
    }

    fn load_snapshot(&self, tenant: &TenantId, id: u64) -> StoreResult<TenantState> {
        self.lock()?
            .snapshots
            .get(&(tenant.clone(), id))
            .map(|(_, state)| TenantState::clone(state))
            .ok_or_else(|| StoreError::NotFound(format!("snapshot {id} of {tenant}")))
    }

    fn restore_snapshot(
        &self,
        tenant: &TenantId,
        id: u64,
        expected: Option<&Generation>,
    ) -> StoreResult<()> {
        let mut inner = self.lock()?;
        guard(&inner, tenant, expected)?;
        let mut state = inner
            .snapshots
            .get(&(tenant.clone(), id))
            .map(|(_, state)| state.clone())
            .ok_or_else(|| StoreError::NotFound(format!("snapshot {id} of {tenant}")))?;
        // Ledger entries are never removed (LDG-022, LDG-2911): a snapshot that lacks an entry
        // is not restored, nor one whose journal head is older than the last anchor of the
        // audit log (LDG-2924).
        let heads = strata_kernel::ledger_chain::heads(
            inner.tenants.get(tenant).and_then(|t| t.ledger.as_ref()),
        );
        let audit = inner.audit.get(tenant).map(Vec::as_slice).unwrap_or(&[]);
        crate::ledger_audit::check_restore(
            &heads,
            audit.iter().map(|(entry, _)| entry),
            state.ledger.as_ref(),
        )?;
        // A record of an append-only type is never removed or rewritten, by a restore either
        // (D-8422, OBS-3128).
        if let Some(current) = inner.tenants.get(tenant) {
            let held = strata_kernel::append_only::declared(&current.schema)
                .into_iter()
                .filter_map(|object| current.records.get(&object))
                .flat_map(|records| records.values().map(|record| &**record));
            if let Some(refusal) = strata_kernel::append_only::restore_refusal(held, &state) {
                return Err(StoreError::Invalid(refusal));
            }
        }
        // Event sequence numbers are never reused: the events stay and the counter does not go
        // back, so a subscriber that has passed a number still sees every later event.
        let seen = inner.tenants.get(tenant).map_or(0, |t| t.event_seq);
        if seen > state.event_seq {
            Arc::make_mut(&mut state).event_seq = seen;
        }
        inner
            .journal
            .retain(|entry| entry.tenant != *tenant || entry.revision <= state.revision);
        inner.stats.insert(
            tenant.clone(),
            crate::stats::Counts::of(
                state
                    .records
                    .values()
                    .flat_map(|records| records.values().map(|record| &**record)),
            ),
        );
        inner.tenants.insert(tenant.clone(), state);
        // A restore draws a new nonce and raises the counter: the rows are not any state the
        // generation was ever seen with.
        let counter = inner.generations.get(tenant).map_or(0, |held| held.counter) + 1;
        inner.generations.insert(
            tenant.clone(),
            Generation {
                nonce: self.nonces.draw(tenant),
                counter,
            },
        );
        inner.marks.insert(
            (tenant.clone(), crate::scope::EVERYTHING.to_string()),
            counter,
        );
        self.epoch.fetch_add(1, Ordering::Relaxed);
        // The membership and wake rows no longer rest on the records that were put back: every
        // segment is evaluated again as if its predicate had changed (WG-5167).
        let catalog = inner
            .segments
            .get(tenant)
            .map(seg::SegmentTables::catalog)
            .unwrap_or_default();
        if !catalog.is_empty() {
            let write = strata_kernel::segment_flow::restore_write(&catalog);
            if let Some(tables) = inner.segments.get_mut(tenant) {
                tables.memberships.clear();
                tables.wakes.clear();
                let _ = tables.apply(&write);
                for segment in tables.segments.values_mut() {
                    segment.member_count = 0;
                }
            }
            let jobs = crate::segment_jobs::of_write(&write, "restore", Timestamp(0));
            inner.add_jobs(tenant, &jobs, Timestamp(0));
        }
        Ok(())
    }

    fn platform_settings(&self) -> StoreResult<Vec<PlatformSetting>> {
        Ok(self.lock()?.platform_settings.values().cloned().collect())
    }

    fn platform_setting_write(
        &self,
        setting: &SettingId,
        value: Option<&Value>,
        expected_revision: u64,
        _at: Timestamp,
    ) -> StoreResult<PlatformWrite> {
        let mut inner = self.lock()?;
        let held = inner.platform_settings.get(setting);
        let current = held.map_or(0, |row| row.revision);
        if current != expected_revision {
            return Ok(PlatformWrite::Conflict { current });
        }
        let previous = held.and_then(|row| row.value.clone());
        let now = PlatformSetting {
            setting: setting.clone(),
            value: value.cloned(),
            revision: current + 1,
        };
        inner.platform_settings.insert(setting.clone(), now.clone());
        Ok(PlatformWrite::Written { now, previous })
    }

    fn reset(&self) -> StoreResult<()> {
        let mut inner = self.lock()?;
        // The counters are kept: a counter that fell back could repeat a value for other records.
        let counters = std::mem::take(&mut inner.object_revisions);
        *inner = Inner::default();
        inner.object_revisions = counters;
        self.epoch.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    fn reset_tenant(&self, tenant: &TenantId) -> StoreResult<()> {
        let mut inner = self.lock()?;
        self.epoch.fetch_add(1, Ordering::Relaxed);
        inner.tenants.remove(tenant);
        inner.stats.remove(tenant);
        inner.generations.remove(tenant);
        inner.positions.remove(tenant);
        inner.events.retain(|(_, event, _)| event.tenant != *tenant);
        inner.journal.retain(|entry| entry.tenant != *tenant);
        inner.idempotency.retain(|(t, _, _), _| t != tenant);
        inner.sessions.retain(|_, s| s.tenant != *tenant);
        inner.accounts.retain(|(t, _), _| t != tenant);
        inner.throttle.retain(|(t, _), _| t != tenant);
        inner.passkeys.retain(|(t, _), _| t != tenant);
        inner.challenges.retain(|(t, _), _| t != tenant);
        inner.links.retain(|(t, _), _| t != tenant);
        inner.flows.retain(|(t, _), _| t != tenant);
        inner.saml_requests.retain(|(t, _), _| t != tenant);
        inner.saml_assertions.retain(|(t, _, _), _| t != tenant);
        inner.identities.retain(|(t, _, _), _| t != tenant);
        inner.totp.retain(|(t, _), _| t != tenant);
        inner.recovery_codes.retain(|(t, _), _| t != tenant);
        inner.pending.retain(|(t, _), _| t != tenant);
        inner.recoveries.retain(|(t, _), _| t != tenant);
        inner.docs.retain(|(t, _, _), _| t != tenant);
        inner.audit.remove(tenant);
        inner.audit_anchors.remove(tenant);
        inner.archive.retain(|(t, _), _| t != tenant);
        inner.withdrawn.retain(|(t, _)| t != tenant);
        inner.snapshots.retain(|(t, _), _| t != tenant);
        inner.jobs.remove(tenant);
        inner.runs.remove(tenant);
        inner.steps.retain(|(t, _, _), _| t != tenant);
        inner.exceptions.remove(tenant);
        inner.schedules.retain(|(t, _), _| t != tenant);
        inner.run_keys.retain(|(t, _, _), _| t != tenant);
        inner.segments.remove(tenant);
        Ok(())
    }

    fn jobs_create(
        &self,
        tenant: &TenantId,
        new: &[NewJob],
        now: Timestamp,
    ) -> StoreResult<Vec<String>> {
        check_jobs(new)?;
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(tenant) {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        }
        Ok(inner.add_jobs(tenant, new, now))
    }

    fn job(&self, tenant: &TenantId, id: &str) -> StoreResult<Option<Job>> {
        Ok(self
            .lock()?
            .jobs
            .get(tenant)
            .and_then(|list| list.iter().find(|job| job.id == id).cloned()))
    }

    fn jobs_list(
        &self,
        tenant: &TenantId,
        before: Option<u64>,
        limit: usize,
    ) -> StoreResult<Vec<Job>> {
        Ok(self
            .lock()?
            .jobs
            .get(tenant)
            .map(|list| {
                list.iter()
                    .rev()
                    .filter(|job| before.is_none_or(|b| job.seq < b))
                    .take(limit)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    fn job_lease(
        &self,
        tenant: &TenantId,
        worker: &str,
        now: Timestamp,
    ) -> StoreResult<Option<Lease>> {
        let mut inner = self.lock()?;
        let Some(list) = inner.jobs.get_mut(tenant) else {
            return Ok(None);
        };
        let Some(job) = list
            .iter_mut()
            .filter(|job| jobs::leasable(job, now))
            .min_by_key(|job| (job.due_at, job.seq))
        else {
            return Ok(None);
        };
        let lease = jobs::apply_lease(job, worker, now);
        *job = lease.job.clone();
        Ok(Some(lease))
    }

    fn job_report(
        &self,
        tenant: &TenantId,
        id: &str,
        token: u64,
        report: &JobReport,
        writes: &WorkerWrites,
        now: Timestamp,
    ) -> StoreResult<Reported> {
        check_jobs(&writes.jobs)?;
        let mut inner = self.lock()?;
        let Some(job) = inner.job_mut(tenant, id) else {
            return Ok(Reported::Refused(format!("no job {id}")));
        };
        let next = match jobs::apply_report(job, token, report, now) {
            Ok(next) => next,
            Err(why) => return Ok(Reported::Refused(why)),
        };
        *job = next.clone();
        inner.write(tenant, writes, now);
        Ok(Reported::Recorded(Box::new(next)))
    }

    fn job_cancel(
        &self,
        tenant: &TenantId,
        id: &str,
        reason: &str,
        now: Timestamp,
    ) -> StoreResult<JobChange> {
        let mut inner = self.lock()?;
        let Some(job) = inner.job_mut(tenant, id) else {
            return Ok(JobChange::NotFound);
        };
        let change = jobs::apply_cancel(job, reason, now);
        if let JobChange::Changed(next) = &change {
            *job = next.clone();
        }
        Ok(change)
    }

    fn job_retry(&self, tenant: &TenantId, id: &str, now: Timestamp) -> StoreResult<JobChange> {
        let mut inner = self.lock()?;
        let Some(job) = inner.job_mut(tenant, id) else {
            return Ok(JobChange::NotFound);
        };
        let change = jobs::apply_retry(job, now);
        if let JobChange::Changed(next) = &change {
            *job = next.clone();
        }
        Ok(change)
    }

    fn jobs_due(&self, now: Timestamp, limit: usize) -> StoreResult<Vec<TenantId>> {
        // In memory every tenant is at hand: the earliest due job of each tenant is its wake time.
        let inner = self.lock()?;
        let mut due: Vec<(Timestamp, &TenantId)> = inner
            .jobs
            .iter()
            .filter(|(tenant, _)| inner.tenants.contains_key(*tenant))
            .filter_map(|(tenant, list)| {
                list.iter()
                    .filter(|job| jobs::leasable(job, now))
                    .map(|job| job.due_at)
                    .min()
                    .map(|at| (at, tenant))
            })
            .collect();
        due.sort();
        Ok(due
            .into_iter()
            .take(limit)
            .map(|(_, tenant)| tenant.clone())
            .collect())
    }

    fn automation_write(
        &self,
        tenant: &TenantId,
        writes: &WorkerWrites,
        now: Timestamp,
    ) -> StoreResult<()> {
        check_jobs(&writes.jobs)?;
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(tenant) {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        }
        if let Some(guard) = &writes.only_if_awaiting {
            let held = inner
                .steps
                .get(&(tenant.clone(), guard.run.clone(), guard.sequence));
            if !held.is_some_and(crate::jobs::awaits_decision) {
                return Err(crate::jobs::decision_conflict());
            }
        }
        inner.write(tenant, writes, now);
        Ok(())
    }

    fn automation_run(&self, tenant: &TenantId, run: &str) -> StoreResult<Option<RunRecord>> {
        Ok(self
            .lock()?
            .runs
            .get(tenant)
            .and_then(|list| list.iter().find(|held| held.run == run).cloned()))
    }

    fn automation_runs(
        &self,
        tenant: &TenantId,
        automation: Option<&WorkflowId>,
        state: Option<RunState>,
        before: Option<u64>,
        limit: usize,
    ) -> StoreResult<Vec<RunRecord>> {
        Ok(self
            .lock()?
            .runs
            .get(tenant)
            .map(|list| {
                list.iter()
                    .rev()
                    .filter(|run| before.is_none_or(|b| run.seq < b))
                    .filter(|run| automation.is_none_or(|a| run.automation == *a))
                    .filter(|run| state.is_none_or(|s| run.state == s))
                    .take(limit)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    fn automation_steps(
        &self,
        tenant: &TenantId,
        run: &str,
        after: Option<u64>,
        limit: usize,
    ) -> StoreResult<Vec<StepRecord>> {
        Ok(self
            .lock()?
            .steps
            .range(
                (
                    tenant.clone(),
                    run.to_string(),
                    after.map_or(0, |a| a.saturating_add(1)),
                )..=(tenant.clone(), run.to_string(), u64::MAX),
            )
            .take(limit)
            .map(|(_, step)| step.clone())
            .collect())
    }

    fn automation_exceptions(
        &self,
        tenant: &TenantId,
        kind: Option<ExceptionKind>,
        unsettled: bool,
        before: Option<u64>,
        limit: usize,
    ) -> StoreResult<Vec<ExceptionRecord>> {
        Ok(self
            .lock()?
            .exceptions
            .get(tenant)
            .map(|list| {
                list.iter()
                    .rev()
                    .filter(|record| before.is_none_or(|b| record.seq < b))
                    .filter(|record| kind.is_none_or(|k| record.kind == k))
                    .filter(|record| !unsettled || !record.settled)
                    .take(limit)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    fn automation_exception_settle(
        &self,
        tenant: &TenantId,
        id: &str,
        release: bool,
        now: Timestamp,
    ) -> StoreResult<Settled> {
        let mut inner = self.lock()?;
        let Some(record) = inner
            .exceptions
            .get(tenant)
            .and_then(|list| list.iter().find(|record| record.id == id))
            .cloned()
        else {
            return Ok(Settled::NotFound);
        };
        if let Some(why) = jobs::settle_problem(&record, release) {
            return Ok(Settled::Conflict(why));
        }
        let mut released = None;
        if release {
            let job_id = record.job.clone().unwrap_or_default();
            let Some(job) = inner.job_mut(tenant, &job_id) else {
                return Ok(Settled::Conflict(format!("no job {job_id} to release")));
            };
            match jobs::apply_retry(job, now) {
                JobChange::Changed(next) => *job = next,
                _ => {
                    return Ok(Settled::Conflict(format!(
                        "job {job_id} has not failed and cannot be given another attempt"
                    )))
                }
            }
            released = Some(job_id);
        }
        if let Some(held) = inner
            .exceptions
            .get_mut(tenant)
            .and_then(|list| list.iter_mut().find(|record| record.id == id))
        {
            held.settled = true;
        }
        Ok(Settled::Done { job: released })
    }

    fn schedule_set(
        &self,
        tenant: &TenantId,
        set: &ScheduleSet,
        now: Timestamp,
    ) -> StoreResult<Schedule> {
        let mut inner = self.lock()?;
        if !inner.tenants.contains_key(tenant) {
            return Err(StoreError::NotFound(format!("tenant {tenant}")));
        }
        let key = (tenant.clone(), set.id.clone());
        let outcome = schedules::apply_set(inner.schedules.get(&key), set, now);
        if let Some(job) = &outcome.create {
            check_jobs(std::slice::from_ref(job))?;
        }
        if outcome.replace_open {
            if let Some(list) = inner.jobs.get_mut(tenant) {
                for job in list.iter_mut() {
                    let ours = matches!(
                        &job.work,
                        JobWork::ScheduleDue { schedule, .. } if *schedule == set.id
                    );
                    if ours {
                        if let JobChange::Changed(next) =
                            jobs::apply_cancel(job, "the rule of the schedule was changed", now)
                        {
                            *job = next;
                        }
                    }
                }
            }
        }
        if let Some(job) = &outcome.create {
            inner.add_jobs(tenant, std::slice::from_ref(job), now);
        }
        inner.schedules.insert(key, outcome.schedule.clone());
        Ok(outcome.schedule)
    }

    fn schedule(&self, tenant: &TenantId, id: &str) -> StoreResult<Option<Schedule>> {
        Ok(self
            .lock()?
            .schedules
            .get(&(tenant.clone(), id.to_string()))
            .cloned())
    }

    fn schedules(&self, tenant: &TenantId) -> StoreResult<Vec<Schedule>> {
        Ok(self
            .lock()?
            .schedules
            .iter()
            .filter(|((held, _), _)| held == tenant)
            .map(|(_, schedule)| schedule.clone())
            .collect())
    }

    fn run_key_holder(
        &self,
        tenant: &TenantId,
        automation: &WorkflowId,
        key: &str,
    ) -> StoreResult<Option<String>> {
        Ok(self
            .lock()?
            .run_keys
            .get(&(
                tenant.clone(),
                automation.as_str().to_string(),
                key.to_string(),
            ))
            .cloned())
    }

    fn open_run_key_starts(
        &self,
        tenant: &TenantId,
        automation: &WorkflowId,
        key: &str,
    ) -> StoreResult<Vec<Job>> {
        Ok(self
            .lock()?
            .jobs
            .get(tenant)
            .map(|list| {
                list.iter()
                    .filter(|job| !job.state.ended())
                    .filter(|job| {
                        matches!(
                            &job.work,
                            JobWork::StartRun {
                                automation: held,
                                run_key: Some(held_key),
                                ..
                            } if held == automation && held_key == key
                        )
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    fn purge_automation(
        &self,
        now: Timestamp,
        retention: &AutomationRetention,
    ) -> StoreResult<AutomationPurged> {
        let mut inner = self.lock()?;
        let mut purged = AutomationPurged::default();
        for list in inner.jobs.values_mut() {
            let before = list.len();
            list.retain(|job| !jobs::job_expired(job, now, retention));
            purged.jobs += (before - list.len()) as u64;
        }
        let mut gone: Vec<(TenantId, String)> = Vec::new();
        for (tenant, list) in inner.runs.iter_mut() {
            list.retain(|run| {
                let expired = jobs::run_expired(run, now, retention);
                if expired {
                    gone.push((tenant.clone(), run.run.clone()));
                }
                !expired
            });
        }
        purged.runs = gone.len() as u64;
        for (tenant, run) in &gone {
            let before = inner.steps.len();
            inner
                .steps
                .retain(|(t, r, _), _| !(t == tenant && r == run));
            purged.steps += (before - inner.steps.len()) as u64;
        }
        for list in inner.exceptions.values_mut() {
            let before = list.len();
            list.retain(|record| !jobs::exception_expired(record, now, retention));
            purged.exceptions += (before - list.len()) as u64;
        }
        Ok(purged)
    }
}

/// Apply one commit, with the segment write its change decided when it has one, under the lock:
/// everything or nothing.
fn commit_in(
    inner: &mut Inner,
    commit: &Commit,
    write: Option<&seg::SegmentWrite>,
    nonces: &dyn NonceSource,
) -> StoreResult<Receipt> {
    let tenant = &commit.delta.tenant;
    if commit.expected_generation.is_none() && commit.delta.base_revision.is_some() {
        return Err(StoreError::Invalid(
            "a commit with a base revision names the generation it was decided on".into(),
        ));
    }
    let current = inner.tenants.get(tenant).cloned();
    let found = current.as_ref().map(|t| t.revision);
    let held = inner.generations.get(tenant).copied();
    if found != commit.delta.base_revision || commit.expected_generation != held {
        return Err(StoreError::Conflict {
            expected: commit.delta.base_revision,
            found,
            found_generation: held,
        });
    }
    check_event_sequence(commit, current.as_ref().map_or(0, |t| t.event_seq))?;
    let commit_now = commit.journal.context.now.0;
    if let Some(entry) = &commit.idempotency {
        let scope = (tenant.clone(), entry.principal.clone(), entry.key.clone());
        if inner
            .idempotency
            .get(&scope)
            .is_some_and(|(held, _)| held.recorded_at.0 >= commit_now - held.retention_ms)
        {
            return Err(StoreError::Invalid(
                "the idempotency key is already recorded".into(),
            ));
        }
    }
    check_jobs(&commit.jobs)?;
    let next = apply_delta(current.as_deref(), &commit.delta)
        .map_err(|e| StoreError::Invalid(strata_kernel::ext::DomainErrorExt::describe(&e)))?;
    if let Some(write) = write {
        if let Some(tables) = inner.segments.get(tenant) {
            tables
                .check(write)
                .map_err(|_| crate::segments::write_conflict())?;
        } else if !write.is_empty() {
            seg::SegmentTables::default()
                .check(write)
                .map_err(|_| crate::segments::write_conflict())?;
        }
    }

    // Nothing above changed the store; everything below cannot fail.
    let counts = inner.stats.entry(tenant.clone()).or_default();
    // Each op against the record as the ops before it in this commit left it.
    let mut written: BTreeMap<(ObjectTypeId, RecordId), Option<Arc<Record>>> = BTreeMap::new();
    for op in &commit.delta.ops {
        let (object, id, new) = match op {
            strata_kernel::DeltaOp::PutRecord(record) => {
                (&record.object, record.id, Some(record.clone()))
            }
            strata_kernel::DeltaOp::DeleteRecord { object, id } => (object, *id, None),
            _ => continue,
        };
        let key = (object.clone(), id);
        let old = match written.get(&key) {
            Some(old) => old.clone(),
            None => current
                .as_deref()
                .and_then(|t| t.records.get(object))
                .and_then(|by_id| by_id.get(&id))
                .cloned(),
        };
        let _ = crate::stats::apply(counts, old.as_deref(), new.as_deref());
        written.insert(key, new);
    }
    inner.tenants.insert(tenant.clone(), Arc::new(next));
    let produced = match held {
        Some(held) => held.raised(),
        None => Generation::first(nonces.draw(tenant)),
    };
    inner.generations.insert(tenant.clone(), produced);
    for key in crate::scope::commit_written_keys(commit) {
        inner.marks.insert((tenant.clone(), key), produced.counter);
    }
    for object in crate::changed_objects(&commit.delta) {
        *inner
            .object_revisions
            .entry((tenant.clone(), object))
            .or_insert(0) += 1;
    }
    if let Some(write) = write.filter(|w| !w.is_empty()) {
        let tables = inner.segments.entry(tenant.clone()).or_default();
        // Checked above, under the same lock.
        let _ = tables.apply(write);
    }
    let now = commit.journal.context.now;
    inner.add_jobs(tenant, &commit.jobs, now);
    inner.add_exceptions(tenant, &commit.exceptions);
    // The audit lines of the ledger entries, in the commit that wrote them (LDG-2925).
    for entry in &commit.audit {
        let lines = inner.audit.entry(tenant.clone()).or_default();
        let previous = lines.last().map(|(_, chain)| chain.as_str()).unwrap_or("");
        let chain = crate::audit_chain::audit_link(previous, entry);
        lines.push((entry.clone(), chain));
    }
    let mut last_position = None;
    for event in &commit.events {
        let next = inner.positions.entry(tenant.clone()).or_insert(0);
        *next += 1;
        let position = *next;
        inner.events.push((position, event.clone(), false));
        last_position = Some(position);
    }
    inner.journal.push(commit.journal.clone());
    let receipt = Receipt {
        revision: commit.delta.new_revision,
        last_position,
        generation: produced,
    };
    inner
        .idempotency
        .retain(|_, (held, _)| held.recorded_at.0 >= commit_now - held.retention_ms);
    if let Some(entry) = &commit.idempotency {
        inner.idempotency.insert(
            (tenant.clone(), entry.principal.clone(), entry.key.clone()),
            (entry.clone(), receipt.clone()),
        );
    }
    for session in inner.sessions.values_mut() {
        if session.tenant == *tenant
            && commit.revoke_sessions.contains(&session.principal)
            && session.revoked_at.is_none()
        {
            session.revoked_at = Some(now);
        }
    }
    Ok(receipt)
}

/// Compare the generation a caller expects with the one the tenant holds. `None` is the
/// unguarded control-plane call.
fn guard(inner: &Inner, tenant: &TenantId, expected: Option<&Generation>) -> StoreResult<()> {
    let held = inner.generations.get(tenant).copied();
    match expected {
        Some(expected) if Some(*expected) != held => Err(StoreError::Conflict {
            expected: None,
            found: inner.tenants.get(tenant).map(|t| t.revision),
            found_generation: held,
        }),
        _ => Ok(()),
    }
}
