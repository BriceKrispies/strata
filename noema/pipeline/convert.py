#!/usr/bin/env python3
"""Strata spec functions -> Noema language (.nl), v1.

Input: strata-spec-dump.json (functions/types/records/fixtures from spec-parts).
Output: strata-types.nl (module strata.types) + strata-fns.nl (module strata.fn)
        + refusal census (stdout + refuse.txt).
Every function that cannot be elaborated gets a named refusal; nothing is
approximated silently. Types: id/scalar -> newtype ADT over repr (constraints
pattern/maxLength are NOT enforced at construction in v1 - recorded limitation;
they ARE carried in the type's doc note for the Rust emitter - see emit_types);
timestamp/duration -> newtype over i64/u64; uuid repr -> newtype over str.
"""
import json, re, sys, collections, pathlib
sys.path.insert(0, r"C:\Users\owner\AppData\Local\Temp\opencode")
sys.path.insert(0, r"C:\dev\noema\out\strata-store\native\work\errors")
sys.path.insert(0, r"C:\dev\noema\out\strata-store\native\work\format")
sys.path.insert(0, r"C:\dev\noema\out\strata-store\native\work\language")
sys.modules.setdefault("convert", sys.modules["__main__"])
from strata_parse import parse

DUMP = r"C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-dump.json"
# Full merged spec, read only by emit_types for the wire-case walk (system
# generation case + contract/event roots, specc wire.rs). Types and functions
# still come from DUMP above, so function elaboration inputs are unchanged;
# when the full spec is absent the wire segment is omitted (see _wire_cases).
FULL = r"C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-full.json"
OUT = pathlib.Path(r"C:\dev\noema\out\strata-store\native")

class Refuse(Exception):
    pass

def _errors_op():
    import errors_op
    return errors_op

def _format_op():
    import format_op
    return format_op

def _language_op():
    import language_op
    return language_op

# ---------- names ----------
def pascal(s):
    parts = [p for p in s.split("-") if p]
    out = "".join(p[:1].upper() + p[1:] for p in parts)
    return out

def snake(s):
    return s.replace("-", "_")

def nl_str(s):
    out = []
    for ch in s:
        if ch == '"': out.append('\\"')
        elif ch == "\\": out.append("\\\\")
        elif ch == "\n": out.append("\\n")
        elif ch == "\r": out.append("\\r")
        elif ch == "\t": out.append("\\t")
        elif ord(ch) < 0x20: raise Refuse("string-control-char")
        else: out.append(ch)
    return '"' + "".join(out) + '"'

# ---------- strata types ----------
BUILTINS = {"string","bool","u8","u16","u32","u64","i32","i64","u128","i128","char","f64","f32","bytes","timestamp","duration","uuid","int","json"}
def parse_ty(s):
    if s is None: return ("unit",)
    s = str(s).strip()
    if s in BUILTINS: return ("b", s)
    if s == "unit": return ("unit",)
    m = re.match(r"^(list|set|option|shared|boxed)<(.*)>$", s, re.S)
    if m:
        if m.group(1) in ("shared", "boxed"):
            return parse_ty(m.group(2))  # transparent in a pure value semantics
        return (m.group(1), parse_ty(m.group(2)))
    m = re.match(r"^map<(.+)>$", s, re.S)
    if m:
        inner = m.group(1); parts, depth, cur = [], 0, ""
        for c in inner:
            if c == "<": depth += 1
            elif c == ">": depth -= 1
            if c == "," and depth == 0: parts.append(cur); cur = ""
            else: cur += c
        parts.append(cur)
        return ("map", parse_ty(parts[0]), parse_ty(parts[1]))
    return ("named", s)

NL_BUILTIN = {"string":"str","bool":"bool","u8":"u8","u16":"u16","u32":"u32","u64":"u64","i32":"i32","i64":"i64","u128":"u128","i128":"i128","char":"char","f64":"f64","f32":"f32","bytes":"bytes","int":"int"}
INT_WIDTHS = ["u8","u16","u32","u64","i8","i16","i32","i64","u128","i128"]
RANGES = {"u8":(0,2**8-1),"u16":(0,2**16-1),"u32":(0,2**32-1),"u64":(0,2**64-1),"i8":(-2**7,2**7-1),"i16":(-2**15,2**15-1),"i32":(-2**31,2**31-1),"i64":(-2**63,2**63-1),"u128":(0,2**128-1),"i128":(-2**127,2**127-1)}

d = json.load(open(DUMP, encoding="utf-8"))
TYPES = {t["id"]: t for t in d["types"]}
FNS = {f["id"]: f for f in d["functions"]}

def type_pascal(tid):
    return pascal(tid)

def nl_ty_name(tid):
    """object id of the Noema type for a strata named type (or pseudo builtin)."""
    if tid == "timestamp": return "strata.types.Timestamp"
    if tid == "duration": return "strata.types.DurationMs"
    if tid == "uuid": return "strata.types.Uuid"
    if tid == "json": return "strata.types.Json"
    return "strata.types." + type_pascal(tid)

def render_ty(ty):
    k = ty[0]
    if k == "b":
        b = ty[1]
        if b in NL_BUILTIN: return NL_BUILTIN[b]
        return f"adt({nl_ty_name(b)}, [])"
    if k == "unit": return "unit"
    if k == "list": return f"array({render_ty(ty[1])})"
    if k == "set": return f"set({render_ty(ty[1])})"
    if k == "option": return f"option({render_ty(ty[1])})"
    if k == "map": return f"map({render_ty(ty[1])}, {render_ty(ty[2])})"
    if k == "named": return f"adt({nl_ty_name(ty[1])}, [])"
    if k == "result": return f"adt(strata.types.Result, [{render_ty(ty[1])}, {render_ty(ty[2])}])"
    if k in ("shared", "boxed"): return render_ty(ty[1])  # transparent in a pure value semantics (specc: shared<T> is T to the body language)
    raise Refuse(f"render-{k}")

def variants_of(tid):
    """[(orig_name, pascal_ctor, [(snake_field, orig_field, ty, optional)])] for a named strata type."""
    if tid == "timestamp": return [("Timestamp", "Timestamp", [("v", "v", ("b","i64"), False)])]
    if tid == "duration": return [("DurationMs", "DurationMs", [("v", "v", ("b","u64"), False)])]
    if tid == "uuid": return [("Uuid", "Uuid", [("v", "v", ("b","string"), False)])]
    t = TYPES.get(tid)
    if t is None: raise Refuse(f"unknown-type-{tid}")
    kind = t.get("kind")
    if kind in ("id", "scalar"):
        reprty = ("b", t.get("repr") or "string")
        return [(type_pascal(tid), type_pascal(tid), [("v", "v", reprty, False)])]
    if kind == "enum":
        return [(v, pascal(v), []) for v in t.get("values") or []]
    if kind == "struct":
        fields = [(snake(f["name"]), f["name"], parse_ty(f["type"]), bool(f.get("optional"))) for f in t.get("fields") or []]
        return [(type_pascal(tid), type_pascal(tid), fields)]
    if kind == "union":
        out = []
        for v in t.get("variants") or []:
            fields = [(snake(f["name"]), f["name"], parse_ty(f["type"]), bool(f.get("optional"))) for f in v.get("fields") or []]
            out.append((v["name"], pascal(v["name"]), fields))
        return out
    raise Refuse(f"type-kind-{kind}")

def repr_of_named(tid):
    if tid == "timestamp": return ("b","i64")
    if tid == "duration": return ("b","u64")
    if tid == "uuid": return ("b","string")
    t = TYPES.get(tid)
    if t and t.get("kind") in ("id","scalar"):
        return parse_ty(t.get("repr") or "string")
    return None

def kind_of_named(tid):
    if tid in ("timestamp","duration","uuid"): return "id"
    t = TYPES.get(tid)
    return t.get("kind") if t else None

def base_class(ty):
    """('int',width|'int') | ('str',) | ('bool',) | ('float',w) | ('char',) | ('bytes',) | ('other',)"""
    if ty[0] == "b":
        b = ty[1]
        if b == "bool": return ("bool",)
        if b == "string": return ("str",)
        if b == "char": return ("char",)
        if b == "bytes": return ("bytes",)
        if b in ("f64","f32"): return ("float", b)
        if b == "int": return ("int","int")
        if b in INT_WIDTHS: return ("int", b)
        if b == "timestamp": return ("int","i64")
        if b == "duration": return ("int","u64")
        if b == "uuid": return ("str",)
        return ("other",)
    if ty[0] == "named":
        r = repr_of_named(ty[1])
        if r is not None: return base_class(r)
    return ("other",)

def ty_eq(a, b):
    return a == b

def _able_fixpoint(what):
    # greatest fixpoint: a named type is able iff every field type is able
    able = {tid: True for tid in TYPES}
    def ok(ty):
        if ty[0] == "b":
            return ty[1] != "bytes"
        if ty[0] == "unit": return True
        if ty[0] in ("list", "option", "set"): return ok(ty[1])
        if ty[0] == "map": return ok(ty[1]) and ok(ty[2])
        if ty[0] == "named": return able.get(ty[1], False)
        return False
    changed = True
    while changed:
        changed = False
        for tid, t in TYPES.items():
            if not able[tid]: continue
            for (_, _, fields) in variants_of(tid):
                for (_, _, fty, opt) in fields:
                    if not ok(fty):
                        able[tid] = False; changed = True; break
    return able

EQ_ABLE = _able_fixpoint("eq")
CMP_ABLE = _able_fixpoint("cmp")

def ty_able(ty, table):
    if ty[0] == "result": return ty_able(ty[1], table) and ty_able(ty[2], table)
    if ty[0] == "b": return ty[1] != "bytes"
    if ty[0] == "unit": return True
    if ty[0] in ("list", "option", "set"): return ty_able(ty[1], table)
    if ty[0] == "map": return ty_able(ty[1], table) and ty_able(ty[2], table)
    if ty[0] == "named": return table.get(ty[1], False)
    return False

# ---------- term helpers ----------
def prim(name, args):
    return f"prim({name}, [{', '.join(args)}])"

def app(f, *args):
    return f"app({f}, {', '.join(args)})"

def ref_typed(full_id, tyargs):
    if tyargs:
        return f"ref({full_id}, [{', '.join(tyargs)}])"
    return f"ref({full_id})"

def con_term(tid, ctor_pascal, args, tyargs_type=None):
    return f"con({nl_ty_name(tid)}, [{', '.join(tyargs_type or [])}], '{ctor_pascal}', [{', '.join(args)}])"

def con_option(elem_ty, val):
    if val is None:
        return f"con(std.Option, [{render_ty(elem_ty)}], 'None', [])"
    return f"con(std.Option, [{render_ty(elem_ty)}], 'Some', [{val}])"

def _markerish(reason):
    s = str(reason)
    return ("marker" in s or s.startswith("render-") or "eq-empty-list" in s
            or "field-on-?" in s or "empty-list-no-expected" in s
            or "empty-map-no-expected" in s or "no-expected" in s)

def has_marker(ty):
    if ty is None: return False
    if ty[0] == "?": return True
    if ty[0] in ("list", "set", "option", "shared", "boxed"): return has_marker(ty[1])
    if ty[0] == "map": return has_marker(ty[1]) or has_marker(ty[2])
    if ty[0] == "result": return has_marker(ty[1]) or has_marker(ty[2])
    return False

