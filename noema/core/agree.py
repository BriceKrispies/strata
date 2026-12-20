#!/usr/bin/env python3
"""Agreement of filled definitions with the original Rust on recorded calls (WG-7256, steps 2-3).

    python3 noema/core/agree.py kernel --def strata.kernel.activation.is_active [--def ..] [--module activation]
    python3 noema/core/agree.py kernel --stats

The corpus is noema/core/<crate>/corpus/*.jsonl[.gz]: one call a line, {"id", "args", "post", "ret"}, the
arguments, the final values of `&mut` parameters and the result printed with Rust's `Debug`, as the
instrumented copy writes them (noema/skeleton --instrument; noema/core/record.sh). For each recorded
call of a chosen definition this script

1. reads every Debug text back as a Noema term of the type the skeleton gives the parameter or
   result (the types come from noema/spec and noema/core/<crate>; a text that does not read is a
   counted `unreadable` case, never a pass);
2. writes one definition per call: `unit -> bool`, the structural equality (`eq(T)`) of the filled
   definition applied to the arguments and the recorded result, threaded per `mut-threading`;
3. runs them with `noema-lang eval` over the crate's .nl files and the specification store.

A definition passes when it has at least one readable recorded call and every one evaluates to
`true`. A hole reached on the way fails the case by name (`hole:..`), which is also how a fill that
calls a callee not yet filled is caught. Standard library only.
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check as checkmod  # noqa: E402  (store building, noema-lang lookup)

# ---------------------------------------------------------------------------------------------
# Noema type terms


class TyParseError(Exception):
    pass


def split_top(s, sep=","):
    out, depth, cur, q = [], 0, [], False
    i = 0
    while i < len(s):
        c = s[i]
        if q:
            cur.append(c)
            if c == "\\":
                cur.append(s[i + 1])
                i += 1
            elif c == '"':
                q = False
        elif c == '"':
            q = True
            cur.append(c)
        elif c in "([{":
            depth += 1
            cur.append(c)
        elif c in ")]}":
            depth -= 1
            cur.append(c)
        elif depth == 0 and s.startswith(sep, i):
            out.append("".join(cur).strip())
            cur = []
            i += len(sep)
            continue
        else:
            cur.append(c)
        i += 1
    if "".join(cur).strip():
        out.append("".join(cur).strip())
    return out


def parse_ty(s, module=None):
    """A Noema type term as a tuple tree: ('int',), ('array', T), ('adt', id, [T]), ('var', name), .."""
    s = s.strip()
    m = re.match(r"^([A-Za-z_][\w.$:]*)\s*(\((.*)\))?$", s, re.S)
    if not m:
        raise TyParseError(s)
    head, inner = m.group(1), m.group(3)
    if inner is None:
        if head[0].isupper():
            return ("var", head)
        return (head,)
    args = split_top(inner)
    if head == "adt":
        tid = args[0]
        if tid.startswith("$") and module:
            tid = module + "." + tid[1:]
        targs = [parse_ty(a, module) for a in split_top(args[1].strip()[1:-1])] if len(args) > 1 else []
        return ("adt", tid, targs)
    if head == "arrow":
        return ("arrow", parse_ty(args[0], module), parse_ty(args[2], module))
    if head == "tuple":
        return ("tuple", [parse_ty(a, module) for a in args])
    if head == "map":
        return ("map", parse_ty(args[0], module), parse_ty(args[1], module))
    if head in ("array", "option", "set"):
        return (head, parse_ty(args[0], module))
    raise TyParseError(s)


def show_ty(t):
    k = t[0]
    if k == "var":
        return t[1]
    if k == "adt":
        return f"adt({t[1]}, [{', '.join(show_ty(a) for a in t[2])}])"
    if k == "arrow":
        return f"arrow({show_ty(t[1])}, [], {show_ty(t[2])})"
    if k == "tuple":
        return f"tuple({', '.join(show_ty(a) for a in t[1])})"
    if k == "map":
        return f"map({show_ty(t[1])}, {show_ty(t[2])})"
    if k in ("array", "option", "set"):
        return f"{k}({show_ty(t[1])})"
    return k


def subst(t, env):
    k = t[0]
    if k == "var":
        return env.get(t[1], t)
    if k == "adt":
        return ("adt", t[1], [subst(a, env) for a in t[2]])
    if k == "arrow":
        return ("arrow", subst(t[1], env), subst(t[2], env))
    if k == "tuple":
        return ("tuple", [subst(a, env) for a in t[1]])
    if k == "map":
        return ("map", subst(t[1], env), subst(t[2], env))
    if k in ("array", "option", "set"):
        return (k, subst(t[1], env))
    return t


def missing_eq(t, types, out):
    """The types a comparison by `eq(t)` needs and that have no derived equality.

    A Rust type without `PartialEq` has no `derive .. :: [eq]` in its translation (rule
    std-trait-as-functions), so the case module derives one for itself: the comparison is structural,
    as a comparison of the recorded Debug text is, and the crate's own definitions are untouched."""
    k = t[0]
    if k == "adt":
        tid = t[1]
        if not tid.startswith("std.") and tid not in types.eqs and tid not in out and tid in types.types:
            out.append(tid)
            for _, fields in types.types[tid][1]:
                for _, ft in fields:
                    missing_eq(ft, types, out)
        for a in t[2]:
            missing_eq(a, types, out)
    elif k == "tuple":
        for a in t[1]:
            missing_eq(a, types, out)
    elif k == "map":
        missing_eq(t[1], types, out)
        missing_eq(t[2], types, out)
    elif k in ("array", "option", "set"):
        missing_eq(t[1], types, out)
    return out


