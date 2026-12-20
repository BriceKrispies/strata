"""Port of specc's `function/syntax.rs`: the body language of functions, parsed as
Exegra parses it (`src/core/function-syntax.js`). Same grammar, same node shapes.
"""

KEYWORDS = ["let", "in", "if", "then", "else", "match", "call", "try", "true", "false", "null"]
BINDER_OPS = ["map", "filter", "find", "any", "all", "sortBy", "fold"]

# UnOp
NOT, NEG = "Not", "Neg"

BIN_SYMBOLS = {
    "Implies": "=>", "Or": "||", "And": "&&", "Eq": "==", "Ne": "!=", "Lt": "<",
    "Le": "<=", "Gt": ">", "Ge": ">=", "Add": "+", "Sub": "-", "Mul": "*",
    "Div": "/", "Rem": "%",
}
BIN_PARSE = {v: k for k, v in BIN_SYMBOLS.items()}

# Res
UNRESOLVED, VAR, ENUM, UNIT, LANGUAGE = "Unresolved", "Var", "Enum", "Unit", "Language"


class SyntaxError_(Exception):
    def __init__(self, message, pos):
        Exception.__init__(self, message)
        self.message = message
        self.pos = pos


class Pattern:
    """`Wild` (wild=True) or `Case` (name, bind, fields)."""

    def __init__(self, wild=False, name=None, bind=None, fields=None):
        self.wild = wild
        self.name = name
        self.bind = bind
        self.fields = fields  # list of (field, bind) or None


class Arm:
    def __init__(self, pat, body):
        self.pat = pat
        self.body = body


class Op:
    def __init__(self, name):
        self.name = name
        self.binder = None  # (name, Expr)
        self.acc = None  # (name, Expr)
        self.args = []


class Expr:
    """kind is one of: Num Str Bool Null Unit Ref Un Bin Field If Let Match List EmptyMap
    Ctor Newtype Op Call Try. `a` holds the kind's payload as a tuple."""

    __slots__ = ("kind", "a", "ty", "res")

    def __init__(self, kind, *a):
        self.kind = kind
        self.a = list(a)
        self.ty = None
        # Ref carries a Res as its last payload slot: a[1].

    def get_ty(self):
        from . import typing_ as T
        return self.ty if self.ty is not None else T.UNKNOWN


OPS = ["=>", "||", "&&", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "!", "(", ")",
       ".", "{", "}", "[", "]", ",", ":", "="]


def _is_ident_start(c):
    return (c.isascii() and c.isalpha()) or c == "_"


def _is_ident_char(c):
    return (c.isascii() and c.isalnum()) or c == "_"


def _ident_at(chars, i):
    if not (i < len(chars) and _is_ident_start(chars[i])):
        return None
    j = i + 1
    while True:
        while j < len(chars) and _is_ident_char(chars[j]):
            j += 1
        if j < len(chars) and chars[j] == "-" and j + 1 < len(chars) and _is_ident_start(chars[j + 1]):
            j += 2
            continue
        return j


def tokenize(src):
    chars = list(src)
    out = []
    i = 0
    n = len(chars)
    while i < n:
        c = chars[i]
        if c in " \t\n\r":
            i += 1
            continue
        if c == '"' or c == "'":
            end = None
            for k in range(i + 1, n):
                if chars[k] == c:
                    end = k
                    break
            if end is None:
                raise SyntaxError_("Unterminated string literal", i)
            out.append(("Str", "".join(chars[i + 1:end]), i))
            i = end + 1
            continue
        if c.isascii() and c.isdigit():
            j = i
            while j < n and chars[j].isascii() and chars[j].isdigit():
                j += 1
            if j < n and chars[j] == "." and j + 1 < n and chars[j + 1].isascii() and chars[j + 1].isdigit():
                j += 1
                while j < n and chars[j].isascii() and chars[j].isdigit():
                    j += 1
            out.append(("Num", "".join(chars[i:j]), i))
            i = j
            continue
        j = _ident_at(chars, i)
        if j is not None:
            out.append(("Id", "".join(chars[i:j]), i))
            i = j
            continue
        rest = src[i:]
        op = next((o for o in OPS if rest.startswith(o)), None)
        if op is None:
            raise SyntaxError_("Unexpected character '%s'" % c, i)
        out.append(("Op", op, i))
        i += len(op)
    out.append(("End", None, len(src)))
    return out


def is_bindable_name(s):
    chars = list(s)
    return _ident_at(chars, 0) == len(chars) and s not in KEYWORDS and s != "_"


BINARY = [["=>"], ["||"], ["&&"], ["==", "!="], ["<", "<=", ">", ">="], ["+", "-"], ["*", "/", "%"]]


def parse(src):
    toks = tokenize(src)
    p = _Parser(toks)
    e = p.expr()
    if p.peek()[0] != "End":
        raise p.error("Unexpected " + p.show())
    return e


