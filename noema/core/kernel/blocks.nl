module strata.kernel.blocks.

type $ValueType :: Str() | Int() | Bool() | Time().
derive $ValueType :: [eq, cmp].
note $ValueType :: doc("rust crates/kernel/src/blocks.rs:45 blocks::ValueType -- The type a template declares for a value it places (`template-value-type`).").
type $Analysis :: Analysis(problems: array(str), tokens: set(str), values: map(str, adt(strata.kernel.blocks.ValueType, []))).
derive $Analysis :: [eq].
note $Analysis :: doc("rust crates/kernel/src/blocks.rs:87 blocks::Analysis -- What [`analyse`] found in a body.").
type $Walk :: Walk(out: adt(strata.kernel.blocks.Analysis, []), nodes: int, over: bool).
note $Walk :: doc("rust crates/kernel/src/blocks.rs:125 blocks::Walk").
type $Rendered :: Rendered(blocks: adt(strata.types.Json, []), text: str).
derive $Rendered :: [eq].
note $Rendered :: doc("rust crates/kernel/src/blocks.rs:397 blocks::Rendered -- A body rendered for one reader.").
type $RenderError :: Invalid(array(str)) | MissingValue(str) | WrongType(name: str, declared: adt(strata.kernel.blocks.ValueType, [])) | UnresolvedToken(str).
derive $RenderError :: [eq].
note $RenderError :: doc("rust crates/kernel/src/blocks.rs:409 blocks::RenderError -- Why a body was not rendered.").
type $Cx :: Cx(values: map(str, adt(strata.types.Value, [])), token: arrow(str, [], option(str))).
note $Cx :: doc("rust crates/kernel/src/blocks.rs:481 blocks::Cx").

def $Cx.block :: arrow(adt(strata.kernel.blocks.Cx, []), [], arrow(adt(strata.types.Json, []), [], adt(strata.types.Result, [adt(strata.types.Json, []), adt(strata.kernel.blocks.RenderError, [])]))).
$Cx.block(Self, Node) := hole(adt(strata.types.Result, [adt(strata.types.Json, []), adt(strata.kernel.blocks.RenderError, [])]), "crates/kernel/src/blocks.rs:498").
note $Cx.block :: doc("rust crates/kernel/src/blocks.rs:498-517 blocks::Cx::block [rules: loop-as-recursion] [loops: L510 for carries rendered: ?; exits exhausted, ?]").

def $Cx.blocks :: arrow(adt(strata.kernel.blocks.Cx, []), [], arrow(array(adt(strata.types.Json, [])), [], adt(strata.types.Result, [array(adt(strata.types.Json, [])), adt(strata.kernel.blocks.RenderError, [])]))).
$Cx.blocks(Self, List) := hole(adt(strata.types.Result, [array(adt(strata.types.Json, [])), adt(strata.kernel.blocks.RenderError, [])]), "crates/kernel/src/blocks.rs:494").
note $Cx.blocks :: doc("rust crates/kernel/src/blocks.rs:494-496 blocks::Cx::blocks").

def $Cx.inline :: arrow(adt(strata.kernel.blocks.Cx, []), [], arrow(adt(strata.types.Json, []), [], adt(strata.types.Result, [adt(strata.types.Json, []), adt(strata.kernel.blocks.RenderError, [])]))).
$Cx.inline(Self, Node) := hole(adt(strata.types.Result, [adt(strata.types.Json, []), adt(strata.kernel.blocks.RenderError, [])]), "crates/kernel/src/blocks.rs:523").
note $Cx.inline :: doc("rust crates/kernel/src/blocks.rs:523-556 blocks::Cx::inline").

