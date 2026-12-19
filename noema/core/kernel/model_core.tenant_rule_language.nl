module strata.kernel.model_core.tenant_rule_language.

type $Record :: Record(system_attribute: arrow(str, [], adt(strata.types.Value, [])), field: arrow(str, [], adt(strata.types.Result, [adt(strata.types.Value, []), str]))).
note $Record :: doc("rust crates/model-core/src/tenant_rule_language.rs:88 model_core::tenant_rule_language::Record -- A record an expression reads.").
type $Env :: Env(record: arrow(adt(strata.types.Scope, []), [], option(adt(strata.kernel.model_core.tenant_rule_language.Record, []))), follow: arrow(adt(strata.types.Scope, []), [], arrow(str, [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Result, [option(adt(strata.kernel.model_core.tenant_rule_language.Record, [])), adt(strata.types.EvalError, [])])))), ancestor_of: arrow(str, [], arrow(str, [], arrow(adt(strata.types.RecordId, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]))))), param: arrow(str, [], option(adt(strata.types.Value, []))), now: arrow(unit, [], i64), principal: arrow(unit, [], option(str)), has_role: arrow(str, [], bool)).
note $Env :: doc("rust crates/model-core/src/tenant_rule_language.rs:97 model_core::tenant_rule_language::Env -- Everything an expression may observe.").
type $TypeEnv :: TypeEnv(field_shape: arrow(option(str), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Shape, []), str]))), follow: arrow(str, [], adt(strata.types.Result, [unit, str])), ancestor_of: arrow(str, [], arrow(str, [], adt(strata.types.Result, [unit, str]))), has_param: arrow(str, [], bool), has_role: arrow(str, [], bool)).
note $TypeEnv :: doc("rust crates/model-core/src/tenant_rule_language.rs:132 model_core::tenant_rule_language::TypeEnv -- What an expression may refer to at its definition site.").
type $Token :: Ident(str) | Int(i64) | Str(str) | Sym(str).
derive $Token :: [eq].
note $Token :: doc("rust crates/model-core/src/tenant_rule_language.rs:150 model_core::tenant_rule_language::Token").
type $Parser :: Parser(tokens: array(adt(strata.kernel.model_core.tenant_rule_language.Token, [])), at: int).
note $Parser :: doc("rust crates/model-core/src/tenant_rule_language.rs:236 model_core::tenant_rule_language::Parser").

def $EvalError.display.fmt :: arrow(adt(strata.types.EvalError, []), [], str).
$EvalError.display.fmt(Self_) := hole(str, "crates/model-core/src/tenant_rule_language.rs:80").
note $EvalError.display.fmt :: doc("rust crates/model-core/src/tenant_rule_language.rs:80-82 model_core::tenant_rule_language::EvalError::fmt [rules: display-as-str]").

def $Expr.display.fmt :: arrow(adt(strata.types.Expr, []), [], str).
$Expr.display.fmt(Self_) := hole(str, "crates/model-core/src/tenant_rule_language.rs:655").
note $Expr.display.fmt :: doc("rust crates/model-core/src/tenant_rule_language.rs:655-702 model_core::tenant_rule_language::Expr::fmt [rules: display-as-str]").

def $MAX_TEXT_BYTES :: arrow(unit, [], int).
$MAX_TEXT_BYTES(Unit) := lit(int(4096)).
note $MAX_TEXT_BYTES :: doc("rust crates/model-core/src/tenant_rule_language.rs:941-941 model_core::tenant_rule_language::MAX_TEXT_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest string `concat` builds, in bytes of UTF-8.").

def $Parser.expect :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])))).
$Parser.expect(Self, Symbol) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:270").
note $Parser.expect :: doc("rust crates/model-core/src/tenant_rule_language.rs:270-276 model_core::tenant_rule_language::Parser::expect [rules: mut-threading]").

