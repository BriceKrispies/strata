//! What the entry and exit events of a segment start, and what restoring a snapshot does to the
//! segments (SEG-014, SEG-031, SEG-032, D-7200, D-7202, D-7280). Everything here is pure.
//!
//! A segment event is not an event of the kernel's sequence (D-7280): it is a row of the segment
//! block's own ordered log. A trigger on `segment-entered` or `segment-exited` is matched against
//! it here, by the same rules as [`crate::triggers`] matches a record event:
//!
//! - the automation principal `automation:<workflow-id>` decides, holding its run-as roles only
//!   (D-6525, D-7201): an event about a person whose subject record it may not read starts
//!   nothing, and so does one about an erased person, whose record is gone;
//! - a paused trigger starts nothing; a removed or suspended automation declines; a condition that
//!   cannot be evaluated declines with `condition-failed`; a false one starts nothing (D-6530);
//! - the hop count of the event is the hop count of the change plus one (SEG-031); past
//!   [`HOP_LIMIT`] the trigger declines with `hop-limit` (SEG-032, D-7202);
//! - the parameters it binds are `seq` (the position in the log), `at`, `hop`, `person`,
//!   `segment` and `reason` (D-6523). No record scope is bound: a condition names `param.person`
//!   and does not read the person's record.

use crate::intent::{Context, DomainError, Effect};
use crate::rules::Lookup;
use crate::segments::{Segment, SegmentEvent, SegmentMembershipEvent, SegmentWrite};
use crate::state::{Record, StateNeed};
use crate::types::{PrincipalId, TriggerDef, TriggerEvent, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Whether a trigger's event matches an entry or exit event of a segment (SEG-014): the direction
/// and the segment.
pub fn matches(on: &TriggerEvent, event: &SegmentMembershipEvent) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_segment_flow__matches(
            crate::nm_bridge::to(on),
            crate::nm_bridge::to(event),
        )
    }))
}

/// The hop count of a logged event as the trigger decision counts it.
pub fn hop_of(event: &SegmentMembershipEvent) -> u32 {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_segment_flow__hop_of(crate::nm_bridge::to(event))
    }))
}

/// The parameters an event binds for a trigger (D-6523): `seq`, `at`, `hop`, and for a segment
/// event `person`, `segment` and `reason`. `position` is the position of the event in the log.
pub fn event_params(position: u64, logged: &SegmentEvent) -> BTreeMap<String, Value> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_segment_flow__event_params(
            crate::nm_bridge::to(&position),
            crate::nm_bridge::to(logged),
        )
    }))
}

/// What a decision needs loaded to read the subject record of the person of an event.
pub fn subject_need(segment: &Segment, person: &PrincipalId) -> StateNeed {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_segment_flow__subject_need(
            crate::nm_bridge::to(segment),
            crate::nm_bridge::to(person),
        )
    }))
}

/// The subject record of the person of an event, when the state holds it: `None` for a person
/// whose record is gone, as an erased person's is. A record the snapshot does not cover is
/// `InsufficientState`.
pub fn subject_of<'a>(
    lookup: &Lookup<'a>,
    segment: &Segment,
    person: &PrincipalId,
) -> Result<Option<&'a Arc<Record>>, DomainError> {
    let r = crate::nm_bridge::call(|| {
        nmk_app::nm_export_segment_flow__subject_of(
            crate::nm_bridge::to(lookup),
            crate::nm_bridge::to(segment),
            crate::nm_bridge::to(person),
        )
    });
    let mut places =
        crate::nm_bridge::Places::new(vec![std::any::TypeId::of::<Arc<Record>>()], false);
    places.add(lookup.coverage);
    places.add(lookup.tenant);
    crate::nm_bridge::resolve::<Result<Option<Arc<Record>>, crate::nm_bridge::Own<DomainError>>, _, _>(
        &mut places,
        &r,
    )
}

/// Decide one trigger whose event matches the logged event at `position`, in the state `lookup`
/// holds (D-7200): the effect it appends, or `None`. `subject` is the subject record of the
/// person of the event ([`subject_of`]). The order is that of the decision for a record event
/// (see [`crate::triggers`]): paused; automation missing or suspended; no subject record, or one
/// the automation principal may not read; the condition; the hop limit; the run key. A record
/// the snapshot does not cover is `InsufficientState` naming it.
pub fn decide(
    lookup: Lookup<'_>,
    ctx: &Context,
    position: u64,
    logged: &SegmentEvent,
    subject: Option<&Record>,
    trigger: &TriggerDef,
) -> Result<Option<Effect>, DomainError> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_segment_flow__decide(
            crate::nm_bridge::to(&lookup),
            crate::nm_bridge::to(ctx),
            crate::nm_bridge::to(&position),
            crate::nm_bridge::to(logged),
            crate::nm_bridge::to(&subject),
            crate::nm_bridge::to(trigger),
        )
    }))
}

/// The segment write that follows the restore of a snapshot (WG-5167): the membership and wake
/// rows of every segment no longer rest on the records that were put back, so each segment is
/// treated as if its predicate had changed: its version is raised, which supersedes every pending
/// continuation (SEG-025), and a continuation over every person starts at the new version
/// (SEG-022), which re-evaluates each person against the restored records. The store clears the
/// membership and wake rows of the segments, which no event accompanies: a restore is not a
/// transition (D-7280). The event log is kept: it is history.
pub fn restore_write(catalog: &[Segment]) -> SegmentWrite {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_segment_flow__restore_write(crate::nm_bridge::to(catalog))
    }))
}
