module strata.kernel.settings.

type $PlatformLevel :: PlatformLevel(value: option(adt(strata.types.Value, [])), revision: u64).
derive $PlatformLevel :: [eq].
note $PlatformLevel :: doc("rust crates/kernel/src/settings.rs:115 settings::PlatformLevel -- The platform level of one setting as the control plane holds it: the value, absent once removed, and the revision, which rises at each change and is never reused (SET-051).").
type $SettingView :: SettingView(definition: adt(strata.types.SettingDef, []), resolution: adt(strata.types.SettingResolution, []), writable: set(adt(strata.types.SettingLevel, [])), tenant_revision: u64, person_revision: u64).
derive $SettingView :: [eq].
note $SettingView :: doc("rust crates/kernel/src/settings.rs:425 settings::SettingView -- A setting as one principal may see it (WG-5600): its definition, the value the principal reads and the level it comes from, and the levels the principal may write. The two revisions are the ones a write names as its expected revision at the tenant level and at the principal's own person level (SET-051), zero where no override is held.").
type $Refinement :: Shared() | Team(adt(strata.types.TeamId, [])) | Person(adt(strata.types.PrincipalId, [])).
derive $Refinement :: [eq, cmp].
note $Refinement :: doc("rust crates/kernel/src/settings.rs:522 settings::Refinement -- Where the value of a setting comes from, as it refines the audience class of a read that depends on it (D-5049, SET-053).").
type $CopyDependency :: CopyDependency(setting: adt(strata.types.SettingId, []), platform_revision: u64, tenant_revision: u64, refinement: adt(strata.kernel.settings.Refinement, [])).
derive $CopyDependency :: [eq, cmp].
note $CopyDependency :: doc("rust crates/kernel/src/settings.rs:536 settings::CopyDependency -- What a view copy that reads a setting depends on (SET-050, SET-053): the revisions of the setting at the platform and at the tenant, which are in the key of the copy so that a change makes a new key, and the refinement of the class of its reader.").
type $SchemaEffects :: SchemaEffects(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, []))).
derive $SchemaEffects :: [eq].
note $SchemaEffects :: doc("rust crates/kernel/src/settings.rs:810 settings::SchemaEffects -- What a change of setting definitions does to the overrides and the events, beyond the schema.").
type $SettingDecision :: SettingDecision(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), evidence: array(adt(strata.types.Check, [])), output: adt(strata.types.Output, [])).
derive $SettingDecision :: [eq].
note $SettingDecision :: doc("rust crates/kernel/src/settings.rs:887 settings::SettingDecision -- What an accepted write of an override changes and says.").

def $CopyDependency.key_part :: arrow(adt(strata.kernel.settings.CopyDependency, []), [], str).
$CopyDependency.key_part(CopyDependency(Setting, PlatRev, TenRev, _)) :=
    S is case(Setting, [[V] => V]),
    prim(strAppend, [S, prim(strAppend, [lit(str("@")), prim(strAppend, [prim(strOfInt, [prim(u64ToInt, [PlatRev])]), prim(strAppend, [lit(str(".")), prim(strOfInt, [prim(u64ToInt, [TenRev])])])])])]).
note $CopyDependency.key_part :: doc("rust crates/kernel/src/settings.rs:545-550 settings::CopyDependency::key_part -- The part of a copy key this dependency makes: the setting and both revisions.").

def $MEMBER_NAMES :: arrow(unit, [], str).
$MEMBER_NAMES(Unit) := lit(str("member_names")).
note $MEMBER_NAMES :: doc("rust crates/kernel/src/settings.rs:72-72 settings::MEMBER_NAMES [rules: const-as-unit-arrow] -- The setting that says who may see the display names of the members a view names (WG-5600).").

def $PLATFORM_SETTINGS :: arrow(unit, [], array(str)).
$PLATFORM_SETTINGS(Unit) := hole(array(str), "crates/kernel/src/settings.rs:69").
note $PLATFORM_SETTINGS :: doc("rust crates/kernel/src/settings.rs:69-69 settings::PLATFORM_SETTINGS [rules: const-as-unit-arrow] -- The names of the setting definitions the platform releases (SET-003, SET-005). The platform's definitions come with a release and none ships yet, so no name is taken; a release that adds one lists it here, and the tenants that already define the name are refused at their next schema change.").

def $SETTING_DEFINE :: arrow(unit, [], str).
$SETTING_DEFINE(Unit) := lit(str("setting-define")).
note $SETTING_DEFINE :: doc("rust crates/kernel/src/settings.rs:53-53 settings::SETTING_DEFINE [rules: const-as-unit-arrow] -- Defining, changing and locking the settings of the tenant (SET-001).").

