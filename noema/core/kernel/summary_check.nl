module strata.kernel.summary_check.

type $Tally :: Tally(count: i128, valued: i128, sum: i128, least: option(adt(strata.types.Value, [])), most: option(adt(strata.types.Value, []))).
note $Tally :: doc("rust crates/kernel/src/summary_check.rs:23 summary_check::Tally").
type $Mismatch :: Mismatch(key: tuple(option(adt(strata.types.Value, [])), option(adt(strata.types.Value, []))), served: option(option(adt(strata.types.Value, []))), counted: option(adt(strata.types.Result, [option(adt(strata.types.Value, [])), unit]))).
derive $Mismatch :: [eq].
note $Mismatch :: doc("rust crates/kernel/src/summary_check.rs:36 summary_check::Mismatch -- One group on which the summary and the records disagree.").
type $Verify :: Verify(query: adt(strata.types.QueryDef, []), agg: adt(strata.types.AggregateDef, []), schema: adt(strata.types.TenantSchema, []), key: str, tallies: map(tuple(option(adt(strata.types.Value, [])), option(adt(strata.types.Value, []))), adt(strata.kernel.summary_check.Tally, []))).
note $Verify :: doc("rust crates/kernel/src/summary_check.rs:43 summary_check::Verify -- The independent recount of one summary, fed one page of records at a time.").

def $DAY_MS :: arrow(unit, [], i64).
$DAY_MS(Unit) := lit(i64(86400000)).
note $DAY_MS :: doc("rust crates/kernel/src/summary_check.rs:17-17 summary_check::DAY_MS [rules: const-as-unit-arrow]").

def $Verify.add :: arrow(adt(strata.kernel.summary_check.Verify, []), [], arrow(array(adt(strata.types.Record, [])), [], adt(strata.kernel.summary_check.Verify, []))).
$Verify.add(Self, Records) := hole(adt(strata.kernel.summary_check.Verify, []), "crates/kernel/src/summary_check.rs:191").
note $Verify.add :: doc("rust crates/kernel/src/summary_check.rs:191-213 summary_check::Verify::add [rules: iterator-as-array, loop-as-recursion, mut-threading] [loops: L192 for carries nothing; exits exhausted, continue | L197 for (nested 1) carries nothing; exits exhausted, continue] -- Count one page of records.").

def $Verify.compare :: arrow(adt(strata.kernel.summary_check.Verify, []), [], arrow(option(adt(strata.types.SummaryState, [])), [], array(adt(strata.kernel.summary_check.Mismatch, [])))).
$Verify.compare(Self, Held) := hole(array(adt(strata.kernel.summary_check.Mismatch, [])), "crates/kernel/src/summary_check.rs:251").
note $Verify.compare :: doc("rust crates/kernel/src/summary_check.rs:251-281 summary_check::Verify::compare -- The groups on which what the summary serves differs from the records; every group when the summary is not ready. A refusal (a value that does not fit, too many groups) agrees with a recount that cannot be answered either.").

def $Verify.keys_of :: arrow(adt(strata.kernel.summary_check.Verify, []), [], arrow(adt(strata.types.Record, []), [], array(tuple(option(adt(strata.types.Value, [])), option(adt(strata.types.Value, [])))))).
$Verify.keys_of(Self, Record) := hole(array(tuple(option(adt(strata.types.Value, [])), option(adt(strata.types.Value, [])))), "crates/kernel/src/summary_check.rs:142").
note $Verify.keys_of :: doc("rust crates/kernel/src/summary_check.rs:142-169 summary_check::Verify::keys_of [rules: alias-expanded]").

def $Verify.new :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(adt(strata.kernel.summary_check.Verify, [])))).
$Verify.new(Schema, Key) := hole(option(adt(strata.kernel.summary_check.Verify, [])), "crates/kernel/src/summary_check.rs:113").
note $Verify.new :: doc("rust crates/kernel/src/summary_check.rs:113-128 summary_check::Verify::new [rules: loop-as-recursion] [loops: L114 for carries nothing; exits exhausted, return | L115 for (nested 1) carries nothing; exits exhausted, return] -- `None` when the schema declares no such maintained summary.").

def $Verify.selects :: arrow(adt(strata.kernel.summary_check.Verify, []), [], arrow(adt(strata.types.Record, []), [], bool)).
$Verify.selects(Self, Record) := hole(bool, "crates/kernel/src/summary_check.rs:171").
note $Verify.selects :: doc("rust crates/kernel/src/summary_check.rs:171-188 summary_check::Verify::selects").

