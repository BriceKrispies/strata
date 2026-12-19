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
$avg(Sum, N) := (SumI is prim(iToInt(i128), [Sum]), (NI is prim(iToInt(i64), [N]), ( prim(intEq, [NI, lit(int(0))]) -> con(strata.projections.typed.Cell, [], 'Null', []) ; (SC is prim(intMul, [SumI, lit(int(10000))]), (Q is app(ref(std.int.div_euclid), SC, NI), (R is app(ref(std.int.rem_euclid), SC, NI), (TWO is prim(intMul, [lit(int(2)), R]), (QA is ( prim(intLt, [NI, TWO]) -> prim(intAdd, [Q, lit(int(1))]) ; ( prim(intEq, [TWO, NI]) -> ( prim(boolNot, [prim(intEq, [app(ref(std.int.rem_euclid), Q, lit(int(2))), lit(int(0))])]) -> prim(intAdd, [Q, lit(int(1))]) ; Q ) ; Q ) ), (A is app(ref(std.int.abs), QA), (SGN is ( prim(intLt, [QA, lit(int(0))]) -> lit(str("-")) ; lit(str("")) ), con(strata.projections.typed.Cell, [], 'Text', [prim(strAppend, [SGN, prim(strAppend, [prim(strOfInt, [app(ref(std.int.div_euclid), A, lit(int(10000)))]), prim(strAppend, [lit(str(".")), prim(strAppend, [( prim(intLt, [app(ref(std.int.rem_euclid), A, lit(int(10000))), lit(int(10))]) -> lit(str("000")) ; ( prim(intLt, [app(ref(std.int.rem_euclid), A, lit(int(10000))), lit(int(100))]) -> lit(str("00")) ; ( prim(intLt, [app(ref(std.int.rem_euclid), A, lit(int(10000))), lit(int(1000))]) -> lit(str("0")) ; lit(str("")) ) ) ), prim(strOfInt, [app(ref(std.int.rem_euclid), A, lit(int(10000)))])])])])])])))))))) ))).
note $avg :: doc("rust crates/projections/src/report.rs:1342-1357 report::avg -- An average to four decimals, rounded half to even, from the exact sum and count.").

def $csv :: arrow(adt(strata.projections.report.ReportDef, []), [], arrow(adt(strata.projections.report.ReportResult, []), [], str)).
$csv(Def, Result) := case(Def, [[_, _, _, _, _, GroupBy, Measures, _, _, _, _] => case(Result, [[_, _, _, _, Rows, _] => prim(strAppend, [prim(strAppend, [case(prim(arrFold(str, option(str)), [prim(arrMap(str, str), [prim(arrFold(adt(strata.projections.report.Measure, []), array(str)), [Measures, GroupBy, fn(_, Acc47, array(str), [], arrow(adt(strata.projections.report.Measure, []), [], array(str)), fn(_, M48, adt(strata.projections.report.Measure, []), [], array(str), case(M48, [[K50, Col49] => prim(arrPush(str), [Acc47, case(Col49, [[] => case(K50, [[] => lit(str("count")), [] => lit(str("sum")), [] => lit(str("avg")), [] => lit(str("min")), [] => lit(str("max"))]), [C251] => prim(strAppend, [case(K50, [[] => lit(str("count")), [] => lit(str("sum")), [] => lit(str("avg")), [] => lit(str("min")), [] => lit(str("max"))]), prim(strAppend, [lit(str("(")), prim(strAppend, [C251, lit(str(")"))])])])])])])))]), fn(_, H, str, [], str, app(ref(strata.projections.report.field), H))]), con(std.Option, [str], 'None', []), fn(_, A52, option(str), [], arrow(str, [], option(str)), fn(_, S53, str, [], option(str), case(A52, [[] => con(std.Option, [str], 'Some', [S53]), [X54] => con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [X54, lit(str(","))]), S53])])])))]), [[] => lit(str("")), [Y] => Y]), lit(str("\r\n"))]), prim(arrFold(adt(strata.projections.report.ResultRow, []), str), [Rows, lit(str("")), fn(_, Acc58, str, [], arrow(adt(strata.projections.report.ResultRow, []), [], str), fn(_, RR59, adt(strata.projections.report.ResultRow, []), [], str, case(RR59, [[Grp, Ms] => prim(strAppend, [Acc58, prim(strAppend, [case(prim(arrFold(str, option(str)), [app(ref(std.array.concat, [str]), prim(arrMap(adt(strata.projections.typed.Cell, []), str), [Grp, fn(_, CE, adt(strata.projections.typed.Cell, []), [], str, case(CE, [[] => lit(str("")), [Iv] => prim(strOfInt, [prim(iToInt(i64), [Iv])]), [Tv] => app(ref(strata.projections.report.field), Tv)]))]), prim(arrMap(adt(strata.projections.typed.Cell, []), str), [Ms, fn(_, CF, adt(strata.projections.typed.Cell, []), [], str, case(CF, [[] => lit(str("")), [Iv] => prim(strOfInt, [prim(iToInt(i64), [Iv])]), [Tv] => app(ref(strata.projections.report.field), Tv)]))])), con(std.Option, [str], 'None', []), fn(_, A55, option(str), [], arrow(str, [], option(str)), fn(_, S56, str, [], option(str), case(A55, [[] => con(std.Option, [str], 'Some', [S56]), [X57] => con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [X57, lit(str(","))]), S56])])])))]), [[] => lit(str("")), [Y] => Y]), lit(str("\r\n"))])])])))])])])]).
note $csv :: doc("rust crates/projections/src/report.rs:1360-1387 report::csv [rules: loop-as-recursion] [loops: L1363 for carries head: array(str); exits exhausted | L1372 for carries out: str; exits exhausted] -- The CSV export of a result: a header of the group and measure names, one line per group.").

