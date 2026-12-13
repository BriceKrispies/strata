module strata.types.

type $SpecProbe :: SpecProbe(name: str, counts: map(str, int), tags: array(str), note_: option(str), inner: adt(strata.types.SpecProbeInner, []), empty_counts: map(str, str)).
type $SpecProbeInner :: SpecProbeInner(prefix: str).
derive $SpecProbe :: [eq, cmp].
derive $SpecProbeInner :: [eq, cmp].
def $spec_probe :: arrow(unit, [], adt(strata.types.SpecProbe, [])).
$spec_probe(_) := con(strata.types.SpecProbe, [], 'SpecProbe', [lit(str("x")), app(app(ref(std.map.of_entries, [str, int]), cmp(str)), prim(arrPush(adt(std.Tuple2, [str, int])), [prim(arrPush(adt(std.Tuple2, [str, int])), [prim(arrEmpty(adt(std.Tuple2, [str, int])), []), con(std.Tuple2, [str, int], 'Mk', [lit(str("unauthenticated")), lit(int(401))])]), con(std.Tuple2, [str, int], 'Mk', [lit(str("forbidden")), lit(int(403))])])), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("STRATA_DEV"))]), con(std.Option, [str], 'None', []), con(strata.types.SpecProbeInner, [], 'SpecProbeInner', [lit(str("/api"))]), ref(std.map.empty, [str, str])]).
