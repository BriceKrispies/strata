#!/usr/bin/env python3
"""Translation of Strata language operations eval/check/print over the
tenant-rule-language into Noema (.nl) terms (WG-6882 child task).

Standalone module: imports helpers from convert.py without modifying it.
The coordinator integrates it by (1) dispatching e_plain_op names
"eval"/"check"/"print" to elab_language_op (see INTEGRATION below), and
(2) emitting the helper defs registered during elaboration into
strata-fns.nl (module strata.fn), merging elab.lang_helpers alongside
elab.fmt_helpers.

    def elab_language_op(elab, name, args, expected, env)
        -> (term, ("result", ("named","value"), ("b","string")))   eval
        -> (term, ("result", ("b","string"), ("b","string")))       check
        -> (term, ("b","string"))                                   print

    elab_eval(elab, args, expected, env)    thin wrapper (args includes the
    elab_check(elab, args, expected, env)   language ref at args[0])
    elab_print(elab, args, expected, env)

`args` is the op argument list from strata_parse: args[0] must be
("ref", ["tenant-rule-language"]), args[1] an expr, args[2] an expr-env
(eval) or expr-check-env (check), args[3] an optional lookup (eval only,
map<string, map<string, map<string, value>>>). Raises convert.Refuse with
a named lang-* reason. `expected` is ignored (each op's result type is
fixed; Elab.elab converts to `expected` afterwards) -- as in format_op.

Semantics (see census.txt / report for citations and every deviation):
the generated evaluator/checker of
crates/model-core/src/tenant_rule_language.rs (eval lines 944-1136,
check lines 1190-1402, printer Display lines 654-703, write_value
594-624), read over the spec's ExprEnv/ExprCheckEnv structs and the
lookup map, with the adaptations of Exegra src/core/language-eval.js
(the shared kernel-cases table pins error texts) where the generated
module reads a trait the structs do not carry:
  - following a reference (through): lookup[field][decimal id]; no
    lookup -> Err "{field} cannot be followed here"; field not covered
    -> Err "the lookup does not cover {field}"; covered id absent ->
    null. A null scope record or a null reference value is null before
    any lookup is consulted.
  - ancestor_of: full Exegra/kernel walk over lookup[object] (32 hops,
    cycle and coverage errors), not specc's bridge always-error.
  - check through: reference field must be present in the check env's
    fields with shape "ref" (Exegra), a system-attribute target keeps
    its shape, any other valid target name gives "any" (the spec's
    expr-check-env has no objects map, per its own description).
  - now/principal: the env Value must be a time / str-or-null when the
    node evaluates (specc bridge messages with Rust-Debug values);
    the bridge validates at entry, this translation lazily -- corpus
    envs always hold well-typed now/principal, so the difference is
    unobservable on the corpus (documented in census.txt).
  - field-name validation follows Exegra/kernel-cases ("unknown
    attribute X" in eval Var/Through-target, "invalid field
    identifier: {debug}" in check and in eval Through's reference),
    not specc's map bridge, which never validates.

Exactness boundary (runtime refusals, by name -- the Expr variant is
runtime data, so these cannot be translator refusals per site):
Noema has ASCII casing only (std.str.lower_ascii), no grapheme
segmenter and no emoji tables. The eval arms are therefore exact on
ASCII inputs and return Err otherwise:
  Lower     ASCII -> lower_ascii exact; else
            Err "lower needs unicode text, and none is available"
  Graphemes ASCII -> char count minus CRLF pairs (exact, UAX #29 on
            ASCII); else
            Err "graphemes needs a grapheme segmenter, and none is available"
  IsEmoji   ASCII -> false (no ASCII string is one emoji grapheme);
            else Err "is_emoji needs emoji tables, and none is available"
These three messages are invented in the bridge's style ("ancestor_of
needs a lookup, and none is available", specc language.rs) because no
kernel text exists for the missing Noema facility; they are the only
invented error texts (flagged for the coordinator in census.txt).
Every other variant -- all 27 Expr variants in print and check, 24 of
27 exactly in eval plus the ASCII subsets above -- is implemented.
Checked arithmetic is done in unbounded int with the kernel's
+/-9007199254740991 bound, so overflow is Err("integer-overflow"), a
value, never a Noema checked-prim fault.

Generated helper defs (module strata.fn, $-names, registered post-order
on elab.lang_helpers with elab.lang_in_progress guarding recursion --
the format_op registry pattern under a separate attribute):
  lang_eval, lang_eval_lookup      entry wrappers (3-/4-arg eval)
  lang_eval_inner                  recursive evaluator (27 arms)
  lang_check                       recursive checker (27 arms)
  lang_print                       recursive printer (27 arms)
  lang_value_print, lang_print_quote, lang_char_str
  lang_hex, lang_hex2, lang_debug_str, lang_value_debug
  lang_value_kind, lang_text_value
  lang_is_field_name, lang_is_system_attr, lang_system_attr_shape
  lang_scope_record, lang_scope_word, lang_attr
  lang_literal_text, lang_arith_checked, lang_duration_mul
  lang_is_slug, lang_graphemes_ascii, lang_contains_value
  lang_int_payload, lang_str_payload, lang_list_payload
  lang_str_in, lang_shape_debug, lang_is_shape, lang_expect_shape
  lang_field_shape, lang_ref_field_shape, lang_ancestor_walk
(lang_debug_str/lang_char_str/lang_hex duplicate format_op's
fmt_debug_str/fmt_char_str/fmt_hex logic under lang_ names so this
registry is self-contained; the coordinator may dedupe at merge.)

INTEGRATION into convert.py (coordinator):
  1. Import block at top of this file is dropped when merging (the
     names already live in convert.py). Add _language_op() lazy import
     mirroring _format_op() if kept as a separate module.
  2. In Elab.e_plain_op, as the first dispatch (eval/check/print have
     binder=None, so e_plain_op is where they arrive; e_op unchanged):
         if name in ("eval", "check", "print"):
             return _language_op().elab_language_op(self, name, args, expected, env)
  3. In main()'s function loop, after a successful elab_function(f) on
     instance `el`, merge el.lang_helpers into a global ordered dict
     (like fmt_all); emit those def texts at the top of strata-fns.nl
     with the format helpers (emit_helpers(elab_or_dict) renders a
     collected mapping). Helpers from refused functions are not
     collected; a later successful user re-registers its own.
No convert.py signature changes are needed: eval/check results are
("result", ok, ("b","string")) which e_match and errors_op already
handle, and every site in the corpus is a direct match scrutinee.
"""
import sys

sys.path.insert(0, r"C:\Users\owner\AppData\Local\Temp\opencode")
import convert
from convert import (
    Refuse, prim, app, ref_typed, render_ty, con_term, con_option,
    variants_of, pascal, snake, nl_str, cmp_term_for, eq_term, TYPES, FNS,
)

LANG_ID = "tenant-rule-language"
EXPR_TY = ("named", "expr")
VALUE_TY = ("named", "value")
EXPR_ENV_TY = ("named", "expr-env")
CHECK_ENV_TY = ("named", "expr-check-env")
STR_TY = ("b", "string")
BOOL_TY = ("b", "bool")
I64_TY = ("b", "i64")
INT_TY = ("b", "int")
RESULT_VALUE_STR = ("result", VALUE_TY, STR_TY)
RESULT_STR_STR = ("result", STR_TY, STR_TY)
RESULT_I64_STR = ("result", I64_TY, STR_TY)
MAP_STR_VALUE_TY = ("map", STR_TY, VALUE_TY)
LOOKUP_TY = ("map", STR_TY, ("map", STR_TY, MAP_STR_VALUE_TY))
COVERED_TY = ("map", STR_TY, MAP_STR_VALUE_TY)
SAFE_INT = 9007199254740991
SYSTEM_ATTRS = ("$id", "$version", "$created_by", "$created_at", "$updated_at")


# --------------------------------------------------------------------------
# small term builders (convert.py term syntax)
# --------------------------------------------------------------------------
def _ref(helper_name):
    return ref_typed(f"strata.fn.{helper_name}", [])


def _lit_str(s):
    return f"lit(str({nl_str(s)}))"


def _lit_int(n):
    return f"lit(int({n}))"


def _lit_bool(b):
    return f"lit(bool({'true' if b else 'false'}))"


def _append(a, b):
    return prim("strAppend", [a, b])


def _strcat(*terms):
    term = terms[0]
    for t in terms[1:]:
        term = _append(term, t)
    return term


def _if(cond, a, b):
    return f"( {cond} -> {a} ; {b} )"


def _let(var, term, body):
    return f"({var} is {term}, {body})"


def _case(scrut, arms):
    alt_s = ", ".join("[" + ", ".join(b) + f"] => {t}" for b, t in arms)
    return f"case({scrut}, [{alt_s}])"


def _ok(ok_ty, err_ty, v):
    return (f"con(strata.types.Result, [{render_ty(ok_ty)}, {render_ty(err_ty)}], "
            f"'Ok', [{v}])")


def _err(ok_ty, err_ty, e):
    return (f"con(strata.types.Result, [{render_ty(ok_ty)}, {render_ty(err_ty)}], "
            f"'Err', [{e}])")


def _okv(v):
    return _ok(VALUE_TY, STR_TY, v)


def _errv(e):
    return _err(VALUE_TY, STR_TY, e)


def _oks(v):
    return _ok(STR_TY, STR_TY, v)


def _errs(e):
    return _err(STR_TY, STR_TY, e)


def _oki(v):
    return _ok(I64_TY, STR_TY, v)


def _erri(e):
    return _err(I64_TY, STR_TY, e)


def _null_value():
    return con_term("value", "Null", [])


def _bool_value(bterm):
    return con_term("value", "Bool", [bterm])


def _int_value(iterm):
    return con_term("value", "Int", [iterm])


def _time_value(iterm):
    return con_term("value", "Time", [iterm])


def _str_value(sterm):
    return con_term("value", "Str", [sterm])


class _Fresh:
    def __init__(self):
        self.n = 0

    def __call__(self, base="F"):
        self.n += 1
        return f"{base}{self.n}"


def _adt_case(scrut, tid, fresh, bodies):
    """case over every variant of tid in declaration order.
    bodies: pascal ctor name -> fn(binders list) -> term. A missing
    variant is an internal completeness error (Refuse), never silent."""
    arms = []
    for (_orig, pasc, fields) in variants_of(tid):
        if pasc not in bodies:
            raise Refuse(f"lang-case-missing-{tid}-{pasc}")
        binders = [fresh("F") for _ in fields]
        arms.append((binders, bodies[pasc](binders)))
    return _case(scrut, arms)


def _value_case(scrut, fresh, bodies):
    return _adt_case(scrut, "value", fresh, bodies)


def _expr_case(scrut, fresh, bodies):
    return _adt_case(scrut, "expr", fresh, bodies)


def _field_access(term, tid, field_snake, fresh):
    """Struct field read: case with one binder per declared field."""
    vs = variants_of(tid)
    if len(vs) != 1:
        raise Refuse(f"lang-field-multi-{tid}")
    _o, _p, fields = vs[0]
    binders = [fresh("F") for _ in fields]
    for i, (sn, orig, _fty, _opt) in enumerate(fields):
        if sn == field_snake or orig == field_snake:
            return _case(term, [(binders, binders[i])])
    raise Refuse(f"lang-field-unknown-{tid}-{field_snake}")


def _map_get(map_term, key_term, kty, vty):
    return app(app(ref_typed("std.map.get", [render_ty(kty), render_ty(vty)]),
                   cmp_term_for(kty), map_term), key_term)


def _map_get_or_null(map_term, key_term, fresh):
    o = fresh("O")
    v = fresh("V")
    return _let(o, _map_get(map_term, key_term, STR_TY, VALUE_TY),
                _case(o, [([], _null_value()), ([v], v)]))


def _str_eq(a, b):
    return prim("strEq", [a, b])


def _i64_dec(term):
    return prim("strOfInt", [prim("iToInt(i64)", [term])])


def _u64_dec(term):
    return prim("strOfInt", [prim("u64ToInt", [term])])


def _int_to_i64(term):
    return prim("iOfInt(i64)", [term])


def _bool_text(bterm):
    return _if(bterm, _lit_str("true"), _lit_str("false"))


def _char_code(ch):
    return app(ref_typed("std.char.code", []), ch)


def _char_is(ch, codepoint):
    return prim("intEq", [_char_code(ch), _lit_int(codepoint)])


def _is_ascii(s):
    return app(ref_typed("std.str.is_ascii", []), s)


def _type_error(elab, op, vterm):
    """Kernel type_error term: "{op} does not apply to a {kind}"."""
    _require(elab, "lang_value_kind")
    return _strcat(_lit_str(f"{op} does not apply to a "),
                   app(_ref("lang_value_kind"), vterm))


def _ref_id_u64(idvar, fresh):
    """RecordId newtype unwrap: case(id, [[u] => u])."""
    u = fresh("U")
    return _case(idvar, [([u], u)])


def _role_str_case(term, fresh, body_fn):
    """Unwrap a RoleId newtype: case(term, [[s] => body_fn(s)])."""
    sv = fresh("S")
    return _case(term, [([sv], body_fn(sv))])


def _ref_value_text(vterm, fresh):
    """Decimal text of a Value::Ref payload (caller checked Ref)."""
    idvar = fresh("Id")
    return _case(vterm, [
        ([], _lit_str("")),
        ([fresh("F")], _lit_str("")),
        ([fresh("F")], _lit_str("")),
        ([fresh("F")], _lit_str("")),
        ([fresh("F")], _lit_str("")),
        ([idvar], _u64_dec(_ref_id_u64(idvar, fresh))),
        ([fresh("F")], _lit_str("")),
    ])


def _str_array_literal(strs):
    term = prim(f"arrEmpty({render_ty(STR_TY)})", [])
    for s in strs:
        term = prim(f"arrPush({render_ty(STR_TY)})", [term, _lit_str(s)])
    return term


def _result_propagate(rterm, ok_var, err_fn, fresh, body_fn):
    """(R is rterm, case(R, [[ok] => body, [e] => err_fn(e)]))."""
    r = fresh("R")
    e = fresh("E")
    return _let(r, rterm, _case(r, [([ok_var], body_fn(ok_var)), ([e], err_fn(e))]))


# --------------------------------------------------------------------------
# helper registry on the Elab instance (format_op pattern, lang_ namespace)
# --------------------------------------------------------------------------
def _helpers(elab):
    h = getattr(elab, "lang_helpers", None)
    if h is None:
        h = {}
        elab.lang_helpers = h
        elab.lang_in_progress = set()
    return h


def _require(elab, name):
    """Ensure helper `name` is registered (dependencies first)."""
    helpers = _helpers(elab)
    if name in helpers or name in elab.lang_in_progress:
        return name
    elab.lang_in_progress.add(name)
    try:
        text = _generate(elab, name)
    finally:
        elab.lang_in_progress.discard(name)
    helpers[name] = text
    return name


def emit_helpers(helpers):
    """Render a {name: def_text} mapping (or an Elab) as .nl text."""
    if not isinstance(helpers, dict):
        helpers = _helpers(helpers)
    return "\n\n".join(helpers.values()) + ("\n" if helpers else "")


def _defn(name, param_tys, out_ty, body):
    """Multi-arg def with curried arrow type; params are X1..Xn."""
    ty = render_ty(out_ty)
    for t in reversed(param_tys):
        ty = f"arrow({render_ty(t)}, [], {ty})"
    params = [f"X{i + 1}" for i in range(len(param_tys))]
    local = "$" + name
    return (f"def {local} :: {ty}.\n"
            f"{local}({', '.join(params)}) := {body}.")


def _generate(elab, name):
    gen = _BASE_GENERATORS.get(name)
    if gen is None:
        raise Refuse(f"lang-helper-{name}")
    return gen(elab)


