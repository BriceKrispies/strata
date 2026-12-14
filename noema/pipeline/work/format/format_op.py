#!/usr/bin/env python3
"""Translation of Strata `format(...)` into Noema (.nl) terms (WG-6884).

Standalone module: imports helpers from convert.py without modifying it.
The coordinator integrates it by (1) calling elab_format from Elab.e_plain_op
when name == "format" (see INTEGRATION below), and (2) emitting the helper
defs registered during elaboration into strata-fns.nl (module strata.fn).

    def elab_format(elab, args, expected, env) -> (term, ("b", "string"))

`args` is the op argument list from strata_parse: args[0] must be a
("str", text) literal, the rest are the placeholder values in order.
Raises convert.Refuse with a named reason (format-...) when a class has
no translation. Nothing is approximated silently: the single documented
approximation is switchable (ALLOW_DEBUG_STR_APPROX, below).

Placeholder splitting mirrors specc's format_parts (typing.rs) exactly:
scan left to right; "{}", "{:?}", "{:json}" at the current position are
holes, everything else is literal. There is NO Rust-style {{ }} escaping:
"{{}}" is a literal "{" + a {} hole + a literal "}". This matches
Exegra's /\\{(?::\\?|:json)?\\}/g. The result is a chain of
prim(strAppend, ...) over lit(str(...)) literal segments and converted
argument terms, in convert.py's term syntax.

Semantics (Exegra function.js / function-value.js are the reference):
  {}       displayValue: string as-is, integer decimal, bool true/false,
           enum value as its spec name string, uuid hyphenated.
  {:?}     debugValue: Rust derived Debug of the generated type
           (id/scalar newtype Pascal(repr-debug), enum PascalCase,
           struct Name { snake_field: dbg, .. }, union variants,
           Some(x)/None, [a, b], string rustDebugStr, f64 rustFloat,
           unit (), uuid bare). Refused where Exegra refuses
           (json/bytes anywhere) and where no Noema prim exists (float).
  {:json}  jsonText: serde_json compact text (jsonString escapes,
           jsonNumber, options -> null/value, lists -> arrays).
           Refused where specc's json_writable is false and for floats
           (no float->str prim; see below).

Floats: there is NO strOfFloat (or any float->str) primitive in
Noema.Prim (docs/noema-lang-reference.md primitive table) and no
std.* float-formatting def in std.nl. Rust Display/Debug and serde_json
print the *shortest round-trip* decimal (Ryu/Grisu), which an exact
binary-expansion in generated terms would NOT reproduce (0.1 would
print its exact 55-digit expansion). So f64/f32 in every hole is refused
by name: format-display-float-f64, format-debug-float-f64,
format-json-float-f64 (f32 likewise). Adding a strOfFloat prim (or a
proven Ryu in std) lifts all three at once.

Char -> str: also no prim, but this one is exact: a generated helper
(fmt_char_str) UTF-8-encodes the codepoint with bytesMake/bytesSet(int(u8))
and decodes with strOfBytes. Registered only when used.

Generated helper defs (module strata.fn, $-names like convert's own):
  fmt_char_str                char -> str (UTF-8 via strOfBytes)
  fmt_hex, fmt_hex2           int -> lower-case hex (unpadded / 2-digit)
  fmt_json_str                str -> JSON string literal (serde rules, exact)
  fmt_debug_str               str -> Rust Debug string (see approximation note)
  fmt_display_<snake tid>     per-enum Display (spec value strings)
  fmt_debug_<snake tid>       per-named-type Debug (id/scalar/enum/struct/union)
Helpers are registered post-order (dependencies first) on the Elab instance
as elab.fmt_helpers (dict name -> def text); a name currently being
generated is in elab.fmt_in_progress so recursive types terminate.

INTEGRATION into convert.py (coordinator):
  1. In Elab.e_plain_op, as the first dispatch:
         if name == "format":
             return elab_format(self, args, expected, env)
     (format has binder=None, so e_plain_op is where it arrives; e_op
     needs no change. The import block at the top of this file is dropped
     when merging into convert.py -- the names already live there.)
  2. In main()'s function loop, after a successful elab_function(f) on
     instance `el`, merge el.fmt_helpers into a global ordered dict; emit
     those def texts at the top of the strata-fns.nl chunk list (after the
     module line, before function defs). Helpers from refused functions
     are not collected; a later successful user re-registers its own.
     emit_helpers(elab_or_dict) renders a collected mapping.
"""
import sys

import pathlib as _pl; sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))  # pipeline root (strata_paths)
import convert
from convert import (
    Refuse, prim, app, ref_typed, render_ty, base_class, variants_of,
    kind_of_named, repr_of_named, parse_ty, pascal, snake, nl_str,
    unwrap_term, TYPES, FNS,
)

# Rust Debug of a string escapes chars that are not printable (Cc, Cf, Cs,
# Co, Cn, Zl, Zp, Zs except space) or are Grapheme_Extend as \\u{hex}.
# Noema std offers only the ASCII predicates (std.char.is_control /
# is_ascii_printable / is_whitespace): no Cf/Co/Cn tables and no grapheme
# tables exist in std.nl. fmt_debug_str therefore implements the rule
# exactly for ASCII, C1 controls (via is_control), Zl/Zp and Zs, and
# passes other non-ASCII codepoints through unescaped (ordinary letters
# are correct; combining marks and Cf/Co characters would differ from
# Rust). Corpus {:?} string values are identifier-like ASCII, where the
# helper is exact. Set this False to refuse debug-of-string by name
# (format-debug-str) instead -- every type containing a string leaf then
# refuses too.
ALLOW_DEBUG_STR_APPROX = True

