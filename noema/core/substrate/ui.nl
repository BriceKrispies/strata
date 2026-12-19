module strata.substrate.ui.

type $ManifestEntry :: ManifestEntry(kind: str, id: str, hash: str, route: option(str), view: option(str), title: option(str), layout: option(str), auth: option(str), query: option(array(str))).
derive $ManifestEntry :: [eq].
note $ManifestEntry :: doc("rust crates/substrate/src/ui.rs:60 ui::ManifestEntry -- One entry of the manifest: a part, its hash and, for a screen, what is needed to route to it and to title it.").
type $Manifest :: Manifest(hash: str, schema_version: u64, parts: array(adt(strata.substrate.ui.ManifestEntry, []))).
derive $Manifest :: [eq].
note $Manifest :: doc("rust crates/substrate/src/ui.rs:87 ui::Manifest -- The manifest of a definition.").
type $Definition :: Definition(manifest: adt(strata.substrate.ui.Manifest, []), parts: map(str, adt(strata.types.Json, []))).
derive $Definition :: [eq].
note $Definition :: doc("rust crates/substrate/src/ui.rs:97 ui::Definition -- The definition of a tenant: its manifest and every part, by hash.").
type $Viewer :: Viewer(tenant: adt(strata.types.TenantState, []), principal: adt(strata.types.Principal, []), signed_in: bool, agent: option(adt(strata.types.PrincipalId, []))).
note $Viewer :: doc("rust crates/substrate/src/ui.rs:143 ui::Viewer -- The viewer a definition is narrowed for: the tenant as it is now, the principal, whether the request carried a live session, and the agent acting for the principal, if any (an agent is served what both it and the person may have).").
type $Kept :: Kept(forms: set(str), actions: set(str), screens: set(str)).
note $Kept :: doc("rust crates/substrate/src/ui.rs:297 ui::Kept -- The ids of the forms, actions and screens one viewer is served.").
type $Narrow :: Narrow(viewer: option(adt(strata.substrate.ui.Viewer, [])), kept: option(adt(strata.substrate.ui.Kept, []))).
note $Narrow :: doc("rust crates/substrate/src/ui.rs:304 ui::Narrow -- The viewer a definition is built for and what it keeps; without a viewer everything is kept.").

def $Definition.part :: arrow(adt(strata.substrate.ui.Definition, []), [], arrow(str, [], option(adt(strata.types.Json, [])))).
$Definition.part(Self, Hash) := hole(option(adt(strata.types.Json, [])), "crates/substrate/src/ui.rs:104").
note $Definition.part :: doc("rust crates/substrate/src/ui.rs:104-106 ui::Definition::part -- The part with this hash, when the definition holds one.").

def $ERRORS_ID :: arrow(unit, [], str).
$ERRORS_ID(Unit) := lit(str("errors")).
note $ERRORS_ID :: doc("rust crates/substrate/src/ui.rs:55-55 ui::ERRORS_ID [rules: const-as-unit-arrow] -- The id of the part that holds the error messages.").

def $ERRORS_PART :: arrow(unit, [], str).
$ERRORS_PART(Unit) := lit(str("errors")).
note $ERRORS_PART :: doc("rust crates/substrate/src/ui.rs:53-53 ui::ERRORS_PART [rules: const-as-unit-arrow] -- The kind of the part that holds the error messages.").

def $Manifest.screen_of_view :: arrow(adt(strata.substrate.ui.Manifest, []), [], arrow(str, [], option(adt(strata.substrate.ui.ManifestEntry, [])))).
$Manifest.screen_of_view(Self, View) := hole(option(adt(strata.substrate.ui.ManifestEntry, [])), "crates/substrate/src/ui.rs:111").
note $Manifest.screen_of_view :: doc("rust crates/substrate/src/ui.rs:111-115 ui::Manifest::screen_of_view -- The screen whose view is `view`, if the definition has one.").

def $Narrow.keeps :: arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(arrow(adt(strata.substrate.ui.Kept, []), [], set(str)), [], arrow(str, [], bool))).
$Narrow.keeps(Self, Pick, Id) := hole(bool, "crates/substrate/src/ui.rs:310").
note $Narrow.keeps :: doc("rust crates/substrate/src/ui.rs:310-314 ui::Narrow::keeps").

def $Narrow.may_query :: arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(adt(strata.types.QueryId, []), [], bool)).
$Narrow.may_query(Self, Query) := hole(bool, "crates/substrate/src/ui.rs:320").
note $Narrow.may_query :: doc("rust crates/substrate/src/ui.rs:320-322 ui::Narrow::may_query").

def $Narrow.may_read :: arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], bool)).
$Narrow.may_read(Self, Object) := hole(bool, "crates/substrate/src/ui.rs:316").
note $Narrow.may_read :: doc("rust crates/substrate/src/ui.rs:316-318 ui::Narrow::may_read").