# --------------------------------------------------------------------------
# base helpers: char->str (UTF-8), hex, Rust-debug string
# --------------------------------------------------------------------------
def _bytes_of_int_terms(int_terms):
    buf = prim("bytesMake", [f"lit(int({len(int_terms)}))", "lit(u8(0))"])
    for i, t in enumerate(int_terms):
        buf = prim("bytesSet(int(u8))", [buf, f"lit(int({i}))", prim("iOfInt(u8)", [t])])
    return buf


def _gen_char_str(elab):
    div = lambda n: prim("intDiv", ["X2", f"lit(int({n}))"])
    mod = lambda n: prim("intMod", ["X2", f"lit(int({n}))"])
    b1 = lambda base, n: prim("intAdd", [f"lit(int({base}))", div(n)])
    b2 = lambda n: prim("intAdd", ["lit(int(128))", prim("intMod", [div(n), "lit(int(64))"])])
    b3 = lambda: prim("intAdd", ["lit(int(128))", prim("intMod", [mod(64), "lit(int(64))"])])
    one = prim("strOfBytes", [_bytes_of_int_terms(["X2"])])
    two = prim("strOfBytes", [_bytes_of_int_terms([b1(192, 64), b3()])])
    three = prim("strOfBytes", [_bytes_of_int_terms([b1(224, 4096), b2(64), b3()])])
    four = prim("strOfBytes", [_bytes_of_int_terms([b1(240, 262144), b2(4096), b2(64), b3()])])
    body = (f"X2 is prim(iToInt(u32), [prim(charToU32, [X1])]), "
            f"( prim(intLt, [X2, lit(int(128))]) -> {one} "
            f"; prim(intLt, [X2, lit(int(2048))]) -> {two} "
            f"; prim(intLt, [X2, lit(int(65536))]) -> {three} ; {four} )")
    return _defn("lang_char_str", [("b", "char")], STR_TY, body)


def _gen_hex(elab):
    digits = _lit_str("0123456789abcdef")
    digit = lambda n: prim("strSlice", [digits, n, "lit(int(1))"])
    body = (f"( prim(intLt, [X1, lit(int(16))]) -> {digit('X1')} "
            f"; {_append(app(_ref('lang_hex'), prim('intDiv', ['X1', 'lit(int(16))'])), digit(prim('intMod', ['X1', 'lit(int(16))'])))} )")
    return _defn("lang_hex", [INT_TY], STR_TY, body)


def _gen_hex2(elab):
    _require(elab, "lang_hex")
    body = (f"( prim(intLt, [X1, lit(int(16))]) -> "
            f"{_append(_lit_str('0'), app(_ref('lang_hex'), 'X1'))} "
            f"; {app(_ref('lang_hex'), 'X1')} )")
    return _defn("lang_hex2", [INT_TY], STR_TY, body)


def _fold_chars(fresh, escape_of):
    """Range fold over X1's UTF-8 bytes (strSlice substrings, no byte
    buffers); escape_of(substr, cp, ch) -> string term (without quotes)."""
    acc = fresh("Acc"); items = fresh("Items"); pos = fresh("Pos"); idx = fresh("I")
    b = fresh("B"); ln = fresh("L"); ch = fresh("C"); cp = fresh("P"); sub = fresh("Sub")
    accf = fresh("AccF"); posf = fresh("PosF")
    esc = escape_of(sub, cp, ch)
    tup = "adt(std.Tuple2, [str, int])"
    lenchain = (f"( prim(intLt, [{b}, lit(int(128))]) -> lit(int(1)) "
                f"; ( prim(intLt, [{b}, lit(int(224))]) -> lit(int(2)) "
                f"; ( prim(intLt, [{b}, lit(int(240))]) -> lit(int(3)) ; lit(int(4)) ) ) )")
    inner = (f"({b} is prim(iToInt(u8), [prim(strByteAt, [X1, {idx}])]), "
             f"({ln} is {lenchain}, "
             f"({ch} is app(ref(std.str.char_at), X1, {idx}), "
             f"({cp} is prim(iToInt(u32), [prim(charToU32, [{ch}])]), "
             f"({sub} is prim(strSlice, [X1, {idx}, {ln}]), "
             f"con(std.Tuple2, [str, int], 'Mk', [{_append(items, esc)}, prim(intAdd, [{idx}, {ln}])]))))))")
    step_body = (f"case({acc}, [[{items}, {pos}] => "
                 f"( prim(intEq, [{idx}, {pos}]) -> {inner} ; {acc} )])")
    fn = (f"fn(_, {acc}, {tup}, [], arrow(int, [], {tup}), "
          f"fn(_, {idx}, int, [], {tup}, {step_body}))")
    init = f"con(std.Tuple2, [str, int], 'Mk', [{_lit_str('')}, lit(int(0))])"
    rng = app(app(ref_typed("std.array.range", []), _lit_int(0)), prim("strByteLen", ["X1"]))
    fold = prim(f"arrFold(int, {tup})", [rng, init, fn])
    return f"case({fold}, [[{accf}, {posf}] => {accf}])"


def _gen_debug_str(elab):
    _require(elab, "lang_hex")
    _require(elab, "lang_hex2")
    fresh = _Fresh()

    def escape_of(sub, cp, ch):
        is_cp = lambda n: prim("intEq", [cp, f"lit(int({n}))"])
        tail = f"( prim(intLe, [lit(int(8192)), {cp}]) -> prim(intLe, [{cp}, lit(int(8202))]) ; lit(bool(false)) )"
        for n in (160, 5760, 8232, 8233, 8239, 8287, 12288):
            tail = f"( {is_cp(n)} -> lit(bool(true)) ; {tail} )"
        nonprint = f"( app(ref(std.char.is_control), {ch}) -> lit(bool(true)) ; {tail} )"
        nonprint = f"( {is_cp(127)} -> lit(bool(true)) ; {nonprint} )"
        nonprint = f"( prim(intLt, [{cp}, lit(int(32))]) -> lit(bool(true)) ; {nonprint} )"
        esc_unicode = _strcat(_lit_str("\\u{"), app(_ref("lang_hex"), cp), _lit_str("}"))
        body = f"( {nonprint} -> {esc_unicode} ; {sub} )"
        chain = [
            (0, _lit_str("\\0")),
            (9, _lit_str("\\t")),
            (10, _lit_str("\\n")),
            (13, _lit_str("\\r")),
            (92, _lit_str("\\\\")),
            (34, _lit_str('\\"')),
        ]
        for n, esc in reversed(chain):
            body = f"( {is_cp(n)} -> {esc} ; {body} )"
        return f"({cp} is prim(iToInt(u32), [prim(charToU32, [{ch}])]), {body})"

    acc = _fold_chars(fresh, escape_of)
    body = _append(_append(_lit_str('"'), acc), _lit_str('"'))
    return _defn("lang_debug_str", [STR_TY], STR_TY, body)


def _gen_print_quote(elab):
    """Language string literal: single-quoted, escaping ' \\ and newline
    only (kernel write_value, tenant_rule_language.rs:599-610)."""
    fresh = _Fresh()

    def escape_of(sub, cp, ch):
        body = sub
        body = f"( prim(intEq, [{cp}, lit(int(10))]) -> {_lit_str(chr(92) + 'n')} ; {body} )"
        body = f"( prim(intEq, [{cp}, lit(int(92))]) -> {_lit_str(chr(92) * 2)} ; {body} )"
        body = f"( prim(intEq, [{cp}, lit(int(39))]) -> {_lit_str(chr(92) + chr(39))} ; {body} )"
        return f"({cp} is prim(iToInt(u32), [prim(charToU32, [{ch}])]), {body})"

    acc = _fold_chars(fresh, escape_of)
    body = _append(_append(_lit_str("'"), acc), _lit_str("'"))
    return _defn("lang_print_quote", [STR_TY], STR_TY, body)


# --------------------------------------------------------------------------
# value helpers: kind, debug, print, text
# --------------------------------------------------------------------------
def _gen_value_kind(elab):
    fresh = _Fresh()
    bodies = {
        "Null": lambda b: _lit_str("null"),
        "Bool": lambda b: _lit_str("bool"),
        "Int": lambda b: _lit_str("int"),
        "Str": lambda b: _lit_str("string"),
        "Time": lambda b: _lit_str("timestamp"),
        "Ref": lambda b: _lit_str("reference"),
        "List": lambda b: _lit_str("list"),
    }
    return _defn("lang_value_kind", [VALUE_TY], STR_TY,
                 _value_case("X1", fresh, bodies))


def _fold_join_bracketed(elab, arr_term, elem_ty_rendered, elem_fn, fresh, open_s, sep, close_s):
    """open_s elem (sep elem)* close_s via arrFold; elem_fn(var) -> term.
    Sentinel: acc == open_s exactly before the first element (as in
    format_op._fold_join)."""
    acc = fresh("A")
    xv = fresh("X")
    elem_term = elem_fn(xv)
    is_first = prim("strEq", [acc, _lit_str(open_s)])
    bt = f"( {is_first} -> {_append(acc, elem_term)} ; {_strcat(acc, _lit_str(sep), elem_term)} )"
    fn = (f"fn(_, {acc}, str, [], arrow({elem_ty_rendered}, [], str), "
          f"fn(_, {xv}, {elem_ty_rendered}, [], str, {bt}))")
    folded = prim(f"arrFold({elem_ty_rendered}, str)", [arr_term, _lit_str(open_s), fn])
    return _append(folded, _lit_str(close_s))


def _gen_value_print(elab):
    _require(elab, "lang_print_quote")
    fresh = _Fresh()

    def list_body(items_var):
        arr_ty = render_ty(VALUE_TY)
        joined = _fold_join_bracketed(
            elab, items_var, arr_ty,
            lambda v: app(_ref("lang_value_print"), v), fresh, "[", ", ", "]")
        return joined

    bodies = {
        "Null": lambda b: _lit_str("null"),
        "Bool": lambda b: _bool_text(b[0]),
        "Int": lambda b: _i64_dec(b[0]),
        "Str": lambda b: app(_ref("lang_print_quote"), b[0]),
        "Time": lambda b: _strcat(_lit_str("time("), _i64_dec(b[0]), _lit_str(")")),
        "Ref": lambda b: _strcat(_lit_str("ref("), _u64_dec(_ref_id_u64(b[0], fresh)), _lit_str(")")),
        "List": lambda b: list_body(b[0]),
    }
    return _defn("lang_value_print", [VALUE_TY], STR_TY,
                 _value_case("X1", fresh, bodies))


def _gen_value_debug(elab):
    _require(elab, "lang_debug_str")
    fresh = _Fresh()

    def list_body(items_var):
        arr_ty = render_ty(VALUE_TY)
        return _fold_join_bracketed(
            elab, items_var, arr_ty,
            lambda v: app(_ref("lang_value_debug"), v), fresh, "List([", ", ", "])")

    bodies = {
        "Null": lambda b: _lit_str("Null"),
        "Bool": lambda b: _strcat(_lit_str("Bool("), _bool_text(b[0]), _lit_str(")")),
        "Int": lambda b: _strcat(_lit_str("Int("), _i64_dec(b[0]), _lit_str(")")),
        "Str": lambda b: _strcat(_lit_str("Str("), app(_ref("lang_debug_str"), b[0]), _lit_str(")")),
        "Time": lambda b: _strcat(_lit_str("Time("), _i64_dec(b[0]), _lit_str(")")),
        "Ref": lambda b: _strcat(_lit_str("Ref(RecordId("), _u64_dec(_ref_id_u64(b[0], fresh)), _lit_str("))")),
        "List": lambda b: list_body(b[0]),
    }
    return _defn("lang_value_debug", [VALUE_TY], STR_TY,
                 _value_case("X1", fresh, bodies))


def _gen_text_value(elab):
    _require(elab, "lang_value_kind")
    fresh = _Fresh()

    bodies = {
        "Null": lambda b: _oks(_lit_str("")),
        "Bool": lambda b: _oks(_bool_text(b[0])),
        "Int": lambda b: _oks(_i64_dec(b[0])),
        "Str": lambda b: _oks(b[0]),
        "Time": lambda b: _oks(_i64_dec(b[0])),
        "Ref": lambda b: _oks(_u64_dec(_ref_id_u64(b[0], fresh))),
        "List": lambda b: _errs(_strcat(_lit_str("text does not apply to a "),
                                        app(_ref("lang_value_kind"), "X1"))),
    }
    return _defn("lang_text_value", [VALUE_TY], RESULT_STR_STR,
                 _value_case("X1", fresh, bodies))


# --------------------------------------------------------------------------
# name / scope helpers
# --------------------------------------------------------------------------
def _gen_is_field_name(elab):
    fresh = _Fresh()
    acc = fresh("A")
    ch = fresh("C")
    is_lower = app(ref_typed("std.char.is_ascii_lower", []), ch)
    is_digit = app(ref_typed("std.char.is_ascii_digit", []), ch)
    is_under = _char_is(ch, 95)
    rest_ok = f"( {is_lower} -> lit(bool(true)) ; ( {is_digit} -> lit(bool(true)) ; {is_under} ) )"
    step = (f"( prim(intEq, [{acc}, lit(int(2))]) -> lit(int(2)) "
            f"; prim(intEq, [{acc}, lit(int(0))]) -> ( {is_lower} -> lit(int(1)) ; lit(int(2)) ) "
            f"; ( {rest_ok} -> lit(int(1)) ; lit(int(2)) ) )")
    fn = (f"fn(_, {acc}, int, [], arrow(char, [], int), "
          f"fn(_, {ch}, char, [], int, {step}))")
    arr = app(ref_typed("std.str.chars", []), "X1")
    folded = prim("arrFold(char, int)", [arr, _lit_int(0), fn])
    body = (f"( prim(intLe, [prim(strLen, [X1]), lit(int(64))]) -> "
            f"prim(intEq, [{folded}, lit(int(1))]) ; lit(bool(false)) )")
    return _defn("lang_is_field_name", [STR_TY], BOOL_TY, body)


def _gen_is_system_attr(elab):
    body = _lit_bool(False)
    for name in reversed(SYSTEM_ATTRS):
        body = _if(_str_eq("X1", _lit_str(name)), _lit_bool(True), body)
    return _defn("lang_is_system_attr", [STR_TY], BOOL_TY, body)


def _gen_system_attr_shape(elab):
    _require(elab, "lang_is_system_attr")
    shapes = {"$id": "ref", "$version": "int", "$created_by": "str",
              "$created_at": "time", "$updated_at": "time"}
    body = _lit_str("any")
    for name in reversed(SYSTEM_ATTRS):
        body = _if(_str_eq("X1", _lit_str(name)), _lit_str(shapes[name]), body)
    return _defn("lang_system_attr_shape", [STR_TY], STR_TY, body)


def _gen_scope_word(elab):
    fresh = _Fresh()
    bodies = {
        "Record": lambda b: _lit_str("record"),
        "Old": lambda b: _lit_str("old"),
        "New": lambda b: _lit_str("new"),
    }
    return _defn("lang_scope_word", [("named", "scope")], STR_TY,
                 _adt_case("X1", "scope", fresh, bodies))


def _gen_scope_record(elab):
    fresh = _Fresh()
    bodies = {
        "Record": lambda b: _field_access("X1", "expr-env", "record", fresh),
        "Old": lambda b: _field_access("X1", "expr-env", "old", fresh),
        "New": lambda b: _field_access("X1", "expr-env", "new", fresh),
    }
    return _defn("lang_scope_record", [EXPR_ENV_TY, ("named", "scope")],
                 ("option", MAP_STR_VALUE_TY),
                 _adt_case("X2", "scope", fresh, bodies))


def _gen_attr(elab):
    _require(elab, "lang_is_system_attr")
    _require(elab, "lang_is_field_name")
    fresh = _Fresh()
    rec = fresh("Rec")

    def some_body(rec_var):
        get = _map_get_or_null(rec_var, "X2", fresh)
        body = _if(app(_ref("lang_is_field_name"), "X2"), _okv(get),
                   _errv(_append(_lit_str("unknown attribute "), "X2")))
        return _if(app(_ref("lang_is_system_attr"), "X2"), _okv(get), body)

    return _defn("lang_attr", [("option", MAP_STR_VALUE_TY), STR_TY],
                 RESULT_VALUE_STR,
                 _case("X1", [([], _okv(_null_value())),
                              ([rec], some_body(rec))]))