def shaped_marker(init_e, ctx):
    """Top marker pre-bound to the shape of a literal fold init ([]/null/{})."""
    top = ("?", ctx.fresh("M"))
    if init_e[0] == "list" and not init_e[1]:
        ctx.unif[top[1]] = ("list", ("?", ctx.fresh("E")))
    elif init_e[0] == "null":
        ctx.unif[top[1]] = ("option", ("?", ctx.fresh("E")))
    elif init_e[0] == "emptymap":
        ctx.unif[top[1]] = ("map", ("?", ctx.fresh("K")), ("?", ctx.fresh("V")))
    return top

def resolve_ty(ty, ctx):
    if ty is None: return None
    if ty[0] == "?":
        return ctx.unif.get(ty[1], ty) if ctx else ty
    if ty[0] in ("list", "set", "option"): return (ty[0], resolve_ty(ty[1], ctx))
    if ty[0] == "map": return ("map", resolve_ty(ty[1], ctx), resolve_ty(ty[2], ctx))
    if ty[0] in ("shared", "boxed"): return (ty[0], resolve_ty(ty[1], ctx))
    if ty[0] == "result": return ("result", resolve_ty(ty[1], ctx), resolve_ty(ty[2], ctx))
    return ty

class Ctx:
    def __init__(self, fn):
        self.fn = fn
        self.n = 0
        self.unif = {}
    def fresh(self, base="V"):
        self.n += 1
        b = pascal(base) if base else "V"
        if not b or not b[0].isupper(): b = "V" + b
        return f"{b}{self.n}"

def unwrap_term(term, ty, ctx):
    """If ty is a single-ctor wrapper over repr, case-unwrap; returns (inner_term_maker, repr_ty) or None."""
    if ty[0] == "b" and ty[1] in ("timestamp","duration","uuid"):
        r = repr_of_named(ty[1])
        v = ctx.fresh("Inner")
        return (lambda m: (f"case({m}, [[{v}] => {v}])", v), r, term)
    if ty[0] == "named" and repr_of_named(ty[1]) is not None:
        r = repr_of_named(ty[1])
        v = ctx.fresh("Inner")
        return (lambda m: (f"case({m}, [[{v}] => {v}])", v), r, term)
    return None

def is_wrapper_ty(ty):
    if ty[0] == "named": return repr_of_named(ty[1]) is not None
    return ty[0] == "b" and ty[1] in ("timestamp", "duration", "uuid")

def base_term_of(term, ty, ctx):
    u = unwrap_term(term, ty, ctx)
    return u[0](term)[0] if u else term

def convert(term, from_ty, to_ty, ctx):
    if ty_eq(from_ty, to_ty): return term
    if ctx is not None:
        from_ty = resolve_ty(from_ty, ctx); to_ty = resolve_ty(to_ty, ctx)
        if ty_eq(from_ty, to_ty): return term
        if from_ty[0] == "?":
            ctx.unif[from_ty[1]] = to_ty; return term
        if to_ty[0] == "?":
            ctx.unif[to_ty[1]] = from_ty; return term
    if from_ty[0] == "result" or to_ty[0] == "result":
        import errors_op as _EOP
        return _EOP.convert_to_result(sys.modules["convert"], term, from_ty, to_ty, ctx)
    ca, cb = base_class(from_ty), base_class(to_ty)
    if ca[0] == "int" and cb[0] == "int":
        ta = base_term_of(term, from_ty, ctx)
        A, B = ca[1], cb[1]
        if A == "int" and B != "int": ta = prim(f"iOfInt({B})", [ta])
        elif A != "int" and B == "int": ta = prim(f"iToInt({A})", [ta])
        elif A != B: ta = prim(f"iConv({A}, {B})", [ta])
        if is_wrapper_ty(to_ty):
            ta = con_term(to_ty[1], variants_of(to_ty[1])[0][1], [ta])
        return ta
    if to_ty[0] == "option" and from_ty[0] != "option":
        return con_option(to_ty[1], convert(term, from_ty, to_ty[1], ctx))
    # named/pseudo wrapper unwrap then wrap (via repr if both wrap same repr family)
    fu = unwrap_term(term, from_ty, ctx)
    tr = repr_of_named(to_ty[1]) if to_ty[0] in ("named",) or (to_ty[0]=="b" and to_ty[1] in ("timestamp","duration","uuid")) else None
    if fu is not None and to_ty[0] == "named" and tr is not None:
        inner, rty, _ = fu
        iterm, ivar = inner(term)
        # iterm is case(...) producing the repr value: use as is
        if ty_eq(rty, tr):
            return con_term(to_ty[1], variants_of(to_ty[1])[0][1], [iterm])
        raise Refuse(f"convert-{from_ty}->{to_ty}")
    if fu is not None:
        r = repr_of_named(to_ty[1]) if False else None
        # from wrapper to its repr builtin
        _, rty, _ = fu
        if ty_eq(rty, to_ty):
            iterm, _v = fu[0](term)
            return iterm
        raise Refuse(f"convert-{from_ty}->{to_ty}")
    if to_ty[0] == "named" and tr is not None:
        if ty_eq(from_ty, tr):
            return con_term(to_ty[1], variants_of(to_ty[1])[0][1], [term])
        raise Refuse(f"convert-{from_ty}->{to_ty}")
    if to_ty[0] == "b" and to_ty[1] in ("timestamp","duration","uuid"):
        r = repr_of_named(to_ty[1])
        if ty_eq(from_ty, r):
            return con_term(to_ty[1], variants_of(to_ty[1])[0][1], [term])
        raise Refuse(f"convert-{from_ty}->{to_ty}")
    if from_ty[0] == "set" and to_ty[0] == "list":
        arr = app(ref_typed("std.set.elements", [render_ty(from_ty[1])]), term)
        if ty_eq(from_ty[1], to_ty[1]): return arr
        xv = ctx.fresh("X")
        body = convert(xv, from_ty[1], to_ty[1], ctx)
        fn = f"fn(_, {xv}, {render_ty(from_ty[1])}, [], {render_ty(to_ty[1])}, {body})"
        return prim(f"arrMap({render_ty(from_ty[1])}, {render_ty(to_ty[1])})", [arr, fn])
    if from_ty[0] == "list" and to_ty[0] == "set":
        arr = term
        if not ty_eq(from_ty[1], to_ty[1]):
            xv = ctx.fresh("X")
            body = convert(xv, from_ty[1], to_ty[1], ctx)
            fn = f"fn(_, {xv}, {render_ty(from_ty[1])}, [], {render_ty(to_ty[1])}, {body})"
            arr = prim(f"arrMap({render_ty(from_ty[1])}, {render_ty(to_ty[1])})", [term, fn])
        return app(app(ref_typed("std.set.of_array", [render_ty(to_ty[1])]), cmp_term_for(to_ty[1])), arr)
    if from_ty[0] == "map" and to_ty[0] == "map" and not ty_eq(from_ty, to_ty):
        # fold-insert over entries (avoids Tuple2 recon with a changed element
        # type, which the Rust emitter lowers to an invalid struct update)
        tup_from = f"adt(std.Tuple2, [{render_ty(from_ty[1])}, {render_ty(from_ty[2])}])"
        map_to = render_ty(to_ty)
        entries = app(ref_typed("std.map.entries", [render_ty(from_ty[1]), render_ty(from_ty[2])]), term)
        acc = ctx.fresh("Acc"); xv = ctx.fresh("Tup"); av = ctx.fresh("K"); bv = ctx.fresh("V")
        ins = app(app(app(ref_typed("std.map.insert", [render_ty(to_ty[1]), render_ty(to_ty[2])]),
                          cmp_term_for(to_ty[1]), acc),
                      convert(av, from_ty[1], to_ty[1], ctx)),
                  convert(bv, from_ty[2], to_ty[2], ctx))
        fn = (f"fn(_, {acc}, {map_to}, [], arrow({tup_from}, [], {map_to}), "
              f"fn(_, {xv}, {tup_from}, [], {map_to}, case({xv}, [[{av}, {bv}] => {ins}])))")
        init = ref_typed("std.map.empty", [render_ty(to_ty[1]), render_ty(to_ty[2])])
        return prim(f"arrFold({tup_from}, {map_to})", [entries, init, fn])
    if from_ty[0] == "list" and to_ty[0] == "list" and not ty_eq(from_ty[1], to_ty[1]):
        xv = ctx.fresh("X")
        body = convert(xv, from_ty[1], to_ty[1], ctx)
        fn = f"fn(_, {xv}, {render_ty(from_ty[1])}, [], {render_ty(to_ty[1])}, {body})"
        return prim(f"arrMap({render_ty(from_ty[1])}, {render_ty(to_ty[1])})", [term, fn])
    if from_ty[0] == "option" and to_ty[0] == "option":
        xv = ctx.fresh("X")
        body = convert(xv, from_ty[1], to_ty[1], ctx)
        return f"case({term}, [[ ] => {con_option(to_ty[1], None)}, [{xv}] => {con_option(to_ty[1], body)}])"
    raise Refuse(f"convert-{from_ty}->{to_ty}")

def wrap_result(term, inner_ty, expected, ctx):
    return convert(term, inner_ty, expected, ctx) if expected is not None else term

def join_ty(a, b, ctx=None):
    if a is None: return b
    if b is None: return a
    if ctx is not None:
        a = resolve_ty(a, ctx); b = resolve_ty(b, ctx)
        if a is not None and a[0] == "?": ctx.unif[a[1]] = b; return b
        if b is not None and b[0] == "?": ctx.unif[b[1]] = a; return a
    if ty_eq(a, b): return a
    # alias vs repr joins to the alias when repr matches
    for x, y in ((a, b), (b, a)):
        r = repr_of_named(x[1]) if x[0] == "named" else (repr_of_named(x[1]) if x[0]=="b" and x[1] in ("timestamp","duration","uuid") else None)
        if r is not None and ty_eq(r, y): return x
    if a[0] == "result" and b[0] == "result" and a[2] == b[2]:
        j = join_ty(a[1], b[1], ctx)
        return ("result", j, a[2]) if j else None
    if a[0] == "list" and b[0] == "list":
        j = join_ty(a[1], b[1], ctx)
        return ("list", j) if j else None
    if {a[0], b[0]} == {"list", "set"}:
        ea = a[1]; eb = b[1]
        j = join_ty(ea, eb, ctx)
        return ("list", j) if j else ("list", ea if ea == eb else ea)
    if a[0] == "option" and b[0] == "option":
        j = join_ty(a[1], b[1], ctx)
        return ("option", j) if j else None
    if a[0] == "int" or True:
        ca, cb = base_class(a), base_class(b)
        if ca == cb and ca[0] == "int": return a
    return None

def cmp_term_for(ty):
    if not ty_able(ty, CMP_ABLE): raise Refuse("cmp-not-derivable")
    return f"cmp({render_ty(ty)})"

def eq_term(a, b, ty):
    return app(f"eq({render_ty(ty)})", a, b)

