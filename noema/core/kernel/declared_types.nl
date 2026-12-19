module strata.kernel.declared_types.

type $TypeKind :: Enum() | Id() | Scalar().
derive $TypeKind :: [eq].
note $TypeKind :: doc("rust crates/kernel/src/declared_types.rs:28 declared_types::TypeKind -- The kind of a declared type (`type.kind` in the specification).").
type $DeclaredType :: DeclaredType(name: str, kind: adt(strata.kernel.declared_types.TypeKind, []), holds: arrow(str, [], bool)).
note $DeclaredType :: doc("rust crates/kernel/src/declared_types.rs:46 declared_types::DeclaredType -- One declared type a setting may name.").

def $DeclaredType.holds :: arrow(adt(strata.kernel.declared_types.DeclaredType, []), [], arrow(str, [], bool)).
$DeclaredType.holds(Self, Text) := hole(bool, "crates/kernel/src/declared_types.rs:54").
note $DeclaredType.holds :: doc("rust crates/kernel/src/declared_types.rs:54-56 declared_types::DeclaredType::holds -- Whether the text is a value of the type.").

def $TYPES :: arrow(unit, [], array(adt(strata.kernel.declared_types.DeclaredType, []))).
$TYPES(Unit) := hole(array(adt(strata.kernel.declared_types.DeclaredType, [])), "crates/kernel/src/declared_types.rs:75").
note $TYPES :: doc("rust crates/kernel/src/declared_types.rs:75-103 declared_types::TYPES [rules: const-as-unit-arrow] -- The declared types, in name order.").

def $TypeKind.as_str :: arrow(adt(strata.kernel.declared_types.TypeKind, []), [], str).
$TypeKind.as_str(Enum()) := hole(str, "crates/kernel/src/declared_types.rs:37 Enum").
$TypeKind.as_str(Id()) := hole(str, "crates/kernel/src/declared_types.rs:38 Id").
$TypeKind.as_str(Scalar()) := hole(str, "crates/kernel/src/declared_types.rs:39 Scalar").
note $TypeKind.as_str :: doc("rust crates/kernel/src/declared_types.rs:35-41 declared_types::TypeKind::as_str").

def $decodes(TT) :: arrow(str, [], bool).
$decodes(Text) := hole(bool, "crates/kernel/src/declared_types.rs:60").
note $decodes :: doc("rust crates/kernel/src/declared_types.rs:60-62 declared_types::decodes -- Whether the text decodes as the generated type `T`, with the checks its decoding makes.").

def $lookup :: arrow(str, [], option(adt(strata.kernel.declared_types.DeclaredType, []))).
$lookup(Name) := hole(option(adt(strata.kernel.declared_types.DeclaredType, [])), "crates/kernel/src/declared_types.rs:106").
note $lookup :: doc("rust crates/kernel/src/declared_types.rs:106-108 declared_types::lookup -- The declared type of a name, if the table holds it.").

def $names :: arrow(unit, [], str).
$names(Unit) := hole(str, "crates/kernel/src/declared_types.rs:111").
note $names :: doc("rust crates/kernel/src/declared_types.rs:111-117 declared_types::names -- The names the table holds, for a message.").

def $value_problem :: arrow(adt(strata.kernel.declared_types.DeclaredType, []), [], arrow(adt(strata.types.Value, []), [], option(str))).
$value_problem(Ty, Value) := hole(option(str), "crates/kernel/src/declared_types.rs:121").
note $value_problem :: doc("rust crates/kernel/src/declared_types.rs:121-136 declared_types::value_problem -- Why a value is not a value of the declared type `name`: `None` when it is, or when `name` is no declared type (the caller refuses the name).").

