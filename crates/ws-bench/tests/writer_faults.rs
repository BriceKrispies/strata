//! The tenant writer's batches when the store fails (D-PERF-1): an intent is answered as committed
//! only when its own commit is in the tenant's journal, a commit whose reply was lost is answered
//! as committed whatever landed after it, and no refusal is given on state a failed commit never
//! made. The faults are injected through [`Layer`] around a memory store.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use strata_kernel::testkit::*;
use strata_kernel::{ExistingData, Intent, Principal};
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::writer::{execute_batch, is_fenced, Job};
use strata_storage_api::{execute, Commit, ExecuteError, Receipt, Store, StoreError, StoreResult};
use strata_ws_bench::layer::{Hook, Layer};

const TENANT: &str = "alpha";

fn notes_store() -> Arc<MemoryStore> {
    let store = Arc::new(MemoryStore::new());
    let owner = principal_id("alpha:owner");
    let mut now = 1_000;
    let mut run = |principal: Principal, intent: Intent| {
        now += 1;
        execute(store.as_ref(), &intent, &ctx(TENANT, principal, now)).expect("fixture intent");
    };
    run(
        Principal::System,
        Intent::CreateTenant {
            name: TENANT.into(),
            owner: owner.clone(),
        },
    );
    let owner = Principal::User(owner);
    run(
        owner.clone(),
        Intent::ChangeSchema {
            changes: notes_schema(),
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    run(
        owner,
        Intent::AssignRole {
            principal: principal_id("alpha:writer1"),
            role: role("writer"),
        },
    );
    store
}

/// What the first commit through the layer does before it answers that the connection was lost.
#[derive(Clone, Copy)]
enum Fault {
    /// Another writer commits one change; ours is not made.
    OtherInstead,
    /// Ours is made, then another writer commits one change.
    OtherAfter,
    /// Ours is made, then the tenant is taken over.
    TakenOverAfter,
    /// Nothing is made.
    Nothing,
    /// The tenant is taken over, then ours is offered to the store (and refused as fenced).
    TakenOverBefore,
}

struct Faulty {
    fault: Fault,
    fired: AtomicU8,
}

impl Hook for Faulty {
    fn commit(&self, inner: &dyn Store, commit: &Commit) -> StoreResult<Receipt> {
        if self.fired.fetch_add(1, Ordering::SeqCst) > 0 {
            return inner.commit(commit);
        }
        let other = || {
            execute(
                inner,
                &new_note("other", "other-slug"),
                &ctx(TENANT, user("alpha:writer1"), 50_000),
            )
            .expect("the other writer's change");
        };
        match self.fault {
            Fault::OtherInstead => other(),
            Fault::OtherAfter => {
                inner.commit(commit)?;
                other();
            }
            Fault::TakenOverAfter => {
                inner.commit(commit)?;
                inner.rotate_nonce(&tenant_id(TENANT))?;
            }
            Fault::Nothing => {}
            Fault::TakenOverBefore => {
                inner.rotate_nonce(&tenant_id(TENANT))?;
                return inner.commit(commit);
            }
        }
        Err(StoreError::Unavailable(
            "connection reset during COMMIT".into(),
        ))
    }
}

fn holds(store: &dyn Store, slug: &str) -> bool {
    let loaded = store
        .load_complete_at(&tenant_id(TENANT))
        .expect("the tenant loads");
    serde_json::to_string(&loaded.state.tenant)
        .expect("state serialises")
        .contains(&format!("\"{slug}\""))
}

/// One intent, committed through a layer with `fault`: its answer and the memory store.
fn one(
    fault: Fault,
) -> (
    Result<strata_storage_api::Executed, ExecuteError>,
    Arc<MemoryStore>,
) {
    let memory = notes_store();
    let epoch = memory
        .rotate_nonce(&tenant_id(TENANT))
        .expect("rotate")
        .nonce;
    let store = Layer::new(
        memory.clone() as Arc<dyn Store>,
        Faulty {
            fault,
            fired: AtomicU8::new(0),
        },
    );
    let mine = new_note("mine", "mine-slug");
    let c = ctx(TENANT, user("alpha:writer1"), 60_000);
    let jobs = [Job {
        intent: &mine,
        ctx: &c,
        deadline: None,
    }];
    let mut outcome = execute_batch(&store, &jobs, None, Some(epoch));
    (outcome.results.remove(0), memory)
}

/// Verifies: TWR-003
///
/// A commit that failed while another writer made the same number of commits from the same state
/// is not answered as committed: the journal holds the other writer's commit, not this one.
#[test]
fn a_lost_write_is_not_answered_as_committed() {
    let (answer, memory) = one(Fault::OtherInstead);
    assert!(answer.is_err(), "answered {answer:?}");
    assert!(!holds(memory.as_ref(), "mine-slug"));
    assert!(holds(memory.as_ref(), "other-slug"));
}

/// Verifies: TWR-004
///
/// A commit that was made but whose reply was lost is answered as committed, even when another
/// commit, or a takeover, landed before the writer looked.
#[test]
fn a_commit_whose_reply_was_lost_is_answered_as_committed() {
    for fault in [Fault::OtherAfter, Fault::TakenOverAfter] {
        let (answer, memory) = one(fault);
        assert!(answer.is_ok(), "answered {answer:?}");
        assert!(holds(memory.as_ref(), "mine-slug"));
    }
}

/// Two creates with one slug in one batch: the second is refused on the first's change. When
/// the batch's commit is not made, that refusal must not be given: the second is decided again.
fn twins(
    fault: Fault,
) -> (
    Vec<Result<strata_storage_api::Executed, ExecuteError>>,
    bool,
    Arc<MemoryStore>,
) {
    let memory = notes_store();
    let epoch = memory
        .rotate_nonce(&tenant_id(TENANT))
        .expect("rotate")
        .nonce;
    let store = Layer::new(
        memory.clone() as Arc<dyn Store>,
        Faulty {
            fault,
            fired: AtomicU8::new(0),
        },
    );
    let a = new_note("first", "same");
    let b = new_note("second", "same");
    let c1 = ctx(TENANT, user("alpha:writer1"), 60_000);
    let c2 = ctx(TENANT, user("alpha:writer1"), 60_001);
    let jobs = [
        Job {
            intent: &a,
            ctx: &c1,
            deadline: None,
        },
        Job {
            intent: &b,
            ctx: &c2,
            deadline: None,
        },
    ];
    let outcome = execute_batch(&store, &jobs, None, Some(epoch));
    (outcome.results, outcome.fenced, memory)
}

/// Verifies: TWR-002
///
/// A batch whose commit is not made gives no refusal decided on its uncommitted change: the
/// intents after the failed one are decided again on the state as it is.
#[test]
fn no_refusal_is_given_on_a_change_that_was_not_made() {
    let (results, fenced, memory) = twins(Fault::Nothing);
    assert!(!fenced);
    assert!(results[0].is_err(), "{:?}", results[0]);
    // Decided again on the stored state, where the slug is free, and committed.
    assert!(results[1].is_ok(), "{:?}", results[1]);
    assert!(holds(memory.as_ref(), "same"));
}

/// Verifies: TWR-001
///
/// A writer whose tenant is taken over between its load and its commit commits nothing, learns it
/// was fenced, and answers no intent of the batch as refused on its own uncommitted change.
#[test]
fn a_writer_taken_over_at_its_commit_commits_nothing() {
    let (results, fenced, memory) = twins(Fault::TakenOverBefore);
    assert!(fenced);
    for result in &results {
        assert!(
            matches!(result, Err(error) if is_fenced(error)),
            "{result:?}"
        );
    }
    assert!(!holds(memory.as_ref(), "same"));
}
