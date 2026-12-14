#!/usr/bin/env python3
"""Native modelling of Strata declared-errors functions for the Noema translator (WG-6885).

Design (settled in REPORT.md beside this file):
- One generic ADT in strata.types:  type $Result(A, E) :: Ok(value: A) | Err(error: E).
  Constructor order Ok|Err mirrors Rust Result and specc's cases() order (Ok first),
  not std.Option's None|Some. Per-function result types are rejected: specc's only
  per-function wrapper is Failure<E>, which exists to merge the declared error with
  the Fault channel; native Noema has no such merge (see fault note below).
- `errors` on a function is a strata type id naming a union type (5 distinct ids in
  the corpus). The native return type is ("result", ok_ty, ("named", errors_id)).
- fail(e) is Err(e) at the Result tail; try(x) is case(x, [[v] => ..., [e] => Err(e)]).
  elab_tail() is the Result-mode elaborator: it elaborates an expression as a
  Result<ok, E> term, recursing in Result mode through if/match/let tails, splitting
  strict holes (let value, match scrutinee, if condition, ctor fields, call args,
  binder source, fold init, plain-op args) one child at a time, delegating try-free
  subtrees to Elab.elab unchanged, and rewriting fold/map binder steps whose step
  contains try/fail into a Result-accumulator fold (the Noema analogue of specc's
  loop rewrite for closure steps that return early). Other binder steps
  (filter/find/any/all/sortBy) with try/fail are refused by name.
- A call of an errors function without try is the Result value itself: e_call must
  return native_return_ty(callee); using it where a plain type is expected is a
  named refusal (convert-result-to-plain), matching it with Ok/Err arms is supported.
- Fault channel divergence: specc wraps checked-arithmetic/conversion failures as
  Fault (Result<R, Fault>, or Failure<E> when errors are also declared). Native
  signatures here carry NO Fault component: checked kernel prims (iBin(addChecked,
  ...) etc. in convert.py) fault as machine failures, not as Err values. Declared
  errors and faults are therefore distinguished natively where specc merges them
  into one Result error channel for faultable functions. This is a documented
  divergence candidate for the WG-6882 register, not an equivalence claim.

Integration contract: functions here take the convert.py Elab instance and reach
its helpers through the Elab class's module namespace, so the same code works
imported against convert.py and pasted into convert.py. Refuse is convert.Refuse
when convert is importable. See REPORT.md for the exact convert.py patches
(render_ty result case, convert plain->result, join_ty/ty_able result cases,
e_call, e_try dispatch, e_op fail dispatch, e_match Result scrutinee,
elab_function signature/lets/body, emit_types Result declaration).
"""
import collections
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))  # pipeline root (strata_paths)
from strata_paths import DUMP, OUT_ROOT
TEMP = OUT_ROOT  # historical name: census std.nl probe path only (checked for existence)

if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))

try:
    import convert as _conv
except Exception:  # pragma: no cover - standalone census without convert.py
    _conv = None

try:
    from strata_parse import parse as _parse
except Exception:  # pragma: no cover
    _parse = None


class _LocalRefuse(Exception):
    pass


Refuse = _conv.Refuse if _conv is not None else _LocalRefuse

# ---------- fallback type helpers (only used when convert.py is not importable;
# when integrated, convert.parse_ty / convert.render_ty are used via _ns) ----------
BUILTINS = {"string", "bool", "u8", "u16", "u32", "u64", "i32", "i64", "u128", "i128",
            "char", "f64", "f32", "bytes", "timestamp", "duration", "uuid", "int", "json"}
NL_BUILTIN = {"string": "str", "bool": "bool", "u8": "u8", "u16": "u16", "u32": "u32", "u64": "u64",
              "i32": "i32", "i64": "i64", "u128": "u128", "i128": "i128", "char": "char",
              "f64": "f64", "f32": "f32", "bytes": "bytes", "int": "int"}


def _fallback_parse_ty(s):
    if s is None:
        return ("unit",)
    s = str(s).strip()
    if s in BUILTINS:
        return ("b", s)
    if s == "unit":
        return ("unit",)
    m = re.match(r"^(list|set|option|shared|boxed)<(.*)>$", s, re.S)
    if m:
        if m.group(1) in ("shared", "boxed"):
            return _fallback_parse_ty(m.group(2))
        return (m.group(1), _fallback_parse_ty(m.group(2)))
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
        return ("map", _fallback_parse_ty(parts[0]), _fallback_parse_ty(parts[1]))
    return ("named", s)


def parse_ty(s):
    return _conv.parse_ty(s) if _conv is not None else _fallback_parse_ty(s)


def _fallback_pascal(s):
    return "".join(p[:1].upper() + p[1:] for p in s.split("-") if p)


def _fallback_nl_ty_name(tid):
    if tid == "timestamp":
        return "strata.types.Timestamp"
    if tid == "duration":
        return "strata.types.DurationMs"
    if tid == "uuid":
        return "strata.types.Uuid"
    if tid == "json":
        return "strata.types.Json"
    return "strata.types." + _fallback_pascal(tid)


def _fallback_render_ty(ty):
    k = ty[0]
    if k == "b":
        b = ty[1]
        if b in NL_BUILTIN:
            return NL_BUILTIN[b]
        return f"adt({_fallback_nl_ty_name(b)}, [])"
    if k == "unit":
        return "unit"
    if k == "list":
        return f"array({_fallback_render_ty(ty[1])})"
    if k == "set":
        return f"set({_fallback_render_ty(ty[1])})"
    if k == "option":
        return f"option({_fallback_render_ty(ty[1])})"
    if k == "map":
        return f"map({_fallback_render_ty(ty[1])}, {_fallback_render_ty(ty[2])})"
    if k == "named":
        return f"adt({_fallback_nl_ty_name(ty[1])}, [])"
    if k == "result":
        return f"adt(strata.types.Result, [{_fallback_render_ty(ty[1])}, {_fallback_render_ty(ty[2])}])"
    if k in ("shared", "boxed"):
        return _fallback_render_ty(ty[1])
    raise Refuse(f"render-{k}")


def _ns(elab=None):
    """convert.py module namespace (helpers + TYPES/FNS), via the Elab class."""
    if elab is not None:
        mod = sys.modules.get(type(elab).__module__)
        if mod is not None and hasattr(mod, "render_ty"):
            return mod
    return _conv


def render_ty_r(ty, ns=None):
    """render_ty extended with the ("result", ok, err) case."""
    if ty is not None and ty[0] == "result":
        return f"adt(strata.types.Result, [{render_ty_r(ty[1], ns)}, {render_ty_r(ty[2], ns)}])"
    if ns is not None:
        return ns.render_ty(ty)
    if _conv is not None:
        return _conv.render_ty(ty)
    return _fallback_render_ty(ty)


# ---------- (a) the generic Result declaration ----------
def result_type_decl():
    """Tier-1 text for strata.types. Derive eq+cmp unconditionally, mirroring
    std.Option and the generic $pt in NoemaTests LangTest stdSrc: dictionaries for
    a generic ADT are instantiated per use, and convert.py's ty_able gate (to be
    extended with a result case) refuses eq/cmp on Result<A,E> unless both are able.
    Field names value/error mirror specc cases() for Result (typing.rs)."""
    return "type $Result(A, E) :: Ok(value: A) | Err(error: E).\nderive $Result :: [eq, cmp].\n"


