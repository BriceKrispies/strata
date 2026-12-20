//! The batches of a bulk job (D-8712, SCL-041).
//!
//! A bulk load, update or delete runs as a job of batches. One batch is a list of record intents of
//! one kind on one object type, decided here in order, each against the state the ones before it
//! leave, so the batch is exactly the intents decided one after another. The shell commits the
//! transitions of a batch together, under one idempotency key.
//!
//! The kernel refuses a batch that carries more intents than the job's declared bound, a bound
//! above [`MAX_BATCH_CHANGES`], and an intent of another kind or object type than the job's, before
//! deciding any of them. Pure, like the rest of the kernel.

use crate::intent::Transition;
use crate::intent::{Context, DomainError, Intent};
use crate::state::{State, StateNeed};
use crate::types::{ObjectTypeId, TenantSchema};
use serde::{Deserialize, Serialize};

/// The most changes one batch may carry, whatever bound its job declares.
pub const MAX_BATCH_CHANGES: u32 = 1_000;

/// What a bulk job does to the records of its object type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BulkKind {
    /// `create-record` intents.
    Load,
    /// `update-record` intents.
    Update,
    /// `delete-record` intents.
    Delete,
}

impl BulkKind {
    pub fn name(self) -> &'static str {
        let r = crate::nm_bridge::call(|| {
            nmk_app::nm_export_bulk__BulkKind__name(crate::nm_bridge::to(&self))
        });
        let mut places = crate::nm_bridge::Places::new(vec![], true);
        places.add("delete");
        places.add("load");
        places.add("update");
        crate::nm_bridge::resolve::<String, _, _>(&mut places, &r)
    }
}

/// What a job declares about each of its batches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchSpec {
    pub kind: BulkKind,
    pub object: ObjectTypeId,
    /// The most changes one batch may carry.
    pub bound: u32,
}

/// Whether `items` fit the job's declaration: at most `bound` of them, each of the job's kind and
/// object type, and a bound between 1 and [`MAX_BATCH_CHANGES`].
pub fn check_batch(spec: &BatchSpec, items: &[Intent]) -> Result<(), DomainError> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_bulk__check_batch(
            crate::nm_bridge::to(spec),
            crate::nm_bridge::to(items),
        )
    }))
}

/// The state the batch is expected to need: what each of its intents needs.
pub fn batch_needs(schema: Option<&TenantSchema>, items: &[Intent]) -> Vec<StateNeed> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_bulk__batch_needs(
            crate::nm_bridge::to(&schema),
            crate::nm_bridge::to(items),
        )
    }))
}

/// Decide one batch: [`check_batch`], then each intent in order against the state the ones before
/// it leave. Returns the transitions, one per intent, or the first refusal, with the position of
/// the intent that was refused in its message. A refusal for state the snapshot lacks
/// (`InsufficientState`) is returned as it is, so that the shell can load it and decide again.
pub fn decide_batch(
    state: &State,
    ctx: &Context,
    spec: &BatchSpec,
    items: &[Intent],
) -> Result<Vec<Transition>, DomainError> {
    #[cfg(feature = "planted-bugs")]
    if crate::summary::key_bug_planted() {
        return crate::nm_bridge::of(&crate::nm_bridge::planted::call(|| {
            nmkp_app::nm_export_bulk__decide_batch(
                crate::nm_bridge::to(state),
                crate::nm_bridge::to(ctx),
                crate::nm_bridge::to(spec),
                crate::nm_bridge::to(items),
            )
        }));
    }
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_bulk__decide_batch(
            crate::nm_bridge::to(state),
            crate::nm_bridge::to(ctx),
            crate::nm_bridge::to(spec),
            crate::nm_bridge::to(items),
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    /// Non-vacuity: a batch of two notes is decided into two transitions that chain.
    #[test]
    fn a_batch_of_two_chains_its_revisions() {
        let world = notes_world();
        let state = world.state(&tenant_id("alpha"));
        let spec = BatchSpec {
            kind: BulkKind::Load,
            object: object("note"),
            bound: 2,
        };
        let items = vec![new_note("a", "a-1"), new_note("b", "b-1")];
        let decided = decide_batch(
            &state,
            &ctx("alpha", user("alpha:owner"), 9_000),
            &spec,
            &items,
        )
        .expect("the batch is accepted");
        assert_eq!(decided.len(), 2);
        assert_eq!(
            decided[1].delta.base_revision,
            Some(decided[0].delta.new_revision)
        );
    }
}
