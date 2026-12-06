//! Copying one tenant from one store to another through the store contract, and comparing them.
//!
//! This is what makes the choice of database swappable and testable: the same tenant, written to
//! SQLite and to PostgreSQL by the same code, must hash the same and answer the same reads.
//!
//! The copy replays the source tenant's journal. Each journal entry holds the intent and the
//! context of one accepted transition, so `execute` on the destination decides it again with the
//! kernel and commits it, exactly as it was committed on the source. Nothing in the copy knows
//! either database. The destination's journal is then compared entry by entry (revision, delta
//! hash, events hash), so a store that derived another state from the same history fails here.
//!
//! What the copy does not carry, and a tenant move needs: the tenant's segments, sessions,
//! accounts, jobs, snapshots and outbox positions. It moves what the content hash covers (the
//! tenant's schema, members, counters and records), its journal and its events. The export format
//! of the tenant move (WG-6331) replaces this function; keep `compare` as the check that a move
//! arrived whole.

use crate::CorpusError;
use strata_kernel::canon::hash_of;
use strata_kernel::{Intent, StateNeed, TenantId};
use strata_storage_api::{execute, Store};

/// Journal entries and events read per call.
const PAGE: usize = 500;

/// What a copy carried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copied {
    /// Journal entries replayed.
    pub entries: u64,
    /// The destination's content hash after the replay.
    pub hash: String,
}

/// Replay `tenant`'s journal from `from` onto `to`, which must not hold the tenant.
pub fn copy_tenant(
    from: &dyn Store,
    to: &dyn Store,
    tenant: &TenantId,
) -> Result<Copied, CorpusError> {
    let mut after = 0;
    let mut entries = 0u64;
    let mut begun = false;
    loop {
        let page = from
            .journal_after(tenant, after, PAGE)
            .map_err(CorpusError::from_display)?;
        let Some(last) = page.last() else { break };
        after = last.revision.0;
        for entry in &page {
            if matches!(entry.intent, Intent::CreateTenant { .. }) {
                // As the install does: the directory lists the tenant as provisioning from its
                // creating commit until the last step.
                to.begin_provisioning(tenant)
                    .map_err(CorpusError::from_display)?;
                begun = true;
            }
            let done = execute(to, &entry.intent, &entry.context).map_err(|e| {
                CorpusError::new(format!("replaying revision {}: {e:?}", entry.revision.0))
            })?;
            if done.receipt.revision != entry.revision {
                return Err(CorpusError::new(format!(
                    "replaying revision {} produced revision {}",
                    entry.revision.0, done.receipt.revision.0
                )));
            }
            entries += 1;
        }
    }
    if entries == 0 {
        return Err(CorpusError::new(format!(
            "the source holds no journal for tenant {}",
            tenant.as_str()
        )));
    }
    if begun {
        to.finish_provisioning(tenant)
            .map_err(CorpusError::from_display)?;
    }
    let hash = hash_of(
        &to.load_complete(tenant)
            .map_err(CorpusError::from_display)?
            .tenant,
    );
    Ok(Copied { entries, hash })
}

/// What was compared between two stores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compared {
    /// The content hash both hold.
    pub hash: String,
    pub journal_entries: u64,
    pub events: u64,
    /// Object types whose records were read one type at a time and found equal.
    pub object_types: usize,
}

/// Compare `tenant` on two stores: the content hash, every journal entry, every event, and the
/// records of each object type read through the store's own read path (`StateNeed::AllOf`).
/// Every difference is reported, not only the first.
pub fn compare(a: &dyn Store, b: &dyn Store, tenant: &TenantId) -> Result<Compared, CorpusError> {
    let mut problems: Vec<String> = Vec::new();
    let state_a = a.load_complete(tenant).map_err(CorpusError::from_display)?;
    let state_b = b.load_complete(tenant).map_err(CorpusError::from_display)?;
    let hash = hash_of(&state_a.tenant);
    if hash != hash_of(&state_b.tenant) {
        problems.push(format!(
            "content hash differs: {hash} against {}",
            hash_of(&state_b.tenant)
        ));
    }

    let (mut journal_entries, mut events) = (0u64, 0u64);
    let mut after = 0;
    loop {
        let pa = a
            .journal_after(tenant, after, PAGE)
            .map_err(CorpusError::from_display)?;
        let pb = b
            .journal_after(tenant, after, PAGE)
            .map_err(CorpusError::from_display)?;
        if hash_of(&pa) != hash_of(&pb) {
            problems.push(format!("journal differs after revision {after}"));
            break;
        }
        let Some(last) = pa.last() else { break };
        journal_entries += pa.len() as u64;
        after = last.revision.0;
    }
    let mut after = 0;
    loop {
        let pa = a
            .events_after(tenant, after, PAGE)
            .map_err(CorpusError::from_display)?;
        let pb = b
            .events_after(tenant, after, PAGE)
            .map_err(CorpusError::from_display)?;
        if hash_of(&pa) != hash_of(&pb) {
            problems.push(format!("events differ after sequence {after}"));
            break;
        }
        let Some(last) = pa.last() else { break };
        events += pa.len() as u64;
        after = last.seq;
    }

    let mut object_types = 0;
    if let Some(tenant_a) = state_a.tenant.as_deref() {
        for object in tenant_a.records.keys() {
            let need = [StateNeed::AllOf(object.clone())];
            let read = |s: &dyn Store| -> Result<String, CorpusError> {
                let state = s.load(tenant, &need).map_err(CorpusError::from_display)?;
                Ok(hash_of(
                    &state
                        .tenant
                        .as_deref()
                        .and_then(|t| t.records.get(object))
                        .cloned(),
                ))
            };
            if read(a)? != read(b)? {
                problems.push(format!("records of {} differ", object.as_str()));
            }
            object_types += 1;
        }
    }

    if problems.is_empty() {
        Ok(Compared {
            hash,
            journal_entries,
            events,
            object_types,
        })
    } else {
        Err(CorpusError::new(problems.join("\n")))
    }
}
