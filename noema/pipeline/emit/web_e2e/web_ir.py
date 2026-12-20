"""The specification as the web generators read it (WG-7252): the part of
specc's IR (`crates/spec-compiler/src/ir.rs`), type references
(`resolve.rs`), wire names (`wire.rs`) and the JavaScript type helpers of
`web.rs` that `web.rs` and `web_kernel.rs` use, over the dump-shaped model
of `web_model.load`.

Type references are tuples: ('builtin', name), ('declared', id),
('list', t), ('set', t), ('option', t), ('shared', t), ('map', k, v).
Expression types (`web_expr`) are the strings and tuples described there.
A diagnostic is a tuple (code, entity, message).
"""

from . import codetext
from .web_expr import ty_text

BUILTINS = ("bool", "u8", "u16", "u32", "u64", "i32", "i64", "f64", "string", "bytes",
            "timestamp", "duration", "uuid", "json")

_INTEGER_RANGE = {
    "u8": (0, 255), "u16": (0, 65535), "u32": (0, (1 << 32) - 1),
    "u64": (0, (1 << 64) - 1), "duration": (0, (1 << 64) - 1),
    "i32": (-(1 << 31), (1 << 31) - 1),
    "i64": (-(1 << 63), (1 << 63) - 1), "timestamp": (-(1 << 63), (1 << 63) - 1),
}


def integer_range(builtin):
    return _INTEGER_RANGE.get(builtin)


# ---------------------------------------------------------------------------
# resolve.rs: TypeRef

def parse_type(text):
    text = text.strip()

    def wrapped(prefix):
        if text.startswith(prefix) and text.endswith(">"):
            inner = text[len(prefix):-1]
            if inner:
                return parse_type(inner)
        return None

    for prefix, tag in (("list<", "list"), ("set<", "set"), ("option<", "option"), ("shared<", "shared")):
        inner = wrapped(prefix)
        if inner is not None:
            return (tag, inner)
    if text.startswith("map<") and text.endswith(">"):
        pair = _split_top_comma(text[len("map<"):-1])
        if pair is not None:
            return ("map", parse_type(pair[0]), parse_type(pair[1]))
    if text in BUILTINS:
        return ("builtin", text)
    return ("declared", text)


def _split_top_comma(text):
    depth = 0
    at = None
    for i, c in enumerate(text):
        if c == "<":
            depth += 1
        elif c == ">":
            depth -= 1
        elif c == "," and depth == 0:
            if at is not None:
                return None
            at = i
    if at is None:
        return None
    key, value = text[:at].strip(), text[at + 1:].strip()
    return (key, value) if key and value else None


def type_text(t):
    k = t[0]
    if k in ("builtin", "declared"):
        return t[1]
    if k == "map":
        return f"map<{type_text(t[1])}, {type_text(t[2])}>"
    return f"{k}<{type_text(t[1])}>"


def resolves(spec, name):
    return ref_resolves(spec, parse_type(name))


def ref_resolves(spec, t):
    k = t[0]
    if k == "builtin":
        return True
    if k == "declared":
        return spec.type_decl(t[1]) is not None
    if k == "map":
        return ref_resolves(spec, t[1]) and ref_resolves(spec, t[2])
    return ref_resolves(spec, t[1])


def unresolved_text(name):
    if name is None:
        return "no type"
    return f'type "{name}", which is neither built-in nor a declared type'


# ---------------------------------------------------------------------------
# wire.rs

def wire_name(case, spec_name):
    """`WireCase::name`: kebab-case keeps the name; snake_case and camelCase
    split it into words."""
    if case == "kebab-case":
        return spec_name
    ws = _wire_words(spec_name)
    if not ws:
        return spec_name
    if case == "snake_case":
        return "_".join(ws)
    out = ws[0]
    for w in ws[1:]:
        if w:
            out += w[0].upper() + w[1:]
    return out


def _is_alnum(c):
    return c.isalnum()


def _wire_words(name):
    out = []
    # `split(|c| !c.is_alphanumeric())`
    runs = []
    cur = []
    for c in name:
        if _is_alnum(c):
            cur.append(c)
        else:
            runs.append(cur)
            cur = []
    runs.append(cur)
    for chars in runs:
        word = ""
        for i, c in enumerate(chars):
            if i > 0:
                prev = chars[i - 1]
                nxt = chars[i + 1] if i + 1 < len(chars) else None
                lower_to_upper = ((prev.isascii() and (prev.islower() or prev.isdigit()))
                                  and (c.isascii() and c.isupper()))
                acronym_end = ((prev.isascii() and prev.isupper()) and (c.isascii() and c.isupper())
                               and nxt is not None and nxt.isascii() and nxt.islower())
                if (lower_to_upper or acronym_end) and word:
                    out.append(word)
                    word = ""
            word += c.lower() if c.isascii() else c
        if word:
            out.append(word)
    return out


# ---------------------------------------------------------------------------
# The specification

