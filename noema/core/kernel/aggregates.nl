module strata.kernel.aggregates.

type $Row :: Row(id: adt(strata.types.RecordId, []), keys: array(array(tuple(u8, adt(strata.types.Value, [])))), value: option(adt(strata.types.Value, []))).
note $Row :: doc("rust crates/kernel/src/aggregates.rs:156 aggregates::Row -- What one selected record contributes to an aggregate.").

def $GROUP_BOUND_EXCEEDED :: arrow(unit, [], str).
$GROUP_BOUND_EXCEEDED(Unit) := lit(str("group-bound-exceeded")).
note $GROUP_BOUND_EXCEEDED :: doc("rust crates/kernel/src/aggregates.rs:55-55 aggregates::GROUP_BOUND_EXCEEDED [rules: const-as-unit-arrow] -- The rule a refusal names when an aggregate has more groups than the maximum (AGG-2323).").

def $SCAN_BOUND_EXCEEDED :: arrow(unit, [], str).
$SCAN_BOUND_EXCEEDED(Unit) := lit(str("scan-bound-exceeded")).
note $SCAN_BOUND_EXCEEDED :: doc("rust crates/kernel/src/aggregates.rs:51-51 aggregates::SCAN_BOUND_EXCEEDED [rules: const-as-unit-arrow] -- The rule a refusal names when an aggregate would examine more records than its bound (AGG-020).").

def $SUM_OVERFLOW :: arrow(unit, [], str).
$SUM_OVERFLOW(Unit) := lit(str("sum-overflow")).
note $SUM_OVERFLOW :: doc("rust crates/kernel/src/aggregates.rs:53-53 aggregates::SUM_OVERFLOW [rules: const-as-unit-arrow] -- The rule a refusal names when a sum does not fit the type of its field (AGG-022).").

def $aggregates_of :: arrow(adt(strata.types.QueryDef, []), [], array(adt(strata.types.AggregateDef, []))).
$aggregates_of(Def) := case(Def, [[_, _, _, _, _, _, Aggs, _, _] => case(Aggs, [[] => prim(arrEmpty(adt(strata.types.AggregateDef, [])), []), [Found] => Found])]).
note $aggregates_of :: doc("rust crates/kernel/src/aggregates.rs:58-60 aggregates::aggregates_of -- The aggregates a query declares; none for a query stored before aggregates.").

def $declared_of :: arrow(adt(strata.types.QueryDef, []), [], array(adt(strata.types.FieldId, []))).
$declared_of(Def) := case(Def, [[_, _, _, _, _, _, _, Fields, _] => case(Fields, [[] => prim(arrEmpty(adt(strata.types.FieldId, [])), []), [Found] => Found])]).
note $declared_of :: doc("rust crates/kernel/src/aggregates.rs:63-65 aggregates::declared_of -- The fields a query declares that a request filter or an aggregate may name.").

def $dependencies :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.types.AggregateId, []), [], option(set(adt(strata.types.ObjectTypeId, [])))))).
$dependencies(Schema, Query, Aggregate) := Hit is app(app(app(ref(std.map.get, [adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])]), cmp(adt(strata.types.QueryId, []))), case(Schema, [[_, _, _, _, _, _, _, _, Qs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => Qs])), Query), case(Hit, [[] => con(std.Option, [set(adt(strata.types.ObjectTypeId, []))], 'None', []), [Def] => (Pick is prim(arrFold(adt(strata.types.AggregateDef, []), option(adt(strata.types.AggregateDef, []))), [app(ref(strata.kernel.aggregates.aggregates_of), Def), con(std.Option, [adt(strata.types.AggregateDef, [])], 'None', []), fn(_, Ac, option(adt(strata.types.AggregateDef, [])), [], arrow(adt(strata.types.AggregateDef, []), [], option(adt(strata.types.AggregateDef, []))), fn(_, Ag, adt(strata.types.AggregateDef, []), [], option(adt(strata.types.AggregateDef, [])), case(Ac, [[] => case(Ag, [[Id, _, _, _, _, _, _, _, _, _] => (app(app(eq(adt(strata.types.AggregateId, [])), Id), Aggregate) -> con(std.Option, [adt(strata.types.AggregateDef, [])], 'Some', [Ag]) ; con(std.Option, [adt(strata.types.AggregateDef, [])], 'None', []))]), [Found0] => Ac])))]), case(Pick, [[] => con(std.Option, [set(adt(strata.types.ObjectTypeId, []))], 'None', []), [Agg] => con(std.Option, [set(adt(strata.types.ObjectTypeId, []))], 'Some', [app(app(app(ref(strata.kernel.aggregates.depends_on), Schema), Def), Agg)])]))]).
note $dependencies :: doc("rust crates/kernel/src/aggregates.rs:354-362 aggregates::dependencies -- The object types the aggregate `aggregate` of the query `query` depends on under `schema` (AGG-042), or `None` when the query or the aggregate does not exist. A stored result is keyed by the revision of each of them (D-5064), so this is asked before the result is computed; it is the set that a result of the same aggregate names in `depends_on`.").