def int_of(term, ty, ctx):
    """convert an integer-typed term to unbounded int (for indices)."""
    if ty == ("b","int"): return term
    cls = base_class(ty)
    if cls[0] != "int": raise Refuse("index-not-int")
    w = cls[1]
    u = unwrap_term(term, ty, ctx)
    if u is not None:
        term = u[0](term)[0]
    if w == "u64": return prim("u64ToInt", [term])
    return prim(f"iToInt({w})", [term])

# ---------- elaborator ----------
class Elab:
    def __init__(self, fn):
        self.fn = fn
        self.ctx = Ctx(fn)

    def fresh(self, base="V"):
        return self.ctx.fresh(base)

    def elab(self, e, expected, env):
        term, ty = self.elab_inner(e, expected, env)
        if expected is not None and not ty_eq(resolve_ty(ty, self.ctx), resolve_ty(expected, self.ctx)):
            term = convert(term, ty, expected, self.ctx)
            ty = expected
        return (term, ty)

    def elab_inner(self, e, expected, env):
        k = e[0]
        m = getattr(self, "e_"+k.replace("-", "_"), None)
        if m is None: raise Refuse(f"construct-{k}")
        return m(e, expected, env)

    # literals
    def e_num(self, e, expected, env):
        s = e[1]
        if expected is None:
            if "." in s: return (f"lit(f64({s}))", ("b","f64"))
            return (f"lit(int({s}))", ("b","int"))
        if "." in s:
            if base_class(expected) == ("float","f64") or expected == ("b","f64"):
                import struct
                bits = struct.unpack(">Q", struct.pack(">d", float(s)))[0]
                return (f"lit(f64({bits}))", ("b","f64"))
            raise Refuse("frac-literal-nonfloat")
        n = int(s)
        cls = base_class(expected)
        if cls[0] == "int":
            w = cls[1]
            if w != "int":
                lo, hi = RANGES[w]
                if not (lo <= n <= hi): raise Refuse("literal-range")
            if n < 0 and w != "int":
                # Tier1 frontend refuses negative literals for signed widths; go via unbounded int
                term = f"prim(iOfInt({w}), [lit(int({n}))])"
                return (wrap_result(term, ("b", w), expected, self.ctx), expected)
            term = f"lit({w}({n}))"
            return (wrap_result(term, ("b", w) if w != "int" else ("b","int"), expected, self.ctx), expected)
        raise Refuse("num-nonint-expected")

    def e_str(self, e, expected, env):
        s = e[1]
        if expected is None:
            return (f"lit(str({nl_str(s)}))", ("b","string"))
        if expected == ("b","string"):
            return (f"lit(str({nl_str(s)}))", expected)
        if expected[0] == "named" and repr_of_named(expected[1]) == ("b","string"):
            t = TYPES.get(expected[1], {})
            cons = t.get("constraints") or {}
            if "maxLength" in cons and len(s.encode("utf-8")) > cons["maxLength"]:
                raise Refuse("literal-violates-id-constraint")
            if "pattern" in cons and not re.search(cons["pattern"], s):
                raise Refuse("literal-violates-id-constraint")
            ctor = variants_of(expected[1])[0][1]
            return (con_term(expected[1], ctor, [f"lit(str({nl_str(s)}))"]), expected)
        if expected == ("b","uuid"):
            return (con_term("uuid", "Uuid", [f"lit(str({nl_str(s)}))"]), expected)
        raise Refuse("str-nonstring-expected")

    def e_bool(self, e, expected, env):
        if expected is None or expected == ("b","bool"):
            return (f"lit(bool({'true' if e[1] else 'false'}))", ("b","bool"))
        raise Refuse("bool-nonbool-expected")

    def e_null(self, e, expected, env):
        if expected is not None and expected[0] == "option":
            return (con_option(expected[1], None), expected)
        raise Refuse("null-nonoption-expected")

    def e_unit(self, e, expected, env):
        if expected == ("unit",):
            return ("lit(unit())", ("unit",))
        raise Refuse("unit-nonunit-expected")

    def e_emptymap(self, e, expected, env):
        if expected is not None and expected[0] == "map":
            return (ref_typed("std.map.empty", [render_ty(expected[1]), render_ty(expected[2])]), expected)
        raise Refuse("empty-map-no-expected")

    # helpers
    def field_access(self, term, ty, fname):
        if ty[0] != "named": raise Refuse(f"field-on-{ty[0]}")
        vs = variants_of(ty[1])
        if len(vs) != 1: raise Refuse("field-on-union")
        _, _, fields = vs[0]
        idx = None
        for i, (sn, orig, fty, opt) in enumerate(fields):
            if orig == fname or sn == snake(fname):
                idx = i; fty_found = eff_ty(fty, opt); break
        if idx is None: raise Refuse(f"no-field-{fname}")
        binders = []
        for j in range(len(fields)):
            binders.append(self.fresh("F") if j != idx else self.fresh("Field"))
        want = binders[idx]
        alts = "[" + ", ".join(binders) + f"] => {want}"
        return (f"case({term}, [{alts}])", fty_found)

    def variant_con(self, ty, v_pascal, fields_ty, args):
        # args: list of (term, ty) in decl order (already converted)
        tid = ty[1] if ty[0] == "named" else ty[1]
        return con_term(tid, v_pascal, [a for a, _ in args])

    def resolve_variant(self, ty, name):
        """name (kebab or Pascal) -> (pascal, fields) for expected ty, or None."""
        if ty is None: return None
        if ty[0] == "option":
            if name in ("Some", "some"): return ("Some", [("v","v",ty[1],False)])
            if name in ("None", "none"): return ("None", [])
            return None
        if ty[0] == "named":
            for (orig, pasc, fields) in variants_of(ty[1]):
                if name == orig or name == pasc or pascal(name) == pasc:
                    return (pasc, fields)
        return None

    def e_ref(self, e, expected, env):
        path = e[1]
        head = path[0]
        if head in env:
            var, ty = env[head]
            term = var
            for seg in path[1:]:
                term, ty = self.field_access(term, ty, seg)
            if expected is not None:
                term = convert(term, ty, expected, self.ctx); ty = expected
            return (term, ty)
        # type-qualified variant: [type-id, variant]
        if len(path) >= 2 and (path[0] in TYPES or path[0] in ("timestamp","duration","uuid")):
            ty = ("named", path[0]) if path[0] in TYPES else ("b", path[0])
            r = self.resolve_variant(ty if ty[0]=="named" else ("named", path[0]) if path[0] in TYPES else ty, path[1])
            if r is None and ty[0] == "b":
                r = self.resolve_variant(("named", path[0]), path[1])
            if r is not None:
                pasc, fields = r
                if len(path) > 2: raise Refuse("ref-path-deep")
                if fields: raise Refuse("ref-variant-needs-args")
                term = con_term(path[0], pasc, [])
                if expected is not None:
                    term = convert(term, ty, expected, self.ctx); ty = expected
                return (term, ty)
        # expected-driven unit variant / None
        r = self.resolve_variant(expected, head) if expected is not None and len(path) == 1 else None
        if r is not None:
            pasc, fields = r
            if fields: raise Refuse("ref-variant-needs-args")
            if expected[0] == "option":
                return (con_option(expected[1], None), expected)
            term = con_term(expected[1], pasc, [])
            return (term, expected)
        if head in ("Some", "None", "Ok", "Err"):
            raise Refuse(f"bare-{head}")
        raise Refuse(f"unresolved-ref-{'.'.join(path)}")

    def e_field(self, e, expected, env):
        term, ty = self.elab(e[1], None, env)
        term2, ty2 = self.field_access(term, ty, e[2])
        if expected is not None:
            term2 = convert(term2, ty2, expected, self.ctx); ty2 = expected
        return (term2, ty2)

    def arith_prim(self, op, cls):
        # cls: base_class of operands (already unwrapped to repr builtin)
        if cls[0] == "int":
            w = cls[1]
            if w == "int":
                return {"+":"intAdd","-":"intSub","*":"intMul","/":"intDiv","%":"intMod"}[op]
            return {"+" : f"iBin(addChecked, {w})", "-": f"iBin(subChecked, {w})", "*": f"iBin(mulChecked, {w})", "/": f"iBin(div, {w})", "%": f"iBin(rem, {w})"}[op]
        if cls[0] == "float":
            w = cls[1]
            if op == "%": raise Refuse("float-rem")
            opname = {"+" : "add", "-": "sub", "*": "mul", "/": "div"}[op]
            return f"fBin({opname}, {w})"
        if cls[0] == "str" and op == "+":
            return "strAppend"
        raise Refuse(f"arith-{cls[0]}-{op}")

    def e_un(self, e, expected, env):
        op, a = e[1], e[2]
        if op == "!":
            t1, ty1 = self.elab(a, ("b","bool"), env)
            return (prim("boolNot", [t1]), ("b","bool"))
        # unary minus
        t1, ty1 = self.elab(a, expected, env)
        cls = base_class(ty1)
        u = unwrap_term(t1, ty1, self.ctx)
        base_term = u[0](t1)[0] if u else t1
        if cls[0] == "int":
            w = cls[1]
            p = "intNeg" if w == "int" else f"iUn(neg, {w})"
            term = prim(p, [base_term])
            return (wrap_result(term, ("b", w) if w!="int" else ("b","int"), ty1, self.ctx), ty1)
        if cls[0] == "float":
            return (prim(f"fUn(neg, {cls[1]})", [base_term]), ty1)
        raise Refuse("neg-nonnum")

    def cmp_prim(self, op, cls):
        # returns prim name for a<b form, or a maker for derived ops
        if cls[0] == "int":
            w = cls[1]
            if w == "int": return {"lt":"intLt","le":"intLe","eq":"intEq"}.get(op)
            return f"iCmp({op}, {w})"
        if cls[0] == "str":
            return {"lt":"strLt"}.get("lt") if op == "lt" else None
        if cls[0] == "char":
            return f"charCmp({op})"
        if cls[0] == "float":
            return f"fCmp({op}, {cls[1]})"
        return None

    def compare(self, op, lt_term, le_term, a, b):
        # a < b, a <= b etc given lt/le makers (functions of (x,y))
        if op == "<": return lt_term(a, b)
        if op == "<=": return le_term(a, b)
        if op == ">": return lt_term(b, a)
        if op == ">=": return le_term(b, a)

    def e_bin(self, e, expected, env):
        op, a, b = e[1], e[2], e[3]
        if op == "&&":
            ta, _ = self.elab(a, ("b","bool"), env)
            tb, _ = self.elab(b, ("b","bool"), env)
            return (f"( {ta} -> {tb} ; lit(bool(false)) )", ("b","bool"))
        if op == "||":
            ta, _ = self.elab(a, ("b","bool"), env)
            tb, _ = self.elab(b, ("b","bool"), env)
            return (f"( {ta} -> lit(bool(true)) ; {tb} )", ("b","bool"))
        if op == "=>":
            ta, _ = self.elab(a, ("b","bool"), env)
            tb, _ = self.elab(b, ("b","bool"), env)
            return (f"( {ta} -> {tb} ; lit(bool(true)) )", ("b","bool"))
        if op in ("==", "!="):
            return self.e_eq(op, a, b, env)
        if op in ("<", "<=", ">", ">="):
            return self.e_ord(op, a, b, env)
        # arithmetic / string concat
        ta, tya, tb, tyb = self.elab_pair(a, b, env)
        cla, clb = base_class(tya), base_class(tyb)
        if cla[0] == "str" and clb[0] == "str" and op == "+":
            return (prim("strAppend", [ta, tb]), ("b","string"))
        if cla != clb: raise Refuse(f"arith-class-mismatch-{cla}-{clb}")
        if cla[0] == "int" and cla[1] in ("i64","u64") and (tya == ("b","timestamp") or tyb == ("b","timestamp")) and op in ("/","%"):
            raise Refuse("timestamp-div")
        if cla[0] == "int" and cla[1] == "u64" and (tya == ("b","duration") or tyb == ("b","duration")) and op in ("/","%"):
            raise Refuse("duration-div")
        if cla[0] == "int":
            # unwrap wrappers to repr builtin
            ua = unwrap_term(ta, tya, self.ctx); ta2 = ua[0](ta)[0] if ua else ta
            ub = unwrap_term(tb, tyb, self.ctx); tb2 = ub[0](tb)[0] if ub else tb
            p = self.arith_prim(op, cla)
            term = prim(p, [ta2, tb2])
            rty = ("b", cla[1])
            # result type: expected if given else join
            want = expected if expected is not None else join_ty(tya, tyb, self.ctx)
            if want is None: want = rty
            return (wrap_result(term, rty, want, self.ctx), want)
        if cla[0] == "float":
            p = self.arith_prim(op, cla)
            return (prim(p, [ta, tb]), ("b", cla[1]))
        raise Refuse(f"arith-{cla[0]}")

    def e_eq(self, op, a, b, env):
        # empty-list comparisons: x == []  ->  arrLen(x) == 0 (specc is_empty)
        for x, y in ((a, b), (b, a)):
            if x[0] == "list" and not x[1]:
                ty_term, ty = self.elab(y, None, env)
                ty = resolve_ty(ty, self.ctx)
                if ty[0] == "list":
                    n = prim(f"arrLen({render_ty(ty[1])})", [ty_term])
                elif ty[0] == "set":
                    n = app(ref_typed("std.set.size", [render_ty(ty[1])]), ty_term)
                else:
                    raise Refuse("eq-empty-list-nonlist")
                term = prim("intEq", [n, "lit(int(0))"])
                if op == "!=": term = prim("boolNot", [term])
                return (term, ("b","bool"))
        # null comparisons
        for x, y in ((a, b), (b, a)):
            if x[0] == "null":
                ty_term, ty = self.elab(y, None, env)
                ty = resolve_ty(ty, self.ctx) if ty is not None else None
                if ty is not None and ty[0] == "?":
                    shaped = ("option", ("?", self.fresh("E")))
                    self.ctx.unif[ty[1]] = shaped
                    ty = shaped
                if ty is not None and ty[0] == "option":
                    v = self.fresh("V")
                    isnone = f"case({ty_term}, [[ ] => lit(bool(true)), [{v}] => lit(bool(false))])"
                    return ((prim("boolNot", [isnone]) if op == "!=" else isnone), ("b","bool"))
                raise Refuse("eq-null-nonoption")
        ta, tya, tb, tyb = self.elab_pair(a, b, env)
        ty = join_ty(tya, tyb, self.ctx) or tya
        if not ty_able(ty, EQ_ABLE): raise Refuse("eq-not-derivable")
        ta = convert(ta, tya, ty, self.ctx); tb = convert(tb, tyb, ty, self.ctx)
        term = eq_term(ta, tb, ty)
        if op == "!=": term = prim("boolNot", [term])
        return (term, ("b","bool"))

    def elab_pair(self, a, b, env):
        try:
            ta, tya = self.elab(a, None, env)
            tb, tyb = self.elab(b, tya, env)
            return ta, tya, tb, tyb
        except Refuse:
            tb, tyb = self.elab(b, None, env)
            ta, tya = self.elab(a, tyb, env)
            return ta, tya, tb, tyb

    def cmp_le_terms(self, ty, a, b):
        """Term for a <= b over scalar/enum keys (a, b already elaborated at ty)."""
        cls = base_class(ty)
        if cls[0] in ("int", "str", "char", "float"):
            ua = unwrap_term(a, ty, self.ctx); ta = ua[0](a)[0] if ua else a
            ub = unwrap_term(b, ty, self.ctx); tb = ub[0](b)[0] if ub else b
            p = self.cmp_prim("le", cls)
            if p is not None: return prim(p, [ta, tb])
            if cls[0] == "int" and cls[1] == "u64": return prim("boolNot", [prim("u64Lt", [tb, ta])])
            if cls[0] == "str": return prim("boolNot", [prim("strLt", [tb, ta])])
            raise Refuse(f"ord-{cls[0]}")
        # enum/named via cmp dict + ordering case (Lt | Eq | Gt)
        ord_term = app(app(cmp_term_for(ty), a), b)
        return f"case({ord_term}, [[ ] => lit(bool(true)), [ ] => lit(bool(true)), [ ] => lit(bool(false))])"

    def e_ord(self, op, a, b, env):
        ta, tya, tb, tyb = self.elab_pair(a, b, env)
        ty = join_ty(tya, tyb, self.ctx) or tya
        ta = convert(ta, tya, ty, self.ctx); tb = convert(tb, tyb, ty, self.ctx)
        cls = base_class(ty)
        ua = unwrap_term(ta, ty, self.ctx); ta2 = ua[0](ta)[0] if ua else ta
        ub = unwrap_term(tb, ty, self.ctx); tb2 = ub[0](tb)[0] if ub else tb
        ltname = {"<":"lt","<=":"le"} 
        def lt(x, y):
            p = self.cmp_prim("lt", cls)
            if p is None: raise Refuse(f"ord-{cls[0]}")
            return prim(p, [x, y])
        def le(x, y):
            p = self.cmp_prim("le", cls)
            if p is not None: return prim(p, [x, y])
            if cls[0] == "int" and cls[1] == "u64": return prim("boolNot", [prim("u64Lt", [y, x])])
            if cls[0] == "str": return prim("boolNot", [prim("strLt", [y, x])])
            raise Refuse(f"ord-{cls[0]}")
        if op == "<": term = lt(ta2, tb2)
        elif op == "<=": term = le(ta2, tb2)
        elif op == ">": term = lt(tb2, ta2)
        else: term = le(tb2, ta2)
        return (term, ("b","bool"))

    def e_if(self, e, expected, env):
        try:
            tc, _ = self.elab(e[1], ("b","bool"), env)
        except Refuse as cspo:
            s = str(cspo)
            if "marker" not in s and not s.startswith("render-") and "eq-empty-list" not in s and "field-on-?" not in s:
                raise
            ta, tya = self.elab(e[2], expected, env)
            tb, tyb = self.elab(e[3], expected if expected is not None else tya, env)
            tc, _ = self.elab(e[1], ("b","bool"), env)
            ty = join_ty(tya, tyb, self.ctx) or expected
            if ty is None: raise Refuse("if-no-join")
            ta = convert(ta, tya, ty, self.ctx); tb = convert(tb, tyb, ty, self.ctx)
            return (f"( {tc} -> {ta} ; {tb} )", ty)
        try:
            ta, tya = self.elab(e[2], expected, env)
            tb, tyb = self.elab(e[3], expected if expected is not None else tya, env)
        except Refuse as first:
            if expected is not None: raise
            try:
                tb, tyb = self.elab(e[3], None, env)
                ta, tya = self.elab(e[2], tyb, env)
            except Refuse:
                raise first
        ty = join_ty(tya, tyb, self.ctx) or expected
        if ty is None: raise Refuse("if-no-join")
        ta = convert(ta, tya, ty, self.ctx); tb = convert(tb, tyb, ty, self.ctx)
        return (f"( {tc} -> {ta} ; {tb} )", ty)

    def e_let(self, e, expected, env):
        _, name, val, body = e
        var = self.fresh(name)
        try:
            tv, tyv = self.elab(val, None, env)
            env2 = dict(env); env2[name] = (var, tyv)
            tb, tyb = self.elab(body, expected, env2)
            return (f"({var} is {tv}, {tb})", tyb)
        except Refuse as first:
            marker = ("?", self.fresh("M"))
            env2 = dict(env); env2[name] = (var, marker)
            try:
                tb, tyb = self.elab(body, expected, env2)
            except Refuse as body_err:
                bound = resolve_ty(marker, self.ctx)
                if bound[0] == "?": raise body_err
                env2[name] = (var, bound)
                tb, tyb = self.elab(body, expected, env2)
            tyv = resolve_ty(marker, self.ctx)
            if has_marker(tyv): raise first
            tv, tyv2 = self.elab(val, tyv, env)
            tv = convert(tv, tyv2, tyv, self.ctx)
            return (f"({var} is {tv}, {tb})", tyb)

    def e_list(self, e, expected, env):
        items = e[1]
        if expected is not None and expected[0] == "set":
            elem_ty = expected[1]
            terms = []
            for it in items:
                tt, ty = self.elab(it, elem_ty, env)
                terms.append(convert(tt, ty, elem_ty, self.ctx))
            term = prim(f"arrEmpty({render_ty(elem_ty)})", [])
            for tt in terms:
                term = prim(f"arrPush({render_ty(elem_ty)})", [term, tt])
            term = app(app(ref_typed("std.set.of_array", [render_ty(elem_ty)]), cmp_term_for(elem_ty)), term)
            return (term, expected)
        if expected is not None and expected[0] == "option":
            raise Refuse("list-for-option")
        elem_ty = expected[1] if (expected is not None and expected[0] == "list") else None
        terms = []
        for it in items:
            tt, ty = self.elab(it, elem_ty, env)
            if elem_ty is None: elem_ty = ty
            tt = convert(tt, ty, elem_ty, self.ctx)
            terms.append(tt)
        if elem_ty is None: raise Refuse("empty-list-no-expected")
        term = prim(f"arrEmpty({render_ty(elem_ty)})", [])
        for tt in terms:
            term = prim(f"arrPush({render_ty(elem_ty)})", [term, tt])
        return (term, ("list", elem_ty))

    def e_ctor(self, e, expected, env):
        path, fields = e[1], e[2]
        if len(path) == 1:
            tid = path[0]
            if tid not in TYPES: raise Refuse(f"ctor-unknown-type-{tid}")
            ty = ("named", tid)
            vs = variants_of(tid)
            if len(vs) != 1: raise Refuse("ctor-needs-variant")
            ctor_p, decl = vs[0][1], vs[0][2]
        elif len(path) == 2:
            tid = path[0]
            if tid not in TYPES: raise Refuse(f"ctor-unknown-type-{tid}")
            ty = ("named", tid)
            r = self.resolve_variant(ty, path[1])
            if r is None: raise Refuse(f"ctor-unknown-variant-{path[1]}")
            ctor_p, decl = r
        else:
            raise Refuse("ctor-path-deep")
        fmap = {orig: (fty, opt) for (sn, orig, fty, opt) in decl}
        fmap_snake = {sn: (orig, fty, opt) for (sn, orig, fty, opt) in decl}
        given = {}
        for (fname, fexpr) in fields:
            if fname in fmap: key, (fty, opt) = fname, fmap[fname]
            elif fname in fmap_snake: key, (fty, opt) = fmap_snake[fname][0], (fmap_snake[fname][1], fmap_snake[fname][2]); key = fmap_snake[fname][0]
            else: raise Refuse(f"ctor-unknown-field-{fname}")
            ety = eff_ty(fty, opt)
            if ety[0] == "option":
                if fexpr[0] == "null":
                    tt = con_option(ety[1], None)
                else:
                    try:
                        tt, tyv = self.elab(fexpr, ety, env)
                        tt = convert(tt, tyv, ety, self.ctx)
                    except Refuse:
                        tt, tyv = self.elab(fexpr, ety[1], env)
                        tt = con_option(ety[1], convert(tt, tyv, ety[1], self.ctx))
            else:
                tt, tyv = self.elab(fexpr, ety, env)
                tt = convert(tt, tyv, ety, self.ctx)
            given[key] = tt
        args = []
        for (sn, orig, fty, opt) in decl:
            if orig in given: args.append(given[orig])
            elif eff_ty(fty, opt)[0] == "option": args.append(con_option(eff_ty(fty, opt)[1], None))
            else: raise Refuse(f"ctor-missing-field-{orig}")
        term = con_term(tid, ctor_p, args)
        if expected is not None:
            term = convert(term, ty, expected, self.ctx); ty = expected
        return (term, ty)

    def e_newtype(self, e, expected, env):
        path, arg = e[1], e[2]
        if len(path) == 2:
            tid, var = path
            if tid not in TYPES: raise Refuse(f"newtype-unknown-{tid}")
            ty = ("named", tid)
            r = self.resolve_variant(ty, var)
            if r is None: raise Refuse("newtype-unknown-variant")
            ctor_p, decl = r
            if len(decl) != 1: raise Refuse("newtype-arity")
            fty = eff_ty(decl[0][2], decl[0][3])
            tt, tyv = self.elab(arg, fty, env)
            tt = convert(tt, tyv, fty, self.ctx)
            term = con_term(tid, ctor_p, [tt])
            if expected is not None:
                term = convert(term, ty, expected, self.ctx); ty = expected
            return (term, ty)
        if len(path) == 1:
            tid = path[0]
            if tid in TYPES:
                ty = ("named", tid)
                vs = variants_of(tid)
                if len(vs) == 1 and len(vs[0][2]) == 1:
                    fty = vs[0][2][0][2]
                    tt, tyv = self.elab(arg, fty, env)
                    tt = convert(tt, tyv, fty, self.ctx)
                    term = con_term(tid, vs[0][1], [tt])
                    if expected is not None:
                        term = convert(term, ty, expected, self.ctx); ty = expected
                    return (term, ty)
            raise Refuse("newtype-single")
        raise Refuse("newtype-path")

    def e_call(self, e, expected, env):
        name, args = e[1], e[2]
        f = FNS.get(name)
        if f is None: raise Refuse(f"call-unknown-{name}")
        params = f.get("params") or []
        if len(args) != len(params): raise Refuse(f"call-arity-{name}")
        terms = []
        for arg, p in zip(args, params):
            pty = parse_ty(p["type"])
            tt, tyv = self.elab(arg, pty, env)
            terms.append(convert(tt, tyv, pty, self.ctx))
        rty = _errors_op().native_return_ty(f)
        term = app(ref_typed(f"strata.fn.{snake(name)}", []), *terms) if terms else ref_typed(f"strata.fn.{snake(name)}", [])
        if expected is not None:
            term = convert(term, rty, expected, self.ctx); rty = expected
        return (term, rty)

    def e_try(self, e, expected, env):
        return _errors_op().elab_try(self, e[1], expected, env)

    def e_match(self, e, expected, env):
        scrut, arms = e[1], e[2]
        sterm, sty = self.elab(scrut, None, env)
        # variant list: [(pascal, fields)]
        if sty[0] == "option":
            variants = [("None", []), ("Some", [("v","v",sty[1],False)])]  # std.Option decl order: None | Some
            is_option = True
        elif sty[0] == "result":
            variants = [("Ok", [("value","value",sty[1],False)]), ("Err", [("error","error",sty[2],False)])]
            is_option = False
        elif sty[0] == "named":
            variants = [(pasc, fields) for (orig, pasc, fields) in variants_of(sty[1])]
            is_option = False
        else:
            raise Refuse(f"match-on-{sty}")
        # assign arms
        by_ctor = {}
        wild = None
        for pat, body in arms:
            if pat[0] == "wild":
                if wild is not None: raise Refuse("match-two-wildcards")
                wild = body
                continue
            _, pname, bind, fields = pat
            hit = None
            for (pasc, flds) in variants:
                if pname == pasc or pascal(pname) == pasc:
                    hit = (pasc, flds); break
            if hit is None: raise Refuse(f"match-unknown-variant-{pname}")
            if hit[0] in by_ctor: raise Refuse("match-duplicate-arm")
            by_ctor[hit[0]] = (pat, body)
        results = {}
        result_ty = expected
        def compute(pasc, flds):
            nonlocal result_ty
            arm_body = by_ctor[pasc][1] if pasc in by_ctor else wild
            if (arm_body is not None and arm_body[0] == "null"
                    and result_ty is not None and result_ty[0] != "option"):
                old_ty = result_ty
                result_ty = ("option", old_ty)
                for k2 in list(results.keys()):
                    b2, t2 = results[k2]
                    results[k2] = (b2, convert(t2, old_ty, result_ty, self.ctx))
            if pasc in by_ctor:
                pat, body = by_ctor[pasc]
                env2 = dict(env)
                binders = []
                if pat[2] is not None:  # bind whole single field
                    if len(flds) != 1: raise Refuse("match-bind-arity")
                    fv = self.fresh(pat[2])
                    binders = [fv]
                    env2[pat[2]] = (fv, eff_ty(flds[0][2], flds[0][3]))
                elif pat[3] is not None:
                    fmap = {orig: (fty, opt) for (sn, orig, fty, opt) in flds}
                    fmap_sn = {sn: orig for (sn, orig, fty, opt) in flds}
                    bindmap = {}
                    for (fname, bname) in pat[3]:
                        if fname in fmap: bindmap[fname] = bname
                        elif fname in fmap_sn: bindmap[fmap_sn[fname]] = bname
                        else: raise Refuse(f"match-unknown-field-{fname}")
                    for (sn, orig, fty, opt) in flds:
                        bn = bindmap.get(orig)
                        if bn is None or bn == "_":
                            binders.append(self.fresh("F"))
                        else:
                            fv = self.fresh(bn)
                            binders.append(fv)
                            env2[bn] = (fv, eff_ty(fty, opt))
                else:
                    binders = [self.fresh("F") for _ in flds]
                try:
                    bt, bty = self.elab(body, result_ty, env2)
                except Refuse as ex:
                    if "literal-violates" not in str(ex) or result_ty is None or repr_of_named(result_ty[1]) is None:
                        raise
                    result_ty = repr_of_named(result_ty[1])
                    bt, bty = self.elab(body, result_ty, env2)
                if result_ty is None: result_ty = bty
                bt = convert(bt, bty, result_ty, self.ctx)
                results[pasc] = (binders, bt)
            elif wild is not None:
                binders = [self.fresh("F") for _ in flds]
                try:
                    bt, bty = self.elab(wild, result_ty, env)
                except Refuse as ex:
                    if "literal-violates" not in str(ex) or result_ty is None or repr_of_named(result_ty[1]) is None:
                        raise
                    result_ty = repr_of_named(result_ty[1])
                    bt, bty = self.elab(wild, result_ty, env)
                if result_ty is None: result_ty = bty
                bt = convert(bt, bty, result_ty, self.ctx)
                results[pasc] = (binders, bt)
            else:
                raise Refuse(f"match-non-exhaustive-{pasc}")
        def bare_literal(body):
            return body is not None and ((body[0] == "list" and not body[1]) or body[0] == "emptymap" or body[0] == "null")
        deferred = []
        for (pasc, flds) in variants:
            body = by_ctor[pasc][1] if pasc in by_ctor else wild
            if result_ty is None and bare_literal(body):
                deferred.append((pasc, flds))
            else:
                compute(pasc, flds)
        for (pasc, flds) in deferred:
            compute(pasc, flds)
        alts = [results[pasc] for (pasc, _) in variants]
        alt_s = ", ".join("[" + ", ".join(b) + f"] => {t}" for b, t in alts)
        return (f"case({sterm}, [{alt_s}])", result_ty)

    def src_array(self, term, ty):
        """list/set -> (array_term, elem_ty)"""
        ty = resolve_ty(ty, self.ctx)
        if ty[0] == "?": raise Refuse("marker-unbound-src")
        if ty[0] == "list": return term, ty[1]
        if ty[0] == "set":
            return app(ref_typed("std.set.elements", [render_ty(ty[1])]), term), ty[1]
        raise Refuse(f"src-not-list-{ty}")

    def e_op(self, e, expected, env):
        _, name, binder, acc, args = e
        if name == "fail": return _errors_op().elab_fail(self, args, expected, env)
        if name in ("Some", "None", "Ok", "Err"):
            if name == "Some":
                if len(args) != 1: raise Refuse("some-arity")
                elem = expected[1] if (expected is not None and expected[0] == "option") else None
                tt, tyv = self.elab(args[0], elem, env)
                ty = ("option", elem or tyv)
                return (con_option(ty[1], convert(tt, tyv, ty[1], self.ctx)), ty)
            if name == "None":
                if expected is not None and expected[0] == "option":
                    return (con_option(expected[1], None), expected)
                raise Refuse("none-no-expected")
            raise Refuse(f"result-op-{name}")
        if binder is not None:
            return self.e_binder_op(name, binder, acc, args, expected, env)
        return self.e_plain_op(name, args, expected, env)

    def e_binder_op(self, name, binder, acc, args, expected, env):
        bname, src = binder
        sterm, sty = self.elab(src, None, env)
        sterm, elem = self.src_array(sterm, sty)
        earr = render_ty(elem)
        if name == "fold":
            if acc is None: raise Refuse("fold-no-acc")
            aname, init_e = acc
            xv = self.fresh(bname); av = self.fresh(aname)
            env2 = dict(env); env2[bname] = (xv, elem)
            try:
                iterm, ity = self.elab(init_e, None, env)
                env2[aname] = (av, ity)
                bt, bty = self.elab(args[0], ity, env2)
                bt = convert(bt, bty, ity, self.ctx)
            except Refuse as first:
                marker = ("?", self.fresh("M"))
                env2[aname] = (av, marker)
                try:
                    bt, bty = self.elab(args[0], None, env2)
                except Refuse as body_err:
                    _s = str(body_err)
                    if _s.startswith("op-") or (_s.startswith("format-") and "?" not in _s):
                        raise body_err
                    bound = resolve_ty(marker, self.ctx)
                    if bound[0] == "?":
                        guesses = []
                        if expected is not None and expected[0] in ("list", "set"):
                            guesses.append(("list", expected[1]))
                        guesses.append(("list", elem))
                        guesses.append(("list", ("b","string")))
                        guesses.append(("list", ("b","u64")))
                        guesses.append(("list", ("b","int")))
                        bt = None
                        for g in guesses:
                            if g in guesses[:guesses.index(g)]: continue
                            env2[aname] = (av, g)
                            try:
                                bt, bty = self.elab(args[0], g, env2)
                                self.ctx.unif[marker[1]] = g
                                break
                            except Refuse:
                                continue
                        if bt is None: raise body_err
                    else:
                        env2[aname] = (av, bound)
                        bt, bty = self.elab(args[0], bound, env2)
                ity = resolve_ty(marker, self.ctx)
                if has_marker(ity):
                    ity = bty; self.ctx.unif[marker[1]] = ity
                iterm, ity2 = self.elab(init_e, ity, env)
                iterm = convert(iterm, ity2, ity, self.ctx)
                bt = convert(bt, bty, ity, self.ctx)
            fn = f"fn(_, {av}, {render_ty(ity)}, [], arrow({earr and render_ty(elem)}, [], {render_ty(ity)}), fn(_, {xv}, {render_ty(elem)}, [], {render_ty(ity)}, {bt}))"
            term = prim(f"arrFold({earr}, {render_ty(ity)})", [sterm, iterm, fn])
            return (term, ity)
        if name == "sortBy":
            # stable insertion sort: fold insert_at(count of acc keys <= key(x))
            xv = self.fresh(bname)
            envx = dict(env); envx[bname] = (xv, elem)
            _kt, kty = self.elab(args[0], None, envx)
            av = self.fresh("Acc")
            yv = self.fresh("Y")
            envy = dict(env); envy[bname] = (yv, elem); envy["__acc_sortby__"] = (av, ("list", elem))
            key_y, _ = self.elab(args[0], kty, envy)
            key_x, _ = self.elab(args[0], kty, envx)
            le = self.cmp_le_terms(kty, key_y, key_x)
            filt = app(app(ref_typed("std.array.filter", [earr]), f"fn(_, {yv}, {earr}, [], bool, {le})"), av)
            pos = prim(f"arrLen({earr})", [filt])
            ins = app(app(app(ref_typed("std.array.insert_at", [earr]), av), pos), xv)
            listy = render_ty(("list", elem))
            fn = f"fn(_, {av}, {listy}, [], arrow({earr}, [], {listy}), fn(_, {xv}, {earr}, [], {listy}, {ins}))"
            term = prim(f"arrFold({earr}, {listy})", [sterm, prim(f"arrEmpty({earr})", []), fn])
            return (term, ("list", elem))
        xv = self.fresh(bname)
        env2 = dict(env); env2[bname] = (xv, elem)
        bt, bty = self.elab(args[0], None, env2)
        fn = f"fn(_, {xv}, {earr}, [], {render_ty(bty)}, {bt})"
        if name == "map":
            term = prim(f"arrMap({earr}, {render_ty(bty)})", [sterm, fn])
            return (term, ("list", bty))
        if name == "filter":
            term = app(app(ref_typed("std.array.filter", [earr]), fn), sterm)
            return (term, ("list", elem))
        if name == "find":
            # fold: acc option(elem); keep first match
            av = self.fresh("Acc")
            keep = f"case({av}, [[ ] => ( {bt} -> {con_option(elem, xv)} ; {con_option(elem, None)} ), [{xv}2] => {con_option(elem, xv + '2')}])"
            # bt references xv; the case binder above shadows name xv2 only in Some arm where bt is not used. OK.
            fn = f"fn(_, {av}, option({earr}), [], arrow({earr}, [], option({earr})), fn(_, {xv}, {earr}, [], option({earr}), {keep}))"
            term = prim(f"arrFold({earr}, option({earr}))", [sterm, con_option(elem, None), fn])
            return (term, ("option", elem))
        if name in ("any", "all"):
            if bty != ("b","bool"): raise Refuse(f"{name}-nonbool")
            term = app(app(ref_typed(f"std.array.{name}", [earr]), fn), sterm)
            return (term, ("b","bool"))
        if name == "sortBy":
            raise Refuse("sortBy")
        raise Refuse(f"binder-op-{name}")

    def e_plain_op(self, name, args, expected, env):
        if name in ("eval", "check", "print"):
            return _language_op().elab_language_op(self, name, args, expected, env)
        if name == "format":
            return _format_op().elab_format(self, args, expected, env)
        _ASCII_OPS = {"isAsciiLowercase": "std.char.is_ascii_lower", "isAsciiUppercase": "std.char.is_ascii_upper",
                      "isAsciiAlphabetic": "std.char.is_ascii_alpha", "isAsciiDigit": "std.char.is_ascii_digit",
                      "isAsciiAlphanumeric": "std.char.is_ascii_alnum"}
        if name in _ASCII_OPS:
            if len(args) != 1: raise Refuse(f"{name}-arity")
            ta, _ = self.elab(args[0], ("b","string"), env)
            term = app(app(ref_typed("std.str.all_chars", []), ta), ref_typed(_ASCII_OPS[name], []))
            return (term, ("b","bool"))
        if name == "concat":
            if len(args) != 2: raise Refuse("concat-arity")
            ta, tya = self.elab(args[0], None, env)
            tb, tyb = self.elab(args[1], tya, env)
            ta2, elem = self.src_array(ta, tya)
            tb2, elem2 = self.src_array(tb, tyb)
            if elem != elem2:
                tb2 = convert(tb2, ("list", elem2), ("list", elem), self.ctx)
            term = app(app(ref_typed("std.array.concat", [render_ty(elem)]), ta2), tb2)
            return (term, ("list", elem))
        if name == "length":
            if len(args) != 1: raise Refuse("length-arity")
            ta, tya = self.elab(args[0], None, env)
            if tya == ("b","string"):
                return (prim("u64OfInt", [prim("strLen", [ta])]), ("b","u64"))
            if tya[0] == "list":
                return (prim("u64OfInt", [prim(f"arrLen({render_ty(tya[1])})", [ta])]), ("b","u64"))
            if tya[0] == "set":
                return (prim("u64OfInt", [app(ref_typed("std.set.size", [render_ty(tya[1])]), ta)]), ("b","u64"))
            raise Refuse("length-type")
        if name in ("startsWith", "endsWith"):
            if len(args) != 2: raise Refuse(f"{name}-arity")
            ta, _ = self.elab(args[0], ("b","string"), env)
            tb, _ = self.elab(args[1], ("b","string"), env)
            fn = "std.str.starts_with" if name == "startsWith" else "std.str.ends_with"
            return (app(app(ref_typed(fn, []), ta), tb), ("b","bool"))
        if name == "chars":
            if len(args) != 1: raise Refuse("chars-arity")
            ta, _ = self.elab(args[0], ("b","string"), env)
            return (app(ref_typed("strata.fn.chars_of", []), ta), ("list", ("b","string")))
        if name == "trim":
            if len(args) != 1: raise Refuse("trim-arity")
            ta, _ = self.elab(args[0], ("b","string"), env)
            return (app(ref_typed("std.str.trim", []), ta), ("b","string"))
        if name == "get":
            if len(args) != 2: raise Refuse("get-arity")
            ta, tya = self.elab(args[0], None, env)
            if tya[0] in ("list", "set"):
                arr, elem = self.src_array(ta, tya)
                tb, tyb = self.elab(args[1], None, env)
                idx = int_of(tb, tyb, self.ctx)
                n = prim(f"arrLen({render_ty(elem)})", [arr])
                none_t = con_option(elem, None)
                some_t = con_option(elem, prim(f"arrGet({render_ty(elem)})", [arr, idx]))
                term = f"( prim(intLt, [{idx}, lit(int(0))]) -> {none_t} ; ( prim(intLe, [{n}, {idx}]) -> {none_t} ; {some_t} ) )"
                rty = ("option", elem)
                if expected is not None:
                    term = convert(term, rty, expected, self.ctx); rty = expected
                return (term, rty)
            tya_r = resolve_ty(tya, self.ctx)
            if tya_r[0] == "?":
                _tb, kty = self.elab(args[1], None, env)
                vm = ("?", self.fresh("V"))
                self.ctx.unif[tya_r[1]] = ("map", kty, vm)
                tya_r = ("map", kty, vm)
            if tya_r[0] == "map":
                kty, vty = tya_r[1], tya_r[2]
                tb, tyb = self.elab(args[1], kty, env)
                tb = convert(tb, tyb, kty, self.ctx)
                term = app(app(ref_typed("std.map.get", [render_ty(kty), render_ty(vty)]), cmp_term_for(kty), ta), tb)
                return (term, ("option", vty))
            raise Refuse("get-type")
        if name == "insert":
            if len(args) != 3: raise Refuse("insert-arity")
            ta = None
            try:
                ta, tya = self.elab(args[0], None, env)
                tya_r = resolve_ty(tya, self.ctx)
            except Refuse:
                tya_r = ("?", self.fresh("M"))
            if tya_r[0] == "?":
                _tb, tyb = self.elab(args[1], None, env)
                _tc, tyc = self.elab(args[2], None, env)
                self.ctx.unif[tya_r[1]] = ("map", tyb, tyc)
                tya_r = ("map", tyb, tyc)
                if ta is None:
                    ta = ref_typed("std.map.empty", [render_ty(tyb), render_ty(tyc)])
            if tya_r[0] != "map": raise Refuse("insert-nonmap")
            tya = tya_r
            kty, vty = tya[1], tya[2]
            try:
                tb, tyb = self.elab(args[1], kty, env)
            except Refuse:
                tb, tyb = self.elab(args[1], ("b","string"), env)
            tb = convert(tb, tyb, kty, self.ctx)
            tc, tyc = self.elab(args[2], vty, env); tc = convert(tc, tyc, vty, self.ctx)
            term = app(app(app(ref_typed("std.map.insert", [render_ty(kty), render_ty(vty)]), cmp_term_for(kty), ta), tb), tc)
            return (term, tya)
        if name == "remove":
            if len(args) != 2: raise Refuse("remove-arity")
            ta, tya = self.elab(args[0], None, env)
            if tya[0] != "map": raise Refuse("remove-nonmap")
            tb, tyb = self.elab(args[1], tya[1], env); tb = convert(tb, tyb, tya[1], self.ctx)
            term = app(app(ref_typed("std.map.remove", [render_ty(tya[1]), render_ty(tya[2])]), cmp_term_for(tya[1]), ta), tb)
            return (term, tya)
        if name in ("keys", "values"):
            if len(args) != 1: raise Refuse(f"{name}-arity")
            ta, tya = self.elab(args[0], None, env)
            tya = resolve_ty(tya, self.ctx)
            if tya[0] == "?":
                km = ("?", self.fresh("K")); vm = ("?", self.fresh("V"))
                self.ctx.unif[tya[1]] = ("map", km, vm)
                tya = ("map", km, vm)
            if tya[0] != "map": raise Refuse(f"{name}-nonmap")
            fn = "std.map.keys" if name == "keys" else "std.map.values"
            term = app(ref_typed(fn, [render_ty(tya[1]), render_ty(tya[2])]), ta)
            return (term, ("list", tya[1] if name == "keys" else tya[2]))
        if name == "take":
            if len(args) != 2: raise Refuse("take-arity")
            ta, tya = self.elab(args[0], None, env)
            arr, elem = self.src_array(ta, tya)
            tb, tyb = self.elab(args[1], None, env)
            idx = int_of(tb, tyb, self.ctx)
            n = prim(f"arrLen({render_ty(elem)})", [arr])
            hi = f"( prim(intLt, [{idx}, {n}]) -> {idx} ; {n} )"
            lo = f"( prim(intLt, [{idx}, lit(int(0))]) -> lit(int(0)) ; lit(int(0)) )"
            term = prim(f"arrSlice({render_ty(elem)})", [arr, lo, hi])
            return (term, ("list", elem))
        raise Refuse(f"op-{name}")

    def elab_function(self, f):
        if f.get("errors"):
            bt, rty, pvars = _errors_op().elab_function_tail(self, f)
            params = f.get("params") or []
            ty_s = render_ty(rty)
            for pt in reversed([render_ty(parse_ty(p["type"])) for p in params]):
                ty_s = f"arrow({pt}, [], {ty_s})"
            fid = snake(f["id"])
            return "\n".join([f"def ${fid} :: {ty_s}.",
                              f"${fid}({', '.join(pvars)}) := {bt}.",
                              f"note ${fid} :: doc({nl_str('Strata fn ' + f['id'] + ': ' + (f.get('description') or '')[:200])})."])
        params = f.get("params") or []
        env = {}
        pvars = []
        for p in params:
            v = self.fresh(p["name"])
            env[p["name"]] = (v, parse_ty(p["type"]))
            pvars.append(v)
        deferred = []
        pending = []
        for lb in f.get("let") or []:
            v = self.fresh(lb["name"])
            try:
                tv, tyv = self.elab(parse(lb["expr"]), None, env)
                env[lb["name"]] = (v, tyv)
                pending.append((v, tv))
            except Refuse:
                marker = ("?", self.fresh("M"))
                env[lb["name"]] = (v, marker)
                deferred.append((v, lb["expr"], dict(env), marker))
        rty = parse_ty(f.get("returns"))
        body = f.get("body") or ""
        def elab_deferred():
            while deferred:
                (v, expr, snap_env, marker) = deferred.pop(0)
                tyv = resolve_ty(marker, self.ctx)
                if tyv[0] == "?":
                    tv, tyv2 = self.elab(parse(expr), None, snap_env)
                    self.ctx.unif[marker[1]] = tyv2
                    tyv = tyv2
                else:
                    tv, tyv2 = self.elab(parse(expr), tyv, snap_env)
                    tv = convert(tv, tyv2, tyv, self.ctx)
                pending.append((v, tv))
                for k in list(env.keys()):
                    if env[k][0] == v: env[k] = (v, tyv)
        try:
            bt, bty = self.elab(parse(body), rty, env)
            bt = convert(bt, bty, rty, self.ctx)
        except Refuse:
            if not deferred: raise
            elab_deferred()
            bt, bty = self.elab(parse(body), rty, env)
            bt = convert(bt, bty, rty, self.ctx)
        elab_deferred()
        pending.sort(key=lambda vt: int(re.search(r"(\d+)$", vt[0]).group(1)))
        for (v, tv) in reversed(pending):
            bt = f"{v} is {tv}, {bt}"
        sig = f"arrow({', '.join('[]' for _ in params)})"  # placeholder replaced below
        parts = []
        for p in params:
            parts.append(render_ty(parse_ty(p["type"])))
        # build curried arrow type right-nested
        ty_s = render_ty(rty)
        for pt in reversed(parts):
            ty_s = f"arrow({pt}, [], {ty_s})"
        fid = snake(f["id"])
        out = [f"def ${fid} :: {ty_s}."]
        out.append(f"${fid}({', '.join(pvars)}) := {bt}.")
        out.append(f"note ${fid} :: doc({nl_str('Strata fn ' + f['id'] + ': ' + (f.get('description') or '')[:200])}).")
        return "\n".join(out)