def $Parser.ident :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.ident(Self) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:278").
note $Parser.ident :: doc("rust crates/model-core/src/tenant_rule_language.rs:278-283 model_core::tenant_rule_language::Parser::ident [rules: mut-threading]").

def $Parser.int_arg :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [i64, str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.int_arg(Self) := hole(tuple(adt(strata.types.Result, [i64, str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:285").
note $Parser.int_arg :: doc("rust crates/model-core/src/tenant_rule_language.rs:285-293 model_core::tenant_rule_language::Parser::int_arg [rules: mut-threading]").

def $Parser.level_0 :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.level_0(Self) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:310").
note $Parser.level_0 :: doc("rust crates/model-core/src/tenant_rule_language.rs:310-320 model_core::tenant_rule_language::Parser::level_0 [rules: loop-as-recursion, mut-threading] [loops: L312 while carries items: ?; exits condition, ?] -- Precedence 1.").

def $Parser.level_1 :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.level_1(Self) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:323").
note $Parser.level_1 :: doc("rust crates/model-core/src/tenant_rule_language.rs:323-333 model_core::tenant_rule_language::Parser::level_1 [rules: loop-as-recursion, mut-threading] [loops: L325 while carries items: ?; exits condition, ?] -- Precedence 2.").

def $Parser.level_2 :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.level_2(Self) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:336").
note $Parser.level_2 :: doc("rust crates/model-core/src/tenant_rule_language.rs:336-341 model_core::tenant_rule_language::Parser::level_2 [rules: mut-threading] -- Precedence 3.").

def $Parser.level_3 :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.level_3(Self) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:344").
note $Parser.level_3 :: doc("rust crates/model-core/src/tenant_rule_language.rs:344-392 model_core::tenant_rule_language::Parser::level_3 [rules: mut-threading] -- Precedence 4.").

def $Parser.level_4 :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.level_4(Self) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:395").
note $Parser.level_4 :: doc("rust crates/model-core/src/tenant_rule_language.rs:395-416 model_core::tenant_rule_language::Parser::level_4 [rules: loop-as-recursion, mut-threading] [loops: L397 loop carries left: ?; exits ?, continue, return] -- Precedence 5.").

def $Parser.level_5 :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.level_5(Self) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:419").
note $Parser.level_5 :: doc("rust crates/model-core/src/tenant_rule_language.rs:419-432 model_core::tenant_rule_language::Parser::level_5 [rules: loop-as-recursion, mut-threading] [loops: L421 loop carries left: ?; exits ?, continue, return] -- Precedence 6.").

def $Parser.next :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(option(adt(strata.kernel.model_core.tenant_rule_language.Token, [])), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.next(Self) := hole(tuple(option(adt(strata.kernel.model_core.tenant_rule_language.Token, [])), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:246").
note $Parser.next :: doc("rust crates/model-core/src/tenant_rule_language.rs:246-250 model_core::tenant_rule_language::Parser::next [rules: mut-threading]").

def $Parser.peek :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], option(adt(strata.kernel.model_core.tenant_rule_language.Token, []))).
$Parser.peek(Self) := hole(option(adt(strata.kernel.model_core.tenant_rule_language.Token, [])), "crates/model-core/src/tenant_rule_language.rs:242").
note $Parser.peek :: doc("rust crates/model-core/src/tenant_rule_language.rs:242-244 model_core::tenant_rule_language::Parser::peek").

def $Parser.primary :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, []))).
$Parser.primary(Self) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:434").
note $Parser.primary :: doc("rust crates/model-core/src/tenant_rule_language.rs:434-576 model_core::tenant_rule_language::Parser::primary [rules: loop-as-recursion, mut-threading] [loops: L445 while carries items: ?; exits condition, ?, return]").

def $Parser.sym :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], arrow(str, [], tuple(bool, adt(strata.kernel.model_core.tenant_rule_language.Parser, [])))).
$Parser.sym(Self, Symbol) := hole(tuple(bool, adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:261").
note $Parser.sym :: doc("rust crates/model-core/src/tenant_rule_language.rs:261-268 model_core::tenant_rule_language::Parser::sym [rules: mut-threading]").

def $Parser.word :: arrow(adt(strata.kernel.model_core.tenant_rule_language.Parser, []), [], arrow(str, [], tuple(bool, adt(strata.kernel.model_core.tenant_rule_language.Parser, [])))).
$Parser.word(Self, Word) := hole(tuple(bool, adt(strata.kernel.model_core.tenant_rule_language.Parser, [])), "crates/model-core/src/tenant_rule_language.rs:252").
note $Parser.word :: doc("rust crates/model-core/src/tenant_rule_language.rs:252-259 model_core::tenant_rule_language::Parser::word [rules: mut-threading]").

def $SAFE_INT :: arrow(unit, [], i64).
$SAFE_INT(Unit) := lit(i64(9007199254740991)).
note $SAFE_INT :: doc("rust crates/model-core/src/tenant_rule_language.rs:921-921 model_core::tenant_rule_language::SAFE_INT [rules: const-as-unit-arrow] -- The largest magnitude of an integer of checked arithmetic, 2^53-1: what Rust and JavaScript both hold exactly.").

def $attribute :: arrow(option(adt(strata.kernel.model_core.tenant_rule_language.Record, [])), [], arrow(adt(strata.types.Scope, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])])))).
$attribute(Record, Scope, Name) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:723").
note $attribute :: doc("rust crates/model-core/src/tenant_rule_language.rs:723-737 model_core::tenant_rule_language::attribute [rules: dyn-trait-as-record] -- A field or system attribute of a record; null when there is no record.").