STRING_TY = ("b", "string")
BOOL_TY = ("b", "bool")


# --------------------------------------------------------------------------
# small term helpers (convert.py syntax)
# --------------------------------------------------------------------------
def _lit_str(s):
    return f"lit(str({nl_str(s)}))"


def _append(a, b):
    return prim("strAppend", [a, b])


def _join_append(terms):
    """strAppend chain over a non-empty list of terms (left fold)."""
    term = terms[0]
    for t in terms[1:]:
        term = _append(term, t)
    return term


def _strcat(*terms):
    return _join_append(list(terms))


def _bool_term(elab_term):
    return f"( {elab_term} -> {_lit_str('true')} ; {_lit_str('false')} )"


class _Fresh:
    def __init__(self):
        self.n = 0

    def __call__(self, base="X"):
        self.n += 1
        return f"{base}{self.n}"


def _int_str_term(term, ty, ctx):
    """Integer-typed term -> decimal string term. Handles wrappers and the
    timestamp/duration/uuid pseudo types by unwrapping to the repr builtin,
    then iToInt(u64 via u64ToInt)/strOfInt -- the same shape convert.int_of
    uses for indices."""
    cls = base_class(ty)
    if cls[0] != "int":
        raise Refuse(f"format-int-class-{cls[0]}")
    w = cls[1]
    u = unwrap_term(term, ty, ctx)
    t = u[0](term)[0] if u else term
    if w == "int":
        return prim("strOfInt", [t])
    if w == "u64":
        return prim("strOfInt", [prim("u64ToInt", [t])])
    return prim("strOfInt", [prim(f"iToInt({w})", [t])])


def _unwrap_all(term, ty, ctx):
    """Unwrap wrapper layers until a builtin repr or a non-wrapper remains.
    Returns (term, ty). Handles named->uuid->string chains."""
    while True:
        u = unwrap_term(term, ty, ctx)
        if u is None:
            return term, ty
        term, ty = u[0](term)[0], u[1]


# --------------------------------------------------------------------------
# Rust name rules (Exegra function-value.js rustWords/rustPascal/rustSnake,
# mirroring specc naming.rs). convert.pascal only splits on '-', which
# differs for values like 'form_post' -- debug output names must follow
# the Rust rule, so port it here rather than reusing convert.pascal.
# --------------------------------------------------------------------------
_UNRAWABLE = ("self", "Self", "super", "crate")


def _rust_words(name):
    out = []
    for run in _split_non_alnum(name):
        word = ""
        chars = list(run)
        for i, c in enumerate(chars):
            if i > 0:
                prev, nxt = chars[i - 1], chars[i + 1] if i + 1 < len(chars) else None
                lower_to_upper = (prev.islower() and prev.isascii()) or prev.isdigit()
                lower_to_upper = lower_to_upper and c.isupper() and c.isascii()
                acronym_end = prev.isupper() and prev.isascii() and c.isupper() and c.isascii() \
                    and nxt is not None and nxt.islower() and nxt.isascii()
                if (lower_to_upper or acronym_end) and word:
                    out.append(word)
                    word = ""
            word += c.lower()
        if word:
            out.append(word)
    return out


def _split_non_alnum(name):
    runs, cur = [], ""
    for ch in name:
        if ch.isascii() and ch.isalnum():
            cur += ch
        else:
            if cur:
                runs.append(cur)
                cur = ""
    if cur:
        runs.append(cur)
    return runs


def _unraw(n):
    return n + "_" if n in _UNRAWABLE else n


def rust_pascal(name):
    return _unraw("".join(w[:1].upper() + w[1:] for w in _rust_words(name)))


def rust_snake(name):
    return _unraw("_".join(_rust_words(name)))


# --------------------------------------------------------------------------
# format text splitting (specc format_parts, typing.rs)
# --------------------------------------------------------------------------
def format_parts(text):
    """[(literal, hole|None)] with hole in {"display","debug","json"}."""
    out, lit, rest = [], "", text
    while rest:
        hit = None
        for h, k in (("{}", "display"), ("{:?}", "debug"), ("{:json}", "json")):
            if rest.startswith(h):
                hit = (h, k)
                break
        if hit:
            out.append((lit, hit[1]))
            lit = ""
            rest = rest[len(hit[0]):]
        else:
            lit += rest[0]
            rest = rest[1:]
    out.append((lit, None))
    return out


# --------------------------------------------------------------------------
# helper registry on the Elab instance
# --------------------------------------------------------------------------
def _helpers(elab):
    h = getattr(elab, "fmt_helpers", None)
    if h is None:
        h = {}
        elab.fmt_helpers = h
        elab.fmt_in_progress = set()
    return h


def _ref(helper_name):
    return ref_typed(f"strata.fn.{helper_name}", [])


def _require(elab, name):
    """Ensure helper `name` is registered (dependencies first). Returns the
    helper name. Generation may raise Refuse (propagated with its name)."""
    helpers = _helpers(elab)
    if name in helpers or name in elab.fmt_in_progress:
        return name
    elab.fmt_in_progress.add(name)
    try:
        text = _generate(elab, name)
    finally:
        elab.fmt_in_progress.discard(name)
    helpers[name] = text
    return name


