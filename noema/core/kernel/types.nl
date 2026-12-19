module strata.kernel.types.

type $ValueExt :: ValueExt(is_null: arrow(unit, [], bool), as_str: arrow(unit, [], option(str)), kind: arrow(unit, [], str)).
note $ValueExt :: doc("rust crates/kernel/src/types.rs:120 types::ValueExt -- What the kernel asks of a [`Value`].").
type $FieldTypeExt :: FieldTypeExt(admits: arrow(adt(strata.types.Value, []), [], bool), name: arrow(unit, [], str), ref_target: arrow(unit, [], option(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool)))).
note $FieldTypeExt :: doc("rust crates/kernel/src/types.rs:155 types::FieldTypeExt -- What the kernel asks of a [`FieldType`].").

def $FieldType.admits :: arrow(adt(strata.types.FieldType, []), [], arrow(adt(strata.types.Value, []), [], bool)).
$FieldType.admits(Self, Value) := case(Self, [[] => case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]), [] => case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]), [] => case(Value, [[] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]), [] => case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false))]), [_, _] => case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false))]), [Inner] => case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [Items] => app(app(ref(std.array.all, [adt(strata.types.Value, [])]), app(ref(strata.kernel.types.FieldType.admits), Inner)), Items)]), [_, _, _] => case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]), [] => case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))])]).
note $FieldType.admits :: doc("rust crates/kernel/src/types.rs:166-180 types::FieldType::admits [rules: dyn-trait-as-record]").

def $FieldType.name :: arrow(adt(strata.types.FieldType, []), [], str).
$FieldType.name(Self) := case(Self, [[] => lit(str("string")), [] => lit(str("int")), [] => lit(str("bool")), [] => lit(str("timestamp")), [Target, _] => prim(strAppend, [prim(strAppend, [lit(str("reference<")), case(Target, [[Name] => Name])]), lit(str(">"))]), [Inner] => prim(strAppend, [prim(strAppend, [lit(str("list<")), app(ref(strata.kernel.types.FieldType.name), Inner)]), lit(str(">"))]), [_, _, _] => lit(str("file")), [] => lit(str("language"))]).
note $FieldType.name :: doc("rust crates/kernel/src/types.rs:182-193 types::FieldType::name [rules: dyn-trait-as-record]").

def $FieldType.ref_target :: arrow(adt(strata.types.FieldType, []), [], option(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool))).
$FieldType.ref_target(Str()) := con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []).
$FieldType.ref_target(Int()) := con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []).
$FieldType.ref_target(Bool()) := con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []).
$FieldType.ref_target(Time()) := con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []).
$FieldType.ref_target(Ref(Target, OnDelete)) := con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'Some', [con(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool], 'Mk', [Target, OnDelete, lit(bool(false))])]).
$FieldType.ref_target(List(Value)) := case(Value, [[] => con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []), [] => con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []), [] => con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []), [] => con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []), [T, D] => con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'Some', [con(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool], 'Mk', [T, D, lit(bool(true))])]), [_] => con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []), [_, _, _] => con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []), [] => con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', [])]).
$FieldType.ref_target(File(MediaTypes, MaxBytes, Renditions)) := con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []).
$FieldType.ref_target(Language()) := con(std.Option, [adt(std.Tuple3, [adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool])], 'None', []).
note $FieldType.ref_target :: doc("rust crates/kernel/src/types.rs:195-204 types::FieldType::ref_target [rules: dyn-trait-as-record]").

def $Value.as_str :: arrow(adt(strata.types.Value, []), [], option(str)).
$Value.as_str(Null()) := con(std.Option, [str], 'None', []).
$Value.as_str(Bool(Value)) := con(std.Option, [str], 'None', []).
$Value.as_str(Int(Value)) := con(std.Option, [str], 'None', []).
$Value.as_str(Str(Value)) := con(std.Option, [str], 'Some', [Value]).
$Value.as_str(Time(Value)) := con(std.Option, [str], 'None', []).
$Value.as_str(Ref(Value)) := con(std.Option, [str], 'None', []).
$Value.as_str(List(Value)) := con(std.Option, [str], 'None', []).
note $Value.as_str :: doc("rust crates/kernel/src/types.rs:134-139 types::Value::as_str [rules: dyn-trait-as-record]").