def $Cx.inlines :: arrow(adt(strata.kernel.blocks.Cx, []), [], arrow(array(adt(strata.types.Json, [])), [], adt(strata.types.Result, [array(adt(strata.types.Json, [])), adt(strata.kernel.blocks.RenderError, [])]))).
$Cx.inlines(Self, List) := hole(adt(strata.types.Result, [array(adt(strata.types.Json, [])), adt(strata.kernel.blocks.RenderError, [])]), "crates/kernel/src/blocks.rs:519").
note $Cx.inlines :: doc("rust crates/kernel/src/blocks.rs:519-521 blocks::Cx::inlines").

def $MAX_INLINE_DEPTH :: arrow(unit, [], int).
$MAX_INLINE_DEPTH(Unit) := lit(int(8)).
note $MAX_INLINE_DEPTH :: doc("rust crates/kernel/src/blocks.rs:37-37 blocks::MAX_INLINE_DEPTH [rules: const-as-unit-arrow, usize-as-int] -- The most inline elements inside inline elements, as the Markdown parser keeps them.").

def $MAX_NODES :: arrow(unit, [], int).
$MAX_NODES(Unit) := lit(int(5000)).
note $MAX_NODES :: doc("rust crates/kernel/src/blocks.rs:39-39 blocks::MAX_NODES [rules: const-as-unit-arrow, usize-as-int] -- The most nodes (blocks and inlines) one body holds.").

def $MAX_PROBLEMS :: arrow(unit, [], int).
$MAX_PROBLEMS(Unit) := lit(int(20)).
note $MAX_PROBLEMS :: doc("rust crates/kernel/src/blocks.rs:41-41 blocks::MAX_PROBLEMS [rules: const-as-unit-arrow, usize-as-int] -- The most problems [`analyse`] reports; a body with more is refused all the same.").

def $MAX_QUOTE_DEPTH :: arrow(unit, [], int).
$MAX_QUOTE_DEPTH(Unit) := lit(int(8)).
note $MAX_QUOTE_DEPTH :: doc("rust crates/kernel/src/blocks.rs:35-35 blocks::MAX_QUOTE_DEPTH [rules: const-as-unit-arrow, usize-as-int] -- The most quotes inside quotes, as the Markdown parser keeps them.").

def $RenderError.display.fmt :: arrow(adt(strata.kernel.blocks.RenderError, []), [], str).
$RenderError.display.fmt(Self_) := case(Self_, [[Ps] => prim(strAppend, [lit(str("the body is not blocks: ")), prim(arrFold(str, str), [Ps, lit(str("")), fn(_, Acc, str, [], arrow(str, [], str), fn(_, El, str, [], str, ( prim(strEq, [Acc, lit(str(""))]) -> El ; prim(strAppend, [Acc, prim(strAppend, [lit(str("; ")), El])]) )))])]), [Mv] => prim(strAppend, [lit(str("the value ")), prim(strAppend, [Mv, lit(str(" was not supplied"))])]), [WName, WDecl] => prim(strAppend, [lit(str("the value ")), prim(strAppend, [WName, prim(strAppend, [lit(str(" is not of its declared type ")), app(ref(strata.kernel.blocks.ValueType.as_str), WDecl)])])]), [Ut] => prim(strAppend, [lit(str("the token ")), prim(strAppend, [Ut, lit(str(" was not resolved"))])])]).
note $RenderError.display.fmt :: doc("rust crates/kernel/src/blocks.rs:421-434 blocks::RenderError::fmt [rules: display-as-str]").

def $ValueType.as_str :: arrow(adt(strata.kernel.blocks.ValueType, []), [], str).
$ValueType.as_str(Str()) := lit(str("str")).
$ValueType.as_str(Int()) := lit(str("int")).
$ValueType.as_str(Bool()) := lit(str("bool")).
$ValueType.as_str(Time()) := lit(str("time")).
note $ValueType.as_str :: doc("rust crates/kernel/src/blocks.rs:65-72 blocks::ValueType::as_str -- The type as a body writes it.").