def $SETTING_READ :: arrow(unit, [], str).
$SETTING_READ(Unit) := lit(str("setting-read")).
note $SETTING_READ :: doc("rust crates/kernel/src/settings.rs:51-51 settings::SETTING_READ [rules: const-as-unit-arrow] -- Reading the resolved value of the settings for oneself (SET-010).").

def $SETTING_RESOLVE_FOR :: arrow(unit, [], str).
$SETTING_RESOLVE_FOR(Unit) := lit(str("setting-resolve-for")).
note $SETTING_RESOLVE_FOR :: doc("rust crates/kernel/src/settings.rs:63-63 settings::SETTING_RESOLVE_FOR [rules: const-as-unit-arrow] -- Resolving the setting of another principal, which only the platform's services hold (SET-1541).").

def $SETTING_WRITE_PERSON :: arrow(unit, [], str).
$SETTING_WRITE_PERSON(Unit) := lit(str("setting-write-person")).
note $SETTING_WRITE_PERSON :: doc("rust crates/kernel/src/settings.rs:61-61 settings::SETTING_WRITE_PERSON [rules: const-as-unit-arrow] -- Setting and removing one's own person level (SET-033, SET-034).").

def $SETTING_WRITE_PLATFORM :: arrow(unit, [], str).
$SETTING_WRITE_PLATFORM(Unit) := lit(str("setting-write-platform")).
note $SETTING_WRITE_PLATFORM :: doc("rust crates/kernel/src/settings.rs:55-55 settings::SETTING_WRITE_PLATFORM [rules: const-as-unit-arrow] -- Setting and removing the platform level (SET-030).").

def $SETTING_WRITE_TEAM :: arrow(unit, [], str).
$SETTING_WRITE_TEAM(Unit) := lit(str("setting-write-team")).
note $SETTING_WRITE_TEAM :: doc("rust crates/kernel/src/settings.rs:59-59 settings::SETTING_WRITE_TEAM [rules: const-as-unit-arrow] -- Setting and removing the team level (SET-032).").

def $SETTING_WRITE_TENANT :: arrow(unit, [], str).
$SETTING_WRITE_TENANT(Unit) := lit(str("setting-write-tenant")).
note $SETTING_WRITE_TENANT :: doc("rust crates/kernel/src/settings.rs:57-57 settings::SETTING_WRITE_TENANT [rules: const-as-unit-arrow] -- Setting and removing the tenant level (SET-031).").

def $all_definitions :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.SettingDef, []))).
$all_definitions(Schema) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, Sets, _, _, _, _, _, _, _, _, _, _, _] => (Own is case(Sets, [[] => prim(arrEmpty(adt(strata.types.SettingDef, [])), []), [M] => app(ref(std.map.values, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), M)]), (All is app(app(ref(std.array.concat, [adt(strata.types.SettingDef, [])]), app(ref($platform_definitions), lit(unit))), Own), (Folded is prim(arrFold(adt(strata.types.SettingDef, []), map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))), [All, ref(std.map.empty, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), fn(_, Acc, map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])), [], arrow(adt(strata.types.SettingDef, []), [], map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))), fn(_, Def, adt(strata.types.SettingDef, []), [], map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])), case(Def, [[Id, _, _, _, _, _, _, _, _] => app(app(app(app(ref(std.map.insert, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), cmp(adt(strata.types.SettingId, []))), Acc), Id), Def)])))]), app(ref(std.map.values, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), Folded))))]).
note $all_definitions :: doc("rust crates/kernel/src/settings.rs:101-110 settings::all_definitions [rules: loop-as-recursion] [loops: L103 for carries defs: map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])); exits exhausted | L106 for carries defs: map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])); exits exhausted] -- Every definition the tenant has, its own and the platform's that it does not shadow, in the order of the setting ids (WG-5600).").

def $allowed_definition_problems :: arrow(str, [], arrow(adt(strata.types.SettingDef, []), [], arrow(adt(strata.types.SettingAllowed, []), [], arrow(array(str), [], array(str))))).
$allowed_definition_problems(At, Def, Closed(Values), Problems) := hole(array(str), "crates/kernel/src/settings.rs:670 Closed").
$allowed_definition_problems(At, Def, Range(Min, Max), Problems) := hole(array(str), "crates/kernel/src/settings.rs:685 Range").
$allowed_definition_problems(At, Def, Reference(Object), Problems) := hole(array(str), "crates/kernel/src/settings.rs:705 Reference").
note $allowed_definition_problems :: doc("rust crates/kernel/src/settings.rs:663-714 settings::allowed_definition_problems [rules: loop-as-recursion, mut-threading] [loops: L674 for carries problems: array(str); exits exhausted] -- The problems of the allowed values of a definition (WG-5600): a closed list holds values of the type and the default is one of them, a range is of whole numbers and holds the default, and a reference is of a whole-number type.").