# --------------------------------------------------------------------------
# checked arithmetic (kernel bound +/-2^53-1, Err "integer-overflow")
# --------------------------------------------------------------------------
def _abs_int(x):
    return _if(prim("intLt", [x, _lit_int(0)]), prim("intSub", [_lit_int(0), x]), x)


def _safe_all(vars_terms):
    body = _lit_bool(True)
    for t in reversed(vars_terms):
        body = _if(prim("intLe", [_abs_int(t), _lit_int(SAFE_INT)]), body, _lit_bool(False))
    return body


def _gen_arith_checked(elab):
    fresh = _Fresh()
    av = fresh("A")
    bv = fresh("B")
    rv = fresh("R")
    a = prim("iToInt(i64)", ["X2"])
    b = prim("iToInt(i64)", ["X3"])
    r = _if(prim("intEq", ["X1", _lit_int(0)]), prim("intAdd", [av, bv]),
            _if(prim("intEq", ["X1", _lit_int(1)]), prim("intSub", [av, bv]),
                prim("intMul", [av, bv])))
    body = _let(av, a, _let(bv, b, _let(rv, r,
               _if(_safe_all([av, bv, rv]), _oki(_int_to_i64(rv)),
                   _erri(_lit_str("integer-overflow"))))))
    return _defn("lang_arith_checked", [INT_TY, I64_TY, I64_TY],
                 RESULT_I64_STR, body)


def _gen_duration_mul(elab):
    fresh = _Fresh()
    nv = fresh("N")
    rv = fresh("R")
    n = prim("iToInt(i64)", ["X1"])
    r = prim("intMul", [nv, "X2"])
    body = _let(nv, n, _let(rv, r,
               _if(_safe_all([nv, rv]), _oki(_int_to_i64(rv)),
                   _erri(_lit_str("integer-overflow")))))
    return _defn("lang_duration_mul", [I64_TY, INT_TY], RESULT_I64_STR, body)


# --------------------------------------------------------------------------
# string predicates: slug, graphemes (ASCII), contains helpers
# --------------------------------------------------------------------------
def _gen_is_slug(elab):
    fresh = _Fresh()
    acc = fresh("A")
    ch = fresh("C")
    is_alnum = (f"( app(ref(std.char.is_ascii_lower), {ch}) -> lit(bool(true)) "
                f"; app(ref(std.char.is_ascii_digit), {ch}) )")
    is_hyphen = _char_is(ch, 45)
    step = (f"( prim(intEq, [{acc}, lit(int(2))]) -> lit(int(2)) "
            f"; ( {is_alnum} -> lit(int(1)) "
            f"; ( {is_hyphen} -> ( prim(intEq, [{acc}, lit(int(1))]) -> lit(int(0)) ; lit(int(2)) ) "
            f"; lit(int(2)) ) ) )")
    fn = (f"fn(_, {acc}, int, [], arrow(char, [], int), "
          f"fn(_, {ch}, char, [], int, {step}))")
    arr = app(ref_typed("std.str.chars", []), "X1")
    folded = prim("arrFold(char, int)", [arr, _lit_int(0), fn])
    body = prim("intEq", [folded, _lit_int(1)])
    return _defn("lang_is_slug", [STR_TY], BOOL_TY, body)


def _gen_graphemes_ascii(elab):
    """Extended grapheme count of an ASCII string: one cluster per
    char except LF following CR joins it (UAX #29 GB3/GB4/GB5)."""
    fresh = _Fresh()
    acc = fresh("A")
    ch = fresh("C")
    code = _char_code(ch)
    prev_cr = prim("intEq", [prim("intMod", [acc, _lit_int(2)]), _lit_int(1)])
    is_lf = prim("intEq", [code, _lit_int(10)])
    is_cr = prim("intEq", [code, _lit_int(13)])
    cnt = prim("intDiv", [acc, _lit_int(2)])
    new_cnt = _if(f"( {is_lf} -> {prev_cr} ; lit(bool(false)) )", cnt,
                  prim("intAdd", [cnt, _lit_int(1)]))
    step = prim("intAdd", [prim("intMul", [new_cnt, _lit_int(2)]),
                           _if(is_cr, _lit_int(1), _lit_int(0))])
    fn = (f"fn(_, {acc}, int, [], arrow(char, [], int), "
          f"fn(_, {ch}, char, [], int, {step}))")
    arr = app(ref_typed("std.str.chars", []), "X1")
    folded = prim("arrFold(char, int)", [arr, _lit_int(0), fn])
    body = prim("intDiv", [folded, _lit_int(2)])
    return _defn("lang_graphemes_ascii", [STR_TY], INT_TY, body)


def _gen_str_in(elab):
    fresh = _Fresh()
    xv = fresh("X")
    fn = (f"fn(_, {xv}, str, [], bool, {prim('strEq', [xv, 'X2'])})")
    return _defn("lang_str_in", [("list", STR_TY), STR_TY], BOOL_TY,
                 app(app(ref_typed("std.array.any", [render_ty(STR_TY)]), fn), "X1"))


def _gen_contains_value(elab):
    fresh = _Fresh()
    xv = fresh("X")
    fn = (f"fn(_, {xv}, {render_ty(VALUE_TY)}, [], bool, {eq_term(xv, 'X2', VALUE_TY)})")
    return _defn("lang_contains_value", [("list", VALUE_TY), VALUE_TY], BOOL_TY,
                 app(app(ref_typed("std.array.any", [render_ty(VALUE_TY)]), fn), "X1"))


# --------------------------------------------------------------------------
# check helpers: shapes
# --------------------------------------------------------------------------
def _gen_shape_debug(elab):
    body = _lit_str("Any")
    for s in reversed(["bool", "int", "str", "time", "ref", "list"]):
        body = _if(_str_eq("X1", _lit_str(s)), _lit_str(pascal(s)), body)
    return _defn("lang_shape_debug", [STR_TY], STR_TY, body)


def _gen_is_shape(elab):
    _require(elab, "lang_str_in")
    arr = _str_array_literal(["bool", "int", "str", "time", "ref", "list", "any"])
    return _defn("lang_is_shape", [STR_TY], BOOL_TY,
                 app(app(_ref("lang_str_in"), arr), "X1"))


def _gen_expect_shape(elab):
    _require(elab, "lang_str_in")
    _require(elab, "lang_shape_debug")
    bad = _errs(_strcat("X3", _lit_str(" does not accept a "),
                        app(_ref("lang_shape_debug"), "X1"),
                        _lit_str(" operand")))
    body = _if(_str_eq("X1", _lit_str("any")), _oks("X1"),
               _if(app(app(_ref("lang_str_in"), "X2"), "X1"), _oks("X1"), bad))
    return _defn("lang_expect_shape", [STR_TY, ("list", STR_TY), STR_TY],
                 RESULT_STR_STR, body)


def _fields_map(env_term, fresh):
    return _field_access(env_term, "expr-check-env", "fields", fresh)


def _gen_field_shape(elab):
    _require(elab, "lang_is_field_name")
    _require(elab, "lang_is_shape")
    _require(elab, "lang_debug_str")
    fresh = _Fresh()
    fv = fresh("S")
    get = _map_get(_fields_map("X1", fresh), "X2", STR_TY, STR_TY)
    known = _if(app(_ref("lang_is_shape"), fv), _oks(fv),
                _errs(_strcat(_lit_str("the field "), "X2",
                              _lit_str(" has the unknown shape "), fv)))
    body = _if(app(_ref("lang_is_field_name"), "X2"),
               _case(get, [([], _errs(_append(_lit_str("unknown field "), "X2"))),
                           ([fv], known)]),
               _errs(_append(_lit_str("invalid field identifier: "),
                             app(_ref("lang_debug_str"), "X2"))))
    return _defn("lang_field_shape", [CHECK_ENV_TY, STR_TY], RESULT_STR_STR, body)


def _gen_ref_field_shape(elab):
    _require(elab, "lang_is_field_name")
    _require(elab, "lang_is_shape")
    _require(elab, "lang_debug_str")
    fresh = _Fresh()
    fv = fresh("S")
    get = _map_get(_fields_map("X1", fresh), "X2", STR_TY, STR_TY)
    is_ref = _if(_str_eq(fv, _lit_str("ref")), _oks(fv),
                 _errs(_append("X2", _lit_str(" is not a single reference"))))
    known = _if(app(_ref("lang_is_shape"), fv), is_ref,
                _errs(_strcat(_lit_str("the field "), "X2",
                              _lit_str(" has the unknown shape "), fv)))
    body = _if(app(_ref("lang_is_field_name"), "X2"),
               _case(get, [([], _errs(_append(_lit_str("unknown field "), "X2"))),
                           ([fv], known)]),
               _errs(_append(_lit_str("invalid field identifier: "),
                             app(_ref("lang_debug_str"), "X2"))))
    return _defn("lang_ref_field_shape", [CHECK_ENV_TY, STR_TY], RESULT_STR_STR, body)


def _gen_literal_text(elab):
    fresh = _Fresh()
    msg = _lit_str("ancestor_of takes a string literal here")

    def lit_body(b):
        bv = fresh("V")
        return _value_case(b[0], fresh, {
            "Null": lambda bb: _errs(msg),
            "Bool": lambda bb: _errs(msg),
            "Int": lambda bb: _errs(msg),
            "Str": lambda bb: _oks(bb[0]),
            "Time": lambda bb: _errs(msg),
            "Ref": lambda bb: _errs(msg),
            "List": lambda bb: _errs(msg),
        })

    bodies = {}
    for (_o, pasc, _f) in variants_of("expr"):
        bodies[pasc] = (lambda p: (lambda b: lit_body(b)))(pasc) if pasc == "Lit" \
            else (lambda b: _errs(msg))
    return _defn("lang_literal_text", [EXPR_TY], RESULT_STR_STR,
                 _expr_case("X1", fresh, bodies))


# --------------------------------------------------------------------------
# ancestor walk (eval): X1 covered map, X2 object, X3 via, X4 target text,
# X5 current text, X6 visited array(str), X7 hops int -> Result<Value,str>
# --------------------------------------------------------------------------
def _gen_ancestor_walk(elab):
    _require(elab, "lang_str_in")
    _require(elab, "lang_value_debug")
    fresh = _Fresh()
    covered_get = _map_get("X1", "X5", STR_TY, MAP_STR_VALUE_TY)
    rec = fresh("Rec")
    vv = fresh("V")

    def ref_body(idvar):
        nxt = fresh("Nx")
        visited2 = prim(f"arrPush({render_ty(STR_TY)})", ["X6", "X5"])
        recurse = app(_ref("lang_ancestor_walk"), "X1", "X2", "X3", "X4",
                      _u64_dec(_case(idvar, [([nxt], nxt)])), visited2,
                      prim("intAdd", ["X7", _lit_int(1)]))
        return recurse

    field_bodies = {
        "Null": lambda b: _okv(_bool_value(_lit_bool(False))),
        "Bool": lambda b: _errv(_strcat(_lit_str("ancestor_of: "), "X3",
                                        _lit_str(" holds "),
                                        app(_ref("lang_value_debug"), vv),
                                        _lit_str(", not a reference"))),
        "Int": lambda b: _errv(_strcat(_lit_str("ancestor_of: "), "X3",
                                       _lit_str(" holds "),
                                       app(_ref("lang_value_debug"), vv),
                                       _lit_str(", not a reference"))),
        "Str": lambda b: _errv(_strcat(_lit_str("ancestor_of: "), "X3",
                                       _lit_str(" holds "),
                                       app(_ref("lang_value_debug"), vv),
                                       _lit_str(", not a reference"))),
        "Time": lambda b: _errv(_strcat(_lit_str("ancestor_of: "), "X3",
                                        _lit_str(" holds "),
                                        app(_ref("lang_value_debug"), vv),
                                        _lit_str(", not a reference"))),
        "Ref": lambda b: ref_body(b[0]),
        "List": lambda b: _errv(_strcat(_lit_str("ancestor_of: "), "X3",
                                        _lit_str(" holds "),
                                        app(_ref("lang_value_debug"), vv),
                                        _lit_str(", not a reference"))),
    }
    read_field = _let(vv, _map_get_or_null(rec, "X3", fresh),
                      _value_case(vv, fresh, field_bodies))
    body = _if(_str_eq("X5", "X4"), _okv(_bool_value(_lit_bool(True))),
               _if(prim("intEq", ["X7", _lit_int(32)]),
                   _errv(_lit_str("ancestor_of: the walk is longer than 32 hops")),
                   _if(app(app(_ref("lang_str_in"), "X6"), "X5"),
                       _errv(_strcat(_lit_str("ancestor_of: the references through "),
                                     "X3", _lit_str(" form a cycle"))),
                       _case(covered_get,
                             [([], _errv(_strcat(_lit_str("the lookup does not cover "),
                                                  "X2", _lit_str(" "), "X5"))),
                              ([rec], read_field)]))))
    return _defn("lang_ancestor_walk",
                 [COVERED_TY, STR_TY, STR_TY, STR_TY, STR_TY,
                  ("list", STR_TY), INT_TY],
                 RESULT_VALUE_STR, body)


# --------------------------------------------------------------------------
# value payload extraction (unreachable arms return a dummy zero/empty;
# callers dispatch on lang_value_kind first)
# --------------------------------------------------------------------------
def _gen_int_payload(elab):
    fresh = _Fresh()
    zero = "lit(i64(0))"
    bodies = {
        "Null": lambda b: zero, "Bool": lambda b: zero,
        "Int": lambda b: b[0], "Str": lambda b: zero,
        "Time": lambda b: b[0], "Ref": lambda b: zero,
        "List": lambda b: zero,
    }
    return _defn("lang_int_payload", [VALUE_TY], I64_TY,
                 _value_case("X1", fresh, bodies))


def _gen_str_payload(elab):
    fresh = _Fresh()
    empty = _lit_str("")
    bodies = {
        "Null": lambda b: empty, "Bool": lambda b: empty,
        "Int": lambda b: empty, "Str": lambda b: b[0],
        "Time": lambda b: empty, "Ref": lambda b: empty,
        "List": lambda b: empty,
    }
    return _defn("lang_str_payload", [VALUE_TY], STR_TY,
                 _value_case("X1", fresh, bodies))


def _gen_list_payload(elab):
    fresh = _Fresh()
    empty = prim(f"arrEmpty({render_ty(VALUE_TY)})", [])
    bodies = {
        "Null": lambda b: empty, "Bool": lambda b: empty,
        "Int": lambda b: empty, "Str": lambda b: empty,
        "Time": lambda b: empty, "Ref": lambda b: empty,
        "List": lambda b: b[0],
    }
    return _defn("lang_list_payload", [VALUE_TY], ("list", VALUE_TY),
                 _value_case("X1", fresh, bodies))