def $attribute_shape :: arrow(adt(strata.kernel.model_core.tenant_rule_language.TypeEnv, []), [], arrow(option(str), [], arrow(adt(strata.types.Scope, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Shape, []), str]))))).
$attribute_shape(Env, Through, Scope, Name) := hole(adt(strata.types.Result, [adt(strata.types.Shape, []), str]), "crates/model-core/src/tenant_rule_language.rs:1177").
note $attribute_shape :: doc("rust crates/model-core/src/tenant_rule_language.rs:1177-1187 model_core::tenant_rule_language::attribute_shape [rules: dyn-trait-as-record]").

def $check :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.model_core.tenant_rule_language.TypeEnv, []), [], adt(strata.types.Result, [adt(strata.types.Shape, []), str]))).
$check(Expr, Env) := hole(adt(strata.types.Result, [adt(strata.types.Shape, []), str]), "crates/model-core/src/tenant_rule_language.rs:1190").
note $check :: doc("rust crates/model-core/src/tenant_rule_language.rs:1190-1402 model_core::tenant_rule_language::check [rules: dyn-trait-as-record, loop-as-recursion] [loops: L1217 for carries nothing; exits exhausted, ? | L1223 for carries nothing; exits exhausted, ?] -- Checks an expression against its definition site and returns its shape.").

