module strata.substrate.project.

type $RefTargets :: RefTargets(object: adt(strata.types.ObjectTypeId, []), titles: map(adt(strata.types.RecordId, []), option(str))).
derive $RefTargets :: [eq].
note $RefTargets :: doc("rust crates/substrate/src/project.rs:75 project::RefTargets -- The reference fields of a section's object, as the reader may follow them: the target object type, and the title of each target record the reader may read. A target that is not here is not readable, and the reply says so without its id.").
type $PersonInfo :: PersonInfo(name: option(str), avatar: option(str), reader: bool).
derive $PersonInfo :: [eq].
note $PersonInfo :: doc("rust crates/substrate/src/project.rs:83 project::PersonInfo -- What a reply may say of one principal: a display name and an avatar (a file address), each `None` when the reader may not know it, and whether the principal is the reader.").
type $SectionData :: SectionData(single: bool, rows: array(adt(strata.types.Record, [])), included: map(adt(strata.types.FieldId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))), markdown: array(adt(strata.types.FieldId, [])), ref_targets: map(adt(strata.types.FieldId, []), adt(strata.substrate.project.RefTargets, [])), next: option(str), aggregate: option(adt(strata.types.AggregateResult, [])), depths: option(array(u32)), marks: map(str, set(adt(strata.types.RecordId, []))), joins: map(str, map(adt(strata.types.RecordId, []), array(adt(strata.substrate.project.RowGroup, []))))).
derive $SectionData :: [eq].
note $SectionData :: doc("rust crates/substrate/src/project.rs:150 project::SectionData -- The raw result of one view section, before projection.").
type $RowGroup :: RowGroup(key: option(adt(strata.types.Value, [])), value: option(adt(strata.types.Value, []))).
derive $RowGroup :: [eq].
note $RowGroup :: doc("rust crates/substrate/src/project.rs:185 project::RowGroup -- One group of a row join (WG-5599): the value of its second field (null when the join's aggregate has none) and the value of the aggregate, as the reader may read them.").
type $ViewData :: ViewData(view: adt(strata.types.ViewId, []), title: str, params: map(str, str), sections: map(str, adt(strata.substrate.project.SectionData, [])), depends_on: set(adt(strata.types.ObjectTypeId, [])), settings: set(adt(strata.types.SettingId, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), record_rules: map(str, adt(strata.types.Json, [])), people: map(str, adt(strata.substrate.project.PersonInfo, [])), tenant_theme: option(str), person_fields: map(adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))), affordances: map(str, map(str, map(str, adt(strata.substrate.affordance.RowAffordance, [])))), individual: bool).
derive $ViewData :: [eq].
note $ViewData :: doc("rust crates/substrate/src/project.rs:267 project::ViewData -- The raw result of a view: what the backend hands the BFF.").
type $People :: People(known: map(str, adt(strata.substrate.project.PersonInfo, [])), person_fields: map(adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))), handles: map(str, str), table: map(str, adt(strata.types.Json, []))).
note $People :: doc("rust crates/substrate/src/project.rs:636 project::People -- The people a reply names: each principal gets an opaque handle (`p1`, `p2`, ...) in order of first appearance, and the principal string goes no further.").

def $LOOKUP_BATCH :: arrow(unit, [], int).
$LOOKUP_BATCH(Unit) := lit(int(16)).
note $LOOKUP_BATCH :: doc("rust crates/substrate/src/project.rs:193-193 project::LOOKUP_BATCH [rules: const-as-unit-arrow, usize-as-int] -- How many row ids one row mark or row join lookup gives its query at once: the bound of an `in` filter that the record index answers (the kernel's `MAX_IN_VALUES`), so each lookup reads only the records of its rows and a page of rows costs one aggregate per batch, not one per row.").

def $MAX_POSITION_CURSOR :: arrow(unit, [], int).
$MAX_POSITION_CURSOR(Unit) := lit(int(2048)).
note $MAX_POSITION_CURSOR :: doc("rust crates/substrate/src/project.rs:488-488 project::MAX_POSITION_CURSOR [rules: const-as-unit-arrow, usize-as-int] -- The longest `t` cursor [`decode_cursor`] reads: an index position holds one indexed value, whose key is bounded, and a record id.").

