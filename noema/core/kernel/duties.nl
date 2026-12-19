module strata.kernel.duties.

type $Separation :: Separation(id: str, left_duty: str, left: str, right_duty: str, right: str).
note $Separation :: doc("rust crates/kernel/src/duties.rs:31 duties::Separation -- One separation of duties of the platform: two capabilities no principal holds together.").

def $MAX_SEPARATIONS :: arrow(unit, [], int).
$MAX_SEPARATIONS(Unit) := hole(int, "crates/kernel/src/duties.rs:55").
note $MAX_SEPARATIONS :: doc("rust crates/kernel/src/duties.rs:55-55 duties::MAX_SEPARATIONS [rules: const-as-unit-arrow, usize-as-int] -- The most separations a tenant declares.").

def $SEPARATIONS :: arrow(unit, [], array(adt(strata.kernel.duties.Separation, []))).
$SEPARATIONS(Unit) := hole(array(adt(strata.kernel.duties.Separation, [])), "crates/kernel/src/duties.rs:46").
note $SEPARATIONS :: doc("rust crates/kernel/src/duties.rs:46-52 duties::SEPARATIONS [rules: const-as-unit-arrow] -- The platform's separations (D-8426): the capability that posts to the ledger is never held with the capability that reads every account of it. This is the default of every tenant.").

def $SEPARATIONS_DEFINE :: arrow(unit, [], str).
$SEPARATIONS_DEFINE(Unit) := hole(str, "crates/kernel/src/duties.rs:28").
note $SEPARATIONS_DEFINE :: doc("rust crates/kernel/src/duties.rs:28-28 duties::SEPARATIONS_DEFINE [rules: const-as-unit-arrow] -- The capability that defines and removes the separations of a tenant (ADM-1642).").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:92").
note $apply :: doc("rust crates/kernel/src/duties.rs:92-126 duties::apply [rules: mut-threading] -- Define (or replace) or remove a declared separation on a working copy of the schema, and describe it. A platform separation is not declared again and is never removed.").

def $conflicts :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], set(tuple(adt(strata.types.PrincipalId, []), str, str, str)))).
$conflicts(Members, Schema) := hole(set(tuple(adt(strata.types.PrincipalId, []), str, str, str)), "crates/kernel/src/duties.rs:190").
note $conflicts :: doc("rust crates/kernel/src/duties.rs:190-224 duties::conflicts [rules: alias-expanded] -- Every pair of duties a principal holds together.").

def $effective :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.SeparationDef, []))).
$effective(Schema) := hole(array(adt(strata.types.SeparationDef, [])), "crates/kernel/src/duties.rs:59").
note $effective :: doc("rust crates/kernel/src/duties.rs:59-80 duties::effective -- The separations in force in a schema: the platform's, then those the schema declares in id order.").

def $is_separation_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_separation_change(Change) := hole(bool, "crates/kernel/src/duties.rs:83").
note $is_separation_change :: doc("rust crates/kernel/src/duties.rs:83-88 duties::is_separation_change -- Whether a schema change defines or removes a separation of duties.").

def $made_by :: arrow(tuple(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), adt(strata.types.TenantSchema, [])), [], arrow(tuple(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), adt(strata.types.TenantSchema, [])), [], option(str))).
$made_by(Before, After) := hole(option(str), "crates/kernel/src/duties.rs:228").
note $made_by :: doc("rust crates/kernel/src/duties.rs:228-243 duties::made_by -- The first pair of duties the state after a change holds that the state before it did not, as a sentence, or `None`.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/duties.rs:131").
note $problems :: doc("rust crates/kernel/src/duties.rs:131-170 duties::problems [rules: mut-threading] -- The problems of the separations a schema declares: the key is the id and not one of the platform's, the two capabilities differ and are named, each duty is said, and a capability of the product form is declared in the tenant.").

def $roles_held :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], set(adt(strata.types.RoleId, []))))).
$roles_held(Members, Schema, Principal) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/duties.rs:175").
note $roles_held :: doc("rust crates/kernel/src/duties.rs:175-183 duties::roles_held -- The roles a principal holds for this rule: those it is assigned directly or through a team, and those it holds narrowed by a scope (a narrower scope still lets the person do the duty on the records it reaches).").

