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
use strata_kernel::{DeltaOp, StateDelta, StateNeed, StateRevision};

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

/// How many keys idempotency records are spread over: bounded, so marks stay a few rows.
pub const IDEMPOTENCY_BUCKETS: u64 = 256;

/// The key of an idempotency record (its scope and key, hashed into one of
/// [`IDEMPOTENCY_BUCKETS`]). A request with a key reads it, since it looked the key up before
/// deciding; a commit that records the key writes it. So two concurrent requests with one key
/// conflict, and the loser looks the key up again and replays the winner's result.
pub fn idempotency_key(scope: &str, key: &str) -> String {
    // FNV-1a: fixed across processes and stores, unlike the std hasher.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in scope.bytes().chain([0]).chain(key.bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("#idempotency:{}", hash % IDEMPOTENCY_BUCKETS)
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
pub fn read_keys<'a>(needs: impl IntoIterator<Item = &'a StateNeed>) -> BTreeSet<String> {
    needs
        .into_iter()
        .map(|need| match need {
            StateNeed::Record { object, .. }
            | StateNeed::ByField { object, .. }
            | StateNeed::AllOf(object)
            | StateNeed::PageOf { object, .. }
            | StateNeed::ByFields { object, .. }
            | StateNeed::IndexPage { object, .. }
            | StateNeed::PairPage { object, .. } => type_key(object),
            StateNeed::Ledger(_) => HEADER.to_string(),
            StateNeed::Summary(key) => summary_key(key),
        })
        .collect()
}

/// The keys a delta writes: the object type of every record it puts or deletes, its
/// [`summary_key`] for a summary delta (never the header, so that deltas commute), and the header
/// for anything else. A store marks each with the generation the commit produces.
pub fn written_keys(delta: &StateDelta) -> BTreeSet<String> {
    delta
        .ops
        .iter()
        .map(|op| match op {
            DeltaOp::PutRecord(record) => type_key(&record.object),
            DeltaOp::DeleteRecord { object, .. } => type_key(object),
            DeltaOp::Summary(change) => summary_key(&change.summary),
            _ => HEADER.to_string(),
        })
        .collect()
}

/// Every key a commit writes: its delta's ([`written_keys`]) and its idempotency record's.
pub fn commit_written_keys(commit: &Commit) -> BTreeSet<String> {
    let mut keys = written_keys(&commit.delta);
    if let Some(entry) = &commit.idempotency {
        keys.insert(idempotency_key(&entry.principal, &entry.key));
    }
    keys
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
    let mut written_since = BTreeSet::new();
    for key in scope.keys() {
        if mark(&key)? > scope.since.counter {
            written_since.insert(key);
        }
    }
    if conflicts(&written_since, &scope.reads) {
        return Ok(Verdict::Conflict);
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

    fn commit_at(since: Generation) -> Commit {
        let tenant = strata_kernel::TenantId::new("alpha").unwrap();
        let delta = StateDelta {
            tenant: tenant.clone(),
            base_revision: Some(StateRevision(3)),
            new_revision: StateRevision(4),
            ops: Vec::new(),
            next_record: 1,
            event_seq: 0,
        };
        Commit {
            jobs: Vec::new(),
            exceptions: Vec::new(),
            audit: Vec::new(),
            expected_generation: Some(since),
            journal: crate::JournalEntry {
                tenant,
                base_revision: delta.base_revision,
                revision: delta.new_revision,
                kernel_version: String::new(),
                intent: strata_kernel::Intent::CreateTenant {
                    name: "alpha".into(),
                    owner: strata_kernel::testkit::principal_id("alpha:owner"),
                },
                context: strata_kernel::testkit::ctx("alpha", strata_kernel::Principal::System, 1),
                delta_hash: String::new(),
                events_hash: String::new(),
            },
            delta,
            events: Vec::new(),
            idempotency: None,
            revoke_sessions: Default::default(),
        }
    }

    /// The verdict a store gives a commit decided at counter 5, the tenant now at 7, when only
    /// `written` were marked since.
    fn verdict_after(reads: &[&str], written: &[&str]) -> Verdict {
        let since = Generation {
            nonce: Default::default(),
            counter: 5,
        };
        let held = Generation {
            counter: 7,
            ..since
        };
        let scope = CommitScope {
            since,
            reads: keys(reads),
        };
        let written = keys(written);
        verdict(
            &commit_at(since),
            &scope,
            Some(StateRevision(4)),
            Some(held),
            |key| Ok(if written.contains(key) { 6 } else { 2 }),
        )
        .unwrap()
    }

    // Verifies: SCL-017
    #[test]
    fn a_verdict_lets_summary_deltas_commute() {
        let s = summary_key("open_tasks");
        // A concurrent delta to a summary the decision did not read: rebased, not refused.
        assert_eq!(verdict_after(&["task"], &[&s]), Verdict::Rebase);
        // A decision that reads the summary (a guard on it) conflicts with the delta.
        assert_eq!(verdict_after(&["task", &s], &[&s]), Verdict::Conflict);
        // Neither a type the decision did not read, nor one it did.
        assert_eq!(verdict_after(&["task"], &["note"]), Verdict::Rebase);
        assert_eq!(verdict_after(&["task"], &["task"]), Verdict::Conflict);
        assert_eq!(verdict_after(&["task"], &[HEADER]), Verdict::Conflict);
        assert_eq!(verdict_after(&[], &[EVERYTHING]), Verdict::Conflict);
    }

    #[test]
    fn idempotency_keys_are_stable_and_bounded() {
        assert_eq!(idempotency_key("p", "k"), idempotency_key("p", "k"));
        let distinct: BTreeSet<String> = (0..10_000)
            .map(|n| idempotency_key("p", &n.to_string()))
            .collect();
        assert_eq!(distinct.len() as u64, IDEMPOTENCY_BUCKETS);
    }

    #[test]
    fn summary_deltas_commute_unless_read() {
        let s = summary_key("open_tasks");
        // Two commits that only add deltas read nothing of the summary.
        assert!(!conflicts(&keys(&[&s]), &keys(&["task"])));
        // A guard that reads the summary conflicts with a concurrent delta.
        assert!(conflicts(&keys(&[&s]), &keys(&[&s])));
    }

    // Verifies: SCL-017
    #[test]
    fn summary_ops_write_their_own_key_and_summary_needs_read_it() {
        let delta_of = |summary: &str| StateDelta {
            ops: vec![DeltaOp::Summary(strata_kernel::SummaryDelta {
                summary: summary.into(),
                version: strata_kernel::SchemaVersion(1),
                change: strata_kernel::SummaryChange::Reset { ready: false },
            })],
            ..commit_at(Generation {
                nonce: Default::default(),
                counter: 1,
            })
            .delta
        };
        let written = written_keys(&delta_of("q.open"));
        assert_eq!(written, keys(&[&summary_key("q.open")]));
        // Two commits that only change summaries do not conflict, whichever summaries.
        assert!(!conflicts(&written, &keys(&["task"])));
        assert!(!conflicts(&written, &written_keys(&delta_of("q.other"))));
        // A decision that loaded the summary read its key, so a concurrent delta conflicts.
        let read = read_keys(&[StateNeed::Summary("q.open".into())]);
        assert_eq!(read, keys(&[&summary_key("q.open")]));
        assert!(conflicts(&written, &read));
    }
}
