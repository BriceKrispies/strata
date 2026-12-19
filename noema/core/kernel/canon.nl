module strata.kernel.canon.

def $canonical_json(TT) :: arrow(TT, [], str).
$canonical_json(Value) := hole(str, "crates/kernel/src/canon.rs:11").
note $canonical_json :: doc("rust crates/kernel/src/canon.rs:11-16 canon::canonical_json -- Canonical JSON text of any serialisable kernel value.").

def $hash_bytes :: arrow(array(u8), [], str).
$hash_bytes(Bytes) := hole(str, "crates/kernel/src/canon.rs:56").
note $hash_bytes :: doc("rust crates/kernel/src/canon.rs:56-64 canon::hash_bytes [rules: loop-as-recursion] [loops: L59 for carries hex: str; exits exhausted] -- Lower-case hex SHA-256 of raw bytes. Implements: H-010").

def $hash_of(TT) :: arrow(TT, [], str).
$hash_of(Value) := hole(str, "crates/kernel/src/canon.rs:49").
note $hash_of :: doc("rust crates/kernel/src/canon.rs:49-51 canon::hash_of -- Lower-case hex SHA-256 of the canonical form.").

def $write_canonical :: arrow(adt(strata.types.Json, []), [], arrow(str, [], str)).
$write_canonical(JNull(), Out) := hole(str, "crates/kernel/src/canon.rs:20 JNull").
$write_canonical(JBool(V), Out) := hole(str, "crates/kernel/src/canon.rs:20 JBool").
$write_canonical(JNum(V), Out) := hole(str, "crates/kernel/src/canon.rs:20 JNum").
$write_canonical(JStr(V), Out) := hole(str, "crates/kernel/src/canon.rs:20 JStr").
$write_canonical(JList(V), Out) := hole(str, "crates/kernel/src/canon.rs:20 JList").
$write_canonical(JObject(V), Out) := hole(str, "crates/kernel/src/canon.rs:20 JObject").
note $write_canonical :: doc("rust crates/kernel/src/canon.rs:18-46 canon::write_canonical [rules: loop-as-recursion, mut-threading] [loops: L24 for carries out: str; exits exhausted | L36 for carries out: str; exits exhausted]").