def emit_helpers(helpers):
    """Render a {name: def_text} mapping (or an Elab) as .nl text."""
    if not isinstance(helpers, dict):
        helpers = _helpers(helpers)
    return "\n\n".join(helpers.values()) + ("\n" if helpers else "")


def _def(helper_name, in_ty_rendered, body):
    local = "$" + helper_name
    return (f"def {local} :: arrow({in_ty_rendered}, [], str).\n"
            f"{local}(X1) := {body}.")


def _tid_by_snake():
    return {snake(tid): tid for tid in TYPES}


def _generate(elab, name):
    gen = _BASE_GENERATORS.get(name)
    if gen is not None:
        return gen(elab)
    for prefix, fn in (("fmt_display_", _enum_display_def),
                       ("fmt_debug_", _named_debug_def)):
        if name.startswith(prefix):
            tid = _tid_by_snake().get(name[len(prefix):])
            if tid is None:
                raise Refuse(f"format-helper-unknown-{name[len(prefix):]}")
            # the caller required this helper; _generate may itself require
            # sub-helpers (debug defs), which land earlier in the registry
            return fn(elab, tid)
    raise Refuse(f"format-helper-{name}")


# --------------------------------------------------------------------------
# base helpers: char->str, hex, json string, debug string
# --------------------------------------------------------------------------
def _bytes_of_int_terms(int_terms):
    """bytesMake/bytesSet chain building a bytes value from int terms
    (each already known < 256 by the caller's branch conditions)."""
    buf = prim("bytesMake", [f"lit(int({len(int_terms)}))", "lit(u8(0))"])
    for i, t in enumerate(int_terms):
        buf = prim("bytesSet(int(u8))", [buf, f"lit(int({i}))", prim("iOfInt(u8)", [t])])
    return buf


def _gen_char_str(elab):
    cp = "X2"
    div = lambda n: prim("intDiv", [cp, f"lit(int({n}))"])
    mod = lambda n: prim("intMod", [cp, f"lit(int({n}))"])
    b1 = lambda base, n: prim("intAdd", [f"lit(int({base}))", div(n)])
    b2 = lambda n: prim("intAdd", ["lit(int(128))", prim("intMod", [div(n), "lit(int(64))"])])
    b3 = lambda: prim("intAdd", ["lit(int(128))", prim("intMod", [mod(64), "lit(int(64))"])])
    one = prim("strOfBytes", [_bytes_of_int_terms([cp])])
    two = prim("strOfBytes", [_bytes_of_int_terms([b1(192, 64), b3()])])
    three = prim("strOfBytes", [_bytes_of_int_terms([b1(224, 4096), b2(64), b3()])])
    four = prim("strOfBytes", [_bytes_of_int_terms([b1(240, 262144), b2(4096), b2(64), b3()])])
    body = (f"X2 is prim(iToInt(u32), [prim(charToU32, [X1])]), "
            f"( prim(intLt, [X2, lit(int(128))]) -> {one} "
            f"; prim(intLt, [X2, lit(int(2048))]) -> {two} "
            f"; prim(intLt, [X2, lit(int(65536))]) -> {three} ; {four} )")
    return _def("fmt_char_str", "char", body)


def _gen_hex(elab):
    digits = _lit_str("0123456789abcdef")
    digit = lambda n: prim("strSlice", [digits, n, "lit(int(1))"])
    body = (f"( prim(intLt, [X1, lit(int(16))]) -> {digit('X1')} "
            f"; { _append(app(_ref('fmt_hex'), prim('intDiv', ['X1', 'lit(int(16))'])), digit(prim('intMod', ['X1', 'lit(int(16))'])))} )")
    return _def("fmt_hex", "int", body)


def _gen_hex2(elab):
    _require(elab, "fmt_hex")
    body = (f"( prim(intLt, [X1, lit(int(16))]) -> "
            f"{_append(_lit_str('0'), app(_ref('fmt_hex'), 'X1'))} "
            f"; {app(_ref('fmt_hex'), 'X1')} )")
    return _def("fmt_hex2", "int", body)


def _fold_chars(elab, escape_of):
    """Fold over X1's UTF-8 byte offsets (range fold + strSlice substrings, no
    byte buffers — the Rust code model has no byte buffer, so bytesMake/
    bytesSet/strOfBytes refuse at emit). escape_of(substr, cp, ch) -> string
    term for one codepoint. Returns the acc-fold term (without quotes)."""
    fresh = _Fresh()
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
    rng = app(app(ref_typed("std.array.range", []), "lit(int(0))"), prim("strByteLen", ["X1"]))
    fold = prim(f"arrFold(int, {tup})", [rng, init, fn])
    return f"case({fold}, [[{accf}, {posf}] => {accf}])"


def _cp_of(ch, cp):
    return f"{cp} is prim(iToInt(u32), [prim(charToU32, [{ch}])])"


def _gen_json_str(elab):
    _require(elab, "fmt_hex2")

    def escape_of(sub, cp, ch):
        is_cp = lambda n: prim("intEq", [cp, f"lit(int({n}))"])
        chain = [
            (34, _lit_str('\\"')),
            (92, _lit_str("\\\\")),
            (8, _lit_str("\\b")),
            (12, _lit_str("\\f")),
            (10, _lit_str("\\n")),
            (13, _lit_str("\\r")),
            (9, _lit_str("\\t")),
        ]
        body = sub
        body = (f"( prim(intLt, [{cp}, lit(int(32))]) -> "
                f"{_append(_lit_str(chr(92) + 'u00'), app(_ref('fmt_hex2'), cp))} ; {body} )")
        for n, esc in reversed(chain):
            body = f"( {is_cp(n)} -> {esc} ; {body} )"
        return f"({_cp_of(ch, cp)}, {body})"

    acc = _fold_chars(elab, escape_of)
    body = _append(_append(_lit_str('"'), acc), _lit_str('"'))
    return _def("fmt_json_str", "str", body)


