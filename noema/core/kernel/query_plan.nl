module strata.kernel.query_plan.

type $Operand :: Lit(adt(strata.types.Value, [])) | Param(str) | Principal().
derive $Operand :: [eq].
note $Operand :: doc("rust crates/kernel/src/query_plan.rs:100 query_plan::Operand -- What an index probe compares the field with.").
type $Probe :: Eq(adt(strata.kernel.query_plan.Operand, [])) | InList(array(adt(strata.types.Value, []))) | InParam(str) | Range(array(tuple(adt(strata.types.CmpOp, []), adt(strata.kernel.query_plan.Operand, [])))).
derive $Probe :: [eq].
note $Probe :: doc("rust crates/kernel/src/query_plan.rs:109 query_plan::Probe -- The condition of an index plan.").
type $PlanOrder :: Id() | Field(descending: bool) | By(attribute: str, descending: bool).
derive $PlanOrder :: [eq].
note $PlanOrder :: doc("rust crates/kernel/src/query_plan.rs:122 query_plan::PlanOrder -- The order an index plan returns rows in.").
type $IndexPair :: IndexPair(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), order: str).
derive $IndexPair :: [eq, cmp].
note $IndexPair :: doc("rust crates/kernel/src/query_plan.rs:146 query_plan::IndexPair -- A pair index a store keeps (KRN-2921): the records of `object` by their value of `field`, each value's records in the order of the attribute `order` and then the record id.").
type $IndexPlan :: IndexPlan(field: adt(strata.types.FieldId, []), probe: adt(strata.kernel.query_plan.Probe, []), order: adt(strata.kernel.query_plan.PlanOrder, [])).
derive $IndexPlan :: [eq].
note $IndexPlan :: doc("rust crates/kernel/src/query_plan.rs:154 query_plan::IndexPlan -- A query served by the index of one field.").
type $QueryPlan :: Window() | Index(adt(strata.kernel.query_plan.IndexPlan, [])) | Scan(str).
derive $QueryPlan :: [eq].
note $QueryPlan :: doc("rust crates/kernel/src/query_plan.rs:162 query_plan::QueryPlan -- How a named query is served.").
type $Atom :: Eq(adt(strata.kernel.query_plan.Operand, [])) | In(adt(strata.kernel.query_plan.Probe, [])) | Bound(adt(strata.types.CmpOp, []), adt(strata.kernel.query_plan.Operand, [])).
note $Atom :: doc("rust crates/kernel/src/query_plan.rs:182 query_plan::Atom -- One top-level condition of a filter, as an index sees it.").
type $FilterAccess :: Scan() | Unknown() | Values(field: adt(strata.types.FieldId, []), values: array(adt(strata.types.Value, []))).
derive $FilterAccess :: [eq].
note $FilterAccess :: doc("rust crates/kernel/src/query_plan.rs:426 query_plan::FilterAccess -- How an aggregate reaches the records its query filter selects (AGG-2326).").
type $Resolved :: Unknown() | Empty() | Degraded() | Streams(array(tuple(adt(strata.types.IndexBound, []), adt(strata.types.IndexBound, [])))).
note $Resolved :: doc("rust crates/kernel/src/query_plan.rs:921 query_plan::Resolved -- What a plan's probe comes to for one request.").
type $Start :: Beginning() | AfterId(adt(strata.types.RecordId, [])) | At(adt(strata.types.IndexPosition, [])).
note $Start :: doc("rust crates/kernel/src/query_plan.rs:1093 query_plan::Start -- Where a planned read starts.").
type $End :: Exhausted() | Full() | Bound().
note $End :: doc("rust crates/kernel/src/query_plan.rs:1246 query_plan::End -- How a planned read ended.").
type $Stream :: Stream(lower: adt(strata.types.IndexBound, []), upper: adt(strata.types.IndexBound, []), after: option(adt(strata.types.IndexPosition, [])), buffer: array(adt(strata.types.Record, [])), done: bool).
note $Stream :: doc("rust crates/kernel/src/query_plan.rs:1256 query_plan::Stream -- One stream of candidates: the records of one pair of bounds, fetched a page at a time.").
type $Collector :: Collector(fields: set(str), found: set(adt(strata.types.StateNeed, []))).
note $Collector :: doc("rust crates/kernel/src/query_plan.rs:1318 query_plan::Collector -- What a read run by [`read_missing`] gathers (KRN-2922): every record a row it examines refers to through a reference field that the query's filter, a read policy of the reader's roles or a field's read condition follows, and that the snapshot lacks.").
type $Reader :: Reader(lookup: adt(strata.kernel.rules.Lookup, []), ctx: adt(strata.types.Context, []), roles: set(adt(strata.types.RoleId, [])), params: map(str, adt(strata.types.Value, [])), collect: option(adt(strata.kernel.query_plan.Collector, []))).
note $Reader :: doc("rust crates/kernel/src/query_plan.rs:1411 query_plan::Reader -- A reader of one named query against one snapshot.").
type $FieldStats :: FieldStats(records: u64, distinct: u64, nulls: u64, common: array(tuple(adt(strata.types.Value, []), u64))).
derive $FieldStats :: [eq].
note $FieldStats :: doc("rust crates/kernel/src/query_plan.rs:2121 query_plan::FieldStats -- The statistics of one field of an object type (D-8705): how many records, how many distinct values, how many without a value, and the most common values with their counts. A private copy: they are served to the system principal only (SCL-011).").
type $TypeStats :: TypeStats(records: u64, fields: map(adt(strata.types.FieldId, []), adt(strata.kernel.query_plan.FieldStats, []))).
derive $TypeStats :: [eq].
note $TypeStats :: doc("rust crates/kernel/src/query_plan.rs:2132 query_plan::TypeStats -- The statistics a store keeps of an object type in the commit, maintained by every delta (D-8705): its record count and each field's statistics. Every store counts by [`stat_key`] and [`stat_values`], so all keep the same statistics and choose the same plan (SCL-004).").
type $ExplainedPlan :: ExplainedPlan(plan: str, estimate: u64).
derive $ExplainedPlan :: [eq].
note $ExplainedPlan :: doc("rust crates/kernel/src/query_plan.rs:2356 query_plan::ExplainedPlan -- One plan as explain-query shows it.").
type $Explain :: Explain(query: str, chosen: adt(strata.kernel.query_plan.ExplainedPlan, []), default: str, sound: array(adt(strata.kernel.query_plan.ExplainedPlan, [])), scan_reason: option(str), hint: option(str), stats: map(str, adt(strata.kernel.query_plan.FieldStats, []))).
derive $Explain :: [eq].
note $Explain :: doc("rust crates/kernel/src/query_plan.rs:2365 query_plan::Explain -- What explain-query answers (D-8703, SCL-011): the plan the statistics choose, the plan that serves the query without them, every sound plan with its estimate, why a scan is a scan and the one change that would plan it, and the statistics.").

def $COMMON_VALUES :: arrow(unit, [], int).
$COMMON_VALUES(Unit) := lit(int(8)).
note $COMMON_VALUES :: doc("rust crates/kernel/src/query_plan.rs:2115-2115 query_plan::COMMON_VALUES [rules: const-as-unit-arrow, usize-as-int] -- The most common values a field's statistics keep.").

def $Collector.new :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(option(adt(strata.types.Expr, [])), [], adt(strata.kernel.query_plan.Collector, [])))))).
$Collector.new(Schema, Object, Principal, Roles, Filter) := hole(adt(strata.kernel.query_plan.Collector, []), "crates/kernel/src/query_plan.rs:1325").
note $Collector.new :: doc("rust crates/kernel/src/query_plan.rs:1325-1381 query_plan::Collector::new [rules: loop-as-recursion] [loops: L1336 for carries nothing; exits exhausted | L1351 for carries nothing; exits exhausted | L1353 for (nested 1) carries nothing; exits exhausted | L1371 for carries nothing; exits exhausted]").

def $Collector.note :: arrow(adt(strata.kernel.query_plan.Collector, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Record, []), [], adt(strata.kernel.query_plan.Collector, [])))).
$Collector.note(Self, Lookup, Record) := hole(adt(strata.kernel.query_plan.Collector, []), "crates/kernel/src/query_plan.rs:1384").
note $Collector.note :: doc("rust crates/kernel/src/query_plan.rs:1384-1407 query_plan::Collector::note [rules: loop-as-recursion, mut-threading] [loops: L1388 for carries nothing; exits exhausted, continue] -- The records `record` refers to through the followed fields that the snapshot lacks.").