def closed(t):
    k = t[0]
    if k == "var":
        return False
    if k == "arrow":
        return False
    if k == "adt":
        return all(closed(a) for a in t[2])
    if k == "tuple":
        return all(closed(a) for a in t[1])
    if k == "map":
        return closed(t[1]) and closed(t[2])
    if k in ("array", "option", "set"):
        return closed(t[1])
    return True


class Types:
    """Every `type` and `def` signature in a set of .nl files."""

    TYPE_RE = re.compile(r"^type (\$?[\w.]+)(?:\(([^)]*)\))? :: (.*)\.\s*$")
    DEF_RE = re.compile(r"^def (\$?[\w.]+)(?:\(([^)]*)\))? :: (.*)\.\s*$")

    def __init__(self, files):
        self.types = {}  # id -> (params, [(ctor, [(field|None, ty)])])
        self.defs = {}  # id -> (tvars, ty)
        self.eqs = set()  # types with a derived equality (`derive T :: [eq, ..]`)
        for f in files:
            module = None
            for line in pathlib.Path(f).read_text(encoding="utf-8").splitlines():
                if line.startswith("module "):
                    module = line[len("module "):].rstrip(". ")
                    continue
                dm = re.match(r"^derive (\$?[\w.]+) :: \[([^\]]*)\]\.", line)
                if dm and "eq" in [k.strip() for k in dm.group(2).split(",")]:
                    self.eqs.add(self._id(dm.group(1), module))
                    continue
                m = self.TYPE_RE.match(line)
                if m:
                    tid = self._id(m.group(1), module)
                    params = [p.strip() for p in (m.group(2) or "").split(",") if p.strip()]
                    ctors = []
                    body = m.group(3).strip()
                    if body:
                        for c in split_top(body, "|"):
                            cm = re.match(r"^(\w+)\s*(?:\((.*)\))?$", c.strip(), re.S)
                            if not cm:
                                continue
                            fields = []
                            for fld in split_top(cm.group(2) or ""):
                                # `name: Ty` (a type term never has a bare `ident:` at its top level)
                                fm = re.match(r"^(\w+)\s*:(?!:)\s*(.*)$", fld, re.S)
                                if fm:
                                    fields.append((fm.group(1), parse_ty(fm.group(2), module)))
                                else:
                                    fields.append((None, parse_ty(fld, module)))
                            ctors.append((cm.group(1), fields))
                    self.types.setdefault(tid, (params, ctors))
                    continue
                m = self.DEF_RE.match(line)
                if m:
                    did = self._id(m.group(1), module)
                    tv = [p.strip() for p in (m.group(2) or "").split(",") if p.strip()]
                    try:
                        self.defs[did] = (tv, parse_ty(m.group(3), module))
                    except TyParseError:
                        pass

    @staticmethod
    def _id(name, module):
        return module + "." + name[1:] if name.startswith("$") else name


