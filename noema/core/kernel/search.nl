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
$MAX_FIELD_TOKENS(Unit) := hole(int, "crates/kernel/src/search.rs:73").
note $MAX_FIELD_TOKENS :: doc("rust crates/kernel/src/search.rs:73-73 search::MAX_FIELD_TOKENS [rules: const-as-unit-arrow, usize-as-int] -- The most distinct tokens one field holds in the index: the first in reading order.").

def $MAX_QUERY_BYTES :: arrow(unit, [], int).
$MAX_QUERY_BYTES(Unit) := hole(int, "crates/kernel/src/search.rs:77").
note $MAX_QUERY_BYTES :: doc("rust crates/kernel/src/search.rs:77-77 search::MAX_QUERY_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest query, in bytes.").

def $MAX_QUERY_TOKENS :: arrow(unit, [], int).
$MAX_QUERY_TOKENS(Unit) := hole(int, "crates/kernel/src/search.rs:79").
note $MAX_QUERY_TOKENS :: doc("rust crates/kernel/src/search.rs:79-79 search::MAX_QUERY_TOKENS [rules: const-as-unit-arrow, usize-as-int] -- The most distinct tokens in a query.").

def $MAX_ROUNDS :: arrow(unit, [], int).
$MAX_ROUNDS(Unit) := hole(int, "crates/kernel/src/search.rs:85").
note $MAX_ROUNDS :: doc("rust crates/kernel/src/search.rs:85-85 search::MAX_ROUNDS [rules: const-as-unit-arrow, usize-as-int] -- How many times a decision may ask for more state before it is given up.").

def $MAX_SEARCHABLE_FIELDS :: arrow(unit, [], int).
$MAX_SEARCHABLE_FIELDS(Unit) := hole(int, "crates/kernel/src/search.rs:75").
note $MAX_SEARCHABLE_FIELDS :: doc("rust crates/kernel/src/search.rs:75-75 search::MAX_SEARCHABLE_FIELDS [rules: const-as-unit-arrow, usize-as-int] -- The most fields one record type declares searchable.").

def $MAX_TOKEN_CHARS :: arrow(unit, [], int).
$MAX_TOKEN_CHARS(Unit) := hole(int, "crates/kernel/src/search.rs:71").
note $MAX_TOKEN_CHARS :: doc("rust crates/kernel/src/search.rs:71-71 search::MAX_TOKEN_CHARS [rules: const-as-unit-arrow, usize-as-int] -- The longest token, in characters; a longer word is cut.").

def $SearchCursor.decode :: arrow(str, [], option(adt(strata.kernel.search.SearchCursor, []))).
$SearchCursor.decode(Text) := hole(option(adt(strata.kernel.search.SearchCursor, [])), "crates/kernel/src/search.rs:304").
note $SearchCursor.decode :: doc("rust crates/kernel/src/search.rs:304-313 search::SearchCursor::decode -- The cursor an [`SearchCursor::encode`] text stands for; `None` for any other text.").

def $SearchCursor.encode :: arrow(adt(strata.kernel.search.SearchCursor, []), [], str).
$SearchCursor.encode(Self) := hole(str, "crates/kernel/src/search.rs:299").
note $SearchCursor.encode :: doc("rust crates/kernel/src/search.rs:299-301 search::SearchCursor::encode -- The cursor as the browser holds it: `<id>~<object type>`. Opaque to the client.").

def $all_match :: arrow(array(str), [], arrow(array(str), [], bool)).
$all_match(Query, FieldTokens) := hole(bool, "crates/kernel/src/search.rs:264").
note $all_match :: doc("rust crates/kernel/src/search.rs:264-268 search::all_match -- Whether every query token is the start of a token in `field_tokens`.").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/search.rs:132").
note $apply :: doc("rust crates/kernel/src/search.rs:132-159 search::apply [rules: mut-threading] -- Apply [`SchemaChange::SetSearchable`] or [`SchemaChange::ClearSearchable`] to a working copy and describe it. Setting replaces the declaration there; clearing one that is not declared, and changing an object type that does not exist, is refused. What the declaration names is checked with the whole schema ([`problems`]).").

def $candidates_in :: arrow(array(adt(strata.types.Record, [])), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.kernel.search.Probe, []), [], array(adt(strata.kernel.search.Candidate, []))))).
$candidates_in(Records, Def, Probe) := hole(array(adt(strata.kernel.search.Candidate, [])), "crates/kernel/src/search.rs:360").
note $candidates_in :: doc("rust crates/kernel/src/search.rs:360-376 search::candidates_in [rules: iterator-as-array] -- The records of `records` (in ascending id order) that a probe selects: the reference definition of an index probe, which the memory store answers with and the index of the SQLite adapter answers the same as.").

