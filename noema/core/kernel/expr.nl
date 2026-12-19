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

def $Scopes.new :: arrow(adt(strata.kernel.expr.Env, []), [], adt(strata.kernel.expr.Scopes, [])).
$Scopes.new(Env) := hole(adt(strata.kernel.expr.Scopes, []), "crates/kernel/src/expr.rs:253").
note $Scopes.new :: doc("rust crates/kernel/src/expr.rs:253-260 expr::Scopes::new").

def $Scopes.row :: arrow(adt(strata.kernel.expr.Scopes, []), [], arrow(adt(strata.types.Scope, []), [], option(adt(strata.kernel.expr.Row, [])))).
$Scopes.row(Self, Record()) := hole(option(adt(strata.kernel.expr.Row, [])), "crates/kernel/src/expr.rs:264 Record").
$Scopes.row(Self, Old()) := hole(option(adt(strata.kernel.expr.Row, [])), "crates/kernel/src/expr.rs:265 Old").
$Scopes.row(Self, New()) := hole(option(adt(strata.kernel.expr.Row, [])), "crates/kernel/src/expr.rs:266 New").
note $Scopes.row :: doc("rust crates/kernel/src/expr.rs:262-268 expr::Scopes::row").

def $TypeEnv.target :: arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), str]))).
$TypeEnv.target(Self, Field) := hole(adt(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), str]), "crates/kernel/src/expr.rs:381").
note $TypeEnv.target :: doc("rust crates/kernel/src/expr.rs:381-393 expr::TypeEnv::target -- The object type a single reference field of the definition site points at.").

def $ancestor_missing :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], option(adt(strata.types.StateNeed, [])))))))).
$ancestor_missing(X, Y, Object, Via, Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:167").
note $ancestor_missing :: doc("rust crates/kernel/src/expr.rs:167-184 expr::ancestor_missing -- The first record an `ancestor_of` walk needs that the snapshot lacks, when both references are known.").

def $ancestor_walk :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.RecordId, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])])))))).
$ancestor_walk(Lookup, Object, Field, Target, From) := hole(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), "crates/kernel/src/expr.rs:122").
note $ancestor_walk :: doc("rust crates/kernel/src/expr.rs:122-164 expr::ancestor_walk [rules: loop-as-recursion] [loops: L135 loop carries visited: ?, current: ?, hops: u32; exits ?, return] -- The walk of `ancestor_of` (WG-5510): whether `target` is `from` or one of its ancestors through the single reference field `field` of the object type `object`. The walk reads one record per hop from the lookup, so it never loads more than `limits::MAX_ANCESTOR_HOPS` records. A record the snapshot does not cover is an error that names it; a covered record that is absent, or a null reference, ends the walk with false. A walk longer than the limit, or one that returns to a record it has visited (a cycle), is an error.").

def $attribute :: arrow(option(adt(strata.types.Record, [])), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]))).
$attribute(Record, Name) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]), "crates/kernel/src/expr.rs:217").
note $attribute :: doc("rust crates/kernel/src/expr.rs:217-228 expr::attribute -- A field or system attribute of a record. `null` when there is no record.").

def $eval :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]))).
$eval(Expr, Env) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]), "crates/kernel/src/expr.rs:343").
note $eval :: doc("rust crates/kernel/src/expr.rs:343-345 expr::eval -- Evaluate an expression.").

