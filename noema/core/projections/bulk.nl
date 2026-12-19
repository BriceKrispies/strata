module strata.projections.bulk.

def $MAX_ROUNDS :: arrow(unit, [], u32).
$MAX_ROUNDS(Unit) := lit(u32(100000)).
note $MAX_ROUNDS :: doc("rust crates/projections/src/bulk.rs:14-14 bulk::MAX_ROUNDS [rules: const-as-unit-arrow] -- The most build steps a rebuild takes before it gives up.").

def $now_ms :: arrow(unit, [], i64).
$now_ms(Unit) := hole(i64, "crates/projections/src/bulk.rs:59").
note $now_ms :: doc("rust crates/projections/src/bulk.rs:59-63 bulk::now_ms").

