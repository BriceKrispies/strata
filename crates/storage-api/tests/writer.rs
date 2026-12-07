//! The tenant writer's batches (D-PERF-1): a batch decides and commits exactly what the same
//! intents decide and commit one at a time, in fewer write transactions, and a writer that has
//! been taken over commits nothing.

use std::collections::BTreeMap;
use strata_kernel::testkit::*;
use strata_kernel::{Context, ExistingData, Intent, Principal, RecordId};
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::writer::{execute_batch, Job};
use strata_storage_api::{execute, ExecuteError, Executed, Store};

const TENANT: &str = "alpha";

/// A memory store with the notes tenant of the kernel's fixture world.
fn notes_store() -> MemoryStore {
    let store = MemoryStore::new();
    let owner = principal_id("alpha:owner");
    let mut now = 1_000;
    let mut run = |principal: Principal, intent: Intent| {
        now += 1;
        execute(&store, &intent, &ctx(TENANT, principal, now)).expect("fixture intent");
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
    for (name, role_name) in [("writer1", "writer"), ("writer2", "writer")] {
        run(
            owner.clone(),
            Intent::AssignRole {
                principal: principal_id(&format!("alpha:{name}")),
                role: role(role_name),
            },
        );
    }
    store
}

/// A deterministic mix of creates (with slugs from a small set, so some collide), updates and
/// deletes of the records the creates may have made, by two writers.
fn workload(seed: u64, n: usize) -> Vec<(Intent, Context)> {
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut next = move |m: u64| {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (x >> 33) % m
    };
    (0..n)
        .map(|i| {
            let who = if next(2) == 0 { "writer1" } else { "writer2" };
            let intent = match next(4) {
                0 | 1 => new_note(&format!("t{i}"), &format!("s{}", next(6))),
                2 => Intent::UpdateRecord {
                    object: object("note"),
                    id: RecordId(1 + next(8)),
                    fields: BTreeMap::from([(field("title"), text(&format!("u{i}")))]),
                    expected_version: None,
                },
                _ => Intent::DeleteRecord {
                    object: object("note"),
                    id: RecordId(1 + next(8)),
                    expected_version: None,
                },
            };
            (
                intent,
                ctx(TENANT, user(&format!("alpha:{who}")), 5_000 + i as i64),
            )
        })
        .collect()
}

/// What a caller sees of an outcome: the revision it was committed at, or the kind of refusal.
fn seen(result: &Result<Executed, ExecuteError>) -> String {
    match result {
        Ok(done) => format!(
            "ok r{} e{}",
            done.receipt.revision.0,
            done.transition.events.len()
        ),
        Err(ExecuteError::Domain(error)) => format!("refused {:?}", error.kind),
        Err(ExecuteError::Store(error)) => format!("store {error}"),
    }
}

fn final_state(store: &dyn Store) -> String {
    let loaded = store
        .load_complete_at(&tenant_id(TENANT))
        .expect("the tenant loads");
    serde_json::to_string(&loaded.state.tenant).expect("state serialises")
}

/// Verifies: TWR-002, TWR-012
///
/// For many workloads, a writer that takes each workload as batches decides every intent as the
/// intents decided one at a time do (same answers, same revisions), leaves the same tenant, and
/// takes fewer write transactions than intents it commits.
#[test]
fn a_batch_decides_what_the_serial_run_decides() {
    let mut batched_transactions = 0;
    let mut committed = 0;
    for seed in 0..40 {
        let work = workload(seed, 24);
        let serial = notes_store();
        let serial_seen: Vec<String> = work
            .iter()
            .map(|(intent, ctx)| seen(&execute(&serial, intent, ctx)))
            .collect();
        let batched = notes_store();
        let mut batched_seen = Vec::new();
        // Batches of uneven sizes, as a queue that fills while the writer is busy hands them over.
        let mut start = 0;
        let mut size = 1;
        while start < work.len() {
            let end = (start + size).min(work.len());
            let jobs: Vec<Job<'_>> = work[start..end]
                .iter()
                .map(|(intent, ctx)| Job {
                    intent,
                    ctx,
                    deadline: None,
                })
                .collect();
            let outcome = execute_batch(&batched, &jobs, None, None);
            assert!(!outcome.fenced);
            batched_transactions += outcome.transactions;
            batched_seen.extend(outcome.results.iter().map(seen));
            start = end;
            size = size % 7 + 2;
        }
        committed += serial_seen.iter().filter(|s| s.starts_with("ok")).count();
        assert_eq!(serial_seen, batched_seen, "seed {seed}: the answers differ");
        assert_eq!(
            final_state(&serial),
            final_state(&batched),
            "seed {seed}: the tenants differ"
        );
    }
    eprintln!("writer differential: {committed} commits in {batched_transactions} transactions");
    assert!(
        committed > 200,
        "the workloads commit too little to show anything: {committed}"
    );
    assert!(
        batched_transactions < committed,
        "batches took {batched_transactions} transactions for {committed} commits"
    );
}

/// Verifies: TWR-002
///
/// A create whose slug an earlier create of the same batch took is refused, as it is when the
/// two are decided one after the other: the second decision reads the state the first leaves.
#[test]
fn a_unique_value_taken_earlier_in_the_batch_is_refused() {
    let store = notes_store();
    let a = new_note("first", "same");
    let b = new_note("second", "same");
    let c1 = ctx(TENANT, user("alpha:writer1"), 6_000);
    let c2 = ctx(TENANT, user("alpha:writer2"), 6_001);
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
    let outcome = execute_batch(&store, &jobs, None, None);
    assert!(outcome.results[0].is_ok(), "{:?}", outcome.results[0]);
    assert!(
        matches!(&outcome.results[1], Err(ExecuteError::Domain(_))),
        "{:?}",
        outcome.results[1]
    );
    assert_eq!(outcome.transactions, 1);
}

/// Verifies: TWR-001
///
/// A writer whose tenant was taken over before its load (the nonce rotated after it drew its own;
/// a takeover between its load and its commit is in crates/ws-bench/tests/writer_faults.rs) commits
/// nothing and answers every intent as not committed.
#[test]
fn a_writer_that_was_taken_over_commits_nothing() {
    let store = notes_store();
    let tenant = tenant_id(TENANT);
    let mine = store.rotate_nonce(&tenant).expect("rotate").nonce;
    let _theirs = store.rotate_nonce(&tenant).expect("rotate again");
    let before = final_state(&store);
    let a = new_note("x", "x1");
    let b = new_note("y", "y1");
    let c = ctx(TENANT, user("alpha:writer1"), 7_000);
    let jobs = [
        Job {
            intent: &a,
            ctx: &c,
            deadline: None,
        },
        Job {
            intent: &b,
            ctx: &c,
            deadline: None,
        },
    ];
    let outcome = execute_batch(&store, &jobs, None, Some(mine));
    assert!(outcome.fenced);
    assert!(outcome
        .results
        .iter()
        .all(|r| matches!(r, Err(ExecuteError::Store(_)))));
    assert_eq!(
        final_state(&store),
        before,
        "a fenced writer changed the tenant"
    );
}

/// Verifies: TWR-002
///
/// The writer that holds the current nonce commits a batch of independent creates in one
/// transaction, and every intent is answered with its own revision.
#[test]
fn the_current_writer_commits_a_batch_in_one_transaction() {
    let store = notes_store();
    let tenant = tenant_id(TENANT);
    let mine = store.rotate_nonce(&tenant).expect("rotate").nonce;
    let intents: Vec<Intent> = (0..10)
        .map(|i| new_note(&format!("n{i}"), &format!("slug{i}")))
        .collect();
    let contexts: Vec<Context> = (0..10)
        .map(|i| ctx(TENANT, user("alpha:writer1"), 8_000 + i))
        .collect();
    let jobs: Vec<Job<'_>> = intents
        .iter()
        .zip(&contexts)
        .map(|(intent, ctx)| Job {
            intent,
            ctx,
            deadline: None,
        })
        .collect();
    let outcome = execute_batch(&store, &jobs, None, Some(mine));
    assert!(!outcome.fenced);
    assert_eq!(outcome.transactions, 1);
    let revisions: Vec<u64> = outcome
        .results
        .iter()
        .map(|r| r.as_ref().expect("committed").receipt.revision.0)
        .collect();
    assert!(
        revisions.windows(2).all(|w| w[1] == w[0] + 1),
        "{revisions:?}"
    );
}

/// Verifies: TWR-014 (in part: for requests that carry an idempotency key)
///
/// Two intents of one batch with one idempotency key commit once: the second is answered with
/// the first's result.
#[test]
fn one_key_twice_in_a_batch_commits_once() {
    let store = notes_store();
    let a = new_note("k", "k1");
    let mut c = ctx(TENANT, user("alpha:writer1"), 9_000);
    c.idempotency_key = Some("key-1".into());
    let jobs = [
        Job {
            intent: &a,
            ctx: &c,
            deadline: None,
        },
        Job {
            intent: &a,
            ctx: &c,
            deadline: None,
        },
    ];
    let outcome = execute_batch(&store, &jobs, None, None);
    let first = outcome.results[0].as_ref().expect("first committed");
    let second = outcome.results[1].as_ref().expect("second answered");
    assert!(!first.replayed);
    assert!(second.replayed);
    assert_eq!(first.receipt.revision, second.receipt.revision);
}
