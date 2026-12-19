module strata.kernel.schema.

type $PermissionExt :: PermissionExt(grants: arrow(unit, [], array(adt(strata.types.Grant, [])))).
note $PermissionExt :: doc("rust crates/kernel/src/schema.rs:53 schema::PermissionExt -- What the kernel asks of a [`Permission`]: the indivisible grants it stands for.").
type $WorkflowDefExt :: WorkflowDefExt(states: arrow(unit, [], set(str))).
note $WorkflowDefExt :: doc("rust crates/kernel/src/schema.rs:76 schema::WorkflowDefExt -- What the kernel asks of a [`WorkflowDef`].").

def $ObjectAction.action :: arrow(adt(strata.types.ObjectAction, []), [], adt(strata.types.Action, [])).
$ObjectAction.action(Read()) := con(strata.types.Action, [], 'Read', []).
$ObjectAction.action(Create()) := con(strata.types.Action, [], 'Create', []).
$ObjectAction.action(Update()) := con(strata.types.Action, [], 'Update', []).
$ObjectAction.action(Delete()) := con(strata.types.Action, [], 'Delete', []).
note $ObjectAction.action :: doc("rust crates/kernel/src/schema.rs:32-39 schema::ObjectAction::action [rules: extension-trait-as-functions]").

def $ObjectAction.of :: arrow(adt(strata.types.Action, []), [], option(adt(strata.types.ObjectAction, []))).
$ObjectAction.of(Read()) := con(std.Option, [adt(strata.types.ObjectAction, [])], 'Some', [con(strata.types.ObjectAction, [], 'Read', [])]).
$ObjectAction.of(Create()) := con(std.Option, [adt(strata.types.ObjectAction, [])], 'Some', [con(strata.types.ObjectAction, [], 'Create', [])]).
$ObjectAction.of(Update()) := con(std.Option, [adt(strata.types.ObjectAction, [])], 'Some', [con(strata.types.ObjectAction, [], 'Update', [])]).
$ObjectAction.of(Delete()) := con(std.Option, [adt(strata.types.ObjectAction, [])], 'Some', [con(strata.types.ObjectAction, [], 'Delete', [])]).
$ObjectAction.of(Manage()) := con(std.Option, [adt(strata.types.ObjectAction, [])], 'None', []).
note $ObjectAction.of :: doc("rust crates/kernel/src/schema.rs:41-49 schema::ObjectAction::of [rules: extension-trait-as-functions]").

def $Permission.grants :: arrow(adt(strata.types.Permission, []), [], array(adt(strata.types.Grant, []))).
$Permission.grants(Capability(Name)) := prim(arrPush(adt(strata.types.Grant, [])), [prim(arrEmpty(adt(strata.types.Grant, [])), []), con(strata.types.Grant, [], 'Capability', [Name])]).
$Permission.grants(Object(O, Actions)) := prim(arrMap(adt(strata.types.ObjectAction, []), adt(strata.types.Grant, [])), [app(ref(std.set.elements, [adt(strata.types.ObjectAction, [])]), Actions), fn(F, V, adt(strata.types.ObjectAction, []), [], adt(strata.types.Grant, []), con(strata.types.Grant, [], 'Object', [O, V]))]).
note $Permission.grants :: doc("rust crates/kernel/src/schema.rs:59-67 schema::Permission::grants [rules: dyn-trait-as-record]").

def $TenantSchema.all_invitations :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.InvitationDef, []))).
$TenantSchema.all_invitations(Self) := case(Self, [[_, _, _, _, _, Invs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Invs, [[] => prim(arrEmpty(adt(strata.types.InvitationDef, [])), []), [M] => app(ref(std.map.values, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), M)])]).
note $TenantSchema.all_invitations :: doc("rust crates/kernel/src/schema.rs:220-222 schema::TenantSchema::all_invitations [rules: extension-trait-as-functions, iterator-as-array]").

