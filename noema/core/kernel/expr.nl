module strata.kernel.expr.

type $Env :: Env(record: option(adt(strata.types.Record, [])), old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, [])), params: map(str, adt(strata.types.Value, [])), now: adt(strata.types.Timestamp, []), principal: adt(strata.types.Principal, []), roles: set(adt(strata.types.RoleId, [])), lookup: option(adt(strata.kernel.rules.Lookup, []))).
note $Env :: doc("rust crates/kernel/src/expr.rs:187 expr::Env -- Everything an expression may observe.").
type $Row :: Row(adt(strata.types.Record, [])).
note $Row :: doc("rust crates/kernel/src/expr.rs:231 expr::Row -- A record as the generated evaluator reads it.").
type $Scopes :: Scopes(env: adt(strata.kernel.expr.Env, []), record: option(adt(strata.kernel.expr.Row, [])), old: option(adt(strata.kernel.expr.Row, [])), new: option(adt(strata.kernel.expr.Row, []))).
note $Scopes :: doc("rust crates/kernel/src/expr.rs:245 expr::Scopes -- An [`Env`] as the generated evaluator reads it.").
type $TypeEnv :: TypeEnv(fields: map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), params: set(str), roles: set(adt(strata.types.RoleId, [])), objects: map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, []))).
note $TypeEnv :: doc("rust crates/kernel/src/expr.rs:371 expr::TypeEnv -- What an expression may refer to at its definition site. [`check`] takes it as the generated language's `TypeEnv`.").

def $ANCESTOR_REFUSAL :: arrow(unit, [], str).
$ANCESTOR_REFUSAL(Unit) := lit(str("ancestor_of:")).
note $ANCESTOR_REFUSAL :: doc("rust crates/kernel/src/expr.rs:115-115 expr::ANCESTOR_REFUSAL [rules: const-as-unit-arrow] -- The message prefix of an `ancestor_of` refusal: the walk is longer than its limit, returns to a record it visited, or is not the walk the kernel can make. A read that meets one fails with it, and a policy that meets one does not grant (WG-5510). It is never taken for an ordinary false.").

def $Row.field :: arrow(adt(strata.kernel.expr.Row, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Value, []), str]))).
$Row.field(Self, Name) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), str]), "crates/kernel/src/expr.rs:238").
note $Row.field :: doc("rust crates/kernel/src/expr.rs:238-241 expr::Row::field [rules: dyn-trait-as-record]").

def $Row.system_attribute :: arrow(adt(strata.kernel.expr.Row, []), [], arrow(str, [], adt(strata.types.Value, []))).
$Row.system_attribute(Self, Name) := hole(adt(strata.types.Value, []), "crates/kernel/src/expr.rs:234").
note $Row.system_attribute :: doc("rust crates/kernel/src/expr.rs:234-236 expr::Row::system_attribute [rules: dyn-trait-as-record]").

def $Scopes.ancestor_of :: arrow(adt(strata.kernel.expr.Scopes, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.RecordId, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])])))))).
$Scopes.ancestor_of(Self, Object, Field, Target, From) := hole(adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]), "crates/kernel/src/expr.rs:308").
note $Scopes.ancestor_of :: doc("rust crates/kernel/src/expr.rs:308-320 expr::Scopes::ancestor_of [rules: dyn-trait-as-record]").

def $Scopes.follow :: arrow(adt(strata.kernel.expr.Scopes, []), [], arrow(adt(strata.types.Scope, []), [], arrow(str, [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Result, [option(adt(strata.kernel.model_core.tenant_rule_language.Record, [])), adt(strata.types.EvalError, [])]))))).
$Scopes.follow(Self, Scope, Field, Target) := hole(adt(strata.types.Result, [option(adt(strata.kernel.model_core.tenant_rule_language.Record, [])), adt(strata.types.EvalError, [])]), "crates/kernel/src/expr.rs:276").
note $Scopes.follow :: doc("rust crates/kernel/src/expr.rs:276-306 expr::Scopes::follow [rules: dyn-trait-as-record]").