def $Narrow.may_read_field :: arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(adt(strata.types.FieldDef, []), [], bool)).
$Narrow.may_read_field(Self, Field) := hole(bool, "crates/substrate/src/ui.rs:324").
note $Narrow.may_read_field :: doc("rust crates/substrate/src/ui.rs:324-326 ui::Narrow::may_read_field").

def $Narrow.message :: arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(adt(strata.types.UiErrorMessage, []), [], option(adt(strata.types.UiErrorMessage, [])))).
$Narrow.message(Self, Message) := hole(option(adt(strata.types.UiErrorMessage, [])), "crates/substrate/src/ui.rs:342").
note $Narrow.message :: doc("rust crates/substrate/src/ui.rs:342-364 ui::Narrow::message -- An error message as the viewer may have it: only the forms and actions it is served, and no check named after an object type it may not read. A message left wording none of what it worded is dropped rather than turned into one for every refusal.").

def $Narrow.outcome :: arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(adt(strata.types.UiOutcome, []), [], adt(strata.types.UiOutcome, []))).
$Narrow.outcome(Self, Outcome) := hole(adt(strata.types.UiOutcome, []), "crates/substrate/src/ui.rs:329").
note $Narrow.outcome :: doc("rust crates/substrate/src/ui.rs:329-337 ui::Narrow::outcome [rules: mut-threading] -- An outcome that navigates only to a screen the viewer is served.").

def $SCREEN_PART :: arrow(unit, [], str).
$SCREEN_PART(Unit) := lit(str("screen")).
note $SCREEN_PART :: doc("rust crates/substrate/src/ui.rs:51-51 ui::SCREEN_PART [rules: const-as-unit-arrow] -- The kind of a part that holds one screen.").

def $Viewer.kept :: arrow(adt(strata.substrate.ui.Viewer, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.substrate.ui.Kept, []))).
$Viewer.kept(Self, Schema) := hole(adt(strata.substrate.ui.Kept, []), "crates/substrate/src/ui.rs:241").
note $Viewer.kept :: doc("rust crates/substrate/src/ui.rs:241-293 ui::Viewer::kept [rules: loop-as-recursion] [loops: L262 for carries screens: ?; exits exhausted, continue | L272 for (nested 1) carries had: ?, keeps: ?; exits exhausted, continue] -- What this viewer keeps of the elements, decided before any part is built.").

def $Viewer.may_invoke :: arrow(adt(strata.substrate.ui.Viewer, []), [], arrow(str, [], bool)).
$Viewer.may_invoke(Self, Operation) := hole(bool, "crates/substrate/src/ui.rs:178").
note $Viewer.may_invoke :: doc("rust crates/substrate/src/ui.rs:178-202 ui::Viewer::may_invoke -- The kernel's own invoker check (`stage_invoker`): a signed-in person the invokers name, and for an agent an operation its policy and roles let it see.").

def $Viewer.may_open :: arrow(adt(strata.substrate.ui.Viewer, []), [], arrow(adt(strata.types.UiAuth, []), [], bool)).
$Viewer.may_open(Self, Anyone()) := hole(bool, "crates/substrate/src/ui.rs:235 Anyone").
$Viewer.may_open(Self, Session()) := hole(bool, "crates/substrate/src/ui.rs:236 Session").
note $Viewer.may_open :: doc("rust crates/substrate/src/ui.rs:233-238 ui::Viewer::may_open").

def $Viewer.may_query :: arrow(adt(strata.substrate.ui.Viewer, []), [], arrow(adt(strata.types.QueryId, []), [], bool)).
$Viewer.may_query(Self, Query) := hole(bool, "crates/substrate/src/ui.rs:168").
note $Viewer.may_query :: doc("rust crates/substrate/src/ui.rs:168-174 ui::Viewer::may_query -- Whether the viewer may read what `query` reads.").

def $Viewer.may_read :: arrow(adt(strata.substrate.ui.Viewer, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], bool)).
$Viewer.may_read(Self, Object) := hole(bool, "crates/substrate/src/ui.rs:152").
note $Viewer.may_read :: doc("rust crates/substrate/src/ui.rs:152-165 ui::Viewer::may_read -- Whether some policy could let the viewer read records of `object`.").

def $Viewer.may_read_field :: arrow(adt(strata.substrate.ui.Viewer, []), [], arrow(adt(strata.types.FieldDef, []), [], bool)).
$Viewer.may_read_field(Self, Field) := hole(bool, "crates/substrate/src/ui.rs:207").
note $Viewer.may_read_field :: doc("rust crates/substrate/src/ui.rs:207-231 ui::Viewer::may_read_field -- Whether a field's read rule (D-6586) may let the viewer read it on some record. Only a rule that reads neither a record, a parameter nor the clock is decided here; any other is kept, and the kernel redacts it per record.").

