module strata.kernel.summary.

type $Declared :: Declared(query: adt(strata.types.QueryDef, []), agg: adt(strata.types.AggregateDef, []), decl: adt(strata.types.SummaryDecl, [])).
note $Declared :: doc("rust crates/kernel/src/summary.rs:56 summary::Declared -- One maintained aggregate of a schema.").
type $Acc :: Acc(count: i128, valued: i128, sum: i128, values: map(adt(strata.types.Value, []), i128)).
derive $Acc :: [eq].
note $Acc :: doc("rust crates/kernel/src/summary.rs:258 summary::Acc -- The exact state of one group while it is computed.").
type $Recount :: Recount(d: adt(strata.kernel.summary.Declared, []), types: map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), groups: map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])), examined: u64, widest: int).
note $Recount :: doc("rust crates/kernel/src/summary.rs:1018 summary::Recount -- The recount of a summary: the same aggregate computed again, without a bound, over every record of its object type, fed one page at a time.").

def $Acc.add :: arrow(adt(strata.kernel.summary.Acc, []), [], arrow(adt(strata.kernel.summary.Acc, []), [], adt(strata.kernel.summary.Acc, []))).
$Acc.add(Self, Other) := case(Self, [[C1, V1, S1, M1] => case(Other, [[C2, V2, S2, M2] => con(strata.kernel.summary.Acc, [], 'Acc', [prim(iBin(addChecked, i128), [C1, C2]), prim(iBin(addChecked, i128), [V1, V2]), prim(iBin(addChecked, i128), [S1, S2]), prim(arrFold(adt(std.Tuple2, [adt(strata.types.Value, []), i128]), map(adt(strata.types.Value, []), i128)), [app(ref(std.map.entries, [adt(strata.types.Value, []), i128]), M2), M1, fn(_, Mx, map(adt(strata.types.Value, []), i128), [], arrow(adt(std.Tuple2, [adt(strata.types.Value, []), i128]), [], map(adt(strata.types.Value, []), i128)), fn(_, Ex, adt(std.Tuple2, [adt(strata.types.Value, []), i128]), [], map(adt(strata.types.Value, []), i128), case(Ex, [[Kx, Nx] => (Ox is case(app(app(app(ref(std.map.get, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Mx), Kx), [[] => prim(iOfInt(i128), [lit(int(0))]), [Vx] => Vx]), (Sx is prim(iBin(addChecked, i128), [Ox, Nx]), ( prim(iCmp(eq, i128), [Sx, prim(iOfInt(i128), [lit(int(0))])]) -> app(app(app(ref(std.map.remove, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Mx), Kx) ; app(app(app(app(ref(std.map.insert, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Mx), Kx), Sx) )))])))])])])]).
note $Acc.add :: doc("rust crates/kernel/src/summary.rs:270-281 summary::Acc::add [rules: mut-threading]").

def $Acc.group :: arrow(adt(strata.kernel.summary.Acc, []), [], arrow(array(adt(strata.types.Value, [])), [], adt(strata.types.SummaryGroup, []))).
$Acc.group(Self, Key) := case(Self, [[Cn, Vd, Sm, Vs] => con(strata.types.SummaryGroup, [], 'SummaryGroup', [Key, (Ng1 is prim(iToInt(i128), [Cn]), ( prim(intLt, [Ng1, prim(intNeg, [lit(int(9223372036854775808))])]) -> prim(iOfInt(i64), [prim(intNeg, [lit(int(9223372036854775808))])]) ; ( prim(intLt, [lit(int(9223372036854775807)), Ng1]) -> prim(iOfInt(i64), [lit(int(9223372036854775807))]) ; prim(iOfInt(i64), [Ng1]) ) )), (Ng2 is prim(iToInt(i128), [Vd]), ( prim(intLt, [Ng2, prim(intNeg, [lit(int(9223372036854775808))])]) -> prim(iOfInt(i64), [prim(intNeg, [lit(int(9223372036854775808))])]) ; ( prim(intLt, [lit(int(9223372036854775807)), Ng2]) -> prim(iOfInt(i64), [lit(int(9223372036854775807))]) ; prim(iOfInt(i64), [Ng2]) ) )), prim(strOfInt, [prim(iToInt(i128), [Sm])]), prim(arrMap(adt(std.Tuple2, [adt(strata.types.Value, []), i128]), adt(strata.types.SummaryCount, [])), [app(ref(std.map.entries, [adt(strata.types.Value, []), i128]), Vs), fn(_, Ex, adt(std.Tuple2, [adt(strata.types.Value, []), i128]), [], adt(strata.types.SummaryCount, []), case(Ex, [[Vx, Nx] => con(strata.types.SummaryCount, [], 'SummaryCount', [Vx, (Ng3 is prim(iToInt(i128), [Nx]), ( prim(intLt, [Ng3, prim(intNeg, [lit(int(9223372036854775808))])]) -> prim(iOfInt(i64), [prim(intNeg, [lit(int(9223372036854775808))])]) ; ( prim(intLt, [lit(int(9223372036854775807)), Ng3]) -> prim(iOfInt(i64), [lit(int(9223372036854775807))]) ; prim(iOfInt(i64), [Ng3]) ) ))])]))])])]).
note $Acc.group :: doc("rust crates/kernel/src/summary.rs:296-312 summary::Acc::group").

def $Acc.is_zero :: arrow(adt(strata.kernel.summary.Acc, []), [], bool).
$Acc.is_zero(Self) := case(Self, [[Count, Valued, Sum, Values] => prim(boolAnd, [prim(iCmp(eq, i128), [Count, prim(iOfInt(i128), [lit(int(0))])]), prim(boolAnd, [prim(iCmp(eq, i128), [Valued, prim(iOfInt(i128), [lit(int(0))])]), prim(boolAnd, [prim(iCmp(eq, i128), [Sum, prim(iOfInt(i128), [lit(int(0))])]), prim(intEq, [app(ref(std.map.size, [adt(strata.types.Value, []), i128]), Values), lit(int(0))])])])])]).
note $Acc.is_zero :: doc("rust crates/kernel/src/summary.rs:266-268 summary::Acc::is_zero").

def $Acc.of :: arrow(adt(strata.types.SummaryGroup, []), [], adt(strata.kernel.summary.Acc, [])).
$Acc.of(Group) := case(Group, [[_, Count, Valued, Sum, Values] => (SumI is case(prim(arrFold(u8, adt(std.Tuple3, [int, int, int])), [app(ref(std.str.bytes, []), Sum), con(std.Tuple3, [int, int, int], 'Mk', [lit(int(0)), lit(int(0)), lit(int(0))]), fn(_, St0, adt(std.Tuple3, [int, int, int]), [], arrow(u8, [], adt(std.Tuple3, [int, int, int])), fn(_, Byte0, u8, [], adt(std.Tuple3, [int, int, int]), (C is prim(iToInt(u8), [Byte0]), (D is prim(intSub, [C, lit(int(48))]), case(St0, [[M1, N1, S1] => ( prim(intEq, [S1, lit(int(3))]) -> con(std.Tuple3, [int, int, int], 'Mk', [M1, N1, lit(int(3))]) ; ( prim(boolAnd, [prim(intLe, [lit(int(48)), C]), prim(intLe, [C, lit(int(57))])]) -> con(std.Tuple3, [int, int, int], 'Mk', [prim(intAdd, [prim(intMul, [M1, lit(int(10))]), D]), N1, lit(int(2))]) ; ( prim(boolAnd, [prim(intEq, [S1, lit(int(0))]), prim(boolOr, [prim(intEq, [C, lit(int(43))]), prim(intEq, [C, lit(int(45))])])]) -> con(std.Tuple3, [int, int, int], 'Mk', [M1, ( prim(intEq, [C, lit(int(45))]) -> lit(int(1)) ; N1 ), lit(int(1))]) ; con(std.Tuple3, [int, int, int], 'Mk', [M1, N1, lit(int(3))]) ) ) )])))))]), [[Mf, Nf, Sf] => ( prim(boolAnd, [prim(intEq, [Sf, lit(int(2))]), prim(intLe, [Mf, ( prim(intEq, [Nf, lit(int(1))]) -> lit(int(170141183460469231731687303715884105728)) ; lit(int(170141183460469231731687303715884105727)) )])]) -> prim(iOfInt(i128), [( prim(intEq, [Nf, lit(int(1))]) -> prim(intNeg, [Mf]) ; Mf )]) ; prim(iOfInt(i128), [lit(int(0))]) )]), (ValMap is prim(arrFold(adt(strata.types.SummaryCount, []), map(adt(strata.types.Value, []), i128)), [Values, ref(std.map.empty, [adt(strata.types.Value, []), i128]), fn(_, Mi, map(adt(strata.types.Value, []), i128), [], arrow(adt(strata.types.SummaryCount, []), [], map(adt(strata.types.Value, []), i128)), fn(_, Ci, adt(strata.types.SummaryCount, []), [], map(adt(strata.types.Value, []), i128), case(Ci, [[Vc, Nc] => app(app(app(app(ref(std.map.insert, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Mi), Vc), prim(iConv(i64, i128), [Nc]))])))]), con(strata.kernel.summary.Acc, [], 'Acc', [prim(iConv(i64, i128), [Count]), prim(iConv(i64, i128), [Valued]), SumI, ValMap])))]).
note $Acc.of :: doc("rust crates/kernel/src/summary.rs:283-294 summary::Acc::of").

def $DAY_MS :: arrow(unit, [], i64).
$DAY_MS(Unit) := lit(i64(86400000)).
note $DAY_MS :: doc("rust crates/kernel/src/summary.rs:47-47 summary::DAY_MS [rules: const-as-unit-arrow]").

def $Declared.key :: arrow(adt(strata.kernel.summary.Declared, []), [], str).
$Declared.key(Self) := hole(str, "crates/kernel/src/summary.rs:63").
note $Declared.key :: doc("rust crates/kernel/src/summary.rs:63-65 summary::Declared::key").

def $FAN_OUT_EXCEEDED :: arrow(unit, [], str).
$FAN_OUT_EXCEEDED(Unit) := lit(str("summary-fan-out-exceeded")).
note $FAN_OUT_EXCEEDED :: doc("rust crates/kernel/src/summary.rs:43-43 summary::FAN_OUT_EXCEEDED [rules: const-as-unit-arrow] -- The rule a write is refused with when a record would count toward more parents of a roll-up than the summary's fan-out cap (SCL-027).").

def $NOT_ELIGIBLE :: arrow(unit, [], str).
$NOT_ELIGIBLE(Unit) := lit(str("summary-not-eligible")).
note $NOT_ELIGIBLE :: doc("rust crates/kernel/src/summary.rs:45-45 summary::NOT_ELIGIBLE [rules: const-as-unit-arrow] -- The rule a schema change is refused with when it declares a summary its audience cannot share.").

def $Recount.add :: arrow(adt(strata.kernel.summary.Recount, []), [], arrow(array(adt(strata.types.Record, [])), [], adt(strata.kernel.summary.Recount, []))).
$Recount.add(Self, Records) := hole(adt(strata.kernel.summary.Recount, []), "crates/kernel/src/summary.rs:1045").
note $Recount.add :: doc("rust crates/kernel/src/summary.rs:1045-1055 summary::Recount::add [rules: iterator-as-array, mut-threading] -- Count one page of records. The fan-out cap is not applied: every record here was accepted.").

def $Recount.finish :: arrow(adt(strata.kernel.summary.Recount, []), [], arrow(adt(strata.types.SchemaVersion, []), [], adt(strata.types.SummaryState, []))).
$Recount.finish(Self, Version) := hole(adt(strata.types.SummaryState, []), "crates/kernel/src/summary.rs:1058").
note $Recount.finish :: doc("rust crates/kernel/src/summary.rs:1058-1068 summary::Recount::finish -- The summary state the recount gives, at schema version `version`.").

def $Recount.new :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(adt(strata.kernel.summary.Recount, [])))).
$Recount.new(Schema, Key) := hole(option(adt(strata.kernel.summary.Recount, [])), "crates/kernel/src/summary.rs:1029").
note $Recount.new :: doc("rust crates/kernel/src/summary.rs:1029-1038 summary::Recount::new").

def $Recount.object :: arrow(adt(strata.kernel.summary.Recount, []), [], adt(strata.types.ObjectTypeId, [])).
$Recount.object(Self) := hole(adt(strata.types.ObjectTypeId, []), "crates/kernel/src/summary.rs:1040").
note $Recount.object :: doc("rust crates/kernel/src/summary.rs:1040-1042 summary::Recount::object").

def $admitted :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.FieldId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), [], option(adt(strata.types.Value, []))))).
$admitted(Record, Field, Types) := (V0 is app(app(ref(strata.kernel.state.Record.get), Record), Field), ( app(ref(strata.kernel.types.Value.is_null), V0) -> con(std.Option, [adt(strata.types.Value, [])], 'None', []) ; case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])]), cmp(adt(strata.types.FieldId, []))), Types), Field), [[] => con(std.Option, [adt(strata.types.Value, [])], 'None', []), [Ty] => ( app(app(ref(strata.kernel.types.FieldType.admits), Ty), V0) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [V0]) ; con(std.Option, [adt(strata.types.Value, [])], 'None', []) )]) )).
note $admitted :: doc("rust crates/kernel/src/summary.rs:158-168 summary::admitted -- The value a record holds in a field when its declared type admits it, as [`crate::aggregates`] reads it.").