def $INDEX_KEY_BYTES :: arrow(unit, [], int).
$INDEX_KEY_BYTES(Unit) := lit(int(240)).
note $INDEX_KEY_BYTES :: doc("rust crates/kernel/src/query_plan.rs:87-87 query_plan::INDEX_KEY_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest canonical JSON of a value the store's record index holds a key for, in bytes. A value longer than this has no index entry. The SQLite adapter's cut-off is this constant.").

def $INDEX_PAGE :: arrow(unit, [], u32).
$INDEX_PAGE(Unit) := hole(u32, "crates/kernel/src/query_plan.rs:90").
note $INDEX_PAGE :: doc("rust crates/kernel/src/query_plan.rs:90-90 query_plan::INDEX_PAGE [rules: const-as-unit-arrow] -- The candidates one `StateNeed::IndexPage` asks for.").

def $MAX_IN_VALUES :: arrow(unit, [], int).
$MAX_IN_VALUES(Unit) := lit(int(16)).
note $MAX_IN_VALUES :: doc("rust crates/kernel/src/query_plan.rs:96-96 query_plan::MAX_IN_VALUES [rules: const-as-unit-arrow, usize-as-int] -- The most values of a `field in list` probe; a longer list is answered by a scan.").

def $MAX_PLAN_CANDIDATES :: arrow(unit, [], u32).
$MAX_PLAN_CANDIDATES(Unit) := hole(u32, "crates/kernel/src/query_plan.rs:93").
note $MAX_PLAN_CANDIDATES :: doc("rust crates/kernel/src/query_plan.rs:93-93 query_plan::MAX_PLAN_CANDIDATES [rules: const-as-unit-arrow] -- The most candidates one planned read examines (KRN-2521): eight pages of candidates.").

def $PlanOrder.descending :: arrow(adt(strata.kernel.query_plan.PlanOrder, []), [], bool).
$PlanOrder.descending(Id()) := lit(bool(false)).
$PlanOrder.descending(Field(Descending)) := Descending.
$PlanOrder.descending(By(Attribute, Descending)) := Descending.
note $PlanOrder.descending :: doc("rust crates/kernel/src/query_plan.rs:135-140 query_plan::PlanOrder::descending -- Whether the plan's values come in descending order.").

def $QueryPlan.is_scan :: arrow(adt(strata.kernel.query_plan.QueryPlan, []), [], bool).
$QueryPlan.is_scan(Window()) := lit(bool(false)).
$QueryPlan.is_scan(Index(F1)) := lit(bool(false)).
$QueryPlan.is_scan(Scan(F1)) := lit(bool(true)).
note $QueryPlan.is_scan :: doc("rust crates/kernel/src/query_plan.rs:172-174 query_plan::QueryPlan::is_scan").

def $Reader.absorb(TT) :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Result, [TT, adt(strata.types.DomainError, [])]), [], arrow(arrow(unit, [], TT), [], tuple(adt(strata.types.Result, [TT, adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])))))).
$Reader.absorb(Self, Record, Outcome, Instead) := hole(tuple(adt(strata.types.Result, [TT, adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1424").
note $Reader.absorb :: doc("rust crates/kernel/src/query_plan.rs:1424-1443 query_plan::Reader::absorb [rules: fn-trait-as-arrow, mut-threading] -- The outcome of a step on `record`, or, when collecting, `instead` for a step that lacks a record the row refers to, after noting the row's missing records.").

def $Reader.children :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], arrow(adt(strata.types.RecordId, []), [], arrow(str, [], adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])])))))).
$Reader.children(Self, Object, Via, Node, Name) := hole(adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/query_plan.rs:1602").
note $Reader.children :: doc("rust crates/kernel/src/query_plan.rs:1602-1629 query_plan::Reader::children -- The children of a record through its parent field, in the order of the pair index (by creation, then id), read as one level of a descendants walk. More than MAX_TREE_CHILDREN is a refusal.").

def $Reader.descendants :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.types.TreeDef, []), [], arrow(option(adt(strata.types.PageCursor, [])), [], arrow(u32, [], tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), array(u32), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, []))))))).
$Reader.descendants(Self, Def, Tree, Cursor, Size) := hole(tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), array(u32), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1503").
note $Reader.descendants :: doc("rust crates/kernel/src/query_plan.rs:1503-1598 query_plan::Reader::descendants [rules: loop-as-recursion, mut-threading] [loops: L1539 for carries seen: ?, found: array(tuple(adt(strata.types.Record, []), u32)), frontier: ?; exits exhausted, ?, break, return | L1541 for (nested 1) carries seen: ?, found: array(tuple(adt(strata.types.Record, []), u32)), next: ?; exits exhausted, ?, return | L1542 for (nested 2) carries seen: ?, found: array(tuple(adt(strata.types.Record, []), u32)), next: ?; exits exhausted, ?, continue, return | L1574 for (nested 1) carries nothing; exits exhausted, ?, return] -- The descendants of the record the root parameter names, level by level (WG-5510). Each level is the children of the level above, read through the pair index of the parent field. A record the reader may not read is not expanded, so nothing below it is returned; the rows are those the filter passes, the root excluded, in level order and then by child order. A tree deeper than the declared depth, a cycle, more than MAX_TREE_CHILDREN children of one record, or more than MAX_TREE_NODES records in all, is a refusal. The page is an offset into that whole answer.").

def $Reader.evaluate :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(option(adt(strata.types.Expr, [])), [], arrow(adt(strata.types.Record, []), [], adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])])))).
$Reader.evaluate(Self, Filter, Record) := hole(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), "crates/kernel/src/query_plan.rs:1469").
note $Reader.evaluate :: doc("rust crates/kernel/src/query_plan.rs:1469-1495 query_plan::Reader::evaluate").

def $Reader.index :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.kernel.query_plan.IndexPlan, []), [], arrow(array(tuple(adt(strata.types.IndexBound, []), adt(strata.types.IndexBound, []))), [], arrow(adt(strata.kernel.query_plan.Start, []), [], arrow(u32, [], tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, []))))))))).
$Reader.index(Self, Def, Query, Plan, Bounds, Start, Size) := hole(tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1783").
note $Reader.index :: doc("rust crates/kernel/src/query_plan.rs:1783-1891 query_plan::Reader::index [rules: alias-expanded, loop-as-recursion, mut-threading] [loops: L1811 loop carries examined: u32, last_examined: option(adt(strata.types.IndexPosition, [])), last_visible: option(adt(strata.types.IndexPosition, [])), rows: array(adt(strata.types.Record, [])), last_row: option(adt(strata.types.IndexPosition, [])); exits ?, break-value | L1812 for (nested 1) carries nothing; exits exhausted, ?] -- A planned read (KRN-2520, KRN-2521): merge the streams of candidates in the plan's order, and keep each candidate the reader may see and the filter holds of, until the page is full, the candidates end or the bound is reached.").

def $Reader.keyed :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.types.QueryId, []), [], tuple(adt(strata.types.Result, [array(tuple(array(adt(strata.types.Value, [])), adt(strata.types.Record, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, []))))).
$Reader.keyed(Self, Def, Query) := hole(tuple(adt(strata.types.Result, [array(tuple(array(adt(strata.types.Value, [])), adt(strata.types.Record, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1668").
note $Reader.keyed :: doc("rust crates/kernel/src/query_plan.rs:1668-1726 query_plan::Reader::keyed [rules: loop-as-recursion, mut-threading] [loops: L1691 for carries keyed: ?; exits exhausted, ?, continue | L1700 for (nested 1) carries key: ?; exits exhausted, break | L1712 for carries nothing; exits exhausted, return] -- Every row of the query, sorted: the scan (KRN-1287, KRN-1288). The filter and the order see each record as the reader receives it.").

def $Reader.passes :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(option(adt(strata.types.Expr, [])), [], arrow(adt(strata.types.Record, []), [], tuple(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, []))))).
$Reader.passes(Self, Filter, Record) := hole(tuple(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1464").
note $Reader.passes :: doc("rust crates/kernel/src/query_plan.rs:1464-1467 query_plan::Reader::passes [rules: mut-threading] -- Whether the filter holds of the record as the reader receives it (KRN-2522). A record the filter cannot be evaluated on is left out; a reference the snapshot lacks is `InsufficientState`.").

def $Reader.scan :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(int, [], arrow(u32, [], tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, []))))))).
$Reader.scan(Self, Def, Query, Offset, Size) := hole(tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1728").
note $Reader.scan :: doc("rust crates/kernel/src/query_plan.rs:1728-1746 query_plan::Reader::scan [rules: alias-expanded, mut-threading, usize-as-int]").

def $Reader.scan_from :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.kernel.query_plan.IndexPlan, []), [], arrow(adt(strata.kernel.query_plan.Start, []), [], arrow(u32, [], tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])))))))).
$Reader.scan_from(Self, Def, Query, Plan, Start, Size) := hole(tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1752").
note $Reader.scan_from :: doc("rust crates/kernel/src/query_plan.rs:1752-1778 query_plan::Reader::scan_from [rules: alias-expanded, mut-threading] -- The scan from the position a planned read started at, with an offset cursor: the answer of a request that examined its whole bound without reaching a record the reader may read (KRN-2522). The scan's rows are in the plan's order, so those at or before the position are a prefix of them.").

def $Reader.shown :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.Record, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Record, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])))).
$Reader.shown(Self, Record) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Record, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1450").
note $Reader.shown :: doc("rust crates/kernel/src/query_plan.rs:1450-1459 query_plan::Reader::shown [rules: mut-threading]").