def $ValueType.holds :: arrow(adt(strata.kernel.blocks.ValueType, []), [], arrow(adt(strata.types.Value, []), [], bool)).
$ValueType.holds(Str(), Value) := case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]).
$ValueType.holds(Int(), Value) := case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]).
$ValueType.holds(Bool(), Value) := case(Value, [[] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]).
$ValueType.holds(Time(), Value) := case(Value, [[] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false))]).
note $ValueType.holds :: doc("rust crates/kernel/src/blocks.rs:74-82 blocks::ValueType::holds").

def $ValueType.parse :: arrow(str, [], option(adt(strata.kernel.blocks.ValueType, []))).
$ValueType.parse(Text) := ( prim(strEq, [Text, lit(str("str"))]) -> con(std.Option, [adt(strata.kernel.blocks.ValueType, [])], 'Some', [con(strata.kernel.blocks.ValueType, [], 'Str', [])]) ; ( prim(strEq, [Text, lit(str("int"))]) -> con(std.Option, [adt(strata.kernel.blocks.ValueType, [])], 'Some', [con(strata.kernel.blocks.ValueType, [], 'Int', [])]) ; ( prim(strEq, [Text, lit(str("bool"))]) -> con(std.Option, [adt(strata.kernel.blocks.ValueType, [])], 'Some', [con(strata.kernel.blocks.ValueType, [], 'Bool', [])]) ; ( prim(strEq, [Text, lit(str("time"))]) -> con(std.Option, [adt(strata.kernel.blocks.ValueType, [])], 'Some', [con(strata.kernel.blocks.ValueType, [], 'Time', [])]) ; con(std.Option, [adt(strata.kernel.blocks.ValueType, [])], 'None', []) ) ) ) ).
note $ValueType.parse :: doc("rust crates/kernel/src/blocks.rs:54-62 blocks::ValueType::parse -- The type a body writes as `str`, `int`, `bool` or `time`.").

def $Walk.block :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(adt(strata.types.Json, []), [], arrow(str, [], arrow(int, [], adt(strata.kernel.blocks.Walk, []))))).
$Walk.block(Self, Node, At, QuoteDepth) := hole(adt(strata.kernel.blocks.Walk, []), "crates/kernel/src/blocks.rs:205").
note $Walk.block :: doc("rust crates/kernel/src/blocks.rs:205-273 blocks::Walk::block [rules: loop-as-recursion, mut-threading, usize-as-int] [loops: L242 for carries nothing; exits exhausted]").

def $Walk.blocks :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(array(adt(strata.types.Json, [])), [], arrow(str, [], arrow(int, [], adt(strata.kernel.blocks.Walk, []))))).
$Walk.blocks(Self, List, At, QuoteDepth) := case(prim(arrFold(adt(strata.types.Json, []), tuple(adt(strata.kernel.blocks.Walk, []), int)), [List, con(std.Tuple2, [adt(strata.kernel.blocks.Walk, []), int], 'Mk', [Self, lit(int(0))]), fn(_, Acc, tuple(adt(strata.kernel.blocks.Walk, []), int), [], arrow(adt(strata.types.Json, []), [], tuple(adt(strata.kernel.blocks.Walk, []), int)), fn(_, El, adt(strata.types.Json, []), [], tuple(adt(strata.kernel.blocks.Walk, []), int), case(Acc, [[W, I] => con(std.Tuple2, [adt(strata.kernel.blocks.Walk, []), int], 'Mk', [case(W, [[Out, N, Ov] => ( Ov -> W ; case(app(app(ref(strata.kernel.blocks.Walk.count), W), At), [[Cb, W2] => ( Cb -> app(app(app(app(ref(strata.kernel.blocks.Walk.block), W2), El), prim(strAppend, [At, prim(strAppend, [lit(str("[")), prim(strAppend, [prim(strOfInt, [I]), lit(str("]"))])])])), QuoteDepth) ; W2 ) ]) ) ]), prim(intAdd, [I, lit(int(1))])])])))]), [[Fw, Fi] => Fw]).
note $Walk.blocks :: doc("rust crates/kernel/src/blocks.rs:196-203 blocks::Walk::blocks [rules: loop-as-recursion, mut-threading, usize-as-int] [loops: L197 for carries nothing; exits exhausted, return]").