def $answer :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.AggregateRequest, []), [], arrow(adt(strata.types.Context, []), [], option(adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])]))))).
$answer(State, Request, Ctx) := hole(option(adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])])), "crates/kernel/src/summary.rs:878").
note $answer :: doc("rust crates/kernel/src/summary.rs:878-899 summary::answer -- The answer of a maintained aggregate from its summary, or `None` when it is not served from it: the request has parameters or a filter, the reader is not of its audience, the audience is no longer eligible, or the summary has no ready state. Refusals are those of [`crate::aggregates::run`] for the same records: a sum that does not fit, too many groups.").

def $apply :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.SummaryDelta, []), [], arrow(adt(strata.types.SchemaVersion, []), [], adt(strata.types.TenantState, [])))).
$apply(Tenant, Delta, InForce) := hole(adt(strata.types.TenantState, []), "crates/kernel/src/summary.rs:795").
note $apply :: doc("rust crates/kernel/src/summary.rs:795-831 summary::apply [rules: mut-threading] -- Apply one summary change to a tenant state whose schema is at `in_force` (the version of the schema as the ops before it in the same delta left it). A change of groups computed under another version leaves the summary not ready (SCL-024).").

def $bucket_start :: arrow(adt(strata.types.TimeBucket, []), [], arrow(i64, [], i64)).
$bucket_start(Bucket, At) := case(Bucket, [[Un, OffsetMinutes, WeekStart] => (Clamped is app(app(ref(std.int.max), prim(intNeg, [lit(int(1440))])), app(app(ref(std.int.min), lit(int(1440))), case(OffsetMinutes, [[] => lit(int(0)), [Om] => prim(iToInt(i64), [Om])]))), OffsetI is prim(intMul, [Clamped, lit(int(60000))]), LocalI is app(app(ref(std.int.max), prim(intNeg, [lit(int(9223372036854775808))])), app(app(ref(std.int.min), lit(int(9223372036854775807))), prim(intAdd, [prim(iToInt(i64), [At]), OffsetI]))), Local is prim(iOfInt(i64), [LocalI]), Day is app(app(ref(strata.kernel.summary.floor_div), Local), app(ref(strata.kernel.summary.DAY_MS), lit(unit))), StartDay is case(Un, [[] => Day, [] => (DayI is prim(iToInt(i64), [Day]), Wk is case(WeekStart, [[] => lit(int(0)), [Wd] => app(app(ref(std.int.min), prim(iToInt(u32), [Wd])), lit(int(6)))]), prim(iOfInt(i64), [prim(intSub, [DayI, app(app(ref(std.int.rem_euclid), prim(intSub, [prim(intAdd, [DayI, lit(int(3))]), Wk])), lit(int(7)))])])), [] => (Ci is app(ref(strata.kernel.summary.civil_from_days), Day), case(Ci, [[Yr, Mo] => app(app(app(ref(strata.kernel.summary.days_from_civil), Yr), Mo), lit(i64(1)))]))]), StartI is prim(iToInt(i64), [StartDay]), ProdI is app(app(ref(std.int.max), prim(intNeg, [lit(int(9223372036854775808))])), app(app(ref(std.int.min), lit(int(9223372036854775807))), prim(intMul, [StartI, lit(int(86400000))]))), ResI is app(app(ref(std.int.max), prim(intNeg, [lit(int(9223372036854775808))])), app(app(ref(std.int.min), lit(int(9223372036854775807))), prim(intSub, [ProdI, OffsetI]))), prim(iOfInt(i64), [ResI]))]).
note $bucket_start :: doc("rust crates/kernel/src/summary.rs:115-132 summary::bucket_start -- The start, in UTC milliseconds, of the bucket a time falls in.").