def $Value.is_null :: arrow(adt(strata.types.Value, []), [], bool).
$Value.is_null(Self) := case(Self, [[] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]).
note $Value.is_null :: doc("rust crates/kernel/src/types.rs:130-132 types::Value::is_null [rules: dyn-trait-as-record]").

def $Value.kind :: arrow(adt(strata.types.Value, []), [], str).
$Value.kind(Null()) := lit(str("null")).
$Value.kind(Bool(Value)) := lit(str("bool")).
$Value.kind(Int(Value)) := lit(str("int")).
$Value.kind(Str(Value)) := lit(str("string")).
$Value.kind(Time(Value)) := lit(str("timestamp")).
$Value.kind(Ref(Value)) := lit(str("reference")).
$Value.kind(List(Value)) := lit(str("list")).
note $Value.kind :: doc("rust crates/kernel/src/types.rs:141-151 types::Value::kind [rules: dyn-trait-as-record]").

def $owner_role :: arrow(unit, [], adt(strata.types.RoleId, [])).
$owner_role(Unit) := con(strata.types.RoleId, [], 'RoleId', [lit(str("owner"))]).
note $owner_role :: doc("rust crates/kernel/src/types.rs:115-117 types::owner_role -- The built-in role that may do anything inside its tenant.").

def $public_role :: arrow(unit, [], adt(strata.types.RoleId, [])).
$public_role(Unit) := con(strata.types.RoleId, [], 'RoleId', [lit(str("public"))]).
note $public_role :: doc("rust crates/kernel/src/types.rs:110-112 types::public_role -- The built-in role every principal holds, including anonymous ones.").

def $refs_in :: arrow(adt(strata.types.Value, []), [], array(adt(strata.types.RecordId, []))).
$refs_in(Value) := case(Value, [[] => prim(arrEmpty(adt(strata.types.RecordId, [])), []), [_] => prim(arrEmpty(adt(strata.types.RecordId, [])), []), [_] => prim(arrEmpty(adt(strata.types.RecordId, [])), []), [_] => prim(arrEmpty(adt(strata.types.RecordId, [])), []), [_] => prim(arrEmpty(adt(strata.types.RecordId, [])), []), [Id] => prim(arrPush(adt(strata.types.RecordId, [])), [prim(arrEmpty(adt(strata.types.RecordId, [])), []), Id]), [Items] => prim(arrFold(adt(strata.types.Value, []), array(adt(strata.types.RecordId, []))), [Items, prim(arrEmpty(adt(strata.types.RecordId, [])), []), fn(_, Acc, array(adt(strata.types.RecordId, [])), [], arrow(adt(strata.types.Value, []), [], array(adt(strata.types.RecordId, []))), fn(_, Item, adt(strata.types.Value, []), [], array(adt(strata.types.RecordId, [])), app(app(ref(std.array.concat, [adt(strata.types.RecordId, [])]), Acc), app(ref(strata.kernel.types.refs_in), Item))))])]).
note $refs_in :: doc("rust crates/kernel/src/types.rs:208-214 types::refs_in -- The record ids a value refers to.").

def $Value.as_value_ext :: arrow(adt(strata.types.Value, []), [], adt(strata.kernel.types.ValueExt, [])).
$Value.as_value_ext(S) := con(strata.kernel.types.ValueExt, [], 'ValueExt', [fn(_, U, unit, [], bool, app(ref(strata.kernel.types.Value.is_null), S)), fn(_, U, unit, [], option(str), app(ref(strata.kernel.types.Value.as_str), S)), fn(_, U, unit, [], str, app(ref(strata.kernel.types.Value.kind), S))]).
note $Value.as_value_ext :: doc("rule dyn-trait-as-record: the impl of strata.kernel.types.ValueExt for Value as the record of its methods").

def $FieldType.as_field_type_ext :: arrow(adt(strata.types.FieldType, []), [], adt(strata.kernel.types.FieldTypeExt, [])).
$FieldType.as_field_type_ext(S) := con(strata.kernel.types.FieldTypeExt, [], 'FieldTypeExt', [app(ref(strata.kernel.types.FieldType.admits), S), fn(_, U, unit, [], str, app(ref(strata.kernel.types.FieldType.name), S)), fn(_, U, unit, [], option(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool)), app(ref(strata.kernel.types.FieldType.ref_target), S))]).
note $FieldType.as_field_type_ext :: doc("rule dyn-trait-as-record: the impl of strata.kernel.types.FieldTypeExt for FieldType as the record of its methods").

