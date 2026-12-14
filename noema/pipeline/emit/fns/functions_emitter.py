#!/usr/bin/env python3
"""WG-6902 (G1c) prototype emitter: specc-shaped Rust functions from the native
Noema function definitions in `15-functions.nl` (module `strata.fn`), with the
type shapes of `01-types.nl` (module `strata.types`) as realised by the G1a
emission `types.rs.txt`.

The emitter is importable (`parse_fns`, `parse_types_nl`, `parse_rust_types`,
`analyse`, `emit_functions`, `census`) and runnable as a program:

    python functions_emitter.py [--out functions.rs.txt] [--diff-out fns-diff.txt]

Pipeline: Tier-1 `.nl` text -> generic term AST -> native type inference ->
faultability/errors analysis (verified against the specc oracle signatures in
`crates/model-core/src/functions.rs`) -> Rust rendering in specc's surface
shapes (by-reference parameters for non-Copy types, `Fault`/`Failure<E>`
channels, `support::concat`, tenant-language bridges). Unsupported bodies are
refused by name with a reason and emitted as `unimplemented!` stubs so the
rest of the file still compiles; see REPORT.md.

Ownership strategy (prototype simplification, deliberately cruder than
specc's Form tracking in spec-compiler/src/function/rust.rs): parameters that
specc takes by reference are shadow-cloned into owned locals at the function
opening, every variable use clones (or copies scalars), case scrutinees are
let-bound owned and matched by reference. Correctness over elegance.
"""

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_FNS = None
DEFAULT_TYPES_NL = None
DEFAULT_TYPES_RS = None
DEFAULT_ORACLE = None

HELPER_PREFIXES = ("fmt_", "lang_", "chars_")
# Native helpers whose calls are bridged to specc's tenant_rule_language
# module through the support block (the oracle's own arrangement).
BRIDGES = {
    "lang_eval": "support::eval_tenant_rule_language_expr_env",
    "lang_eval_lookup": "support::eval_lookup_tenant_rule_language_expr_env",
    "lang_check": "support::check_tenant_rule_language_expr_check_env",
}

INT_KINDS = ("i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "i128", "u128")
INT_RANGES = {
    "i8": (-128, 127), "i16": (-32768, 32767), "i32": (-2147483648, 2147483647),
    "i64": (-9223372036854775808, 9223372036854775807),
    "i128": (-170141183460469231731687303715884105728, 170141183460469231731687303715884105727),
    "u8": (0, 255), "u16": (0, 65535), "u32": (0, 4294967295),
    "u64": (0, 18446744073709551615),
    "u128": (0, 340282366920938463463374607431768211455),
    "int": INT_RANGES_I64 if False else (-9223372036854775808, 9223372036854775807),
}
# The native `int` sort is held as Rust i64.
INT_RANGES["int"] = INT_RANGES["i64"]

KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
    "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct",
    "super", "trait", "true", "type", "unsafe", "use", "where", "while",
    "async", "await", "dyn", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
}


class Refuse(Exception):
    """This function/construct cannot be lowered by the prototype."""


class ParseError(Exception):
    pass


# --------------------------------------------------------------------------
# Tokenizer for the Tier-1 .nl fragments emitted by the converter.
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
            # dotted segments (not a trailing clause-final '.')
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
# Parser. AST nodes are tuples:
#   ('var', name) ('str', s) ('num', raw) ('atom', name) ('list', items)
#   ('call', head, args) ('prim', specnode, args) ('ref', name, typeargs|None)
#   ('con', typenode, typearglist, ('atom', ctor), argslist)
#   ('case', scrut, [([binders], body)]) ('fn', self, binder, dom, eff, cod, body)
#   ('let', name, val, body) ('seq', a, b) ('ite', [(c,t)..], else)
#   ('eq', ty) ('cmp', ty) ('lit', innernode) ('unit',)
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

    # -- sequencing: `X is V, Body` and comma sequences --------------------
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
        # positioned just after `cond -> then`; consume through else.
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
            self.next()  # consume (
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

    # -- types (generic nodes, converted later) -----------------------------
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


def parse_fns_file(text):
    """Parse 15-functions.nl into (module, [defdict]) in file order."""
    p = Parser(tokenize(text))
    module = ""
    defs = []
    sigs = {}
    cur = None
    while p.peek()[0] != "EOF":
        if p.at_ident("module"):
            p.next()
            module = p.expect_ident()
            p.expect_punct(".")
        elif p.at_ident("note"):
            p.next()
            nname = p.expect_ident()
            short = nname[1:] if nname.startswith("$") else nname
            p.expect_punct("::")
            kind = p.expect_ident()
            doc = None
            if p.at_punct("("):
                p.next()
                k2, v2, _ = p.next()
                if k2 == "STRING":
                    doc = v2
                p.expect_punct(")")
            p.expect_punct(".")
            if short in sigs and doc:
                sigs[short]["doc"] = doc
        elif p.at_ident("def"):
            p.next()
            name = p.expect_ident()
            p.expect_punct("::")
            sig = p.parse_ty()
            p.expect_punct(".")
            short = name[1:] if name.startswith("$") else name
            cur = {"name": short, "sig": sig, "binders": None, "body": None}
            defs.append(cur)
            sigs[short] = cur
        else:
            name = p.expect_ident()
            short = name[1:] if name.startswith("$") else name
            p.expect_punct("(")
            binders = []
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
            if short not in sigs:
                raise ParseError(f"equation for {short} without a def sig")
            sigs[short]["binders"] = binders
            sigs[short]["body"] = body
    return module, defs


def parse_types_file(text):
    """Parse 01-types.nl into (module, [typedict]) preserving variant order."""
    p = Parser(tokenize(text))
    module = ""
    decls = []
    while p.peek()[0] != "EOF":
        if p.at_ident("module"):
            p.next()
            module = p.expect_ident()
            p.expect_punct(".")
        elif p.at_ident("type"):
            p.next()
            name = p.expect_ident()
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
            p.expect_punct("::")
            variants = []
            if p.at_punct("."):
                p.next()
                variants.append((name.lstrip("$"), []))
            else:
                while True:
                    vname = p.expect_ident()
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
                    variants.append((vname, fields))
                    if p.at_punct("|"):
                        p.next()
                        continue
                    break
                p.expect_punct(".")
            decls.append({"name": name.lstrip("$"), "params": params,
                          "variants": variants})
        elif p.at_ident("note"):
            while not p.at_punct("."):
                if p.peek()[0] == "EOF":
                    raise ParseError("unterminated note")
                p.next()
            p.next()
        elif p.at_ident("derive"):
            while not p.at_punct("."):
                if p.peek()[0] == "EOF":
                    raise ParseError("unterminated derive")
                p.next()
            p.next()
        else:
            raise ParseError(f"unexpected clause start {p.peek()!r}")
    return module, decls


# --------------------------------------------------------------------------
# Native types. Representation (tuples):
#   ('bool',) ('int',) ('str',) ('char',) ('f64',) ('bytes',) ('unit',)
#   ('intkind', 'u64') ('array', T) ('set', T) ('option', T) ('map', K, V)
#   ('adt', dottedname, (args...)) ('arrow', (params...), ret) ('tvar', name)
#   ('unknown',)
# --------------------------------------------------------------------------

UNKNOWN = ("unknown",)
INT = ("int",)
STR = ("str",)
BOOL = ("bool",)


def norm_type_name(name, module):
    if name.startswith("$"):
        return f"{module}.{name[1:]}"
    return name


def to_ty(node, module="strata.types"):
    """Generic parse node -> native type tuple. Raises Refuse on surprises."""
    if node[0] == "var":
        name = node[1]
        if name == "int":
            return INT
        if name == "bool":
            return BOOL
        if name == "str":
            return STR
        if name == "char":
            return ("char",)
        if name == "f64":
            return ("f64",)
        if name == "bytes":
            return ("bytes",)
        if name == "unit":
            return ("unit",)
        if name in INT_KINDS:
            return ("intkind", name)
        if re.fullmatch(r"[A-Z]", name):
            return ("tvar", name)
        return ("adt", norm_type_name(name, module), ())
    if node[0] == "list":
        raise Refuse(f"type in list position {node!r}")
    if node[0] == "call":
        head, args = node[1], node[2]
        if head == "array" and len(args) == 1:
            return ("array", to_ty(args[0], module))
        if head == "set" and len(args) == 1:
            return ("set", to_ty(args[0], module))
        if head == "option" and len(args) == 1:
            return ("option", to_ty(args[0], module))
        if head == "map" and len(args) == 2:
            return ("map", to_ty(args[0], module), to_ty(args[1], module))
        if head == "arrow" and len(args) == 3:
            return ("arrow", (to_ty(args[0], module),), to_ty(args[2], module))
        if head == "adt" and len(args) == 2:
            tname = norm_type_name(args[0][1], module) if args[0][0] == "var" else str(args[0])
            targs = ()
            if args[1][0] == "list":
                targs = tuple(to_ty(a, module) for a in args[1][1])
            if tname == "std.Option" and len(targs) == 1:
                return ("option", targs[0])
            return ("adt", tname, targs)
        if head == "tuple":
            return ("adt", "std.Tuple", tuple(to_ty(a, module) for a in args))
        if head == "tvar" and args:
            return ("tvar", args[0][1] if args[0][0] == "var" else "?")
        raise Refuse(f"unknown type constructor {head}({len(args)})")
    raise Refuse(f"cannot read a type from {node!r}")


def flatten_arrow(ty):
    """arrow type -> ([params], result). Non-arrow -> ([], ty)."""
    params = []
    while ty[0] == "arrow":
        params.extend(ty[1])
        ty = ty[2]
    return params, ty


def ty_text(ty):
    k = ty[0]
    if k in ("bool", "int", "str", "char", "f64", "bytes", "unit"):
        return k
    if k == "intkind":
        return ty[1]
    if k == "array":
        return f"array({ty_text(ty[1])})"
    if k == "set":
        return f"set({ty_text(ty[1])})"
    if k == "option":
        return f"option({ty_text(ty[1])})"
    if k == "map":
        return f"map({ty_text(ty[1])}, {ty_text(ty[2])})"
    if k == "adt":
        base = ty[1].rsplit(".", 1)[-1]
        if ty[2]:
            return f"{ty[1]}[{', '.join(ty_text(a) for a in ty[2])}]"
        return base
    if k == "arrow":
        ps, r = flatten_arrow(ty)
        return "(" + ", ".join(ty_text(p) for p in ps) + " -> " + ty_text(r) + ")"
    if k == "tvar":
        return ty[1]
    return "?"


def subst_ty(ty, subst):
    k = ty[0]
    if k == "tvar":
        return subst.get(ty[1], ty)
    if k in ("array", "set", "option"):
        return (k, subst_ty(ty[1], subst))
    if k == "map":
        return ("map", subst_ty(ty[1], subst), subst_ty(ty[2], subst))
    if k == "adt":
        return ("adt", ty[1], tuple(subst_ty(a, subst) for a in ty[2]))
    if k == "arrow":
        return ("arrow", tuple(subst_ty(p, subst) for p in ty[1]), subst_ty(ty[2], subst))
    return ty


def strip_options(ty):
    while ty[0] == "option":
        ty = ty[1]
    return ty


def is_numeric(ty):
    return ty == INT or ty[0] == "intkind"


def numeric_kind(ty):
    if ty == INT:
        return "i64"
    if ty[0] == "intkind":
        return ty[1]
    return None


def adt_short(name):
    return name.rsplit(".", 1)[-1]


def result_parts(ty):
    """adt Result -> (OkTy, ErrTy) else None."""
    if ty[0] == "adt" and adt_short(ty[1]) == "Result" and len(ty[2]) == 2:
        return ty[2][0], ty[2][1]
    return None


def join_ty(a, b):
    if a == b:
        return a
    if a == UNKNOWN:
        return b
    if b == UNKNOWN:
        return a
    if is_numeric(a) and is_numeric(b):
        return INT if (a == INT or b == INT or numeric_kind(a) == numeric_kind(b)) else a
    if a[0] == "option" and b[0] == "option":
        return ("option", join_ty(a[1], b[1]))
    if a[0] == "option":
        return ("option", join_ty(a[1], b))
    if b[0] == "option":
        return ("option", join_ty(a, b[1]))
    if a[0] == "array" and b[0] == "array":
        return ("array", join_ty(a[1], b[1]))
    if a[0] == "set" and b[0] == "set":
        return ("set", join_ty(a[1], b[1]))
    if a[0] == "array" and b[0] == "set":
        return a
    if a[0] == "set" and b[0] == "array":
        return b
    if a[0] == "map" and b[0] == "map":
        return ("map", join_ty(a[1], b[1]), join_ty(a[2], b[2]))
    if a[0] == "adt" and b[0] == "adt" and a[1] == b[1] and len(a[2]) == len(b[2]):
        return ("adt", a[1], tuple(join_ty(x, y) for x, y in zip(a[2], b[2])))
    return a


# --------------------------------------------------------------------------
# Rust type declarations: parse the G1a emission (types.rs.txt) for shapes
# (variant form, field Rust names/types incl. Box/Arc/double-option, Copy,
# constrained `::new` id types). This is the compat surface the native decls
# do not carry; the emitter must match it exactly to compile.
# --------------------------------------------------------------------------


def _split_top(s, sep=","):
    parts, depth, cur = [], 0, ""
    for ch in s:
        if ch in "(<[{":
            depth += 1
        elif ch in ")>]}":
            depth -= 1
        if ch == sep and depth == 0:
            parts.append(cur)
            cur = ""
        else:
            cur += ch
    if cur.strip():
        parts.append(cur)
    return [p.strip() for p in parts]


def _norm_rust_name(s):
    if s.startswith("types::"):
        return s[len("types::"):]
    if "::" in s and not s.startswith("std::"):
        return s.rsplit("::", 1)[-1]
    return s


def parse_rust_ty(s):
    """Rust type text -> tuple: ('name', path, args) | ('tuple', elems)
    | ('box'|'arc'|'option'|'vec'|'set'|'map'|'result', ...)"""
    s = " ".join(s.split())
    if s.startswith("(") and s.endswith(")"):
        inner = s[1:-1].strip()
        if not inner:
            return ("unit",)
        return ("tuple", tuple(parse_rust_ty(p) for p in _split_top(inner)))
    m = re.match(r"^([A-Za-z_][\w:]*(?:::<[^>]*>)?)\s*$", s)
    wrappers = {
        "Box": "box", "std::sync::Arc": "arc", "Arc": "arc",
        "Option": "option", "Vec": "vec",
        "std::collections::BTreeSet": "set", "BTreeSet": "set",
    }
    lt = s.find("<")
    if lt > 0 and s.endswith(">"):
        head = s[:lt].strip()
        inner = s[lt + 1:-1]
        args = tuple(parse_rust_ty(p) for p in _split_top(inner))
        if head in wrappers:
            kind = wrappers[head]
            if kind in ("box", "arc", "option", "vec", "set"):
                return (kind, args[0]) if args else ("name", head, ())
            return (kind, args)  # map/result
        if head == "std::collections::BTreeMap":
            return ("map", args)
        if head == "Result":
            return ("result", args)
        return ("name", _norm_rust_name(head), args)
    return ("name", _norm_rust_name(s), ())


def _rust_segment_items(text, start):
    """From an item header start, return (header_end_index, body_text)."""
    i = start
    depth_par = 0
    while i < len(text):
        c = text[i]
        if c == "(":
            depth_par += 1
        elif c == ")":
            depth_par -= 1
        elif c == "{" and depth_par == 0:
            depth = 1
            j = i + 1
            while j < len(text) and depth:
                if text[j] == "{":
                    depth += 1
                elif text[j] == "}":
                    depth -= 1
                j += 1
            return i, text[i + 1:j - 1]
        elif c == ";" and depth_par == 0:
            return i, text[start:i]
        i += 1
    return len(text), ""


def _clean_field(chunk):
    chunk = re.sub(r"#\[.*?\]", " ", chunk, flags=re.S)
    chunk = " ".join(chunk.split())
    return chunk.strip().strip(",")