# ---------------------------------------------------------------------------------------------
# Rust Debug text


class DebugParseError(Exception):
    pass


class DebugParser:
    """Reads the text `{:?}` prints for derived Debug impls, std collections and serde_json."""

    def __init__(self, s):
        self.s = s
        self.i = 0

    def ws(self):
        while self.i < len(self.s) and self.s[self.i] in " \n\t":
            self.i += 1

    def peek(self, t):
        self.ws()
        return self.s.startswith(t, self.i)

    def eat(self, t):
        self.ws()
        if not self.s.startswith(t, self.i):
            raise DebugParseError(f"expected {t!r} at {self.i}: {self.s[self.i:self.i + 40]!r}")
        self.i += len(t)

    def value(self):
        self.ws()
        if self.i >= len(self.s):
            raise DebugParseError("end of text")
        c = self.s[self.i]
        if c == '"':
            return ("str", self.string())
        if c == "'":
            return ("char", self.charlit())
        if c == "[":
            return ("list", self.seq("[", "]"))
        if c == "(":
            items = self.seq("(", ")")
            return ("unit",) if not items else ("tuple", items)
        if c == "{":
            return self.braces()
        m = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}").match(self.s, self.i)
        if m:  # uuid::Uuid's Debug is the bare hyphenated form
            self.i = m.end()
            return ("uuid", m.group(0))
        m = re.compile(r"-?(?:\d+\.?\d*(?:e-?\d+)?|inf|NaN)").match(self.s, self.i)
        if m and (c.isdigit() or c == "-" or self.s.startswith("NaN", self.i) or self.s.startswith("inf", self.i)):
            self.i = m.end()
            return ("num", m.group(0))
        m = re.compile(r"[A-Za-z_][\w]*").match(self.s, self.i)
        if not m:
            raise DebugParseError(f"unexpected {self.s[self.i:self.i + 20]!r}")
        self.i = m.end()
        name = m.group(0)
        if name in ("true", "false"):
            return ("bool", name == "true")
        if self.peek(" {") or self.peek("{"):
            # `Name { field: v }` (a struct or struct variant: bare field names) or serde_json's
            # `Object {"key": v}` (quoted keys).
            self.ws()
            if re.compile(r"\{\s*(?:r#)?[A-Za-z_]\w*\s*:(?!:)").match(self.s, self.i) or (
                    name != "Object" and re.compile(r"\{\s*\}").match(self.s, self.i)):
                return ("struct", name, self.fields())
            return ("named", name, [self.braces()])
        if name == "Array" and self.peek("["):
            return ("named", name, [("list", self.seq("[", "]"))])
        if self.s.startswith("(", self.i):
            return ("named", name, self.seq("(", ")"))
        return ("named", name, [])

    def fields(self):
        self.eat("{")
        out = []
        if self.peek("}"):
            self.eat("}")
            return out
        while True:
            self.ws()
            m = re.compile(r"(?:r#)?([A-Za-z_]\w*)\s*:").match(self.s, self.i)
            if not m:
                raise DebugParseError(f"expected a field at {self.i}")
            self.i = m.end()
            out.append((m.group(1), self.value()))
            if self.peek(","):
                self.eat(",")
                if self.peek("}"):
                    break
                continue
            break
        self.eat("}")
        return out

    def braces(self):
        """`{k: v, ..}` (a map), `{v, ..}` (a set), `{}` (either)."""
        self.eat("{")
        if self.peek("}"):
            self.eat("}")
            return ("map", [])
        save = self.i
        # A struct's field list also starts `ident:`; the caller decides by the name before it.
        first = self.value()
        if self.peek(":") and not self.peek("::"):
            self.eat(":")
            items = [(first, self.value())]
            while self.peek(","):
                self.eat(",")
                if self.peek("}"):
                    break
                k = self.value()
                self.eat(":")
                items.append((k, self.value()))
            self.eat("}")
            return ("map", items)
        items = [first]
        while self.peek(","):
            self.eat(",")
            if self.peek("}"):
                break
            items.append(self.value())
        self.eat("}")
        del save
        return ("set", items)

    def seq(self, o, c):
        self.eat(o)
        out = []
        if self.peek(c):
            self.eat(c)
            return out
        while True:
            out.append(self.value())
            if self.peek(","):
                self.eat(",")
                if self.peek(c):
                    break
                continue
            break
        self.eat(c)
        return out

    def string(self):
        assert self.s[self.i] == '"'
        self.i += 1
        out = []
        while True:
            c = self.s[self.i]
            if c == '"':
                self.i += 1
                return "".join(out)
            if c == "\\":
                n = self.s[self.i + 1]
                if n == "u":
                    j = self.s.index("}", self.i)
                    out.append(chr(int(self.s[self.i + 3:j], 16)))
                    self.i = j + 1
                    continue
                out.append({"n": "\n", "t": "\t", "r": "\r", "0": "\0", "\\": "\\", '"': '"', "'": "'"}[n])
                self.i += 2
                continue
            out.append(c)
            self.i += 1

    def charlit(self):
        self.i += 1
        if self.s[self.i] == "\\":
            save = self.i
            self.s = self.s[:save] + '"' + self.s[save:]  # reuse string()'s escapes on a copy
            raise DebugParseError("escaped char literal")
        c = self.s[self.i]
        self.i += 2
        return c

    def parse(self):
        v = self.value()
        self.ws()
        if self.i != len(self.s):
            raise DebugParseError(f"trailing text at {self.i}")
        return v


