module strata.storage_api.conformance.concurrency.

def $new_person :: arrow(str, [], adt(strata.types.Intent, [])).
$new_person(Name) := con(strata.types.Intent, [], 'CreateRecord', [case(app(ref(strata.kernel.model.ObjectTypeId.new), lit(str("person"))), [[Ok55] => Ok55, [_] => fail(adt(strata.types.ObjectTypeId, []), "object id")]), app(app(app(app(ref(std.map.insert, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), cmp(adt(strata.types.FieldId, []))), ref(std.map.empty, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])])), case(app(ref(strata.kernel.model.FieldId.new), lit(str("name"))), [[Ok56] => Ok56, [_] => fail(adt(strata.types.FieldId, []), "field id")])), con(strata.types.Value, [], 'Str', [Name]))]).
note $new_person :: doc("rust crates/storage-api/src/conformance/concurrency.rs:13-18 conformance::concurrency::new_person").

