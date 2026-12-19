module strata.storage_api.conformance.resident.

def $owner :: arrow(str, [], adt(strata.types.Principal, [])).
$owner(Tenant) := con(strata.types.Principal, [], 'User', [case(app(ref(strata.kernel.model.PrincipalId.new), prim(strAppend, [Tenant, lit(str(":owner"))])), [[Ok13] => Ok13, [_] => fail(adt(strata.types.PrincipalId, []), "principal id")])]).
note $owner :: doc("rust crates/storage-api/src/conformance/resident.rs:35-37 conformance::resident::owner").

def $rec :: arrow(adt(strata.types.RecordId, []), [], adt(strata.types.StateNeed, [])).
$rec(Id) := con(strata.types.StateNeed, [], 'Record', [case(app(ref(strata.kernel.model.ObjectTypeId.new), lit(str("note"))), [[Ok14] => Ok14, [_] => fail(adt(strata.types.ObjectTypeId, []), "object id")]), Id]).
note $rec :: doc("rust crates/storage-api/src/conformance/resident.rs:261-266 conformance::resident::rec").

def $schema_of :: arrow(adt(strata.types.State, []), [], tuple(u64, str)).
$schema_of(State) := case(State, [[_, Tst, _] => case(Tst, [[] => fail(tuple(u64, str), "the tenant exists"), [Ts] => case(Ts, [[_, _, _, _, _, Sc15, _, _, _, _, _] => case(Sc15, [[Sv16, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Sv16, [[V] => con(std.Tuple2, [u64, str], 'Mk', [V, app(ref(strata.kernel.canon.hash_of), app(ref(strata.kernel.json.types.TenantSchema), Sc15))])])])])])]).
note $schema_of :: doc("rust crates/storage-api/src/conformance/resident.rs:88-91 conformance::resident::schema_of").