def $Scopes.has_role :: arrow(adt(strata.kernel.expr.Scopes, []), [], arrow(str, [], bool)).
$Scopes.has_role(Self, Role) := hole(bool, "crates/kernel/src/expr.rs:337").
note $Scopes.has_role :: doc("rust crates/kernel/src/expr.rs:337-339 expr::Scopes::has_role [rules: dyn-trait-as-record]").

def $Scopes.new :: arrow(adt(strata.kernel.expr.Env, []), [], adt(strata.kernel.expr.Scopes, [])).
$Scopes.new(Env) := con(strata.kernel.expr.Scopes, [], 'Scopes', [Env, case(case(Env, [[WB, _, _, _, _, _, _, _] => WB]), [[] => con(std.Option, [adt(strata.kernel.expr.Row, [])], 'None', []), [RxC] => con(std.Option, [adt(strata.kernel.expr.Row, [])], 'Some', [con(strata.kernel.expr.Row, [], 'Row', [RxC])])]), case(case(Env, [[_, WD, _, _, _, _, _, _] => WD]), [[] => con(std.Option, [adt(strata.kernel.expr.Row, [])], 'None', []), [RxE] => con(std.Option, [adt(strata.kernel.expr.Row, [])], 'Some', [con(strata.kernel.expr.Row, [], 'Row', [RxE])])]), case(case(Env, [[_, _, WF, _, _, _, _, _] => WF]), [[] => con(std.Option, [adt(strata.kernel.expr.Row, [])], 'None', []), [RxG] => con(std.Option, [adt(strata.kernel.expr.Row, [])], 'Some', [con(strata.kernel.expr.Row, [], 'Row', [RxG])])])]).
note $Scopes.new :: doc("rust crates/kernel/src/expr.rs:253-260 expr::Scopes::new").

def $Scopes.now :: arrow(adt(strata.kernel.expr.Scopes, []), [], i64).
$Scopes.now(Self) := hole(i64, "crates/kernel/src/expr.rs:326").
note $Scopes.now :: doc("rust crates/kernel/src/expr.rs:326-328 expr::Scopes::now [rules: dyn-trait-as-record]").

def $Scopes.param :: arrow(adt(strata.kernel.expr.Scopes, []), [], arrow(str, [], option(adt(strata.types.Value, [])))).
$Scopes.param(Self, Name) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/expr.rs:322").
note $Scopes.param :: doc("rust crates/kernel/src/expr.rs:322-324 expr::Scopes::param [rules: dyn-trait-as-record]").

def $Scopes.principal :: arrow(adt(strata.kernel.expr.Scopes, []), [], option(str)).
$Scopes.principal(Self) := hole(option(str), "crates/kernel/src/expr.rs:330").
note $Scopes.principal :: doc("rust crates/kernel/src/expr.rs:330-335 expr::Scopes::principal [rules: dyn-trait-as-record]").

def $Scopes.record :: arrow(adt(strata.kernel.expr.Scopes, []), [], arrow(adt(strata.types.Scope, []), [], option(adt(strata.kernel.model_core.tenant_rule_language.Record, [])))).
$Scopes.record(Self, Scope) := hole(option(adt(strata.kernel.model_core.tenant_rule_language.Record, [])), "crates/kernel/src/expr.rs:272").
note $Scopes.record :: doc("rust crates/kernel/src/expr.rs:272-274 expr::Scopes::record [rules: dyn-trait-as-record]").

def $Scopes.row :: arrow(adt(strata.kernel.expr.Scopes, []), [], arrow(adt(strata.types.Scope, []), [], option(adt(strata.kernel.expr.Row, [])))).
$Scopes.row(Self, Record()) := case(Self, [[_, WH, _, _] => WH]).
$Scopes.row(Self, Old()) := case(Self, [[_, _, WI, _] => WI]).
$Scopes.row(Self, New()) := case(Self, [[_, _, _, WJ] => WJ]).
note $Scopes.row :: doc("rust crates/kernel/src/expr.rs:262-268 expr::Scopes::row").

