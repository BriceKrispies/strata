module strata.storage_api.conformance.generation.

type $Observed :: Observed(state: option(str), generation: option(adt(strata.storage_api.generation.Generation, []))).
derive $Observed :: [eq].
note $Observed :: doc("rust crates/storage-api/src/conformance/generation.rs:34 conformance::generation::Observed -- What a state and its generation are, as the differential case compares them: the hash of the complete tenant state (records, schema, members, settings and ledger), and the generation read with it.").
type $Expect :: Same() | Raises() | Rotates() | Restores() | Gone(str) | AllGone().
note $Expect :: doc("rust crates/storage-api/src/conformance/generation.rs:59 conformance::generation::Expect -- What a case does to the two tenants.").

def $SEGMENT :: arrow(unit, [], str).
$SEGMENT(Unit) := lit(str("0b1f6c3e-52a4-4c55-9a77-0d9a4c7e6b10")).
note $SEGMENT :: doc("rust crates/storage-api/src/conformance/generation.rs:24-24 conformance::generation::SEGMENT [rules: const-as-unit-arrow] -- The identifier of the segment the read cases ask about. No segment has it: the reads answer with nothing, which is the point of the differential case.").

def $segment_id :: arrow(unit, [], adt(strata.types.SegmentId, [])).
$segment_id(Unit) := con(strata.types.SegmentId, [], 'SegmentId', [con(strata.types.Uuid, [], 'Uuid', [app(ref(strata.storage_api.conformance.generation.SEGMENT), lit(unit))])]).
note $segment_id :: doc("rust crates/storage-api/src/conformance/generation.rs:26-28 conformance::generation::segment_id").

def $trait_methods :: arrow(unit, [], set(str)).
$trait_methods(Unit) := hole(set(str), "crates/storage-api/src/conformance/generation.rs:193").
note $trait_methods :: doc("rust crates/storage-api/src/conformance/generation.rs:193-210 conformance::generation::trait_methods [rules: loop-as-recursion] [loops: L200 for carries methods: set(str); exits exhausted, break] -- The methods the `Store` trait declares, read from its source: every line that starts a method at the trait's own indentation.").

