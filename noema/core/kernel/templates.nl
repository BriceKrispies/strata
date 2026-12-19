module strata.kernel.templates.

type $TemplateEntry :: TemplateEntry(kind: adt(strata.types.EntityKind, []), id: adt(strata.types.TemplateId, []), head: str, body: str).
derive $TemplateEntry :: [eq].
note $TemplateEntry :: doc("rust crates/kernel/src/templates.rs:264 templates::TemplateEntry -- One template of the schema, as [`list`] shows it.").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/templates.rs:63").
note $apply :: doc("rust crates/kernel/src/templates.rs:63-106 templates::apply [rules: mut-threading] -- Apply one change of this module to a working copy and describe it.").

def $is_name :: arrow(str, [], bool).
$is_name(Name) := hole(bool, "crates/kernel/src/templates.rs:110").
note $is_name :: doc("rust crates/kernel/src/templates.rs:110-115 templates::is_name -- Whether `name` is a template id or a token name: lower-case letters, digits and underscores, beginning with a letter, at most 64 bytes (the pattern of the ids of a product, D-6582).").

def $is_template_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_template_change(Change) := hole(bool, "crates/kernel/src/templates.rs:39").
note $is_template_change :: doc("rust crates/kernel/src/templates.rs:39-49 templates::is_template_change -- Whether `change` is one this module applies.").

def $line_problem :: arrow(str, [], option(str)).
$line_problem(Text) := hole(option(str), "crates/kernel/src/templates.rs:118").
note $line_problem :: doc("rust crates/kernel/src/templates.rs:118-128 templates::line_problem -- The first reason a one-line text (a subject or a title) is not one, or `None`.").

def $list :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.kernel.templates.TemplateEntry, []))).
$list(Schema) := hole(array(adt(strata.kernel.templates.TemplateEntry, [])), "crates/kernel/src/templates.rs:275").
note $list :: doc("rust crates/kernel/src/templates.rs:275-296 templates::list -- Every template of the schema, mail templates first, each kind in id order.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/templates.rs:175").
note $problems :: doc("rust crates/kernel/src/templates.rs:175-260 templates::problems [rules: mut-threading] -- The problems of the templates and tokens of a schema (EML-012, NTF-1570, CTK-001, CTK-002): each is stored under its own id; a template id is not used by a mail template and a notice template both; a template has a one-line subject or title and a body that is JSON text; a token has a name and an expression that parses; and no automation step sends a notice template as mail or creates a notice from a mail template.").

def $template_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.TemplateId, []), [], arrow(adt(strata.types.TemplateId, []), [], arrow(tuple(str, str), [], arrow(str, [], arrow(array(str), [], array(str)))))))).
$template_problems(Schema, Kind, Key, Id, Head, Body, Problems) := hole(array(str), "crates/kernel/src/templates.rs:130").
note $template_problems :: doc("rust crates/kernel/src/templates.rs:130-168 templates::template_problems [rules: mut-threading]").

def $tokens :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.TokenDecl, []))).
$tokens(Schema) := hole(array(adt(strata.types.TokenDecl, [])), "crates/kernel/src/templates.rs:299").
note $tokens :: doc("rust crates/kernel/src/templates.rs:299-301 templates::tokens -- Every token of the schema, in name order.").