def $Reader.visible :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.Record, []), [], tuple(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])))).
$Reader.visible(Self, Record) := hole(tuple(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1445").
note $Reader.visible :: doc("rust crates/kernel/src/query_plan.rs:1445-1448 query_plan::Reader::visible [rules: mut-threading]").

def $Reader.window :: arrow(adt(strata.kernel.query_plan.Reader, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(option(adt(strata.types.RecordId, [])), [], arrow(u32, [], tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])))))).
$Reader.window(Self, Def, After, Size) := hole(tuple(adt(strata.types.Result, [tuple(array(adt(strata.types.Record, [])), option(adt(strata.types.PageCursor, []))), adt(strata.types.DomainError, [])]), adt(strata.kernel.query_plan.Reader, [])), "crates/kernel/src/query_plan.rs:1632").
note $Reader.window :: doc("rust crates/kernel/src/query_plan.rs:1632-1664 query_plan::Reader::window [rules: alias-expanded, loop-as-recursion, mut-threading] [loops: L1647 for carries seen: ?; exits exhausted, ?] -- A window of the object type in id order (KRN-1286).").

def $atom_of :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.QueryDef, []), [], option(tuple(str, adt(strata.kernel.query_plan.Atom, []))))).
$atom_of(Lit(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Lit").
$atom_of(Var(Scope, Field), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Var").
$atom_of(Through(Scope, Reference, Field), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Through").
$atom_of(Param(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Param").
$atom_of(Now(), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Now").
$atom_of(Principal(), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Principal").
$atom_of(HasRole(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 HasRole").
$atom_of(Not(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Not").
$atom_of(And(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 And").
$atom_of(Or(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Or").
$atom_of(Cmp(Op, Left, Right), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:233 Cmp").
$atom_of(In(Item, List), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:245 In").
$atom_of(IsNull(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 IsNull").
$atom_of(Len(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Len").
$atom_of(Lower(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Lower").
$atom_of(Contains(Haystack, Needle), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Contains").
$atom_of(StartsWith(Text, Prefix), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 StartsWith").
$atom_of(IsSlug(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 IsSlug").
$atom_of(Graphemes(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Graphemes").
$atom_of(IsEmoji(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 IsEmoji").
$atom_of(AncestorOf(X, Y, Object, Via), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 AncestorOf").
$atom_of(If(Condition, Then, Else), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 If").
$atom_of(Arith(Op, Left, Right), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Arith").
$atom_of(MsBetween(From, To), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 MsBetween").
$atom_of(Duration(Unit, Amount), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Duration").
$atom_of(Concat(Left, Right), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Concat").
$atom_of(Text(Value), Def) := hole(option(tuple(str, adt(strata.kernel.query_plan.Atom, []))), "crates/kernel/src/query_plan.rs:259 Text").
note $atom_of :: doc("rust crates/kernel/src/query_plan.rs:231-261 query_plan::atom_of").

def $chosen_plan :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], adt(strata.kernel.query_plan.QueryPlan, [])))).
$chosen_plan(Schema, Def, None()) := hole(adt(strata.kernel.query_plan.QueryPlan, []), "crates/kernel/src/query_plan.rs:2254 None").
$chosen_plan(Schema, Def, Some(F1)) := hole(adt(strata.kernel.query_plan.QueryPlan, []), "crates/kernel/src/query_plan.rs:2250 Some").
note $chosen_plan :: doc("rust crates/kernel/src/query_plan.rs:2248-2256 query_plan::chosen_plan -- The plan that serves a read of a query: the choice of [`plan_with_stats`] among the sound plans when the store keeps statistics, [`plan_query`]'s otherwise (SCL-012).").

def $conjuncts :: arrow(adt(strata.types.Expr, []), [], arrow(array(adt(strata.types.Expr, [])), [], array(adt(strata.types.Expr, [])))).
$conjuncts(Lit(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Lit', [Value])]).
$conjuncts(Var(Scope, Field), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Var', [Scope, Field])]).
$conjuncts(Through(Scope, Reference, Field), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Through', [Scope, Reference, Field])]).
$conjuncts(Param(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Param', [Value])]).
$conjuncts(Now(), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Now', [])]).
$conjuncts(Principal(), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Principal', [])]).
$conjuncts(HasRole(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'HasRole', [Value])]).
$conjuncts(Not(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Not', [Value])]).
$conjuncts(And(Value), Out) := prim(arrFold(adt(strata.types.Expr, []), array(adt(strata.types.Expr, []))), [Value, Out, fn(_, Acc, array(adt(strata.types.Expr, [])), [], arrow(adt(strata.types.Expr, []), [], array(adt(strata.types.Expr, []))), fn(_, Item, adt(strata.types.Expr, []), [], array(adt(strata.types.Expr, [])), app(app(ref(strata.kernel.query_plan.conjuncts), Item), Acc)))]).
$conjuncts(Or(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Or', [Value])]).
$conjuncts(Cmp(Op, Left, Right), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Cmp', [Op, Left, Right])]).
$conjuncts(In(Item, List), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'In', [Item, List])]).
$conjuncts(IsNull(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'IsNull', [Value])]).
$conjuncts(Len(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Len', [Value])]).
$conjuncts(Lower(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Lower', [Value])]).
$conjuncts(Contains(Haystack, Needle), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Contains', [Haystack, Needle])]).
$conjuncts(StartsWith(Text, Prefix), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'StartsWith', [Text, Prefix])]).
$conjuncts(IsSlug(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'IsSlug', [Value])]).
$conjuncts(Graphemes(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Graphemes', [Value])]).
$conjuncts(IsEmoji(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'IsEmoji', [Value])]).
$conjuncts(AncestorOf(X, Y, Object, Via), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'AncestorOf', [X, Y, Object, Via])]).
$conjuncts(If(Condition, Then, Else), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'If', [Condition, Then, Else])]).
$conjuncts(Arith(Op, Left, Right), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Arith', [Op, Left, Right])]).
$conjuncts(MsBetween(From, To), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'MsBetween', [From, To])]).
$conjuncts(Duration(Unit, Amount), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Duration', [Unit, Amount])]).
$conjuncts(Concat(Left, Right), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Concat', [Left, Right])]).
$conjuncts(Text(Value), Out) := prim(arrPush(adt(strata.types.Expr, [])), [Out, con(strata.types.Expr, [], 'Text', [Value])]).
note $conjuncts :: doc("rust crates/kernel/src/query_plan.rs:188-197 query_plan::conjuncts [rules: loop-as-recursion, mut-threading] [loops: L191 for carries nothing; exits exhausted]").

def $describe :: arrow(adt(strata.kernel.query_plan.QueryPlan, []), [], str).
$describe(Window()) := hole(str, "crates/kernel/src/query_plan.rs:602 Window").
$describe(Index(F1)) := hole(str, "crates/kernel/src/query_plan.rs:607 Index").
$describe(Scan(F1)) := hole(str, "crates/kernel/src/query_plan.rs:609 Scan").
note $describe :: doc("rust crates/kernel/src/query_plan.rs:600-611 query_plan::describe -- How a plan reads, for a sentence.").

def $estimate :: arrow(adt(strata.kernel.query_plan.QueryPlan, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.kernel.query_plan.FieldStats, [])), [], arrow(u64, [], u64))).
$estimate(Plan, Stats, Records) := hole(u64, "crates/kernel/src/query_plan.rs:2300").
note $estimate :: doc("rust crates/kernel/src/query_plan.rs:2300-2330 query_plan::estimate -- The candidates a plan is estimated to examine, from the statistics of its field; the type's record count for a window or a scan, or when there are no statistics.").

def $exactly :: arrow(adt(strata.types.Value, []), [], tuple(adt(strata.types.IndexBound, []), adt(strata.types.IndexBound, []))).
$exactly(Value) := con(std.Tuple2, [adt(strata.types.IndexBound, []), adt(strata.types.IndexBound, [])], 'Mk', [con(strata.types.IndexBound, [], 'IndexBound', [Value, lit(bool(true))]), con(strata.types.IndexBound, [], 'IndexBound', [Value, lit(bool(true))])]).
note $exactly :: doc("rust crates/kernel/src/query_plan.rs:952-963 query_plan::exactly").

def $explain_query :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(adt(strata.types.Principal, []), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], adt(strata.types.Result, [adt(strata.kernel.query_plan.Explain, []), adt(strata.types.DomainError, [])]))))).
$explain_query(State, Query, Principal, Kept) := hole(adt(strata.types.Result, [adt(strata.kernel.query_plan.Explain, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/query_plan.rs:2378").
note $explain_query :: doc("rust crates/kernel/src/query_plan.rs:2378-2439 query_plan::explain_query -- Explain a named query, for the system principal only: statistics are a copy of field values that every reader is not allowed, so any other principal is refused with `unauthorized` whatever the query and the tenant hold (SCL-011).").

def $fetch :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.StateNeed, []), [], adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]))).
$fetch(Lookup, Need) := hole(adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/query_plan.rs:857").
note $fetch :: doc("rust crates/kernel/src/query_plan.rs:857-898 query_plan::fetch -- A page of candidates through the snapshot, which must cover it.").

def $field_of :: arrow(adt(strata.types.Expr, []), [], option(str)).
$field_of(Lit(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Lit").
$field_of(Var(Scope, Field)) := hole(option(str), "crates/kernel/src/query_plan.rs:201 Var").
$field_of(Through(Scope, Reference, Field)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Through").
$field_of(Param(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Param").
$field_of(Now()) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Now").
$field_of(Principal()) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Principal").
$field_of(HasRole(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 HasRole").
$field_of(Not(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Not").
$field_of(And(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 And").
$field_of(Or(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Or").
$field_of(Cmp(Op, Left, Right)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Cmp").
$field_of(In(Item, List)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 In").
$field_of(IsNull(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 IsNull").
$field_of(Len(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Len").
$field_of(Lower(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Lower").
$field_of(Contains(Haystack, Needle)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Contains").
$field_of(StartsWith(Text, Prefix)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 StartsWith").
$field_of(IsSlug(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 IsSlug").
$field_of(Graphemes(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Graphemes").
$field_of(IsEmoji(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 IsEmoji").
$field_of(AncestorOf(X, Y, Object, Via)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 AncestorOf").
$field_of(If(Condition, Then, Else)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 If").
$field_of(Arith(Op, Left, Right)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Arith").
$field_of(MsBetween(From, To)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 MsBetween").
$field_of(Duration(Unit, Amount)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Duration").
$field_of(Concat(Left, Right)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Concat").
$field_of(Text(Value)) := hole(option(str), "crates/kernel/src/query_plan.rs:202 Text").
note $field_of :: doc("rust crates/kernel/src/query_plan.rs:199-204 query_plan::field_of").

def $field_stats :: arrow(array(adt(strata.types.Record, [])), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.kernel.query_plan.FieldStats, []))).
$field_stats(Records, Field) := hole(adt(strata.kernel.query_plan.FieldStats, []), "crates/kernel/src/query_plan.rs:2176").
note $field_stats :: doc("rust crates/kernel/src/query_plan.rs:2176-2193 query_plan::field_stats [rules: iterator-as-array, loop-as-recursion] [loops: L2182 for carries total: ?, present: ?, counts: map(str, u64); exits exhausted | L2186 for (nested 1) carries counts: map(str, u64); exits exhausted] -- The statistics of `field` over `records`, counted exactly as a store keeps them.").

def $field_stats_of :: arrow(u64, [], arrow(u64, [], arrow(u64, [], arrow(array(tuple(str, u64)), [], adt(strata.kernel.query_plan.FieldStats, []))))).
$field_stats_of(Records, Present, Distinct, Top) := hole(adt(strata.kernel.query_plan.FieldStats, []), "crates/kernel/src/query_plan.rs:2156").
note $field_stats_of :: doc("rust crates/kernel/src/query_plan.rs:2156-2173 query_plan::field_stats_of -- A field's statistics from its counts: `present` of `records` hold a value, `distinct` keys are counted, and `top` holds at least the [`COMMON_VALUES`] largest counts (ties by key).").

def $filter_access :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(option(adt(strata.types.Principal, [])), [], adt(strata.kernel.query_plan.FilterAccess, []))))).
$filter_access(Schema, Def, Params, Principal) := hole(adt(strata.kernel.query_plan.FilterAccess, []), "crates/kernel/src/query_plan.rs:440").
note $filter_access :: doc("rust crates/kernel/src/query_plan.rs:440-490 query_plan::filter_access [rules: loop-as-recursion] [loops: L454 for carries nothing; exits exhausted, continue, return | L471 for (nested 1) carries values: ?; exits exhausted, return] -- How the query filter of `def` reaches its records. An equality or a list of values on an indexable field at the top level of the filter is answered by the record index; the first such condition is used, equalities before lists. Anything else, or a value the index cannot hold, is [`FilterAccess::Scan`]. The whole filter is still evaluated on each record it returns.").

def $flip :: arrow(adt(strata.types.CmpOp, []), [], adt(strata.types.CmpOp, [])).
$flip(Eq()) := con(strata.types.CmpOp, [], 'Eq', []).
$flip(Ne()) := con(strata.types.CmpOp, [], 'Ne', []).
$flip(Lt()) := con(strata.types.CmpOp, [], 'Gt', []).
$flip(Le()) := con(strata.types.CmpOp, [], 'Ge', []).
$flip(Gt()) := con(strata.types.CmpOp, [], 'Lt', []).
$flip(Ge()) := con(strata.types.CmpOp, [], 'Le', []).
note $flip :: doc("rust crates/kernel/src/query_plan.rs:221-229 query_plan::flip -- The comparison with its sides swapped: `a < b` is `b > a`.").

def $followed :: arrow(adt(strata.types.Expr, []), [], arrow(set(str), [], set(str))).
$followed(Lit(Value), Out) := Out.
$followed(Var(Scope, Field), Out) := Out.
$followed(Through(Scope, Reference, Field), Out) := app(app(app(ref(std.set.insert, [str]), cmp(str)), Out), Reference).
$followed(Param(Value), Out) := Out.
$followed(Now(), Out) := Out.
$followed(Principal(), Out) := Out.
$followed(HasRole(Value), Out) := Out.
$followed(Not(Value), Out) := app(app(ref(strata.kernel.query_plan.followed), Value), Out).
$followed(And(Value), Out) := prim(arrFold(adt(strata.types.Expr, []), set(str)), [Value, Out, fn(_, Acc, set(str), [], arrow(adt(strata.types.Expr, []), [], set(str)), fn(_, Item, adt(strata.types.Expr, []), [], set(str), app(app(ref(strata.kernel.query_plan.followed), Item), Acc)))]).
$followed(Or(Value), Out) := prim(arrFold(adt(strata.types.Expr, []), set(str)), [Value, Out, fn(_, Acc, set(str), [], arrow(adt(strata.types.Expr, []), [], set(str)), fn(_, Item, adt(strata.types.Expr, []), [], set(str), app(app(ref(strata.kernel.query_plan.followed), Item), Acc)))]).
$followed(Cmp(Op, Left, Right), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), Left), Out), app(app(ref(strata.kernel.query_plan.followed), Right), S1)).
$followed(In(Item, List), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), Item), Out), app(app(ref(strata.kernel.query_plan.followed), List), S1)).
$followed(IsNull(Value), Out) := app(app(ref(strata.kernel.query_plan.followed), Value), Out).
$followed(Len(Value), Out) := app(app(ref(strata.kernel.query_plan.followed), Value), Out).
$followed(Lower(Value), Out) := app(app(ref(strata.kernel.query_plan.followed), Value), Out).
$followed(Contains(Haystack, Needle), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), Haystack), Out), app(app(ref(strata.kernel.query_plan.followed), Needle), S1)).
$followed(StartsWith(Text, Prefix), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), Text), Out), app(app(ref(strata.kernel.query_plan.followed), Prefix), S1)).
$followed(IsSlug(Value), Out) := app(app(ref(strata.kernel.query_plan.followed), Value), Out).
$followed(Graphemes(Value), Out) := app(app(ref(strata.kernel.query_plan.followed), Value), Out).
$followed(IsEmoji(Value), Out) := app(app(ref(strata.kernel.query_plan.followed), Value), Out).
$followed(AncestorOf(X, Y, Object, Via), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), X), Out), S2 is app(app(ref(strata.kernel.query_plan.followed), Y), S1), S3 is app(app(ref(strata.kernel.query_plan.followed), Object), S2), app(app(ref(strata.kernel.query_plan.followed), Via), S3)).
$followed(If(Condition, Then, Else), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), Condition), Out), S2 is app(app(ref(strata.kernel.query_plan.followed), Then), S1), app(app(ref(strata.kernel.query_plan.followed), Else), S2)).
$followed(Arith(Op, Left, Right), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), Left), Out), app(app(ref(strata.kernel.query_plan.followed), Right), S1)).
$followed(MsBetween(From, To), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), From), Out), app(app(ref(strata.kernel.query_plan.followed), To), S1)).
$followed(Duration(Unit, Amount), Out) := app(app(ref(strata.kernel.query_plan.followed), Amount), Out).
$followed(Concat(Left, Right), Out) := (S1 is app(app(ref(strata.kernel.query_plan.followed), Left), Out), app(app(ref(strata.kernel.query_plan.followed), Right), S1)).
$followed(Text(Value), Out) := app(app(ref(strata.kernel.query_plan.followed), Value), Out).
note $followed :: doc("rust crates/kernel/src/query_plan.rs:1266-1313 query_plan::followed [rules: loop-as-recursion, mut-threading] [loops: L1287 for carries nothing; exits exhausted] -- The reference fields an expression follows (`Expr::Through`), by name.").

def $for_query :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.kernel.query_plan.TypeStats, []), [], adt(strata.kernel.query_plan.TypeStats, [])))).
$for_query(Schema, Def, Stats) := hole(adt(strata.kernel.query_plan.TypeStats, []), "crates/kernel/src/query_plan.rs:2217").
note $for_query :: doc("rust crates/kernel/src/query_plan.rs:2217-2230 query_plan::for_query -- The statistics of a type kept to the fields a query's plans can read: its indexable fields.").

def $index_cmp :: arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.RecordId, []), [], arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.RecordId, []), [], arrow(bool, [], ordering))))).
$index_cmp(A, AId, B, BId, Descending) := (V is app(app(cmp(adt(strata.types.Value, [])), A), B), R is ( Descending -> case(V, [[] => con(std.Ordering, [], 'Gt', []), [] => con(std.Ordering, [], 'Eq', []), [] => con(std.Ordering, [], 'Lt', [])]) ; V ), case(R, [[] => R, [] => app(app(cmp(adt(strata.types.RecordId, [])), AId), BId), [] => R])).
note $index_cmp :: doc("rust crates/kernel/src/query_plan.rs:774-788 query_plan::index_cmp -- The order of an index page: the value (reversed when descending), then the record id ascending, the tie order of every named query.").

def $index_need :: arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.kernel.query_plan.IndexPlan, []), [], arrow(adt(strata.types.IndexBound, []), [], arrow(adt(strata.types.IndexBound, []), [], arrow(option(adt(strata.types.IndexPosition, [])), [], adt(strata.types.StateNeed, [])))))).
$index_need(Def, Plan, Lower, Upper, After) := hole(adt(strata.types.StateNeed, []), "crates/kernel/src/query_plan.rs:1125").
note $index_need :: doc("rust crates/kernel/src/query_plan.rs:1125-1155 query_plan::index_need -- The need of one page of a stream: an index page of the plan's field, or, for a pair plan, a pair page of the stream's one value (its bounds are that value).").

def $index_page :: arrow(array(adt(strata.types.Record, [])), [], arrow(adt(strata.types.FieldId, []), [], arrow(adt(strata.types.IndexBound, []), [], arrow(adt(strata.types.IndexBound, []), [], arrow(bool, [], arrow(option(adt(strata.types.IndexPosition, [])), [], arrow(u32, [], array(adt(strata.types.Record, []))))))))).
$index_page(Records, Field, Lower, Upper, Descending, After, Limit) := hole(array(adt(strata.types.Record, [])), "crates/kernel/src/query_plan.rs:799").
note $index_page :: doc("rust crates/kernel/src/query_plan.rs:799-819 query_plan::index_page [rules: iterator-as-array] -- The answer to `StateNeed::IndexPage` from a set of records: those whose value of `field` is a single value (not `null`, not a list) between the bounds and after `after`, in the page's order, at most `limit`. Every store answers exactly this (KRN-2525); the memory store and the kernel's own lookup compute it here.").

def $index_pairs :: arrow(adt(strata.types.TenantSchema, []), [], set(adt(strata.kernel.query_plan.IndexPair, []))).
$index_pairs(Schema) := hole(set(adt(strata.kernel.query_plan.IndexPair, [])), "crates/kernel/src/query_plan.rs:570").
note $index_pairs :: doc("rust crates/kernel/src/query_plan.rs:570-597 query_plan::index_pairs -- The pair indexes the plans of a schema's queries read (KRN-2921): what a store keeps.").

def $indexable :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(str, [], adt(strata.types.Result, [tuple(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), str]))).
$indexable(Object, Name) := hole(adt(strata.types.Result, [tuple(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), str]), "crates/kernel/src/query_plan.rs:264").
note $indexable :: doc("rust crates/kernel/src/query_plan.rs:264-287 query_plan::indexable -- The field an index plan may use, or why not.").

def $is_after :: arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.RecordId, []), [], arrow(adt(strata.types.IndexPosition, []), [], arrow(bool, [], bool)))).
$is_after(Value, Id, IndexPosition(AfterValue, AfterId), Descending) := (Order is app(app(app(app(app(ref(strata.kernel.query_plan.index_cmp), Value), Id), AfterValue), AfterId), Descending), app(app(eq(ordering), Order), con(std.Ordering, [], 'Gt', []))).
note $is_after :: doc("rust crates/kernel/src/query_plan.rs:791-793 query_plan::is_after -- Whether `(value, id)` comes after `after` in an index page's order.").

def $keyable :: arrow(adt(strata.types.Value, []), [], bool).
$keyable(Value) := hole(bool, "crates/kernel/src/query_plan.rs:948").
note $keyable :: doc("rust crates/kernel/src/query_plan.rs:948-950 query_plan::keyable").

def $lacks(TT) :: arrow(adt(strata.types.Result, [TT, adt(strata.types.DomainError, [])]), [], bool).
$lacks(Ok(Value)) := lit(bool(false)).
$lacks(Err(Error)) := lit(bool(true)).
note $lacks :: doc("rust crates/kernel/src/query_plan.rs:2100-2108 query_plan::lacks -- Whether a step failed for state the snapshot lacks.").

def $list_streams :: arrow(array(adt(strata.types.Value, [])), [], adt(strata.kernel.query_plan.Resolved, [])).
$list_streams(Items) := hole(adt(strata.kernel.query_plan.Resolved, []), "crates/kernel/src/query_plan.rs:966").
note $list_streams :: doc("rust crates/kernel/src/query_plan.rs:966-985 query_plan::list_streams [rules: loop-as-recursion] [loops: L968 for carries values: ?; exits exhausted, continue, return] -- `field in items`: one equality stream per distinct value. A `null` item matches nothing.").

def $named_needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(option(u32), [], arrow(option(adt(strata.types.PageCursor, [])), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], array(adt(strata.types.StateNeed, [])))))))).
$named_needs(Schema, Def, Params, Asked, Cursor, Stats) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/query_plan.rs:1193").
note $named_needs :: doc("rust crates/kernel/src/query_plan.rs:1193-1241 query_plan::named_needs -- The state a named query read is expected to need: the window, the scan, or the first page of candidates of each stream. Nothing for a request the kernel will refuse, and nothing for a probe on `principal`, which the kernel asks for once it knows the reader.").

def $operand_of :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.QueryDef, []), [], option(adt(strata.kernel.query_plan.Operand, [])))).
$operand_of(Lit(V), Def) := ( app(ref(strata.kernel.query_plan.scalar), V) -> con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'Some', [con(strata.kernel.query_plan.Operand, [], 'Lit', [V])]) ; con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []) ).
$operand_of(Param(Name), Def) := case(Def, [[_, _, _, Params, _, _, _, _, _] => ( app(app(app(ref(std.set.has, [str]), cmp(str)), Params), Name) -> con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'Some', [con(strata.kernel.query_plan.Operand, [], 'Param', [Name])]) ; con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []) )]).
$operand_of(Principal(), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'Some', [con(strata.kernel.query_plan.Operand, [], 'Principal', [])]).
$operand_of(Var(_, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Through(_, _, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Now(), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(HasRole(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Not(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(And(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Or(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Cmp(_, _, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(In(_, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(IsNull(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Len(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Lower(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Contains(_, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(StartsWith(_, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(IsSlug(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Graphemes(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(IsEmoji(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(AncestorOf(_, _, _, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(If(_, _, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Arith(_, _, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(MsBetween(_, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Duration(_, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Concat(_, _), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
$operand_of(Text(_), Def) := con(std.Option, [adt(strata.kernel.query_plan.Operand, [])], 'None', []).
note $operand_of :: doc("rust crates/kernel/src/query_plan.rs:211-218 query_plan::operand_of").

def $operand_value :: arrow(adt(strata.kernel.query_plan.Operand, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(option(adt(strata.types.Principal, [])), [], option(adt(strata.types.Value, []))))).
$operand_value(Operand, Params, Principal) := case(Operand, [[V] => con(std.Option, [adt(strata.types.Value, [])], 'Some', [V]), [Name] => (Got is app(app(app(ref(std.map.get, [str, adt(strata.types.Value, [])]), cmp(str)), Params), Name), con(std.Option, [adt(strata.types.Value, [])], 'Some', [case(Got, [[] => con(strata.types.Value, [], 'Null', []), [G] => G])])), [] => case(Principal, [[] => con(std.Option, [adt(strata.types.Value, [])], 'None', []), [P] => case(P, [[] => con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Null', [])]), [] => con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Null', [])]), [Id] => case(Id, [[S] => con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Str', [S])])])])])]).
note $operand_value :: doc("rust crates/kernel/src/query_plan.rs:933-946 query_plan::operand_value").

def $order_value :: arrow(adt(strata.types.Record, []), [], arrow(str, [], adt(strata.types.Value, []))).
$order_value(Record, Attribute) := hole(adt(strata.types.Value, []), "crates/kernel/src/query_plan.rs:823").
note $order_value :: doc("rust crates/kernel/src/query_plan.rs:823-825 query_plan::order_value -- The value of the attribute a pair index orders by: a field (`null` when missing), or `$created_at` or `$updated_at`. The scan orders by exactly this value.").

def $orderable :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(str, [], adt(strata.types.Result, [unit, str]))).
$orderable(Object, Name) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/query_plan.rs:494").
note $orderable :: doc("rust crates/kernel/src/query_plan.rs:494-514 query_plan::orderable -- Whether the pair index orders by `name`, or why not: `$created_at`, `$updated_at`, and an integer or time field an index may use (KRN-2920).").

def $page_size :: arrow(adt(strata.types.QueryDef, []), [], arrow(option(u32), [], adt(strata.types.Result, [u32, adt(strata.types.DomainError, [])]))).
$page_size(Def, Asked) := case(Def, [[_, _, _, _, _, Limit, _, _, _] => (Size is case(Asked, [[] => case(Limit, [[] => app(ref(strata.kernel.limits.DEFAULT_PAGE_SIZE), lit(unit)), [L] => L]), [A] => A]), Max is app(ref(strata.kernel.limits.MAX_PAGE_SIZE), lit(unit)), ( prim(iCmp(eq, u32), [Size, lit(u32(0))]) -> con(strata.types.Result, [u32, adt(strata.types.DomainError, [])], 'Err', [con(strata.types.DomainError, [], 'DomainError', [con(strata.types.ErrorKind, [], 'InvalidIntent', []), lit(str("a page size is at least 1")), prim(arrEmpty(adt(strata.types.Check, [])), []), con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])])]) ; ( prim(iCmp(gt, u32), [Size, Max]) -> con(strata.types.Result, [u32, adt(strata.types.DomainError, [])], 'Err', [con(strata.types.DomainError, [], 'DomainError', [con(strata.types.ErrorKind, [], 'LimitExceeded', []), prim(strAppend, [lit(str("a page size of ")), prim(strAppend, [prim(strOfInt, [prim(iToInt(u32), [Size])]), prim(strAppend, [lit(str(" is more than the maximum of ")), prim(strOfInt, [prim(iToInt(u32), [Max])])])])]), prim(arrEmpty(adt(strata.types.Check, [])), []), con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])])]) ; con(strata.types.Result, [u32, adt(strata.types.DomainError, [])], 'Ok', [Size]) ) )) ]).
note $page_size :: doc("rust crates/kernel/src/query_plan.rs:1163-1181 query_plan::page_size -- The page size of a named query read (KRN-1285): the one the request names, else the one the query declares, else the default.").

def $pair_page :: arrow(array(adt(strata.types.Record, [])), [], arrow(adt(strata.types.FieldId, []), [], arrow(adt(strata.types.Value, []), [], arrow(str, [], arrow(bool, [], arrow(option(adt(strata.types.IndexPosition, [])), [], arrow(u32, [], array(adt(strata.types.Record, []))))))))).
$pair_page(Records, Field, Value, Order, Descending, After, Limit) := hole(array(adt(strata.types.Record, [])), "crates/kernel/src/query_plan.rs:834").
note $pair_page :: doc("rust crates/kernel/src/query_plan.rs:834-854 query_plan::pair_page [rules: iterator-as-array] -- The answer to `StateNeed::PairPage` from a set of records (KRN-2920, KRN-2921): those whose value of `field` is the single value `value`, in the order of their value of the attribute `order` (reversed when descending; a missing or `null` value is the least) and then the record id ascending, after the position `after` (a value of `order` and a record id), at most `limit`. Every store answers exactly this; the memory store, the kernel and a SQLite file whose pair index cannot order a record compute it here.").

def $pair_plan :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(array(tuple(str, adt(strata.kernel.query_plan.Atom, []))), [], arrow(adt(strata.types.OrderKey, []), [], adt(strata.types.Result, [adt(strata.kernel.query_plan.IndexPlan, []), str])))).
$pair_plan(Object, Atoms, Key) := hole(adt(strata.types.Result, [adt(strata.kernel.query_plan.IndexPlan, []), str]), "crates/kernel/src/query_plan.rs:518").
note $pair_plan :: doc("rust crates/kernel/src/query_plan.rs:518-567 query_plan::pair_plan [rules: loop-as-recursion] [loops: L530 for carries nothing; exits exhausted, return | L531 for (nested 1) carries nothing; exits exhausted, continue, return] -- The plan of an equality or a list of values on one field ordered by another attribute, or why there is none, as a clause.").

def $plan_hint :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], str)).
$plan_hint(Schema, Def) := hole(str, "crates/kernel/src/query_plan.rs:617").
note $plan_hint :: doc("rust crates/kernel/src/query_plan.rs:617-710 query_plan::plan_hint [rules: loop-as-recursion] [loops: L659 for carries nothing; exits exhausted, continue, return] -- The one change that would let an index serve a query that is a scan (KRN-2923), found by planning the query with each candidate change: ordering by its first key alone, by the record id ascending, by `$created_at`, or the removal of one field's read condition. When none does, it names the pair index the planner could not derive and why.").

def $plan_name :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], str))).
$plan_name(Schema, Def, Stats) := hole(str, "crates/kernel/src/query_plan.rs:2442").
note $plan_name :: doc("rust crates/kernel/src/query_plan.rs:2442-2444 query_plan::plan_name -- A plan as the slow-query log names it: its kind and the field it reads, never a value.").

def $plan_query :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], adt(strata.kernel.query_plan.QueryPlan, []))).
$plan_query(Schema, Def) := hole(adt(strata.kernel.query_plan.QueryPlan, []), "crates/kernel/src/query_plan.rs:295").
note $plan_query :: doc("rust crates/kernel/src/query_plan.rs:295-422 query_plan::plan_query [rules: loop-as-recursion] [loops: L369 for carries nothing; exits exhausted, return | L378 for carries nothing; exits exhausted, return] -- The plan of a named query (KRN-2520). Pure: a function of the schema and the definition.").

def $plan_value :: arrow(adt(strata.kernel.query_plan.IndexPlan, []), [], arrow(adt(strata.types.Record, []), [], adt(strata.types.Value, []))).
$plan_value(Plan, Record) := hole(adt(strata.types.Value, []), "crates/kernel/src/query_plan.rs:902").
note $plan_value :: doc("rust crates/kernel/src/query_plan.rs:902-907 query_plan::plan_value -- The value an index position of the plan holds for a record: the value of the plan's field, or of the attribute a pair plan orders by.").

def $plan_with_stats :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.kernel.query_plan.FieldStats, [])), [], arrow(u64, [], adt(strata.kernel.query_plan.QueryPlan, []))))).
$plan_with_stats(Schema, Def, Stats, Records) := hole(adt(strata.kernel.query_plan.QueryPlan, []), "crates/kernel/src/query_plan.rs:2335").
note $plan_with_stats :: doc("rust crates/kernel/src/query_plan.rs:2335-2352 query_plan::plan_with_stats [rules: loop-as-recursion] [loops: L2344 for carries best: adt(strata.kernel.query_plan.QueryPlan, []), cost: ?; exits exhausted] -- The plan the planner chooses with statistics: the sound plan with the fewest estimated candidates, [`plan_query`]'s on a tie. It chooses only among [`sound_plans`], so statistics change what a read costs and never its rows (D-8705, SCL-018).").

def $position :: arrow(adt(strata.kernel.query_plan.IndexPlan, []), [], arrow(adt(strata.types.Record, []), [], adt(strata.types.IndexPosition, []))).
$position(Plan, Record) := hole(adt(strata.types.IndexPosition, []), "crates/kernel/src/query_plan.rs:909").
note $position :: doc("rust crates/kernel/src/query_plan.rs:909-914 query_plan::position").

def $query_stats :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.QueryDef, []), [], adt(strata.kernel.query_plan.TypeStats, []))).
$query_stats(State, Def) := hole(adt(strata.kernel.query_plan.TypeStats, []), "crates/kernel/src/query_plan.rs:2234").
note $query_stats :: doc("rust crates/kernel/src/query_plan.rs:2234-2244 query_plan::query_stats -- The statistics of every indexable field of a query's object type, recounted from the records a complete snapshot holds of it.").

def $range_streams :: arrow(array(tuple(adt(strata.types.CmpOp, []), adt(strata.kernel.query_plan.Operand, []))), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(option(adt(strata.types.Principal, [])), [], adt(strata.kernel.query_plan.Resolved, [])))).
$range_streams(Bounds, Params, Principal) := hole(adt(strata.kernel.query_plan.Resolved, []), "crates/kernel/src/query_plan.rs:1017").
note $range_streams :: doc("rust crates/kernel/src/query_plan.rs:1017-1067 query_plan::range_streams [rules: loop-as-recursion] [loops: L1024 for carries lower: ?, upper: ?; exits exhausted, return] -- A range: an ordering comparison holds only between two integers, two times or two strings, so the stream is the values of the operand's kind between the tightest bounds.").

def $rangeable :: arrow(adt(strata.types.FieldType, []), [], bool).
$rangeable(Str()) := lit(bool(false)).
$rangeable(Int()) := lit(bool(true)).
$rangeable(Bool()) := lit(bool(false)).
$rangeable(Time()) := lit(bool(true)).
$rangeable(Ref(Target, OnDelete)) := lit(bool(false)).
$rangeable(List(Value)) := lit(bool(false)).
$rangeable(File(MediaTypes, MaxBytes, Renditions)) := lit(bool(false)).
$rangeable(Language()) := lit(bool(false)).
note $rangeable :: doc("rust crates/kernel/src/query_plan.rs:290-292 query_plan::rangeable -- The index orders the values of integer and time fields (KRN-2525).").

def $read_missing :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], array(adt(strata.types.StateNeed, []))))).
$read_missing(State, Request, Ctx) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/query_plan.rs:2013").
note $read_missing :: doc("rust crates/kernel/src/query_plan.rs:2013-2015 query_plan::read_missing -- Everything a read lacks in `state` that the kernel can name at once (KRN-2922, WG-5180): the read is run with every row that lacks a record it refers to passed over, and the result is every record those rows refer to that the snapshot lacks (through the reference fields the query's filter, the reader's read policies and the fields' read conditions follow), together with the window, page of candidates or record the run stopped at. Its rows are discarded. A row passed over takes no part in the page, so the run examines at least the candidates the read itself examines once they are loaded: loading what it names answers every one of them in the same round, and a read takes at most one round per page of candidates it examines, whatever its page size. The records are named one by one (`StateNeed::Record`), never as their object type.").

def $read_missing_with_stats :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], array(adt(strata.types.StateNeed, [])))))).
$read_missing_with_stats(State, Request, Ctx, Stats) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/query_plan.rs:2018").
note $read_missing_with_stats :: doc("rust crates/kernel/src/query_plan.rs:2018-2097 query_plan::read_missing_with_stats [rules: loop-as-recursion] [loops: L2078 for carries found: set(adt(strata.types.StateNeed, [])); exits exhausted] -- [`read_missing`] for a read planned with the store's statistics ([`chosen_plan`]).").

def $read_named :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(option(u32), [], arrow(option(adt(strata.types.PageCursor, [])), [], arrow(adt(strata.types.Context, []), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])])))))))).
$read_named(Lookup, Query, Params, Asked, Cursor, Ctx, Stats) := hole(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/query_plan.rs:1895").
note $read_named :: doc("rust crates/kernel/src/query_plan.rs:1895-1920 query_plan::read_named -- Answer a named query read against a snapshot (KRN-1285 to KRN-1288, KRN-2520 to KRN-2522).").

def $read_named_planned :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.query_plan.QueryPlan, []), [], adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]))))).
$read_named_planned(State, Request, Ctx, Plan) := hole(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/query_plan.rs:2448").
note $read_named_planned :: doc("rust crates/kernel/src/query_plan.rs:2448-2485 query_plan::read_named_planned -- Answer a named query read with `plan` instead of the planner's: for the differential that holds every sound plan to the scan's rows (SCL-018). `plan` must be one of [`sound_plans`].").

def $read_named_with :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.QueryId, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(option(u32), [], arrow(option(adt(strata.types.PageCursor, [])), [], arrow(adt(strata.types.Context, []), [], arrow(option(adt(strata.kernel.query_plan.Collector, [])), [], arrow(option(adt(strata.kernel.query_plan.QueryPlan, [])), [], tuple(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), option(adt(strata.kernel.query_plan.Collector, []))))))))))).
$read_named_with(Lookup, Query, Params, Asked, Cursor, Ctx, Collect, Plan) := hole(tuple(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), option(adt(strata.kernel.query_plan.Collector, []))), "crates/kernel/src/query_plan.rs:1925").
note $read_named_with :: doc("rust crates/kernel/src/query_plan.rs:1925-2001 query_plan::read_named_with [rules: mut-ref-as-value, mut-threading] -- [`read_named`], gathering into `collect` what the rows it examines lack when it is given, and served by `plan` instead of [`plan_query`]'s when it is given.").

