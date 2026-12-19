module strata.kernel.composite.

def $MAX_COMPOSITE_FIELDS :: arrow(unit, [], int).
$MAX_COMPOSITE_FIELDS(Unit) := hole(int, "crates/kernel/src/composite.rs:21").
note $MAX_COMPOSITE_FIELDS :: doc("rust crates/kernel/src/composite.rs:21-21 composite::MAX_COMPOSITE_FIELDS [rules: const-as-unit-arrow, usize-as-int] -- The most fields a composite index holds.").

def $check_fields :: arrow(array(adt(strata.types.FieldId, [])), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])])).
$check_fields(Fields) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/composite.rs:99").
note $check_fields :: doc("rust crates/kernel/src/composite.rs:99-123 composite::check_fields -- A composite index declared by a query: its fields, leading equality fields first.").

def $component :: arrow(adt(strata.types.Value, []), [], arrow(array(u8), [], array(u8))).
$component(Value, Out) := hole(array(u8), "crates/kernel/src/composite.rs:70").
note $component :: doc("rust crates/kernel/src/composite.rs:70-86 composite::component [rules: mut-threading]").

def $escaped :: arrow(array(u8), [], arrow(array(u8), [], array(u8))).
$escaped(Bytes, Out) := hole(array(u8), "crates/kernel/src/composite.rs:56").
note $escaped :: doc("rust crates/kernel/src/composite.rs:56-64 composite::escaped [rules: mut-threading] -- Bytes with every 0x00 written as 0x00 0xFF and a 0x00 0x01 terminator, so that a shorter string orders before every longer one that extends it.").

def $fold :: arrow(str, [], str).
$fold(S) := hole(str, "crates/kernel/src/composite.rs:28").
note $fold :: doc("rust crates/kernel/src/composite.rs:28-30 composite::fold -- The folded form of a string: the Unicode 16.0 simple case fold of each character ([`crate::case_fold`], statuses C and S of `CaseFolding.txt`), one character for one. So `ſ` folds to `s`, `ς` and `Σ` to `σ`, `ẞ` to `ß` (never `ss`, a full fold), and `İ` stays `İ`: its only folds are full (`i̇`) and Turkic (`i`), neither simple. Pinned to a table, not to the platform's lowercase, so every store and every build fold alike.").

def $fold_char :: arrow(char, [], char).
$fold_char(C) := hole(char, "crates/kernel/src/composite.rs:33").
note $fold_char :: doc("rust crates/kernel/src/composite.rs:33-39 composite::fold_char -- The simple case fold of one character.").

def $key :: arrow(array(adt(strata.types.Value, [])), [], option(array(u8))).
$key(Values) := hole(option(array(u8)), "crates/kernel/src/composite.rs:90").
note $key :: doc("rust crates/kernel/src/composite.rs:90-96 composite::key -- The key of a tuple of values, or `None` when it is longer than the key limit after folding: such a record keeps a marker row and is answered from the record.").

def $prefix_end :: arrow(array(u8), [], option(array(u8))).
$prefix_end(Prefix) := hole(option(array(u8)), "crates/kernel/src/composite.rs:127").
note $prefix_end :: doc("rust crates/kernel/src/composite.rs:127-136 composite::prefix_end -- The keys from `lower` to just past every key that starts with `prefix`: the run a prefix of the key (an equality on the leading fields, or a folded string prefix) is answered from.").

def $rank :: arrow(adt(strata.types.Value, []), [], u8).
$rank(Null()) := hole(u8, "crates/kernel/src/composite.rs:44 Null").
$rank(Bool(Value2)) := hole(u8, "crates/kernel/src/composite.rs:45 Bool").
$rank(Int(Value2)) := hole(u8, "crates/kernel/src/composite.rs:46 Int").
$rank(Str(Value2)) := hole(u8, "crates/kernel/src/composite.rs:47 Str").
$rank(Time(Value2)) := hole(u8, "crates/kernel/src/composite.rs:48 Time").
$rank(Ref(Value2)) := hole(u8, "crates/kernel/src/composite.rs:49 Ref").
$rank(List(Value2)) := hole(u8, "crates/kernel/src/composite.rs:50 List").
note $rank :: doc("rust crates/kernel/src/composite.rs:42-52 composite::rank -- The order rank of a value's kind, as `Value`'s derived order ranks its variants.").

def $signed :: arrow(i64, [], arrow(array(u8), [], array(u8))).
$signed(N, Out) := hole(array(u8), "crates/kernel/src/composite.rs:66").
note $signed :: doc("rust crates/kernel/src/composite.rs:66-68 composite::signed [rules: mut-threading]").

def $string_prefix :: arrow(array(adt(strata.types.Value, [])), [], arrow(str, [], option(array(u8)))).
$string_prefix(Leading, Prefix) := hole(option(array(u8)), "crates/kernel/src/composite.rs:140").
note $string_prefix :: doc("rust crates/kernel/src/composite.rs:140-150 composite::string_prefix -- The key prefix of a folded string prefix in a component position: the kind byte and the escaped bytes of the folded prefix, without the terminator.").

