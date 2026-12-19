module strata.kernel.scoped.

def $MAX_SCOPED_ROLES :: arrow(unit, [], int).
$MAX_SCOPED_ROLES(Unit) := hole(int, "crates/kernel/src/scoped.rs:29").
note $MAX_SCOPED_ROLES :: doc("rust crates/kernel/src/scoped.rs:29-29 scoped::MAX_SCOPED_ROLES [rules: const-as-unit-arrow, usize-as-int] -- The most scoped assignments a tenant holds.").

def $of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], array(adt(strata.types.ScopedRole, [])))).
$of(Schema, Principal) := hole(array(adt(strata.types.ScopedRole, [])), "crates/kernel/src/scoped.rs:32").
note $of :: doc("rust crates/kernel/src/scoped.rs:32-41 scoped::of [rules: iterator-as-array] -- The scoped assignments of one principal.").

def $predicate_problem :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Expr, []), [], option(tuple(adt(strata.types.ErrorKind, []), str))))).
$predicate_problem(Schema, Object, Scope) := hole(option(tuple(adt(strata.types.ErrorKind, []), str)), "crates/kernel/src/scoped.rs:47").
note $predicate_problem :: doc("rust crates/kernel/src/scoped.rs:47-75 scoped::predicate_problem -- Why a predicate is not one over the records of `object`: the error kind and the message. A field the object type does not declare is [`ErrorKind::ScopeUnknownField`]; any other fault of the predicate, or an object type that does not exist, is [`ErrorKind::InvalidIntent`] and [`ErrorKind::UnknownObject`].").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/scoped.rs:80").
note $problems :: doc("rust crates/kernel/src/scoped.rs:80-119 scoped::problems [rules: mut-threading] -- The problems of the scoped assignments of a schema, pushed to `problems`: a role and an object type that exist, a role that is neither `public` nor `owner`, a predicate that checks, and no two assignments of one role to one person on one object type.").

def $without :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.RoleId, []), [], tuple(option(array(adt(strata.types.ScopedRole, []))), bool)))).
$without(Schema, Principal, Role) := hole(tuple(option(array(adt(strata.types.ScopedRole, []))), bool), "crates/kernel/src/scoped.rs:144").
note $without :: doc("rust crates/kernel/src/scoped.rs:144-159 scoped::without -- The assignments left after `principal` loses `role` (every object type), and whether any went.").

def $without_one :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.RoleId, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], option(adt(strata.types.TenantSchema, [])))))).
$without_one(Schema, Principal, Role, Object) := hole(option(adt(strata.types.TenantSchema, [])), "crates/kernel/src/scoped.rs:123").
note $without_one :: doc("rust crates/kernel/src/scoped.rs:123-141 scoped::without_one -- The schema after `principal` loses the one assignment of `role` on `object`, or `None` when there is no such assignment.").