# ---------- (b) native return types ----------
def is_result_ty(ty):
    return ty is not None and ty[0] == "result"


def err_ty_of(fn):
    e = fn.get("errors") if fn else None
    return ("named", e) if e else None


def native_return_ty(fn):
    """Strata-ty tuple for a function's native result type."""
    ok = parse_ty(fn.get("returns"))
    if fn.get("errors"):
        return ("result", ok, ("named", fn["errors"]))
    return ok


def result_ty(ok_ty, err_ty):
    return ("result", ok_ty, err_ty)


def con_result_ok(ok_ty, err_ty, val, ns=None):
    return f"con(strata.types.Result, [{render_ty_r(ok_ty, ns)}, {render_ty_r(err_ty, ns)}], 'Ok', [{val}])"


def con_result_err(ok_ty, err_ty, err, ns=None):
    return f"con(strata.types.Result, [{render_ty_r(ok_ty, ns)}, {render_ty_r(err_ty, ns)}], 'Err', [{err}])"


def result_map_term(ns, term, from_ty, to_ty, ctx):
    """Map payloads converting ok type: case on Result, convert Ok payload.
    Used by the convert() plain->result / result->result patch and by elab_tail."""
    if from_ty == to_ty:
        return term
    if not (is_result_ty(from_ty) and is_result_ty(to_ty)) or from_ty[2] != to_ty[2]:
        raise Refuse(f"convert-result-{from_ty}->{to_ty}")
    if ns is None:
        ns = _conv
    v = ctx.fresh("V")
    e = ctx.fresh("Err")
    inner = ns.convert(v, from_ty[1], to_ty[1], ctx)
    return f"case({term}, [[{v}] => {con_result_ok(to_ty[1], to_ty[2], inner, ns)}, [{e}] => {con_result_err(to_ty[1], to_ty[2], e, ns)}])"


def convert_to_result(ns, term, from_ty, to_ty, ctx):
    """convert() result cases, for the convert.py convert() patch:
      plain -> Result(ok, E)  is Ok(convert(term, plain, ok))
      Result(ok1, E) -> Result(ok2, E)  is result_map_term
      Result -> plain  is refused (that is what try/case is for)."""
    if is_result_ty(to_ty) and not is_result_ty(from_ty):
        inner = ns.convert(term, from_ty, to_ty[1], ctx)
        return con_result_ok(to_ty[1], to_ty[2], inner, ns)
    if is_result_ty(to_ty) and is_result_ty(from_ty):
        return result_map_term(ns, term, from_ty, to_ty, ctx)
    if is_result_ty(from_ty):
        raise Refuse(f"convert-result-to-plain-{from_ty}->{to_ty}")
    raise Refuse(f"convert-{from_ty}->{to_ty}")


# ---------- AST utilities ----------
def is_fail(e):
    return e[0] == "op" and e[1] == "fail"


def is_try(e):
    return e[0] == "try"


def contains_tf(e):
    """Any try/fail node anywhere in e (including under binder steps)."""
    if e is None:
        return False
    if is_try(e) or is_fail(e):
        return True
    for _slot, child in _all_children(e):
        if contains_tf(child):
            return True
    return False


def _all_children(e):
    k = e[0]
    if k == "bin":
        return [("L", e[2]), ("R", e[3])]
    if k == "un":
        return [("A", e[2])]
    if k == "try":
        return [("A", e[1])]
    if k == "if":
        return [("C", e[1]), ("T", e[2]), ("E", e[3])]
    if k == "let":
        return [("V", e[2]), ("B", e[3])]
    if k == "list":
        return [(i, it) for i, it in enumerate(e[1])]
    if k == "field":
        return [("O", e[1])]
    if k == "ctor":
        return [(fname, fe) for fname, fe in e[2]]
    if k == "newtype":
        return [("A", e[2])]
    if k == "call":
        return [(i, a) for i, a in enumerate(e[2])]
    if k == "match":
        return [("S", e[1])] + [(("ARM", i), b) for i, (_p, b) in enumerate(e[2])]
    if k == "op":
        out = []
        if e[2] is not None:
            out.append(("BSRC", e[2][1]))
        if e[3] is not None:
            out.append(("FINIT", e[3][1]))
        out += [(("ARG", i), a) for i, a in enumerate(e[4])]
        return out
    return []


def replace_slot(e, slot, new):
    k = e[0]
    if k == "bin":
        return ("bin", e[1], new if slot == "L" else e[2], new if slot == "R" else e[3])
    if k == "un":
        return ("un", e[1], new)
    if k == "try":
        return ("try", new)
    if k == "if":
        return ("if", new if slot == "C" else e[1], new if slot == "T" else e[2], new if slot == "E" else e[3])
    if k == "let":
        return ("let", e[1], new if slot == "V" else e[2], new if slot == "B" else e[3])
    if k == "list":
        items = list(e[1])
        items[slot] = new
        return ("list", items)
    if k == "field":
        return ("field", new, e[2])
    if k == "ctor":
        return ("ctor", e[1], [(fn_, new if fn_ == slot else fe) for fn_, fe in e[2]])
    if k == "newtype":
        return ("newtype", e[1], new)
    if k == "call":
        args = list(e[2])
        args[slot] = new
        return ("call", e[1], args)
    if k == "match":
        if slot == "S":
            return ("match", new, e[2])
        arms = list(e[2])
        pat, _b = arms[slot[1]]
        arms[slot[1]] = (pat, new)
        return ("match", e[1], arms)
    if k == "op":
        binder, acc, args = e[2], e[3], list(e[4])
        if slot == "BSRC":
            binder = (binder[0], new)
        elif slot == "FINIT":
            acc = (acc[0], new)
        elif isinstance(slot, tuple) and slot[0] == "ARG":
            args[slot[1]] = new
        else:  # pragma: no cover
            raise Refuse(f"replace-slot-{slot}")
        return ("op", e[1], binder, acc, args)
    raise Refuse(f"replace-slot-node-{k}")  # pragma: no cover


SHORT_OPS = ("&&", "||", "=>")


def _hole_children(e):
    """(slot, child, kind) strict-hole children in convert.py elaboration order.
    Binder-op steps are excluded (handled by fold/map specialisation)."""
    k = e[0]
    if k == "if":
        return [("C", e[1], "if-cond")]
    if k == "match":
        return [("S", e[1], "match-scrut")]
    if k == "let":
        return [("V", e[2], "let-val")]
    if k == "ctor":
        return [(fn_, fe, "ctor-field") for fn_, fe in e[2]]
    if k == "newtype":
        return [("A", e[2], "newtype-arg")]
    if k == "call":
        return [(i, a, "call-arg") for i, a in enumerate(e[2])]
    if k == "list":
        return [(i, a, "list-elem") for i, a in enumerate(e[1])]
    if k == "bin":
        return [("L", e[2], "binop-l"), ("R", e[3], "binop-r-short" if e[1] in SHORT_OPS else "binop-r")]
    if k == "un":
        return [("A", e[2], "unop")]
    if k == "field":
        return [("O", e[1], "field-obj")]
    if k == "op":
        out = []
        if e[2] is not None:
            out.append(("BSRC", e[2][1], "binder-src"))
        if e[3] is not None:
            out.append(("FINIT", e[3][1], "fold-init"))
        if e[2] is None:
            out += [(("ARG", i), a, "plain-op-arg") for i, a in enumerate(e[4])]
        return out
    return []