def $action_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(str, [], arrow(adt(strata.types.UiElement, []), [], option(tuple(str, adt(strata.types.Json, []))))))).
$action_of(Schema, Narrow, Id, Element) := hole(option(tuple(str, adt(strata.types.Json, []))), "crates/substrate/src/ui.rs:572").
note $action_of :: doc("rust crates/substrate/src/ui.rs:572-588 ui::action_of").

def $build :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.substrate.ui.Narrow, []), [], adt(strata.substrate.ui.Definition, []))).
$build(Schema, Narrow) := hole(adt(strata.substrate.ui.Definition, []), "crates/substrate/src/ui.rs:656").
note $build :: doc("rust crates/substrate/src/ui.rs:656-721 ui::build [rules: loop-as-recursion] [loops: L659 for carries entries: ?, parts: ?; exits exhausted, continue]").

def $definition :: arrow(adt(strata.types.TenantSchema, []), [], adt(strata.substrate.ui.Definition, [])).
$definition(Schema) := hole(adt(strata.substrate.ui.Definition, []), "crates/substrate/src/ui.rs:604").
note $definition :: doc("rust crates/substrate/src/ui.rs:604-612 ui::definition -- The whole definition of a tenant, from its schema, for checks and tests. What a visitor is served is [`definition_for`].").

def $definition_for :: arrow(adt(strata.substrate.ui.Viewer, []), [], adt(strata.substrate.ui.Definition, [])).
$definition_for(Viewer) := hole(adt(strata.substrate.ui.Definition, []), "crates/substrate/src/ui.rs:616").
note $definition_for :: doc("rust crates/substrate/src/ui.rs:616-625 ui::definition_for -- The definition of a tenant narrowed to one viewer, so a part or shape the viewer may not have is never listed in its manifest.").

def $fingerprinted :: arrow(map(str, adt(strata.types.Json, [])), [], adt(strata.types.Json, [])).
$fingerprinted(Shape) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:391").
note $fingerprinted :: doc("rust crates/substrate/src/ui.rs:391-395 ui::fingerprinted -- A shape with its fingerprint: the SHA-256 of the canonical JSON of the shape without it.").

def $form_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(str, [], arrow(adt(strata.types.UiElement, []), [], option(tuple(str, adt(strata.types.Json, []))))))).
$form_of(Schema, Narrow, Id, Element) := hole(option(tuple(str, adt(strata.types.Json, []))), "crates/substrate/src/ui.rs:554").
note $form_of :: doc("rust crates/substrate/src/ui.rs:554-570 ui::form_of").

def $kind_object :: arrow(str, [], option(adt(strata.types.ObjectTypeId, []))).
$kind_object(Kind) := hole(option(adt(strata.types.ObjectTypeId, [])), "crates/substrate/src/ui.rs:368").
note $kind_object :: doc("rust crates/substrate/src/ui.rs:368-371 ui::kind_object -- The object type a check kind names, as `constraint:<object>.<id>` does.").

def $live_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(str, [], arrow(adt(strata.types.UiElement, []), [], option(tuple(str, adt(strata.types.Json, []))))))).
$live_of(Arg, Arg2, Arg3, Screen(Value)) := hole(option(tuple(str, adt(strata.types.Json, []))), "crates/substrate/src/ui.rs:598 Screen").
$live_of(Arg, Arg2, Arg3, Form(Value)) := hole(option(tuple(str, adt(strata.types.Json, []))), "crates/substrate/src/ui.rs:598 Form").
$live_of(Arg, Arg2, Arg3, Action(Value)) := hole(option(tuple(str, adt(strata.types.Json, []))), "crates/substrate/src/ui.rs:598 Action").
$live_of(Arg, Arg2, Arg3, LiveBinding(Value)) := hole(option(tuple(str, adt(strata.types.Json, []))), "crates/substrate/src/ui.rs:597 LiveBinding").
$live_of(Arg, Arg2, Arg3, ErrorMessage(Value)) := hole(option(tuple(str, adt(strata.types.Json, []))), "crates/substrate/src/ui.rs:598 ErrorMessage").
$live_of(Arg, Arg2, Arg3, Presentation(Value)) := hole(option(tuple(str, adt(strata.types.Json, []))), "crates/substrate/src/ui.rs:598 Presentation").
note $live_of :: doc("rust crates/substrate/src/ui.rs:590-600 ui::live_of").

def $lookup_shape :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.types.AggregateId, []), [], adt(strata.types.Json, [])))).
$lookup_shape(Schema, Query, Aggregate) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:445").
note $lookup_shape :: doc("rust crates/substrate/src/ui.rs:445-469 ui::lookup_shape -- The shape of one row mark or row join of a section (WG-5599): the object type of its query, the aggregate, the reference field the rows are keyed by, and for a join the second field its groups are made by. A mark has no second field.").

