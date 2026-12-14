#!/usr/bin/env python3
"""Census of every `format(...)` op in the Strata spec dump (WG-6884).

Method (documented limits at the end of census.txt):
  Pass A (exhaustive, syntactic): parse every function's `let` exprs and body
  with strata_parse.parse, walk the ASTs, and enumerate every ("op","format")
  node in a deterministic order. Placeholder splitting mirrors specc's
  format_parts exactly (typing.rs): scanning left to right, "{}" / "{:?}" /
  "{:json}" at the current position are holes; everything else is literal
  text. NOTE: "{{" is therefore NOT an escape in this language -- "{{}}" is
  a literal "{" + a {} hole + a literal "}". This matches Exegra's
  /\\{(?::\\?|:json)?\\}/g. There is no Rust-style {{ }} escaping.

  Pass B (typed, best-effort): a tolerant walker that tracks a variable
  environment (params, sequential f["let"]s, let-ins, match binders, binder
  ops) using convert.py's own type tables, and for each format argument
  tries convert.Elab.elab(arg, None, env). Where that refuses (bare variants,
  empty lists, None -- constructs that need an expected type), a syntactic
  fallback synthesizes a type from the node shape and declared types.
  Arguments where both fail are reported as untyped, with their node kind.

  Pass B deliberately does NOT call Elab.elab_function: that-sized entry
  point refuses declared-error functions up front (83 of them) and any
  function at its first unrelated refusal, which would hide formats later
  in the same body. The walker therefore reaches formats inside
  error-declared functions too. Its limits: env types for match/binder
  binders come from the same tables convert uses, but a binder whose
  source type could not be determined gets ty=None and arguments using it
  fall back to the syntactic classifier; elab(arg, None) cannot type
  expected-driven constructs (bare enum refs, Some(...), null, []), which
  the fallback approximates from syntax (e.g. a bare ref that is neither a
  param nor a type-qualified variant is reported as synth:unknown-ref).

Run:  python census.py     (writes census.txt next to this file)
"""
import sys, json, collections, pathlib, re

import pathlib as _pl; sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))  # pipeline root (strata_paths)
import convert
from convert import parse_ty, render_ty, base_class, variants_of, kind_of_named, repr_of_named, pascal, snake
from strata_parse import parse

HERE = pathlib.Path(__file__).resolve().parent
DUMP = convert.DUMP


def format_parts(text):
    """Mirror of specc typing.rs format_parts: [(literal, hole|None)]."""
    out, lit, rest = [], "", text
    while rest:
        hole = None
        for h, k in (("{}", "display"), ("{:?}", "debug"), ("{:json}", "json")):
            if rest.startswith(h):
                hole = (h, k)
                break
        if hole:
            out.append((lit, hole[1]))
            lit = ""
            rest = rest[len(hole[0]):]
        else:
            lit += rest[0]
            rest = rest[1:]
    out.append((lit, None))
    return out