def _resolve_hole_ty(elab, ns, e, slot, env):
    """Ok type of a fail-rooted strict hole, where the parent construct fixes it.
    Limited to call args (param type) and ctor/newtype fields (declared field type);
    otherwise None (caller refuses fail-no-ok-type)."""
    try:
        if e[0] == "call":
            f = ns.FNS[e[1]]
            return parse_ty(f["params"][slot]["type"])
        if e[0] == "ctor":
            path, fields = e[1], e[2]
            tid = path[0]
            if len(path) == 1:
                vs = ns.variants_of(tid)
                decl = vs[0][2] if len(vs) == 1 else None
            else:
                r = elab.resolve_variant(("named", tid), path[1])
                decl = r[1] if r else None
            if decl:
                for sn, orig, fty, opt in decl:
                    if orig == slot or sn == slot:
                        return ("option", fty) if opt else fty
        if e[0] == "newtype" and len(e[1]) == 2:
            r = elab.resolve_variant(("named", e[1][0]), e[1][1])
            if r and len(r[1]) == 1:
                _sn, _orig, fty, opt = r[1][0]
                return ("option", fty) if opt else fty
    except Exception:
        return None
    return None


# ---------- (c) fail ----------
def _fail_tail(elab, ns, args, ok_ty, err_ty, env):
    if len(args) != 1:
        raise Refuse("fail-arity")
    if ok_ty is None:
        return (None, None)  # sentinel: caller resolves ok from a sibling/join
    t, ty = elab.elab(args[0], err_ty, env)
    try:
        t = ns.convert(t, ty, err_ty, elab.ctx)
    except Refuse:
        raise Refuse("fail-arg-type")
    return (con_result_err(ok_ty, err_ty, t, ns), ok_ty)


def elab_fail(elab, args, expected, env):
    """fail(...) op at a Result tail: expected must be ("result", ok, err_ty).
    Strict-hole fails are routed by elab_tail's hole splitting before reaching
    here with a plain expected type; a plain/None expected is refused by name."""
    ns = _ns(elab)
    mine = err_ty_of(elab.fn)
    if mine is None:
        raise Refuse(f"fail-in-no-errors-fn-{elab.fn.get('id')}")
    if not is_result_ty(expected) or expected[2] != mine:
        raise Refuse("fail-not-tail")
    term, _ok = _fail_tail(elab, ns, args, expected[1], mine, env)
    return (term, expected)


# ---------- (d) try + Result-mode elaboration ----------
def _try_tail(elab, ns, inner, ok_ty, err_ty, env):
    """try(inner) in Result mode. ok_ty may be None (= inner ok type)."""
    if contains_tf(inner):
        rt, rok = _tail(elab, ns, inner, None, err_ty, env)
        if rt is None:
            return (None, None)
        if not is_result_ty(rok):
            raise Refuse("try-non-result")
        if rok[2] != err_ty:
            raise Refuse("try-error-mismatch")
        a_ty = rok[1]
        resolved = ok_ty if ok_ty is not None else a_ty
        res = elab.fresh("Res")
        v = elab.fresh("V")
        e1 = elab.fresh("Err")
        e2 = elab.fresh("Err")
        payload = ns.convert(v, a_ty, resolved, elab.ctx) if a_ty != resolved else v
        ok_arm = con_result_ok(resolved, err_ty, payload, ns)
        inner_case = f"case({res}, [[{v}] => {ok_arm}, [{e1}] => {con_result_err(resolved, err_ty, e1, ns)}])"
        return (f"case({rt}, [[{res}] => {inner_case}, [{e2}] => {con_result_err(resolved, err_ty, e2, ns)}])", resolved)
    t, ty = elab.elab(inner, None, env)
    if not is_result_ty(ty):
        raise Refuse("try-non-result")
    if ty[2] != err_ty:
        raise Refuse("try-error-mismatch")
    a_ty = ty[1]
    resolved = ok_ty if ok_ty is not None else a_ty
    if a_ty == resolved:
        return (t, resolved)  # eta: try at the Result tail is the identity
    v = elab.fresh("V")
    ev = elab.fresh("Err")
    payload = ns.convert(v, a_ty, resolved, elab.ctx)
    return (f"case({t}, [[{v}] => {con_result_ok(resolved, err_ty, payload, ns)}, [{ev}] => {con_result_err(resolved, err_ty, ev, ns)}])", resolved)


def elab_try(elab, expr, expected, env):
    """try at a Result tail. expr is the operand of try, or the whole
    ("try", operand) node. expected must be ("result", ok, err_ty); a plain or
    None expected means a deep position, which elab_tail handles by hole
    splitting the enclosing expression -- here it is refused by name."""
    ns = _ns(elab)
    mine = err_ty_of(elab.fn)
    if mine is None:
        raise Refuse(f"try-in-no-errors-fn-{elab.fn.get('id')}")
    inner = expr[1] if is_try(expr) else expr
    if not is_result_ty(expected) or expected[2] != mine:
        raise Refuse("try-not-tail")
    term, _ok = _try_tail(elab, ns, inner, expected[1], mine, env)
    return (term, expected)


def _split_child(elab, ns, e, slot, child, ok_ty, err_ty, env):
    """Elaborate strict hole `child` of e in Result mode, case-split on it,
    and elaborate e with the hole replaced by a fresh ref in the Ok arm."""
    ct, cok = _tail(elab, ns, child, None, err_ty, env)
    if ct is None:
        ry = _resolve_hole_ty(elab, ns, e, slot, env)
        if ry is None:
            raise Refuse("fail-no-ok-type")
        ct, cok = _tail(elab, ns, child, ry, err_ty, env)
    fresh = elab.fresh("Hole")
    env2 = dict(env)
    env2[fresh] = (fresh, cok)
    e2 = replace_slot(e, slot, ("ref", [fresh]))
    rt, rok = _tail(elab, ns, e2, ok_ty, err_ty, env2)
    if rt is None:
        return (None, None)
    ev = elab.fresh("Err")
    return (f"case({ct}, [[{fresh}] => {rt}, [{ev}] => {con_result_err(rok, err_ty, ev, ns)}])", rok)


def _is_bare_literal(expr):
    return (expr[0] == "list" and not expr[1]) or expr[0] == "emptymap"


