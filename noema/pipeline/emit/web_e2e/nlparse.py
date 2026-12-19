"""Tier-0 .nl parsing and data-term evaluation for the G4 prototype emitters.

Parser/tokenizer conventions follow the G1c functions emitter
(the `fns.functions_emitter` module): same AST tuple shapes, same tokenizer.
A file parser handles `module`, `type` declarations (field lists kept),
`derive` (skipped), `note ... doc("...")`, `def` signatures and equations
(with or without binders). The evaluator turns data terms (con/lit/
arrPush/app-map chains) into plain Python values; ADT instances become
`Con` objects whose fields are named through the parsed type registry.
"""

import re


class ParseError(Exception):
    pass


class Refuse(Exception):
    """Named emitter refusal; `code` is stable for the census/report."""

    def __init__(self, code, message):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message


# --------------------------------------------------------------------------
# Tokenizer (G1c conventions).
# --------------------------------------------------------------------------

_IDENT_START = re.compile(r"[A-Za-z_$]")
_IDENT_CONT = re.compile(r"[A-Za-z0-9_$]")


def _decode_string(raw):
    out = []
    i = 0
    while i < len(raw):
        c = raw[i]
        if c != "\\" or i + 1 >= len(raw):
            out.append(c)
            i += 1
            continue
        n = raw[i + 1]
        simple = {"n": "\n", "t": "\t", "r": "\r", "0": "\0", "\\": "\\",
                  '"': '"', "'": "'", "/": "/"}
        if n in simple:
            out.append(simple[n])
            i += 2
        elif n == "u" and i + 2 < len(raw) and raw[i + 2] == "{":
            j = raw.index("}", i + 3)
            out.append(chr(int(raw[i + 3:j], 16)))
            i = j + 1
        elif n == "u" and i + 6 <= len(raw):
            try:
                out.append(chr(int(raw[i + 2:i + 6], 16)))
                i += 6
            except ValueError:
                out.append(n)
                i += 2
        elif n == "x" and i + 4 <= len(raw):
            try:
                out.append(chr(int(raw[i + 2:i + 4], 16)))
                i += 4
            except ValueError:
                out.append(n)
                i += 2
        else:
            out.append(n)
            i += 2
    return "".join(out)


def tokenize(text):
    toks = []
    i, line = 0, 1
    n = len(text)
    while i < n:
        c = text[i]
        if c == "\n":
            line += 1
            i += 1
            continue
        if c in " \t\r":
            i += 1
            continue
        if c == '"':
            j = i + 1
            raw = []
            while j < n and text[j] != '"':
                if text[j] == "\\" and j + 1 < n:
                    raw.append(text[j:j + 2])
                    j += 2
                else:
                    if text[j] == "\n":
                        line += 1
                    raw.append(text[j])
                    j += 1
            toks.append(("STRING", _decode_string("".join(raw)), line))
            i = j + 1
            continue
        if c == "'":
            j = text.index("'", i + 1)
            toks.append(("QUOTED", text[i + 1:j], line))
            i = j + 1
            continue
        two = text[i:i + 2]
        if two in ("::", "->", "=>", ":="):
            toks.append(("PUNCT", two, line))
            i += 2
            continue
        if c in "()[],.;|:=":
            toks.append(("PUNCT", c, line))
            i += 1
            continue
        if c == "-" and i + 1 < n and text[i + 1].isdigit():
            j = i + 1
            while j < n and text[j].isdigit():
                j += 1
            toks.append(("INT", text[i:j], line))
            i = j
            continue
        if c.isdigit():
            j = i
            while j < n and text[j].isdigit():
                j += 1
            if j + 1 < n and text[j] == "." and text[j + 1].isdigit():
                j += 1
                while j < n and text[j].isdigit():
                    j += 1
                if j < n and text[j] in "eE":
                    j += 1
                    if j < n and text[j] in "+-":
                        j += 1
                    while j < n and text[j].isdigit():
                        j += 1
            toks.append(("INT", text[i:j], line))
            i = j
            continue
        if _IDENT_START.match(c):
            j = i
            while j < n and _IDENT_CONT.match(text[j]):
                j += 1
            while j + 1 < n and text[j] == "." and _IDENT_CONT.match(text[j + 1]):
                j += 1
                while j < n and _IDENT_CONT.match(text[j]):
                    j += 1
            toks.append(("IDENT", text[i:j], line))
            i = j
            continue
        raise ParseError(f"line {line}: unexpected character {c!r}")
    toks.append(("EOF", "", line))
    return toks