def $allowed_problem :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.SettingAllowed, []), [], arrow(adt(strata.types.Value, []), [], option(tuple(adt(strata.types.ErrorKind, []), str, str)))))).
$allowed_problem(Tenant, Ctx, Closed(Values), Value) := hole(option(tuple(adt(strata.types.ErrorKind, []), str, str)), "crates/kernel/src/settings.rs:728 Closed").
$allowed_problem(Tenant, Ctx, Range(Min, Max), Value) := hole(option(tuple(adt(strata.types.ErrorKind, []), str, str)), "crates/kernel/src/settings.rs:735 Range").
$allowed_problem(Tenant, Ctx, Reference(Object), Value) := hole(option(tuple(adt(strata.types.ErrorKind, []), str, str)), "crates/kernel/src/settings.rs:743 Reference").
note $allowed_problem :: doc("rust crates/kernel/src/settings.rs:721-776 settings::allowed_problem -- Why a value is outside the values a setting allows, with the rule that refuses it and the message, or `None` (WG-5600). A closed list refuses a value that is not in it (`InvalidIntent`), a range one outside its bounds (`LimitExceeded`), and a reference one that names no record of the object type which the writer may read (`UnknownRecord`: a record that is missing and one that is hidden are refused alike, so the refusal reveals nothing).").

def $apply_define :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SettingDef, []), [], tuple(str, adt(strata.types.TenantSchema, [])))).
$apply_define(TenantSchema(Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledger, MailT, NoticeT, Toks, Prods, Ui, Scoped, HoldRules, Holds, Seps), Def) :=
    Key is case(Def, [[Id, _, _, _, _, _, _, _, _] => Id]),
    Base is case(Sets, [[] => ref(std.map.empty, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), [M] => M]),
    Put is app(app(app(app(ref(std.map.insert, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), cmp(adt(strata.types.SettingId, []))), Base), Key), Def),
    NewSets is con(std.Option, [map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))], 'Some', [Put]),
    Text is prim(strAppend, [lit(str("define setting ")), case(Key, [[S] => S])]),
    con(std.Tuple2, [str, adt(strata.types.TenantSchema, [])], 'Mk', [Text, con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, NewSets, Caps, Ledger, MailT, NoticeT, Toks, Prods, Ui, Scoped, HoldRules, Holds, Seps])]).
note $apply_define :: doc("rust crates/kernel/src/settings.rs:787-793 settings::apply_define [rules: mut-threading] -- Define or replace a setting definition in a working copy of a schema.").

def $apply_op :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.DeltaOp, []), [], adt(strata.types.TenantState, []))).
$apply_op(Next, Op) := hole(adt(strata.types.TenantState, []), "crates/kernel/src/settings.rs:1140").
note $apply_op :: doc("rust crates/kernel/src/settings.rs:1140-1180 settings::apply_op [rules: mut-threading] -- Apply one of the delta operations on overrides to a tenant state. Any other operation is left alone. A state with no override and no revision holds no table of them, so it hashes as a state that never had a setting.").

def $apply_remove :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SettingId, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply_remove(TenantSchema(Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledger, MailT, NoticeT, Toks, Prods, Ui, Scoped, HoldRules, Holds, Seps), Id) :=
    Defs is case(Sets, [[] => ref(std.map.empty, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), [M] => M]),
    Found is app(app(app(ref(std.map.has, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), cmp(adt(strata.types.SettingId, []))), Defs), Id),
    Gone is app(app(app(ref(std.map.remove, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), cmp(adt(strata.types.SettingId, []))), Defs), Id),
    Kept is prim(intLt, [lit(int(0)), app(ref(std.map.size, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), Gone)]),
    NewSets is ( Kept -> con(std.Option, [map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))], 'Some', [Gone]) ; con(std.Option, [map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))], 'None', []) ),
    Name is case(Id, [[S] => S]),
    Res is ( Found -> con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("remove setting ")), Name])]) ; con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [lit(str("no setting ")), Name])]) ),
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [Res, con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, NewSets, Caps, Ledger, MailT, NoticeT, Toks, Prods, Ui, Scoped, HoldRules, Holds, Seps])]).
note $apply_remove :: doc("rust crates/kernel/src/settings.rs:797-806 settings::apply_remove [rules: mut-threading] -- Remove a setting definition from a working copy of a schema. Removing one that is not defined is refused. A table left empty is dropped, so a schema that defines nothing holds no table.").