def _tail_join(elab, ns, exprs, envs, ok_ty, err_ty):
    """Tail-elaborate sibling branches (if/match arms); resolve a common ok type.

    Returns (terms, ok) or (None, None) when ok cannot be inferred yet (every
    branch fail-rooted) so the caller can propagate the sentinel."""
    n = len(exprs)
    terms = [None] * n
    oks = [None] * n
    deferred = [False] * n
    for i in range(n):
        if ok_ty is None and _is_bare_literal(exprs[i]):
            deferred[i] = True
            continue
        terms[i], oks[i] = _tail(elab, ns, exprs[i], ok_ty, err_ty, envs[i])
    def _res(ok):
        return ns.resolve_ty(ok, elab.ctx) if ok is not None and hasattr(ns, "resolve_ty") else ok
    resolved = ok_ty
    if resolved is not None and resolved[0] == "?":
        resolved = _res(resolved)
        if resolved[0] == "?":
            resolved = None
    if resolved is None:
        for ok in oks:
            ok = _res(ok)
            if ok is not None and ok[0] != "?":
                if resolved is None:
                    resolved = ok
                else:
                    try:
                        resolved = ns.join_ty(resolved, ok, elab.ctx)
                    except TypeError:
                        resolved = ns.join_ty(resolved, ok)
        if resolved is not None:
            resolved = _res(resolved)
    if resolved is None or resolved[0] == "?":
        return (None, None)
    for i in range(n):
        if deferred[i] or terms[i] is None or oks[i] != resolved:
            terms[i], oks[i] = _tail(elab, ns, exprs[i], resolved, err_ty, envs[i])
        if terms[i] is None:
            raise Refuse("fail-no-ok-type")
    return (terms, resolved)


def _match_arm_env(elab, ns, pat, flds, env):
    """Binder env for one match arm; mirrors Elab.e_match in convert.py."""
    env2 = dict(env)
    binders = []
    if pat[2] is not None:  # bind whole single field
        if len(flds) != 1:
            raise Refuse("match-bind-arity")
        fv = elab.fresh(pat[2])
        binders = [fv]
        env2[pat[2]] = (fv, ("option", flds[0][2]) if flds[0][3] else flds[0][2])
    elif pat[3] is not None:
        fmap = {orig: (fty, opt) for (sn, orig, fty, opt) in flds}
        fmap_sn = {sn: orig for (sn, orig, fty, opt) in flds}
        bindmap = {}
        for (fname, bname) in pat[3]:
            if fname in fmap:
                bindmap[fname] = bname
            elif fname in fmap_sn:
                bindmap[fmap_sn[fname]] = bname
            else:
                raise Refuse(f"match-unknown-field-{fname}")
        for (sn, orig, fty, opt) in flds:
            bn = bindmap.get(orig)
            if bn is None or bn == "_":
                binders.append(elab.fresh("F"))
            else:
                fv = elab.fresh(bn)
                binders.append(fv)
                env2[bn] = (fv, ("option", fty) if opt else fty)
    else:
        binders = [elab.fresh("F") for _ in flds]
    return binders, env2


def _has_marker(ty):
    if ty is None:
        return False
    if ty[0] == "?":
        return True
    if ty[0] in ("list", "set", "option", "shared", "boxed"):
        return _has_marker(ty[1])
    if ty[0] == "map":
        return _has_marker(ty[1]) or _has_marker(ty[2])
    if ty[0] == "result":
        return _has_marker(ty[1]) or _has_marker(ty[2])
    return False


def _tail(elab, ns, e, ok_ty, err_ty, env):
    """Result-mode elaboration. Returns (term, ok_ty_resolved); term is None
    (with ok None) iff e is fail-rooted and ok_ty is unknown (sentinel)."""
    if ok_ty is not None and _has_marker(ok_ty):
        ok_ty = ns.resolve_ty(ok_ty, elab.ctx) if hasattr(ns, "resolve_ty") else ok_ty
        if _has_marker(ok_ty):
            ok_ty = None
    if is_try(e):
        return _try_tail(elab, ns, e[1], ok_ty, err_ty, env)
    if is_fail(e):
        return _fail_tail(elab, ns, e[4], ok_ty, err_ty, env)
    k = e[0]
    if k == "if":
        if contains_tf(e[1]):
            return _split_child(elab, ns, e, "C", e[1], ok_ty, err_ty, env)
        try:
            tc, _ = elab.elab(e[1], ("b", "bool"), env)
        except Refuse as cspo:
            s = str(cspo)
            if "marker" not in s and not s.startswith("render-") and "eq-empty-list" not in s and "field-on-?" not in s:
                raise
            terms, ok = _tail_join(elab, ns, [e[2], e[3]], [env, env], ok_ty, err_ty)
            if terms is None:
                return (None, None)
            tc, _ = elab.elab(e[1], ("b", "bool"), env)
            return (f"( {tc} -> {terms[0]} ; {terms[1]} )", ok)
        terms, ok = _tail_join(elab, ns, [e[2], e[3]], [env, env], ok_ty, err_ty)
        if terms is None:
            return (None, None)
        return (f"( {tc} -> {terms[0]} ; {terms[1]} )", ok)
    if k == "let":
        if contains_tf(e[2]):
            return _split_child(elab, ns, e, "V", e[2], ok_ty, err_ty, env)
        tv, tyv = elab.elab(e[2], None, env)
        var = elab.fresh(e[1])
        env2 = dict(env)
        env2[e[1]] = (var, tyv)
        tb, ok = _tail(elab, ns, e[3], ok_ty, err_ty, env2)
        if tb is None:
            return (None, None)
        return (f"({var} is {tv}, {tb})", ok)
    if k == "match":
        if contains_tf(e[1]):
            return _split_child(elab, ns, e, "S", e[1], ok_ty, err_ty, env)
        sterm, sty = elab.elab(e[1], None, env)
        if sty[0] == "option":
            variants = [("None", []), ("Some", [("v", "v", sty[1], False)])]
        elif is_result_ty(sty):
            variants = [("Ok", [("value", "value", sty[1], False)]),
                        ("Err", [("error", "error", sty[2], False)])]
        elif sty[0] == "named":
            variants = [(pasc, fields) for (_orig, pasc, fields) in ns.variants_of(sty[1])]
        else:
            raise Refuse(f"match-on-{sty}")
        by_ctor = {}
        wild = None
        for pat, body in e[2]:
            if pat[0] == "wild":
                if wild is not None:
                    raise Refuse("match-two-wildcards")
                wild = body
                continue
            hit = None
            for (pasc, _flds) in variants:
                if pat[1] == pasc or ns.pascal(pat[1]) == pasc:
                    hit = pasc
                    break
            if hit is None:
                raise Refuse(f"match-unknown-variant-{pat[1]}")
            if hit in by_ctor:
                raise Refuse("match-duplicate-arm")
            by_ctor[hit] = (pat, body)
        exprs, envs, arm_binders = [], [], []
        for (pasc, flds) in variants:
            if pasc in by_ctor:
                pat, body = by_ctor[pasc]
                binders, env2 = _match_arm_env(elab, ns, pat, flds, env)
            elif wild is not None:
                body = wild
                binders = [elab.fresh("F") for _ in flds]
                env2 = env
            else:
                raise Refuse(f"match-non-exhaustive-{pasc}")
            exprs.append(body)
            envs.append(env2)
            arm_binders.append(binders)
        terms, ok = _tail_join(elab, ns, exprs, envs, ok_ty, err_ty)
        if terms is None:
            return (None, None)
        alt_s = ", ".join("[" + ", ".join(b) + f"] => {t}" for b, t in zip(arm_binders, terms))
        return (f"case({sterm}, [{alt_s}])", ok)
    if k == "op" and e[2] is not None:
        return _tail_binder_op(elab, ns, e, ok_ty, err_ty, env)
    # pure construct (ctor/call/bin/list/...): split the first strict hole
    # that contains try/fail, else delegate to direct elaboration + Ok-wrap.
    for slot, child, kind in _hole_children(e):
        if contains_tf(child):
            if kind == "binop-r-short":
                raise Refuse("try-fail-in-shortcircuit-operand")
            return _split_child(elab, ns, e, slot, child, ok_ty, err_ty, env)
    return _tail_pure(elab, ns, e, ok_ty, err_ty, env)