def $TenantSchema.all_teams :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.TeamDef, []))).
$TenantSchema.all_teams(Self) := case(Self, [[_, _, _, _, Teams, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Teams, [[] => prim(arrEmpty(adt(strata.types.TeamDef, [])), []), [M] => app(ref(std.map.values, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), M)])]).
note $TenantSchema.all_teams :: doc("rust crates/kernel/src/schema.rs:198-200 schema::TenantSchema::all_teams [rules: extension-trait-as-functions, iterator-as-array]").

def $TenantSchema.genesis :: arrow(unit, [], adt(strata.types.TenantSchema, [])).
$TenantSchema.genesis(Unit) :=
    con(strata.types.TenantSchema, [], 'TenantSchema', [
        con(strata.types.SchemaVersion, [], 'SchemaVersion', [prim(u64OfInt, [lit(int(1))])]),
        ref(std.map.empty, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]),
        app(app(ref(std.map.of_entries, [adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])]), cmp(adt(strata.types.RoleId, []))), prim(arrPush(tuple(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, []))), [prim(arrPush(tuple(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, []))), [prim(arrEmpty(tuple(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, []))), []), con(std.Tuple2, [adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])], 'Mk', [app(ref(strata.kernel.types.public_role), lit(unit)), con(strata.types.RoleDef, [], 'RoleDef', [app(ref(strata.kernel.types.public_role), lit(unit)), lit(str("Everyone"))])])]), con(std.Tuple2, [adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])], 'Mk', [app(ref(strata.kernel.types.owner_role), lit(unit)), con(strata.types.RoleDef, [], 'RoleDef', [app(ref(strata.kernel.types.owner_role), lit(unit)), lit(str("Owner"))])])])),
        con(std.Option, [map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))], 'None', []),
        con(std.Option, [map(adt(strata.types.TeamId, []), adt(strata.types.TeamDef, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, []))], 'None', []),
        ref(std.map.empty, [adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])]),
        ref(std.map.empty, [adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])]),
        ref(std.map.empty, [adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])]),
        ref(std.map.empty, [adt(strata.types.ViewId, []), adt(strata.types.ViewDef, [])]),
        con(std.Option, [map(adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))], 'None', []),
        con(std.Option, [adt(strata.types.LedgerDeclarations, [])], 'None', []),
        con(std.Option, [map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))], 'None', []),
        con(std.Option, [map(str, adt(strata.types.TokenDecl, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))], 'None', []),
        con(std.Option, [map(str, adt(strata.types.UiElement, []))], 'None', []),
        con(std.Option, [array(adt(strata.types.ScopedRole, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.HeldOperationId, []), adt(strata.types.HeldOperation, []))], 'None', []),
        con(std.Option, [map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, []))], 'None', [])]).
note $TenantSchema.genesis :: doc("rust crates/kernel/src/schema.rs:132-172 schema::TenantSchema::genesis [rules: extension-trait-as-functions]").

def $TenantSchema.grants_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.RoleId, []), [], set(adt(strata.types.Grant, [])))).
$TenantSchema.grants_of(TenantSchema(_, _, _, RolePerms, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _), Role) :=
    Found is case(RolePerms, [[] => con(std.Option, [array(adt(strata.types.Permission, []))], 'None', []), [Table] => app(app(app(ref(std.map.get, [adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))]), cmp(adt(strata.types.RoleId, []))), Table), Role)]),
    Perms is case(Found, [[] => prim(arrEmpty(adt(strata.types.Permission, [])), []), [Ps] => Ps]),
    Grants is prim(arrFold(adt(strata.types.Permission, []), array(adt(strata.types.Grant, []))), [Perms, prim(arrEmpty(adt(strata.types.Grant, [])), []), fn(F, Acc, array(adt(strata.types.Grant, [])), [], arrow(adt(strata.types.Permission, []), [], array(adt(strata.types.Grant, []))), fn(G, P, adt(strata.types.Permission, []), [], array(adt(strata.types.Grant, [])), app(app(ref(std.array.concat, [adt(strata.types.Grant, [])]), Acc), app(ref($Permission.grants), P))))]),
    app(app(ref(std.set.of_array, [adt(strata.types.Grant, [])]), cmp(adt(strata.types.Grant, []))), Grants).