def $resolve :: arrow(adt(strata.kernel.query_plan.IndexPlan, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(option(adt(strata.types.Principal, [])), [], adt(strata.kernel.query_plan.Resolved, [])))).
$resolve(Plan, Params, Principal) := hole(adt(strata.kernel.query_plan.Resolved, []), "crates/kernel/src/query_plan.rs:1069").
note $resolve :: doc("rust crates/kernel/src/query_plan.rs:1069-1090 query_plan::resolve").

def $scalar :: arrow(adt(strata.types.Value, []), [], bool).
$scalar(Value) := case(Value, [[] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(true)), [_] => lit(bool(true)), [_] => lit(bool(true)), [_] => lit(bool(true)), [_] => lit(bool(false))]).
note $scalar :: doc("rust crates/kernel/src/query_plan.rs:207-209 query_plan::scalar -- A value an index holds one key for: not `null` and not a list.").

def $scan_warnings :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], array(adt(strata.types.Check, []))))).
$scan_warnings(Before, After, Changes) := hole(array(adt(strata.types.Check, [])), "crates/kernel/src/query_plan.rs:715").
note $scan_warnings :: doc("rust crates/kernel/src/query_plan.rs:715-751 query_plan::scan_warnings [rules: loop-as-recursion] [loops: L728 for carries warnings: array(adt(strata.types.Check, [])); exits exhausted, continue] -- The warnings of a schema change (KRN-2524): every query it defines that is a scan, and every query it turns from a planned one into a scan, each with the reason. Passed checks, so they never refuse the change.").

