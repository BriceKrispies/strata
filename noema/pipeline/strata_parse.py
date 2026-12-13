#!/usr/bin/env python3
"""Parser for the Strata spec function-body language, mirroring
crates/spec-compiler/src/function/syntax.rs (tokenizer quirks included:
raw strings with no escapes, hyphenated identifiers)."""
import re

KEYWORDS = {"let", "in", "if", "then", "else", "match", "call", "try", "true", "false", "null"}
BINDER_OPS = {"map", "filter", "find", "any", "all", "sortBy", "fold"}
OPS = ["=>", "||", "&&", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "!", "(", ")", ".", "{", "}", "[", "]", ",", ":", "="]
BINARY = [["=>"], ["||"], ["&&"], ["==", "!="], ["<", "<=", ">", ">="], ["+", "-"], ["*", "/", "%"]]


class ParseError(Exception):
    pass


def _ident_at(s, i):
    # [A-Za-z_][A-Za-z0-9_]* with inner hyphens each followed by [A-Za-z_]
    if i >= len(s) or not (s[i].isalpha() and s[i].isascii() or s[i] == "_"):
        return None
    j = i + 1
    while True:
        while j < len(s) and ((s[j].isalnum() and s[j].isascii()) or s[j] == "_"):
            j += 1
        if j < len(s) and s[j] == "-" and j + 1 < len(s) and (s[j + 1].isalpha() and s[j + 1].isascii()):
            j += 2
            continue
        return j


def tokenize(src):
    toks, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if c in " \t\n\r":
            i += 1
            continue
        if c in "\"'":
            try:
                end = src.index(c, i + 1)
            except ValueError:
                raise ParseError(f"unterminated string at {i}")
            toks.append(("str", src[i + 1:end]))
            i = end + 1
            continue
        if c.isdigit():
            j = i
            while j < n and src[j].isdigit():
                j += 1
            if j < n and src[j] == "." and j + 1 < n and src[j + 1].isdigit():
                j += 1
                while j < n and src[j].isdigit():
                    j += 1
            toks.append(("num", src[i:j]))
            i = j
            continue
        j = _ident_at(src, i)
        if j is not None:
            toks.append(("id", src[i:j]))
            i = j
            continue
        op = next((o for o in OPS if src.startswith(o, i)), None)
        if op is None:
            raise ParseError(f"unexpected character {c!r} at {i}")
        toks.append(("op", op))
        i += len(op)
    toks.append(("end", ""))
    return toks