def parse_rust_types(text):
    """name -> dict(kind, copy, constrained, string_enum,
                   fields=[(rust_name, rust_ty_str)] for structs/tuple structs,
                   variants=[(rust_name, shape, [(rust_name, tystr)])])"""
    out = {}
    for m in re.finditer(r"pub (struct|enum) (\w+)", text):
        kind_word, name = m.group(1), m.group(2)
        # derives: look back for the nearest #[derive(...)] above
        pre = text[max(0, m.start() - 600):m.start()]
        dm = re.findall(r"#\[derive\(([^)]*)\)\]", pre)
        derives = set()
        if dm:
            derives = {d.strip() for d in dm[-1].split(",")}
        hdr_end, body = _rust_segment_items(text, m.start())
        body = re.sub(r"//[^\n]*", "", body)
        header = text[m.start():hdr_end]
        entry = {"kind": "struct" if kind_word == "struct" else "enum",
                 "copy": "Copy" in derives, "constrained": False,
                 "string_enum": False, "fields": [], "variants": [],
                 "tuple_fields": []}
        if kind_word == "struct":
            pm = re.search(r"\((.*)\)\s*$", header, re.S)
            if pm and "{" not in header:
                entry["tuple_fields"] = [
                    (None, p.strip()[4:].strip() if p.strip().startswith("pub ")
                     else p.strip())
                    for p in _split_top(pm.group(1)) if p.strip()]
                entry["fields"] = entry["tuple_fields"]
            else:
                fields = []
                for chunk in _split_top(body):
                    c = _clean_field(chunk)
                    fm = re.match(r"^(?:r#)?pub\s+([\w#]+)\s*:\s*(.+)$", c)
                    if fm:
                        fields.append((fm.group(1).replace("r#", ""), fm.group(2).strip()))
                entry["fields"] = fields
        else:
            variants = []
            for chunk in _split_top(body):
                c = _clean_field(chunk)
                if not c:
                    continue
                vm = re.match(r"^(\w+)\s*(?:\((.*)\)|\{(.*)\})?\s*$", c, re.S)
                if not vm:
                    continue
                vname = vm.group(1)
                if vm.group(2) is not None:
                    tys = [t.strip() for t in _split_top(vm.group(2)) if t.strip()]
                    variants.append((vname, "tuple", [(None, t) for t in tys]))
                elif vm.group(3) is not None:
                    flds = []
                    for fc in _split_top(vm.group(3)):
                        f2 = _clean_field(fc)
                        fm = re.match(r"^(?:r#)?(?:pub\s+)?([\w#]+)\s*:\s*(.+)$", f2)
                        if fm:
                            flds.append((fm.group(1).replace("r#", ""), fm.group(2).strip()))
                    variants.append((vname, "struct", flds))
                else:
                    variants.append((vname, "unit", []))
            entry["variants"] = variants
        out[name] = entry
    # constrained: `impl X { pub fn new(` and string enums: `pub fn as_str`
    for m in re.finditer(r"impl (\w+) \{", text):
        _, body = _rust_segment_items(text, m.start())
        name = m.group(1)
        if name in out:
            if "pub fn new(" in body:
                out[name]["constrained"] = True
            if "pub fn as_str(" in body and out[name]["kind"] == "enum":
                out[name]["string_enum"] = True
    return out


def canonical_rust_ty(s):
    """Canonical form of a Rust type for signature comparison."""
    s = " ".join(s.split())
    s = re.sub(r"std::collections::BTreeSet<(.+)>$", r"set<\1>", s)
    s = re.sub(r"std::collections::BTreeMap<(.+)>$", r"map<\1>", s)
    s = s.replace("crate::prelude::Timestamp", "Timestamp")
    s = s.replace("crate::prelude::DurationMs", "DurationMs")
    s = s.replace("types::", "")
    s = re.sub(r"Vec<(.+)>$", r"array<\1>", s)
    s = re.sub(r"Option<(.+)>$", r"option<\1>", s)
    # normalise nested occurrences
    s = s.replace("std::collections::BTreeSet", "set").replace(
        "std::collections::BTreeMap", "map")
    s = re.sub(r"set>(?=<)", "set<", s)
    s = s.replace("Vec<", "array<").replace("Option<", "option<")
    s = s.replace(", ", ",").replace(" >", ">").replace("< ", "<")
    while ",>" in s:
        s = s.replace(",>", ">")
    return s.rstrip(",")


def parse_oracle_signatures(text):
    """name -> (order_index, [(param_name, canonical_ty, by_ref)], canonical_ret)"""
    sigs = {}
    order = []
    for m in re.finditer(r"(?m)^pub fn (\w+)\s*\(", text):
        name = m.group(1)
        # find matching close paren of params
        i = m.end()
        depth = 1
        while i < len(text) and depth:
            if text[i] == "(":
                depth += 1
            elif text[i] == ")":
                depth -= 1
            i += 1
        params_raw = text[m.end():i - 1]
        rest = text[i:]
        rm = re.match(r"\s*->\s*([^{]+?)\s*\{", rest, re.S)
        ret = rm.group(1) if rm else ""
        params = []
        for p in _split_top(params_raw):
            if not p.strip():
                continue
            pm = re.match(r"^(?:mut\s+)?([\w#]+)\s*:\s*(.+)$", p.strip(), re.S)
            if pm:
                ty = " ".join(pm.group(2).split())
                by_ref = ty.startswith("&")
                params.append((pm.group(1), canonical_rust_ty(ty.lstrip("&")), by_ref))
        order.append(name)
        sigs[name] = (len(order) - 1, params, canonical_rust_ty(ret))
    return sigs, order


# --------------------------------------------------------------------------
# The programme: native decls + Rust decl shapes + function definitions,
# type inference, faultability analysis, signature computation.
# --------------------------------------------------------------------------

PSEUDO_TUPLE = {  # single-field pseudo types: (crate path, field native ty)
    "Timestamp": ("crate::prelude::Timestamp", ("intkind", "i64")),
    "DurationMs": ("crate::prelude::DurationMs", ("intkind", "u64")),
    "Uuid": ("uuid::Uuid", STR),
}