def $build_in_commit :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), option(adt(strata.types.Record, []))), [], option(tuple(adt(strata.types.SummaryState, []), int)))))).
$build_in_commit(Lookup, Schema, Key, Written) := hole(option(tuple(adt(strata.types.SummaryState, []), int)), "crates/kernel/src/summary.rs:605").
note $build_in_commit :: doc("rust crates/kernel/src/summary.rs:605-624 summary::build_in_commit [rules: usize-as-int] -- The summary computed in a schema-change commit from the records of its type as the commit leaves them, with the widest fan-out of a record, or `None` when the snapshot does not hold the whole type.").

def $civil_from_days :: arrow(i64, [], tuple(i64, i64)).
$civil_from_days(Z) := Z1 is prim(iBin(addChecked, i64), [Z, lit(i64(719468))]), Era is app(ref(strata.kernel.summary.floor_div), Z1, lit(i64(146097))), Doe is prim(iBin(subChecked, i64), [Z1, prim(iBin(mulChecked, i64), [Era, lit(i64(146097))])]), Yoe is prim(iBin(div, i64), [prim(iBin(subChecked, i64), [prim(iBin(addChecked, i64), [prim(iBin(subChecked, i64), [Doe, prim(iBin(div, i64), [Doe, lit(i64(1460))])]), prim(iBin(div, i64), [Doe, lit(i64(36524))])]), prim(iBin(div, i64), [Doe, lit(i64(146096))])]), lit(i64(365))]), Doy is prim(iBin(subChecked, i64), [Doe, prim(iBin(subChecked, i64), [prim(iBin(addChecked, i64), [prim(iBin(mulChecked, i64), [lit(i64(365)), Yoe]), prim(iBin(div, i64), [Yoe, lit(i64(4))])]), prim(iBin(div, i64), [Yoe, lit(i64(100))])])]), Mp is prim(iBin(div, i64), [prim(iBin(addChecked, i64), [prim(iBin(mulChecked, i64), [lit(i64(5)), Doy]), lit(i64(2))]), lit(i64(153))]), M is ( prim(iCmp(lt, i64), [Mp, lit(i64(10))]) -> prim(iBin(addChecked, i64), [Mp, lit(i64(3))]) ; prim(iBin(subChecked, i64), [Mp, lit(i64(9))]) ), Y is prim(iBin(addChecked, i64), [prim(iBin(addChecked, i64), [Yoe, prim(iBin(mulChecked, i64), [Era, lit(i64(400))])]), ( prim(iCmp(le, i64), [M, lit(i64(2))]) -> lit(i64(1)) ; lit(i64(0)) )]), con(std.Tuple2, [i64, i64], 'Mk', [Y, M]).
note $civil_from_days :: doc("rust crates/kernel/src/summary.rs:102-112 summary::civil_from_days -- The civil year and month of a day number.").