def $object_shape :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.substrate.ui.Narrow, []), [], map(str, adt(strata.types.Json, []))))).
$object_shape(Schema, Object, Narrow) := hole(map(str, adt(strata.types.Json, [])), "crates/substrate/src/ui.rs:400").
note $object_shape :: doc("rust crates/substrate/src/ui.rs:400-440 ui::object_shape -- The shape of what a section reads: its object type, its title field and each of its fields by id (type, whether required, and the display type the object type's presentation declares for it, with its props). A field whose read rule refuses the viewer on every record is left out.").

def $on_screen :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.substrate.ui.Narrow, []), [], arrow(str, [], arrow(adt(strata.types.UiElement, []), [], option(tuple(str, adt(strata.types.Json, []))))))), [], map(str, adt(strata.types.Json, [])))))).
$on_screen(Schema, Screen, Narrow, Pick) := hole(map(str, adt(strata.types.Json, [])), "crates/substrate/src/ui.rs:126").
note $on_screen :: doc("rust crates/substrate/src/ui.rs:126-138 ui::on_screen -- The elements of one kind that are on `screen` and that the viewer keeps, by id, as JSON.").

def $operation_shape :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.substrate.ui.Narrow, []), [], adt(strata.types.Json, [])))).
$operation_shape(Schema, Operation, Narrow) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:517").
note $operation_shape :: doc("rust crates/substrate/src/ui.rs:517-541 ui::operation_shape -- The shape of an operation a form or action invokes: its id and each input's name, type and whether it is required.").

def $screen_view_access :: arrow(adt(strata.substrate.ui.Viewer, []), [], arrow(adt(strata.types.ViewId, []), [], option(option(set(str))))).
$screen_view_access(Viewer, View) := hole(option(option(set(str))), "crates/substrate/src/ui.rs:630").
note $screen_view_access :: doc("rust crates/substrate/src/ui.rs:630-654 ui::screen_view_access -- Whether a viewer may read the view a tenant screen shows: `None` when no screen shows `view`, otherwise the names of the sections the viewer may read, or `Some(None)` when the viewer is served no screen of it. A view read through its address is narrowed the way its screen is.").

def $section_shapes :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ViewId, []), [], arrow(adt(strata.substrate.ui.Narrow, []), [], map(str, adt(strata.types.Json, []))))).
$section_shapes(Schema, View, Narrow) := hole(map(str, adt(strata.types.Json, [])), "crates/substrate/src/ui.rs:472").
note $section_shapes :: doc("rust crates/substrate/src/ui.rs:472-513 ui::section_shapes -- The shapes of the sections of a view, by section name.").

def $text_of :: arrow(adt(strata.types.Json, []), [], option(str)).
$text_of(Value) := hole(option(str), "crates/substrate/src/ui.rs:119").
note $text_of :: doc("rust crates/substrate/src/ui.rs:119-123 ui::text_of [rules: serialize-as-json] -- The value of an enumeration as the specification writes it.").

def $title_text :: arrow(str, [], arrow(adt(strata.types.Json, []), [], str)).
$title_text(Template, Model) := hole(str, "crates/substrate/src/ui.rs:726").
note $title_text :: doc("rust crates/substrate/src/ui.rs:726-744 ui::title_text [rules: loop-as-recursion] [loops: L729 while carries out: str, rest: str; exits condition, break] -- A page title as a screen states it: the text, with each `${a.b.c}` replaced by the text or number at that dotted path of the view model (nothing when there is none). An unclosed `${` is kept as text.").

def $type_name :: arrow(adt(strata.types.FieldType, []), [], arrow(adt(strata.substrate.ui.Narrow, []), [], str)).
$type_name(Ty, Narrow) := hole(str, "crates/substrate/src/ui.rs:376").
note $type_name :: doc("rust crates/substrate/src/ui.rs:376-388 ui::type_name -- A field type as a shape writes it: `str`, `int`, `bool`, `time`, `file`, `language`, `ref<object>` and `list<type>`. A reference to an object type the viewer may not read is a plain `ref`, so its name is not served.").

def $with_shape :: arrow(adt(strata.types.Json, []), [], arrow(adt(strata.types.Json, []), [], adt(strata.types.Json, []))).
$with_shape(JNull(), Shape) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:546 JNull").
$with_shape(JBool(V), Shape) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:546 JBool").
$with_shape(JNum(V), Shape) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:546 JNum").
$with_shape(JStr(V), Shape) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:546 JStr").
$with_shape(JList(V), Shape) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:546 JList").
$with_shape(JObject(V), Shape) := hole(adt(strata.types.Json, []), "crates/substrate/src/ui.rs:546 JObject").
note $with_shape :: doc("rust crates/substrate/src/ui.rs:544-552 ui::with_shape -- The element's JSON with its shape added.").

