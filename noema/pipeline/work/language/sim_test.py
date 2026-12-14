#!/usr/bin/env python3
"""Offline simulation of the generated lang_* helpers (WG-6882 child task).

Parses language_op's emitted .nl helper texts and evaluates them with a
small Python interpreter for the term subset they use, then checks
eval/check/print behaviour against the kernel semantics
(crates/spec-compiler-language-fixture/tests/kernel-cases.json and
tenant_rule_language.rs). This is a test harness only; it is not part
of the translator. Run: python sim_test.py
"""
import sys

import pathlib as _pl
sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))
sys.path.insert(0, str(_pl.Path(__file__).resolve().parent))
import convert
import language_op as L

# ---------------------------------------------------------------- parser
class P:
    def __init__(self, s):
        self.s = s
        self.i = 0
        self.n = len(s)

    def ws(self):
        while self.i < self.n and self.s[self.i] in " \t\n":
            self.i += 1

    def peek(self, tok):
        self.ws()
        return self.s.startswith(tok, self.i)

    def eat(self, tok):
        self.ws()
        assert self.s.startswith(tok, self.i), f"expected {tok!r} at {self.i}: {self.s[self.i:self.i+60]!r}"
        self.i += len(tok)

    def ident(self):
        self.ws()
        j = self.i
        while j < self.n and (self.s[j].isalnum() or self.s[j] in "_.$"):
            j += 1
        t = self.s[self.i:j]
        self.i = j
        return t

    def skip_balanced(self, oc, cc):
        # assumes current char is oc; consume through matching cc
        depth = 0
        while self.i < self.n:
            c = self.s[self.i]
            if c == '"':
                self.i += 1
                while self.i < self.n:
                    if self.s[self.i] == "\\":
                        self.i += 2; continue
                    if self.s[self.i] == '"':
                        break
                    self.i += 1
            elif c == oc:
                depth += 1
            elif c == cc:
                depth -= 1
                self.i += 1
                if depth == 0:
                    return
                continue
            self.i += 1
        raise AssertionError("unbalanced skip")

    def read_until_top_comma(self):
        # returns text up to ',' at depth 0 (consumes the comma not included)
        start = self.i
        depth_p = depth_b = 0
        while self.i < self.n:
            c = self.s[self.i]
            if c == '"':
                self.i += 1
                while self.i < self.n:
                    if self.s[self.i] == "\\":
                        self.i += 2; continue
                    if self.s[self.i] == '"':
                        break
                    self.i += 1
            elif c == "(":
                depth_p += 1
            elif c == ")":
                if depth_p == 0:
                    break
                depth_p -= 1
            elif c == "[":
                depth_b += 1
            elif c == "]":
                depth_b -= 1
            elif c == "," and depth_p == 0 and depth_b == 0:
                t = self.s[start:self.i]
                self.i += 1
                return t
            self.i += 1
        return self.s[start:self.i]

    def string_lit(self):
        self.ws()
        assert self.s[self.i] == '"'
        self.i += 1
        out = []
        while True:
            c = self.s[self.i]
            if c == "\\":
                nxt = self.s[self.i + 1]
                out.append({"n": "\n", "r": "\r", "t": "\t", '"': '"', "\\": "\\"}.get(nxt, nxt))
                self.i += 2
            elif c == '"':
                self.i += 1
                return "".join(out)
            else:
                out.append(c)
                self.i += 1

    def term_list(self, close):
        # after '[' consumed; parse terms separated by ',' until ']'
        items = []
        self.ws()
        if self.s[self.i] == close:
            self.i += 1
            return items
        while True:
            items.append(self.term())
            self.ws()
            if self.s[self.i] == ",":
                self.i += 1
                continue
            assert self.s[self.i] == close, f"expected {close} at {self.i}: {self.s[self.i:self.i+50]!r}"
            self.i += 1
            return items

    def term(self):
        self.ws()
        s = self.s
        if s[self.i] == "(":
            self.i += 1
            # let? (VAR is term, body)
            save = self.i
            self.ws()
            j = self.i
            while j < self.n and (s[j].isalnum() or s[j] == "_"):
                j += 1
            word = s[self.i:j]
            k = j
            while k < self.n and s[k] in " \t\n":
                k += 1
            if word[:1].isupper() and s.startswith("is", k) and not (k + 2 < self.n and (s[k+2].isalnum() or s[k+2] == "_")):
                self.i = k + 2
                val = self.term()
                self.eat(",")
                body = self.term()
                self.eat(")")
                return ("let", word, val, body)
            self.i = save
            first = self.term()
            self.ws()
            if s.startswith("->", self.i):
                branches = []
                cond = first
                while True:
                    self.eat("->")
                    body = self.term()
                    branches.append((cond, body))
                    self.ws()
                    if s[self.i] == ";":
                        self.i += 1
                        cond = self.term()
                        # cond could be a plain term followed by -> ... handled by loop?
                        # In if-chains generated: ( c1 -> a ; c2 -> b ; final )
                        # Our parse: after ';', next is a term (cond or final).
                        # Peek: parse term, then if '->' continue as cond else final.
                        self.ws()
                        if s.startswith("->", self.i):
                            continue
                        self.eat(")")
                        return ("if", branches, cond)
                    self.eat(")")
                    return ("if", branches, None)
            self.eat(")")
            return first
        if s.startswith("lit(", self.i):
            self.i += 4
            inner_start = self.i
            self.skip_balanced("(", ")") if False else None
            # find matching close for lit( ... ): we are after 'lit', at '('+? simpler: scan
            # redo: we consumed 'lit(' so depth=1
            depth = 1
            while self.i < self.n and depth:
                c = s[self.i]
                if c == '"':
                    self.i += 1
                    while self.i < self.n:
                        if s[self.i] == "\\":
                            self.i += 2; continue
                        if s[self.i] == '"':
                            break
                        self.i += 1
                elif c == "(":
                    depth += 1
                elif c == ")":
                    depth -= 1
                    if depth == 0:
                        break
                self.i += 1
            inner = s[inner_start:self.i]
            self.i += 1  # closing )
            return ("lit", parse_lit_inner(inner))
        if s.startswith("prim(", self.i):
            self.i += 5
            name = self.read_until_top_comma().strip()
            self.ws()
            assert s[self.i] == "[", f"prim args at {self.i}: {s[self.i:self.i+50]!r}"
            self.i += 1
            args = self.term_list("]")
            self.eat(")")
            return ("prim", name, args)
        if s.startswith("ref(", self.i):
            self.i += 4
            rid = self.read_until_top_comma().strip()
            self.ws()
            if s[self.i] == "[":
                self.skip_balanced("[", "]")
            self.eat(")")
            return ("ref", rid)
        if s.startswith("app(", self.i):
            self.i += 4
            args = []
            while True:
                args.append(self.term())
                self.ws()
                if s[self.i] == ",":
                    self.i += 1
                    continue
                self.eat(")")
                break
            return ("app", args)
        if s.startswith("con(", self.i):
            self.i += 4
            ty = self.read_until_top_comma().strip()
            self.ws()
            assert s[self.i] == "["
            self.skip_balanced("[", "]")
            self.eat(",")
            self.ws()
            if s[self.i] == "'":
                self.i += 1
                j = s.index("'", self.i)
                ctor = s[self.i:j]
                self.i = j + 1
            else:
                ctor = self.string_lit()
            self.eat(",")
            self.ws()
            assert s[self.i] == "["
            self.i += 1
            args = self.term_list("]")
            self.eat(")")
            return ("con", ty, ctor, args)
        if s.startswith("case(", self.i):
            self.i += 5
            scrut = self.term()
            self.eat(",")
            self.ws()
            assert s[self.i] == "["
            self.i += 1
            alts = []
            self.ws()
            if s[self.i] == "]":
                self.i += 1
            else:
                while True:
                    self.ws()
                    assert s[self.i] == "["
                    self.i += 1
                    binders = []
                    self.ws()
                    if s[self.i] != "]":
                        while True:
                            binders.append(self.ident())
                            self.ws()
                            if s[self.i] == ",":
                                self.i += 1
                                continue
                            break
                    self.eat("]")
                    self.eat("=>")
                    body = self.term()
                    alts.append((binders, body))
                    self.ws()
                    if s[self.i] == ",":
                        self.i += 1
                        continue
                    assert s[self.i] == "]"
                    self.i += 1
                    break
            self.eat(")")
            return ("case", scrut, alts)
        if s.startswith("fn(", self.i):
            self.i += 3
            self.eat("_")
            self.eat(",")
            var = self.ident()
            self.eat(",")
            self.read_until_top_comma()  # Dom
            self.ws()
            assert s[self.i] == "["
            self.skip_balanced("[", "]")
            self.eat(",")
            self.read_until_top_comma()  # Cod
            body = self.term()
            self.eat(")")
            return ("fn", var, body)
        if s.startswith("eq(", self.i) or s.startswith("cmp(", self.i):
            kind = "eq" if s[self.i] == "e" else "cmp"
            self.i += len(kind)
            self.ws()
            assert s[self.i] == "("
            self.skip_balanced("(", ")")
            return (kind + "fn", kind)
        # variable or bare let: VAR is val, body
        save = self.i
        name = self.ident()
        assert name and name[0].isupper(), f"bad term at {self.i}: {s[self.i:self.i+60]!r}"
        save2 = self.i
        self.ws()
        if s.startswith("is", self.i) and not (self.i + 2 < self.n and (s[self.i+2].isalnum() or s[self.i+2] == "_")):
            self.i += 2
            val = self.term()
            self.eat(",")
            body = self.term()
            return ("let", name, val, body)
        self.i = save2
        return ("var", name)