# ---------------------------------------------------------------------------------------------
# Debug value -> Noema term


class Unreadable(Exception):
    pass


INT_BITS = {"u8": 8, "u16": 16, "u32": 32, "u64": 64, "u128": 128, "i8": 8, "i16": 16, "i32": 32, "i64": 64, "i128": 128}


def nl_str(s):
    out = ['"']
    for c in s:
        if c == '"':
            out.append('\\"')
        elif c == "\\":
            out.append("\\\\")
        elif c == "\n":
            out.append("\\n")
        elif c == "\t":
            out.append("\\t")
        elif c == "\r":
            out.append("\\r")
        elif ord(c) < 0x20 or ord(c) == 0x7F:
            # Noema's string escapes are \" \\ \n \r \t \xHH (Noema/Lang/Term.lean).
            out.append("\\x%02x" % ord(c))
        else:
            out.append(c)
    out.append('"')
    return "".join(out)


class Builder:
    def __init__(self, types):
        self.T = types

    def term(self, v, ty):
        k = ty[0]
        if k == "var" or k == "arrow":
            raise Unreadable(f"a value of type {show_ty(ty)}")
        if v[0] == "named" and v[1] in ("Some",) and k != "option" and len(v[2]) == 1:
            pass
        if k == "int":
            return f"lit(int({self.num(v)}))"
        if k in INT_BITS:
            n = int(self.num(v))
            if k.startswith("i") and n < 0:
                n += 1 << INT_BITS[k]
            if INT_BITS[k] == 128:
                # 128-bit literals are written as two 64-bit words, low word first.
                return f"lit({k}({n & ((1 << 64) - 1)}, {n >> 64}))"
            return f"lit({k}({n}))"
        if k in ("f32", "f64"):
            raise Unreadable("a float (its bits are not in Debug text)")
        if k == "bool":
            if v[0] != "bool":
                raise Unreadable(f"bool from {v[0]}")
            return f"lit(bool({'true' if v[1] else 'false'}))"
        if k == "str":
            if v[0] != "str":
                raise Unreadable(f"str from {v[0]}")
            return f"lit(str({nl_str(v[1])}))"
        if k == "char":
            if v[0] != "char":
                raise Unreadable(f"char from {v[0]}")
            return f"lit(char({ord(v[1])}))"
        if k == "unit":
            return "lit(unit)"
        if k == "ordering":
            name = v[1] if v[0] == "named" else None
            if name not in ("Less", "Equal", "Greater"):
                raise Unreadable("ordering")
            return f"con(std.Ordering, [], '{ {'Less': 'Lt', 'Equal': 'Eq', 'Greater': 'Gt'}[name] }', [])"
        if k == "option":
            et = ty[1]
            if v[0] == "named" and v[1] == "None" and not v[2]:
                return f"con(std.Option, [{show_ty(et)}], 'None', [])"
            if v[0] == "named" and v[1] == "Some" and len(v[2]) == 1:
                return f"con(std.Option, [{show_ty(et)}], 'Some', [{self.term(v[2][0], et)}])"
            raise Unreadable("option")
        if k == "array":
            et = ty[1]
            if v[0] == "list":
                items = v[1]
            elif v[0] == "str" and et == ("u8",):
                items = [("num", str(b)) for b in v[1].encode()]
            else:
                raise Unreadable(f"array from {v[0]}")
            acc = f"prim(arrEmpty({show_ty(et)}), [])"
            for it in items:
                acc = f"prim(arrPush({show_ty(et)}), [{acc}, {self.term(it, et)}])"
            return acc
        if k == "set":
            et = ty[1]
            items = v[1] if v[0] in ("set", "list") else ([] if v[0] == "map" and not v[1] else None)
            if items is None:
                raise Unreadable(f"set from {v[0]}")
            arr = self.term(("list", items), ("array", et))
            return f"app(app(ref(std.set.of_array, [{show_ty(et)}]), cmp({show_ty(et)})), {arr})"
        if k == "map":
            kt, vt = ty[1], ty[2]
            if v[0] != "map":
                raise Unreadable(f"map from {v[0]}")
            tt = ("tuple", [kt, vt])
            acc = f"prim(arrEmpty({show_ty(tt)}), [])"
            for kv, vv in v[1]:
                pair = f"con(std.Tuple2, [{show_ty(kt)}, {show_ty(vt)}], 'Mk', [{self.term(kv, kt)}, {self.term(vv, vt)}])"
                acc = f"prim(arrPush({show_ty(tt)}), [{acc}, {pair}])"
            return f"app(app(ref(std.map.of_entries, [{show_ty(kt)}, {show_ty(vt)}]), cmp({show_ty(kt)})), {acc})"
        if k == "tuple":
            ts = ty[1]
            if v[0] != "tuple" or len(v[1]) != len(ts):
                raise Unreadable("tuple")
            parts = [self.term(a, t) for a, t in zip(v[1], ts)]
            return f"con(std.Tuple{len(ts)}, [{', '.join(show_ty(t) for t in ts)}], 'Mk', [{', '.join(parts)}])"
        if k == "adt":
            return self.adt(v, ty)
        raise Unreadable(f"type {show_ty(ty)}")

    @staticmethod
    def num(v):
        if v[0] != "num" or not re.fullmatch(r"-?\d+", v[1]):
            raise Unreadable(f"an integer from {v}")
        return v[1]

    def adt(self, v, ty):
        tid, targs = ty[1], ty[2]
        if tid.endswith(".Json"):
            return self.json(v, tid)
        if v[0] == "uuid" and tid.endswith(".Uuid"):
            return f"con({tid}, [], 'Uuid', [lit(str({nl_str(v[1])}))])"
        decl = self.T.types.get(tid)
        if decl is None:
            raise Unreadable(f"no declaration of {tid}")
        params, ctors = decl
        env = dict(zip(params, targs))
        if v[0] == "struct":
            name, fields = v[1], v[2]
        elif v[0] == "named":
            name, fields = v[1], [(None, x) for x in v[2]]
        else:
            # A one-field newtype printed transparently (Arc<str>-like wrappers do not occur in Debug).
            raise Unreadable(f"{tid} from {v[0]}")
        match = [c for c in ctors if c[0] == name]
        if not match and len(ctors) == 1:
            match = ctors
        if not match:
            raise Unreadable(f"{tid} has no constructor {name}")
        cname, cfields = match[0]
        if len(fields) != len(cfields):
            # A struct variant whose single field is a struct printed inline is not handled.
            raise Unreadable(f"{tid}.{cname}: {len(fields)} fields printed, {len(cfields)} declared")
        by_name = {n: val for n, val in fields if n is not None}
        args = []
        for i, (fname, fty) in enumerate(cfields):
            val = by_name.get(fname) if fname is not None and fname in by_name else fields[i][1]
            args.append(self.term(val, subst(fty, env)))
        return f"con({tid}, [{', '.join(show_ty(a) for a in targs)}], '{cname}', [{', '.join(args)}])"

    def json(self, v, tid):
        jt = ("adt", tid, [])
        if v[0] != "named":
            raise Unreadable("json")
        name, items = v[1], v[2]
        if name == "Null":
            return f"con({tid}, [], 'JNull', [])"
        if name == "Bool":
            return f"con({tid}, [], 'JBool', [{self.term(items[0], ('bool',))}])"
        if name == "Number":
            n = items[0]
            if n[0] != "num":
                raise Unreadable("json number")
            return f"con({tid}, [], 'JNum', [lit(str({nl_str(n[1])}))])"
        if name == "String":
            return f"con({tid}, [], 'JStr', [{self.term(items[0], ('str',))}])"
        if name == "Array":
            return f"con({tid}, [], 'JList', [{self.term(items[0], ('array', jt))}])"
        if name == "Object":
            return f"con({tid}, [], 'JObject', [{self.term(items[0], ('map', ('str',), jt))}])"
        raise Unreadable(f"json {name}")