def _tail_pure(elab, ns, e, ok_ty, err_ty, env):
    # _tail(e) is Result<plain_ty(e), err_ty>: a try-free subtree whose plain
    # type is itself a Result (a bare call of an errors function without try,
    # used strict-hole/match-scrutinee style) is Ok-wrapped as a whole, so the
    # resolved ok type is that Result type. A bare errors call used where a
    # plain type is expected goes through elab(e, ok_ty) and convert() refuses
    # result->plain by name. (Q5's bare-call-as-Result path is direct mode.)
    t, ty = elab.elab(e, ok_ty, env)
    if hasattr(ns, "resolve_ty"):
        ty = ns.resolve_ty(ty, elab.ctx)
        if ok_ty is not None:
            ok_ty = ns.resolve_ty(ok_ty, elab.ctx)
    if _has_marker(ty):
        return (t, ty)  # deferred: _tail_join binds via sibling join or refuses at the top
    if is_result_ty(ty):
        return (con_result_ok(ty, err_ty, t, ns), ty)
    if ok_ty is None:
        return (con_result_ok(ty, err_ty, t, ns), ty)
    t2 = ns.convert(t, ty, ok_ty, elab.ctx)
    return (con_result_ok(ok_ty, err_ty, t2, ns), ok_ty)


def _tail_binder_op(elab, ns, e, ok_ty, err_ty, env):
    _k, name, binder, acc, args = e
    bname, src = binder
    # binder source / fold init are strict holes outside the step closure
    for slot, child, _kind in _hole_children(e):
        if contains_tf(child):
            return _split_child(elab, ns, e, slot, child, ok_ty, err_ty, env)
    step = args[0]
    if not contains_tf(step):
        return _tail_pure(elab, ns, e, ok_ty, err_ty, env)
    if name == "fold":
        return _tail_fold(elab, ns, e, ok_ty, err_ty, env)
    if name == "map":
        return _tail_map(elab, ns, e, ok_ty, err_ty, env)
    if any(is_try(n) for n in _walk_nodes(step)):
        raise Refuse(f"try-in-binder-step-{name}")
    raise Refuse(f"fail-in-binder-step-{name}")


def _walk_nodes(e):
    yield e
    for _slot, child in _all_children(e):
        yield from _walk_nodes(child)


def _tail_fold(elab, ns, e, ok_ty, err_ty, env):
    _k, _name, binder, acc, args = e
    bname, src = binder
    aname, init_e = acc
    sterm, sty = elab.elab(src, None, env)
    sterm, elem = elab.src_array(sterm, sty)
    xv = elab.fresh(bname)
    av = elab.fresh(aname)
    av_r = elab.fresh(aname + "R")
    ev = elab.fresh("Err")
    env2 = dict(env)
    env2[bname] = (xv, elem)
    try:
        iterm, ity = elab.elab(init_e, None, env)
        env2[aname] = (av, ity)
        step_term, _sok = _tail(elab, ns, args[0], ity, err_ty, env2)
    except Refuse:
        marker = ("?", elab.fresh("M"))
        env2[aname] = (av, marker)
        step_term, _sok = _tail(elab, ns, args[0], marker, err_ty, env2)
        if step_term is None:
            raise Refuse("fail-no-ok-type")
        ity = ns.resolve_ty(marker, elab.ctx) if hasattr(ns, "resolve_ty") else _sok
        if ity[0] == "?":
            ity = _sok
            elab.ctx.unif[marker[1]] = ity
        iterm, ity2 = elab.elab(init_e, ity, env)
        iterm = ns.convert(iterm, ity2, ity, elab.ctx)
    rty = ("result", ity, err_ty)
    rty_s = render_ty_r(ity, ns)
    res_s = render_ty_r(rty, ns)
    elem_s = render_ty_r(elem, ns)
    if step_term is None:
        raise Refuse("fail-no-ok-type")
    inner = f"case({av_r}, [[{av}] => {step_term}, [{ev}] => {con_result_err(ity, err_ty, ev, ns)}])"
    fn_s = (f"fn(_, {av_r}, {res_s}, [], arrow({elem_s}, [], {res_s}), "
            f"fn(_, {xv}, {elem_s}, [], {res_s}, {inner}))")
    # ity is the fold's plain type; keep render_ty_r(ity) unused-var parity with
    # convert's fold construction (acc type becomes the Result type).
    _ = rty_s
    term = ns.prim(f"arrFold({elem_s}, {res_s})", [sterm, con_result_ok(ity, err_ty, iterm, ns), fn_s])
    resolved = ok_ty if ok_ty is not None else ity
    if ity != resolved:
        term = result_map_term(ns, term, rty, ("result", resolved, err_ty), elab.ctx)
    return (term, resolved)


def _tail_map(elab, ns, e, ok_ty, err_ty, env):
    _k, _name, binder, _acc, args = e
    bname, src = binder
    sterm, sty = elab.elab(src, None, env)
    sterm, elem = elab.src_array(sterm, sty)
    elem_s = render_ty_r(elem, ns)
    xv = elab.fresh(bname)
    env2 = dict(env)
    env2[bname] = (xv, elem)
    step_term, out_ty = _tail(elab, ns, args[0], None, err_ty, env2)
    if step_term is None:
        raise Refuse("fail-no-ok-type")
    acc_ty = ("list", out_ty)
    rty = ("result", acc_ty, err_ty)
    out_s = render_ty_r(out_ty, ns)
    res_s = render_ty_r(rty, ns)
    av = elab.fresh("Acc")
    av_r = elab.fresh("AccR")
    v = elab.fresh("V")
    ev = elab.fresh("Err")
    ev2 = elab.fresh("Err")
    pushed = con_result_ok(acc_ty, err_ty, ns.prim(f"arrPush({out_s})", [av, v]), ns)
    ok_case = f"case({step_term}, [[{v}] => {pushed}, [{ev}] => {con_result_err(acc_ty, err_ty, ev, ns)}])"
    inner = f"case({av_r}, [[{av}] => {ok_case}, [{ev2}] => {con_result_err(acc_ty, err_ty, ev2, ns)}])"
    fn_s = (f"fn(_, {av_r}, {res_s}, [], arrow({elem_s}, [], {res_s}), "
            f"fn(_, {xv}, {elem_s}, [], {res_s}, {inner}))")
    init = con_result_ok(acc_ty, err_ty, ns.prim(f"arrEmpty({out_s})", []), ns)
    term = ns.prim(f"arrFold({elem_s}, {res_s})", [sterm, init, fn_s])
    resolved = ok_ty if ok_ty is not None else acc_ty
    if acc_ty != resolved:
        term = result_map_term(ns, term, rty, ("result", resolved, err_ty), elab.ctx)
    return (term, resolved)


