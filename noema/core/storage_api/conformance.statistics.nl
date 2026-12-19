module strata.storage_api.conformance.statistics.

def $create :: arrow(adt(strata.types.Expr, []), [], adt(strata.types.TenantOperationStep, [])).
$create(Slug) := hole(adt(strata.types.TenantOperationStep, []), "crates/storage-api/src/conformance/statistics.rs:217").
note $create :: doc("rust crates/storage-api/src/conformance/statistics.rs:217-223 conformance::statistics::create").

def $delete :: arrow(str, [], adt(strata.types.TenantOperationStep, [])).
$delete(Record) := hole(adt(strata.types.TenantOperationStep, []), "crates/storage-api/src/conformance/statistics.rs:234").
note $delete :: doc("rust crates/storage-api/src/conformance/statistics.rs:234-240 conformance::statistics::delete").

def $operation :: arrow(str, [], arrow(tuple(str, adt(strata.types.FieldType, [])), [], arrow(array(adt(strata.types.TenantOperationStep, [])), [], adt(strata.types.SchemaChange, [])))).
$operation(Id, Input, Steps) := hole(adt(strata.types.SchemaChange, []), "crates/storage-api/src/conformance/statistics.rs:196").
note $operation :: doc("rust crates/storage-api/src/conformance/statistics.rs:196-215 conformance::statistics::operation").

def $update :: arrow(str, [], arrow(str, [], arrow(i64, [], adt(strata.types.TenantOperationStep, [])))).
$update(Step, Record, Rank) := hole(adt(strata.types.TenantOperationStep, []), "crates/storage-api/src/conformance/statistics.rs:225").
note $update :: doc("rust crates/storage-api/src/conformance/statistics.rs:225-232 conformance::statistics::update").

