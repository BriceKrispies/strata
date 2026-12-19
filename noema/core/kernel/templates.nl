module strata.kernel.templates.

type $TemplateEntry :: TemplateEntry(kind: adt(strata.types.EntityKind, []), id: adt(strata.types.TemplateId, []), head: str, body: str).
derive $TemplateEntry :: [eq].
note $TemplateEntry :: doc("rust crates/kernel/src/templates.rs:264 templates::TemplateEntry -- One template of the schema, as [`list`] shows it.").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/templates.rs:63").
note $apply :: doc("rust crates/kernel/src/templates.rs:63-106 templates::apply [rules: mut-threading] -- Apply one change of this module to a working copy and describe it.").

def $is_name :: arrow(str, [], bool).
$is_name(Name) := ( prim(intLt, [lit(int(64)), prim(strByteLen, [Name])]) -> lit(bool(false)) ; ( prim(intLt, [app(ref(std.str.char_len), Name), lit(int(1))]) -> lit(bool(false)) ; ( app(ref(std.char.is_ascii_lower), app(app(ref(std.str.char_at), Name), lit(int(0)))) -> app(app(ref(std.str.all_chars), Name), fn(_, Ch, char, [], bool, ( app(ref(std.char.is_ascii_lower), Ch) -> lit(bool(true)) ; ( app(ref(std.char.is_ascii_digit), Ch) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), Ch), lit(int(95))]) ) ))) ; lit(bool(false)) ) ) ).
note $is_name :: doc("rust crates/kernel/src/templates.rs:110-115 templates::is_name -- Whether `name` is a template id or a token name: lower-case letters, digits and underscores, beginning with a letter, at most 64 bytes (the pattern of the ids of a product, D-6582).").

