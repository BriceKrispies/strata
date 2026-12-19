module strata.substrate.proposal.

def $existing_field :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], adt(strata.types.Result, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldDef, [])), str]))).
$existing_field(Schema, Path) := hole(adt(strata.types.Result, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldDef, [])), str]), "crates/substrate/src/proposal.rs:38").
note $existing_field :: doc("rust crates/substrate/src/proposal.rs:38-46 proposal::existing_field").

def $field_type :: arrow(str, [], adt(strata.types.Result, [adt(strata.types.FieldType, []), str])).
$field_type(Text) := hole(adt(strata.types.Result, [adt(strata.types.FieldType, []), str]), "crates/substrate/src/proposal.rs:48").
note $field_type :: doc("rust crates/substrate/src/proposal.rs:48-60 proposal::field_type").

def $parse :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], adt(strata.types.Result, [array(adt(strata.types.SchemaChange, [])), str]))).
$parse(Schema, Text) := hole(adt(strata.types.Result, [array(adt(strata.types.SchemaChange, [])), str]), "crates/substrate/src/proposal.rs:154").
note $parse :: doc("rust crates/substrate/src/proposal.rs:154-173 proposal::parse [rules: loop-as-recursion] [loops: L156 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted, ?, continue] -- Parse a proposal. Blank lines and lines starting with `#` are ignored. The error names the line it is about.").

def $parse_line :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.SchemaChange, []), str]))).
$parse_line(Schema, Line) := hole(adt(strata.types.Result, [adt(strata.types.SchemaChange, []), str]), "crates/substrate/src/proposal.rs:62").
note $parse_line :: doc("rust crates/substrate/src/proposal.rs:62-150 proposal::parse_line").

def $target :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], adt(strata.types.Result, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, []), str), str]))).
$target(Schema, Path) := hole(adt(strata.types.Result, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, []), str), str]), "crates/substrate/src/proposal.rs:23").
note $target :: doc("rust crates/substrate/src/proposal.rs:23-36 proposal::target").

