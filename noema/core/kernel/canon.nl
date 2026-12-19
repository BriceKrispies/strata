module strata.kernel.canon.

def $canonical_json(TT) :: arrow(TT, [], str).
$canonical_json(Value) := hole(str, "crates/kernel/src/canon.rs:11").
note $canonical_json :: doc("rust crates/kernel/src/canon.rs:11-16 canon::canonical_json -- Canonical JSON text of any serialisable kernel value.").

def $hash_bytes :: arrow(array(u8), [], str).
$hash_bytes(Bytes) := hole(str, "crates/kernel/src/canon.rs:56").
note $hash_bytes :: doc("rust crates/kernel/src/canon.rs:56-64 canon::hash_bytes -- Lower-case hex SHA-256 of raw bytes. Implements: H-010").

def $hash_of(TT) :: arrow(TT, [], str).
$hash_of(Value) := hole(str, "crates/kernel/src/canon.rs:49").
note $hash_of :: doc("rust crates/kernel/src/canon.rs:49-51 canon::hash_of -- Lower-case hex SHA-256 of the canonical form.").

def $write_canonical :: arrow(adt(strata.types.Json, []), [], arrow(str, [], str)).
$write_canonical(Value, Out) := hole(str, "crates/kernel/src/canon.rs:18").
note $write_canonical :: doc("rust crates/kernel/src/canon.rs:18-46 canon::write_canonical [rules: mut-threading]").