def $checked :: arrow(option(i64), [], adt(strata.types.Result, [i64, adt(strata.types.EvalError, [])])).
$checked(None()) := hole(adt(strata.types.Result, [i64, adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:936 None").
$checked(Some(F1)) := hole(adt(strata.types.Result, [i64, adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:935 Some").
note $checked :: doc("rust crates/model-core/src/tenant_rule_language.rs:933-938 model_core::tenant_rule_language::checked -- The result of checked arithmetic: an `i64` operation that did not overflow and lies within ±(2^53-1), or the error `integer-overflow`. Never wrapped or saturated.").

def $comparable :: arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.Value, []), [], adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]))).
$comparable(Left, Right) := hole(adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:764").
note $comparable :: doc("rust crates/model-core/src/tenant_rule_language.rs:764-776 model_core::tenant_rule_language::comparable -- Null when either side is null; an error when the two are of different kinds.").

def $emoji_char :: arrow(char, [], bool).
$emoji_char(C) := hole(bool, "crates/model-core/src/tenant_rule_language.rs:882").
note $emoji_char :: doc("rust crates/model-core/src/tenant_rule_language.rs:882-888 model_core::tenant_rule_language::emoji_char -- Whether a scalar has Emoji=Yes.").

def $emoji_modifier :: arrow(char, [], bool).
$emoji_modifier(C) := hole(bool, "crates/model-core/src/tenant_rule_language.rs:903").
note $emoji_modifier :: doc("rust crates/model-core/src/tenant_rule_language.rs:903-909 model_core::tenant_rule_language::emoji_modifier -- Whether a scalar has Emoji_Modifier=Yes (the skin tones).").

def $emoji_modifier_base :: arrow(char, [], bool).
$emoji_modifier_base(C) := hole(bool, "crates/model-core/src/tenant_rule_language.rs:912").
note $emoji_modifier_base :: doc("rust crates/model-core/src/tenant_rule_language.rs:912-918 model_core::tenant_rule_language::emoji_modifier_base -- Whether a scalar has Emoji_Modifier_Base=Yes.").

def $emoji_presentation :: arrow(char, [], bool).
$emoji_presentation(C) := hole(bool, "crates/model-core/src/tenant_rule_language.rs:891").
note $emoji_presentation :: doc("rust crates/model-core/src/tenant_rule_language.rs:891-900 model_core::tenant_rule_language::emoji_presentation -- Whether a scalar has Emoji_Presentation=Yes.").

def $ends_operand :: arrow(option(adt(strata.kernel.model_core.tenant_rule_language.Token, [])), [], bool).
$ends_operand(Token) := hole(bool, "crates/model-core/src/tenant_rule_language.rs:158").
note $ends_operand :: doc("rust crates/model-core/src/tenant_rule_language.rs:158-166 model_core::tenant_rule_language::ends_operand -- Whether a token ends an operand, so that a `-` after it is the binary operator rather than the sign of a literal.").

def $equality :: arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.Value, []), [], arrow(bool, [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])])))).
$equality(Left, Right, Equal) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:778").
note $equality :: doc("rust crates/model-core/src/tenant_rule_language.rs:778-787 model_core::tenant_rule_language::equality").

def $eval :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.model_core.tenant_rule_language.Env, []), [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]))).
$eval(Expr, Env) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:944").
note $eval :: doc("rust crates/model-core/src/tenant_rule_language.rs:944-1136 model_core::tenant_rule_language::eval [rules: dyn-trait-as-record] -- Evaluates an expression. Total and deterministic; a type error is an error, never a silent `false`.").

def $expect :: arrow(adt(strata.types.Shape, []), [], arrow(array(adt(strata.types.Shape, [])), [], arrow(str, [], adt(strata.types.Result, [unit, str])))).
$expect(Shape, Allowed, What) := hole(adt(strata.types.Result, [unit, str]), "crates/model-core/src/tenant_rule_language.rs:1143").
note $expect :: doc("rust crates/model-core/src/tenant_rule_language.rs:1143-1149 model_core::tenant_rule_language::expect").

def $graphemes :: arrow(str, [], i64).
$graphemes(S) := hole(i64, "crates/model-core/src/tenant_rule_language.rs:818").
note $graphemes :: doc("rust crates/model-core/src/tenant_rule_language.rs:818-821 model_core::tenant_rule_language::graphemes -- The number of extended grapheme clusters of a string (UAX #29): the characters a reader sees.").