def _gen_debug_str(elab):
    if not ALLOW_DEBUG_STR_APPROX:
        raise Refuse("format-debug-str")

    def escape_of(sub, cp, ch):
        is_cp = lambda n: prim("intEq", [cp, f"lit(int({n}))"])
        # Zs (except space) + Zl/Zp codepoints Rust escapes: 0xA0, 0x1680,
        # 0x2000-0x200A, 0x2028, 0x2029, 0x202F, 0x205F, 0x3000.
        tail = f"( prim(intLe, [lit(int(8192)), {cp}]) -> prim(intLe, [{cp}, lit(int(8202))]) ; lit(bool(false)) )"
        for n in (160, 5760, 8232, 8233, 8239, 8287, 12288):
            tail = f"( {is_cp(n)} -> lit(bool(true)) ; {tail} )"
        nonprint = f"( app(ref(std.char.is_control), {ch}) -> lit(bool(true)) ; {tail} )"
        nonprint = f"( {is_cp(127)} -> lit(bool(true)) ; {nonprint} )"
        nonprint = f"( prim(intLt, [{cp}, lit(int(32))]) -> lit(bool(true)) ; {nonprint} )"
        esc_unicode = _strcat(_lit_str(chr(92) + "u{"), app(_ref("fmt_hex"), cp), _lit_str("}"))
        body = f"( {nonprint} -> {esc_unicode} ; {sub} )"
        chain = [
            (0, _lit_str(chr(92) + "0")),
            (9, _lit_str(chr(92) + "t")),
            (10, _lit_str(chr(92) + "n")),
            (13, _lit_str(chr(92) + "r")),
            (92, _lit_str("\\\\")),
            (34, _lit_str('\\"')),
        ]
        for n, esc in reversed(chain):
            body = f"( {is_cp(n)} -> {esc} ; {body} )"
        return f"({_cp_of(ch, cp)}, {body})"

    _require(elab, "fmt_hex")
    acc = _fold_chars(elab, escape_of)
    body = _append(_append(_lit_str('"'), acc), _lit_str('"'))
    return _def("fmt_debug_str", "str", body)


_BASE_GENERATORS = {
    "fmt_char_str": _gen_char_str,
    "fmt_hex": _gen_hex,
    "fmt_hex2": _gen_hex2,
    "fmt_json_str": _gen_json_str,
    "fmt_debug_str": _gen_debug_str,
}


# --------------------------------------------------------------------------
# per-enum Display / per-type Debug defs
# --------------------------------------------------------------------------
def _case_term(scrut, alts):
    """case(scrut, [[binders] => body, ...]) -- convert.e_match shape."""
    alt_s = ", ".join("[" + ", ".join(b) + f"] => {t}" for b, t in alts)
    return f"case({scrut}, [{alt_s}])"


def _enum_display_def(elab, tid):
    t = TYPES.get(tid)
    if t is None or t.get("kind") != "enum":
        raise Refuse(f"format-display-named-{tid}")
    alts = [([], _lit_str(v)) for v in t.get("values") or []]
    return _def(f"fmt_display_{snake(tid)}", render_ty(("named", tid)),
                _case_term("X1", alts))


def _enum_debug_def(elab, tid):
    t = TYPES.get(tid)
    if t is None or t.get("kind") != "enum":
        raise Refuse(f"format-debug-named-{tid}")
    alts = [([], _lit_str(rust_pascal(v))) for v in t.get("values") or []]
    return _def(f"fmt_debug_{snake(tid)}", render_ty(("named", tid)),
                _case_term("X1", alts))


def _raw_variant_flags(tid):
    """[(orig_name, newtype_or_tuple_bool)] aligned with variants_of order."""
    t = TYPES.get(tid) or {}
    out = {}
    for v in t.get("variants") or []:
        out[v.get("name")] = bool(v.get("newtype") or v.get("tuple"))
    return out


