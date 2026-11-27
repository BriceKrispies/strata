//! Scoped commits ([`crate::scope`], ST-4): a commit conflicts only on a write to what its decision
//! read, and a commit whose reads are untouched is decided again on the store's counters.
//! Not a row of the conformance table: the adapters' tests call [`scoped_commits_conform`].

use super::Pair;
use crate::scope::{read_keys, CommitScope, RebaseBase};
use crate::{execute, execute_since, Commit, ExecuteError, Store, StoreError};
use std::collections::BTreeMap;
use std::sync::Arc;
use strata_kernel::testkit::*;
use strata_kernel::*;

/// A decision made on the view the store holds now, to be committed later.
struct Pending {
    intent: Intent,
    context: Context,
    state: State,
    scope: CommitScope,
    commit: Commit,
}

fn decide(
    store: &dyn Store,
    tenant: &str,
    principal: Principal,
    intent: Intent,
    now: i64,
) -> Pending {
    let id = tenant_id(tenant);
    let schema = store.load(&id, &[]).unwrap().tenant.unwrap().schema.clone();
    let wanted = needs(Some(&schema), &intent);
    let loaded = store.load_at(&id, &wanted).unwrap();
    let context = ctx(tenant, principal, now);
    let decided = transition(&loaded.state, &intent, &context).unwrap();
    let generation = loaded.generation.expect("the tenant exists");
    Pending {
        commit: Commit::of(&intent, &context, &decided, Some(generation)),
        scope: CommitScope {
            since: generation,
            reads: read_keys(&wanted),
        },
        state: loaded.state,
        intent,
        context,
    }
}

fn commit(store: &dyn Store, pending: &Pending) -> Result<crate::Receipt, StoreError> {
    let rebase = |base: &RebaseBase| -> crate::StoreResult<Commit> {
        let mut state = pending.state.clone();
        let tenant = Arc::make_mut(state.tenant.as_mut().expect("the tenant exists"));
        tenant.revision = base.revision;
        tenant.next_record = base.next_record;
        tenant.event_seq = base.event_seq;
        let decided = transition(&state, &pending.intent, &pending.context)
            .map_err(|e| StoreError::Invalid(e.describe()))?;
        Ok(Commit::of(
            &pending.intent,
            &pending.context,
            &decided,
            Some(base.generation),
        ))
    };
    store.commit_scoped(&pending.commit, &pending.scope, &rebase)
}

fn new_person(name: &str) -> Intent {
    Intent::CreateRecord {
        object: object("person"),
        fields: BTreeMap::from([(field("name"), text(name))]),
    }
}

/// The world takes the intent at the store's current state: the serial order the store chose.
fn serial(pair: &mut Pair<'_>, pending: &Pending) {
    let (world, _) = pair
        .world
        .step(&pending.intent, &pending.context)
        .expect("the serial decision accepts");
    pair.world = world;
}

// Verifies: STO-001
pub fn scoped_commits_conform(store: &dyn Store) {
    let mut pair = Pair::new(store);
    let alpha = tenant_id("alpha");
    let writer = || user("alpha:writer1");

    // A commit decided on the store's own view applies as it is.
    let fresh = decide(store, "alpha", writer(), new_note("Fresh", "fresh"), 5_000);
    let before = store.tenant_summary(&alpha).unwrap().unwrap().revision;
    let receipt = commit(store, &fresh).expect("a commit at the store's view applies");
    assert_eq!(receipt.revision.0, before.0 + 1);
    serial(&mut pair, &fresh);
    pair.agree("alpha");

    // A note decided before a person was created: they touch different types, so the note is
    // decided again on the store's counters and committed after the person, with the next id.
    let note = decide(
        store,
        "alpha",
        writer(),
        new_note("Second", "second"),
        5_001,
    );
    assert!(note.scope.reads.contains("note"));
    assert!(!note.scope.reads.contains("person"));
    pair.ok("alpha", writer(), new_person("Ada"));
    let events_before = store.events_after(&alpha, 0, 10_000).unwrap().len();
    let receipt = commit(store, &note).expect("a commit to another type is rebased, not refused");
    assert_eq!(receipt.generation.counter, note.scope.since.counter + 2);
    serial(&mut pair, &note);
    pair.agree("alpha");
    // The rebased commit's events continue the sequence.
    let events = store.events_after(&alpha, 0, 10_000).unwrap();
    assert!(events.len() > events_before);
    assert!(events.windows(2).all(|w| w[1].seq == w[0].seq + 1));

    // A note decided before another note was created conflicts: the decision read the type
    // (the unique slug is a lookup by value, so a new record could be a phantom).
    let stale = decide(store, "alpha", writer(), new_note("Third", "third"), 5_002);
    pair.note("alpha", "Winner", "winner");
    let revision = store.tenant_summary(&alpha).unwrap().unwrap().revision;
    let error = commit(store, &stale).unwrap_err();
    assert!(
        matches!(error, StoreError::Conflict { .. }),
        "got {error:?}"
    );
    assert_eq!(
        store.tenant_summary(&alpha).unwrap().unwrap().revision,
        revision
    );
    pair.agree("alpha");

    // A header write (a role assigned) conflicts with every decision.
    let stale = decide(
        store,
        "alpha",
        writer(),
        new_note("Fourth", "fourth"),
        5_003,
    );
    pair.ok(
        "alpha",
        user("alpha:owner"),
        Intent::AssignRole {
            principal: principal_id("alpha:writer2"),
            role: role("writer"),
        },
    );
    let error = commit(store, &stale).unwrap_err();
    assert!(
        matches!(error, StoreError::Conflict { .. }),
        "got {error:?}"
    );
    pair.agree("alpha");

    // Another tenant's commits are not this tenant's writes.
    let note = decide(store, "alpha", writer(), new_note("Fifth", "fifth"), 5_004);
    pair.note("beta", "Elsewhere", "elsewhere");
    commit(store, &note).expect("another tenant's commit is no conflict");
    serial(&mut pair, &note);
    pair.agree("alpha");

    // execute_since: a caller shown the view at a generation commits while what it reads is
    // untouched, and is refused once it is not; a refusal is never retried.
    let seen = store.load_at(&alpha, &[]).unwrap().generation.unwrap();
    pair.ok("alpha", writer(), new_person("Grace"));
    pair.clock += 1;
    let context = ctx("alpha", writer(), pair.clock);
    let intent = new_note("Sixth", "sixth");
    let done = execute_since(store, &intent, &context, None, seen).expect("no conflict");
    assert_eq!(done.conflicts, 0);
    let (world, expected) = pair.world.step(&intent, &context).unwrap();
    assert_eq!(done.transition, expected);
    pair.world = world;
    pair.agree("alpha");
    pair.clock += 1;
    let context = ctx("alpha", writer(), pair.clock);
    let refused = execute_since(store, &new_note("Seventh", "seventh"), &context, None, seen);
    assert!(
        matches!(
            refused,
            Err(ExecuteError::Store(StoreError::Conflict { .. }))
        ),
        "a note committed since the view refuses it"
    );
    pair.agree("alpha");

    // A plain execute never counts a commit to another type as a conflict.
    pair.clock += 1;
    let done = execute(
        store,
        &new_person("Hopper"),
        &ctx("alpha", writer(), pair.clock),
    )
    .unwrap();
    assert_eq!(done.conflicts, 0);
}
