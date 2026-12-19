module strata.kernel.capabilities.

def $NAMESPACE_SEPARATOR :: arrow(unit, [], str).
$NAMESPACE_SEPARATOR(Unit) := lit(str("__")).
note $NAMESPACE_SEPARATOR :: doc("rust crates/kernel/src/capabilities.rs:25-25 capabilities::NAMESPACE_SEPARATOR [rules: const-as-unit-arrow] -- What separates the namespace of a product from the name of its entity (D-6582).").

def $apply_define :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.CapabilityDef, []), [], tuple(str, adt(strata.types.TenantSchema, [])))).
$apply_define(Schema, Def) := case(Schema, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] => case(Def, [[Id, _, _] => (Map0 is case(Caps, [[] => ref(std.map.empty, [adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, [])]), [M] => M]), Map1 is app(app(app(app(ref(std.map.insert, [adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, [])]), cmp(adt(strata.types.CapabilityName, []))), Map0), Id), Def), Name is case(Id, [[V] => V]), con(std.Tuple2, [str, adt(strata.types.TenantSchema, [])], 'Mk', [prim(strAppend, [lit(str("define capability ")), Name]), con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, con(std.Option, [map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))], 'Some', [Map1]), Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps])]))])]).
note $apply_define :: doc("rust crates/kernel/src/capabilities.rs:114-120 capabilities::apply_define [rules: mut-threading] -- Define or replace a declared capability in a working copy of a schema.").

def $apply_remove :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.CapabilityName, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply_remove(Schema, Id) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/capabilities.rs:125").
note $apply_remove :: doc("rust crates/kernel/src/capabilities.rs:125-134 capabilities::apply_remove [rules: mut-threading] -- Remove a declared capability from a working copy of a schema. Removing one that is not declared is refused. A table left empty is dropped, so a schema that declares nothing holds no table, as the genesis schema does.").

def $declaration_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$declaration_problems(Schema, Problems) := hole(array(str), "crates/kernel/src/capabilities.rs:72").
note $declaration_problems :: doc("rust crates/kernel/src/capabilities.rs:72-97 capabilities::declaration_problems [rules: loop-as-recursion, mut-threading] [loops: L83 for carries problems: array(str); exits exhausted] -- The problems of the capabilities a schema declares (D-6590): at most the stated number; the id is a name of the product form, a namespace and a name of lower-case letters, digits and underscores, each starting with a letter; the key of the table is the id; a capability has a name.").

def $grant_problem :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.RoleId, []), [], arrow(str, [], option(str)))).
$grant_problem(Schema, Role, Name) := hole(option(str), "crates/kernel/src/capabilities.rs:51").
note $grant_problem :: doc("rust crates/kernel/src/capabilities.rs:51-66 capabilities::grant_problem -- Why a role may not grant a capability, or `None` when it may (D-6590, D-6701): a capability of the product form must be declared in the tenant, and a role that belongs to a product (its id has a namespace) grants only the capabilities of that product. A role of the tenant's own, with no namespace, may grant any declared capability. A name of the platform form is the platform's.").

def $is_declared :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], bool)).
$is_declared(Schema, Name) := hole(bool, "crates/kernel/src/capabilities.rs:40").
note $is_declared :: doc("rust crates/kernel/src/capabilities.rs:40-45 capabilities::is_declared -- Whether the schema declares a capability.").

def $is_product_form :: arrow(str, [], bool).
$is_product_form(Name) := app(app(ref(std.str.contains), Name), lit(str("__"))).
note $is_product_form :: doc("rust crates/kernel/src/capabilities.rs:35-37 capabilities::is_product_form -- Whether a capability name is of the product form, which the platform never uses.").

def $namespace_of :: arrow(str, [], option(str)).
$namespace_of(Id) := hole(option(str), "crates/kernel/src/capabilities.rs:29").
note $namespace_of :: doc("rust crates/kernel/src/capabilities.rs:29-32 capabilities::namespace_of -- The namespace of an id of the product form (`member_tiers__promote` is in `member_tiers`), or `None` for an id of the platform form.").

def $well_formed :: arrow(str, [], bool).
$well_formed(Id) := (Idx36 is app(app(ref(std.str.find), Id), lit(str("__"))), ( prim(intLt, [Idx36, lit(int(0))]) -> lit(bool(false)) ; (Ns37 is prim(strSlice, [Id, lit(int(0)), Idx36]), Nm38 is prim(strSlice, [Id, prim(intAdd, [Idx36, lit(int(2))]), prim(intSub, [prim(strByteLen, [Id]), prim(intAdd, [Idx36, lit(int(2))])])]), prim(boolAnd, [( prim(intLt, [lit(int(0)), prim(strByteLen, [Ns37])]) -> ( app(ref(std.char.is_ascii_lower), app(app(ref(std.str.char_at), Ns37), lit(int(0)))) -> app(app(ref(std.str.all_chars), Ns37), fn(_, Ch39, char, [], bool, ( app(ref(std.char.is_ascii_lower), Ch39) -> lit(bool(true)) ; ( app(ref(std.char.is_ascii_digit), Ch39) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), Ch39), lit(int(95))]) ) ))) ; lit(bool(false)) ) ; lit(bool(false)) ), prim(boolAnd, [prim(boolNot, [app(app(ref(std.str.ends_with), Ns37), lit(str("_")))]), prim(boolAnd, [( prim(intLt, [lit(int(0)), prim(strByteLen, [Nm38])]) -> ( app(ref(std.char.is_ascii_lower), app(app(ref(std.str.char_at), Nm38), lit(int(0)))) -> app(app(ref(std.str.all_chars), Nm38), fn(_, Ch40, char, [], bool, ( app(ref(std.char.is_ascii_lower), Ch40) -> lit(bool(true)) ; ( app(ref(std.char.is_ascii_digit), Ch40) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), Ch40), lit(int(95))]) ) ))) ; lit(bool(false)) ) ; lit(bool(false)) ), prim(intLe, [prim(strByteLen, [Id]), lit(int(128))])])])])) ) ).
note $well_formed :: doc("rust crates/kernel/src/capabilities.rs:101-111 capabilities::well_formed -- Whether an id is `<namespace>__<name>`, each part of `[a-z][a-z0-9_]*`, the namespace not ending in an underscore so that the first two underscores in a row are the separator.").