def $field :: arrow(str, [], str).
$field(S) := ( ( prim(intLt, [lit(int(0)), prim(strByteLen, [S])]) -> (C041 is prim(arrGet(char), [app(ref(std.str.chars), S), lit(int(0))]), prim(boolAnd, [prim(boolOr, [prim(boolOr, [prim(boolOr, [prim(boolOr, [prim(boolOr, [prim(charCmp(eq), [C041, lit(char(61))]), prim(charCmp(eq), [C041, lit(char(43))])]), prim(charCmp(eq), [C041, lit(char(45))])]), prim(charCmp(eq), [C041, lit(char(64))])]), prim(charCmp(eq), [C041, lit(char(9))])]), prim(charCmp(eq), [C041, lit(char(13))])]), prim(boolNot, [app(ref(strata.projections.report.is_number), S)])])) ; lit(bool(false)) ) -> prim(strAppend, [lit(str("\"'")), prim(strAppend, [prim(arrFold(char, str), [app(ref(std.str.chars), S), lit(str("")), fn(_, Acc45, str, [], arrow(char, [], str), fn(_, C46, char, [], str, ( prim(charCmp(eq), [C46, lit(char(34))]) -> prim(strAppend, [Acc45, lit(str("\"\""))]) ; prim(strAppend, [Acc45, app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), app(ref(std.char.code), C46)]))]) )))]), lit(str("\""))])]) ; ( app(ref(std.str.any_chars), S, fn(_, C42, char, [], bool, prim(boolOr, [prim(boolOr, [prim(boolOr, [prim(charCmp(eq), [C42, lit(char(44))]), prim(charCmp(eq), [C42, lit(char(34))])]), prim(charCmp(eq), [C42, lit(char(10))])]), prim(charCmp(eq), [C42, lit(char(13))])]))) -> prim(strAppend, [lit(str("\"")), prim(strAppend, [prim(arrFold(char, str), [app(ref(std.str.chars), S), lit(str("")), fn(_, Acc43, str, [], arrow(char, [], str), fn(_, C44, char, [], str, ( prim(charCmp(eq), [C44, lit(char(34))]) -> prim(strAppend, [Acc43, lit(str("\"\""))]) ; prim(strAppend, [Acc43, app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), app(ref(std.char.code), C44)]))]) )))]), lit(str("\""))])]) ; S ) ).
note $field :: doc("rust crates/projections/src/report.rs:1391-1400 report::field -- One CSV field, quoted when it holds a comma, a quote or a line break (RFC 4180). Text a spreadsheet would run as a formula is prefixed with `'` and quoted; a plain number is not.").

def $is_number :: arrow(str, [], bool).
$is_number(S) := (S1 is ( app(ref(std.str.starts_with), S, lit(str("-"))) -> prim(strSlice, [S, lit(int(1)), prim(intSub, [prim(strByteLen, [S]), lit(int(1))])]) ; S ), (DI is app(ref(std.str.find), S1, lit(str("."))), (INTP is ( prim(intLt, [DI, lit(int(0))]) -> S1 ; prim(strSlice, [S1, lit(int(0)), DI]) ), (FRAC is ( prim(intLt, [DI, lit(int(0))]) -> lit(str("0")) ; prim(strSlice, [S1, prim(intAdd, [DI, lit(int(1))]), prim(intSub, [prim(intSub, [prim(strByteLen, [S1]), DI]), lit(int(1))])]) ), prim(boolAnd, [prim(boolAnd, [prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [INTP])]), prim(intLt, [lit(int(0)), prim(strByteLen, [FRAC])])]), app(ref(std.str.all_chars), INTP, ref(std.char.is_ascii_digit))]), app(ref(std.str.all_chars), FRAC, ref(std.char.is_ascii_digit))]))))).
note $is_number :: doc("rust crates/projections/src/report.rs:1403-1410 report::is_number -- `-?digits(.digits)?`: the averages and wide sums a result writes as text.").

def $is_ready :: arrow(adt(strata.projections.projection.BuildStatus, []), [], bool).
$is_ready(Status) := case(Status, [[] => lit(bool(false)), [] => lit(bool(true)), [] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false))]).
note $is_ready :: doc("rust crates/projections/src/report.rs:1413-1415 report::is_ready -- Is a build in service? For callers that report status.").

def $narrow :: arrow(i128, [], adt(strata.projections.typed.Cell, [])).
$narrow(S) := (SI is prim(iToInt(i128), [S]), ( prim(boolOr, [prim(intLt, [SI, prim(intNeg, [lit(int(9223372036854775808))])]), prim(intLt, [lit(int(9223372036854775807)), SI])]) -> con(strata.projections.typed.Cell, [], 'Text', [prim(strOfInt, [SI])]) ; con(strata.projections.typed.Cell, [], 'Int', [prim(iOfInt(i64), [SI])]) )).
note $narrow :: doc("rust crates/projections/src/report.rs:1334-1339 report::narrow -- A 128-bit sum narrowed to a cell: a sum outside i64 is given as text, never wrapped.").

def $op_sql :: arrow(adt(strata.projections.report.Op, []), [], str).
$op_sql(Eq()) := lit(str("=")).
$op_sql(Ne()) := lit(str("<>")).
$op_sql(Lt()) := lit(str("<")).
$op_sql(Le()) := lit(str("<=")).
$op_sql(Gt()) := lit(str(">")).
$op_sql(Ge()) := lit(str(">=")).
note $op_sql :: doc("rust crates/projections/src/report.rs:306-315 report::op_sql").

