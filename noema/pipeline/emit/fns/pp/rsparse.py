"""A parser for the subset of Rust that specc's function renderer emits (what `syn` parses from the
`quote!` token streams there), producing the AST `rsprint` lays out as prettyplease does.

The input is the text of a token stream; it is parsed as `syn` would parse it, so the tree has the
same shape (parentheses kept as `paren`, macro bodies kept as token trees, statements split into
`local`, `item`, `expr` and `macro`).
"""

import re


class N:
    def __init__(self, k, **kw):
        self.k = k
        self.__dict__.update(kw)

    def __repr__(self):
        return "N(%s)" % ", ".join("%s=%r" % (k, v) for k, v in self.__dict__.items())


class ParseError(Exception):
    pass


# ---- tokens ----------------------------------------------------------------------------------
# ("id", text) ("lt", "'a") ("lit", text) ("p", ch, joint) ("d", ch) ("doc", text, inner)

_IDENT = re.compile(r"(?:r#)?[A-Za-z_][A-Za-z0-9_]*")
_NUM = re.compile(r"(?:0[xob][0-9a-fA-F_]+|[0-9][0-9_]*(?:\.[0-9][0-9_]*)?(?:[eE][+-]?[0-9_]+)?)(?:[iuf](?:8|16|32|64|128|size))?")
_PUNCT = set("!#$%&*+,-./:;<=>?@^|~")


def tokenize(src):
    toks = []
    i = 0
    n = len(src)
    while i < n:
        c = src[i]
        if c.isspace():
            i += 1
            continue
        if src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            line = src[i:j]
            if line.startswith("///") and not line.startswith("////"):
                toks.append(("doc", line[3:], False))
            elif line.startswith("//!"):
                toks.append(("doc", line[3:], True))
            i = j
            continue
        if src.startswith("/*", i):
            j = src.index("*/", i) + 2
            i = j
            continue
        if c == '"' or (c == "b" and src.startswith('b"', i)):
            j = i + (2 if c == "b" else 1)
            while src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            toks.append(("lit", src[i:j + 1]))
            i = j + 1
            continue
        if c == "r" and re.match(r'r#*"', src[i:i + 8]):
            m = re.match(r'r(#*)"', src[i:])
            end = '"' + m.group(1)
            j = src.index(end, i + len(m.group(0))) + len(end)
            toks.append(("lit", src[i:j]))
            i = j
            continue
        if c == "'":
            m = re.match(r"'(?:\\.[^']*|[^\\'])'", src[i:])
            if m and not re.match(r"'[A-Za-z_]\w*\s", src[i:]) or (m and len(m.group(0)) <= 4 and m.group(0)[2:3] == "'"):
                toks.append(("lit", m.group(0)))
                i += len(m.group(0))
                continue
            m = re.match(r"'[A-Za-z_]\w*", src[i:])
            toks.append(("lt", m.group(0)))
            i += len(m.group(0))
            continue
        if c.isdigit():
            m = _NUM.match(src, i)
            toks.append(("lit", m.group(0)))
            i = m.end()
            continue
        m = _IDENT.match(src, i)
        if m and (c.isalpha() or c == "_"):
            toks.append(("id", m.group(0)))
            i = m.end()
            continue
        if c in "()[]{}":
            toks.append(("d", c))
            i += 1
            continue
        if c in _PUNCT:
            nxt = src[i + 1] if i + 1 < n else ""
            toks.append(("p", c, nxt in _PUNCT))
            i += 1
            continue
        raise ParseError("unexpected character %r at %d" % (c, i))
    return toks


_OPS = ["<<=", ">>=", "...", "..=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=",
        "*=", "/=", "%=", "^=", "&=", "|=", "<<", ">>", ".."]

BIN_PREC = {
    "||": 3, "&&": 4,
    "==": 5, "!=": 5, "<": 5, "<=": 5, ">": 5, ">=": 5,
    "|": 6, "^": 7, "&": 8, "<<": 9, ">>": 9,
    "+": 10, "-": 10, "*": 11, "/": 11, "%": 11,
}
ASSIGN_OPS = {"=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<=", ">>="}
KEYWORDS_STOP = {"as"}