def $holds :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.model_core.tenant_rule_language.Env, []), [], adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]))).
$holds(Expr, Env) := hole(adt(strata.types.Result, [bool, adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:1139").
note $holds :: doc("rust crates/model-core/src/tenant_rule_language.rs:1139-1141 model_core::tenant_rule_language::holds [rules: dyn-trait-as-record] -- Evaluates to a definite truth value: only `true` passes.").

def $is_emoji :: arrow(str, [], bool).
$is_emoji(S) := hole(bool, "crates/model-core/src/tenant_rule_language.rs:832").
note $is_emoji :: doc("rust crates/model-core/src/tenant_rule_language.rs:832-839 model_core::tenant_rule_language::is_emoji -- Whether a string is exactly one emoji grapheme (WG-5597).").

def $is_emoji_grapheme :: arrow(str, [], bool).
$is_emoji_grapheme(Grapheme) := hole(bool, "crates/model-core/src/tenant_rule_language.rs:844").
note $is_emoji_grapheme :: doc("rust crates/model-core/src/tenant_rule_language.rs:844-879 model_core::tenant_rule_language::is_emoji_grapheme -- Whether one grapheme is an emoji (WG-5597): a keycap, a flag, a subdivision tag sequence, or ZWJ-joined parts. A part is a base with an emoji presentation (Emoji_Presentation, or a text-default Emoji followed by VS16 or a skin tone modifier), and no other scalar.").

def $is_slug :: arrow(str, [], bool).
$is_slug(S) := hole(bool, "crates/model-core/src/tenant_rule_language.rs:807").
note $is_slug :: doc("rust crates/model-core/src/tenant_rule_language.rs:807-815 model_core::tenant_rule_language::is_slug -- Whether a string is a slug: `[a-z0-9]+(-[a-z0-9]+)*`.").

def $kind :: arrow(adt(strata.types.Value, []), [], str).
$kind(Null()) := hole(str, "crates/model-core/src/tenant_rule_language.rs:708 Null").
$kind(Bool(Value2)) := hole(str, "crates/model-core/src/tenant_rule_language.rs:709 Bool").
$kind(Int(Value2)) := hole(str, "crates/model-core/src/tenant_rule_language.rs:710 Int").
$kind(Str(Value2)) := hole(str, "crates/model-core/src/tenant_rule_language.rs:711 Str").
$kind(Time(Value2)) := hole(str, "crates/model-core/src/tenant_rule_language.rs:712 Time").
$kind(Ref(Value2)) := hole(str, "crates/model-core/src/tenant_rule_language.rs:713 Ref").
$kind(List(Value2)) := hole(str, "crates/model-core/src/tenant_rule_language.rs:714 List").
note $kind :: doc("rust crates/model-core/src/tenant_rule_language.rs:706-716 model_core::tenant_rule_language::kind -- The kind of a value, as evaluation errors name it.").

def $kleene :: arrow(array(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])])), [], arrow(bool, [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])])))).
$kleene(Values, Decisive, Op) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:740").
note $kleene :: doc("rust crates/model-core/src/tenant_rule_language.rs:740-761 model_core::tenant_rule_language::kleene [rules: iterator-as-array, loop-as-recursion] [loops: L746 for carries saw_null: bool; exits exhausted, ?, return] -- Kleene logic over operands evaluated left to right: `decisive` (false for and, true for or) ends the run.").

