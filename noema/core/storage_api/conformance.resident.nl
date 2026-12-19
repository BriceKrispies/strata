module strata.storage_api.conformance.resident.

def $owner :: arrow(str, [], adt(strata.types.Principal, [])).
$owner(Tenant) := hole(adt(strata.types.Principal, []), "crates/storage-api/src/conformance/resident.rs:35").
note $owner :: doc("rust crates/storage-api/src/conformance/resident.rs:35-37 conformance::resident::owner").

def $rec :: arrow(adt(strata.types.RecordId, []), [], adt(strata.types.StateNeed, [])).
$rec(Id) := hole(adt(strata.types.StateNeed, []), "crates/storage-api/src/conformance/resident.rs:261").
note $rec :: doc("rust crates/storage-api/src/conformance/resident.rs:261-266 conformance::resident::rec").

def $schema_of :: arrow(adt(strata.types.State, []), [], tuple(u64, str)).
$schema_of(State) := hole(tuple(u64, str), "crates/storage-api/src/conformance/resident.rs:88").
note $schema_of :: doc("rust crates/storage-api/src/conformance/resident.rs:88-91 conformance::resident::schema_of").