def $sound_plans :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], array(adt(strata.kernel.query_plan.QueryPlan, [])))).
$sound_plans(Schema, Def) := hole(array(adt(strata.kernel.query_plan.QueryPlan, [])), "crates/kernel/src/query_plan.rs:2262").
note $sound_plans :: doc("rust crates/kernel/src/query_plan.rs:2262-2296 query_plan::sound_plans [rules: loop-as-recursion] [loops: L2278 for carries plans: array(adt(strata.kernel.query_plan.QueryPlan, [])); exits exhausted, continue] -- The plans proved to give the scan's rows for a query (`Strata.Query.Plan.plan_eq_scan`): [`plan_query`]'s first, then, for a query in record id order, an index plan for every other top-level equality or list on an indexable field. Each reads candidates its condition names and applies the whole filter to them, so each returns the scan's rows in the same order.").

def $start_of :: arrow(adt(strata.kernel.query_plan.PlanOrder, []), [], arrow(option(adt(strata.types.PageCursor, [])), [], option(adt(strata.kernel.query_plan.Start, [])))).
$start_of(Order, Cursor) := hole(option(adt(strata.kernel.query_plan.Start, [])), "crates/kernel/src/query_plan.rs:1099").
note $start_of :: doc("rust crates/kernel/src/query_plan.rs:1099-1108 query_plan::start_of").