def elab_tail(elab, e, ok_ty, err_ty, env):
    """Continuation helper: elaborate e as Result<ok_ty, err_ty> (ok_ty may be
    None to infer). Returns (term, ("result", ok_resolved, err_ty)); term is
    None iff the result is fail-rooted with unknown ok (sentinel, see _tail).
    err_ty is a strata-ty tuple, e.g. ("named", "rejection")."""
    ns = _ns(elab)
    term, ok = _tail(elab, ns, e, ok_ty, err_ty, env)
    if term is None:
        return (None, ("result", None, err_ty))
    return (term, ("result", ok, err_ty))


def elab_function_tail(elab, f):
    """Elaborate an errors function's lets+body in Result mode (integration
    point for Elab.elab_function). Returns (term, native_return_ty(f), pvars)
    where pvars are the fresh parameter variables in declaration order."""
    ns = _ns(elab)
    parse = getattr(ns, "parse", None) or _parse
    err_ty = ("named", f["errors"])
    ok_ty = parse_ty(f.get("returns"))
    env = {}
    pvars = []
    for p in f.get("params") or []:
        v = elab.fresh(p["name"])
        env[p["name"]] = (v, parse_ty(p["type"]))
        pvars.append(v)
    lets = f.get("let") or []
    body_e = parse(f.get("body") or "")

    def seq(i, env_i):
        if i >= len(lets):
            t, _ok = _tail(elab, ns, body_e, ok_ty, err_ty, env_i)
            if t is None:
                raise Refuse("fail-no-ok-type")
            if _ok is not None and _has_marker(_ok):
                raise Refuse("marker-unbound-tail")
            return t
        lb = lets[i]
        ast = parse(lb["expr"])
        if contains_tf(ast):
            rt, rok = _tail(elab, ns, ast, None, err_ty, env_i)
            if rt is None:
                raise Refuse("fail-no-ok-type")
            v = elab.fresh(lb["name"])
            ev = elab.fresh("Err")
            env2 = dict(env_i)
            env2[lb["name"]] = (v, rok)
            rest = seq(i + 1, env2)
            return f"case({rt}, [[{v}] => {rest}, [{ev}] => {con_result_err(ok_ty, err_ty, ev, ns)}])"
        tv, tyv = elab.elab(ast, None, env_i)
        v = elab.fresh(lb["name"])
        env2 = dict(env_i)
        env2[lb["name"]] = (v, tyv)
        rest = seq(i + 1, env2)
        return f"({v} is {tv}, {rest})"

    return (seq(0, env), native_return_ty(f), pvars)


# ---------- (e) census ----------
def _walk_frames(e, frames, parent_kind):
    yield e, frames, parent_kind
    k = e[0]
    if k == "bin":
        sc = e[1] in SHORT_OPS
        yield from _walk_frames(e[2], frames + [f"binL:{e[1]}"], "bin")
        yield from _walk_frames(e[3], frames + [f"shortR:{e[1]}" if sc else f"binR:{e[1]}"], "bin")
    elif k == "un":
        yield from _walk_frames(e[2], frames + [f"un:{e[1]}"], "un")
    elif k == "try":
        yield from _walk_frames(e[1], frames + ["try"], "try")
    elif k == "if":
        yield from _walk_frames(e[1], frames + ["ifC"], "if")
        yield from _walk_frames(e[2], frames + ["ifT"], "if")
        yield from _walk_frames(e[3], frames + ["ifE"], "if")
    elif k == "let":
        yield from _walk_frames(e[2], frames + ["letV"], "let")
        yield from _walk_frames(e[3], frames + ["letB"], "let")
    elif k == "list":
        for it in e[1]:
            yield from _walk_frames(it, frames + ["list"], "list")
    elif k == "field":
        yield from _walk_frames(e[1], frames + ["fieldObj"], "field")
    elif k == "ctor":
        for fname, fe in e[2]:
            yield from _walk_frames(fe, frames + [f"ctor:{fname}"], "ctor")
    elif k == "newtype":
        yield from _walk_frames(e[2], frames + ["newtype"], "newtype")
    elif k == "call":
        for a in e[2]:
            yield from _walk_frames(a, frames + [f"callArg:{e[1]}"], "call")
    elif k == "match":
        yield from _walk_frames(e[1], frames + ["mScrut"], "match")
        for pat, b in e[2]:
            pname = pat[1] if pat[0] == "case" else "_"
            yield from _walk_frames(b, frames + [f"mArm:{pname}"], "match")
    elif k == "op":
        _k, name, binder, acc, args = e
        if binder is not None:
            yield from _walk_frames(binder[1], frames + [f"binderSrc:{name}"], "op")
        if acc is not None:
            yield from _walk_frames(acc[1], frames + ["foldInit"], "op")
        for a in args:
            if binder is not None:
                yield from _walk_frames(a, frames + [f"step:{name}"], "op")
            else:
                yield from _walk_frames(a, frames + [f"plainArg:{name}"], "op")


HOLE_PREFIXES = ("ifC", "mScrut", "letV", "ctor:", "callArg:", "binL:", "binR:", "shortR:",
                 "un:", "list", "fieldObj", "newtype", "binderSrc:", "foldInit", "plainArg:")


def _is_hole_frame(fr):
    return any(fr == p or fr.startswith(p) for p in HOLE_PREFIXES)


def _hole_kind(fr):
    if fr.startswith("ctor:"):
        return "ctor-field"
    if fr.startswith("callArg:"):
        return "call-arg"
    if fr.startswith("plainArg:"):
        return "plain-op-arg:" + fr.split(":", 1)[1]
    if fr.startswith("binderSrc:"):
        return "binder-src:" + fr.split(":", 1)[1]
    if fr.startswith("bin"):
        return "binop"
    if fr.startswith("shortR"):
        return "shortcircuit-r"
    if fr.startswith("un:"):
        return "unop"
    return fr


def classify_frames(frames):
    steps = [i for i, fr in enumerate(frames) if fr.startswith("step:")]
    if steps:
        i = steps[-1]
        op = frames[i].split(":", 1)[1]
        holes = [fr for fr in frames[i + 1:] if _is_hole_frame(fr)]
        if holes:
            return f"binder-step-{op}-hole-{_hole_kind(holes[-1])}"
        return f"binder-step-{op}-tail"
    holes = [fr for fr in frames if _is_hole_frame(fr)]
    if not holes:
        return "tail"
    return f"hole-{_hole_kind(holes[-1])}"


def _fail_arg_desc(a, fns):
    if a[0] == "newtype":
        return ".".join(a[1])
    if a[0] == "call":
        callee = fns.get(a[1], {})
        return f"call {a[1]}(->{callee.get('returns')})"
    if a[0] == "ref":
        return "ref " + ".".join(a[1])
    return a[0]


