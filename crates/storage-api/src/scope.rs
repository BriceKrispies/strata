//! Conflicts by read set and write set (ST-4).
//!
//! A decision reads some keys of its tenant: object types (every record of the type, including
//! ones not created yet, so a lookup by value has no phantom), the header (schema, members,
//! settings, ledger) and summaries. A commit writes keys. A commit decided on the view at
//! generation `since` is accepted while no key it read has been written since: backward
//! validation. Keys it did not read may have changed; the counters (revision, record id, event
//! sequence, outbox position) are then allocated after validation, in commit order, by deciding
//! again on the decision's own state with the counters the store holds now ([`Rebase`]).
//!
//! Summary deltas commute: a commit that only adds a delta to a summary does not read it, so two
//! such commits never conflict. A decision whose acceptance depends on a summary (a guard, a cap,
//! an overflow check) lists the summary among its reads, and then any concurrent delta conflicts.
//! The Lean statement is `Strata.Concurrency.serializable` (`lean/Strata/Concurrency.lean`).

use crate::{Commit, Generation, StoreError, StoreResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use strata_kernel::{DeltaOp, Need, StateDelta, StateRevision};

/// The key of the tenant's header: schema, members, settings, ledger. Every decision reads it.
/// Not a valid object type id, so it never names a type.
pub const HEADER: &str = "#header";

/// The key raised when the whole tenant is replaced (a restore). Every decision reads it.
pub const EVERYTHING: &str = "";

/// The key of a maintained summary. A commit that applies a delta to it writes it; a decision
/// that reads its value must list it among its reads.
pub fn summary_key(name: &str) -> String {
    format!("#summary:{name}")
}

/// The key of an object type.
pub fn type_key(object: &strata_kernel::ObjectTypeId) -> String {
    object.as_str().to_string()
}

/// What a scoped commit's decision read, and the view it read it in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitScope {
    /// The generation of the view the decision was made on (or that the caller was shown).
    pub since: Generation,
    /// The keys read, besides [`HEADER`] and [`EVERYTHING`], which every decision reads.
    pub reads: BTreeSet<String>,
}

impl CommitScope {
    /// Every key the store compares: the reads with the header and the whole-tenant key.
    pub fn keys(&self) -> BTreeSet<String> {
        let mut keys = self.reads.clone();
        keys.insert(HEADER.to_string());
        keys.insert(EVERYTHING.to_string());
        keys
    }
}

/// The keys a decision that loaded `needs` read: the object type of every need (a record need
/// too, so the granularity is the type), and the header for the ledger.
pub fn read_keys<'a>(needs: impl IntoIterator<Item = &'a Need>) -> BTreeSet<String> {
    needs
        .into_iter()
        .map(|need| match need {
            Need::Record { object, .. }
            | Need::ByField { object, .. }
            | Need::AllOf(object)
            | Need::PageOf { object, .. }
            | Need::ByFields { object, .. }
            | Need::IndexPage { object, .. }
            | Need::PairPage { object, .. } => type_key(object),
            Need::Ledger(_) => HEADER.to_string(),
        })
        .collect()
}

/// The keys a delta writes: the object type of every record it puts or deletes, and the header
/// for anything else. A store marks each with the generation the commit produces.
pub fn written_keys(delta: &StateDelta) -> BTreeSet<String> {
    delta
        .ops
        .iter()
        .map(|op| match op {
            DeltaOp::PutRecord(record) => type_key(&record.object),
            DeltaOp::DeleteRecord { object, .. } => type_key(object),
            _ => HEADER.to_string(),
        })
        .collect()
}

/// Whether a commit that wrote `earlier` conflicts with a later one that read `later_reads`:
/// only a key the later one read and the earlier one wrote. Writes against writes never
/// conflict (the later commit's write wins, as in the serial order), and neither do two
/// summary deltas.
pub fn conflicts(earlier: &BTreeSet<String>, later_reads: &BTreeSet<String>) -> bool {
    let mut later = later_reads.clone();
    later.insert(HEADER.to_string());
    later.insert(EVERYTHING.to_string());
    earlier.iter().any(|key| later.contains(key))
}

/// The counters a store holds when it rebases a commit: what the decision is made again with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RebaseBase {
    pub revision: StateRevision,
    pub next_record: u64,
    pub event_seq: u64,
    pub generation: Generation,
}

/// Decide the commit again on the decision's own state with the store's current counters. Called
/// inside the store's write transaction, so it must not touch the store. An error refuses the
/// commit and is returned to the caller as it is.
pub type Rebase<'a> = dyn Fn(&RebaseBase) -> StoreResult<Commit> + 'a;

/// What the store does with a scoped commit, from what it holds in its write transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The commit's base is the store's: apply it as it is.
    Apply,
    /// Nothing read changed, but the tenant moved on: apply the rebased commit.
    Rebase,
    /// A key read changed since the view, or the tenant was replaced.
    Conflict,
}

/// The check every adapter makes. `held` is the tenant's generation and `found` its revision;
/// `mark` answers the generation counter that last wrote a key (0 for never).
pub fn verdict(
    commit: &Commit,
    scope: &CommitScope,
    found: Option<StateRevision>,
    held: Option<Generation>,
    mut mark: impl FnMut(&str) -> StoreResult<u64>,
) -> StoreResult<Verdict> {
    let Some(held) = held else {
        return Ok(Verdict::Conflict);
    };
    // A new nonce is a replaced storage: no view from before it is comparable.
    if held.nonce != scope.since.nonce || held.counter < scope.since.counter {
        return Ok(Verdict::Conflict);
    }
    for key in scope.keys() {
        if mark(&key)? > scope.since.counter {
            return Ok(Verdict::Conflict);
        }
    }
    if found == commit.delta.base_revision && commit.expected_generation == Some(held) {
        Ok(Verdict::Apply)
    } else if commit.delta.base_revision.is_some() && found.is_some() {
        Ok(Verdict::Rebase)
    } else {
        Ok(Verdict::Conflict)
    }
}

/// The conflict a refused scoped commit reports.
pub fn conflict(
    commit: &Commit,
    found: Option<StateRevision>,
    held: Option<Generation>,
) -> StoreError {
    StoreError::Conflict {
        expected: commit.delta.base_revision,
        found,
        found_generation: held,
    }
}

/// A rebased commit must be the decision made on the store's counters: based on its revision and
/// generation. Anything else is refused before it reaches the tables.
pub fn check_rebased(rebased: &Commit, base: &RebaseBase) -> StoreResult<()> {
    if rebased.delta.base_revision != Some(base.revision)
        || rebased.expected_generation != Some(base.generation)
    {
        return Err(StoreError::Invalid(
            "a rebased commit is not based on the store's counters".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn disjoint_types_do_not_conflict() {
        assert!(!conflicts(&keys(&["task"]), &keys(&["note"])));
        assert!(conflicts(&keys(&["task"]), &keys(&["task", "note"])));
    }

    #[test]
    fn a_header_write_conflicts_with_every_decision() {
        assert!(conflicts(&keys(&[HEADER]), &keys(&["note"])));
        assert!(conflicts(&keys(&[EVERYTHING]), &BTreeSet::new()));
    }

    #[test]
    fn summary_deltas_commute_unless_read() {
        let s = summary_key("open_tasks");
        // Two commits that only add deltas read nothing of the summary.
        assert!(!conflicts(&keys(&[&s]), &keys(&["task"])));
        // A guard that reads the summary conflicts with a concurrent delta.
        assert!(conflicts(&keys(&[&s]), &keys(&[&s])));
    }
}