def $Walk.count :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(str, [], tuple(bool, adt(strata.kernel.blocks.Walk, [])))).
$Walk.count(Self, At) := case(Self, [[Out, N, Ov] => (NN is prim(intAdd, [N, lit(int(1))]), ( prim(intLt, [app(ref(strata.kernel.blocks.MAX_NODES), lit(unit)), NN]) -> ( Ov -> con(std.Tuple2, [bool, adt(strata.kernel.blocks.Walk, [])], 'Mk', [lit(bool(false)), con(strata.kernel.blocks.Walk, [], 'Walk', [Out, NN, Ov])]) ; con(std.Tuple2, [bool, adt(strata.kernel.blocks.Walk, [])], 'Mk', [lit(bool(false)), app(app(app(ref(strata.kernel.blocks.Walk.problem), con(strata.kernel.blocks.Walk, [], 'Walk', [Out, NN, lit(bool(true))])), At), prim(strAppend, [lit(str("the body holds more than ")), prim(strAppend, [prim(strOfInt, [app(ref(strata.kernel.blocks.MAX_NODES), lit(unit))]), lit(str(" nodes"))])]))]) ) ; con(std.Tuple2, [bool, adt(strata.kernel.blocks.Walk, [])], 'Mk', [lit(bool(true)), con(strata.kernel.blocks.Walk, [], 'Walk', [Out, NN, Ov])]) ))]).
note $Walk.count :: doc("rust crates/kernel/src/blocks.rs:139-149 blocks::Walk::count [rules: mut-threading] -- Count one node; false once the body holds more than [`MAX_NODES`].").

def $Walk.inline :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(adt(strata.types.Json, []), [], arrow(str, [], arrow(int, [], adt(strata.kernel.blocks.Walk, []))))).
$Walk.inline(Self, Node, At, Depth) := hole(adt(strata.kernel.blocks.Walk, []), "crates/kernel/src/blocks.rs:284").
note $Walk.inline :: doc("rust crates/kernel/src/blocks.rs:284-366 blocks::Walk::inline [rules: mut-threading, usize-as-int]").

def $Walk.inlines :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(array(adt(strata.types.Json, [])), [], arrow(str, [], arrow(int, [], adt(strata.kernel.blocks.Walk, []))))).
$Walk.inlines(Self, List, At, Depth) := case(prim(arrFold(adt(strata.types.Json, []), tuple(adt(strata.kernel.blocks.Walk, []), int)), [List, con(std.Tuple2, [adt(strata.kernel.blocks.Walk, []), int], 'Mk', [Self, lit(int(0))]), fn(_, Acc, tuple(adt(strata.kernel.blocks.Walk, []), int), [], arrow(adt(strata.types.Json, []), [], tuple(adt(strata.kernel.blocks.Walk, []), int)), fn(_, El, adt(strata.types.Json, []), [], tuple(adt(strata.kernel.blocks.Walk, []), int), case(Acc, [[W, I] => con(std.Tuple2, [adt(strata.kernel.blocks.Walk, []), int], 'Mk', [case(W, [[Out, N, Ov] => ( Ov -> W ; case(app(app(ref(strata.kernel.blocks.Walk.count), W), At), [[Cb, W2] => ( Cb -> app(app(app(app(ref(strata.kernel.blocks.Walk.inline), W2), El), prim(strAppend, [At, prim(strAppend, [lit(str("[")), prim(strAppend, [prim(strOfInt, [I]), lit(str("]"))])])])), Depth) ; W2 ) ]) ) ]), prim(intAdd, [I, lit(int(1))])])])))]), [[Fw, Fi] => Fw]).
note $Walk.inlines :: doc("rust crates/kernel/src/blocks.rs:275-282 blocks::Walk::inlines [rules: loop-as-recursion, mut-threading, usize-as-int] [loops: L276 for carries nothing; exits exhausted, return]").