def $TypeEnv.ancestor_of :: arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(str, [], arrow(str, [], adt(strata.types.Result, [unit, str])))).
$TypeEnv.ancestor_of(Self, Object, Field) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/expr.rs:413").
note $TypeEnv.ancestor_of :: doc("rust crates/kernel/src/expr.rs:413-428 expr::TypeEnv::ancestor_of [rules: dyn-trait-as-record]").

def $TypeEnv.field_shape :: arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(option(str), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Shape, []), str])))).
$TypeEnv.field_shape(Self, Through, Name) := hole(adt(strata.types.Result, [adt(strata.types.Shape, []), str]), "crates/kernel/src/expr.rs:397").
note $TypeEnv.field_shape :: doc("rust crates/kernel/src/expr.rs:397-407 expr::TypeEnv::field_shape [rules: dyn-trait-as-record]").

def $TypeEnv.follow :: arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(str, [], adt(strata.types.Result, [unit, str]))).
$TypeEnv.follow(Self, Field) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/expr.rs:409").
note $TypeEnv.follow :: doc("rust crates/kernel/src/expr.rs:409-411 expr::TypeEnv::follow [rules: dyn-trait-as-record]").

def $TypeEnv.has_param :: arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(str, [], bool)).
$TypeEnv.has_param(Self, Name) := hole(bool, "crates/kernel/src/expr.rs:430").
note $TypeEnv.has_param :: doc("rust crates/kernel/src/expr.rs:430-432 expr::TypeEnv::has_param [rules: dyn-trait-as-record]").

def $TypeEnv.has_role :: arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(str, [], bool)).
$TypeEnv.has_role(Self, Role) := hole(bool, "crates/kernel/src/expr.rs:434").
note $TypeEnv.has_role :: doc("rust crates/kernel/src/expr.rs:434-436 expr::TypeEnv::has_role [rules: dyn-trait-as-record]").

def $TypeEnv.target :: arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), str]))).
$TypeEnv.target(Self, Field) := hole(adt(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), str]), "crates/kernel/src/expr.rs:381").
note $TypeEnv.target :: doc("rust crates/kernel/src/expr.rs:381-393 expr::TypeEnv::target -- The object type a single reference field of the definition site points at.").

def $ancestor_missing :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], option(adt(strata.types.StateNeed, [])))))))).
$ancestor_missing(X, Y, Object, Via, Env, Lookup) := case(app(app(ref($eval), X), Env), [[OkM] => case(OkM, [[] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [PvO] => (TvK is PvO, case(app(app(ref($eval), Y), Env), [[OkP] => case(OkP, [[] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [PvR] => (FvL is PvR, case(app(app(ref($eval), Object), Env), [[OkS] => case(OkS, [[] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [PvU] => case(app(app(ref($eval), Via), Env), [[OkV] => case(OkV, [[] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [PvX] => case(app(app(app(app(app(ref($ancestor_walk), Lookup), PvU), PvX), TvK), FvL), [[ObY] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [ErZ] => case(ErZ, [[_, _, _, WBA] => WBA])]), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]), [ErW] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]), [ErT] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])])), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]), [ErQ] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])])), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]), [ErN] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])]).
note $ancestor_missing :: doc("rust crates/kernel/src/expr.rs:167-184 expr::ancestor_missing -- The first record an `ancestor_of` walk needs that the snapshot lacks, when both references are known.").

def $ancestor_walk :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.RecordId, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])])))))).
$ancestor_walk(Lookup, Object, Field, Target, From) := hole(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), "crates/kernel/src/expr.rs:122").
note $ancestor_walk :: doc("rust crates/kernel/src/expr.rs:122-164 expr::ancestor_walk [rules: loop-as-recursion] [loops: L135 loop carries visited: ?, current: ?, hops: u32; exits ?, return] -- The walk of `ancestor_of` (WG-5510): whether `target` is `from` or one of its ancestors through the single reference field `field` of the object type `object`. The walk reads one record per hop from the lookup, so it never loads more than `limits::MAX_ANCESTOR_HOPS` records. A record the snapshot does not cover is an error that names it; a covered record that is absent, or a null reference, ends the walk with false. A walk longer than the limit, or one that returns to a record it has visited (a cycle), is an error.").

