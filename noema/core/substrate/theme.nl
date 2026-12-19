module strata.substrate.theme.

type $Theme :: Theme(accent: str, paper: str, theme: str).
derive $Theme :: [eq].
note $Theme :: doc("rust crates/substrate/src/theme.rs:64 theme::Theme -- A resolved theme: every member is one of the names above.").

def $ACCENTS :: arrow(unit, [], array(str)).
$ACCENTS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("moss"))]), lit(str("clay"))]), lit(str("ink"))]), lit(str("ochre"))]), lit(str("plum"))]).
note $ACCENTS :: doc("rust crates/substrate/src/theme.rs:14-14 theme::ACCENTS [rules: const-as-unit-arrow]").

def $PAPERS :: arrow(unit, [], array(str)).
$PAPERS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("linen"))]), lit(str("stone"))]), lit(str("chalk"))]).
note $PAPERS :: doc("rust crates/substrate/src/theme.rs:15-15 theme::PAPERS [rules: const-as-unit-arrow]").

def $THEMES :: arrow(unit, [], array(str)).
$THEMES(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("fieldnotes"))]), lit(str("neutral"))]).
note $THEMES :: doc("rust crates/substrate/src/theme.rs:17-17 theme::THEMES [rules: const-as-unit-arrow] -- The design-system presets of specifications/ui-catalogue.jsonc. The first is the default.").

def $THEME_SETTING :: arrow(unit, [], str).
$THEME_SETTING(Unit) := lit(str("ui_theme")).
note $THEME_SETTING :: doc("rust crates/substrate/src/theme.rs:22-22 theme::THEME_SETTING [rules: const-as-unit-arrow] -- The tenant setting that holds the design-system preset of a tenant that has no settings record of its own to say (D-DS-15). The tenant document's `theme` defines it, with the preset as its default, and the owner may change it at the tenant level.").

def $Theme.default.default :: arrow(unit, [], adt(strata.substrate.theme.Theme, [])).
$Theme.default.default(Unit) := hole(adt(strata.substrate.theme.Theme, []), "crates/substrate/src/theme.rs:78").
note $Theme.default.default :: doc("rust crates/substrate/src/theme.rs:78-84 theme::Theme::default [rules: std-trait-as-functions]").

def $is_default_theme :: arrow(str, [], bool).
$is_default_theme(Theme) := hole(bool, "crates/substrate/src/theme.rs:73").
note $is_default_theme :: doc("rust crates/substrate/src/theme.rs:73-75 theme::is_default_theme").

def $known_theme :: arrow(str, [], option(str)).
$known_theme(Name) := hole(option(str), "crates/substrate/src/theme.rs:58").
note $known_theme :: doc("rust crates/substrate/src/theme.rs:58-60 theme::known_theme -- The preset of that name, when there is one.").

def $pick :: arrow(array(str), [], arrow(option(adt(strata.types.Value, [])), [], option(str))).
$pick(Allowed, Value) := hole(option(str), "crates/substrate/src/theme.rs:87").
note $pick :: doc("rust crates/substrate/src/theme.rs:87-90 theme::pick").

def $record_theme :: arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], option(str)).
$record_theme(Fields) := hole(option(str), "crates/substrate/src/theme.rs:52").
note $record_theme :: doc("rust crates/substrate/src/theme.rs:52-55 theme::record_theme -- The preset a settings record names in its `theme` field, when it names one of [`THEMES`].").

def $resolve :: arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], tuple(adt(strata.substrate.theme.Theme, []), array(str))).
$resolve(Fields) := hole(tuple(adt(strata.substrate.theme.Theme, []), array(str)), "crates/substrate/src/theme.rs:94").
note $resolve :: doc("rust crates/substrate/src/theme.rs:94-113 theme::resolve -- Resolve a theme from a settings record's fields (`accent`, `paper`, `theme`). Returns the theme and the names of any settings that were present but not in the schema.").

def $setting_def :: arrow(str, [], adt(strata.types.Result, [adt(strata.types.SettingDef, []), str])).
$setting_def(Theme) := hole(adt(strata.types.Result, [adt(strata.types.SettingDef, []), str]), "crates/substrate/src/theme.rs:25").
note $setting_def :: doc("rust crates/substrate/src/theme.rs:25-41 theme::setting_def -- The definition of [`THEME_SETTING`] with `theme` as its value, or why the name is not a preset.").

def $tenant_theme :: arrow(adt(strata.types.TenantState, []), [], option(str)).
$tenant_theme(Tenant) := hole(option(str), "crates/substrate/src/theme.rs:45").
note $tenant_theme :: doc("rust crates/substrate/src/theme.rs:45-49 theme::tenant_theme -- The preset the tenant's own configuration names, or `None` when it names none or a name outside [`THEMES`].").