def eff_ty(fty, opt):
    """Effective field type: declared-optional wraps in option (unless already option)."""
    if opt and fty[0] != "option": return ("option", fty)
    return fty

def field_ty_nl(fty, opt):
    return render_ty(eff_ty(fty, opt))

# ---------- type doc notes (WG-6901 enrichment) ----------
# The `type`/`derive` decls below are unchanged in shape: fn elaboration
# (variants_of, parse_ty, field_access, convert) reads spec fields through
# those decls and stays exactly as it was. Everything a Rust types emitter
# needs that the decl shape cannot say is carried in ONE doc note per type:
#
#   note $Name :: doc("<payload>").
#
# The payload is one line of `; `-separated segments IN THIS ORDER (each
# bracketed segment present only under its stated condition, so a reader
# scans the markers in order; only `description:` may contain ';'):
#
#   type <spec-id>; kind <id|scalar|enum|struct|union>
#   [; constraints [pattern=<p>] [minLength=<n>] [maxLength=<n>]]
#       only when the spec type has constraints; keys in that order, absent
#       keys omitted. A pattern contains no space, ';' or '=' (converter
#       refuses otherwise): values are space-terminated within the segment.
#   [; encoding tag=<external|internal|adjacent> [tagField=<f>]
#       [contentField=<f>] [variantCase=<PascalCase|snake_case|kebab-case>]]
#       unions only, only when the spec type states an encoding. No encoding
#       segment means specc's default (ir.rs Encoding::default): external
#       tag, variantCase unset (wire name as written).
#   [; wire <snake_case|kebab-case|camelCase>]
#       structs/unions only, and only when the full spec was available for
#       the wire-case walk (_wire_cases, specc wire.rs). The case of the
#       first contract/event payload reaching the type; kebab-case when no
#       contract reaches it (wire.rs unwrap_or_default).
#   [; values <v1>,<v2>,...]        enums only: the spec values, as written.
#   [; shapes <Ident>=<unit|newtype|tuple|struct>:<spec variant name>,...]
#       unions only, one entry per variant in declaration order. Ident is
#       the Rust variant ident (specc naming::pascal of the spec name);
#       shape is the spec variant's own newtype/tuple flags (no flags and
#       fields present = struct-like, no fields = unit). The spec name after
#       ':' is the variant name as written (its wire/doc source).
#   [; fields <key>=<spec field name>,...]
#       only fields whose spec name differs from the native (snake) field
#       name in the decl - with this converter's snake() that is exactly the
#       names containing '-'; an omitted field's spec name IS its native
#       name. <key> is the native field name, or <VariantIdent>.<native>
#       inside a union variant.
#   [; optfields <key>=<required|double>,...]
#       only fields whose declared type is option<...>: required when the
#       field is not optional (present, may be null), double when it is
#       (Option<Option<T>>). Fields optional over a non-option type are
#       already plain option(...) in the decl and need no entry.
#   [; shared <key>=<path>,...]
#       only fields whose declared type holds shared<...>. <path> walks the
#       EFFECTIVE type (a declared-optional field wrapped in option<...>
#       first) through option/list/set/map_key/map_value components joined
#       by '.', or 'top' for a shared at the root; several paths in one
#       field are joined by '+'. The decl keeps shared<> transparent
#       (parse_ty); this note is where the Arc position lives.
#   ; name: <spec display name>
#   [; description: <spec description>]   verbatim, to the end of the string.
#
# Sources, per segment: the spec type's own fields in DUMP (`types` entry:
# id, kind, constraints, encoding, values, variants[*].newtype/tuple/name/
# fields[*].name/type/optional, name, description) - all already loaded.
# `wire` is the one derived segment: specc's wire.rs walk over the full
# spec's contracts/events/system (see _wire_cases). Nothing is read from
# specc's generated Rust.