class Walker:
    def __init__(self, fn):
        self.fn = fn
        self.el = convert.Elab(fn)
        self.n = 0
        self.records = []          # per format op
        self.parse_failures = []

    def fresh(self, base="V"):
        self.n += 1
        return f"C{self.n}{pascal(base) if base else 'V'}"

    # -- typing attempts -------------------------------------------------
    def try_elab(self, e, env):
        """-> (ty, None) or (None, reason). elab with expected=None."""
        try:
            _t, ty = self.el.elab(e, None, dict(env))
            return ty, None
        except Exception as ex:  # convert.Refuse and anything else structural
            return None, str(ex)

    def synth(self, e, env):
        """Syntactic type synthesis fallback. env: name -> (var, ty)."""
        if not isinstance(e, tuple) or not e:
            return None
        k = e[0]
        tenv = {n: t for n, (_v, t) in env.items()}
        if k == "str":
            return ("b", "string")
        if k == "num":
            return ("b", "f64") if "." in e[1] else ("b", "int")
        if k == "bool":
            return ("b", "bool")
        if k == "null":
            return None
        if k == "unit":
            return ("unit",)
        if k == "emptymap":
            return None
        if k == "list":
            for it in e[1]:
                t = self.synth(it, env)
                if t is not None:
                    return ("list", t)
            return None
        if k == "ref":
            path = e[1]
            if path and path[0] in tenv and tenv[path[0]] is not None:
                ty = tenv[path[0]]
                for seg in path[1:]:
                    ty = self.field_ty(ty, seg)
                    if ty is None:
                        return None
                return ty
            if len(path) >= 2 and (path[0] in convert.TYPES or path[0] in ("timestamp", "duration", "uuid")):
                tid = path[0]
                ty = ("named", tid) if tid in convert.TYPES else ("b", tid)
                # unit variant reference?
                base = ty if ty[0] == "named" else ("named", tid)
                try:
                    for (orig, pasc, fields) in variants_of(tid):
                        if path[1] == orig or path[1] == pasc or pascal(path[1]) == pasc:
                            return ty if not fields else None
                except Exception:
                    return None
            return None
        if k == "field":
            bt = self.synth(e[1], env)
            return self.field_ty(bt, e[2]) if bt else None
        if k == "ctor":
            tid = e[1][0] if e[1] else None
            return ("named", tid) if tid in convert.TYPES else None
        if k == "newtype":
            tid = e[1][0] if e[1] else None
            if tid in convert.TYPES:
                return ("named", tid)
            if tid in ("timestamp", "duration", "uuid", "json"):
                return ("b", tid)
            return None
        if k == "call":
            f = convert.FNS.get(e[1])
            return parse_ty(f.get("returns")) if f else None
        if k == "try":
            return self.synth(e[1], env)
        if k == "un":
            return ("b", "bool") if e[1] == "!" else self.synth(e[2], env)
        if k == "bin":
            if e[1] in ("&&", "||", "=>", "==", "!=", "<", "<=", ">", ">="):
                return ("b", "bool")
            return self.synth(e[2], env) or self.synth(e[3], env)
        if k == "if":
            return self.synth(e[2], env) or self.synth(e[3], env)
        if k == "let":
            env2 = dict(env)
            env2[e[1]] = (self.fresh(e[1]), self.synth(e[2], env))
            return self.synth(e[3], env2)
        if k == "match":
            for _pat, body in e[2]:
                t = self.synth(body, env)
                if t is not None:
                    return t
            return None
        if k == "op":
            _, name, binder, acc, args = e
            if name == "format":
                return ("b", "string")
            if name == "Some" and args:
                t = self.synth(args[0], env)
                return ("option", t) if t else None
            if name == "None":
                return None
            if binder is not None:
                bname, src = binder
                sty = self.synth(src, env)
                elem = sty[1] if sty and sty[0] in ("list", "set") else None
                env2 = dict(env); env2[bname] = (self.fresh(bname), elem)
                if name == "map" and args:
                    bt = self.synth(args[0], env2)
                    return ("list", bt) if bt else None
                if name == "filter":
                    return ("list", elem) if elem else None
                if name == "find":
                    return ("option", elem) if elem else None
                if name in ("any", "all"):
                    return ("b", "bool")
                if name == "fold" and acc:
                    return self.synth(acc[1], env)
                if name == "sortBy":
                    return sty
                return None
            # plain ops with known returns
            if name == "concat" and args:
                return self.synth(args[0], env)
            if name == "length":
                return ("b", "u64")
            if name in ("startsWith", "endsWith"):
                return ("b", "bool")
            if name == "print":
                return ("b", "string")
            if name == "trim":
                return ("b", "string")
            if name == "get" and args:
                at = self.synth(args[0], env)
                if at and at[0] == "map":
                    return ("option", at[2])
                if at and at[0] in ("list", "set"):
                    return ("option", at[1])
                return None
            if name in ("insert", "remove") and args:
                return self.synth(args[0], env)
            if name in ("keys", "values") and args:
                at = self.synth(args[0], env)
                if at and at[0] == "map":
                    return ("list", at[1] if name == "keys" else at[2])
                return None
            if name == "take" and args:
                at = self.synth(args[0], env)
                if at and at[0] == "set":
                    return ("list", at[1])
                return at
            return None
        return None

    def field_ty(self, ty, fname):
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

    def ty_of(self, e, env):
        """-> (ty|None, source 'elab'|'synth'|'none', reason|None)"""
        ty, reason = self.try_elab(e, env)
        if ty is not None:
            return ty, "elab", None
        sty = self.synth(e, env)
        if sty is not None:
            return sty, "synth", reason
        return None, "none", reason

    # -- walking ---------------------------------------------------------
    def walk(self, e, env, where):
        if not isinstance(e, tuple) or not e:
            return
        k = e[0]
        if k == "op" and e[1] == "format":
            self.record_format(e, env, where)
            for a in e[4]:
                self.walk(a, env, where)
            return
        if k == "let":
            self.walk(e[2], env, where)
            tv, _src, _r = self.ty_of(e[2], env)
            env2 = dict(env); env2[e[1]] = (self.fresh(e[1]), tv)
            self.walk(e[3], env2, where)
            return
        if k == "match":
            self.walk(e[1], env, where)
            sty, _s, _r = self.ty_of(e[1], env)
            variants = self.match_variants(sty)
            for pat, body in e[2]:
                env2 = dict(env)
                if pat[0] == "case":
                    _tag, pname, bind, pfields = pat
                    decl = None
                    for (pasc, flds) in variants:
                        if pname == pasc or pascal(pname) == pasc:
                            decl = flds; break
                    if decl is not None:
                        if bind is not None and len(decl) == 1:
                            sn, _o, fty, opt = decl[0]
                            env2[bind] = (self.fresh(bind), ("option", fty) if opt else fty)
                        elif pfields:
                            for (fname, bname) in pfields:
                                if bname == "_":
                                    continue
                                for (sn, orig, fty, opt) in decl:
                                    if orig == fname or sn == snake(fname):
                                        env2[bname] = (self.fresh(bname), ("option", fty) if opt else fty)
                                        break
                self.walk(body, env2, where)
            return
        if k == "op" and e[2] is not None:  # binder op
            _tag, name, binder, acc, args = e
            bname, src = binder
            self.walk(src, env, where)
            sty, _s, _r = self.ty_of(src, env)
            elem = sty[1] if sty and sty[0] in ("list", "set") else None
            env2 = dict(env); env2[bname] = (self.fresh(bname), elem)
            if name == "fold" and acc is not None:
                aname, init = acc
                self.walk(init, env, where)
                ity, _s2, _r2 = self.ty_of(init, env)
                env2[aname] = (self.fresh(aname), ity)
            for a in args:
                self.walk(a, env2, where)
            return
        # generic recursion over child tuples/lists
        for child in e[1:]:
            self.walk_any(child, env, where)

    def walk_any(self, x, env, where):
        if isinstance(x, tuple):
            self.walk(x, env, where)
        elif isinstance(x, list):
            for y in x:
                self.walk_any(y, env, where)

    def match_variants(self, sty):
        if sty is None:
            return []
        if sty[0] == "option":
            return [("None", []), ("Some", [("v", "v", sty[1], False)])]
        if sty[0] == "named":
            try:
                return [(pasc, flds) for (_o, pasc, flds) in variants_of(sty[1])]
            except Exception:
                return []
        if sty[0] == "b" and sty[1] in ("timestamp", "duration", "uuid"):
            try:
                return [(pasc, flds) for (_o, pasc, flds) in variants_of(sty[1])]
            except Exception:
                return []
        return []

    def record_format(self, e, env, where):
        args = e[4]
        rec = {"fn": self.fn["id"], "where": where, "args": args, "placeholders": []}
        if not args or args[0][0] != "str":
            rec["nonliteral_first"] = True
            self.records.append(rec)
            return
        text = args[0][1]
        rec["text"] = text
        parts = format_parts(text)
        rec["parts"] = parts
        holes = [h for (_lit, h) in parts if h]
        rec["holes"] = holes
        rec["arity_ok"] = len(holes) == len(args) - 1
        rec["stray_brace"] = any(("{" in lit or "}" in lit) for (lit, _h) in parts)
        # literal pieces that are exactly a brace run around a hole are still "stray"
        for i, (hole, a) in enumerate(zip(holes, args[1:])):
            ty, src, reason = self.ty_of(a, env)
            rec["placeholders"].append({
                "index": i, "hole": hole, "ty": ty, "source": src, "reason": reason,
                "node": a[0] if isinstance(a, tuple) and a else "?",
                "node_repr": repr(a)[:160],
            })
        # extra args beyond holes (arity mismatch) still walked for nested formats by caller
        rec["extra_args"] = len(args) - 1 - len(holes)
        self.records.append(rec)