class Parser:
    def __init__(self, toks):
        self.toks = toks
        self.p = 0
        self.no_struct = False

    def peek(self):
        return self.toks[self.p]

    def is_op(self, v):
        return self.peek() == ("op", v)

    def is_word(self, v):
        return self.peek() == ("id", v)

    def error(self, m):
        return ParseError(f"{m} (token {self.p}: {self.peek()})")

    def expect_op(self, v):
        if not self.is_op(v):
            raise self.error(f"expected {v}")
        self.p += 1

    def expect_word(self, v):
        if not self.is_word(v):
            raise self.error(f"expected {v}")
        self.p += 1

    def name(self, what="a name"):
        t, v = self.peek()
        if t == "id" and v not in KEYWORDS:
            self.p += 1
            return v
        raise self.error(f"expected {what}")

    def field_name(self, what="a field name"):
        t, v = self.peek()
        if t == "id":
            self.p += 1
            return v
        raise self.error(f"expected {what}")

    def bind_name(self, what="a binder name"):
        n = self.name(what)
        if n == "_":
            raise self.error(f"{what} cannot be _")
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
        while self.peek()[0] == "op" and self.peek()[1] in BINARY[level]:
            op = self.peek()[1]
            self.p += 1
            if op == "=>":
                right = self.binary(level)
                return ("bin", op, left, right)
            right = self.binary(level + 1)
            left = ("bin", op, left, right)
        return left

    def unary(self):
        if self.is_op("!"):
            self.p += 1
            return ("un", "!", self.unary())
        if self.is_op("-"):
            self.p += 1
            return ("un", "-", self.unary())
        if self.is_word("try"):
            self.p += 1
            return ("try", self.unary())
        return self.postfix()

    def postfix(self):
        e = self.primary()
        while self.is_op("."):
            self.p += 1
            e = ("field", e, self.field_name("a field name after ."))
        return e

    def pattern(self):
        n = self.field_name("a pattern")
        if n == "_":
            return ("wild",)
        if self.is_op("("):
            self.p += 1
            bind = self.name("a name or _")
            self.expect_op(")")
            return ("case", n, bind, None)
        if self.is_op("{"):
            self.p += 1
            fields = []
            while not self.is_op("}"):
                f = self.field_name("a field name")
                if self.is_op(":"):
                    self.p += 1
                    bind = self.name("a name or _")
                else:
                    if f in KEYWORDS:
                        raise self.error(f"field {f} is a keyword; bind it as {f}: x")
                    bind = f
                fields.append((f, bind))
                if not self.is_op(","):
                    break
                self.p += 1
            self.expect_op("}")
            return ("case", n, None, fields)
        return ("case", n, None, None)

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
            binder = acc = None
            if name in BINDER_OPS:
                bname = self.bind_name("binder")
                self.expect_word("in")
                src = self.expr()
                binder = (bname, src)
                self.expect_op(",")
                if name == "fold":
                    an = self.bind_name("accumulator")
                    self.expect_op("=")
                    init = self.expr()
                    acc = (an, init)
                    self.expect_op(",")
                args = [self.expr()]
                self.expect_op(")")
            else:
                args = self.list_of_exprs(")")
            return ("op", name, binder, acc, args)
        return self.nested(body)

    def primary(self):
        t, v = self.peek()
        if t == "num":
            self.p += 1
            return ("num", v)
        if t == "str":
            self.p += 1
            return ("str", v)
        if t == "op" and v == "(":
            self.p += 1
            if self.is_op(")"):
                self.p += 1
                return ("unit",)
            inner = self.nested(self.expr)
            self.expect_op(")")
            return inner
        if t == "op" and v == "[":
            self.p += 1
            items = self.nested(lambda: self.list_of_exprs("]"))
            return ("list", items)
        if t == "op" and v == "{":
            self.p += 1
            self.expect_op("}")
            return ("emptymap",)
        if t != "id":
            raise self.error(f"unexpected {self.peek()}")
        w = v
        if w in ("true", "false"):
            self.p += 1
            return ("bool", w == "true")
        if w == "null":
            self.p += 1
            return ("null",)
        if w == "if":
            self.p += 1
            c = self.nested(self.expr)
            self.expect_word("then")
            a = self.nested(self.expr)
            self.expect_word("else")
            b = self.expr()
            return ("if", c, a, b)
        if w == "let":
            self.p += 1
            n = self.bind_name("let name")
            self.expect_op("=")
            val = self.nested(self.expr)
            self.expect_word("in")
            body = self.expr()
            return ("let", n, val, body)
        if w == "match":
            self.p += 1
            saved = self.no_struct
            self.no_struct = True
            try:
                e = self.expr()
            finally:
                self.no_struct = saved
            self.expect_op("{")
            def arms():
                out = []
                while not self.is_op("}"):
                    pat = self.pattern()
                    self.expect_op("=>")
                    out.append((pat, self.expr()))
                    if not self.is_op(","):
                        break
                    self.p += 1
                self.expect_op("}")
                return out
            aa = self.nested(arms)
            if not aa:
                raise self.error("match needs at least one arm")
            return ("match", e, aa)
        if w == "call":
            self.p += 1
            f = self.name("function id")
            self.expect_op("(")
            args = self.nested(lambda: self.list_of_exprs(")"))
            return ("call", f, args)
        if w in KEYWORDS:
            raise self.error(f"unexpected {w}")
        self.p += 1
        if self.is_op("("):
            return self.builtin(w)
        path = [w]
        while self.is_op("."):
            self.p += 1
            path.append(self.field_name("a name after ."))
        if self.is_op("("):
            self.p += 1
            arg = self.nested(self.expr)
            self.expect_op(")")
            return ("newtype", path, arg)
        if self.is_op("{") and not self.no_struct:
            self.p += 1
            def fields():
                out = []
                while not self.is_op("}"):
                    f = self.field_name("a field name")
                    if self.is_op(":"):
                        self.p += 1
                        e = self.expr()
                    else:
                        e = ("ref", [f])
                    out.append((f, e))
                    if not self.is_op(","):
                        break
                    self.p += 1
                self.expect_op("}")
                return out
            return ("ctor", path, self.nested(fields))
        return ("ref", path)


def parse(src):
    p = Parser(tokenize(src))
    e = p.expr()
    if p.peek()[0] != "end":
        raise p.error("trailing tokens")
    return e


if __name__ == "__main__":
    import json, sys
    d = json.load(open(r"C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-dump.json", encoding="utf-8"))
    ok = bad = 0
    import collections
    reasons = collections.Counter()
    for f in d["functions"]:
        for src in ([x["expr"] for x in f.get("let") or []] + [f.get("body") or ""]):
            try:
                parse(src)
                ok += 1
            except Exception as ex:
                bad += 1
                reasons[str(ex)[:80]] += 1
                if bad <= 5:
                    print("FAIL", f["id"], str(ex)[:160], "||", src[:160])
    print(f"parsed {ok}, failed {bad}")
    for r, n in reasons.most_common(10):
        print(n, r)