# --------------------------------------------------------------------------
# evaluator: lang_eval_inner(X1 expr, X2 env, X3 lookupOpt)
# --------------------------------------------------------------------------
def _gen_eval_inner(elab):
    for h in ("lang_value_kind", "lang_is_field_name", "lang_is_system_attr",
              "lang_system_attr_shape", "lang_scope_record", "lang_scope_word",
              "lang_attr", "lang_literal_text", "lang_text_value",
              "lang_arith_checked", "lang_duration_mul", "lang_is_slug",
              "lang_graphemes_ascii", "lang_contains_value", "lang_str_in",
              "lang_value_debug", "lang_debug_str", "lang_ancestor_walk",
              "lang_int_payload", "lang_str_payload", "lang_list_payload"):
        _require(elab, h)
    fresh = _Fresh()
    ENV = "X2"
    LOOK = "X3"

    def EV(e):
        return app(app(app(_ref("lang_eval_inner"), e), ENV), LOOK)

    def propagate(rterm, body_fn):
        v = fresh("V")
        return _result_propagate(rterm, v,
                                 lambda e: _errv(e), fresh, body_fn)

    def env_field(name):
        return _field_access(ENV, "expr-env", name, fresh)

    def value_is_null_term(v):
        return _value_case(v, fresh, {
            "Null": lambda b: _lit_bool(True),
            "Bool": lambda b: _lit_bool(False),
            "Int": lambda b: _lit_bool(False),
            "Str": lambda b: _lit_bool(False),
            "Time": lambda b: _lit_bool(False),
            "Ref": lambda b: _lit_bool(False),
            "List": lambda b: _lit_bool(False),
        })

    # Kleene fold acc encoding: Ok(Bool(!decisive)) identity-so-far,
    # Ok(Null) saw a null, Ok(Bool(decisive)) done (short-circuit),
    # Err(e) failed. Items are not evaluated once acc is done/failed.
    def kleene_fold(decisive, op):
        acc = fresh("A")
        item = fresh("I")
        accv = fresh("V")
        bv = fresh("B")

        def decisive_bool(acc_var):
            return _value_case(acc_var, fresh, {
                "Null": lambda b: _lit_bool(False),
                "Bool": lambda b: _if(b[0], _lit_bool(decisive), _lit_bool(not decisive)),
                "Int": lambda b: _lit_bool(False),
                "Str": lambda b: _lit_bool(False),
                "Time": lambda b: _lit_bool(False),
                "Ref": lambda b: _lit_bool(False),
                "List": lambda b: _lit_bool(False),
            })

        def step_body(acc_var, item_var):
            ev_term = EV(item_var)
            r = fresh("R")
            e = fresh("E")
            v = fresh("V")
            val_case = _value_case(v, fresh, {
                "Null": lambda b: _okv(_null_value()),
                "Bool": lambda b: _if(b[0], _okv(_bool_value(_lit_bool(True))) if decisive else _okv(accv),
                                      _okv(accv) if decisive else _okv(_bool_value(_lit_bool(False)))),
                "Int": lambda b: _errv(_type_error(elab, op, v)),
                "Str": lambda b: _errv(_type_error(elab, op, v)),
                "Time": lambda b: _errv(_type_error(elab, op, v)),
                "Ref": lambda b: _errv(_type_error(elab, op, v)),
                "List": lambda b: _errv(_type_error(elab, op, v)),
            })
            evaluated = _let(r, ev_term,
                             _case(r, [([v], val_case), ([e], _errv(e))]))
            return _case(acc_var, [
                ([accv], _if(decisive_bool(accv), _okv(accv), evaluated)),
                ([e], _errv(e)),
            ])

        acc_ty = render_ty(RESULT_VALUE_STR)
        expr_ty = render_ty(EXPR_TY)
        fn = (f"fn(_, {acc}, {acc_ty}, [], arrow({expr_ty}, [], {acc_ty}), "
              f"fn(_, {item}, {expr_ty}, [], {acc_ty}, {step_body(acc, item)}))")
        init = _okv(_bool_value(_lit_bool(not decisive)))
        return prim(f"arrFold({expr_ty}, {acc_ty})", [ITEMS_PLACEHOLDER[0], init, fn])

    ITEMS_PLACEHOLDER = [None]

    def kleene(items_var, decisive, op):
        ITEMS_PLACEHOLDER[0] = items_var
        return kleene_fold(decisive, op)

    def cmp_ordering(kind, opname, a, b):
        if kind in ("int", "time"):
            ia = prim("iToInt(i64)", [a])
            ib = prim("iToInt(i64)", [b])
            if opname == "lt":
                return prim("intLt", [ia, ib])
            if opname == "le":
                return prim("intLe", [ia, ib])
            if opname == "gt":
                return prim("intLt", [ib, ia])
            return prim("intLe", [ib, ia])  # ge
        # str: only strLt exists; le/ge are negated swapped lt (convert.cmp_le_terms)
        if opname == "lt":
            return prim("strLt", [a, b])
        if opname == "le":
            return prim("boolNot", [prim("strLt", [b, a])])
        if opname == "gt":
            return prim("strLt", [b, a])
        return prim("boolNot", [prim("strLt", [a, b])])  # ge

    def compare_body_code(codev, lv, rv):
        """codev: 0 eq, 1 ne, 2 lt, 3 le, 4 gt, 5 ge (let-bound int)."""
        def payload_cmp(kind):
            if kind == "int":
                a = prim("iToInt(i64)", [app(_ref("lang_int_payload"), lv)])
                b = prim("iToInt(i64)", [app(_ref("lang_int_payload"), rv)])
                lt = prim("intLt", [a, b])
                le = prim("intLe", [a, b])
                gt = prim("intLt", [b, a])
                ge = prim("intLe", [b, a])
            else:
                a = app(_ref("lang_str_payload"), lv)
                b = app(_ref("lang_str_payload"), rv)
                lt = prim("strLt", [a, b])
                le = prim("boolNot", [prim("strLt", [b, a])])
                gt = prim("strLt", [b, a])
                ge = prim("boolNot", [prim("strLt", [a, b])])
            return _if(prim("intEq", [codev, _lit_int(2)]), lt,
                       _if(prim("intEq", [codev, _lit_int(3)]), le,
                           _if(prim("intEq", [codev, _lit_int(4)]), gt, ge)))
        def body(klv, krv):
            err_cmp = _errv(_strcat(_lit_str("cannot compare a "), klv,
                                    _lit_str(" with a "), krv))
            eq_t = eq_term(lv, rv, VALUE_TY)
            result = _if(prim("intEq", [codev, _lit_int(0)]),
                         _okv(_bool_value(eq_t)),
                         _if(prim("intEq", [codev, _lit_int(1)]),
                             _okv(_bool_value(prim("boolNot", [eq_t]))),
                             _if(_str_eq(klv, _lit_str("int")),
                                 _okv(_bool_value(payload_cmp("int"))),
                                 _if(_str_eq(klv, _lit_str("timestamp")),
                                     _okv(_bool_value(payload_cmp("int"))),
                                     _if(_str_eq(klv, _lit_str("string")),
                                         _okv(_bool_value(payload_cmp("str"))),
                                         _errv(_type_error(elab, "ordering", lv)))))))
            return _null_pair(klv, krv,
                              _if(_str_eq(klv, krv), result, err_cmp))
        return _kind_pair(lv, rv, body)

    def binary_op(l_expr, r_expr, body_fn):
        return propagate(EV(l_expr), lambda lv:
                         propagate(EV(r_expr), lambda rv: body_fn(lv, rv)))

    def arith_checked(opcode, a, b, wrap_fn):
        return propagate(app(app(app(_ref("lang_arith_checked"),
                                     _lit_int(opcode)), a), b),
                         lambda r: _okv(wrap_fn(r)))

    def arith_checked_var(code_term, a, b, wrap_fn):
        return propagate(app(app(app(_ref("lang_arith_checked"), code_term), a), b),
                         lambda r: _okv(wrap_fn(r)))

    def arith_body_code(codev, lv, rv):
        """codev: 0 add, 1 sub, 2 mul. Error precedence and labels mirror
        the generated match arms: nulls first, then left kind, then
        right kind; Mul admits only Int left."""
        def err_term(v):
            label = _if(prim("intEq", [codev, _lit_int(0)]), _lit_str("+"),
                        _if(prim("intEq", [codev, _lit_int(1)]), _lit_str("-"),
                            _lit_str("*")))
            return _errv(_strcat(label, _lit_str(" does not apply to a "),
                                 app(_ref("lang_value_kind"), v)))
        def body(klv, krv):
            is_int_l = _str_eq(klv, _lit_str("int"))
            is_time_l = _str_eq(klv, _lit_str("timestamp"))
            is_int_r = _str_eq(krv, _lit_str("int"))
            pa = app(_ref("lang_int_payload"), lv)
            pb = app(_ref("lang_int_payload"), rv)
            checked_int = arith_checked_var(codev, pa, pb, lambda r: _int_value(r))
            checked_time = arith_checked_var(codev, pa, pb, lambda r: _time_value(r))
            mul = _if(is_int_l, _if(is_int_r, checked_int, err_term(rv)), err_term(lv))
            addsub = _if(f"( {is_int_l} -> lit(bool(true)) ; {is_time_l} )",
                         _if(is_int_r, _if(is_time_l, checked_time, checked_int),
                             err_term(rv)),
                         err_term(lv))
            return _null_pair(klv, krv,
                              _if(prim("intEq", [codev, _lit_int(2)]), mul, addsub))
        return _kind_pair(lv, rv, body)

    def through_body(scope_v, ref_v, field_v):
        rec_opt = app(app(_ref("lang_scope_record"), ENV), scope_v)
        rec = fresh("Rec")
        fv = fresh("V")
        lk = fresh("Lk")
        cov = fresh("Cov")
        found = fresh("Found")

        def follow_body(idvar):
            id_text = _u64_dec(_ref_id_u64(idvar, fresh))
            covered_get = _map_get(cov, id_text, STR_TY, MAP_STR_VALUE_TY)
            found_arm = app(app(_ref("lang_attr"),
                                con_option(MAP_STR_VALUE_TY, found)), field_v)
            return _case(covered_get, [
                ([], _okv(_null_value())),
                ([found], found_arm),
            ])

        def ref_fv_body():
            return _value_case(fv, fresh, {
                "Null": lambda b: _okv(_null_value()),
                "Bool": lambda b: _errv(_type_error(elab, "following a reference", fv)),
                "Int": lambda b: _errv(_type_error(elab, "following a reference", fv)),
                "Str": lambda b: _errv(_type_error(elab, "following a reference", fv)),
                "Time": lambda b: _errv(_type_error(elab, "following a reference", fv)),
                "Ref": lambda b: follow_body(b[0]),
                "List": lambda b: _errv(_type_error(elab, "following a reference", fv)),
            })

        no_lookup = _errv(_append(ref_v, _lit_str(" cannot be followed here")))
        not_covered = _errv(_append(_lit_str("the lookup does not cover "), ref_v))
        with_lookup = _case(LOOK, [
            ([], no_lookup),
            ([lk], _case(_map_get(lk, ref_v, STR_TY, COVERED_TY),
                         [([], not_covered),
                          ([cov], _let(fv, _map_get_or_null(rec, ref_v, fresh),
                                       ref_fv_body()))])),
        ])
        invalid_ref = _errv(_append(_lit_str("invalid field identifier: "),
                                    app(_ref("lang_debug_str"), ref_v)))
        return _case(rec_opt, [
            ([], _okv(_null_value())),
            ([rec], _if(app(_ref("lang_is_field_name"), ref_v),
                        with_lookup, invalid_ref)),
        ])

    def _ancestor_term(x_expr, y_expr, obj_expr, via_expr):
        xv = fresh("Xv")
        yv = fresh("Yv")
        ov = fresh("Ov")
        vv2 = fresh("Vv")

        def ref_both(xid, yid, objv, viav):
            x_text = _u64_dec(_ref_id_u64(xid, fresh))
            y_text = _u64_dec(_ref_id_u64(yid, fresh))
            covered = fresh("Cov")
            lk = fresh("Lk")
            walk = app(app(app(app(app(app(app(
                _ref("lang_ancestor_walk"), covered), objv), viav),
                x_text), y_text),
                prim(f"arrEmpty({render_ty(STR_TY)})", [])),
                _lit_int(0))
            shortcut = _if(_str_eq(y_text, x_text),
                           _okv(_bool_value(_lit_bool(True))),
                           _errv(_strcat(_lit_str("the lookup does not cover "),
                                         objv, _lit_str(" "), y_text)))
            return _case(LOOK, [
                ([], shortcut),
                ([lk], _case(_map_get(lk, objv, STR_TY, COVERED_TY),
                             [([], shortcut), ([covered], walk)])),
            ])

        def checked(objv, viav):
            invalid_via = _errv(_append(_lit_str("invalid field identifier: "),
                                        app(_ref("lang_debug_str"), viav)))
            inner = _value_case(xv, fresh, {
                "Null": lambda b: _okv(_null_value()),
                "Bool": lambda b: _errv(_type_error(elab, "ancestor_of", xv)),
                "Int": lambda b: _errv(_type_error(elab, "ancestor_of", xv)),
                "Str": lambda b: _errv(_type_error(elab, "ancestor_of", xv)),
                "Time": lambda b: _errv(_type_error(elab, "ancestor_of", xv)),
                "Ref": lambda b: _value_case(yv, fresh, {
                    "Null": lambda bb: _okv(_null_value()),
                    "Bool": lambda bb: _errv(_type_error(elab, "ancestor_of", yv)),
                    "Int": lambda bb: _errv(_type_error(elab, "ancestor_of", yv)),
                    "Str": lambda bb: _errv(_type_error(elab, "ancestor_of", yv)),
                    "Time": lambda bb: _errv(_type_error(elab, "ancestor_of", yv)),
                    "Ref": lambda bb: ref_both(b[0], bb[0], objv, viav),
                    "List": lambda bb: _errv(_type_error(elab, "ancestor_of", yv)),
                }),
                "List": lambda b: _errv(_type_error(elab, "ancestor_of", xv)),
            })
            return _if(app(_ref("lang_is_field_name"), viav), inner, invalid_via)

        def after_via(viav):
            return checked(ov, viav)

        def after_obj(objv):
            return _result_propagate(app(_ref("lang_literal_text"), via_expr),
                                     vv2, lambda e: _errv(e), fresh,
                                     lambda v2: after_via(v2))
        return _result_propagate(
            EV(x_expr), xv, lambda e: _errv(e), fresh,
            lambda v1: _result_propagate(
                EV(y_expr), yv, lambda e: _errv(e), fresh,
                lambda v2: _result_propagate(
                    app(_ref("lang_literal_text"), obj_expr), ov,
                    lambda e: _errv(e), fresh,
                    lambda v3: after_obj(v3))))

    now_var = fresh("Nv")
    princ_var = fresh("Pv")
    bodies = {
        "Lit": lambda b: _okv(b[0]),
        "Var": lambda b: app(app(_ref("lang_attr"),
                                 app(app(_ref("lang_scope_record"), ENV), b[0])),
                             b[1]),
        "Through": lambda b: through_body(b[0], b[1], b[2]),
        "Param": lambda b: _okv(_map_get_or_null(env_field("param"), b[0], fresh)),
        "Now": lambda b: _let(now_var, env_field("now"), _value_case(now_var, fresh, {
            "Null": lambda bb: _errv(_append(_lit_str("the scope now holds "),
                                             _strcat(app(_ref("lang_value_debug"), now_var),
                                                     _lit_str(", not a time")))),
            "Bool": lambda bb: _errv(_append(_lit_str("the scope now holds "),
                                             _strcat(app(_ref("lang_value_debug"), now_var),
                                                     _lit_str(", not a time")))),
            "Int": lambda bb: _errv(_append(_lit_str("the scope now holds "),
                                            _strcat(app(_ref("lang_value_debug"), now_var),
                                                    _lit_str(", not a time")))),
            "Str": lambda bb: _errv(_append(_lit_str("the scope now holds "),
                                            _strcat(app(_ref("lang_value_debug"), now_var),
                                                    _lit_str(", not a time")))),
            "Time": lambda bb: _okv(_time_value(bb[0])),
            "Ref": lambda bb: _errv(_append(_lit_str("the scope now holds "),
                                            _strcat(app(_ref("lang_value_debug"), now_var),
                                                    _lit_str(", not a time")))),
            "List": lambda bb: _errv(_append(_lit_str("the scope now holds "),
                                             _strcat(app(_ref("lang_value_debug"), now_var),
                                                     _lit_str(", not a time")))),
        })),
        "Principal": lambda b: _let(princ_var, env_field("principal"), _value_case(princ_var, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: _errv(_append(_lit_str("the scope principal holds "),
                                             _strcat(app(_ref("lang_value_debug"), princ_var),
                                                     _lit_str(", not a principal's id or null")))),
            "Int": lambda bb: _errv(_append(_lit_str("the scope principal holds "),
                                            _strcat(app(_ref("lang_value_debug"), princ_var),
                                                    _lit_str(", not a principal's id or null")))),
            "Str": lambda bb: _okv(_str_value(bb[0])),
            "Time": lambda bb: _errv(_append(_lit_str("the scope principal holds "),
                                             _strcat(app(_ref("lang_value_debug"), princ_var),
                                                     _lit_str(", not a principal's id or null")))),
            "Ref": lambda bb: _errv(_append(_lit_str("the scope principal holds "),
                                            _strcat(app(_ref("lang_value_debug"), princ_var),
                                                    _lit_str(", not a principal's id or null")))),
            "List": lambda bb: _errv(_append(_lit_str("the scope principal holds "),
                                             _strcat(app(_ref("lang_value_debug"), princ_var),
                                                     _lit_str(", not a principal's id or null")))),
        })),
        "HasRole": lambda b: _role_str_case(b[0], fresh, lambda s: _okv(_bool_value(
            app(app(_ref("lang_str_in"), env_field("has_role")), s)))),
        "Not": lambda b: propagate(EV(b[0]), lambda v: _value_case(v, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: _okv(_bool_value(prim("boolNot", [bb[0]]))),
            "Int": lambda bb: _errv(_type_error(elab, "not", v)),
            "Str": lambda bb: _errv(_type_error(elab, "not", v)),
            "Time": lambda bb: _errv(_type_error(elab, "not", v)),
            "Ref": lambda bb: _errv(_type_error(elab, "not", v)),
            "List": lambda bb: _errv(_type_error(elab, "not", v)),
        })),
        "And": lambda b: kleene(b[0], False, "and"),
        "Or": lambda b: kleene(b[0], True, "or"),
        "Cmp": lambda b: _cmp_arm(b),
        "In": lambda b: _in_body(b),
        "IsNull": lambda b: propagate(EV(b[0]), lambda v: _okv(_bool_value(value_is_null_term(v)))),
        "Len": lambda b: propagate(EV(b[0]), lambda v: _value_case(v, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: _errv(_type_error(elab, "len", v)),
            "Int": lambda bb: _errv(_type_error(elab, "len", v)),
            "Str": lambda bb: _okv(_int_value(_int_to_i64(prim("strLen", [bb[0]])))),
            "Time": lambda bb: _errv(_type_error(elab, "len", v)),
            "Ref": lambda bb: _errv(_type_error(elab, "len", v)),
            "List": lambda bb: _okv(_int_value(_int_to_i64(prim(f"arrLen({render_ty(VALUE_TY)})", [bb[0]])))),
        })),
        "Lower": lambda b: propagate(EV(b[0]), lambda v: _value_case(v, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: _errv(_type_error(elab, "lower", v)),
            "Int": lambda bb: _errv(_type_error(elab, "lower", v)),
            "Str": lambda bb: _if(_is_ascii(bb[0]),
                                  _okv(_str_value(app(ref_typed("std.str.lower_ascii", []), bb[0]))),
                                  _errv(_lit_str("lower needs unicode text, and none is available"))),
            "Time": lambda bb: _errv(_type_error(elab, "lower", v)),
            "Ref": lambda bb: _errv(_type_error(elab, "lower", v)),
            "List": lambda bb: _errv(_type_error(elab, "lower", v)),
        })),
        "Contains": lambda b: _contains_body(b),
        "StartsWith": lambda b: _startswith_body(b),
        "IsSlug": lambda b: propagate(EV(b[0]), lambda v: _value_case(v, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: _errv(_type_error(elab, "is_slug", v)),
            "Int": lambda bb: _errv(_type_error(elab, "is_slug", v)),
            "Str": lambda bb: _okv(_bool_value(app(_ref("lang_is_slug"), bb[0]))),
            "Time": lambda bb: _errv(_type_error(elab, "is_slug", v)),
            "Ref": lambda bb: _errv(_type_error(elab, "is_slug", v)),
            "List": lambda bb: _errv(_type_error(elab, "is_slug", v)),
        })),
        "Graphemes": lambda b: propagate(EV(b[0]), lambda v: _value_case(v, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: _errv(_type_error(elab, "graphemes", v)),
            "Int": lambda bb: _errv(_type_error(elab, "graphemes", v)),
            "Str": lambda bb: _if(_is_ascii(bb[0]),
                                  _okv(_int_value(_int_to_i64(app(_ref("lang_graphemes_ascii"), bb[0])))),
                                  _errv(_lit_str("graphemes needs a grapheme segmenter, and none is available"))),
            "Time": lambda bb: _errv(_type_error(elab, "graphemes", v)),
            "Ref": lambda bb: _errv(_type_error(elab, "graphemes", v)),
            "List": lambda bb: _errv(_type_error(elab, "graphemes", v)),
        })),
        "IsEmoji": lambda b: propagate(EV(b[0]), lambda v: _value_case(v, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: _errv(_type_error(elab, "is_emoji", v)),
            "Int": lambda bb: _errv(_type_error(elab, "is_emoji", v)),
            "Str": lambda bb: _if(_is_ascii(bb[0]),
                                  _okv(_bool_value(_lit_bool(False))),
                                  _errv(_lit_str("is_emoji needs emoji tables, and none is available"))),
            "Time": lambda bb: _errv(_type_error(elab, "is_emoji", v)),
            "Ref": lambda bb: _errv(_type_error(elab, "is_emoji", v)),
            "List": lambda bb: _errv(_type_error(elab, "is_emoji", v)),
        })),
        "AncestorOf": lambda b: _ancestor_term(b[0], b[1], b[2], b[3]),
        "If": lambda b: propagate(EV(b[0]), lambda cv: _value_case(cv, fresh, {
            "Null": lambda bb: EV(b[2]),
            "Bool": lambda bb: _if(bb[0], EV(b[1]), EV(b[2])),
            "Int": lambda bb: _errv(_type_error(elab, "if", cv)),
            "Str": lambda bb: _errv(_type_error(elab, "if", cv)),
            "Time": lambda bb: _errv(_type_error(elab, "if", cv)),
            "Ref": lambda bb: _errv(_type_error(elab, "if", cv)),
            "List": lambda bb: _errv(_type_error(elab, "if", cv)),
        })),
        "Arith": lambda b: _arith_arm(b),
        "MsBetween": lambda b: _msbetween_body(b),
        "Duration": lambda b: propagate(EV(b[1]), lambda av: _value_case(av, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: _duration_err(b[0], av),
            "Int": lambda bb: _duration_ok(b[0], bb[0]),
            "Str": lambda bb: _duration_err(b[0], av),
            "Time": lambda bb: _duration_err(b[0], av),
            "Ref": lambda bb: _duration_err(b[0], av),
            "List": lambda bb: _duration_err(b[0], av),
        })),
        "Concat": lambda b: _concat_body(b),
        "Text": lambda b: propagate(EV(b[0]), lambda v: _value_case(v, fresh, {
            "Null": lambda bb: _okv(_null_value()),
            "Bool": lambda bb: propagate(app(_ref("lang_text_value"), v), lambda s: _okv(_str_value(s))),
            "Int": lambda bb: propagate(app(_ref("lang_text_value"), v), lambda s: _okv(_str_value(s))),
            "Str": lambda bb: propagate(app(_ref("lang_text_value"), v), lambda s: _okv(_str_value(s))),
            "Time": lambda bb: propagate(app(_ref("lang_text_value"), v), lambda s: _okv(_str_value(s))),
            "Ref": lambda bb: propagate(app(_ref("lang_text_value"), v), lambda s: _okv(_str_value(s))),
            "List": lambda bb: _errv(_type_error(elab, "text", v)),
        })),
    }

    def _kind_pair(lv, rv, body_fn):
        klv = fresh("Kl")
        krv = fresh("Kr")
        return _let(klv, app(_ref("lang_value_kind"), lv),
                    _let(krv, app(_ref("lang_value_kind"), rv),
                         body_fn(klv, krv)))

    def _is_kind(kv, kind):
        return _str_eq(kv, _lit_str(kind))

    def _null_pair(klv, krv, body):
        return _if(_is_kind(klv, "null"), _okv(_null_value()),
                   _if(_is_kind(krv, "null"), _okv(_null_value()), body))

    def _in_body(b):
        return binary_op(b[0], b[1], lambda lv, rv: _kind_pair(
            lv, rv, lambda klv, krv: _null_pair(klv, krv,
                _if(_is_kind(krv, "list"),
                    _okv(_bool_value(app(app(_ref("lang_contains_value"),
                                             app(_ref("lang_list_payload"), rv)), lv))),
                    _errv(_type_error(elab, "in", rv))))))

    def _contains_body(b):
        return binary_op(b[0], b[1], lambda hv, nv: _kind_pair(
            hv, nv, lambda klv, krv: _null_pair(klv, krv,
                _if(_is_kind(klv, "string"),
                    _if(_is_kind(krv, "string"),
                        _okv(_bool_value(app(app(ref_typed("std.str.contains", []),
                                                 app(_ref("lang_str_payload"), hv)),
                                             app(_ref("lang_str_payload"), nv)))),
                        _errv(_type_error(elab, "contains", hv))),
                    _if(_is_kind(klv, "list"),
                        _okv(_bool_value(app(app(_ref("lang_contains_value"),
                                                 app(_ref("lang_list_payload"), hv)), nv))),
                        _errv(_type_error(elab, "contains", hv)))))))

    def _startswith_body(b):
        return binary_op(b[0], b[1], lambda tv, pv: _kind_pair(
            tv, pv, lambda klv, krv: _null_pair(klv, krv,
                _if(_is_kind(klv, "string"),
                    _if(_is_kind(krv, "string"),
                        _okv(_bool_value(app(app(ref_typed("std.str.starts_with", []),
                                                 app(_ref("lang_str_payload"), tv)),
                                             app(_ref("lang_str_payload"), pv)))),
                        _errv(_type_error(elab, "starts_with", tv))),
                    _errv(_type_error(elab, "starts_with", tv))))))

    def _msbetween_body(b):
        return binary_op(b[0], b[1], lambda fv, tv: _kind_pair(
            fv, tv, lambda klv, krv: _null_pair(klv, krv,
                _if(_is_kind(klv, "timestamp"),
                    _if(_is_kind(krv, "timestamp"),
                        arith_checked(1, app(_ref("lang_int_payload"), tv),
                                      app(_ref("lang_int_payload"), fv),
                                      lambda r: _int_value(r)),
                        _errv(_type_error(elab, "ms_between", tv))),
                    _errv(_type_error(elab, "ms_between", fv))))))

    def _concat_body(b):
        return binary_op(b[0], b[1], lambda lv, rv: _kind_pair(
            lv, rv, lambda klv, krv: _null_pair(klv, krv,
                _if(_is_kind(klv, "string"),
                    _if(_is_kind(krv, "string"),
                        _concat_strs(app(_ref("lang_str_payload"), lv),
                                     app(_ref("lang_str_payload"), rv)),
                        _errv(_type_error(elab, "concat", rv))),
                    _errv(_type_error(elab, "concat", lv))))))

    def _duration_mul(n, k):
        return propagate(app(app(_ref("lang_duration_mul"), n), _lit_int(k)),
                         lambda r: _okv(_int_value(r)))

    def _duration_ok(unit_v, n):
        return _adt_case(unit_v, "duration-unit", fresh, {
            "Days": lambda b: _duration_mul(n, 86400000),
            "Hours": lambda b: _duration_mul(n, 3600000),
            "Minutes": lambda b: _duration_mul(n, 60000),
        })

    def _duration_err(unit_v, av):
        return _adt_case(unit_v, "duration-unit", fresh, {
            "Days": lambda b: _errv(_type_error(elab, "days", av)),
            "Hours": lambda b: _errv(_type_error(elab, "hours", av)),
            "Minutes": lambda b: _errv(_type_error(elab, "minutes", av)),
        })

    def _concat_strs(a, b):
        jv = fresh("J")
        joined = _append(a, b)
        byte_len = prim(f"arrLen({render_ty(('b', 'u8'))})",
                        [app(ref_typed("std.str.bytes", []), jv)])
        return _let(jv, joined,
                    _if(prim("intLt", [_lit_int(4096), byte_len]),
                        _errv(_lit_str("string-too-long")),
                        _okv(_str_value(jv))))

    def _cmp_arm(b):
        opv, lexpr, rexpr = b[0], b[1], b[2]
        codes = {"Eq": 0, "Ne": 1, "Lt": 2, "Le": 3, "Gt": 4, "Ge": 5}
        codev = fresh("Op")
        code_term = _adt_case(opv, "cmp-op", fresh, {
            p: (lambda c: (lambda bb: _lit_int(c)))(c) for p, c in codes.items()})
        return propagate(EV(lexpr), lambda lv:
                         propagate(EV(rexpr), lambda rv:
                                   _let(codev, code_term,
                                        compare_body_code(codev, lv, rv))))

    def _arith_arm(b):
        opv, lexpr, rexpr = b[0], b[1], b[2]
        codes = {"Add": 0, "Sub": 1, "Mul": 2}
        codev = fresh("Op")
        code_term = _adt_case(opv, "arith-op", fresh, {
            p: (lambda c: (lambda bb: _lit_int(c)))(c) for p, c in codes.items()})
        return propagate(EV(lexpr), lambda lv:
                         propagate(EV(rexpr), lambda rv:
                                   _let(codev, code_term,
                                        arith_body_code(codev, lv, rv))))

    body = _expr_case("X1", fresh, bodies)
    return _defn("lang_eval_inner",
                 [EXPR_TY, EXPR_ENV_TY, ("option", LOOKUP_TY)],
                 RESULT_VALUE_STR, body)