def $depends_on :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.types.AggregateDef, []), [], set(adt(strata.types.ObjectTypeId, []))))).
$depends_on(Schema, Def, Agg) := hole(set(adt(strata.types.ObjectTypeId, [])), "crates/kernel/src/aggregates.rs:305").
note $depends_on :: doc("rust crates/kernel/src/aggregates.rs:305-348 aggregates::depends_on [rules: loop-as-recursion] [loops: L324 for carries nothing; exits exhausted | L342 for carries nothing; exits exhausted] -- The object types an aggregate depends on (AGG-042): the object type of its query, and every object type that something the result is made of follows a reference into. That is the query filter, the Read policies of the object type (the ones that name Read on it or on every object type, so a change to a record that a policy follows changes who may be counted) and the read rules of the fields the aggregate can name: the one it reads, the one it groups by and every field its query declares. The set depends on neither the reader nor the request.").

def $finish :: arrow(adt(strata.types.AggregateDef, []), [], arrow(array(adt(strata.kernel.aggregates.Row, [])), [], adt(strata.types.Result, [tuple(option(adt(strata.types.Value, [])), array(adt(strata.types.ValueMap, []))), adt(strata.types.DomainError, [])]))).
$finish(Agg, Rows) := hole(adt(strata.types.Result, [tuple(option(adt(strata.types.Value, [])), array(adt(strata.types.ValueMap, []))), adt(strata.types.DomainError, [])]), "crates/kernel/src/aggregates.rs:166").
note $finish :: doc("rust crates/kernel/src/aggregates.rs:166-252 aggregates::finish [rules: loop-as-recursion] [loops: L176 for carries total: i128; exits exhausted, ? | L201 for carries total: i128, count: i128; exits exhausted] -- The value of one group: the count, sum, minimum or maximum, and for a top list the rows.").

def $group_value :: arrow(array(tuple(u8, adt(strata.types.Value, []))), [], arrow(int, [], option(adt(strata.types.Value, [])))).
$group_value(Key, At) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/aggregates.rs:149").
note $group_value :: doc("rust crates/kernel/src/aggregates.rs:149-153 aggregates::group_value [rules: usize-as-int] -- The value of the group field at `at` in a group key, `None` when the records of the group have none there.").

def $groupable :: arrow(adt(strata.types.FieldType, []), [], bool).
$groupable(Ty) := case(Ty, [[] => lit(bool(true)), [] => lit(bool(true)), [] => lit(bool(true)), [] => lit(bool(true)), [_, _] => lit(bool(true)), [_] => lit(bool(false)), [_, _, _] => lit(bool(false)), [] => lit(bool(true))]).
note $groupable :: doc("rust crates/kernel/src/aggregates.rs:676-686 aggregates::groupable -- The type of a field is one a group can be made of: a single scalar value.").

def $matches :: arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.Value, []), [], bool)).
$matches(Have, Want) := WantList is case(Want, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true))]), ( WantList -> app(app(eq(adt(strata.types.Value, [])), Have), Want) ; case(Have, [[] => app(app(eq(adt(strata.types.Value, [])), Have), Want), [_] => app(app(eq(adt(strata.types.Value, [])), Have), Want), [_] => app(app(eq(adt(strata.types.Value, [])), Have), Want), [_] => app(app(eq(adt(strata.types.Value, [])), Have), Want), [_] => app(app(eq(adt(strata.types.Value, [])), Have), Want), [_] => app(app(eq(adt(strata.types.Value, [])), Have), Want), [Items] => app(app(ref(std.array.any, [adt(strata.types.Value, [])]), app(eq(adt(strata.types.Value, [])), Want)), Items)]) ).
note $matches :: doc("rust crates/kernel/src/aggregates.rs:123-128 aggregates::matches -- Whether a record's value matches a request filter value: equal, or, for a list field, holding it (the lookup by field of the storage contract).").

