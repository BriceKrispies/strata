module strata.kernel.segment_flow.

def $MAX_DETAIL :: arrow(unit, [], int).
$MAX_DETAIL(Unit) := lit(int(256)).
note $MAX_DETAIL :: doc("rust crates/kernel/src/segment_flow.rs:37-37 segment_flow::MAX_DETAIL [rules: const-as-unit-arrow, usize-as-int] -- The longest detail a declined exception carries (rec-automation-exception.detail).").

def $decide :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Context, []), [], arrow(u64, [], arrow(adt(strata.kernel.segments.SegmentEvent, []), [], arrow(option(adt(strata.types.Record, [])), [], arrow(adt(strata.types.TriggerDef, []), [], adt(strata.types.Result, [option(adt(strata.types.Effect, [])), adt(strata.types.DomainError, [])]))))))).
$decide(Lookup, Ctx, Position, Logged, Subject, Trigger) := hole(adt(strata.types.Result, [option(adt(strata.types.Effect, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/segment_flow.rs:127").
note $decide :: doc("rust crates/kernel/src/segment_flow.rs:127-247 segment_flow::decide -- Decide one trigger whose event matches the logged event at `position`, in the state `lookup` holds (D-7200): the effect it appends, or `None`. `subject` is the subject record of the person of the event ([`subject_of`]). The order is that of the decision for a record event (see [`crate::triggers`]): paused; automation missing or suspended; no subject record, or one the automation principal may not read; the condition; the hop limit; the run key. A record the snapshot does not cover is `InsufficientState` naming it.").

def $detail :: arrow(str, [], str).
$detail(Text) := hole(str, "crates/kernel/src/segment_flow.rs:113").
note $detail :: doc("rust crates/kernel/src/segment_flow.rs:113-119 segment_flow::detail -- A detail of at most [`MAX_DETAIL`] characters.").

def $event_params :: arrow(u64, [], arrow(adt(strata.kernel.segments.SegmentEvent, []), [], map(str, adt(strata.types.Value, [])))).
$event_params(Position, Logged) := hole(map(str, adt(strata.types.Value, [])), "crates/kernel/src/segment_flow.rs:58").
note $event_params :: doc("rust crates/kernel/src/segment_flow.rs:58-82 segment_flow::event_params -- The parameters an event binds for a trigger (D-6523): `seq`, `at`, `hop`, and for a segment event `person`, `segment` and `reason`. `position` is the position of the event in the log.").

def $hop_of :: arrow(adt(strata.types.SegmentMembershipEvent, []), [], u32).
$hop_of(Event) := hole(u32, "crates/kernel/src/segment_flow.rs:52").
note $hop_of :: doc("rust crates/kernel/src/segment_flow.rs:52-54 segment_flow::hop_of -- The hop count of a logged event as the trigger decision counts it.").

def $matches :: arrow(adt(strata.types.TriggerEvent, []), [], arrow(adt(strata.types.SegmentMembershipEvent, []), [], bool)).
$matches(On, Event) := hole(bool, "crates/kernel/src/segment_flow.rs:41").
note $matches :: doc("rust crates/kernel/src/segment_flow.rs:41-49 segment_flow::matches -- Whether a trigger's event matches an entry or exit event of a segment (SEG-014): the direction and the segment.").

def $restore_write :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], adt(strata.kernel.segments.SegmentWrite, [])).
$restore_write(Catalog) := hole(adt(strata.kernel.segments.SegmentWrite, []), "crates/kernel/src/segment_flow.rs:256").
note $restore_write :: doc("rust crates/kernel/src/segment_flow.rs:256-278 segment_flow::restore_write [rules: loop-as-recursion] [loops: L258 for carries write: adt(strata.kernel.segments.SegmentWrite, []); exits exhausted] -- The segment write that follows the restore of a snapshot (WG-5167): the membership and wake rows of every segment no longer rest on the records that were put back, so each segment is treated as if its predicate had changed: its version is raised, which supersedes every pending continuation (SEG-025), and a continuation over every person starts at the new version (SEG-022), which re-evaluates each person against the restored records. The store clears the membership and wake rows of the segments, which no event accompanies: a restore is not a transition (D-7280). The event log is kept: it is history.").

def $subject_need :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.types.PrincipalId, []), [], adt(strata.types.StateNeed, []))).
$subject_need(Segment, Person) := hole(adt(strata.types.StateNeed, []), "crates/kernel/src/segment_flow.rs:85").
note $subject_need :: doc("rust crates/kernel/src/segment_flow.rs:85-91 segment_flow::subject_need -- What a decision needs loaded to read the subject record of the person of an event.").

def $subject_of :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.types.PrincipalId, []), [], adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])])))).
$subject_of(Lookup, Segment, Person) := hole(adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/segment_flow.rs:96").
note $subject_of :: doc("rust crates/kernel/src/segment_flow.rs:96-110 segment_flow::subject_of -- The subject record of the person of an event, when the state holds it: `None` for a person whose record is gone, as an erased person's is. A record the snapshot does not cover is `InsufficientState`.").

