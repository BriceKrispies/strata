"""The Exegra expression language for the browser: a port of strata-spec-expr
(`crates/spec-expr/src/{ast,parse,error,js}.rs`), the parser and the JavaScript
target, translated function by function.

Types (`check.rs` `Ty`): the simple ones are the strings 'bool', 'u8', 'u16',
'u32', 'u64', 'i32', 'i64', 'f64', 'string', 'bytes', 'timestamp', 'duration',
'uuid', 'json'; the others are the tuples ('named', id), ('list', Ty) and
('option', Ty).
"""

SAFE = (1 << 53) - 1

INT_INFO = {
    "u8": (False, 8, "u8"), "u16": (False, 16, "u16"), "u32": (False, 32, "u32"),
    "u64": (False, 64, "u64"), "i32": (True, 32, "i32"), "i64": (True, 64, "i64"),
}


def int_info(t):
    return INT_INFO.get(t) if isinstance(t, str) else None


def is_integer(t):
    return int_info(t) is not None


def ty_text(t):
    """`impl Display for Ty`."""
    if isinstance(t, str):
        return t
    if t[0] == "named":
        return t[1]
    if t[0] == "list":
        return f"list<{ty_text(t[1])}>"
    return f"option<{ty_text(t[1])}>"


def is_option(t):
    return isinstance(t, tuple) and t[0] == "option"


# ---------------------------------------------------------------------------
# ast.rs / error.rs

class ParseError(Exception):
    def __init__(self, message, pos, source):
        super().__init__(message)
        self.message = message
        self.pos = pos
        self.source = source

    def __str__(self):
        return _render(self.message, self.source, self.pos, self.pos + 1)


class TypeError_(Exception):
    def __init__(self, kind, message, span, source):
        super().__init__(message)
        self.kind = kind
        self.message = message
        self.span = span
        self.source = source

    def __str__(self):
        return _render(self.message, self.source, self.span[0], self.span[1])


def _render(message, source, start, end):
    b = source.encode("utf-8")
    start = min(start, len(b))
    end = min(max(end, start), len(b))
    try:
        col = len(b[:start].decode("utf-8"))
    except UnicodeDecodeError:
        col = 0
    try:
        width = max(len(b[start:end].decode("utf-8")), 1)
    except UnicodeDecodeError:
        width = 1
    return f"{message} (at byte {start})\n  | {source}\n  | {' ' * col}{'^' * width}"


class Expr:
    """kind: ('lit', ('num', text) | ('str', s) | ('bool', b) | ('null',)),
    ('ref', [names]), ('un', op, Expr), ('bin', op, Expr, Expr)."""
    __slots__ = ("kind", "span", "source", "height")

    def __init__(self, kind, span, source, height):
        self.kind = kind
        self.span = span
        self.source = source
        self.height = height

    def text(self):
        return self.source.encode("utf-8")[self.span[0]:self.span[1]].decode("utf-8")


BIN_SYMBOL = {
    "implies": "=>", "or": "||", "and": "&&", "eq": "==", "ne": "!=", "lt": "<", "le": "<=",
    "gt": ">", "ge": ">=", "add": "+", "sub": "-", "mul": "*", "div": "/", "rem": "%",
}

# ---------------------------------------------------------------------------
# parse.rs

OPS = ["=>", "||", "&&", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "!", "(", ")", "."]
LEVELS = [["=>"], ["||"], ["&&"], ["==", "!="], ["<", "<=", ">", ">="], ["+", "-"], ["*", "/", "%"]]
MAX_DEPTH = 64
_BIN_OP = {"=>": "implies", "||": "or", "&&": "and", "==": "eq", "!=": "ne", "<": "lt", "<=": "le",
           ">": "gt", ">=": "ge", "+": "add", "-": "sub", "*": "mul", "/": "div"}


def _is_id_start(b):
    return (65 <= b <= 90) or (97 <= b <= 122) or b == 95


def _is_id_char(b):
    return _is_id_start(b) or (48 <= b <= 57)


def _tok_text(tok):
    kind, val = tok[0], tok[1]
    if kind == "num":
        try:
            v = float(val)
        except ValueError:
            return val
        return _rust_f64(v)
    if kind in ("str", "id", "op"):
        return val
    return "null"