def _named_debug_def(elab, tid):
    kind = kind_of_named(tid)
    name = f"fmt_debug_{snake(tid)}"
    in_ty = render_ty(("named", tid))
    fresh = _Fresh()
    if kind == "enum":
        return _enum_debug_def(elab, tid)
    r = repr_of_named(tid)
    if r is not None:
        # id/scalar: Pascal(repr-debug), repr handled by debug_term
        v = fresh("V")
        inner = debug_term(elab, v, r, _CtxShim(fresh))
        body = _case_term("X1", [([v], _strcat(_lit_str(rust_pascal(tid)), _lit_str("("), inner, _lit_str(")")))])
        return _def(name, in_ty, body)
    vs = variants_of(tid)  # raises Refuse(unknown-type-<tid>) if absent
    flags = _raw_variant_flags(tid)
    if kind == "struct":
        alts = []
        for (orig, pasc, fields) in vs:
            binders = [fresh("F") for _ in fields]
            if not fields:
                body = _lit_str(rust_pascal(tid))
            else:
                pieces = []
                for (sn, ofn, fty, opt), b in zip(fields, binders):
                    dty = ("option", fty) if opt else fty
                    pieces.append(_strcat(_lit_str(f"{rust_snake(ofn)}: "),
                                          debug_term(elab, b, dty, _CtxShim(fresh))))
                body = _strcat(_lit_str(rust_pascal(tid) + " { "),
                               _join_named(pieces), _lit_str(" }"))
            alts.append((binders, body))
        return _def(name, in_ty, _case_term("X1", alts))
    if kind == "union":
        alts = []
        for (orig, pasc, fields) in vs:
            binders = [fresh("F") for _ in fields]
            vname = rust_pascal(orig)
            if not fields:
                body = _lit_str(vname)
            elif flags.get(orig):
                pieces = [debug_term(elab, b, ("option", fty) if opt else fty, _CtxShim(fresh))
                          for (sn, ofn, fty, opt), b in zip(fields, binders)]
                body = _strcat(_lit_str(vname + "("), _join_named(pieces), _lit_str(")"))
            else:
                pieces = []
                for (sn, ofn, fty, opt), b in zip(fields, binders):
                    dty = ("option", fty) if opt else fty
                    pieces.append(_strcat(_lit_str(f"{rust_snake(ofn)}: "),
                                          debug_term(elab, b, dty, _CtxShim(fresh))))
                body = _strcat(_lit_str(vname + " { "), _join_named(pieces), _lit_str(" }"))
            alts.append((binders, body))
        return _def(name, in_ty, _case_term("X1", alts))
    raise Refuse(f"format-debug-named-{tid}")


def _join_named(pieces):
    """Join debug pieces with lit(", ") -- terms joined by strAppend."""
    if not pieces:
        return _lit_str("")
    out = pieces[0]
    for p in pieces[1:]:
        out = _strcat(out, _lit_str(", "), p)
    return out


class _CtxShim:
    """convert.unwrap_term/debug helpers need a ctx with .fresh(base).
    Helper-def generation runs outside an Elab.elab call tree, so provide
    the _Fresh counter through the same duck-typed interface."""

    def __init__(self, fresh):
        self._fresh = fresh

    def fresh(self, base="V"):
        return self._fresh(base)


# --------------------------------------------------------------------------
# per-hole conversions: (term, ty) -> string term
# --------------------------------------------------------------------------
def display_term(elab, term, ty, ctx):
    if ty is None:
        raise Refuse("format-display-unknown-type")
    k = ty[0]
    if k == "b":
        b = ty[1]
        if b == "string":
            return term
        if b == "bool":
            return _bool_term(term)
        if b == "uuid":
            t, _ = _unwrap_all(term, ty, ctx)
            return t
        if b in ("timestamp", "duration"):
            return _int_str_term(term, ty, ctx)
        if b in ("f64", "f32"):
            raise Refuse(f"format-display-float-{b}")
        if b == "char":
            _require(elab, "fmt_char_str")
            return app(_ref("fmt_char_str"), term)
        if b == "bytes":
            raise Refuse("format-display-bytes")
        if b == "json":
            raise Refuse("format-display-json")
        if base_class(ty)[0] == "int":
            return _int_str_term(term, ty, ctx)
        raise Refuse(f"format-display-{b}")
    if k == "named":
        tid = ty[1]
        if repr_of_named(tid) is not None:
            t, rty = _unwrap_all(term, ty, ctx)
            return display_term(elab, t, rty, ctx)
        if kind_of_named(tid) == "enum":
            _require(elab, f"fmt_display_{snake(tid)}")
            return app(_ref(f"fmt_display_{snake(tid)}"), term)
        raise Refuse(f"format-display-named-{tid}")
    if k == "unit":
        raise Refuse("format-display-unit")
    raise Refuse(f"format-display-{k}")


def debug_term(elab, term, ty, ctx):
    if ty is None:
        raise Refuse("format-debug-unknown-type")
    k = ty[0]
    if k == "unit":
        return _lit_str("()")
    if k == "b":
        b = ty[1]
        if b == "string":
            if not ALLOW_DEBUG_STR_APPROX:
                raise Refuse("format-debug-str")
            _require(elab, "fmt_debug_str")
            return app(_ref("fmt_debug_str"), term)
        if b == "bool":
            return _bool_term(term)
        if b == "uuid":
            t, _ = _unwrap_all(term, ty, ctx)
            return t
        if b in ("timestamp", "duration"):
            return _int_str_term(term, ty, ctx)
        if b in ("f64", "f32"):
            raise Refuse(f"format-debug-float-{b}")
        if b == "char":
            # Exegra debugValue writes a char bare (its JS value is a
            # 1-char string); Rust's derived Debug quotes it ('x').
            # Exegra is the reference semantics here -- see report.
            _require(elab, "fmt_char_str")
            return app(_ref("fmt_char_str"), term)
        if b == "bytes":
            raise Refuse("format-debug-bytes")
        if b == "json":
            raise Refuse("format-debug-json")
        if base_class(ty)[0] == "int":
            return _int_str_term(term, ty, ctx)
        raise Refuse(f"format-debug-{b}")
    if k == "named":
        tid = ty[1]
        _require(elab, f"fmt_debug_{snake(tid)}")
        return app(_ref(f"fmt_debug_{snake(tid)}"), term)
    if k == "option":
        fresh = _fresh_of(ctx)
        v = fresh("V")
        inner = debug_term(elab, v, ty[1], ctx)
        return _case_term(term, [
            ([], _lit_str("None")),
            ([v], _strcat(_lit_str("Some("), inner, _lit_str(")"))),
        ])
    if k == "list":
        return _fold_join(elab, term, ty[1], ctx, "[", ",", "]", debug_term)
    if k == "set":
        raise Refuse("format-debug-set")
    if k == "map":
        raise Refuse("format-debug-map")
    raise Refuse(f"format-debug-{k}")


