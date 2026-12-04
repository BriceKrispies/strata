//! The recount of a maintained summary (D-8707, SCL-022): the same aggregate computed again from
//! every record of its object type, a page at a time and with no bound, beside the summary the
//! store holds. Every page is read at the revision of the first load; a commit in between makes the
//! recount a conflict rather than an answer about no revision at all.

use crate::{Store, StoreError, StoreResult};
use std::time::Instant;
use strata_kernel::summary::{self, Recount};
use strata_kernel::summary_check::{Mismatch, Verify};
use strata_kernel::{StateNeed, StateRevision, SummaryState, TenantId};

/// What a recount found.
#[derive(Clone, Debug)]
pub struct Recounted {
    pub key: String,
    /// The records of the object type read.
    pub examined: u64,
    /// The revision every page was read at.
    pub revision: StateRevision,
    /// The summary as the store holds it, if it holds one.
    pub held: Option<SummaryState>,
    /// The groups the records give.
    pub recount: SummaryState,
    /// Where the summary's served answer differs from the independent recount
    /// ([`strata_kernel::summary_check`]).
    pub mismatches: Vec<Mismatch>,
    pub millis: u128,
}

impl Recounted {
    /// The summary is ready, holds exactly the groups of the recount, and serves what the
    /// independent recount computes.
    pub fn equal(&self) -> bool {
        self.mismatches.is_empty()
            && self
                .held
                .as_ref()
                .is_some_and(|h| h.ready && summary::same_groups(h, &self.recount))
    }

    /// The group ids on which the two differ.
    pub fn differences(&self) -> Vec<String> {
        match &self.held {
            Some(held) => summary::differences(held, &self.recount),
            None => self.recount.groups.keys().cloned().collect(),
        }
    }
}

/// Recount the summary `key` of `tenant`, `page` records at a time. `None` when the tenant declares
/// no such summary.
pub fn recount(
    store: &dyn Store,
    tenant: &TenantId,
    key: &str,
    page: u32,
) -> StoreResult<Option<Recounted>> {
    let started = Instant::now();
    let first = store.load(tenant, &[StateNeed::Summary(key.to_string())])?;
    let Some(held_tenant) = first.tenant else {
        return Err(StoreError::NotFound(format!("tenant {tenant}")));
    };
    let revision = held_tenant.revision;
    let schema = held_tenant.schema.clone();
    let Some(mut counting) = Recount::new(&schema, key) else {
        return Ok(None);
    };
    let mut verify = Verify::new(&schema, key).expect("declared");
    let object = counting.object().clone();
    let mut after = None;
    loop {
        let loaded = store.load(
            tenant,
            &[StateNeed::PageOf {
                object: object.clone(),
                after,
                limit: page,
            }],
        )?;
        let Some(t) = loaded.tenant else { break };
        if t.revision != revision {
            return Err(StoreError::Conflict {
                expected: Some(revision),
                found: Some(t.revision),
                found_generation: None,
            });
        }
        let records: Vec<_> = t
            .records
            .get(&object)
            .map(|m| m.values().cloned().collect())
            .unwrap_or_default();
        counting.add(records.iter());
        verify.add(records.iter());
        match records.last() {
            Some(last) if records.len() == page as usize => after = Some(last.id),
            _ => break,
        }
    }
    let examined = counting.examined;
    let recount = counting.finish(schema.version);
    let held = held_tenant
        .summaries
        .as_ref()
        .and_then(|s| s.get(key))
        .map(|s| SummaryState::clone(s));
    let mismatches = verify.compare(held.as_ref());
    Ok(Some(Recounted {
        key: key.to_string(),
        examined,
        revision,
        held,
        recount,
        mismatches,
        millis: started.elapsed().as_millis(),
    }))
}