def $literal_text :: arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [str, str])).
$literal_text(Lit(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:826 Lit").
$literal_text(Var(Scope, Field)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Var").
$literal_text(Through(Scope, Reference, Field)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Through").
$literal_text(Param(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Param").
$literal_text(Now()) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Now").
$literal_text(Principal()) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Principal").
$literal_text(HasRole(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 HasRole").
$literal_text(Not(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Not").
$literal_text(And(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 And").
$literal_text(Or(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Or").
$literal_text(Cmp(Op, Left, Right)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Cmp").
$literal_text(In(Item, List)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 In").
$literal_text(IsNull(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 IsNull").
$literal_text(Len(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Len").
$literal_text(Lower(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Lower").
$literal_text(Contains(Haystack, Needle)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Contains").
$literal_text(StartsWith(Text, Prefix)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 StartsWith").
$literal_text(IsSlug(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 IsSlug").
$literal_text(Graphemes(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Graphemes").
$literal_text(IsEmoji(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 IsEmoji").
$literal_text(AncestorOf(X, Y, Object, Via)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 AncestorOf").
$literal_text(If(Condition, Then, Else)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 If").
$literal_text(Arith(Op, Left, Right)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Arith").
$literal_text(MsBetween(From, To)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 MsBetween").
$literal_text(Duration(Unit, Amount)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Duration").
$literal_text(Concat(Left, Right)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Concat").
$literal_text(Text(Value)) := hole(adt(strata.types.Result, [str, str]), "crates/model-core/src/tenant_rule_language.rs:827 Text").
note $literal_text :: doc("rust crates/model-core/src/tenant_rule_language.rs:824-829 model_core::tenant_rule_language::literal_text -- The text of a string literal operand of ancestor_of: the object type or the field it names (WG-5510). Any other operand is an error.").

def $order :: arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.Value, []), [], arrow(arrow(ordering, [], bool), [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])])))).
$order(Left, Right, Test) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:789").
note $order :: doc("rust crates/model-core/src/tenant_rule_language.rs:789-804 model_core::tenant_rule_language::order").

def $parse :: arrow(str, [], adt(strata.types.Result, [adt(strata.types.Expr, []), str])).
$parse(Source) := hole(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), "crates/model-core/src/tenant_rule_language.rs:580").
note $parse :: doc("rust crates/model-core/src/tenant_rule_language.rs:580-592 model_core::tenant_rule_language::parse -- Parses an expression from its authoring syntax.").

def $safe :: arrow(i64, [], adt(strata.types.Result, [i64, adt(strata.types.EvalError, [])])).
$safe(Value) := hole(adt(strata.types.Result, [i64, adt(strata.types.EvalError, [])]), "crates/model-core/src/tenant_rule_language.rs:924").
note $safe :: doc("rust crates/model-core/src/tenant_rule_language.rs:924-930 model_core::tenant_rule_language::safe -- An operand of checked arithmetic: within ±(2^53-1), or the error `integer-overflow`.").

def $scope_word :: arrow(adt(strata.types.Scope, []), [], str).
$scope_word(Record()) := hole(str, "crates/model-core/src/tenant_rule_language.rs:647 Record").
$scope_word(Old()) := hole(str, "crates/model-core/src/tenant_rule_language.rs:648 Old").
$scope_word(New()) := hole(str, "crates/model-core/src/tenant_rule_language.rs:649 New").
note $scope_word :: doc("rust crates/model-core/src/tenant_rule_language.rs:645-651 model_core::tenant_rule_language::scope_word").

def $shape_of_value :: arrow(adt(strata.types.Value, []), [], adt(strata.types.Shape, [])).
$shape_of_value(Null()) := hole(adt(strata.types.Shape, []), "crates/model-core/src/tenant_rule_language.rs:1153 Null").
$shape_of_value(Bool(Value2)) := hole(adt(strata.types.Shape, []), "crates/model-core/src/tenant_rule_language.rs:1154 Bool").
$shape_of_value(Int(Value2)) := hole(adt(strata.types.Shape, []), "crates/model-core/src/tenant_rule_language.rs:1155 Int").
$shape_of_value(Str(Value2)) := hole(adt(strata.types.Shape, []), "crates/model-core/src/tenant_rule_language.rs:1156 Str").
$shape_of_value(Time(Value2)) := hole(adt(strata.types.Shape, []), "crates/model-core/src/tenant_rule_language.rs:1157 Time").
$shape_of_value(Ref(Value2)) := hole(adt(strata.types.Shape, []), "crates/model-core/src/tenant_rule_language.rs:1158 Ref").
$shape_of_value(List(Value2)) := hole(adt(strata.types.Shape, []), "crates/model-core/src/tenant_rule_language.rs:1159 List").
note $shape_of_value :: doc("rust crates/model-core/src/tenant_rule_language.rs:1151-1161 model_core::tenant_rule_language::shape_of_value").

def $system_attribute_shape :: arrow(adt(strata.types.Scope, []), [], arrow(str, [], option(adt(strata.types.Shape, [])))).
$system_attribute_shape(Record(), Name) := hole(option(adt(strata.types.Shape, [])), "crates/model-core/src/tenant_rule_language.rs:1166 Record").
$system_attribute_shape(Old(), Name) := hole(option(adt(strata.types.Shape, [])), "crates/model-core/src/tenant_rule_language.rs:1166 Old").
$system_attribute_shape(New(), Name) := hole(option(adt(strata.types.Shape, [])), "crates/model-core/src/tenant_rule_language.rs:1166 New").
note $system_attribute_shape :: doc("rust crates/model-core/src/tenant_rule_language.rs:1164-1175 model_core::tenant_rule_language::system_attribute_shape -- The shape of a system attribute the scope declares, `None` for any other name.").

def $tokenize :: arrow(str, [], adt(strata.types.Result, [array(adt(strata.kernel.model_core.tenant_rule_language.Token, [])), str])).
$tokenize(Source) := hole(adt(strata.types.Result, [array(adt(strata.kernel.model_core.tenant_rule_language.Token, [])), str]), "crates/model-core/src/tenant_rule_language.rs:168").
note $tokenize :: doc("rust crates/model-core/src/tenant_rule_language.rs:168-234 model_core::tenant_rule_language::tokenize [rules: loop-as-recursion] [loops: L175 while carries i: ?, tokens: array(adt(strata.kernel.model_core.tenant_rule_language.Token, [])); exits condition, ?, return | L181 while (nested 1) carries i: ?; exits condition | L194 while (nested 1) carries i: ?; exits condition | L205 loop (nested 1) carries i: ?, text: str; exits break, return]").

def $type_error :: arrow(str, [], arrow(adt(strata.types.Value, []), [], adt(strata.types.EvalError, []))).
$type_error(Op, Value) := hole(adt(strata.types.EvalError, []), "crates/model-core/src/tenant_rule_language.rs:718").
note $type_error :: doc("rust crates/model-core/src/tenant_rule_language.rs:718-720 model_core::tenant_rule_language::type_error").

def $write_joined :: arrow(array(adt(strata.types.Expr, [])), [], arrow(str, [], arrow(str, [], arrow(str, [], str)))).
$write_joined(Items, Word, Identity, F) := hole(str, "crates/model-core/src/tenant_rule_language.rs:626").
note $write_joined :: doc("rust crates/model-core/src/tenant_rule_language.rs:626-643 model_core::tenant_rule_language::write_joined [rules: formatter-as-str, loop-as-recursion, mut-threading] [loops: L636 for carries nothing; exits exhausted, ?]").

def $write_value :: arrow(adt(strata.types.Value, []), [], arrow(str, [], str)).
$write_value(Null(), F) := hole(str, "crates/model-core/src/tenant_rule_language.rs:596 Null").
$write_value(Bool(Value2), F) := hole(str, "crates/model-core/src/tenant_rule_language.rs:597 Bool").
$write_value(Int(Value2), F) := hole(str, "crates/model-core/src/tenant_rule_language.rs:598 Int").
$write_value(Str(Value2), F) := hole(str, "crates/model-core/src/tenant_rule_language.rs:599 Str").
$write_value(Time(Value2), F) := hole(str, "crates/model-core/src/tenant_rule_language.rs:611 Time").
$write_value(Ref(Value2), F) := hole(str, "crates/model-core/src/tenant_rule_language.rs:612 Ref").
$write_value(List(Value2), F) := hole(str, "crates/model-core/src/tenant_rule_language.rs:613 List").
note $write_value :: doc("rust crates/model-core/src/tenant_rule_language.rs:594-624 model_core::tenant_rule_language::write_value [rules: formatter-as-str, loop-as-recursion, mut-threading] [loops: L601 for carries nothing; exits exhausted, ? | L615 for carries nothing; exits exhausted, ?]").