def $copy_dependencies :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.SettingId, [])), [], array(adt(strata.kernel.settings.CopyDependency, []))))).
$copy_dependencies(Tenant, Principal, Settings) := hole(array(adt(strata.kernel.settings.CopyDependency, [])), "crates/kernel/src/settings.rs:557").
note $copy_dependencies :: doc("rust crates/kernel/src/settings.rs:557-582 settings::copy_dependencies -- The dependencies of a read that uses `settings` for a reader, in setting order (SET-050, SET-053, D-5049). A setting the tenant does not define is left out: nothing was resolved. The copy store of a view calls this with the settings the sections of the view name (`strata_substrate::project::view_settings`).").

def $definition :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SettingId, []), [], option(adt(strata.types.SettingDef, [])))).
$definition(Schema, Setting) := hole(option(adt(strata.types.SettingDef, [])), "crates/kernel/src/settings.rs:213").
note $definition :: doc("rust crates/kernel/src/settings.rs:213-224 settings::definition -- The definition of a setting of the tenant.").

def $definition_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$definition_problems(Schema, Problems) := hole(array(str), "crates/kernel/src/settings.rs:608").
note $definition_problems :: doc("rust crates/kernel/src/settings.rs:608-610 settings::definition_problems [rules: mut-threading] -- The problems of the setting definitions of a schema (SET-001 to SET-003, D-5043, D-5046): at most the stated number; the key of the table is the id; a definition allows at least one level; a lock is by the platform or the tenant; the type is one the kernel holds, and the default is a value of it; the name is not that of a platform definition.").

def $definition_problems_against :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], arrow(array(str), [], array(str)))).
$definition_problems_against(Schema, PlatformNames, Problems) := hole(array(str), "crates/kernel/src/settings.rs:614").
note $definition_problems_against :: doc("rust crates/kernel/src/settings.rs:614-658 settings::definition_problems_against [rules: loop-as-recursion, mut-threading] [loops: L629 for carries problems: array(str); exits exhausted] -- [`definition_problems`] against the given names of the platform's definitions (SET-003), for a release that ships some and for a test that names one.").

def $held_revision :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.SettingId, []), [], arrow(adt(strata.types.SettingLevel, []), [], arrow(adt(strata.types.PrincipalId, []), [], u64)))).
$held_revision(Tenant, Setting, Level, Caller) := hole(u64, "crates/kernel/src/settings.rs:243").
note $held_revision :: doc("rust crates/kernel/src/settings.rs:243-255 settings::held_revision -- The revision a write of a setting at a level must name now: the revision of the override the caller would change, or zero for an override that does not exist (WG-5606). A tenant operation step writes the value the state holds when it runs, so it names this revision itself.").

def $is_open :: arrow(adt(strata.types.SettingDef, []), [], arrow(adt(strata.types.SettingLevel, []), [], bool)).
$is_open(Def, Level) := case(Def, [[_, _, _, _, Levels, Lock, _, _, _] => ( app(app(app(ref(std.set.has, [adt(strata.types.SettingLevel, [])]), cmp(adt(strata.types.SettingLevel, []))), Levels), Level) -> case(Lock, [[] => lit(bool(true)), [L] => prim(iCmp(le, u8), [app(ref($rank), Level), app(ref($rank), L)])]) ; lit(bool(false)) )]).
note $is_open :: doc("rust crates/kernel/src/settings.rs:149-151 settings::is_open -- Whether the definition lets a level hold an override that is read: the definition allows the level and no lock closes it. A lock of the platform leaves the platform level and a lock of the tenant leaves the platform and tenant levels (D-5043).").

def $is_setting_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_setting_change(Change) := case(Change, [
    [_, _] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_, _, _, _, _, _] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(true)),
    [_] => lit(bool(true)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_, _, _] => lit(bool(false)),
    [_, _, _, _] => lit(bool(false)),
    [_, _, _, _, _, _] => lit(bool(false)),
    [_, _] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false)),
    [_] => lit(bool(false))
]).
note $is_setting_change :: doc("rust crates/kernel/src/settings.rs:779-784 settings::is_setting_change -- Whether a schema change edits a setting definition.").