def $MEMBER_NAMES_SETTING :: arrow(unit, [], str).
$MEMBER_NAMES_SETTING(Unit) := lit(str("member_names")).
note $MEMBER_NAMES_SETTING :: doc("rust crates/substrate/src/project.rs:92-92 project::MEMBER_NAMES_SETTING [rules: const-as-unit-arrow] -- The setting that says who may see the display names of the members a view names: `members` (the default: signed-in readers), `everyone` (anonymous readers too) or `nobody`.").

def $People.handle :: arrow(adt(strata.substrate.project.People, []), [], arrow(str, [], tuple(str, adt(strata.substrate.project.People, [])))).
$People.handle(Self, Principal) := hole(tuple(str, adt(strata.substrate.project.People, [])), "crates/substrate/src/project.rs:653").
note $People.handle :: doc("rust crates/substrate/src/project.rs:653-668 project::People::handle [rules: mut-threading]").

def $People.new :: arrow(adt(strata.substrate.project.ViewData, []), [], adt(strata.substrate.project.People, [])).
$People.new(Data) := hole(adt(strata.substrate.project.People, []), "crates/substrate/src/project.rs:644").
note $People.new :: doc("rust crates/substrate/src/project.rs:644-651 project::People::new").

def $aggregate_request :: arrow(adt(strata.types.ViewSection, []), [], arrow(adt(strata.types.AggregateId, []), [], arrow(map(str, str), [], arrow(map(str, str), [], arrow(map(str, option(adt(strata.types.Record, []))), [], adt(strata.types.AggregateRequest, [])))))).
$aggregate_request(Section, Aggregate, Route, Request, Done) := hole(adt(strata.types.AggregateRequest, []), "crates/substrate/src/project.rs:533").
note $aggregate_request :: doc("rust crates/substrate/src/project.rs:533-549 project::aggregate_request -- The request for the aggregate a section names: the arguments of the section, as [`section_request`] reads them, and no filter (D-5067).").

def $aggregate_request_with :: arrow(adt(strata.types.ViewSection, []), [], arrow(adt(strata.types.AggregateId, []), [], arrow(map(str, str), [], arrow(map(str, str), [], arrow(map(str, option(adt(strata.types.Record, []))), [], arrow(map(adt(strata.types.SettingId, []), adt(strata.types.Value, [])), [], arrow(adt(strata.types.Value, []), [], adt(strata.types.AggregateRequest, [])))))))).
$aggregate_request_with(Section, Aggregate, Route, Request, Done, Settings, Reader) := hole(adt(strata.types.AggregateRequest, []), "crates/substrate/src/project.rs:553").
note $aggregate_request_with :: doc("rust crates/substrate/src/project.rs:553-572 project::aggregate_request_with -- [`aggregate_request`] with the settings and the reader's value the reader resolves ([`resolved_settings`], [`principal_value`]).").

def $argument_values :: arrow(map(str, adt(strata.types.ArgSource, [])), [], arrow(map(str, str), [], arrow(map(str, str), [], arrow(map(str, option(adt(strata.types.Record, []))), [], arrow(map(adt(strata.types.SettingId, []), adt(strata.types.Value, [])), [], arrow(adt(strata.types.Value, []), [], map(str, adt(strata.types.Value, [])))))))).
$argument_values(Args, Route, Request, Done, Settings, Reader) := hole(map(str, adt(strata.types.Value, [])), "crates/substrate/src/project.rs:337").
note $argument_values :: doc("rust crates/substrate/src/project.rs:337-368 project::argument_values -- The values of a set of view arguments for one reader: a route or request string (null when absent), a constant, the single row of a section already evaluated, a setting as the reader resolves it, or the reader's principal (WG-5599). Named in the order of the arguments.").