def $named_field :: arrow(array(str), [], arrow(str, [], arrow(array(adt(strata.types.FieldId, [])), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(str, [], arrow(adt(strata.types.FieldId, []), [], arrow(arrow(adt(strata.types.FieldType, []), [], bool), [], array(str)))))))).
$named_field(Problems, At, Declared, Object, What, Field, Admits) := hole(array(str), "crates/kernel/src/aggregates.rs:690").
note $named_field :: doc("rust crates/kernel/src/aggregates.rs:690-710 aggregates::named_field [rules: mut-threading] -- A field an aggregate names exists, is declared by the query, and has a type the aggregate admits.").

def $needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.AggregateRequest, []), [], array(adt(strata.types.StateNeed, [])))).
$needs(Schema, Request) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/aggregates.rs:70").
note $needs :: doc("rust crates/kernel/src/aggregates.rs:70-99 aggregates::needs -- The state an aggregate is expected to need: the records the record index holds for the values its filter names (AGG-2326), or else one window of the object type of the query, the same window a scan of a named query loads. A request the kernel will refuse needs nothing.").

def $orderable :: arrow(adt(strata.types.FieldType, []), [], bool).
$orderable(Ty) := case(Ty, [[] => lit(bool(true)), [] => lit(bool(true)), [] => lit(bool(false)), [] => lit(bool(true)), [_, _] => lit(bool(false)), [_] => lit(bool(false)), [_, _, _] => lit(bool(false)), [] => lit(bool(false))]).
note $orderable :: doc("rust crates/kernel/src/aggregates.rs:671-673 aggregates::orderable -- The type of a field is one a minimum, a maximum or a top list can order.").

def $plain :: arrow(adt(strata.types.Value, []), [], adt(strata.types.Json, [])).
$plain(Value) := case(Value, [[] => con(strata.types.Json, [], 'JNull', []), [B] => con(strata.types.Json, [], 'JBool', [B]), [I] => con(strata.types.Json, [], 'JNum', [prim(strOfInt, [prim(iToInt(i64), [I])])]), [S] => con(strata.types.Json, [], 'JStr', [S]), [Tm] => con(strata.types.Json, [], 'JNum', [prim(strOfInt, [prim(iToInt(i64), [Tm])])]), [Id] => case(Id, [[R] => con(strata.types.Json, [], 'JNum', [prim(strOfInt, [prim(u64ToInt, [R])])])]), [Items] => con(strata.types.Json, [], 'JList', [prim(arrMap(adt(strata.types.Value, []), adt(strata.types.Json, [])), [Items, ref(strata.kernel.aggregates.plain)])])]).
note $plain :: doc("rust crates/kernel/src/aggregates.rs:131-141 aggregates::plain -- The value as plain JSON, for the rows of a top list.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/aggregates.rs:716").
note $problems :: doc("rust crates/kernel/src/aggregates.rs:716-867 aggregates::problems [rules: loop-as-recursion, mut-threading] [loops: L717 for carries problems: array(str); exits exhausted, continue | L729 for (nested 1) carries problems: array(str), seen: ?; exits exhausted | L745 for (nested 1) carries ids: ?, problems: array(str); exits exhausted | L844 for carries problems: array(str); exits exhausted | L845 for (nested 1) carries problems: array(str); exits exhausted, continue] -- What is wrong with the aggregates and declared fields of the queries of a schema, and with the view sections that name an aggregate, added to `problems`. Run by `TenantSchemaExt::problems`, so each is a refusal of the change that makes it (AGG-002, AGG-023, AGG-2320 to AGG-2322).").

