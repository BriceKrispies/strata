"""Port of specc's `function/typing.rs`: the types of the body language, as Exegra types them
(`typeFunction` in `src/core/function.js`), restricted to what specc compiles. Every node is
annotated with its type, which the generator reads.
"""

from ..web_e2e.web_ir import parse_type
from . import syntax as S

FUNCTION_INVALID = "specc.function-invalid"
FUNCTION_UNSUPPORTED = "specc.function-unsupported"

TIMESTAMP = "timestamp"
DURATION = "duration"

INTEGER_RANGE = {
    "u8": (0, 255), "u16": (0, 65535), "u32": (0, (1 << 32) - 1),
    "u64": (0, (1 << 64) - 1), "duration": (0, (1 << 64) - 1),
    "i32": (-(1 << 31), (1 << 31) - 1),
    "i64": (-(1 << 63), (1 << 63) - 1), "timestamp": (-(1 << 63), (1 << 63) - 1),
}


def integer_range(b):
    return INTEGER_RANGE.get(b)


class Refusal(Exception):
    def __init__(self, code, message):
        Exception.__init__(self, message)
        self.code = code
        self.message = message


def invalid(message):
    return Refusal(FUNCTION_INVALID, message)


def unsupported(message):
    return Refusal(FUNCTION_UNSUPPORTED, message)


class Ty:
    """A type of the body language; `k` names the variant, `a` holds its payload."""

    __slots__ = ("k", "a")

    def __init__(self, k, *a):
        self.k = k
        self.a = a

    def __eq__(self, other):
        return isinstance(other, Ty) and self.k == other.k and self.a == other.a

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash((self.k, self.a))

    def __repr__(self):
        return "Ty(%s)" % ", ".join([self.k] + [repr(x) for x in self.a])

    def text(self):
        k, a = self.k, self.a
        if k == "Bool":
            return "bool"
        if k == "Str":
            return "string"
        if k == "Int":
            return a[0]
        if k == "Number":
            return "a number"
        if k == "Float":
            return "f64"
        if k == "Uuid":
            return "uuid"
        if k == "Wide":
            return "i128"
        if k == "Shared":
            return "shared<%s>" % a[0].text()
        if k in ("Alias", "Enum", "Struct", "Union"):
            return a[0]
        if k == "List":
            return "list<%s>" % a[0].text()
        if k == "Set":
            return "set<%s>" % a[0].text()
        if k == "Option":
            return "option<%s>" % a[0].text()
        if k == "Map":
            return "map<%s, %s>" % (a[0].text(), a[1].text())
        if k == "Result":
            return "result<%s, %s>" % (a[0].text(), a[1].text())
        if k == "Unit":
            return "unit"
        if k == "Never":
            return "never"
        return "unknown"

    def is_timestamp(self):
        return self.k == "Alias" and self.a[0] == TIMESTAMP

    def is_prelude_number(self):
        return self.k == "Alias" and self.a[0] in (TIMESTAMP, DURATION)

    def is_concrete(self):
        k = self.k
        if k in ("Number", "Unknown"):
            return False
        if k in ("List", "Set", "Option", "Shared"):
            return self.a[0].is_concrete()
        if k in ("Map", "Result"):
            return self.a[0].is_concrete() and self.a[1].is_concrete()
        if k == "Alias":
            return self.a[1].is_concrete()
        return True


BOOL = Ty("Bool")
STR = Ty("Str")
NUMBER = Ty("Number")
FLOAT = Ty("Float")
UUID = Ty("Uuid")
WIDE = Ty("Wide")
UNIT = Ty("Unit")
NEVER = Ty("Never")
UNKNOWN = Ty("Unknown")


def Int(b):
    return Ty("Int", b)


def list_(t):
    return Ty("List", t)


def set_(t):
    return Ty("Set", t)


def option(t):
    return Ty("Option", t)


def map_(k, v):
    return Ty("Map", k, v)


def result(o, e):
    return Ty("Result", o, e)


def shared(t):
    return Ty("Shared", t)


def alias(id_, r):
    return Ty("Alias", id_, r)


def timestamp():
    return alias(TIMESTAMP, Int("i64"))


def duration():
    return alias(DURATION, Int("u64"))


# Class
C_BOOL, C_STR, C_NUM = "Bool", "Str", "Num"


def class_(t):
    k = t.k
    if k == "Bool":
        return C_BOOL
    if k == "Str":
        return C_STR
    if k in ("Int", "Number", "Float"):
        return C_NUM
    if k == "Alias":
        return class_(t.a[1])
    if k == "Shared":
        return class_(t.a[0])
    return None


def unshared(t):
    while t.k == "Shared":
        t = t.a[0]
    return t


def is_number(t):
    return class_(t) == C_NUM


def is_open(t):
    return t.k in ("Unknown", "Never")