def $Verify.value :: arrow(adt(strata.kernel.summary_check.Verify, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.FieldId, []), [], option(adt(strata.types.Value, []))))).
$Verify.value(Self, Record, Field) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/summary_check.rs:130").
note $Verify.value :: doc("rust crates/kernel/src/summary_check.rs:130-140 summary_check::Verify::value").

def $Verify.values :: arrow(adt(strata.kernel.summary_check.Verify, []), [], map(tuple(option(adt(strata.types.Value, [])), option(adt(strata.types.Value, []))), adt(strata.types.Result, [option(adt(strata.types.Value, [])), unit]))).
$Verify.values(Self) := hole(map(tuple(option(adt(strata.types.Value, [])), option(adt(strata.types.Value, []))), adt(strata.types.Result, [option(adt(strata.types.Value, [])), unit])), "crates/kernel/src/summary_check.rs:215").
note $Verify.values :: doc("rust crates/kernel/src/summary_check.rs:215-246 summary_check::Verify::values [rules: alias-expanded]").

def $bucket_of :: arrow(adt(strata.types.TimeBucket, []), [], arrow(i64, [], i64)).
$bucket_of(Bucket, At) := case(Bucket, [[Un, OffsetMinutes, WeekStart] => (Clamped is app(app(ref(std.int.max), prim(intNeg, [lit(int(1440))])), app(app(ref(std.int.min), lit(int(1440))), case(OffsetMinutes, [[] => lit(int(0)), [Om] => prim(iToInt(i64), [Om])]))), OffsetI is prim(intMul, [Clamped, lit(int(60000))]), LocalI is app(app(ref(std.int.max), prim(intNeg, [lit(int(9223372036854775808))])), app(app(ref(std.int.min), lit(int(9223372036854775807))), prim(intAdd, [prim(iToInt(i64), [At]), OffsetI]))), DayMs is prim(iToInt(i64), [app(ref(strata.kernel.summary_check.DAY_MS), lit(unit))]), DayI is app(app(ref(std.int.div_euclid), LocalI), DayMs), FirstI is case(Un, [[] => DayI, [] => (Wk is case(WeekStart, [[] => lit(int(0)), [Wd] => app(app(ref(std.int.min), prim(iToInt(u32), [Wd])), lit(int(6)))]), Mon is app(app(ref(std.int.rem_euclid), prim(intAdd, [DayI, lit(int(3))])), lit(int(7))), prim(intSub, [DayI, app(app(ref(std.int.rem_euclid), prim(intSub, [Mon, Wk])), lit(int(7)))])), [] => prim(iToInt(i64), [app(ref(strata.kernel.summary_check.month_start), prim(iOfInt(i64), [DayI]))])]), ProdI is app(app(ref(std.int.max), prim(intNeg, [lit(int(9223372036854775808))])), app(app(ref(std.int.min), lit(int(9223372036854775807))), prim(intMul, [FirstI, lit(int(86400000))]))), ResI is app(app(ref(std.int.max), prim(intNeg, [lit(int(9223372036854775808))])), app(app(ref(std.int.min), lit(int(9223372036854775807))), prim(intSub, [ProdI, OffsetI]))), prim(iOfInt(i64), [ResI]))]).
note $bucket_of :: doc("rust crates/kernel/src/summary_check.rs:95-109 summary_check::bucket_of -- The start in UTC of the bucket a time falls in.").

def $is_leap :: arrow(i64, [], bool).
$is_leap(Y) := prim(boolOr, [prim(boolAnd, [prim(iCmp(eq, i64), [prim(iBin(rem, i64), [Y, lit(i64(4))]), lit(i64(0))]), prim(boolNot, [prim(iCmp(eq, i64), [prim(iBin(rem, i64), [Y, lit(i64(100))]), lit(i64(0))])])]), prim(iCmp(eq, i64), [prim(iBin(rem, i64), [Y, lit(i64(400))]), lit(i64(0))])]).
note $is_leap :: doc("rust crates/kernel/src/summary_check.rs:51-53 summary_check::is_leap").

