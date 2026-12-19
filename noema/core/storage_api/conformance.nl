module strata.storage_api.conformance.

def $of_tenant :: arrow(array(adt(strata.storage_api.OutboxEntry, [])), [], arrow(str, [], array(adt(strata.storage_api.OutboxEntry, [])))).
$of_tenant(Entries, Tenant) := hole(array(adt(strata.storage_api.OutboxEntry, [])), "crates/storage-api/src/conformance.rs:512").
note $of_tenant :: doc("rust crates/storage-api/src/conformance.rs:512-518 conformance::of_tenant -- The outbox entries of one tenant, in the order the store returned them.").

def $session :: arrow(str, [], arrow(str, [], arrow(str, [], arrow(i64, [], adt(strata.storage_api.SessionRecord, []))))).
$session(Id, Tenant, Principal, Expires) := hole(adt(strata.storage_api.SessionRecord, []), "crates/storage-api/src/conformance.rs:167").
note $session :: doc("rust crates/storage-api/src/conformance.rs:167-182 conformance::session").

def $spec_cases :: arrow(str, [], array(str)).
$spec_cases(Spec) := hole(array(str), "crates/storage-api/src/conformance.rs:2397").
note $spec_cases :: doc("rust crates/storage-api/src/conformance.rs:2397-2416 conformance::spec_cases -- The cases of the conformance table in the text of the specification file: the first column of the table in the `cases-storage-conformance` section, in order.").