def _tokenize(src):
    b = src.encode("utf-8")
    out = []
    i = 0
    n = len(b)
    while i < n:
        c = b[i]
        if c in (32, 9, 10, 13):
            i += 1
            continue
        if c in (34, 39):
            end = b.find(bytes([c]), i + 1)
            if end < 0:
                raise ParseError("Unterminated string literal", i, src)
            out.append(("str", b[i + 1:end].decode("utf-8"), i, end + 1))
            i = end + 1
            continue
        if 48 <= c <= 57:
            j = i
            while j < n and 48 <= b[j] <= 57:
                j += 1
            if j + 1 < n and b[j] == 46 and 48 <= b[j + 1] <= 57:
                j += 1
                while j < n and 48 <= b[j] <= 57:
                    j += 1
            out.append(("num", b[i:j].decode("utf-8"), i, j))
            i = j
            continue
        if _is_id_start(c):
            j = i + 1
            while True:
                while j < n and _is_id_char(b[j]):
                    j += 1
                if j + 1 < n and b[j] == 45 and _is_id_start(b[j + 1]):
                    j += 2
                else:
                    break
            out.append(("id", b[i:j].decode("utf-8"), i, j))
            i = j
            continue
        rest = b[i:]
        op = next((o for o in OPS if rest.startswith(o.encode())), None)
        if op is None:
            ch = rest.decode("utf-8", errors="replace")[:1] or "?"
            raise ParseError(f"Unexpected character '{ch}'", i, src)
        out.append(("op", op, i, i + len(op)))
        i += len(op)
    out.append(("end", None, n, n))
    return out


class _Parser:
    def __init__(self, src, toks):
        self.src = src
        self.toks = toks
        self.p = 0
        self.depth = 0

    def peek(self):
        return self.toks[self.p]

    def is_op(self, o):
        t = self.peek()
        return t[0] == "op" and t[1] == o

    def node(self, kind, start, end):
        if kind[0] in ("lit", "ref"):
            h = 0
        elif kind[0] == "un":
            h = kind[2].height
        else:
            h = max(kind[2].height, kind[3].height)
        height = 1 + h
        if height > MAX_DEPTH:
            raise ParseError("Expression is nested too deeply", start, self.src)
        return Expr(kind, (start, end), self.src, height)

    def enter(self):
        self.depth += 1
        if self.depth > MAX_DEPTH:
            raise ParseError("Expression is nested too deeply", self.peek()[2], self.src)

    def binary(self, min_level):
        left = self.unary()
        while True:
            t = self.peek()
            if t[0] != "op":
                break
            o = t[1]
            level = next((i for i, l in enumerate(LEVELS) if o in l), None)
            if level is None:
                break
            if level < min_level:
                break
            self.p += 1
            op = _BIN_OP.get(o, "rem")
            self.enter()
            right = self.binary(level if op == "implies" else level + 1)
            self.depth -= 1
            s, e = left.span[0], right.span[1]
            left = self.node(("bin", op, left, right), s, e)
        return left

    def unary(self):
        pos = self.peek()[2]
        t = self.peek()
        if t[0] == "op" and t[1] in ("!", "-"):
            self.p += 1
            self.enter()
            a = self.unary()
            self.depth -= 1
            op = "not" if t[1] == "!" else "neg"
            return self.node(("un", op, a), pos, a.span[1])
        return self.primary()

    def primary(self):
        tk = self.toks[self.p]
        self.p += 1
        kind = tk[0]
        if kind == "num":
            return self.node(("lit", ("num", tk[1])), tk[2], tk[3])
        if kind == "str":
            return self.node(("lit", ("str", tk[1])), tk[2], tk[3])
        if kind == "id":
            name = tk[1]
            lit = {"true": ("bool", True), "false": ("bool", False), "null": ("null",)}.get(name)
            if lit is not None:
                return self.node(("lit", lit), tk[2], tk[3])
            path = [name]
            end = tk[3]
            while self.is_op("."):
                self.p += 1
                nxt = self.toks[self.p]
                self.p += 1
                if nxt[0] == "id":
                    path.append(nxt[1])
                    end = nxt[3]
                else:
                    raise ParseError('Expected a name after "."', nxt[2], self.src)
            return self.node(("ref", path), tk[2], end)
        if kind == "op" and tk[1] == "(":
            self.enter()
            inner = self.binary(0)
            self.depth -= 1
            if not self.is_op(")"):
                raise ParseError('Expected ")"', self.peek()[2], self.src)
            self.p += 1
            return inner
        if kind == "end":
            raise ParseError("Unexpected end of expression", tk[2], self.src)
        raise ParseError(f'Unexpected "{_tok_text(tk)}"', tk[2], self.src)