def _words(name):
    """specc naming.rs `words`: lower-case words split at non-alphanumerics
    and at lower/digit->upper and acronym-end boundaries."""
    out = []
    for run in re.split(r"[^A-Za-z0-9]+", name):
        if not run:
            continue
        word = ""
        for i, c in enumerate(run):
            if i > 0:
                prev = run[i - 1]
                nxt = run[i + 1] if i + 1 < len(run) else ""
                if word and (((prev.islower() or prev.isdigit()) and c.isupper())
                             or (prev.isupper() and c.isupper() and nxt.islower())):
                    out.append(word)
                    word = ""
            word += c.lower()
        if word:
            out.append(word)
    return out

def _specc_pascal(name):
    joined = "".join(w[:1].upper() + w[1:] for w in _words(name))
    return joined + "_" if joined in ("self", "Self", "super", "crate") else joined

def _parse_spec_ty(s):
    """Spec type text -> tree retaining shared<>: ('shared'|'list'|'set'|
    'option', inner) | ('map', k, v) | ('leaf', name). boxed<> is as
    transparent here as in parse_ty."""
    s = str(s).strip()
    m = re.match(r"^(list|set|option|shared|boxed)<(.*)>$", s, re.S)
    if m:
        if m.group(1) == "boxed":
            return _parse_spec_ty(m.group(2))
        return (m.group(1), _parse_spec_ty(m.group(2)))
    m = re.match(r"^map<(.+)>$", s, re.S)
    if m:
        inner = m.group(1)
        parts, depth, cur = [], 0, ""
        for c in inner:
            if c == "<":
                depth += 1
            elif c == ">":
                depth -= 1
            if c == "," and depth == 0:
                parts.append(cur)
                cur = ""
            else:
                cur += c
        parts.append(cur)
        return ("map", _parse_spec_ty(parts[0]), _parse_spec_ty(parts[1]))
    return ("leaf", s)