def $contribute :: arrow(map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])), [], arrow(adt(strata.kernel.summary.Declared, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), [], arrow(adt(strata.types.Record, []), [], arrow(i128, [], arrow(int, [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, []))))))))).
$contribute(Groups, D, Types, Record, Sign, Before) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, []))), "crates/kernel/src/summary.rs:330").
note $contribute :: doc("rust crates/kernel/src/summary.rs:330-357 summary::contribute [rules: alias-expanded, mut-threading, usize-as-int] -- Add a record's contribution to `groups`, times `sign` (1 or -1). A record added over the fan-out cap is refused only when it counts toward more groups than it did `before`: an update that does not raise the fan-out, an erasure among them, is never blocked by the cap.").

def $count_in :: arrow(map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])), [], arrow(adt(strata.types.AggregateDef, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), [], arrow(adt(strata.types.Record, []), [], arrow(array(array(adt(strata.types.Value, []))), [], arrow(i128, [], map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])))))))).
$count_in(Groups, Agg, Types, Record, Keys, Sign) := Field is case(Agg, [[_, _, Fd, _, _, _, _, _, _, _] => Fd]), Val is case(Field, [[] => con(std.Option, [adt(strata.types.Value, [])], 'None', []), [Fx] => app(app(app(ref(strata.kernel.summary.admitted), Record), Fx), Types)]), Kind is case(Agg, [[_, Kd, _, _, _, _, _, _, _, _] => Kd]), prim(arrFold(array(adt(strata.types.Value, [])), map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, []))), [Keys, Groups, fn(_, Gx, map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])), [], arrow(array(adt(strata.types.Value, [])), [], map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, []))), fn(_, Key, array(adt(strata.types.Value, [])), [], map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])), (Old is case(app(app(app(ref(std.map.get, [array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])]), cmp(array(adt(strata.types.Value, [])))), Gx), Key), [[] => con(strata.kernel.summary.Acc, [], 'Acc', [prim(iOfInt(i128), [lit(int(0))]), prim(iOfInt(i128), [lit(int(0))]), prim(iOfInt(i128), [lit(int(0))]), ref(std.map.empty, [adt(strata.types.Value, []), i128])]), [Ao] => Ao]), New is case(Old, [[Cn, Vd, Sm, Vs] => (Cn2 is prim(iBin(addChecked, i128), [Cn, Sign]), Vd2 is case(Val, [[] => Vd, [Vx] => prim(iBin(addChecked, i128), [Vd, Sign])]), Sm2 is case(Val, [[] => Sm, [Vx] => case(Kind, [[] => Sm, [] => case(Vx, [[] => Sm, [Bx] => Sm, [Nx] => prim(iBin(addChecked, i128), [Sm, prim(iBin(mulChecked, i128), [Sign, prim(iConv(i64, i128), [Nx])])]), [Sx] => Sm, [Tx] => Sm, [Rx] => Sm, [Lx] => Sm]), [] => case(Vx, [[] => Sm, [Bx] => Sm, [Nx] => prim(iBin(addChecked, i128), [Sm, prim(iBin(mulChecked, i128), [Sign, prim(iConv(i64, i128), [Nx])])]), [Sx] => Sm, [Tx] => Sm, [Rx] => Sm, [Lx] => Sm]), [] => Sm, [] => Sm, [] => Sm])]), Vs2 is case(Val, [[] => Vs, [Vx] => case(Kind, [[] => Vs, [] => Vs, [] => Vs, [] => (Ov is case(app(app(app(ref(std.map.get, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Vs), Vx), [[] => prim(iOfInt(i128), [lit(int(0))]), [Ow] => Ow]), Nw is prim(iBin(addChecked, i128), [Ov, Sign]), ( prim(iCmp(eq, i128), [Nw, prim(iOfInt(i128), [lit(int(0))])]) -> app(app(app(ref(std.map.remove, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Vs), Vx) ; app(app(app(app(ref(std.map.insert, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Vs), Vx), Nw) )), [] => (Ov is case(app(app(app(ref(std.map.get, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Vs), Vx), [[] => prim(iOfInt(i128), [lit(int(0))]), [Ow] => Ow]), Nw is prim(iBin(addChecked, i128), [Ov, Sign]), ( prim(iCmp(eq, i128), [Nw, prim(iOfInt(i128), [lit(int(0))])]) -> app(app(app(ref(std.map.remove, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Vs), Vx) ; app(app(app(app(ref(std.map.insert, [adt(strata.types.Value, []), i128]), cmp(adt(strata.types.Value, []))), Vs), Vx), Nw) )), [] => Vs])]), con(strata.kernel.summary.Acc, [], 'Acc', [Cn2, Vd2, Sm2, Vs2]))]), app(app(app(app(ref(std.map.insert, [array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])]), cmp(array(adt(strata.types.Value, [])))), Gx), Key), New))))]).
note $count_in :: doc("rust crates/kernel/src/summary.rs:360-389 summary::count_in [rules: alias-expanded, mut-threading] -- Add a selected record's contribution under the given keys, times `sign`.").

def $days_from_civil :: arrow(i64, [], arrow(i64, [], arrow(i64, [], i64))).
$days_from_civil(Y, M, D) := Y1 is ( prim(iCmp(le, i64), [M, lit(i64(2))]) -> prim(iBin(subChecked, i64), [Y, lit(i64(1))]) ; Y ), Era is app(ref(strata.kernel.summary.floor_div), Y1, lit(i64(400))), Yoe is prim(iBin(subChecked, i64), [Y1, prim(iBin(mulChecked, i64), [Era, lit(i64(400))])]), Mp is prim(iBin(rem, i64), [prim(iBin(addChecked, i64), [M, lit(i64(9))]), lit(i64(12))]), Doy is prim(iBin(subChecked, i64), [prim(iBin(addChecked, i64), [prim(iBin(div, i64), [prim(iBin(addChecked, i64), [prim(iBin(mulChecked, i64), [lit(i64(153)), Mp]), lit(i64(2))]), lit(i64(5))]), D]), lit(i64(1))]), Doe is prim(iBin(addChecked, i64), [prim(iBin(subChecked, i64), [prim(iBin(addChecked, i64), [prim(iBin(mulChecked, i64), [Yoe, lit(i64(365))]), prim(iBin(div, i64), [Yoe, lit(i64(4))])]), prim(iBin(div, i64), [Yoe, lit(i64(100))])]), Doy]), prim(iBin(subChecked, i64), [prim(iBin(addChecked, i64), [prim(iBin(mulChecked, i64), [Era, lit(i64(146097))]), Doe]), lit(i64(719468))]).
note $days_from_civil :: doc("rust crates/kernel/src/summary.rs:91-99 summary::days_from_civil -- Days since 1970-01-01 of a civil date (Howard Hinnant's algorithm).").

def $declared :: arrow(adt(strata.types.TenantSchema, []), [], map(str, adt(strata.kernel.summary.Declared, []))).
$declared(Schema) := hole(map(str, adt(strata.kernel.summary.Declared, [])), "crates/kernel/src/summary.rs:69").
note $declared :: doc("rust crates/kernel/src/summary.rs:69-80 summary::declared -- Every maintained aggregate of a schema, by key.").

def $differences :: arrow(adt(strata.types.SummaryState, []), [], arrow(adt(strata.types.SummaryState, []), [], array(str))).
$differences(A, B) := hole(array(str), "crates/kernel/src/summary.rs:1077").
note $differences :: doc("rust crates/kernel/src/summary.rs:1077-1083 summary::differences -- The groups on which two states differ, by group id, for a report of a failed recount.").

def $drop_op :: arrow(str, [], arrow(adt(strata.types.SchemaVersion, []), [], adt(strata.types.DeltaOp, []))).
$drop_op(Key, Version) := con(strata.types.DeltaOp, [], 'Summary', [con(strata.types.SummaryDelta, [], 'SummaryDelta', [Key, Version, con(strata.types.SummaryChange, [], 'Drop', [])])]).
note $drop_op :: doc("rust crates/kernel/src/summary.rs:784-790 summary::drop_op").

def $eligibility :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.kernel.summary.Declared, []), [], adt(strata.types.Result, [unit, str]))).
$eligibility(Schema, D) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/summary.rs:440").
note $eligibility :: doc("rust crates/kernel/src/summary.rs:440-543 summary::eligibility -- Whether the summary may be held for its audience, and if not why (D-8708, SCL-049): its query filter is decided on the record alone, and each role of the audience reads every record of the object type through Read permissions or policies free of conditions, and every field the summary names (measure, groups, the filter's and the query's declared fields) has no read rule.").

