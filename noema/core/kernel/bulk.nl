module strata.kernel.bulk.

type $BulkKind :: Load() | Update() | Delete().
derive $BulkKind :: [eq, cmp].
note $BulkKind :: doc("rust crates/kernel/src/bulk.rs:27 bulk::BulkKind -- What a bulk job does to the records of its object type.").
type $BatchSpec :: BatchSpec(kind: adt(strata.kernel.bulk.BulkKind, []), object: adt(strata.types.ObjectTypeId, []), bound: u32).
derive $BatchSpec :: [eq].
note $BatchSpec :: doc("rust crates/kernel/src/bulk.rs:58 bulk::BatchSpec -- What a job declares about each of its batches.").

def $BulkKind.name :: arrow(adt(strata.kernel.bulk.BulkKind, []), [], str).
$BulkKind.name(Load()) := hole(str, "crates/kernel/src/bulk.rs:39 Load").
$BulkKind.name(Update()) := hole(str, "crates/kernel/src/bulk.rs:40 Update").
$BulkKind.name(Delete()) := hole(str, "crates/kernel/src/bulk.rs:41 Delete").
note $BulkKind.name :: doc("rust crates/kernel/src/bulk.rs:37-43 bulk::BulkKind::name").

def $BulkKind.object_of :: arrow(adt(strata.kernel.bulk.BulkKind, []), [], arrow(adt(strata.types.Intent, []), [], option(adt(strata.types.ObjectTypeId, [])))).
$BulkKind.object_of(Self, Intent) := hole(option(adt(strata.types.ObjectTypeId, [])), "crates/kernel/src/bulk.rs:46").
note $BulkKind.object_of :: doc("rust crates/kernel/src/bulk.rs:46-53 bulk::BulkKind::object_of -- The object type of `intent` when it is an intent of this kind.").

def $MAX_BATCH_CHANGES :: arrow(unit, [], u32).
$MAX_BATCH_CHANGES(Unit) := lit(u32(1000)).
note $MAX_BATCH_CHANGES :: doc("rust crates/kernel/src/bulk.rs:22-22 bulk::MAX_BATCH_CHANGES [rules: const-as-unit-arrow] -- The most changes one batch may carry, whatever bound its job declares.").

def $advance :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.TransitionResult, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.types.TenantState, [])))).
$advance(Tenant, Transition) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.types.TenantState, [])), "crates/kernel/src/bulk.rs:119").
note $advance :: doc("rust crates/kernel/src/bulk.rs:119-153 bulk::advance [rules: loop-as-recursion, mut-threading] [loops: L130 for carries next: ?; exits exhausted] -- Apply a delta of record changes in place; any other delta goes through [`apply_delta`].").

def $batch_needs :: arrow(option(adt(strata.types.TenantSchema, [])), [], arrow(array(adt(strata.types.Intent, [])), [], array(adt(strata.types.StateNeed, [])))).
$batch_needs(Schema, Items) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/bulk.rs:110").
note $batch_needs :: doc("rust crates/kernel/src/bulk.rs:110-116 bulk::batch_needs [rules: loop-as-recursion] [loops: L112 for carries out: ?; exits exhausted] -- The state the batch is expected to need: what each of its intents needs.").

def $check_batch :: arrow(adt(strata.kernel.bulk.BatchSpec, []), [], arrow(array(adt(strata.types.Intent, [])), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]))).
$check_batch(Spec, Items) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/bulk.rs:71").
note $check_batch :: doc("rust crates/kernel/src/bulk.rs:71-107 bulk::check_batch [rules: loop-as-recursion] [loops: L93 for carries nothing; exits exhausted, return] -- Whether `items` fit the job's declaration: at most `bound` of them, each of the job's kind and object type, and a bound between 1 and [`MAX_BATCH_CHANGES`].").

def $decide_batch :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.bulk.BatchSpec, []), [], arrow(array(adt(strata.types.Intent, [])), [], adt(strata.types.Result, [array(adt(strata.types.TransitionResult, [])), adt(strata.types.DomainError, [])]))))).
$decide_batch(State, Ctx, Spec, Items) := hole(adt(strata.types.Result, [array(adt(strata.types.TransitionResult, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/bulk.rs:159").
note $decide_batch :: doc("rust crates/kernel/src/bulk.rs:159-185 bulk::decide_batch [rules: loop-as-recursion] [loops: L168 for carries out: array(adt(strata.types.TransitionResult, [])); exits exhausted, ?, return] -- Decide one batch: [`check_batch`], then each intent in order against the state the ones before it leave. Returns the transitions, one per intent, or the first refusal, with the position of the intent that was refused in its message. A refusal for state the snapshot lacks (`InsufficientState`) is returned as it is, so that the shell can load it and decide again.").

def $refuse :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, [])))).
$refuse(Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/bulk.rs:65").
note $refuse :: doc("rust crates/kernel/src/bulk.rs:65-67 bulk::refuse").