def $Walk.list :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(map(str, adt(strata.types.Json, [])), [], arrow(str, [], arrow(str, [], tuple(option(array(adt(strata.types.Json, []))), adt(strata.kernel.blocks.Walk, [])))))).
$Walk.list(Self, Map, Key, At) := hole(tuple(option(array(adt(strata.types.Json, []))), adt(strata.kernel.blocks.Walk, [])), "crates/kernel/src/blocks.rs:177").
note $Walk.list :: doc("rust crates/kernel/src/blocks.rs:177-194 blocks::Walk::list [rules: mut-threading]").

def $Walk.only :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(map(str, adt(strata.types.Json, [])), [], arrow(array(str), [], arrow(str, [], adt(strata.kernel.blocks.Walk, []))))).
$Walk.only(Self, Map, Allowed, At) := hole(adt(strata.kernel.blocks.Walk, []), "crates/kernel/src/blocks.rs:152").
note $Walk.only :: doc("rust crates/kernel/src/blocks.rs:152-161 blocks::Walk::only [rules: loop-as-recursion, mut-threading] [loops: L153 for carries nothing; exits exhausted] -- The members of `map` outside `allowed` are refused.").

def $Walk.problem :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(str, [], arrow(str, [], adt(strata.kernel.blocks.Walk, [])))).
$Walk.problem(Self, At, Text) := case(Self, [[Out, N, Ov] => case(Out, [[P, Tk, Vl] => ( prim(intLt, [prim(arrLen(str), [P]), app(ref(strata.kernel.blocks.MAX_PROBLEMS), lit(unit))]) -> con(strata.kernel.blocks.Walk, [], 'Walk', [con(strata.kernel.blocks.Analysis, [], 'Analysis', [prim(arrPush(str), [P, prim(strAppend, [lit(str("at ")), prim(strAppend, [At, prim(strAppend, [lit(str(": ")), Text])])])]), Tk, Vl]), N, Ov]) ; Self ) ])]).
note $Walk.problem :: doc("rust crates/kernel/src/blocks.rs:132-136 blocks::Walk::problem [rules: into-string-as-str, mut-threading]").

def $Walk.string :: arrow(adt(strata.kernel.blocks.Walk, []), [], arrow(map(str, adt(strata.types.Json, [])), [], arrow(str, [], arrow(str, [], tuple(option(str), adt(strata.kernel.blocks.Walk, [])))))).
$Walk.string(Self, Map, Key, At) := hole(tuple(option(str), adt(strata.kernel.blocks.Walk, [])), "crates/kernel/src/blocks.rs:163").
note $Walk.string :: doc("rust crates/kernel/src/blocks.rs:163-175 blocks::Walk::string [rules: mut-threading]").

def $allowed_href :: arrow(str, [], bool).
$allowed_href(Href) := (Lower is app(ref(std.str.lower_ascii), Href), prim(boolAnd, [ prim(boolOr, [ prim(boolAnd, [app(app(ref(std.str.starts_with), Href), lit(str("/"))), prim(boolNot, [app(app(ref(std.str.starts_with), Href), lit(str("//")))])]), prim(boolOr, [app(app(ref(std.str.starts_with), Href), lit(str("#"))), prim(boolOr, [app(app(ref(std.str.starts_with), Lower), lit(str("https://"))), prim(boolOr, [app(app(ref(std.str.starts_with), Lower), lit(str("http://"))), app(app(ref(std.str.starts_with), Lower), lit(str("mailto:")))])])]) ]), prim(boolNot, [app(app(ref(std.str.any_chars), Href), fn(_, C, char, [], bool, ( app(ref(std.char.is_control), C) -> lit(bool(true)) ; app(ref(std.char.is_whitespace), C) )))]) ])).
note $allowed_href :: doc("rust crates/kernel/src/blocks.rs:107-115 blocks::allowed_href -- Whether a link target is one a body may carry (CMS-250): a web (`http`, `https`) or mail (`mailto`) address, a path of the site or a fragment, with no space or control character.").