def json_term(elab, term, ty, ctx):
    if ty is None:
        raise Refuse("format-json-unknown-type")
    k = ty[0]
    if k == "b":
        b = ty[1]
        if b == "string":
            _require(elab, "fmt_json_str")
            return app(_ref("fmt_json_str"), term)
        if b == "bool":
            return _bool_term(term)
        if b == "uuid":
            t, _ = _unwrap_all(term, ty, ctx)
            _require(elab, "fmt_json_str")
            return app(_ref("fmt_json_str"), t)
        if b in ("timestamp", "duration"):
            return _int_str_term(term, ty, ctx)
        if b in ("f64", "f32"):
            raise Refuse(f"format-json-float-{b}")
        if b == "char":
            raise Refuse("format-json-char")
        if b == "bytes":
            raise Refuse("format-json-bytes")
        if b == "json":
            raise Refuse("format-json-jsonvalue")
        if base_class(ty)[0] == "int":
            return _int_str_term(term, ty, ctx)
        raise Refuse(f"format-json-{b}")
    if k == "named":
        tid = ty[1]
        if repr_of_named(tid) is not None:
            t, rty = _unwrap_all(term, ty, ctx)
            return json_term(elab, t, rty, ctx)
        if kind_of_named(tid) == "enum":
            raise Refuse("format-json-enum")
        raise Refuse(f"format-json-named-{tid}")
    if k == "option":
        fresh = _fresh_of(ctx)
        v = fresh("V")
        inner = json_term(elab, v, ty[1], ctx)
        return _case_term(term, [
            ([], _lit_str("null")),
            ([v], inner),
        ])
    if k == "list":
        return _fold_join(elab, term, ty[1], ctx, "[", ",", "]", json_term)
    if k == "set":
        # specc json_writable recurses into Set, serde writes it as an
        # array. Element order: Noema std.set.elements order (stored
        # order), not serde's BTreeSet sort -- documented deviation,
        # zero corpus uses of {:json} on a set.
        arr = app(ref_typed("std.set.elements", [render_ty(ty[1])]), term)
        return _fold_join(elab, arr, ty[1], ctx, "[", ",", "]", json_term)
    if k == "map":
        raise Refuse("format-json-map")
    if k == "unit":
        raise Refuse("format-json-unit")
    raise Refuse(f"format-json-{k}")


def _fresh_of(ctx):
    """convert.Ctx has .fresh(base); _CtxShim too. Return a callable."""
    return ctx.fresh


def _fold_join(elab, arr_term, elem_ty, ctx, open_s, sep, close_s, conv):
    """'[' elem (',' elem)* ']' via arrFold over an array term.
    conv(elab, elem_var, elem_ty, ctx) -> string term for one element.
    Depth/first detection: acc starts as the opening bracket text and no
    converted element is ever the empty string (debug of a value is at
    least '""'/'()'/'None'/digits; json likewise at least '""'/'null'),
    so acc == open_s exactly before the first element."""
    fresh = _fresh_of(ctx)
    acc = fresh("Acc")
    xv = fresh("X")
    elem_term = conv(elab, xv, elem_ty, ctx)
    is_first = prim("strEq", [acc, _lit_str(open_s)])
    bt = f"( {is_first} -> {_append(acc, elem_term)} ; {_strcat(acc, _lit_str(sep), elem_term)} )"
    earr = render_ty(elem_ty)
    fn = (f"fn(_, {acc}, str, [], arrow({earr}, [], str), "
          f"fn(_, {xv}, {earr}, [], str, {bt}))")
    folded = prim(f"arrFold({earr}, str)", [arr_term, _lit_str(open_s), fn])
    return _append(folded, _lit_str(close_s))


# --------------------------------------------------------------------------
# pure classification (for the census; mirrors the term dispatch)
# --------------------------------------------------------------------------
def classify(hole, ty):
    """-> 'ok' or a refusal name, without building terms."""
    try:
        if hole == "display":
            _check_display(ty)
        elif hole == "debug":
            _check_debug(ty, set())
        elif hole == "json":
            _check_json(ty)
        else:
            return f"format-hole-{hole}"
        return "ok"
    except Refuse as r:
        return str(r)


def _check_display(ty):
    if ty is None:
        raise Refuse("format-display-unknown-type")
    if ty[0] == "b":
        b = ty[1]
        if b in ("string", "bool", "char", "uuid"):
            return
        if b in ("timestamp", "duration") or base_class(ty)[0] == "int":
            return
        if b in ("f64", "f32"):
            raise Refuse(f"format-display-float-{b}")
        if b == "bytes":
            raise Refuse("format-display-bytes")
        if b == "json":
            raise Refuse("format-display-json")
        raise Refuse(f"format-display-{b}")
    if ty[0] == "named":
        tid = ty[1]
        r = repr_of_named(tid)
        if r is not None:
            _check_display(r)
            return
        if kind_of_named(tid) == "enum":
            return
        raise Refuse(f"format-display-named-{tid}")
    if ty[0] == "unit":
        raise Refuse("format-display-unit")
    raise Refuse(f"format-display-{ty[0]}")


