module strata.kernel.search.

type $SearchCursor :: SearchCursor(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])).
derive $SearchCursor :: [eq, cmp].
note $SearchCursor :: doc("rust crates/kernel/src/search.rs:292 search::SearchCursor -- Where the next page of a search starts: after the candidate `id` of `object`.").
type $SearchRequest :: SearchRequest(query: str, objects: array(adt(strata.types.ObjectTypeId, [])), page_size: option(u32), cursor: option(adt(strata.kernel.search.SearchCursor, []))).
derive $SearchRequest :: [eq].
note $SearchRequest :: doc("rust crates/kernel/src/search.rs:319 search::SearchRequest -- A search request: the query text, the object types to search (all that have a searchable field when empty), the page size and the cursor of the page.").
type $Plan :: Plan(tokens: array(str), objects: array(tuple(adt(strata.types.ObjectTypeId, []), array(adt(strata.types.FieldId, [])))), page_size: u32, after: option(adt(strata.kernel.search.SearchCursor, []))).
derive $Plan :: [eq].
note $Plan :: doc("rust crates/kernel/src/search.rs:332 search::Plan -- What a request comes to for one reader: the query tokens, the object types in ascending order each with the fields to probe, the page size and the position to resume after.").
type $Probe :: Probe(object: adt(strata.types.ObjectTypeId, []), fields: array(adt(strata.types.FieldId, [])), tokens: array(str), after: option(adt(strata.types.RecordId, [])), limit: u32).
derive $Probe :: [eq].
note $Probe :: doc("rust crates/kernel/src/search.rs:342 search::Probe -- One probe of a store's index: the records of one object type with an id above `after`, in ascending id order, at most `limit`, whose `fields` match every token of the query.").
type $Candidate :: Candidate(id: adt(strata.types.RecordId, []), fields: array(adt(strata.types.FieldId, []))).
derive $Candidate :: [eq].
note $Candidate :: doc("rust crates/kernel/src/search.rs:352 search::Candidate -- A record the index says matches, with the fields it matched in.").
type $SearchHit :: SearchHit(object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Record, []), matched: array(adt(strata.types.FieldId, []))).
derive $SearchHit :: [eq].
note $SearchHit :: doc("rust crates/kernel/src/search.rs:484 search::SearchHit -- A record found by a search, as the reader receives it, and the fields that matched.").
type $SearchResult :: SearchResult(hits: array(adt(strata.kernel.search.SearchHit, [])), next: option(adt(strata.kernel.search.SearchCursor, [])), examined: u32, revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, [])).
derive $SearchResult :: [eq].
note $SearchResult :: doc("rust crates/kernel/src/search.rs:497 search::SearchResult -- The answer to a search: the hits of the page in order, the cursor of the page after (absent when the candidates ended), how many candidates were examined, and the revision and schema version of the snapshot the page was decided on.").
type $Decided :: Decided(hits: array(adt(strata.kernel.search.SearchHit, [])), consumed: int).
derive $Decided :: [eq].
note $Decided :: doc("rust crates/kernel/src/search.rs:507 search::Decided -- What [`decide`] made of a run of candidates.").

def $CANDIDATE_PAGE :: arrow(unit, [], u32).
$CANDIDATE_PAGE(Unit) := hole(u32, "crates/kernel/src/search.rs:81").
note $CANDIDATE_PAGE :: doc("rust crates/kernel/src/search.rs:81-81 search::CANDIDATE_PAGE [rules: const-as-unit-arrow] -- The candidates one probe of the store asks for.").

def $MAX_CANDIDATES :: arrow(unit, [], u32).
$MAX_CANDIDATES(Unit) := hole(u32, "crates/kernel/src/search.rs:83").
note $MAX_CANDIDATES :: doc("rust crates/kernel/src/search.rs:83-83 search::MAX_CANDIDATES [rules: const-as-unit-arrow] -- The most candidates one request examines, whatever the reader may read of them.").

def $MAX_FIELD_TOKENS :: arrow(unit, [], int).
$MAX_FIELD_TOKENS(Unit) := lit(int(1000)).
note $MAX_FIELD_TOKENS :: doc("rust crates/kernel/src/search.rs:73-73 search::MAX_FIELD_TOKENS [rules: const-as-unit-arrow, usize-as-int] -- The most distinct tokens one field holds in the index: the first in reading order.").