def $stat_key :: arrow(adt(strata.types.Value, []), [], option(str)).
$stat_key(Value) := hole(option(str), "crates/kernel/src/query_plan.rs:2139").
note $stat_key :: doc("rust crates/kernel/src/query_plan.rs:2139-2142 query_plan::stat_key -- The key a value is counted under: its canonical JSON, or `None` when that is longer than the index key limit (such a value makes its record present but is no distinct value).").

def $stat_values :: arrow(option(adt(strata.types.Value, [])), [], option(array(adt(strata.types.Value, [])))).
$stat_values(None()) := hole(option(array(adt(strata.types.Value, []))), "crates/kernel/src/query_plan.rs:2148 None").
$stat_values(Some(F1)) := hole(option(array(adt(strata.types.Value, []))), "crates/kernel/src/query_plan.rs:2148 Some").
note $stat_values :: doc("rust crates/kernel/src/query_plan.rs:2146-2152 query_plan::stat_values -- The values a field contributes to its statistics: none when absent or `null`, each element of a list, or the value itself.").

def $stream_start :: arrow(adt(strata.kernel.query_plan.Start, []), [], arrow(adt(strata.types.IndexBound, []), [], option(adt(strata.types.IndexPosition, [])))).
$stream_start(Beginning(), Lower) := hole(option(adt(strata.types.IndexPosition, [])), "crates/kernel/src/query_plan.rs:1114 Beginning").
$stream_start(AfterId(F1), Lower) := hole(option(adt(strata.types.IndexPosition, [])), "crates/kernel/src/query_plan.rs:1115 AfterId").
$stream_start(At(F1), Lower) := hole(option(adt(strata.types.IndexPosition, [])), "crates/kernel/src/query_plan.rs:1119 At").
note $stream_start :: doc("rust crates/kernel/src/query_plan.rs:1112-1121 query_plan::stream_start -- Where one stream starts. In id order every stream holds one value, so \"after id n\" is the position (that value, n) of the stream.").

