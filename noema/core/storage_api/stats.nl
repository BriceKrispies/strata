module strata.storage_api.stats.

type $Counts :: Counts(fields: map(tuple(adt(strata.types.ObjectTypeId, []), str), tuple(u64, u64)), values: map(tuple(adt(strata.types.ObjectTypeId, []), str, str), u64)).
note $Counts :: doc("rust crates/storage-api/src/stats.rs:122 stats::Counts -- Statistics held in memory: the memory store's, and a recount's.").

def $Counts.of :: arrow(array(adt(strata.types.Record, [])), [], adt(strata.storage_api.stats.Counts, [])).
$Counts.of(Records) := hole(adt(strata.storage_api.stats.Counts, []), "crates/storage-api/src/stats.rs:130").
note $Counts.of :: doc("rust crates/storage-api/src/stats.rs:130-137 stats::Counts::of [rules: iterator-as-array, loop-as-recursion] [loops: L132 for carries nothing; exits exhausted] -- The counts of every record of a set, as a rebuild after a restore makes them.").

def $Counts.stats :: arrow(adt(strata.storage_api.stats.Counts, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], adt(strata.kernel.query_plan.TypeStats, []))).
$Counts.stats(Self, Object) := hole(adt(strata.kernel.query_plan.TypeStats, []), "crates/storage-api/src/stats.rs:140").
note $Counts.stats :: doc("rust crates/storage-api/src/stats.rs:140-159 stats::Counts::stats -- The statistics of one type.").

def $RECORDS :: arrow(unit, [], str).
$RECORDS(Unit) := lit(str("")).
note $RECORDS :: doc("rust crates/storage-api/src/stats.rs:16-16 stats::RECORDS [rules: const-as-unit-arrow] -- The field under which a type's record count is kept: no field id is empty.").

def $assemble :: arrow(u64, [], arrow(array(tuple(str, u64, u64, array(tuple(str, u64)))), [], adt(strata.kernel.query_plan.TypeStats, []))).
$assemble(Records, Fields) := hole(adt(strata.kernel.query_plan.TypeStats, []), "crates/storage-api/src/stats.rs:100").
note $assemble :: doc("rust crates/storage-api/src/stats.rs:100-118 stats::assemble [rules: iterator-as-array] -- A type's statistics from what a store read back: the record count, and per field its present and distinct counts and its most common keys.").

def $contribution :: arrow(adt(strata.types.Record, []), [], map(adt(strata.types.FieldId, []), map(str, i64))).
$contribution(Record) := hole(map(adt(strata.types.FieldId, []), map(str, i64)), "crates/storage-api/src/stats.rs:41").
note $contribution :: doc("rust crates/storage-api/src/stats.rs:41-52 stats::contribution [rules: loop-as-recursion] [loops: L43 for carries out: map(adt(strata.types.FieldId, []), map(str, i64)); exits exhausted | L46 for (nested 1) carries keys: map(str, i64); exits exhausted] -- What one record contributes: per field, whether it is present and the count of each key.").