def parse_lit_inner(inner):
    inner = inner.strip()
    if inner.startswith('str('):
        # inner is str("...") with possible escapes; reuse string parser
        p = P(inner[4:])
        return p.string_lit()
    if inner.startswith("bool("):
        return inner[5:-1].strip() == "true"
    if inner == "unit()":
        return None
    if inner.startswith("char("):
        body = inner[5:-1].strip()
        if body.startswith("'"):
            return body[1]
        return chr(int(body))
    # numeric constructors int(n) i64(n) u64(n) u8(n) u32(n) f64(n)
    i = inner.index("(")
    return int(inner[i + 1:-1])


def parse_defs(text):
    defs = {}
    import re as _re
    chunks = _re.split(r"\n(?=def \$)", text.strip())
    for chunk in chunks:
        if not chunk.strip():
            continue
        lines = chunk.strip().split("\n")
        sig_line = lines[0]
        assert sig_line.startswith("def $") or sig_line.startswith("def "), sig_line[:80]
        name = sig_line.split()[1].lstrip("$")
        head = lines[1]
        assert head.startswith("$" + name + "("), head[:80]
        lp = head.index("(")
        rp = head.index(") :=")
        params = [p.strip() for p in head[lp + 1:rp].split(",") if p.strip()]
        body = head[rp + 4:].rstrip()
        assert body.endswith("."), body[-40:]
        body = body[:-1]
        p = P(body)
        term = p.term()
        p.ws()
        assert p.i >= p.n, f"trailing in {name}: {body[p.i:p.i+60]!r}"
        defs[name] = (params, term)
    return defs


