module strata.verification.obligations.

type $Obligation :: Obligation(id: str, property: str, statement: str, theorems: array(str), rust_tests: array(str), limits: str, class: adt(strata.verification.evidence.Class, [])).
derive $Obligation :: [eq].
note $Obligation :: doc("rust crates/verification/src/obligations.rs:8 obligations::Obligation").

def $all :: arrow(unit, [], array(adt(strata.verification.obligations.Obligation, []))).
$all(Unit) := hole(array(adt(strata.verification.obligations.Obligation, [])), "crates/verification/src/obligations.rs:42").
note $all :: doc("rust crates/verification/src/obligations.rs:42-107 obligations::all -- Every obligation, in the order of the four required properties.").

def $assumptions :: arrow(unit, [], array(str)).
$assumptions(Unit) := hole(array(str), "crates/verification/src/obligations.rs:110").
note $assumptions :: doc("rust crates/verification/src/obligations.rs:110-118 obligations::assumptions -- The assumptions every proof here rests on.").

def $obligation :: arrow(str, [], arrow(str, [], arrow(str, [], arrow(array(str), [], arrow(array(str), [], arrow(str, [], adt(strata.verification.obligations.Obligation, []))))))).
$obligation(Id, Property, Statement, Theorems, RustTests, Limits) := hole(adt(strata.verification.obligations.Obligation, []), "crates/verification/src/obligations.rs:22").
note $obligation :: doc("rust crates/verification/src/obligations.rs:22-39 obligations::obligation").

