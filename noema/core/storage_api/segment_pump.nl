module strata.storage_api.segment_pump.

type $Pumped :: Pumped(events: array(tuple(u64, adt(strata.kernel.segments.SegmentEvent, []))), started: int, declined: int, catalog: array(adt(strata.kernel.segments.Segment, [])), state: option(adt(strata.types.State, []))).
note $Pumped :: doc("rust crates/storage-api/src/segment_pump.rs:47 segment_pump::Pumped -- What one pump handed on.").

def $MAX_RETRIES :: arrow(unit, [], int).
$MAX_RETRIES(Unit) := lit(int(8)).
note $MAX_RETRIES :: doc("rust crates/storage-api/src/segment_pump.rs:41-41 segment_pump::MAX_RETRIES [rules: const-as-unit-arrow, usize-as-int] -- How often a pump decides again after losing a race.").

def $MAX_ROUNDS :: arrow(unit, [], int).
$MAX_ROUNDS(Unit) := lit(int(6)).
note $MAX_ROUNDS :: doc("rust crates/storage-api/src/segment_pump.rs:43-43 segment_pump::MAX_ROUNDS [rules: const-as-unit-arrow, usize-as-int] -- How many rounds a pump may spend loading the records it names.").

def $PUMP_BATCH :: arrow(unit, [], int).
$PUMP_BATCH(Unit) := lit(int(100)).
note $PUMP_BATCH :: doc("rust crates/storage-api/src/segment_pump.rs:38-38 segment_pump::PUMP_BATCH [rules: const-as-unit-arrow, usize-as-int] -- The most events one pump hands on.").

def $decide_all :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Context, []), [], arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(array(adt(strata.types.TriggerDef, [])), [], arrow(array(tuple(u64, adt(strata.kernel.segments.SegmentEvent, []))), [], adt(strata.types.Result, [adt(strata.storage_api.jobs.WorkerWrites, []), adt(strata.types.DomainError, [])])))))).
$decide_all(State, Ctx, Catalog, Triggers, Events) := hole(adt(strata.types.Result, [adt(strata.storage_api.jobs.WorkerWrites, []), adt(strata.types.DomainError, [])]), "crates/storage-api/src/segment_pump.rs:172").
note $decide_all :: doc("rust crates/storage-api/src/segment_pump.rs:172-218 segment_pump::decide_all [rules: loop-as-recursion] [loops: L188 for carries work: adt(strata.storage_api.jobs.WorkerWrites, []); exits exhausted, ?, continue | L193 for (nested 1) carries work: adt(strata.storage_api.jobs.WorkerWrites, []); exits exhausted, ?, continue] -- The jobs and records the triggers decide for `events`, in event order and, for one event, in trigger id order.").