def read(text, ty, builder):
    if text.startswith("\u0001opaque"):
        if ty and ty[0] == "arrow":
            raise Unreadable("a function argument: a closure is not recorded, so the call cannot be replayed")
        raise Unreadable("the value's type has no Debug")
    try:
        v = DebugParser(text).parse()
    except DebugParseError as e:
        raise Unreadable(f"Debug text: {e}")
    return builder.term(v, ty)


def signature(ty):
    """Parameters and result of a curried arrow."""
    params = []
    while ty[0] == "arrow":
        params.append(ty[1])
        ty = ty[2]
    return params, ty


def case_terms(rec, def_ty, builder):
    """(argument terms, expected term, result type) of one recorded call."""
    params, res = signature(def_ty)
    args = rec["args"]
    if params == [("unit",)] and not args:
        arg_terms = ["lit(unit)"]
    else:
        if len(args) != len(params):
            raise Unreadable(f"{len(args)} arguments recorded, {len(params)} declared")
        arg_terms = [read(a, t, builder) for a, t in zip(args, params)]
    post = rec.get("post") or []
    if not post:
        expected = read(rec["ret"], res, builder)
    else:
        parts = ([] if rec["ret"] == "()" else [rec["ret"]]) + post
        if len(parts) == 1:
            expected = read(parts[0], res, builder)
        else:
            if res[0] != "tuple" or len(res[1]) != len(parts):
                raise Unreadable("threaded result shape")
            exps = [read(p, t, builder) for p, t in zip(parts, res[1])]
            expected = f"con(std.Tuple{len(parts)}, [{', '.join(show_ty(t) for t in res[1])}], 'Mk', [{', '.join(exps)}])"
    return arg_terms, expected, res