# --------------------------------------------------------------------------
# Parser. AST tuples as in G1c: var/str/num/atom/list/call/prim/ref/con/
# case/fn/let/seq/ite/eq/cmp/lit/unit.
# --------------------------------------------------------------------------

class Parser:
    def __init__(self, toks):
        self.toks = toks
        self.i = 0

    def peek(self):
        return self.toks[self.i]

    def next(self):
        t = self.toks[self.i]
        self.i += 1
        return t

    def at_punct(self, p):
        k, v, _ = self.peek()
        return k == "PUNCT" and v == p

    def at_ident(self, name=None):
        k, v, _ = self.peek()
        return k == "IDENT" and (name is None or v == name)

    def expect_punct(self, p):
        k, v, ln = self.next()
        if not (k == "PUNCT" and v == p):
            raise ParseError(f"line {ln}: expected {p!r}, found {v!r}")

    def expect_ident(self):
        k, v, ln = self.next()
        if k != "IDENT":
            raise ParseError(f"line {ln}: expected identifier, found {v!r}")
        return v

    def parse_seq(self):
        e = self.parse_primary()
        if e[0] == "var" and self.at_ident("is"):
            self.next()
            v = self.parse_primary()
            self.expect_punct(",")
            body = self.parse_seq()
            return ("let", e[1], v, body)
        if self.at_punct(","):
            self.next()
            rest = self.parse_seq()
            return ("seq", e, rest)
        return e

    def parse_arg(self):
        return self.parse_primary()

    def _parse_ite_tail(self, arms):
        while True:
            if self.at_punct(";"):
                self.next()
                nxt = self.parse_seq()
                if self.at_punct("->"):
                    self.next()
                    arms.append((nxt, self.parse_seq()))
                    continue
                return nxt
            k, v, ln = self.peek()
            raise ParseError(f"line {ln}: unterminated conditional chain at {v!r}")

    def parse_primary(self):
        k, v, ln = self.next()
        if k == "PUNCT" and v == "(":
            if self.at_punct(")"):
                self.next()
                return ("unit",)
            e = self.parse_seq()
            if self.at_punct("->"):
                self.next()
                arms = [(e, self.parse_seq())]
                els = self._parse_ite_tail(arms)
                self.expect_punct(")")
                return ("ite", arms, els)
            self.expect_punct(")")
            return e
        if k == "PUNCT" and v == "[":
            items = []
            if not self.at_punct("]"):
                while True:
                    items.append(self.parse_arg())
                    if self.at_punct(","):
                        self.next()
                        continue
                    break
            self.expect_punct("]")
            return ("list", items)
        if k == "STRING":
            return ("str", v)
        if k == "INT":
            return ("num", v)
        if k == "QUOTED":
            return ("atom", v)
        if k == "IDENT":
            name = v
            if not self.at_punct("("):
                return ("var", name)
            self.next()
            if name == "case":
                scrut = self.parse_arg()
                self.expect_punct(",")
                self.expect_punct("[")
                arms = []
                while not self.at_punct("]"):
                    self.expect_punct("[")
                    binders = []
                    if not self.at_punct("]"):
                        while True:
                            binders.append(self.expect_ident())
                            if self.at_punct(","):
                                self.next()
                                continue
                            break
                    self.expect_punct("]")
                    self.expect_punct("=>")
                    body = self.parse_arg()
                    arms.append((binders, body))
                    if self.at_punct(","):
                        self.next()
                        continue
                    break
                self.expect_punct("]")
                self.expect_punct(")")
                return ("case", scrut, arms)
            if name == "fn":
                parts = [self.parse_arg()]
                for _ in range(5):
                    self.expect_punct(",")
                    parts.append(self.parse_arg())
                self.expect_punct(")")
                return ("fn", parts[0], parts[1], parts[2], parts[3], parts[4], parts[5])
            if name == "con":
                ty = self.parse_arg()
                self.expect_punct(",")
                targs = self.parse_arg()
                self.expect_punct(",")
                ctor = self.parse_arg()
                self.expect_punct(",")
                args = self.parse_arg()
                self.expect_punct(")")
                return ("con", ty, targs, ctor, args)
            if name == "ref":
                nm = self.expect_ident()
                targs = None
                if self.at_punct(","):
                    self.next()
                    targs = self.parse_arg()
                self.expect_punct(")")
                return ("ref", nm, targs)
            if name == "prim":
                spec = self.parse_arg()
                self.expect_punct(",")
                args = self.parse_arg()
                self.expect_punct(")")
                items = args[1] if args[0] == "list" else []
                return ("prim", spec, items)
            if name == "lit":
                inner = self.parse_arg()
                self.expect_punct(")")
                return ("lit", inner)
            if name == "eq":
                ty = self.parse_arg()
                self.expect_punct(")")
                return ("eq", ty)
            if name == "cmp":
                ty = self.parse_arg()
                self.expect_punct(")")
                return ("cmp", ty)
            args = []
            if not self.at_punct(")"):
                while True:
                    args.append(self.parse_arg())
                    if self.at_punct(","):
                        self.next()
                        continue
                    break
            self.expect_punct(")")
            return ("call", name, args)
        raise ParseError(f"line {ln}: unexpected token {v!r}")

    def parse_ty(self):
        k, v, ln = self.next()
        if k == "PUNCT" and v == "[":
            items = []
            if not self.at_punct("]"):
                while True:
                    items.append(self.parse_ty())
                    if self.at_punct(","):
                        self.next()
                        continue
                    break
            self.expect_punct("]")
            return ("list", items)
        if k != "IDENT":
            raise ParseError(f"line {ln}: expected a type, found {v!r}")
        if self.at_punct("("):
            self.next()
            args = []
            if not self.at_punct(")"):
                while True:
                    args.append(self.parse_ty())
                    if self.at_punct(","):
                        self.next()
                        continue
                    break
            self.expect_punct(")")
            return ("call", v, args)
        return ("var", v)


