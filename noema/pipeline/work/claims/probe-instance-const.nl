module strata.types.
type $SpecProbeClaim :: SpecProbeClaim(id: str, statement: str).
def $spec_probe_krn_001 :: adt(strata.types.SpecProbeClaim, []).
$spec_probe_krn_001 := con(strata.types.SpecProbeClaim, [], 'SpecProbeClaim', [lit(str("krn-001")), lit(str("A probe statement."))]).
