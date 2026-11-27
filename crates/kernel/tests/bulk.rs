//! The batches of a bulk job (SCL-041, D-8712): the bound a job declares, and a batch decided as
//! its intents one after another.

use strata_kernel::bulk::{check_batch, decide_batch, BatchSpec, BulkKind};
use strata_kernel::testkit::*;
use strata_kernel::*;

fn spec(kind: BulkKind, bound: u32) -> BatchSpec {
    BatchSpec {
        kind,
        object: object("note"),
        bound,
    }
}

fn notes(n: usize, tag: &str) -> Vec<Intent> {
    (0..n)
        .map(|i| new_note(&format!("{tag} {i}"), &format!("{tag}-{i}")))
        .collect()
}

fn owner_ctx(now: i64) -> Context {
    ctx("alpha", user("alpha:owner"), now)
}

/// A job that declares a bound of 3: a batch of 3 changes is decided, and one of 4 is refused
/// with limit-exceeded before any change is decided.
/// Verifies: SCL-041
#[test]
fn a_batch_of_the_declared_bound_is_accepted_and_one_more_is_refused() {
    let world = notes_world();
    let state = world.state(&tenant_id("alpha"));
    let three = decide_batch(
        &state,
        &owner_ctx(9_000),
        &spec(BulkKind::Load, 3),
        &notes(3, "a"),
    )
    .expect("three changes fit a bound of three");
    assert_eq!(three.len(), 3);
    let four = decide_batch(
        &state,
        &owner_ctx(9_000),
        &spec(BulkKind::Load, 3),
        &notes(4, "a"),
    )
    .expect_err("four changes exceed a bound of three");
    assert_eq!(four.kind, ErrorKind::LimitExceeded);
    assert!(
        four.message.contains("more than the job's bound of 3"),
        "{}",
        four.message
    );
}

/// The bound a job may declare is at most 1000 changes: a batch of 1000 under a bound of 1000 is
/// decided, and a bound of 1001 is refused even for a batch of one.
/// Verifies: SCL-041
#[test]
fn a_job_may_declare_a_bound_of_1000_changes_and_not_1001() {
    let world = notes_world();
    let state = world.state(&tenant_id("alpha"));
    let full = decide_batch(
        &state,
        &owner_ctx(9_000),
        &spec(BulkKind::Load, 1000),
        &notes(1000, "m"),
    )
    .expect("a thousand changes fit a bound of a thousand");
    assert_eq!(full.len(), 1000);
    let over = check_batch(&spec(BulkKind::Load, 1001), &notes(1, "m"))
        .expect_err("a bound above a thousand is refused");
    assert_eq!(over.kind, ErrorKind::LimitExceeded);
    let zero = check_batch(&spec(BulkKind::Load, 0), &[]).expect_err("a bound of zero is refused");
    assert_eq!(zero.kind, ErrorKind::LimitExceeded);
}

/// A batch of a load job that carries a delete, or a change of another object type, is refused
/// whole, naming the change.
/// Verifies: SCL-041
#[test]
fn a_batch_holds_only_changes_of_its_jobs_kind_and_type() {
    let mut items = notes(2, "k");
    items.push(Intent::DeleteRecord {
        object: object("note"),
        id: RecordId(1),
        expected_version: None,
    });
    let error = check_batch(&spec(BulkKind::Load, 10), &items).expect_err("a delete in a load");
    assert_eq!(error.kind, ErrorKind::InvalidIntent);
    assert!(error.message.contains("change 2"), "{}", error.message);
    let other = vec![Intent::CreateRecord {
        object: object("comment"),
        fields: Default::default(),
    }];
    let error = check_batch(&spec(BulkKind::Load, 10), &other).expect_err("another type");
    assert_eq!(error.kind, ErrorKind::InvalidIntent);
}

/// A batch is its intents decided one after another: the same transitions as stepping a world
/// through them, and one refused change refuses the batch.
#[test]
fn a_batch_decides_as_its_intents_one_after_another() {
    let world = notes_world();
    let items = notes(5, "s");
    let decided = decide_batch(
        &world.state(&tenant_id("alpha")),
        &owner_ctx(9_000),
        &spec(BulkKind::Load, 5),
        &items,
    )
    .expect("accepted");
    let mut stepped = world.clone();
    for (item, batch) in items.iter().zip(&decided) {
        let (next, transition) = stepped.step(item, &owner_ctx(9_000)).expect("accepted");
        assert_eq!(&transition, batch);
        stepped = next;
    }
    // The same slug twice: the second create breaks the unique slug, so the batch is refused.
    let mut clash = notes(2, "c");
    clash.push(new_note("again", "c-0"));
    let refused = decide_batch(
        &world.state(&tenant_id("alpha")),
        &owner_ctx(9_000),
        &spec(BulkKind::Load, 5),
        &clash,
    )
    .expect_err("a duplicate slug");
    assert!(
        refused.message.starts_with("change 2 of the batch"),
        "{}",
        refused.message
    );
}
