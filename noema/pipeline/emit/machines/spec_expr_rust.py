"""The Exegra expression language to Rust: a port of strata-spec-expr's
`check.rs` (`to_rust`, `to_rust_as`, `type_of`), function by function, over the
parser and types of `web_e2e/web_expr.py` (a port of `parse.rs`, `ast.rs`,
`error.rs`; `js.rs` is the JavaScript target of the same checker).

Tokens are Rust source text; the generated module is formatted by rustfmt
afterwards, so only the token order and the parentheses matter here, as in
`check.rs` (where a parenthesis is written only where Rust's precedence needs
one). Types are those of `web_expr`: the strings 'bool', 'u8', ... 'json',
('named', id), ('list', t), ('option', t).

A scope has `resolve(path) -> (ty, tokens) | None` and `overflow_error() ->
tokens`.
"""

from ..web_e2e.web_expr import (
    BIN_SYMBOL, TypeError_, int_info, is_integer, is_option, ty_text, _rust_f64,
)

SAFE_INT = (1 << 53) - 1

# Binding strength of an emitted Rust expression, weakest first.
OR, AND, CMP, ADD, MUL, UNARY, ATOM = 10, 20, 30, 40, 50, 60, 70

_JSON_NULL = "::serde_json::Value::Null"


def int_range(ty):
    """`Ty::int_range`: the inclusive range of an integer type, u64 and i64
    limited to +-(2^53 - 1)."""
    info = int_info(ty)
    if info is None:
        return None
    signed, bits, _ = info
    return _range(signed, bits)


def _range(signed, bits):
    if bits >= 64:
        return (-SAFE_INT if signed else 0, SAFE_INT)
    if signed:
        return (-(1 << (bits - 1)), (1 << (bits - 1)) - 1)
    return (0, (1 << bits) - 1)


def at(tokens, prec, min_):
    """`tokens`, parenthesised when its strength `prec` is below what the
    position needs."""
    return f"({tokens})" if prec < min_ else tokens


class _Out:
    """`Out`: ty is ('known', Ty) | 'int' | 'float' | 'null'."""

    __slots__ = ("ty", "tokens", "prec")

    def __init__(self, ty, tokens, prec):
        self.ty = ty
        self.tokens = tokens
        self.prec = prec

    def at(self, min_):
        return at(self.tokens, self.prec, min_)


def _known_at(ty, tokens, prec):
    return _Out(("known", ty), tokens, prec)


def _known(ty, tokens):
    return _known_at(ty, tokens, ATOM)


def _pending(inf):
    return _Out(inf, "", ATOM)


def string_literal(s):
    """`quote!(#s)` of a `&str`: proc_macro2's `Literal::string`."""
    out = ['"']
    chars = list(s)
    for i, ch in enumerate(chars):
        if ch == "\0":
            nxt = chars[i + 1] if i + 1 < len(chars) else ""
            out.append("\\x00" if nxt and "0" <= nxt <= "7" else "\\0")
        elif ch == "'":
            out.append(ch)
        elif ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif _needs_unicode_escape(ch):
            out.append("\\u{%x}" % ord(ch))
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def _needs_unicode_escape(ch):
    """`char::escape_debug`'s `\\u{..}` cases: control characters and the
    characters that are not printable or are grapheme extenders."""
    import unicodedata
    o = ord(ch)
    if o < 0x20 or o == 0x7F:
        return True
    if o < 0x7F:
        return False
    cat = unicodedata.category(ch)
    return cat in ("Cc", "Cf", "Cs", "Co", "Cn", "Zl", "Zp") or (cat == "Zs" and ch != " ") \
        or cat in ("Mn", "Me")