class Programme:
    def __init__(self, fns_text, types_nl_text, types_rs_text, oracle_text=None):
        self.fn_module, raw_defs = parse_fns_file(fns_text)
        self.types_module, raw_decls = parse_types_file(types_nl_text)
        self._types_rs_text = types_rs_text
        self.rust_decls = parse_rust_types(types_rs_text)
        # native type decls, keyed by short name
        self.decls = {}
        for d in raw_decls:
            variants = []
            for vname, fields in d["variants"]:
                variants.append((vname, [(fn_, to_ty(ft, self.types_module))
                                          for fn_, ft in fields]))
            self.decls[d["name"]] = {"params": d["params"], "variants": variants}
        # function table
        self.defs = {}
        self.order = []
        for d in raw_defs:
            sig_ty = to_ty(d["sig"], self.fn_module)
            params, ret = flatten_arrow(sig_ty)
            self.defs[d["name"]] = {
                "name": d["name"], "params": params, "ret": ret,
                "binders": d["binders"], "body": d["body"], "sig_ty": sig_ty,
                "doc": d.get("doc")}
            self.order.append(d["name"])
        self.helpers = [n for n in self.order if n.startswith(HELPER_PREFIXES)]
        self.translated = [n for n in self.order if n not in set(self.helpers)]
        # errors per function from the native return type
        self.errors = {}
        for name, d in self.defs.items():
            rp = result_parts(d["ret"])
            if rp is None:
                self.errors[name] = None
            else:
                err = rp[1]
                if err == STR:
                    self.errors[name] = "str"
                elif err[0] == "adt":
                    self.errors[name] = adt_short(err[1])
                else:
                    self.errors[name] = None
        self.faultable = set()
        self._analyse_faults()
        self.sigs = {n: self.signature(n) for n in self.order}
        self.oracle_sigs, self.oracle_order = ({}, [])
        if oracle_text:
            self.oracle_sigs, self.oracle_order = parse_oracle_signatures(oracle_text)

    # -- decl helpers --------------------------------------------------------
    def decl_of(self, ty):
        if ty[0] != "adt":
            return None
        return self.decls.get(adt_short(ty[1]))

    def rust_decl(self, ty):
        if ty[0] != "adt":
            return None
        return self.rust_decls.get(adt_short(ty[1]))

    def _repr_carrier(self, arg, short):
        """True when `arg` contains a string literal that can never satisfy
        the type's pattern (e.g. a problem message carried as a RoleId):
        converter repr-dance, not a real id construction."""
        pat = self._patterns().get(short)
        if not pat:
            return False
        allowed = self._pattern_charset(pat)
        if allowed is None:
            return False
        lits = []

        def collect(n):
            if isinstance(n, tuple):
                if n[0] == "lit" and n[1][0] == "call" and n[1][1] == "str" \
                        and n[1][2]:
                    lits.append(n[1][2][0][1])
                    return
                for x in n[1:]:
                    collect(x)
            elif isinstance(n, list):
                for x in n:
                    collect(x)
        collect(arg)
        return any(ch not in allowed for s in lits for ch in s)

    def _patterns(self):
        if hasattr(self, "_pat_cache"):
            return self._pat_cache
        out = {}
        text = getattr(self, "_types_rs_text", "")
        for m in re.finditer(r'static (\w+)_PATTERN[^=]*=.*?Regex::new\("((?:[^"\\]|\\.)*)"\)', text, re.S):
            out[m.group(1)] = m.group(2)
        # map SCREAMING name -> PascalCase short name via constrained set
        result = {}
        for name in self.rust_decls:
            if not self.rust_decls[name].get("constrained"):
                continue
            scre = re.sub(r"(.)([A-Z][a-z]+)", r"\1_\2", name)
            scre = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", scre).upper()
            # digits in names (e.g. no such case) kept as-is
            if scre in out:
                result[name] = out[scre]
        self._pat_cache = result
        return result

    @staticmethod
    def _pattern_charset(pat):
        allowed = set()
        i = 0
        while i < len(pat):
            c = pat[i]
            if c == "[":
                j = pat.index("]", i)
                body = pat[i + 1:j]
                if body.startswith("^"):
                    return None
                k = 0
                while k < len(body):
                    if body[k] == "\\" and k + 1 < len(body):
                        allowed.add(body[k + 1])
                        k += 2
                    elif k + 2 < len(body) and body[k + 1] == "-":
                        for o in range(ord(body[k]), ord(body[k + 2]) + 1):
                            allowed.add(chr(o))
                        k += 3
                    else:
                        allowed.add(body[k])
                        k += 1
                i = j + 1
            elif c in "^$":
                i += 1
            elif c == ".":
                return None
            elif c == "\\":
                if i + 1 < len(pat):
                    allowed.add(pat[i + 1])
                i += 2
            else:
                allowed.add(c)
                i += 1
        return allowed

    def entries_item_origin(self, src):
        """Origin of fold items over std.map.entries: 'bad' for entries of a
        genuinely string-keyed map (JSON data), 'plain' when the map is built
        in-place from literal keys (a converter repr of an id-keyed map)."""
        if src[0] != "call":
            return "plain"
        head, args = self.collect_spine(src)
        if head[0] != "ref" or head[1] != "std.map.entries":
            return "plain"
        ta = self.typeargs_of(head)
        if not ta or ta[0] != STR:
            return "plain"

        def built(n):
            if n[0] == "ref" and n[1] == "std.map.empty":
                return True
            if n[0] == "call" and n[1] == "app":
                h, a = self.collect_spine(n)
                if h[0] == "ref" and h[1] == "std.map.insert":
                    o = 1 if a and self._is_cmp_arg(a[0]) else 0
                    if len(a) >= o + 3 and is_str_lit(a[o + 1]):
                        return built(a[o])
            return False

        return "plain" if built(args[-1]) else "bad"

    def is_constrained(self, short_name):
        rd = self.rust_decls.get(short_name)
        return bool(rd and rd.get("constrained"))

    def match_cases(self, ty):
        """Cases of a match on `ty`: [{native, rust_name|None, shape,
        fields:[native tys], rust_fields:[(rname, rtystr)|None...]}] or None."""
        if ty[0] == "option":
            return [{"native": "None", "rust": "None", "shape": "unit", "fields": []},
                    {"native": "Some", "rust": "Some", "shape": "tuple", "fields": [ty[1]]}]
        if ty[0] == "adt":
            short, args = adt_short(ty[1]), ty[2]
            if short == "Result" and len(args) == 2:
                return [{"native": "Ok", "rust": "Ok", "shape": "tuple", "fields": [args[0]]},
                        {"native": "Err", "rust": "Err", "shape": "tuple", "fields": [args[1]]}]
            if short == "Option" and len(args) == 1:
                return [{"native": "None", "rust": "None", "shape": "unit", "fields": []},
                        {"native": "Some", "rust": "Some", "shape": "tuple", "fields": [args[0]]}]
            if short == "Tuple2" and len(args) == 2:
                return [{"native": "Tuple2", "rust": None, "shape": "tuple2",
                         "fields": list(args)}]
            if short in PSEUDO_TUPLE:
                return [{"native": short, "rust": short, "shape": "tuple",
                         "fields": [PSEUDO_TUPLE[short][1]]}]
            decl = self.decls.get(short)
            rd = self.rust_decls.get(short)
            if decl is None or rd is None:
                raise Refuse(f"match on undeclared type {short}")
            if rd["kind"] == "struct":
                fields = decl["variants"][0][1] if decl["variants"] else []
                return [{"native": decl["variants"][0][0], "rust": short,
                         "shape": "struct" if rd["fields"] and rd.get("tuple_fields") == [] else "tuple",
                         "fields": [ft for _, ft in fields],
                         "rust_fields": rd["fields"]}]
            # enum: native variants zip rust variants by order
            if len(decl["variants"]) != len(rd["variants"]):
                raise Refuse(f"variant count mismatch for {short}: native "
                             f"{len(decl['variants'])} vs rust {len(rd['variants'])}")
            cases = []
            for (nv, nfields), (rv, shape, rfields) in zip(decl["variants"], rd["variants"]):
                cases.append({"native": nv, "rust": rv, "shape": shape,
                              "fields": [ft for _, ft in nfields],
                              "rust_fields": rfields})
            return cases
        raise Refuse(f"match on non-enumerated type {ty_text(ty)}")

    # -- signatures ----------------------------------------------------------
    @staticmethod
    def is_copy_ty(ty):
        if ty[0] in ("bool", "int", "intkind", "f64", "char", "unit"):
            return True
        if ty[0] == "option":
            return Programme.is_copy_ty(ty[1])
        if ty[0] == "adt" and adt_short(ty[1]) in ("Timestamp", "DurationMs"):
            return True
        return False

    def rust_ty(self, ty):
        k = ty[0]
        if k == "bool":
            return "bool"
        if k == "int":
            return "i64"
        if k == "intkind":
            return ty[1]
        if k == "str":
            return "String"
        if k == "char":
            return "char"
        if k == "f64":
            return "f64"
        if k == "bytes":
            return "Vec<u8>"
        if k == "unit":
            return "()"
        if k == "array":
            return f"Vec<{self.rust_ty(ty[1])}>"
        if k == "set":
            return f"std::collections::BTreeSet<{self.rust_ty(ty[1])}>"
        if k == "option":
            return f"Option<{self.rust_ty(ty[1])}>"
        if k == "map":
            return f"std::collections::BTreeMap<{self.rust_ty(ty[1])}, {self.rust_ty(ty[2])}>"
        if k == "adt":
            short, args = adt_short(ty[1]), ty[2]
            if short == "Timestamp":
                return "crate::prelude::Timestamp"
            if short == "DurationMs":
                return "crate::prelude::DurationMs"
            if short == "Uuid":
                return "uuid::Uuid"
            if short == "Json":
                return "serde_json::Value"
            if short == "Result" and len(args) == 2:
                return f"Result<{self.rust_ty(args[0])}, {self.rust_ty(args[1])}>"
            if short == "Option" and len(args) == 1:
                return f"Option<{self.rust_ty(args[0])}>"
            if short == "Tuple2" and len(args) == 2:
                return f"({self.rust_ty(args[0])}, {self.rust_ty(args[1])})"
            if short == "Tuple":
                return "(" + ", ".join(self.rust_ty(a) for a in args) + ")"
            return f"types::{short}"
        if k == "arrow":
            raise Refuse("function-typed value has no Rust signature shape")
        raise Refuse(f"no Rust type for {ty_text(ty)}")

    def form_of(self, name):
        """'plain' | 'fault' | 'errors' | 'failure' (translated);
        helpers: 'plain' | 'errors' with E='str'."""
        err = self.errors.get(name)
        if name in self.helpers:
            return "errors" if err is not None else "plain"
        fault = name in self.faultable
        if err is not None and fault:
            return "failure"
        if err is not None:
            return "errors"
        if fault:
            return "fault"
        return "plain"

    def signature(self, name):
        d = self.defs[name]
        params = []
        for i, pty in enumerate(d["params"]):
            binder = d["binders"][i] if d["binders"] and i < len(d["binders"]) else f"x{i}"
            by_ref = not self.is_copy_ty(pty)
            params.append({"binder": binder, "ty": pty, "by_ref": by_ref})
        form = self.form_of(name)
        err = self.errors.get(name)
        rp = result_parts(d["ret"])
        if name in self.helpers:
            if rp:
                ret_rust = f"Result<{self.rust_ty(rp[0])}, String>"
            else:
                ret_rust = self.rust_ty(d["ret"])
        else:
            base = rp[0] if rp else d["ret"]
            base_r = self.rust_ty(base)
            if form == "failure":
                ret_rust = f"Result<{base_r}, Failure<types::{err}>>"
            elif form == "errors":
                ret_rust = f"Result<{base_r}, types::{err}>"
            elif form == "fault":
                ret_rust = f"Result<{base_r}, Fault>"
            else:
                ret_rust = base_r
        return {"params": params, "ret": ret_rust, "form": form,
                "ret_ty": d["ret"], "ok_ty": rp[0] if rp else d["ret"]}

    # -- spine helpers ---------------------------------------------------------
    @staticmethod
    def collect_spine(e):
        # native `app` is n-ary curried application: app(F, A, B) applies F to A then B
        args = []
        while e[0] == "call" and e[1] == "app" and len(e[2]) >= 2:
            args = list(e[2][1:]) + args
            e = e[2][0]
        return e, args

    @staticmethod
    def typeargs_of(refnode):
        if refnode[2] is None:
            return []
        if refnode[2][0] == "list":
            return [to_ty(a, "strata.types") for a in refnode[2][1]]
        return []

    def con_type(self, e):
        """native type of a con node"""
        ty_node = e[1]
        name = ty_node[1] if ty_node[0] == "var" else "?"
        name = norm_type_name(name, "strata.types")
        targs = []
        if e[2][0] == "list":
            targs = [to_ty(a, "strata.types") for a in e[2][1]]
        if name == "std.Option" and len(targs) == 1:
            return ("option", targs[0]), e[3][1], e[4][1]
        return ("adt", name, tuple(targs)), e[3][1], e[4][1]

    def prim_spec(self, e):
        spec = e[1]
        if spec[0] == "var":
            return spec[1], []
        if spec[0] == "call":
            return spec[1], spec[2]
        return "?", []

    # -- inference -------------------------------------------------------------
    def infer(self, e, env):
        k = e[0]
        if k == "var":
            if e[1] in env:
                return env[e[1]]
            raise Refuse(f"unbound variable {e[1]}")
        if k == "str":
            return STR
        if k == "num":
            return INT
        if k == "atom":
            raise Refuse("quoted atom as a value")
        if k == "unit":
            return ("unit",)
        if k == "lit":
            return self._lit_ty(e[1])
        if k == "let":
            vt = self.infer(e[2], env)
            env2 = dict(env)
            env2[e[1]] = vt
            return self.infer(e[3], env2)
        if k == "seq":
            self.infer(e[1], env)
            return self.infer(e[2], env)
        if k == "ite":
            out = UNKNOWN
            for c, t in e[1]:
                self.infer(c, env)
                out = join_ty(out, self.infer(t, env))
            return join_ty(out, self.infer(e[2], env))
        if k == "case":
            sty = self.infer(e[1], env)
            cases = self.match_cases(sty)
            out = UNKNOWN
            for idx, (binders, body) in enumerate(e[2]):
                if idx >= len(cases):
                    raise Refuse(f"case has more arms than variants: scrut "
                                 f"{ty_text(sty)} arms={len(e[2])} cases={len(cases)}")
                env2 = dict(env)
                for b, ft in zip(binders, cases[idx]["fields"]):
                    if b != "_":
                        env2[b] = ft
                out = join_ty(out, self.infer(body, env2))
            return out
        if k == "fn":
            dom = to_ty(e[3], "strata.types")
            cod = to_ty(e[5], "strata.types")
            return ("arrow", (dom,), cod)
        if k == "ref":
            name = e[1]
            targs = self.typeargs_of(e)
            if name == "std.map.empty" and len(targs) == 2:
                return ("map", targs[0], targs[1])
            if name.startswith("strata.fn."):
                short = name.rsplit(".", 1)[-1]
                if short in self.defs:
                    d = self.defs[short]
                    return ("arrow", tuple(d["params"]), d["ret"]) if d["params"] \
                        else d["ret"]
            if name.startswith("std.char."):
                return ("arrow", (("char",),), BOOL)
            raise Refuse(f"bare ref {name} as a value")
        if k == "con":
            ty, _, _ = self.con_type(e)
            return ty
        if k == "prim":
            return self._prim_ty(e, env)
        if k == "eq":
            return ("arrow", (to_ty(e[1], "strata.types"),), BOOL)
        if k == "cmp":
            return ("arrow", (to_ty(e[1], "strata.types"),), ("adt", "std.Ordering", ()))
        if k == "call" and e[1] == "app":
            return self._infer_app(e, env)
        if k == "call":
            raise Refuse(f"bare call {e[1]} as a value")
        raise Refuse(f"cannot infer type of {k} node")

    def _lit_ty(self, inner):
        if inner[0] == "call":
            kind, args = inner[1], inner[2]
            if kind == "int":
                return INT
            if kind == "bool":
                return BOOL
            if kind == "str":
                return STR
            if kind in INT_KINDS:
                return ("intkind", kind)
            if kind == "char":
                return ("char",)
            if kind == "f64":
                return ("f64",)
            if kind == "bytes":
                return ("bytes",)
            if kind == "unit":
                return ("unit",)
            raise Refuse(f"literal kind {kind}")
        if inner[0] == "var" and inner[1] == "true":
            return BOOL
        raise Refuse(f"literal {inner!r}")

    def _prim_ty(self, e, env):
        name, sargs = self.prim_spec(e)
        args = e[2]
        def sty(i):
            return to_ty(sargs[i], "strata.types") if i < len(sargs) else UNKNOWN
        if name == "strAppend":
            return STR
        if name in ("strEq", "strLt", "intEq", "intLt", "intLe", "boolNot"):
            return BOOL
        if name in ("intAdd", "intSub", "intMul", "intDiv", "intMod"):
            return INT
        if name == "iBin":
            return sty(1)
        if name == "iCmp":
            return BOOL
        if name == "iConv":
            return sty(1)
        if name == "iToInt":
            return INT
        if name == "iOfInt":
            return sty(0)
        if name == "iUn":
            return sty(1)
        if name == "u64ToInt":
            return INT
        if name == "u64OfInt":
            return ("intkind", "u64")
        if name == "arrLen":
            return INT
        if name == "arrEmpty":
            return ("array", sty(0))
        if name == "arrPush":
            at = self.infer(args[0], env)
            return at if at[0] == "array" else ("array", at[1] if at[0] in ("array", "set") else UNKNOWN)
        if name == "arrGet":
            return sty(0)
        if name == "arrSlice":
            return self.infer(args[0], env)
        if name == "arrFold":
            return sty(1)
        if name == "arrMap":
            if len(args) >= 2 and args[1][0] == "fn":
                binders, body, _ = self._flatten_fn(args[1])
                env2 = dict(env)
                for bn, bt in binders:
                    if bn != "_":
                        env2[bn] = bt
                return ("array", self.infer(body, env2))
            return ("array", sty(1))
        if name == "strLen":
            return INT
        if name == "strByteLen":
            return INT
        if name == "strByteAt":
            return ("intkind", "u8")
        if name == "strSlice":
            return STR
        if name == "strOfInt":
            return STR
        if name == "charToU32":
            return ("intkind", "u32")
        raise Refuse(f"unknown primitive {name}")

    def _infer_app(self, e, env):
        head, args = self.collect_spine(e)
        if head[0] == "ref":
            name = head[1]
            targs = self.typeargs_of(head)
            arg_tys = [self.infer(a, env) for a in args]
            if name.startswith("strata.fn."):
                short = name.rsplit(".", 1)[-1]
                if short in self.defs:
                    d = self.defs[short]
                    if len(args) >= len(d["params"]):
                        return d["ret"]
                    rest = d["params"][len(args):]
                    return ("arrow", tuple(rest), d["ret"])
                raise Refuse(f"call to undefined function {short}")
            if name == "eq":
                return BOOL
            return self._std_ty(name, targs, arg_tys, args, env)
        if head[0] == "eq":
            return BOOL
        if head[0] == "fn":
            # apply curried fn chain
            binders, body, _ = self._flatten_fn(head)
            env2 = dict(env)
            pos = 0
            node = head
            # bind each fn binder to corresponding arg type via fn doms
            fns = []
            cur = head
            while cur[0] == "fn":
                fns.append(cur)
                cur = cur[6]
            if len(args) >= len(fns):
                for fn_node, a in zip(fns, args):
                    env2[fn_node[2][1]] = to_ty(fn_node[3], "strata.types")
                return self.infer(cur, env2)
            return ("arrow", (UNKNOWN,), UNKNOWN)
        if head[0] == "var":
            if head[1] in env and env[head[1]][0] == "arrow":
                ps, r = flatten_arrow(env[head[1]])
                return r if len(args) >= len(ps) else ("arrow", tuple(ps[len(args):]), r)
            raise Refuse(f"call of non-function {head[1]}")
        raise Refuse(f"application head {head[0]}")

    def _flatten_fn(self, e):
        """curried fn node -> ([(binder, domty)], body, codty-of-innermost)"""
        binders = []
        cur = e
        while cur[0] == "fn":
            binders.append((cur[2][1], to_ty(cur[3], "strata.types")))
            cur = cur[6]
        return binders, cur, None

    def _std_ty(self, name, targs, arg_tys, args, env):
        t0 = targs[0] if targs else UNKNOWN
        t1 = targs[1] if len(targs) > 1 else UNKNOWN
        table = {
            "std.array.concat": lambda: arg_tys[0] if arg_tys else UNKNOWN,
            "std.array.any": lambda: BOOL,
            "std.array.all": lambda: BOOL,
            "std.array.filter": lambda: arg_tys[1] if len(arg_tys) > 1 else ("array", t0),
            "std.array.insert_at": lambda: arg_tys[0] if arg_tys else UNKNOWN,
            "std.array.range": lambda: ("array", INT),
            "std.map.get": lambda: ("option", t1),
            "std.map.insert": lambda: arg_tys[0] if arg_tys else ("map", t0, t1),
            "std.map.remove": lambda: arg_tys[0] if arg_tys else ("map", t0, t1),
            "std.map.empty": lambda: ("map", t0, t1),
            "std.map.keys": lambda: ("array", t0),
            "std.map.values": lambda: ("array", t1),
            "std.map.entries": lambda: ("array", ("adt", "std.Tuple2", (t0, t1))),
            "std.set.elements": lambda: ("array", t0),
            "std.set.of_array": lambda: ("set", t0),
            "std.set.size": lambda: INT,
            "std.str.trim": lambda: STR,
            "std.str.starts_with": lambda: BOOL,
            "std.str.ends_with": lambda: BOOL,
            "std.str.contains": lambda: BOOL,
            "std.str.lower_ascii": lambda: STR,
            "std.str.is_ascii": lambda: BOOL,
            "std.str.chars": lambda: ("array", ("char",)),
            "std.str.all_chars": lambda: BOOL if len(arg_tys) >= 2
                else ("array", ("char",)),
            "std.str.char_at": lambda: ("char",),
            "std.str.bytes": lambda: ("array", INT),
            "std.char.is_ascii_lower": lambda: BOOL,
            "std.char.is_ascii_digit": lambda: BOOL,
            "std.char.is_control": lambda: BOOL,
            "std.char.code": lambda: INT,
        }
        if name in table:
            # map.insert/remove/get take a leading cmp(...) spine argument
            tys = arg_tys
            if name in ("std.map.get", "std.map.insert", "std.map.remove") and tys and \
                    self._is_cmp_arg(args[0]):
                tys = tys[1:]
                arg_tys = tys
            return table[name]()
        raise Refuse(f"unknown std function {name}")

    @staticmethod
    def _is_cmp_arg(node):
        return node[0] == "cmp"

    # -- faultability ----------------------------------------------------------
    _FAULT_PRIMS_ANY = {"intAdd", "intSub", "intMul", "intDiv", "intMod"}

    def _analyse_faults(self):
        changed = True
        while changed:
            changed = False
            for name in self.translated:
                if name in self.faultable:
                    continue
                d = self.defs[name]
                env = {}
                for p, b in zip(d["params"], d["binders"] or []):
                    env[b] = p
                try:
                    if self._walk_faults(d["body"], env):
                        self.faultable.add(name)
                        changed = True
                except Refuse:
                    pass

    def _walk_faults(self, e, env, suppress=False, key_pos=False, origins=None,
                     suppress_new=False):
        """Fault walk. `suppress` is set inside strOfInt/iCmp operands (specc
        converts there without a fault: numbers are stringified / compared as
        wide keys); `key_pos` is set for map-key arguments (built directly)."""
        if origins is None:
            origins = {}
        k = e[0]
        if k == "prim":
            name, sargs = self.prim_spec(e)
            fault = False
            if name == "iBin":
                fault = True
            elif name in self._FAULT_PRIMS_ANY:
                fault = True
            elif name == "iOfInt":
                tt = to_ty(sargs[0], "strata.types") if sargs else UNKNOWN
                fault = not (tt == INT or tt == ("intkind", "i64"))
            elif name == "u64OfInt":
                fault = True
            elif name == "u64ToInt":
                fault = True
            elif name == "iToInt":
                tt = to_ty(sargs[0], "strata.types") if sargs else UNKNOWN
                fault = tt == ("intkind", "u64")
            elif name == "iConv" and len(sargs) >= 2:
                a = numeric_kind(to_ty(sargs[0], "strata.types"))
                b = numeric_kind(to_ty(sargs[1], "strata.types"))
                if a and b:
                    alo, ahi = INT_RANGES[a]
                    blo, bhi = INT_RANGES[b]
                    fault = not (blo <= alo and ahi <= bhi)
            elif name == "iUn":
                fault = True
            if name in ("iOfInt", "u64OfInt", "u64ToInt", "iToInt", "iConv"):
                fault = fault and not suppress
                if name in ("iOfInt", "u64OfInt") and e[2] \
                        and e[2][0][0] == "prim" \
                        and self.prim_spec(e[2][0])[0] == "arrLen":
                    fault = False
            child_suppress = suppress or name in ("strOfInt", "iCmp", "intEq",
                                                  "intLt", "intLe")
            if name in ("strOfInt", "iCmp", "intEq", "intLt", "intLe"):
                suppress_new = True
            sub = False
            if name == "arrFold" and len(e[2]) >= 3 and e[2][2][0] == "fn":
                binders, body, _ = self._flatten_fn(e[2][2])
                env2 = dict(env)
                item_origin = self.entries_item_origin(e[2][0])
                o2 = dict(origins)
                for bn, bt in binders:
                    if bn != "_":
                        env2[bn] = bt
                        o2[bn] = "plain"
                if len(binders) >= 2 and binders[1][0] != "_":
                    o2[binders[1][0]] = item_origin
                sub = self._walk_faults(body, env2, child_suppress, origins=o2, suppress_new=suppress_new) \
                    or sub
                for a in e[2][:2]:
                    sub = self._walk_faults(a, env, child_suppress, origins=origins, suppress_new=suppress_new) or sub
                return fault or sub
            if name == "arrMap" and len(e[2]) >= 2 and e[2][1][0] == "fn":
                binders, body, _ = self._flatten_fn(e[2][1])
                env2 = dict(env)
                for bn, bt in binders:
                    if bn != "_":
                        env2[bn] = bt
                sub = self._walk_faults(body, env2, child_suppress, origins=origins, suppress_new=suppress_new) \
                    or sub
                sub = self._walk_faults(e[2][0], env, child_suppress, origins=origins, suppress_new=suppress_new) or sub
                return fault or sub
            for a in e[2]:
                sub = self._walk_faults(a, env, child_suppress, origins=origins, suppress_new=suppress_new) or sub
            return fault or sub
        if k == "con":
            ty, ctor, args = self.con_type(e)
            short = adt_short(ty[1]) if ty[0] == "adt" else ""
            fault = False
            if self.is_constrained(short) and args and not key_pos \
                    and not suppress_new \
                    and not self._repr_carrier(args[0], short):
                a0 = args[0]
                if not is_str_lit(a0) and origin_of(a0, origins) == "bad":
                    identity = False
                    try:
                        identity = self.infer(a0, env) == ty
                    except Refuse:
                        pass
                    if not identity and a0[0] == "case" and len(a0[2]) == 1:
                        try:
                            identity = self.infer(a0[1], env) == ty
                        except Refuse:
                            pass
                    fault = not identity
                    if fault and __import__("os").environ.get("WG_DEBUG_WALK"):
                        print("WALKFAULT con", short, "argkind", a0[0],
                              "origin", origin_of(a0, origins), file=sys.stderr)
            sub = False
            decl = self.decls.get(short)
            arg_suppress = suppress or (decl is not None
                                        and len(decl["variants"]) == 1
                                        and short not in PSEUDO_TUPLE)
            for a in args:
                sub = self._walk_faults(a, env, arg_suppress, origins=origins,
                                        suppress_new=suppress_new) or sub
            return fault or sub
        if k == "call" and e[1] == "app":
            head, args = self.collect_spine(e)
            fault = False
            if head[0] == "ref" and head[1].startswith("strata.fn."):
                short = head[1].rsplit(".", 1)[-1]
                if short in self.faultable:
                    fault = True
            sub = False
            key_idx = None
            if head[0] == "ref" and head[1] in ("std.map.get", "std.map.remove"):
                o = 1 if args and self._is_cmp_arg(args[0]) else 0
                key_idx = o + 1
            app_suppress = suppress or head[0] == "eq"
            for i, a in enumerate(args):
                sub = self._walk_faults(a, env, app_suppress,
                                        key_pos=(i == key_idx),
                                        origins=origins, suppress_new=suppress_new) or sub
            return fault or sub
        if k == "fn":
            binders, body, _ = self._flatten_fn(e)
            env2 = dict(env)
            o2 = dict(origins)
            for bn, bt in binders:
                if bn != "_":
                    env2[bn] = bt
                    o2[bn] = "plain"
            return self._walk_faults(body, env2, suppress, origins=o2, suppress_new=suppress_new)
        if k == "let":
            sub = self._walk_faults(e[2], env, suppress, origins=origins, suppress_new=suppress_new)
            vt = UNKNOWN
            try:
                vt = self.infer(e[2], env)
            except Refuse:
                pass
            env2 = dict(env)
            env2[e[1]] = vt
            o2 = dict(origins)
            o2[e[1]] = origin_of(e[2], origins)
            return sub or self._walk_faults(e[3], env2, suppress, origins=o2, suppress_new=suppress_new)
        if k == "seq":
            return self._walk_faults(e[1], env, suppress, origins=origins, suppress_new=suppress_new) \
                or self._walk_faults(e[2], env, suppress, origins=origins, suppress_new=suppress_new)
        if k == "ite":
            sub = False
            for c, tt in e[1]:
                sub = self._walk_faults(c, env, suppress, origins=origins, suppress_new=suppress_new) \
                    or self._walk_faults(tt, env, suppress, origins=origins, suppress_new=suppress_new)
            return sub or self._walk_faults(e[2], env, suppress, origins=origins, suppress_new=suppress_new)
        if k == "case":
            sub = self._walk_faults(e[1], env, suppress, origins=origins, suppress_new=suppress_new)
            try:
                sty = self.infer(e[1], env)
                cases = self.match_cases(sty)
            except Refuse:
                cases = []
            for idx, (binders, body) in enumerate(e[2]):
                env2 = dict(env)
                o2 = dict(origins)
                if idx < len(cases):
                    declared_case = sty[0] == "adt" and \
                        adt_short(sty[1]) in self.decls
                    scrut_bad = origin_of(e[1], origins) == "bad"
                    for b, ft in zip(binders, cases[idx]["fields"]):
                        if b != "_":
                            env2[b] = ft
                            o2[b] = "bad" if ft == STR and \
                                (declared_case or scrut_bad) else "plain"
                sub = self._walk_faults(body, env2, suppress, origins=o2, suppress_new=suppress_new) or sub
            return sub
        if k == "list":
            sub = False
            for a in e[1]:
                sub = self._walk_faults(a, env, suppress, origins=origins, suppress_new=suppress_new) or sub
            return sub
        return False

    def may_exit(self, e, env, helper_mode):
        """Conservative: rendering `e` may emit `?` (only matters for lets)."""
        if helper_mode:
            return False
        try:
            return self._walk_faults(e, env)
        except Exception:
            return True