note $TenantSchema.grants_of :: doc("rust crates/kernel/src/schema.rs:174-182 schema::TenantSchema::grants_of [rules: extension-trait-as-functions]").

def $TenantSchema.invitation :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.InvitationId, []), [], option(adt(strata.types.InvitationDef, [])))).
$TenantSchema.invitation(Self, Id) := case(Self, [[_, _, _, _, _, Invs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Invs, [[] => con(std.Option, [adt(strata.types.InvitationDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), cmp(adt(strata.types.InvitationId, []))), M), Id)])]).
note $TenantSchema.invitation :: doc("rust crates/kernel/src/schema.rs:208-212 schema::TenantSchema::invitation [rules: extension-trait-as-functions]").

def $TenantSchema.invitation_mut :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.InvitationId, []), [], option(adt(strata.types.InvitationDef, [])))).
$TenantSchema.invitation_mut(Self, Id) := case(Self, [[_, _, _, _, _, Invs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Invs, [[] => con(std.Option, [adt(strata.types.InvitationDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), cmp(adt(strata.types.InvitationId, []))), M), Id)])]).
note $TenantSchema.invitation_mut :: doc("rust crates/kernel/src/schema.rs:214-218 schema::TenantSchema::invitation_mut [rules: extension-trait-as-functions, mut-ref-as-value, mut-return-as-lens]").

def $TenantSchema.invitation_mut.put :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.InvitationId, []), [], arrow(adt(strata.types.InvitationDef, []), [], adt(strata.types.TenantSchema, [])))).
$TenantSchema.invitation_mut.put(Self, Id, Part) := case(Self, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] => case(Invs, [[] => Self, [M] => ( app(app(app(ref(std.map.has, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), cmp(adt(strata.types.InvitationId, []))), M), Id) -> con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, RolePerms, Teams, con(std.Option, [map(adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, []))], 'Some', [app(app(app(app(ref(std.map.insert, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), cmp(adt(strata.types.InvitationId, []))), M), Id), Part)]), Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps]) ; Self ) ])]).
note $TenantSchema.invitation_mut.put :: doc("rust crates/kernel/src/schema.rs:214-218 schema::TenantSchema::invitation_mut (write-back) [rules: mut-return-as-lens] -- Writes the part `invitation_mut` reads back into parameter 1 (the whole); a caller's assignment through the returned `&mut` is this call.").

def $TenantSchema.problems :: arrow(adt(strata.types.TenantSchema, []), [], array(str)).
$TenantSchema.problems(Self) := hole(array(str), "crates/kernel/src/schema.rs:251").
note $TenantSchema.problems :: doc("rust crates/kernel/src/schema.rs:251-702 schema::TenantSchema::problems [rules: extension-trait-as-functions, loop-as-recursion] [loops: L257 for carries problems: array(str); exits exhausted | L268 for carries problems: array(str); exits exhausted | L315 for carries problems: array(str); exits exhausted | L330 for (nested 1) carries problems: array(str); exits exhausted | L368 for (nested 1) carries problems: array(str); exits exhausted | L387 for carries problems: array(str); exits exhausted | L395 for (nested 1) carries problems: array(str); exits exhausted | L418 for carries problems: array(str); exits exhausted | L420 for (nested 1) carries problems: array(str); exits exhausted | L429 for carries problems: array(str); exits exhausted | L434 for (nested 1) carries problems: array(str); exits exhausted | L443 for carries problems: array(str); exits exhausted | L469 for (nested 1) carries problems: array(str); exits exhausted | L489 for carries problems: array(str); exits exhausted, continue | L509 for (nested 1) carries problems: array(str); exits exhausted | L515 for (nested 2) carries problems: array(str); exits exhausted | L560 for carries problems: array(str); exits exhausted, continue | L577 for (nested 1) carries problems: array(str); exits exhausted | L586 for carries problems: array(str), routes: ?; exits exhausted | L594 for (nested 1) carries problems: array(str); exits exhausted, continue | L599 for (nested 2) carries problems: array(str); exits exhausted | L629 for (nested 2) carries nothing; exits exhausted | L645 for (nested 2) carries nothing; exits exhausted | L662 for (nested 2) carries problems: array(str); exits exhausted | L671 for (nested 2) carries problems: array(str); exits exhausted | L684 for carries nothing; exits exhausted]").