def $may_read :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], bool)).
$may_read(Tenant, Principal) := hole(bool, "crates/kernel/src/settings.rs:407").
note $may_read :: doc("rust crates/kernel/src/settings.rs:407-418 settings::may_read -- Whether the principal may read settings at all (SET-010, WG-5600): the capability `setting-read`. The platform's account-holder role names it for every signed-in person (boundary.jsonc, roles), and platform roles are not among a tenant's roles, so a signed-in person who is not an automation holds it here; a visitor or the system holds it only through a tenant role that names it, and the signed-in checks of the routes refuse a visitor before this is asked.").

def $open_levels :: arrow(adt(strata.types.SettingDef, []), [], set(adt(strata.types.SettingLevel, []))).
$open_levels(Def) := case(Def, [[_, _, _, _, Levels, _, _, _, _] => app(app(ref(std.set.of_array, [adt(strata.types.SettingLevel, [])]), cmp(adt(strata.types.SettingLevel, []))), app(app(ref(std.array.filter, [adt(strata.types.SettingLevel, [])]), fn(F1, Lv, adt(strata.types.SettingLevel, []), [], bool, app(app(ref(strata.kernel.settings.is_open), Def), Lv))), app(ref(std.set.elements, [adt(strata.types.SettingLevel, [])]), Levels)))]).
note $open_levels :: doc("rust crates/kernel/src/settings.rs:154-160 settings::open_levels -- The levels of a definition that are open (SET-014).").

def $override_key :: arrow(adt(strata.types.SettingId, []), [], arrow(adt(strata.types.SettingLevel, []), [], arrow(str, [], str))).
$override_key(Setting, Level, Subject) :=
    S is case(Setting, [[V] => V]),
    L is case(Level, [[] => lit(str("platform")), [] => lit(str("tenant")), [] => lit(str("team")), [] => lit(str("person"))]),
    prim(strAppend, [S, prim(strAppend, [lit(str("/")), prim(strAppend, [L, prim(strAppend, [lit(str("/")), Subject])])])]).
note $override_key :: doc("rust crates/kernel/src/settings.rs:208-210 settings::override_key -- The key of an override in [`SettingValues::overrides`].").

def $override_of :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.SettingId, []), [], arrow(adt(strata.types.SettingLevel, []), [], arrow(str, [], option(adt(strata.types.SettingOverride, [])))))).
$override_of(Tenant, Setting, Level, Subject) := hole(option(adt(strata.types.SettingOverride, [])), "crates/kernel/src/settings.rs:227").
note $override_of :: doc("rust crates/kernel/src/settings.rs:227-238 settings::override_of -- One override, by setting, level and subject (the tenant, a team or a person).").

def $overrides_of :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.SettingId, []), [], array(adt(strata.types.SettingOverride, [])))).
$overrides_of(Tenant, Setting) := hole(array(adt(strata.types.SettingOverride, [])), "crates/kernel/src/settings.rs:268").
note $overrides_of :: doc("rust crates/kernel/src/settings.rs:268-277 settings::overrides_of [rules: iterator-as-array] -- Every override of a setting, in the order of their keys.").

def $platform_definitions :: arrow(unit, [], array(adt(strata.types.SettingDef, []))).
$platform_definitions(Unit) := prim(arrPush(adt(strata.types.SettingDef, [])), [prim(arrEmpty(adt(strata.types.SettingDef, [])), []), con(strata.types.SettingDef, [], 'SettingDef', [con(strata.types.SettingId, [], 'SettingId', [lit(str("member_names"))]), lit(str("Who sees member names")), con(strata.types.SettingType, [], 'SettingType', [lit(str("string"))]), con(strata.types.Value, [], 'Str', [lit(str("members"))]), app(ref(std.set.singleton, [adt(strata.types.SettingLevel, [])]), con(strata.types.SettingLevel, [], 'Tenant', [])), con(std.Option, [adt(strata.types.SettingLevel, [])], 'None', []), con(std.Option, [adt(strata.types.ProductId, [])], 'None', []), con(std.Option, [str], 'Some', [lit(str("Who may see the display names of the members a view names: members (signed-in readers, the default), everyone (anonymous readers too) or nobody. A reader always sees their own name."))]), con(std.Option, [adt(strata.types.SettingAllowed, [])], 'Some', [con(strata.types.SettingAllowed, [], 'Closed', [prim(arrPush(adt(strata.types.Value, [])), [prim(arrPush(adt(strata.types.Value, [])), [prim(arrPush(adt(strata.types.Value, [])), [prim(arrEmpty(adt(strata.types.Value, [])), []), con(strata.types.Value, [], 'Str', [lit(str("members"))])]), con(strata.types.Value, [], 'Str', [lit(str("everyone"))])]), con(strata.types.Value, [], 'Str', [lit(str("nobody"))])])])])])]).
note $platform_definitions :: doc("rust crates/kernel/src/settings.rs:77-97 settings::platform_definitions -- The definitions the platform owns (SET-005, WG-5600): every tenant has them whatever its own schema holds, a tenant's value at their levels is an override like any other, and a tenant cannot define a setting of the same name (SET-003).").

