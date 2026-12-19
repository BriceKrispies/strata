module strata.storage_api.conformance.tiers.

def $DAY :: arrow(unit, [], i64).
$DAY(Unit) := lit(i64(86400000)).
note $DAY :: doc("rust crates/storage-api/src/conformance/tiers.rs:13-13 conformance::tiers::DAY [rules: const-as-unit-arrow]").

def $named :: arrow(str, [], arrow(array(tuple(str, adt(strata.types.Value, []))), [], adt(strata.types.ReadRequest, []))).
$named(QueryId, Params) := con(strata.types.ReadRequest, [], 'Named', [case(app(ref(strata.kernel.model.QueryId.new), QueryId), [[Ok5] => Ok5, [_] => fail(adt(strata.types.QueryId, []), "query id")]), prim(arrFold(adt(std.Tuple2, [str, adt(strata.types.Value, [])]), map(str, adt(strata.types.Value, []))), [Params, ref(std.map.empty, [str, adt(strata.types.Value, [])]), fn(_, Acc1, map(str, adt(strata.types.Value, [])), [], arrow(adt(std.Tuple2, [str, adt(strata.types.Value, [])]), [], map(str, adt(strata.types.Value, []))), fn(_, Pr2, adt(std.Tuple2, [str, adt(strata.types.Value, [])]), [], map(str, adt(strata.types.Value, [])), case(Pr2, [[Nm3, Vl4] => app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str)), Acc1), Nm3), Vl4)])))]), con(std.Option, [u32], 'Some', [lit(u32(200))]), con(std.Option, [adt(strata.types.PageCursor, [])], 'None', [])]).
note $named :: doc("rust crates/storage-api/src/conformance/tiers.rs:631-641 conformance::tiers::named").

def $notes :: arrow(int, [], arrow(str, [], array(adt(strata.types.Intent, [])))).
$notes(N, Tag) := app(app(ref(std.array.tabulate, [adt(strata.types.Intent, [])]), N), fn(_, Ix6, int, [], adt(strata.types.Intent, []), con(strata.types.Intent, [], 'CreateRecord', [case(app(ref(strata.kernel.model.ObjectTypeId.new), lit(str("note"))), [[Ok7] => Ok7, [_] => fail(adt(strata.types.ObjectTypeId, []), "object id")]), app(app(app(app(ref(std.map.insert, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), cmp(adt(strata.types.FieldId, []))), app(app(app(app(ref(std.map.insert, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), cmp(adt(strata.types.FieldId, []))), ref(std.map.empty, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])])), case(app(ref(strata.kernel.model.FieldId.new), lit(str("title"))), [[Ok8] => Ok8, [_] => fail(adt(strata.types.FieldId, []), "field id")])), con(strata.types.Value, [], 'Str', [prim(strAppend, [prim(strAppend, [Tag, lit(str(" "))]), prim(strOfInt, [Ix6])])]))), case(app(ref(strata.kernel.model.FieldId.new), lit(str("slug"))), [[Ok9] => Ok9, [_] => fail(adt(strata.types.FieldId, []), "field id")])), con(strata.types.Value, [], 'Str', [prim(strAppend, [prim(strAppend, [Tag, lit(str("-"))]), prim(strOfInt, [Ix6])])]))]))).
note $notes :: doc("rust crates/storage-api/src/conformance/tiers.rs:23-27 conformance::tiers::notes [rules: usize-as-int]").

def $owner :: arrow(unit, [], adt(strata.types.Principal, [])).
$owner(Unit) := con(strata.types.Principal, [], 'User', [case(app(ref(strata.kernel.model.PrincipalId.new), lit(str("alpha:owner"))), [[Ok10] => Ok10, [_] => fail(adt(strata.types.PrincipalId, []), "principal id")])]).
note $owner :: doc("rust crates/storage-api/src/conformance/tiers.rs:19-21 conformance::tiers::owner").

def $rule :: arrow(unit, [], adt(strata.types.RetentionRule, [])).
$rule(Unit) := con(strata.types.RetentionRule, [], 'RetentionRule', [lit(u32(1)), con(strata.types.RetentionStart, [], 'Field', [case(app(ref(strata.kernel.model.FieldId.new), lit(str("at"))), [[Ok11] => Ok11, [_] => fail(adt(strata.types.FieldId, []), "field id")])])]).
note $rule :: doc("rust crates/storage-api/src/conformance/tiers.rs:590-595 conformance::tiers::rule [rules: alias-expanded]").

def $writer :: arrow(unit, [], adt(strata.types.Principal, [])).
$writer(Unit) := con(strata.types.Principal, [], 'User', [case(app(ref(strata.kernel.model.PrincipalId.new), lit(str("alpha:writer1"))), [[Ok12] => Ok12, [_] => fail(adt(strata.types.PrincipalId, []), "principal id")])]).
note $writer :: doc("rust crates/storage-api/src/conformance/tiers.rs:15-17 conformance::tiers::writer").