def $fan_out_of :: arrow(adt(strata.kernel.summary.Declared, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), [], arrow(adt(strata.types.Record, []), [], int))).
$fan_out_of(D, Types, Record) := hole(int, "crates/kernel/src/summary.rs:319").
note $fan_out_of :: doc("rust crates/kernel/src/summary.rs:319-325 summary::fan_out_of [rules: usize-as-int] -- The groups a selected record counts toward; 0 for a record the query does not select.").

def $fields_read :: arrow(adt(strata.types.Expr, []), [], arrow(set(str), [], set(str))).
$fields_read(Expr, Out) := hole(set(str), "crates/kernel/src/summary.rs:428").
note $fields_read :: doc("rust crates/kernel/src/summary.rs:428-434 summary::fields_read [rules: mut-threading] -- The fields of the record an expression reads.").

def $fingerprint :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.kernel.summary.Declared, []), [], str)).
$fingerprint(Schema, D) := hole(str, "crates/kernel/src/summary.rs:571").
note $fingerprint :: doc("rust crates/kernel/src/summary.rs:571-583 summary::fingerprint -- A canonical text of what decides a summary's values: its query's object and filter, the aggregate without its audience, and the types of the fields it reads.").

def $floor_div :: arrow(i64, [], arrow(i64, [], i64)).
$floor_div(A, B) := ( prim(iCmp(eq, i64), [B, lit(i64(0))]) -> fail(i64, "attempt to divide by zero") ; ( Q is app(app(ref(std.int.div_euclid, []), prim(iToInt(i64), [A])), prim(iToInt(i64), [B])), ( prim(intLe, [Q, lit(int(9223372036854775807))]) -> prim(iOfInt(i64), [Q]) ; fail(i64, "attempt to divide with overflow") ) ) ).
note $floor_div :: doc("rust crates/kernel/src/summary.rs:86-88 summary::floor_div").