def _shared_paths(tystr, optional):
    """Paths to every shared<> node in a field's effective type: the declared
    type, wrapped in option<> when the field is optional (specc renders an
    optional field as Option<declared type>, so optional over option<> is
    two layers). Components: option/list/set/map_key/map_value."""
    tree = _parse_spec_ty(tystr)
    if optional:
        tree = ("option", tree)
    out = []
    def walk(node, path):
        k = node[0]
        if k == "shared":
            out.append(path)
        elif k in ("list", "set", "option"):
            walk(node[1], path + (k,))
        elif k == "map":
            walk(node[1], path + ("map_key",))
            walk(node[2], path + ("map_value",))
    walk(tree, ())
    return out

def _wire_cases():
    """Per-type wire case by specc wire.rs `type_cases`: the case of the
    first contract (binding.case, else system.generation.wireCase) or
    contract-naming event payload that reaches the type through
    list/set/option/shared/map and struct/union fields. Returns None when
    the full spec cannot be loaded (the note then omits `wire`, and an
    emitter falls back to naming fields as its canonical snake case)."""
    try:
        full = json.load(open(FULL, encoding="utf-8"))
    except (OSError, ValueError):
        return None
    def parse_case(text):
        return text if text in ("snake_case", "kebab-case", "camelCase") else None
    system_case = parse_case((((full.get("system") or {}).get("generation") or {}).get("wireCase") or "")) or "kebab-case"
    contracts = {c["id"]: c for c in full.get("contracts") or []}
    def contract_case(c):
        return parse_case((c.get("binding") or {}).get("case") or "") or system_case
    def fields_of(tid):
        t = TYPES.get(tid)
        if t is None:
            return None
        if t.get("kind") == "struct":
            return t.get("fields") or []
        if t.get("kind") == "union":
            out = []
            for v in t.get("variants") or []:
                out += v.get("fields") or []
            return out
        return None
    roots = []
    for c in full.get("contracts") or []:
        case = contract_case(c)
        for group in ("inputs", "outputs", "errors"):
            for f in c.get(group) or []:
                if f.get("type"):
                    roots.append((f["type"], case))
    for ev in full.get("events") or []:
        c = contracts.get(ev.get("contract") or "")
        if c is None:
            continue
        for f in ev.get("payload") or []:
            if f.get("type"):
                roots.append((f["type"], contract_case(c)))
    cases = {}
    for root, case in roots:
        stack = [_parse_spec_ty(root)]
        while stack:
            node = stack.pop()
            k = node[0]
            if k in ("list", "set", "option", "shared"):
                stack.append(node[1])
            elif k == "map":
                stack.append(node[1])
                stack.append(node[2])
            elif k == "leaf":
                fields = fields_of(node[1])
                if fields is None or node[1] in cases:
                    continue
                cases[node[1]] = case
                for f in fields:
                    stack.append(_parse_spec_ty(f["type"]))
    return cases