def int_kind(t):
    if t.k == "Int":
        return t.a[0]
    if t.k == "Alias":
        return int_kind(t.a[1])
    return None


def alias_repr(t):
    return t.a[1] if t.k == "Alias" else t


def assignable(frm, to):
    frm, to = unshared(frm), unshared(to)
    if is_open(frm) or is_open(to):
        return True
    if to.k == "Option":
        if frm.k == "Option":
            return assignable(frm.a[0], to.a[0])
        return assignable(frm, to.a[0])
    if frm.k == "Option":
        return False
    fc, tc = class_(frm), class_(to)
    if fc is not None or tc is not None:
        return fc == tc
    if frm.k in ("List", "Set") and to.k in ("List", "Set"):
        return assignable(frm.a[0], to.a[0])
    if frm.k == "Map" and to.k == "Map":
        return assignable(frm.a[0], to.a[0]) and assignable(frm.a[1], to.a[1])
    if frm.k == "Result" and to.k == "Result":
        return assignable(frm.a[0], to.a[0]) and assignable(frm.a[1], to.a[1])
    if frm.k == to.k and frm.k in ("Enum", "Struct", "Union"):
        return frm.a[0] == to.a[0]
    if frm.k == "Unit" and to.k == "Unit":
        return True
    return False


def comparable(a, b):
    return assignable(a, b) or assignable(b, a)


def join(a, b):
    """The type of two branches together, or None when they do not fit."""
    if is_open(a):
        return a if (b == NEVER and a == UNKNOWN) else b
    if is_open(b):
        return a
    if a.k == "Shared" and b.k == "Shared":
        j = join(a.a[0], b.a[0])
        return None if j is None else shared(j)
    if a.k == "Shared":
        return join(a.a[0], b)
    if b.k == "Shared":
        return join(a, b.a[0])
    if a.k == "Option" or b.k == "Option":
        ai = a.a[0] if a.k == "Option" else a
        bi = b.a[0] if b.k == "Option" else b
        j = join(ai, bi)
        return None if j is None else option(j)
    if a.k == "List" and b.k == "List":
        j = join(a.a[0], b.a[0])
        return None if j is None else list_(j)
    if a.k == "Set" and b.k == "Set":
        j = join(a.a[0], b.a[0])
        return None if j is None else set_(j)
    if (a.k == "Set" and b.k == "List") or (a.k == "List" and b.k == "Set"):
        x = a.a[0] if a.k == "Set" else b.a[0]
        y = b.a[0] if a.k == "Set" else a.a[0]
        item = join(x, y)
        if item is None:
            return None
        return set_(item) if is_open(y) else list_(item)
    if a.k == "Map" and b.k == "Map":
        k = join(a.a[0], b.a[0])
        if k is None:
            return None
        v = join(a.a[1], b.a[1])
        if v is None:
            return None
        return map_(k, v)
    if a.k == "Result" and b.k == "Result":
        o = join(a.a[0], b.a[0])
        if o is None:
            return None
        e = join(a.a[1], b.a[1])
        if e is None:
            return None
        return result(o, e)
    if not assignable(a, b) or not assignable(b, a):
        return None
    return b if a == NUMBER else a


# ---------------------------------------------------------------------------------------------
# type texts

def ty_of_text(spec, text):
    text = text.strip()
    if text.startswith("result<") and text.endswith(">"):
        inner = text[len("result<"):-1]
        depth = 0
        split = None
        for i, c in enumerate(inner):
            if c == "<":
                depth += 1
            elif c == ">":
                depth -= 1
            elif c == "," and depth == 0 and split is None:
                split = i
        if split is None:
            raise invalid('"%s" is not result<T, E>' % text)
        ok = ty_of_text(spec, inner[:split])
        err = ty_of_text(spec, inner[split + 1:])
        return result(ok, err)
    return ty_of(spec, parse_type(text))


def ty_of(spec, t):
    k = t[0]
    if k == "builtin":
        return _builtin(t[1])
    if k == "list":
        return list_(ty_of(spec, t[1]))
    if k == "option":
        return option(ty_of(spec, t[1]))
    if k == "map":
        return map_(ty_of(spec, t[1]), ty_of(spec, t[2]))
    if k == "set":
        return set_(ty_of(spec, t[1]))
    if k == "shared":
        return shared(ty_of(spec, t[1]))
    id_ = t[1]
    if id_ == "unit" and spec.type_decl(id_) is None:
        return UNIT
    if id_.startswith("set<") or id_.startswith("result<"):
        raise unsupported("the type %s is not compiled in functions yet" % id_)
    decl = spec.type_decl(id_)
    if decl is None:
        raise invalid('the type "%s" does not resolve' % id_)
    # is_core_type: every declared type is in the pure crate.
    if decl.kind in ("id", "scalar"):
        b = decl.repr_builtin()
        if b is None:
            raise invalid("the type %s has no built-in representation" % id_)
        return alias(id_, _builtin(b))
    if decl.kind == "enum":
        return Ty("Enum", id_)
    if decl.kind == "struct":
        return Ty("Struct", id_)
    return Ty("Union", id_)