def $platform_value_problem :: arrow(adt(strata.types.Value, []), [], option(str)).
$platform_value_problem(Null()) := hole(option(str), "crates/kernel/src/settings.rs:129 Null").
$platform_value_problem(Bool(Value2)) := hole(option(str), "crates/kernel/src/settings.rs:128 Bool").
$platform_value_problem(Int(Value2)) := hole(option(str), "crates/kernel/src/settings.rs:128 Int").
$platform_value_problem(Str(Value2)) := hole(option(str), "crates/kernel/src/settings.rs:128 Str").
$platform_value_problem(Time(Value2)) := hole(option(str), "crates/kernel/src/settings.rs:129 Time").
$platform_value_problem(Ref(Value2)) := hole(option(str), "crates/kernel/src/settings.rs:129 Ref").
$platform_value_problem(List(Value2)) := hole(option(str), "crates/kernel/src/settings.rs:129 List").
note $platform_value_problem :: doc("rust crates/kernel/src/settings.rs:126-134 settings::platform_value_problem -- Why a value may not be the platform level of a setting, or `None`: the platform's value is a flag, a whole number or text, and within the limits of a value (SET-021). Whether it is of the type of a tenant's definition is decided where the tenant's definition is read.").

def $rank :: arrow(adt(strata.types.SettingLevel, []), [], u8).
$rank(Level) := case(Level, [[] => lit(u8(0)), [] => lit(u8(1)), [] => lit(u8(2)), [] => lit(u8(3))]).
note $rank :: doc("rust crates/kernel/src/settings.rs:137-144 settings::rank -- The place of a level from the least to the most specific.").

def $refuse :: arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))))).
$refuse(Passed, Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/settings.rs:895").
note $refuse :: doc("rust crates/kernel/src/settings.rs:895-899 settings::refuse -- A refusal that names the check that failed after the checks that passed.").

def $resolve :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.SettingId, []), [], adt(strata.types.Result, [adt(strata.types.SettingResolution, []), adt(strata.types.DomainError, [])])))).
$resolve(Tenant, Principal, Setting) := hole(adt(strata.types.Result, [adt(strata.types.SettingResolution, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/settings.rs:283").
note $resolve :: doc("rust crates/kernel/src/settings.rs:283-289 settings::resolve -- The value of a setting for a principal and the level it came from (SET-010 to SET-014). An anonymous principal and the system have no person and no team, so they are answered from the tenant level and the default (SET-013). The platform level is absent: see the module notes.").

def $resolve_all :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], array(adt(strata.types.SettingResolution, [])))).
$resolve_all(Tenant, Principal) := hole(array(adt(strata.types.SettingResolution, [])), "crates/kernel/src/settings.rs:375").
note $resolve_all :: doc("rust crates/kernel/src/settings.rs:375-377 settings::resolve_all -- Every setting of the tenant resolved for a principal, in the order of the setting ids.").

def $resolve_all_with :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(map(adt(strata.types.SettingId, []), adt(strata.kernel.settings.PlatformLevel, [])), [], array(adt(strata.types.SettingResolution, []))))).
$resolve_all_with(Tenant, Principal, Platform) := hole(array(adt(strata.types.SettingResolution, [])), "crates/kernel/src/settings.rs:380").
note $resolve_all_with :: doc("rust crates/kernel/src/settings.rs:380-389 settings::resolve_all_with [rules: alias-expanded] -- [`resolve_all`] with the platform level the control plane holds (see [`resolve_with`]).").

def $resolve_definition :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.SettingDef, []), [], arrow(adt(strata.types.Principal, []), [], arrow(map(adt(strata.types.SettingId, []), adt(strata.kernel.settings.PlatformLevel, [])), [], adt(strata.types.SettingResolution, []))))).
$resolve_definition(Tenant, Def, Principal, Platform) := hole(adt(strata.types.SettingResolution, []), "crates/kernel/src/settings.rs:305").
note $resolve_definition :: doc("rust crates/kernel/src/settings.rs:305-372 settings::resolve_definition [rules: alias-expanded, loop-as-recursion] [loops: L326 for carries found: option(tuple(adt(strata.types.SettingSource, []), option(adt(strata.types.TeamId, [])), adt(strata.types.Value, []))); exits exhausted, break, continue] -- [`resolve_with`] for a definition already found.").

