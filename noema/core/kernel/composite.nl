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
$escaped(Bytes, Out) := (Folded is prim(arrFold(u8, array(u8)), [Bytes, Out, fn(_, Acc, array(u8), [], arrow(u8, [], array(u8)), fn(_, B, u8, [], array(u8), ( prim(iCmp(eq, u8), [B, lit(u8(0))]) -> prim(arrPush(u8), [prim(arrPush(u8), [Acc, B]), lit(u8(255))]) ; prim(arrPush(u8), [Acc, B]) )))]), prim(arrPush(u8), [prim(arrPush(u8), [Folded, lit(u8(0))]), lit(u8(1))])).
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
$prefix_end(Prefix) := (Folded is prim(arrFold(u8, adt(std.Tuple2, [array(u8), array(u8)])), [Prefix, con(std.Tuple2, [array(u8), array(u8)], 'Mk', [prim(arrEmpty(u8), []), prim(arrEmpty(u8), [])]), fn(_, St, adt(std.Tuple2, [array(u8), array(u8)]), [], arrow(u8, [], adt(std.Tuple2, [array(u8), array(u8)])), fn(_, B, u8, [], adt(std.Tuple2, [array(u8), array(u8)]), case(St, [[All, Tr] => (All2 is prim(arrPush(u8), [All, B]), ( prim(iCmp(lt, u8), [B, lit(u8(255))]) -> con(std.Tuple2, [array(u8), array(u8)], 'Mk', [All2, All2]) ; con(std.Tuple2, [array(u8), array(u8)], 'Mk', [All2, Tr]) ))])))]), case(Folded, [[_, Trim] => ( prim(intEq, [prim(arrLen(u8), [Trim]), lit(int(0))]) -> con(std.Option, [array(u8)], 'None', []) ; (Cut is prim(intSub, [prim(arrLen(u8), [Trim]), lit(int(1))]), (Last is prim(arrGet(u8), [Trim, Cut]), con(std.Option, [array(u8)], 'Some', [prim(arrPush(u8), [prim(arrSlice(u8), [Trim, lit(int(0)), Cut]), prim(iBin(add, u8), [Last, lit(u8(1))])])]))) )])).
note $prefix_end :: doc("rust crates/kernel/src/composite.rs:127-136 composite::prefix_end -- The keys from `lower` to just past every key that starts with `prefix`: the run a prefix of the key (an equality on the leading fields, or a folded string prefix) is answered from.").

def $rank :: arrow(adt(strata.types.Value, []), [], u8).
$rank(Null()) := lit(u8(0)).
$rank(Bool(Value2)) := lit(u8(1)).
$rank(Int(Value2)) := lit(u8(2)).
$rank(Str(Value2)) := lit(u8(3)).
$rank(Time(Value2)) := lit(u8(4)).
$rank(Ref(Value2)) := lit(u8(5)).
$rank(List(Value2)) := lit(u8(6)).
note $rank :: doc("rust crates/kernel/src/composite.rs:42-52 composite::rank -- The order rank of a value's kind, as `Value`'s derived order ranks its variants.").

def $signed :: arrow(i64, [], arrow(array(u8), [], array(u8))).
$signed(N, Out) := (X is prim(iBin(xor, u64), [prim(iConv(i64, u64), [N]), prim(iOfInt(u64), [lit(int(9223372036854775808))])]), P1 is prim(arrPush(u8), [Out, prim(iConv(u64, u8), [prim(iBin(shr, u64), [X, prim(iOfInt(u64), [lit(int(56))])])])]), P2 is prim(arrPush(u8), [P1, prim(iConv(u64, u8), [prim(iBin(shr, u64), [X, prim(iOfInt(u64), [lit(int(48))])])])]), P3 is prim(arrPush(u8), [P2, prim(iConv(u64, u8), [prim(iBin(shr, u64), [X, prim(iOfInt(u64), [lit(int(40))])])])]), P4 is prim(arrPush(u8), [P3, prim(iConv(u64, u8), [prim(iBin(shr, u64), [X, prim(iOfInt(u64), [lit(int(32))])])])]), P5 is prim(arrPush(u8), [P4, prim(iConv(u64, u8), [prim(iBin(shr, u64), [X, prim(iOfInt(u64), [lit(int(24))])])])]), P6 is prim(arrPush(u8), [P5, prim(iConv(u64, u8), [prim(iBin(shr, u64), [X, prim(iOfInt(u64), [lit(int(16))])])])]), P7 is prim(arrPush(u8), [P6, prim(iConv(u64, u8), [prim(iBin(shr, u64), [X, prim(iOfInt(u64), [lit(int(8))])])])]), P8 is prim(arrPush(u8), [P7, prim(iConv(u64, u8), [prim(iBin(shr, u64), [X, prim(iOfInt(u64), [lit(int(0))])])])]), P8).
note $signed :: doc("rust crates/kernel/src/composite.rs:66-68 composite::signed [rules: mut-threading]").

def $string_prefix :: arrow(array(adt(strata.types.Value, [])), [], arrow(str, [], option(array(u8)))).
$string_prefix(Leading, Prefix) := hole(option(array(u8)), "crates/kernel/src/composite.rs:140").
note $string_prefix :: doc("rust crates/kernel/src/composite.rs:140-150 composite::string_prefix -- The key prefix of a folded string prefix in a component position: the kind byte and the escaped bytes of the folded prefix, without the terminator.").