def $decide :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.kernel.search.Plan, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(array(adt(strata.kernel.search.Candidate, [])), [], arrow(int, [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.search.Decided, []), adt(strata.types.DomainError, [])]))))))).
$decide(State, Plan, Object, Candidates, Room, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.search.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/search.rs:519").
note $decide :: doc("rust crates/kernel/src/search.rs:519-582 search::decide [rules: usize-as-int] -- Decide candidates of `object`, in order, for the reader of `ctx`, stopping with the candidate that makes the `room`-th hit. A candidate is a hit when the record exists, the reader may read it, and at least one field it matched in is a field the reader may read and still matches the query in the record as the reader receives it. `InsufficientState` names a record the snapshot lacks.").

def $entries_of :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], array(tuple(adt(strata.types.FieldId, []), array(str))))).
$entries_of(Def, Record) := hole(array(tuple(adt(strata.types.FieldId, []), array(str))), "crates/kernel/src/search.rs:253").
note $entries_of :: doc("rust crates/kernel/src/search.rs:253-261 search::entries_of -- The index entries of a record: for each indexed field of its type that holds tokens, the field and its tokens, in field order. This is what a store writes in the commit of the record.").

def $field_tokens :: arrow(adt(strata.types.Value, []), [], array(str)).
$field_tokens(Value) := hole(array(str), "crates/kernel/src/search.rs:234").
note $field_tokens :: doc("rust crates/kernel/src/search.rs:234-249 search::field_tokens -- The tokens of the value of a field: those of a string, those of the items of a list of strings, and none for a value of another type.").

def $indexed_fields :: arrow(adt(strata.types.ObjectTypeDef, []), [], set(adt(strata.types.FieldId, []))).
$indexed_fields(Def) := hole(set(adt(strata.types.FieldId, [])), "crates/kernel/src/search.rs:103").
note $indexed_fields :: doc("rust crates/kernel/src/search.rs:103-118 search::indexed_fields -- The fields of an object type that the search index holds: those it lists as searchable, that exist, have a text type and are not personal unless their personal declaration says `searchable` (D-6585).").

def $is_search :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_search(Change) := hole(bool, "crates/kernel/src/search.rs:121").
note $is_search :: doc("rust crates/kernel/src/search.rs:121-126 search::is_search -- Whether `change` is one this module applies.").

def $matching_fields :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(array(adt(strata.types.FieldId, [])), [], arrow(array(str), [], array(adt(strata.types.FieldId, [])))))).
$matching_fields(Def, Record, Fields, Query) := hole(array(adt(strata.types.FieldId, [])), "crates/kernel/src/search.rs:271").
note $matching_fields :: doc("rust crates/kernel/src/search.rs:271-284 search::matching_fields -- The fields among `fields` (and indexed) of `record` that match the query tokens.").

def $plan :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.kernel.search.SearchRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.search.Plan, []), adt(strata.types.DomainError, [])])))).
$plan(Tenant, Request, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.search.Plan, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/search.rs:398").
note $plan :: doc("rust crates/kernel/src/search.rs:398-476 search::plan -- Plan a request for the reader of `ctx`: refuse a query that has no token, too many tokens or too many bytes, a page size outside 1 to [`limits::MAX_PAGE_SIZE`], and an object type that does not exist; list the object types to search and, of each, the searchable fields the reader is not statically barred from reading.").

def $position :: arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.kernel.search.SearchCursor, []))).
$position(Object, Id) := hole(adt(strata.kernel.search.SearchCursor, []), "crates/kernel/src/search.rs:601").
note $position :: doc("rust crates/kernel/src/search.rs:601-606 search::position -- The cursor of a candidate.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/search.rs:164").
note $problems :: doc("rust crates/kernel/src/search.rs:164-206 search::problems [rules: mut-threading] -- The problems of the searchable declarations of a schema, pushed to `problems`: a field the type lacks, a field that is not text, a personal field whose declaration is not searchable, a field named twice, and too many fields.").

def $record_independent :: arrow(adt(strata.types.Expr, []), [], bool).
$record_independent(Rule) := hole(bool, "crates/kernel/src/search.rs:384").
note $record_independent :: doc("rust crates/kernel/src/search.rs:384-392 search::record_independent -- Whether a read rule can be decided without the record: it names no field of the record and follows no reference, so it depends on the reader and the time alone.").

def $refuse :: arrow(str, [], adt(strata.types.DomainError, [])).
$refuse(Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/search.rs:378").
note $refuse :: doc("rust crates/kernel/src/search.rs:378-380 search::refuse [rules: into-string-as-str]").

def $text_like :: arrow(adt(strata.types.FieldType, []), [], bool).
$text_like(Ty) := hole(bool, "crates/kernel/src/search.rs:92").
note $text_like :: doc("rust crates/kernel/src/search.rs:92-98 search::text_like -- The type of a field is one that has text to search: a string or a list of strings.").

def $tokens_of :: arrow(str, [], array(str)).
$tokens_of(Text) := hole(array(str), "crates/kernel/src/search.rs:214").
note $tokens_of :: doc("rust crates/kernel/src/search.rs:214-230 search::tokens_of -- The tokens of a text, in order of first occurrence, each once. See the module documentation for the rule; the index and the query both use this function.").