def _note_refusesafe(seg, text):
    if ";" in text or "," in text:
        raise Refuse(f"note-grammar-{seg}")
    return text

def _type_note(t, wire_cases):
    """The doc-note payload for one spec type (see grammar above), built
    from its DUMP `types` entry plus the wire-case walk."""
    tid = t["id"]
    kind = t.get("kind")
    parts = [f"type {tid}", f"kind {kind}"]
    cons = t.get("constraints") or {}
    if cons:
        bits = []
        if cons.get("pattern") is not None:
            p = cons["pattern"]
            if " " in p or ";" in p or "=" in p:
                raise Refuse(f"note-grammar-pattern-{tid}")
            bits.append(f"pattern={p}")
        if cons.get("minLength") is not None:
            bits.append(f"minLength={cons['minLength']}")
        if cons.get("maxLength") is not None:
            bits.append(f"maxLength={cons['maxLength']}")
        parts.append("constraints " + " ".join(bits))
    if kind == "union":
        enc = t.get("encoding")
        if enc:
            bits = [f"tag={enc.get('tag') or 'external'}"]
            if enc.get("tagField"):
                bits.append(f"tagField={_note_refusesafe('tagField', enc['tagField'])}")
            if enc.get("contentField"):
                bits.append(f"contentField={_note_refusesafe('contentField', enc['contentField'])}")
            if enc.get("variantCase"):
                bits.append(f"variantCase={enc['variantCase']}")
            parts.append("encoding " + " ".join(bits))
    if kind in ("struct", "union") and wire_cases is not None:
        parts.append(f"wire {wire_cases.get(tid, 'kebab-case')}")
    if kind == "enum":
        vals = [_note_refusesafe("value", v) for v in t.get("values") or []]
        parts.append("values " + ",".join(vals))
    if kind == "union":
        shapes = []
        for v in t.get("variants") or []:
            if v.get("newtype") and v.get("tuple"):
                raise Refuse(f"variant-both-newtype-tuple-{tid}-{v.get('name')}")
            if not v.get("fields"):
                shape = "unit"
            elif v.get("tuple"):
                shape = "tuple"
            elif v.get("newtype"):
                shape = "newtype"
            else:
                shape = "struct"
            shapes.append(f"{_specc_pascal(v['name'])}={shape}:{_note_refusesafe('variant', v['name'])}")
        parts.append("shapes " + ",".join(shapes))
    # field-level segments, shared by structs and union variants
    field_entries, opt_entries, shared_entries = [], [], []
    owners = []
    if kind == "struct":
        owners = [("", f) for f in t.get("fields") or []]
    elif kind == "union":
        for v in t.get("variants") or []:
            owners += [(_specc_pascal(v["name"]), f) for f in v.get("fields") or []]
    for vn, f in owners:
        native = snake(f["name"])
        key = f"{vn}.{native}" if vn else native
        if native != f["name"]:
            field_entries.append(f"{key}={_note_refusesafe('field', f['name'])}")
        tystr = str(f.get("type") or "")
        if tystr.strip().startswith("option<"):
            opt_entries.append(f"{key}={'double' if f.get('optional') else 'required'}")
        paths = _shared_paths(tystr, bool(f.get("optional")))
        if paths:
            encoded = "+".join(".".join(p) if p else "top" for p in paths)
            shared_entries.append(f"{key}={encoded}")
    if field_entries:
        parts.append("fields " + ",".join(field_entries))
    if opt_entries:
        parts.append("optfields " + ",".join(opt_entries))
    if shared_entries:
        parts.append("shared " + ",".join(shared_entries))
    name = t.get("name") or ""
    if ";" in name:
        raise Refuse(f"note-grammar-name-{tid}")
    parts.append(f"name: {name}")
    if t.get("description"):
        parts.append(f"description: {t['description']}")
    return "; ".join(parts)