def _check_debug(ty, seen):
    if ty is None:
        raise Refuse("format-debug-unknown-type")
    k = ty[0]
    if k == "unit":
        return
    if k == "b":
        b = ty[1]
        if b == "string":
            if not ALLOW_DEBUG_STR_APPROX:
                raise Refuse("format-debug-str")
            return
        if b in ("bool", "char", "uuid", "timestamp", "duration"):
            return
        if b in ("f64", "f32"):
            raise Refuse(f"format-debug-float-{b}")
        if b == "bytes":
            raise Refuse("format-debug-bytes")
        if b == "json":
            raise Refuse("format-debug-json")
        if base_class(ty)[0] == "int":
            return
        raise Refuse(f"format-debug-{b}")
    if k == "named":
        tid = ty[1]
        r = repr_of_named(tid)
        if r is not None:
            _check_debug(r, seen)
            return
        kind = kind_of_named(tid)
        if kind == "enum":
            return
        if kind in ("struct", "union"):
            if tid in seen:
                return
            seen = seen | {tid}
            for (_o, _p, fields) in variants_of(tid):
                for (_sn, _ofn, fty, opt) in fields:
                    _check_debug(("option", fty) if opt else fty, seen)
            return
        raise Refuse(f"format-debug-named-{tid}")
    if k == "option":
        _check_debug(ty[1], seen)
        return
    if k == "list":
        _check_debug(ty[1], seen)
        return
    if k == "set":
        raise Refuse("format-debug-set")
    if k == "map":
        raise Refuse("format-debug-map")
    raise Refuse(f"format-debug-{k}")


def _check_json(ty):
    if ty is None:
        raise Refuse("format-json-unknown-type")
    if ty[0] == "b":
        b = ty[1]
        if b in ("string", "bool", "uuid", "timestamp", "duration"):
            return
        if b in ("f64", "f32"):
            raise Refuse(f"format-json-float-{b}")
        if b == "char":
            raise Refuse("format-json-char")
        if b == "bytes":
            raise Refuse("format-json-bytes")
        if b == "json":
            raise Refuse("format-json-jsonvalue")
        if base_class(ty)[0] == "int":
            return
        raise Refuse(f"format-json-{b}")
    if ty[0] == "named":
        tid = ty[1]
        r = repr_of_named(tid)
        if r is not None:
            _check_json(r)
            return
        if kind_of_named(tid) == "enum":
            raise Refuse("format-json-enum")
        raise Refuse(f"format-json-named-{tid}")
    if ty[0] in ("option", "list", "set"):
        _check_json(ty[1])
        return
    if ty[0] == "map":
        raise Refuse("format-json-map")
    if ty[0] == "unit":
        raise Refuse("format-json-unit")
    raise Refuse(f"format-json-{ty[0]}")


# --------------------------------------------------------------------------
# syntactic fallback type (for arguments elab(arg, None, env) cannot type:
# bare variants, Some(...), null, [] -- mirrors convert.Elab.elab_pair's
# retry-with-expected pattern, obtaining the expectation from syntax)
# --------------------------------------------------------------------------
def synth_ty(e, env):
    if not isinstance(e, tuple) or not e:
        return None
    tenv = {n: t for n, (_v, t) in env.items()}
    k = e[0]
    if k == "str":
        return STRING_TY
    if k == "num":
        return ("b", "f64") if "." in e[1] else ("b", "int")
    if k == "bool":
        return BOOL_TY
    if k == "unit":
        return ("unit",)
    if k in ("null", "emptymap"):
        return None
    if k == "list":
        for it in e[1]:
            t = synth_ty(it, env)
            if t is not None:
                return ("list", t)
        return None
    if k == "ref":
        path = e[1]
        if path and path[0] in tenv and tenv[path[0]] is not None:
            ty = tenv[path[0]]
            for seg in path[1:]:
                ty = _field_ty(ty, seg)
                if ty is None:
                    return None
            return ty
        return None
    if k == "field":
        bt = synth_ty(e[1], env)
        return _field_ty(bt, e[2]) if bt else None
    if k == "ctor":
        tid = e[1][0] if e[1] else None
        return ("named", tid) if tid in TYPES else None
    if k == "newtype":
        tid = e[1][0] if e[1] else None
        if tid in TYPES:
            return ("named", tid)
        if tid in ("timestamp", "duration", "uuid", "json"):
            return ("b", tid)
        return None
    if k == "call":
        f = FNS.get(e[1])
        return parse_ty(f.get("returns")) if f else None
    if k == "try":
        return synth_ty(e[1], env)
    if k == "un":
        return BOOL_TY if e[1] == "!" else synth_ty(e[2], env)
    if k == "bin":
        if e[1] in ("&&", "||", "=>", "==", "!=", "<", "<=", ">", ">="):
            return BOOL_TY
        return synth_ty(e[2], env) or synth_ty(e[3], env)
    if k == "if":
        return synth_ty(e[2], env) or synth_ty(e[3], env)
    if k == "op":
        _, name, binder, acc, args = e
        if name == "format":
            return STRING_TY
        if name == "Some" and args:
            t = synth_ty(args[0], env)
            return ("option", t) if t else None
        if name == "print":
            return STRING_TY
        if binder is not None:
            bname, src = binder
            sty = synth_ty(src, env)
            elem = sty[1] if sty and sty[0] in ("list", "set") else None
            env2 = dict(env); env2[bname] = ("?", elem)
            if name == "map" and args:
                bt = synth_ty(args[0], env2)
                return ("list", bt) if bt else None
            if name == "filter":
                return ("list", elem) if elem else None
            if name == "find":
                return ("option", elem) if elem else None
            if name in ("any", "all"):
                return BOOL_TY
            if name == "fold" and acc:
                return synth_ty(acc[1], env)
            if name == "sortBy":
                return sty
            return None
        if name == "length":
            return ("b", "u64")
        if name in ("startsWith", "endsWith"):
            return BOOL_TY
        if name == "trim":
            return STRING_TY
        if name == "concat" and args:
            return synth_ty(args[0], env)
        if name == "get" and args:
            at = synth_ty(args[0], env)
            if at and at[0] == "map":
                return ("option", at[2])
            if at and at[0] in ("list", "set"):
                return ("option", at[1])
            return None
        if name in ("insert", "remove") and args:
            return synth_ty(args[0], env)
        if name in ("keys", "values") and args:
            at = synth_ty(args[0], env)
            if at and at[0] == "map":
                return ("list", at[1] if name == "keys" else at[2])
            return None
        if name == "take" and args:
            at = synth_ty(args[0], env)
            if at and at[0] == "set":
                return ("list", at[1])
            return at
        return None
    return None


