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
    let context = ctx("alpha", writer(), pair.clock);
    let done = execute(store, &new_person("Hopper"), &context).unwrap();
    assert_eq!(done.conflicts, 0);
    pair.world = pair.world.step(&new_person("Hopper"), &context).unwrap().0;
    pair.agree("alpha");

    reads_through_a_reference_conflict(store, &mut pair);
    deletes_mark_their_type(store, &mut pair);
    a_refused_rebase_changes_nothing(store, &mut pair);
    a_restore_refuses_every_earlier_view(store, &mut pair);
}

fn person_id(transition: &Transition) -> RecordId {
    match transition.output {
        Output::Record { id, .. } => id,
        ref other => panic!("unexpected output {other:?}"),
    }
}

fn note_by(title: &str, slug: &str, author: RecordId) -> Intent {
    Intent::CreateRecord {
        object: object("note"),
        fields: BTreeMap::from([
            (field("title"), text(title)),
            (field("slug"), text(slug)),
            (field("author"), Value::Ref(author)),
        ]),
    }
}

/// A decision that reads a person (the author a note refers to) and writes a note conflicts with a
/// concurrent delete of that person: it read a type it does not write.
fn reads_through_a_reference_conflict(store: &dyn Store, pair: &mut Pair<'_>) {
    let alpha = tenant_id("alpha");
    let editor = || user("alpha:editor");
    let author = person_id(&pair.ok("alpha", editor(), new_person("Lovelace")));
    let stale = decide(
        store,
        "alpha",
        user("alpha:writer1"),
        note_by("Cites", "cites", author),
        6_000,
    );
    assert!(stale.scope.reads.contains("person"));
    assert!(written_of(&stale).contains("note") && !written_of(&stale).contains("person"));
    pair.ok(
        "alpha",
        editor(),
        Intent::DeleteRecord {
            object: object("person"),
            id: author,
            expected_version: None,
        },
    );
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
}

fn written_of(pending: &Pending) -> std::collections::BTreeSet<String> {
    crate::scope::commit_written_keys(&pending.commit)
}

/// A delete writes its type: a decision that read the type conflicts with it, and one that read
/// another type does not.
fn deletes_mark_their_type(store: &dyn Store, pair: &mut Pair<'_>) {
    let editor = || user("alpha:editor");
    let doomed = pair.note("alpha", "Doomed", "doomed");
    let delete = |pair: &mut Pair<'_>, id| {
        pair.ok(
            "alpha",
            editor(),
            Intent::DeleteRecord {
                object: object("note"),
                id,
                expected_version: None,
            },
        );
    };
    let stale = decide(
        store,
        "alpha",
        user("alpha:writer1"),
        new_note("After", "after"),
        6_100,
    );
    delete(pair, doomed);
    let error = commit(store, &stale).unwrap_err();
    assert!(
        matches!(error, StoreError::Conflict { .. }),
        "got {error:?}"
    );
    pair.agree("alpha");

    let doomed = pair.note("alpha", "Doomed again", "doomed-again");
    let person = decide(store, "alpha", editor(), new_person("Hamilton"), 6_101);
    delete(pair, doomed);
    commit(store, &person).expect("a delete of another type does not refuse it");
    serial(pair, &person);
    pair.agree("alpha");

    // A decided delete loses to a concurrent write to its own type.
    let doomed = pair.note("alpha", "Twice", "twice");
    let stale = decide(
        store,
        "alpha",
        editor(),
        Intent::DeleteRecord {
            object: object("note"),
            id: doomed,
            expected_version: None,
        },
        6_102,
    );
    assert!(written_of(&stale).contains("note"));
    pair.note("alpha", "Between", "between");
    let error = commit(store, &stale).unwrap_err();
    assert!(
        matches!(error, StoreError::Conflict { .. }),
        "got {error:?}"
    );
    pair.agree("alpha");
}