def $attribute :: arrow(option(adt(strata.types.Record, [])), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]))).
$attribute(Record, Name) := case(Record, [[] => con(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])], 'Ok', [con(strata.types.Value, [], 'Null', [])]), [RcBB] => case(app(app(ref($system_attribute), RcBB), Name), [[] => ( ( prim(intLt, [app(ref(std.str.char_len), Name), lit(int(1))]) -> lit(bool(false)) ; ( prim(intLt, [lit(int(64)), app(ref(std.str.char_len), Name)]) -> lit(bool(false)) ; ( app(ref(std.char.is_ascii_lower), app(app(ref(std.str.char_at), Name), lit(int(0)))) -> app(app(ref(std.str.all_chars), Name), fn(_, ChBE, char, [], bool, ( app(ref(std.char.is_ascii_lower), ChBE) -> lit(bool(true)) ; ( app(ref(std.char.is_ascii_digit), ChBE) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), ChBE), lit(int(95))]) ) ))) ; lit(bool(false)) ) ) ) -> (IvBD is con(strata.types.FieldId, [], 'FieldId', [Name]), con(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])], 'Ok', [app(app(ref(strata.kernel.state.Record.get), RcBB), IvBD)])) ; con(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])], 'Err', [con(strata.types.EvalError, [], 'EvalError', [prim(strAppend, [lit(str("unknown attribute ")), Name])])]) ), [SvBC] => con(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])], 'Ok', [SvBC])])]).
note $attribute :: doc("rust crates/kernel/src/expr.rs:217-228 expr::attribute -- A field or system attribute of a record. `null` when there is no record.").

def $eval :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]))).
$eval(Expr, Env) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]), "crates/kernel/src/expr.rs:343").
note $eval :: doc("rust crates/kernel/src/expr.rs:343-345 expr::eval -- Evaluate an expression.").