def $group_id :: arrow(array(adt(strata.types.Value, [])), [], str).
$group_id(Key) := hole(str, "crates/kernel/src/summary.rs:400").
note $group_id :: doc("rust crates/kernel/src/summary.rs:400-402 summary::group_id -- The canonical text of a group key, the key a store keeps the group under.").

def $group_keys :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.AggregateDef, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), [], array(array(adt(strata.types.Value, [])))))).
$group_keys(Record, Agg, Types) := hole(array(array(adt(strata.types.Value, []))), "crates/kernel/src/summary.rs:192").
note $group_keys :: doc("rust crates/kernel/src/summary.rs:192-233 summary::group_keys -- The group keys of a record under an aggregate, a null standing for no value. One key, except for a roll-up grouped by a list of references, where each distinct reference is a key.").

def $in_audience :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.SummaryDecl, []), [], arrow(adt(strata.types.Principal, []), [], bool))).
$in_audience(Tenant, Decl, Principal) := hole(bool, "crates/kernel/src/summary.rs:547").
note $in_audience :: doc("rust crates/kernel/src/summary.rs:547-550 summary::in_audience -- Whether a reader is one the summary is served to: the owner, or a holder of a role of its audience. The system reads records by the policies like any reader, so it is not served one.").

def $key :: arrow(str, [], arrow(str, [], str)).
$key(Query, Aggregate) := prim(strAppend, [prim(strAppend, [Query, lit(str("."))]), Aggregate]).
note $key :: doc("rust crates/kernel/src/summary.rs:50-52 summary::key -- The key of a summary in the tenant state and in the stores: `query.aggregate`.").

def $keyed_time :: arrow(i64, [], i64).
$keyed_time(T) := T.
note $keyed_time :: doc("rust crates/kernel/src/summary.rs:182-188 summary::keyed_time").

def $maintain :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.TransitionResult, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.types.TransitionResult, [])))).
$maintain(State, Transition) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.types.TransitionResult, [])), "crates/kernel/src/summary.rs:632").
note $maintain :: doc("rust crates/kernel/src/summary.rs:632-772 summary::maintain [rules: mut-threading] -- Add to an accepted transition the summary changes of its writes (D-8707). A commit that changes the schema resets each summary whose definition it changes, or whose object type it writes, drops each that is gone or whose audience is no longer eligible, and refuses a new or changed summary whose audience is not eligible. Any other commit adds, for each record it writes, the record's contribution after the commit less its contribution before.").

def $may_see :: arrow(adt(strata.types.TenantState, []), [], arrow(str, [], arrow(adt(strata.types.Principal, []), [], adt(strata.types.Result, [unit, str])))).
$may_see(Tenant, Key, Principal) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/summary.rs:554").
note $may_see :: doc("rust crates/kernel/src/summary.rs:554-563 summary::may_see -- Whether a reader may see the state of a summary and recount it: only a reader it is served to, while its audience is eligible, so the reader may read every record the recount reads.").

def $merge :: arrow(adt(strata.types.SummaryState, []), [], arrow(array(adt(strata.types.SummaryGroup, [])), [], adt(strata.types.SummaryState, []))).
$merge(State, Groups) := hole(adt(strata.types.SummaryState, []), "crates/kernel/src/summary.rs:834").
note $merge :: doc("rust crates/kernel/src/summary.rs:834-845 summary::merge [rules: mut-threading] -- Add group changes to a summary state.").

