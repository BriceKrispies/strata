module strata.storage_api.conformance.tiers.

def $DAY :: arrow(unit, [], i64).
$DAY(Unit) := lit(i64(86400000)).
note $DAY :: doc("rust crates/storage-api/src/conformance/tiers.rs:13-13 conformance::tiers::DAY [rules: const-as-unit-arrow]").

def $named :: arrow(str, [], arrow(array(tuple(str, adt(strata.types.Value, []))), [], adt(strata.types.ReadRequest, []))).
$named(QueryId, Params) := hole(adt(strata.types.ReadRequest, []), "crates/storage-api/src/conformance/tiers.rs:631").
note $named :: doc("rust crates/storage-api/src/conformance/tiers.rs:631-641 conformance::tiers::named").

def $notes :: arrow(int, [], arrow(str, [], array(adt(strata.types.Intent, [])))).
$notes(N, Tag) := hole(array(adt(strata.types.Intent, [])), "crates/storage-api/src/conformance/tiers.rs:23").
note $notes :: doc("rust crates/storage-api/src/conformance/tiers.rs:23-27 conformance::tiers::notes [rules: usize-as-int]").

def $owner :: arrow(unit, [], adt(strata.types.Principal, [])).
$owner(Unit) := hole(adt(strata.types.Principal, []), "crates/storage-api/src/conformance/tiers.rs:19").
note $owner :: doc("rust crates/storage-api/src/conformance/tiers.rs:19-21 conformance::tiers::owner").

def $rule :: arrow(unit, [], adt(strata.types.RetentionRule, [])).
$rule(Unit) := hole(adt(strata.types.RetentionRule, []), "crates/storage-api/src/conformance/tiers.rs:590").
note $rule :: doc("rust crates/storage-api/src/conformance/tiers.rs:590-595 conformance::tiers::rule [rules: alias-expanded]").

def $writer :: arrow(unit, [], adt(strata.types.Principal, [])).
$writer(Unit) := hole(adt(strata.types.Principal, []), "crates/storage-api/src/conformance/tiers.rs:15").
note $writer :: doc("rust crates/storage-api/src/conformance/tiers.rs:15-17 conformance::tiers::writer").