def _short(name):
    if name.startswith("$"):
        return name[1:]
    if "." in name:  # strata.fn.machine_client_x style
        return name.split(".")[-1]
    return name


def parse_file(text):
    """Parse one .nl fragment.

    Returns dict with: module, types {name: {ctor: [(field, tynode)]}},
    type_params {name: [params]}, notes {short: docstr},
    defs [short names in order], sigs {short: tynode},
    bodies {short: (binders, bodynode)}.
    """
    p = Parser(tokenize(text))
    module = ""
    types = {}
    type_params = {}
    notes = {}
    defs = []
    sigs = {}
    bodies = {}
    while p.peek()[0] != "EOF":
        if p.at_ident("module"):
            p.next()
            module = p.expect_ident()
            p.expect_punct(".")
        elif p.at_ident("type"):
            p.next()
            name = _short(p.expect_ident())
            params = []
            if p.at_punct("("):
                p.next()
                if not p.at_punct(")"):
                    while True:
                        params.append(p.expect_ident())
                        if p.at_punct(","):
                            p.next()
                            continue
                        break
                p.expect_punct(")")
            type_params[name] = params
            p.expect_punct("::")
            variants = {}
            if p.at_punct("."):
                p.expect_punct(".")
                types[name] = variants
                continue
            while True:
                ctor = p.expect_ident()
                rname = ctor.split(".")[-1]
                fields = []
                if p.at_punct("("):
                    p.next()
                    if not p.at_punct(")"):
                        while True:
                            fname = p.expect_ident()
                            p.expect_punct(":")
                            fty = p.parse_ty()
                            fields.append((fname, fty))
                            if p.at_punct(","):
                                p.next()
                                continue
                            break
                    p.expect_punct(")")
                variants[rname] = fields
                if p.at_punct("|"):
                    p.next()
                    continue
                break
            p.expect_punct(".")
            types[name] = variants
        elif p.at_ident("derive"):
            p.next()
            p.expect_ident()
            p.expect_punct("::")
            p.parse_ty() if p.at_punct("[") else p.parse_arg()
            p.expect_punct(".")
        elif p.at_ident("note"):
            p.next()
            nname = p.expect_ident()
            short = _short(nname)
            p.expect_punct("::")
            p.expect_ident()  # doc
            doc = None
            if p.at_punct("("):
                p.next()
                k2, v2, _ = p.next()
                if k2 == "STRING":
                    doc = v2
                p.expect_punct(")")
            p.expect_punct(".")
            if doc is not None:
                notes[short] = doc
        elif p.at_ident("def"):
            p.next()
            name = _short(p.expect_ident())
            p.expect_punct("::")
            sig = p.parse_ty()
            p.expect_punct(".")
            defs.append(name)
            sigs[name] = sig
        else:
            name = _short(p.expect_ident())
            binders = []
            if p.at_punct("("):
                p.next()
                if not p.at_punct(")"):
                    while True:
                        binders.append(p.expect_ident())
                        if p.at_punct(","):
                            p.next()
                            continue
                        break
                p.expect_punct(")")
            p.expect_punct(":=")
            body = p.parse_seq()
            p.expect_punct(".")
            bodies[name] = (binders, body)
    return {"module": module, "types": types, "type_params": type_params,
            "notes": notes, "defs": defs, "sigs": sigs, "bodies": bodies}