def $tighter_lower :: arrow(option(adt(strata.types.IndexBound, [])), [], arrow(adt(strata.types.IndexBound, []), [], adt(strata.types.IndexBound, []))).
$tighter_lower(None(), New) := New.
$tighter_lower(Some(F1), New) := case(New, [[NV, NI] => case(F1, [[CV, CI] => (Ord is app(app(cmp(adt(strata.types.Value, [])), NV), CV), case(Ord, [[] => F1, [] => con(strata.types.IndexBound, [], 'IndexBound', [CV, prim(boolAnd, [CI, NI])]), [] => New]))])]).
note $tighter_lower :: doc("rust crates/kernel/src/query_plan.rs:987-999 query_plan::tighter_lower").

def $tighter_upper :: arrow(option(adt(strata.types.IndexBound, [])), [], arrow(adt(strata.types.IndexBound, []), [], adt(strata.types.IndexBound, []))).
$tighter_upper(None(), New) := New.
$tighter_upper(Some(F1), New) := case(New, [[NV, NI] => case(F1, [[CV, CI] => (Ord is app(app(cmp(adt(strata.types.Value, [])), NV), CV), case(Ord, [[] => New, [] => con(strata.types.IndexBound, [], 'IndexBound', [CV, prim(boolAnd, [CI, NI])]), [] => F1]))])]).
note $tighter_upper :: doc("rust crates/kernel/src/query_plan.rs:1001-1013 query_plan::tighter_upper").