def $leaps_before :: arrow(i64, [], i64).
$leaps_before(Y) := Y1 is prim(iBin(subChecked, i64), [Y, lit(i64(1))]), prim(iBin(subChecked, i64), [prim(iBin(addChecked, i64), [prim(iBin(subChecked, i64), [app(ref(strata.fn.floor_div), Y1, lit(i64(4))), app(ref(strata.fn.floor_div), Y1, lit(i64(100)))]), app(ref(strata.fn.floor_div), Y1, lit(i64(400)))]), prim(iBin(addChecked, i64), [prim(iBin(subChecked, i64), [app(ref(strata.fn.floor_div), lit(i64(1969)), lit(i64(4))), app(ref(strata.fn.floor_div), lit(i64(1969)), lit(i64(100)))]), app(ref(strata.fn.floor_div), lit(i64(1969)), lit(i64(400)))])]).
note $leaps_before :: doc("rust crates/kernel/src/summary_check.rs:65-68 summary_check::leaps_before -- Leap days in the years `1970..y` (negative before 1970).").

def $month_days :: arrow(i64, [], arrow(int, [], i64)).
$month_days(Y, M) := ( prim(boolAnd, [prim(intEq, [M, lit(int(1))]), app(ref(strata.kernel.summary_check.is_leap), Y)]) -> lit(i64(29)) ; ( prim(intEq, [M, lit(int(0))]) -> lit(i64(31)) ; ( prim(intEq, [M, lit(int(1))]) -> lit(i64(28)) ; ( prim(intEq, [M, lit(int(2))]) -> lit(i64(31)) ; ( prim(intEq, [M, lit(int(3))]) -> lit(i64(30)) ; ( prim(intEq, [M, lit(int(4))]) -> lit(i64(31)) ; ( prim(intEq, [M, lit(int(5))]) -> lit(i64(30)) ; ( prim(intEq, [M, lit(int(6))]) -> lit(i64(31)) ; ( prim(intEq, [M, lit(int(7))]) -> lit(i64(31)) ; ( prim(intEq, [M, lit(int(8))]) -> lit(i64(30)) ; ( prim(intEq, [M, lit(int(9))]) -> lit(i64(31)) ; ( prim(intEq, [M, lit(int(10))]) -> lit(i64(30)) ; ( prim(intEq, [M, lit(int(11))]) -> lit(i64(31)) ; fail(i64, "index out of bounds") ))))))))))))).
note $month_days :: doc("rust crates/kernel/src/summary_check.rs:55-62 summary_check::month_days [rules: usize-as-int]").

def $month_start :: arrow(i64, [], i64).
$month_start(Day) := app(fn(Walk, Year, i64, [], i64, (Start is prim(iBin(addChecked, i64), [prim(iBin(mulChecked, i64), [lit(i64(365)), prim(iBin(subChecked, i64), [Year, lit(i64(1970))])]), app(ref(strata.kernel.summary_check.leaps_before), Year)]), (Len is ( app(ref(strata.kernel.summary_check.is_leap), Year) -> lit(i64(366)) ; lit(i64(365)) ), ( prim(iCmp(lt, i64), [Day, Start]) -> app(Walk, prim(iBin(subChecked, i64), [Year, lit(i64(1))])) ; ( prim(iCmp(ge, i64), [Day, prim(iBin(addChecked, i64), [Start, Len])]) -> app(Walk, prim(iBin(addChecked, i64), [Year, lit(i64(1))])) ; app(app(fn(Month, M, int, [], arrow(i64, [], i64), fn(Next, First, i64, [], i64, ( prim(intEq, [M, lit(int(12))]) -> fail(i64, "a day falls in a month of its year") ; (Len2 is app(app(ref(strata.kernel.summary_check.month_days), Year), M), ( prim(iCmp(lt, i64), [Day, prim(iBin(addChecked, i64), [First, Len2])]) -> First ; app(app(Month, prim(intAdd, [M, lit(int(1))])), prim(iBin(addChecked, i64), [First, Len2])) )) ))), lit(int(0))), Start) ) )))), prim(iBin(addChecked, i64), [lit(i64(1970)), app(ref(strata.fn.floor_div), Day, lit(i64(366)))])).
note $month_start :: doc("rust crates/kernel/src/summary_check.rs:71-92 summary_check::month_start [rules: loop-as-recursion] [loops: L73 loop carries year: i64; exits return | L82 for (nested 1) carries first: i64; exits exhausted, return] -- The day number of the first of the month a day falls in, by walking the calendar.").