class _Parser:
    def __init__(self, toks):
        self.toks = toks
        self.p = 0
        self.no_struct = False

    def peek(self):
        return self.toks[self.p]

    def pos(self):
        return self.toks[self.p][2]

    def show(self):
        k, v, _ = self.peek()
        if k == "End":
            return "the end of the expression"
        if k in ("Str", "Num", "Id", "Op"):
            return '"%s"' % v
        return ""

    def error(self, message):
        return SyntaxError_(message, self.pos())

    def is_op(self, v):
        t = self.peek()
        return t[0] == "Op" and t[1] == v

    def is_word(self, v):
        t = self.peek()
        return t[0] == "Id" and t[1] == v

    def expect_op(self, v):
        if not self.is_op(v):
            raise self.error('Expected "%s", found %s' % (v, self.show()))
        self.p += 1

    def expect_word(self, v):
        if not self.is_word(v):
            raise self.error('Expected "%s", found %s' % (v, self.show()))
        self.p += 1

    def name(self, what):
        t = self.peek()
        if t[0] == "Id" and t[1] not in KEYWORDS:
            self.p += 1
            return t[1]
        raise self.error("Expected %s, found %s" % (what, self.show()))

    def field_name(self, what):
        t = self.peek()
        if t[0] == "Id":
            self.p += 1
            return t[1]
        raise self.error("Expected %s, found %s" % (what, self.show()))

    def bind_name(self, what):
        pos = self.pos()
        n = self.name(what)
        if n == "_":
            raise SyntaxError_('%s cannot be "_"' % what, pos)
        return n

    def nested(self, f):
        saved = self.no_struct
        self.no_struct = False
        try:
            return f()
        finally:
            self.no_struct = saved

    def expr(self):
        return self.binary(0)

    def binary(self, level):
        if level >= len(BINARY):
            return self.unary()
        left = self.binary(level + 1)
        while True:
            t = self.peek()
            if not (t[0] == "Op" and t[1] in BINARY[level]):
                break
            op = t[1]
            self.p += 1
            bin_ = BIN_PARSE[op]
            if bin_ == "Implies":
                right = self.binary(level)
                return Expr("Bin", bin_, left, right)
            right = self.binary(level + 1)
            left = Expr("Bin", bin_, left, right)
        return left

    def unary(self):
        if self.is_op("!") or self.is_op("-"):
            op = NOT if self.is_op("!") else NEG
            self.p += 1
            a = self.unary()
            return Expr("Un", op, a)
        if self.is_word("try"):
            self.p += 1
            a = self.unary()
            return Expr("Try", a)
        return self.postfix()

    def postfix(self):
        e = self.primary()
        while self.is_op("."):
            self.p += 1
            name = self.field_name('a field name after "."')
            e = Expr("Field", e, name)
        return e

    def pattern(self):
        n = self.field_name("a pattern")
        if n == "_":
            return Pattern(wild=True)
        if self.is_op("("):
            self.p += 1
            bind = self.name("a name or _")
            self.expect_op(")")
            return Pattern(name=n, bind=bind)
        if self.is_op("{"):
            self.p += 1
            fields = []
            while not self.is_op("}"):
                field = self.field_name("a field name")
                bind = field
                if self.is_op(":"):
                    self.p += 1
                    bind = self.name("a name or _")
                elif field in KEYWORDS:
                    raise self.error(
                        "the field %s is a word the language keeps; bind it to a name, as %s: x" % (field, field))
                fields.append((field, bind))
                if not self.is_op(","):
                    break
                self.p += 1
            self.expect_op("}")
            return Pattern(name=n, fields=fields)
        return Pattern(name=n)

    def list_of_exprs(self, close):
        items = []
        if not self.is_op(close):
            items.append(self.expr())
            while self.is_op(","):
                self.p += 1
                items.append(self.expr())
        self.expect_op(close)
        return items

    def builtin(self, name):
        self.expect_op("(")

        def body():
            op = Op(name)
            if name in BINDER_OPS:
                bname = self.bind_name("the name a list operation binds")
                self.expect_word("in")
                src = self.expr()
                op.binder = (bname, src)
                self.expect_op(",")
                if name == "fold":
                    acc = self.bind_name("the accumulator name of fold")
                    self.expect_op("=")
                    init = self.expr()
                    op.acc = (acc, init)
                    self.expect_op(",")
                op.args.append(self.expr())
                self.expect_op(")")
            else:
                op.args = self.list_of_exprs(")")
            return Expr("Op", op)

        return self.nested(body)

    def primary(self):
        pos = self.pos()
        k, v, _ = self.peek()
        if k == "Num":
            self.p += 1
            return Expr("Num", v)
        if k == "Str":
            self.p += 1
            return Expr("Str", v)
        if k == "Op" and v == "(":
            self.p += 1
            if self.is_op(")"):
                self.p += 1
                return Expr("Unit")
            inner = self.nested(self.expr)
            self.expect_op(")")
            return inner
        if k == "Op" and v == "[":
            self.p += 1
            items = self.nested(lambda: self.list_of_exprs("]"))
            return Expr("List", items)
        if k == "Op" and v == "{":
            self.p += 1
            self.expect_op("}")
            return Expr("EmptyMap")
        if k == "End":
            raise self.error("Unexpected end of expression")
        if k == "Op":
            raise self.error('Unexpected "%s"' % v)
        w = v
        if w in ("true", "false"):
            self.p += 1
            return Expr("Bool", w == "true")
        if w == "null":
            self.p += 1
            return Expr("Null")
        if w == "if":
            self.p += 1
            c = self.nested(self.expr)
            self.expect_word("then")
            a = self.nested(self.expr)
            self.expect_word("else")
            b = self.expr()
            return Expr("If", c, a, b)
        if w == "let":
            self.p += 1
            n = self.bind_name("the name a let binds")
            self.expect_op("=")
            value = self.nested(self.expr)
            self.expect_word("in")
            body = self.expr()
            return Expr("Let", n, value, body)
        if w == "match":
            self.p += 1
            saved = self.no_struct
            self.no_struct = True
            try:
                e = self.expr()
            finally:
                self.no_struct = saved
            self.expect_op("{")

            def arms_():
                arms = []
                while not self.is_op("}"):
                    pat = self.pattern()
                    self.expect_op("=>")
                    body = self.expr()
                    arms.append(Arm(pat, body))
                    if not self.is_op(","):
                        break
                    self.p += 1
                self.expect_op("}")
                return arms

            arms = self.nested(arms_)
            if not arms:
                raise SyntaxError_("A match needs at least one arm", pos)
            return Expr("Match", e, arms)
        if w == "call":
            self.p += 1
            f = self.name("the id of the function to call")
            self.expect_op("(")
            args = self.nested(lambda: self.list_of_exprs(")"))
            return Expr("Call", f, args)
        if w in KEYWORDS:
            raise self.error('Unexpected "%s"' % w)
        self.p += 1
        if self.is_op("("):
            return self.builtin(w)
        path = [w]
        while self.is_op("."):
            self.p += 1
            path.append(self.field_name('a name after "."'))
        if self.is_op("("):
            self.p += 1
            arg = self.nested(self.expr)
            self.expect_op(")")
            return Expr("Newtype", path, arg)
        if self.is_op("{") and not self.no_struct:
            self.p += 1

            def fields_():
                fields = []
                while not self.is_op("}"):
                    f = self.field_name("a field name")
                    if self.is_op(":"):
                        self.p += 1
                        e = self.expr()
                        fields.append((f, e))
                    else:
                        fields.append((f, Expr("Ref", [f], UNRESOLVED)))
                    if not self.is_op(","):
                        break
                    self.p += 1
                self.expect_op("}")
                return fields

            fields = self.nested(fields_)
            return Expr("Ctor", path, fields)
        return Expr("Ref", path, UNRESOLVED)


