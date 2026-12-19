"""specc's codetext.rs and naming.rs (words/pascal/snake/upper_snake)
ported to Python (WG-7252): the one place where specification text
becomes code text in the web and e2e outputs, so that the emitted files
are byte-identical to specc's. Behaviour mirrors the Rust function of the
same name; see crates/spec-compiler/src/codetext.rs for the reasons.
"""

LINE_BREAKS = {"\n", "\r", "\x0b", "\x0c", "\x85", "\u2028", "\u2029"}


def is_line_break(c):
    return c in LINE_BREAKS


def is_bidi(c):
    o = ord(c)
    return o in (0x61C, 0x200E, 0x200F) or 0x202A <= o <= 0x202E or 0x2066 <= o <= 0x2069


def is_control(c):
    o = ord(c)
    return o < 0x20 or 0x7F <= o <= 0x9F


def one_line(text):
    out = []
    for c in text:
        if is_line_break(c) or c == "\t":
            out.append(" ")
        elif is_control(c) or is_bidi(c):
            out.append("<U+%04X>" % ord(c))
        else:
            out.append(c)
    return "".join(out)


def line_text(text):
    return one_line(text)


def markdown_text(text):
    out = []
    for c in one_line(text):
        if c in "\\`*[]<>|&~":
            out.append("\\")
        out.append(c)
    return "".join(out)


def lines(text):
    out = []
    cur = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if is_line_break(c):
            if c == "\r" and i + 1 < n and text[i + 1] == "\n":
                i += 1
            out.append(one_line("".join(cur)))
            cur = []
        else:
            cur.append(c)
        i += 1
    out.append(one_line("".join(cur)))
    return out


def comment_lines(indent, marker, text, fix=lambda s: s):
    out = []
    for line in lines(text):
        line = fix(line)
        if not line.strip():
            out.append(f"{indent}{marker}\n")
        else:
            out.append(f"{indent}{marker} {line}\n")
    return "".join(out)


# -- naming.rs -------------------------------------------------------------

UNRAWABLE_NAMES = ("self", "Self", "super", "crate")


def words(name):
    for c in name:
        if not c.isascii():
            raise ValueError(f"\"{name}\" contains the character '{c}', which is not ASCII")
    out = []
    run = []
    runs = []
    for c in name:
        if c.isascii() and c.isalnum():
            run.append(c)
        else:
            runs.append(run)
            run = []
    runs.append(run)
    for chars in runs:
        word = ""
        for i, c in enumerate(chars):
            if i > 0:
                prev = chars[i - 1]
                nxt = chars[i + 1] if i + 1 < len(chars) else None
                lower_to_upper = (prev.islower() or prev.isdigit()) and c.isupper()
                acronym_end = prev.isupper() and c.isupper() and nxt is not None and nxt.islower()
                if (lower_to_upper or acronym_end) and word:
                    out.append(word)
                    word = ""
            word += c.lower()
        if word:
            out.append(word)
    if not out:
        raise ValueError(f"\"{name}\" has no letters or digits")
    if out[0][0].isdigit():
        raise ValueError(f"\"{name}\" starts with a digit, so it cannot name a Rust item")
    return out


def _escape_unrawable(name):
    return name + "_" if name in UNRAWABLE_NAMES else name


def pascal(name):
    return _escape_unrawable("".join(w[:1].upper() + w[1:] for w in words(name)))


def snake(name):
    return _escape_unrawable("_".join(words(name)))


def upper_snake(name):
    return "_".join(words(name)).upper()


# -- rust ------------------------------------------------------------------

RUST_KEYWORDS = (
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do",
    "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in",
    "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe",
    "unsized", "use", "virtual", "where", "while", "yield",
)
RUST_UNRAWABLE = ("self", "Self", "super", "crate", "_")


def rust_line_comments(indent, text):
    return comment_lines(indent, "//", text)


def rust_doc_comment(indent, text):
    return comment_lines(indent, "///", text)


def rust_string(text):
    out = ['"']
    for c in text:
        if c == '"':
            out.append('\\"')
        elif c == "\\":
            out.append("\\\\")
        elif c == "\n":
            out.append("\\n")
        elif c == "\r":
            out.append("\\r")
        elif c == "\t":
            out.append("\\t")
        elif is_control(c) or is_line_break(c) or is_bidi(c):
            out.append("\\u{%x}" % ord(c))
        else:
            out.append(c)
    out.append('"')
    return "".join(out)


def rust_ident(name):
    out = "".join(c if (c.isascii() and (c.isalnum() or c == "_")) else "_" for c in name)
    if not out:
        out = "unnamed"
    if out[0].isdigit():
        out = "_" + out
    if out in RUST_UNRAWABLE:
        out += "_"
    elif out in RUST_KEYWORDS:
        out = "r#" + out
    return out


# -- js --------------------------------------------------------------------

JS_RESERVED = (
    "arguments", "await", "break", "case", "catch", "class", "const", "continue", "debugger",
    "decodeURIComponent", "default", "delete", "do", "else", "enum", "encodeURIComponent",
    "eval", "export", "extends", "false", "finally", "for", "function", "globalThis", "if",
    "implements", "import", "in", "instanceof", "interface", "let", "new", "null", "package",
    "private", "protected", "public", "return", "static", "super", "switch", "this", "throw",
    "true", "try", "typeof", "undefined", "var", "void", "while", "with", "yield", "NaN",
    "Infinity",
)


def js_comment_text(text):
    return one_line(text).replace("*/", "* /")


def js_doc_text(text):
    return js_comment_text(text).replace("@", "(at)")


def js_line_comments(indent, text):
    return comment_lines(indent, "//", text, js_comment_text)


def js_string(text):
    out = ["'"]
    after_star = False
    for c in text:
        if c == "'":
            out.append("\\'")
        elif c == "\\":
            out.append("\\\\")
        elif c == "/" and after_star:
            out.append("\\/")
        elif c == "\n":
            out.append("\\n")
        elif c == "\r":
            out.append("\\r")
        elif c == "\t":
            out.append("\\t")
        elif is_control(c) or is_line_break(c) or is_bidi(c):
            out.append("\\u%04x" % ord(c))
        else:
            out.append(c)
        after_star = c == "*"
    out.append("'")
    return "".join(out)


def js_double_quoted(text):
    single = js_string(text)
    inner = single[1:-1]
    out = ['"']
    i, n = 0, len(inner)
    while i < n:
        c = inner[i]
        if c == "\\":
            if i + 1 < n:
                nxt = inner[i + 1]
                i += 1
                if nxt == "'":
                    out.append("'")
                else:
                    out.append("\\" + nxt)
            else:
                out.append("\\")
        elif c == '"':
            out.append('\\"')
        else:
            out.append(c)
        i += 1
    out.append('"')
    return "".join(out)


def js_ident(name):
    out = "".join(c if (c.isascii() and (c.isalnum() or c in "_$")) else "_" for c in name)
    if not out:
        out = "unnamed"
    if out[0].isdigit():
        out = "_" + out
    if out in JS_RESERVED:
        out += "_"
    return out


def js_camel(id_):
    try:
        p = pascal(id_)
    except ValueError:
        p = "".join(c if (c.isascii() and c.isalnum()) else "_" for c in id_)
    lowered = (p[:1].lower() + p[1:]) if p else ""
    return js_ident(lowered)