# --------------------------------------------------------------------------
# Rendering. Bindings: {native_name: Binding(ty, form, wrappers, rust)} with
# form 'place' (owned local) or 'ref' (borrowed match binder). Every use of a
# variable is an owned render: place expressions are transformed by their
# wrapper stack (Box/Arc deref, Option<Box> as_deref, double-option flatten)
# and cloned.
# --------------------------------------------------------------------------


def snake(name):
    if name == "_":
        return "_"
    s = re.sub(r"(.)([A-Z][a-z]+)", r"\1_\2", name)
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    return s.lower()


def rust_ident(s):
    if s in KEYWORDS:
        return s + "_"
    return s


def raw_field(s):
    return ("r#" + s) if s in KEYWORDS else s


def esc_str(s):
    out = ['"']
    for ch in s:
        o = ord(ch)
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif o < 0x20 or o == 0x7F:
            out.append(f"\\u{{{o:x}}}")
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def esc_char(ch):
    if ch == "'":
        return "\\'"
    if ch == "\\":
        return "\\\\"
    if ch == "\n":
        return "\\n"
    if ch == "\r":
        return "\\r"
    if ch == "\t":
        return "\\t"
    o = ord(ch)
    if o < 0x20 or o == 0x7F:
        return f"\\u{{{o:x}}}"
    return ch


def classify_wrappers(nat, rt):
    """Wrappers between a Rust field type `rt` and the native type `nat`:
    () | ('Box',) | ('Arc',) | ('OptionBox',) | ('DblOption',)."""
    wraps = []
    while True:
        if rt[0] == "box":
            wraps.append("Box")
            rt = rt[1]
            continue
        if rt[0] == "arc":
            wraps.append("Arc")
            rt = rt[1]
            continue
        if nat[0] == "option" and rt[0] == "option":
            inner = rt[1]
            if inner[0] == "box" and nat[1][0] != "option":
                wraps.append("OptionBox")
                rt = inner[1]
                nat = nat[1]
                continue
            if inner[0] == "arc" and nat[1][0] != "option":
                wraps.append("OptionArc")
                rt = inner[1]
                nat = nat[1]
                continue
            if inner[0] == "option" and nat[1][0] != "option":
                wraps.append("DblOption")
                rt = inner[1]
                nat = nat[1]
                continue
            rt = inner
            nat = nat[1]
            continue
        break
    return tuple(wraps)


def strip_wrappers(nat, rt, wrappers):
    """(nat, rt) after removing the wrapper layers classify_wrappers found."""
    for w in wrappers:
        if w in ("Box", "Arc"):
            rt = rt[1]
        elif w in ("OptionBox", "OptionArc"):
            rt = rt[1][1]
            nat = nat[1]
        elif w == "DblOption":
            rt = rt[1]
    return nat, rt


def wrap_value(code, wrappers):
    if code.strip() == "None" and wrappers and wrappers[0] in ("OptionBox", "OptionArc"):
        return "None"
    for w in wrappers:
        if w == "Box":
            code = f"Box::new({code})"
        elif w == "Arc":
            code = f"std::sync::Arc::new({code})"
        elif w == "OptionBox":
            code = f"({code}).map(|__v| Box::new(__v))"
        elif w == "OptionArc":
            code = f"({code}).map(|__v| std::sync::Arc::new(__v))"
        elif w == "DblOption":
            code = f"Some({code})"
    return code


def owned_from_place(place, wrappers):
    expr = place
    for w in wrappers:
        if w in ("Box", "Arc"):
            expr = f"(*({expr}))"
        elif w in ("OptionBox", "OptionArc"):
            return f"({expr}).as_deref().cloned()"
        elif w == "DblOption":
            return f"({expr}).clone().flatten()"
    return f"({expr}).clone()"


def is_str_lit(node):
    return (node[0] == "lit" and node[1][0] == "call" and node[1][1] == "str")


def var_used(node, name):
    if isinstance(node, tuple):
        if len(node) >= 2 and node[0] == "var" and node[1] == name:
            return True
        return any(var_used(x, name) for x in node
                   if isinstance(x, (tuple, list)))
    if isinstance(node, list):
        return any(var_used(x, name) for x in node)
    return False


class Binding:
    __slots__ = ("ty", "form", "wrappers", "rust", "origin", "rt")

    def __init__(self, ty, form, wrappers, rust, origin="plain", rt=None):
        self.ty = ty
        self.form = form
        self.wrappers = wrappers
        self.rust = rust
        self.rt = rt
        # 'plain' | 'bad': 'bad' marks a string computed from data (a prim/app
        # result, or a binder over a declared str field); building a
        # constrained id from it faults in specc (see walk).
        self.origin = origin

    def place(self):
        return self.rust if self.form == "place" else f"(*{self.rust})"


class Ctx:
    def __init__(self, prog, name):
        self.prog = prog
        self.name = name
        self.helper_mode = name in prog.helpers
        self.form = prog.form_of(name)
        self.errors = prog.errors.get(name)
        self.counter = 0
        self.allocated = set()
        self.suppress = 0
        self.suppress_new = 0

    def fresh(self, prefix):
        self.counter += 1
        return f"{prefix}{self.counter}"

    def alloc(self, native_name):
        base = rust_ident(snake(native_name))
        cand = base
        n = 0
        while cand in self.allocated:
            n += 1
            cand = f"{base}_{n}"
        self.allocated.add(cand)
        return cand

    def err_val(self, op):
        if self.errors is not None and not self.helper_mode:
            return f'Failure::Fault(Fault {{ op: "{op}" }})'
        return f'Fault {{ op: "{op}" }}'


def origin_of(node, origins):
    """'bad' if evaluating `node` produces a freshly computed string value
    (prim/app), or a var bound to one / to a declared-str field."""
    k = node[0]
    if k == "var":
        return origins.get(node[1], "plain")
    if k == "prim" or (k == "call" and node[1] == "app"):
        return "bad"
    if k == "ite":
        vals = [origin_of(b, origins) for _, b in node[1]]
        vals.append(origin_of(node[2], origins))
        return "bad" if "bad" in vals else "plain"
    if k == "let":
        o2 = dict(origins)
        o2[node[1]] = origin_of(node[2], origins)
        return origin_of(node[3], o2)
    if k == "seq":
        return origin_of(node[2], origins)
    return "plain"


def origin_of_r(node, env):
    origins = {k: b.origin for k, b in env.items()}
    return origin_of(node, origins)


def rt_str(rt):
    """Parsed Rust type -> type text in rust_ty() style."""
    k = rt[0]
    if k == "name":
        name = rt[1]
        if name in ("Timestamp", "DurationMs"):
            return f"crate::prelude::{name}"
        if name == "Uuid":
            return "uuid::Uuid"
        if name[:1].isupper() and name not in ("String",):
            return f"types::{name}"
        return name
    if k == "arc":
        return f"std::sync::Arc<{rt_str(rt[1])}>"
    if k == "box":
        return f"Box<{rt_str(rt[1])}>"
    if k == "option":
        return f"Option<{rt_str(rt[1])}>"
    if k == "vec":
        return f"Vec<{rt_str(rt[1])}>"
    if k == "set":
        return f"std::collections::BTreeSet<{rt_str(rt[1])}>"
    if k == "map":
        return f"std::collections::BTreeMap<{rt_str(rt[1][0])}, {rt_str(rt[1][1])}>"
    if k == "tuple":
        return "(" + ", ".join(rt_str(x) for x in rt[1]) + ")"
    if k == "unit":
        return "()"
    return "?"