# ---------------------------------------------------------------- evaluator
CTOR_ORDER = {}
for _tid in convert.TYPES:
    try:
        CTOR_ORDER[f"strata.types.{convert.pascal(_tid)}"] = [p for (_o, p, _f) in convert.variants_of(_tid)]
    except Exception:
        pass
CTOR_ORDER["std.Option"] = ["None", "Some"]
CTOR_ORDER["strata.types.Result"] = ["Ok", "Err"]
CTOR_ORDER["strata.types.Value"] = ["Null", "Bool", "Int", "Str", "Time", "Ref", "List"]
CTOR_ORDER["std.Tuple2"] = ["Mk"]

DEFS = {}
BUILTIN_ARITY = {
    "std.map.get": 3, "std.array.any": 2, "std.str.chars": 1,
    "std.str.is_ascii": 1, "std.str.lower_ascii": 1, "std.str.contains": 2,
    "std.str.starts_with": 2, "std.str.bytes": 1, "std.char.code": 1,
    "std.char.is_ascii_lower": 1, "std.char.is_ascii_digit": 1,
    "std.char.is_control": 1, "std.str.all_chars": 2,
}


def adt(ty, ctor, args=()):
    return ("adt", ty, ctor, tuple(args))


def apply(f, v):
    tag = f[0]
    if tag == "closure":
        _t, var, body, env = f
        e2 = dict(env)
        e2[var] = v
        return ev(body, e2)
    if tag == "defn":
        _t, name, got = f
        got = got + [v]
        params, body = DEFS[name]
        if len(got) < len(params):
            return ("defn", name, got)
        return ev(body, dict(zip(params, got)))
    if tag == "builtin":
        _t, name, got = f
        got = got + [v]
        if len(got) < BUILTIN_ARITY[name]:
            return ("builtin", name, got)
        return call_builtin(name, got)
    if tag == "eqfn":
        return ("eq2", v)
    if tag == "cmpfn":
        return ("cmp2", v)
    if tag == "eq2":
        return f[1] == v
    if tag == "cmp2":
        a, b = f[1], v
        return (a > b) - (a < b)
    raise AssertionError(f"apply non-function {f!r}")


def call_builtin(name, args):
    if name == "std.map.get":
        _cmp, mp, key = args
        if key in mp:
            return adt("std.Option", "Some", (mp[key],))
        return adt("std.Option", "None", ())
    if name == "std.array.any":
        fn, arr = args
        return any(apply(fn, x) for x in arr)
    if name == "std.str.chars":
        return list(args[0])
    if name == "std.str.is_ascii":
        return all(ord(c) < 128 for c in args[0])
    if name == "std.str.lower_ascii":
        return "".join(chr(ord(c) + 32) if "A" <= c <= "Z" else c for c in args[0])
    if name == "std.str.contains":
        return args[1] in args[0]
    if name == "std.str.starts_with":
        return args[0].startswith(args[1])
    if name == "std.str.bytes":
        return list(args[0].encode("utf-8"))
    if name == "std.char.code":
        return ord(args[0])
    if name == "std.char.is_ascii_lower":
        return "a" <= args[0] <= "z"
    if name == "std.char.is_ascii_digit":
        return args[0].isdigit() and ord(args[0]) < 128
    if name == "std.char.is_control":
        return ord(args[0]) < 32 or ord(args[0]) == 127
    if name == "std.str.all_chars":
        return all(apply(args[1], c) for c in args[0])
    raise AssertionError(f"builtin {name}")


def call_prim(name, args):
    # strip type arguments from names like arrFold(adt(...), str)
    base = name.split("(", 1)[0]
    if base == "strAppend":
        return args[0] + args[1]
    if base == "strEq":
        return args[0] == args[1]
    if base == "strLt":
        return args[0] < args[1]
    if base == "strLen":
        return len(args[0])
    if base == "strOfInt":
        return str(args[0])
    if base == "strSlice":
        s, start, ln = args
        return s[start:start + ln]
    if base == "intAdd":
        return args[0] + args[1]
    if base == "intSub":
        return args[0] - args[1]
    if base == "intMul":
        return args[0] * args[1]
    if base == "intDiv":
        q = abs(args[0]) // abs(args[1])
        return q if (args[0] < 0) == (args[1] < 0) else -q
    if base == "intMod":
        return args[0] - call_prim("intDiv", args) * args[1]
    if base == "intLt":
        return args[0] < args[1]
    if base == "intLe":
        return args[0] <= args[1]
    if base == "intEq":
        return args[0] == args[1]
    if base == "boolNot":
        return not args[0]
    if base in ("iToInt", "iOfInt", "u64ToInt", "u64OfInt"):
        return args[0]
    if base == "charToU32":
        return ord(args[0])
    if base == "charOfU32":
        return chr(args[0])
    if base == "bytesMake":
        return bytearray(args[1:2] * 1) if False else bytearray([args[1]] * args[0])
    if base == "bytesSet":
        b = bytearray(args[0])
        if 0 <= args[1] < len(b):
            b[args[1]] = args[2] & 0xFF
        return bytes(b)
    if base == "strOfBytes":
        return bytes(args[0]).decode("utf-8")
    if base == "arrLen":
        return len(args[0])
    if base == "arrEmpty":
        return []
    if base == "arrPush":
        return list(args[0]) + [args[1]]
    if base == "arrFold":
        arr, acc, fn = args
        for x in arr:
            acc = apply(apply(fn, acc), x)
        return acc
    raise AssertionError(f"prim {name} {args!r}")