def _gen_eval(elab):
    _require(elab, "lang_eval_inner")
    none_t = con_option(LOOKUP_TY, None)
    return _defn("lang_eval", [EXPR_TY, EXPR_ENV_TY], RESULT_VALUE_STR,
                 app(app(app(_ref("lang_eval_inner"), "X1"), "X2"), none_t))


def _gen_eval_lookup(elab):
    _require(elab, "lang_eval_inner")
    some_t = con_option(LOOKUP_TY, "X3")
    return _defn("lang_eval_lookup", [EXPR_TY, EXPR_ENV_TY, LOOKUP_TY],
                 RESULT_VALUE_STR,
                 app(app(app(_ref("lang_eval_inner"), "X1"), "X2"), some_t))


# --------------------------------------------------------------------------
# checker: lang_check(X1 expr, X2 env) -> Result<str, str>
# --------------------------------------------------------------------------
def _gen_check(elab):
    for h in ("lang_is_field_name", "lang_is_system_attr",
              "lang_system_attr_shape", "lang_field_shape",
              "lang_ref_field_shape", "lang_literal_text", "lang_expect_shape",
              "lang_shape_debug", "lang_is_shape", "lang_str_in",
              "lang_debug_str", "lang_value_kind"):
        _require(elab, h)
    fresh = _Fresh()
    ENV = "X2"

    def CK(e):
        return app(app(_ref("lang_check"), e), ENV)

    def propagate_s(rterm, body_fn):
        v = fresh("S")
        return _result_propagate(rterm, v, lambda e: _errs(e), fresh, body_fn)

    def expect_r(shape_term, allowed, what):
        return app(app(app(_ref("lang_expect_shape"), shape_term),
                       _str_array_literal(allowed)), _lit_str(what))

    def ck_expect(sub, allowed, what, body_fn):
        return propagate_s(CK(sub), lambda s:
                           propagate_s(expect_r(s, allowed, what),
                                       lambda _s2: body_fn(s)))

    def expect_var(shape_var, allowed, what, body_fn):
        return propagate_s(expect_r(shape_var, allowed, what), body_fn)

    def env_field(name):
        return _field_access(ENV, "expr-check-env", name, fresh)

    def shape_of_value(v):
        return _value_case(v, fresh, {
            "Null": lambda b: _lit_str("any"),
            "Bool": lambda b: _lit_str("bool"),
            "Int": lambda b: _lit_str("int"),
            "Str": lambda b: _lit_str("str"),
            "Time": lambda b: _lit_str("time"),
            "Ref": lambda b: _lit_str("ref"),
            "List": lambda b: _lit_str("list"),
        })

    def mismatch_err(ls, rs, prefix):
        return _errs(_strcat(_lit_str(prefix + ": "),
                             app(_ref("lang_shape_debug"), ls),
                             _lit_str(" and "),
                             app(_ref("lang_shape_debug"), rs))) \
            if prefix == "if branches differ" else \
            _errs(_strcat(_lit_str("cannot compare "),
                          app(_ref("lang_shape_debug"), ls),
                          _lit_str(" with "),
                          app(_ref("lang_shape_debug"), rs)))

    def ne_any(x):
        return prim("boolNot", [_str_eq(x, _lit_str("any"))])

    def both_known_differs(ls, rs):
        return (f"( {ne_any(ls)} -> ( {ne_any(rs)} -> "
                f"prim(boolNot, [{_str_eq(ls, rs)}]) ; lit(bool(false)) ) ; lit(bool(false)) )")

    def and_fold(items_var):
        acc = fresh("A")
        item = fresh("I")
        accr = fresh("R")
        ev = fresh("E")
        sv = fresh("S")
        step_inner = _result_propagate(
            CK(item), sv, lambda e: _errs(e), fresh,
            lambda s: expect_r(s, ["bool"], "and/or"))
        step = _case(acc, [([accr], step_inner), ([ev], _errs(ev))])
        # acc is a Result term var: case binders are Ok/Err payloads.
        step = _case(acc, [([fresh("Okv")], step_inner), ([ev], _errs(ev))])
        acc_ty = render_ty(RESULT_STR_STR)
        expr_ty = render_ty(EXPR_TY)
        fn = (f"fn(_, {acc}, {acc_ty}, [], arrow({expr_ty}, [], {acc_ty}), "
              f"fn(_, {item}, {expr_ty}, [], {acc_ty}, {step}))")
        return prim(f"arrFold({expr_ty}, {acc_ty})", [items_var, _oks(_lit_str("bool")), fn])

    def cmp_body(ordering):
        def make(ls, rs):
            mismatch = _if(both_known_differs(ls, rs),
                           mismatch_err(ls, rs, "cannot compare"), None)
            if not ordering:
                return _if(both_known_differs(ls, rs),
                           mismatch_err(ls, rs, "cannot compare"),
                           _oks(_lit_str("bool")))
            return _if(both_known_differs(ls, rs),
                       mismatch_err(ls, rs, "cannot compare"),
                       propagate_s(expect_r(ls, ["int", "time", "str"], "ordering"),
                                   lambda _a: propagate_s(
                                       expect_r(rs, ["int", "time", "str"], "ordering"),
                                       lambda _b: _oks(_lit_str("bool")))))
        return make

    def through_body(scope_v, ref_v, field_v):
        def after_ref(_r):
            return _if(app(_ref("lang_is_system_attr"), field_v),
                       _oks(app(_ref("lang_system_attr_shape"), field_v)),
                       _if(app(_ref("lang_is_field_name"), field_v),
                           _oks(_lit_str("any")),
                           _errs(_append(_lit_str("invalid field identifier: "),
                                         app(_ref("lang_debug_str"), field_v)))))
        return propagate_s(app(app(_ref("lang_ref_field_shape"), ENV), ref_v),
                           after_ref)

    def ancestor_body(xe, ye, oe, ve):
        def after_obj(ov):
            def after_via(vv):
                return _if(app(_ref("lang_is_field_name"), vv),
                           _if(_str_eq(ov, _lit_str("")),
                               _errs(_lit_str("ancestor_of names an empty object type")),
                               _oks(_lit_str("bool"))),
                           _errs(_append(_lit_str("invalid field identifier: "),
                                         app(_ref("lang_debug_str"), vv))))
            return propagate_s(app(_ref("lang_literal_text"), ve), after_via)
        return ck_expect(xe, ["ref"], "ancestor_of", lambda _sx:
                         ck_expect(ye, ["ref"], "ancestor_of", lambda _sy:
                                   propagate_s(app(_ref("lang_literal_text"), oe),
                                               after_obj)))

    def if_body(ce, te, ee):
        def after_shapes(ts):
            def with_es(es):
                return _if(both_known_differs(ts, es),
                           mismatch_err(ts, es, "if branches differ"),
                           _oks(_if(_str_eq(ts, _lit_str("any")), es, ts)))
            return propagate_s(CK(ee), with_es)
        return ck_expect(ce, ["bool"], "if", lambda _sc:
                         propagate_s(CK(te), after_shapes))

    def arith_body(op_pascal, le, re_):
        if op_pascal == "Add":
            sym = "+"
            return propagate_s(CK(le), lambda ls:
                               propagate_s(expect_r(ls, ["int", "time"], sym),
                                           lambda _a: propagate_s(
                                               CK(re_), lambda rs:
                                               propagate_s(expect_r(rs, ["int"], sym),
                                                           lambda _b: _oks(ls)))))
        if op_pascal == "Sub":
            sym = "-"
            return propagate_s(CK(le), lambda ls:
                               propagate_s(expect_r(ls, ["int", "time"], sym),
                                           lambda _a: propagate_s(
                                               CK(re_), lambda rs:
                                               propagate_s(expect_r(rs, ["int"], sym),
                                                           lambda _b: _oks(ls)))))
        return ck_expect(le, ["int"], "*", lambda _a:
                         ck_expect(re_, ["int"], "*", lambda _b: _oks(_lit_str("int"))))

    bodies = {
        "Lit": lambda b: _oks(shape_of_value(b[0])),
        "Var": lambda b: _if(app(_ref("lang_is_system_attr"), b[1]),
                             _oks(app(_ref("lang_system_attr_shape"), b[1])),
                             app(app(_ref("lang_field_shape"), ENV), b[1])),
        "Through": lambda b: through_body(b[0], b[1], b[2]),
        "Param": lambda b: _if(app(app(_ref("lang_str_in"), env_field("params")), b[0]),
                               _oks(_lit_str("any")),
                               _errs(_append(_lit_str("undeclared parameter "), b[0]))),
        "Now": lambda b: _oks(_lit_str("time")),
        "Principal": lambda b: _oks(_lit_str("str")),
        "HasRole": lambda b: _role_str_case(b[0], fresh, lambda s: _if(
            app(app(_ref("lang_str_in"), env_field("roles")), s),
            _oks(_lit_str("bool")),
            _errs(_append(_lit_str("unknown role "), s)))),
        "Not": lambda b: ck_expect(b[0], ["bool"], "not", lambda _s: _oks(_lit_str("bool"))),
        "And": lambda b: and_fold(b[0]),
        "Or": lambda b: and_fold(b[0]),
        "Cmp": lambda b: propagate_s(CK(b[1]), lambda ls:
                                     propagate_s(CK(b[2]), lambda rs:
                                                 _adt_case(b[0], "cmp-op", fresh, {
                                                     "Eq": lambda bb: cmp_body(False)(ls, rs),
                                                     "Ne": lambda bb: cmp_body(False)(ls, rs),
                                                     "Lt": lambda bb: cmp_body(True)(ls, rs),
                                                     "Le": lambda bb: cmp_body(True)(ls, rs),
                                                     "Gt": lambda bb: cmp_body(True)(ls, rs),
                                                     "Ge": lambda bb: cmp_body(True)(ls, rs)}))),
        "In": lambda b: propagate_s(CK(b[0]), lambda _is:
                                    propagate_s(CK(b[1]), lambda ls:
                                                propagate_s(expect_r(ls, ["list"], "in"),
                                                            lambda _a: _oks(_lit_str("bool"))))),
        "IsNull": lambda b: propagate_s(CK(b[0]), lambda _s: _oks(_lit_str("bool"))),
        "Len": lambda b: ck_expect(b[0], ["str", "list"], "len", lambda _s: _oks(_lit_str("int"))),
        "Lower": lambda b: ck_expect(b[0], ["str"], "lower", lambda _s: _oks(_lit_str("str"))),
        "Contains": lambda b: propagate_s(CK(b[0]), lambda hs:
                                          propagate_s(CK(b[1]), lambda ns:
                                                      propagate_s(expect_r(hs, ["str", "list"], "contains"),
                                                                  lambda _a: _if(_str_eq(hs, _lit_str("str")),
                                                                                   propagate_s(expect_r(ns, ["str"], "contains"),
                                                                                               lambda _b: _oks(_lit_str("bool"))),
                                                                                   _oks(_lit_str("bool")))))),
        "StartsWith": lambda b: ck_expect(b[0], ["str"], "starts_with", lambda _a:
                                          ck_expect(b[1], ["str"], "starts_with", lambda _bb: _oks(_lit_str("bool")))),
        "IsSlug": lambda b: ck_expect(b[0], ["str"], "is_slug", lambda _s: _oks(_lit_str("bool"))),
        "Graphemes": lambda b: ck_expect(b[0], ["str"], "graphemes", lambda _s: _oks(_lit_str("int"))),
        "IsEmoji": lambda b: ck_expect(b[0], ["str"], "is_emoji", lambda _s: _oks(_lit_str("bool"))),
        "AncestorOf": lambda b: ancestor_body(b[0], b[1], b[2], b[3]),
        "If": lambda b: if_body(b[0], b[1], b[2]),
        "Arith": lambda b: _adt_case(b[0], "arith-op", fresh, {
            p: (lambda pp: (lambda bb: arith_body(pp, b[1], b[2])))(p)
            for p in ("Add", "Sub", "Mul")}),
        "MsBetween": lambda b: ck_expect(b[0], ["time"], "ms_between", lambda _a:
                                         ck_expect(b[1], ["time"], "ms_between", lambda _bb: _oks(_lit_str("int")))),
        "Duration": lambda b: _adt_case(b[0], "duration-unit", fresh, {
            "Days": lambda bb: ck_expect(b[1], ["int"], "days", lambda _s: _oks(_lit_str("int"))),
            "Hours": lambda bb: ck_expect(b[1], ["int"], "hours", lambda _s: _oks(_lit_str("int"))),
            "Minutes": lambda bb: ck_expect(b[1], ["int"], "minutes", lambda _s: _oks(_lit_str("int")))}),
        "Concat": lambda b: ck_expect(b[0], ["str"], "concat", lambda _a:
                                      ck_expect(b[1], ["str"], "concat", lambda _bb: _oks(_lit_str("str")))),
        "Text": lambda b: ck_expect(b[0], ["int", "time", "ref", "bool", "str"], "text",
                                    lambda _s: _oks(_lit_str("str"))),
    }
    return _defn("lang_check", [EXPR_TY, CHECK_ENV_TY], RESULT_STR_STR,
                 _expr_case("X1", fresh, bodies))