def $MAX_QUERY_BYTES :: arrow(unit, [], int).
$MAX_QUERY_BYTES(Unit) := lit(int(200)).
note $MAX_QUERY_BYTES :: doc("rust crates/kernel/src/search.rs:77-77 search::MAX_QUERY_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest query, in bytes.").

def $MAX_QUERY_TOKENS :: arrow(unit, [], int).
$MAX_QUERY_TOKENS(Unit) := lit(int(8)).
note $MAX_QUERY_TOKENS :: doc("rust crates/kernel/src/search.rs:79-79 search::MAX_QUERY_TOKENS [rules: const-as-unit-arrow, usize-as-int] -- The most distinct tokens in a query.").

def $MAX_ROUNDS :: arrow(unit, [], int).
$MAX_ROUNDS(Unit) := lit(int(8)).
note $MAX_ROUNDS :: doc("rust crates/kernel/src/search.rs:85-85 search::MAX_ROUNDS [rules: const-as-unit-arrow, usize-as-int] -- How many times a decision may ask for more state before it is given up.").

def $MAX_SEARCHABLE_FIELDS :: arrow(unit, [], int).
$MAX_SEARCHABLE_FIELDS(Unit) := lit(int(20)).
note $MAX_SEARCHABLE_FIELDS :: doc("rust crates/kernel/src/search.rs:75-75 search::MAX_SEARCHABLE_FIELDS [rules: const-as-unit-arrow, usize-as-int] -- The most fields one record type declares searchable.").

def $MAX_TOKEN_CHARS :: arrow(unit, [], int).
$MAX_TOKEN_CHARS(Unit) := lit(int(64)).
note $MAX_TOKEN_CHARS :: doc("rust crates/kernel/src/search.rs:71-71 search::MAX_TOKEN_CHARS [rules: const-as-unit-arrow, usize-as-int] -- The longest token, in characters; a longer word is cut.").

def $SearchCursor.decode :: arrow(str, [], option(adt(strata.kernel.search.SearchCursor, []))).
$SearchCursor.decode(Text) := hole(option(adt(strata.kernel.search.SearchCursor, [])), "crates/kernel/src/search.rs:304").
note $SearchCursor.decode :: doc("rust crates/kernel/src/search.rs:304-313 search::SearchCursor::decode -- The cursor an [`SearchCursor::encode`] text stands for; `None` for any other text.").

def $SearchCursor.encode :: arrow(adt(strata.kernel.search.SearchCursor, []), [], str).
$SearchCursor.encode(Self) := hole(str, "crates/kernel/src/search.rs:299").
note $SearchCursor.encode :: doc("rust crates/kernel/src/search.rs:299-301 search::SearchCursor::encode -- The cursor as the browser holds it: `<id>~<object type>`. Opaque to the client.").

