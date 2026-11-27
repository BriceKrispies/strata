//! Commits made at once from several threads (ST-4): the store's outcome is a serial run of the
//! accepted commits in commit order (SCL-014), and two requests with one idempotency key give one
//! commit and one replay. Not a row of the conformance table: the adapters' tests call
//! [`concurrent_commits_conform`].

use super::Pair;
use crate::{canon, execute, ExecuteError, Executed, Store, StoreError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Barrier;
use strata_kernel::testkit::*;
use strata_kernel::*;

fn new_person(name: &str) -> Intent {
    Intent::CreateRecord {
        object: object("person"),
        fields: BTreeMap::from([(field("name"), text(name))]),
    }
}

// Verifies: SCL-014
pub fn concurrent_commits_conform(store: &dyn Store) {
    let mut pair = Pair::new(store);
    same_key_requests_replay(store, &mut pair);
    concurrent_writers_are_serial(store, &mut pair);
}

/// Two requests with one idempotency key, at once: one commits, the other returns its result as a
/// replay, whichever of them decided first.
fn same_key_requests_replay(store: &dyn Store, pair: &mut Pair<'_>) {
    for round in 0..40 {
        pair.clock += 1;
        let mut context = ctx("alpha", user("alpha:editor"), pair.clock);
        context.idempotency_key = Some(format!("same-key-{round}"));
        let intent = new_person(&format!("Twin {round}"));
        let barrier = Barrier::new(2);
        let results: Vec<Result<Executed, ExecuteError>> = std::thread::scope(|s| {
            let runs: Vec<_> = (0..2)
                .map(|_| {
                    s.spawn(|| {
                        barrier.wait();
                        execute(store, &intent, &context)
                    })
                })
                .collect();
            runs.into_iter().map(|run| run.join().unwrap()).collect()
        });
        let done: Vec<Executed> = results
            .into_iter()
            .map(|result| result.unwrap_or_else(|e| panic!("round {round}: {e:?}")))
            .collect();
        assert_eq!(
            done.iter().filter(|d| d.replayed).count(),
            1,
            "round {round}: one commit and one replay"
        );
        assert_eq!(done[0].transition.output, done[1].transition.output);
        assert_eq!(done[0].receipt.revision, done[1].receipt.revision);
        let (world, expected) = pair.world.step(&intent, &context).unwrap();
        assert_eq!(done[0].transition.output, expected.output);
        pair.world = world;
        pair.agree("alpha");
    }
}

type Run = (Intent, Option<String>, Result<Executed, ExecuteError>);

/// Writers to one tenant at once, to the same and to different types, some refused by a unique
/// slug: replaying the journal in commit order accepts exactly the accepted commits with the same
/// deltas, and gives the store's final state.
fn concurrent_writers_are_serial(store: &dyn Store, pair: &mut Pair<'_>) {
    const THREADS: usize = 4;
    const EACH: usize = 12;
    let alpha = tenant_id("alpha");
    let start = store.tenant_summary(&alpha).unwrap().unwrap().revision;
    let events_before = store.events_after(&alpha, 0, 100_000).unwrap().len();
    let clock = pair.clock;
    pair.clock += 10_000;
    let barrier = Barrier::new(THREADS);
    let runs: Vec<Run> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..THREADS)
            .map(|t| {
                let barrier = &barrier;
                s.spawn(move || {
                    barrier.wait();
                    (0..EACH)
                        .map(|j| {
                            let now = clock + 1 + (t * EACH + j) as i64;
                            let (principal, intent, slug) = match j % 3 {
                                0 => (user("alpha:editor"), new_person(&format!("P{t}-{j}")), None),
                                // Every thread writes the same slugs: one of each is accepted.
                                _ => {
                                    let slug = format!("race-{j}");
                                    (
                                        user("alpha:writer1"),
                                        new_note(&format!("Race {t}-{j}"), &slug),
                                        Some(slug),
                                    )
                                }
                            };
                            let result = execute(store, &intent, &ctx("alpha", principal, now));
                            (intent, slug, result)
                        })
                        .collect::<Vec<Run>>()
                })
            })
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().unwrap())
            .collect()
    });
    let journal = store.journal_after(&alpha, start.0, 100_000).unwrap();
    let accepted: Vec<&Executed> = runs.iter().filter_map(|r| r.2.as_ref().ok()).collect();
    assert_eq!(
        journal.len(),
        accepted.len(),
        "one journal entry per accepted commit"
    );
    let mut committed_slugs = BTreeSet::new();
    for (n, entry) in journal.iter().enumerate() {
        assert_eq!(
            entry.revision.0,
            start.0 + 1 + n as u64,
            "revisions follow commit order"
        );
        let (world, decided) = pair
            .world
            .step(&entry.intent, &entry.context)
            .unwrap_or_else(|e| panic!("the serial run refuses commit {n}: {e:?}"));
        assert_eq!(canon::hash_of(&decided.delta), entry.delta_hash);
        let done = accepted
            .iter()
            .find(|d| d.receipt.revision == entry.revision)
            .expect("every journal entry is a commit a writer was told of");
        assert_eq!(done.transition.delta, decided.delta);
        assert_eq!(done.transition.events, decided.events);
        if let Intent::CreateRecord { object: o, fields } = &entry.intent {
            if o.as_str() == "note" {
                if let Some(Value::Str(slug)) = fields.get(&field("slug")) {
                    committed_slugs.insert(slug.clone());
                }
            }
        }
        pair.world = world;
    }
    pair.agree("alpha");
    for (intent, slug, result) in &runs {
        match result {
            Ok(_) => {}
            // A refusal is the serial one: the slug was taken by a commit that was accepted.
            Err(ExecuteError::Domain(error)) => {
                let slug = slug
                    .as_ref()
                    .unwrap_or_else(|| panic!("{} refused: {error:?}", intent.name()));
                assert!(
                    committed_slugs.contains(slug),
                    "{slug} refused but never taken"
                );
            }
            // A writer that lost every retry committed nothing.
            Err(ExecuteError::Store(StoreError::Conflict { .. })) => {}
            Err(other) => panic!("{}: {other:?}", intent.name()),
        }
    }
    // Writers of people read nothing the others write: none is refused.
    assert!(runs.iter().filter(|r| r.1.is_none()).all(|r| r.2.is_ok()));
    let events = store.events_after(&alpha, 0, 100_000).unwrap();
    assert!(events.len() > events_before);
    assert!(events.windows(2).all(|w| w[1].seq == w[0].seq + 1));
}
