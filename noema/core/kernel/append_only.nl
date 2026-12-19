module strata.kernel.append_only.

def $CODE :: arrow(unit, [], str).
$CODE(Unit) := lit(str("AppendOnly")).
note $CODE :: doc("rust crates/kernel/src/append_only.rs:25-25 append_only::CODE [rules: const-as-unit-arrow] -- The code a restore refused for lack of append-only records carries.").

def $declared :: arrow(adt(strata.types.TenantSchema, []), [], set(adt(strata.types.ObjectTypeId, []))).
$declared(Schema) := case(Schema, [[_, Objects, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => prim(arrFold(adt(strata.types.ObjectTypeDef, []), set(adt(strata.types.ObjectTypeId, []))), [app(ref(std.map.values, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), Objects), ref(std.set.empty, [adt(strata.types.ObjectTypeId, [])]), fn(_, Acc, set(adt(strata.types.ObjectTypeId, [])), [], arrow(adt(strata.types.ObjectTypeDef, []), [], set(adt(strata.types.ObjectTypeId, []))), fn(_, Def, adt(strata.types.ObjectTypeDef, []), [], set(adt(strata.types.ObjectTypeId, [])), case(Def, [[Id, _, _, _, _, _, _, _, _, _, AO] => case(AO, [[] => Acc, [B] => ( B -> app(app(app(ref(std.set.insert, [adt(strata.types.ObjectTypeId, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Acc), Id) ; Acc )])]))) ])]).
note $declared :: doc("rust crates/kernel/src/append_only.rs:36-43 append_only::declared -- The object types of `schema` declared append-only.").

def $guard :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.TransitionResult, []), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])])))).
$guard(State, Intent, Transition) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/append_only.rs:55").
note $guard :: doc("rust crates/kernel/src/append_only.rs:55-92 append_only::guard [rules: loop-as-recursion] [loops: L60 for carries types: ?; exits exhausted | L69 for carries nothing; exits exhausted, return] -- Refuse a decision whose delta updates or deletes a record of an append-only type. The types are those the tenant declares before the decision and those its delta declares, so a change of schema cannot rewrite the records of a type in the commit that declares it. A record is created at version 1 and every later write raises the version, which is how an update is told from a creation.").

def $is_append_only :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], bool)).
$is_append_only(Schema, Object) := hole(bool, "crates/kernel/src/append_only.rs:28").
note $is_append_only :: doc("rust crates/kernel/src/append_only.rs:28-33 append_only::is_append_only -- Whether `object` is declared append-only in `schema`.").

def $refusal :: arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))).
$refusal(Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/append_only.rs:45").
note $refusal :: doc("rust crates/kernel/src/append_only.rs:45-47 append_only::refusal").

def $restore_refusal :: arrow(array(adt(strata.types.Record, [])), [], arrow(adt(strata.types.TenantState, []), [], option(str))).
$restore_refusal(Held, Snapshot) := hole(option(str), "crates/kernel/src/append_only.rs:98").
note $restore_refusal :: doc("rust crates/kernel/src/append_only.rs:98-124 append_only::restore_refusal [rules: iterator-as-array, loop-as-recursion] [loops: L102 for carries nothing; exits exhausted, return] -- Why a snapshot may not be restored over the records a tenant holds: a record of an append-only type that the snapshot lacks, or holds at another version. `held` are the records of the append-only types now, `snapshot` the records of the state that would be restored. The text begins with [`CODE`].").

