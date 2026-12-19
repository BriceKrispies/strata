module strata.verification.invariants.

type $InvariantResult :: InvariantResult(id: str, statement: str, holds: bool, violations: array(str), violation_count: int, class: adt(strata.verification.evidence.Class, [])).
derive $InvariantResult :: [eq].
note $InvariantResult :: doc("rust crates/verification/src/invariants.rs:14 invariants::InvariantResult").

def $check_tenant :: arrow(adt(strata.types.TenantState, []), [], array(adt(strata.verification.invariants.InvariantResult, []))).
$check_tenant(Tenant) := hole(array(adt(strata.verification.invariants.InvariantResult, [])), "crates/verification/src/invariants.rs:39").
note $check_tenant :: doc("rust crates/verification/src/invariants.rs:39-129 invariants::check_tenant [rules: loop-as-recursion] [loops: L48 for carries placement: ?, shape: ?, unique: ?, refs: ?, workflow: ?; exits exhausted, continue | L56 for (nested 1) carries placement: ?, shape: ?, unique: ?, refs: ?, workflow: ?; exits exhausted, continue | L84 for (nested 2) carries unique: ?, refs: ?, workflow: ?, shape: ?; exits exhausted | L104 for carries membership: ?; exits exhausted | L108 for (nested 1) carries membership: ?; exits exhausted] -- Every invariant of one tenant's state.").

def $check_world :: arrow(adt(strata.kernel.world.World, []), [], array(adt(strata.verification.invariants.InvariantResult, []))).
$check_world(World) := hole(array(adt(strata.verification.invariants.InvariantResult, [])), "crates/verification/src/invariants.rs:132").
note $check_world :: doc("rust crates/verification/src/invariants.rs:132-161 invariants::check_world [rules: loop-as-recursion] [loops: L135 for carries keys: ?, merged: array(adt(strata.verification.invariants.InvariantResult, [])); exits exhausted | L139 for (nested 1) carries merged: array(adt(strata.verification.invariants.InvariantResult, [])); exits exhausted] -- Every invariant of every tenant, plus the one that spans tenants.").

def $result :: arrow(str, [], arrow(str, [], arrow(array(str), [], adt(strata.verification.invariants.InvariantResult, [])))).
$result(Id, Statement, Violations) := hole(adt(strata.verification.invariants.InvariantResult, []), "crates/verification/src/invariants.rs:25").
note $result :: doc("rust crates/verification/src/invariants.rs:25-36 invariants::result").

