module strata.projections.report.

type $Source :: Projection(str) | Records(adt(strata.types.ObjectTypeId, [])) | Summary(str).
derive $Source :: [eq].
note $Source :: doc("rust crates/projections/src/report.rs:45 report::Source").
type $Join :: Join(alias: str, field: str, projection: str).
derive $Join :: [eq].
note $Join :: doc("rust crates/projections/src/report.rs:55 report::Join -- A join to one record along a reference field of the source.").
type $FanOut :: FanOut(alias: str, projection: str, field: str, cap: u32).
derive $FanOut :: [eq].
note $FanOut :: doc("rust crates/projections/src/report.rs:65 report::FanOut -- A join to the records of another projection that refer to the source, at most `cap` each.").
type $Op :: Eq() | Ne() | Lt() | Le() | Gt() | Ge().
derive $Op :: [eq].
note $Op :: doc("rust crates/projections/src/report.rs:74 report::Op").
type $Filter :: Filter(column: str, op: adt(strata.projections.report.Op, []), value: adt(strata.projections.typed.Cell, [])).
derive $Filter :: [eq].
note $Filter :: doc("rust crates/projections/src/report.rs:84 report::Filter").
type $MeasureKind :: Count() | Sum() | Avg() | Min() | Max().
derive $MeasureKind :: [eq].
note $MeasureKind :: doc("rust crates/projections/src/report.rs:92 report::MeasureKind").
type $Measure :: Measure(kind: adt(strata.projections.report.MeasureKind, []), column: option(str)).
derive $Measure :: [eq].
note $Measure :: doc("rust crates/projections/src/report.rs:101 report::Measure").
type $Window :: Window(column: str, start: i64, end: i64).
derive $Window :: [eq].
note $Window :: doc("rust crates/projections/src/report.rs:109 report::Window -- `[start, end)` on a time column, in milliseconds.").
type $ReportDef :: ReportDef(id: str, source: adt(strata.projections.report.Source, []), joins: array(adt(strata.projections.report.Join, [])), fan_out: option(adt(strata.projections.report.FanOut, [])), filters: array(adt(strata.projections.report.Filter, [])), group_by: array(str), measures: array(adt(strata.projections.report.Measure, [])), window: option(adt(strata.projections.report.Window, [])), readers: array(adt(strata.types.RoleId, [])), retention_ms: i64, page_rows: option(u32)).
derive $ReportDef :: [eq].
note $ReportDef :: doc("rust crates/projections/src/report.rs:116 report::ReportDef").
type $RunProgress :: Running(pages: u64, position: u64, total: u64) | Done(pages: u64, groups: int) | Abandoned(reason: str).
derive $RunProgress :: [eq].
note $RunProgress :: doc("rust crates/projections/src/report.rs:162 report::RunProgress -- Where a run is.").
type $ResultRow :: ResultRow(group: array(adt(strata.projections.typed.Cell, [])), measures: array(adt(strata.projections.typed.Cell, []))).
derive $ResultRow :: [eq].
note $ResultRow :: doc("rust crates/projections/src/report.rs:179 report::ResultRow -- One group of a result: its key cells and one cell per measure.").
type $ReportResult :: ReportResult(run: i64, report: str, pin: adt(strata.projections.Stamp, []), pages: u64, rows: array(adt(strata.projections.report.ResultRow, [])), expires_at: i64).
derive $ReportResult :: [eq].
note $ReportResult :: doc("rust crates/projections/src/report.rs:186 report::ReportResult -- A stored result, labelled with the stamp it answers at.").
type $Acc :: Acc(count: i64, n: array(i64), sum: array(i128), min: array(option(i64)), max: array(option(i64))).
derive $Acc :: [eq].
note $Acc :: doc("rust crates/projections/src/report.rs:196 report::Acc").
type $Run :: Run(report: str, status: str, pin: adt(strata.projections.Stamp, []), deadline: i64, total: u64, position: u64, pages: u64, acc: array(tuple(array(adt(strata.projections.typed.Cell, [])), adt(strata.projections.report.Acc, []))), readers: array(adt(strata.types.Principal, []))).
note $Run :: doc("rust crates/projections/src/report.rs:205 report::Run").
type $Resolved :: Resolved(sql: str, kind: adt(strata.projections.typed.ColumnKind, []), time: bool).
note $Resolved :: doc("rust crates/projections/src/report.rs:259 report::Resolved -- A column of the snapshot query: its SQL expression and kind.").
type $Part :: Part(alias: str, table: str, stamp: adt(strata.projections.Stamp, []), shape: adt(strata.projections.typed.Shape, [])).
note $Part :: doc("rust crates/projections/src/report.rs:266 report::Part -- One source of a run as served: its alias, table, stamp and shape.").
type $Plan :: Plan(from: str, shapes: map(str, adt(strata.projections.typed.Shape, [])), tables: map(str, str), pin: adt(strata.projections.Stamp, [])).
note $Plan :: doc("rust crates/projections/src/report.rs:274 report::Plan -- The tables a definition reads and how to name their columns.").
type $Delivery :: Delivery(digest: i64, recipient: adt(strata.types.Principal, []), run: i64, csv: str).
derive $Delivery :: [eq].
note $Delivery :: doc("rust crates/projections/src/report.rs:1326 report::Delivery -- One digest delivered to one recipient.").