def _builtin(b):
    if b == "bool":
        return BOOL
    if b == "string":
        return STR
    if b in ("u8", "u16", "u32", "u64", "i32", "i64"):
        return Int(b)
    if b == "timestamp":
        return timestamp()
    if b == "duration":
        return duration()
    if b == "f64":
        return FLOAT
    if b == "uuid":
        return UUID
    raise unsupported(
        "the built-in type %s is not compiled in functions yet (bool, string, f64, timestamp, "
        "duration and the integer types are)" % b)


class FieldInfo:
    __slots__ = ("name", "type_name", "optional", "boxed")

    def __init__(self, spec, owner, f):
        self.name = f.name
        self.type_name = f.type_name
        self.optional = f.optional
        self.boxed = spec.field_is_boxed(owner, f)

    def declared(self, spec):
        return ty_of(spec, parse_type(self.type_name))

    def read(self, spec):
        t = self.declared(spec)
        if self.optional:
            if t.k == "Option":
                raise unsupported(
                    "the field %s is optional and of an option type, which the generated type "
                    "holds as Option<Option<T>>" % self.name)
            return option(t)
        return t

    def may_be_absent(self, spec):
        if self.optional or parse_type(self.type_name)[0] == "option":
            return True
        try:
            return self.declared(spec).k == "Option"
        except Refusal:
            return False


def struct_fields(spec, id_):
    d = spec.type_decl(id_)
    if d is not None and d.kind == "struct":
        return [FieldInfo(spec, d, f) for f in d.fields]
    return []


class VariantInfo:
    __slots__ = ("name", "newtype", "tuple", "fields")


def variants(spec, id_):
    d = spec.type_decl(id_)
    if d is None or d.kind != "union":
        return []
    out = []
    for v in d.variants:
        vi = VariantInfo()
        vi.name = v.name
        vi.newtype = v.newtype
        vi.tuple = v.tuple
        vi.fields = [FieldInfo(spec, d, f) for f in v.fields]
        out.append(vi)
    return out


def enum_values(spec, id_):
    d = spec.type_decl(id_)
    if d is not None and d.kind == "enum":
        return list(d.values)
    return []


# MatchOn: ("Union", id) | ("Option", ty) | ("Result", ok, err) | ("Enum", id)

class Case:
    __slots__ = ("name", "fields")

    def __init__(self, name, fields):
        self.name = name
        self.fields = fields


class CaseField:
    """`ty` is a Ty, or the Refusal reading the field gave (a Result in specc)."""

    __slots__ = ("name", "ty", "boxed")

    def __init__(self, name, ty, boxed):
        self.name = name
        self.ty = ty
        self.boxed = boxed

    def get_ty(self):
        if isinstance(self.ty, Refusal):
            raise self.ty
        return self.ty


HOLE_DISPLAY, HOLE_DEBUG, HOLE_JSON = "Display", "Debug", "Json"


def format_parts(text):
    out = []
    lit = []
    i = 0
    holes = [("{}", HOLE_DISPLAY), ("{:?}", HOLE_DEBUG), ("{:json}", HOLE_JSON)]
    while i < len(text):
        hit = next(((h, kind) for h, kind in holes if text.startswith(h, i)), None)
        if hit is not None:
            out.append(("".join(lit), hit[1]))
            lit = []
            i += len(hit[0])
        else:
            lit.append(text[i])
            i += 1
    out.append(("".join(lit), None))
    return out


def json_writable(t):
    k = t.k
    if k in ("Option", "List", "Set"):
        return json_writable(t.a[0])
    if k in ("Unknown", "Never"):
        return True
    return k in ("Bool", "Str", "Int", "Number", "Float", "Alias")


def _boxed_binding(f, t, case):
    if f.boxed and t.k == "Option":
        raise unsupported(
            "the field %s of %s is an optional boxed field (Option<Box<T>>); binding it is not "
            "compiled yet" % (f.name, case))


def match_on(t):
    t = unshared(t)
    if t.k == "Union":
        return ("Union", t.a[0])
    if t.k == "Option":
        return ("Option", t.a[0])
    if t.k == "Result":
        return ("Result", t.a[0], t.a[1])
    if t.k == "Enum":
        return ("Enum", t.a[0])
    return None


def cases(spec, m):
    def one(name, field, ty):
        return Case(name, [CaseField(field, ty, False)])

    if m[0] == "Union":
        out = []
        for v in variants(spec, m[1]):
            fields = []
            for f in v.fields:
                try:
                    ty = f.read(spec)
                except Refusal as r:
                    ty = r
                fields.append(CaseField(f.name, ty, f.boxed))
            out.append(Case(v.name, fields))
        return out
    if m[0] == "Option":
        return [Case("None", []), one("Some", "value", m[1])]
    if m[0] == "Result":
        return [one("Ok", "value", m[1]), one("Err", "error", m[2])]
    return [Case(v, []) for v in enum_values(spec, m[1])]