class Field:
    """A field of a contract (`ContractField`) or an event payload."""

    def __init__(self, name, type_name, optional, encode=None):
        self.name = name
        self.type_name = type_name
        self.optional = optional
        self.encode = encode


class Spec:
    """`ir::Spec`, read from the dump-shaped model."""

    def __init__(self, model):
        self.model = model
        self._types = {t["id"]: t for t in model["types"]}
        self.contracts = [_Contract(c) for c in model["contracts"]]
        self._contracts = {}
        for c in self.contracts:
            self._contracts.setdefault(c.id, c)
        self.events = [_Event(e) for e in model["events"]]
        self._events = {}
        for e in self.events:
            self._events.setdefault(e.id, e)
        self.wire_case = (model.get("system") or {}).get("generation", {}).get("wireCase") or "kebab-case"
        self.validations = model.get("validations", [])
        self.path = "specifications/spec.jsonc"
        self._cases = None

    def type_decl(self, id_):
        return self._types.get(id_)

    def contract(self, id_):
        return self._contracts.get(id_)

    def event(self, id_):
        return self._events.get(id_)

    # -- wire.rs -------------------------------------------------------
    def contract_case(self, c):
        return c.binding_case or self.wire_case

    def event_case(self, e):
        if e.contract is not None:
            c = next((c for c in self.contracts if c.id == e.contract), None)
            if c is not None:
                return self.contract_case(c)
        return "kebab-case"

    def _wire_roots(self):
        out = []
        for c in self.contracts:
            case = self.contract_case(c)
            what = f'contract "{c.id}"'
            names = [f.type_name for f in c.inputs + c.outputs if f.type_name is not None]
            names += [e["type"] for e in c.errors if e.get("type") is not None]
            for t in names:
                out.append((t, case, what))
        for e in self.events:
            if e.contract is None:
                continue
            case = self.event_case(e)
            what = f'event "{e.id}"'
            for f in e.payload:
                if f.type_name is not None:
                    out.append((f.type_name, case, what))
        return out

    def type_cases(self):
        """The wire case of each struct type a contract payload reaches."""
        if self._cases is not None:
            return self._cases
        cases = {}
        for root, case, _what in self._wire_roots():
            stack = [parse_type(root)]
            while stack:
                t = stack.pop()
                k = t[0]
                if k in ("list", "set", "option", "shared"):
                    stack.append(t[1])
                elif k == "map":
                    stack.append(t[1])
                    stack.append(t[2])
                elif k == "builtin":
                    pass
                else:
                    id_ = t[1]
                    decl = self.type_decl(id_)
                    if decl is None:
                        continue
                    if decl["kind"] == "struct":
                        fields = decl.get("fields", [])
                    elif decl["kind"] == "union":
                        fields = [f for v in decl.get("variants", []) for f in v.get("fields", [])]
                    else:
                        continue
                    if id_ in cases:
                        continue  # a conflict is a diagnostic of wire.rs `check`, not of web
                    cases[id_] = case
                    stack.extend(parse_type(f["type"]) for f in fields)
        self._cases = cases
        return cases


class _Contract:
    def __init__(self, c):
        self.id = c["id"]
        self.name = c["name"]
        self.raw = c
        self.inputs = [Field(f["name"], f.get("type"), bool(f.get("optional")), f.get("encode"))
                       for f in c.get("inputs", [])]
        self.outputs = [Field(f["name"], f.get("type"), bool(f.get("optional")))
                        for f in c.get("outputs", [])]
        self.errors = c.get("errors", [])
        self.binding_case = (c.get("binding") or {}).get("case")
        self.bff_route = c.get("bffRoute")


class _Event:
    def __init__(self, e):
        self.id = e["id"]
        self.delivery = e.get("delivery")
        self.contract = e.get("contract")
        self.payload = [Field(f["name"], f.get("type"), bool(f.get("optional")))
                        for f in e.get("payload") or []]


# ---------------------------------------------------------------------------
# web.rs: names and types

def is_ident(name):
    if not name:
        return False
    c = name[0]
    if not (c.isascii() and (c.isalpha() or c in "_$")):
        return False
    return all(c.isascii() and (c.isalnum() or c in "_$") for c in name[1:])


def sq(s):
    return codetext.js_string(s)


def key(name):
    return name if is_ident(name) else sq(name)


def member(name):
    return f".{name}" if is_ident(name) else f"[{sq(name)}]"


def raw_ty(t):
    k = t[0]
    if k == "builtin":
        return t[1]
    if k == "declared":
        return ("named", t[1])
    if k == "option":
        return ("option", raw_ty(t[1]))
    if k in ("list", "set"):
        return ("list", raw_ty(t[1]))
    if k == "map":
        return ("named", type_text(t))
    return raw_ty(t[1])  # shared