def $TenantSchema.put_invitation :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.InvitationDef, []), [], adt(strata.types.TenantSchema, []))).
$TenantSchema.put_invitation(TenantSchema(Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps), Invitation) :=
    Map0 is case(Invs, [[] => ref(std.map.empty, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), [M] => M]),
    Map1 is case(Invitation, [[IId, _, _, _, _, _, _] => app(app(app(app(ref(std.map.insert, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), cmp(adt(strata.types.InvitationId, []))), Map0), IId), Invitation)]),
    con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, RolePerms, Teams, con(std.Option, [map(adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, []))], 'Some', [Map1]), Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps]).
note $TenantSchema.put_invitation :: doc("rust crates/kernel/src/schema.rs:224-228 schema::TenantSchema::put_invitation [rules: extension-trait-as-functions, mut-threading]").

def $TenantSchema.put_team :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TeamDef, []), [], adt(strata.types.TenantSchema, []))).
$TenantSchema.put_team(TenantSchema(Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps), Team) :=
    Map0 is case(Teams, [[] => ref(std.map.empty, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), [M] => M]),
    Map1 is case(Team, [[TId, _, _, _] => app(app(app(app(ref(std.map.insert, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), cmp(adt(strata.types.TeamId, []))), Map0), TId), Team)]),
    con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, RolePerms, con(std.Option, [map(adt(strata.types.TeamId, []), adt(strata.types.TeamDef, []))], 'Some', [Map1]), Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps]).
note $TenantSchema.put_team :: doc("rust crates/kernel/src/schema.rs:202-206 schema::TenantSchema::put_team [rules: extension-trait-as-functions, mut-threading]").

def $TenantSchema.referrers :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)))).
$TenantSchema.referrers(Self, Target) := case(Self, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] => prim(arrFold(adt(strata.types.ObjectTypeDef, []), array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool))), [app(ref(std.map.values, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), Objs), prim(arrEmpty(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)), []), fn(_, Acc0, array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)), [], arrow(adt(strata.types.ObjectTypeDef, []), [], array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool))), fn(_, Obj, adt(strata.types.ObjectTypeDef, []), [], array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)), case(Obj, [[_, _, Fields, _, _, _, _, _, _, _, _] => prim(arrFold(adt(strata.types.FieldDef, []), array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool))), [app(ref(std.map.values, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), Fields), Acc0, fn(_, Acc1, array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)), [], arrow(adt(strata.types.FieldDef, []), [], array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool))), fn(_, F, adt(strata.types.FieldDef, []), [], array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)), case(F, [[_, _, Ty, _, _, _, _, _, _, _] => case(app(ref(strata.kernel.types.FieldType.ref_target), Ty), [[] => Acc1, [Hit] => case(Hit, [[To, _, IsList] => ( app(app(eq(adt(strata.types.ObjectTypeId, [])), To), Target) -> prim(arrPush(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)), [Acc1, con(std.Tuple3, [adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool], 'Mk', [Obj, F, IsList])]) ; Acc1 )]) ]) ])))])])))])]).
note $TenantSchema.referrers :: doc("rust crates/kernel/src/schema.rs:237-249 schema::TenantSchema::referrers [rules: extension-trait-as-functions, loop-as-recursion] [loops: L239 for carries found: array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)); exits exhausted | L240 for (nested 1) carries found: array(tuple(adt(strata.types.ObjectTypeDef, []), adt(strata.types.FieldDef, []), bool)); exits exhausted]").