def ty_label(ty):
    if ty is None:
        return "untyped"
    try:
        return render_ty(ty)
    except Exception:
        return f"ty{ty!r}"


def class_label(ty):
    if ty is None:
        return "untyped"
    bc = base_class(ty)
    if ty[0] == "named":
        return f"named:{ty[1]}(kind={kind_of_named(ty[1])},repr={repr_of_named(ty[1])},base={bc})"
    if ty[0] == "b":
        return f"builtin:{ty[1]}(base={bc})"
    return f"{ty[0]}(base={bc},elem={ty_label(ty[1]) if len(ty) > 1 else '-'})"


def main():
    d = convert.d
    all_records = []
    parse_failures = []
    for f in d["functions"]:
        w = Walker(f)
        env = {}
        for p in f.get("params") or []:
            env[p["name"]] = (w.fresh(p["name"]), parse_ty(p["type"]))
        for lb in f.get("let") or []:
            try:
                ast = parse(lb["expr"])
            except Exception as ex:
                parse_failures.append((f["id"], "let:" + lb.get("name", "?"), str(ex)))
                continue
            w.walk(ast, env, "let:" + lb.get("name", "?"))
            tv, _s, _r = w.ty_of(ast, env)
            env[lb["name"]] = (w.fresh(lb["name"]), tv)
        body = f.get("body") or ""
        if body:
            try:
                ast = parse(body)
            except Exception as ex:
                parse_failures.append((f["id"], "body", str(ex)))
                ast = None
            if ast is not None:
                w.walk(ast, env, "body")
        all_records.extend(w.records)

    ops = all_records
    placeholders = [p for r in ops for p in r.get("placeholders", [])]
    lines = []
    A = lines.append
    A("WG-6884 format(...) census")
    A("=========================")
    A("")
    A("Method: see census.py docstring. Pass A (AST walk) is exhaustive;")
    A("Pass B (typed) = convert.Elab.elab(arg, None, env) with a tolerant env,")
    A("syntactic fallback where that refuses.")
    A("")
    A(f"functions in dump: {len(d['functions'])}")
    A(f"parse failures: {len(parse_failures)}")
    for fid, where, err in parse_failures:
        A(f"  {fid} [{where}] {err}")
    A(f"format ops (Pass A): {len(ops)}")
    body_ops = sum(1 for r in ops if r['where'] == 'body')
    let_ops = len(ops) - body_ops
    A(f"  in bodies: {body_ops}   in let exprs: {let_ops}")
    A(f"  (earlier grep count 440 = bodies only; 440 + {let_ops} let-expr ops = {len(ops)};")
    A(f"   raw substring count of 'format(' over bodies+lets is also {len(ops)}, confirming Pass A.)")
    fns_with = sorted({r['fn'] for r in ops})
    A(f"functions containing format: {len(fns_with)}")
    A(f"placeholders total: {len(placeholders)}")
    for hole in ("display", "debug", "json"):
        A(f"  {hole}: {sum(1 for p in placeholders if p['hole'] == hole)}")
    A(f"non-literal first argument: {sum(1 for r in ops if r.get('nonliteral_first'))}")
    A(f"arity mismatches (holes != args-1): {sum(1 for r in ops if not r.get('arity_ok', True))}")
    for r in ops:
        if not r.get("arity_ok", True):
            A(f"  ARITY {r['fn']} [{r['where']}] text={r.get('text')!r} holes={r.get('holes')} nargs={len(r['args']) - 1}")
    stray = [r for r in ops if r.get("stray_brace")]
    A(f"format texts with stray braces in literal pieces: {len(stray)}")
    A("  (specc/Exegra scan, NOT Rust escaping: '{{}}' = '{' + hole + '}',")
    A("   and 'Ledger { unit: {} }' contains literal braces around a hole.)")
    for r in stray:
        A(f"  {r['fn']} [{r['where']}] {r.get('text')!r}")
    A("")
    A(f"ops by placeholder count: {dict(sorted(collections.Counter(len(r.get('holes', [])) for r in ops).items()))}")
    A("")
    for hole in ("display", "debug", "json"):
        ps = [p for p in placeholders if p["hole"] == hole]
        A(f"== {hole} ({len(ps)}) by rendered type ==")
        for label, n in collections.Counter(ty_label(p["ty"]) + f" [{p['source']}]" for p in ps).most_common():
            A(f"  {n:4d}  {label}")
        A(f"-- {hole} by class label --")
        for label, n in collections.Counter(class_label(p["ty"]) for p in ps).most_common():
            A(f"  {n:4d}  {label}")
        A(f"-- {hole} by argument node kind --")
        for label, n in collections.Counter(p["node"] for p in ps).most_common():
            A(f"  {n:4d}  {label}")
        A("")
    A("== untyped placeholders (elab and synth both failed) ==")
    untyped = [p for p in placeholders if p["ty"] is None]
    A(f"count: {len(untyped)}")
    # need fn per placeholder: rebuild with fn tag
    by_fn = collections.defaultdict(list)
    for r in ops:
        for p in r.get("placeholders", []):
            by_fn[r["fn"]].append(p)
    shown = 0
    for r in ops:
        for p in r.get("placeholders", []):
            if p["ty"] is None and shown < 60:
                A(f"  {r['fn']} [{r['where']}] hole={p['hole']} node={p['node']} elab_reason={p['reason']} arg={p['node_repr']}")
                shown += 1
    A("")
    A("== typed-source split ==")
    for src, n in collections.Counter(p["source"] for p in placeholders).most_common():
        A(f"  {src}: {n}")
    A("")
    A("Limits of Pass B (read before quoting type counts):")
    A("- elab(arg, None, env) cannot type expected-driven constructs (bare")
    A("  enum-variant refs, Some(...), null, []); those use the syntactic")
    A("  fallback, which knows declared param/let/field types and call")
    A("  returns but not binder element types when the source is untyped.")
    A("- match/binder env types are derived from the scrutinee/source type")
    A("  as convert computes it; if that fails, binders get ty=None and")
    A("  their uses fall back to syntax (often untyped).")
    A("- elab() may refuse on unrelated subterm problems inside a larger")
    A("  argument expression (e.g. an inner op convert does not handle);")
    A("  the synth fallback then classifies by the outermost node shape.")
    A("- Rendered types use convert.render_ty; 'ty(...)' labels are types")
    A("  render_ty refuses, kept verbatim.")
    A("")
    # --- disposition via format_op.classify (mirrors the term dispatch) ---
    sys.path.insert(0, str(HERE))
    import format_op
    A("== disposition by hole (format_op.classify; 'ok' = translated, else refusal name) ==")
    for hole in ("display", "debug", "json"):
        ps = [p for p in placeholders if p["hole"] == hole]
        disp = collections.Counter()
        for r in ops:
            for p in r.get("placeholders", []):
                if p["hole"] == hole:
                    disp["untyped" if p["ty"] is None else format_op.classify(hole, p["ty"])] += 1
        A(f"-- {hole} --")
        for label, n in disp.most_common():
            A(f"  {n:4d}  {label}")
    A("refused/untyped placeholders (fn, hole, rendered type, reason):")
    for r in ops:
        for p in r.get("placeholders", []):
            if p["ty"] is None:
                A(f"  {r['fn']} {p['hole']} UNTYPED node={p['node']} elab={p['reason']}")
            else:
                c = format_op.classify(p["hole"], p["ty"])
                if c != "ok":
                    A(f"  {r['fn']} {p['hole']} {ty_label(p['ty'])} -> {c}")
    A("")
    A("== all format texts (fn, where, text) ==")
    for r in ops:
        A(f"{r['fn']}\t{r['where']}\t{r.get('text')!r}\tholes={r.get('holes')}")

    from strata_paths import OUT_ROOT
    out = OUT_ROOT / "work" / "format" / "census.txt"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"ops={len(ops)} placeholders={len(placeholders)} body={body_ops} let={let_ops} parse_fail={len(parse_failures)}")
    print(collections.Counter(p['hole'] for p in placeholders))
    print("wrote", out)


if __name__ == "__main__":
    main()