def expr_ty(spec, t):
    k = t[0]
    if k == "builtin":
        if t[1] == "timestamp":
            return "i64"
        if t[1] == "duration":
            return "u64"
        return t[1]
    if k == "declared":
        decl = spec.type_decl(t[1])
        repr_ = None
        if decl is not None and decl["kind"] in ("id", "scalar"):
            r = decl.get("repr")
            if r in BUILTINS:
                repr_ = r
        if repr_ is not None:
            return expr_ty(spec, ("builtin", repr_))
        return ("named", t[1])
    if k == "shared":
        return expr_ty(spec, t[1])
    return raw_ty(t)


def js_check(spec, cases, t, depth):
    if depth > 16:
        return "check.any"
    k = t[0]
    if k == "builtin":
        b = t[1]
        if b == "bool":
            return "check.bool"
        if b == "string":
            return "check.string"
        if b == "uuid":
            return "check.uuid"
        if b == "bytes":
            return "check.bytes"
        if b == "json":
            return "check.any"
        if b == "f64":
            return "check.f64"
        r = integer_range(b)
        if r is None:
            return "check.any"
        safe = (1 << 53) - 1
        return f"check.integer({max(r[0], -safe)}, {min(r[1], safe)})"
    if k in ("list", "set"):
        return f"check.list({js_check(spec, cases, t[1], depth + 1)})"
    if k == "option":
        return f"check.option({js_check(spec, cases, t[1], depth + 1)})"
    if k == "map":
        return "check.any"
    if k == "shared":
        return js_check(spec, cases, t[1], depth)
    decl = spec.type_decl(t[1])
    kind = decl["kind"] if decl else None
    if kind in ("id", "scalar"):
        r = decl.get("repr")
        if r in BUILTINS:
            return js_check(spec, cases, ("builtin", r), depth + 1)
        return "check.any"
    if kind == "enum":
        values = [sq(v) for v in decl.get("values", [])]
        return f"check.oneOf([{', '.join(values)}])"
    if kind == "struct":
        case = cases.get(t[1], "kebab-case")
        members, omittable = struct_members(
            [(wire_name(case, f["name"]), f["type"],
              bool(f.get("optional")) or f["type"].lstrip().startswith("option<"))
             for f in decl.get("fields", [])],
            lambda tt: js_check(spec, cases, parse_type(tt), depth + 1))
        return f"check.struct({members}{omittable})"
    return "check.any"


def struct_members(members, check_of):
    items = []
    omittable = []
    for name, type_name, may_omit in members:
        items.append(f"{key(name)}: {check_of(type_name)}")
        if may_omit:
            omittable.append(sq(name))
    obj = "{}" if not items else "{ " + ", ".join(items) + " }"
    omit = "" if not omittable else ", [" + ", ".join(omittable) + "]"
    return obj, omit


def js_type(spec, cases, t, nested, depth):
    def wrap(s):
        return f"({s})" if nested else s

    if depth > 16:
        return "unknown"
    k = t[0]
    if k == "builtin":
        b = t[1]
        if b == "bool":
            return "boolean"
        if b in ("string", "uuid"):
            return "string"
        if b == "bytes":
            return "Uint8Array"
        if b == "json":
            return "unknown"
        return "number"
    if k in ("list", "set"):
        return f"{js_type(spec, cases, t[1], True, depth + 1)}[]"
    if k == "option":
        return wrap(f"{js_type(spec, cases, t[1], False, depth + 1)} | null")
    if k == "map":
        return f"Record<string, {js_type(spec, cases, t[2], False, depth + 1)}>"
    if k == "shared":
        return js_type(spec, cases, t[1], nested, depth + 1)
    decl = spec.type_decl(t[1])
    kind = decl["kind"] if decl else None
    if kind in ("id", "scalar"):
        r = decl.get("repr")
        if r in BUILTINS:
            return js_type(spec, cases, ("builtin", r), nested, depth + 1)
        return "unknown"
    if kind == "enum":
        union = [sq(v) for v in decl.get("values", [])]
        if not union:
            return "never"
        if len(union) == 1:
            return union[0]
        return wrap(" | ".join(union))
    if kind == "struct":
        case = cases.get(t[1], "kebab-case")
        items = []
        for f in decl.get("fields", []):
            ft = js_type(spec, cases, parse_type(f["type"]), False, depth + 1)
            option = f["type"].lstrip().startswith("option<")
            items.append(f"{key(wire_name(case, f['name']))}{'?' if (f.get('optional') or option) else ''}: {ft}")
        return object_type(items)
    return "unknown"


def object_type(items):
    return "{}" if not items else "{ " + ", ".join(items) + " }"


def object_type_value(items):
    return "{}" if not items else "{ " + ", ".join(items) + " }"


def typedef(doc, name, members):
    if not members:
        union = "never"
    elif len(members) == 1:
        union = members[0]
    else:
        union = "\n *   | ".join(members)
    return f"/**\n * {codetext.js_doc_text(doc)}\n * @typedef {{{union}}} {name}\n */\n\n"