def emit_types():
    lines = ["module strata.types.", ""]
    # pseudo builtins first
    lines.append("type $Timestamp :: Timestamp(v: i64).")
    lines.append("type $DurationMs :: DurationMs(v: u64).")
    lines.append("type $Uuid :: Uuid(v: str).")
    lines.append("type $Json :: JNull | JBool(v: bool) | JNum(v: str) | JStr(v: str) | JList(v: array(adt($Json, []))) | JObject(v: map(str, adt($Json, []))).")
    lines.extend(_errors_op().result_type_decl().strip().split("\n"))
    for w in ("Timestamp", "DurationMs", "Uuid"):
        lines.append(f"derive ${w} :: [eq, cmp].")
    lines.append("derive $Json :: [eq, cmp].")
    seen = {}
    wire_cases = _wire_cases()
    for t in d["types"]:
        tid = t["id"]
        pname = pascal(tid)
        vs = variants_of(tid)
        ctor_strs = []
        for (orig, pasc, fields) in vs:
            if fields:
                fs = ", ".join(f"{sn}: {field_ty_nl(fty, opt)}" for (sn, orig_f, fty, opt) in fields)
                ctor_strs.append(f"{pasc}({fs})")
            else:
                ctor_strs.append(f"{pasc}()")
        lines.append(f"type ${pname} :: {' | '.join(ctor_strs)}.")
        # Enrichment (WG-6901): the spec facts the decl shape cannot carry,
        # as one structured doc note. Decl/derive lines are unchanged, so
        # fn elaboration over this fragment is unchanged. No notes for the
        # pseudo header types above (they have no spec `types` entry).
        lines.append(f"note ${pname} :: doc({nl_str(_type_note(t, wire_cases))}).")
        ders = []
        if EQ_ABLE.get(tid): ders.append("eq")
        if CMP_ABLE.get(tid): ders.append("cmp")
        if ders: lines.append(f"derive ${pname} :: [{', '.join(ders)}].")
    return "\n".join(lines) + "\n"

def _u32(t):
    return f"prim(iConv(u32, u8), [{t}])"

def _byte_set(base, idx, val):
    return f"prim(bytesSet(int(u8)), [{base}, lit(int({idx})), {val}])"

def _bytes_make(n):
    return f"prim(bytesMake, [lit(int({n})), lit(u8(0))])"

def char_string_def():
    # $chars_of: 1-char substrings via UTF-8 byte ranges + strSlice (no byte buffers:
    # the Rust code model has no byte buffer, so bytesMake/bytesSet/strOfBytes refuse at emit).
    tup = "adt(std.Tuple2, [array(str), int])"
    tt = "adt(std.Tuple2, [array(str), int])"
    init = f"con(std.Tuple2, [array(str), int], 'Mk', [prim(arrEmpty(str), []), lit(int(0))])"
    length_chain = ("( prim(intLt, [B5, lit(int(128))]) -> lit(int(1)) "
                    "; ( prim(intLt, [B5, lit(int(224))]) -> lit(int(2)) "
                    "; ( prim(intLt, [B5, lit(int(240))]) -> lit(int(3)) ; lit(int(4)) ) ) )")
    pushed = (f"con(std.Tuple2, [array(str), int], 'Mk', [prim(arrPush(str), [Items2, prim(strSlice, [S, I4, L6])]), prim(intAdd, [I4, L6])])")
    step_body = (f"case(Acc1, [[Items2, Pos3] => ( prim(intEq, [I4, Pos3]) -> "
                 f"(B5 is prim(iToInt(u8), [prim(strByteAt, [S, I4])]), (L6 is {length_chain}, {pushed})) "
                 f"; Acc1 )])")
    fn = f"fn(_, Acc1, {tt}, [], arrow(int, [], {tt}), fn(_, I4, int, [], {tt}, {step_body}))"
    rng = "app(app(ref(std.array.range, []), lit(int(0))), prim(strByteLen, [S]))"
    fold = f"prim(arrFold(int, {tt}), [{rng}, {init}, {fn}])"
    return (
        "def $chars_of :: arrow(str, [], array(str)).\n"
        f"$chars_of(S) := case({fold}, [[Items9, Pos10] => Items9]).\n"
    )

def main():
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "strata-types.nl").write_text(emit_types(), encoding="utf-8")
    ok = []
    refuses = {}
    chunks = []
    fmt_all = {}
    lang_all = {}
    for f in d["functions"]:
        el = Elab(f)
        try:
            chunks.append(el.elab_function(f))
            ok.append(f["id"])
            fmt_all.update(getattr(el, "fmt_helpers", {}))
            lang_all.update(getattr(el, "lang_helpers", {}))
        except Refuse as r:
            refuses[f["id"]] = str(r)
        except RecursionError:
            refuses[f["id"]] = "recursion"
    # hole stubs for refused functions (incl. errors fns, with native Result signature):
    # stated gaps the commit accepts and emission refuses
    for fid, reason in sorted(refuses.items()):
        f = FNS[fid]
        try:
            params = f.get("params") or []
            pvars = [f"{pascal(p['name'])}{i+1}" for i, p in enumerate(params)]
            rty_stub = _errors_op().native_return_ty(f)
            ty_s = render_ty(rty_stub)
            for pt in reversed([render_ty(parse_ty(p["type"])) for p in params]):
                ty_s = f"arrow({pt}, [], {ty_s})"
            sn = snake(fid)
            chunks.append(f"def ${sn} :: {ty_s}.\n${sn}({', '.join(pvars)}) := hole({render_ty(rty_stub)}, {nl_str('untranslated:' + reason)}).")
        except Refuse:
            pass
    helpers_text = _format_op().emit_helpers(fmt_all)
    lang_text = _language_op().emit_helpers(lang_all)
    (OUT / "strata-fns.nl").write_text("module strata.fn.\n\n" + char_string_def() + "\n" + helpers_text + "\n" + lang_text + "\n" + "\n\n".join(chunks) + "\n", encoding="utf-8")
    (OUT / "refuse.txt").write_text("\n".join(f"{k}\t{v}" for k, v in sorted(refuses.items())), encoding="utf-8")
    census = collections.Counter(refuses.values())
    print(f"translated {len(ok)}/364")
    print("refusal census:")
    for reason, n in census.most_common():
        print(f"  {n:4d}  {reason}")
    print("ok:", ", ".join(ok[:40]))

if __name__ == "__main__":
    main()