# ---------------------------------------------------------------------------------------------


def load_corpus(crate_dir):
    out = {}
    import gzip
    for f in sorted((crate_dir / "corpus").glob("*.jsonl*")):
        raw = gzip.decompress(f.read_bytes()) if f.suffix == ".gz" else f.read_bytes()
        for line in raw.decode("utf-8").splitlines():
            if line.strip():
                r = json.loads(line)
                out.setdefault(r["id"], []).append(r)
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("crate")
    ap.add_argument("--def", dest="defs", action="append", default=[])
    ap.add_argument("--module", help="every definition of this Rust module (e.g. activation)")
    ap.add_argument("--stats", action="store_true", help="corpus coverage only; nothing is run")
    ap.add_argument("--max-cases", type=int, default=16, help="recorded calls used per definition")
    ap.add_argument("--fuel", type=int, default=50_000_000)
    ap.add_argument("--noema-lang", dest="nl")
    ap.add_argument("--keep", help="write the generated case file here")
    ap.add_argument("--dump", help="write each disagreeing case's value and Rust's record to this directory")
    args = ap.parse_args(argv)

    crate_dir = HERE / args.crate
    # A dependent crate is evaluated with its dependencies' definitions (rule dependency-crate).
    files = checkmod.dependency_files(args.crate) + sorted(crate_dir.glob("*.nl"))
    types = Types(sorted(checkmod.SPEC.glob("*.nl")) + files)
    builder = Builder(types)
    corpus = load_corpus(crate_dir)
    holes = json.loads((crate_dir / "holes.json").read_text(encoding="utf-8"))
    hole_ids = [h["id"] for h in holes]

    if args.stats:
        readable = 0
        reached = 0
        why = {}
        for h in holes:
            recs = corpus.get(h["id"], [])
            if not recs:
                continue
            reached += 1
            d = types.defs.get(h["id"])
            ok = False
            for r in recs[: args.max_cases]:
                try:
                    if d is None or d[0]:
                        raise Unreadable("generic or missing signature")
                    case_terms(r, d[1], builder)
                    ok = True
                except Unreadable as e:
                    key = re.sub(r"\d+", "N", str(e))[:70]
                    why[key] = why.get(key, 0) + 1
            readable += ok
        print(f"{args.crate}: {len(holes)} definitions; {reached} reached by a recorded call; {readable} with a readable call")
        for k, n in sorted(why.items(), key=lambda kv: -kv[1])[:25]:
            print(f"  unreadable x{n}: {k}")
        return 0

    chosen = list(args.defs)
    if args.module:
        pre = f"strata.{args.crate}.{args.module.replace('::', '.')}."
        chosen += [i for i in hole_ids if i.startswith(pre) and i[len(pre):].count(".") <= 1]
    if not chosen:
        ap.error("name --def ID or --module M (or --stats)")

    lines = [f"module strata.{args.crate}.agree."]
    derives = []  # types the cases compare that have no derived equality (missing_eq)
    roots = {}
    report = {}
    shown = {}
    for did in chosen:
        d = types.defs.get(did)
        recs = corpus.get(did, [])
        if d is None:
            report[did] = "no such definition"
            continue
        if d[0]:
            report[did] = "generic: not recorded per instantiation"
            continue
        if not recs:
            report[did] = "no recorded call (no test reaches it)"
            continue
        n_ok = 0
        unread = []
        for r in recs[: args.max_cases]:
            try:
                arg_terms, expected, res = case_terms(r, d[1], builder)
            except Unreadable as e:
                unread.append(str(e))
                continue
            if not closed(res):
                unread.append("result type has no structural equality")
                continue
            call = f"ref({did})"
            for a in arg_terms:
                call = f"app({call}, {a})"
            cid = f"c{len(roots)}"
            for tid in missing_eq(res, types, []):
                if tid not in derives:
                    derives.append(tid)
            lines.append(f"def ${cid} :: arrow(unit, [], bool).")
            lines.append(f"${cid}(U) := app(app(eq({show_ty(res)}), {call}), {expected}).")
            roots[f"strata.{args.crate}.agree.{cid}"] = did
            # The call alone, evaluated only when the case disagrees, so the report can show the
            # value the definition gave beside the value Rust recorded.
            lines.append(f"def ${cid}v :: arrow(unit, [], {show_ty(res)}).")
            lines.append(f"${cid}v(U) := {call}.")
            shown[f"strata.{args.crate}.agree.{cid}"] = (r.get("ret", ""), f"strata.{args.crate}.agree.{cid}v")
            n_ok += 1
        report[did] = f"{n_ok} cases" + (f", {len(unread)} unreadable ({unread[0]})" if unread else "")
    results = {did: [] for did in chosen}
    if roots:
        nl = checkmod.noema_lang(args.nl)
        db = checkmod.spec_store(nl)
        with tempfile.TemporaryDirectory() as td:
            td = pathlib.Path(td)
            combined = td / "agree.nl"
            lines[1:1] = [f"derive {tid} :: [eq]." for tid in derives]
            combined.write_text("\n".join(f.read_text(encoding="utf-8") for f in files) + "\n" + "\n".join(lines) + "\n", encoding="utf-8")
            if args.keep:
                pathlib.Path(args.keep).write_text("\n".join(lines) + "\n", encoding="utf-8")
            cmd = ["eval", "--in", str(combined), "--db", str(db), "--fuel", str(args.fuel)]
            for r in roots:
                cmd += ["--root", r]
            # eval writes nothing to the store; the cached store is read only.
            r = checkmod.run(nl, cmd)
            out = r.stdout + r.stderr
            verdict = {}
            for line in out.splitlines():
                m = re.match(r"^(strata\.[\w.]+\.agree\.c\d+)\s+(.*)$", line)
                if m and m.group(1) in roots:
                    verdict[m.group(1)] = m.group(2)
            # Second pass: the value each disagreeing case gave (not a hole or a fault, which
            # already say why).
            wrong = [c for c, v in verdict.items() if v.strip() == "= Noema.Lit.bool false"]
            gave = {}
            if wrong:
                cmd2 = ["eval", "--in", str(combined), "--db", str(db), "--fuel", str(args.fuel)]
                for c in wrong:
                    cmd2 += ["--root", shown[c][1]]
                out2 = checkmod.run(nl, cmd2)
                text2 = out2.stdout + out2.stderr
                for c in wrong:
                    m = re.search(r"^" + re.escape(shown[c][1]) + r"\s+(.*?)(?=^strata\.[\w.]+\.agree\.c\d+v\s|\Z)", text2, re.M | re.S)
                    gave[c] = " ".join(m.group(1).split()) if m else "?"
        if args.dump and gave:
            dd = pathlib.Path(args.dump)
            dd.mkdir(parents=True, exist_ok=True)
            for c in gave:
                (dd / f"{roots[c]}.{c}.gave.txt").write_text(gave[c] + "\n", encoding="utf-8")
                (dd / f"{roots[c]}.{c}.rust.txt").write_text(str(shown[c][0]) + "\n", encoding="utf-8")
        for c, v in verdict.items():
            if c in gave:
                v = f"gave {gave[c][:300]} ; Rust recorded {' '.join(str(shown[c][0]).split())[:300]}"
            results[roots[c]].append(v)
        if not any(results.values()):
            print(out.strip()[:4000])
    failed = 0
    for did in chosen:
        res = results.get(did, [])
        verdicts = ["true" if x.strip() == "= Noema.Lit.bool true" else x.strip() for x in res]
        ok = bool(verdicts) and all(v == "true" for v in verdicts)
        if not ok:
            failed += 1
        bad = [v for v in verdicts if v != "true"]
        print(f"{'PASS' if ok else 'FAIL'} {did}: {report[did]}" + (f"; {len(bad)} disagree: {bad[0][:200]}" if bad else ""))
    print(f"agree {args.crate}: {len(chosen) - failed}/{len(chosen)} pass")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