def collect_sites(dump):
    """All fail/try/call-to-errors sites with frame paths. Returns dict of lists."""
    fns = {f["id"]: f for f in dump["functions"]}
    parse = _parse
    if _conv is not None and hasattr(_conv, "parse"):
        parse = _conv.parse
    fails, tries, calls = [], [], []
    okerr_arms = 0
    for f in dump["functions"]:
        srcs = [(f"let:{lb['name']}", lb["expr"]) for lb in f.get("let") or []]
        srcs.append(("body", f.get("body") or ""))
        for where, src in srcs:
            ast = parse(src)
            for e, frames, parent in _walk_frames(ast, [], None):
                if is_fail(e):
                    fails.append({"fn": f["id"], "fn_errors": f.get("errors"), "where": where,
                                  "frames": frames, "class": classify_frames(frames),
                                  "arg": _fail_arg_desc(e[4][0], fns) if e[4] else "<none>",
                                  "arg_node": e[4][0] if e[4] else None})
                elif is_try(e):
                    inner = e[1]
                    callee = inner[1] if inner[0] == "call" else None
                    tries.append({"fn": f["id"], "fn_errors": f.get("errors"), "where": where,
                                  "frames": frames, "class": classify_frames(frames),
                                  "callee": callee,
                                  "callee_errors": fns.get(callee, {}).get("errors") if callee else None,
                                  "inner_kind": inner[0]})
                elif e[0] == "call" and fns.get(e[1], {}).get("errors"):
                    under_try = parent == "try"
                    is_scrut = frames and frames[-1] == "mScrut"
                    if f.get("errors") and fns[e[1]].get("errors") == f.get("errors"):
                        rel = "same-errors"
                    elif f.get("errors"):
                        rel = "diff-errors"
                    else:
                        rel = "no-errors"
                    calls.append({"fn": f["id"], "fn_errors": f.get("errors"), "where": where,
                                  "frames": frames, "class": classify_frames(frames),
                                  "callee": e[1], "callee_errors": fns[e[1]].get("errors"),
                                  "rel": rel,
                                  "use": "try" if under_try else ("match-scrut" if is_scrut else "plain")})
                if e[0] == "match":
                    for pat, _b in e[2]:
                        if pat[0] == "case" and pat[1] in ("Ok", "Err"):
                            okerr_arms += 1
    return {"fails": fails, "tries": tries, "calls": calls, "okerr_arms": okerr_arms, "fns": fns}


def fn_verdict(fn_id, sites):
    """Errors-mechanism coverage verdict for one function (not whole-fn
    translatability: other convert.py refusals may still apply)."""
    own = [s for s in sites["fails"] + sites["tries"] if s["fn"] == fn_id]
    reasons = []
    binder_rewrites = 0
    for s in own:
        cls = s["class"]
        if cls.startswith("binder-step-"):
            op = cls.split("-")[2]
            if op in ("fold", "map"):
                binder_rewrites += 1
            else:
                kind = "try" if s in sites["tries"] else "fail"
                reasons.append(f"{kind}-in-binder-step-{op}")
        elif "shortcircuit" in cls:
            reasons.append("try-fail-in-shortcircuit-operand")
    if reasons:
        return f"REFUSED:{reasons[0]}"
    if binder_rewrites:
        return f"COVERED(binder-fold/map-rewrite x{binder_rewrites})"
    if own:
        return "COVERED(tail/strict-hole)"
    return "COVERED(no-fail-no-try)"


def census_lines(dump=None, std_path=None):
    if dump is None:
        dump = json.load(open(DUMP, encoding="utf-8"))
    parse = _parse or (_conv.parse if _conv is not None else None)
    types = {t["id"]: t for t in dump["types"]}
    fns = {f["id"]: f for f in dump["functions"]}
    sites = collect_sites(dump)
    lines = []
    add = lines.append
    errors_fns = [f for f in dump["functions"] if f.get("errors")]
    add("WG-6885 census: Strata declared-errors functions, fail/try/call sites")
    add(f"functions total: {len(dump['functions'])}; with errors field: {len(errors_fns)}")
    add(f"types total: {len(dump['types'])}")
    add("")
    add("== errors field values ==")
    by_err = collections.Counter(f["errors"] for f in errors_fns)
    for err_id, n in by_err.most_common():
        t = types.get(err_id)
        if t is None:
            add(f"{err_id}: {n} fns; NOT IN TYPES")
            continue
        vs = []
        for v in t.get("variants") or []:
            fields = ", ".join(f"{fld['name']}: {fld['type']}" for fld in v.get("fields") or [])
            vs.append(f"{v['name']}({fields})" if fields else f"{v['name']}()")
        add(f"{err_id}: {n} fns; kind={t.get('kind')}; variants: {' | '.join(vs)}")
    all_union = all(types.get(e, {}).get("kind") == "union" for e in by_err)
    add(f"every errors value is a type id in TYPES of kind union: {all_union}")
    add(f"any fn returns text contains 'result<': {any('result<' in (f.get('returns') or '') for f in dump['functions'])}")
    add(f"any param type contains 'result<': {any('result<' in p['type'] for f in dump['functions'] for p in f.get('params') or [])}")
    add(f"type id 'result' exists (collision with $Result): {'result' in types}")
    sp = std_path or (TEMP / "std.nl")
    if sp and pathlib.Path(sp).exists():
        add(f"std.nl contains 'Result': {'Result' in pathlib.Path(sp).read_text(encoding='utf-8')}")
    add("")
    add("== site totals ==")
    add(f"fail sites: {len(sites['fails'])}")
    for cls, n in collections.Counter(s["class"] for s in sites["fails"]).most_common():
        add(f"  {n:4d} fail {cls}")
    add(f"try sites: {len(sites['tries'])}")
    for cls, n in collections.Counter(s["class"] for s in sites["tries"]).most_common():
        add(f"  {n:4d} try {cls}")
    add(f"calls to errors functions: {len(sites['calls'])}")
    for key, n in collections.Counter((s["rel"], s["use"]) for s in sites["calls"]).most_common():
        add(f"  {n:4d} call rel={key[0]} use={key[1]}")
    for cls, n in collections.Counter(s["class"] for s in sites["calls"]).most_common():
        add(f"  {n:4d} call {cls}")
    add(f"Ok/Err match arms: {sites['okerr_arms']}")
    bad_try = [s for s in sites["tries"] if s["inner_kind"] != "call" or s["callee_errors"] != s["fn_errors"]]
    add(f"try sites whose inner is not a same-errors call: {len(bad_try)} {bad_try[:3]}")
    add(f"try/fail sites in no-errors functions: "
        f"{sum(1 for s in sites['tries'] if not s['fn_errors']) + sum(1 for s in sites['fails'] if not s['fn_errors'])}")
    mm = []
    for s in sites["fails"]:
        a = s["arg_node"]
        exp = s["fn_errors"]
        if a is not None and a[0] == "newtype" and a[1][0] != exp:
            mm.append(s)
        if a is not None and a[0] == "call" and fns[a[1]].get("returns") != exp:
            mm.append(s)
    add(f"fail sites whose argument head does not match the fn errors type: {len(mm)}")
    add("")
    add("== per errors-function verdicts (errors mechanism only) ==")
    verdicts = collections.Counter()
    for f in sorted(errors_fns, key=lambda x: x["id"]):
        v = fn_verdict(f["id"], sites)
        verdicts[v.split("(")[0].split(":")[0]] += 1
        nf = sum(1 for s in sites["fails"] if s["fn"] == f["id"])
        nt = sum(1 for s in sites["tries"] if s["fn"] == f["id"])
        nc = sum(1 for s in sites["calls"] if s["fn"] == f["id"])
        add(f"{f['id']}\terrors={f['errors']}\treturns={f.get('returns')}\tfail={nf}\ttry={nt}\tcalls-to-errors={nc}\t{v}")
    for k, n in verdicts.most_common():
        add(f"verdict {k}: {n}")
    add("")
    add("== match-scrutinee calls to errors functions (no try; matched Ok/Err) ==")
    for s in sites["calls"]:
        if s["use"] == "match-scrut":
            add(f"{s['fn']}\tfn_errors={s['fn_errors']}\tcallee={s['callee']}\tcallee_errors={s['callee_errors']}\t{s['where']}\t{s['class']}")
    add("")
    add("== every fail site ==")
    for s in sites["fails"]:
        add(f"{s['fn']}\t{s['where']}\t{s['class']}\targ={s['arg']}\tframes={'/'.join(s['frames'])}")
    add("")
    add("== every try site ==")
    for s in sites["tries"]:
        add(f"{s['fn']}\t{s['where']}\t{s['class']}\tcallee={s['callee']}\tframes={'/'.join(s['frames'])}")
    add("")
    add("== every call to an errors function ==")
    for s in sites["calls"]:
        add(f"{s['fn']}\t{s['where']}\t{s['rel']}/{s['use']}\t{s['class']}\tcallee={s['callee']}\tframes={'/'.join(s['frames'])}")
    return lines


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    if "--selftest" in argv:
        return selftest()
    dump_path = DUMP
    out_path = HERE / "census.txt"
    for a in argv:
        if a.endswith(".json"):
            dump_path = pathlib.Path(a)
        elif a.endswith(".txt"):
            out_path = pathlib.Path(a)
    dump = json.load(open(dump_path, encoding="utf-8"))
    text = "\n".join(census_lines(dump)) + "\n"
    out_path.write_text(text, encoding="utf-8")
    sites = collect_sites(dump)
    print(f"errors fns {sum(1 for f in dump['functions'] if f.get('errors'))}, "
          f"fail {len(sites['fails'])}, try {len(sites['tries'])}, calls-to-errors {len(sites['calls'])}")
    print(f"wrote {out_path}")
    return 0