/// When the store decides a commit again and that decision is refused, the refusal is returned and
/// nothing changes; so is a rebased commit not based on the store's counters.
fn a_refused_rebase_changes_nothing(store: &dyn Store, pair: &mut Pair<'_>) {
    let alpha = tenant_id("alpha");
    let pending = decide(
        store,
        "alpha",
        user("alpha:writer1"),
        new_note("Moot", "moot"),
        6_200,
    );
    pair.ok("alpha", user("alpha:editor"), new_person("Noether"));
    let before = store.load_at(&alpha, &[]).unwrap().generation;
    let refuse = |_: &RebaseBase| -> crate::StoreResult<Commit> {
        Err(StoreError::Invalid("the decision is refused".into()))
    };
    let error = store
        .commit_scoped(&pending.commit, &pending.scope, &refuse)
        .unwrap_err();
    assert_eq!(error, StoreError::Invalid("the decision is refused".into()));
    assert_eq!(store.load_at(&alpha, &[]).unwrap().generation, before);
    let unrebased = |_: &RebaseBase| -> crate::StoreResult<Commit> { Ok(pending.commit.clone()) };
    let error = store
        .commit_scoped(&pending.commit, &pending.scope, &unrebased)
        .unwrap_err();
    assert!(matches!(error, StoreError::Invalid(_)), "got {error:?}");
    assert_eq!(store.load_at(&alpha, &[]).unwrap().generation, before);
    pair.agree("alpha");
}

/// A restore replaces the whole tenant: every view from before it conflicts, whatever it read, and
/// a view taken after it commits.
fn a_restore_refuses_every_earlier_view(store: &dyn Store, pair: &mut Pair<'_>) {
    let alpha = tenant_id("alpha");
    let snapshot = store
        .create_snapshot(&alpha, "before", Timestamp(pair.clock))
        .unwrap();
    let person = decide(
        store,
        "alpha",
        user("alpha:editor"),
        new_person("Germain"),
        6_300,
    );
    assert!(person.scope.reads.iter().all(|key| key != "note"));
    store.restore_snapshot(&alpha, snapshot.id, None).unwrap();
    let error = commit(store, &person).unwrap_err();
    assert!(
        matches!(error, StoreError::Conflict { .. }),
        "got {error:?}"
    );
    let after = decide(
        store,
        "alpha",
        user("alpha:editor"),
        new_person("Germain"),
        6_301,
    );
    commit(store, &after).expect("a view from after the restore commits");
}

/// Archive moves and scoped commits (ST-4 with D-8713): a move takes records out of the state
/// without a commit, so it marks its type. A decision that read the type conflicts with a move
/// made since; one that read another type is rebased. The type's statistics stop counting what
/// moved. Not a row of the conformance table: the adapters' tests call it by name.
// Verifies: SCL-017
pub fn archive_moves_mark_their_type(store: &dyn Store) {
    let mut pair = Pair::new(store);
    let alpha = tenant_id("alpha");
    let writer = || user("alpha:writer1");
    for (title, slug) in [
        ("Cold one", "cold-1"),
        ("Cold two", "cold-2"),
        ("Warm", "warm"),
    ] {
        pair.note("alpha", title, slug);
    }
    let held = store.load_complete(&alpha).unwrap();
    let notes: Vec<RecordId> = held
        .tenant
        .as_ref()
        .unwrap()
        .records_of(&object("note"))
        .filter(|r| matches!(r.get(&field("slug")), Value::Str(s) if s.starts_with("cold")))
        .map(|r| r.id)
        .collect();
    assert_eq!(notes.len(), 2);

    // A note decided before a note is archived: it read the type, so it conflicts.
    let stale = decide(store, "alpha", writer(), new_note("Late", "late"), 9_000);
    let at = store.load_at(&alpha, &[]).unwrap().generation.unwrap();
    let moved = store
        .archive_move(&alpha, &object("note"), &notes[..1], at)
        .unwrap();
    assert_eq!(moved, notes[..1].to_vec());
    let error = commit(store, &stale).unwrap_err();
    assert!(
        matches!(error, StoreError::Conflict { .. }),
        "a decision on the type conflicts with a move since: {error:?}"
    );

    // A person decided before the next move read only its own type: rebased, not refused.
    let person = decide(store, "alpha", writer(), new_person("Lovelace"), 9_001);
    let at = store.load_at(&alpha, &[]).unwrap().generation.unwrap();
    store
        .archive_move(&alpha, &object("note"), &notes[1..], at)
        .unwrap();
    commit(store, &person).expect("a move of another type is no conflict");

    // The statistics count the live notes only.
    if let Some(kept) = store.field_stats(&alpha, &object("note")).unwrap() {
        let state = store.load_complete(&alpha).unwrap();
        let live = state.tenant.as_ref().unwrap();
        assert_eq!(
            kept,
            strata_kernel::query_plan::type_stats(live.records_of(&object("note")).map(|r| &**r)),
            "statistics after archive moves"
        );
    }
}
