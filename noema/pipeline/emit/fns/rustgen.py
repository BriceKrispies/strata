"""Port of specc's `function/rust.rs`: Rust for function bodies.

Every expression is emitted as a `Code`: its text, the precedence it binds at (so that
parentheses appear only where Rust needs them), and its `Form`, which says how the value is held:

- TEMP: an owned value nobody else holds (a literal, a call's result);
- PLACE: a place of type T (a let, a copied parameter, a field of a place);
- REF: a variable of type &T (a parameter taken by reference, an item bound by a list operation,
  a binding of a match on a borrowed value);
- OPT_REF: an Option<&T> (what `get` and `find` give before anything needs to own it).

A value is owned only where it must be (a constructor field, a list item, a returned value): a
place is cloned there, a copy type copied. Everywhere else places are borrowed.

specc builds token streams with `quote!`; this port writes the same tokens as text (one token
stream per `Code`, on one line), which specc's `rust_file` pipeline (prettyplease, then rustfmt)
normalises; here `regenerate.py` runs rustfmt over the text.
"""

import re

from ..web_e2e import codetext
from . import syntax as S
from .rustlit import f64_unsuffixed, ident_of, lit_str
from .typing_ import (
    BOOL, DURATION, FLOAT, NEVER, NUMBER, STR, TIMESTAMP, UNIT, UNKNOWN, WIDE,
    C_NUM, C_STR, HOLE_DEBUG, HOLE_DISPLAY, HOLE_JSON,
    Int, Refusal, Ty, alias_repr, cases, class_, format_parts, int_kind, integer_range, is_number,
    json_writable, list_, lookup_ty, map_, match_on, option, set_, shared, struct_fields,
    unshared, unsupported, variants,
)
from ..web_e2e.web_ir import parse_type  # noqa: F401

# Prec
BLOCK, OR, AND, CMP, ADD, PREFIX, POSTFIX = range(7)

# Form
TEMP, PLACE, REF, OPT_REF = "Temp", "Place", "Ref", "OptRef"


class Code:
    __slots__ = ("t", "prec", "form", "exits_", "ident", "brace", "is_if")

    def __init__(self, t, prec, form=TEMP, exits=False, ident=False, brace=False, is_if=False):
        self.t = t
        self.prec = prec
        self.form = form
        self.exits_ = exits
        self.ident = ident
        self.brace = brace
        self.is_if = is_if

    @property
    def exits(self):
        return self.exits_

    def copy(self):
        return Code(self.t, self.prec, self.form, self.exits_, self.ident, self.brace, self.is_if)

    def with_exits(self, exits):
        c = self.copy()
        c.exits_ = c.exits_ or exits
        return c

    def with_form(self, form):
        c = self.copy()
        c.form = form
        return c

    def at(self, p):
        return self.t if self.prec >= p else "(%s)" % self.t

    def recv(self):
        return self.at(POSTFIX)

    def cond(self):
        return "(%s)" % self.t if self.brace else self.t


class Binding:
    __slots__ = ("name", "ident", "ty", "form", "deref")

    def __init__(self, name, ident, ty, form, deref=0):
        self.name = name
        self.ident = ident
        self.ty = ty
        self.form = form
        self.deref = deref


def is_copy(t):
    k = t.k
    if k in ("Bool", "Int", "Number", "Float", "Wide", "Unit"):
        return True
    if k == "Alias" and t.is_prelude_number():
        return True
    if k == "Option":
        return is_copy(t.a[0])
    return False


def by_ref(t):
    return not is_copy(t)


def _pascal_text(name):
    try:
        return codetext.pascal(name)
    except ValueError:
        return ""


def _snake_text(name):
    try:
        return codetext.snake(name)
    except ValueError:
        return ""


def type_path(id_):
    if id_ == TIMESTAMP:
        return "crate::prelude::Timestamp"
    if id_ == DURATION:
        return "crate::prelude::DurationMs"
    return "types::" + ident_of(_pascal_text(id_))


def variant_path(id_, variant):
    return "%s::%s" % (type_path(id_), ident_of(_pascal_text(variant)))


def snake_ident(name):
    return ident_of(_snake_text(name))


def rust_ty(t):
    k = t.k
    a = t.a
    if k == "Bool":
        return "bool"
    if k == "Str":
        return "String"
    if k == "Int":
        return a[0]
    if k in ("Alias", "Enum", "Struct", "Union"):
        return type_path(a[0])
    if k == "List":
        return "Vec<%s>" % rust_ty(a[0])
    if k == "Set":
        return "std::collections::BTreeSet<%s>" % rust_ty(a[0])
    if k == "Float":
        return "f64"
    if k == "Uuid":
        return "uuid::Uuid"
    if k == "Wide":
        return "i128"
    if k == "Unit":
        return "()"
    if k == "Shared":
        return "std::sync::Arc<%s>" % rust_ty(a[0])
    if k == "Option":
        return "Option<%s>" % rust_ty(a[0])
    if k == "Map":
        kk = rust_ty(a[0])
        vv = rust_ty(a[1])
        return "std::collections::BTreeMap<%s, %s>" % (kk, vv)
    if k == "Result":
        o = rust_ty(a[0])
        e = rust_ty(a[1])
        return "Result<%s, %s>" % (o, e)
    raise unsupported(
        "the type of an expression cannot be told from where it is used (an empty list, an empty "
        "map or null with nothing to give it a type)")


def concretize(t, hint):
    k = t.k
    if k == "Number":
        if hint is None:
            return Int("i64")
        h = hint
        ik = int_kind(h)
        if ik is not None:
            return Int(ik)
        if h == FLOAT:
            return FLOAT
        if h == WIDE:
            return WIDE
        if h.k == "Option":
            return concretize(t, h.a[0])
        return Int("i64")
    if k in ("Unknown", "Never") and hint is not None:
        return hint
    if hint is not None:
        h = hint
        if k == "List" and h.k in ("List", "Set"):
            return list_(concretize(t.a[0], h.a[0]))
        if k == "Set" and h.k in ("List", "Set"):
            return set_(concretize(t.a[0], h.a[0]))
        if k == "Shared":
            return shared(concretize(t.a[0], unshared(h)))
        if k == "Option" and h.k == "Option":
            return option(concretize(t.a[0], h.a[0]))
        if k == "Map" and h.k == "Map":
            return map_(concretize(t.a[0], h.a[0]), concretize(t.a[1], h.a[1]))
        if k == "Result" and h.k == "Result":
            return Ty("Result", concretize(t.a[0], h.a[0]), concretize(t.a[1], h.a[1]))
        if h.k == "Option" and k != "Option":
            return concretize(t, h.a[0])
    if k == "Shared":
        return shared(concretize(t.a[0], None))
    if k == "List":
        return list_(concretize(t.a[0], None))
    if k == "Set":
        return set_(concretize(t.a[0], None))
    if k == "Option":
        return option(concretize(t.a[0], None))
    if k == "Map":
        return map_(concretize(t.a[0], None), concretize(t.a[1], None))
    return t


def set_hint(hint):
    if hint is None:
        return None
    if hint.k == "Set":
        return hint.a[0]
    if hint.k == "Option":
        return set_hint(hint.a[0])
    return None


def scalar_class(t):
    if t.k == "Wide":
        return C_NUM
    if t.k in ("Bool", "Str", "Int", "Number", "Float", "Alias"):
        return class_(t)
    return None


def refine(t, hint):
    if hint is not None:
        h = hint
        if t != h and scalar_class(t) is not None and scalar_class(t) == scalar_class(h):
            return h
        if t.k == "List" and h.k in ("List", "Set"):
            return list_(refine(t.a[0], h.a[0]))
        if t.k == "Set" and h.k in ("List", "Set"):
            return set_(refine(t.a[0], h.a[0]))
        if t.k == "Option" and h.k == "Option":
            return option(refine(t.a[0], h.a[0]))
        if t.k == "Map" and h.k == "Map":
            return map_(refine(t.a[0], h.a[0]), refine(t.a[1], h.a[1]))
        if h.k == "Option" and t.k != "Option":
            return refine(t, h.a[0])
    return t


def follows_hint(e):
    k = e.kind
    if k in ("List", "If", "Match", "Let"):
        return True
    if k == "Op":
        op = e.a[0]
        return op.binder is None and op.name == "insert"
    return False


def shaped(e, hint):
    t = concretize(e.get_ty(), hint)
    if follows_hint(e):
        return refine(t, hint)
    return t


def held(e, hint):
    t = shaped(e, hint)
    if e.kind == "List" and t.k == "List" and set_hint(hint) is not None:
        return Ty("Set", t.a[0])
    return t


def same(a, b):
    if a.k in ("Unknown", "Never") or b.k in ("Unknown", "Never"):
        return True
    if (a.k == "Number" and b.k in ("Int", "Float")) or (a.k in ("Int", "Float") and b.k == "Number") \
            or (a.k == "Number" and b.k == "Number"):
        return True
    if a.k == b.k and a.k in ("List", "Set", "Option", "Shared"):
        return same(a.a[0], b.a[0])
    if a.k == b.k and a.k in ("Map", "Result"):
        return same(a.a[0], b.a[0]) and same(a.a[1], b.a[1])
    return a == b


def _regex_match(p, s):
    q = p
    if q.endswith("$") and not q.endswith("\\$"):
        q = q[:-1] + r"\Z"
    try:
        return re.search(q, s) is not None
    except re.error:
        return None