def $merge_group :: arrow(option(adt(strata.types.SummaryGroup, [])), [], arrow(adt(strata.types.SummaryGroup, []), [], option(adt(strata.types.SummaryGroup, [])))).
$merge_group(Held, Change) := hole(option(adt(strata.types.SummaryGroup, [])), "crates/kernel/src/summary.rs:849").
note $merge_group :: doc("rust crates/kernel/src/summary.rs:849-853 summary::merge_group -- Merge one group change into a stored group, for a store that keeps groups one row each: `None` when the group is left empty and is removed.").

def $non_local :: arrow(adt(strata.types.Expr, []), [], option(str)).
$non_local(Expr) := hole(option(str), "crates/kernel/src/summary.rs:409").
note $non_local :: doc("rust crates/kernel/src/summary.rs:409-425 summary::non_local -- Why an expression cannot be decided on the record alone, if it cannot.").

def $plan :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.AggregateRequest, []), [], arrow(adt(strata.types.Context, []), [], array(str)))).
$plan(State, Request, Ctx) := hole(array(str), "crates/kernel/src/summary.rs:1097").
note $plan :: doc("rust crates/kernel/src/summary.rs:1097-1159 summary::plan -- How an aggregate request is answered, one line per step: from the summary, or from the records and why not from the summary. A seam for explain-query (ST-4), which states the plan in full.").

def $rebuild_op :: arrow(str, [], arrow(adt(strata.types.SummaryState, []), [], adt(strata.types.DeltaOp, []))).
$rebuild_op(Key, State) := case(State, [[Ver, Rdy, Grp] => con(strata.types.DeltaOp, [], 'Summary', [con(strata.types.SummaryDelta, [], 'SummaryDelta', [Key, Ver, con(strata.types.SummaryChange, [], 'Replace', [State])])])]).
note $rebuild_op :: doc("rust crates/kernel/src/summary.rs:1087-1093 summary::rebuild_op -- The change of a rebuild: the recount of the records as the commit leaves them replaces the summary, ready when computed under the schema in force.").

def $result_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.kernel.summary.Declared, []), [], arrow(adt(strata.types.SummaryState, []), [], arrow(adt(strata.types.StateRevision, []), [], adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])]))))).
$result_of(Schema, D, Held, Revision) := hole(adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/summary.rs:911").
note $result_of :: doc("rust crates/kernel/src/summary.rs:911-985 summary::result_of").

def $same_groups :: arrow(adt(strata.types.SummaryState, []), [], arrow(adt(strata.types.SummaryState, []), [], bool)).
$same_groups(A, B) := case(A, [[_, _, GA] => case(B, [[_, _, GB] => app(app(eq(map(str, adt(strata.types.SummaryGroup, []))), GA), GB)])]).
note $same_groups :: doc("rust crates/kernel/src/summary.rs:1072-1074 summary::same_groups -- Whether a maintained summary holds exactly the groups of a recount.").

def $schema_change_needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(set(adt(strata.types.StateNeed, [])), [], set(adt(strata.types.StateNeed, []))))).
$schema_change_needs(Old, New, Out) := hole(set(adt(strata.types.StateNeed, [])), "crates/kernel/src/summary.rs:589").
note $schema_change_needs :: doc("rust crates/kernel/src/summary.rs:589-600 summary::schema_change_needs [rules: mut-threading] -- The needs of a schema change for the summaries it declares: the whole object type of each new or changed summary, and of each that becomes eligible again, so the commit builds it (as a pair index is built in the change that defines it, D-7920); and the state of every summary, so the commit rebuilds one left not ready (SCL-024), asking for its type when it finds one.").

def $selected :: arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.types.Record, []), [], bool)).
$selected(Def, Record) := hole(bool, "crates/kernel/src/summary.rs:237").
note $selected :: doc("rust crates/kernel/src/summary.rs:237-254 summary::selected -- Whether a record is selected by the query of a maintained aggregate. The filter names only the record's own fields ([`eligibility`]), so it is decided on the record alone.").

def $served_groups :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.SummaryState, []), [], option(adt(strata.types.Result, [array(adt(strata.types.AggregateGroup, [])), adt(strata.types.DomainError, [])]))))).
$served_groups(Schema, Key, Held) := hole(option(adt(strata.types.Result, [array(adt(strata.types.AggregateGroup, [])), adt(strata.types.DomainError, [])])), "crates/kernel/src/summary.rs:902").
note $served_groups :: doc("rust crates/kernel/src/summary.rs:902-909 summary::served_groups -- The groups a ready summary is served as, by key: what [`answer`] serves its audience.").