class _Cx:
    def __init__(self, scope):
        self.scope = scope

    def err(self, e, kind, message):
        return self.err_at(e, e.span, kind, message)

    def err_at(self, e, span, kind, message):
        return TypeError_(kind, message, span, e.source)

    def known(self, e, out):
        inf = out.ty
        if isinstance(inf, tuple):
            return inf[1], out.tokens
        if inf in ("int", "float"):
            raise self.err(e, "LiteralNeedsType",
                           "a number literal needs a type: compare it with, or combine it with, a typed value")
        raise self.err(e, "NullNeedsOption",
                       "null needs an option type: compare it with an option value")

    def require_bool(self, e, out, op):
        inf = out.ty
        if isinstance(inf, tuple):
            if inf[1] == "bool":
                return out
            got = ty_text(inf[1])
        elif inf in ("int", "float"):
            got = "a number"
        else:
            got = "null"
        raise self.err(e, "NotBoolean", f'operator "{op}" needs a boolean, got {got}')

    def number(self, e, text, neg, ty):
        fractional = "." in text
        shown = f"-{text}" if neg else text
        info = int_info(ty)
        if info is not None:
            suffix = info[2]
            if fractional:
                raise self.err(e, "LiteralDoesNotFit",
                               f"literal {shown} is not an integer and cannot be a {ty_text(ty)}")
            lo, hi = int_range(ty)
            try:
                v = int(text)
                v = -v if neg else v
                fits = lo <= v <= hi
            except ValueError:
                fits = False
            if not fits:
                raise self.err(e, "LiteralDoesNotFit", f"literal {shown} does not fit in {ty_text(ty)}")
            digits = text.lstrip("0")
            if digits == "":
                digits = "0"
            negative = neg and digits != "0"
            sign = "-" if negative else ""
            return _known_at(ty, f"{sign}{digits}{suffix}", UNARY if negative else ATOM)
        if ty == "f64":
            try:
                v = float(text)
            except ValueError:
                v = float("inf")
            if v in (float("inf"), float("-inf")) or v != v:
                raise self.err(e, "LiteralDoesNotFit", f"literal {shown} does not fit in f64")
            sign = "-" if neg else ""
            return _known_at(ty, f"{sign}{_debug_f64(v)}f64", UNARY if neg else ATOM)
        raise self.err(e, "Mismatch", f"a number cannot be used where {ty_text(ty)} is expected")

    def go(self, e, hint):
        k = e.kind
        if k[0] == "lit":
            return self.lit(e, k[1], hint)
        if k[0] == "ref":
            return self.reference(e, k[1])
        if k[0] == "un":
            if k[1] == "not":
                return self.not_(k[2])
            return self.neg(e, k[2], hint)
        return self.binary(e, k[1], k[2], k[3], hint)

    def lit(self, e, l, hint):
        if l[0] == "bool":
            return _known("bool", "true" if l[1] else "false")
        if l[0] == "str":
            return _known("string", f"::std::string::String::from({string_literal(l[1])})")
        if l[0] == "null":
            if is_option(hint):
                return _known(hint, "::core::option::Option::None")
            if hint == "json":
                return _known("json", _JSON_NULL)
            if hint is not None:
                raise self.err(e, "NullNeedsOption",
                               f"null is only an option value, but {ty_text(hint)} is expected")
            return _pending("null")
        return self.literal(e, l[1], False, hint)

    def reference(self, e, path):
        b = self.scope.resolve(list(path))
        if b is None:
            raise self.err(e, "UnknownReference", f'Unknown reference "{".".join(path)}"')
        return _known(b[0], b[1])

    def not_(self, a):
        o = self.go(a, None)
        o = self.require_bool(a, o, "!")
        t = o.at(UNARY)
        return _known_at("bool", f"!{t}", UNARY)

    def neg(self, e, a, hint):
        if a.kind[0] == "lit" and a.kind[1][0] == "num":
            return self.literal(e, a.kind[1][1], True, hint)
        o = self.go(a, hint)
        inf = o.ty
        if inf in ("int", "float"):
            return o
        if inf == "null":
            raise self.err(a, "BadOperand", 'operator "-" needs a number, got null')
        t = inf[1]
        info = int_info(t)
        if info is not None:
            if not info[0]:
                raise self.err(e, "BadOperand", f"cannot negate {ty_text(t)}: it is unsigned")
            v = o.at(ATOM)
            ov = self.scope.overflow_error()
            bound = self.safe_bound(t)
            return _known(t, f"{v}.checked_neg(){bound}.ok_or({ov})?")
        if t == "f64":
            v = o.at(UNARY)
            return _known_at(t, f"-{v}", UNARY)
        raise self.err(a, "BadOperand", f'operator "-" needs a number, got {ty_text(t)}')

    def literal(self, e, text, neg, hint):
        if hint is not None:
            return self.number(e, text, neg, hint)
        if "." in text:
            return _pending("float")
        return _pending("int")

    @staticmethod
    def known_ty(o):
        return o.ty[1] if isinstance(o.ty, tuple) else None

    def pair(self, a, b, hint):
        l = self.go(a, hint)
        r = self.go(b, hint)
        x = self.known_ty(l)
        y = self.known_ty(r)
        if x is not None and y is None:
            r = self.go(b, x)
        elif y is not None and x is None:
            l = self.go(a, y)
        return self.settle(a, b, l, r)

    def settle(self, a, b, l, r):
        lt, rt = l.ty, r.ty
        lk, rk = isinstance(lt, tuple), isinstance(rt, tuple)
        if lk and rk:
            if lt[1] == rt[1]:
                return ("typed", lt[1], l, r)
            raise self.err_at(a, (a.span[0], b.span[1]), "Mismatch",
                              f"operands have different types: {ty_text(lt[1])} and {ty_text(rt[1])}")
        if lk:
            raise self.null_misuse(b)
        if rk:
            raise self.null_misuse(a)
        flt = lt == "float" or rt == "float"
        null = lt == "null" or rt == "null"
        return ("untyped", "null" if null else ("float" if flt else "int"))

    def null_misuse(self, e):
        return self.err(e, "NullNeedsOption", "null can only be used with an option value")

    def binary(self, e, op, a, b, hint):
        if op in ("and", "or", "implies"):
            return self.logical_expr(op, a, b)
        if op in ("eq", "ne", "lt", "le", "gt", "ge"):
            p = self.pair(a, b, None)
            if p[0] == "typed":
                ty, l, r = p[1], p[2], p[3]
                # A String compares with a `&str` directly, so a literal operand of an
                # equality stays a plain literal instead of building a String to compare.
                if op in ("eq", "ne") and ty == "string":
                    if a.kind[0] == "lit" and a.kind[1][0] == "str":
                        l = _known("string", string_literal(a.kind[1][1]))
                    if b.kind[0] == "lit" and b.kind[1][0] == "str":
                        r = _known("string", string_literal(b.kind[1][1]))
                return self.compare(e, op, ty, l, r)
            raise self.untyped_comparison(e, p[1])
        p = self.pair(a, b, hint)
        if p[0] == "typed":
            return self.arithmetic(e, op, p[1], p[2], p[3])
        if p[1] == "null":
            raise self.err(e, "BadOperand", f'operator "{BIN_SYMBOL[op]}" needs numbers, got null')
        return _pending(p[1])

    def logical_expr(self, op, a, b):
        l = self.go(a, None)
        l = self.require_bool(a, l, BIN_SYMBOL[op])
        r = self.go(b, None)
        r = self.require_bool(b, r, BIN_SYMBOL[op])
        if op == "and":
            return _known_at("bool", f"{l.at(AND)} && {r.at(AND)}", AND)
        if op == "or":
            return _known_at("bool", f"{l.at(OR)} || {r.at(OR)}", OR)
        return _known_at("bool", f"!{l.at(UNARY)} || {r.at(OR)}", OR)

    def untyped_comparison(self, e, p):
        if p == "null":
            return self.err(e, "NullNeedsOption", "null can only be compared with an option value")
        return self.err(e, "LiteralNeedsType", "both operands are literals: one of them needs a type")

    def compare(self, e, op, ty, l, r):
        ordering = op not in ("eq", "ne")
        if ordering and not (is_integer(ty) or ty == "f64" or ty in ("timestamp", "duration")):
            raise self.err(e, "BadOperand", f'operator "{BIN_SYMBOL[op]}" needs numbers, got {ty_text(ty)}')
        if ty == "json" and not (l.tokens == _JSON_NULL or r.tokens == _JSON_NULL):
            return self.json_eq(op, l, r)
        # Comparison operators do not chain in Rust: a comparison operand is parenthesised.
        ls, rs = l.at(ADD), r.at(ADD)
        sym = BIN_SYMBOL[op]
        return _known_at("bool", f"{ls} {sym} {rs}", CMP)

    @staticmethod
    def safe_bound(ty):
        """For `u64` and `i64`, the filter that refuses a result beyond
        +-(2^53 - 1); nothing for the narrower types."""
        if ty == "u64":
            return ".filter(|__v| *__v <= 9007199254740991u64)"
        if ty == "i64":
            return ".filter(|__v| (-9007199254740991i64..=9007199254740991i64).contains(__v))"
        return ""

    def arithmetic(self, e, op, ty, l, r):
        sym = BIN_SYMBOL[op]
        if ty == "string":
            if op != "add":
                raise self.err(e, "BadOperand", f'operator "{sym}" needs numbers, got string')
            ls, rs = l.at(UNARY), r.at(UNARY)
            return _known(ty, "{ let mut __s = ::std::string::String::from(&*%s); __s.push_str(&*%s); __s }"
                          % (ls, rs))
        if ty in ("timestamp", "duration"):
            raise self.err(e, "Unsupported",
                           f"arithmetic on {ty_text(ty)} is not supported: its Rust representation has no fixed arithmetic")
        ov = self.scope.overflow_error()
        if is_integer(ty):
            bound = self.safe_bound(ty)
            if op == "rem":
                # The exact remainder: `wrapping_rem` is it for every divisor but zero.
                return _known(ty, "{ let __l = %s; let __r = %s; if __r == 0 { return "
                                  "::core::result::Result::Err(%s); } __l.wrapping_rem(__r) }"
                              % (l.tokens, r.tokens, ov))
            ls, arg = l.at(ATOM), r.tokens
            meth = {"add": "checked_add", "sub": "checked_sub", "mul": "checked_mul"}.get(op, "checked_div")
            return _known(ty, f"{ls}.{meth}({arg}){bound}.ok_or({ov})?")
        if ty == "f64":
            if op == "add":
                return _known_at(ty, f"{l.at(ADD)} + {r.at(MUL)}", ADD)
            if op == "sub":
                return _known_at(ty, f"{l.at(ADD)} - {r.at(MUL)}", ADD)
            if op == "mul":
                return _known_at(ty, f"{l.at(MUL)} * {r.at(UNARY)}", MUL)
            f = "/" if op == "div" else "%"
            return _known(ty, "{ let __l = %s; let __r = %s; if __r == 0.0f64 { return "
                              "::core::result::Result::Err(%s); } __l %s __r }"
                          % (l.tokens, r.tokens, ov, f))
        raise self.err(e, "BadOperand", f'operator "{sym}" needs numbers, got {ty_text(ty)}')

    @staticmethod
    def json_eq(op, l, r):
        """Structural equality of two JSON values with numbers compared by value."""
        not_ = "!" if op == "ne" else ""
        body = (
            "{ fn __json_eq(a: &::serde_json::Value, b: &::serde_json::Value) -> bool { "
            "use ::serde_json::Value as J; match (a, b) { "
            "(J::Number(x), J::Number(y)) => x.as_f64() == y.as_f64(), "
            "(J::Array(x), J::Array(y)) => { x.len() == y.len() && x.iter().zip(y).all(|(p, q)| __json_eq(p, q)) } "
            "(J::Object(x), J::Object(y)) => { x.len() == y.len() && x.iter().all(|(k, p)| "
            "y.get(k).is_some_and(|q| __json_eq(p, q))) } "
            "_ => a == b, } } __json_eq(&%s, &%s) }" % (l.tokens, r.tokens))
        return _known_at("bool", f"{not_} {body}", UNARY if op == "ne" else ATOM)


def _debug_f64(v):
    """`{v:?}` of an f64: Display text, with `.0` when it is whole."""
    t = _rust_f64(v)
    return t if ("." in t or "e" in t or t in ("inf", "-inf", "NaN")) else t + ".0"


def type_of(expr, scope):
    cx = _Cx(scope)
    out = cx.go(expr, None)
    return cx.known(expr, out)[0]


def to_rust(expr, scope):
    """Translate an expression whose type is determined by its references and
    typed literals."""
    cx = _Cx(scope)
    out = cx.go(expr, None)
    return cx.known(expr, out)[1]


def to_rust_as(expr, scope, expected):
    """Translate an expression that must have type `expected`."""
    cx = _Cx(scope)
    out = cx.go(expr, expected)
    ty, tokens = cx.known(expr, out)
    if ty != expected:
        raise cx.err(expr, "Mismatch", f"expected {ty_text(expected)}, found {ty_text(ty)}")
    return tokens