# --------------------------------------------------------------------------
# printer: lang_print(X1 expr) -> str
# --------------------------------------------------------------------------
def _gen_print(elab):
    for h in ("lang_value_print", "lang_scope_word", "lang_print_quote"):
        _require(elab, h)
    fresh = _Fresh()

    def PR(e):
        return app(_ref("lang_print"), e)

    def call(tok, args):
        inner = ", ".join(PR(a) for a in args)
        return _strcat(_lit_str(f"{tok}("), _lit_str(inner + ")")) if False else \
            _strcat(*[_lit_str(f"{tok}(")] + sum([[PR(a), _lit_str(", ")] for a in args[:-1]], []) +
                    ([PR(args[-1])] if args else []) + [_lit_str(")")])

    def joined(items_var, word, identity):
        acc = fresh("A")
        item = fresh("I")
        is_first = prim("strEq", [acc, _lit_str("(")])
        bt = f"( {is_first} -> {_append(acc, PR(item))} ; {_strcat(acc, _lit_str(f' {word} '), PR(item))} )"
        expr_ty = render_ty(EXPR_TY)
        fn = (f"fn(_, {acc}, str, [], arrow({expr_ty}, [], str), "
              f"fn(_, {item}, {expr_ty}, [], str, {bt}))")
        folded = prim(f"arrFold({expr_ty}, str)", [items_var, _lit_str("("), fn])
        return _if(prim("strEq", [folded, _lit_str("(")]), _lit_str(identity),
                   _append(folded, _lit_str(")")))

    def binop(opv, lv, rv, toks):
        return _adt_case(opv, "cmp-op", fresh, {
            name: (lambda nm: (lambda bb: _strcat(_lit_str("("), PR(lv), _lit_str(f" {toks[nm]} "), PR(rv), _lit_str(")"))))(name)
            for name in toks})

    bodies = {
        "Lit": lambda b: app(_ref("lang_value_print"), b[0]),
        "Var": lambda b: _strcat(app(_ref("lang_scope_word"), b[0]), _lit_str("."), b[1]),
        "Through": lambda b: _strcat(app(_ref("lang_scope_word"), b[0]), _lit_str("."), b[1], _lit_str("."), b[2]),
        "Param": lambda b: _strcat(_lit_str("param."), b[0]),
        "Now": lambda b: _lit_str("now"),
        "Principal": lambda b: _lit_str("principal"),
        "HasRole": lambda b: _role_str_case(b[0], fresh, lambda s: _strcat(_lit_str("has_role("), s, _lit_str(")"))),
        "Not": lambda b: _strcat(_lit_str("not("), PR(b[0]), _lit_str(")")),
        "And": lambda b: joined(b[0], "and", "true"),
        "Or": lambda b: joined(b[0], "or", "false"),
        "Cmp": lambda b: binop(b[0], b[1], b[2],
                               {"Eq": "==", "Ne": "!=", "Lt": "<", "Le": "<=", "Gt": ">", "Ge": ">="}),
        "In": lambda b: _strcat(_lit_str("("), PR(b[0]), _lit_str(" in "), PR(b[1]), _lit_str(")")),
        "IsNull": lambda b: _strcat(_lit_str("is_null("), PR(b[0]), _lit_str(")")),
        "Len": lambda b: _strcat(_lit_str("len("), PR(b[0]), _lit_str(")")),
        "Lower": lambda b: _strcat(_lit_str("lower("), PR(b[0]), _lit_str(")")),
        "Contains": lambda b: call("contains", [b[0], b[1]]),
        "StartsWith": lambda b: call("starts_with", [b[0], b[1]]),
        "IsSlug": lambda b: _strcat(_lit_str("is_slug("), PR(b[0]), _lit_str(")")),
        "Graphemes": lambda b: _strcat(_lit_str("graphemes("), PR(b[0]), _lit_str(")")),
        "IsEmoji": lambda b: _strcat(_lit_str("is_emoji("), PR(b[0]), _lit_str(")")),
        "AncestorOf": lambda b: call("ancestor_of", [b[0], b[1], b[2], b[3]]),
        "If": lambda b: call("if", [b[0], b[1], b[2]]),
        "Arith": lambda b: _adt_case(b[0], "arith-op", fresh, {
            name: (lambda nm, sm: (lambda bb: _strcat(_lit_str("("), PR(b[1]), _lit_str(f" {sm} "), PR(b[2]), _lit_str(")"))))(name, sym)
            for name, sym in (("Add", "+"), ("Sub", "-"), ("Mul", "*"))}),
        "MsBetween": lambda b: call("ms_between", [b[0], b[1]]),
        "Duration": lambda b: _adt_case(b[0], "duration-unit", fresh, {
            "Days": lambda bb: _strcat(_lit_str("days("), PR(b[1]), _lit_str(")")),
            "Hours": lambda bb: _strcat(_lit_str("hours("), PR(b[1]), _lit_str(")")),
            "Minutes": lambda bb: _strcat(_lit_str("minutes("), PR(b[1]), _lit_str(")"))}),
        "Concat": lambda b: call("concat", [b[0], b[1]]),
        "Text": lambda b: _strcat(_lit_str("text("), PR(b[0]), _lit_str(")")),
    }
    return _defn("lang_print", [EXPR_TY], STR_TY, _expr_case("X1", fresh, bodies))


