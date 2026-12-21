module strata.kernel.normalise.

def $VS16 :: arrow(unit, [], char).
$VS16(Unit) := lit(char(65039)).
note $VS16 :: doc("rust crates/kernel/src/normalise.rs:18-18 normalise::VS16 [rules: const-as-unit-arrow]").

def $emoji_form :: arrow(str, [], str).
$emoji_form(Text) := (Cs is app(ref(std.str.chars), Text), (N is prim(arrLen(char), [Cs]), (Out is prim(arrFold(int, str), [app(app(ref(std.array.range), lit(int(0))), N), lit(str("")), fn(_, Acc, str, [], arrow(int, [], str), fn(_, I, int, [], str, (C is prim(arrGet(char), [Cs, I]), (Nx is prim(intAdd, [I, lit(int(1))]), (HasNext is prim(intLt, [Nx, N]), (SkinNext is (HasNext -> app(ref(strata.kernel.normalise.is_skin_tone), prim(arrGet(char), [Cs, Nx])) ; lit(bool(false))), (VsNext is (HasNext -> prim(charCmp(eq), [prim(arrGet(char), [Cs, Nx]), app(ref(strata.kernel.normalise.VS16), lit(unit))]) ; lit(bool(false))), (Drop is prim(boolAnd, [prim(charCmp(eq), [C, app(ref(strata.kernel.normalise.VS16), lit(unit))]), SkinNext]), (Drop -> Acc ; prim(strAppend, [prim(strAppend, [Acc, app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), app(ref(std.char.code), C)]))]), (prim(boolAnd, [app(ref(strata.kernel.normalise.text_default_emoji), C), prim(boolAnd, [prim(boolNot, [VsNext]), prim(boolNot, [SkinNext])])]) -> app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), app(ref(std.char.code), app(ref(strata.kernel.normalise.VS16), lit(unit)))])) ; lit(str("")))]))))))))))]), (IsE is app(ref(strata.kernel.model_core.tenant_rule_language.is_emoji), Out), (IsE -> Out ; Text))))).
note $emoji_form :: doc("rust crates/kernel/src/normalise.rs:46-67 normalise::emoji_form [rules: loop-as-recursion] [loops: L49 for carries out: ?; exits exhausted, continue] -- The VS16 form of a text when the text is one emoji once its text-default emoji characters take VS16; the text itself (in NFC) otherwise.").

def $is_skin_tone :: arrow(char, [], bool).
$is_skin_tone(C) := (Cp is app(ref(std.char.code), C), prim(boolAnd, [prim(intLe, [lit(int(127995)), Cp]), prim(intLe, [Cp, lit(int(127999))])])).
note $is_skin_tone :: doc("rust crates/kernel/src/normalise.rs:70-72 normalise::is_skin_tone -- Emoji_Modifier=Yes: the skin tones U+1F3FB to U+1F3FF, the only scalars with that property.").

def $normalise_fields :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])))).
$normalise_fields(Object, Fields) := case(Object, [[_, _, Fs, _, _, _, _, _, _, _, _] => prim(arrFold(adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))), [app(ref(std.map.entries, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), Fields), Fields, fn(_, Acc, map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], arrow(adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), [], map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))), fn(_, E, adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), [], map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), case(E, [[Id, V] => case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fs), Id), [[] => Acc, [Def] => case(Def, [[_, _, _, _, _, _, _, _, Nm, _] => case(Nm, [[] => Acc, [Form] => case(V, [[] => Acc, [_] => Acc, [_] => Acc, [Text] => (Stored is app(app(ref(strata.kernel.normalise.normalised), Form), Text), ( prim(strEq, [Stored, Text]) -> Acc ; app(app(app(app(ref(std.map.insert, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), cmp(adt(strata.types.FieldId, []))), Acc), Id), con(strata.types.Value, [], 'Str', [Stored])) )), [_] => Acc, [_] => Acc, [_] => Acc])])])])])))])]).
note $normalise_fields :: doc("rust crates/kernel/src/normalise.rs:30-42 normalise::normalise_fields [rules: loop-as-recursion, mut-threading] [loops: L31 for carries nothing; exits exhausted, continue] -- Stores every text value of `fields` in the form its field of `object` declares.").

def $normalised :: arrow(adt(strata.types.Normalisation, []), [], arrow(str, [], str)).
$normalised(Form, Text) := case(Form, [[] => app(ref(std.str.nfc), Text), [] => app(ref(strata.kernel.normalise.emoji_form), app(ref(std.str.nfc), Text))]).
note $normalised :: doc("rust crates/kernel/src/normalise.rs:21-27 normalise::normalised -- The stored form of a text under a normalisation.").

def $text_default_emoji :: arrow(char, [], bool).
$text_default_emoji(C) := ( app(ref(std.char.is_emoji), C) -> prim(boolNot, [app(ref(std.char.is_emoji_presentation), C)]) ; lit(bool(false)) ).
note $text_default_emoji :: doc("rust crates/kernel/src/normalise.rs:75-82 normalise::text_default_emoji -- Emoji=Yes without Emoji_Presentation: an emoji only with VS16 (or a skin tone modifier) after it. Emoji_Presentation is looked up only for an Emoji=Yes character (boolAnd evaluates both, and emoji_form asks this of every character: docs/design/noema-swap-in.md, 'Adopting Noema #29').").

