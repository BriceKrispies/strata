module strata.kernel.schema.

def $ObjectAction.action :: arrow(adt(strata.types.ObjectAction, []), [], adt(strata.types.Action, [])).
$ObjectAction.action(Self) := hole(adt(strata.types.Action, []), "crates/kernel/src/schema.rs:32").
note $ObjectAction.action :: doc("rust crates/kernel/src/schema.rs:32-39 schema::ObjectAction::action [rules: extension-trait-as-functions]").

def $ObjectAction.of :: arrow(adt(strata.types.Action, []), [], option(adt(strata.types.ObjectAction, []))).
$ObjectAction.of(Action) := hole(option(adt(strata.types.ObjectAction, [])), "crates/kernel/src/schema.rs:41").
note $ObjectAction.of :: doc("rust crates/kernel/src/schema.rs:41-49 schema::ObjectAction::of [rules: extension-trait-as-functions]").

def $Permission.grants :: arrow(adt(strata.types.Permission, []), [], array(adt(strata.types.Grant, []))).
$Permission.grants(Self) := hole(array(adt(strata.types.Grant, [])), "crates/kernel/src/schema.rs:59").
note $Permission.grants :: doc("rust crates/kernel/src/schema.rs:59-67 schema::Permission::grants [rules: extension-trait-as-functions]").

def $TenantSchema.all_invitations :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.InvitationDef, []))).
$TenantSchema.all_invitations(Self) := hole(array(adt(strata.types.InvitationDef, [])), "crates/kernel/src/schema.rs:220").
note $TenantSchema.all_invitations :: doc("rust crates/kernel/src/schema.rs:220-222 schema::TenantSchema::all_invitations [rules: extension-trait-as-functions, iterator-as-array]").

def $TenantSchema.all_teams :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.TeamDef, []))).
$TenantSchema.all_teams(Self) := hole(array(adt(strata.types.TeamDef, [])), "crates/kernel/src/schema.rs:198").
note $TenantSchema.all_teams :: doc("rust crates/kernel/src/schema.rs:198-200 schema::TenantSchema::all_teams [rules: extension-trait-as-functions, iterator-as-array]").

def $TenantSchema.genesis :: arrow(unit, [], adt(strata.types.TenantSchema, [])).
$TenantSchema.genesis(Unit) := hole(adt(strata.types.TenantSchema, []), "crates/kernel/src/schema.rs:132").
note $TenantSchema.genesis :: doc("rust crates/kernel/src/schema.rs:132-172 schema::TenantSchema::genesis [rules: extension-trait-as-functions]").

def $TenantSchema.grants_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.RoleId, []), [], set(adt(strata.types.Grant, [])))).
$TenantSchema.grants_of(Self, Role) := hole(set(adt(strata.types.Grant, [])), "crates/kernel/src/schema.rs:174").
note $TenantSchema.grants_of :: doc("rust crates/kernel/src/schema.rs:174-182 schema::TenantSchema::grants_of [rules: extension-trait-as-functions]").

def $TenantSchema.invitation :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.InvitationId, []), [], option(adt(strata.types.InvitationDef, [])))).
$TenantSchema.invitation(Self, Id) := hole(option(adt(strata.types.InvitationDef, [])), "crates/kernel/src/schema.rs:208").
note $TenantSchema.invitation :: doc("rust crates/kernel/src/schema.rs:208-212 schema::TenantSchema::invitation [rules: extension-trait-as-functions]").

def $TenantSchema.problems :: arrow(adt(strata.types.TenantSchema, []), [], array(str)).
$TenantSchema.problems(Self) := hole(array(str), "crates/kernel/src/schema.rs:251").
note $TenantSchema.problems :: doc("rust crates/kernel/src/schema.rs:251-702 schema::TenantSchema::problems [rules: extension-trait-as-functions]").

def $TenantSchema.put_invitation :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.InvitationDef, []), [], adt(strata.types.TenantSchema, []))).
$TenantSchema.put_invitation(Self, Invitation) := hole(adt(strata.types.TenantSchema, []), "crates/kernel/src/schema.rs:224").
note $TenantSchema.put_invitation :: doc("rust crates/kernel/src/schema.rs:224-228 schema::TenantSchema::put_invitation [rules: extension-trait-as-functions, mut-threading]").

def $TenantSchema.put_team :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TeamDef, []), [], adt(strata.types.TenantSchema, []))).
$TenantSchema.put_team(Self, Team) := hole(adt(strata.types.TenantSchema, []), "crates/kernel/src/schema.rs:202").
note $TenantSchema.put_team :: doc("rust crates/kernel/src/schema.rs:202-206 schema::TenantSchema::put_team [rules: extension-trait-as-functions, mut-threading]").

def $TenantSchema.referrers :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)))).
$TenantSchema.referrers(Self, Target) := hole(array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)), "crates/kernel/src/schema.rs:237").
note $TenantSchema.referrers :: doc("rust crates/kernel/src/schema.rs:237-249 schema::TenantSchema::referrers [rules: extension-trait-as-functions]").

def $TenantSchema.set_role_permissions :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.RoleId, []), [], arrow(array(adt(strata.types.Permission, [])), [], adt(strata.types.TenantSchema, [])))).
$TenantSchema.set_role_permissions(Self, Role, Permissions) := hole(adt(strata.types.TenantSchema, []), "crates/kernel/src/schema.rs:184").
note $TenantSchema.set_role_permissions :: doc("rust crates/kernel/src/schema.rs:184-192 schema::TenantSchema::set_role_permissions [rules: extension-trait-as-functions, mut-threading]").

def $TenantSchema.team :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TeamId, []), [], option(adt(strata.types.TeamDef, [])))).
$TenantSchema.team(Self, Id) := hole(option(adt(strata.types.TeamDef, [])), "crates/kernel/src/schema.rs:194").
note $TenantSchema.team :: doc("rust crates/kernel/src/schema.rs:194-196 schema::TenantSchema::team [rules: extension-trait-as-functions]").

def $TenantSchema.workflows_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], array(adt(strata.types.WorkflowDef, [])))).
$TenantSchema.workflows_of(Self, Object) := hole(array(adt(strata.types.WorkflowDef, [])), "crates/kernel/src/schema.rs:230").
note $TenantSchema.workflows_of :: doc("rust crates/kernel/src/schema.rs:230-235 schema::TenantSchema::workflows_of [rules: extension-trait-as-functions, iterator-as-array]").

def $WorkflowDef.states :: arrow(adt(strata.types.WorkflowDef, []), [], set(str)).
$WorkflowDef.states(Self) := hole(set(str), "crates/kernel/src/schema.rs:82").
note $WorkflowDef.states :: doc("rust crates/kernel/src/schema.rs:82-92 schema::WorkflowDef::states [rules: extension-trait-as-functions]").

def $mentions_field :: arrow(adt(strata.types.Expr, []), [], bool).
$mentions_field(Expr) := hole(bool, "crates/kernel/src/schema.rs:705").
note $mentions_field :: doc("rust crates/kernel/src/schema.rs:705-732 schema::mentions_field").

def $normalise_address :: arrow(str, [], str).
$normalise_address(Address) := hole(str, "crates/kernel/src/schema.rs:71").
note $normalise_address :: doc("rust crates/kernel/src/schema.rs:71-73 schema::normalise_address -- The form in which an address is compared.").