# ---------- selftest (in-memory only; monkeypatches a copy of Elab dispatch) ----------
def selftest():
    if _conv is None:
        print("selftest: convert.py not importable, skipping")
        return 1
    Elab = _conv.Elab
    orig_call = Elab.e_call
    orig_op = Elab.e_op
    orig_try = Elab.e_try

    def e_call2(self, e, expected, env):
        name, args = e[1], e[2]
        f = _conv.FNS.get(name)
        if f is None:
            raise Refuse(f"call-unknown-{name}")
        params = f.get("params") or []
        if len(args) != len(params):
            raise Refuse(f"call-arity-{name}")
        terms = []
        for arg, p in zip(args, params):
            pty = _conv.parse_ty(p["type"])
            tt, tyv = self.elab(arg, pty, env)
            terms.append(_conv.convert(tt, tyv, pty, self.ctx))
        rty = native_return_ty(f)
        term = _conv.app(_conv.ref_typed(f"strata.fn.{_conv.snake(name)}", []), *terms) if terms else _conv.ref_typed(f"strata.fn.{_conv.snake(name)}", [])
        if expected is not None:
            if is_result_ty(rty):
                term = convert_to_result(_conv, term, rty, expected, self.ctx) if expected != rty else term
            else:
                term = _conv.convert(term, rty, expected, self.ctx)
            rty = expected
        return (term, rty)

    def e_op2(self, e, expected, env):
        if e[1] == "fail":
            return elab_fail(self, e[4], expected, env)
        return orig_op(self, e, expected, env)

    Elab.e_call = e_call2
    Elab.e_op = e_op2
    Elab.e_try = lambda self, e, expected, env: elab_try(self, e, expected, env)
    failures = []

    def check(name, cond, extra=""):
        print(f"{'ok  ' if cond else 'FAIL'} {name} {extra}")
        if not cond:
            failures.append(name)

    try:
        # unit: fail
        fake = {"id": "test-fn", "errors": "plain-error", "returns": "string", "params": [], "let": [], "body": ""}
        el = Elab(fake)
        term, ty = elab_fail(el, [("newtype", ["plain-error", "message"], ("str", "boom"))],
                             ("result", ("b", "string"), ("named", "plain-error")), {})
        check("elab_fail Err term", "'Err'" in term and "PlainError" in term and ty[0] == "result", term[:120])
        # unit: native sig + decl
        check("result_type_decl", result_type_decl().startswith("type $Result(A, E) :: Ok(value: A) | Err(error: E)."))
        fn_lr = _conv.FNS["lookup-record"]
        check("native_return_ty", native_return_ty(fn_lr) == ("result", ("option", ("named", "record")), ("named", "rejection")))
        check("render result", render_ty_r(native_return_ty(fn_lr), _conv) ==
              "adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.Rejection, [])])")
        # unit: try tail (eta)
        el2 = Elab({"id": "test-try", "errors": "rejection", "returns": "option<record>", "params": [], "let": [], "body": ""})
        env = {"tenant": ("T1", ("named", "tenant-state")), "coverage": ("C1", ("named", "coverage")),
               "object": ("O1", ("named", "object-type-id")), "id": ("I1", ("named", "record-id"))}
        inner = ("call", "lookup-record", [("ref", ["tenant"]), ("ref", ["coverage"]), ("ref", ["object"]), ("ref", ["id"])])
        term2, ty2 = elab_try(el2, inner, ("result", ("option", ("named", "record")), ("named", "rejection")), env)
        check("elab_try tail", "lookup_record" in term2 and ty2[0] == "result", term2[:120])
        # unit: fail-not-tail / try-not-tail refusals
        for nm, fncall in [("fail-not-tail", lambda: elab_fail(el, [("str", "x")], ("b", "string"), {})),
                           ("try-not-tail", lambda: elab_try(el2, inner, ("option", ("named", "record")), env))]:
            try:
                fncall()
                check(nm, False, "no refusal")
            except Refuse as r:
                check(nm, str(r) == nm, str(r))
        # real fns via elab_function_tail (may refuse for unrelated convert
        # limits such as format; those are reported, not hidden)
        for fid in ["lookup-record", "kernel-transition", "validate-record", "redact-rows",
                    "create-record", "execute-decide", "stored", "coerce-mutation"]:
            f = _conv.FNS[fid]
            elx = Elab(f)
            try:
                t, rty, _pv = elab_function_tail(elx, f)
                # eta-try tails (kernel-transition) are the bare call term, whose
                # type is Result; other tails contain an explicit Ok/Err con.
                check(f"elab_function_tail {fid}",
                      ("strata.types.Result" in t or "strata.fn." in t) and rty == native_return_ty(f), t[:100])
            except Refuse as r:
                print(f"info {fid} refused: {r}")
                check(f"elab_function_tail {fid} (refused-nonerrors)", "try" not in str(r) and "fail" not in str(r), str(r))
    finally:
        Elab.e_call = orig_call
        Elab.e_op = orig_op
        Elab.e_try = orig_try
    print("selftest failures:", failures)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