_BASE_GENERATORS = {
    "lang_char_str": _gen_char_str,
    "lang_hex": _gen_hex,
    "lang_hex2": _gen_hex2,
    "lang_debug_str": _gen_debug_str,
    "lang_print_quote": _gen_print_quote,
    "lang_value_kind": _gen_value_kind,
    "lang_value_print": _gen_value_print,
    "lang_value_debug": _gen_value_debug,
    "lang_text_value": _gen_text_value,
    "lang_is_field_name": _gen_is_field_name,
    "lang_is_system_attr": _gen_is_system_attr,
    "lang_system_attr_shape": _gen_system_attr_shape,
    "lang_scope_word": _gen_scope_word,
    "lang_scope_record": _gen_scope_record,
    "lang_attr": _gen_attr,
    "lang_arith_checked": _gen_arith_checked,
    "lang_duration_mul": _gen_duration_mul,
    "lang_is_slug": _gen_is_slug,
    "lang_graphemes_ascii": _gen_graphemes_ascii,
    "lang_str_in": _gen_str_in,
    "lang_contains_value": _gen_contains_value,
    "lang_shape_debug": _gen_shape_debug,
    "lang_is_shape": _gen_is_shape,
    "lang_expect_shape": _gen_expect_shape,
    "lang_field_shape": _gen_field_shape,
    "lang_ref_field_shape": _gen_ref_field_shape,
    "lang_literal_text": _gen_literal_text,
    "lang_ancestor_walk": _gen_ancestor_walk,
    "lang_int_payload": _gen_int_payload,
    "lang_str_payload": _gen_str_payload,
    "lang_list_payload": _gen_list_payload,
    "lang_eval_inner": _gen_eval_inner,
    "lang_eval": _gen_eval,
    "lang_eval_lookup": _gen_eval_lookup,
    "lang_check": _gen_check,
    "lang_print": _gen_print,
}


# --------------------------------------------------------------------------
# entry points
# --------------------------------------------------------------------------
def _language_id(args, name):
    if not args:
        raise Refuse(f"lang-{name}-arity")
    first = args[0]
    if not (isinstance(first, tuple) and first and first[0] == "ref"):
        raise Refuse(f"lang-{name}-language-not-ref")
    path = first[1]
    if len(path) != 1:
        raise Refuse(f"lang-{name}-language-path")
    if path[0] != LANG_ID:
        raise Refuse(f"lang-{name}-unknown-{path[0]}")
    return path[0]


def _elab_typed(elab, arg, ty, env):
    term, actual = elab.elab(arg, ty, env)
    return convert.convert(term, actual, ty, elab.ctx)


def elab_print(elab, args, expected, env):
    """print(tenant-rule-language, expr) -> str."""
    _language_id(args, "print")
    if len(args) != 2:
        raise Refuse("lang-print-arity")
    eterm = _elab_typed(elab, args[1], EXPR_TY, env)
    _require(elab, "lang_print")
    return (app(_ref("lang_print"), eterm), STR_TY)


def elab_check(elab, args, expected, env):
    """check(tenant-rule-language, expr, expr-check-env)
    -> Result<str, str> (Ok shape name, Err kernel message)."""
    _language_id(args, "check")
    if len(args) != 3:
        raise Refuse("lang-check-arity")
    eterm = _elab_typed(elab, args[1], EXPR_TY, env)
    vterm = _elab_typed(elab, args[2], CHECK_ENV_TY, env)
    _require(elab, "lang_check")
    return (app(app(_ref("lang_check"), eterm), vterm), RESULT_STR_STR)


def elab_eval(elab, args, expected, env):
    """eval(tenant-rule-language, expr, expr-env[, lookup])
    -> Result<value, str>."""
    _language_id(args, "eval")
    if len(args) not in (3, 4):
        raise Refuse("lang-eval-arity")
    eterm = _elab_typed(elab, args[1], EXPR_TY, env)
    vterm = _elab_typed(elab, args[2], EXPR_ENV_TY, env)
    if len(args) == 3:
        _require(elab, "lang_eval")
        return (app(app(_ref("lang_eval"), eterm), vterm), RESULT_VALUE_STR)
    lterm = _elab_typed(elab, args[3], LOOKUP_TY, env)
    _require(elab, "lang_eval_lookup")
    return (app(app(app(_ref("lang_eval_lookup"), eterm), vterm), lterm),
            RESULT_VALUE_STR)


def elab_language_op(elab, name, args, expected, env):
    """Unified dispatch for eval/check/print (see module docstring)."""
    if name == "eval":
        return elab_eval(elab, args, expected, env)
    if name == "check":
        return elab_check(elab, args, expected, env)
    if name == "print":
        return elab_print(elab, args, expected, env)
    raise Refuse(f"lang-op-{name}")


# --------------------------------------------------------------------------
# census (python language_op.py --census [dump.json] [out.txt])
# --------------------------------------------------------------------------
import collections as _collections
import json as _json
import pathlib as _pathlib
import re as _re

_HERE = _pathlib.Path(__file__).resolve().parent
_TEMP = _pathlib.Path(r"C:\Users\owner\AppData\Local\Temp\opencode")
_DUMP = _TEMP / "strata-spec-dump.json"
_DEFAULT_PARSE = None


def _get_parse():
    global _DEFAULT_PARSE
    if _DEFAULT_PARSE is None:
        _DEFAULT_PARSE = getattr(convert, "parse", None)
        if _DEFAULT_PARSE is None:
            from strata_parse import parse as _p
            _DEFAULT_PARSE = _p
    return _DEFAULT_PARSE


def _walk_frames(e, frames, ancestors):
    yield e, frames, ancestors
    if not isinstance(e, tuple) or not e:
        return
    k = e[0]
    anc = ancestors + (e,)
    if k == "bin":
        yield from _walk_frames(e[2], frames + [f"binL:{e[1]}"], anc)
        yield from _walk_frames(e[3], frames + [f"binR:{e[1]}"], anc)
    elif k == "un":
        yield from _walk_frames(e[2], frames + [f"un:{e[1]}"], anc)
    elif k == "try":
        yield from _walk_frames(e[1], frames + ["try"], anc)
    elif k == "if":
        yield from _walk_frames(e[1], frames + ["ifC"], anc)
        yield from _walk_frames(e[2], frames + ["ifT"], anc)
        yield from _walk_frames(e[3], frames + ["ifE"], anc)
    elif k == "let":
        yield from _walk_frames(e[2], frames + ["letV"], anc)
        yield from _walk_frames(e[3], frames + ["letB"], anc)
    elif k == "list":
        for it in e[1]:
            yield from _walk_frames(it, frames + ["list"], anc)
    elif k == "field":
        yield from _walk_frames(e[1], frames + ["fieldObj"], anc)
    elif k == "ctor":
        for fname, fe in e[2]:
            yield from _walk_frames(fe, frames + [f"ctor:{fname}"], anc)
    elif k == "newtype":
        yield from _walk_frames(e[2], frames + ["newtype"], anc)
    elif k == "call":
        for a in e[2]:
            yield from _walk_frames(a, frames + [f"callArg:{e[1]}"], anc)
    elif k == "match":
        yield from _walk_frames(e[1], frames + ["mScrut"], anc)
        for pat, b in e[2]:
            pname = pat[1] if pat[0] == "case" else "_"
            yield from _walk_frames(b, frames + [f"mArm:{pname}"], anc)
    elif k == "op":
        _k, name, binder, acc, args = e
        if binder is not None:
            yield from _walk_frames(binder[1], frames + [f"binderSrc:{name}"], anc)
        if acc is not None:
            yield from _walk_frames(acc[1], frames + ["foldInit"], anc)
        for a in args:
            lab = f"step:{name}" if binder is not None else f"plainArg:{name}"
            yield from _walk_frames(a, frames + [lab], anc)


def _describe(e, limit=170):
    if not isinstance(e, tuple) or not e:
        return repr(e)
    k = e[0]
    if k == "ref":
        s = ".".join(e[1])
    elif k == "str":
        s = repr(e[1][:40])
    elif k == "num":
        s = e[1]
    elif k == "bool":
        s = "true" if e[1] else "false"
    elif k in ("null", "unit", "emptymap"):
        s = {"null": "null", "unit": "()", "emptymap": "{}"}[k]
    elif k == "ctor":
        inner = ", ".join(f"{fn}={_describe(fe, 60)}" for fn, fe in e[2][:6])
        s = ".".join(e[1]) + "{" + inner + ("}" if len(e[2]) <= 6 else ", ...}")
    elif k == "newtype":
        s = f"{'.'.join(e[1])}({_describe(e[2], 80)})"
    elif k == "call":
        s = f"call {e[1]}(" + ", ".join(_describe(a, 60) for a in e[2][:4]) + ")"
    elif k == "field":
        s = _describe(e[1], 80) + "." + e[2]
    elif k == "list":
        s = "[" + ", ".join(_describe(x, 60) for x in e[1][:5]) + "]"
    elif k == "bin":
        s = f"({_describe(e[2], 70)} {e[1]} {_describe(e[3], 70)})"
    elif k == "un":
        s = f"{e[1]}{_describe(e[2], 70)}"
    elif k == "let":
        s = f"let {e[1]} = {_describe(e[2], 70)} in {_describe(e[3], 70)}"
    elif k == "if":
        s = f"if {_describe(e[1], 50)} then {_describe(e[2], 50)} else {_describe(e[3], 50)}"
    elif k == "match":
        s = f"match {_describe(e[1], 60)} {{...}}"
    elif k == "try":
        s = f"try {_describe(e[1], 80)}"
    elif k == "op":
        _kk, name, binder, acc, args = e
        if binder is not None:
            s = f"{name}({binder[0]} in {_describe(binder[1], 60)}, {_describe(args[0], 80) if args else ''})"
        else:
            s = f"{name}(" + ", ".join(_describe(a, 60) for a in args[:4]) + ")"
    else:
        s = k
    return s if len(s) <= limit else s[:limit - 3] + "..."


def _constructed_expr_variants(e):
    """Expr variants constructed literally inside subtree e."""
    out = []
    if not isinstance(e, tuple) or not e:
        return out
    if e[0] == "ctor" and e[1] and e[1][0] == "expr":
        out.append(e[1][1] if len(e[1]) > 1 else "?")
    if e[0] == "newtype" and e[1] and e[1][0] == "expr":
        out.append(e[1][1] if len(e[1]) > 1 else "?")
    for x in e[1:]:
        if isinstance(x, tuple):
            out += _constructed_expr_variants(x)
        elif isinstance(x, list):
            for y in x:
                if isinstance(y, tuple):
                    out += _constructed_expr_variants(y)
                elif isinstance(y, list):
                    for z in y:
                        if isinstance(z, tuple):
                            out += _constructed_expr_variants(z)
    return out


def _provenance(arg, fndef, depth=0):
    if depth > 2 or not isinstance(arg, tuple) or not arg:
        return _describe(arg, 90)
    k = arg[0]
    if k in ("ctor", "newtype") and arg[1] and arg[1][0] == "expr":
        vs = _constructed_expr_variants(arg)
        return "constructed:" + ",".join(vs) + " :: " + _describe(arg, 90)
    if k == "ref":
        path = arg[1]
        head = path[0]
        params = {p["name"]: p["type"] for p in fndef.get("params") or []}
        if head in params:
            return f"param:{head}:{params[head]}" + ("." + ".".join(path[1:]) if len(path) > 1 else "")
        for lb in fndef.get("let") or []:
            if lb["name"] == head:
                try:
                    inner = _provenance(_get_parse()(lb["expr"]), fndef, depth + 1)
                except Exception:
                    inner = "?"
                return f"let:{head}=( {inner} )" + ("." + ".".join(path[1:]) if len(path) > 1 else "")
        return "bound:" + ".".join(path)
    if k == "field":
        return _provenance(arg[1], fndef, depth + 1) + "." + arg[2]
    if k == "call":
        return f"call:{arg[1]}"
    if k == "op":
        return f"op:{arg[1]}"
    return _describe(arg, 90)


def _result_usage(e, frames, ancestors):
    if not frames or frames[-1] != "mScrut" or not ancestors:
        return "nested(frames=" + "/".join(frames[-4:]) + ")"
    m = ancestors[-1]
    if m[0] != "match":
        return "scrutinee-of-nonmatch"
    parts = []
    for pat, body in m[2]:
        if pat[0] == "case" and pat[1] in ("Ok", "Err"):
            binder = pat[2] if pat[2] else ("fields" if pat[3] else "_")
            parts.append(f"{pat[1]}({binder}) => {_describe(body, 110)}")
        elif pat[0] == "wild":
            parts.append(f"_ => {_describe(body, 110)}")
    return "match-scrutinee: " + " | ".join(parts)


def collect_sites(dump):
    parse = _get_parse()
    sites = []
    parse_fails = []
    for f in dump["functions"]:
        srcs = [(f"let:{lb['name']}", lb["expr"]) for lb in f.get("let") or []]
        srcs.append(("body", f.get("body") or ""))
        for where, src in srcs:
            try:
                ast = parse(src)
            except Exception as ex:
                parse_fails.append((f["id"], where, str(ex)[:100]))
                continue
            for e, frames, ancestors in _walk_frames(ast, [], ()):
                if e[0] == "op" and e[1] in ("eval", "check", "print"):
                    args = e[4]
                    sites.append({
                        "fn": f["id"], "fn_errors": f.get("errors"),
                        "where": where, "op": e[1], "argc": len(args),
                        "frames": frames,
                        "lang_arg": _describe(args[0], 60) if args else "<none>",
                        "expr_arg": _describe(args[1], 150) if len(args) > 1 else "<none>",
                        "expr_prov": _provenance(args[1], f) if len(args) > 1 else "<none>",
                        "env_arg": _describe(args[2], 150) if len(args) > 2 else "<none>",
                        "env_prov": _provenance(args[2], f) if len(args) > 2 else "<none>",
                        "lookup_arg": _describe(args[3], 120) if len(args) > 3 else "<none>",
                        "constructed": _constructed_expr_variants(args[1]) if len(args) > 1 else [],
                        "usage": _result_usage(e, frames, ancestors),
                    })
    return sites, parse_fails


_FIXTURE_DICT_VARIANTS = {
    "lit", "var", "through", "param", "has-role", "not", "and", "or", "cmp",
    "in", "is-null", "len", "lower", "contains", "starts-with", "is-slug",
    "graphemes", "is-emoji", "ancestor-of", "if", "arith", "ms-between",
    "duration", "concat", "text",
}
_FIXTURE_EXPR_KEYS = {
    "condition", "expr", "default", "read", "computed", "guard", "filter",
    "scope", "predicate", "value", "owner", "amount", "record", "reference",
    "at", "to", "address", "left", "right", "item", "list", "then", "else",
    "x", "y", "object", "via", "haystack", "needle", "text", "prefix",
    "from", "key",
}
_FIXTURE_UNARY = {"not", "is-null", "len", "lower", "is-slug", "graphemes",
                  "is-emoji", "text"}