def is_constrained(spec, id_):
    d = spec.type_decl(id_)
    return d is not None and not d.constraints.is_empty()


def literal_meets(spec, s, want):
    some = want.k == "Option"
    inner = want.a[0] if some else want
    if inner.k != "Alias":
        return None
    id_, repr_ = inner.a
    if repr_ != STR or not is_constrained(spec, id_):
        return None
    d = spec.type_decl(id_)
    if d is None:
        return None
    c = d.constraints
    n = len(s)
    if c.min_length is not None and n < c.min_length:
        return None
    if c.max_length is not None and n > c.max_length:
        return None
    if c.pattern is not None:
        m = _regex_match(c.pattern, s)
        if not m:
            return None
    p = type_path(id_)
    t = "%s(%s.to_string())" % (p, lit_str(s))
    if some:
        return Code("Some(%s)" % t, POSTFIX)
    return Code(t, POSTFIX)


def constrained_literal(spec, e, want):
    if e.kind != "Str":
        return None
    s = e.a[0]
    inner = want.a[0] if want.k == "Option" else want
    if inner.k == "Alias":
        id_, repr_ = inner.a
        if repr_ == STR and is_constrained(spec, id_):
            c = literal_meets(spec, s, want)
            if c is not None:
                return c
            raise unsupported(
                "the string literal %s is built as the constrained type %s but breaks its "
                "constraints, so the generated check would fail on every run (Exegra does not "
                "check them inside functions)" % (lit_str(s), id_))
    return None


def debug_differs(spec, t, seen):
    k = t.k
    if t.is_timestamp():
        return "a timestamp"
    if t.is_prelude_number():
        return "a duration"
    if k == "Uuid":
        return "a uuid"
    if k == "Alias" and t.a[1].k == "Uuid":
        return "a uuid"
    if k in ("List", "Set", "Option", "Shared"):
        return debug_differs(spec, t.a[0], seen)
    if k in ("Map", "Result"):
        r = debug_differs(spec, t.a[0], seen)
        return r if r is not None else debug_differs(spec, t.a[1], seen)
    if k in ("Struct", "Union"):
        id_ = t.a[0]
        if id_ in seen:
            return None
        seen.add(id_)
        if k == "Struct":
            fields = struct_fields(spec, id_)
        else:
            fields = [f for v in variants(spec, id_) for f in v.fields]
        for f in fields:
            try:
                ft = f.declared(spec)
            except Refusal:
                continue
            w = debug_differs(spec, ft, seen)
            if w is not None:
                return "%s (in %s.%s)" % (w, id_, f.name)
        return None
    return None


def int_lit(v, kind, suffixed):
    r = integer_range(kind)
    if r is None:
        return None
    lo, hi = r
    if v < lo or v > hi:
        return None
    a = abs(v)
    text = "%d%s" % (a, kind) if suffixed else "%d" % a
    if v < 0:
        return Code("-%s" % text, PREFIX)
    return Code(text, POSTFIX)


def float_lit(text):
    try:
        v = float(text)
    except ValueError:
        raise unsupported("the number %s is not an f64" % text)
    if v in (float("inf"), float("-inf")) or v != v:
        raise unsupported("the number %s is too large for an f64" % text)
    return Code(f64_unsuffixed(v), POSTFIX)


def wide_lit(v):
    lit = "%di128" % abs(v)
    if v < 0:
        return "(-%s)" % lit
    return lit


def const_int(e):
    if e.kind == "Num":
        try:
            return int(e.a[0])
        except ValueError:
            return None
    if e.kind == "Un" and e.a[0] == S.NEG:
        v = const_int(e.a[1])
        if v is None:
            return None
        return -v if -v >= -(1 << 127) and -v < (1 << 127) else None
    return None


def is_null(e):
    return e.kind == "Null"


def is_empty_collection(e):
    return (e.kind == "List" and not e.a[0]) or e.kind == "EmptyMap"


class IntOpd:
    """Const(value) or Code(code, kind)."""

    __slots__ = ("const", "code", "kind")

    def __init__(self, const=None, code=None, kind=None):
        self.const = const
        self.code = code
        self.kind = kind


def _usize(v):
    return "%d" % min(max(v, 0), (1 << 64) - 1)