def $is_template_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_template_change(DefineObject(Id, Label)) := lit(bool(false)).
$is_template_change(DefineField(Object, Field)) := lit(bool(false)).
$is_template_change(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_template_change(RemoveField(Object, Field)) := lit(bool(false)).
$is_template_change(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_template_change(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_template_change(DefineRole(Value)) := lit(bool(false)).
$is_template_change(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_template_change(DefinePolicy(Value)) := lit(bool(false)).
$is_template_change(RemovePolicy(Value)) := lit(bool(false)).
$is_template_change(DefineWorkflow(Value)) := lit(bool(false)).
$is_template_change(RemoveWorkflow(Value)) := lit(bool(false)).
$is_template_change(DefineQuery(Value)) := lit(bool(false)).
$is_template_change(RemoveQuery(Value)) := lit(bool(false)).
$is_template_change(DefineView(Value)) := lit(bool(false)).
$is_template_change(RemoveView(Value)) := lit(bool(false)).
$is_template_change(DefineTrigger(Value)) := lit(bool(false)).
$is_template_change(RemoveTrigger(Value)) := lit(bool(false)).
$is_template_change(DefineAutomation(Value)) := lit(bool(false)).
$is_template_change(RemoveAutomation(Value)) := lit(bool(false)).
$is_template_change(DefineOperation(Value)) := lit(bool(false)).
$is_template_change(RemoveOperation(Value)) := lit(bool(false)).
$is_template_change(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_template_change(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_template_change(DefineSetting(Value)) := lit(bool(false)).
$is_template_change(RemoveSetting(Value)) := lit(bool(false)).
$is_template_change(DefineCapability(Value)) := lit(bool(false)).
$is_template_change(RemoveCapability(Value)) := lit(bool(false)).
$is_template_change(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_template_change(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_template_change(SetLedgerLimit(Value)) := lit(bool(false)).
$is_template_change(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_template_change(SetRetention(Object, Retention)) := lit(bool(false)).
$is_template_change(ClearRetention(Object)) := lit(bool(false)).
$is_template_change(SetPublication(Object, Publication)) := lit(bool(false)).
$is_template_change(ClearPublication(Object)) := lit(bool(false)).
$is_template_change(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_template_change(ClearLanguageField(Object)) := lit(bool(false)).
$is_template_change(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_template_change(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_template_change(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_template_change(RemoveRole(Value)) := lit(bool(false)).
$is_template_change(DefineMailTemplate(Value)) := lit(bool(true)).
$is_template_change(RemoveMailTemplate(Value)) := lit(bool(true)).
$is_template_change(DefineNoticeTemplate(Value)) := lit(bool(true)).
$is_template_change(RemoveNoticeTemplate(Value)) := lit(bool(true)).
$is_template_change(DefineToken(Value)) := lit(bool(true)).
$is_template_change(RemoveToken(Value)) := lit(bool(true)).
$is_template_change(RecordProduct(Value)) := lit(bool(false)).
$is_template_change(RemoveProduct(Value)) := lit(bool(false)).
$is_template_change(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_template_change(ClearSearchable(Object)) := lit(bool(false)).
$is_template_change(SetAppendOnly(Object)) := lit(bool(false)).
$is_template_change(RenameField(Object, From, To)) := lit(bool(false)).
$is_template_change(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_template_change(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_template_change(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_template_change(RemoveUiElement(Value)) := lit(bool(false)).
$is_template_change(DefineHoldRule(Value)) := lit(bool(false)).
$is_template_change(RemoveHoldRule(Value)) := lit(bool(false)).
$is_template_change(DefineSeparation(Value)) := lit(bool(false)).
$is_template_change(RemoveSeparation(Value)) := lit(bool(false)).
note $is_template_change :: doc("rust crates/kernel/src/templates.rs:39-49 templates::is_template_change -- Whether `change` is one this module applies.").

def $line_problem :: arrow(str, [], option(str)).
$line_problem(Text) := hole(option(str), "crates/kernel/src/templates.rs:118").
note $line_problem :: doc("rust crates/kernel/src/templates.rs:118-128 templates::line_problem -- The first reason a one-line text (a subject or a title) is not one, or `None`.").

def $list :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.kernel.templates.TemplateEntry, []))).
$list(Schema) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, MT, NT, _, _, _, _, _, _, _] => app(app(ref(std.array.concat, [adt(strata.kernel.templates.TemplateEntry, [])]), case(MT, [[] => prim(arrEmpty(adt(strata.kernel.templates.TemplateEntry, [])), []), [M] => prim(arrMap(adt(std.Tuple2, [adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, [])]), adt(strata.kernel.templates.TemplateEntry, [])), [app(ref(std.map.entries, [adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, [])]), M), fn(F, P, adt(std.Tuple2, [adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, [])]), [], adt(strata.kernel.templates.TemplateEntry, []), case(P, [[Id, D] => case(D, [[_, Subj, Body] => con(strata.kernel.templates.TemplateEntry, [], 'TemplateEntry', [con(strata.types.EntityKind, [], 'MailTemplate', []), Id, Subj, case(Body, [[B] => B])])])]))])])), case(NT, [[] => prim(arrEmpty(adt(strata.kernel.templates.TemplateEntry, [])), []), [M] => prim(arrMap(adt(std.Tuple2, [adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, [])]), adt(strata.kernel.templates.TemplateEntry, [])), [app(ref(std.map.entries, [adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, [])]), M), fn(F, P, adt(std.Tuple2, [adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, [])]), [], adt(strata.kernel.templates.TemplateEntry, []), case(P, [[Id, D] => case(D, [[_, Title, Body] => con(strata.kernel.templates.TemplateEntry, [], 'TemplateEntry', [con(strata.types.EntityKind, [], 'NoticeTemplate', []), Id, Title, case(Body, [[B] => B])])])]))])]))]).
note $list :: doc("rust crates/kernel/src/templates.rs:275-296 templates::list -- Every template of the schema, mail templates first, each kind in id order.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/templates.rs:175").
note $problems :: doc("rust crates/kernel/src/templates.rs:175-260 templates::problems [rules: loop-as-recursion, mut-threading] [loops: L176 for carries problems: array(str); exits exhausted | L196 for carries nothing; exits exhausted | L207 for carries problems: array(str); exits exhausted | L230 for carries problems: array(str); exits exhausted | L231 for (nested 1) carries problems: array(str); exits exhausted, continue] -- The problems of the templates and tokens of a schema (EML-012, NTF-1570, CTK-001, CTK-002): each is stored under its own id; a template id is not used by a mail template and a notice template both; a template has a one-line subject or title and a body that is JSON text; a token has a name and an expression that parses; and no automation step sends a notice template as mail or creates a notice from a mail template.").

def $template_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.TemplateId, []), [], arrow(adt(strata.types.TemplateId, []), [], arrow(tuple(str, str), [], arrow(str, [], arrow(array(str), [], array(str)))))))).
$template_problems(Schema, Kind, Key, Id, Head, Body, Problems) := hole(array(str), "crates/kernel/src/templates.rs:130").
note $template_problems :: doc("rust crates/kernel/src/templates.rs:130-168 templates::template_problems [rules: loop-as-recursion, mut-threading] [loops: L154 for carries problems: array(str); exits exhausted | L157 for carries problems: array(str); exits exhausted]").

def $tokens :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.TokenDecl, []))).
$tokens(Schema) := hole(array(adt(strata.types.TokenDecl, [])), "crates/kernel/src/templates.rs:299").
note $tokens :: doc("rust crates/kernel/src/templates.rs:299-301 templates::tokens -- Every token of the schema, in name order.").