def $decode_cursor :: arrow(str, [], option(adt(strata.types.PageCursor, []))).
$decode_cursor(Text) := hole(option(adt(strata.types.PageCursor, [])), "crates/substrate/src/project.rs:491").
note $decode_cursor :: doc("rust crates/substrate/src/project.rs:491-517 project::decode_cursor -- The cursor an [`encode_cursor`] text stands for; `None` for any other text.").

def $encode_cursor :: arrow(adt(strata.types.PageCursor, []), [], str).
$encode_cursor(After(Value)) := hole(str, "crates/substrate/src/project.rs:472 After").
$encode_cursor(Offset(Value)) := hole(str, "crates/substrate/src/project.rs:473 Offset").
$encode_cursor(At(Value)) := hole(str, "crates/substrate/src/project.rs:474 At").
note $encode_cursor :: doc("rust crates/substrate/src/project.rs:470-484 project::encode_cursor [rules: loop-as-recursion] [loops: L478 for carries out: ?; exits exhausted] -- A page cursor as the browser holds it: `a<id>` continues after a record, `o<n>` skips `n` rows, `t<hex>` continues a query planned on the index of its order field after an index position, the hex digits of the position's JSON. Opaque to the client.").

def $groups_by_row :: arrow(array(tuple(adt(strata.types.RecordId, []), adt(strata.substrate.project.RowGroup, []))), [], map(adt(strata.types.RecordId, []), array(adt(strata.substrate.project.RowGroup, [])))).
$groups_by_row(Found) := hole(map(adt(strata.types.RecordId, []), array(adt(strata.substrate.project.RowGroup, []))), "crates/substrate/src/project.rs:257").
note $groups_by_row :: doc("rust crates/substrate/src/project.rs:257-263 project::groups_by_row [rules: loop-as-recursion] [loops: L259 for carries by_row: map(adt(strata.types.RecordId, []), array(adt(strata.substrate.project.RowGroup, []))); exits exhausted] -- The groups of a row join by the row they belong to, in the order the aggregate gave them.").

def $included_refs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.ViewSection, []), [], arrow(array(adt(strata.types.Record, [])), [], map(adt(strata.types.FieldId, []), tuple(adt(strata.types.ObjectTypeId, []), array(adt(strata.types.RecordId, [])))))))).
$included_refs(Schema, Object, Section, Rows) := hole(map(adt(strata.types.FieldId, []), tuple(adt(strata.types.ObjectTypeId, []), array(adt(strata.types.RecordId, [])))), "crates/substrate/src/project.rs:611").
note $included_refs :: doc("rust crates/substrate/src/project.rs:611-632 project::included_refs [rules: loop-as-recursion] [loops: L621 for carries out: map(adt(strata.types.FieldId, []), tuple(adt(strata.types.ObjectTypeId, []), array(adt(strata.types.RecordId, [])))); exits exhausted, continue] -- The record ids a section's rows refer to through its included fields, by target object.").

def $lookup_by_rows(TE, TAskSt) :: arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.types.AggregateId, []), [], arrow(str, [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(array(adt(strata.types.RecordId, [])), [], arrow(arrow(TAskSt, [], arrow(adt(strata.types.AggregateRequest, []), [], tuple(adt(strata.types.Result, [adt(strata.types.AggregateResult, []), TE]), TAskSt))), [], arrow(TAskSt, [], tuple(adt(strata.types.Result, [array(tuple(adt(strata.types.RecordId, []), adt(strata.substrate.project.RowGroup, []))), TE]), TAskSt)))))))).
$lookup_by_rows(Query, Aggregate, Key, Params, Ids, Ask, AskState) := hole(tuple(adt(strata.types.Result, [array(tuple(adt(strata.types.RecordId, []), adt(strata.substrate.project.RowGroup, []))), TE]), TAskSt), "crates/substrate/src/project.rs:240").
note $lookup_by_rows :: doc("rust crates/substrate/src/project.rs:240-254 project::lookup_by_rows [rules: fnmut-as-state, loop-as-recursion] [loops: L249 for carries found: ?; exits exhausted, ?] -- The groups a row mark or a row join holds, for the rows given, one aggregate per batch of [`LOOKUP_BATCH`] ids (WG-5599). `ask` answers one aggregate request for the reader, as the shell's aggregate read does; the shell and the substrate's tests share this function, so a page of rows costs one aggregate per batch and never one per row.").