def ev(t, env):
    tag = t[0]
    if tag == "lit":
        return t[1]
    if tag == "var":
        return env[t[1]]
    if tag == "let":
        _t, var, val, body = t
        e2 = dict(env)
        e2[var] = ev(val, env)
        return ev(body, e2)
    if tag == "if":
        _t, branches, final = t
        for cond, body in branches:
            if ev(cond, env):
                return ev(body, env)
        return ev(final, env)
    if tag == "case":
        _t, scrut, alts = t
        v = ev(scrut, env)
        assert v[0] == "adt", f"case on non-ADT {v!r}"
        order = CTOR_ORDER[v[1]]
        idx = order.index(v[2])
        binders, body = alts[idx]
        e2 = dict(env)
        for bname, aval in zip(binders, v[3]):
            e2[bname] = aval
        return ev(body, e2)
    if tag == "con":
        _t, ty, ctor, args = t
        return adt(ty, ctor, [ev(a, env) for a in args])
    if tag == "ref":
        rid = t[1]
        short = rid.split(".")[-1]
        if rid.startswith("strata.fn."):
            return ("defn", short, [])
        if rid in BUILTIN_ARITY:
            return ("builtin", rid, [])
        raise AssertionError(f"unknown ref {rid}")
    if tag == "app":
        f = ev(t[1][0], env)
        for a in t[1][1:]:
            f = apply(f, ev(a, env))
        return f
    if tag == "fn":
        _t, var, body = t
        return ("closure", var, body, dict(env))
    if tag == "prim":
        return call_prim(t[1], [ev(a, env) for a in t[2]])
    if tag == "eqfn":
        return ("eqfn",)
    if tag == "cmpfn":
        return ("cmpfn",)
    raise AssertionError(f"bad term {t!r}")


def call_def(name, args):
    f = ("defn", name, [])
    for a in args:
        f = apply(f, a)
    return f


# ---------------------------------------------------------------- builders
def V(ctor, args=()):
    return adt("strata.types.Value", ctor, args)


def EX(ctor, args=()):
    return adt("strata.types.Expr", ctor, args)


def SCOP(s):
    return adt("strata.types.Scope", s, ())


def CMPOP(s):
    return adt("strata.types.CmpOp", s, ())


def ARITHOP(s):
    return adt("strata.types.ArithOp", s, ())


def DUR(s):
    return adt("strata.types.DurationUnit", s, ())


def RID(n):
    return adt("strata.types.RecordId", "RecordId", (n,))


def ROLE(s):
    return adt("strata.types.RoleId", "RoleId", (s,))


def opt_some(v):
    return adt("std.Option", "Some", (v,))


def opt_none():
    return adt("std.Option", "None", ())


def expr_env(record=None, old=None, new=None, param=None, now=None,
             principal=None, has_role=()):
    return adt("strata.types.ExprEnv", "ExprEnv", (
        opt_none() if record is None else opt_some(record),
        opt_none() if old is None else opt_some(old),
        opt_none() if new is None else opt_some(new),
        dict(param or {}),
        V("Time", (0,)) if now is None else now,
        V("Str", ("",)) if principal is None else principal,
        list(has_role),
    ))


def check_env(fields=None, params=(), roles=()):
    return adt("strata.types.ExprCheckEnv", "ExprCheckEnv",
               (dict(fields or {}), list(params), list(roles)))


def res_ok(v):
    return adt("strata.types.Result", "Ok", (v,))


def res_err(e):
    return adt("strata.types.Result", "Err", (e,))


# ---------------------------------------------------------------- tests
FAILURES = []
COUNT = [0]


def check(label, got, want):
    COUNT[0] += 1
    if got != want:
        FAILURES.append(label)
        print(f"FAIL {label}\n  got:  {got!r}\n  want: {want!r}")
    else:
        print(f"ok   {label}")