class Renderer:
    def __init__(self, prog):
        self.prog = prog

    # -- coercions -------------------------------------------------------------
    def conv_int(self, code, a, b, ctx):
        if a == b:
            return code
        alo, ahi = INT_RANGES[a]
        blo, bhi = INT_RANGES[b]
        if blo <= alo and ahi <= bhi:
            return f"{b}::from({code})"
        if ctx.helper_mode or ctx.suppress:
            return f"({code}) as {b}"
        return f"{b}::try_from({code}).map_err(|_| {ctx.err_val('as')})?"

    def repr_of(self, ty):
        """Representation type of a newtype/pseudo, else None."""
        if ty[0] != "adt":
            return None
        short = adt_short(ty[1])
        if short in PSEUDO_TUPLE:
            return PSEUDO_TUPLE[short][1]
        decl = self.prog.decls.get(short)
        rd = self.prog.rust_decls.get(short)
        if decl and rd and rd["kind"] == "struct" and rd.get("tuple_fields"):
            if len(decl["variants"]) == 1 and len(decl["variants"][0][1]) == 1:
                return decl["variants"][0][1][0][1]
        return None

    def coerce(self, code, node, frm, to, ctx):
        if frm == to or frm == UNKNOWN or to == UNKNOWN:
            return code
        # enum string type -> String
        if to == STR and frm[0] == "adt":
            rd = self.prog.rust_decls.get(adt_short(frm[1]))
            if rd and rd.get("string_enum"):
                return f"({code}).as_str().to_string()"
        if is_numeric(frm) and is_numeric(to):
            return self.conv_int(code, numeric_kind(frm), numeric_kind(to), ctx)
        if to[0] == "option" and frm[0] != "option":
            return f"Some({self.coerce(code, node, frm, to[1], ctx)})"
        if frm[0] == "option" and to[0] == "option":
            inner = self.coerce("__v", node, frm[1], to[1], ctx)
            return f"{{ match ({code}) {{ Some(__v) => Some({inner}), None => None }} }}"
        if frm[0] == "option":
            raise Refuse(f"option {ty_text(frm)} stands where {ty_text(to)} is expected")
        # newtype unwrap / wrap, through representations
        frep = self.repr_of(frm)
        trep = self.repr_of(to)
        if frep is not None and to == frep:
            return f"({code}).0"
        if trep is not None and frm == trep:
            return self._wrap_newtype(code, node, to, ctx)
        if frep is not None and trep is not None:
            c1 = f"({code}).0"
            c2 = self.coerce(c1, node, frep, trep, ctx)
            return self._wrap_newtype(c2, node, to, ctx)
        if frep is not None and (is_numeric(to) or to in (STR, BOOL, ("char",))):
            return self.coerce(f"({code}).0", node, frep, to, ctx)
        if trep is not None and (is_numeric(frm) or frm in (STR, BOOL, ("char",))):
            c1 = self.coerce(code, node, frm, trep, ctx)
            return self._wrap_newtype(c1, node, to, ctx)
        # list <-> set interchange
        if frm[0] in ("array", "set") and to[0] in ("array", "set"):
            if frm[1] == to[1]:
                return f"({code}).into_iter().collect::<{self.prog.rust_ty(to)}>()"
            item = self.coerce("__item", node, frm[1], to[1], ctx)
            target = self.prog.rust_ty(to)
            if to[0] == "set":
                body = f"__out.insert({item});"
            else:
                body = f"__out.push({item});"
            return (f"{{ let mut __out: {target} = Default::default(); "
                    f"for __item in ({code}) {{ {body} }} __out }}")
        if frm[0] == "map" and to[0] == "map":
            if frm[1] == to[1] and frm[2] == to[2]:
                return code
            kt = self.coerce("__k", node, frm[1], to[1], ctx)
            vt = self.coerce("__v", node, frm[2], to[2], ctx)
            return (f"{{ let mut __out: {self.prog.rust_ty(to)} = Default::default(); "
                    f"for (__k, __v) in ({code}) {{ __out.insert({kt}, {vt}); }} __out }}")
        raise Refuse(f"coercion {ty_text(frm)} -> {ty_text(to)} unsupported")

    def _wrap_newtype(self, code, node, to, ctx):
        short = adt_short(to[1])
        if short == "Uuid":
            raise Refuse("uuid construction")
        if short in PSEUDO_TUPLE:
            return f"{PSEUDO_TUPLE[short][0]}({code})"
        if self.prog.is_constrained(short) and not ctx.helper_mode and \
                not (node is not None and is_str_lit(node)):
            return f"types::{short}::new({code}).map_err(|_| {ctx.err_val('new')})?"
        return f"types::{short}({code})"

    def _deep_transform(self, code, nat, rt, mode):
        """Convert an owned `code` between the native shape `nat` and the Rust
        field shape `rt` where they differ only by nested Arc/Box wrappers
        (e.g. map<RecordId, Record> vs BTreeMap<RecordId, Arc<Record>>).
        mode 'out': Rust -> native; 'in': native -> Rust. Clone/map only."""
        if parse_rust_ty(self.prog.rust_ty(nat)) == rt:
            return code
        if mode == "out" and rt[0] in ("arc", "box"):
            inner = f"(*({code})).clone()"
            return self._deep_transform(inner, nat, rt[1], mode)
        if mode == "in" and rt[0] in ("arc", "box"):
            inner = self._deep_transform(code, nat, rt[1], mode)
            ctor = "std::sync::Arc::new" if rt[0] == "arc" else "Box::new"
            return f"{ctor}({inner})"
        target = self.prog.rust_ty(nat) if mode == "out" else rt_str(rt)
        if rt[0] == "vec" and nat[0] in ("array", "set"):
            inner = self._deep_transform("__v", nat[1], rt[1], mode)
            return (f"{{ ({code}).into_iter().map(|__v| {inner})"
                    f".collect::<{target}>() }}")
        if rt[0] == "set" and nat[0] in ("array", "set"):
            inner = self._deep_transform("__v", nat[1], rt[1], mode)
            return (f"{{ ({code}).into_iter().map(|__v| {inner})"
                    f".collect::<{target}>() }}")
        if rt[0] == "map" and nat[0] == "map":
            kt = self._deep_transform("__k", nat[1], rt[1][0], mode)
            vt = self._deep_transform("__v", nat[2], rt[1][1], mode)
            return (f"{{ let mut __out: {target} = Default::default(); "
                    f"for (__k, __v) in ({code}) {{ __out.insert({kt}, {vt}); }} __out }}")
        if rt[0] == "tuple" and nat[0] == "adt" \
                and adt_short(nat[1]) in ("Tuple2", "Tuple") \
                and len(rt[1]) == len(nat[2]):
            parts = [self._deep_transform(f"__t{i}", a, r, mode)
                     for i, (a, r) in enumerate(zip(nat[2], rt[1]))]
            if mode == "out":
                names = ", ".join(f"__t{i}" for i in range(len(parts)))
                return ("{{ let (" + names + f") = ({code}); ("
                        + ", ".join(parts)
                        + ("," if len(parts) == 1 else "") + ") }}")
            return "(" + ", ".join(parts) + ")"
        if rt[0] == "option" and nat[0] == "option":
            if code.strip() == "None":
                return "None"
            inner = self._deep_transform("__v", nat[1], rt[1], mode)
            return f"{{ match ({code}) {{ Some(__v) => Some({inner}), None => None }} }}"
        raise Refuse(f"deep field shape {ty_text(nat)} vs {rt} unsupported")

    def wrap_field(self, code, nat, rt_str):
        rt = parse_rust_ty(rt_str)
        wraps = classify_wrappers(nat, rt)
        code = wrap_value(code, wraps)
        nat2, rt2 = strip_wrappers(nat, rt, wraps)
        if parse_rust_ty(self.prog.rust_ty(nat2)) != rt2:
            code = self._deep_transform(code, nat2, rt2, "in")
        return code

    # -- top-level render --------------------------------------------------------
    def render(self, e, env, want, ctx, tail=None):
        if tail is not None:
            return self._render_tail(e, env, want, ctx, tail)
        t = self._infer(e, env)
        code = self._raw(e, env, want, ctx)
        if want is not None and t != want:
            code = self.coerce(code, e, t, want, ctx)
        return code

    def _render_tail(self, e, env, want, ctx, tail):
        if e[0] == "call" and e[1] == "app":
            head, _args = self.prog.collect_spine(e)
            if head[0] == "ref" and head[1].startswith("strata.fn."):
                short = head[1].rsplit(".", 1)[-1]
                if short in self.prog.defs and short not in BRIDGES:
                    bare = self._call_bare(e, env, ctx)
                    return self._tail_adjust(bare, short, ctx, tail)
            # bridges return Result<_, String>: native-error form
            code = self.render(e, env, want, ctx)
            return self._tail_wrap_code(code, ctx, tail)
        if e[0] == "con":
            ty, _, _ = self.prog.con_type(e)
            if ty[0] == "adt" and adt_short(ty[1]) == "Result":
                return self._con(e, env, want, ctx, tail=tail)
            code = self.render(e, env, want, ctx)
            return self._tail_wrap_code(code, ctx, tail)
        if e[0] in ("let", "seq", "ite", "case"):
            return self._raw(e, env, want, ctx, tail=tail)
        code = self.render(e, env, want, ctx)
        return self._tail_wrap_code(code, ctx, tail)

    def _tail_wrap_code(self, code, ctx, tail):
        if tail == "failure":
            return (f"match ({code}) {{ Ok(__v) => Ok(__v), "
                    f"Err(__e) => Err(Failure::Error(__e)) }}")
        if tail == "fault":
            return f"Ok({code})"
        return code  # errors: native Result form already matches

    def _tail_adjust(self, bare, callee, ctx, tail):
        cf = self.prog.form_of(callee)
        if tail == "failure":
            if cf == "failure":
                return bare
            if cf == "errors":
                return f"({bare}).map_err(|__e| Failure::Error(__e))"
            if cf == "fault":
                return f"({bare}).map_err(|__f| Failure::Fault(__f))"
            return f"Ok({bare})"
        if tail == "errors":
            if cf == "errors":
                return bare
            if cf == "plain":
                return f"Ok({bare})"
            raise Refuse(f"tail call to {callee} ({cf}) in an errors-only function")
        if tail == "fault":
            if cf == "fault":
                return bare
            if cf == "plain":
                return f"Ok({bare})"
            raise Refuse(f"tail call to {callee} ({cf}) in a fault-only function")
        return bare

    def _infer(self, e, env):
        tenv = {k: b.ty for k, b in env.items()}
        return self.prog.infer(e, tenv)

    def _env_tys(self, env):
        return {k: b.ty for k, b in env.items()}

    # -- raw rendering -----------------------------------------------------------
    def _raw(self, e, env, want, ctx, tail=None):
        k = e[0]
        if k == "lit":
            return self._lit(e, env, want, ctx)
        if k == "str":
            return f"{esc_str(e[1])}.to_string()"
        if k == "num":
            return e[1]
        if k == "unit":
            return "()"
        if k == "var":
            b = env.get(e[1])
            if b is None:
                raise Refuse(f"unbound variable {e[1]}")
            code = owned_from_place(b.place(), b.wrappers)
            if b.rt:
                nat2, rt2 = strip_wrappers(b.ty, parse_rust_ty(b.rt), b.wrappers)
                if parse_rust_ty(self.prog.rust_ty(nat2)) != rt2:
                    code = self._deep_transform(code, nat2, rt2, "out")
            return code
        if k == "ref":
            if e[1] == "std.map.empty":
                return self._std(e, [], env, want, ctx)
            if e[1].startswith("strata.fn."):
                short = e[1].rsplit(".", 1)[-1]
                d = self.prog.defs.get(short)
                if d is not None and not d["params"]:
                    w = want if want is not None else d["ret"]
                    return self._adjust_call(f"{short}()", short, w, ctx)
            raise Refuse(f"bare ref {e[1]} as a value")
        if k == "prim":
            return self._prim(e, env, want, ctx)
        if k == "con":
            return self._con(e, env, want, ctx, tail=tail)
        if k == "case":
            return self._case(e, env, want, ctx, tail=tail)
        if k == "let":
            return self._let(e, env, want, ctx, tail=tail)
        if k == "seq":
            t1 = self._infer(e[1], env)
            c1 = self.render(e[1], env, t1, ctx)
            return f"{{ let _ = {c1}; {self.render(e[2], env, want, ctx, tail=tail)} }}"
        if k == "ite":
            parts = []
            for i, (c, t) in enumerate(e[1]):
                cc = self.render(c, env, BOOL, ctx)
                tc = self.render(t, env, want, ctx, tail=tail)
                parts.append(f"{'if' if i == 0 else 'else if'} ({cc}) {{ {tc} }}")
            ec = self.render(e[2], env, want, ctx, tail=tail)
            return " ".join(parts) + f" else {{ {ec} }}"
        if k == "call" and e[1] == "app":
            return self._app(e, env, want, ctx)
        if k == "fn":
            raise Refuse("closure used as a value (only binder arguments are lowered)")
        if k == "eq" or k == "cmp":
            raise Refuse("eq/cmp used as a value")
        if k == "list":
            raise Refuse("list literal node outside a binder")
        if k == "atom":
            raise Refuse("quoted atom as a value")
        raise Refuse(f"cannot render {k} node")

    def _lit(self, e, env, want, ctx):
        inner = e[1]
        if inner[0] == "var":
            if inner[1] in ("true", "false"):
                return inner[1]
            raise Refuse(f"literal {inner[1]}")
        kind, args = inner[1], inner[2]
        raw = args[0] if args else ("num", "0")
        if kind == "str":
            return f"{esc_str(raw[1])}.to_string()"
        if kind == "bool":
            return raw[1] if raw[0] == "var" else "true"
        if kind == "char":
            if raw[0] == "num":
                return f"'{esc_char(chr(int(raw[1])))}'"
            return f"'{esc_char(raw[1])}'"
        if kind == "f64":
            txt = raw[1]
            if "." not in txt and "e" not in txt and "E" not in txt:
                txt += ".0"
            return txt
        if kind == "unit":
            return "()"
        # integer kinds
        if kind in INT_KINDS or kind == "int":
            txt = raw[1]
            suffix = None
            if want is not None and is_numeric(want):
                suffix = numeric_kind(want)
            elif kind in INT_KINDS:
                suffix = kind
            else:
                suffix = "i64"
            if "." in txt or "e" in txt.lower():
                raise Refuse(f"fractional integer literal {txt}")
            return f"{txt}{suffix}"
        raise Refuse(f"literal kind {kind}")

    # -- prims ---------------------------------------------------------------------
    def _prim(self, e, env, want, ctx):
        prog = self.prog
        name, sargs = prog.prim_spec(e)
        args = e[2]

        def R(i, ty):
            return self.render(args[i], env, ty, ctx)

        def sty(i):
            return to_ty(sargs[i], "strata.types") if i < len(sargs) else UNKNOWN

        if name == "strAppend":
            return f'format!("{{}}{{}}", {R(0, STR)}, {R(1, STR)})'
        if name == "boolNot":
            return f"!({R(0, BOOL)})"
        if name in ("strEq", "intEq", "intLt", "intLe", "strLt"):
            ot = self._infer(args[0], env)
            sym = {"strEq": "==", "intEq": "==", "intLt": "<", "intLe": "<=",
                   "strLt": "<"}[name]
            ctx.suppress += 1
            ctx.suppress_new += 1
            try:
                a, b = R(0, ot), R(1, ot)
            finally:
                ctx.suppress -= 1
                ctx.suppress_new -= 1
            return f"({a}) {sym} ({b})"
        if name in ("intAdd", "intSub", "intMul", "intDiv", "intMod"):
            sym, meth, op = {"intAdd": ("+", "add", "+"), "intSub": ("-", "sub", "-"),
                             "intMul": ("*", "mul", "*"), "intDiv": ("/", "div", "/"),
                             "intMod": ("%", "rem", "%")}[name]
            if ctx.helper_mode:
                return f"({R(0, INT)}) {sym} ({R(1, INT)})"
            return (f"({R(0, INT)}).checked_{meth}({R(1, INT)})"
                    f".ok_or({ctx.err_val(op)})?")
        if name == "iBin":
            opw = sargs[0][1] if sargs and sargs[0][0] == "var" else "?"
            ty = sty(1)
            table = {"addChecked": ("+", "add"), "subChecked": ("-", "sub"),
                     "mulChecked": ("*", "mul"), "div": ("/", "div"),
                     "rem": ("%", "rem")}
            if opw not in table:
                raise Refuse(f"iBin operation {opw}")
            sym, meth = table[opw]
            if ctx.helper_mode:
                return f"({R(0, ty)}) {sym} ({R(1, ty)})"
            return (f"({R(0, ty)}).checked_{meth}({R(1, ty)})"
                    f".ok_or({ctx.err_val(sym)})?")
        if name == "iCmp":
            opw = sargs[0][1] if sargs and sargs[0][0] == "var" else "lt"
            ty = sty(1)
            sym = {"lt": "<", "le": "<=", "gt": ">", "ge": ">=", "eq": "=="}.get(opw)
            if sym is None:
                raise Refuse(f"iCmp operation {opw}")
            ctx.suppress += 1
            ctx.suppress_new += 1
            try:
                a, b = R(0, ty), R(1, ty)
            finally:
                ctx.suppress -= 1
                ctx.suppress_new -= 1
            return f"({a}) {sym} ({b})"
        if name == "iUn":
            ty = sty(1)
            if ctx.helper_mode:
                return f"-({R(0, ty)})"
            return f"({R(0, ty)}).checked_neg().ok_or({ctx.err_val('-')})?"
        if name == "iToInt":
            ty = sty(0)
            code = R(0, ty)
            if ty == ("intkind", "u64"):
                if ctx.helper_mode or ctx.suppress:
                    return f"({code}) as i64"
                return f"i64::try_from({code}).map_err(|_| {ctx.err_val('as')})?"
            return f"i64::from({code})"
        if name == "iOfInt":
            ty = sty(0)
            if ty in (INT, ("intkind", "i64")):
                return R(0, INT)
            code = R(0, INT)
            bk = numeric_kind(ty)
            if bk is None:
                raise Refuse(f"iOfInt to {ty_text(ty)}")
            from_len = args[0][0] == "prim" and \
                self.prog.prim_spec(args[0])[0] == "arrLen"
            if ctx.helper_mode or ctx.suppress or from_len:
                return f"({code}) as {bk}"
            return f"{bk}::try_from({code}).map_err(|_| {ctx.err_val('as')})?"
        if name == "u64ToInt":
            code = R(0, ("intkind", "u64"))
            if ctx.helper_mode or ctx.suppress:
                return f"({code}) as i64"
            return f"i64::try_from({code}).map_err(|_| {ctx.err_val('as')})?"
        if name == "u64OfInt":
            code = R(0, INT)
            from_len = args[0][0] == "prim" and \
                self.prog.prim_spec(args[0])[0] == "arrLen"
            if ctx.helper_mode or ctx.suppress or from_len:
                return f"({code}) as u64"
            return f"u64::try_from({code}).map_err(|_| {ctx.err_val('as')})?"
        if name == "iConv":
            a = numeric_kind(sty(0))
            b = numeric_kind(sty(1))
            if a is None or b is None:
                raise Refuse("iConv between non-integers")
            return self.conv_int(R(0, sty(0)), a, b, ctx)
        if name == "arrEmpty":
            return f"Vec::<{prog.rust_ty(sty(0))}>::new()"
        if name == "arrPush":
            at = self._infer(args[0], env)
            elem = at[1] if at[0] in ("array", "set") else UNKNOWN
            return (f"{{ let mut __v = {R(0, at)}; __v.push({R(1, elem)}); __v }}")
        if name == "arrGet":
            return f"({R(0, ('array', sty(0)))})[({R(1, INT)}) as usize].clone()"
        if name == "arrSlice":
            at = self._infer(args[0], env)
            tmp = ctx.fresh("__v")
            return (f"{{ let {tmp} = {R(0, at)}; let __a = ({R(1, INT)}) as usize; "
                    f"let __l = ({R(2, INT)}) as usize; "
                    f"{tmp}[__a..__a + __l].to_vec() }}")
        if name == "arrLen":
            return f"({R(0, self._infer(args[0], env))}).len() as i64"
        if name == "arrFold":
            return self._fold(e, env, ctx)
        if name == "arrMap":
            return self._arr_map(e, env, ctx)
        if name == "strLen":
            return f"({R(0, STR)}).chars().count() as i64"
        if name == "strByteLen":
            return f"({R(0, STR)}).len() as i64"
        if name == "strByteAt":
            return f"({R(0, STR)}).as_bytes()[({R(1, INT)}) as usize]"
        if name == "strSlice":
            tmp = ctx.fresh("__s")
            return (f"{{ let {tmp} = {R(0, STR)}; let __a = ({R(1, INT)}) as usize; "
                    f"let __l = ({R(2, INT)}) as usize; "
                    f"{tmp}[__a..__a + __l].to_string() }}")
        if name == "strOfInt":
            ctx.suppress += 1
            ctx.suppress_new += 1
            try:
                code = R(0, INT)
            finally:
                ctx.suppress -= 1
                ctx.suppress_new -= 1
            return f"({code}).to_string()"
        if name == "charToU32":
            return f"({R(0, ('char',))}) as u32"
        raise Refuse(f"unknown primitive {name}")

    def _fold(self, e, env, ctx):
        _name, sargs = self.prog.prim_spec(e)
        elem = to_ty(sargs[0], "strata.types")
        acc_ty = to_ty(sargs[1], "strata.types")
        arr_e, init_e, fn_e = e[2][0], e[2][1], e[2][2]
        if fn_e[0] != "fn":
            raise Refuse("arrFold without a function argument")
        binders, body, _ = self.prog._flatten_fn(fn_e)
        if len(binders) != 2:
            raise Refuse("arrFold function does not take (acc, item)")
        (acc_b, _), (item_b, _) = binders
        arr_code = self.render(arr_e, env, ("array", elem), ctx)
        init_code = self.render(init_e, env, acc_ty, ctx)
        acc_rust = ctx.fresh("__acc")
        item_rust = ctx.fresh("__item")
        env2 = dict(env)
        item_origin = self.prog.entries_item_origin(arr_e)
        if acc_b != "_":
            env2[acc_b] = Binding(acc_ty, "place", (), ctx.alloc(acc_b))
        if item_b != "_":
            env2[item_b] = Binding(elem, "place", (), item_rust,
                                   origin=item_origin)
        body_code = self.render(body, env2, acc_ty, ctx)
        acc_assign = f"{env2[acc_b].rust} = {body_code};" if acc_b != "_" else \
            f"{acc_rust} = {body_code};"
        acc_let = (f"let mut {env2[acc_b].rust} = {acc_rust}.clone(); "
                   if acc_b != "_" else "")
        # WG-6925: the shadow accumulator must be written back to __acc each
        # iteration; without this the loop always returns the fold's init
        # (PF-1/PF-2/PF-3). The "_" case assigns __acc directly, so it needs
        # no write-back.
        acc_writeback = (f"{acc_rust} = {env2[acc_b].rust}; "
                         if acc_b != "_" else "")
        item_let = f"let {item_rust} = {item_rust};"  # naming anchor (item_rust is the binder)
        return (f"{{ let mut {acc_rust}: {self.prog.rust_ty(acc_ty)} = {init_code}; "
                f"for {item_rust} in ({arr_code}) {{ {acc_let}{acc_assign} {acc_writeback}}} {acc_rust} }}")

    def _arr_map(self, e, env, ctx):
        arr_e, fn_e = e[2][0], e[2][1]
        if fn_e[0] != "fn":
            raise Refuse("arrMap without a function argument")
        binders, body, _ = self.prog._flatten_fn(fn_e)
        if len(binders) != 1:
            raise Refuse("arrMap function is not unary")
        binder, elem = binders[0]
        arr_code = self.render(arr_e, env, ("array", elem), ctx)
        item_rust = ctx.fresh("__item")
        env2 = dict(env)
        if binder != "_":
            env2[binder] = Binding(elem, "place", (), item_rust)
        out_ty = self._infer(body, env2)
        body_code = self.render(body, env2, out_ty, ctx)
        return (f"{{ let mut __out: Vec<{self.prog.rust_ty(out_ty)}> = Vec::new(); "
                f"for {item_rust} in ({arr_code}) {{ __out.push({body_code}); }} __out }}")

    # -- application -------------------------------------------------------------
    def _render_arg(self, e, env, ty, by_ref, ctx):
        if by_ref:
            if e[0] == "var":
                b = env.get(e[1])
                if b is not None and b.form == "ref" and not b.wrappers and b.ty == ty:
                    return b.rust
            return f"&({self.render(e, env, ty, ctx)})"
        return self.render(e, env, ty, ctx)

    def _call_bare(self, e, env, ctx):
        """A strata.fn call with no fault/error adjustment."""
        head, args = self.prog.collect_spine(e)
        short = head[1].rsplit(".", 1)[-1]
        d = self.prog.defs.get(short)
        if d is None:
            raise Refuse(f"call to undefined function {short}")
        sig = self.prog.sigs[short]
        if len(args) != len(sig["params"]):
            raise Refuse(f"call to {short} has {len(args)} args, takes {len(sig['params'])}")
        codes = []
        for a, p in zip(args, sig["params"]):
            codes.append(self._render_arg(a, env, p["ty"], p["by_ref"], ctx))
        if short in BRIDGES:
            return f"{BRIDGES[short]}({', '.join(codes)})"
        return f"{short}({', '.join(codes)})"

    def _adjust_call(self, bare, callee, want, ctx):
        prog = self.prog
        cf = prog.form_of(callee)
        if ctx.helper_mode:
            # helpers: plain or Result<_,String>; want decides
            if want is not None and result_parts(want) is not None:
                if cf == "plain":
                    raise Refuse(f"call to {callee} is plain where a Result is expected")
                return bare
            if cf == "errors":
                raise Refuse(f"helper unwraps the Result of {callee}")
            return bare
        rp = result_parts(want) if want is not None else None
        if rp is not None:
            if cf == "errors":
                if prog.errors.get(callee) != adt_short(rp[1][1]) if rp[1][0] == "adt" else False:
                    raise Refuse("error type mismatch at call")
                return bare
            if cf == "failure":
                # D1 parity scoped to non-faulting executions: the Fault arm
                # is unreachable there; elsewhere it panics (named in REPORT).
                return (f"{{ match ({bare}) {{ Ok(__v) => Ok(__v), "
                        f"Err(Failure::Error(__e)) => Err(__e), "
                        f"Err(Failure::Fault(_)) => panic!(\"WG-6902 D1: fault "
                        f"channel dropped by the native spec in {callee}\") }} }}")
            if cf == "fault":
                return (f"{{ match ({bare}) {{ Ok(__v) => Ok(__v), "
                        f"Err(_) => panic!(\"WG-6902 D1: fault channel dropped "
                        f"by the native spec in {callee}\") }} }}")
            raise Refuse(f"call to plain {callee} where a Result is expected")
        # unwrapped position
        if cf == "plain":
            return bare
        if cf == "fault":
            if prog.errors.get(ctx.name) is not None:
                return f"({bare}).map_err(|__f| Failure::Fault(__f))?"
            return f"({bare})?"
        if cf == "failure":
            if prog.form_of(ctx.name) != "failure":
                raise Refuse(f"call to {callee} (failure) in a non-failure function")
            return f"({bare})?"
        raise Refuse(f"unwrapping the Result of {callee} outside tail position")

    def _app(self, e, env, want, ctx):
        prog = self.prog
        head, args = prog.collect_spine(e)
        if head[0] == "ref":
            name = head[1]
            if name.startswith("strata.fn."):
                short = name.rsplit(".", 1)[-1]
                if short in BRIDGES:
                    return self._call_bare(e, env, ctx)
                if short not in prog.defs:
                    raise Refuse(f"call to undefined function {short}")
                bare = self._call_bare(e, env, ctx)
                w = want
                if w is None:
                    w = prog.defs[short]["ret"]
                return self._adjust_call(bare, short, w, ctx)
            if name == "eq":
                ty = prog.typeargs_of(head)
                t = ty[0] if ty else self._infer(args[0], env)
                ctx.suppress += 1
                ctx.suppress_new += 1
                try:
                    a, b = self.render(args[0], env, t, ctx), self.render(args[1], env, t, ctx)
                finally:
                    ctx.suppress -= 1
                    ctx.suppress_new -= 1
                return f"({a}) == ({b})"
            return self._std(head, args, env, want, ctx)
        if head[0] == "eq":
            t = to_ty(head[1], "strata.types")
            ctx.suppress += 1
            try:
                a, b = self.render(args[0], env, t, ctx), self.render(args[1], env, t, ctx)
            finally:
                ctx.suppress -= 1
            return f"({a}) == ({b})"
        if head[0] == "fn":
            fns = []
            cur = head
            while cur[0] == "fn":
                fns.append(cur)
                cur = cur[6]
            if len(args) != len(fns):
                raise Refuse("applying a curried function to the wrong number of arguments")
            env2 = dict(env)
            for fn_node, a in zip(fns, args):
                dom = to_ty(fn_node[3], "strata.types")
                binder = fn_node[2][1]
                if binder != "_":
                    env2[binder] = Binding(dom, "place", (), ctx.alloc(binder),
                                             origin=origin_of_r(a, env))
                    code = self.render(a, env, dom, ctx)
                    # splice the let into the result via a block below
                    env2[binder] = Binding(dom, "place", (), env2[binder].rust)
                    # store code on the side through a synthetic let chain
                    cur_body = cur
                    # (handled by wrapping after loop using collected lets)
                    fns_lets = getattr(ctx, "_apply_lets", None)
                else:
                    code = self.render(a, env, dom, ctx)
                    fns_lets = getattr(ctx, "_apply_lets", None)
                if binder != "_":
                    key = env2[binder].rust
                    if not hasattr(ctx, "_pending_lets"):
                        ctx._pending_lets = []
                    ctx._pending_lets.append((key, code))
            lets = getattr(ctx, "_pending_lets", [])
            ctx._pending_lets = []
            body = self.render(cur, env2, want, ctx)
            if lets:
                pre = " ".join(f"let {k} = {c};" for k, c in lets)
                return f"{{ {pre} {body} }}"
            return body
        if head[0] == "var":
            raise Refuse(f"call of variable {head[1]} (closure as a value)")
        raise Refuse(f"application head {head[0]}")

    # -- constructors --------------------------------------------------------------
    def _con(self, e, env, want, ctx, tail=None, direct=False):
        prog = self.prog
        ty, ctor, args = prog.con_type(e)
        if ty[0] == "option":
            if ctor == "Some":
                return f"Some({self.render(args[0], env, ty[1], ctx)})"
            return "None"
        short = adt_short(ty[1])
        if short == "Result":
            okty, errty = ty[2][0], ty[2][1]
            if ctor == "Ok":
                return f"Ok({self.render(args[0], env, okty, ctx)})"
            code = self.render(args[0], env, errty, ctx)
            if tail == "failure":
                return f"Err(Failure::Error({code}))"
            return f"Err({code})"
        if short == "Option":
            if ctor == "Some":
                return f"Some({self.render(args[0], env, ty[2][0], ctx)})"
            return "None"
        if short == "Tuple2":
            return (f"({self.render(args[0], env, ty[2][0], ctx)}, "
                    f"{self.render(args[1], env, ty[2][1], ctx)})")
        if short == "Uuid":
            raise Refuse("uuid construction")
        if short == "Json":
            raise Refuse("json construction")
        if short in PSEUDO_TUPLE:
            return f"{PSEUDO_TUPLE[short][0]}({self.render(args[0], env, PSEUDO_TUPLE[short][1], ctx)})"
        decl = prog.decls.get(short)
        rd = prog.rust_decls.get(short)
        if decl is None or rd is None:
            raise Refuse(f"construction of undeclared type {short}")
        if rd["kind"] == "enum":
            idx = None
            for i, (nv, _) in enumerate(decl["variants"]):
                if nv == ctor:
                    idx = i
                    break
            if idx is None:
                raise Refuse(f"{short} has no variant {ctor}")
            rv, shape, rfields = rd["variants"][idx]
            nfields = decl["variants"][idx][1]
            path = f"types::{short}::{rv}"
            if shape == "unit":
                return path
            codes = []
            for j, ((_, nt), (_, rt)) in enumerate(zip(nfields, rfields)):
                c = self.render(args[j], env, nt, ctx)
                codes.append(self.wrap_field(c, nt, rt))
            if shape == "tuple":
                return f"{path}({', '.join(codes)})"
            if len(rfields) != len(nfields):
                rfields = [(nf, rt) for (nf, _), (_, rt) in
                           zip(nfields, rfields)] + \
                          [(nf, "Option<()>") for nf, _ in nfields[len(rfields):]]
            names = [raw_field(rf[0]) for rf in rfields]
            return f"{path} {{ " + ", ".join(f"{n}: {c}" for n, c in zip(names, codes)) + " }"
        # struct (tuple struct / braced)
        nfields = decl["variants"][0][1]
        if rd.get("tuple_fields"):
            (_, nt), (_, rt) = nfields[0], rd["fields"][0]
            was_suppress = ctx.suppress
            ctx.suppress += 1
            try:
                c = self.render(args[0], env, nt, ctx)
            finally:
                ctx.suppress = was_suppress
            checked = prog.is_constrained(short) and not ctx.helper_mode \
                and not direct and not ctx.suppress_new \
                and not is_str_lit(args[0]) \
                and origin_of_r(args[0], env) == "bad" \
                and not prog._repr_carrier(args[0], short)
            if checked:
                identity = False
                try:
                    identity = self._infer(args[0], env) == ty
                except Refuse:
                    pass
                if not identity and args[0][0] == "case" and len(args[0][2]) == 1:
                    try:
                        identity = self._infer(args[0][1], env) == ty
                    except Refuse:
                        pass
                checked = not identity
            if checked:
                return f"types::{short}::new({c}).map_err(|_| {ctx.err_val('new')})?"
            return f"types::{short}({self.wrap_field(c, nt, rt)})"
        codes = []
        for j, ((nf, nt), (rf, rt)) in enumerate(zip(nfields, rd["fields"])):
            if j < len(args):
                c = self.render(args[j], env, nt, ctx)
                c = self.wrap_field(c, nt, rt)
            elif parse_rust_ty(rt)[0] == "option":
                c = "None"
            else:
                raise Refuse(f"construction of {short} omits field {nf}")
            codes.append(f"{raw_field(rf)}: {c}")
        if len(args) > len(nfields):
            raise Refuse(f"construction of {short} has too many fields")
        return f"types::{short} {{ " + ", ".join(codes) + " }"

    # -- case -------------------------------------------------------------------------
    def _case(self, e, env, want, ctx, tail=None):
        prog = self.prog
        sty = self._infer(e[1], env)
        cases = prog.match_cases(sty)
        if len(e[2]) != len(cases):
            raise Refuse(f"case has {len(e[2])} arms for {len(cases)} variants of {ty_text(sty)}")
        short = adt_short(sty[1]) if sty[0] == "adt" else None
        if short == "Uuid":
            if len(e[2]) != 1 or len(e[2][0][0]) != 1:
                raise Refuse("match on uuid with arms other than the single field")
            binders, body = e[2][0]
            env2 = dict(env)
            tmp = ctx.fresh("__u")
            if binders[0] != "_":
                rn = ctx.alloc(binders[0])
                env2[binders[0]] = Binding(STR, "place", (), rn)
                body_code = self.render(body, env2, want, ctx, tail=tail)
                return (f"{{ let {tmp} = {self.render(e[1], env, sty, ctx)}; "
                        f"let {rn}: String = {tmp}.to_string(); {body_code} }}")
            return self.render(body, env2, want, ctx, tail=tail)
        scrut_code = self.render(e[1], env, sty, ctx)
        tmp = ctx.fresh("__s")
        arms = []
        for (binders, body), case in zip(e[2], cases):
            env2 = dict(env)
            fields = case["fields"]
            rfields = case.get("rust_fields") or [(None, None)] * len(fields)
            brust = []
            for b, ft, rf in zip(binders, fields, rfields):
                if b == "_" or not var_used(body, b):
                    brust.append("_")
                    if b != "_":
                        continue
                    continue
                rn = ctx.alloc(b)
                brust.append(rn)
                wraps = ()
                if rf is not None and rf[1]:
                    wraps = classify_wrappers(ft, parse_rust_ty(rf[1]))
                declared_case = sty[0] == "adt" and \
                    adt_short(sty[1]) in self.prog.decls
                bad = ft == STR and (declared_case
                                     or origin_of_r(e[1], env) == "bad")
                env2[b] = Binding(ft, "ref", wraps, rn,
                                  origin="bad" if bad else "plain",
                                  rt=rf[1] if rf[1] else None)
            shape = case["shape"]
            if sty[0] == "option" or (short in ("Option", "Result")):
                path = case["rust"]
                pat = path if shape == "unit" else f"{path}({', '.join(brust)})"
            elif short == "Tuple2":
                pat = f"({', '.join(brust)})"
            elif short in PSEUDO_TUPLE:
                pat = f"{PSEUDO_TUPLE[short][0]}({', '.join(brust)})"
            elif shape == "unit":
                pat = f"types::{short}::{case['rust']}"
            elif shape == "tuple":
                # single-variant tuple struct: path is the type itself
                if len(cases) == 1 and prog.rust_decls.get(short, {}).get("tuple_fields"):
                    pat = f"types::{short}({', '.join(brust)})"
                else:
                    pat = f"types::{short}::{case['rust']}({', '.join(brust)})"
            elif shape == "struct":
                items = []
                rf = case.get("rust_fields") or []
                for bn, (rfn, _) in zip(brust, rf):
                    items.append(f"{raw_field(rfn)}: {bn}")
                tail_pat = "" if len(brust) >= len(rf) else ", .."
                if len(cases) == 1 and prog.decls.get(short) and \
                        len(prog.decls[short]["variants"]) == 1:
                    pat = f"types::{short} {{ {', '.join(items)}{tail_pat} }}"
                else:
                    pat = f"types::{short}::{case['rust']} {{ {', '.join(items)}{tail_pat} }}"
            else:
                raise Refuse(f"pattern shape {shape}")
            body_code = self.render(body, env2, want, ctx, tail=tail)
            arms.append(f"{pat} => {body_code}")
        return (f"{{ let {tmp}: {prog.rust_ty(sty)} = {scrut_code}; "
                f"match &{tmp} {{ {', '.join(arms)} }} }}")

    # -- let ----------------------------------------------------------------------------
    def _let(self, e, env, want, ctx, tail=None):
        name, val, body = e[1], e[2], e[3]
        vt = self._infer(val, env)
        val_code = self.render(val, env, vt, ctx)
        if not var_used(body, name):
            if self.prog.may_exit(val, self._env_tys(env), ctx.helper_mode):
                return f"{{ let _ = {val_code}; {self.render(body, env, want, ctx, tail=tail)} }}"
            return self.render(body, env, want, ctx, tail=tail)
        rn = ctx.alloc(name)
        env2 = dict(env)
        env2[name] = Binding(vt, "place", (), rn,
                             origin=origin_of_r(val, env))
        body_code = self.render(body, env2, want, ctx, tail=tail)
        return f"{{ let {rn}: {self.prog.rust_ty(vt)} = {val_code}; {body_code} }}"

    def _render_key(self, e, env, ty, ctx):
        """A map key: constrained ids are built directly (specc `lookup_key`),
        never through ::new, so no fault."""
        if e[0] == "con":
            return self._con(e, env, ty, ctx, direct=True)
        trep = self.repr_of(ty)
        if trep is not None and ty[0] == "adt" and \
                self.prog.is_constrained(adt_short(ty[1])):
            try:
                if self._infer(e, env) == trep:
                    code = self.render(e, env, trep, ctx)
                    short = adt_short(ty[1])
                    path = PSEUDO_TUPLE[short][0] if short in PSEUDO_TUPLE \
                        else f"types::{short}"
                    return f"{path}({code})"
            except Refuse:
                pass
        return self.render(e, env, ty, ctx)

    # -- std calls -------------------------------------------------------------------------
    def _std(self, head, args, env, want, ctx):
        prog = self.prog
        name = head[1]
        targs = prog.typeargs_of(head)

        def R(i, ty):
            return self.render(args[i], env, ty, ctx)

        def off():
            return 1 if args and prog._is_cmp_arg(args[0]) else 0

        if name == "std.array.concat":
            et = self._infer(args[0], env)
            return f"support::concat(&({R(0, et)}), &({R(1, et)}))"
        if name in ("std.array.any", "std.array.all", "std.array.filter"):
            return self._binder_loop(name, args, env, ctx)
        if name == "std.array.insert_at":
            at = self._infer(args[0], env)
            elem = at[1] if at[0] == "array" else UNKNOWN
            tmp = ctx.fresh("__v")
            return (f"{{ let mut {tmp} = {R(0, at)}; "
                    f"{tmp}.insert(({R(1, INT)}) as usize, {R(2, elem)}); {tmp} }}")
        if name == "std.array.range":
            return f"(({R(0, INT)})..({R(1, INT)})).collect::<Vec<i64>>()"
        if name == "std.map.get":
            o = off()
            kty, vty = targs[0], targs[1]
            return f"({R(o, ('map', kty, vty))}).get(&({self._render_key(args[o + 1], env, kty, ctx)})).cloned()"
        if name == "std.map.insert":
            o = off() if len(args) == 4 else 0
            kty, vty = targs[0], targs[1]
            tmp = ctx.fresh("__m")
            return (f"{{ let mut {tmp} = {R(o, ('map', kty, vty))}; "
                    f"{tmp}.insert({R(o + 1, kty)}, {R(o + 2, vty)}); {tmp} }}")
        if name == "std.map.remove":
            o = off() if len(args) == 3 else 0
            kty, vty = targs[0], targs[1]
            tmp = ctx.fresh("__m")
            return (f"{{ let mut {tmp} = {R(o, ('map', kty, vty))}; "
                    f"{tmp}.remove(&({self._render_key(args[o + 1], env, kty, ctx)})); {tmp} }}")
        if name == "std.map.empty":
            kty, vty = targs[0], targs[1]
            return f"std::collections::BTreeMap::<{prog.rust_ty(kty)}, {prog.rust_ty(vty)}>::new()"
        if name == "std.map.keys":
            return f"({R(0, ('map', targs[0], targs[1]))}).keys().cloned().collect::<Vec<_>>()"
        if name == "std.map.values":
            return f"({R(0, ('map', targs[0], targs[1]))}).values().cloned().collect::<Vec<_>>()"
        if name == "std.map.entries":
            return f"({R(0, ('map', targs[0], targs[1]))}).into_iter().collect::<Vec<_>>()"
        if name == "std.set.elements":
            return f"({R(0, ('set', targs[0]))}).iter().cloned().collect::<Vec<_>>()"
        if name == "std.set.of_array":
            o = off()
            return f"({R(o, ('array', targs[0]))}).into_iter().collect::<std::collections::BTreeSet<_>>()"
        if name == "std.set.size":
            st = self._infer(args[0], env)
            return f"({R(0, st)}).len() as i64"
        if name == "std.str.trim":
            return f"({R(0, STR)}).trim().to_string()"
        if name == "std.str.starts_with":
            return f"({R(0, STR)}).starts_with(({R(1, STR)}).as_str())"
        if name == "std.str.ends_with":
            return f"({R(0, STR)}).ends_with(({R(1, STR)}).as_str())"
        if name == "std.str.contains":
            return f"({R(0, STR)}).contains(({R(1, STR)}).as_str())"
        if name == "std.str.lower_ascii":
            return f"({R(0, STR)}).to_ascii_lowercase()"
        if name == "std.str.is_ascii":
            return f"({R(0, STR)}).is_ascii()"
        if name == "std.str.all_chars" and len(args) >= 2:
            pred = args[1]
            methods = {"std.char.is_ascii_lower": "is_ascii_lowercase",
                       "std.char.is_ascii_digit": "is_ascii_digit",
                       "std.char.is_control": "is_control"}
            if pred[0] != "ref" or pred[1] not in methods:
                raise Refuse("all_chars with an unsupported predicate")
            s = R(0, STR)
            return (f"!({s}).is_empty() && ({s}).chars().all(|__c| "
                    f"__c.{methods[pred[1]]}())")
        if name in ("std.str.chars", "std.str.all_chars"):
            return f"({R(0, STR)}).chars().collect::<Vec<char>>()"
        if name == "std.str.char_at":
            return f"({R(0, STR)}).chars().nth(({R(1, INT)}) as usize).unwrap_or('\\u{{0}}')"
        if name == "std.str.bytes":
            return f"({R(0, STR)}).bytes().map(|__b| i64::from(__b)).collect::<Vec<i64>>()"
        if name == "std.char.is_ascii_lower":
            return f"({R(0, ('char',))}).is_ascii_lowercase()"
        if name == "std.char.is_ascii_digit":
            return f"({R(0, ('char',))}).is_ascii_digit()"
        if name == "std.char.is_control":
            return f"({R(0, ('char',))}).is_control()"
        if name == "std.char.code":
            return f"({R(0, ('char',))}) as i64"
        raise Refuse(f"std function {name} not lowered")

    def _binder_loop(self, name, args, env, ctx):
        fn_e, arr_e = args[0], args[1]
        if fn_e[0] != "fn":
            raise Refuse(f"{name} without a function argument")
        binders, body, _ = self.prog._flatten_fn(fn_e)
        if len(binders) != 1:
            raise Refuse(f"{name} predicate is not unary")
        binder, elem = binders[0]
        arr_code = self.render(arr_e, env, ("array", elem), ctx)
        item_rust = ctx.fresh("__item")
        env2 = dict(env)
        if name == "std.array.filter":
            keep_rust = ctx.fresh("__keep")
            if binder != "_":
                env2[binder] = Binding(elem, "place", (), keep_rust)
            body_code = self.render(body, env2, BOOL, ctx)
            return (f"{{ let mut __out: Vec<{self.prog.rust_ty(elem)}> = Vec::new(); "
                    f"for {item_rust} in ({arr_code}) {{ let {keep_rust} = {item_rust}.clone(); "
                    f"if {body_code} {{ __out.push({item_rust}); }} }} __out }}")
        if binder != "_":
            env2[binder] = Binding(elem, "place", (), item_rust)
        body_code = self.render(body, env2, BOOL, ctx)
        if name == "std.array.any":
            return (f"{{ let mut __r = false; for {item_rust} in ({arr_code}) "
                    f"{{ if {body_code} {{ __r = true; break; }} }} __r }}")
        return (f"{{ let mut __r = true; for {item_rust} in ({arr_code}) "
                f"{{ if !({body_code}) {{ __r = false; break; }} }} __r }}")


