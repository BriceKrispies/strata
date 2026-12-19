module strata.kernel.ui.

def $MAX_TEXT :: arrow(unit, [], int).
$MAX_TEXT(Unit) := lit(int(200)).
note $MAX_TEXT :: doc("rust crates/kernel/src/ui.rs:47-47 ui::MAX_TEXT [rules: const-as-unit-arrow, usize-as-int] -- The longest title or label an element may carry, in bytes.").

def $NOTICE_KINDS :: arrow(unit, [], array(str)).
$NOTICE_KINDS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("upsert"))]), lit(str("remove"))]), lit(str("schema"))]), lit(str("membership"))]).
note $NOTICE_KINDS :: doc("rust crates/kernel/src/ui.rs:44-44 ui::NOTICE_KINDS [rules: const-as-unit-arrow] -- The notice kinds of the live protocol a binding may listen to (docs/protocol.md).").

def $action_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.UiAction, []), [], arrow(map(str, adt(strata.types.UiScreen, [])), [], arrow(map(str, adt(strata.types.UiForm, [])), [], arrow(array(str), [], array(str))))))).
$action_problems(Schema, Id, Action, Screens, Forms, Problems) := hole(array(str), "crates/kernel/src/ui.rs:307").
note $action_problems :: doc("rust crates/kernel/src/ui.rs:307-412 ui::action_problems [rules: loop-as-recursion, mut-threading] [loops: L360 for carries problems: array(str); exits exhausted]").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/ui.rs:68").
note $apply :: doc("rust crates/kernel/src/ui.rs:68-89 ui::apply [rules: mut-threading] -- Apply one change of this module to a working copy and describe it.").

def $display_applies :: arrow(adt(strata.types.UiDisplayType, []), [], arrow(adt(strata.types.FieldType, []), [], bool)).
$display_applies(Display, Ty) := hole(bool, "crates/kernel/src/ui.rs:449").
note $display_applies :: doc("rust crates/kernel/src/ui.rs:449-466 ui::display_applies -- Whether a display type applies to a field of this type (docs/design-system.md, Display types).").

def $element :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(adt(strata.types.UiElement, [])))).
$element(Schema, Id) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ui, _, _, _, _] => case(Ui, [[] => con(std.Option, [adt(strata.types.UiElement, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [str, adt(strata.types.UiElement, [])]), cmp(str)), M), Id)])]).
note $element :: doc("rust crates/kernel/src/ui.rs:63-65 ui::element -- One element, by id.").

def $elements :: arrow(adt(strata.types.TenantSchema, []), [], array(tuple(str, adt(strata.types.UiElement, [])))).
$elements(Schema) := hole(array(tuple(str, adt(strata.types.UiElement, []))), "crates/kernel/src/ui.rs:58").
note $elements :: doc("rust crates/kernel/src/ui.rs:58-60 ui::elements [rules: iterator-as-array] -- The interface elements of a schema, by id; empty when it holds none.").

def $form_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.UiForm, []), [], arrow(map(str, adt(strata.types.UiScreen, [])), [], arrow(array(str), [], array(str)))))).
$form_problems(Schema, Id, Form, Screens, Problems) := hole(array(str), "crates/kernel/src/ui.rs:229").
note $form_problems :: doc("rust crates/kernel/src/ui.rs:229-286 ui::form_problems [rules: loop-as-recursion, mut-threading] [loops: L251 for carries problems: array(str), names: ?; exits exhausted]").

def $forms :: arrow(adt(strata.types.TenantSchema, []), [], map(str, adt(strata.types.UiForm, []))).
$forms(Schema) := hole(map(str, adt(strata.types.UiForm, [])), "crates/kernel/src/ui.rs:149").
note $forms :: doc("rust crates/kernel/src/ui.rs:149-156 ui::forms -- The forms of the schema, by id.").

def $is_name :: arrow(str, [], bool).
$is_name(Name) := hole(bool, "crates/kernel/src/ui.rs:94").
note $is_name :: doc("rust crates/kernel/src/ui.rs:94-99 ui::is_name -- Whether `name` is the id of an element, a field or a parameter: lower-case letters, digits and underscores, beginning with a letter, at most 64 bytes (the pattern of the ids of a product, D-6582).").

