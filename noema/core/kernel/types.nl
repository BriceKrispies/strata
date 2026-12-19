module strata.kernel.types.

def $FieldType.admits :: arrow(adt(strata.types.FieldType, []), [], arrow(adt(strata.types.Value, []), [], bool)).
$FieldType.admits(Self, Value) := hole(bool, "crates/kernel/src/types.rs:166").
note $FieldType.admits :: doc("rust crates/kernel/src/types.rs:166-180 types::FieldType::admits [rules: extension-trait-as-functions]").

def $FieldType.name :: arrow(adt(strata.types.FieldType, []), [], str).
$FieldType.name(Self) := hole(str, "crates/kernel/src/types.rs:182").
note $FieldType.name :: doc("rust crates/kernel/src/types.rs:182-193 types::FieldType::name [rules: extension-trait-as-functions]").

def $FieldType.ref_target :: arrow(adt(strata.types.FieldType, []), [], option(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool))).
$FieldType.ref_target(Self) := hole(option(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool)), "crates/kernel/src/types.rs:195").
note $FieldType.ref_target :: doc("rust crates/kernel/src/types.rs:195-204 types::FieldType::ref_target [rules: extension-trait-as-functions]").

def $Value.as_str :: arrow(adt(strata.types.Value, []), [], option(str)).
$Value.as_str(Self) := hole(option(str), "crates/kernel/src/types.rs:134").
note $Value.as_str :: doc("rust crates/kernel/src/types.rs:134-139 types::Value::as_str [rules: extension-trait-as-functions]").

def $Value.is_null :: arrow(adt(strata.types.Value, []), [], bool).
$Value.is_null(Self) := hole(bool, "crates/kernel/src/types.rs:130").
note $Value.is_null :: doc("rust crates/kernel/src/types.rs:130-132 types::Value::is_null [rules: extension-trait-as-functions]").

def $Value.kind :: arrow(adt(strata.types.Value, []), [], str).
$Value.kind(Self) := hole(str, "crates/kernel/src/types.rs:141").
note $Value.kind :: doc("rust crates/kernel/src/types.rs:141-151 types::Value::kind [rules: extension-trait-as-functions]").

def $owner_role :: arrow(unit, [], adt(strata.types.RoleId, [])).
$owner_role(Unit) := hole(adt(strata.types.RoleId, []), "crates/kernel/src/types.rs:115").
note $owner_role :: doc("rust crates/kernel/src/types.rs:115-117 types::owner_role -- The built-in role that may do anything inside its tenant.").

def $public_role :: arrow(unit, [], adt(strata.types.RoleId, [])).
$public_role(Unit) := hole(adt(strata.types.RoleId, []), "crates/kernel/src/types.rs:110").
note $public_role :: doc("rust crates/kernel/src/types.rs:110-112 types::public_role -- The built-in role every principal holds, including anonymous ones.").

def $refs_in :: arrow(adt(strata.types.Value, []), [], array(adt(strata.types.RecordId, []))).
$refs_in(Value) := hole(array(adt(strata.types.RecordId, [])), "crates/kernel/src/types.rs:208").
note $refs_in :: doc("rust crates/kernel/src/types.rs:208-214 types::refs_in -- The record ids a value refers to.").

