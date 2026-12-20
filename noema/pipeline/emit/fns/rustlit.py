"""Rust literal and identifier text as proc_macro2 and specc's `naming::ident` write them."""

from ..web_e2e.codetext import RUST_KEYWORDS

UNRAWABLE = ("self", "Self", "super", "crate")


def _is_identifier(name):
    if not name or not (name[0].isascii() and (name[0].isalpha() or name[0] == "_")):
        return False
    return name != "_" and all(c.isascii() and (c.isalnum() or c == "_") for c in name)


def ident_of(name):
    """`naming::ident`: the identifier of a checked name, raw when it is a keyword."""
    if name in UNRAWABLE or not _is_identifier(name):
        return "invalid_name"
    if name in RUST_KEYWORDS:
        return "r#" + name
    return name


def _escape_debug_char(ch):
    o = ord(ch)
    if ch == "\t":
        return "\\t"
    if ch == "\r":
        return "\\r"
    if ch == "\n":
        return "\\n"
    if ch == "\\":
        return "\\\\"
    if ch == '"':
        return '\\"'
    if ch == "'":
        return "\\'"
    if o < 0x20 or o == 0x7F or not ch.isprintable():
        return "\\u{%x}" % o
    return ch


def lit_str(s):
    """`Literal::string` of proc_macro2 (its fallback): each character escaped as
    `char::escape_debug` writes it, `'` left alone, NUL as `\\0`."""
    out = ['"']
    n = len(s)
    for i, ch in enumerate(s):
        if ch == "\0":
            nxt = s[i + 1] if i + 1 < n else ""
            out.append("\\x00" if ("0" <= nxt <= "7" and nxt != "") else "\\0")
        elif ch == "'":
            out.append(ch)
        else:
            out.append(_escape_debug_char(ch))
    out.append('"')
    return "".join(out)


def f64_unsuffixed(v):
    """`Literal::f64_unsuffixed`: Rust's Display of the f64, with `.0` when it has no point."""
    from decimal import Decimal
    s = format(Decimal(repr(float(v))), "f")
    if "." not in s:
        s += ".0"
    return s