def $TenantSchema.set_role_permissions :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.RoleId, []), [], arrow(array(adt(strata.types.Permission, [])), [], adt(strata.types.TenantSchema, [])))).
$TenantSchema.set_role_permissions(TenantSchema(Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps), Role, Permissions) :=
    Table is case(RolePerms, [[] => ref(std.map.empty, [adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))]), [M] => M]),
    Updated is ( prim(intEq, [prim(arrLen(adt(strata.types.Permission, [])), [Permissions]), lit(int(0))])
        -> app(app(app(ref(std.map.remove, [adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))]), cmp(adt(strata.types.RoleId, []))), Table), Role)
        ;  app(app(app(app(ref(std.map.insert, [adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))]), cmp(adt(strata.types.RoleId, []))), Table), Role), Permissions) ),
    NewRolePerms is ( prim(intEq, [app(ref(std.map.size, [adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))]), Updated), lit(int(0))])
        -> con(std.Option, [map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))], 'None', [])
        ;  con(std.Option, [map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))], 'Some', [Updated]) ),
    con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, NewRolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps]).
note $TenantSchema.set_role_permissions :: doc("rust crates/kernel/src/schema.rs:184-192 schema::TenantSchema::set_role_permissions [rules: extension-trait-as-functions, mut-threading]").

def $TenantSchema.team :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TeamId, []), [], option(adt(strata.types.TeamDef, [])))).
$TenantSchema.team(Self, Id) := case(Self, [[_, _, _, _, Teams, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Teams, [[] => con(std.Option, [adt(strata.types.TeamDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), cmp(adt(strata.types.TeamId, []))), M), Id)])]).
note $TenantSchema.team :: doc("rust crates/kernel/src/schema.rs:194-196 schema::TenantSchema::team [rules: extension-trait-as-functions]").

def $TenantSchema.workflows_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], array(adt(strata.types.WorkflowDef, [])))).
$TenantSchema.workflows_of(Self, Object) := case(Self, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] => app(app(ref(std.array.filter, [adt(strata.types.WorkflowDef, [])]), fn(_, W, adt(strata.types.WorkflowDef, []), [], bool, case(W, [[_, Obj, _, _, _] => app(app(eq(adt(strata.types.ObjectTypeId, [])), Obj), Object)]))), app(ref(std.map.values, [adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])]), Wfs))]).
note $TenantSchema.workflows_of :: doc("rust crates/kernel/src/schema.rs:230-235 schema::TenantSchema::workflows_of [rules: extension-trait-as-functions, iterator-as-array]").

def $WorkflowDef.states :: arrow(adt(strata.types.WorkflowDef, []), [], set(str)).
$WorkflowDef.states(Self) := case(Self, [[_, _, _, Initial, Transitions] => prim(arrFold(adt(strata.types.WorkflowTransition, []), set(str)), [Transitions, Initial, fn(_, Acc, set(str), [], arrow(adt(strata.types.WorkflowTransition, []), [], set(str)), fn(_, T, adt(strata.types.WorkflowTransition, []), [], set(str), case(T, [[_, From, To, _, _] => app(app(app(ref(std.set.insert, [str]), cmp(str)), app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc), From)), To)])))])]).
note $WorkflowDef.states :: doc("rust crates/kernel/src/schema.rs:82-92 schema::WorkflowDef::states [rules: dyn-trait-as-record]").