# Hand-ported equivalents for the three byte-loop string helpers whose
# generic lowering (arrFold over strByteAt ranges) is refused by the
# prototype. Each transliterates the native helper's escape decisions;
# see REPORT.md.
TEMPLATE_HELPERS = {
    "chars_of": '''fn chars_of(s: &String) -> Vec<String> {
    s.chars().map(|c| c.to_string()).collect()
}''',
    "fmt_debug_str": '''fn fmt_debug_str(s: &String) -> String {
    let mut out = String::from("\\"");
    for c in s.chars() {
        let p = c as u32;
        if p == 0 {
            out.push_str("\\\\0");
        } else if p == 9 {
            out.push_str("\\\\t");
        } else if p == 10 {
            out.push_str("\\\\n");
        } else if p == 13 {
            out.push_str("\\\\r");
        } else if p == 92 {
            out.push_str("\\\\\\\\");
        } else if p == 34 {
            out.push_str("\\\\\\"");
        } else if p < 32 || p == 127 || c.is_control() || p == 12288 || p == 8287
            || p == 8239 || p == 8233 || p == 5760 || p == 160 || (8192..=8202).contains(&p)
        {
            out.push_str(&format!("\\\\u{{{:x}}}", p));
        } else {
            out.push(c);
        }
    }
    out.push('"');
    out
}''',
    "fmt_json_str": '''fn fmt_json_str(s: &String) -> String {
    let mut out = String::from("\\"");
    for c in s.chars() {
        let p = c as u32;
        match c {
            '"' => out.push_str("\\\\\\""),
            '\\\\' => out.push_str("\\\\\\\\"),
            '\\u{8}' => out.push_str("\\\\b"),
            '\\u{c}' => out.push_str("\\\\f"),
            '\\n' => out.push_str("\\\\n"),
            '\\r' => out.push_str("\\\\r"),
            '\\t' => out.push_str("\\\\t"),
            _ if p < 32 => out.push_str(&format!("\\\\u00{:02x}", p)),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}''',
}


