"""The one meaning of a validation on the server and in the page: its
pattern, range and list of values. A port of `crates/spec-compiler/src/rules.rs`.
"""

from .web_ir import sq

WORD = r"\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\p{Join_Control}"

NUMERIC_JS = r"""/**
 * A value as the number it states, or NaN when it states none.
 * @param {unknown} value
 * @returns {number}
 */
function numeric(value) {
  if (typeof value === 'number') return value;
  if (typeof value !== 'string') return Number.NaN;
  const text = value.trim();
  return /^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/.test(text) ? Number(text) : Number.NaN;
}
"""


class Unsupported(Exception):
    pass


def _is_ascii_punctuation(c):
    return c.isascii() and (33 <= ord(c) <= 47 or 58 <= ord(c) <= 64 or 91 <= ord(c) <= 96 or 123 <= ord(c) <= 126)


def to_js(pattern):
    """The JavaScript source (without the anchors) with the meaning the Rust
    pattern has, or raises `Unsupported` with the reason."""
    chars = list(pattern)
    out = []
    i = 0
    in_class = False
    class_start = False
    n = len(chars)
    while i < n:
        c = chars[i]
        i += 1
        if in_class:
            first = class_start
            class_start = False
            if c == "]" and first:
                raise Unsupported("a `]` first in a class")
            if c == "]":
                in_class = False
                out.append("]")
            elif c == "[":
                raise Unsupported("a nested class or a POSIX class")
            elif c in "&-~" and i < n and chars[i] == c:
                raise Unsupported(f"the class operator `{c}{c}`")
            elif c == "\\":
                if i >= n:
                    raise Unsupported("a trailing backslash")
                e = chars[i]
                i += 1
                if e == "s":
                    out.append(r"\p{White_Space}")
                elif e == "S":
                    out.append(r"\P{White_Space}")
                elif e == "d":
                    out.append(r"\p{Nd}")
                elif e == "D":
                    out.append(r"\P{Nd}")
                elif e == "w":
                    out.append(WORD)
                elif e == "W":
                    raise Unsupported(r"`\W` inside a class")
                elif e in "nrtfv":
                    out.append("\\" + e)
                elif e == "a":
                    out.append(r"\x07")
                elif _is_ascii_punctuation(e):
                    if e in "^$\\.*+?()[]{}|/-":
                        out.append("\\")
                    out.append(e)
                else:
                    raise Unsupported(f"the escape `\\{e}`")
            elif c == "^" and not first:
                out.append(r"\^")
            else:
                out.append(c)
            continue
        if c == "\\":
            if i >= n:
                raise Unsupported("a trailing backslash")
            e = chars[i]
            i += 1
            if e == "s":
                out.append(r"\p{White_Space}")
            elif e == "S":
                out.append(r"\P{White_Space}")
            elif e == "d":
                out.append(r"\p{Nd}")
            elif e == "D":
                out.append(r"\P{Nd}")
            elif e == "w":
                out.append("[" + WORD + "]")
            elif e == "W":
                out.append("[^" + WORD + "]")
            elif e == "A":
                out.append("^")
            elif e == "z":
                out.append("$")
            elif e in "nrtfv":
                out.append("\\" + e)
            elif e == "a":
                out.append(r"\x07")
            elif _is_ascii_punctuation(e):
                if e in "^$\\.*+?()[]{}|/":
                    out.append("\\")
                out.append(e)
            else:
                raise Unsupported(f"the escape `\\{e}`")
        elif c == ".":
            out.append(r"[^\n]")
        elif c == "[":
            in_class = True
            class_start = True
            out.append("[")
            if i < n and chars[i] == "^":
                i += 1
                out.append("^")
        elif c == "(":
            if i < n and chars[i] == "?":
                if i + 1 < n and chars[i + 1] == ":":
                    i += 2
                    out.append("(?:")
                else:
                    raise Unsupported("a group that is not `(?:` (a flag, a name, a look-around)")
            else:
                out.append("(")
        elif c == "{":
            close = next((k for k in range(i, n) if chars[k] == "}"), None)
            if close is None:
                raise Unsupported("a `{` that opens no repetition")
            body = "".join(chars[i:close])
            if "," in body:
                low, high = body.split(",", 1)
            else:
                low, high = body, None

            def digits(s):
                return s != "" and all(d.isascii() and d.isdigit() for d in s)
            if not digits(low) or (high is not None and high != "" and not digits(high)):
                raise Unsupported("a `{` that opens no repetition")
            out.append("{" + body + "}")
            i = close + 1
        elif c == "}":
            out.append(r"\}")
        elif c == "]":
            out.append(r"\]")
        else:
            out.append(c)
    if in_class:
        raise Unsupported("a class that is not closed")
    return "".join(out)


def pattern_fails(pattern, value):
    js = to_js(pattern)
    return f"!new RegExp({sq(f'^(?:{js})$')}, 'u').test(String({value}))"


def _num(n):
    from .web_machines import _number_text
    return _number_text(n)


def range_fails(value, min_, max_):
    if min_ is None and max_ is None:
        return None
    parts = [f"!Number.isFinite(numeric({value}))"]
    if min_ is not None:
        parts.append(f"numeric({value}) < {_num(min_)}")
    if max_ is not None:
        parts.append(f"numeric({value}) > {_num(max_)}")
    return " || ".join(parts)


def one_of_fails(value, values):
    import json
    items = []
    for x in values:
        if isinstance(x, bool):
            items.append(f"String({value}) === {sq('true' if x else 'false')}")
        elif isinstance(x, (int, float)):
            items.append(f"numeric({value}) === {_num(x)}")
        elif isinstance(x, str):
            items.append(f"String({value}) === {sq(x)}")
        else:
            items.append(f"String({value}) === {sq(json.dumps(x, separators=(',', ':')))}")
    return f"!({' || '.join(items)})" if items else None