def main():
    el = convert.Elab({"id": "demo"})
    for n in ("lang_eval", "lang_eval_lookup", "lang_check", "lang_print"):
        L._require(el, n)
    DEFS.update(parse_defs(L.emit_helpers(el)))
    print(f"parsed {len(DEFS)} defs")

    def EVL(expr, env=None, lookup="ABSENT"):
        env = expr_env() if env is None else env
        if lookup == "ABSENT":
            return call_def("lang_eval", [expr, env])
        return call_def("lang_eval_lookup", [expr, env, lookup])

    def CK(expr, env=None):
        return call_def("lang_check", [expr, check_env() if env is None else env])

    def PR(expr):
        return call_def("lang_print", [expr])

    lit = lambda v: EX("Lit", (v,))
    var = lambda scope, f: EX("Var", (SCOP(scope), f))
    param = lambda n: EX("Param", (n,))
    now_e = EX("Now", ())
    princ_e = EX("Principal", ())

    # --- eval basics
    check("lit int", EVL(lit(V("Int", (5,)))), res_ok(V("Int", (5,))))
    check("param absent (null-value)", EVL(param("absent")), res_ok(V("Null")))
    check("param present", EVL(param("x"), expr_env(param={"x": V("Int", (3,))})),
          res_ok(V("Int", (3,))))
    rec = {"title": V("Str", ("hi",)), "$id": V("Ref", (RID(9),)),
           "$version": V("Int", (2,))}
    check("var field", EVL(var("Record", "title"), expr_env(record=rec)),
          res_ok(V("Str", ("hi",))))
    check("var $id", EVL(var("Old", "$id"), expr_env(old=rec)),
          res_ok(V("Ref", (RID(9),))))
    check("var missing -> null", EVL(var("Record", "nope"), expr_env(record=rec)),
          res_ok(V("Null")))
    check("var invalid name", EVL(var("Record", "Bad"), expr_env(record=rec)),
          res_err("unknown attribute Bad"))
    check("var $nope", EVL(var("Record", "$nope"), expr_env(record=rec)),
          res_err("unknown attribute $nope"))
    check("var no record invalid name -> null",
          EVL(var("Record", "Bad"), expr_env()), res_ok(V("Null")))
    check("now", EVL(now_e, expr_env(now=V("Time", (42,)))), res_ok(V("Time", (42,))))
    check("now wrong kind", EVL(now_e, expr_env(now=V("Int", (3,)))),
          res_err('the scope now holds Int(3), not a time'))
    check("principal str", EVL(princ_e, expr_env(principal=V("Str", ("u1",)))),
          res_ok(V("Str", ("u1",))))
    check("principal null", EVL(princ_e, expr_env(principal=V("Null"))),
          res_ok(V("Null")))
    check("principal wrong kind", EVL(princ_e, expr_env(principal=V("Bool", (True,)))),
          res_err("the scope principal holds Bool(true), not a principal's id or null"))
    check("has_role yes", EVL(EX("HasRole", (ROLE("editor"),)),
                              expr_env(has_role=["editor"])),
          res_ok(V("Bool", (True,))))
    check("has_role no", EVL(EX("HasRole", (ROLE("editor"),)),
                             expr_env(has_role=[])),
          res_ok(V("Bool", (False,))))

    # --- through
    through = EX("Through", (SCOP("Record"), "author", "principal"))
    rec2 = {"author": V("Ref", (RID(7),))}
    lk = {"author": {"7": {"principal": V("Str", ("u1",))}}}
    check("through ok", EVL(through, expr_env(record=rec2), lk),
          res_ok(V("Str", ("u1",))))
    check("through no lookup", EVL(through, expr_env(record=rec2)),
          res_err("author cannot be followed here"))
    check("through lookup not covering field",
          EVL(through, expr_env(record=rec2), {}),
          res_err("the lookup does not cover author"))
    check("through covered id absent -> null",
          EVL(through, expr_env(record=rec2), {"author": {}}),
          res_ok(V("Null")))
    check("through null ref", EVL(through, expr_env(record={"author": V("Null")}), lk),
          res_ok(V("Null")))
    check("through no record", EVL(through, expr_env(), lk), res_ok(V("Null")))
    check("through non-ref field",
          EVL(through, expr_env(record={"author": V("Int", (1,))}), lk),
          res_err("following a reference does not apply to a int"))
    thru_sys = EX("Through", (SCOP("Record"), "author", "$id"))
    lk2 = {"author": {"7": {"$id": V("Ref", (RID(7),))}}}
    check("through $id", EVL(thru_sys, expr_env(record=rec2), lk2),
          res_ok(V("Ref", (RID(7),))))

    # --- logic / kleene
    err_expr = EX("Cmp", (CMPOP("Eq"), lit(V("Str", ("a",))), lit(V("Int", (1,)))))
    check("and stops at false", EVL(EX("And", ([lit(V("Bool", (False,))), err_expr],))),
          res_ok(V("Bool", (False,))))
    check("or stops at true", EVL(EX("Or", ([lit(V("Bool", (True,))), err_expr],))),
          res_ok(V("Bool", (True,))))
    check("and null,true -> null",
          EVL(EX("And", ([lit(V("Null")), lit(V("Bool", (True,)))],))),
          res_ok(V("Null")))
    check("or null,true -> true",
          EVL(EX("Or", ([lit(V("Null")), lit(V("Bool", (True,)))],))),
          res_ok(V("Bool", (True,))))
    check("and empty -> true", EVL(EX("And", ([],))), res_ok(V("Bool", (True,))))
    check("or empty -> false", EVL(EX("Or", ([],))), res_ok(V("Bool", (False,))))
    check("and type error after null",
          EVL(EX("And", ([lit(V("Null")), lit(V("Int", (1,)))],))),
          res_err("and does not apply to a int"))
    check("not null", EVL(EX("Not", (lit(V("Null")),))), res_ok(V("Null")))
    check("not int", EVL(EX("Not", (lit(V("Int", (1,))),))),
          res_err("not does not apply to a int"))

    # --- comparisons
    cmp_ = lambda op, a, b: EX("Cmp", (CMPOP(op), a, b))
    check("cmp eq int", EVL(cmp_("Eq", lit(V("Int", (2,))), lit(V("Int", (2,))))),
          res_ok(V("Bool", (True,))))
    check("cmp eq null", EVL(cmp_("Eq", lit(V("Null")), lit(V("Int", (2,))))),
          res_ok(V("Null")))
    check("cmp mismatch", EVL(cmp_("Eq", lit(V("Str", ("a",))), lit(V("Int", (1,))))),
          res_err("cannot compare a string with a int"))
    check("cmp lt str", EVL(cmp_("Lt", lit(V("Str", ("a",))), lit(V("Str", ("b",))))),
          res_ok(V("Bool", (True,))))
    check("cmp ge int false", EVL(cmp_("Ge", lit(V("Int", (1,))), lit(V("Int", (2,))))),
          res_ok(V("Bool", (False,))))
    check("cmp ordering bool", EVL(cmp_("Lt", lit(V("Bool", (True,))), lit(V("Bool", (False,))))),
          res_err("ordering does not apply to a bool"))
    check("in list true",
          EVL(EX("In", (lit(V("Int", (2,))), lit(V("List", ([V("Int", (1,)), V("Int", (2,))],)))))),
          res_ok(V("Bool", (True,))))
    check("in non-list", EVL(EX("In", (lit(V("Int", (2,))), lit(V("Int", (1,)))))),
          res_err("in does not apply to a int"))
    check("is_null", EVL(EX("IsNull", (lit(V("Null")),))), res_ok(V("Bool", (True,))))

    # --- string/list ops
    check("len str unicode", EVL(EX("Len", (lit(V("Str", ("héllo",))),))),
          res_ok(V("Int", (5,))))
    check("len list", EVL(EX("Len", (lit(V("List", ([V("Int", (1,))],))),))),
          res_ok(V("Int", (1,))))
    check("len bool err", EVL(EX("Len", (lit(V("Bool", (True,))),))),
          res_err("len does not apply to a bool"))
    check("lower ascii", EVL(EX("Lower", (lit(V("Str", ("AbC",))),))),
          res_ok(V("Str", ("abc",))))
    check("lower non-ascii refusal", EVL(EX("Lower", (lit(V("Str", ("Ä",))),))),
          res_err("lower needs unicode text, and none is available"))
    check("contains str",
          EVL(EX("Contains", (lit(V("Str", ("hello",))), lit(V("Str", ("ell",)))))),
          res_ok(V("Bool", (True,))))
    check("contains str int needle (quirk: reports haystack)",
          EVL(EX("Contains", (lit(V("Str", ("hello",))), lit(V("Int", (1,)))))),
          res_err("contains does not apply to a string"))
    check("contains list",
          EVL(EX("Contains", (lit(V("List", ([V("Str", ("a",))],))), lit(V("Str", ("a",)))))),
          res_ok(V("Bool", (True,))))
    check("starts_with",
          EVL(EX("StartsWith", (lit(V("Str", ("hello",))), lit(V("Str", ("he",)))))),
          res_ok(V("Bool", (True,))))
    check("is_slug true", EVL(EX("IsSlug", (lit(V("Str", ("a-b1",))),))),
          res_ok(V("Bool", (True,))))
    check("is_slug leading hyphen", EVL(EX("IsSlug", (lit(V("Str", ("-a",))),))),
          res_ok(V("Bool", (False,))))
    check("is_slug double hyphen", EVL(EX("IsSlug", (lit(V("Str", ("a--b",))),))),
          res_ok(V("Bool", (False,))))
    check("is_slug empty", EVL(EX("IsSlug", (lit(V("Str", ("",))),))),
          res_ok(V("Bool", (False,))))
    check("graphemes ascii", EVL(EX("Graphemes", (lit(V("Str", ("abc",))),))),
          res_ok(V("Int", (3,))))
    check("graphemes ascii crlf", EVL(EX("Graphemes", (lit(V("Str", ("a\r\nb",))),))),
          res_ok(V("Int", (3,))))
    check("graphemes non-ascii refusal",
          EVL(EX("Graphemes", (lit(V("Str", ("héllo",))),))),
          res_err("graphemes needs a grapheme segmenter, and none is available"))
    check("is_emoji ascii false", EVL(EX("IsEmoji", (lit(V("Str", ("a",))),))),
          res_ok(V("Bool", (False,))))
    check("is_emoji non-ascii refusal",
          EVL(EX("IsEmoji", (lit(V("Str", ("😀",))),))),
          res_err("is_emoji needs emoji tables, and none is available"))

    # --- arith / time / concat / text
    arith = lambda op, a, b: EX("Arith", (ARITHOP(op), a, b))
    check("add ints", EVL(arith("Add", lit(V("Int", (2,))), lit(V("Int", (3,))))),
          res_ok(V("Int", (5,))))
    check("add overflow safe", EVL(arith("Add", lit(V("Int", (9007199254740991,))), lit(V("Int", (1,))))),
          res_err("integer-overflow"))
    check("add operand past safe (result safe)",
          EVL(arith("Add", lit(V("Int", (9007199254740992,))), lit(V("Int", (0,))))),
          res_err("integer-overflow"))
    check("mul time err", EVL(arith("Mul", lit(V("Time", (5,))), lit(V("Int", (2,))))),
          res_err("* does not apply to a timestamp"))
    check("add time+int", EVL(arith("Add", lit(V("Time", (1000,))), lit(V("Int", (500,))))),
          res_ok(V("Time", (1500,))))
    check("add int+time err right",
          EVL(arith("Add", lit(V("Int", (1,))), lit(V("Time", (5,))))),
          res_err("+ does not apply to a timestamp"))
    check("null+int -> null", EVL(arith("Add", lit(V("Null")), lit(V("Int", (1,))))),
          res_ok(V("Null")))
    msb = lambda a, b: EX("MsBetween", (a, b))
    check("ms_between", EVL(msb(lit(V("Time", (1000,))), lit(V("Time", (250,))))),
          res_ok(V("Int", (-750,))))
    check("days", EVL(EX("Duration", (DUR("Days"), lit(V("Int", (2,)))))),
          res_ok(V("Int", (172800000,))))
    check("days overflow", EVL(EX("Duration", (DUR("Days"), lit(V("Int", (9007199254740991,)))))),
          res_err("integer-overflow"))
    check("concat", EVL(EX("Concat", (lit(V("Str", ("ab",))), lit(V("Str", ("cd",)))))),
          res_ok(V("Str", ("abcd",))))
    check("concat too long (bytes)",
          EVL(EX("Concat", (lit(V("Str", ("é" * 2048,))), lit(V("Str", ("é",)))))),
          res_err("string-too-long"))
    check("text ref", EVL(EX("Text", (lit(V("Ref", (RID(12),))),))),
          res_ok(V("Str", ("12",))))
    check("text bool", EVL(EX("Text", (lit(V("Bool", (False,))),))),
          res_ok(V("Str", ("false",))))
    check("text list err", EVL(EX("Text", (lit(V("List", ([],))),))),
          res_err("text does not apply to a list"))
    check("if null cond",
          EVL(EX("If", (lit(V("Null")), lit(V("Int", (1,))), lit(V("Int", (2,)))))),
          res_ok(V("Int", (2,))))
    check("if int cond err",
          EVL(EX("If", (lit(V("Int", (1,))), lit(V("Int", (1,))), lit(V("Int", (2,)))))),
          res_err("if does not apply to a int"))

    # --- ancestor_of
    anc = lambda x, y, o, v: EX("AncestorOf", (x, y, lit(V("Str", (o,))), lit(V("Str", (v,)))))
    check("ancestor self no lookup",
          EVL(anc(lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(3),))), "comment", "parent")),
          res_ok(V("Bool", (True,))))
    check("ancestor no lookup not covered",
          EVL(anc(lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(4),))), "comment", "parent")),
          res_err("the lookup does not cover comment 4"))
    check("ancestor null x",
          EVL(anc(lit(V("Null")), lit(V("Ref", (RID(4),))), "comment", "parent")),
          res_ok(V("Null")))
    check("ancestor int x err",
          EVL(anc(lit(V("Int", (1,))), lit(V("Ref", (RID(4),))), "comment", "parent")),
          res_err("ancestor_of does not apply to a int"))
    check("ancestor non-literal object",
          EVL(EX("AncestorOf", (lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(4),))),
                                 var("Record", "x"), lit(V("Str", ("parent",))))),
              expr_env(record={"x": V("Str", ("comment",))})),
          res_err("ancestor_of takes a string literal here"))
    check("ancestor bad via name",
          EVL(anc(lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(4),))), "comment", "Bad Field")),
          res_err('invalid field identifier: "Bad Field"'))
    lk_anc = {"comment": {
        "4": {"parent": V("Ref", (RID(5),))},
        "5": {"parent": V("Ref", (RID(3),))},
        "3": {"parent": V("Null")},
    }}
    check("ancestor walk 2 hops",
          EVL(anc(lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(4),))), "comment", "parent"),
              expr_env(), lk_anc),
          res_ok(V("Bool", (True,))))
    check("ancestor walk absent -> false (via covered missing id is error in our map choice)",
          EVL(anc(lit(V("Ref", (RID(99),))), lit(V("Ref", (RID(4),))), "comment", "parent"),
              expr_env(), lk_anc),
          res_ok(V("Bool", (False,))))
    lk_cycle = {"comment": {
        "4": {"parent": V("Ref", (RID(5),))},
        "5": {"parent": V("Ref", (RID(4),))},
    }}
    check("ancestor cycle",
          EVL(anc(lit(V("Ref", (RID(99),))), lit(V("Ref", (RID(4),))), "comment", "parent"),
              expr_env(), lk_cycle),
          res_err("ancestor_of: the references through parent form a cycle"))

    # --- check
    cenv = check_env(fields={"title": "str", "count": "int", "author": "ref",
                             "$id": "str"}, params=["p"], roles=["editor"])
    check("check var str", CK(var("Record", "title"), cenv), res_ok("str"))
    check("check var $version (system beats fields)", CK(var("Record", "$version"), cenv),
          res_ok("int"))
    check("check var unknown", CK(var("Record", "missing"), cenv),
          res_err("unknown field missing"))
    check("check var invalid name", CK(var("Record", "Bad"), cenv),
          res_err('invalid field identifier: "Bad"'))
    check("check var unknown shape string",
          CK(var("Record", "title"), check_env(fields={"title": "weird"})),
          res_err("the field title has the unknown shape weird"))
    thru = EX("Through", (SCOP("Record"), "author", "name"))
    check("check through -> any", CK(thru, cenv), res_ok("any"))
    thru_id = EX("Through", (SCOP("Record"), "author", "$id"))
    check("check through $id -> ref", CK(thru_id, cenv), res_ok("ref"))
    thru_bad = EX("Through", (SCOP("Record"), "title", "name"))
    check("check through non-ref", CK(thru_bad, cenv),
          res_err("title is not a single reference"))
    check("check param undeclared", CK(param("x"), cenv),
          res_err("undeclared parameter x"))
    check("check param declared -> any", CK(param("p"), cenv), res_ok("any"))
    check("check has_role unknown", CK(EX("HasRole", (ROLE("owner"),)), cenv),
          res_err("unknown role owner"))
    check("check len bool", CK(EX("Len", (lit(V("Bool", (True,))),)), cenv),
          res_err("len does not accept a Bool operand"))
    check("check cmp mismatch",
          CK(cmp_("Eq", lit(V("Str", ("a",))), lit(V("Int", (1,)))), cenv),
          res_err("cannot compare Str with Int"))
    check("check ordering bool",
          CK(cmp_("Lt", lit(V("Bool", (True,))), lit(V("Bool", (False,)))), cenv),
          res_err("ordering does not accept a Bool operand"))
    check("check and int",
          CK(EX("And", ([lit(V("Int", (1,)))],)), cenv),
          res_err("and/or does not accept a Int operand"))
    check("check if branches differ",
          CK(EX("If", (lit(V("Bool", (True,))), lit(V("Int", (1,))), lit(V("Str", ("a",))))), cenv),
          res_err("if branches differ: Int and Str"))
    check("check if null cond shape",
          CK(EX("If", (lit(V("Null")), lit(V("Int", (1,))), lit(V("Int", (2,))))), cenv),
          res_ok("int"))
    check("check add time+int",
          CK(arith("Add", now_e, lit(V("Int", (1,)))), cenv), res_ok("time"))
    check("check add str err",
          CK(arith("Add", lit(V("Str", ("a",))), lit(V("Int", (1,)))), cenv),
          res_err("+ does not accept a Str operand"))
    check("check text list err", CK(EX("Text", (lit(V("List", ([],))),)), cenv),
          res_err("text does not accept a List operand"))
    check("check ancestor ok",
          CK(anc(lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(4),))), "comment", "parent"), cenv),
          res_ok("bool"))
    check("check ancestor empty object",
          CK(anc(lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(4),))), "", "parent"), cenv),
          res_err("ancestor_of names an empty object type"))
    check("check ancestor bad via",
          CK(anc(lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(4),))), "comment", "Bad Field"), cenv),
          res_err('invalid field identifier: "Bad Field"'))
    check("check in non-list",
          CK(EX("In", (lit(V("Int", (1,))), lit(V("Int", (2,))))), cenv),
          res_err("in does not accept a Int operand"))
    check("check contains str int needle",
          CK(EX("Contains", (lit(V("Str", ("a",))), lit(V("Int", (1,))))), cenv),
          res_err("contains does not accept a Int operand"))
    check("check lit null -> any", CK(lit(V("Null")), cenv), res_ok("any"))
    check("check query order var (constructed)",
          CK(var("Record", "title"), cenv), res_ok("str"))

    # --- print
    check("print var", PR(var("Record", "title")), "record.title")
    check("print through", PR(EX("Through", (SCOP("New"), "author", "principal"))),
          "new.author.principal")
    check("print cmp eq", PR(cmp_("Eq", var("Record", "$created_by"), princ_e)),
          "(record.$created_by == principal)")
    check("print and empty", PR(EX("And", ([],))), "true")
    check("print or empty", PR(EX("Or", ([],))), "false")
    check("print and single", PR(EX("And", ([now_e],))), "(now)")
    check("print and two", PR(EX("And", ([now_e, princ_e],))), "(now and principal)")
    check("print lit str escapes", PR(lit(V("Str", ("a'b\\c\nd",)))),
          "'a\\'b\\\\c\\nd'")
    check("print lit list",
          PR(lit(V("List", ([V("Int", (1,)), V("Str", ("x",)), V("Null"),
                             V("Time", (5,)), V("Ref", (RID(7),))],)))),
          "[1, 'x', null, time(5), ref(7)]")
    check("print param", PR(param("slug")), "param.slug")
    check("print has_role", PR(EX("HasRole", (ROLE("editor"),))), "has_role(editor)")
    check("print ancestor",
          PR(anc(lit(V("Ref", (RID(3),))), lit(V("Ref", (RID(4),))), "comment", "parent")),
          "ancestor_of(ref(3), ref(4), 'comment', 'parent')")
    check("print arith", PR(arith("Add", now_e, lit(V("Int", (5,))))), "(now + 5)")
    check("print duration days", PR(EX("Duration", (DUR("Days"), lit(V("Int", (2,)))))),
          "days(2)")
    check("print text", PR(EX("Text", (var("Record", "n"),))), "text(record.n)")
    check("print starts_with constructed (text-starts-with)",
          PR(EX("StartsWith", (lit(V("Str", ("hello",))), lit(V("Str", ("he",)))))),
          "starts_with('hello', 'he')")
    check("print if", PR(EX("If", (now_e, lit(V("Int", (1,))), lit(V("Int", (2,)))))),
          "if(now, 1, 2)")

    print(f"\n{COUNT[0] - len(FAILURES)}/{COUNT[0]} passed")
    if FAILURES:
        print("failures:", FAILURES)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