def reachable_helpers(prog):
    """Helpers transitively called by translated functions (bridges excluded)."""
    def refs_of(body):
        found = set()

        def walk(n):
            if isinstance(n, tuple):
                if len(n) >= 2 and n[0] == "ref" and isinstance(n[1], str) \
                        and n[1].startswith("strata.fn."):
                    found.add(n[1].rsplit(".", 1)[-1])
                for x in n[1:]:
                    walk(x)
            elif isinstance(n, list):
                for x in n:
                    walk(x)
        walk(body)
        return found

    needed = set()
    frontier = []
    for name in prog.translated:
        for r in refs_of(prog.defs[name]["body"]):
            if r in prog.helpers and r not in BRIDGES and r not in TEMPLATE_HELPERS:
                frontier.append(r)
    for r in refs_of("x"):
        pass
    while frontier:
        h = frontier.pop()
        if h in needed:
            continue
        needed.add(h)
        for r in refs_of(prog.defs[h]["body"]):
            if r in prog.helpers and r not in BRIDGES and r not in TEMPLATE_HELPERS \
                    and r not in needed:
                frontier.append(r)
    # templates are emitted if referenced at all
    templ = set()
    for name in prog.translated:
        templ |= refs_of(prog.defs[name]["body"]) & set(TEMPLATE_HELPERS)
    for h in needed:
        templ |= refs_of(prog.defs[h]["body"]) & set(TEMPLATE_HELPERS)
    return needed, templ


def render_function(prog, renderer, name, pub=True):
    """Render one function; raises Refuse with the reason."""
    d = prog.defs[name]
    sig = prog.sigs[name]
    if d["body"] is None:
        raise Refuse("no equation for the definition")
    ctx = Ctx(prog, name)
    env = {}
    params_txt = []
    prologue = []
    for p in sig["params"]:
        binder = p["binder"]
        if binder == "_":
            pname = f"_arg{len(params_txt)}"
            rn = pname
        else:
            rn = ctx.alloc(binder)
            pname = rn
            if not var_used(d["body"], binder):
                pname = "_" + rn if not p["by_ref"] else rn
        ty_txt = prog.rust_ty(p["ty"])
        params_txt.append(f"{pname}: {'&' if p['by_ref'] else ''}{ty_txt}")
        if binder != "_":
            env[binder] = Binding(p["ty"], "place", (), rn)
            if p["by_ref"]:
                prologue.append(f"let {rn} = {pname}.clone();")
    tail = {"failure": "failure", "errors": "errors", "fault": "fault"}.get(sig["form"]) \
        if not ctx.helper_mode else None
    body_code = renderer.render(d["body"], env, d["ret"], ctx, tail=tail)
    pre = "\n    ".join(prologue)
    if pre:
        pre += "\n    "
    raw_doc = d.get("doc") or f"Native specification function `{name}`."
    doc_lines = []
    cur = ""
    for word in raw_doc.replace("\n", " ").split():
        if len(cur) + len(word) > 96 and cur:
            doc_lines.append(cur)
            cur = word
        else:
            cur = (cur + " " + word).strip()
    if cur:
        doc_lines.append(cur)
    doc = "\n".join(f"/// {ln}" for ln in doc_lines)
    kw = "pub " if pub else ""
    return (f"{doc}\n{kw}fn {name}({', '.join(params_txt)}) -> {sig['ret']} {{\n"
            f"    {pre}{body_code}\n}}")


# WG-6937 (EMIT-HDR-1): specc contract header (spec-compiler emit.rs
# HEADER_MARKERS / main.rs header_source()). spec_hash is the explicit
# semantic-hash input, mirroring specc's --spec-hash (regenerate.mjs passes
# Exegra's checkoutHash); the default is the current platform semantic hash.
# Emitter provenance stays in this file's docstring/comments, not in the
# emitted file's first line.
DEFAULT_SPEC_HASH = "03cb6e2626266d"


def specc_header(marker="//", spec_hash=DEFAULT_SPEC_HASH, include_hash=True):
    src = f"specifications/spec.jsonc (semantic hash {spec_hash})" if include_hash else "specifications/spec.jsonc"
    return f"{marker} @generated by specc from {src}. Do not edit; change the specification and regenerate."


def contract_header(spec_hash=DEFAULT_SPEC_HASH):
    return specc_header("//", spec_hash, True)


def contract_header_no_hash():
    return specc_header("//", DEFAULT_SPEC_HASH, False)


def _header_text(spec_hash=DEFAULT_SPEC_HASH):
    return contract_header(spec_hash) + '''
//! The functions of the specification of Strata: pure functions of their arguments.
//!
//! Integer arithmetic is checked: an overflow or a division by zero is a `Fault`,
//! never a panic or a wrapped value. A function that can fault returns
//! `Result<R, Fault>`, or `Result<R, Failure<E>>` when it also declares errors `E`.
//! Native definitions carry no fault channel (divergence D1); the emitter
//! synthesises it by faultability analysis (see REPORT.md).
#![allow(
    clippy::ptr_arg,
    clippy::bool_comparison,
    clippy::collapsible_else_if,
    clippy::if_same_then_else,
    clippy::match_like_matches_macro,
    clippy::needless_bool,
    clippy::nonminimal_bool,
    clippy::redundant_clone,
    clippy::single_match,
    clippy::unnecessary_fold,
    clippy::float_cmp,
    clippy::unit_arg,
    clippy::unit_cmp,
    clippy::let_unit_value,
    clippy::unused_unit
)]
// Prototype-style allowances: the clone-on-use rendering emits redundant
// parentheses and some unused bindings that specc's Form tracking avoids.
#![allow(unused_parens, unused_variables, unused_mut, unused_assignments)]

use crate::types;

/// An integer overflow or a division by zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    /// The operator: `+`, `-`, `*`, `/` or `%`; `as` for an integer conversion,
    /// `new` for a constrained id built from a value.
    pub op: &'static str,
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.op {
            "as" => write!(f, "an integer out of the range of the type it is converted to"),
            "new" => write!(f, "a value that breaks the constraints of the id it is built as"),
            op => write!(f, "integer overflow or division by zero in {op}"),
        }
    }
}

/// A failure of a function that declares errors and can fault.
#[derive(Debug, Clone, PartialEq)]
pub enum Failure<E> {
    /// One of the function's declared errors.
    Error(E),
    /// An integer overflow or a division by zero.
    Fault(Fault),
}
'''

HEADER = _header_text()  # default-hash header (compat for importers)

SUPPORT_HEAD = '''/// What the functions share: list helpers and the bridges to the languages.
/// (The bridge functions are specc's own support glue, kept verbatim: they adapt
/// `types::ExprEnv`/`ExprCheckEnv` to `tenant_rule_language`'s Env traits.)
mod support {
    use crate::types;

    /// The items of `a`, then those of `b`.
    pub(super) fn concat<T: Clone>(a: &[T], b: &[T]) -> Vec<T> {
        let mut out = a.to_vec();
        out.extend_from_slice(b);
        out
    }

__SUPPORT_BRIDGES__
}
'''


def emit_functions(prog, spec_hash=DEFAULT_SPEC_HASH):
    """-> (text, {name: refusal_reason}, [helper names emitted])"""
    renderer = Renderer(prog)
    needed_helpers, templ_helpers = reachable_helpers(prog)
    refusals = {}
    chunks = [_header_text(spec_hash)]
    # translated functions in oracle order, then native order for any extras
    order = [n for n in prog.oracle_order if n in prog.translated]
    order += [n for n in prog.translated if n not in order]
    emitted = []
    for name in order:
        try:
            _check_sig_types(prog, name)
            text = render_function(prog, renderer, name, pub=True)
            chunks.append(text)
            emitted.append(name)
        except Refuse as r:
            refusals[name] = str(r)
            chunks.append(_stub(prog, name, str(r)))
        except Exception as ex:  # one bad body must not kill the emission
            refusals[name] = f"internal {type(ex).__name__}: {ex}"
            chunks.append(_stub(prog, name, refusals[name]))
    for name in prog.order:
        if name not in needed_helpers:
            continue
        try:
            text = render_function(prog, renderer, name, pub=False)
            chunks.append(text)
            emitted.append(name)
        except Refuse as r:
            refusals[name] = str(r)
            chunks.append(_stub(prog, name, str(r), pub=False))
        except Exception as ex:
            refusals[name] = f"internal {type(ex).__name__}: {ex}"
            chunks.append(_stub(prog, name, refusals[name], pub=False))
    for name in sorted(templ_helpers, key=lambda n: prog.order.index(n)):
        chunks.append(f"/// Hand-ported equivalent of the native helper `{name}` "
                      f"(its byte-loop body is refused by the generic lowering).\n"
                      + TEMPLATE_HELPERS[name])
        emitted.append(name)
    chunks.append(SUPPORT_HEAD)
    return "\n\n".join(chunks) + "\n", refusals, emitted