def $refusal :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, [])))).
$refusal(Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/aggregates.rs:101").
note $refusal :: doc("rust crates/kernel/src/aggregates.rs:101-103 aggregates::refusal").

def $roll_up :: arrow(adt(strata.types.AggregateDef, []), [], bool).
$roll_up(Agg) := case(Agg, [[_, _, _, _, _, _, _, _, _, M] => case(M, [[] => lit(bool(false)), [D] => case(D, [[_, Fo] => case(Fo, [[] => lit(bool(false)), [_] => lit(bool(true))])])])]).
note $roll_up :: doc("rust crates/kernel/src/aggregates.rs:666-668 aggregates::roll_up -- A maintained summary grouped by a list of references, one group per parent (SCL-027).").

def $row_lookup_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(tuple(adt(strata.types.QueryId, []), adt(strata.types.AggregateId, []), str, option(map(str, adt(strata.types.ArgSource, [])))), [], arrow(bool, [], arrow(array(str), [], array(str))))))).
$row_lookup_problems(Schema, At, SectionObject, Lookup, Mark, Problems) := hole(array(str), "crates/kernel/src/aggregates.rs:887").
note $row_lookup_problems :: doc("rust crates/kernel/src/aggregates.rs:887-953 aggregates::row_lookup_problems [rules: loop-as-recursion, mut-threading] [loops: L910 for carries problems: array(str); exits exhausted] -- What is wrong with a row mark or a row join of a view section (WG-5599), added to `problems`. The query must declare the aggregate and the list parameter `key` the section's row ids are given in; the aggregate groups by a reference field of the query's object that points at the section's object (the row), and a mark counts, grouped by that field alone, while a join groups by a second field as well. Each argument is a parameter of the query and not another section's attribute, which a row lookup does not read.").

def $run :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.AggregateRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])])))).
$run(State, Request, Ctx) := hole(adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/aggregates.rs:372").
note $run :: doc("rust crates/kernel/src/aggregates.rs:372-663 aggregates::run [rules: loop-as-recursion] [loops: L424 for carries nothing; exits exhausted, return | L445 for carries types: ?, rules: array(tuple(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))); exits exhausted, ? | L464 for carries found: ?; exits exhausted, ? | L508 for carries selected: array(adt(strata.types.Record, [])); exits exhausted, ?, continue, return | L555 for (nested 1) carries shown_all: bool; exits exhausted, break, return | L626 for carries keyed: map(array(tuple(u8, adt(strata.types.Value, []))), array(adt(strata.kernel.aggregates.Row, []))); exits exhausted | L627 for (nested 1) carries keyed: map(array(tuple(u8, adt(strata.types.Value, []))), array(adt(strata.kernel.aggregates.Row, []))); exits exhausted | L631 for carries groups: ?; exits exhausted, ?] -- Run one aggregate of a named query for the principal of `ctx`. Refused with `UnknownQuery` when the query or the aggregate does not exist (AGG-003) and `InvalidIntent` when the request names a parameter the query lacks or filters on a field the query does not declare (AGG-004), and with `LimitExceeded` carrying the rule [`SCAN_BOUND_EXCEEDED`], [`SUM_OVERFLOW`] or [`GROUP_BOUND_EXCEEDED`]; no result, whole or in part, comes with a refusal (AGG-021). `InsufficientState` names a record the snapshot lacks, as for every read.").

def $section_aggregate :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.types.AggregateId, []), [], option(adt(strata.types.AggregateDef, []))))).
$section_aggregate(Schema, Query, Aggregate) := hole(option(adt(strata.types.AggregateDef, [])), "crates/kernel/src/aggregates.rs:870").
note $section_aggregate :: doc("rust crates/kernel/src/aggregates.rs:870-879 aggregates::section_aggregate -- The aggregate a view section names, when its query declares it.").

def $value_in :: arrow(adt(strata.types.Record, []), [], arrow(option(adt(strata.types.FieldId, [])), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), [], option(adt(strata.types.Value, []))))).
$value_in(Record, Field, Types) := case(Field, [[] => con(std.Option, [adt(strata.types.Value, [])], 'None', []), [F] => (V is app(app(ref(strata.kernel.state.Record.get), Record), F), ( app(ref(strata.kernel.types.Value.is_null), V) -> con(std.Option, [adt(strata.types.Value, [])], 'None', []) ; case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])]), cmp(adt(strata.types.FieldId, []))), Types), F), [[] => con(std.Option, [adt(strata.types.Value, [])], 'None', []), [Ty] => ( app(app(ref(strata.kernel.types.FieldType.admits), Ty), V) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [V]) ; con(std.Option, [adt(strata.types.Value, [])], 'None', []) )]) ))]).
note $value_in :: doc("rust crates/kernel/src/aggregates.rs:108-119 aggregates::value_in -- The value a record has in a field, or `None` when it has none or one the declared type of the field does not admit (a grandfathered value of the wrong type is left out, as a filter leaves out a record it cannot be evaluated on).").