def $served_key :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.AggregateRequest, []), [], option(str))).
$served_key(Schema, Request) := case(Schema, [[_, _, _, _, _, _, _, _, Qs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Request, [[Rq, Ra, Rp, Rf] => (Def0 is app(app(app(ref(std.map.get, [adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])]), cmp(adt(strata.types.QueryId, []))), Qs), Rq), case(Def0, [[] => con(std.Option, [str], 'None', []), [QD] => case(QD, [[_, _, _, _, _, _, Aggs, _, _] => case(Aggs, [[] => con(std.Option, [str], 'None', []), [Arr] => (Found0 is prim(arrFold(adt(strata.types.AggregateDef, []), option(adt(strata.types.AggregateDef, []))), [Arr, con(std.Option, [adt(strata.types.AggregateDef, [])], 'None', []), fn(_, Ac0, option(adt(strata.types.AggregateDef, [])), [], arrow(adt(strata.types.AggregateDef, []), [], option(adt(strata.types.AggregateDef, []))), fn(_, Ag0, adt(strata.types.AggregateDef, []), [], option(adt(strata.types.AggregateDef, [])), case(Ac0, [[] => case(Ag0, [[Id0, _, _, _, _, _, _, _, _, _] => (app(app(eq(adt(strata.types.AggregateId, [])), Id0), Ra) -> con(std.Option, [adt(strata.types.AggregateDef, [])], 'Some', [Ag0]) ; con(std.Option, [adt(strata.types.AggregateDef, [])], 'None', []))]), [F0] => Ac0])))]), case(Found0, [[] => con(std.Option, [str], 'None', []), [Ag1] => case(Ag1, [[_, _, _, _, _, _, _, _, _, Mt] => case(Mt, [[] => con(std.Option, [str], 'None', []), [_] => case(Rq, [[QS] => case(Ra, [[AS] => ( prim(boolAnd, [prim(intEq, [app(ref(std.map.size, [str, adt(strata.types.Value, [])]), Rp), lit(int(0))]), prim(intEq, [app(ref(std.map.size, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), Rf), lit(int(0))])]) -> con(std.Option, [str], 'Some', [app(app(ref(strata.kernel.summary.key), QS), AS)]) ; con(std.Option, [str], 'None', []) )])])])])]))])])]))])]).
note $served_key :: doc("rust crates/kernel/src/summary.rs:861-872 summary::served_key -- The summary a request would be served from: a maintained aggregate asked with no parameters and no filter.").

def $to_groups :: arrow(map(array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])), [], array(adt(strata.types.SummaryGroup, []))).
$to_groups(Groups) := prim(arrMap(adt(std.Tuple2, [array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])]), adt(strata.types.SummaryGroup, [])), [app(app(ref(std.array.filter, [adt(std.Tuple2, [array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])])]), fn(_, Px, adt(std.Tuple2, [array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])]), [], bool, case(Px, [[Kx, Ax] => prim(boolNot, [app(ref(strata.kernel.summary.Acc.is_zero), Ax)])]))), app(ref(std.map.entries, [array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])]), Groups)), fn(_, Ex, adt(std.Tuple2, [array(adt(strata.types.Value, [])), adt(strata.kernel.summary.Acc, [])]), [], adt(strata.types.SummaryGroup, []), case(Ex, [[Kx, Ax] => app(app(ref(strata.kernel.summary.Acc.group), Ax), Kx)]))]).
note $to_groups :: doc("rust crates/kernel/src/summary.rs:391-397 summary::to_groups [rules: alias-expanded]").

def $types_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.QueryDef, []), [], arrow(adt(strata.types.AggregateDef, []), [], map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, []))))).
$types_of(Schema, Def, Agg) := case(Schema, [[_, Objects, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Def, [[_, ObjId, _, _, _, _, _, _, _] => case(Agg, [[_, _, F1, G1, G2, _, _, _, _, _] => (O is app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objects), ObjId), case(O, [[] => ref(std.map.empty, [adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])]), [Obj] => case(Obj, [[_, _, Fields, _, _, _, _, _, _, _, _] => (Items is prim(arrPush(option(adt(strata.types.FieldId, []))), [prim(arrPush(option(adt(strata.types.FieldId, []))), [prim(arrPush(option(adt(strata.types.FieldId, []))), [prim(arrEmpty(option(adt(strata.types.FieldId, []))), []), F1]), G1]), G2]), prim(arrFold(option(adt(strata.types.FieldId, [])), map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, []))), [Items, ref(std.map.empty, [adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])]), fn(_, Mo, map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), [], arrow(option(adt(strata.types.FieldId, [])), [], map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, []))), fn(_, Io, option(adt(strata.types.FieldId, [])), [], map(adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])), case(Io, [[] => Mo, [Fi] => case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fields), Fi), [[] => Mo, [Fd] => case(Fd, [[_, _, Ty, _, _, _, _, _, _, _] => app(app(app(app(ref(std.map.insert, [adt(strata.types.FieldId, []), adt(strata.types.FieldType, [])]), cmp(adt(strata.types.FieldId, []))), Mo), Fi), Ty)])])])))]))])]))])])]).
note $types_of :: doc("rust crates/kernel/src/summary.rs:135-154 summary::types_of -- The types of the fields an aggregate names.").

def $unready :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.TenantState, []), [], arrow(str, [], bool))).
$unready(State, Tenant, Key) := case(State, [[_, _, Cv] => ( app(app(ref(strata.kernel.state.Coverage.covers), Cv), con(strata.types.StateNeed, [], 'Summary', [Key])) -> case(Tenant, [[_, _, _, _, _, _, _, _, _, _, Sm] => case(Sm, [[] => lit(bool(false)), [Ms] => case(app(app(app(ref(std.map.get, [str, adt(strata.types.SummaryState, [])]), cmp(str)), Ms), Key), [[] => lit(bool(false)), [Hd] => case(Hd, [[_, Rd, _] => prim(boolNot, [Rd])])])])]) ; lit(bool(false)) )]).
note $unready :: doc("rust crates/kernel/src/summary.rs:775-782 summary::unready -- Whether the commit's snapshot holds the summary `key` and it is not ready.").

def $value_of :: arrow(adt(strata.types.AggregateKind, []), [], arrow(adt(strata.kernel.summary.Acc, []), [], adt(strata.types.Result, [option(adt(strata.types.Value, [])), adt(strata.types.DomainError, [])]))).
$value_of(Kind, Acc) := hole(adt(strata.types.Result, [option(adt(strata.types.Value, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/summary.rs:988").
note $value_of :: doc("rust crates/kernel/src/summary.rs:988-1014 summary::value_of -- The value of one group, narrowed as [`crate::aggregates`] narrows it.").