def $first_missing :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], option(adt(strata.types.StateNeed, []))))).
$first_missing(Lit(Value), Env, Lookup) := con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []).
$first_missing(Var(Scope, Field), Env, Lookup) := con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []).
$first_missing(Through(Scope, Reference, Field), Env, Lookup) := case(case(Scope, [[] => case(Env, [[WCA, _, _, _, _, _, _, _] => WCA]), [] => case(Env, [[_, WCB, _, _, _, _, _, _] => WCB]), [] => case(Env, [[_, _, WCC, _, _, _, _, _] => WCC])]), [[] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [RBF] => (IdBQ is con(strata.types.FieldId, [], 'FieldId', [Reference]), ( prim(boolNot, [( prim(intLt, [app(ref(std.str.char_len), Reference), lit(int(1))]) -> lit(bool(false)) ; ( prim(intLt, [lit(int(64)), app(ref(std.str.char_len), Reference)]) -> lit(bool(false)) ; ( app(ref(std.char.is_ascii_lower), app(app(ref(std.str.char_at), Reference), lit(int(0)))) -> app(app(ref(std.str.all_chars), Reference), fn(_, ChBY, char, [], bool, ( app(ref(std.char.is_ascii_lower), ChBY) -> lit(bool(true)) ; ( app(ref(std.char.is_ascii_digit), ChBY) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), ChBY), lit(int(95))]) ) ))) ; lit(bool(false)) ) ) )]) -> con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []) ; (RfBJ is app(app(ref(strata.kernel.state.Record.get), RBF), IdBQ), case(RfBJ, [[] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [PvBZ] => (TgBG is PvBZ, case(case(case(app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), case(case(case(Lookup, [[WBR, _] => WBR]), [[_, _, _, _, _, WBS, _, _, _, _, _] => WBS]), [[_, WBT, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => WBT])), case(RBF, [[_, WBU, _, _, _, _, _] => WBU])), [[] => con(std.Option, [adt(strata.types.FieldDef, [])], 'None', []), [OdBH] => app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), case(OdBH, [[_, _, WBV, _, _, _, _, _, _, _, _] => WBV])), IdBQ)]), [[] => con(std.Option, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.OnDelete, []), bool)], 'None', []), [FdBI] => app(ref(strata.kernel.types.FieldType.ref_target), case(FdBI, [[_, _, WBW, _, _, _, _, _, _, _] => WBW]))]), [[] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [TuBK] => case(TuBK, [[ObjBL, OnBM, FlBN] => ( FlBN -> con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []) ; case(app(app(app(ref(strata.kernel.rules.Lookup.record), Lookup), ObjBL), TgBG), [[OkvBP] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [ErBO] => case(ErBO, [[_, _, _, WBX] => WBX])]) )])])), [_] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', [])])) ))]).
$first_missing(Param(Value), Env, Lookup) := con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []).
$first_missing(Now(), Env, Lookup) := con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []).
$first_missing(Principal(), Env, Lookup) := con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []).
$first_missing(HasRole(Value), Env, Lookup) := con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []).
$first_missing(Not(Value), Env, Lookup) := app(app(app(ref($first_missing), Value), Env), Lookup).
$first_missing(And(Value), Env, Lookup) := prim(arrFold(adt(strata.types.Expr, []), option(adt(strata.types.StateNeed, []))), [Value, con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), fn(_, AccCD, option(adt(strata.types.StateNeed, [])), [], arrow(adt(strata.types.Expr, []), [], option(adt(strata.types.StateNeed, []))), fn(_, ItCE, adt(strata.types.Expr, []), [], option(adt(strata.types.StateNeed, [])), case(AccCD, [[] => app(app(app(ref($first_missing), ItCE), Env), Lookup), [XsCF] => AccCD])))]).
$first_missing(Or(Value), Env, Lookup) := prim(arrFold(adt(strata.types.Expr, []), option(adt(strata.types.StateNeed, []))), [Value, con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), fn(_, AccCG, option(adt(strata.types.StateNeed, [])), [], arrow(adt(strata.types.Expr, []), [], option(adt(strata.types.StateNeed, []))), fn(_, ItCH, adt(strata.types.Expr, []), [], option(adt(strata.types.StateNeed, [])), case(AccCG, [[] => app(app(app(ref($first_missing), ItCH), Env), Lookup), [XsCI] => AccCG])))]).
$first_missing(Cmp(Op, Left, Right), Env, Lookup) := case(app(app(app(ref($first_missing), Left), Env), Lookup), [[] => app(app(app(ref($first_missing), Right), Env), Lookup), [OvCJ] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCJ])]).
$first_missing(In(Item, List), Env, Lookup) := case(app(app(app(ref($first_missing), Item), Env), Lookup), [[] => app(app(app(ref($first_missing), List), Env), Lookup), [OvCK] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCK])]).
$first_missing(IsNull(Value), Env, Lookup) := app(app(app(ref($first_missing), Value), Env), Lookup).
$first_missing(Len(Value), Env, Lookup) := app(app(app(ref($first_missing), Value), Env), Lookup).
$first_missing(Lower(Value), Env, Lookup) := app(app(app(ref($first_missing), Value), Env), Lookup).
$first_missing(Contains(Haystack, Needle), Env, Lookup) := case(app(app(app(ref($first_missing), Haystack), Env), Lookup), [[] => app(app(app(ref($first_missing), Needle), Env), Lookup), [OvCL] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCL])]).
$first_missing(StartsWith(Text, Prefix), Env, Lookup) := case(app(app(app(ref($first_missing), Text), Env), Lookup), [[] => app(app(app(ref($first_missing), Prefix), Env), Lookup), [OvCM] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCM])]).
$first_missing(IsSlug(Value), Env, Lookup) := app(app(app(ref($first_missing), Value), Env), Lookup).
$first_missing(Graphemes(Value), Env, Lookup) := app(app(app(ref($first_missing), Value), Env), Lookup).
$first_missing(IsEmoji(Value), Env, Lookup) := app(app(app(ref($first_missing), Value), Env), Lookup).
$first_missing(AncestorOf(X, Y, Object, Via), Env, Lookup) := case(app(app(app(ref($first_missing), X), Env), Lookup), [[] => case(app(app(app(ref($first_missing), Y), Env), Lookup), [[] => app(app(app(app(app(app(ref($ancestor_missing), X), Y), Object), Via), Env), Lookup), [OvCN] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCN])]), [OvCO] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCO])]).
$first_missing(If(Condition, Then, Else), Env, Lookup) := case(app(app(app(ref($first_missing), Condition), Env), Lookup), [[] => case(app(app(app(ref($first_missing), Then), Env), Lookup), [[] => app(app(app(ref($first_missing), Else), Env), Lookup), [OvCP] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCP])]), [OvCQ] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCQ])]).
$first_missing(Arith(Op, Left, Right), Env, Lookup) := case(app(app(app(ref($first_missing), Left), Env), Lookup), [[] => app(app(app(ref($first_missing), Right), Env), Lookup), [OvCR] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCR])]).
$first_missing(MsBetween(From, To), Env, Lookup) := case(app(app(app(ref($first_missing), From), Env), Lookup), [[] => app(app(app(ref($first_missing), To), Env), Lookup), [OvCS] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCS])]).
$first_missing(Duration(Unit, Amount), Env, Lookup) := app(app(app(ref($first_missing), Amount), Env), Lookup).
$first_missing(Concat(Left, Right), Env, Lookup) := case(app(app(app(ref($first_missing), Left), Env), Lookup), [[] => app(app(app(ref($first_missing), Right), Env), Lookup), [OvCT] => con(std.Option, [adt(strata.types.StateNeed, [])], 'Some', [OvCT])]).
$first_missing(Text(Value), Env, Lookup) := app(app(app(ref($first_missing), Value), Env), Lookup).
note $first_missing :: doc("rust crates/kernel/src/expr.rs:52-110 expr::first_missing").