def parse(src):
    toks = _tokenize(src)
    parser = _Parser(src, toks)
    ast = parser.binary(0)
    rest = parser.peek()
    if rest[0] != "end":
        raise ParseError(f'Unexpected "{_tok_text(rest)}"', rest[2], src)
    return ast


# ---------------------------------------------------------------------------
# Rust number formatting (f64 Display)

def _rust_f64(v):
    """`format!("{v}")` of an f64: the shortest text that reads back, never an exponent."""
    if v != v:
        return "NaN"
    if v in (float("inf"), float("-inf")):
        return "inf" if v > 0 else "-inf"
    r = repr(v)
    if "e" in r or "E" in r:
        from decimal import Decimal
        s = format(Decimal(r), "f")
    else:
        s = r
    if s.endswith(".0"):
        s = s[:-2]
    if s == "-0":
        return "-0"
    return s


# ---------------------------------------------------------------------------
# js.rs

OR, AND, CMP, ADD, MUL, UNARY, ATOM = 10, 20, 30, 40, 50, 60, 70

JSON_EQ = ("(($a, $b) => { const $eq = (x, y) => x === y || (typeof x === 'object' && typeof y === 'object' && x !== null && y !== null && Array.isArray(x) === Array.isArray(y) && Object.keys(x).length === Object.keys(y).length && Object.keys(x).every((k) => Object.prototype.hasOwnProperty.call(y, k) && $eq(x[k], y[k]))); return $eq($a, $b); })")


class JsBinding:
    def __init__(self, ty, js):
        self.ty = ty
        self.js = js


class JsScope:
    """resolve_js(path) -> JsBinding | None; overflow_error_js() -> str."""

    def resolve_js(self, path):
        raise NotImplementedError

    def overflow_error_js(self):
        raise NotImplementedError


# Inf: ('known', Ty) | 'int' | 'float' | 'null'
class _Out:
    __slots__ = ("ty", "js", "prec")

    def __init__(self, ty, js, prec):
        self.ty = ty
        self.js = js
        self.prec = prec

    def at(self, min_):
        return f"({self.js})" if self.prec < min_ else self.js

    def after_minus(self, min_):
        s = self.at(min_)
        return f"({s})" if s.startswith("-") else s


def _known_at(ty, js, prec):
    return _Out(("known", ty), js, prec)


def _known(ty, js):
    return _known_at(ty, js, ATOM)


def _pending(inf):
    return _Out(inf, "", ATOM)


def needs_structural_eq(t):
    if isinstance(t, str):
        return t in ("json", "bytes")
    if t[0] in ("named", "list"):
        return True
    return needs_structural_eq(t[1])


def _range(signed, bits):
    if bits >= 64:
        return (-SAFE if signed else 0, SAFE)
    if signed:
        return (-(1 << (bits - 1)), (1 << (bits - 1)) - 1)
    return (0, (1 << bits) - 1)