def called(e, out):
    each_child(e, lambda c: called(c, out))
    if e.kind == "Call":
        out.append(e.a[0])


def each_child(e, f):
    k = e.kind
    a = e.a
    if k in ("Num", "Str", "Bool", "Null", "Unit", "Ref", "EmptyMap"):
        return
    if k == "Un":
        f(a[1])
    elif k == "Field":
        f(a[0])
    elif k == "Newtype":
        f(a[1])
    elif k == "Try":
        f(a[0])
    elif k == "Bin":
        f(a[1])
        f(a[2])
    elif k == "Let":
        f(a[1])
        f(a[2])
    elif k == "If":
        f(a[0])
        f(a[1])
        f(a[2])
    elif k == "Match":
        f(a[0])
        for arm in a[1]:
            f(arm.body)
    elif k == "List":
        for x in a[0]:
            f(x)
    elif k == "Call":
        for x in a[1]:
            f(x)
    elif k == "Ctor":
        for _, x in a[1]:
            f(x)
    elif k == "Op":
        op = a[0]
        if op.binder is not None:
            f(op.binder[1])
        if op.acc is not None:
            f(op.acc[1])
        for x in op.args:
            f(x)


def uses(e, name):
    k = e.kind
    a = e.a
    if k == "Ref":
        return a[0][0] == name
    if k == "Let":
        return uses(a[1], name) or (a[0] != name and uses(a[2], name))
    if k == "Match":
        if uses(a[0], name):
            return True
        for arm in a[1]:
            if arm.pat.wild:
                shadowed = False
            else:
                shadowed = arm.pat.bind == name or any(b == name for _, b in (arm.pat.fields or []))
            if not shadowed and uses(arm.body, name):
                return True
        return False
    if k == "Op":
        op = a[0]
        src = op.binder is not None and uses(op.binder[1], name)
        init = op.acc is not None and uses(op.acc[1], name)
        bound = (op.binder is not None and op.binder[0] == name) or (op.acc is not None and op.acc[0] == name)
        return src or init or (not bound and any(uses(x, name) for x in op.args))
    found = []
    each_child(e, lambda c: found.append(uses(c, name)))
    return any(found)
