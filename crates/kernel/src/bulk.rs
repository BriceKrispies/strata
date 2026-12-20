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
use crate::intent::{Check, CheckExt, Context, DomainError, DomainErrorExt, ErrorKind, Intent};
use crate::state::{State, StateNeed, TenantState};
use crate::transition::{apply_delta, transition};
use crate::types::{DeltaOp, ObjectTypeId, TenantSchema};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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
        match self {
            BulkKind::Load => "load",
            BulkKind::Update => "update",
            BulkKind::Delete => "delete",
        }
    }

    /// The object type of `intent` when it is an intent of this kind.
    fn object_of(self, intent: &Intent) -> Option<&ObjectTypeId> {
        match (self, intent) {
            (BulkKind::Load, Intent::CreateRecord { object, .. })
            | (BulkKind::Update, Intent::UpdateRecord { object, .. })
            | (BulkKind::Delete, Intent::DeleteRecord { object, .. }) => Some(object),
            _ => None,
        }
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

fn refuse(kind: ErrorKind, rule: &str, message: String) -> DomainError {
    DomainError::new(kind, message.clone()).with(vec![Check::fail(rule, message)])
}

/// Whether `items` fit the job's declaration: at most `bound` of them, each of the job's kind and
/// object type, and a bound between 1 and [`MAX_BATCH_CHANGES`].
pub fn check_batch(spec: &BatchSpec, items: &[Intent]) -> Result<(), DomainError> {
    if spec.bound == 0 || spec.bound > MAX_BATCH_CHANGES {
        return Err(refuse(
            ErrorKind::LimitExceeded,
            "bulk:batch_bound",
            format!(
                "a bulk job declares a batch bound of 1 to {MAX_BATCH_CHANGES} changes, not {}",
                spec.bound
            ),
        ));
    }
    if items.len() as u64 > u64::from(spec.bound) {
        return Err(refuse(
            ErrorKind::LimitExceeded,
            "bulk:batch_bound",
            format!(
                "the batch carries {} changes, more than the job's bound of {}",
                items.len(),
                spec.bound
            ),
        ));
    }
    for (index, item) in items.iter().enumerate() {
        if spec.kind.object_of(item) != Some(&spec.object) {
            return Err(refuse(
                ErrorKind::InvalidIntent,
                "bulk:batch_item",
                format!(
                    "change {index} of the batch is not a {} of {}",
                    spec.kind.name(),
                    spec.object
                ),
            ));
        }
    }
    Ok(())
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

/// Apply a delta of record changes in place; any other delta goes through [`apply_delta`].
fn advance(tenant: &mut Arc<TenantState>, transition: &Transition) -> Result<(), DomainError> {
    let delta = &transition.delta;
    let records_only = delta
        .ops
        .iter()
        .all(|op| matches!(op, DeltaOp::PutRecord(_) | DeltaOp::DeleteRecord { .. }));
    if !records_only || delta.base_revision != Some(tenant.revision) {
        *tenant = Arc::new(apply_delta(Some(tenant), delta)?);
        return Ok(());
    }
    let next = Arc::make_mut(tenant);
    for op in &delta.ops {
        match op {
            DeltaOp::PutRecord(record) => {
                next.records
                    .entry(record.object.clone())
                    .or_default()
                    .insert(record.id, record.clone());
            }
            DeltaOp::DeleteRecord { object, id } => {
                if let Some(records) = next.records.get_mut(object) {
                    records.remove(id);
                    if records.is_empty() {
                        next.records.remove(object);
                    }
                }
            }
            _ => {}
        }
    }
    next.revision = delta.new_revision;
    next.next_record = delta.next_record;
    next.event_seq = delta.event_seq;
    Ok(())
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
    check_batch(spec, items)?;
    let mut current = state.clone();
    let mut out = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let decided = transition(&current, item, ctx).map_err(|mut error| {
            if error.kind != ErrorKind::InsufficientState {
                error.message = format!("change {index} of the batch: {}", error.message);
            }
            error
        })?;
        let Some(tenant) = current.tenant.as_mut() else {
            return Err(DomainError::new(
                ErrorKind::TenantNotFound,
                "a bulk job runs on an existing tenant",
            ));
        };
        advance(tenant, &decided)?;
        out.push(decided);
    }
    Ok(out)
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