def $holds :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]))).
$holds(Expr, Env) := hole(adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]), "crates/kernel/src/expr.rs:348").
note $holds :: doc("rust crates/kernel/src/expr.rs:348-350 expr::holds -- Evaluate to a definite truth value: only `true` passes.").

def $missing :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], option(adt(strata.types.StateNeed, [])))).
$missing(Expr, Env) := case(case(Env, [[_, _, _, _, _, _, _, WCV] => WCV]), [[] => con(std.Option, [adt(strata.types.StateNeed, [])], 'None', []), [LkCU] => app(app(app(ref($first_missing), Expr), Env), LkCU)]).
note $missing :: doc("rust crates/kernel/src/expr.rs:47-50 expr::missing -- The first record a reference in `expr` points at that the snapshot does not cover, in the order the expression is written, or `None` when every reference it can follow is covered. The generated evaluator reports a failed lookup as a bare message, so a caller whose evaluation failed asks this, a pure function of the expression and its environment, whether the failure was a record that was merely not loaded: it then answers `InsufficientState` naming the record, and the shell loads it and asks again. A reference is followed exactly as [`eval`] follows it: from a single reference field of the scope's record, through the environment's [`Lookup`]. Where [`eval`] could not follow it (no lookup, no record in the scope, a null or non-reference value, a field that is not a single reference) there is no need to name.").

def $shape_of_type :: arrow(adt(strata.types.FieldType, []), [], adt(strata.types.Shape, [])).
$shape_of_type(Str()) := con(strata.types.Shape, [], 'Str', []).
$shape_of_type(Int()) := con(strata.types.Shape, [], 'Int', []).
$shape_of_type(Bool()) := con(strata.types.Shape, [], 'Bool', []).
$shape_of_type(Time()) := con(strata.types.Shape, [], 'Time', []).
$shape_of_type(Ref(Target, OnDelete)) := con(strata.types.Shape, [], 'Ref', []).
$shape_of_type(List(Value)) := con(strata.types.Shape, [], 'List', []).
$shape_of_type(File(MediaTypes, MaxBytes, Renditions)) := con(strata.types.Shape, [], 'Str', []).
$shape_of_type(Language()) := con(strata.types.Shape, [], 'Str', []).
note $shape_of_type :: doc("rust crates/kernel/src/expr.rs:356-367 expr::shape_of_type").