def $resolve_for :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.SettingId, []), [], adt(strata.types.Result, [adt(strata.types.SettingResolution, []), adt(strata.types.DomainError, [])])))).
$resolve_for(Tenant, Person, Setting) := hole(adt(strata.types.Result, [adt(strata.types.SettingResolution, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/settings.rs:491").
note $resolve_for :: doc("rust crates/kernel/src/settings.rs:491-497 settings::resolve_for -- The setting of a recipient, for the platform component that renders a message for them (CT-816, SET-1541): the answer the recipient would get from [`resolve`]. The call is the platform's own and is gated by the capability `setting-resolve-for`, which only a service holds; no tenant principal reaches it. The recipient must be a person of the tenant: a member, or a person a team names.").

def $resolve_for_with :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.SettingId, []), [], arrow(map(adt(strata.types.SettingId, []), adt(strata.kernel.settings.PlatformLevel, [])), [], adt(strata.types.Result, [adt(strata.types.SettingResolution, []), adt(strata.types.DomainError, [])]))))).
$resolve_for_with(Tenant, Person, Setting, Platform) := hole(adt(strata.types.Result, [adt(strata.types.SettingResolution, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/settings.rs:500").
note $resolve_for_with :: doc("rust crates/kernel/src/settings.rs:500-517 settings::resolve_for_with [rules: alias-expanded] -- [`resolve_for`] with the platform level the control plane holds (see [`resolve_with`]).").

def $resolve_with :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.SettingId, []), [], arrow(map(adt(strata.types.SettingId, []), adt(strata.kernel.settings.PlatformLevel, [])), [], adt(strata.types.Result, [adt(strata.types.SettingResolution, []), adt(strata.types.DomainError, [])]))))).
$resolve_with(Tenant, Principal, Setting, Platform) := hole(adt(strata.types.Result, [adt(strata.types.SettingResolution, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/settings.rs:294").
note $resolve_with :: doc("rust crates/kernel/src/settings.rs:294-302 settings::resolve_with [rules: alias-expanded] -- [`resolve`] with the platform level the control plane holds: the value of the platform is read after the tenant's and before the default, when the definition opens the platform level and the value is of its type, and `platform_revision` of the answer is its revision.").

def $schema_change_effects :: arrow(adt(strata.types.TenantState, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], adt(strata.types.Result, [adt(strata.kernel.settings.SchemaEffects, []), str]))).
$schema_change_effects(Tenant, Changes) := hole(adt(strata.types.Result, [adt(strata.kernel.settings.SchemaEffects, []), str]), "crates/kernel/src/settings.rs:821").
note $schema_change_effects :: doc("rust crates/kernel/src/settings.rs:821-883 settings::schema_change_effects [rules: loop-as-recursion] [loops: L830 for carries types: map(adt(strata.types.SettingId, []), option(str)), emptied: set(adt(strata.types.SettingId, [])), effects: adt(strata.kernel.settings.SchemaEffects, []), revisions: map(adt(strata.types.SettingId, []), u64); exits exhausted, continue, return | L854 for (nested 1) carries effects: adt(strata.kernel.settings.SchemaEffects, []); exits exhausted | L877 for carries effects: adt(strata.kernel.settings.SchemaEffects, []); exits exhausted] -- The overrides, the revisions and the events that a list of schema changes brings with it, or why the changes are refused: the type of a definition does not change while an override of the setting exists (SET-004); removing a definition removes its overrides, because an override without a definition has no type and no level; a change of a definition raises the revision of the setting at the tenant and is an event that names the setting, the tenant level and the tenant (SET-051, D-5048).").

def $shareable :: arrow(array(adt(strata.kernel.settings.CopyDependency, [])), [], bool).
$shareable(Dependencies) := hole(bool, "crates/kernel/src/settings.rs:586").
note $shareable :: doc("rust crates/kernel/src/settings.rs:586-590 settings::shareable -- Whether a copy with these dependencies may be shared between readers: it may unless a value comes from the override of a person (SET-052).").

def $tenant_revision :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.SettingId, []), [], u64)).
$tenant_revision(Tenant, Setting) := hole(u64, "crates/kernel/src/settings.rs:258").
note $tenant_revision :: doc("rust crates/kernel/src/settings.rs:258-265 settings::tenant_revision -- The revision of a setting at the tenant (SET-051): zero until its first change.").