def js_string(s):
    out = ['"']
    for c in s:
        o = ord(c)
        if c == '"':
            out.append('\\"')
        elif c == "\\":
            out.append("\\\\")
        elif c == "\n":
            out.append("\\n")
        elif c == "\r":
            out.append("\\r")
        elif c == "\t":
            out.append("\\t")
        elif o < 0x20 or o == 0x7F or o in (0x2028, 0x2029):
            out.append("\\u%04x" % o)
        else:
            out.append(c)
    out.append('"')
    return "".join(out)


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
            return inf[1], out.js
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
            signed, bits, _ = info
            if fractional:
                raise self.err(e, "LiteralDoesNotFit",
                               f"literal {shown} is not an integer and cannot be a {ty_text(ty)}")
            lo, hi = _range(signed, bits)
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
            js = f"-{digits}" if negative else digits
            return _known_at(ty, js, UNARY if negative else ATOM)
        if ty == "f64":
            try:
                v = float(text)
            except ValueError:
                v = float("inf")
            if v in (float("inf"), float("-inf")) or v != v:
                raise self.err(e, "LiteralDoesNotFit", f"literal {shown} does not fit in f64")
            js = f"-{_rust_f64(v)}" if neg else _rust_f64(v)
            return _known_at(ty, js, UNARY if neg else ATOM)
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
            return _known("string", js_string(l[1]))
        if l[0] == "null":
            if is_option(hint):
                return _known(hint, "null")
            if hint == "json":
                return _known("json", "null")
            if hint is not None:
                raise self.err(e, "NullNeedsOption",
                               f"null is only an option value, but {ty_text(hint)} is expected")
            return _pending("null")
        return self.literal(e, l[1], False, hint)

    def reference(self, e, path):
        b = self.scope.resolve_js(list(path))
        if b is None:
            raise self.err(e, "UnknownReference", f'Unknown reference "{".".join(path)}"')
        return _known(b.ty, b.js)

    def not_(self, a):
        o = self.go(a, None)
        o = self.require_bool(a, o, "!")
        return _known_at("bool", f"!{o.at(UNARY)}", UNARY)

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
            signed, bits, _ = info
            if not signed:
                raise self.err(e, "BadOperand", f"cannot negate {ty_text(t)}: it is unsigned")
            js = self.checked(signed, bits, f"0 - {o.at(MUL)}")
            return _known(t, js)
        if t == "f64":
            return _known_at(t, f"-{o.after_minus(UNARY)}", UNARY)
        raise self.err(a, "BadOperand", f'operator "-" needs a number, got {ty_text(t)}')

    def checked(self, signed, bits, expr):
        lo, hi = _range(signed, bits)
        ov = self.scope.overflow_error_js()
        return f"(($v) => $v >= {lo} && $v <= {hi} ? $v : {ov})({expr})"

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
                return self.compare(e, op, p[1], p[2], p[3])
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
        if needs_structural_eq(ty) and l.js != "null" and r.js != "null":
            not_ = "!" if op == "ne" else ""
            return _known_at("bool", f"{not_}{JSON_EQ}({l.js}, {r.js})", UNARY if op == "ne" else ATOM)
        sym = {"eq": "===", "ne": "!=="}.get(op, BIN_SYMBOL[op])
        ls, rs = l.at(ADD), r.at(ADD)
        return _known_at("bool", f"{ls} {sym} {rs}", CMP)

    def arithmetic(self, e, op, ty, l, r):
        sym = BIN_SYMBOL[op]
        if ty == "string":
            if op != "add":
                raise self.err(e, "BadOperand", f'operator "{sym}" needs numbers, got string')
            return _known_at(ty, f"{l.at(ADD)} + {r.at(MUL)}", ADD)
        if ty in ("timestamp", "duration"):
            raise self.err(e, "Unsupported",
                           f"arithmetic on {ty_text(ty)} is not supported: its representation has no fixed arithmetic")
        ov = self.scope.overflow_error_js()
        info = int_info(ty)
        if info is not None:
            signed, bits, _ = info
            if op in ("add", "sub", "mul"):
                lp, rp = (MUL, UNARY) if op == "mul" else (ADD, MUL)
                js = self.checked(signed, bits, f"{l.at(lp)} {sym} {r.at(rp)}")
            elif op == "rem":
                js = f"(($l, $r) => $r === 0 ? {ov} : $l % $r + 0)({l.js}, {r.js})"
            else:
                lo, hi = _range(signed, bits)
                js = (f"(($l, $r) => $r === 0 ? {ov} : (($v) => $v >= {lo} && $v <= {hi} ? $v : {ov})"
                      f"(($l - $l % $r) / $r + 0))({l.js}, {r.js})")
            return _known(ty, js)
        if ty == "f64":
            if op == "add":
                return _known_at(ty, f"{l.at(ADD)} + {r.at(MUL)}", ADD)
            if op == "sub":
                return _known_at(ty, f"{l.at(ADD)} - {r.at(MUL)}", ADD)
            if op == "mul":
                return _known_at(ty, f"{l.at(MUL)} * {r.at(UNARY)}", MUL)
            f = "/" if op == "div" else "%"
            return _known(ty, f"(($l, $r) => $r === 0 ? {ov} : $l {f} $r)({l.js}, {r.js})")
        raise self.err(e, "BadOperand", f'operator "{sym}" needs numbers, got {ty_text(ty)}')


def to_js(expr, scope):
    cx = _Cx(scope)
    out = cx.go(expr, None)
    return cx.known(expr, out)[1]


def to_js_as(expr, scope, expected):
    cx = _Cx(scope)
    out = cx.go(expr, expected)
    ty, js = cx.known(expr, out)
    if ty != expected:
        raise cx.err(expr, "Mismatch", f"expected {ty_text(expected)}, found {ty_text(ty)}")
    return js


def references(e, out):
    """Every dotted reference in an expression."""
    k = e.kind
    if k[0] == "ref":
        out.append(list(k[1]))
    elif k[0] == "un":
        references(k[2], out)
    elif k[0] == "bin":
        references(k[2], out)
        references(k[3], out)