def $lookup_groups :: arrow(adt(strata.types.AggregateResult, []), [], array(tuple(adt(strata.types.RecordId, []), adt(strata.substrate.project.RowGroup, [])))).
$lookup_groups(Result) := hole(array(tuple(adt(strata.types.RecordId, []), adt(strata.substrate.project.RowGroup, []))), "crates/substrate/src/project.rs:219").
note $lookup_groups :: doc("rust crates/substrate/src/project.rs:219-234 project::lookup_groups -- The rows an aggregate of a row lookup holds, each with the group it holds it in (WG-5599): the groups keyed by a reference, in the order the aggregate gives them. A group keyed by no row holds none.").

def $lookup_request :: arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.types.AggregateId, []), [], arrow(str, [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(array(adt(strata.types.RecordId, [])), [], adt(strata.types.AggregateRequest, [])))))).
$lookup_request(Query, Aggregate, Key, Params, Batch) := hole(adt(strata.types.AggregateRequest, []), "crates/substrate/src/project.rs:197").
note $lookup_request :: doc("rust crates/substrate/src/project.rs:197-214 project::lookup_request -- The request of a row mark or a row join for one batch of row ids: the query's arguments (`params`) and the list of row ids under the parameter `key` (WG-5599).").

def $match_route :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(tuple(adt(strata.types.ViewDef, []), map(str, str))))).
$match_route(Schema, Path) := hole(option(tuple(adt(strata.types.ViewDef, []), map(str, str))), "crates/substrate/src/project.rs:22").
note $match_route :: doc("rust crates/substrate/src/project.rs:22-53 project::match_route [rules: loop-as-recursion] [loops: L28 for carries best: option(tuple(int, adt(strata.types.ViewDef, []), map(str, str))); exits exhausted, continue] -- Find the view whose route pattern matches a path, with the values of its `:name` segments. When several match, the one with the most literal segments wins.").

def $name_for_reader :: arrow(str, [], arrow(bool, [], arrow(bool, [], arrow(option(str), [], option(str))))).
$name_for_reader(Mode, SignedIn, IsReader, Name) := hole(option(str), "crates/substrate/src/project.rs:96").
note $name_for_reader :: doc("rust crates/substrate/src/project.rs:96-109 project::name_for_reader -- The display name a reader may be given for a member, as the member-name setting allows. A reader is always given their own name; any other value of the setting reads as `members`.").

def $principal_value :: arrow(adt(strata.types.Principal, []), [], adt(strata.types.Value, [])).
$principal_value(System()) := hole(adt(strata.types.Value, []), "crates/substrate/src/project.rs:330 System").
$principal_value(Anonymous()) := hole(adt(strata.types.Value, []), "crates/substrate/src/project.rs:330 Anonymous").
$principal_value(User(Value)) := hole(adt(strata.types.Value, []), "crates/substrate/src/project.rs:329 User").
note $principal_value :: doc("rust crates/substrate/src/project.rs:327-332 project::principal_value -- The value a view argument from the reader (`principal`) takes: the reader's principal string, or null for the system and anonymous readers, who have none (WG-5599).").

def $project :: arrow(adt(strata.substrate.project.ViewData, []), [], adt(strata.types.Json, [])).
$project(Data) := hole(adt(strata.types.Json, []), "crates/substrate/src/project.rs:826").
note $project :: doc("rust crates/substrate/src/project.rs:826-895 project::project [rules: loop-as-recursion] [loops: L829 for carries sections: ?; exits exhausted] -- Project raw view data into the plain view model the browser renders. A single section becomes one object or `null`; any other section becomes an array. A principal is never sent: a record's author is `{\"person\": \"<handle>\"}`, and the reply's `people` table says what the reader may know of each handle. A reference field is `{\"ref\": {\"object\", \"id\", \"title\"}}`, or `{\"ref\": null}` when the reader may not read the target.").