class Parser:
    def __init__(self, toks):
        self.t = toks
        self.i = 0

    # -- token helpers -----------------------------------------------------------------------
    def peek(self, k=0):
        j = self.i + k
        return self.t[j] if j < len(self.t) else ("eof",)

    def at_end(self):
        return self.i >= len(self.t)

    def op_at(self, k=0):
        """The multi-character operator (or single punct) at offset k, as the lexer joins them."""
        j = self.i + k
        if j >= len(self.t) or self.t[j][0] != "p":
            return None
        s = self.t[j][1]
        if not self.t[j][2]:
            return s
        for op in _OPS:
            ok = True
            for q, ch in enumerate(op):
                tj = j + q
                if tj >= len(self.t) or self.t[tj][0] != "p" or self.t[tj][1] != ch:
                    ok = False
                    break
                if q < len(op) - 1 and not self.t[tj][2]:
                    ok = False
                    break
            if ok:
                return op
        return s

    def eat_op(self, op):
        if self.op_at() == op:
            self.i += len(op)
            return True
        return False

    def expect_op(self, op):
        if not self.eat_op(op):
            raise ParseError("expected %r at %s" % (op, self.peek()))

    def is_kw(self, w, k=0):
        t = self.peek(k)
        return t[0] == "id" and t[1] == w

    def eat_kw(self, w):
        if self.is_kw(w):
            self.i += 1
            return True
        return False

    def expect_kw(self, w):
        if not self.eat_kw(w):
            raise ParseError("expected %s at %s" % (w, self.peek()))

    def is_d(self, ch, k=0):
        t = self.peek(k)
        return t[0] == "d" and t[1] == ch

    def eat_d(self, ch):
        if self.is_d(ch):
            self.i += 1
            return True
        return False

    def expect_d(self, ch):
        if not self.eat_d(ch):
            raise ParseError("expected %r at %s (token %d)" % (ch, self.peek(), self.i))

    def ident(self):
        t = self.peek()
        if t[0] != "id":
            raise ParseError("expected an identifier at %s" % (t,))
        self.i += 1
        return t[1]

    def group(self):
        """The tokens inside the bracket group at the cursor (cursor on the opener), as a nested
        token-tree list: ("g", open, [trees]) / leaf tokens."""
        open_ = self.peek()
        assert open_[0] == "d"
        close = {"(": ")", "[": "]", "{": "}"}[open_[1]]
        self.i += 1
        out = []
        while not self.is_d(close):
            t = self.peek()
            if t[0] == "d" and t[1] in "([{":
                inner = self.group()
                out.append(("g", t[1], inner))
            else:
                out.append(t)
                self.i += 1
        self.i += 1
        return out

    # -- attributes -------------------------------------------------------------------------
    def attrs(self, inner=False):
        out = []
        while True:
            t = self.peek()
            if t[0] == "doc" and t[2] == inner:
                self.i += 1
                out.append(N("doc", text=t[1], inner=inner))
            elif t[0] == "p" and t[1] == "#":
                j = 1
                is_inner = self.peek(1)[0] == "p" and self.peek(1)[1] == "!"
                if is_inner != inner:
                    break
                self.i += 2 if is_inner else 1
                tree = self.group()
                out.append(N("attr", tree=tree, inner=inner))
            else:
                break
        return out

    # -- paths and types -----------------------------------------------------------------------
    def path(self, mode):
        """mode 'expr' (turbofish) or 'type' (angle brackets directly)."""
        leading = self.eat_op("::")
        segs = []
        while True:
            name = self.ident()
            args = None
            if mode == "type" and self.is_op_single("<") and not self.is_lt_comparison():
                args = self.generic_args()
            elif mode == "type" and self.is_d("(") and name in ("Fn", "FnMut", "FnOnce"):
                args = self.paren_args()
            elif mode == "expr" and self.op_at() == "::" and self.is_op_single("<", 2):
                self.i += 2
                args = self.generic_args()
            segs.append((name, args))
            if self.op_at() == "::" and self.peek(2)[0] == "id":
                self.i += 2
                continue
            if mode == "type" and self.op_at() == "::" and self.is_op_single("<", 2):
                self.i += 2
                continue
            break
        return N("path", leading=leading, segs=segs)

    def is_lt_comparison(self):
        return False

    def is_op_single(self, ch, k=0):
        t = self.peek(k)
        return t[0] == "p" and t[1] == ch

    def generic_args(self):
        self.expect_op("<")
        args = []
        while not self.is_op_single(">"):
            t = self.peek()
            if t[0] == "lt":
                self.i += 1
                args.append(N("lifetime", name=t[1]))
            elif t[0] == "id" and self.peek(1)[0] == "p" and self.peek(1)[1] == "=" and not (
                    self.peek(1)[2] and self.peek(2)[0] == "p" and self.peek(2)[1] == "="):
                name = self.ident()
                self.i += 1
                args.append(N("assoc", name=name, ty=self.type_()))
            elif t[0] == "lit" or (t[0] == "d" and t[1] == "{"):
                args.append(N("const", e=self.expr_primary_arg()))
            else:
                args.append(self.type_())
            if not self.eat_op(","):
                break
        if not self.is_op_single(">"):
            raise ParseError("expected > at %s" % (self.peek(),))
        self.i += 1
        return args

    def expr_primary_arg(self):
        return self.expr()

    def paren_args(self):
        self.expect_d("(")
        inputs = []
        while not self.is_d(")"):
            inputs.append(self.type_())
            if not self.eat_op(","):
                break
        self.expect_d(")")
        out = None
        if self.eat_op("->"):
            out = self.type_()
        return N("paren_args", inputs=inputs, out=out)

    def type_(self):
        t = self.peek()
        if self.is_op_single("&") or self.op_at() == "&&":
            if self.op_at() == "&&":
                self.i += 2
                inner = self._ref_rest()
                return N("tref", lifetime=None, mut=False, elem=inner)
            self.i += 1
            return self._ref_rest()
        if t[0] == "d" and t[1] == "(":
            self.i += 1
            elems = []
            trailing = False
            while not self.is_d(")"):
                elems.append(self.type_())
                trailing = False
                if self.eat_op(","):
                    trailing = True
                else:
                    break
            self.expect_d(")")
            if len(elems) == 1 and not trailing:
                return N("tparen", elem=elems[0])
            return N("ttuple", elems=elems)
        if t[0] == "d" and t[1] == "[":
            self.i += 1
            elem = self.type_()
            if self.eat_op(";"):
                n = self.expr()
                self.expect_d("]")
                return N("tarray", elem=elem, len=n)
            self.expect_d("]")
            return N("tslice", elem=elem)
        if self.is_kw("impl"):
            self.i += 1
            return N("timpl", bounds=self.bounds())
        if self.is_kw("dyn"):
            self.i += 1
            return N("tdyn", bounds=self.bounds())
        if self.is_kw("fn"):
            self.i += 1
            self.expect_d("(")
            inputs = []
            while not self.is_d(")"):
                if self.peek()[0] == "id" and self.peek(1)[0] == "p" and self.peek(1)[1] == ":" and not (
                        self.peek(1)[2]):
                    name = self.ident()
                    self.i += 1
                else:
                    name = None
                inputs.append((name, self.type_()))
                if not self.eat_op(","):
                    break
            self.expect_d(")")
            out = self.type_() if self.eat_op("->") else None
            return N("tfn", inputs=inputs, out=out)
        if self.is_op_single("*"):
            self.i += 1
            const = self.eat_kw("const")
            if not const:
                self.expect_kw("mut")
            return N("tptr", mut=not const, elem=self.type_())
        if self.is_op_single("!"):
            self.i += 1
            return N("tnever")
        if t[0] == "id" and t[1] == "_":
            self.i += 1
            return N("tinfer")
        if self.is_op_single("<"):
            return self.qpath_type()
        p = self.path("type")
        return N("tpath", qself=None, path=p)

    def _ref_rest(self):
        lt = None
        if self.peek()[0] == "lt":
            lt = self.peek()[1]
            self.i += 1
        mut = self.eat_kw("mut")
        return N("tref", lifetime=lt, mut=mut, elem=self.type_())

    def qpath_type(self):
        qself, path = self.qpath("type")
        return N("tpath", qself=qself, path=path)

    def qpath(self, mode):
        """`<T as Trait>::rest`: (qself, path) with qself = (ty, position)."""
        self.i += 1  # <
        ty = self.type_()
        position = 0
        segs = []
        leading = False
        if self.eat_kw("as"):
            tp = self.path("type")
            segs = list(tp.segs)
            position = len(segs)
            leading = tp.leading
        if not self.is_op_single(">"):
            raise ParseError("expected > in a qualified path")
        self.i += 1
        while self.op_at() == "::":
            self.i += 2
            name = self.ident()
            args = None
            if mode == "expr" and self.op_at() == "::" and self.is_op_single("<", 2):
                self.i += 2
                args = self.generic_args()
            elif mode == "type" and self.is_op_single("<"):
                args = self.generic_args()
            segs.append((name, args))
        return (ty, position), N("path", leading=leading, segs=segs)

    def bounds(self):
        out = []
        while True:
            t = self.peek()
            if t[0] == "lt":
                self.i += 1
                out.append(N("blifetime", name=t[1]))
            else:
                maybe = False
                if self.is_op_single("?"):
                    self.i += 1
                    maybe = True
                out.append(N("btrait", maybe=maybe, path=self.path("type")))
            if self.is_op_single("+"):
                self.i += 1
                continue
            break
        return out

    def generics(self):
        """`<...>` of an item: list of params, or []."""
        if not self.is_op_single("<"):
            return []
        self.i += 1
        params = []
        while not self.is_op_single(">"):
            t = self.peek()
            if t[0] == "lt":
                self.i += 1
                bounds = []
                if self.eat_op(":"):
                    while self.peek()[0] == "lt":
                        bounds.append(self.peek()[1])
                        self.i += 1
                        if not self.is_op_single("+"):
                            break
                        self.i += 1
                params.append(N("lifetime_param", name=t[1], bounds=bounds))
            elif self.is_kw("const"):
                self.i += 1
                name = self.ident()
                self.expect_op(":")
                ty = self.type_()
                params.append(N("const_param", name=name, ty=ty))
            else:
                name = self.ident()
                bounds = []
                if self.is_op_single(":"):
                    self.i += 1
                    bounds = self.bounds() if not self.is_op_single(">") and not self.is_op_single(",") else []
                default = None
                if self.is_op_single("="):
                    self.i += 1
                    default = self.type_()
                params.append(N("type_param", name=name, bounds=bounds, default=default))
            if not self.eat_op(","):
                break
        if not self.is_op_single(">"):
            raise ParseError("expected > closing generics")
        self.i += 1
        return params

    def where_clause(self):
        preds = []
        if not self.eat_kw("where"):
            return preds
        while not (self.is_d("{") or self.is_op_single(";")):
            t = self.peek()
            if t[0] == "lt":
                self.i += 1
                self.expect_op(":")
                bs = []
                while self.peek()[0] == "lt":
                    bs.append(self.peek()[1])
                    self.i += 1
                    if not self.eat_op("+"):
                        break
                preds.append(N("wlifetime", name=t[1], bounds=bs))
            else:
                ty = self.type_()
                self.expect_op(":")
                preds.append(N("wtype", ty=ty, bounds=self.bounds()))
            if not self.eat_op(","):
                break
        return preds

    # -- patterns -----------------------------------------------------------------------------
    def pat(self):
        self.eat_op("|") if False else None
        first = self.pat_single()
        if self.op_at() == "|" and self.op_at() != "||":
            cases = [first]
            while self.op_at() == "|":
                self.i += 1
                cases.append(self.pat_single())
            return N("por", cases=cases)
        return first

    def pat_single(self):
        t = self.peek()
        if t[0] == "id" and t[1] == "_":
            self.i += 1
            return N("pwild")
        if self.is_op_single("&") or self.op_at() == "&&":
            if self.op_at() == "&&":
                self.i += 2
                inner = N("pref", mut=self.eat_kw("mut"), pat=self.pat_single())
                return N("pref", mut=False, pat=inner)
            self.i += 1
            mut = self.eat_kw("mut")
            return N("pref", mut=mut, pat=self.pat_single())
        if t[0] == "d" and t[1] == "(":
            self.i += 1
            elems = []
            trailing = False
            while not self.is_d(")"):
                elems.append(self.pat())
                trailing = False
                if self.eat_op(","):
                    trailing = True
                else:
                    break
            self.expect_d(")")
            if len(elems) == 1 and not trailing:
                return N("pparen", pat=elems[0])
            return N("ptuple", elems=elems, trailing=trailing)
        if t[0] == "d" and t[1] == "[":
            self.i += 1
            elems = []
            while not self.is_d("]"):
                elems.append(self.pat())
                if not self.eat_op(","):
                    break
            self.expect_d("]")
            return N("pslice", elems=elems)
        if self.op_at() == "..":
            self.i += 2
            return N("prest")
        if t[0] == "lit" or self.is_op_single("-"):
            neg = False
            if self.is_op_single("-"):
                self.i += 1
                neg = True
            lit = self.peek()
            self.i += 1
            e = N("lit", text=("-" if neg else "") + lit[1]) if False else N("lit", text=lit[1])
            if neg:
                e = N("unary", op="-", e=e)
            if self.op_at() in ("..=", ".."):
                limits = self.op_at()
                self.i += len(limits)
                end = None
                if self.peek()[0] in ("lit", "id"):
                    end = self.pat_range_end()
                return N("prange", start=e, end=end, limits=limits)
            return N("plit", e=e)
        if self.is_kw("true") or self.is_kw("false"):
            self.i += 1
            return N("plit", e=N("lit", text=t[1]))
        if self.is_kw("ref") or self.is_kw("mut"):
            by_ref = self.eat_kw("ref")
            mut = self.eat_kw("mut")
            name = self.ident()
            sub = None
            if self.is_op_single("@"):
                self.i += 1
                sub = self.pat_single()
            return N("pident", by_ref=by_ref, mut=mut, name=name, sub=sub)
        if self.is_op_single("<"):
            qs, p = self.qpath("expr")
            return N("ppath", qself=qs, path=p)
        # a path, tuple-struct, struct, or an identifier
        p = self.path("expr")
        if self.is_d("("):
            self.i += 1
            elems = []
            while not self.is_d(")"):
                elems.append(self.pat())
                if not self.eat_op(","):
                    break
            self.expect_d(")")
            return N("ptstruct", path=p, elems=elems)
        if self.is_d("{"):
            self.i += 1
            fields = []
            rest = False
            while not self.is_d("}"):
                if self.op_at() == "..":
                    self.i += 2
                    rest = True
                    break
                by_ref = self.eat_kw("ref")
                mut = self.eat_kw("mut")
                name = self.ident()
                if self.is_op_single(":") and not (self.peek()[0] == "p" and self.peek()[2]):
                    self.i += 1
                    fields.append((name, self.pat(), True))
                else:
                    fields.append((name, N("pident", by_ref=by_ref, mut=mut, name=name, sub=None), False))
                if not self.eat_op(","):
                    break
            self.expect_d("}")
            return N("pstruct", path=p, fields=fields, rest=rest)
        if len(p.segs) == 1 and not p.leading and p.segs[0][1] is None and not p.segs[0][0][0].isupper():
            sub = None
            if self.is_op_single("@"):
                self.i += 1
                sub = self.pat_single()
            return N("pident", by_ref=False, mut=False, name=p.segs[0][0], sub=sub)
        if len(p.segs) == 1 and p.segs[0][1] is None and not p.leading:
            return N("pident", by_ref=False, mut=False, name=p.segs[0][0], sub=None)
        return N("ppath", qself=None, path=p)

    def pat_range_end(self):
        t = self.peek()
        self.i += 1
        return N("lit", text=t[1]) if t[0] == "lit" else N("path_e", name=t[1])

    # -- expressions --------------------------------------------------------------------------
    def expr(self, no_struct=False):
        return self.assign(no_struct)

    def assign(self, ns):
        left = self.range_(ns)
        op = self.op_at()
        if op in ASSIGN_OPS and op != "==":
            self.i += len(op)
            right = self.assign(ns)
            if op == "=":
                return N("assign", l=left, r=right)
            return N("binary", op=op, l=left, r=right)
        return left

    def range_(self, ns):
        if self.op_at() in ("..", "..="):
            op = self.op_at()
            self.i += len(op)
            end = None
            if self.starts_expr(ns):
                end = self.binary(3, ns)
            return N("range", start=None, end=end, limits=op)
        left = self.binary(3, ns)
        if self.op_at() in ("..", "..="):
            op = self.op_at()
            self.i += len(op)
            end = None
            if self.starts_expr(ns):
                end = self.binary(3, ns)
            return N("range", start=left, end=end, limits=op)
        return left

    def starts_expr(self, ns):
        t = self.peek()
        if t[0] in ("id", "lit", "lt"):
            return not (t[0] == "id" and t[1] in ("as",))
        if t[0] == "d":
            return t[1] in "([" or (t[1] == "{" and not ns)
        if t[0] == "p":
            return t[1] in "-!*&|<"
        return False

    def binary(self, min_prec, ns):
        left = self.unary(ns)
        while True:
            op = self.op_at()
            if self.is_kw("as"):
                self.i += 1
                ty = self.type_()
                left = N("cast", e=left, ty=ty)
                continue
            if op in BIN_PREC and not (op in ASSIGN_OPS):
                prec = BIN_PREC[op]
                if prec < min_prec:
                    break
                if op == "|" and False:
                    break
                self.i += len(op)
                right = self.binary(prec + 1, ns)
                left = N("binary", op=op, l=left, r=right)
                continue
            break
        return left

    def unary(self, ns):
        op = self.op_at()
        if op == "&&":
            self.i += 2
            mut = self.eat_kw("mut")
            inner = N("ref", mut=mut, e=self.unary(ns))
            return N("ref", mut=False, e=inner)
        t = self.peek()
        if t[0] == "p" and t[1] == "&":
            self.i += 1
            mut = self.eat_kw("mut")
            return N("ref", mut=mut, e=self.unary(ns))
        if t[0] == "p" and t[1] in "-!*":
            self.i += 1
            return N("unary", op=t[1], e=self.unary(ns))
        if self.is_kw("return") or self.is_kw("break"):
            return self.primary(ns)
        return self.postfix(self.primary(ns), ns)

    def postfix(self, e, ns):
        while True:
            t = self.peek()
            if t[0] == "d" and t[1] == "(":
                args = self.call_args()
                e = N("call", func=e, args=args)
            elif t[0] == "d" and t[1] == "[":
                self.i += 1
                idx = self.expr()
                self.expect_d("]")
                e = N("index", e=e, idx=idx)
            elif t[0] == "p" and t[1] == "?" :
                self.i += 1
                e = N("try", e=e)
            elif t[0] == "p" and t[1] == "." and self.op_at() != "..":
                self.i += 1
                t2 = self.peek()
                if t2[0] == "lit":
                    self.i += 1
                    e = N("field", e=e, member=t2[1], named=False)
                    continue
                name = self.ident()
                turbofish = None
                if self.op_at() == "::" and self.is_op_single("<", 2):
                    self.i += 2
                    turbofish = self.generic_args()
                if self.is_d("("):
                    args = self.call_args()
                    e = N("mcall", recv=e, method=name, turbofish=turbofish, args=args)
                elif name == "await":
                    raise ParseError("await")
                else:
                    e = N("field", e=e, member=name, named=True)
            else:
                break
        return e

    def call_args(self):
        self.expect_d("(")
        args = []
        while not self.is_d(")"):
            args.append(self.expr())
            if not self.eat_op(","):
                break
        self.expect_d(")")
        return args

    def primary(self, ns):
        t = self.peek()
        k = t[0]
        if k == "lit":
            self.i += 1
            return N("lit", text=t[1])
        if k == "d":
            c = t[1]
            if c == "(":
                self.i += 1
                elems = []
                trailing = False
                while not self.is_d(")"):
                    elems.append(self.expr())
                    trailing = False
                    if self.eat_op(","):
                        trailing = True
                    else:
                        break
                self.expect_d(")")
                if len(elems) == 1 and not trailing:
                    return N("paren", e=elems[0])
                return N("tuple", elems=elems)
            if c == "[":
                self.i += 1
                elems = []
                while not self.is_d("]"):
                    elems.append(self.expr())
                    if self.is_op_single(";"):
                        self.i += 1
                        n = self.expr()
                        self.expect_d("]")
                        return N("repeat", e=elems[0], len=n)
                    if not self.eat_op(","):
                        break
                self.expect_d("]")
                return N("array", elems=elems)
            if c == "{":
                return self.block_expr(None)
            raise ParseError("unexpected %s" % (t,))
        if k == "lt":
            # a label: 'a: loop {}
            label = t[1]
            self.i += 1
            self.expect_op(":")
            return self.block_expr(label)
        if k == "p":
            if t[1] == "|" or self.op_at() == "||":
                return self.closure(ns, False)
            if t[1] == "<":
                qs, p = self.qpath("expr")
                return self.path_tail(N("path_e", qself=qs, path=p), ns)
            raise ParseError("unexpected %s" % (t,))
        # identifiers and keywords
        w = t[1]
        if w == "if":
            return self.if_expr()
        if w == "match":
            self.i += 1
            scrut = self.expr(no_struct=True)
            self.expect_d("{")
            arms = []
            while not self.is_d("}"):
                arms.append(self.arm())
            self.expect_d("}")
            return N("match", e=scrut, arms=arms)
        if w in ("for", "while", "loop", "unsafe"):
            return self.block_expr(None)
        if w == "move":
            self.i += 1
            return self.closure(ns, True)
        if w == "return":
            self.i += 1
            e = self.expr(ns) if self.starts_expr(ns) and not self.is_d("}") else None
            return N("return", e=e)
        if w == "break":
            self.i += 1
            label = None
            if self.peek()[0] == "lt":
                label = self.peek()[1]
                self.i += 1
            e = self.expr(ns) if self.starts_expr(ns) else None
            return N("break", label=label, e=e)
        if w == "continue":
            self.i += 1
            return N("continue", label=None)
        if w == "let":
            self.i += 1
            p = self.pat()
            self.expect_op("=")
            e = self.binary(5, True)  # the scrutinee binds tighter than && and ||
            return N("let", pat=p, e=e)
        if w in ("true", "false"):
            self.i += 1
            return N("lit", text=w)
        p = self.path("expr")
        return self.path_tail(N("path_e", qself=None, path=p), ns)

    def path_tail(self, pe, ns):
        # a macro call
        if self.is_op_single("!") and not (self.peek()[2] and self.peek(1)[0] == "p" and self.peek(1)[1] == "="):
            if self.peek(1)[0] == "d":
                self.i += 1
                open_ = self.peek()[1]
                tokens = self.group()
                return N("macro", path=pe.path, delim=open_, tokens=tokens)
        if self.is_d("{") and not ns and self.looks_like_struct(pe):
            return self.struct_lit(pe)
        return pe

    def looks_like_struct(self, pe):
        # `Path { field: ..` / `Path { field, ..` / `Path { }` / `Path { ..rest }`
        if pe.qself is not None:
            return False
        name = pe.path.segs[-1][0]
        if not (name[:1].isupper()):
            return False
        t1, t2 = self.peek(1), self.peek(2)
        if t1[0] == "d" and t1[1] == "}":
            return True
        if t1[0] == "id" and t2[0] == "p" and t2[1] in ":,":
            return True
        if t1[0] == "id" and t2[0] == "d" and t2[1] == "}":
            return True
        if t1[0] == "p" and t1[1] == ".":
            return True
        return False

    def struct_lit(self, pe):
        self.expect_d("{")
        fields = []
        rest = None
        while not self.is_d("}"):
            if self.op_at() == "..":
                self.i += 2
                rest = self.expr()
                break
            t = self.peek()
            if t[0] == "lit":
                name = t[1]
                self.i += 1
            else:
                name = self.ident()
            if self.is_op_single(":") and not self.peek()[2]:
                self.i += 1
                fields.append((name, self.expr(), True))
            else:
                fields.append((name, None, False))
            if not self.eat_op(","):
                break
        self.expect_d("}")
        return N("struct", path=pe.path, qself=pe.qself, fields=fields, rest=rest)

    def closure(self, ns, move):
        inputs = []
        if self.op_at() == "||":
            self.i += 2
        else:
            self.expect_op("|")
            while not self.is_op_single("|"):
                p = self.pat_single()
                if self.is_op_single(":") and not self.peek()[2]:
                    self.i += 1
                    p = N("ptype", pat=p, ty=self.type_())
                inputs.append(p)
                if not self.eat_op(","):
                    break
            self.expect_op("|")
        output = None
        if self.eat_op("->"):
            output = self.type_()
            body = self.block_expr(None)
        else:
            body = self.expr(ns)
        return N("closure", move=move, inputs=inputs, output=output, body=body)

    def if_expr(self):
        self.expect_kw("if")
        cond = self.expr(no_struct=True)
        then = self.block()
        els = None
        if self.eat_kw("else"):
            if self.is_kw("if"):
                els = self.if_expr()
            else:
                els = self.block_expr(None)
        return N("if", cond=cond, then=then, els=els)

    def arm(self):
        attrs = self.attrs()
        self.eat_op("|") if False else None
        p = self.pat()
        guard = None
        if self.eat_kw("if"):
            guard = self.expr()
        self.expect_op("=>")
        body = self.expr()
        needs_comma = body.k not in ("if", "match", "block", "while", "loop", "for") 
        if not self.eat_op(","):
            if needs_comma and not self.is_d("}"):
                raise ParseError("expected , after a match arm at %s" % (self.peek(),))
        return N("arm", pat=p, guard=guard, body=body)

    def block_expr(self, label):
        if self.is_kw("loop"):
            self.i += 1
            return N("loop", label=label, body=self.block())
        if self.is_kw("while"):
            self.i += 1
            cond = self.expr(no_struct=True)
            return N("while", label=label, cond=cond, body=self.block())
        if self.is_kw("for"):
            self.i += 1
            p = self.pat()
            self.expect_kw("in")
            it = self.expr(no_struct=True)
            return N("for", label=label, pat=p, iter=it, body=self.block())
        if self.is_kw("unsafe"):
            self.i += 1
            return N("unsafe", block=self.block())
        return N("block", label=label, block=self.block())

    def block(self):
        self.expect_d("{")
        stmts = self.stmts("}")
        self.expect_d("}")
        return N("blk", stmts=stmts)

    # -- statements ---------------------------------------------------------------------------
    def stmts(self, close):
        out = []
        while not (self.is_d(close) if close else self.at_end()):
            out.extend(self.stmt(close))
        return out

    def stmt(self, close):
        while self.eat_op(";"):
            pass
        if (self.is_d(close) if close else self.at_end()):
            return []
        attrs = self.attrs()
        t = self.peek()
        if self.is_kw("let"):
            self.i += 1
            p = self.pat()
            if self.is_op_single(":") and not self.peek()[2]:
                self.i += 1
                p = N("ptype", pat=p, ty=self.type_())
            init = None
            diverge = None
            if self.is_op_single("=") and self.op_at() == "=":
                self.i += 1
                init = self.expr()
                if self.eat_kw("else"):
                    diverge = self.block_expr(None)
            self.expect_op(";")
            return [N("local", attrs=attrs, pat=p, init=init, diverge=diverge)]
        if self.item_start():
            return [N("item", item=self.item(attrs))]
        # macro statement
        if t[0] == "id" and self.peek(1)[0] == "p" and self.peek(1)[1] == "!" and self.peek(2)[0] == "d" \
                and not (self.peek(1)[2] and self.peek(2)[0] == "p"):
            save = self.i
            path = self.path("expr")
            self.i += 1
            open_ = self.peek()[1]
            tokens = self.group()
            mac = N("macro", path=path, delim=open_, tokens=tokens)
            nxt = self.peek()
            is_dot = nxt[0] == "p" and nxt[1] in ".?"
            if self.is_op_single(";"):
                self.i += 1
                return [N("smacro", attrs=attrs, mac=mac, semi=True)]
            if (self.is_d(close) if close else self.at_end()):
                return [N("smacro", attrs=attrs, mac=mac, semi=False)]
            if open_ == "{" and not (nxt[0] == "p" and nxt[1] in ".?"):
                return [N("smacro", attrs=attrs, mac=mac, semi=False)]
            self.i = save
        e = self.expr()
        if self.is_op_single(";"):
            self.i += 1
            return [N("sexpr", e=e, semi=True)]
        if self.is_block_like(e) or (self.is_d(close) if close else self.at_end()):
            return [N("sexpr", e=e, semi=False)]
        raise ParseError("expected ; after an expression at %s (token %d)" % (self.peek(), self.i))

    def is_block_like(self, e):
        return e.k in ("if", "match", "block", "while", "loop", "for", "unsafe")

    def item_start(self):
        t = self.peek()
        if t[0] != "id":
            return False
        w = t[1]
        if w in ("fn", "struct", "enum", "impl", "mod", "use", "const", "static", "type", "trait", "pub"):
            if w == "const" and self.peek(1)[0] == "d":
                return False
            return True
        if w == "unsafe" and self.is_kw("fn", 1):
            return True
        return False

    # -- items ----------------------------------------------------------------------------------
    def vis(self):
        if self.eat_kw("pub"):
            if self.is_d("("):
                self.i += 1
                if self.eat_kw("in"):
                    p = self.path("type")
                else:
                    p = self.path("type")
                self.expect_d(")")
                return ("restricted", p)
            return ("public",)
        return None

    def item(self, attrs):
        vis = self.vis()
        if self.is_kw("fn"):
            return self.fn_item(attrs, vis)
        if self.eat_kw("struct"):
            name = self.ident()
            generics = self.generics()
            where = self.where_clause()
            if self.is_d("{"):
                self.i += 1
                fields = self.named_fields()
                return N("struct_item", attrs=attrs, vis=vis, name=name, generics=generics, where=where,
                         fields=("named", fields))
            if self.is_d("("):
                fields = self.tuple_fields()
                where = where or self.where_clause()
                self.expect_op(";")
                return N("struct_item", attrs=attrs, vis=vis, name=name, generics=generics, where=where,
                         fields=("unnamed", fields))
            self.expect_op(";")
            return N("struct_item", attrs=attrs, vis=vis, name=name, generics=generics, where=where,
                     fields=("unit", []))
        if self.eat_kw("enum"):
            name = self.ident()
            generics = self.generics()
            where = self.where_clause()
            self.expect_d("{")
            variants = []
            while not self.is_d("}"):
                vattrs = self.attrs()
                vname = self.ident()
                fields = ("unit", [])
                if self.is_d("{"):
                    self.i += 1
                    fields = ("named", self.named_fields())
                elif self.is_d("("):
                    fields = ("unnamed", self.tuple_fields())
                disc = None
                if self.is_op_single("="):
                    self.i += 1
                    disc = self.expr()
                variants.append(N("variant", attrs=vattrs, name=vname, fields=fields, disc=disc))
                if not self.eat_op(","):
                    break
            self.expect_d("}")
            return N("enum_item", attrs=attrs, vis=vis, name=name, generics=generics, where=where, variants=variants)
        if self.eat_kw("impl"):
            generics = self.generics()
            neg = False
            trait = None
            ty = self.type_()
            if self.eat_kw("for"):
                trait = ty.path
                ty = self.type_()
            where = self.where_clause()
            self.expect_d("{")
            iattrs = self.attrs(inner=True)
            items = []
            while not self.is_d("}"):
                a = self.attrs()
                v = self.vis()
                if self.is_kw("fn"):
                    items.append(self.fn_item(a, v))
                elif self.eat_kw("type"):
                    name = self.ident()
                    self.expect_op("=")
                    t = self.type_()
                    self.expect_op(";")
                    items.append(N("type_item", attrs=a, vis=v, name=name, generics=[], ty=t))
                elif self.eat_kw("const"):
                    name = self.ident()
                    self.expect_op(":")
                    t = self.type_()
                    self.expect_op("=")
                    e = self.expr()
                    self.expect_op(";")
                    items.append(N("const_item", attrs=a, vis=v, name=name, ty=t, e=e))
                else:
                    raise ParseError("impl item at %s" % (self.peek(),))
            self.expect_d("}")
            return N("impl_item", attrs=attrs + iattrs, generics=generics, trait=trait, ty=ty, where=where, items=items)
        if self.eat_kw("mod"):
            name = self.ident()
            if self.eat_op(";"):
                return N("mod_item", attrs=attrs, vis=vis, name=name, items=None)
            self.expect_d("{")
            inner = self.attrs(inner=True)
            items = self.items("}")
            self.expect_d("}")
            return N("mod_item", attrs=attrs + inner, vis=vis, name=name, items=items)
        if self.eat_kw("use"):
            tree = self.use_tree()
            self.expect_op(";")
            return N("use_item", attrs=attrs, vis=vis, tree=tree)
        if self.eat_kw("const") or self.eat_kw("static"):
            name = self.ident()
            self.expect_op(":")
            ty = self.type_()
            self.expect_op("=")
            e = self.expr()
            self.expect_op(";")
            return N("const_item", attrs=attrs, vis=vis, name=name, ty=ty, e=e)
        if self.eat_kw("type"):
            name = self.ident()
            generics = self.generics()
            self.expect_op("=")
            ty = self.type_()
            self.expect_op(";")
            return N("type_item", attrs=attrs, vis=vis, name=name, generics=generics, ty=ty)
        raise ParseError("item at %s" % (self.peek(),))

    def named_fields(self):
        fields = []
        while not self.is_d("}"):
            a = self.attrs()
            v = self.vis()
            name = self.ident()
            self.expect_op(":")
            fields.append(N("field_def", attrs=a, vis=v, name=name, ty=self.type_()))
            if not self.eat_op(","):
                break
        self.expect_d("}")
        return fields

    def tuple_fields(self):
        self.expect_d("(")
        fields = []
        while not self.is_d(")"):
            a = self.attrs()
            v = self.vis()
            fields.append(N("field_def", attrs=a, vis=v, name=None, ty=self.type_()))
            if not self.eat_op(","):
                break
        self.expect_d(")")
        return fields

    def use_tree(self):
        if self.is_d("{"):
            self.i += 1
            items = []
            while not self.is_d("}"):
                items.append(self.use_tree())
                if not self.eat_op(","):
                    break
            self.expect_d("}")
            return N("use_group", items=items)
        if self.is_op_single("*"):
            self.i += 1
            return N("use_glob")
        name = self.ident()
        if self.op_at() == "::":
            self.i += 2
            return N("use_path", name=name, tree=self.use_tree())
        if self.eat_kw("as"):
            return N("use_rename", name=name, rename=self.ident())
        return N("use_name", name=name)

    def fn_item(self, attrs, vis):
        self.expect_kw("fn")
        name = self.ident()
        generics = self.generics()
        self.expect_d("(")
        inputs = []
        while not self.is_d(")"):
            a = self.attrs()
            inputs.append(self.fn_arg())
            if not self.eat_op(","):
                break
        self.expect_d(")")
        out = self.type_() if self.eat_op("->") else None
        where = self.where_clause()
        if self.is_op_single(";"):
            self.i += 1
            return N("fn_item", attrs=attrs, vis=vis, name=name, generics=generics, inputs=inputs, out=out,
                     where=where, body=None)
        self.expect_d("{")
        inner = self.attrs(inner=True)
        stmts = self.stmts("}")
        self.expect_d("}")
        return N("fn_item", attrs=attrs + inner, vis=vis, name=name, generics=generics, inputs=inputs, out=out,
                 where=where, body=N("blk", stmts=stmts))

    def fn_arg(self):
        # receivers: self, mut self, &self, &mut self, &'a self, self: T
        save = self.i
        ref = False
        lt = None
        if self.is_op_single("&"):
            self.i += 1
            ref = True
            if self.peek()[0] == "lt":
                lt = self.peek()[1]
                self.i += 1
        mut = self.eat_kw("mut")
        if self.is_kw("self") and not (self.peek(1)[0] == "p" and self.peek(1)[1] == ":" and self.peek(1)[2]):
            self.i += 1
            ty = None
            if self.is_op_single(":"):
                self.i += 1
                ty = self.type_()
            return N("receiver", ref=ref, lifetime=lt, mut=mut, ty=ty)
        self.i = save
        p = self.pat()
        self.expect_op(":")
        return N("typed_arg", pat=p, ty=self.type_())

    def items(self, close):
        out = []
        while not (self.is_d(close) if close else self.at_end()):
            attrs = self.attrs()
            out.append(self.item(attrs))
        return out


def parse_file(text):
    p = Parser(tokenize(text))
    inner = p.attrs(inner=True)
    items = p.items(None)
    return N("file", attrs=inner, items=items)