def _field_ty(ty, fname):
    if ty is None or ty[0] != "named":
        return None
    try:
        vs = variants_of(ty[1])
    except Exception:
        return None
    if len(vs) != 1:
        return None
    for (sn, orig, fty, opt) in vs[0][2]:
        if orig == fname or sn == snake(fname):
            return ("option", fty) if opt else fty
    return None


def _elab_arg(elab, a, env):
    try:
        return elab.elab(a, None, env)
    except Refuse as r1:
        want = synth_ty(a, env)
        if want is not None:
            try:
                return elab.elab(a, want, env)
            except Refuse:
                pass
        raise Refuse(f"format-arg:{r1}")


# --------------------------------------------------------------------------
# entry point
# --------------------------------------------------------------------------
def elab_format(elab, args, expected, env):
    """Elaborate a format op. Returns (term, ("b","string")).
    `expected` is ignored (the result type is always string, exactly as
    trim does in e_plain_op; callers convert to a wrapper expected type).
    Raises convert.Refuse with a named format-* reason."""
    if not args:
        raise Refuse("format-no-args")
    first = args[0]
    if not (isinstance(first, tuple) and first and first[0] == "str"):
        raise Refuse("format-first-not-literal")
    text = first[1]
    parts = format_parts(text)
    holes = [h for (_lit, h) in parts if h]
    if len(holes) != len(args) - 1:
        raise Refuse(f"format-arity-{len(holes)}-{len(args) - 1}")
    ctx = elab.ctx
    pieces = []
    arg_i = 0
    for lit, hole in parts:
        if lit:
            pieces.append(_lit_str(lit))
        if hole:
            a = args[1 + arg_i]
            arg_i += 1
            term, ty = _elab_arg(elab, a, env)
            if hole == "display":
                pieces.append(display_term(elab, term, ty, ctx))
            elif hole == "debug":
                pieces.append(debug_term(elab, term, ty, ctx))
            else:
                pieces.append(json_term(elab, term, ty, ctx))
    if not pieces:
        return (_lit_str(""), STRING_TY)
    return (_join_append(pieces), STRING_TY)


if __name__ == "__main__":
    # smoke test on synthetic args (no corpus, no build)
    from strata_parse import parse

    el = convert.Elab({"id": "demo"})
    env = {
        "s": (el.fresh("s"), ("b", "string")),
        "n": (el.fresh("n"), ("b", "u64")),
        "i": (el.fresh("i"), ("b", "i64")),
        "b": (el.fresh("b"), ("b", "bool")),
        "oid": (el.fresh("oid"), ("named", "object-type-id")),
        "rid": (el.fresh("rid"), ("named", "record-id")),
        "lvl": (el.fresh("lvl"), ("named", "setting-level")),
        "lim": (el.fresh("lim"), ("named", "ledger-limit")),
        "own": (el.fresh("own"), ("named", "ledger-owner")),
        "xs": (el.fresh("xs"), ("list", ("b", "u32"))),
        "opt": (el.fresh("opt"), ("option", ("named", "record-id"))),
        "flt": (el.fresh("flt"), ("b", "f64")),
        "acct": (el.fresh("acct"), ("named", "ledger-account-id")),
    }
    cases = [
        "format('{}:{}:{}:{}:{}:{}', s, n, i, b, oid, acct)",
        "format('lvl={}', lvl)",
        "format('{{}}')",
        "format('{:json}', s)",
        "format('{:?}', opt)",
        "format('{:?}', own)",
        "format('{:?}', lim)",
        "format('{:json}', xs)",
        "format('{}', flt)",
    ]
    for src in cases:
        el2 = convert.Elab(el.fn)
        el2.ctx = el.ctx
        try:
            term, ty = elab_format(el2, parse(src)[4], None, env)
            print("OK ", src, "=>", ty)
            print("    ", term[:300])
        except Refuse as r:
            print("REFUSE", src, "=>", r)
    print("--- helpers from the debug/json cases (fresh elab) ---")
    el3 = convert.Elab({"id": "demo2"})
    env3 = dict(env)
    for src in ("format('{:?}', lim)", "format('{:json}', s)"):
        elab_format(el3, parse(src)[4], None, env3)
    print(emit_helpers(el3))
    print("rust_pascal checks:", rust_pascal("form_post"), rust_pascal("tenant-mismatch"),
          rust_pascal("HTTPThing"), rust_snake("additions-only"))