def $type_stats :: arrow(array(adt(strata.types.Record, [])), [], adt(strata.kernel.query_plan.TypeStats, [])).
$type_stats(Records) := hole(adt(strata.kernel.query_plan.TypeStats, []), "crates/kernel/src/query_plan.rs:2197").
note $type_stats :: doc("rust crates/kernel/src/query_plan.rs:2197-2214 query_plan::type_stats [rules: iterator-as-array] -- The statistics of every field the records of a type hold, counted exactly: what a store's maintained statistics must equal.").

def $within :: arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.IndexBound, []), [], arrow(adt(strata.types.IndexBound, []), [], bool))).
$within(Value, Lower, Upper) := case(Lower, [[LV, LI] => case(Upper, [[UV, UI] => (Above is case(app(app(cmp(adt(strata.types.Value, [])), Value), LV), [[] => lit(bool(false)), [] => LI, [] => lit(bool(true))]), Below is case(app(app(cmp(adt(strata.types.Value, [])), Value), UV), [[] => lit(bool(true)), [] => UI, [] => lit(bool(false))]), prim(boolAnd, [Above, Below]))])]).
note $within :: doc("rust crates/kernel/src/query_plan.rs:758-770 query_plan::within -- Whether `value` lies between the bounds, in `Value`'s order.").

def $wrong_cursor :: arrow(unit, [], adt(strata.types.DomainError, [])).
$wrong_cursor(Unit) := con(strata.types.DomainError, [], 'DomainError', [con(strata.types.ErrorKind, [], 'InvalidIntent', []), lit(str("the cursor is not one this query issued")), prim(arrEmpty(adt(strata.types.Check, [])), []), con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]).
note $wrong_cursor :: doc("rust crates/kernel/src/query_plan.rs:1183-1188 query_plan::wrong_cursor").

