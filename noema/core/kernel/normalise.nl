module strata.kernel.normalise.

def $VS16 :: arrow(unit, [], char).
$VS16(Unit) := lit(char(65039)).
note $VS16 :: doc("rust crates/kernel/src/normalise.rs:18-18 normalise::VS16 [rules: const-as-unit-arrow]").

def $emoji_form :: arrow(str, [], str).
$emoji_form(Text) := hole(str, "crates/kernel/src/normalise.rs:46").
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
$text_default_emoji(C) := hole(bool, "crates/kernel/src/normalise.rs:75").
note $text_default_emoji :: doc("rust crates/kernel/src/normalise.rs:75-82 normalise::text_default_emoji -- Emoji=Yes without Emoji_Presentation: an emoji only with VS16 (or a skin tone modifier) after it.").