def $first_missing :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], option(adt(strata.types.StateNeed, []))))).
$first_missing(Lit(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:84 Lit").
$first_missing(Var(Scope, Field), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:84 Var").
$first_missing(Through(Scope, Reference, Field), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:54 Through").
$first_missing(Param(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:84 Param").
$first_missing(Now(), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:84 Now").
$first_missing(Principal(), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:84 Principal").
$first_missing(HasRole(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:84 HasRole").
$first_missing(Not(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 Not").
$first_missing(And(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:94 And").
$first_missing(Or(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:94 Or").
$first_missing(Cmp(Op, Left, Right), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:103 Cmp").
$first_missing(In(Item, List), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:103 In").
$first_missing(IsNull(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 IsNull").
$first_missing(Len(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 Len").
$first_missing(Lower(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 Lower").
$first_missing(Contains(Haystack, Needle), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:103 Contains").
$first_missing(StartsWith(Text, Prefix), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:103 StartsWith").
$first_missing(IsSlug(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 IsSlug").
$first_missing(Graphemes(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 Graphemes").
$first_missing(IsEmoji(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 IsEmoji").
$first_missing(AncestorOf(X, Y, Object, Via), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:76 AncestorOf").
$first_missing(If(Condition, Then, Else), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:106 If").
$first_missing(Arith(Op, Left, Right), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:103 Arith").
$first_missing(MsBetween(From, To), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:103 MsBetween").
$first_missing(Duration(Unit, Amount), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 Duration").
$first_missing(Concat(Left, Right), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:103 Concat").
$first_missing(Text(Value), Env, Lookup) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:93 Text").
note $first_missing :: doc("rust crates/kernel/src/expr.rs:52-110 expr::first_missing").

def $holds :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]))).
$holds(Expr, Env) := hole(adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]), "crates/kernel/src/expr.rs:348").
note $holds :: doc("rust crates/kernel/src/expr.rs:348-350 expr::holds -- Evaluate to a definite truth value: only `true` passes.").

def $missing :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], option(adt(strata.types.StateNeed, [])))).
$missing(Expr, Env) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/expr.rs:47").
note $missing :: doc("rust crates/kernel/src/expr.rs:47-50 expr::missing -- The first record a reference in `expr` points at that the snapshot does not cover, in the order the expression is written, or `None` when every reference it can follow is covered. The generated evaluator reports a failed lookup as a bare message, so a caller whose evaluation failed asks this, a pure function of the expression and its environment, whether the failure was a record that was merely not loaded: it then answers `InsufficientState` naming the record, and the shell loads it and asks again. A reference is followed exactly as [`eval`] follows it: from a single reference field of the scope's record, through the environment's [`Lookup`]. Where [`eval`] could not follow it (no lookup, no record in the scope, a null or non-reference value, a field that is not a single reference) there is no need to name.").

def $shape_of_type :: arrow(adt(strata.types.FieldType, []), [], adt(strata.types.Shape, [])).
$shape_of_type(Str()) := hole(adt(strata.types.Shape, []), "crates/kernel/src/expr.rs:358 Str").
$shape_of_type(Int()) := hole(adt(strata.types.Shape, []), "crates/kernel/src/expr.rs:359 Int").
$shape_of_type(Bool()) := hole(adt(strata.types.Shape, []), "crates/kernel/src/expr.rs:360 Bool").
$shape_of_type(Time()) := hole(adt(strata.types.Shape, []), "crates/kernel/src/expr.rs:361 Time").
$shape_of_type(Ref(Target, OnDelete)) := hole(adt(strata.types.Shape, []), "crates/kernel/src/expr.rs:362 Ref").
$shape_of_type(List(Value)) := hole(adt(strata.types.Shape, []), "crates/kernel/src/expr.rs:363 List").
$shape_of_type(File(MediaTypes, MaxBytes, Renditions)) := hole(adt(strata.types.Shape, []), "crates/kernel/src/expr.rs:365 File").
$shape_of_type(Language()) := hole(adt(strata.types.Shape, []), "crates/kernel/src/expr.rs:365 Language").
note $shape_of_type :: doc("rust crates/kernel/src/expr.rs:356-367 expr::shape_of_type").

def $system_attribute :: arrow(adt(strata.types.Record, []), [], arrow(str, [], option(adt(strata.types.Value, [])))).
$system_attribute(Record, Name) := case(Record, [[Id, _, Version, CreatedBy, CreatedAt, UpdatedAt, _] => ( prim(strEq, [Name, lit(str("$id"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Ref', [Id])]) ; ( prim(strEq, [Name, lit(str("$version"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Int', [prim(iConv(u64, i64), [Version])])]) ; ( prim(strEq, [Name, lit(str("$created_at"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [case(CreatedAt, [[T] => con(strata.types.Value, [], 'Time', [T])])]) ; ( prim(strEq, [Name, lit(str("$updated_at"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [case(UpdatedAt, [[T] => con(strata.types.Value, [], 'Time', [T])])]) ; ( prim(strEq, [Name, lit(str("$created_by"))]) -> con(std.Option, [adt(strata.types.Value, [])], 'Some', [case(CreatedBy, [[] => con(strata.types.Value, [], 'Null', []), [P] => con(strata.types.Value, [], 'Str', [case(P, [[S] => S])])])]) ; con(std.Option, [adt(strata.types.Value, [])], 'None', []) ) ) ) ) )]).
note $system_attribute :: doc("rust crates/kernel/src/expr.rs:202-214 expr::system_attribute -- The system attribute of a record, `None` for any other name.").