def $DEFAULT_PAGE_ROWS :: arrow(unit, [], u32).
$DEFAULT_PAGE_ROWS(Unit) := lit(u32(10000)).
note $DEFAULT_PAGE_ROWS :: doc("rust crates/projections/src/report.rs:42-42 report::DEFAULT_PAGE_ROWS [rules: const-as-unit-arrow] -- Rows of the snapshot aggregated per page unless the definition says otherwise.").

def $MAX_FANOUT :: arrow(unit, [], u32).
$MAX_FANOUT(Unit) := lit(u32(100)).
note $MAX_FANOUT :: doc("rust crates/projections/src/report.rs:36-36 report::MAX_FANOUT [rules: const-as-unit-arrow] -- The highest fan-out cap a definition may declare.").

def $MAX_GROUPS :: arrow(unit, [], int).
$MAX_GROUPS(Unit) := lit(int(1000)).
note $MAX_GROUPS :: doc("rust crates/projections/src/report.rs:33-33 report::MAX_GROUPS [rules: const-as-unit-arrow, usize-as-int] -- The most groups a report's result holds (D-8443).").

def $MAX_WINDOW_MS :: arrow(unit, [], i64).
$MAX_WINDOW_MS(Unit) := lit(i64(31622400000)).
note $MAX_WINDOW_MS :: doc("rust crates/projections/src/report.rs:30-30 report::MAX_WINDOW_MS [rules: const-as-unit-arrow] -- The longest window a report may declare: 366 days of 24 hours (SCL-035).").

def $RUN_DEADLINE_MS :: arrow(unit, [], i64).
$RUN_DEADLINE_MS(Unit) := lit(i64(3600000)).
note $RUN_DEADLINE_MS :: doc("rust crates/projections/src/report.rs:39-39 report::RUN_DEADLINE_MS [rules: const-as-unit-arrow] -- How long a run may take from its pin (D-8710).").

def $avg :: arrow(i128, [], arrow(i64, [], adt(strata.projections.typed.Cell, []))).
$avg(Sum, N) := hole(adt(strata.projections.typed.Cell, []), "crates/projections/src/report.rs:1342").
note $avg :: doc("rust crates/projections/src/report.rs:1342-1357 report::avg -- An average to four decimals, rounded half to even, from the exact sum and count.").

def $csv :: arrow(adt(strata.projections.report.ReportDef, []), [], arrow(adt(strata.projections.report.ReportResult, []), [], str)).
$csv(Def, Result) := hole(str, "crates/projections/src/report.rs:1360").
note $csv :: doc("rust crates/projections/src/report.rs:1360-1387 report::csv [rules: loop-as-recursion] [loops: L1363 for carries head: array(str); exits exhausted | L1372 for carries out: str; exits exhausted] -- The CSV export of a result: a header of the group and measure names, one line per group.").

def $field :: arrow(str, [], str).
$field(S) := hole(str, "crates/projections/src/report.rs:1391").
note $field :: doc("rust crates/projections/src/report.rs:1391-1400 report::field -- One CSV field, quoted when it holds a comma, a quote or a line break (RFC 4180). Text a spreadsheet would run as a formula is prefixed with `'` and quoted; a plain number is not.").

def $is_number :: arrow(str, [], bool).
$is_number(S) := hole(bool, "crates/projections/src/report.rs:1403").
note $is_number :: doc("rust crates/projections/src/report.rs:1403-1410 report::is_number -- `-?digits(.digits)?`: the averages and wide sums a result writes as text.").

def $is_ready :: arrow(adt(strata.projections.projection.BuildStatus, []), [], bool).
$is_ready(Status) := hole(bool, "crates/projections/src/report.rs:1413").
note $is_ready :: doc("rust crates/projections/src/report.rs:1413-1415 report::is_ready -- Is a build in service? For callers that report status.").

def $narrow :: arrow(i128, [], adt(strata.projections.typed.Cell, [])).
$narrow(S) := hole(adt(strata.projections.typed.Cell, []), "crates/projections/src/report.rs:1334").
note $narrow :: doc("rust crates/projections/src/report.rs:1334-1339 report::narrow -- A 128-bit sum narrowed to a cell: a sum outside i64 is given as text, never wrapped.").

def $op_sql :: arrow(adt(strata.projections.report.Op, []), [], str).
$op_sql(Eq()) := hole(str, "crates/projections/src/report.rs:308 Eq").
$op_sql(Ne()) := hole(str, "crates/projections/src/report.rs:309 Ne").
$op_sql(Lt()) := hole(str, "crates/projections/src/report.rs:310 Lt").
$op_sql(Le()) := hole(str, "crates/projections/src/report.rs:311 Le").
$op_sql(Gt()) := hole(str, "crates/projections/src/report.rs:312 Gt").
$op_sql(Ge()) := hole(str, "crates/projections/src/report.rs:313 Ge").
note $op_sql :: doc("rust crates/projections/src/report.rs:306-315 report::op_sql").