class Gen:
    def __init__(self, spec, sigs, me, reserved):
        self.spec = spec
        self.sigs = sigs
        self.me = me
        self.scope = []
        self.reserved = reserved
        self.helpers = set()
        self.shape_next = False
        self.faulted = False

    def faults(self):
        return self.faulted

    def bind(self, name, ty, form):
        try:
            rust = codetext.snake(name)
        except ValueError as e:
            raise unsupported("the name %s: %s" % (name, e))
        if rust in self.reserved:
            raise unsupported("the name %s becomes the Rust name %s, which a function of the module has" % (name, rust))
        for b in self.scope:
            if b.ident == rust and b.name != name:
                raise unsupported("the names %s and %s both become the Rust name %s" % (b.name, name, rust))
        ident = ident_of(rust)
        self.scope.append(Binding(name, ident, ty, form, 0))
        return ident

    def unbind(self, n):
        keep = max(len(self.scope) - n, 0)
        del self.scope[keep:]

    def fault(self, op):
        self.faulted = True
        if self.me.errors is not None:
            return "Failure::Fault(Fault { op: %s })" % lit_str(op)
        return "Fault { op: %s }" % lit_str(op)

    def fault_type(self):
        if self.me.errors is not None:
            return "Failure<%s>" % type_path(self.me.errors)
        return "Fault"

    def map_items(self, items, conv, target):
        it = conv.t
        if conv.exits:
            err = self.fault_type()
            return Code("%s.map(|item_| Ok::<_, %s>(%s)).collect::<Result<%s, _>>()?" % (items, err, it, target),
                        POSTFIX, exits=True)
        return Code("%s.map(|item_| %s).collect::<%s>()" % (items, it, target), POSTFIX)

    # -- the function ---------------------------------------------------------------------------
    def function(self, doc, lets, body):
        name = snake_ident(self.me.id)

        def used(n):
            return any(S.uses(e, n) for _, e in lets) or S.uses(body, n)

        params = []
        for pname, pt in list(self.me.params):
            ty = rust_ty(pt)
            if by_ref(pt):
                ty = "&" + ty
            form = REF if by_ref(pt) else PLACE
            ident = self.bind(pname, pt, form)
            if used(pname):
                params.append("%s: %s" % (ident, ty))
            else:
                unused = "_" + _snake_text(pname)
                params.append("%s: %s" % (unused, ty))
        stmts = []
        for i, (lname, e) in enumerate(lets):
            ty = concretize(e.get_ty(), None)
            if not ty.is_concrete():
                raise unsupported("the type of let %s (%s) cannot be told" % (lname, e.get_ty().text()))
            v = self.value(e, ty)
            later = any(S.uses(l, lname) for _, l in lets[i + 1:]) or S.uses(body, lname)
            t = v.t
            if later:
                annotation = "" if e.get_ty().is_concrete() else ": %s" % rust_ty(ty)
                ident = self.bind(lname, ty, PLACE)
                stmts.append("let %s%s = %s;" % (ident, annotation, t))
            elif v.exits:
                self.bind(lname, ty, PLACE)
                stmts.append("let _ = %s;" % t)
            else:
                self.bind(lname, ty, PLACE)
        returns = self.me.returns
        ret = rust_ty(returns)
        errors, faultable = self.me.errors, self.me.faultable
        if errors is None and not faultable:
            pass
        elif errors is None and faultable:
            ret = "Result<%s, Fault>" % ret
        elif errors is not None and not faultable:
            ret = "Result<%s, %s>" % (ret, type_path(errors))
        else:
            ret = "Result<%s, Failure<%s>>" % (ret, type_path(errors))
        result = errors is not None or faultable
        if body.kind == "Op" and result and body.a[0].name == "fail":
            tail = self.fail_value(body.a[0])
        elif body.kind == "Try" and result:
            inner = body.a[0]
            if inner.kind == "Call" and errors is not None:
                call = self.call_tokens(inner.a[0], inner.a[1]).t
                callee = self.sigs[inner.a[0]]
                if not callee.faultable and self.me.faultable:
                    tail = "%s.map_err(Failure::Error)" % call
                else:
                    tail = call
            else:
                v = self.value(body, returns)
                tail = "Ok(%s)" % v.t
        else:
            v = self.value(body, returns)
            tail = "Ok(%s)" % v.t if result else v.t
        out = [doc, "pub fn %s(%s) -> %s {" % (name, ", ".join(params), ret)]
        out.extend(stmts)
        out.append(tail)
        out.append("}")
        return "\n".join(out)

    # -- values, borrows and conversions --------------------------------------------------------
    def value(self, e, want):
        c = constrained_literal(self.spec, e, want)
        if c is not None:
            return c
        self.shape_next = True
        c = self.raw(e, want)
        frm = self.held_of(e, want)
        if frm.k == "Shared":
            if want.k != "Shared" and c.form != OPT_REF:
                v = self.unshare(self.borrow_code(c), frm.a[0])
                return self.coerce(v, frm.a[0], want)
        owned = self.own(c, frm)
        return self.coerce(owned, frm, want)

    def held_of(self, e, hint):
        b = self.bound_ty(e)
        return b if b is not None else held(e, hint)

    def bound_ty(self, e):
        if e.kind != "Ref" or e.a[1] != S.VAR:
            return None
        path = e.a[0]
        b = next((b for b in reversed(self.scope) if b.name == path[0]), None)
        if b is None:
            return None
        ty = b.ty
        for f in path[1:]:
            try:
                ty = self.field_ty(ty, f)
            except Refusal:
                return None
        return ty

    def unshare(self, r, inner):
        ty = rust_ty(inner)
        return Code("<%s as Clone>::clone(%s)" % (ty, r.t), POSTFIX, exits=r.exits)

    def borrow(self, e, want):
        c = constrained_literal(self.spec, e, want)
        if c is not None:
            return self.borrow_code(c)
        self.shape_next = True
        c = self.raw(e, want)
        frm = self.held_of(e, want)
        if same(frm, want) and c.form != OPT_REF:
            return self.borrow_code(c)
        if frm.k == "Shared":
            inner = frm.a[0]
            if same(inner, want) and c.form != OPT_REF:
                b = self.borrow_code(c)
                return Code("std::sync::Arc::as_ref(%s)" % b.t, POSTFIX, exits=b.exits)
        owned = self.own(c, frm)
        v = self.coerce(owned, frm, want)
        return self.borrow_code(v)

    @staticmethod
    def borrow_code(c):
        if c.form == REF:
            return Code(c.t, c.prec, exits=c.exits)
        t = c.at(PREFIX)
        return Code("&%s" % t, PREFIX, exits=c.exits)

    def own(self, c, ty):
        exits = c.exits
        f = c.form
        if f == TEMP:
            return c
        if f == PLACE:
            if is_copy(ty):
                c = c.copy()
                c.form = TEMP
                return c
            return Code("%s.clone()" % c.recv(), POSTFIX, exits=exits)
        if f == REF:
            if is_copy(ty):
                return Code("*%s" % c.at(PREFIX), PREFIX, exits=exits)
            return Code("%s.clone()" % c.recv(), POSTFIX, exits=exits)
        # OptRef
        r = c.recv()
        inner = ty.a[0] if ty.k == "Option" else ty
        if is_copy(inner):
            return Code("%s.copied()" % r, POSTFIX, exits=exits)
        return Code("%s.cloned()" % r, POSTFIX, exits=exits)

    def coerce(self, c, frm, to):
        if same(frm, to):
            return c
        exits = c.exits
        if to.k == "Option" and frm.k != "Option":
            v = self.coerce(c, frm, to.a[0])
            return Code("Some(%s)" % v.t, POSTFIX, exits=exits)
        if frm.k == "Alias" and same(frm.a[1], to):
            return Code("%s.0" % c.recv(), POSTFIX, exits=exits)
        if frm.k == "Alias" and scalar_class(to) is not None:
            v = Code("%s.0" % c.recv(), POSTFIX, exits=exits)
            return self.coerce(v, frm.a[1], to)
        if frm.k == "Shared":
            a = frm.a[0]
            t = c.at(PREFIX)
            v = self.unshare(Code("&%s" % t, PREFIX, exits=exits), a)
            return self.coerce(v, a, to)
        if to.k == "Shared":
            b = to.a[0]
            v = self.coerce(c, frm, b)
            return Code("std::sync::Arc::new(%s)" % v.t, POSTFIX, exits=exits)
        if frm.k == "Option" and to.k == "Option":
            a, b = frm.a[0], to.a[0]
            item = self.coerce(Code("item_", POSTFIX), a, b)
            t, it = c.recv(), item.t
            if item.exits:
                err = self.fault_type()
                return Code("%s.map(|item_| Ok::<_, %s>(%s)).transpose()?" % (t, err, it), POSTFIX, exits=True)
            return Code("%s.map(|item_| %s)" % (t, it), POSTFIX, exits=exits)
        if frm.k == "Map" and to.k == "Map":
            k, a = frm.a
            k2, b = to.a
            key = self.coerce(Code("key_", POSTFIX), k, k2)
            item = self.coerce(Code("item_", POSTFIX), a, b)
            t, kt, it = c.recv(), key.t, item.t
            target = "std::collections::BTreeMap<_, _>"
            if key.exits or item.exits:
                err = self.fault_type()
                return Code("%s.into_iter().map(|(key_, item_)| Ok::<_, %s>((%s, %s))).collect::<Result<%s, _>>()?"
                            % (t, err, kt, it, target), POSTFIX, exits=True)
            return Code("%s.into_iter().map(|(key_, item_)| (%s, %s)).collect::<%s>()" % (t, kt, it, target),
                        POSTFIX, exits=exits)
        if frm.k == "Int" and to.k == "Int":
            ra, rb = integer_range(frm.a[0]), integer_range(to.a[0])
            if ra is not None and rb is not None and rb[0] <= ra[0] and ra[1] <= rb[1]:
                return Code("%s::from(%s)" % (to.a[0], c.t), POSTFIX, exits=exits)
            fault = self.fault("as")
            return Code("%s::try_from(%s).map_err(|_| %s)?" % (to.a[0], c.t, fault), POSTFIX, exits=True)
        if frm.k == "Int" and to.k == "Wide":
            return Code("i128::from(%s)" % c.t, POSTFIX, exits=exits)
        if frm.k == "Int" and to.k == "Float":
            return Code("(%s as f64)" % c.at(PREFIX), POSTFIX, exits=exits)
        if frm.k in ("List", "Set") and to.k in ("List", "Set"):
            a, b = frm.a[0], to.a[0]
            target = "std::collections::BTreeSet<_>" if to.k == "Set" else "Vec<_>"
            t = c.recv()
            if same(a, b):
                return Code("%s.into_iter().collect::<%s>()" % (t, target), POSTFIX, exits=exits)
            item = self.coerce(Code("item_", POSTFIX), a, b)
            v = self.map_items("%s.into_iter()" % t, item, target)
            return v.with_exits(exits)
        if to.k == "Alias" and same(frm, to.a[1]):
            id_ = to.a[0]
            p = type_path(id_)
            if is_constrained(self.spec, id_):
                fault = self.fault("new")
                return Code("%s::new(%s).map_err(|_| %s)?" % (p, c.t, fault), POSTFIX, exits=True)
            return Code("%s(%s)" % (p, c.t), POSTFIX, exits=exits)
        if to.k == "Alias" and scalar_class(frm) is not None and scalar_class(frm) == class_(to.a[1]):
            v = self.coerce(c, frm, to.a[1])
            return self.coerce(v, to.a[1], to)
        raise unsupported("a value of type %s stands where %s is expected; the generated types differ"
                          % (frm.text(), to.text()))

    # -- expressions ----------------------------------------------------------------------------
    def raw(self, e, hint):
        shape = self.shape_next
        self.shape_next = False
        eff = shaped(e, hint) if shape else concretize(e.get_ty(), hint)
        k = e.kind
        a = e.a
        if k == "Num" and (eff == FLOAT or "." in a[0]):
            text = a[0]
            if eff != FLOAT:
                raise unsupported("the number %s has a fraction where %s is expected" % (text, eff.text()))
            return float_lit(text)
        if k == "Num":
            text = a[0]
            try:
                v = int(text)
            except ValueError:
                raise unsupported("the number %s is too large" % text)
            if v >= (1 << 127):
                raise unsupported("the number %s is too large" % text)
            if eff == WIDE:
                return Code("%di128" % v, POSTFIX)
            kind = int_kind(eff) or "i64"
            c = int_lit(v, kind, False)
            if c is None:
                raise unsupported("the number %s does not fit %s" % (text, kind))
            return c
        if k == "Str":
            return Code("%s.to_string()" % lit_str(a[0]), POSTFIX)
        if k == "Bool":
            return Code("true" if a[0] else "false", POSTFIX)
        if k == "Null":
            return Code("None", POSTFIX)
        if k == "Unit":
            return Code("()", POSTFIX)
        if k == "Ref":
            return self.reference(a[0], a[1])
        if k == "Field":
            c = self.raw(a[0], None)
            return self.field(c, concretize(a[0].get_ty(), None), a[1])
        if k == "Un" and a[0] == S.NOT:
            v = self.value(a[1], BOOL)
            return Code("!%s" % v.at(PREFIX), PREFIX, exits=v.exits)
        if k == "Un":
            return self.negate(e, a[1], eff)
        if k == "Bin":
            return self.binary(a[0], a[1], a[2], eff)
        if k == "If":
            cond = self.value(a[0], BOOL)
            x = self.value(a[1], eff)
            y = self.value(a[2], eff)
            otherwise = y.t if y.is_if else "{ %s }" % y.t
            code = Code("if %s { %s } else %s" % (cond.cond(), x.t, otherwise), BLOCK,
                        exits=cond.exits or x.exits or y.exits)
            code.is_if = True
            return code
        if k == "Let":
            name, v, body = a
            ty = concretize(v.get_ty(), None)
            if not ty.is_concrete():
                raise unsupported("the type of let %s (%s) cannot be told" % (name, v.get_ty().text()))
            vc = self.value(v, ty)
            if S.uses(body, name):
                annotation = "" if v.get_ty().is_concrete() else ": %s" % rust_ty(ty)
                ident = self.bind(name, ty, PLACE)
                try:
                    bc = self.value(body, eff)
                finally:
                    self.unbind(1)
                return Code("{ let %s%s = %s; %s }" % (ident, annotation, vc.t, bc.t), BLOCK,
                            exits=vc.exits or bc.exits)
            bc = self.value(body, eff)
            if vc.exits:
                return Code("{ let _ = %s; %s }" % (vc.t, bc.t), BLOCK, exits=True)
            return bc
        if k == "Match":
            return self.matching(a[0], a[1], eff)
        if k == "List":
            items = a[0]
            if eff.k != "List":
                raise unsupported("a list literal where no list is expected")
            of = eff.a[0]
            as_set = shape and set_hint(hint) is not None
            if not items:
                t = rust_ty(of)
                if as_set:
                    return Code("std::collections::BTreeSet::<%s>::new()" % t, POSTFIX)
                return Code("Vec::<%s>::new()" % t, POSTFIX)
            exits = False
            out = []
            for item in items:
                v = self.value(item, of)
                exits = exits or v.exits
                out.append(v.t)
            if as_set:
                return Code("std::collections::BTreeSet::from([%s])" % ", ".join(out), POSTFIX, exits=exits)
            return Code("vec![%s]" % ", ".join(out), POSTFIX, exits=exits)
        if k == "EmptyMap":
            if eff.k == "Map":
                try:
                    kk, vv = rust_ty(eff.a[0]), rust_ty(eff.a[1])
                except Refusal:
                    pass
                else:
                    return Code("std::collections::BTreeMap::<%s, %s>::new()" % (kk, vv), POSTFIX)
            return Code("std::collections::BTreeMap::new()", POSTFIX)
        if k == "Ctor":
            return self.construct(a[0], a[1])
        if k == "Newtype":
            return self.newtype(a[0], a[1])
        if k == "Op":
            return self.operation(a[0], eff)
        if k == "Call":
            return self.call(a[0], a[1])
        if k == "Try":
            return self.attempt(a[0])
        raise AssertionError(k)

    def reference(self, path, res):
        if res == S.VAR:
            b = next((b for b in reversed(self.scope) if b.name == path[0]), None)
            if b is None:
                raise unsupported("the name %s is not bound" % path[0])
            ident = b.ident
            if b.deref == 0:
                c = Code(ident, POSTFIX, form=b.form, ident=True)
            elif b.deref == 1:
                c = Code("(*%s)" % ident, POSTFIX, form=PLACE)
            else:
                c = Code("(**%s)" % ident, POSTFIX, form=PLACE)
            ty = b.ty
            for f in path[1:]:
                nxt = self.field(c, ty, f)
                ty = self.field_ty(ty, f)
                c = nxt
            return c
        if res in (S.ENUM, S.UNIT):
            return Code(variant_path(path[0], path[1]), POSTFIX)
        raise unsupported("%s is not a value" % ".".join(path))

    def field_ty(self, owner, name):
        u = unshared(owner)
        if u.k != "Struct":
            raise unsupported("%s has no field %s" % (owner.text(), name))
        id_ = u.a[0]
        f = next((f for f in struct_fields(self.spec, id_) if f.name == name), None)
        if f is None:
            raise unsupported("%s has no field %s" % (id_, name))
        return f.read(self.spec)

    def field(self, c, owner, name):
        is_shared = owner.k == "Shared"
        u = unshared(owner)
        if u.k != "Struct":
            raise unsupported("%s has no field %s" % (owner.text(), name))
        id_ = u.a[0]
        f = next((f for f in struct_fields(self.spec, id_) if f.name == name), None)
        if f is None:
            raise unsupported("%s has no field %s" % (id_, name))
        read = f.read(self.spec)
        if f.boxed and read.k == "Option":
            raise unsupported("the field %s of %s is an optional boxed field; reading it is not compiled yet"
                              % (name, id_))
        fid = snake_ident(name)
        r = c.recv()
        form = TEMP if (c.form == TEMP and not is_shared and not f.boxed) else PLACE
        t = "(*%s.%s)" % (r, fid) if f.boxed else "%s.%s" % (r, fid)
        return Code(t, POSTFIX, form=form, exits=c.exits)

    def negate(self, e, a, eff):
        if eff == FLOAT:
            v = self.value(a, FLOAT)
            return Code("-%s" % v.at(PREFIX), PREFIX, exits=v.exits)
        kind = int_kind(eff) or "i64"
        v = const_int(e)
        if v is not None:
            c = int_lit(v, kind, False)
            if c is None:
                raise unsupported("the number %d does not fit %s" % (v, kind))
            return c
        inner = eff.a[1] if eff.k == "Alias" else eff
        vv = self.value(a, inner)
        r = vv.recv()
        fault = self.fault("-")
        code = "%s.checked_neg().ok_or(%s)?" % (r, fault)
        return self.wrap_alias(Code(code, POSTFIX, exits=True), eff)

    def wrap_alias(self, c, ty):
        if ty.k == "Alias":
            return Code("%s(%s)" % (type_path(ty.a[0]), c.t), POSTFIX, exits=c.exits)
        return c

    def int_operand(self, e):
        v = const_int(e)
        if v is not None:
            return IntOpd(const=v)
        ty = self.bound_ty(e)
        if ty is None:
            ty = concretize(e.get_ty(), None)
        kind = int_kind(ty)
        if kind is None:
            raise unsupported("%s is not an integer type" % ty.text())
        c = self.raw(e, None)
        c = self.own(c, ty)
        if ty.k == "Alias":
            c = self.coerce(c, ty, ty.a[1])
        return IntOpd(code=c, kind=kind)

    def binary(self, op, l, r, eff):
        if op in ("And", "Or"):
            a, b = self.value(l, BOOL), self.value(r, BOOL)
            if op == "And":
                p, sym, nxt = AND, "&&", CMP
            else:
                p, sym, nxt = OR, "||", AND
            c = Code("%s %s %s" % (a.at(p), sym, b.at(nxt)), p, exits=a.exits or b.exits)
            c.brace = a.brace or b.brace
            return c
        if op == "Implies":
            a, b = self.value(l, BOOL), self.value(r, BOOL)
            c = Code("!%s || %s" % (a.at(PREFIX), b.at(AND)), OR, exits=a.exits or b.exits)
            c.brace = a.brace or b.brace
            return c
        if op in ("Eq", "Ne"):
            return self.equality(l, r, op == "Ne")
        if op in ("Lt", "Le", "Gt", "Ge"):
            if self.floats(l, r):
                return self.float_compare(op, l, r)
            a, b = self.int_operand(l), self.int_operand(r)
            return self.compare_ints(a, b, op)
        if op == "Add" and (class_(l.get_ty()) == C_STR or class_(r.get_ty()) == C_STR):
            a = self.piece(l)
            b = self.piece(r)
            return self.format([a, b])
        return self.arith(op, l, r, eff)

    def compare_ints(self, a, b, op):
        sym = S.BIN_SYMBOLS[op]
        if a.const is not None and b.const is not None:
            x, y = a.const, b.const
            v = {"Eq": x == y, "Ne": x != y, "Lt": x < y, "Le": x <= y, "Gt": x > y}.get(op, x >= y)
            return Code("true" if v else "false", POSTFIX)
        if a.code is not None and b.const is not None:
            c, k, y = a.code, a.kind, b.const
            ct = c.at(ADD)
            lit = int_lit(y, k, False)
            if lit is not None:
                return Code("%s %s %s" % (ct, sym, lit.at(ADD)), CMP, exits=c.exits)
            w = wide_lit(y)
            return Code("i128::from(%s) %s %s" % (c.t, sym, w), CMP, exits=c.exits)
        if a.const is not None and b.code is not None:
            x, c, k = a.const, b.code, b.kind
            ct = c.at(ADD)
            lit = int_lit(x, k, False)
            if lit is not None:
                return Code("%s %s %s" % (lit.at(ADD), sym, ct), CMP, exits=c.exits)
            w = wide_lit(x)
            return Code("%s %s i128::from(%s)" % (w, sym, c.t), CMP, exits=c.exits)
        ca, cb = a.code, b.code
        exits = ca.exits or cb.exits
        if a.kind == b.kind:
            return Code("%s %s %s" % (ca.at(ADD), sym, cb.at(ADD)), CMP, exits=exits)
        return Code("i128::from(%s) %s i128::from(%s)" % (ca.t, sym, cb.t), CMP, exits=exits)

    def floats(self, l, r):
        return concretize(l.get_ty(), None) == FLOAT or concretize(r.get_ty(), None) == FLOAT

    def float_compare(self, op, l, r):
        a, b = self.value(l, FLOAT), self.value(r, FLOAT)
        sym = S.BIN_SYMBOLS[op]
        return Code("%s %s %s" % (a.at(ADD), sym, b.at(ADD)), CMP, exits=a.exits or b.exits)

    def float_arith(self, op, l, r):
        a, b = self.value(l, FLOAT), self.value(r, FLOAT)
        exits = a.exits or b.exits
        at, bt = a.at(ADD), b.at(PREFIX)
        if op == "Add":
            return Code("%s + %s" % (at, bt), ADD, exits=exits)
        if op == "Sub":
            return Code("%s - %s" % (at, bt), ADD, exits=exits)
        if op == "Mul":
            at = a.at(PREFIX)
            return Code("(%s * %s)" % (at, bt), POSTFIX, exits=exits)
        sym = S.BIN_SYMBOLS[op]
        fault = self.fault(sym)
        at = a.at(PREFIX)
        return Code("{ let divisor_: f64 = %s; if divisor_ == 0.0 { return Err(%s); } %s %s divisor_ }"
                    % (b.t, fault, at, sym), BLOCK, exits=True)

    def arith(self, op, l, r, eff):
        if eff == FLOAT:
            return self.float_arith(op, l, r)
        kind = int_kind(eff)
        if kind is None:
            raise unsupported("arithmetic on %s, which is not an integer type" % eff.text())
        method = {"Add": "checked_add", "Sub": "checked_sub", "Mul": "checked_mul",
                  "Div": "checked_div"}.get(op, "checked_rem")
        fault = self.fault(S.BIN_SYMBOLS[op])
        a, b = self.int_operand(l), self.int_operand(r)

        def fits(x):
            if x.const is not None:
                return int_lit(x.const, kind, False) is not None
            return x.kind == kind

        if fits(a) and fits(b):
            if a.const is not None:
                c = int_lit(a.const, kind, True)
                recv = c.recv() if c is not None else ""
            else:
                recv = a.code.recv()
            if b.const is not None:
                c = int_lit(b.const, kind, False)
                arg = c.t if c is not None else ""
            else:
                arg = b.code.t
            code = "%s.%s(%s).ok_or(%s)?" % (recv, method, arg, fault)
        else:
            def wide(x):
                if x.const is not None:
                    return wide_lit(x.const)
                return "i128::from(%s)" % x.code.t

            wa, wb = wide(a), wide(b)
            code = "%s.%s(%s).and_then(|wide_| %s::try_from(wide_).ok()).ok_or(%s)?" % (wa, method, wb, kind, fault)
        return self.wrap_alias(Code(code, POSTFIX, exits=True), eff)

    def equality(self, l, r, ne):
        def constant(v):
            return Code("true" if v else "false", POSTFIX)

        if is_null(l) or is_null(r):
            other = r if is_null(l) else l
            if is_null(other):
                return constant(not ne)
            if other.get_ty().k != "Option":
                return constant(ne)
            c = self.raw(other, None)
            rt = c.recv()
            test = "is_some" if ne else "is_none"
            return Code("%s.%s()" % (rt, test), POSTFIX, exits=c.exits)
        if is_empty_collection(l) or is_empty_collection(r):
            other = r if is_empty_collection(l) else l
            if is_empty_collection(other):
                return constant(not ne)
            c = self.raw(other, None)
            rt = c.recv()
            t = "!%s.is_empty()" % rt if ne else "%s.is_empty()" % rt
            prec = PREFIX if ne else POSTFIX
            return Code(t, prec, exits=c.exits)
        lt, rt = l.get_ty(), r.get_ty()
        sym = "!=" if ne else "=="
        both_numbers = is_number(lt) and is_number(rt)
        if both_numbers and lt.k != "Option" and rt.k != "Option" and self.floats(l, r):
            return self.float_compare("Ne" if ne else "Eq", l, r)
        if both_numbers and lt.k != "Option" and rt.k != "Option":
            a, b = self.int_operand(l), self.int_operand(r)
            return self.compare_ints(a, b, "Ne" if ne else "Eq")
        lo = lt.k == "Option"
        ro = rt.k == "Option"
        if lo != ro:
            o, p = (l, r) if lo else (r, l)
            oty = concretize(o.get_ty(), option(p.get_ty()))
            inner = oty.a[0] if oty.k == "Option" else oty
            oc = self.raw(o, oty)
            if oc.form == OPT_REF:
                ot = oc.at(ADD)
            else:
                ot = "%s.as_ref()" % oc.recv()
            pb = self.borrow(p, inner)
            return Code("%s %s Some(%s)" % (ot, sym, pb.t), CMP, exits=oc.exits or pb.exits)
        lf = concretize(lt, rt)
        rf = concretize(rt, lt)
        a = self.side(l, lf, rf)
        b = self.side(r, rf, lf)

        def unwrap(t):
            return t.a[1] if t.k == "Alias" else t

        if lf.k == "Alias" and rf.k == "Alias" and lf.a[0] == rf.a[0]:
            la, rb = lf, rf
        elif lf.k == "Alias" or rf.k == "Alias":
            la, rb = unwrap(lf), unwrap(rf)
        else:
            la, rb = lf, rf
        if not same(la, rb):
            raise unsupported("== compares %s with %s, whose generated types differ" % (lf.text(), rf.text()))
        if a.form == OPT_REF and b.form != OPT_REF:
            b = Code("%s.as_ref()" % b.recv(), POSTFIX, exits=b.exits)
        elif b.form == OPT_REF and a.form != OPT_REF:
            a = Code("%s.as_ref()" % a.recv(), POSTFIX, exits=a.exits)
        at, bt = self.deref(a), self.deref(b)
        c = Code("%s %s %s" % (at, sym, bt), CMP, exits=a.exits or b.exits)
        c.brace = a.brace or b.brace
        return c

    def side(self, e, own, other):
        if e.kind == "Str":
            return Code(lit_str(e.a[0]), POSTFIX)
        c = self.raw(e, other)
        if own.k == "Alias" and other.k == "Alias" and own.a[0] == other.a[0]:
            return c
        if own.k == "Alias":
            r = c.recv()
            return Code("%s.0" % r, POSTFIX, form=TEMP if c.form == TEMP else PLACE, exits=c.exits)
        return c

    @staticmethod
    def deref(c):
        if c.form == REF:
            return "*%s" % c.at(PREFIX)
        return c.at(ADD)

    # -- format ----------------------------------------------------------------------------------
    # Piece: ("Text", s) | ("Arg", Code) | ("Debug", Code)
    def piece(self, e):
        if e.kind == "Str":
            return ("Text", e.a[0])
        v = const_int(e)
        if v is not None:
            return ("Text", str(v))
        ty = concretize(e.get_ty(), None)
        c = self.raw(e, None)
        if ty.k == "Enum":
            c = Code("%s.as_str()" % c.recv(), POSTFIX, exits=c.exits)
        elif ty.k == "Alias":
            c = Code("%s.0" % c.recv(), POSTFIX, exits=c.exits)
        elif ty.k in ("Option", "List", "Set", "Map", "Struct", "Union"):
            raise unsupported("format writes %s, which is not a number, string, bool or enum value" % ty.text())
        return ("Arg", c)

    def debug_piece(self, e):
        ty = concretize(e.get_ty(), None)
        what = debug_differs(self.spec, ty, set())
        if what is not None:
            raise unsupported(
                "{:?} writes %s, which holds %s: Exegra writes it as its number, the generated type "
                "as a newtype" % (ty.text(), what))
        c = self.raw(e, None)
        return ("Debug", c)

    def json_piece(self, e):
        ty = concretize(e.get_ty(), None)
        if not json_writable(ty):
            raise unsupported("{:json} writes %s" % ty.text())
        c = self.raw(e, None)
        b = self.borrow_code(c)
        return ("Arg", Code("serde_json::to_string(%s).unwrap_or_default()" % b.t, POSTFIX, exits=b.exits))

    def format(self, pieces):
        text = []
        args = []
        exits = False
        for kind, p in pieces:
            if kind == "Text":
                text.append(p.replace("{", "{{").replace("}", "}}"))
            elif kind == "Debug":
                exits = exits or p.exits
                text.append("{:?}")
                args.append(p.t)
            else:
                exits = exits or p.exits
                name = p.t
                if p.ident and not name.startswith("r#"):
                    text.append("{" + name + "}")
                else:
                    text.append("{}")
                    args.append(p.t)
        lit = lit_str("".join(text))
        tail = "".join(", " + x for x in args)
        return Code("format!(%s%s)" % (lit, tail), POSTFIX, exits=exits)

    # -- match -------------------------------------------------------------------------------------
    def matching(self, s, arms, eff):
        st = concretize(s.get_ty(), None)
        m = match_on(st)
        if m is None:
            raise unsupported("match on %s" % st.text())
        all_ = cases(self.spec, m)
        sc = self.raw(s, None)
        if st.k == "Shared":
            b = self.borrow_code(sc.copy())
            scrut, bind_form = "std::sync::Arc::as_ref(%s)" % b.t, REF
        elif sc.form == TEMP:
            scrut, bind_form = sc.cond(), PLACE
        elif sc.form in (OPT_REF, REF):
            scrut, bind_form = sc.cond(), REF
        else:
            if is_copy(st) or m[0] == "Enum":
                scrut, bind_form = sc.cond(), PLACE
            else:
                scrut, bind_form = "&%s" % sc.at(PREFIX), REF
        exits = sc.exits
        out = []
        for arm in arms:
            bound = 0
            pat = arm.pat
            if pat.wild:
                ptxt = "_"
            else:
                name = pat.name
                case = next((c for c in all_ if c.name == name), None)
                if case is None:
                    raise unsupported("no case %s" % name)
                binds = [None] * len(case.fields)
                if pat.bind is not None:
                    binds[0] = pat.bind
                for field, b in (pat.fields or []):
                    idx = next((i for i, f in enumerate(case.fields) if f.name == field), None)
                    if idx is not None:
                        binds[idx] = b
                idents = []
                for i, b in enumerate(binds):
                    if b is not None and b != "_" and S.uses(arm.body, b):
                        ty = case.fields[i].get_ty()
                        ident = self.bind(b, ty, bind_form)
                        if case.fields[i].boxed:
                            last = self.scope[-1]
                            last.deref = 2 if bind_form == REF else 1
                            last.form = PLACE
                        bound += 1
                        idents.append(ident)
                    else:
                        idents.append("_")
                ptxt = self.pattern(m, case, binds, idents)
            try:
                body = self.value(arm.body, eff)
            finally:
                self.unbind(bound)
            exits = exits or body.exits
            out.append("%s => %s," % (ptxt, body.t))
        return Code("match %s { %s }" % (scrut, " ".join(out)), BLOCK, exits=exits)

    def pattern(self, m, case, binds, idents):
        name = case.name
        if m[0] in ("Option", "Result"):
            if not case.fields:
                return name
            return "%s(%s)" % (name, idents[0])
        if m[0] == "Enum":
            return variant_path(m[1], name)
        id_ = m[1]
        path = variant_path(id_, name)
        info = next((v for v in variants(self.spec, id_) if v.name == name), None)
        if info is None:
            raise unsupported("%s has no variant %s" % (id_, name))
        if not info.fields:
            return path
        if info.newtype:
            return "%s(%s)" % (path, idents[0])
        if info.tuple:
            return "%s(%s)" % (path, ", ".join(idents))
        parts = []
        all_ = True
        for i, f in enumerate(info.fields):
            fid = snake_ident(f.name)
            if binds[i] is None:
                all_ = False
                continue
            b = idents[i]
            if fid == b:
                parts.append(fid)
            else:
                parts.append("%s: %s" % (fid, b))
        if all_:
            return "%s { %s }" % (path, ", ".join(parts))
        if not parts:
            return "%s { .. }" % path
        return "%s { %s, .. }" % (path, ", ".join(parts))

    # -- constructors -------------------------------------------------------------------------------
    def field_value(self, f, given):
        if given is None:
            return ("None", False, False)
        want = f.read(self.spec)
        v = self.value(given, want)
        t = v.t
        if f.boxed:
            if want.k == "Option":
                value = "%s.map(Box::new)" % v.recv()
            else:
                value = "Box::new(%s)" % t
        else:
            value = t
        fid = snake_ident(f.name)
        shorthand = (not f.boxed) and v.ident and fid == v.t
        return (value, v.exits, shorthand)

    def field_init(self, f, given):
        fid = snake_ident(f.name)
        value, exits, shorthand = self.field_value(f, given)
        if shorthand:
            return (fid, exits)
        return ("%s: %s" % (fid, value), exits)

    def construct(self, path, fields):
        if len(path) == 1:
            p, declared, tuple_ = type_path(path[0]), struct_fields(self.spec, path[0]), False
        else:
            v = next((v for v in variants(self.spec, path[0]) if v.name == path[1]), None)
            if v is None:
                raise unsupported("%s has no variant %s" % (path[0], path[1]))
            p, declared, tuple_ = variant_path(path[0], path[1]), v.fields, v.tuple
        inits = []
        exits = False
        for f in declared:
            given = next((e for n, e in fields if n == f.name), None)
            if tuple_:
                value, x, _ = self.field_value(f, given)
                init = value
            else:
                init, x = self.field_init(f, given)
            exits = exits or x
            inits.append(init)
        if tuple_:
            return Code("%s(%s)" % (p, ", ".join(inits)), POSTFIX, exits=exits)
        c = Code("%s { %s }" % (p, ", ".join(inits)), POSTFIX, exits=exits)
        c.brace = True
        return c

    def newtype(self, path, arg):
        v = next((v for v in variants(self.spec, path[0]) if v.name == path[1]), None)
        if v is None:
            raise unsupported("%s has no variant %s" % (path[0], path[1]))
        p = variant_path(path[0], path[1])
        if not v.fields:
            raise unsupported("%s has no field" % path[1])
        f = v.fields[0]
        if v.newtype:
            want = f.read(self.spec)
            c = self.value(arg, want)
            t = "Box::new(%s)" % c.t if f.boxed else c.t
            return Code("%s(%s)" % (p, t), POSTFIX, exits=c.exits)
        init, exits = self.field_init(f, arg)
        c = Code("%s { %s }" % (p, init), POSTFIX, exits=exits)
        c.brace = True
        return c

    # -- calls, try and fail ------------------------------------------------------------------------
    def call_tokens(self, f, args):
        callee = self.sigs.get(f)
        if callee is None:
            raise unsupported("no function %s" % f)
        name = snake_ident(f)
        out = []
        exits = False
        for a, (_, pt) in zip(args, callee.params):
            c = self.borrow(a, pt) if by_ref(pt) else self.value(a, pt)
            exits = exits or c.exits
            out.append(c.t)
        return Code("%s(%s)" % (name, ", ".join(out)), POSTFIX, exits=exits)

    def call(self, f, args):
        call = self.call_tokens(f, args)
        callee = self.sigs[f]
        t = call.t
        if not callee.faultable:
            return call
        if callee.errors is None:
            if self.me.errors is not None:
                return Code("%s.map_err(Failure::Fault)?" % t, POSTFIX, exits=True)
            return Code("%s?" % t, POSTFIX, exits=True)
        lift = "Failure::Fault(fault_)" if self.me.errors is not None else "fault_"
        return Code("match %s { Ok(value_) => Ok(value_), Err(Failure::Error(error_)) => Err(error_), "
                    "Err(Failure::Fault(fault_)) => return Err(%s), }" % (t, lift), BLOCK, exits=True)

    def attempt(self, a):
        if a.kind == "Call":
            call = self.call_tokens(a.a[0], a.a[1])
            callee = self.sigs[a.a[0]]
            t = call.t
            if not callee.faultable and self.me.faultable:
                code = "%s.map_err(Failure::Error)?" % t
            else:
                code = "%s?" % t
            return Code(code, POSTFIX, exits=True)
        ty = concretize(a.get_ty(), None)
        c = self.value(a, ty)
        r = c.recv()
        if self.me.faultable:
            code = "%s.map_err(Failure::Error)?" % r
        else:
            code = "%s?" % r
        return Code(code, POSTFIX, exits=True)

    def fail_value(self, op):
        errors = self.me.errors
        if errors is None:
            raise unsupported("fail in a function without errors")
        v = self.value(op.args[0], Ty("Union", errors))
        if self.me.faultable:
            return "Err(Failure::Error(%s))" % v.t
        return "Err(%s)" % v.t

    # -- operations -----------------------------------------------------------------------------------
    def iter_source(self, src):
        if src.kind == "Op":
            op = src.a[0]
            if op.binder is None and op.name in ("values", "keys"):
                m = self.raw(op.args[0], None)
                mt = concretize(op.args[0].get_ty(), None)
                if mt.k != "Map":
                    raise unsupported("%s of %s" % (op.name, mt.text()))
                k, v = mt.a
                r = m.recv()
                if op.name == "values":
                    method, of = "values", v
                else:
                    method, of = "keys", k
                return Code("%s.%s()" % (r, method), POSTFIX, exits=m.exits), of
        st = concretize(src.get_ty(), None)
        if st.k in ("List", "Set"):
            of = st.a[0]
        else:
            raise unsupported("a list operation over %s" % st.text())
        c = self.raw(src, st)
        if c.form == OPT_REF:
            c = self.own(c, st)
        r = c.recv()
        return Code("%s.iter()" % r, POSTFIX, exits=c.exits), of

    def operation(self, op, eff):
        if op.binder is not None:
            return self.binder_operation(op, eff)
        name = op.name
        if name == "take":
            if eff.k != "List":
                raise unsupported("take of something that is not a list")
            of = eff.a[0]
            it, _ = self.iter_source(op.args[0])
            v = const_int(op.args[1])
            if v is not None:
                count = Code(_usize(v), POSTFIX)
            else:
                opd = self.int_operand(op.args[1])
                if opd.code is None:
                    raise unsupported("the count of take")
                c = opd.code
                self.helpers.add("count")
                count = Code("support::count(i128::from(%s))" % c.t, POSTFIX, exits=c.exits)
            copy = "copied" if is_copy(of) else "cloned"
            return Code("%s.take(%s).%s().collect::<Vec<_>>()" % (it.t, count.t, copy), POSTFIX,
                        exits=it.exits or count.exits)
        if name == "concat":
            a, b = op.args[0], op.args[1]
            if is_empty_collection(a):
                return self.value(b, eff)
            if is_empty_collection(b):
                return self.value(a, eff)
            if eff.k != "List":
                raise unsupported("concat of something that is not a list")
            of = eff.a[0]
            sa = self.slice(a, eff, of)
            sb = self.slice(b, eff, of)
            self.helpers.add("concat")
            return Code("support::concat(%s, %s)" % (sa.t, sb.t), POSTFIX, exits=sa.exits or sb.exits)
        if name in ("keys", "values"):
            probe = S.Expr("Op", op)
            probe.ty = eff
            it, of = self.iter_source(probe)
            copy = "copied" if is_copy(of) else "cloned"
            return Code("%s.%s().collect::<Vec<_>>()" % (it.t, copy), POSTFIX, exits=it.exits)
        if name == "get":
            return self.get(op)
        if name in ("insert", "remove"):
            if eff.k != "Map":
                raise unsupported("%s on something that is not a map" % name)
            k, v = eff.a
            m = self.value(op.args[0], eff)
            if name == "insert":
                kc = self.value(op.args[1], k)
                vc = self.value(op.args[2], v)
                return Code("{ let mut map_ = %s; map_.insert(%s, %s); map_ }" % (m.t, kc.t, vc.t), BLOCK,
                            exits=m.exits or kc.exits or vc.exits)
            kc = self.lookup_key(op.args[1], k)
            return Code("{ let mut map_ = %s; map_.remove(%s); map_ }" % (m.t, kc.t), BLOCK,
                        exits=m.exits or kc.exits)
        if name == "format":
            if op.args[0].kind != "Str":
                raise unsupported("format without a literal")
            text = op.args[0].a[0]
            pieces = []
            arg = 1
            for part, hole in format_parts(text):
                if part:
                    pieces.append(("Text", part))
                if hole is None:
                    continue
                if arg >= len(op.args):
                    raise unsupported("format has more placeholders than values")
                e = op.args[arg]
                arg += 1
                if hole == HOLE_DISPLAY:
                    pieces.append(self.piece(e))
                elif hole == HOLE_DEBUG:
                    pieces.append(self.debug_piece(e))
                else:
                    pieces.append(self.json_piece(e))
            return self.format(pieces)
        if name in ("eval", "check"):
            first = op.args[0]
            if first.kind != "Ref":
                raise unsupported("eval without a language")
            lang = first.a[0][0]
            bridge = self.spec.bridge(lang)
            if bridge is False:
                raise unsupported("no language %s" % lang)
            if bridge is None:
                raise unsupported("the language %s is refused" % lang)
            ast = Ty("Union", bridge.ast_id())
            env_ty = concretize(op.args[2].get_ty(), None)
            if env_ty.k != "Struct":
                raise unsupported("an environment that is not a struct")
            env = env_ty.a[0]
            lookup = name == "eval" and len(op.args) == 4
            bname = bridge_name(name == "eval", lookup, lang, env)
            e = self.borrow(op.args[1], ast)
            en = self.borrow(op.args[2], env_ty)
            if lookup:
                want = lookup_ty(Ty("Union", bridge.values_id()))
                l = self.borrow(op.args[3], want)
                return Code("support::%s(%s, %s, %s)" % (bname, e.t, en.t, l.t), POSTFIX,
                            exits=e.exits or en.exits or l.exits)
            return Code("support::%s(%s, %s)" % (bname, e.t, en.t), POSTFIX, exits=e.exits or en.exits)
        if name == "print":
            first = op.args[0]
            if first.kind != "Ref":
                raise unsupported("print without a language")
            lang = first.a[0][0]
            bridge = self.spec.bridge(lang)
            if bridge is False:
                raise unsupported("no language %s" % lang)
            if bridge is None:
                raise unsupported("the language %s is refused" % lang)
            ast = Ty("Union", bridge.ast_id())
            e = self.borrow(op.args[1], ast)
            return Code("std::string::ToString::to_string(%s)" % e.t, POSTFIX, exits=e.exits)
        if name == "fail":
            v = self.fail_value(op)
            return Code("return %s" % v, BLOCK, exits=True)
        if name in ("startsWith", "endsWith"):
            a, b = self.str_ref(op.args[0]), self.str_ref(op.args[1])
            method = "starts_with" if name == "startsWith" else "ends_with"
            return Code("%s.%s(%s)" % (a.recv(), method, b.t), POSTFIX, exits=a.exits or b.exits)
        if name == "length":
            ty = concretize(op.args[0].get_ty(), None)
            if unshared(ty).k in ("List", "Set"):
                c = self.raw(op.args[0], None)
                return Code("u64::try_from(%s.len()).unwrap_or(u64::MAX)" % c.recv(), POSTFIX, exits=c.exits)
            c = self.str_ref(op.args[0])
            return Code("u64::try_from(%s.chars().count()).unwrap_or(u64::MAX)" % c.recv(), POSTFIX, exits=c.exits)
        if name == "trim":
            c = self.str_ref(op.args[0])
            return Code("%s.trim().to_string()" % c.recv(), POSTFIX, exits=c.exits)
        if name == "chars":
            c = self.str_ref(op.args[0])
            return Code("%s.chars().map(String::from).collect::<Vec<_>>()" % c.recv(), POSTFIX, exits=c.exits)
        if name in ("snakeCase", "parseTime"):
            c = self.str_ref(op.args[0])
            helper = "snake_case" if name == "snakeCase" else "parse_time"
            self.helpers.add(helper)
            return Code("support::%s(%s)" % (helper, c.t), POSTFIX, exits=c.exits)
        if name in ("isAsciiLowercase", "isAsciiUppercase", "isAsciiAlphabetic", "isAsciiDigit",
                    "isAsciiAlphanumeric"):
            test = {"isAsciiLowercase": "is_ascii_lowercase", "isAsciiUppercase": "is_ascii_uppercase",
                    "isAsciiAlphabetic": "is_ascii_alphabetic",
                    "isAsciiDigit": "is_ascii_digit"}.get(name, "is_ascii_alphanumeric")
            c = self.str_ref(op.args[0])
            self.helpers.add("every_char")
            return Code("support::every_char(%s, char::%s)" % (c.t, test), POSTFIX, exits=c.exits)
        raise unsupported("the operation %s" % name)

    def lookup_key(self, e, k):
        et = concretize(e.get_ty(), k)
        if k.k == "Alias":
            id_, repr_ = k.a
            if repr_ == STR and is_constrained(self.spec, id_) and not same(et, k):
                v = self.value(e, STR)
                return Code("&%s(%s)" % (type_path(id_), v.t), PREFIX, exits=v.exits)
        return self.borrow(e, k)

    def str_ref(self, e):
        if e.kind == "Str":
            return Code(lit_str(e.a[0]), POSTFIX)
        ty = concretize(e.get_ty(), None)
        c = self.raw(e, None)
        r = c.recv()
        if ty.k == "Alias":
            t = "%s.0.as_str()" % r
        elif ty.k == "Str":
            t = "%s.as_str()" % r
        else:
            raise unsupported("a string operation on %s, which is not a string" % ty.text())
        return Code(t, POSTFIX, exits=c.exits)

    def slice(self, e, list_ty, of):
        if e.kind == "List":
            out = []
            exits = False
            for item in e.a[0]:
                v = self.value(item, of)
                exits = exits or v.exits
                out.append(v.t)
            return Code("&[%s]" % ", ".join(out), PREFIX, exits=exits)
        return self.borrow(e, list_ty)

    def get(self, op):
        ct = concretize(op.args[0].get_ty(), None)
        c = self.raw(op.args[0], None)
        r = c.recv()
        if ct.k == "Map":
            k = ct.a[0]
            if op.args[1].kind == "Str" and k == STR:
                key = Code(lit_str(op.args[1].a[0]), POSTFIX)
            else:
                key = self.lookup_key(op.args[1], k)
            return Code("%s.get(%s)" % (r, key.t), POSTFIX, form=OPT_REF, exits=c.exits or key.exits)
        if ct.k == "List":
            of = ct.a[0]
            v = const_int(op.args[1])
            if v is not None:
                if v < 0:
                    return Code("None", POSTFIX)
                return Code("%s.get(%s)" % (r, _usize(v)), POSTFIX, form=OPT_REF, exits=c.exits)
            opd = self.int_operand(op.args[1])
            if opd.code is None:
                raise unsupported("the index of get")
            i = opd.code
            copy = "copied" if is_copy(of) else "cloned"
            return Code("match usize::try_from(%s) { Ok(index_) => %s.get(index_).%s(), Err(_) => None, }"
                        % (i.t, r, copy), BLOCK, exits=c.exits or i.exits)
        if ct.k == "Set":
            of = ct.a[0]
            v = const_int(op.args[1])
            if v is not None:
                if v < 0:
                    return Code("None", POSTFIX)
                return Code("%s.iter().nth(%s)" % (r, _usize(v)), POSTFIX, form=OPT_REF, exits=c.exits)
            opd = self.int_operand(op.args[1])
            if opd.code is None:
                raise unsupported("the index of get")
            i = opd.code
            copy = "copied" if is_copy(of) else "cloned"
            return Code("match usize::try_from(%s) { Ok(index_) => %s.iter().nth(index_).%s(), Err(_) => None, }"
                        % (i.t, r, copy), BLOCK, exits=c.exits or i.exits)
        raise unsupported("get on %s" % ct.text())

    def binder_operation(self, op, eff):
        bname, src = op.binder
        it, of = self.iter_source(src)
        name = op.name
        used = S.uses(op.args[0], bname)
        if name == "fold":
            return self.fold(op, it, of, eff)
        if used:
            x = self.bind(bname, of, REF)
        else:
            x = "_"
        if name == "map":
            if eff.k != "List":
                raise unsupported("map that does not give a list")
            body_ty = eff.a[0]
        elif name == "sortBy":
            body_ty = concretize(op.args[0].get_ty(), None)
        else:
            body_ty = BOOL
        try:
            if name == "sortBy":
                body = self.sort_key(op.args[0], body_ty)
            else:
                body = self.value(op.args[0], body_ty)
        finally:
            if used:
                self.unbind(1)
        itt = it.t
        bt = body.t
        copy = "copied" if is_copy(of) else "cloned"
        if not used:
            own_x = ""
        elif is_copy(of):
            own_x = "*%s" % x
        else:
            own_x = "%s.clone()" % x
        fallible = body.exits
        if name == "map" and not fallible:
            code = "%s.map(|%s| %s).collect::<Vec<_>>()" % (itt, x, bt)
        elif name == "map":
            code = "{ let mut out_ = Vec::new(); for %s in %s { out_.push(%s); } out_ }" % (x, itt, bt)
        elif name == "filter" and not fallible:
            pat = "&%s" % x if used else "_"
            code = "%s.filter(|%s| %s).%s().collect::<Vec<_>>()" % (itt, pat, bt, copy)
        elif name == "filter":
            item = own_x if used else "item_.clone()"
            var = x if used else "item_"
            code = "{ let mut out_ = Vec::new(); for %s in %s { if %s { out_.push(%s); } } out_ }" % (
                var, itt, bt, item)
        elif name == "find" and not fallible:
            pat = "&%s" % x if used else "_"
            return Code("%s.find(|%s| %s)" % (itt, pat, bt), POSTFIX, form=OPT_REF, exits=it.exits)
        elif name == "find":
            item = own_x if used else "item_.clone()"
            var = x if used else "item_"
            code = "{ let mut found_ = None; for %s in %s { if %s { found_ = Some(%s); break; } } found_ }" % (
                var, itt, bt, item)
        elif name == "any" and not fallible:
            code = "%s.any(|%s| %s)" % (itt, x, bt)
        elif name == "all" and not fallible:
            code = "%s.all(|%s| %s)" % (itt, x, bt)
        elif name == "any":
            code = "{ let mut any_ = false; for %s in %s { if %s { any_ = true; break; } } any_ }" % (x, itt, bt)
        elif name == "all":
            neg = body.at(PREFIX)
            code = "{ let mut all_ = true; for %s in %s { if !%s { all_ = false; break; } } all_ }" % (x, itt, neg)
        elif name == "sortBy" and not fallible:
            self.helpers.add("sorted_by")
            code = "support::sorted_by(%s, |%s| %s)" % (itt, x, bt)
        elif name == "sortBy":
            self.helpers.add("sort_keyed")
            item = own_x if used else "item_.clone()"
            var = x if used else "item_"
            code = "{ let mut keyed_ = Vec::new(); for %s in %s { keyed_.push((%s, %s)); } support::sort_keyed(keyed_) }" % (
                var, itt, bt, item)
        else:
            raise unsupported("the operation %s" % name)
        prec = BLOCK if fallible else POSTFIX
        return Code(code, prec, exits=it.exits or fallible)

    def sort_key(self, e, ty):
        if ty == FLOAT:
            raise unsupported("sortBy with an f64 key: an f64 has no total order to sort by in Rust")
        if ty.k == "Enum":
            c = self.raw(e, None)
            return Code("%s.as_str()" % c.recv(), POSTFIX, exits=c.exits)
        if class_(ty) == C_NUM:
            return self.value(e, WIDE)
        if class_(ty) == C_STR:
            return self.value(e, STR)
        c = self.raw(e, None)
        return self.own(c, ty)

    def fold(self, op, it, of, eff):
        bname, _ = op.binder
        acc_name, init = op.acc
        if not eff.is_concrete():
            raise unsupported("the type of a fold (%s) cannot be told" % eff.text())
        init = self.value(init, eff)
        step = op.args[0]
        x_used = S.uses(step, bname) and bname != acc_name
        acc_used = S.uses(step, acc_name)
        bound = 0
        if acc_used:
            bound += 1
            acc = self.bind(acc_name, eff, PLACE)
        else:
            acc = "_"
        if x_used:
            bound += 1
            x = self.bind(bname, of, REF)
        else:
            x = "_"
        try:
            body = self.value(step, eff)
        finally:
            self.unbind(bound)
        itt, it_, bt = it.t, init.t, body.t
        if not body.exits:
            return Code("%s.fold(%s, |%s, %s| %s)" % (itt, it_, acc, x, bt), POSTFIX, exits=it.exits or init.exits)
        acc_var = acc if acc_used else "acc_"
        acc_ty = rust_ty(eff)
        return Code("{ let mut %s: %s = %s; for %s in %s { %s = %s; } %s }" % (
            acc_var, acc_ty, it_, x, itt, acc_var, bt, acc_var), BLOCK, exits=True)