def $system_attribute :: arrow(adt(strata.types.Record, []), [], arrow(str, [], option(adt(strata.types.Value, [])))).
$system_attribute(Record, Name) := case(Record, [[Id, _, Version, CreatedBy, CreatedAt, UpdatedAt, _] => ( prim(strEq, [Name, lit(str("$id"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Ref', [Id])]) ; ( prim(strEq, [Name, lit(str("$version"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Int', [prim(iConv(u64, i64), [Version])])]) ; ( prim(strEq, [Name, lit(str("$created_at"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [case(CreatedAt, [[T] => con(strata.types.Value, [], 'Time', [T])])]) ; ( prim(strEq, [Name, lit(str("$updated_at"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [case(UpdatedAt, [[T] => con(strata.types.Value, [], 'Time', [T])])]) ; ( prim(strEq, [Name, lit(str("$created_by"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [case(CreatedBy, [[] => con(strata.types.Value, [], 'Null', []), [P] => con(strata.types.Value, [], 'Str', [case(P, [[S] => S])])])]) ; con(std.Option, [adt(strata.types.Value, [])], 'None', []) ) ) ) ) )]).
note $system_attribute :: doc("rust crates/kernel/src/expr.rs:202-214 expr::system_attribute -- The system attribute of a record, `None` for any other name.").

def $Row.as_record :: arrow(adt(strata.kernel.expr.Row, []), [], adt(strata.kernel.model_core.tenant_rule_language.Record, [])).
$Row.as_record(S) := con(strata.kernel.model_core.tenant_rule_language.Record, [], 'Record', [app(ref(strata.kernel.expr.Row.system_attribute), S), app(ref(strata.kernel.expr.Row.field), S)]).
note $Row.as_record :: doc("rule dyn-trait-as-record: the impl of strata.kernel.model_core.tenant_rule_language.Record for Row as the record of its methods").

def $Scopes.as_env :: arrow(adt(strata.kernel.expr.Scopes, []), [], adt(strata.kernel.model_core.tenant_rule_language.Env, [])).
$Scopes.as_env(S) := con(strata.kernel.model_core.tenant_rule_language.Env, [], 'Env', [app(ref(strata.kernel.expr.Scopes.record), S), app(ref(strata.kernel.expr.Scopes.follow), S), app(ref(strata.kernel.expr.Scopes.ancestor_of), S), app(ref(strata.kernel.expr.Scopes.param), S), fn(_, U, unit, [], i64, app(ref(strata.kernel.expr.Scopes.now), S)), fn(_, U, unit, [], option(str), app(ref(strata.kernel.expr.Scopes.principal), S)), app(ref(strata.kernel.expr.Scopes.has_role), S)]).
note $Scopes.as_env :: doc("rule dyn-trait-as-record: the impl of strata.kernel.model_core.tenant_rule_language.Env for Scopes as the record of its methods").

def $TypeEnv.as_type_env :: arrow(adt(strata.kernel.expr.TypeEnv, []), [], adt(strata.kernel.model_core.tenant_rule_language.TypeEnv, [])).
$TypeEnv.as_type_env(S) := con(strata.kernel.model_core.tenant_rule_language.TypeEnv, [], 'TypeEnv', [app(ref(strata.kernel.expr.TypeEnv.field_shape), S), app(ref(strata.kernel.expr.TypeEnv.follow), S), app(ref(strata.kernel.expr.TypeEnv.ancestor_of), S), app(ref(strata.kernel.expr.TypeEnv.has_param), S), app(ref(strata.kernel.expr.TypeEnv.has_role), S)]).
note $TypeEnv.as_type_env :: doc("rule dyn-trait-as-record: the impl of strata.kernel.model_core.tenant_rule_language.TypeEnv for TypeEnv as the record of its methods").