# --------------------------------------------------------------------------
# Data-term evaluation.
# --------------------------------------------------------------------------

class Con:
    """An evaluated ADT instance: type short name, constructor, positional args."""

    __slots__ = ("typename", "ctor", "args")

    def __init__(self, typename, ctor, args):
        self.typename = typename
        self.ctor = ctor
        self.args = args

    def __repr__(self):
        return f"<{self.typename}.{self.ctor}({self.args!r})>"


def ty_short(node):
    """Short type name of a con's type node: adt(strata.types.X, []) -> X."""
    if node[0] == "call" and node[1] == "adt":
        inner = node[2][0]
        return inner[1].split(".")[-1] if inner[0] == "var" else "?"
    if node[0] == "var":
        return node[1].split(".")[-1]
    return "?"


def ctor_name(node):
    if node[0] == "atom":
        return node[1]
    if node[0] == "var":
        return node[1].split(".")[-1]
    return "?"


class Evaluator:
    """Evaluates data terms against a registry {shortname: (binders, body)}.

    Cross-file refs resolve through the same registry (def bodies in the
    data fragments reference only std.map helpers; functions are refused).
    """

    def __init__(self, registry, type_fields=None):
        self.registry = registry
        self.type_fields = type_fields or {}
        self.cache = {}
        self.active = set()

    def eval_def(self, name):
        if name in self.cache:
            return self.cache[name]
        if name not in self.registry:
            raise Refuse("EVAL-UNKNOWN-DEF", f"no native def ${name}")
        if name in self.active:
            raise Refuse("EVAL-CYCLE", f"def ${name} refers to itself")
        binders, body = self.registry[name]
        if binders and binders != ["_"]:
            # Nullary data defs use () binders; real binders are refused.
            real = [b for b in binders if b != "_"]
            if real:
                raise Refuse("EVAL-BINDER", f"def ${name} has binders {binders}")
        self.active.add(name)
        try:
            value = self.eval(body)
        finally:
            self.active.discard(name)
        self.cache[name] = value
        return value

    def eval(self, node):
        tag = node[0]
        if tag == "str":
            return node[1]
        if tag == "num":
            raw = node[1]
            return float(raw) if ("." in raw or "e" in raw or "E" in raw) else int(raw)
        if tag == "unit":
            return None
        if tag == "lit":
            return self._eval_lit(node[1])
        if tag == "con":
            return self._eval_con(node)
        if tag == "prim":
            return self._eval_prim(node)
        if tag == "call" and node[1] == "app":
            return self._eval_app(node)
        if tag == "ref":
            return self._eval_ref(node)
        if tag == "list":
            return [self.eval(x) for x in node[1]]
        if tag == "atom":
            return node[1]
        if tag == "var":
            if node[1] in ("true", "false"):
                return node[1] == "true"
            raise Refuse("EVAL-VAR", f"free variable {node[1]} in data term")
        raise Refuse("EVAL-SHAPE", f"cannot evaluate {tag} in a data term")

    def _eval_lit(self, inner):
        if inner[0] == "call":
            head, args = inner[1], inner[2]
            if head in ("str", "u64", "i64", "int", "u32", "i32", "u16", "i16", "u8", "i8"):
                v = self.eval(args[0])
                return str(v) if head == "str" else int(v)
            if head == "f64":
                return float(self.eval(args[0]))
            if head == "bool":
                a = args[0]
                if a[0] == "var":
                    return a[1] == "true"
                return bool(self.eval(a))
        if inner[0] == "str":
            return inner[1]
        if inner[0] == "num":
            return self.eval(inner)
        raise Refuse("EVAL-LIT", f"unsupported literal {inner!r}")

    def _eval_con(self, node):
        _, tynode, _targs, ctornode, argsnode = node
        typename = ty_short(tynode)
        ctor = ctor_name(ctornode)
        argnodes = argsnode[1] if argsnode[0] == "list" else []
        args = [self.eval(a) for a in argnodes]
        if typename == "Option" or tynode == ("var", "std.Option"):
            if ctor == "None":
                return None
            if ctor == "Some":
                return args[0] if args else None
        if typename == "Tuple2" and ctor == "Mk":
            return tuple(args)
        return Con(typename, ctor, args)

    def _prim_name(self, specnode):
        if specnode[0] == "call":
            return specnode[1]
        if specnode[0] == "var":
            return specnode[1].split(".")[-1]
        return "?"

    def _eval_prim(self, node):
        _, specnode, items = node
        name = self._prim_name(specnode)
        if name == "arrEmpty":
            return []
        if name == "arrPush":
            base = self.eval(items[0])
            return list(base) + [self.eval(items[1])]
        if name == "iOfInt":
            return int(self.eval(items[0]))
        raise Refuse("EVAL-PRIM", f"prim {name} is not a data constructor")

    def _app_spine(self, node):
        args = []
        cur = node
        while cur[0] == "call" and cur[1] == "app" and len(cur[2]) >= 2:
            args = list(cur[2][1:]) + args
            cur = cur[2][0]
        return cur, args

    def _eval_app(self, node):
        head, args = self._app_spine(node)
        if head[0] == "ref":
            refname = head[1]
            spine = [self._eval_spine_arg(a) for a in args]
            if refname == "std.map.empty":
                return {}
            if refname == "std.map.insert":
                # spine: [cmp marker, map, key, value]
                if len(spine) != 4:
                    raise Refuse("EVAL-MAP", f"map.insert spine {len(spine)}")
                m = dict(spine[1])
                m[spine[2]] = spine[3]
                return m
            if refname == "std.map.of_entries":
                if len(spine) != 2:
                    raise Refuse("EVAL-MAP", f"map.of_entries spine {len(spine)}")
                return {k: v for k, v in spine[1]}
            if refname == "std.map.of":
                # of_entries twin: spine [cmp, entries]
                if len(spine) != 2:
                    raise Refuse("EVAL-MAP", f"map.of spine {len(spine)}")
                return {k: v for k, v in spine[1]}
            raise Refuse("EVAL-REF", f"ref {refname} is not a data constructor")
        raise Refuse("EVAL-APP", "application head is not a map helper")

    def _eval_spine_arg(self, node):
        if node[0] in ("cmp", "eq"):
            return ("__cmp__", ty_text(node[1]))
        return self.eval(node)

    def _eval_ref(self, node):
        name = node[1]
        if name == "std.map.empty":
            return {}
        short = name.split(".")[-1] if name.startswith("$") is False else name
        if name.startswith("strata.fn.") or name.startswith("strata.types."):
            short = name.split(".")[-1]
            return self.eval_def(short)
        raise Refuse("EVAL-REF", f"ref {name} is not a data constructor")

    def field(self, con, name):
        fields = self.type_fields.get(con.typename, {}).get(con.ctor)
        if fields is None:
            raise Refuse("EVAL-FIELDS", f"no field list for {con.typename}.{con.ctor}")
        names = [f for f, _ in fields]
        if name not in names:
            raise Refuse("EVAL-FIELDS", f"{con.typename}.{con.ctor} has no field {name}")
        return con.args[names.index(name)]

    def fields_dict(self, con):
        fields = self.type_fields.get(con.typename, {}).get(con.ctor)
        if fields is None:
            raise Refuse("EVAL-FIELDS", f"no field list for {con.typename}.{con.ctor}")
        return {fname: con.args[i] for i, (fname, _) in enumerate(fields)}