def $mentions_field :: arrow(adt(strata.types.Expr, []), [], bool).
$mentions_field(Lit(_)) := lit(bool(false)).
$mentions_field(Var(_, Name)) := prim(boolNot, [app(app(ref(std.str.starts_with), Name), lit(str("$")))]).
$mentions_field(Through(_, _, _)) := lit(bool(true)).
$mentions_field(Param(_)) := lit(bool(false)).
$mentions_field(Now()) := lit(bool(false)).
$mentions_field(Principal()) := lit(bool(false)).
$mentions_field(HasRole(_)) := lit(bool(false)).
$mentions_field(Not(A)) := app(ref($mentions_field), A).
$mentions_field(IsNull(A)) := app(ref($mentions_field), A).
$mentions_field(Len(A)) := app(ref($mentions_field), A).
$mentions_field(Lower(A)) := app(ref($mentions_field), A).
$mentions_field(IsSlug(A)) := app(ref($mentions_field), A).
$mentions_field(Graphemes(A)) := app(ref($mentions_field), A).
$mentions_field(IsEmoji(A)) := app(ref($mentions_field), A).
$mentions_field(Duration(_, A)) := app(ref($mentions_field), A).
$mentions_field(Text(A)) := app(ref($mentions_field), A).
$mentions_field(And(Items)) := app(app(ref(std.array.any, [adt(strata.types.Expr, [])]), ref($mentions_field)), Items).
$mentions_field(Or(Items)) := app(app(ref(std.array.any, [adt(strata.types.Expr, [])]), ref($mentions_field)), Items).
$mentions_field(AncestorOf(X, Y, Obj, Via)) := prim(boolOr, [app(ref($mentions_field), X), prim(boolOr, [app(ref($mentions_field), Y), prim(boolOr, [app(ref($mentions_field), Obj), app(ref($mentions_field), Via)])])]).
$mentions_field(Cmp(_, A, B)) := prim(boolOr, [app(ref($mentions_field), A), app(ref($mentions_field), B)]).
$mentions_field(In(A, B)) := prim(boolOr, [app(ref($mentions_field), A), app(ref($mentions_field), B)]).
$mentions_field(Contains(A, B)) := prim(boolOr, [app(ref($mentions_field), A), app(ref($mentions_field), B)]).
$mentions_field(StartsWith(A, B)) := prim(boolOr, [app(ref($mentions_field), A), app(ref($mentions_field), B)]).
$mentions_field(Arith(_, A, B)) := prim(boolOr, [app(ref($mentions_field), A), app(ref($mentions_field), B)]).
$mentions_field(MsBetween(A, B)) := prim(boolOr, [app(ref($mentions_field), A), app(ref($mentions_field), B)]).
$mentions_field(Concat(A, B)) := prim(boolOr, [app(ref($mentions_field), A), app(ref($mentions_field), B)]).
$mentions_field(If(C, T, E)) := prim(boolOr, [app(ref($mentions_field), C), prim(boolOr, [app(ref($mentions_field), T), app(ref($mentions_field), E)])]).
note $mentions_field :: doc("rust crates/kernel/src/schema.rs:705-732 schema::mentions_field").

def $normalise_address :: arrow(str, [], str).
$normalise_address(Address) := app(ref(std.str.lower_ascii), app(ref(std.str.trim), Address)).
note $normalise_address :: doc("rust crates/kernel/src/schema.rs:71-73 schema::normalise_address -- The form in which an address is compared.").

def $Permission.as_permission_ext :: arrow(adt(strata.types.Permission, []), [], adt(strata.kernel.schema.PermissionExt, [])).
$Permission.as_permission_ext(S) := con(strata.kernel.schema.PermissionExt, [], 'PermissionExt', [fn(_, U, unit, [], array(adt(strata.types.Grant, [])), app(ref(strata.kernel.schema.Permission.grants), S))]).
note $Permission.as_permission_ext :: doc("rule dyn-trait-as-record: the impl of strata.kernel.schema.PermissionExt for Permission as the record of its methods").

def $WorkflowDef.as_workflow_def_ext :: arrow(adt(strata.types.WorkflowDef, []), [], adt(strata.kernel.schema.WorkflowDefExt, [])).
$WorkflowDef.as_workflow_def_ext(S) := con(strata.kernel.schema.WorkflowDefExt, [], 'WorkflowDefExt', [fn(_, U, unit, [], set(str), app(ref(strata.kernel.schema.WorkflowDef.states), S))]).
note $WorkflowDef.as_workflow_def_ext :: doc("rule dyn-trait-as-record: the impl of strata.kernel.schema.WorkflowDefExt for WorkflowDef as the record of its methods").

