module strata.types.
type $SpecProbeClaim :: SpecProbeClaim(id: str, statement: str).
derive $SpecProbeClaim :: [eq, cmp].
def $spec_probe_krn_001 :: arrow(unit, [], adt(strata.types.SpecProbeClaim, [])).
$spec_probe_krn_001(U) := con(strata.types.SpecProbeClaim, [], 'SpecProbeClaim', [lit(str("krn-001")), lit(str("A probe statement."))]).
note $spec_probe_krn_001 :: doc("claim krn-001: A probe statement.").