def $is_ui_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_ui_change(DefineObject(Id, Label)) := lit(bool(false)).
$is_ui_change(DefineField(Object, Field)) := lit(bool(false)).
$is_ui_change(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_ui_change(RemoveField(Object, Field)) := lit(bool(false)).
$is_ui_change(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_ui_change(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_ui_change(DefineRole(Value)) := lit(bool(false)).
$is_ui_change(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_ui_change(DefinePolicy(Value)) := lit(bool(false)).
$is_ui_change(RemovePolicy(Value)) := lit(bool(false)).
$is_ui_change(DefineWorkflow(Value)) := lit(bool(false)).
$is_ui_change(RemoveWorkflow(Value)) := lit(bool(false)).
$is_ui_change(DefineQuery(Value)) := lit(bool(false)).
$is_ui_change(RemoveQuery(Value)) := lit(bool(false)).
$is_ui_change(DefineView(Value)) := lit(bool(false)).
$is_ui_change(RemoveView(Value)) := lit(bool(false)).
$is_ui_change(DefineTrigger(Value)) := lit(bool(false)).
$is_ui_change(RemoveTrigger(Value)) := lit(bool(false)).
$is_ui_change(DefineAutomation(Value)) := lit(bool(false)).
$is_ui_change(RemoveAutomation(Value)) := lit(bool(false)).
$is_ui_change(DefineOperation(Value)) := lit(bool(false)).
$is_ui_change(RemoveOperation(Value)) := lit(bool(false)).
$is_ui_change(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_ui_change(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_ui_change(DefineSetting(Value)) := lit(bool(false)).
$is_ui_change(RemoveSetting(Value)) := lit(bool(false)).
$is_ui_change(DefineCapability(Value)) := lit(bool(false)).
$is_ui_change(RemoveCapability(Value)) := lit(bool(false)).
$is_ui_change(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_ui_change(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_ui_change(SetLedgerLimit(Value)) := lit(bool(false)).
$is_ui_change(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_ui_change(SetRetention(Object, Retention)) := lit(bool(false)).
$is_ui_change(ClearRetention(Object)) := lit(bool(false)).
$is_ui_change(SetPublication(Object, Publication)) := lit(bool(false)).
$is_ui_change(ClearPublication(Object)) := lit(bool(false)).
$is_ui_change(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_ui_change(ClearLanguageField(Object)) := lit(bool(false)).
$is_ui_change(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_ui_change(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_ui_change(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_ui_change(RemoveRole(Value)) := lit(bool(false)).
$is_ui_change(DefineMailTemplate(Value)) := lit(bool(false)).
$is_ui_change(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_ui_change(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_ui_change(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_ui_change(DefineToken(Value)) := lit(bool(false)).
$is_ui_change(RemoveToken(Value)) := lit(bool(false)).
$is_ui_change(RecordProduct(Value)) := lit(bool(false)).
$is_ui_change(RemoveProduct(Value)) := lit(bool(false)).
$is_ui_change(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_ui_change(ClearSearchable(Object)) := lit(bool(false)).
$is_ui_change(SetAppendOnly(Object)) := lit(bool(false)).
$is_ui_change(RenameField(Object, From, To)) := lit(bool(false)).
$is_ui_change(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_ui_change(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_ui_change(DefineUiElement(Id, Element)) := lit(bool(true)).
$is_ui_change(RemoveUiElement(Value)) := lit(bool(true)).
$is_ui_change(DefineHoldRule(Value)) := lit(bool(false)).
$is_ui_change(RemoveHoldRule(Value)) := lit(bool(false)).
$is_ui_change(DefineSeparation(Value)) := lit(bool(false)).
$is_ui_change(RemoveSeparation(Value)) := lit(bool(false)).
note $is_ui_change :: doc("rust crates/kernel/src/ui.rs:50-55 ui::is_ui_change -- Whether `change` is one this module applies.").

def $line_problem :: arrow(str, [], arrow(bool, [], option(str))).
$line_problem(Text, Empty) := hole(option(str), "crates/kernel/src/ui.rs:103").
note $line_problem :: doc("rust crates/kernel/src/ui.rs:103-113 ui::line_problem -- The first reason a one-line text (a title, a label) is not one, or `None`. An empty text is allowed where `empty` says so.").

def $live_problems :: arrow(str, [], arrow(adt(strata.types.UiLiveBinding, []), [], arrow(map(str, adt(strata.types.UiScreen, [])), [], arrow(array(str), [], array(str))))).
$live_problems(Id, Live, Screens, Problems) := hole(array(str), "crates/kernel/src/ui.rs:414").
note $live_problems :: doc("rust crates/kernel/src/ui.rs:414-446 ui::live_problems [rules: loop-as-recursion, mut-threading] [loops: L429 for carries problems: array(str); exits exhausted]").

def $message_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.UiErrorMessage, []), [], arrow(array(str), [], array(str))))).
$message_problems(Schema, Id, Message, Problems) := hole(array(str), "crates/kernel/src/ui.rs:561").
note $message_problems :: doc("rust crates/kernel/src/ui.rs:561-582 ui::message_problems [rules: loop-as-recursion, mut-threading] [loops: L571 for carries problems: array(str); exits exhausted]").

def $operation_inputs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(set(str)))).
$operation_inputs(Schema, Operation) := hole(option(set(str)), "crates/kernel/src/ui.rs:159").
note $operation_inputs :: doc("rust crates/kernel/src/ui.rs:159-166 ui::operation_inputs -- The inputs of the operation `operation`, or `None` when the tenant has no such operation.").

def $outcome_problems :: arrow(str, [], arrow(adt(strata.types.UiOutcome, []), [], arrow(map(str, adt(strata.types.UiScreen, [])), [], arrow(array(str), [], array(str))))).
$outcome_problems(At, Outcome, Screens, Problems) := hole(array(str), "crates/kernel/src/ui.rs:168").
note $outcome_problems :: doc("rust crates/kernel/src/ui.rs:168-188 ui::outcome_problems [rules: mut-threading]").

def $person_fields :: arrow(adt(strata.types.TenantSchema, []), [], map(adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, [])))).
$person_fields(Schema) := hole(map(adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))), "crates/kernel/src/ui.rs:470").
note $person_fields :: doc("rust crates/kernel/src/ui.rs:470-486 ui::person_fields [rules: loop-as-recursion] [loops: L474 for carries out: ?; exits exhausted | L476 for (nested 1) carries out: ?; exits exhausted] -- The presentations of the schema by the object type they describe, and for each the fields that are drawn as a person. Read by the view path to decide which values are principals.").

def $presentation_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], option(adt(strata.types.UiPresentation, [])))).
$presentation_of(Schema, Object) := hole(option(adt(strata.types.UiPresentation, [])), "crates/kernel/src/ui.rs:489").
note $presentation_of :: doc("rust crates/kernel/src/ui.rs:489-497 ui::presentation_of -- The presentation of an object type, when the tenant has one.").

def $presentation_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.UiPresentation, []), [], arrow(set(str), [], arrow(array(str), [], tuple(set(str), array(str))))))).
$presentation_problems(Schema, Id, Presentation, Seen, Problems) := hole(tuple(set(str), array(str)), "crates/kernel/src/ui.rs:499").
note $presentation_problems :: doc("rust crates/kernel/src/ui.rs:499-559 ui::presentation_problems [rules: loop-as-recursion, mut-threading] [loops: L533 for carries problems: array(str); exits exhausted, continue]").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/ui.rs:585").
note $problems :: doc("rust crates/kernel/src/ui.rs:585-609 ui::problems [rules: loop-as-recursion, mut-threading] [loops: L590 for carries problems: array(str); exits exhausted] -- Every problem of the interface elements of `schema`, appended to `problems`.").

def $route_params :: arrow(str, [], adt(strata.types.Result, [array(str), str])).
$route_params(Route) := hole(adt(strata.types.Result, [array(str), str]), "crates/kernel/src/ui.rs:116").
note $route_params :: doc("rust crates/kernel/src/ui.rs:116-136 ui::route_params [rules: loop-as-recursion] [loops: L124 for carries params: array(str); exits exhausted, return] -- The parameters of a route (`/a/:slug` has `slug`), or the reason it is not a route.").

def $row_fields :: arrow(adt(strata.types.TenantSchema, []), [], arrow(option(adt(strata.types.UiScreen, [])), [], arrow(str, [], option(set(str))))).
$row_fields(Schema, Screen, Section) := hole(option(set(str)), "crates/kernel/src/ui.rs:290").
note $row_fields :: doc("rust crates/kernel/src/ui.rs:290-305 ui::row_fields -- The fields of the object type a list section of a screen's view reads, or `None` when the screen, the view or the section does not exist.").

def $screen_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.UiScreen, []), [], arrow(map(str, str), [], arrow(array(str), [], tuple(map(str, str), array(str))))))).
$screen_problems(Schema, Id, Screen, Routes, Problems) := hole(tuple(map(str, str), array(str)), "crates/kernel/src/ui.rs:190").
note $screen_problems :: doc("rust crates/kernel/src/ui.rs:190-227 ui::screen_problems [rules: loop-as-recursion, mut-threading] [loops: L222 for carries problems: array(str); exits exhausted]").

def $screens :: arrow(adt(strata.types.TenantSchema, []), [], map(str, adt(strata.types.UiScreen, []))).
$screens(Schema) := hole(map(str, adt(strata.types.UiScreen, [])), "crates/kernel/src/ui.rs:139").
note $screens :: doc("rust crates/kernel/src/ui.rs:139-146 ui::screens -- The screens of the schema, by id.").