def $type_problem :: arrow(str, [], arrow(adt(strata.types.Value, []), [], option(tuple(adt(strata.types.ErrorKind, []), str)))).
$type_problem(Ty, Value) := hole(option(tuple(adt(strata.types.ErrorKind, []), str)), "crates/kernel/src/settings.rs:170").
note $type_problem :: doc("rust crates/kernel/src/settings.rs:170-194 settings::type_problem -- Why a value is not a value of a setting type, or `None` when it is (D-5046, SET-021). The types are `bool`, `i64`, `string` and `timestamp`, and the id of a declared type of kind id, scalar or enum ([`crate::declared_types`]), whose values are text that decodes as the type. `f64` is not held: the kernel's value algebra has no float, and one could not be added without giving up the equality, the order and the hash of every value (D-7901). The kind of the refusal comes with the text: `TypeMismatch` for a value of another type or a type that is not held, `LimitExceeded` for a value past the stated maximums.").

def $unknown_setting :: arrow(adt(strata.types.SettingId, []), [], adt(strata.types.DomainError, [])).
$unknown_setting(Setting) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/settings.rs:598").
note $unknown_setting :: doc("rust crates/kernel/src/settings.rs:598-602 settings::unknown_setting").

def $unknown_type :: arrow(str, [], str).
$unknown_type(Ty) := hole(str, "crates/kernel/src/settings.rs:196").
note $unknown_type :: doc("rust crates/kernel/src/settings.rs:196-205 settings::unknown_type").

def $view_argument_problem :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SettingId, []), [], option(str))).
$view_argument_problem(Schema, Setting) := hole(option(str), "crates/kernel/src/settings.rs:594").
note $view_argument_problem :: doc("rust crates/kernel/src/settings.rs:594-596 settings::view_argument_problem -- The problem with a setting a view argument names, or `None` when the tenant defines it (SET-1540).").

def $views_for :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(map(adt(strata.types.SettingId, []), adt(strata.kernel.settings.PlatformLevel, [])), [], array(adt(strata.kernel.settings.SettingView, []))))).
$views_for(Tenant, Principal, Platform) := hole(array(adt(strata.kernel.settings.SettingView, [])), "crates/kernel/src/settings.rs:436").
note $views_for :: doc("rust crates/kernel/src/settings.rs:436-484 settings::views_for [rules: alias-expanded] -- Every setting the principal may see, with what the principal reads and may write (WG-5600). Only a signed-in person writes, and a level is writable when the definition opens it, it is not the platform's, and the principal holds its write capability.").

def $write_capability :: arrow(adt(strata.types.SettingLevel, []), [], option(str)).
$write_capability(Platform()) := hole(option(str), "crates/kernel/src/settings.rs:395 Platform").
$write_capability(Tenant()) := hole(option(str), "crates/kernel/src/settings.rs:396 Tenant").
$write_capability(Team()) := hole(option(str), "crates/kernel/src/settings.rs:397 Team").
$write_capability(Person()) := hole(option(str), "crates/kernel/src/settings.rs:398 Person").
note $write_capability :: doc("rust crates/kernel/src/settings.rs:393-400 settings::write_capability -- The capability that writes at a level. The platform level has none: the control plane writes it (SET-030).").

def $write_setting :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.SettingId, []), [], arrow(adt(strata.types.SettingLevel, []), [], arrow(option(adt(strata.types.TeamId, [])), [], arrow(option(adt(strata.types.Value, [])), [], arrow(u64, [], adt(strata.types.Result, [adt(strata.kernel.settings.SettingDecision, []), adt(strata.types.DomainError, [])])))))))).
$write_setting(Tenant, Ctx, Setting, Level, Team, Value, ExpectedRevision) := hole(adt(strata.types.Result, [adt(strata.kernel.settings.SettingDecision, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/settings.rs:917").
note $write_setting :: doc("rust crates/kernel/src/settings.rs:917-1135 settings::write_setting -- Decide the write of one override (D-5044, D-5045, SET-020 to SET-034): set it to `value`, or remove it when there is none. `expected_revision` is the revision the caller read the override at, zero for an override that does not exist. Only a signed-in person writes. The tenant level needs the capability `setting-write-tenant` and the team level `setting-write-team`, which the owner holds. The person level is the caller's own, whatever role the caller holds: it takes no subject, so no other person's value can be named (SET-034); the capability `setting-write-person`, which every signed-in person holds, is checked at the gateway with the session. The platform level is written by the control plane and is refused here. Refused with `Unauthorized` for a caller who may not, `UnknownObject` for a setting that is not defined, `InvalidIntent` for a level the definition does not allow or that a lock closes, for the platform level and for a team that does not exist, `TypeMismatch` for a value of another type, `VersionConflict` for another revision, and `LimitExceeded` past the most overrides a tenant holds.").