def _check_sig_types(prog, name):
    d = prog.defs[name]

    def walk(ty):
        if ty[0] == "adt" and adt_short(ty[1]) in ("Json", "Uuid"):
            raise Refuse(f"signature reaches {adt_short(ty[1])}, refused in the prototype")
        if ty[0] == "arrow":
            raise Refuse("function-typed parameter or result")
        for a in ty[1:]:
            if isinstance(a, tuple):
                if a and isinstance(a[0], tuple):
                    for sub in a:
                        walk(sub)
                elif a:
                    walk(a)
    for p in d["params"]:
        walk(p)
    walk(d["ret"])


def _stub(prog, name, reason, pub=True):
    sig = prog.sigs[name]
    params = []
    for i, p in enumerate(sig["params"]):
        ty = prog.rust_ty(p["ty"])
        nm = p["binder"] if p["binder"] != "_" else f"_arg{i}"
        params.append(f"{rust_ident(snake(nm))}: {'&' if p['by_ref'] else ''}{ty}")
    kw = "pub " if pub else ""
    reason = reason.replace('"', "'")
    return (f"/// WG-6902 prototype refusal: {reason}\n"
            f"{kw}fn {name}({', '.join(params)}) -> {sig['ret']} {{\n"
            f"    unimplemented!(\"WG-6902 refused: {reason}\")\n}}")


# --------------------------------------------------------------------------
# Census against the specc oracle + program entry point.
# --------------------------------------------------------------------------

# Specc's support bridge functions (Record impl + the three tenant-language
# bridges), kept verbatim from crates/model-core/src/functions.rs `mod support`.
# Filled in below as a constant so the emitter is self-contained.
SUPPORT_BRIDGES_TEXT = r"""    impl crate::tenant_rule_language::Record for std::collections::BTreeMap<String, types::Value> {
        fn system_attribute(&self, name: &str) -> types::Value {
            self.get(name).cloned().unwrap_or(types::Value::Null)
        }

        fn field(&self, name: &str) -> Result<types::Value, String> {
            Ok(self.get(name).cloned().unwrap_or(types::Value::Null))
        }
    }
    pub(super) fn eval_tenant_rule_language_expr_env(
        expr: &types::Expr,
        env: &types::ExprEnv,
    ) -> Result<types::Value, String> {
        let now = match &env.now {
            types::Value::Time(t) => *t,
            other => return Err(format!("the scope now holds {other:?}, not a time")),
        };
        let principal = match &env.principal {
            types::Value::Str(id) => Some(id.clone()),
            types::Value::Null => None,
            other => {
                return Err(format!(
                    "the scope principal holds {other:?}, not a principal's id or null"
                ));
            }
        };

        struct Scopes<'a> {
            env: &'a types::ExprEnv,
            now: i64,
            principal: Option<String>,
        }

        impl crate::tenant_rule_language::Env for Scopes<'_> {
            fn record(
                &self,
                scope: &types::Scope,
            ) -> Option<&dyn crate::tenant_rule_language::Record> {
                let record = match scope {
                    types::Scope::Record => &self.env.record,
                    types::Scope::Old => &self.env.old,
                    types::Scope::New => &self.env.new,
                };
                record
                    .as_ref()
                    .map(|r| r as &dyn crate::tenant_rule_language::Record)
            }

            fn follow(
                &self,
                _scope: &types::Scope,
                _field: &str,
                _target: &types::RecordId,
            ) -> Result<
                Option<Box<dyn crate::tenant_rule_language::Record + '_>>,
                crate::tenant_rule_language::EvalError,
            > {
                Err(crate::tenant_rule_language::EvalError(
                    "following a reference needs a lookup, and none is available".to_string(),
                ))
            }

            fn ancestor_of(
                &self,
                _object: &str,
                _field: &str,
                _target: &types::RecordId,
                _from: &types::RecordId,
            ) -> Result<bool, crate::tenant_rule_language::EvalError> {
                Err(crate::tenant_rule_language::EvalError(
                    "ancestor_of needs a lookup, and none is available".to_string(),
                ))
            }

            fn param(&self, name: &str) -> Option<types::Value> {
                self.env.param.get(name).cloned()
            }

            fn now(&self) -> i64 {
                self.now
            }

            fn principal(&self) -> Option<String> {
                self.principal.clone()
            }

            fn has_role(&self, role: &str) -> bool {
                self.env.has_role.iter().any(|held| held == role)
            }
        }
        crate::tenant_rule_language::eval(
            expr,
            &Scopes {
                env,
                now,
                principal,
            },
        )
        .map_err(|e| e.0)
    }
    pub(super) fn eval_lookup_tenant_rule_language_expr_env(
        expr: &types::Expr,
        env: &types::ExprEnv,
        lookup: &std::collections::BTreeMap<
            String,
            std::collections::BTreeMap<String, std::collections::BTreeMap<String, types::Value>>,
        >,
    ) -> Result<types::Value, String> {
        let now = match &env.now {
            types::Value::Time(t) => *t,
            other => return Err(format!("the scope now holds {other:?}, not a time")),
        };
        let principal = match &env.principal {
            types::Value::Str(id) => Some(id.clone()),
            types::Value::Null => None,
            other => {
                return Err(format!(
                    "the scope principal holds {other:?}, not a principal's id or null"
                ));
            }
        };

        struct Scopes<'a> {
            env: &'a types::ExprEnv,
            lookup: &'a std::collections::BTreeMap<
                String,
                std::collections::BTreeMap<
                    String,
                    std::collections::BTreeMap<String, types::Value>,
                >,
            >,
            now: i64,
            principal: Option<String>,
        }

        impl crate::tenant_rule_language::Env for Scopes<'_> {
            fn record(
                &self,
                scope: &types::Scope,
            ) -> Option<&dyn crate::tenant_rule_language::Record> {
                let record = match scope {
                    types::Scope::Record => &self.env.record,
                    types::Scope::Old => &self.env.old,
                    types::Scope::New => &self.env.new,
                };
                record
                    .as_ref()
                    .map(|r| r as &dyn crate::tenant_rule_language::Record)
            }

            fn follow(
                &self,
                _scope: &types::Scope,
                field: &str,
                target: &types::RecordId,
            ) -> Result<
                Option<Box<dyn crate::tenant_rule_language::Record + '_>>,
                crate::tenant_rule_language::EvalError,
            > {
                let Some(covered) = self.lookup.get(field) else {
                    return Err(crate::tenant_rule_language::EvalError(format!(
                        "the lookup does not cover {field}"
                    )));
                };
                Ok(covered.get(&target.0.to_string()).map(|found| {
                    Box::new(found.clone()) as Box<dyn crate::tenant_rule_language::Record + '_>
                }))
            }

            fn ancestor_of(
                &self,
                _object: &str,
                _field: &str,
                _target: &types::RecordId,
                _from: &types::RecordId,
            ) -> Result<bool, crate::tenant_rule_language::EvalError> {
                Err(crate::tenant_rule_language::EvalError(
                    "ancestor_of needs a lookup, and none is available".to_string(),
                ))
            }

            fn param(&self, name: &str) -> Option<types::Value> {
                self.env.param.get(name).cloned()
            }

            fn now(&self) -> i64 {
                self.now
            }

            fn principal(&self) -> Option<String> {
                self.principal.clone()
            }

            fn has_role(&self, role: &str) -> bool {
                self.env.has_role.iter().any(|held| held == role)
            }
        }
        crate::tenant_rule_language::eval(
            expr,
            &Scopes {
                env,
                lookup,
                now,
                principal,
            },
        )
        .map_err(|e| e.0)
    }
    pub(super) fn check_tenant_rule_language_expr_check_env(
        expr: &types::Expr,
        env: &types::ExprCheckEnv,
    ) -> Result<String, String> {
        struct Site<'a>(&'a types::ExprCheckEnv);

        impl crate::tenant_rule_language::TypeEnv for Site<'_> {
            fn field_shape(
                &self,
                through: Option<&str>,
                name: &str,
            ) -> Result<crate::tenant_rule_language::Shape, String> {
                if through.is_some() {
                    return Ok(crate::tenant_rule_language::Shape::Any);
                }
                match self.0.fields.get(name).map(String::as_str) {
                    Some("bool") => Ok(crate::tenant_rule_language::Shape::Bool),
                    Some("int") => Ok(crate::tenant_rule_language::Shape::Int),
                    Some("str") => Ok(crate::tenant_rule_language::Shape::Str),
                    Some("time") => Ok(crate::tenant_rule_language::Shape::Time),
                    Some("ref") => Ok(crate::tenant_rule_language::Shape::Ref),
                    Some("list") => Ok(crate::tenant_rule_language::Shape::List),
                    Some("any") => Ok(crate::tenant_rule_language::Shape::Any),
                    Some(other) => Err(format!("the field {name} has the unknown shape {other}")),
                    None => Err(format!("unknown field {name}")),
                }
            }

            fn follow(&self, field: &str) -> Result<(), String> {
                if self.0.fields.contains_key(field) {
                    Ok(())
                } else {
                    Err(format!("unknown field {field}"))
                }
            }

            fn ancestor_of(&self, _object: &str, _field: &str) -> Result<(), String> {
                Err("ancestor_of needs an object type, and none is available".to_string())
            }

            fn has_param(&self, name: &str) -> bool {
                self.0.params.iter().any(|p| p == name)
            }

            fn has_role(&self, role: &str) -> bool {
                self.0.roles.iter().any(|r| r == role)
            }
        }
        crate::tenant_rule_language::check(expr, &Site(env)).map(|shape| {
            let name = match shape {
                crate::tenant_rule_language::Shape::Bool => "bool",
                crate::tenant_rule_language::Shape::Int => "int",
                crate::tenant_rule_language::Shape::Str => "str",
                crate::tenant_rule_language::Shape::Time => "time",
                crate::tenant_rule_language::Shape::Ref => "ref",
                crate::tenant_rule_language::Shape::List => "list",
                crate::tenant_rule_language::Shape::Any => "any",
            };
            name.to_string()
        })
    }"""


def oracle_form(ret_canonical):
    """(errors|None, faultable) derived from an oracle canonical return type."""
    if not ret_canonical.startswith("Result<"):
        return None, False
    inner = ret_canonical[len("Result<"):-1] if ret_canonical.endswith(">") else ""
    parts = _split_top(inner)
    if len(parts) != 2:
        return None, False
    err = parts[1]
    if err == "Fault":
        return None, True
    m = re.match(r"^Failure<(.+)>$", err)
    if m:
        return m.group(1), True
    return err, False


def our_form(prog, name):
    f = prog.form_of(name)
    err = prog.errors.get(name)
    return (err if f in ("errors", "failure") else None, f in ("fault", "failure"))


def our_sig_canonical(prog, name):
    sig = prog.sigs[name]
    params = []
    for p in sig["params"]:
        params.append((canonical_rust_ty(prog.rust_ty(p["ty"])), p["by_ref"]))
    return params, canonical_rust_ty(sig["ret"])


def oracle_fn_text(text, name):
    m = re.search(r"(?m)^pub fn " + re.escape(name) + r"\b", text)
    if not m:
        return ""
    i = text.index("{", m.start())
    depth = 0
    j = i
    while j < len(text):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                return text[m.start():j + 1]
        j += 1
    return text[m.start():]


def census(prog, refusals, emitted_text, oracle_text):
    lines = []
    fault_match, fault_mismatch = [], []
    sig_match, sig_mismatch, sig_absent = [], [], []
    refused, body_diff = [], []
    for name in prog.translated:
        o_err, o_fault = (None, False)
        osig = prog.oracle_sigs.get(name)
        if osig:
            o_err, o_fault = oracle_form(osig[2])
        m_err, m_fault = our_form(prog, name)
        rec = (name, f"oracle(errors={o_err}, fault={o_fault})",
               f"ours(errors={m_err}, fault={m_fault})")
        if (o_err, o_fault) == (m_err, m_fault):
            fault_match.append(rec)
        else:
            fault_mismatch.append(rec)
        if osig is None:
            sig_absent.append(name)
        else:
            op = [(t, b) for _, t, b in osig[1]]
            mp, mr = our_sig_canonical(prog, name)
            if op == mp and osig[2] == mr:
                sig_match.append(name)
            else:
                sig_mismatch.append((name, osig[1], mp, osig[2], mr))
        if name in refusals:
            refused.append((name, refusals[name]))
        else:
            body_diff.append(name)
    lines.append("WG-6902 functions emitter census vs specc oracle functions.rs")
    lines.append(f"translated functions: {len(prog.translated)}")
    lines.append("")
    lines.append("== Faultability/errors census (oracle-derived vs emitter-derived) ==")
    lines.append(f"match: {len(fault_match)}  mismatch: {len(fault_mismatch)}")
    for name, o, m in fault_mismatch:
        lines.append(f"  MISMATCH {name}: {o} vs {m}")
    lines.append("")
    lines.append("== Signatures (parameter types + by-ref + return type) ==")
    lines.append(f"identical: {len(sig_match)}  different: {len(sig_mismatch)}  "
                 f"absent-from-oracle: {len(sig_absent)}")
    for name, op, mp, orr, mr in sig_mismatch:
        lines.append(f"  SIGDIFF {name}:")
        lines.append(f"    oracle params={op} ret={orr}")
        lines.append(f"    ours   params={mp} ret={mr}")
    lines.append("")
    lines.append("== Body categories ==")
    lines.append(f"body-different-but-compiling (emitted, not refused): {len(body_diff)}")
    lines.append(f"refused (stub emitted): {len(refused)}")
    by_reason = {}
    for name, reason in refused:
        key = reason.split(":")[0]
        by_reason.setdefault(key, []).append(name)
    for reason, names in sorted(by_reason.items()):
        lines.append(f"  refused[{reason}]: {len(names)}")
        for n in names:
            lines.append(f"    {n}: {dict(refused)[n]}")
    lines.append("")
    lines.append("== Sample diffs (oracle vs ours, first lines) ==")
    for name in ("set_of", "roles_of", "record_scope"):
        if name not in prog.translated:
            continue
        lines.append(f"--- {reasons_of(refusals, name)} {name} ---")
        ot = oracle_fn_text(oracle_text, name)
        for ln in ot.splitlines()[:8]:
            lines.append("  O | " + ln.strip()[:110])
        mt = re.search(r"(?m)^pub fn " + re.escape(name) + r"\b.*?\n\}", emitted_text, re.S)
        if mt:
            import textwrap
            wrapped = textwrap.wrap(mt.group(0), width=100,
                                      replace_whitespace=False,
                                      drop_whitespace=False)[:14]
            for ln in wrapped:
                lines.append("  N | " + ln.strip()[:110])
    lines.append("")
    lines.append(f"SUMMARY fault-match={len(fault_match)} fault-mismatch={len(fault_mismatch)} "
                 f"sig-identical={len(sig_match)} sig-different={len(sig_mismatch)} "
                 f"body-different={len(body_diff)} refused={len(refused)}")
    return "\n".join(lines) + "\n", {
        "fault_match": len(fault_match), "fault_mismatch": [r[0] for r in fault_mismatch],
        "sig_match": len(sig_match), "sig_mismatch": [r[0] for r in sig_mismatch],
        "body_diff": len(body_diff), "refused": [n for n, _ in refused]}


def reasons_of(refusals, name):
    return "REFUSED:" + refusals[name] if name in refusals else ""


def load_programme(fns=None, types_nl=None, types_rs=None, oracle=None):
    """Programme from file paths; any argument may be None only when the
    caller supplies the corresponding text via Programme directly (the
    driver does). Paths are required here."""
    return Programme(Path(fns).read_text(encoding="utf-8"),
                     Path(types_nl).read_text(encoding="utf-8"),
                     Path(types_rs).read_text(encoding="utf-8"),
                     Path(oracle).read_text(encoding="utf-8") if oracle else None)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--fns", default=None)
    ap.add_argument("--types-nl", default=None)
    ap.add_argument("--types-rs", default=None)
    ap.add_argument("--oracle", default=None, help="specc oracle functions.rs, used only for function order/census; may be omitted")
    ap.add_argument("--spec-hash", default=DEFAULT_SPEC_HASH)
    ap.add_argument("--out", default=str(HERE / "functions.rs.txt"))
    ap.add_argument("--diff-out", default=str(HERE / "fns-diff.txt"))
    a = ap.parse_args(argv)
    if not (a.fns and a.types_nl and a.types_rs):
        ap.error("--fns, --types-nl and --types-rs are required (or use regenerate.py)")
    prog = load_programme(a.fns, a.types_nl, a.types_rs, a.oracle)
    text, refusals, _emitted = emit_functions(prog, spec_hash=a.spec_hash)
    text = text.replace("__SUPPORT_BRIDGES__", SUPPORT_BRIDGES_TEXT.strip("\n"))
    oracle_text = Path(a.oracle).read_text(encoding="utf-8") if a.oracle else text
    diff, summary = census(prog, refusals, text, oracle_text)
    Path(a.out).write_text(text, encoding="utf-8")
    Path(a.diff_out).write_text(diff, encoding="utf-8")
    print(json.dumps(summary, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())