def bridge_name(eval_, lookup, language, env):
    if eval_ and lookup:
        what = "eval_lookup"
    elif eval_:
        what = "eval"
    else:
        what = "check"
    return "%s_%s_%s" % (what, _snake_text(language), _snake_text(env))


def helper(name):
    """The `support` helpers: text as specc's `quote!` writes it."""
    return HELPERS.get(name, "")


HELPERS = {
    "concat": """/// The items of `a`, then those of `b`.
pub(super) fn concat<T: Clone>(a: &[T], b: &[T]) -> Vec<T> {
let mut out = a.to_vec();
out.extend_from_slice(b);
out
}""",
    "snake_case": """/// Exegra's snakeCase (the kernel's snake_case of a PascalCase name): every ASCII
/// capital becomes its lower case, after a `_` unless it is the first character.
pub(super) fn snake_case(name: &str) -> String {
let mut out = String::new();
for (i, c) in name.chars().enumerate() {
if c.is_ascii_uppercase() {
if i > 0 {
out.push('_');
}
out.push(c.to_ascii_lowercase());
} else {
out.push(c);
}
}
out
}""",
    "every_char": """/// Whether a string has a character and every one passes the test (Exegra's
/// isAscii* operations).
pub(super) fn every_char(s: &str, test: fn(&char) -> bool) -> bool {
!s.is_empty() && s.chars().all(|c| test(&c))
}""",
    "parse_time": """/// Exegra's parseTime, which is substrate's parse_time: `YYYY-MM-DD` or
/// `YYYY-MM-DDTHH:MM[:SS]Z` (UTC) as milliseconds since the epoch. The date and time
/// split at the first `T`; the year is four bytes; each number is read as
/// `i64::from_str` reads it; month 1..=12, day 1..=31, hour 0..24, minute and
/// second 0..60. It computes in i128, so a time beyond the i64 milliseconds is
/// refused rather than wrapped.
pub(super) fn parse_time(text: &str) -> Result<i64, String> {
let bad = || format!("not a UTC timestamp: {text:?}");
let number = |s: &str| s.parse::<i64>().map(i128::from).map_err(|_| bad());
let (date, time) = match text.split_once('T') {
Some((date, time)) => (date, Some(time.strip_suffix('Z').ok_or_else(bad)?)),
None => (text, None),
};
let parts: Vec<&str> = date.split('-').collect();
if parts.len() != 3 || parts[0].len() != 4 {
return Err(bad());
}
let (year, month, day) = (number(parts[0])?, number(parts[1])?, number(parts[2])?);
if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
return Err(bad());
}
let y = if month <= 2 { year - 1 } else { year };
let era = if y >= 0 { y } else { y - 399 } / 400;
let yoe = y - era * 400;
let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
let mut seconds = (era * 146_097 + doe - 719_468) * 86_400;
if let Some(time) = time {
let parts: Vec<&str> = time.split(':').collect();
if !(2..=3).contains(&parts.len()) {
return Err(bad());
}
let (hour, minute) = (number(parts[0])?, number(parts[1])?);
let second = if parts.len() == 3 { number(parts[2])? } else { 0 };
if !(0..24).contains(&hour)
|| !(0..60).contains(&minute)
|| !(0..60).contains(&second)
{
return Err(bad());
}
seconds += hour * 3_600 + minute * 60 + second;
}
i64::try_from(seconds * 1_000).map_err(|_| bad())
}""",
    "count": """/// How many items `take` keeps: none for a count below one.
pub(super) fn count(n: i128) -> usize {
if n <= 0 {
0
} else {
usize::try_from(n).unwrap_or(usize::MAX)
}
}""",
    "sorted_by": """/// The items ordered by a key, stably.
pub(super) fn sorted_by<'a, T: Clone + 'a, K: Ord>(
items: impl Iterator<Item = &'a T>,
key: impl FnMut(&T) -> K,
) -> Vec<T> {
let mut out: Vec<T> = items.cloned().collect();
out.sort_by_key(key);
out
}""",
    "sort_keyed": """/// The items of `(key, item)` pairs ordered by their keys, stably.
pub(super) fn sort_keyed<K: Ord + Clone, T>(mut keyed: Vec<(K, T)>) -> Vec<T> {
keyed.sort_by_key(|pair| pair.0.clone());
keyed.into_iter().map(|(_, item)| item).collect()
}""",
}


ITEM_KEYWORDS = ("pub ", "impl ", "impl<", "fn ", "struct ", "enum ", "trait ", "const ", "static ",
                 "type ", "mod ", "use ")


def separate_items(text):
    """specc's `emit::separate_items`: one blank line before every item that is left directly after
    the previous line, at any nesting depth."""
    out = []
    previous = ""
    for line in text.splitlines():
        trimmed = line.lstrip()
        starts_item = (trimmed.startswith("///") or trimmed.startswith("#[")
                       or any(trimmed.startswith(k) for k in ITEM_KEYWORDS))
        prev = previous.lstrip()
        prev_continues = (prev == "" or prev.startswith("///") or prev.startswith("//!")
                          or prev.startswith("#[") or prev.startswith("#![")
                          or prev.endswith("{") or prev.endswith("(") or prev.endswith(","))
        same_indent = len(line) - len(trimmed) == len(previous) - len(prev)
        if starts_item and not prev_continues and same_indent:
            out.append("")
        out.append(line)
        previous = line
    return "\n".join(out) + "\n"