def $all_match :: arrow(array(str), [], arrow(array(str), [], bool)).
$all_match(Query, FieldTokens) := app(app(ref(std.array.all, [str]), fn(_, Q, str, [], bool, app(app(ref(std.array.any, [str]), fn(_, Tk, str, [], bool, app(app(ref(std.str.starts_with), Tk), Q))), FieldTokens))), Query).
note $all_match :: doc("rust crates/kernel/src/search.rs:264-268 search::all_match -- Whether every query token is the start of a token in `field_tokens`.").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, DefineObject(Id, Label)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineObject").
$apply(Schema, DefineField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineField").
$apply(Schema, DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineRelationship").
$apply(Schema, RemoveField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveField").
$apply(Schema, DefineConstraint(Object, Constraint)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineConstraint").
$apply(Schema, RemoveConstraint(Object, Constraint)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveConstraint").
$apply(Schema, DefineRole(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineRole").
$apply(Schema, DefineRolePermissions(Role, Permissions)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineRolePermissions").
$apply(Schema, DefinePolicy(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefinePolicy").
$apply(Schema, RemovePolicy(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemovePolicy").
$apply(Schema, DefineWorkflow(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineWorkflow").
$apply(Schema, RemoveWorkflow(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveWorkflow").
$apply(Schema, DefineQuery(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineQuery").
$apply(Schema, RemoveQuery(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveQuery").
$apply(Schema, DefineView(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineView").
$apply(Schema, RemoveView(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveView").
$apply(Schema, DefineTrigger(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineTrigger").
$apply(Schema, RemoveTrigger(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveTrigger").
$apply(Schema, DefineAutomation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineAutomation").
$apply(Schema, RemoveAutomation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveAutomation").
$apply(Schema, DefineOperation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineOperation").
$apply(Schema, RemoveOperation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveOperation").
$apply(Schema, DefineUnique(Object, Unique)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineUnique").
$apply(Schema, RemoveUnique(Object, Unique)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveUnique").
$apply(Schema, DefineSetting(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineSetting").
$apply(Schema, RemoveSetting(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveSetting").
$apply(Schema, DefineCapability(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineCapability").
$apply(Schema, RemoveCapability(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveCapability").
$apply(Schema, DeclareLedgerUnit(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DeclareLedgerUnit").
$apply(Schema, DeclareLedgerPool(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DeclareLedgerPool").
$apply(Schema, SetLedgerLimit(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 SetLedgerLimit").
$apply(Schema, RemoveLedgerDefinition(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveLedgerDefinition").
$apply(Schema, SetRetention(Object, Retention)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 SetRetention").
$apply(Schema, ClearRetention(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 ClearRetention").
$apply(Schema, SetPublication(Object, Publication)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 SetPublication").
$apply(Schema, ClearPublication(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 ClearPublication").
$apply(Schema, SetLanguageField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 SetLanguageField").
$apply(Schema, ClearLanguageField(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 ClearLanguageField").
$apply(Schema, SetTranslationGroup(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 SetTranslationGroup").
$apply(Schema, ClearTranslationGroup(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 ClearTranslationGroup").
$apply(Schema, RemoveObject(Id, DeleteRecords)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveObject").
$apply(Schema, RemoveRole(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveRole").
$apply(Schema, DefineMailTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineMailTemplate").
$apply(Schema, RemoveMailTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveMailTemplate").
$apply(Schema, DefineNoticeTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineNoticeTemplate").
$apply(Schema, RemoveNoticeTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveNoticeTemplate").
$apply(Schema, DefineToken(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineToken").
$apply(Schema, RemoveToken(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveToken").
$apply(Schema, RecordProduct(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RecordProduct").
$apply(Schema, RemoveProduct(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveProduct").
$apply(Schema, SetSearchable(Object, Fields)) := (ObjS is case(Object, [[O1] => O1]), case(Schema, [[V, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] => ( prim(intEq, [prim(arrLen(adt(strata.types.FieldId, [])), [Fields]), lit(int(0))]) -> con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [ObjS, lit(str(": a searchable declaration names a field; clear it to index none"))])]), Schema]) ; ( Look is app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Object), case(Look, [[] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [lit(str("no object type ")), ObjS])]), Schema]), [Def] => ( NewDef is case(Def, [[Id, Label, Fs, Cs, Rt, Pb, Lf, Tg, Un, _, AO] => con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [Id, Label, Fs, Cs, Rt, Pb, Lf, Tg, Un, con(std.Option, [array(adt(strata.types.FieldId, []))], 'Some', [Fields]), AO])]), NewObjs is app(app(app(app(ref(std.map.insert, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Object), NewDef), con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("set searchable fields of ")), ObjS])]), con(strata.types.TenantSchema, [], 'TenantSchema', [V, NewObjs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps])]) ) ]) ) ) ])).
$apply(Schema, ClearSearchable(Object)) := (ObjS is case(Object, [[O1] => O1]), case(Schema, [[V, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] => ( Look is app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Object), case(Look, [[] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [lit(str("no object type ")), ObjS])]), Schema]), [Def] => case(Def, [[Id, Label, Fs, Cs, Rt, Pb, Lf, Tg, Un, Srch, AO] => case(Srch, [[] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [ObjS, lit(str(" declares no searchable fields"))])]), Schema]), [_] => ( NewDef is con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [Id, Label, Fs, Cs, Rt, Pb, Lf, Tg, Un, con(std.Option, [array(adt(strata.types.FieldId, []))], 'None', []), AO]), NewObjs is app(app(app(app(ref(std.map.insert, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Object), NewDef), con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("clear searchable fields of ")), ObjS])]), con(strata.types.TenantSchema, [], 'TenantSchema', [V, NewObjs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps])]) ) ]) ]) ]) ) ])).
$apply(Schema, SetAppendOnly(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 SetAppendOnly").
$apply(Schema, RenameField(Object, From, To)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RenameField").
$apply(Schema, MoveField(Object, Field, Via, ToField)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 MoveField").
$apply(Schema, RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RetypeField").
$apply(Schema, DefineUiElement(Id, Element)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineUiElement").
$apply(Schema, RemoveUiElement(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveUiElement").
$apply(Schema, DefineHoldRule(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineHoldRule").
$apply(Schema, RemoveHoldRule(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveHoldRule").
$apply(Schema, DefineSeparation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 DefineSeparation").
$apply(Schema, RemoveSeparation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:157 RemoveSeparation").
note $apply :: doc("rust crates/kernel/src/search.rs:132-159 search::apply [rules: mut-threading] -- Apply [`SchemaChange::SetSearchable`] or [`SchemaChange::ClearSearchable`] to a working copy and describe it. Setting replaces the declaration there; clearing one that is not declared, and changing an object type that does not exist, is refused. What the declaration names is checked with the whole schema ([`problems`]).").

def $candidates_in :: arrow(array(adt(strata.types.Record, [])), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.kernel.search.Probe, []), [], array(adt(strata.kernel.search.Candidate, []))))).
$candidates_in(Records, Def, Probe) := hole(array(adt(strata.kernel.search.Candidate, [])), "crates/kernel/src/search.rs:360").
note $candidates_in :: doc("rust crates/kernel/src/search.rs:360-376 search::candidates_in [rules: iterator-as-array] -- The records of `records` (in ascending id order) that a probe selects: the reference definition of an index probe, which the memory store answers with and the index of the SQLite adapter answers the same as.").

def $decide :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.kernel.search.Plan, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(array(adt(strata.kernel.search.Candidate, [])), [], arrow(int, [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.search.Decided, []), adt(strata.types.DomainError, [])]))))))).
$decide(State, Plan, Object, Candidates, Room, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.search.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/search.rs:519").
note $decide :: doc("rust crates/kernel/src/search.rs:519-582 search::decide [rules: loop-as-recursion, usize-as-int] [loops: L554 for carries consumed: ?, hits: ?; exits exhausted, ?, break, continue] -- Decide candidates of `object`, in order, for the reader of `ctx`, stopping with the candidate that makes the `room`-th hit. A candidate is a hit when the record exists, the reader may read it, and at least one field it matched in is a field the reader may read and still matches the query in the record as the reader receives it. `InsufficientState` names a record the snapshot lacks.").

def $entries_of :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], array(tuple(adt(strata.types.FieldId, []), array(str))))).
$entries_of(Def, Record) := hole(array(tuple(adt(strata.types.FieldId, []), array(str))), "crates/kernel/src/search.rs:253").
note $entries_of :: doc("rust crates/kernel/src/search.rs:253-261 search::entries_of -- The index entries of a record: for each indexed field of its type that holds tokens, the field and its tokens, in field order. This is what a store writes in the commit of the record.").

def $field_tokens :: arrow(adt(strata.types.Value, []), [], array(str)).
$field_tokens(Null()) := prim(arrEmpty(str), []).
$field_tokens(Bool(Value2)) := prim(arrEmpty(str), []).
$field_tokens(Int(Value2)) := prim(arrEmpty(str), []).
$field_tokens(Str(Value2)) := app(ref(strata.kernel.search.tokens_of), Value2).
$field_tokens(Time(Value2)) := prim(arrEmpty(str), []).
$field_tokens(Ref(Value2)) := prim(arrEmpty(str), []).
$field_tokens(List(Value2)) := app(ref(strata.kernel.search.tokens_of), case(prim(arrFold(adt(strata.types.Value, []), option(str)), [Value2, con(std.Option, [str], 'None', []), fn(F3, Acc3, option(str), [], arrow(adt(strata.types.Value, []), [], option(str)), fn(G3, It, adt(strata.types.Value, []), [], option(str), case(It, [[] => Acc3, [_] => Acc3, [_] => Acc3, [S] => case(Acc3, [[] => con(std.Option, [str], 'Some', [S]), [A] => con(std.Option, [str], 'Some', [prim(strAppend, [A, prim(strAppend, [lit(str("\n")), S])])])]), [_] => Acc3, [_] => Acc3, [_] => Acc3])))]), [[] => lit(str("")), [J] => J])).
note $field_tokens :: doc("rust crates/kernel/src/search.rs:234-249 search::field_tokens -- The tokens of the value of a field: those of a string, those of the items of a list of strings, and none for a value of another type.").

def $indexed_fields :: arrow(adt(strata.types.ObjectTypeDef, []), [], set(adt(strata.types.FieldId, []))).
$indexed_fields(Def) := case(Def, [[_, _, Fields, _, _, _, _, _, _, Searchable, _] => (Listed is case(Searchable, [[] => prim(arrEmpty(adt(strata.types.FieldId, [])), []), [Lst] => Lst]), app(app(ref(std.set.of_array, [adt(strata.types.FieldId, [])]), cmp(adt(strata.types.FieldId, []))), app(app(ref(std.array.filter, [adt(strata.types.FieldId, [])]), fn(_, Id, adt(strata.types.FieldId, []), [], bool, (Look is app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fields), Id), case(Look, [[] => lit(bool(false)), [F] => case(F, [[_, _, Ty, _, _, _, _, Pers, _, _] => ( app(ref(strata.kernel.search.text_like), Ty) -> case(Pers, [[] => lit(bool(true)), [PD] => case(PD, [[_, _, Sr] => Sr])]) ; lit(bool(false)) )])])))), Listed)))]).
note $indexed_fields :: doc("rust crates/kernel/src/search.rs:103-118 search::indexed_fields -- The fields of an object type that the search index holds: those it lists as searchable, that exist, have a text type and are not personal unless their personal declaration says `searchable` (D-6585).").

def $is_search :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_search(DefineObject(Id, Label)) := lit(bool(false)).
$is_search(DefineField(Object, Field)) := lit(bool(false)).
$is_search(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_search(RemoveField(Object, Field)) := lit(bool(false)).
$is_search(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_search(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_search(DefineRole(Value)) := lit(bool(false)).
$is_search(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_search(DefinePolicy(Value)) := lit(bool(false)).
$is_search(RemovePolicy(Value)) := lit(bool(false)).
$is_search(DefineWorkflow(Value)) := lit(bool(false)).
$is_search(RemoveWorkflow(Value)) := lit(bool(false)).
$is_search(DefineQuery(Value)) := lit(bool(false)).
$is_search(RemoveQuery(Value)) := lit(bool(false)).
$is_search(DefineView(Value)) := lit(bool(false)).
$is_search(RemoveView(Value)) := lit(bool(false)).
$is_search(DefineTrigger(Value)) := lit(bool(false)).
$is_search(RemoveTrigger(Value)) := lit(bool(false)).
$is_search(DefineAutomation(Value)) := lit(bool(false)).
$is_search(RemoveAutomation(Value)) := lit(bool(false)).
$is_search(DefineOperation(Value)) := lit(bool(false)).
$is_search(RemoveOperation(Value)) := lit(bool(false)).
$is_search(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_search(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_search(DefineSetting(Value)) := lit(bool(false)).
$is_search(RemoveSetting(Value)) := lit(bool(false)).
$is_search(DefineCapability(Value)) := lit(bool(false)).
$is_search(RemoveCapability(Value)) := lit(bool(false)).
$is_search(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_search(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_search(SetLedgerLimit(Value)) := lit(bool(false)).
$is_search(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_search(SetRetention(Object, Retention)) := lit(bool(false)).
$is_search(ClearRetention(Object)) := lit(bool(false)).
$is_search(SetPublication(Object, Publication)) := lit(bool(false)).
$is_search(ClearPublication(Object)) := lit(bool(false)).
$is_search(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_search(ClearLanguageField(Object)) := lit(bool(false)).
$is_search(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_search(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_search(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_search(RemoveRole(Value)) := lit(bool(false)).
$is_search(DefineMailTemplate(Value)) := lit(bool(false)).
$is_search(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_search(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_search(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_search(DefineToken(Value)) := lit(bool(false)).
$is_search(RemoveToken(Value)) := lit(bool(false)).
$is_search(RecordProduct(Value)) := lit(bool(false)).
$is_search(RemoveProduct(Value)) := lit(bool(false)).
$is_search(SetSearchable(Object, Fields)) := lit(bool(true)).
$is_search(ClearSearchable(Object)) := lit(bool(true)).
$is_search(SetAppendOnly(Object)) := lit(bool(false)).
$is_search(RenameField(Object, From, To)) := lit(bool(false)).
$is_search(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_search(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_search(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_search(RemoveUiElement(Value)) := lit(bool(false)).
$is_search(DefineHoldRule(Value)) := lit(bool(false)).
$is_search(RemoveHoldRule(Value)) := lit(bool(false)).
$is_search(DefineSeparation(Value)) := lit(bool(false)).
$is_search(RemoveSeparation(Value)) := lit(bool(false)).
note $is_search :: doc("rust crates/kernel/src/search.rs:121-126 search::is_search -- Whether `change` is one this module applies.").

def $matching_fields :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(array(adt(strata.types.FieldId, [])), [], arrow(array(str), [], array(adt(strata.types.FieldId, [])))))).
$matching_fields(Def, Record, Fields, Query) := hole(array(adt(strata.types.FieldId, [])), "crates/kernel/src/search.rs:271").
note $matching_fields :: doc("rust crates/kernel/src/search.rs:271-284 search::matching_fields -- The fields among `fields` (and indexed) of `record` that match the query tokens.").

def $plan :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.kernel.search.SearchRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.search.Plan, []), adt(strata.types.DomainError, [])])))).
$plan(Tenant, Request, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.search.Plan, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/search.rs:398").
note $plan :: doc("rust crates/kernel/src/search.rs:398-476 search::plan [rules: loop-as-recursion] [loops: L426 for carries nothing; exits exhausted, return | L453 for carries objects: ?; exits exhausted, continue] -- Plan a request for the reader of `ctx`: refuse a query that has no token, too many tokens or too many bytes, a page size outside 1 to [`limits::MAX_PAGE_SIZE`], and an object type that does not exist; list the object types to search and, of each, the searchable fields the reader is not statically barred from reading.").

def $position :: arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.kernel.search.SearchCursor, []))).
$position(Object, Id) := hole(adt(strata.kernel.search.SearchCursor, []), "crates/kernel/src/search.rs:601").
note $position :: doc("rust crates/kernel/src/search.rs:601-606 search::position -- The cursor of a candidate.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := case(Schema, [[_, Objs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => prim(arrFold(adt(strata.types.ObjectTypeDef, []), array(str)), [app(ref(std.map.values, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), Objs), Problems, fn(F1, Acc, array(str), [], arrow(adt(strata.types.ObjectTypeDef, []), [], array(str)), fn(G1, Obj, adt(strata.types.ObjectTypeDef, []), [], array(str), case(Obj, [[Id, _, Fs, _, _, _, _, _, _, Srch, _] => (ObjS is case(Id, [[O1] => O1]), case(Srch, [[] => Acc, [Listed] => ( Len is prim(arrLen(adt(strata.types.FieldId, [])), [Listed]), A1 is ( prim(intEq, [Len, lit(int(0))]) -> prim(arrPush(str), [Acc, prim(strAppend, [ObjS, lit(str(": a searchable declaration names a field"))])]) ; Acc ), A2 is ( prim(intLt, [app(ref(strata.kernel.search.MAX_SEARCHABLE_FIELDS), lit(unit)), Len]) -> prim(arrPush(str), [A1, prim(strAppend, [lit(str("limit: ")), prim(strAppend, [ObjS, prim(strAppend, [lit(str(": ")), prim(strAppend, [prim(strOfInt, [Len]), prim(strAppend, [lit(str(" searchable fields, more than the maximum of ")), prim(strOfInt, [app(ref(strata.kernel.search.MAX_SEARCHABLE_FIELDS), lit(unit))])])])])])])]) ; A1 ), R is prim(arrFold(adt(strata.types.FieldId, []), adt(std.Tuple2, [set(adt(strata.types.FieldId, [])), array(str)])), [Listed, con(std.Tuple2, [set(adt(strata.types.FieldId, [])), array(str)], 'Mk', [ref(std.set.empty, [adt(strata.types.FieldId, [])]), A2]), fn(F2, St, adt(std.Tuple2, [set(adt(strata.types.FieldId, [])), array(str)]), [], arrow(adt(strata.types.FieldId, []), [], adt(std.Tuple2, [set(adt(strata.types.FieldId, [])), array(str)])), fn(G2, Fid, adt(strata.types.FieldId, []), [], adt(std.Tuple2, [set(adt(strata.types.FieldId, [])), array(str)]), case(St, [[Seen, P0] => (FidS is case(Fid, [[F1] => F1]), Dup is app(app(app(ref(std.set.has, [adt(strata.types.FieldId, [])]), cmp(adt(strata.types.FieldId, []))), Seen), Fid), P1 is ( Dup -> prim(arrPush(str), [P0, prim(strAppend, [ObjS, prim(strAppend, [lit(str(": searchable field ")), prim(strAppend, [FidS, lit(str(" is named twice"))])])])]) ; P0 ), Look is app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fs), Fid), P2 is case(Look, [[] => prim(arrPush(str), [P1, prim(strAppend, [ObjS, prim(strAppend, [lit(str(": searchable field ")), prim(strAppend, [FidS, lit(str(" is not a field"))])])])]), [Def] => case(Def, [[_, _, Ty, _, _, _, _, Pers, _, _] => (TyOk is app(ref(strata.kernel.search.text_like), Ty), TyName is app(ref(strata.kernel.types.FieldType.name), Ty), P1b is ( TyOk -> P1 ; prim(arrPush(str), [P1, prim(strAppend, [ObjS, prim(strAppend, [lit(str(": searchable field ")), prim(strAppend, [FidS, prim(strAppend, [lit(str(" of type ")), prim(strAppend, [TyName, lit(str(" is not text"))])])])])])]) ), case(Pers, [[] => P1b, [PD] => case(PD, [[_, _, Sr] => ( prim(boolNot, [Sr]) -> prim(arrPush(str), [P1b, prim(strAppend, [ObjS, prim(strAppend, [lit(str(": searchable field ")), prim(strAppend, [FidS, lit(str(" is personal and its declaration is not searchable (D-6585)"))])])])]) ; P1b )])]))])]), con(std.Tuple2, [set(adt(strata.types.FieldId, [])), array(str)], 'Mk', [app(app(app(ref(std.set.insert, [adt(strata.types.FieldId, [])]), cmp(adt(strata.types.FieldId, []))), Seen), Fid), P2]))])))]), case(R, [[_, Pf] => Pf]) ) ]) ) ])))])]).
note $problems :: doc("rust crates/kernel/src/search.rs:164-206 search::problems [rules: loop-as-recursion, mut-threading] [loops: L165 for carries problems: array(str); exits exhausted, continue | L183 for (nested 1) carries seen: ?, problems: array(str); exits exhausted] -- The problems of the searchable declarations of a schema, pushed to `problems`: a field the type lacks, a field that is not text, a personal field whose declaration is not searchable, a field named twice, and too many fields.").

def $record_independent :: arrow(adt(strata.types.Expr, []), [], bool).
$record_independent(Rule) := hole(bool, "crates/kernel/src/search.rs:384").
note $record_independent :: doc("rust crates/kernel/src/search.rs:384-392 search::record_independent -- Whether a read rule can be decided without the record: it names no field of the record and follows no reference, so it depends on the reader and the time alone.").

def $refuse :: arrow(str, [], adt(strata.types.DomainError, [])).
$refuse(Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/search.rs:378").
note $refuse :: doc("rust crates/kernel/src/search.rs:378-380 search::refuse [rules: into-string-as-str]").

def $text_like :: arrow(adt(strata.types.FieldType, []), [], bool).
$text_like(Str()) := lit(bool(true)).
$text_like(Int()) := lit(bool(false)).
$text_like(Bool()) := lit(bool(false)).
$text_like(Time()) := lit(bool(false)).
$text_like(Ref(Target, OnDelete)) := lit(bool(false)).
$text_like(List(Value)) := case(Value, [[] => lit(bool(true)), [] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false)), [_, _] => lit(bool(false)), [_] => lit(bool(false)), [_, _, _] => lit(bool(false)), [] => lit(bool(false))]).
$text_like(File(MediaTypes, MaxBytes, Renditions)) := lit(bool(false)).
$text_like(Language()) := lit(bool(false)).
note $text_like :: doc("rust crates/kernel/src/search.rs:92-98 search::text_like -- The type of a field is one that has text to search: a string or a list of strings.").

def $tokens_of :: arrow(str, [], array(str)).
$tokens_of(Text) := hole(array(str), "crates/kernel/src/search.rs:214").
note $tokens_of :: doc("rust crates/kernel/src/search.rs:214-230 search::tokens_of [rules: loop-as-recursion] [loops: L217 for carries seen: ?, out: array(str); exits exhausted, break] -- The tokens of a text, in order of first occurrence, each once. See the module documentation for the rule; the index and the query both use this function.").