def $allowed_media_path :: arrow(str, [], bool).
$allowed_media_path(Src) := prim(boolAnd, [app(app(ref(std.str.starts_with), Src), lit(str("/media/"))), prim(boolAnd, [prim(boolNot, [app(app(ref(std.str.contains), Src), lit(str("..")))]), app(app(ref(std.str.all_chars), Src), fn(_, C, char, [], bool, ( app(ref(std.char.is_ascii_alnum), C) -> lit(bool(true)) ; ( prim(intEq, [app(ref(std.char.code), C), lit(int(47))]) -> lit(bool(true)) ; ( prim(intEq, [app(ref(std.char.code), C), lit(int(45))]) -> lit(bool(true)) ; ( prim(intEq, [app(ref(std.char.code), C), lit(int(95))]) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), C), lit(int(46))]) ) ) ) ))) ])]).
note $allowed_media_path :: doc("rust crates/kernel/src/blocks.rs:117-123 blocks::allowed_media_path").

def $analyse :: arrow(str, [], adt(strata.kernel.blocks.Analysis, [])).
$analyse(Body) := hole(adt(strata.kernel.blocks.Analysis, []), "crates/kernel/src/blocks.rs:372").
note $analyse :: doc("rust crates/kernel/src/blocks.rs:372-393 blocks::analyse -- Check the body of a template: JSON text holding a list of blocks of the schema above. The tokens it places and the values it places with their types are reported whatever else is wrong with it.").

def $block_text :: arrow(adt(strata.types.Json, []), [], str).
$block_text(Block) := hole(str, "crates/kernel/src/blocks.rs:585").
note $block_text :: doc("rust crates/kernel/src/blocks.rs:585-657 blocks::block_text").