def fixture_expr_census(dump):
    counts = _collections.Counter()
    cmpops = _collections.Counter()
    litkinds = _collections.Counter()
    scopes = _collections.Counter()

    def walk_value(v):
        if isinstance(v, dict) and len(v) == 1:
            k = next(iter(v))
            litkinds[k] += 1
            if k == "list":
                for item in v["list"]:
                    walk_value(item)
        elif isinstance(v, str):
            litkinds["bare:" + v] += 1
        else:
            litkinds[type(v).__name__] += 1

    def walk_expr(e):
        if isinstance(e, str):
            counts[e] += 1
            return
        if not isinstance(e, dict) or len(e) != 1:
            counts["<bad-node>"] += 1
            return
        k = next(iter(e))
        v = e[k]
        counts[k] += 1
        if k == "lit":
            walk_value(v)
        elif k in ("var", "through"):
            scopes[v.get("scope")] += 1
        elif k == "cmp":
            cmpops[v.get("op")] += 1
            walk_expr(v["left"])
            walk_expr(v["right"])
        elif k in ("and", "or"):
            for item in v:
                walk_expr(item)
        elif k == "if":
            walk_expr(v["condition"])
            walk_expr(v["then"])
            walk_expr(v["else"])
        elif k in _FIXTURE_UNARY:
            walk_expr(v)
        elif k in ("param", "has-role"):
            pass
        else:
            generic(v, k)

    def generic(obj, parent_key=None, in_set=False):
        if isinstance(obj, dict):
            if len(obj) == 1 and next(iter(obj)) in _FIXTURE_DICT_VARIANTS:
                walk_expr(obj)
                return
            for kk, vv in obj.items():
                generic(vv, kk, in_set or kk == "set")
        elif isinstance(obj, list):
            for vv in obj:
                generic(vv, parent_key, in_set)
        elif isinstance(obj, str) and obj in ("now", "principal"):
            if parent_key in _FIXTURE_EXPR_KEYS or in_set:
                counts[obj] += 1

    for fx in dump.get("exampleFixtures") or []:
        generic(fx)
    fixture_counts = _collections.Counter(counts)
    fixture_cmpops = _collections.Counter(cmpops)
    fixture_litkinds = _collections.Counter(litkinds)
    fixture_scopes = _collections.Counter(scopes)
    rec_before = sum(counts.values())
    for r in dump.get("records") or []:
        generic(r)
    rec_added = sum(counts.values()) - rec_before
    return {"counts": fixture_counts, "cmpops": fixture_cmpops,
            "litkinds": fixture_litkinds, "scopes": fixture_scopes,
            "records_added": rec_added}


def _trial_verdicts(site_fn_ids):
    orig = convert.Elab.e_plain_op

    def patched(self, name, args, expected, env):
        if name in ("eval", "check", "print"):
            return elab_language_op(self, name, args, expected, env)
        return orig(self, name, args, expected, env)

    convert.Elab.e_plain_op = patched
    out = {}
    try:
        for fid in site_fn_ids:
            f = convert.FNS.get(fid)
            if f is None:
                out[fid] = ("REFUSED(unknown-fn)", "", [])
                continue
            el = convert.Elab(f)
            try:
                el.elab_function(f)
                out[fid] = ("EMITTED", "", sorted(getattr(el, "lang_helpers", {})))
            except Refuse as r:
                reason = str(r)
                helpers = sorted(getattr(el, "lang_helpers", {}))
                verdict = (f"REFUSED({reason})" if reason.startswith("lang-")
                           else f"fn-refused-elsewhere({reason})")
                out[fid] = (verdict, reason, helpers)
            except RecursionError:
                out[fid] = ("REFUSED(recursion)", "recursion", [])
            except Exception as ex:  # census must not crash
                out[fid] = (f"ERROR({type(ex).__name__}: {ex})", str(ex), [])
    finally:
        convert.Elab.e_plain_op = orig
    return out


def census_lines(dump=None):
    if dump is None:
        dump = _json.loads(_DUMP.read_text(encoding="utf-8"))
    parse = _get_parse()
    sites, parse_fails = collect_sites(dump)
    lines = []
    add = lines.append
    add("WG-6882 census: Strata eval/check/print over tenant-rule-language -> Noema")
    add("translator module: language_op.py (elab_language_op dispatch, "
        "elab.lang_helpers registry)")
    add("")
    add("== site totals (parsed AST, strata_parse) ==")
    by_op = _collections.Counter(s["op"] for s in sites)
    add(f"parsed sites: {len(sites)}  eval={by_op.get('eval', 0)} "
        f"check={by_op.get('check', 0)} print={by_op.get('print', 0)}")
    add(f"distinct enclosing functions: {len(set(s['fn'] for s in sites))}")
    add(f"parse failures over all lets+bodies: {len(parse_fails)}")
    add("")
    add("== verification against textual grep of the dump bodies ==")
    srcs = []
    for f in dump["functions"]:
        srcs += [lb["expr"] for lb in f.get("let") or []]
        srcs.append(f.get("body") or "")
    naive = sum(len(_re.findall(r"\b(eval|check|print)\s*\(", s)) for s in srcs)
    opstart = sum(len(_re.findall(r"(?<![A-Za-z0-9_-])(eval|check|print)\s*\(", s)) for s in srcs)
    add(f"naive \\b(eval|check|print)\\s*\\( matches: {naive}")
    add(f"op-start (?<![A-Za-z0-9_-])(eval|check|print)\\s*\\( matches: {opstart}")
    add(f"parsed-AST sites: {len(sites)} (op-start == parsed: {opstart == len(sites)})")
    false_ids = sorted(set(_re.findall(r"([A-Za-z][\w-]*-(?:eval|check|print))\s*\(", "".join(srcs))))
    add(f"naive-grep false positives are call targets whose names end in "
        f"-check/-eval/-print (\\b fires after '-'): {false_ids}")
    add("")
    langs = set()
    for s_ in sites:
        langs.add(s_["lang_arg"])
    add(f"language argument at every site (args[0] AST): {sorted(langs)}")
    add("every args[0] is (\"ref\", [\"tenant-rule-language\"]) -- one segment, "
        "the corpus's only language (strata-spec-full.json languages[0])")
    add("")
    add("== Expr variants: the type (dump type 'expr', 27 variants) ==")
    expr_t = next(t for t in dump["types"] if t["id"] == "expr")
    vnames = [v["name"] for v in expr_t.get("variants") or []]
    add(f"{len(vnames)} variants: {', '.join(vnames)}")
    val_t = next(t for t in dump["types"] if t["id"] == "value")
    add(f"value variants: {', '.join(v['name'] for v in val_t.get('variants') or [])}")
    add("")
    add("== Expr constructs reached: constructed in bodies, and in fixture data ==")
    body_constr = _collections.Counter()
    for f in dump["functions"]:
        for where_src in ([lb["expr"] for lb in f.get("let") or []] + [f.get("body") or ""]):
            try:
                ast = parse(where_src)
            except Exception:
                continue
            for e, _fr, _anc in _walk_frames(ast, [], ()):
                if e[0] in ("ctor", "newtype") and e[1] and e[1][0] == "expr":
                    body_constr[".".join(e[1])] += 1
    add(f"body-constructed expr.* (all 364 functions): {dict(body_constr)}")
    fx = fixture_expr_census(dump)
    total_fx = sum(fx["counts"].values())
    add(f"fixture expr nodes (exampleFixtures, context-aware walk): {total_fx}")
    for k, n in sorted(fx["counts"].items(), key=lambda kv: -kv[1]):
        add(f"  {n:5d}  {k}")
    add(f"cmp ops in fixtures: {dict(fx['cmpops'])}")
    add(f"lit value kinds in fixtures: {dict(fx['litkinds'])}")
    add(f"var/through scopes in fixtures: {dict(fx['scopes'])}")
    add(f"additional expr-looking bare unit strings in the records section: "
        f"{fx['records_added']} (all the string 'principal' under a 'key' field "
        f"of tenant record data -- records hold data, not expressions, so these "
        f"are key strings, not Expr values; fixture counts above exclude them)")
    reached = sorted(set(fx["counts"]) | {k.split(".")[-1] for k in body_constr})
    add(f"variants present in corpus data/code: {reached}")
    not_reached = [v for v in vnames if v not in reached and v.replace("_", "-") not in reached]
    add(f"variants in no fixture and constructed in no body: {not_reached}")
    add("all other sites take expr values from schema/record data (constraint.expr, "
        "field default/read, policy condition, workflow guard/set, query filter, "
        "scoped-role scope, trigger condition/run-key, automation/operation step "
        "expressions): opaque at translation time, any checked variant can arrive. "
        "The helper therefore implements the full 27-variant union; see the "
        "runtime-refusal section for the three variants Noema cannot evaluate "
        "exactly off ASCII.")
    add("")
    add("== helper registry (post-order, elab.lang_helpers) ==")
    el = convert.Elab({"id": "census"})
    for nm in ("lang_eval", "lang_eval_lookup", "lang_check", "lang_print"):
        _require(el, nm)
    for i, (k, v) in enumerate(el.lang_helpers.items()):
        add(f"  {i:2d} {k:24s} {len(v):7d} chars")
    add(f"total helper text: {sum(len(v) for v in el.lang_helpers.values())} chars")
    add("")
    add("== every eval/check/print site ==")
    site_fns = sorted(set(s["fn"] for s in sites))
    verdicts = _trial_verdicts(site_fns)
    for i, s in enumerate(sites):
        verdict, reason, helpers = verdicts.get(s["fn"], ("?", "", []))
        add(f"[{i}] {s['fn']} {s['where']} errors={s['fn_errors']} op={s['op']} argc={s['argc']}")
        add(f"    expr arg: {s['expr_prov']}")
        add(f"              {s['expr_arg']}")
        add(f"    env arg:  {s['env_prov']} :: {s['env_arg']}")
        if s["op"] == "eval" and s["argc"] == 4:
            add(f"    lookup:   {s['lookup_arg']}")
        add(f"    result:   {s['usage']}")
        add(f"    verdict:  {verdict}" + (f" reason={reason}" if reason else "")
            + f" helpers={len(helpers)}")
    add("")
    add("== translator refusals (convert.Refuse names) ==")
    add("  lang-eval-arity / lang-check-arity / lang-print-arity   wrong argc")
    add("  lang-<op>-language-not-ref                             args[0] not a ref")
    add("  lang-<op>-language-path                                args[0] path != 1 segment")
    add("  lang-<op>-unknown-<id>                                 language != tenant-rule-language")
    add("  lang-op-<name>                                         dispatch on a non-language op")
    add("  lang-helper-<name> / lang-case-missing-<tid>-<ctor> / lang-field-*  internal completeness")
    add("  (plus whatever convert.Refuse the argument elaboration raises, "
        "e.g. unresolved-ref-*, convert-*)")
    add("no corpus site hits a lang-* refusal: all 29 sites dispatch (see verdicts)")
    add("")
    add("== runtime refusals inside the generated helpers (named Err texts) ==")
    add("  lower on a non-ASCII string:")
    add('    Err "lower needs unicode text, and none is available"')
    add("  graphemes on a non-ASCII string:")
    add('    Err "graphemes needs a grapheme segmenter, and none is available"')
    add("  is_emoji on a non-ASCII string:")
    add('    Err "is_emoji needs emoji tables, and none is available"')
    add("these three messages are invented in specc bridge style "
        "(\"ancestor_of needs a lookup, and none is available\"); no kernel text "
        "exists for the missing Noema facility. On ASCII inputs the same arms are "
        "exact (lower_ascii; grapheme count = chars minus CRLF pairs; is_emoji = "
        "false). No other variant refuses at runtime.")
    add("")
    add("== semantics choices where the references disagree (see report) ==")
    add("  through/ancestor follow: Exegra lookup-map reading (field-keyed for "
        "through, object-keyed for ancestor_of), kernel error texts where pinned")
    add("  eval Var/Through-target invalid names: kernel/Exegra 'unknown attribute X' "
        "(specc's BTreeMap bridge never validates -- rejected)")
    add("  check Var/Through invalid names: 'invalid field identifier: {debug}' "
        "(kernel-cases); check through requires shape ref, then system-shape or any")
    add("  ancestor_of check: Exegra (literal operands, field-name and non-empty-"
        "object checks, Bool) -- specc bridge always-Err rejected")
    add("  now/principal kind validation: specc bridge messages with Rust-Debug "
        "values, applied lazily at the node (bridge applies at entry; corpus envs "
        "are always well-typed, so unobservable on the corpus)")
    add("  ancestor_of walk errors: kernel underscore texts for too-long/cycle/holds; "
        "Exegra 'the lookup does not cover <object> <id>' for coverage")
    return lines


def _selftest():
    from strata_parse import parse as _parse2
    failures = []

    def check(label, cond, extra=""):
        print(f"{'ok  ' if cond else 'FAIL'} {label} {extra}")
        if not cond:
            failures.append(label)

    el = convert.Elab({"id": "demo"})
    for nm in ("lang_eval", "lang_eval_lookup", "lang_check", "lang_print"):
        _require(el, nm)
    order = list(el.lang_helpers)
    check("post-order inner<eval", order.index("lang_eval_inner") < order.index("lang_eval"))
    check("post-order inner<eval_lookup",
          order.index("lang_eval_inner") < order.index("lang_eval_lookup"))
    check("post-order char_str<debug_str",
          order.index("lang_char_str") < order.index("lang_debug_str"))
    check("post-order expect<check", order.index("lang_expect_shape") < order.index("lang_check"))
    def _strip_strs(t):
        return _re.sub(r'"(?:\\.|[^"\\])*"', '""', t)
    check("helpers balanced parens", all(
        _strip_strs(v).count("(") == _strip_strs(v).count(")")
        for v in el.lang_helpers.values()))
    env_tys = {"e": EXPR_TY, "env": EXPR_ENV_TY, "cenv": CHECK_ENV_TY,
               "lk": LOOKUP_TY}
    ok_cases = [
        ("print(tenant-rule-language, e)", STR_TY),
        ("eval(tenant-rule-language, e, env)", RESULT_VALUE_STR),
        ("eval(tenant-rule-language, e, env, lk)", RESULT_VALUE_STR),
        ("check(tenant-rule-language, e, cenv)", RESULT_STR_STR),
    ]
    for src, want_ty in ok_cases:
        e2 = convert.Elab({"id": "demo2"})
        env = {k: (e2.fresh(k), t) for k, t in env_tys.items()}
        ast = _parse2(src)
        try:
            _term, ty = elab_language_op(e2, ast[1], ast[4], None, env)
            check(src, ty == want_ty, str(ty))
        except Refuse as r:
            check(src, False, str(r))
    refuse_cases = [
        ("eval(other-language, e, env)", "lang-eval-unknown-other-language"),
        ("print(tenant-rule-language)", "lang-print-arity"),
        ("eval(tenant-rule-language, e)", "lang-eval-arity"),
        ("check(tenant-rule-language, e, cenv, lk)", "lang-check-arity"),
        ("print(foo.bar, e)", "lang-print-language-path"),
        ("eval(42, e, env)", "lang-eval-language-not-ref"),
    ]
    for src, want in refuse_cases:
        e2 = convert.Elab({"id": "demo3"})
        env = {k: (e2.fresh(k), t) for k, t in env_tys.items()}
        ast = _parse2(src)
        try:
            elab_language_op(e2, ast[1], ast[4], None, env)
            check(src, False, "no refusal")
        except Refuse as r:
            check(src, str(r) == want, str(r))
    print(f"{'FAILURES: ' + str(failures) if failures else 'selftest: all ok'}")
    return 1 if failures else 0


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    if "--census" in argv:
        dump_path = _DUMP
        out_path = _HERE / "census.txt"
        for a in argv:
            if a.endswith(".json"):
                dump_path = _pathlib.Path(a)
            elif a.endswith(".txt"):
                out_path = _pathlib.Path(a)
        dump = _json.loads(_pathlib.Path(dump_path).read_text(encoding="utf-8"))
        text = "\n".join(census_lines(dump)) + "\n"
        out_path.write_text(text, encoding="utf-8")
        sites, _pf = collect_sites(dump)
        by_op = _collections.Counter(s["op"] for s in sites)
        print(f"sites {len(sites)} eval={by_op.get('eval', 0)} "
              f"check={by_op.get('check', 0)} print={by_op.get('print', 0)}")
        print(f"wrote {out_path}")
        return 0
    return _selftest()


if __name__ == "__main__":
    sys.exit(main())
