module strata.projections.

type $Stamp :: Stamp(nonce: u128, revision: adt(strata.types.StateRevision, [])).
derive $Stamp :: [eq, cmp].
note $Stamp :: doc("rust crates/projections/src/lib.rs:35 ::Stamp -- The pair a projection, a report pin or a feed position is stamped with: the generation nonce of the store and the revision reflected. A revision alone is not enough: a restore can bring back an earlier revision with other records, and it always draws a new nonce.").

def $Stamp.nonce_text :: arrow(adt(strata.projections.Stamp, []), [], str).
$Stamp.nonce_text(Self) := hole(str, "crates/projections/src/lib.rs:41").
note $Stamp.nonce_text :: doc("rust crates/projections/src/lib.rs:41-43 ::Stamp::nonce_text").