def $inline_text :: arrow(array(adt(strata.types.Json, [])), [], str).
$inline_text(List) := prim(arrFold(adt(strata.types.Json, []), str), [List, lit(str("")), fn(_, Acc1, str, [], arrow(adt(strata.types.Json, []), [], str), fn(_, Nd2, adt(strata.types.Json, []), [], str, prim(strAppend, [Acc1, (Own3 is case(case(case(Nd2, [[] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [Fs11] => app(app(app(ref(std.map.get, [str, adt(strata.types.Json, [])]), cmp(str)), Fs11), lit(str("text")))]), [[] => con(std.Option, [str], 'None', []), [Jv9] => case(Jv9, [[] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', []), [Sv10] => con(std.Option, [str], 'Some', [Sv10]), [_] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', [])])]), [[] => lit(str("")), [Go8] => Go8]), (Ch4 is case(case(Nd2, [[] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [Fs14] => app(app(app(ref(std.map.get, [str, adt(strata.types.Json, [])]), cmp(str)), Fs14), lit(str("children")))]), [[] => lit(str("")), [Cv12] => case(Cv12, [[] => lit(str("")), [_] => lit(str("")), [_] => lit(str("")), [_] => lit(str("")), [Cl13] => app(ref(strata.kernel.blocks.inline_text), Cl13), [_] => lit(str(""))])]), case(case(case(Nd2, [[] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [Fs17] => app(app(app(ref(std.map.get, [str, adt(strata.types.Json, [])]), cmp(str)), Fs17), lit(str("type")))]), [[] => con(std.Option, [str], 'None', []), [Jv15] => case(Jv15, [[] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', []), [Sv16] => con(std.Option, [str], 'Some', [Sv16]), [_] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', [])])]), [[] => Own3, [K7] => ( prim(strEq, [K7, lit(str("link"))]) -> (Href6 is case(case(case(Nd2, [[] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Json, [])], 'None', []), [Fs21] => app(app(app(ref(std.map.get, [str, adt(strata.types.Json, [])]), cmp(str)), Fs21), lit(str("href")))]), [[] => con(std.Option, [str], 'None', []), [Jv19] => case(Jv19, [[] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', []), [Sv20] => con(std.Option, [str], 'Some', [Sv20]), [_] => con(std.Option, [str], 'None', []), [_] => con(std.Option, [str], 'None', [])])]), [[] => lit(str("")), [Go18] => Go18]), ( prim(strEq, [Href6, Ch4]) -> Ch4 ; ( app(app(ref(std.str.starts_with), Href6), lit(str("#"))) -> Ch4 ; prim(strAppend, [prim(strAppend, [Ch4, lit(str(" ("))]), prim(strAppend, [Href6, lit(str(")"))])]) ) )) ; ( prim(boolOr, [prim(strEq, [K7, lit(str("em"))]), prim(strEq, [K7, lit(str("strong"))])]) -> Ch4 ; Own3 ) )])))])))]).
note $inline_text :: doc("rust crates/kernel/src/blocks.rs:559-583 blocks::inline_text").

def $is_name :: arrow(str, [], bool).
$is_name(Name) := ( prim(intLe, [prim(strByteLen, [Name]), lit(int(64))]) -> ( prim(intLt, [lit(int(0)), app(ref(std.str.char_len), Name)]) -> ( app(ref(std.char.is_ascii_lower), app(app(ref(std.str.char_at), Name), lit(int(0)))) -> app(app(ref(std.str.all_chars), Name), fn(_, Ch, char, [], bool, ( app(ref(std.char.is_ascii_lower), Ch) -> lit(bool(true)) ; ( app(ref(std.char.is_ascii_digit), Ch) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), Ch), lit(int(95))]) ) ))) ; lit(bool(false)) ) ; lit(bool(false)) ) ; lit(bool(false)) ).
note $is_name :: doc("rust crates/kernel/src/blocks.rs:98-103 blocks::is_name -- Whether `name` is the name of a token or of a value: lower-case letters, digits and underscores, beginning with a letter, at most 64 bytes (the pattern of a token name).").

def $render :: arrow(str, [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(arrow(str, [], option(str)), [], adt(strata.types.Result, [adt(strata.kernel.blocks.Rendered, []), adt(strata.kernel.blocks.RenderError, [])])))).
$render(Body, Values, Token) := hole(adt(strata.types.Result, [adt(strata.kernel.blocks.Rendered, []), adt(strata.kernel.blocks.RenderError, [])]), "crates/kernel/src/blocks.rs:444").
note $render :: doc("rust crates/kernel/src/blocks.rs:444-479 blocks::render [rules: fn-trait-as-arrow, loop-as-recursion] [loops: L453 for carries nothing; exits exhausted, return] -- Render a body for a reader: pure and deterministic. `values` are the values the sender supplies, each of the type the body declares; `token` gives the text of a token for the reader (its fallback when the expression yields none, CTK-011, which is the caller's to decide) or `None` for a token it cannot resolve. A time is written as RFC 3339 in UTC, an integer in decimal, a boolean as `true` or `false`.").

def $rfc3339 :: arrow(i64, [], str).
$rfc3339(Ms) := (Ms2 is prim(iToInt(i64), [Ms]), Secs is prim(intDiv, [Ms2, lit(int(1000))]), Days is prim(intDiv, [Secs, lit(int(86400))]), Rest is prim(intMod, [Secs, lit(int(86400))]), Z is prim(intAdd, [Days, lit(int(719468))]), Era is prim(intDiv, [Z, lit(int(146097))]), Doe is prim(intMod, [Z, lit(int(146097))]), Yoe is prim(intDiv, [prim(intSub, [prim(intAdd, [prim(intSub, [Doe, prim(intDiv, [Doe, lit(int(1460))])]), prim(intDiv, [Doe, lit(int(36524))])]), prim(intDiv, [Doe, lit(int(146096))])]), lit(int(365))]), Doy is prim(intSub, [Doe, prim(intSub, [prim(intAdd, [prim(intMul, [lit(int(365)), Yoe]), prim(intDiv, [Yoe, lit(int(4))])]), prim(intDiv, [Yoe, lit(int(100))])])]), Mp is prim(intDiv, [prim(intAdd, [prim(intMul, [lit(int(5)), Doy]), lit(int(2))]), lit(int(153))]), Da is prim(intAdd, [prim(intSub, [Doy, prim(intDiv, [prim(intAdd, [prim(intMul, [lit(int(153)), Mp]), lit(int(2))]), lit(int(5))])]), lit(int(1))]), Mo is ( prim(intLt, [Mp, lit(int(10))]) -> prim(intAdd, [Mp, lit(int(3))]) ; prim(intSub, [Mp, lit(int(9))]) ), Yr is prim(intAdd, [prim(intAdd, [Yoe, prim(intMul, [Era, lit(int(400))])]), ( prim(intLe, [Mo, lit(int(2))]) -> lit(int(1)) ; lit(int(0)) )]), Hh is prim(intDiv, [Rest, lit(int(3600))]), Mi is prim(intDiv, [prim(intMod, [Rest, lit(int(3600))]), lit(int(60))]), Ss is prim(intMod, [Rest, lit(int(60))]), NegYr is prim(intNeg, [Yr]), prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [( prim(intLt, [Yr, lit(int(0))]) -> prim(strAppend, [lit(str("-")), ( prim(intLt, [NegYr, lit(int(10))]) -> prim(strAppend, [lit(str("00")), prim(strOfInt, [NegYr])]) ; ( prim(intLt, [NegYr, lit(int(100))]) -> prim(strAppend, [lit(str("0")), prim(strOfInt, [NegYr])]) ; prim(strOfInt, [NegYr]) ) )]) ; ( prim(intLt, [Yr, lit(int(10))]) -> prim(strAppend, [lit(str("000")), prim(strOfInt, [Yr])]) ; ( prim(intLt, [Yr, lit(int(100))]) -> prim(strAppend, [lit(str("00")), prim(strOfInt, [Yr])]) ; ( prim(intLt, [Yr, lit(int(1000))]) -> prim(strAppend, [lit(str("0")), prim(strOfInt, [Yr])]) ; prim(strOfInt, [Yr]) ) ) ) ), lit(str("-"))]), ( prim(intLt, [Mo, lit(int(10))]) -> prim(strAppend, [lit(str("0")), prim(strOfInt, [Mo])]) ; prim(strOfInt, [Mo]) )]), lit(str("-"))]), ( prim(intLt, [Da, lit(int(10))]) -> prim(strAppend, [lit(str("0")), prim(strOfInt, [Da])]) ; prim(strOfInt, [Da]) )]), lit(str("T"))]), ( prim(intLt, [Hh, lit(int(10))]) -> prim(strAppend, [lit(str("0")), prim(strOfInt, [Hh])]) ; prim(strOfInt, [Hh]) )]), lit(str(":"))]), ( prim(intLt, [Mi, lit(int(10))]) -> prim(strAppend, [lit(str("0")), prim(strOfInt, [Mi])]) ; prim(strOfInt, [Mi]) )]), lit(str(":"))]), ( prim(intLt, [Ss, lit(int(10))]) -> prim(strAppend, [lit(str("0")), prim(strOfInt, [Ss])]) ; prim(strOfInt, [Ss]) )]), lit(str("Z"))])).
note $rfc3339 :: doc("rust crates/kernel/src/blocks.rs:660-685 blocks::rfc3339 -- A time in milliseconds since the epoch as RFC 3339 in UTC, to the second.").

def $text_node :: arrow(str, [], adt(strata.types.Json, [])).
$text_node(Text) := con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("type"))), con(strata.types.Json, [], 'JStr', [lit(str("text"))]))), lit(str("text"))), con(strata.types.Json, [], 'JStr', [Text]))]).
note $text_node :: doc("rust crates/kernel/src/blocks.rs:486-491 blocks::text_node").