def unbox(value):
    """Newtype unwrap: X(v) where ctor == typename -> v; else value."""
    if isinstance(value, Con) and value.ctor == value.typename and len(value.args) == 1:
        return value.args[0]
    return value


def enum_name(value):
    """Variant name of a nullary/single con, else None."""
    if isinstance(value, Con):
        return value.ctor
    return None


# --------------------------------------------------------------------------
# Naming (G1a/G2 conventions: spec ids kebab-case; Rust snake_case).
# --------------------------------------------------------------------------

def words_of(pascal):
    return re.findall(r"[A-Z]+(?![a-z])|[A-Z][a-z0-9]*|[a-z0-9]+", pascal)


def kebab(pascal):
    return "-".join(w.lower() for w in words_of(pascal))


def snake(pascal):
    return "_".join(w.lower() for w in words_of(pascal))


def camel_id(spec_id):
    parts = [p for p in spec_id.split("-") if p]
    if not parts:
        return spec_id
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def pascal_id(spec_id):
    return "".join(p[:1].upper() + p[1:] for p in spec_id.split("-") if p)


def ty_text(node):
    """Tier-0 type node back to spec-style text (for catalogue fields)."""
    if node[0] == "var":
        name = node[1]
        if name == "str":
            return "string"
        if name in ("bool", "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "int", "f64", "unit"):
            return name
        return kebab(name.split(".")[-1].lstrip("$"))
    if node[0] == "call":
        head, args = node[1], node[2]
        if head == "adt":
            inner = args[0]
            name = inner[1].split(".")[-1].lstrip("$") if inner[0] == "var" else "?"
            if name == "DurationMs":
                return "duration"
            return kebab(name)
        if head == "option":
            return ty_text(args[0])
        if head == "array":
            return f"list<{ty_text(args[0])}>"
        if head == "set":
            return f"set<{ty_text(args[0])}>"
        if head == "map":
            return f"map<{ty_text(args[0])}, {ty_text(args[1])}>"
        return f"{head}({', '.join(ty_text(a) for a in args)})"
    if node[0] == "list":
        return "[" + ", ".join(ty_text(a) for a in node[1]) + "]"
    return "?"