def $project_aggregate :: arrow(adt(strata.types.AggregateResult, []), [], adt(strata.types.Json, [])).
$project_aggregate(Result) := hole(adt(strata.types.Json, []), "crates/substrate/src/project.rs:577").
note $project_aggregate :: doc("rust crates/substrate/src/project.rs:577-608 project::project_aggregate -- An aggregate result as the browser's view model holds it: each group with its key and second key (null for the records that have none), its value and, for a top list, its rows, and the object types the result depends on (AGG-042).").

def $project_record :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.substrate.project.People, []), [], arrow(option(map(adt(strata.types.FieldId, []), adt(strata.substrate.project.RefTargets, []))), [], tuple(map(str, adt(strata.types.Json, [])), adt(strata.substrate.project.People, []))))).
$project_record(Record, People, Targets) := hole(tuple(map(str, adt(strata.types.Json, [])), adt(strata.substrate.project.People, [])), "crates/substrate/src/project.rs:684").
note $project_record :: doc("rust crates/substrate/src/project.rs:684-731 project::project_record [rules: mut-threading]").

def $project_row :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.substrate.project.SectionData, []), [], arrow(adt(strata.substrate.project.People, []), [], arrow(option(u32), [], tuple(adt(strata.types.Json, []), adt(strata.substrate.project.People, [])))))).
$project_row(Record, Section, People, Depth) := hole(tuple(adt(strata.types.Json, []), adt(strata.substrate.project.People, [])), "crates/substrate/src/project.rs:733").
note $project_row :: doc("rust crates/substrate/src/project.rs:733-817 project::project_row [rules: loop-as-recursion, mut-threading] [loops: L744 for carries refs: ?; exits exhausted, continue | L801 for carries words: ?, blocks: ?; exits exhausted]").

def $ref_value :: arrow(adt(strata.substrate.project.RefTargets, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Json, []))).
$ref_value(Targets, Id) := hole(adt(strata.types.Json, []), "crates/substrate/src/project.rs:673").
note $ref_value :: doc("rust crates/substrate/src/project.rs:673-682 project::ref_value -- A reference as the reply sends it: the target's object, id and title when the reader may read it, else `{\"ref\": null}`, with no id.").

def $resolved_settings :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.ViewDef, []), [], map(adt(strata.types.SettingId, []), adt(strata.types.Value, []))))).
$resolved_settings(Tenant, Principal, View) := hole(map(adt(strata.types.SettingId, []), adt(strata.types.Value, [])), "crates/substrate/src/project.rs:417").
note $resolved_settings :: doc("rust crates/substrate/src/project.rs:417-429 project::resolved_settings -- The value of each setting a view reads, resolved for the reader (SET-1540): what an argument that comes from a setting is given. A setting the tenant does not define resolves to nothing, and its argument is null. Pure: the same tenant, reader and view give the same values.").

def $section_order :: arrow(adt(strata.types.ViewDef, []), [], array(str)).
$section_order(View) := hole(array(str), "crates/substrate/src/project.rs:307").
note $section_order :: doc("rust crates/substrate/src/project.rs:307-323 project::section_order -- Section names in evaluation order: sections that feed others come first.").

def $section_request :: arrow(adt(strata.types.ViewSection, []), [], arrow(map(str, str), [], arrow(map(str, str), [], arrow(map(str, option(adt(strata.types.Record, []))), [], adt(strata.types.ReadRequest, []))))).
$section_request(Section, Route, Request, Done) := hole(adt(strata.types.ReadRequest, []), "crates/substrate/src/project.rs:373").
note $section_request :: doc("rust crates/substrate/src/project.rs:373-387 project::section_request -- The read request for one section, given the route and request parameters and the single rows of the sections already evaluated. An argument that comes from a setting is null here: see [`section_request_with`].").