class Sig:
    __slots__ = ("id", "params", "returns", "errors", "faultable")

    def __init__(self, id_, params, returns, errors, faultable=False):
        self.id = id_
        self.params = params
        self.returns = returns
        self.errors = errors
        self.faultable = faultable


class BridgeUse:
    __slots__ = ("language", "env", "eval", "lookup")

    def __init__(self, language, env, eval_, lookup):
        self.language = language
        self.env = env
        self.eval = eval_
        self.lookup = lookup

    def key(self):
        return (self.language, self.env, self.eval, self.lookup)

    def __eq__(self, o):
        return isinstance(o, BridgeUse) and self.key() == o.key()

    def __hash__(self):
        return hash(self.key())


def lookup_ty(values):
    return map_(STR, map_(STR, map_(STR, values)))


def _lookup(scope, name):
    for n, t in reversed(scope):
        if n == name:
            return t
    return None


def _bound(scope, name, t):
    return scope + [(name, t)]


class Checker:
    def __init__(self, spec, sigs, me):
        self.spec = spec
        self.sigs = sigs
        self.me = me
        self.arith = False
        self.calls = []
        self.bridges = []

    def function(self, lets, body):
        """Types the lets in order and then the body; `lets` is a list of [name, Expr]."""
        scope = list(self.me.params)
        for name, e in lets:
            t = self.walk(e, scope)
            scope.append((name, t))
        t = self.walk(body, scope)
        if not assignable(t, self.me.returns):
            raise invalid("the body is %s, but the function returns %s" % (t.text(), self.me.returns.text()))

    def need(self, t, want, what):
        if not assignable(t, want):
            raise invalid("%s is %s, not %s" % (what, t.text(), want.text()))

    def need_list(self, t, what):
        if t.k in ("Unknown", "Never"):
            return UNKNOWN
        if t.k in ("List", "Set"):
            return t.a[0]
        raise invalid("%s is %s, not a list" % (what, t.text()))

    def need_map(self, t, what):
        if t.k in ("Unknown", "Never"):
            return (UNKNOWN, UNKNOWN)
        if t.k == "Map":
            return (t.a[0], t.a[1])
        raise invalid("%s is %s, not a map" % (what, t.text()))

    def field_of(self, t, name):
        u = unshared(t)
        if u.k in ("Unknown", "Never"):
            return UNKNOWN
        if u.k == "Struct":
            id_ = u.a[0]
            f = next((f for f in struct_fields(self.spec, id_) if f.name == name), None)
            if f is None:
                raise invalid('%s has no field "%s"' % (id_, name))
            read = f.read(self.spec)
            if f.boxed and read.k == "Option":
                raise unsupported(
                    "the field %s of %s is an optional boxed field (Option<Box<T>>); reading it "
                    "is not compiled yet" % (name, id_))
            return read
        raise invalid("%s has no fields; it cannot be read as .%s" % (t.text(), name))

    def type_decl(self, id_):
        return self.spec.type_decl(id_)

    def variant_of(self, path):
        id_ = path[0]
        d = self.type_decl(id_)
        if d is None:
            raise invalid('"%s" is not a declared type' % id_)
        if d.kind == "union":
            ty_of(self.spec, ("declared", id_))
            v = next((v for v in variants(self.spec, id_) if v.name == path[1]), None)
            if v is None:
                raise invalid('union "%s" has no variant "%s"' % (id_, path[1]))
            return id_, v
        raise invalid('"%s" is not a union, so it has no variant %s' % (id_, path[1]))

    def ctor_fields(self, declared, given, scope, what):
        seen = []
        for name, e in given:
            f = next((f for f in declared if f.name == name), None)
            if f is None:
                raise invalid('%s has no field "%s"' % (what, name))
            if name in seen:
                raise invalid('%s sets the field "%s" twice' % (what, name))
            seen.append(name)
            t = self.walk(e, scope)
            want = f.read(self.spec)
            self.need(t, want, 'field "%s" of %s' % (name, what))
        missing = [f.name for f in declared if f.name not in seen and not f.may_be_absent(self.spec)]
        if missing:
            raise invalid("%s does not set %s" % (what, ", ".join(missing)))

    def walk(self, e, scope):
        t = self.type_of(e, scope)
        e.ty = t
        return t

    def type_of(self, e, scope):
        spec = self.spec
        k = e.kind
        a = e.a
        if k == "Num":
            return FLOAT if "." in a[0] else NUMBER
        if k == "Str":
            return STR
        if k == "Bool":
            return BOOL
        if k == "Null":
            return option(UNKNOWN)
        if k == "Unit":
            return UNIT
        if k == "Ref":
            path = a[0]
            head = path[0]
            t = _lookup(scope, head)
            if t is not None:
                a[1] = S.VAR
                for f in path[1:]:
                    t = self.field_of(t, f)
                return t
            if len(path) == 2:
                d = self.type_decl(head)
                if d is not None and d.kind == "enum":
                    if path[1] not in d.values:
                        raise invalid('enum "%s" has no value "%s"' % (head, path[1]))
                    a[1] = S.ENUM
                    return ty_of(spec, ("declared", head))
                if d is not None and d.kind == "union":
                    id_, v = self.variant_of(path)
                    if v.fields:
                        raise invalid('variant %s of "%s" has fields; write %s.%s{...}' % (v.name, id_, id_, v.name))
                    a[1] = S.UNIT
                    return Ty("Union", id_)
            raise invalid('"%s" names nothing: not a parameter, let or bound name' % ".".join(path))
        if k == "Field":
            t = self.walk(a[0], scope)
            return self.field_of(t, a[1])
        if k == "Un":
            op, inner = a
            t = self.walk(inner, scope)
            if op == S.NOT:
                self.need(t, BOOL, 'the operand of "!"')
                return BOOL
            if not is_number(t) and not is_open(t):
                raise invalid('the operand of "-" is %s, not a number' % t.text())
            if inner.kind != "Num" and t != FLOAT:
                self.arith = True
            return t
        if k == "Bin":
            op, l, r = a
            ta = self.walk(l, scope)
            tb = self.walk(r, scope)
            sym = S.BIN_SYMBOLS[op]
            if op in ("And", "Or", "Implies"):
                self.need(ta, BOOL, 'the left of "%s"' % sym)
                self.need(tb, BOOL, 'the right of "%s"' % sym)
                return BOOL
            if op in ("Eq", "Ne"):
                if not comparable(ta, tb):
                    raise invalid('"%s" compares %s with %s' % (sym, ta.text(), tb.text()))
                return BOOL
            if op == "Add" and (class_(ta) == C_STR or class_(tb) == C_STR):
                self.need(ta, STR, 'the left of "+"')
                self.need(tb, STR, 'the right of "+"')
                return STR
            for t, side in ((ta, "left"), (tb, "right")):
                if not is_number(t) and not is_open(t):
                    raise invalid('the %s of "%s" is %s, not a number' % (side, sym, t.text()))
            if op in ("Lt", "Le", "Gt", "Ge"):
                return BOOL
            t = ta if (ta != NUMBER and is_number(ta)) else tb
            if t != FLOAT or op in ("Div", "Rem"):
                self.arith = True
            if op == "Div" and t.is_timestamp():
                raise unsupported(
                    '"/" divides a timestamp, which Exegra computes as a number that can have a '
                    'fraction, and the generated Timestamp(i64) cannot hold one')
            if op == "Div" and t.is_prelude_number():
                raise unsupported(
                    '"/" divides a duration, which Exegra computes as a number that can have a '
                    'fraction, and the generated DurationMs(u64) cannot hold one')
            return t
        if k == "If":
            ct = self.walk(a[0], scope)
            self.need(ct, BOOL, "the condition of if")
            x = self.walk(a[1], scope)
            y = self.walk(a[2], scope)
            j = join(x, y)
            if j is None:
                raise invalid("the branches of if are %s and %s" % (x.text(), y.text()))
            return j
        if k == "Let":
            t = self.walk(a[1], scope)
            return self.walk(a[2], _bound(scope, a[0], t))
        if k == "Match":
            return self.type_match(a[0], a[1], scope)
        if k == "List":
            of = UNKNOWN
            for i, item in enumerate(a[0]):
                it = self.walk(item, scope)
                j = join(of, it)
                if j is None:
                    raise invalid("item %d of the list is %s, the items before it %s" % (i + 1, it.text(), of.text()))
                of = j
            return list_(of)
        if k == "EmptyMap":
            return map_(UNKNOWN, UNKNOWN)
        if k == "Ctor":
            path, fields = a
            if len(path) == 1:
                id_ = path[0]
                d = self.type_decl(id_)
                if d is None:
                    raise invalid('"%s" is not a declared type' % id_)
                if d.kind != "struct":
                    raise invalid('"%s" is not a struct' % id_)
                t = ty_of(spec, ("declared", id_))
                declared = struct_fields(spec, id_)
                self.ctor_fields(declared, fields, scope, 'struct "%s"' % id_)
                return t
            if len(path) != 2:
                raise invalid('"%s" is not a type or a union variant' % ".".join(path))
            id_, v = self.variant_of(path)
            if v.newtype:
                raise invalid('variant %s of "%s" is a newtype; write %s.%s(value)' % (v.name, id_, id_, v.name))
            self.ctor_fields(v.fields, fields, scope, 'variant %s of "%s"' % (v.name, id_))
            return Ty("Union", id_)
        if k == "Newtype":
            path, arg = a
            if len(path) != 2:
                raise invalid('"%s" is not a union variant; a call of a function is written call f(...)' % ".".join(path))
            id_, v = self.variant_of(path)
            if len(v.fields) != 1:
                raise invalid('variant %s of "%s" has %d fields; %s.%s(value) builds a variant with one'
                              % (v.name, id_, len(v.fields), id_, v.name))
            t = self.walk(arg, scope)
            want = v.fields[0].read(spec)
            self.need(t, want, "the value of %s.%s" % (id_, v.name))
            return Ty("Union", id_)
        if k == "Call":
            f, args = a
            callee = self.sigs.get(f)
            if callee is None:
                raise invalid('call names "%s", which is not a declared function' % f)
            if len(args) != len(callee.params):
                raise invalid('"%s" takes %d arguments; the call gives %d' % (f, len(callee.params), len(args)))
            for arg, (pname, pt) in zip(args, callee.params):
                t = self.walk(arg, scope)
                self.need(t, pt, 'argument "%s" of call %s' % (pname, f))
            self.calls.append(f)
            if callee.errors is not None:
                return result(callee.returns, Ty("Union", callee.errors))
            return callee.returns
        if k == "Try":
            t = self.walk(a[0], scope)
            if t.k != "Result":
                raise invalid("try needs a result (a call of a function that declares errors); this is %s" % t.text())
            ok, err = t.a
            mine = self.me.errors
            if mine is None:
                raise invalid('try passes on an error, but function "%s" declares no errors' % self.me.id)
            if err != Ty("Union", mine):
                raise invalid('try passes on %s errors, but function "%s" fails with %s' % (err.text(), self.me.id, mine))
            return ok
        if k == "Op":
            return self.type_op(a[0], scope)
        raise AssertionError(k)

    def type_match(self, s, arms, scope):
        st = self.walk(s, scope)
        m = match_on(st)
        if m is None:
            raise invalid("match needs a union, an option, a result or an enum; this is %s" % st.text())
        all_ = cases(self.spec, m)
        seen = []
        wild = False
        out = NEVER
        for arm in arms:
            if wild:
                raise invalid('an arm of match follows "_", so it is never reached')
            s2 = list(scope)
            pat = arm.pat
            if pat.wild:
                wild = True
            else:
                name = pat.name
                case = next((c for c in all_ if c.name == name), None)
                if case is None:
                    raise invalid('match on %s has no case "%s"' % (st.text(), name))
                if name in seen:
                    raise invalid('match has two arms for "%s"' % name)
                seen.append(name)
                if pat.bind is not None:
                    b = pat.bind
                    if len(case.fields) != 1:
                        raise invalid('"%s" has %d fields; %s(x) binds the one field of a variant that has one'
                                      % (name, len(case.fields), name))
                    if b != "_":
                        f = case.fields[0]
                        t = f.get_ty()
                        _boxed_binding(f, t, name)
                        s2.append((b, t))
                for field, b in (pat.fields or []):
                    f = next((f for f in case.fields if f.name == field), None)
                    if f is None:
                        raise invalid('"%s" has no field "%s"' % (name, field))
                    if b != "_":
                        t = f.get_ty()
                        _boxed_binding(f, t, name)
                        s2.append((b, t))
            bt = self.walk(arm.body, s2)
            j = join(out, bt)
            if j is None:
                raise invalid("the arms of match are %s and %s" % (out.text(), bt.text()))
            out = j
        missing = [c.name for c in all_ if c.name not in seen]
        if not wild and missing:
            raise invalid("match on %s does not cover %s" % (st.text(), ", ".join(missing)))
        return out

    def type_op(self, op, scope):
        name = op.name

        def arity(n):
            if len(op.args) != n:
                raise invalid("%s takes %d arguments; it is given %d" % (op.name, n, len(op.args)))

        if op.binder is not None:
            st = self.walk(op.binder[1], scope)
            of = self.need_list(st, "the list of %s" % name)
            arity(1)
            if name == "fold":
                if op.acc is None:
                    raise invalid("fold has no accumulator")
                self.walk(op.acc[1], scope)
                return self.type_fold(op, scope)
            bname = op.binder[0]
            s = _bound(scope, bname, of)
            body = self.walk(op.args[0], s)
            if name == "map":
                return list_(body)
            if name == "filter":
                self.need(body, BOOL, "the condition of filter")
                return list_(of)
            if name == "find":
                self.need(body, BOOL, "the condition of find")
                return option(of)
            if name in ("any", "all"):
                self.need(body, BOOL, "the condition of %s" % name)
                return BOOL
            if name == "sortBy":
                c = class_(body)
                if c != C_NUM and c != C_STR and body != UNKNOWN and body.k != "Enum":
                    raise invalid("the key of sortBy is %s; it is a number or a string" % body.text())
                return list_(of)
            raise invalid('"%s" is not an operation' % name)

        def walk_args():
            return [self.walk(x, scope) for x in op.args]

        if name in ("map", "filter", "find", "any", "all", "fold", "sortBy"):
            raise invalid("%s binds a name: %s(x in list, ...)" % (name, name))
        if name == "take":
            arity(2)
            t = walk_args()
            of = self.need_list(t[0], "the list of take")
            if not is_number(t[1]):
                raise invalid("the count of take is %s, not a number" % t[1].text())
            return list_(of)
        if name == "concat":
            arity(2)
            t = walk_args()
            self.need_list(t[0], "the first list of concat")
            self.need_list(t[1], "the second list of concat")
            j = join(t[0], t[1])
            if j is None:
                raise invalid("concat joins %s and %s" % (t[0].text(), t[1].text()))
            if j.k == "Set":
                return Ty("List", j.a[0])
            return j
        if name == "keys":
            arity(1)
            t = walk_args()
            return list_(self.need_map(t[0], "the argument of keys")[0])
        if name == "values":
            arity(1)
            t = walk_args()
            return list_(self.need_map(t[0], "the argument of values")[1])
        if name == "get":
            arity(2)
            t = walk_args()
            if t[0].k in ("List", "Set"):
                if not is_number(t[1]):
                    raise invalid("the index of get is %s, not a number" % t[1].text())
                return option(t[0].a[0])
            k, v = self.need_map(t[0], "the first argument of get")
            self.need(t[1], k, "the key of get")
            return option(v)
        if name == "insert":
            arity(3)
            t = walk_args()
            k, v = self.need_map(t[0], "the first argument of insert")
            mixed = (not is_open(k) and not is_open(t[1]) and k != t[1]
                     and (k.k == "Alias" or t[1].k == "Alias"))
            if mixed:
                key = join(alias_repr(k), alias_repr(t[1]))
            else:
                key = join(k, t[1])
            if key is None:
                raise invalid("the key of insert is %s, the map's keys %s" % (t[1].text(), k.text()))
            value = join(v, t[2])
            if value is None:
                raise invalid("the value of insert is %s, the map's values %s" % (t[2].text(), v.text()))
            return map_(key, value)
        if name == "remove":
            arity(2)
            t = walk_args()
            k, _ = self.need_map(t[0], "the first argument of remove")
            self.need(t[1], k, "the key of remove")
            return t[0]
        if name == "format":
            if not op.args or op.args[0].kind != "Str":
                raise invalid('the first argument of format is a string literal, such as "policy:{}"')
            text = op.args[0].a[0]
            holes = [h for _, h in format_parts(text) if h is not None]
            if len(holes) != len(op.args) - 1:
                raise invalid('format "%s" has %d placeholders and %d values' % (text, len(holes), len(op.args) - 1))
            t = walk_args()
            for i, (a, hole) in enumerate(zip(t[1:], holes)):
                i = i + 1
                if hole == HOLE_DEBUG:
                    pass
                elif hole == HOLE_JSON:
                    if not json_writable(a):
                        raise invalid(
                            "value %d of format is %s; {:json} writes strings, numbers, bools, json, "
                            "and options and lists of them" % (i, a.text()))
                else:
                    uuid = a.k == "Uuid" or (a.k == "Alias" and a.a[1].k == "Uuid")
                    if class_(a) is None and not uuid and a.k not in ("Enum", "Unknown"):
                        raise invalid(
                            "value %d of format is %s; {} writes numbers, strings, bools and enum "
                            "values ({:?} writes Rust's debug text of any value)" % (i, a.text()))
            return STR
        if name in ("startsWith", "endsWith"):
            arity(2)
            t = walk_args()
            self.need(t[0], STR, "the text of %s" % name)
            what = "prefix" if name == "startsWith" else "suffix"
            self.need(t[1], STR, "the %s of %s" % (what, name))
            return BOOL
        if name == "length":
            arity(1)
            t = walk_args()
            if unshared(t[0]).k not in ("List", "Set"):
                self.need(t[0], STR, "the argument of length")
            return Int("u64")
        if name in ("trim", "snakeCase"):
            arity(1)
            t = walk_args()
            self.need(t[0], STR, "the argument of %s" % name)
            return STR
        if name == "chars":
            arity(1)
            t = walk_args()
            self.need(t[0], STR, "the argument of chars")
            return list_(STR)
        if name in ("isAsciiLowercase", "isAsciiUppercase", "isAsciiAlphabetic", "isAsciiDigit",
                    "isAsciiAlphanumeric"):
            arity(1)
            t = walk_args()
            self.need(t[0], STR, "the argument of %s" % name)
            return BOOL
        if name == "parseTime":
            arity(1)
            t = walk_args()
            self.need(t[0], STR, "the argument of parseTime")
            return result(Int("i64"), STR)
        if name == "print":
            arity(2)
            first = op.args[0]
            if first.kind == "Ref" and len(first.a[0]) == 1:
                first.a[1] = S.LANGUAGE
                lang_id = first.a[0][0]
            else:
                raise invalid("the first argument of print is the id of a language")
            first.ty = UNKNOWN
            bridge = self.spec.bridge(lang_id)
            if bridge is False:
                raise invalid('"%s" is not a declared language' % lang_id)
            if bridge is None:
                raise unsupported("the language %s is refused by specc, so its printer is not generated" % lang_id)
            ast = Ty("Union", bridge.ast_id())
            t = self.walk(op.args[1], scope)
            self.need(t, ast, "the expression of print")
            return STR
        if name in ("eval", "check"):
            if not (name == "eval" and len(op.args) == 4):
                arity(3)
            return self.type_language(op, scope)
        if name == "fail":
            arity(1)
            mine = self.me.errors
            if mine is None:
                raise invalid('fail is used, but function "%s" declares no errors' % self.me.id)
            t = walk_args()
            if t[0] != Ty("Union", mine) and not is_open(t[0]):
                raise invalid('fail is given %s, but function "%s" fails with %s' % (t[0].text(), self.me.id, mine))
            return NEVER
        raise invalid('"%s" is not an operation; a function is called as call %s(...)' % (name, name))

    def type_fold(self, op, scope):
        if op.binder is None:
            raise invalid("fold binds no name")
        bname, src = op.binder
        st = src.get_ty()
        of = self.need_list(st, "the list of fold")
        if op.acc is None:
            raise invalid("fold has no accumulator")
        acc_name, init = op.acc
        acc = init.get_ty()
        s = _bound(_bound(scope, bname, of), acc_name, acc)
        body = self.walk(op.args[0], s)
        j = join(acc, body)
        if j is None or not assignable(body, acc):
            raise invalid("the step of fold is %s, its accumulator %s" % (body.text(), acc.text()))
        if j != acc:
            s = _bound(_bound(scope, bname, of), acc_name, j)
            again = self.walk(op.args[0], s)
            if not assignable(again, j):
                raise invalid("the step of fold is %s, its accumulator %s" % (again.text(), j.text()))
        return j

    def type_language(self, op, scope):
        eval_ = op.name == "eval"
        spec = self.spec
        first = op.args[0]
        if first.kind == "Ref" and len(first.a[0]) == 1:
            first.a[1] = S.LANGUAGE
            lang_id = first.a[0][0]
        else:
            raise invalid("the first argument of %s is the id of a language" % op.name)
        first.ty = UNKNOWN
        bridge = spec.bridge(lang_id)
        if bridge is False:
            raise invalid('"%s" is not a declared language' % lang_id)
        if bridge is None:
            raise unsupported("the language %s is refused by specc, so its eval and check are not generated" % lang_id)
        ast = Ty("Union", bridge.ast_id())
        t = self.walk(op.args[1], scope)
        self.need(t, ast, "the expression of %s" % op.name)
        env = self.walk(op.args[2], scope)
        eu = unshared(env)
        if eu.k != "Struct":
            raise invalid("the environment of %s is %s, not a struct" % (op.name, env.text()))
        env_id = eu.a[0]
        fields = struct_fields(spec, env_id)

        def field(name):
            f = next((f for f in fields if f.name == name), None)
            if f is None:
                raise invalid('the environment %s has no field "%s"' % (env_id, name))
            if f.boxed:
                raise unsupported("the field %s of %s is boxed" % (name, env_id))
            return f.read(spec)

        def exact(name, want):
            got = field(name)
            if got == want:
                return
            if assignable(got, want):
                raise unsupported("the field %s of %s is %s; specc reads it as exactly %s"
                                  % (name, env_id, got.text(), want.text()))
            raise invalid("the field %s of %s is %s, not %s" % (name, env_id, got.text(), want.text()))

        if eval_:
            values = Ty("Union", bridge.values_id())
            for s in bridge.scopes():
                if s["kind"] == "record-scope":
                    want = option(map_(STR, values))
                elif s["kind"] == "param":
                    want = map_(STR, values)
                elif s["kind"] == "role-test":
                    want = list_(STR)
                else:
                    want = values
                exact(s["name"], want)
        else:
            exact("fields", map_(STR, STR))
            exact("params", list_(STR))
            exact("roles", list_(STR))
        lookup = eval_ and len(op.args) == 4
        if lookup:
            want = lookup_ty(Ty("Union", bridge.values_id()))
            got = self.walk(op.args[3], scope)
            self.need(got, want, "the lookup of eval")
        used = BridgeUse(lang_id, env_id, eval_, lookup)
        if used not in self.bridges:
            self.bridges.append(used)
        if eval_:
            return result(Ty("Union", bridge.values_id()), STR)
        return result(STR, STR)
