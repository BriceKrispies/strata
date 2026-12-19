module strata.projections.

type $Stamp :: Stamp(nonce: u128, revision: adt(strata.types.StateRevision, [])).
derive $Stamp :: [eq, cmp].
note $Stamp :: doc("rust crates/projections/src/lib.rs:35 ::Stamp -- The pair a projection, a report pin or a feed position is stamped with: the generation nonce of the store and the revision reflected. A revision alone is not enough: a restore can bring back an earlier revision with other records, and it always draws a new nonce.").

def $Stamp.nonce_text :: arrow(adt(strata.projections.Stamp, []), [], str).
$Stamp.nonce_text(Self) := case(Self, [[Nonce, _] => (N1 is prim(iToInt(u128), [Nonce]), prim(arrFold(int, str), [app(ref(std.array.range), lit(int(0)), lit(int(32))), lit(str("")), fn(_, Acc2, str, [], arrow(int, [], str), fn(_, I3, int, [], str, (P4 is app(ref(std.int.pow), lit(int(16)), I3), (D5 is app(ref(std.int.rem_euclid), app(ref(std.int.div_euclid), N1, P4), lit(int(16))), prim(strAppend, [prim(strSlice, [lit(str("0123456789abcdef")), D5, lit(int(1))]), Acc2])))))]))]).
note $Stamp.nonce_text :: doc("rust crates/projections/src/lib.rs:41-43 ::Stamp::nonce_text").