def $section_request_with :: arrow(adt(strata.types.ViewSection, []), [], arrow(map(str, str), [], arrow(map(str, str), [], arrow(map(str, option(adt(strata.types.Record, []))), [], arrow(map(adt(strata.types.SettingId, []), adt(strata.types.Value, [])), [], arrow(adt(strata.types.Value, []), [], adt(strata.types.ReadRequest, []))))))).
$section_request_with(Section, Route, Request, Done, Settings, Reader) := hole(adt(strata.types.ReadRequest, []), "crates/substrate/src/project.rs:433").
note $section_request_with :: doc("rust crates/substrate/src/project.rs:433-447 project::section_request_with -- [`section_request`] with the settings the reader resolves, as [`resolved_settings`] gives them, and the reader's value for a `principal` argument ([`principal_value`]).").

def $select_fields :: arrow(adt(strata.types.Record, []), [], arrow(set(adt(strata.types.FieldId, [])), [], adt(strata.types.Record, []))).
$select_fields(Record, Selected) := hole(adt(strata.types.Record, []), "crates/substrate/src/project.rs:522").
note $select_fields :: doc("rust crates/substrate/src/project.rs:522-529 project::select_fields -- The record as a reader who asked for `selected` fields receives it: those fields it holds and no others. Narrowing happens after the read, so a field the kernel redacted is not there to keep, and the selection can only take away from what the reader may see.").

def $title_field :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(option(adt(strata.types.UiPresentation, [])), [], option(adt(strata.types.FieldId, [])))).
$title_field(Def, Presentation) := hole(option(adt(strata.types.FieldId, [])), "crates/substrate/src/project.rs:114").
note $title_field :: doc("rust crates/substrate/src/project.rs:114-134 project::title_field -- The field whose text titles a record of an object type: a field named `title` or `name` when it is a required string, else the first required string field; none when there is no such field. The title the object type's presentation declares comes first, when it is a field.").

def $title_of :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(option(adt(strata.types.UiPresentation, [])), [], arrow(adt(strata.types.Record, []), [], option(str)))).
$title_of(Def, Presentation, Record) := hole(option(str), "crates/substrate/src/project.rs:137").
note $title_of :: doc("rust crates/substrate/src/project.rs:137-146 project::title_of -- The title of a record: the text of its [`title_field`], when it holds some.").

def $view_capability :: arrow(str, [], option(str)).
$view_capability(Path) := hole(option(str), "crates/substrate/src/project.rs:58").
note $view_capability :: doc("rust crates/substrate/src/project.rs:58-69 project::view_capability -- The capability a platform view requires (read-desk-view and its siblings), by an address or a route pattern read the way [`match_route`] reads it, so `//desk` and `/desk//edit/7` need what `/desk` and `/desk/edit/7` need.").

def $view_reads_reader :: arrow(adt(strata.types.ViewDef, []), [], bool).
$view_reads_reader(View) := hole(bool, "crates/substrate/src/project.rs:403").
note $view_reads_reader :: doc("rust crates/substrate/src/project.rs:403-412 project::view_reads_reader -- Whether a view's reply is individual to its reader (WG-5599): one of its section arguments is the reader's principal, or it has a mark or a join, which count for the reader alone.").

def $view_settings :: arrow(adt(strata.types.ViewDef, []), [], set(adt(strata.types.SettingId, []))).
$view_settings(View) := hole(set(adt(strata.types.SettingId, [])), "crates/substrate/src/project.rs:390").
note $view_settings :: doc("rust crates/substrate/src/project.rs:390-399 project::view_settings -- The settings a view reads: the setting of each section argument that comes from one (SET-1540).").

def $with_page :: arrow(adt(strata.types.ReadRequest, []), [], arrow(option(u32), [], arrow(option(adt(strata.types.PageCursor, [])), [], adt(strata.types.ReadRequest, [])))).
$with_page(Named(Query, Params, PageSize, Cursor), Size, After) := hole(adt(strata.types.ReadRequest, []), "crates/substrate/src/project.rs:457 Named").
$with_page(Records(Object, Ids), Size, After) := hole(adt(strata.types.ReadRequest, []), "crates/substrate/src/project.rs:463 Records").
note $with_page :: doc("rust crates/substrate/src/project.rs:451-465 project::with_page -- The request of a section for one page: the section's own request with the page size and the cursor of the delivery request (CMS-164). The read answers with the cursor of the page after.").

