"""Areas 3-8: catalogue, conformance, deploy, design tokens, scenarios
renderer (from a trace input), and product bundle assembly.

Rules ported from specc `catalogue.rs`, `conformance.rs`, `deploy.rs` +
`budget.rs`, `scripts/ui-tokens.mjs`, `scenarios.rs` (trace -> test
structure) and `bundle.rs` (section places, deterministic JSON). Inputs
are the native fragments (g4_load) except the two pure-input prototypes
(tokens catalogue, bundle product, trace) which take their input as a
parameter and are exercised on synthetic/canned inputs only.
"""

import json
import re

from .loader_sat import NativeSpec
from .web_sat import DEFAULT_SPEC_HASH, SPEC_HASH, conformance_header, js_str, parse_route, rs_header, specc_header
from .nlparse import Con, Refuse, camel_id, enum_name, kebab, pascal_id, snake, ty_text, unbox


def md_escape(text):
    if text is None:
        return ""
    s = str(text).replace("\n", " ")
    return (s.replace("\\", "\\\\").replace("|", "\\|").replace("`", "\\`")
             .replace("<", "\\<").replace(">", "\\>"))


def rs_str(s):
    out = []
    for ch in str(s):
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
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


# --------------------------------------------------------------------------
# 3. Catalogue (catalogue.rs render port over native facts).
# --------------------------------------------------------------------------

def _fields_text(fields):
    parts = []
    for f in fields:
        parts.append(f"{md_escape(f['name'])}{'?' if f['optional'] else ''}:{md_escape(f['type'])}")
    return ", ".join(parts)


def _or_dash(s):
    return s if s else "-"


def _type_shape(spec: NativeSpec, typename):
    """One-line shape of a declared type from its native decl (catalogue shape())."""
    variants = spec.type_fields.get(typename)
    if not variants:
        return "?"
    note = spec.notes.get(typename, "")
    # kind from the 01 note when stated ("kind enum" / "kind id" / ...)
    m = re.search(r"kind (\w+)", note)
    kind = m.group(1) if m else None
    if kind in ("id", "scalar"):
        m2 = re.search(r"repr[: ]+([a-z0-9]+)", note)
        if m2:
            return f"{kind} {m2.group(1)}"
        # repr from the single field's type when it is a builtin
        if len(variants) == 1:
            fields = next(iter(variants.values()))
            if len(fields) == 1:
                ft = ty_text(fields[0][1])
                return f"{kind} {ft if ft in ('string', 'u64', 'i64', 'bool', 'f64', 'uuid') else 'string'}"
        return f"{kind} ?"
    if kind == "enum" or (len(variants) > 1 and all(not fs for fs in variants.values())):
        vals = [kebab(v) for v in variants.keys()]
        return "|".join(md_escape(v) for v in vals)
    if len(variants) == 1:
        fields = next(iter(variants.values()))
        if len(fields) == 1 and kind in ("id", "scalar", None):
            # a newtype wrapper reads as its representation type here
            return f"{kind or 'scalar'} {md_escape(ty_text(fields[0][1]))}"
        fl = ", ".join(
            f"{md_escape(fn.replace('_', '-'))}{'?' if ft[0] == 'call' and ft[1] == 'option' else ''}:{md_escape(ty_text(ft))}"
            for fn, ft in fields)
        return "{" + fl + "}"
    # union
    parts = []
    for ctor, fields in variants.items():
        name = md_escape(kebab(ctor))
        if not fields:
            parts.append(name)
        elif len(fields) == 1 and fields[0][0] in ("v", "value"):
            parts.append(f"{name}({md_escape(ty_text(fields[0][1]))})")
        else:
            fl = ", ".join(f"{md_escape(fn.replace('_', '-'))}:{md_escape(ty_text(ft))}" for fn, ft in fields)
            parts.append(f"{name}{{{fl}}}")
    return "|".join(parts)


def emit_catalogue(spec: NativeSpec, spec_hash=DEFAULT_SPEC_HASH):
    contracts = spec.contracts()
    events = spec.events()
    boundary = spec.boundary()
    statuses = {}
    for con in boundary["components"]:
        d = spec.ev.fields_dict(con)
        impl = spec.ev.fields_dict(d["implementation"]) if isinstance(d["implementation"], Con) else {}
        statuses[d["id"]] = impl.get("status")
    # status enum Con -> kebab text
    def status_text(comp):
        st = statuses.get(comp)
        name = enum_name(st) if isinstance(st, Con) else st
        if name is None:
            return "unknown"
        return "NOT IMPLEMENTED" if kebab(str(name)) == "not-implemented" else md_escape(kebab(str(name)) if isinstance(name, str) else name)

    declared = set()
    for tname in spec.type_fields:
        declared.add(kebab(tname))

    used = set()

    def note_types(type_texts):
        for t in type_texts:
            for tok in re.split(r"[^A-Za-z0-9_-]", t):
                if tok in declared:
                    used.add(tok)

    out = []
    out.append("# Capability catalogue\n\n")
    out.append("What a product feature can build on: the public contracts, the domain events, the capabilities, the quotas, the plans and the types they use. After `by`, the status is the implementing component's: NOT IMPLEMENTED means no running code serves the contract yet.\n\n")

    public = sorted([c for c in contracts if c["exposure"] == "public"], key=lambda c: c["id"] or "")
    out.append(f"## Public contracts ({len(public)})\n\n")
    out.append("id: name | in name:type (? optional) | out | err | needs capabilities | auth scheme | idem | by component (status)\n\n")
    for c in public:
        note_types([f["type"] for f in c["request_fields"] + c["response_fields"]])
        errors = ",".join(md_escape(e) for e in c["errors"])
        needs = ",".join(md_escape(x) for x in c["auth"].get("requires", []))
        scheme = md_escape(c["auth"].get("scheme") or "-")
        by_comp = c["implemented_by"]
        by = "none" if not by_comp else f"{md_escape(by_comp)} ({status_text(by_comp)})"
        out.append(f"- {md_escape(c['id'])}: {md_escape(c['name'])} | in {_or_dash(_fields_text(c['request_fields']))} "
                   f"| out {_or_dash(_fields_text(c['response_fields']))} | err {_or_dash(errors)} "
                   f"| needs {_or_dash(needs)} | auth {scheme} | idem {'yes' if c['idempotent'] else 'no'} | by {by}\n")

    out.append("\n## Domain events\n\n")
    out.append("The events of a tenant's event log (`domain: true`); a product module subscribes to these. Machine events are left out.\n\n")
    for e in sorted([e for e in events if e["domain"]], key=lambda e: e["id"]):
        note_types([f["type"] for f in e["fields"]])
        flds = ", ".join(f"{md_escape(f['name'])}{'?' if f.get('optional') else ''}:{md_escape(f['type'])}" for f in e["fields"])
        out.append(f"- {md_escape(e['id'])}: {_or_dash(flds)}\n")

    # Step/trigger catalogue (automation-step / trigger-event unions in 01).
    catalogue_types = []
    for tid in ("automation-step", "trigger-event"):
        pascal = pascal_id(tid)
        if pascal in spec.type_fields:
            catalogue_types.append((tid, pascal))
    if catalogue_types:
        out.append("\n## Step and trigger catalogue\n\n")
        out.append("The kinds of step an automation may name and the events a trigger may subscribe to (INT-153); a definition naming anything else is refused.\n\n")
        for tid, pascal in catalogue_types:
            for ctor, fields in spec.type_fields[pascal].items():
                for _fn, ft in fields:
                    note_types([ty_text(ft)])
                vname = md_escape(kebab(ctor))
                if not fields:
                    text = vname
                elif len(fields) == 1 and fields[0][0] in ("v", "value"):
                    text = f"{vname}({md_escape(ty_text(fields[0][1]))})"
                else:
                    fl = ", ".join(
                        f"{md_escape(fn.replace('_', '-'))}{'?' if ft[0] == 'call' and ft[1] == 'option' else ''}:{md_escape(ty_text(ft))}"
                        for fn, ft in fields)
                    text = f"{vname}{{{fl}}}"
                out.append(f"- {md_escape(tid)} {text}\n")

    holders = {}
    for con in boundary["roles"]:
        d = spec.ev.fields_dict(con)
        for cap in d["capabilities"]:
            holders.setdefault(cap, []).append(d["id"])
    out.append("\n## Capabilities\n\n")
    out.append("id [core]: description | roles that hold it\n\n")
    caps = [spec.ev.fields_dict(c) for c in boundary["capabilities"]]
    for d in sorted(caps, key=lambda x: x["id"]):
        roles = sorted(set(holders.get(d["id"], [])))
        core = " [core]" if d.get("core") else ""
        out.append(f"- {md_escape(d['id'])}{core}: {md_escape(d.get('description') or '')} | {_or_dash(','.join(md_escape(r) for r in roles))}\n")

    out.append("\n## Quotas\n\n")
    out.append("id: limit per window, on exceed\n\n")
    for con in sorted(boundary["quotas"], key=lambda c: spec.ev.fields_dict(c)["id"]):
        d = spec.ev.fields_dict(con)
        limit = d["limit"] if d["limit"] is not None else "?"
        window = d["window"] if d["window"] is not None else "?"
        onx = enum_name(d["on_exceed"])
        onex = kebab(onx) if onx else "?"
        out.append(f"- {md_escape(d['id'])}: {limit} per {md_escape(window)}, {md_escape(onex)}\n")

    out.append("\n## Plans\n\n")
    for con in sorted(boundary["plans"], key=lambda c: spec.ev.fields_dict(c)["id"]):
        d = spec.ev.fields_dict(con)
        adds = d["capabilities"]
        suffix = "" if not adds else " | adds " + ",".join(md_escape(a) for a in adds)
        out.append(f"- {md_escape(d['id'])}: {md_escape(d.get('description') or '')}{suffix}\n")

    out.append("\n## Types\n\n")
    # Map kebab id -> Pascal typename for used types.
    by_kebab = {kebab(t): t for t in spec.type_fields}
    for tid in sorted(used):
        pascal = by_kebab.get(tid)
        if pascal:
            out.append(f"- {md_escape(tid)}: {_type_shape(spec, pascal)}\n")

    text = (f"# @generated by specc from specifications/spec.jsonc (semantic hash {spec_hash}). Do not edit; change the specification and regenerate.\n\n"
            + "".join(out))
    return ("specifications/catalogue.md", text)


# --------------------------------------------------------------------------
# 4. Conformance (conformance.rs render port, plan fields from native).
# --------------------------------------------------------------------------

TENANT_TYPE = "tenant-id"
SOCKET_TYPE = "event-stream"
VIEW_PROJECTION = [
    ("view", "string", False), ("title", "string", False), ("path", "string", False),
    ("params", "json", False), ("data", "json", False), ("depends_on", "list<string>", False),
    ("revision", "state-revision", False), ("schema_version", "schema-version", False),
    ("theme", "view-theme", False), ("people", "map<string, person-entry>", True),
    ("next", "json", True), ("record_rules", "json", True),
]
INT_RANGES = {"u8": (0, 255), "u16": (0, 65535), "u32": (0, 4294967295),
              "u64": (0, 18446744073709551615), "duration": (0, 18446744073709551615),
              "i64": (-9223372036854775808, 9223372036854775807),
              "timestamp": (-9223372036854775808, 9223372036854775807),
              "i32": (-2147483648, 2147483647), "int": (-9223372036854775808, 9223372036854775807)}
PLACEHOLDER = "conformance-probe"
QUOTA_CALLS = 100
SETUP_STEPS = ("enrol-authenticator",)


def _rust_words(name):
    """Words of a Rust-ish name as specc splits them (ir.rs variantWireName):
    a space before an upper-case letter after a lower-case/digit, or at an
    acronym end; runs of whitespace, '_' and '-' separate; words lowercased."""
    spaced = []
    for i, c in enumerate(name):
        if i > 0 and c.isupper() and c.isascii():
            prev = name[i - 1]
            nxt = name[i + 1] if i + 1 < len(name) else ""
            if (prev.islower() or prev.isdigit()) or (prev.isupper() and nxt.islower()):
                spaced.append(" ")
        spaced.append(c)
    return [w.lower() for w in re.split(r"[\s_-]+", "".join(spaced)) if w]


def variant_wire_name(name, case):
    """specc ir::variant_wire_name port (case: snake_case/kebab-case/PascalCase/None)."""
    if not case:
        return name
    words = _rust_words(name)
    if case == "snake_case":
        return "_".join(words)
    if case == "kebab-case":
        return "-".join(words)
    if case == "PascalCase":
        return "".join(w[:1].upper() + w[1:] for w in words)
    return name


def _wire_words(spec_name):
    """Words of a specification name (wire.rs words): split at every
    non-alphanumeric and at lower/digit-to-upper changes, lowercased."""
    words = []
    cur = ""
    for i, c in enumerate(spec_name):
        if not (c.isalnum() and c.isascii()):
            if cur:
                words.append(cur.lower())
                cur = ""
            continue
        if cur and c.isupper() and (cur[-1].islower() or cur[-1].isdigit()):
            words.append(cur.lower())
            cur = ""
        cur += c
    if cur:
        words.append(cur.lower())
    return words


def apply_case(spec_name, case):
    """WireCase::name port for snake_case / kebab-case / camelCase (default kebab)."""
    if case == "kebab-case" or case not in ("snake_case", "camelCase"):
        return spec_name
    words = _wire_words(spec_name)
    if not words:
        return spec_name
    if case == "snake_case":
        return "_".join(words)
    out = words[0]
    for w in words[1:]:
        out += w[:1].upper() + w[1:]
    return out


def ty_expr(type_text, reached):
    t = type_text.strip()
    if t == "bool":
        return "Ty::Bool"
    if t == "f64":
        return "Ty::Float"
    if t in ("string", "uuid"):
        return "Ty::Text"
    if t == "bytes":
        return "Ty::Bytes"
    if t == "json":
        return "Ty::Any"
    if t in INT_RANGES:
        lo, hi = INT_RANGES[t]
        return f"Ty::Int({lo}, {hi})"
    if (t.startswith("list<") or t.startswith("set<")) and t.endswith(">"):
        inner = t[5:-1] if t.startswith("list<") else t[4:-1]
        return f"Ty::List(&{ty_expr(inner, reached)})"
    if t.startswith("map<"):
        inner = t[4:-1]
        # value type after first comma at depth 0
        depth = 0
        for i, ch in enumerate(inner):
            if ch == "<":
                depth += 1
            elif ch == ">":
                depth -= 1
            elif ch == "," and depth == 0:
                return f"Ty::Map(&{ty_expr(inner[i + 1:].strip(), reached)})"
        return "Ty::Any"
    if t.startswith("option<") and t.endswith(">"):
        return f"Ty::Option(&{ty_expr(t[7:-1], reached)})"
    if t.startswith("shared<") and t.endswith(">"):
        return ty_expr(t[7:-1], reached)
    reached.append(t)
    return f"Ty::Named({rs_str(t)})"


def _is_optional(ft):
    return ft[0] == "call" and ft[1] == "option"


def _positional_expr(ft, reached):
    """A positional variant field's Ty, wrapped in Option when optional
    (specc decl_expr positional). Native option(T) is the optional flag."""
    inner = ty_expr(ty_text(ft), reached)
    return f"Ty::Option(&{inner})" if _is_optional(ft) else inner


def _note_facts(note):
    """The structured segments of a 01 type note (WG-6921 enrichment):
    kind enum|id|scalar|struct|union; values; wire case; field wire map
    (nl_name -> spec name, per variant for unions); encoding tag facts;
    shapes (ctor -> unit|newtype|tuple|struct)."""
    facts = {}
    m = re.search(r"kind (\w+)", note or "")
    if m:
        facts["kind"] = m.group(1)
    m = re.search(r"; values ([^;]+);", note or "")
    if m:
        facts["values"] = [v.strip() for v in m.group(1).split(",") if v.strip()]
    m = re.search(r"; wire ([A-Za-z_-]+);", note or "")
    if m:
        facts["wire"] = m.group(1)
    m = re.search(r"encoding ([^;]+);", note or "")
    if m:
        enc = {}
        for tok in m.group(1).split():
            if "=" in tok:
                k, v = tok.split("=", 1)
                enc[k] = v
        facts["encoding"] = enc
    m = re.search(r"; shapes ([^;]+);", note or "")
    if m:
        shapes = {}
        for entry in m.group(1).split(","):
            entry = entry.strip()
            if "=" in entry:
                ctor, shp = entry.split("=", 1)
                shapes[ctor.strip()] = shp.split(":", 1)[0].strip()
        facts["shapes"] = shapes
    m = re.search(r"; fields ([^;]+);", note or "")
    if m:
        plain_fields = {}
        variant_fields = {}
        for entry in m.group(1).split(","):
            entry = entry.strip()
            if "=" not in entry:
                continue
            lhs, spec_name = entry.split("=", 1)
            lhs, spec_name = lhs.strip(), spec_name.strip()
            if "." in lhs:
                ctor, fn = lhs.split(".", 1)
                variant_fields.setdefault(ctor, {})[fn.strip()] = spec_name
            else:
                plain_fields[lhs] = spec_name
        if plain_fields:
            facts["fields"] = plain_fields
        if variant_fields:
            facts["variant_fields"] = variant_fields
    # optfields: the fields the `fields` segment does not list, each marked
    # `required` (plain type, no flag) or `double` (optional expressed both
    # as the optional flag and as an option<type>: specc ty_expr then wraps
    # Ty::Option around the field type). 21 `double` marks in 01 match the
    # 21 Ty::Option field types of the oracle TYPES table.
    m = re.search(r"; optfields ([^;]+);", note or "")
    if m:
        doubles = set()
        variant_doubles = {}
        for entry in m.group(1).split(","):
            entry = entry.strip()
            if "=" not in entry:
                continue
            lhs, val = entry.split("=", 1)
            lhs, val = lhs.strip(), val.strip()
            if val != "double":
                continue
            if "." in lhs:
                ctor, fn = lhs.split(".", 1)
                variant_doubles.setdefault(ctor.strip(), set()).add(fn.strip())
            else:
                doubles.add(lhs)
        if doubles:
            facts["optfield_doubles"] = doubles
        if variant_doubles:
            facts["variant_optfield_doubles"] = variant_doubles
    return facts


def _field_wire(fn, spec_name, wire_case_note, fallback_case):
    """Wire name of a declared field: the note's fields map + wire case
    when the note states it, else the native name as written."""
    if spec_name is None:
        return fn
    case = wire_case_note or fallback_case
    if case in ("snake_case", "kebab-case", "camelCase"):
        return apply_case(spec_name, case)
    return spec_name


def _fields_expr(fields, reached, wire_of, wrap=()):
    wrap = set(wrap)
    parts = []
    for fn, ft in fields:
        ty = ty_expr(ty_text(ft), reached)
        if fn in wrap:
            ty = f"Ty::Option(&{ty})"
        parts.append(f"Field {{ wire: {rs_str(wire_of(fn))}, ty: {ty}, optional: {str(_is_optional(ft)).lower()} }}")
    return "&[" + ", ".join(parts) + "]"


def decl_expr(spec: NativeSpec, typename, reached, wire_case="snake_case"):
    variants = spec.type_fields.get(typename)
    if not variants:
        return "Decl::Alias(Ty::Any)"
    note = getattr(spec, "notes", {}).get(typename, "") if hasattr(spec, "notes") else ""
    facts = _note_facts(note)
    kind = facts.get("kind")
    if kind == "enum" and facts.get("values"):
        vals = ", ".join(rs_str(v) for v in facts["values"])
        return f"Decl::Enum(&[{vals}])"
    if kind in ("id", "scalar") and len(variants) == 1:
        fields = next(iter(variants.values()))
        if len(fields) == 1:
            return f"Decl::Alias({ty_expr(ty_text(fields[0][1]), reached)})"
    if kind == "struct" and len(variants) == 1:
        fields = next(iter(variants.values()))
        fmap = facts.get("fields", {})
        return "Decl::Struct(" + _fields_expr(
            fields, reached,
            lambda fn: _field_wire(fn, fmap.get(fn), facts.get("wire"), wire_case),
            wrap=facts.get("optfield_doubles", ())) + ")"
    if kind == "union":
        enc = facts.get("encoding", {})
        tag_kind = enc.get("tag", "external")
        if tag_kind == "internal":
            tag = f"Tag::Internal({rs_str(enc.get('tagField', 'type'))})"
        elif tag_kind == "adjacent":
            tag = (f"Tag::Adjacent({rs_str(enc.get('tagField', 'type'))}, "
                   f"{rs_str(enc.get('contentField', 'content'))})")
        else:
            tag = "Tag::External"
        # No encoding segment (setting-allowed): the note's wire case is
        # the variant case (shapes state closed/range/reference there).
        vcase = enc.get("variantCase") if "encoding" in facts else facts.get("wire")
        shapes = facts.get("shapes", {})
        vfields = facts.get("variant_fields", {})
        vdoubles = facts.get("variant_optfield_doubles", {})
        parts = []
        for ctor, fields in variants.items():
            wire = rs_str(variant_wire_name(ctor, vcase))
            shape = shapes.get(ctor)
            if shape is None:
                shape = "unit" if not fields else ("newtype" if len(fields) == 1 else "struct")
            if shape == "unit" or not fields:
                content = "Content::Unit"
            elif shape == "newtype":
                content = f"Content::Newtype({_positional_expr(fields[0][1], reached)})"
            elif shape == "tuple":
                tys = ", ".join(_positional_expr(ft, reached) for _fn, ft in fields)
                content = f"Content::Tuple(&[{tys}])"
            else:
                fmap = vfields.get(ctor, {})
                content = "Content::Fields(" + _fields_expr(
                    fields, reached,
                    lambda fn, fmap=fmap: _field_wire(fn, fmap.get(fn), facts.get("wire"), wire_case),
                    wrap=vdoubles.get(ctor, ())) + ")"
            parts.append(f"Variant {{ wire: {wire}, content: {content} }}")
        return f"Decl::Union({tag}, &[{', '.join(parts)}])"
    # Structural fallback (fixture types state no kind segment): the G4 rules.
    if len(variants) == 1:
        fields = next(iter(variants.values()))
        if len(fields) == 1:
            fty = ty_text(fields[0][1])
            return f"Decl::Alias({ty_expr(fty, reached)})"
        return "Decl::Struct(" + _fields_expr(fields, reached, lambda fn: fn) + ")"
    if all(not fs for fs in variants.values()):
        vals = ", ".join(rs_str(apply_case("-".join(_rust_words(v)), wire_case))
                         for v in variants.keys())
        return f"Decl::Enum(&[{vals}])"
    parts = []
    for ctor, fields in variants.items():
        wire = rs_str(variant_wire_name(ctor, None))
        if not fields:
            content = "Content::Unit"
        elif len(fields) == 1:
            content = f"Content::Newtype({_positional_expr(fields[0][1], reached)})"
        else:
            content = "Content::Fields(" + _fields_expr(fields, reached, lambda fn: fn) + ")"
        parts.append(f"Variant {{ wire: {wire}, content: {content} }}")
    return f"Decl::Union(Tag::External, &[{', '.join(parts)}])"


def percent_encode(text):
    out = []
    for b in str(text).encode("utf-8"):
        ch = chr(b)
        if ch.isalnum() and ch.isascii() or ch in "-_.~":
            out.append(ch)
        else:
            out.append(f"%{b:02X}")
    return "".join(out)


def plain_value_text(v):
    """specc plain(): a string as itself, anything else as compact JSON."""
    if isinstance(v, str):
        return v
    return json.dumps(v, ensure_ascii=False, separators=(",", ":"), sort_keys=True)


def fill_path(path, values):
    out = []
    for seg in path.split("/"):
        name = seg[1:] if seg[:1] in (":", "*") else None
        if name is not None:
            out.append(percent_encode(values.get(name, PLACEHOLDER)))
        else:
            out.append(seg)
    return "/".join(out)


def route_param_names(path):
    return [seg[1:] for seg in path.split("/") if seg[:1] in (":", "*")]


def json_compact(value):
    """serde_json Value::to_string: compact, object keys in map (sorted) order."""
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), sort_keys=True)


BUILTIN_TYPES = {"bool", "f64", "string", "uuid", "bytes", "json"} | set(INT_RANGES)


def _declared_names(type_text, out):
    t = type_text.strip()
    for pre in ("list<", "set<", "option<", "shared<"):
        if t.startswith(pre) and t.endswith(">"):
            _declared_names(t[len(pre):-1], out)
            return
    if t.startswith("map<") and t.endswith(">"):
        inner = t[4:-1]
        depth = 0
        for i, ch in enumerate(inner):
            if ch == "<":
                depth += 1
            elif ch == ">":
                depth -= 1
            elif ch == "," and depth == 0:
                _declared_names(inner[:i], out)
                _declared_names(inner[i + 1:], out)
                return
        return
    if t and t not in BUILTIN_TYPES:
        out.append(t)


def _struct_decl(spec, type_text):
    """(fields, note_facts) when the declared type is a struct, else None."""
    pascal = pascal_id(type_text.strip())
    variants = spec.type_fields.get(pascal)
    if not variants or len(variants) != 1:
        return None
    fields = next(iter(variants.values()))
    note = getattr(spec, "notes", {}).get(pascal, "") if hasattr(spec, "notes") else ""
    facts = _note_facts(note)
    if facts.get("kind") == "struct" or "(struct)" in note:
        return fields, facts
    if len(fields) >= 2:
        return fields, facts
    if len(fields) == 1 and fields[0][0] not in ("v", "value"):
        return fields, facts
    return None


def wire_value(spec, type_text, v, wire_case):
    """specc wire_value_of: struct members renamed to wire names, recursively."""
    t = type_text.strip()
    for pre in ("option<", "shared<"):
        if t.startswith(pre) and t.endswith(">"):
            return wire_value(spec, t[len(pre):-1], v, wire_case)
    if (t.startswith("list<") or t.startswith("set<")) and t.endswith(">"):
        inner = t[5:-1] if t.startswith("list<") else t[4:-1]
        if isinstance(v, list):
            return [wire_value(spec, inner, x, wire_case) for x in v]
        return v
    if t.startswith("map<") and t.endswith(">"):
        inner = t[4:-1]
        depth = 0
        for i, ch in enumerate(inner):
            if ch == "<":
                depth += 1
            elif ch == ">":
                depth -= 1
            elif ch == "," and depth == 0:
                if isinstance(v, dict):
                    return {k: wire_value(spec, inner[i + 1:].strip(), m, wire_case)
                            for k, m in v.items()}
                return v
        return v
    if isinstance(v, dict):
        found = _struct_decl(spec, t)
        if found is None:
            return v
        fields, facts = found
        fmap = facts.get("fields", {})
        out = {}
        for k, member in v.items():
            match = next(((fn, ft) for fn, ft in fields
                          if fn == k or fn.replace("_", "-") == k), None)
            if match is None:
                out[k] = member
            else:
                fn, ft = match
                out[_field_wire(fn, fmap.get(fn), facts.get("wire"), wire_case)] = \
                    wire_value(spec, ty_text(ft), member, wire_case)
        return out
    return v


def _example_object(text, contract_id, prop, refusals):
    if text is None:
        return None
    try:
        value = json.loads(text)
    except Exception:
        refusals.append(("conformance.example-invalid",
                         f'Contract "{contract_id}" has a {prop} that is not a JSON object written as text.'))
        return None
    if not isinstance(value, dict):
        refusals.append(("conformance.example-invalid",
                         f'Contract "{contract_id}" has a {prop} that is not a JSON object written as text.'))
        return None
    return value


def _setup_steps(text, contract_id, input_names, wire_case, refusals):
    if text is None:
        return []
    bad = []
    try:
        steps = json.loads(text)
    except Exception:
        steps = None
    if not isinstance(steps, list):
        refusals.append(("conformance.setup-invalid",
                         f'The conformanceSetup of contract "{contract_id}" is not a string holding a JSON list.'))
        return []
    out = []
    for step in steps:
        if isinstance(step, dict) and isinstance(step.get("step"), str):
            name = step["step"]
            if name not in SETUP_STEPS:
                bad.append(f'names the step "{name}", which the harness does not implement')
                continue
            out.append(("step", name))
        elif isinstance(step, dict) and isinstance(step.get("read"), str):
            path = step["read"]
            if not path.startswith("/"):
                bad.append(f'reads "{path}", which is not a path')
                continue
            pairs = []
            ok = True
            for name, member in (step.get("set") or {}).items():
                if name not in input_names or not isinstance(member, str):
                    bad.append(f'sets "{name}" from something that is not a member path or input')
                    ok = False
                    break
                pairs.append((apply_case(name, wire_case), member))
            if ok:
                out.append(("read", path, pairs))
        else:
            bad.append("has a step that is neither a read nor a named step")
    for why in bad:
        refusals.append(("conformance.setup-invalid",
                         f'The conformanceSetup of contract "{contract_id}" {why}.'))
    return out if not bad else []


def emit_conformance(spec: NativeSpec, expect_fail_prefix=None, contracts_subset=None, spec_hash=DEFAULT_SPEC_HASH):
    contracts = contracts_subset if contracts_subset is not None else spec.contracts()
    generation = spec.generation()
    wire_case = generation.get("wire_case") or generation.get("wireCase") or "kebab-case"
    error_kinds_map = generation["error_kinds"]
    error_kinds = sorted(error_kinds_map.items())
    _eb = generation["error_body"]
    error_body = spec.ev.fields_dict(_eb)["type"] if isinstance(_eb, Con) else _eb
    quotas_by_contract = {}
    for con in spec.boundary().get("quotas", []):
        d = spec.ev.fields_dict(con)
        onx = d.get("onExceed")
        if onx is None and "on_exceed" in d:
            oe = d["on_exceed"]
            onx = kebab(enum_name(oe)) if isinstance(oe, Con) else oe
        limit = d.get("limit")
        if onx in (None, "refuse") and isinstance(limit, int):
            quotas_by_contract.setdefault(d["contract"], []).append(limit)
    quota_of = {cid: min(v) for cid, v in quotas_by_contract.items() if v}
    screen_route_of = {}
    for con in spec.boundary().get("screens", []):
        d = spec.ev.fields_dict(con)
        if d.get("view_model"):
            screen_route_of[d["view_model"]] = d.get("route")

    refusals = []
    plans = []
    route_skipped = []
    for c in contracts:
        if c["deployment"] != "shipped" or not c.get("bff_route"):
            continue
        route = parse_route_conf(c["bff_route"])
        if route is None:
            route_skipped.append((c["id"], "route", f"bffRoute {c['bff_route']!r} cannot be parsed"))
            continue
        cid = c["id"]
        inputs = [{
            "name": f["name"],
            "wire": f.get("wire") or apply_case(f["name"], wire_case),
            "type": f["type"],
            "optional": bool(f.get("optional")),
        } for f in c["request_fields"]]
        outputs = [{
            "name": f["name"],
            "wire": f.get("wire") or apply_case(f["name"], wire_case),
            "type": f["type"],
            "optional": bool(f.get("optional")),
        } for f in c["response_fields"]]
        shape_kind = route["shape"]["kind"]
        if route["method"] == "GET" and any(o["type"] == SOCKET_TYPE for o in outputs):
            shape_kind = "socket"
        path_bound = set(route_param_names(route["path"]))
        input_names = {i["name"] for i in inputs}
        if shape_kind in ("records", "mutation", "socket"):
            tenant_input = None
        else:
            tenant_input = next((i["wire"] for i in inputs if i["type"] == TENANT_TYPE), None)
        example = _example_object(c.get("conformance_example"), cid, "conformanceExample", refusals)
        probe_values = _example_object(c.get("conformance_probe"), cid, "conformanceProbe", refusals)
        for prop, values in (("conformanceExample", example), ("conformanceProbe", probe_values)):
            if values:
                for k in values:
                    if k not in input_names:
                        refusals.append(("conformance.example-invalid",
                                         f'The {prop} of contract "{cid}" gives "{k}", which is not one of its inputs.'))
        setup = _setup_steps(c.get("conformance_setup"), cid, input_names, wire_case, refusals)
        # Errors: declared kinds de-duplicated in order; step-up by name.
        error_names = list(c.get("error_names") or c.get("errors") or [])
        declared_kinds = list(c.get("error_kinds") or [])
        if not declared_kinds:
            declared_kinds = list(error_names)
            refusals.append(("CONF-ERRKIND",
                             f'Contract "{cid}": no per-error kind in the native facts; error names used as kinds.'))
        errors = []
        for kind in declared_kinds:
            if kind not in error_kinds_map:
                refusals.append(("conformance.error-kind-unknown",
                                 f'Contract "{cid}" declares an error of kind "{kind}", which system.generation.errorKinds does not list.'))
            if kind not in errors:
                errors.append(kind)
        step_up_error = (apply_case("step-up-required", wire_case)
                         if "step-up-required" in error_names else None)

        def request(values):
            given = {k: plain_value_text(v) for k, v in (values or {}).items()}
            query = []
            body = None
            if shape_kind == "view":
                sroute = screen_route_of.get(cid)
                if sroute and sroute.startswith("*"):
                    address = "/" + percent_encode(given.get(sroute.lstrip("*"), PLACEHOLDER))
                    screen_params = [sroute.lstrip("*")]
                elif sroute:
                    address = fill_path(sroute, given)
                    screen_params = route_param_names(sroute)
                else:
                    address = "/"
                    screen_params = []
                query.append(("path", address))
                for i in inputs:
                    if i["name"] in screen_params:
                        continue
                    if values is not None and i["name"] in values:
                        query.append((i["wire"], given[i["name"]]))
                path_text = fill_path(route["path"], given)
            elif shape_kind == "socket":
                path_text = fill_path(route["path"], given)
            elif shape_kind == "json" and route["method"] == "GET":
                for i in inputs:
                    if i["name"] in path_bound:
                        continue
                    if values is not None and i["name"] in values:
                        query.append((i["wire"], given[i["name"]]))
                path_text = fill_path(route["path"], given)
            elif shape_kind == "json":
                if values is not None:
                    members = {}
                    for i in inputs:
                        if i["name"] in path_bound:
                            continue
                        if i["name"] in values:
                            members[i["wire"]] = wire_value(spec, i["type"], values[i["name"]], wire_case)
                    body = json_compact(members)
                path_text = fill_path(route["path"], given)
            elif shape_kind == "mutation":
                mut = next((i for i in inputs if i["type"] == "mutation"), None)
                if mut is not None and values is not None and mut["name"] in values:
                    body = json_compact(wire_value(spec, mut["type"], values[mut["name"]], wire_case))
                path_text = fill_path(route["path"], given)
            elif shape_kind == "records":
                op, obj = route["shape"]["op"], route["shape"]["object"]
                vals = values or {}
                members = {"op": op, "object": obj}
                id_input = next((i for i in inputs
                                 if i["type"] == "record-id" and i["name"] != "expected-version"), None)
                if id_input is not None and id_input["name"] in vals:
                    members["id"] = vals[id_input["name"]]
                if op != "delete":
                    fields = {}
                    for i in inputs:
                        if id_input is not None and i["name"] == id_input["name"]:
                            continue
                        if i["name"] == "expected-version":
                            continue
                        if i["name"] in vals:
                            fields[i["wire"]] = wire_value(spec, i["type"], vals[i["name"]], wire_case)
                    members["fields"] = fields
                if "expected-version" in vals:
                    members["expected_version"] = vals["expected-version"]
                body = json_compact(members)
                path_text = fill_path(route["path"], given)
            else:
                path_text = fill_path(route["path"], given)
            return {"path": path_text, "query": query, "body": body}

        probe = request(probe_values if probe_values is not None else example)
        if example is not None:
            success = request(example)
        elif shape_kind == "socket" or all(i["optional"] or i["type"] == TENANT_TYPE for i in inputs):
            success = request(None)
        else:
            success = None
        # Reply members.
        if shape_kind == "socket":
            reply_kind, reply_fields = "socket", []
        elif shape_kind == "view" and len(outputs) == 1 and outputs[0]["type"] == "view-data":
            reply_kind = "members"
            reply_fields = list(VIEW_PROJECTION)
        elif shape_kind == "records":
            reply_kind = "records"
            reply_fields = []
            for o in outputs:
                if o["type"] == "record-id":
                    frm = ("Id", None)
                elif o["name"] == "version":
                    frm = ("Version", None)
                else:
                    frm = ("Field", o["wire"])
                reply_fields.append((frm, o["type"], o["optional"]))
        else:
            reply_kind = "members"
            reply_fields = [(o["wire"], o["type"], o["optional"]) for o in outputs]
        expect_fail = None
        if expect_fail_prefix and cid.startswith(expect_fail_prefix):
            expect_fail = cid[len(expect_fail_prefix):]
        plans.append({
            "contract": c, "id": cid, "route": route, "shape_kind": shape_kind,
            "scheme": (c["auth"].get("scheme") or "anonymous"),
            "tenant_input": tenant_input, "probe": probe, "success": success,
            "setup": setup, "reply_kind": reply_kind, "reply_fields": reply_fields,
            "errors": errors, "step_up_error": step_up_error,
            "quota_limit": quota_of.get(cid), "expect_fail": expect_fail,
        })

    # SKIPPED, mirroring specc skips() in plan order.
    skipped = list(route_skipped)
    for p in plans:
        cid, scheme = p["id"], p["scheme"]
        session = scheme == "session"
        if not session and scheme != "anonymous":
            skipped.append((cid, "success",
                            f"the scheme {scheme} needs a credential the suite does not hold"))
            if p["contract"]["auth"].get("requires") or p["contract"]["auth"].get("roles"):
                skipped.append((cid, "capability",
                                f"the scheme {scheme} has no session whose holdings the suite can vary"))
        elif p["success"] is None:
            skipped.append((cid, "success",
                            "it has required inputs and no conformanceExample"))
        limit = p["quota_limit"]
        if limit is not None:
            if limit > QUOTA_CALLS:
                skipped.append((cid, "quota",
                                f"its limit {limit} is above the {QUOTA_CALLS} calls the suite makes"))
            elif p["success"] is None or (not session and scheme != "anonymous"):
                skipped.append((cid, "quota", "it has no call that succeeds to repeat"))
        if p["reply_kind"] == "socket":
            skipped.append((cid, "reply",
                            "a socket answers an upgrade, whose events the suite does not read"))

    # TYPES closure over reply types + error body, BTreeMap order by id.
    roots = []
    for p in plans:
        if p["reply_kind"] == "members":
            for _w, t, _o in p["reply_fields"]:
                _declared_names(t, roots)
        elif p["reply_kind"] == "records":
            for _frm, t, _o in p["reply_fields"]:
                _declared_names(t, roots)
    if error_body:
        roots.append(error_body)
    decls = {}
    seen = set()
    queue = list(roots)
    while queue:
        tname = queue.pop(0)
        if tname in seen:
            continue
        seen.add(tname)
        pascal = pascal_id(tname)
        if pascal not in spec.type_fields:
            refusals.append(("conformance.type-unknown",
                             f'The type "{tname}" is used by a contract and not declared.'))
            continue
        sub = []
        decls[tname] = decl_expr(spec, pascal, sub, wire_case)
        for s in sub:
            if s not in seen and s not in queue:
                queue.append(s)
    type_entries = [f"TypeDecl {{ id: {rs_str(tid)}, decl: {decls[tid]} }}" for tid in sorted(decls)]

    roles_entries = []
    for con in spec.boundary()["roles"]:
        d = spec.ev.fields_dict(con)
        caps = ", ".join(rs_str(x) for x in d["capabilities"])
        roles_entries.append(f"({rs_str(d['id'])}, &[{caps}])")

    def rlist(items):
        return "&[" + ", ".join(rs_str(x) for x in items) + "]"

    def request_expr(r):
        query = ", ".join(f"({rs_str(k)}, {rs_str(v)})" for k, v in r["query"])
        body = f"Some({rs_str(r['body'])})" if r["body"] is not None else "None"
        return f"Request {{ path: {rs_str(r['path'])}, query: &[{query}], body: {body} }}"

    def setup_expr(steps):
        items = []
        for step in steps:
            if step[0] == "step":
                items.append(f"Setup::Step({rs_str(step[1])})")
            else:
                pairs = ", ".join(f"({rs_str(a)}, {rs_str(b)})" for a, b in step[2])
                items.append(f"Setup::Read {{ path: {rs_str(step[1])}, set: &[{pairs}] }}")
        return "&[" + ", ".join(items) + "]"

    system_name = spec.system_name() if hasattr(spec, "system_name") else "the system"
    source = spec.header_source() if hasattr(spec, "header_source") else "specifications/spec.jsonc"
    lines = [conformance_header(source)]
    lines.append(f"//! The contract conformance suite of {system_name}: one test per contract that is shipped and names a bffRoute, each of which drives the contract through the running BFF and backend (`crate::harness::conform`) and compares what comes back with its declaration.\n")
    lines.append("//!\n")
    lines.append("//! Generated by `specc conformance` (WG-5182); the checks are described in `crates/spec-compiler/src/conformance.rs`.\n\n")
    lines.append("use crate::harness::*;\n\n")
    lines.append("/// What the harness reads of the specification besides the contract it checks.\n")
    lines.append(f"pub const SPEC: Spec = Spec {{ roles: ROLES, types: TYPES, error_status: ERROR_STATUS, error_body: Some({rs_str(error_body)}), skipped: SKIPPED }};\n\n")
    lines.append("/// The capabilities each role of the specification confers.\n")
    lines.append("pub const ROLES: &[(&str, &[&str])] = &[" + ", ".join(roles_entries) + "];\n\n")
    lines.append("/// The HTTP status of each kind of error (`system.generation.errorKinds`).\n")
    lines.append("pub const ERROR_STATUS: &[(&str, u16)] = &[" + ", ".join(f"({rs_str(k)}, {v})" for k, v in error_kinds) + "];\n\n")
    lines.append("/// The declared types the replies reach, with their wire names.\n")
    lines.append("pub const TYPES: &[TypeDecl] = &[" + ", ".join(type_entries) + "];\n\n")
    lines.append("/// Every contract with a test here.\n")
    lines.append("pub const COVERED: &[&str] = " + rlist([p["id"] for p in plans]) + ";\n\n")
    lines.append("/// The checks that are not made: (contract, check, reason).\n")
    lines.append("pub const SKIPPED: &[(&str, &str, &str)] = &[" + ", ".join(
        f"({rs_str(a)}, {rs_str(b)}, {rs_str(c)})" for a, b, c in skipped) + "];\n\n")
    for p in plans:
        c = p["contract"]
        name = c["id"].replace("-", "_").upper()
        scheme = p["scheme"]
        scheme_expr = "Scheme::Anonymous" if scheme == "anonymous" else "Scheme::Session" if scheme == "session" else f"Scheme::Other({rs_str(scheme)})"
        shape_expr = {"json": "Shape::Json", "mutation": "Shape::Json",
                      "view": "Shape::View", "records": "Shape::Records",
                      "socket": "Shape::Socket"}[p["shape_kind"]]
        if p["reply_kind"] == "socket":
            reply = "Reply::Socket"
        elif p["reply_kind"] == "records":
            parts = []
            for (kind, wire), t, o in p["reply_fields"]:
                frm = "RecordFrom::Id" if kind == "Id" else "RecordFrom::Version" if kind == "Version" else f"RecordFrom::Field({rs_str(wire)})"
                parts.append(f"RecordOutput {{ from: {frm}, ty: {ty_expr(t, [])}, optional: {str(bool(o)).lower()} }}")
            reply = "Reply::Records(&[" + ", ".join(parts) + "])"
        else:
            reply = "Reply::Members(&[" + ", ".join(
                f"Field {{ wire: {rs_str(w)}, ty: {ty_expr(t, [])}, optional: {str(bool(o)).lower()} }}"
                for w, t, o in p["reply_fields"]) + "])"
        success_expr = f"Some({request_expr(p['success'])})" if p["success"] is not None else "None"
        limit = p["quota_limit"]
        quota_expr = (f"Some({limit})" if (limit is not None and limit <= QUOTA_CALLS
                                           and p["success"] is not None
                                           and scheme in ("session", "anonymous")) else "None")
        ref = c.get("ref") or "no ref"
        lines.append(f"/// Contract `{c['id']}` ({ref}): {c['bff_route']}.\n")
        lines.append(
            f"pub const {name}: Contract = Contract {{ id: {rs_str(c['id'])}, method: {rs_str(p['route']['method'])}, "
            f"shape: {shape_expr}, scheme: {scheme_expr}, requires: {rlist(c['auth'].get('requires', []))}, "
            f"roles: {rlist(c['auth'].get('roles', []))}, origin: {str(bool(c['auth'].get('origin'))).lower()}, "
            f"csrf: {str(bool(c['auth'].get('csrf'))).lower()}, step_up: {str(bool(c['auth'].get('stepUp'))).lower()}, "
            f"read_only: {str(bool(c.get('read_only'))).lower()}, tenant_input: {('Some(' + rs_str(p['tenant_input']) + ')') if p['tenant_input'] else 'None'}, "
            f"probe: {request_expr(p['probe'])}, success: {success_expr}, setup: {setup_expr(p['setup'])}, reply: {reply}, "
            f"errors: {rlist(p['errors'])}, step_up_error: {('Some(' + rs_str(p['step_up_error']) + ')') if p['step_up_error'] else 'None'}, "
            f"quota: {quota_expr} }};\n\n")
        lines.append("#[tokio::test]\n")
        if p["expect_fail"]:
            lines.append(f"#[should_panic(expected = {rs_str('[' + p['expect_fail'] + ']')})]\n")
        lines.append(f"async fn {c['id'].replace('-', '_')}() {{\n    conform(&SPEC, &{name}).await;\n}}\n\n")
    return ("crates/bff/tests/conformance/generated/contracts.rs", "".join(lines)), refusals


def parse_route_conf(text):
    """conformance::parse_route port (bare `records` = mutation body shape)."""
    if not text:
        return None
    words = text.split()
    if len(words) < 2:
        return None
    method, path, rest = words[0], words[1], words[2:]
    if method not in ("GET", "POST") or not path.startswith("/"):
        return None
    if not rest:
        shape = {"kind": "json"}
    elif rest == ["view"] and method == "GET":
        shape = {"kind": "view"}
    elif rest == ["records"] and method == "POST":
        shape = {"kind": "mutation"}  # generic records endpoint: body is the mutation input whole
    elif len(rest) == 3 and rest[0] == "records" and method == "POST":
        shape = {"kind": "records", "op": rest[1], "object": rest[2]}
    else:
        return None
    return {"method": method, "path": path, "shape": shape}


def route_params_names(path, name):
    params = [seg[1:] for seg in path.split("/") if seg.startswith(":") or seg.startswith("*")]
    return name in params


# --------------------------------------------------------------------------
# 5. Deploy (deploy.rs + budget.rs port; no profile facts natively).
# --------------------------------------------------------------------------

UNIT_CATEGORIES = {"computational", "storage", "infrastructure", "transport"}
CONNECTING_KINDS = {"calls", "invokes", "notifies", "reads", "writes", "publishes", "subscribes", "data-flow"}
PORT = 8080
DEFAULT_PROGRESS = 600

WITHIN_RE = re.compile(r"\bwithin (\d+(?:\.\d+)?) (milliseconds?|ms|seconds?|minutes?|hours?|days?)\b(?:[^.]*?\bat the (\d+(?:\.\d+)?)(?:st|nd|rd|th) percentile)?", re.I)
BOUND_RE = re.compile(r"\b(at least|at most|no more than|fewer than) (\d+(?:\.\d+)?)(?: (percent|milliseconds?|ms|seconds?|minutes?|hours?|days?))?\b", re.I)


def _seconds_per(unit):
    return {"ms": 0.001, "millisecond": 0.001, "milliseconds": 0.001, "second": 1.0, "seconds": 1.0,
            "minute": 60.0, "minutes": 60.0, "hour": 3600.0, "hours": 3600.0, "day": 86400.0, "days": 86400.0}.get(unit.lower())


def parse_budget(statement):
    m = WITHIN_RE.search(statement)
    if m:
        per = _seconds_per(m.group(2))
        quantile = float(m.group(3)) / 100.0 if m.group(3) else 1.0
        if per is not None and 0 < quantile <= 1:
            return ("latency", quantile, float(m.group(1)) * per)
    m = BOUND_RE.search(statement)
    if m:
        violation = {"at least": "<", "fewer than": ">="}.get(m.group(1).lower(), ">")
        num = float(m.group(2))
        unit = m.group(3)
        if unit and unit.lower() == "percent":
            return ("ratio", violation, num / 100.0)
        if unit:
            per = _seconds_per(unit)
            if per is not None:
                return ("duration", violation, num * per)
            return ("unparsed",)
        return ("count", violation, num)
    return ("unparsed",)


def _snake_text(text):
    out = []
    for ch in str(text):
        if ch.isalnum():
            out.append(ch.lower())
        elif out and out[-1] != "_":
            out.append("_")
    s = "".join(out).rstrip("_")[:48].rstrip("_")
    return s


def _num(value):
    text = f"{value:.6f}".rstrip("0").rstrip(".")
    return text or "0"


def deploy_plan(spec: NativeSpec):
    system = spec.system()
    units = []
    for con in spec.boundary()["components"]:
        d = spec.ev.fields_dict(con)
        category = enum_name(d["category"])
        category = kebab(category) if category else ""
        if category not in UNIT_CATEGORIES:
            continue
        zone = enum_name(d["trust_zone"])
        zone = kebab(zone) if zone else ""
        impl = spec.ev.fields_dict(d["implementation"]) if isinstance(d["implementation"], Con) else {}
        status = enum_name(impl.get("status"))
        status = kebab(status) if status else None
        units.append({
            "id": d["id"], "reference": unbox_str(d["ref"]), "zone": zone,
            "image": f"strata/{d['id']}:dev", "implemented": status != "not-implemented",
            "notes": impl.get("notes"), "target": d["id"], "port": PORT,
            "env": {}, "health": None, "volumes": [], "publish": [],
            "shares_network_with": None, "configured": False,
        })
    unit_ids = {u["id"] for u in units}
    component_ids = {spec.ev.fields_dict(c)["id"] for c in spec.boundary()["components"]}
    links = set()
    for con in spec.boundary()["relationships"]:
        d = spec.ev.fields_dict(con)
        kind = enum_name(d["kind"])
        kind = kebab(kind) if kind else ""
        if kind not in CONNECTING_KINDS:
            continue
        if d["from"] != d["to"] and d["from"] in unit_ids and d["to"] in unit_ids:
            links.add((d["from"], d["to"]))
    budgets = []
    for con in spec.requirement_claims():
        d = spec.ev.fields_dict(con)
        ev = d["evaluate"]
        if not (isinstance(ev, Con) and ev.ctor == "Budget"):
            continue
        budgets.append({
            "reference": d["ref"] or d["id"], "statement": d["statement"],
            "boundary": d["boundary"] or None, "detail": d["boundary_detail"],
            "budget": parse_budget(d["statement"]),
        })
    return {"system": system["id"], "units": units, "links": sorted(links), "budgets": budgets,
            "profiled": False, "progress": DEFAULT_PROGRESS}


def unbox_str(v):
    if isinstance(v, Con) and len(v.args) == 1:
        return v.args[0]
    return v


def _q(text):
    return json.dumps(str(text))


def _zone_network(zone):
    return f"zone-{zone}"


def _namespace(zone):
    return f"strata-{zone}"


def _runnable(plan):
    return [u for u in plan["units"] if u["implemented"]]


def _networks_of(plan, unit, runnable_ids):
    zone_of = {u["id"]: u["zone"] for u in plan["units"]}
    out = set()
    for frm, to in plan["links"]:
        if frm in runnable_ids and to in runnable_ids and unit["id"] in (frm, to):
            out.add(_zone_network(zone_of.get(to, "")))
    return sorted(out)


def _dependencies(plan, unit, runnable_ids):
    edges = [(f, t) for f, t in plan["links"] if f in runnable_ids and t in runnable_ids]
    edges.sort()
    kept = []
    for frm, to in edges:
        seen = set()
        stack = [to]
        cycle = False
        while stack:
            at = stack.pop()
            if at == frm:
                cycle = True
                break
            if at not in seen:
                seen.add(at)
                stack.extend(t for f, t in kept if f == at)
        if not cycle:
            kept.append((frm, to))
    return [t for f, t in kept if f == unit["id"]]


def deploy_compose(plan):
    out = [f"name: {_q(plan['system'])}\n"]
    units = _runnable(plan)
    runnable_ids = {u["id"] for u in units}
    unbuilt = [u["id"] for u in plan["units"] if not u["implemented"]]
    if unbuilt:
        out.append("# Not in this stack, because they are not implemented and have no image: " + ", ".join(unbuilt) + ".\n")
    out.append("services:\n")
    used = set()
    for unit in units:
        networks = _networks_of(plan, unit, runnable_ids)
        out.append(f"  {unit['id']}:\n")
        out.append(f"    image: {_q(unit['image'])}\n")
        out.append(f"    container_name: {_q(plan['system'] + '-' + unit['id'])}\n")
        out.append(f"    expose:\n      - \"{unit['port']}\"\n")
        waits = _dependencies(plan, unit, runnable_ids)
        if waits:
            out.append("    depends_on:\n")
            for dep in waits:
                out.append(f"      {dep}:\n        condition: service_started\n")
        out.append("    labels:\n")
        out.append(f"      strata.trust-zone: {_q(unit['zone'])}\n")
        if networks:
            out.append("    networks:\n")
            for n in networks:
                out.append(f"      - {n}\n")
        else:
            out.append("    network_mode: none\n")
        used.update(networks)
    if not used:
        out.append("networks: {}\n")
    else:
        out.append("networks:\n")
        for n in sorted(used):
            out.append(f"  {n}: {{}}\n")
    return "".join(out)


def deploy_namespaces(plan):
    zones = []
    for u in plan["units"]:
        if u["zone"] not in zones:
            zones.append(u["zone"])
    out = []
    if not zones:
        out.append("# no unit has a trust zone\n")
    for i, zone in enumerate(zones):
        if i > 0:
            out.append("---\n")
        out.append("apiVersion: v1\n")
        out.append("kind: Namespace\n")
        out.append("metadata:\n")
        out.append(f"  name: {_namespace(zone)}\n")
        out.append("  labels:\n")
        out.append(f"    strata.dev/trust-zone: {_q(zone)}\n")
    return "".join(out)


def deploy_unit_manifest(plan, unit):
    ns = _namespace(unit["zone"])
    out = []
    out.append("apiVersion: apps/v1\nkind: Deployment\nmetadata:\n")
    out.append(f"  name: {unit['id']}\n  namespace: {ns}\n")
    out.append("  labels:\n")
    out.append(f"    app.kubernetes.io/name: {unit['id']}\n")
    out.append(f"    strata.dev/trust-zone: {_q(unit['zone'])}\n")
    if unit["reference"]:
        out.append(f"    strata.dev/component-ref: {_q(unit['reference'])}\n")
    out.append(f"spec:\n  progressDeadlineSeconds: {plan['progress']}\n  replicas: 1\n  selector:\n    matchLabels:\n")
    out.append(f"      app.kubernetes.io/name: {unit['id']}\n")
    out.append("  template:\n    metadata:\n      labels:\n")
    out.append(f"        app.kubernetes.io/name: {unit['id']}\n")
    out.append("    spec:\n      containers:\n")
    out.append(f"        - name: {unit['id']}\n")
    out.append(f"          image: {_q(unit['image'])}\n")
    out.append(f"          ports:\n            - containerPort: {unit['port']}\n")
    out.append("---\n")
    out.append("apiVersion: v1\nkind: Service\nmetadata:\n")
    out.append(f"  name: {unit['id']}\n  namespace: {ns}\n")
    out.append("spec:\n  type: ClusterIP\n  selector:\n")
    out.append(f"    app.kubernetes.io/name: {unit['id']}\n")
    out.append(f"  ports:\n    - port: {unit['port']}\n      targetPort: {unit['port']}\n")
    out.append("---\n")
    out.append("apiVersion: networking.k8s.io/v1\nkind: NetworkPolicy\nmetadata:\n")
    out.append(f"  name: {unit['id']}-ingress\n  namespace: {ns}\n")
    out.append("spec:\n  podSelector:\n    matchLabels:\n")
    out.append(f"      app.kubernetes.io/name: {unit['id']}\n")
    out.append("  policyTypes:\n    - Ingress\n")
    zone_of = {u["id"]: u["zone"] for u in plan["units"]}
    sources = [f for f, t in plan["links"] if t == unit["id"]]
    if not sources:
        out.append("  ingress: []\n")
    else:
        out.append("  ingress:\n")
        for frm in sources:
            out.append("    - from:\n")
            out.append("        - namespaceSelector:\n")
            out.append("            matchLabels:\n")
            out.append(f"              kubernetes.io/metadata.name: {_namespace(zone_of.get(frm, ''))}\n")
            out.append("          podSelector:\n")
            out.append("            matchLabels:\n")
            out.append(f"              app.kubernetes.io/name: {frm}\n")
            out.append("      ports:\n")
            out.append("        - protocol: TCP\n")
            out.append(f"          port: {unit['port']}\n")
    return "".join(out)


def deploy_alerts(plan):
    if not plan["budgets"]:
        return "groups: []\n"
    out = ["groups:\n", "  - name: strata-budgets\n    rules:\n"]
    for req in plan["budgets"]:
        base = metric_base(req)
        expr, threshold = budget_expression(req)
        out.append(f"      # PLACEHOLDER metric {base}: derived from the boundary detail, not yet an instrument that exists.\n")
        if threshold is None:
            out.append("      # The statement's target was not read: this expression has no threshold and never fires.\n")
        out.append(f"      - alert: Budget_{_snake_text(req['reference']).upper()}\n")
        out.append(f"        expr: {_q(expr)}\n")
        out.append("        for: 5m\n")
        out.append("        labels:\n")
        out.append(f"          requirement: {_q(req['reference'])}\n")
        if req["boundary"]:
            out.append(f"          boundary: {_q(req['boundary'])}\n")
        out.append("          severity: warning\n")
        out.append("        annotations:\n")
        out.append(f"          summary: {_q(req['statement'])}\n")
        out.append("          metric_placeholder: \"true\"\n")
        out.append(f"          threshold: {_q(threshold if threshold is not None else 'unparsed')}\n")
    return "".join(out)


def metric_base(req):
    if req["boundary"] and req["detail"]:
        return f"strata_{_snake_text(req['boundary'])}_{_snake_text(req['detail'])}"
    if req["boundary"]:
        return f"strata_{_snake_text(req['boundary'])}_{_snake_text(req['reference'])}"
    return f"strata_{_snake_text(req['reference'])}"


def budget_expression(req):
    base = metric_base(req)
    b = req["budget"]
    if b[0] == "latency":
        _k, quantile, seconds = b
        return (f"histogram_quantile({_num(quantile)}, sum by (le) (rate({base}_duration_seconds_bucket[5m]))) > {_num(seconds)}",
                f"p{_num(quantile * 100)} latency above {_num(seconds)} s")
    if b[0] == "ratio":
        _k, violation, fraction = b
        return f"{base}_ratio {violation} {_num(fraction)}", f"ratio {violation} {_num(fraction)}"
    if b[0] == "duration":
        _k, violation, seconds = b
        return f"{base}_seconds {violation} {_num(seconds)}", f"seconds {violation} {_num(seconds)}"
    if b[0] == "count":
        _k, violation, value = b
        return f"{base} {violation} {_num(value)}", f"value {violation} {_num(value)}"
    return base, None


def emit_deploy(spec: NativeSpec, spec_hash=DEFAULT_SPEC_HASH):
    plan = deploy_plan(spec)
    header = "# @generated by specc from specifications/spec.jsonc. Do not edit; change the specification and regenerate.\n"  # deploy: no --spec-hash in regenerate.mjs
    files = {
        "deploy/compose.yaml": header + deploy_compose(plan),
        "deploy/kubernetes/namespaces.yaml": header + deploy_namespaces(plan),
        "deploy/monitoring/budget-alerts.yaml": header + deploy_alerts(plan),
    }
    for unit in plan["units"]:
        files[f"deploy/kubernetes/{unit['zone']}/{unit['id']}.yaml"] = header + deploy_unit_manifest(plan, unit)
    refusals = [("DEPLOY-PROFILE", "deploy.jsonc profile facts are not carried by the native fragments: "
                 "units.<id>.{port,health,env,volumes,publish,shareNetworkWith}, containerfile, context, "
                 "rollout.progressDeadlineSeconds. Emitted with specc defaults (port 8080, image "
                 "strata/<id>:dev, progressDeadlineSeconds 600, no build block).")]
    return files, refusals


# --------------------------------------------------------------------------
# 6. Design tokens (ui-tokens.mjs port over a catalogue-shaped input).
#    The native spec holds no ui-catalogue conversion (gap G-TOKENS), so
#    emit_tokens is exercised only on synthetic inputs in verification.
# --------------------------------------------------------------------------

REF_RE = re.compile(r"^\{([a-z0-9-]+)\}$")


def _parse_hex(value):
    m = re.match(r"^#([0-9a-f]{3}|[0-9a-f]{6})$", str(value), re.I)
    if not m:
        return None
    h = m.group(1)
    if len(h) == 3:
        h = "".join(c * 2 for c in h)
    return [int(h[i:i + 2], 16) for i in (0, 2, 4)]


def _luminance(rgb):
    def ch(v):
        c = v / 255.0
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (ch(v) for v in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def _ratio(a, b):
    la, lb = _luminance(a), _luminance(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


def expand_presets(catalogue):
    by_id = {}
    out = []
    for theme in catalogue["themes"]:
        full = theme
        if theme.get("from"):
            base = by_id.get(theme["from"])
            if base is None:
                raise Refuse("TOKENS-FROM", f"theme {theme['id']}: from names an unknown preset {theme['from']}")
            full = {**base, **theme,
                    "shared": {**base.get("shared", {}), **theme.get("shared", {})},
                    "light": {**base.get("light", {}), **theme.get("light", {})},
                    "dark": {**base.get("dark", {}), **theme.get("dark", {})},
                    "variants": theme.get("variants", base.get("variants"))}
        by_id[theme["id"]] = full
        out.append(full)
    return out


def _dimensions(theme):
    return [{"dim": dim, "base": (theme.get("defaults") or {}).get(dim), "names": list(names.keys())}
            for dim, names in (theme.get("variants") or {}).items()]


def _choices(theme):
    dims = _dimensions(theme)
    def walk(i, acc):
        if i == len(dims):
            yield dict(acc)
            return
        d = dims[i]
        for name in [None] + d["names"]:
            acc[d["dim"]] = name
            yield from walk(i + 1, acc)
    yield from walk(0, {})


def _effective(theme, scheme, choice):
    values = {**theme.get("shared", {}), **theme.get("light", {})}
    def layers(s):
        return [(theme["variants"][dim][name].get(s) or {}) for dim, name in choice.items() if name]
    for layer in layers("light"):
        values.update(layer)
    if scheme == "dark":
        values.update(theme.get("dark", {}))
        for layer in layers("dark"):
            values.update(layer)
    return values


def _follow(values, token_id, seen=None):
    seen = seen or set()
    v = values.get(token_id)
    while isinstance(v, str) and REF_RE.match(v):
        nxt = REF_RE.match(v).group(1)
        if nxt in seen:
            raise Refuse("TOKENS-REF", f"token {token_id}: reference cycle through {nxt}")
        seen.add(nxt)
        v = values.get(nxt)
    return v


def token_refusals(catalogue):
    lines = []
    for token in catalogue.get("tokens", []):
        if re.search(r"pill|capsule", str(token["id"]), re.I):
            lines.append(f"token {token['id']} makes a pill; the design system has none (D-DS-31)")
    for theme in expand_presets(catalogue):
        known = {t["id"] for t in catalogue["tokens"]}
        for section in ("shared", "light", "dark"):
            for tid in (theme.get(section) or {}):
                if tid not in known:
                    lines.append(f"{theme['id']}: {section} gives unknown token {tid}")
        for token in catalogue["tokens"]:
            if token.get("type") == "colour":
                for s in ("light", "dark"):
                    if token["id"] not in (theme.get(s) or {}) and token["id"] not in (theme.get("shared") or {}):
                        lines.append(f"{theme['id']}: colour token {token['id']} has no {s} value")
            elif token["id"] not in (theme.get("shared") or {}) and token["id"] not in (theme.get("light") or {}):
                lines.append(f"{theme['id']}: token {token['id']} has no value")
        accepted = {(a["pair"], a["scheme"]): a for a in theme.get("acceptedShortfalls", [])}
        used = set()
        worst = {}
        for scheme in ("light", "dark"):
            for choice in _choices(theme):
                values = _effective(theme, scheme, choice)
                named = ", ".join(f"{k}={v}" for k, v in choice.items() if v) or "default variant"
                for pair in catalogue.get("contrastPairs", []):
                    fg, backgrounds, minimum = pair["fg"], pair["on"], pair["min"]
                    for bg in backgrounds:
                        a = _parse_hex(_follow(values, fg))
                        b = _parse_hex(_follow(values, bg))
                        pname = f"{fg} on {bg}"
                        if not a or not b:
                            key = (pname, scheme)
                            if key not in worst:
                                worst[key] = f"preset {theme['id']}: {pname} ({scheme} scheme, {named}) [not a #rrggbb colour]"
                            continue
                        r = _ratio(a, b)
                        if r >= minimum:
                            continue
                        waiver = accepted.get((pname, scheme))
                        if waiver and r >= waiver["floor"]:
                            used.add((pname, scheme))
                            continue
                        key = (pname, scheme)
                        msg = f"preset {theme['id']}: {pname} ({scheme} scheme, {named}) is {r:.2f}:1, minimum {minimum}:1"
                        if key not in worst or r < worst[key][0]:
                            worst[key] = (r, msg)
        lines.extend(v[1] if isinstance(v, tuple) else v for v in worst.values())
        for key, waiver in accepted.items():
            if key not in used:
                lines.append(f"preset {theme['id']}: accepted shortfall {waiver['pair']} ({waiver['scheme']}) no longer needed; remove it")
    return lines


def render_theme(catalogue, theme):
    def decl(tid, value):
        m = REF_RE.match(value) if isinstance(value, str) else None
        return f"--{tid}: {f'var(--{m.group(1)})' if m else value};"
    def block(selector, entries, extra=()):
        lines = [decl(i, v) for i, v in entries] + list(extra)
        return f"  {selector} {{\n" + "\n".join(f"    {l}" for l in lines) + "\n  }\n"
    order = {t["id"]: i for i, t in enumerate(catalogue["tokens"])}
    def sorted_entries(obj):
        return sorted(obj.items(), key=lambda kv: order.get(kv[0], 1 << 30))
    is_default = catalogue.get("defaultTheme") == theme["id"]
    scope = f":root:where(:not([data-theme]), [data-theme='{theme['id']}'])" if is_default else f":root:where([data-theme='{theme['id']}'])"
    dims = _dimensions(theme)
    # scripts/ui-tokens.mjs header; the source is the catalogue path
    # fragment 16 states ($sat_tokens_source).
    source = catalogue.get("source", "specifications/ui-catalogue.jsonc")
    out = [f"/* @generated by scripts/ui-tokens.mjs from {source} (preset {theme['id']}). Do not edit; change the catalogue and run npm run generate. */\n",
           f"/* {theme.get('summary', '')} */\n",
           "@layer tokens {"]
    out.append(block(scope, sorted_entries({**theme.get("shared", {}), **theme.get("light", {})}), ["color-scheme: light;"]))
    for d in dims:
        for name in d["names"]:
            v = (theme["variants"][d["dim"]][name].get("light") or {})
            if v:
                out.append(block(f"{scope}[data-{d['dim']}='{name}']", sorted_entries(v)))
    dark_sel = scope + "[data-scheme='dark']"
    out.append("  /* Dark scheme. */\n" + block(dark_sel, sorted_entries(theme.get('dark', {})), ['color-scheme: dark;']))
    for d in dims:
        for name in d["names"]:
            v = (theme["variants"][d["dim"]][name].get("dark") or {})
            if v:
                out.append(block(f"{scope}[data-scheme='dark'][data-{d['dim']}='{name}']", sorted_entries(v)))
    out.append("  /* Before the kernel has spoken, follow the device. */")
    out.append("  @media (prefers-color-scheme: dark) {")
    fallback = [block(f"{scope}:not([data-scheme])", sorted_entries(theme.get("dark", {})), ["color-scheme: dark;"])]
    for d in dims:
        for name in d["names"]:
            v = (theme["variants"][d["dim"]][name].get("dark") or {})
            if v:
                fallback.append(block(f"{scope}:not([data-scheme])[data-{d['dim']}='{name}']", sorted_entries(v)))
    _fb = "\n".join(fallback).rstrip()
    out.append("  " + _fb.replace("\n", "\n  "))
    out.append("  }")
    reduced = [t for t in catalogue["tokens"] if "reduced" in t]
    if reduced:
        out.append("")
        out.append("  @media (prefers-reduced-motion: reduce) {")
        _rb = block(scope, [(t["id"], t["reduced"]) for t in reduced]).rstrip()
        out.append("  " + _rb.replace("\n", "\n  "))
        out.append("  }")
    out.append("}")
    text = "\n".join(out) + "\n"
    text = "\n".join(line.rstrip() for line in text.split("\n"))
    return re.sub(r"\n\n\n+", "\n\n", text)


def emit_tokens(catalogue, spec_hash=DEFAULT_SPEC_HASH):
    """{relpath: text} for a ui-catalogue-shaped dict, or Refuse listing refusals."""
    problems = token_refusals(catalogue)
    if problems:
        raise Refuse("TOKENS-REFUSED", "\n".join(problems))
    return {f"web/src/styles/generated/tokens-{t['id']}.css": render_theme(catalogue, t)
            for t in expand_presets(catalogue)}


# --------------------------------------------------------------------------
# 7. Scenarios renderer from a trace input (prototype; canned fixture).
# --------------------------------------------------------------------------

def rust_json(value):
    """Python value -> Rust serde_json json! literal text."""
    if value is None:
        return "json!(null)"
    if value is True:
        return "json!(true)"
    if value is False:
        return "json!(false)"
    if isinstance(value, (int, float)):
        return f"json!({value!r})"
    if isinstance(value, str):
        return f"json!({rs_str(value)})"
    if isinstance(value, list):
        return "json!([" + ", ".join(rust_json(v) for v in value) + "])"
    if isinstance(value, dict):
        return "json!({" + ", ".join(f"{rs_str(k)}: {rust_json(v)}" for k, v in value.items()) + "})"
    return "json!(null)"


def emit_scenarios_from_trace(trace, machine_paths, verifies=None, spec_hash=DEFAULT_SPEC_HASH):
    """Render one scenarios.rs from an Exegra-shaped trace dict.

    machine_paths: {behavior id: Rust type path, e.g.
    'crate::machines::lease::Lease'}. Expectations are the trace's own
    config snapshots (state/vars per machine after each step).
    """
    scenario_id = trace.get("scenarioId", "scenario")
    test_name = scenario_id.replace("-", "_")
    lines = ["// @generated by specc from specifications/spec.jsonc. Do not edit; change the specification and regenerate.\n",
             "//! Scenario tests replaying the trace's deliveries and checking each\n",
             "//! machine's state and variables against the trace snapshot afterwards.\n\n",
             "use serde_json::{json, Value};\n",
             "use strata_runtime::{Machine, Time};\n\n"]
    for beh in sorted(trace.get("initial", {}).get("machines", {})):
        path = machine_paths.get(beh)
        if path:
            lines.append(f"use {path};\n")
    lines.append("\nfn vars_json<M: Machine>(vars: &M::Vars) -> Value where M::Vars: serde::Serialize {\n"
                 "    serde_json::to_value(vars).unwrap()\n}\n\n")
    lines.append(f"#[test]\nfn {test_name}_replays_the_trace() {{\n")
    machines = trace.get("initial", {}).get("machines", {})
    for beh in sorted(machines):
        var = beh.replace("-", "_")
        pascal = pascal_id(beh)
        lines.append(f"    let mut {var}_state = {pascal}::initial(&M::Key::default());\n")
    # Simpler own shape: assert initial snapshots, then per step assert snapshot
    # after applying the step's delivery through the machine type's step via
    # serialized vars comparison. (Prototype: expectations embedded literally.)
    for i, step in enumerate(trace.get("steps", [])):
        config = step.get("config", {})
        when = step.get("delivery", {}).get("time", config.get("time", 0)) if isinstance(step.get("delivery"), dict) else config.get("time", 0)
        lines.append(f"    // step {i + 1} at t={when}\n")
        for beh, snap in sorted(config.get("machines", {}).items()):
            lines.append(f"    assert_eq!({beh.replace('-', '_')}_state.0.id(), {rs_str(snap.get('state', ''))});\n")
            lines.append(f"    assert_eq!(vars_json::<{pascal_id(beh)}>(&{beh.replace('-', '_')}_vars), {rust_json(snap.get('vars', {}))});\n")
    lines.append("}\n")
    return "".join(lines)


# --------------------------------------------------------------------------
# 8. Bundle assembly (bundle.rs build + bundle_ui.rs port, WG-6928).
#    Pure over a product-file-shaped dict: {'product': header,
#    'sections': {section: [items]}}. Typed entries take their naming
#    member from the item id (ledger unit -> unit, template -> template,
#    pool -> pool, token -> name) or lose the id (segments, ledger
#    limits, event kinds); interface sections are bound by g4_bundle_ui.
#    Refusals carry the specc rule codes (bundle.version-missing,
#    layer.header-invalid for a malformed version/platform range as the
#    layer checks refuse them, bundle.section-no-place,
#    bundle.id-collision, bundle.ui-unresolved/-unsupported,
#    ui.binding.*) as one BundleRefuse listing every diagnostic.
# --------------------------------------------------------------------------

from .bundle_ui import UI_SECTIONS, ui_section  # noqa: E402

BUNDLE_PLACES = {
    "objects": ("objects", "object"), "roles": ("roles", "role"),
    "capabilities": ("capabilities", "capability"), "policies": ("policies", "policy"),
    "queries": ("queries", "query"), "views": ("views", "view"),
    "workflows": ("workflows", "workflow"), "segments": ("segments", "segment"),
    "settings": ("settings", "setting"), "ledgerUnits": ("ledger-units", "ledger-unit"),
    "ledgerPools": ("ledger-pools", "ledger-pool"), "ledgerLimits": ("ledger-limits", "ledger-limit"),
    "mailTemplates": ("mail-templates", "template"), "noticeTemplates": ("notice-templates", "template"),
    "tokens": ("tokens", "token"), "triggers": ("triggers", "trigger"),
    "automations": ("automations", "workflow"), "operations": ("operations", "operation"),
    "holds": ("holds", "hold-rule"), "separations": ("separations", "separation"),
    "eventKinds": ("event-kinds", "event-kind"),
    "screens": ("ui", "ui-element"), "forms": ("ui", "ui-element"),
    "actions": ("ui", "ui-element"), "liveBindings": ("ui", "ui-element"),
    "errorMessages": ("ui", "ui-element"), "presentations": ("ui", "ui-element"),
}
BUNDLE_DOC_SECTIONS = {"claims", "scenarios", "uiScenarios", "evidence"}
BUNDLE_MAP_SECTIONS = {"objects", "roles", "role-permissions", "policies", "queries",
                       "views", "workflows", "segments", "ui"}
# layer_values::TYPED_SECTIONS id_field per section (None: the type has no
# naming member and the item's id is only the product's name for it).
TYPED_ID_FIELD = {
    "objects": "id", "policies": "id", "queries": "id", "views": "id",
    "workflows": "id", "segments": None, "settings": "id",
    "ledgerUnits": "unit", "ledgerPools": "pool", "ledgerLimits": None,
    "mailTemplates": "template", "noticeTemplates": "template",
    "tokens": "name", "triggers": "id", "automations": "id",
    "operations": "id", "holds": "id", "separations": "id",
    "eventKinds": None,
}
NO_PLACE_HINTS = {
    "records": 'Declare the record type as an object type in "objects" (a value of object-type-def).',
    "types": 'A tenant has no value types of its own: the types of a field are the kernel\'s field types, written in "objects".',
    "behaviors": 'A bundle holds the states of a field as values of workflow-def: declare them in "workflows"; declare a sequence of steps in "automations".',
    "events": 'The events of the platform are the platform\'s: a trigger names one of them in "triggers"; remove the event.',
    "contracts": 'A product operation is a composite operation: declare it in "operations" (a value of tenant-operation-def).',
}


class BundleRefuse(Refuse):
    """Every bundle diagnostic of one product: [(rule code, entity, message)]."""

    def __init__(self, diagnostics):
        self.diagnostics = list(diagnostics)
        code = self.diagnostics[0][0] if self.diagnostics else "bundle.refused"
        message = "\n".join(
            f"{c} {e}: {m}" if e else f"{c}: {m}" for c, e, m in self.diagnostics)
        super().__init__(code, message)


def _typed_entry(section, item_id, item):
    value = dict(item)
    field = TYPED_ID_FIELD.get(section, "id")
    if field == "id":
        pass
    elif field:
        value.pop("id", None)
        value[field] = item_id
    else:
        value.pop("id", None)
    return value


def emit_bundle(product):
    """Assemble <product>.bundle.json bytes from a product-file dict.

    product: {'product': {'id','name','version','platform':{'min','below'?}},
              'sections': {section: [items] or {id: item}}}
    Mirrors specc bundle.rs::build over the layer-checked file: typed
    entries renamed per typed_entry, roles fanned out to
    role-permissions, capabilities reduced to id/name/description, and
    the interface sections bound into `ui` by g4_bundle_ui (refusals
    included). Documentation sections are omitted, never copied.
    """
    header = product.get("product", {}) or {}
    pid = header.get("id") or ""
    pname = header.get("name") or pid
    version = header.get("version")
    if version is None:
        raise BundleRefuse([("bundle.version-missing", "",
                             f'The product header of "{pid}" has no "version". A bundle carries '
                             f'the version of its product (D-6583), so that installing it again '
                             f'changes nothing and an upgrade is offered only to a greater '
                             f'version; add "version": "1.0.0" (or the version of this release) '
                             f'to "product".')])
    if not re.fullmatch(r"\d+\.\d+\.\d+", str(version)):
        raise BundleRefuse([("layer.header-invalid", "",
                             f'"version" in the product header of "{pid}" is {version!r}: a '
                             f'version is three numbers joined by dots (MAJOR.MINOR.PATCH).')])
    platform = header.get("platform")
    if not isinstance(platform, dict) or "min" not in platform:
        raise BundleRefuse([("layer.header-invalid", "",
                             f'"product.platform" in the product header of "{pid}" must be an '
                             f'object {{"min": "<first release>", "below": "<first release it '
                             f'does not support>"}} with a "min".')])

    diagnostics = []
    entries = {}
    seen = {}

    def put(bundle_section, item_id, value):
        entries.setdefault(bundle_section, []).append((item_id, value))

    sections = product.get("sections", {}) or {}
    has_ui = False
    for section in sorted(sections):
        if section in BUNDLE_DOC_SECTIONS:
            continue
        if section not in BUNDLE_PLACES:
            allowed = ", ".join(sorted(
                ["roles", "capabilities"] + list(TYPED_ID_FIELD) + list(UI_SECTIONS)))
            hint = NO_PLACE_HINTS.get(
                section, "Remove it, or declare what it stands for in one of the sections that have a place.")
            diagnostics.append(("bundle.section-no-place", section,
                                f'"{section}" in the product file of "{pid}" has no place in a '
                                f'tenant bundle, which holds the sections {allowed} '
                                f'(bundle-sections, D-6580). {hint}'))
            continue
        bundle_section, space = BUNDLE_PLACES[section]
        interface = section in UI_SECTIONS
        has_ui = has_ui or interface
        items = sections[section]
        if isinstance(items, dict):
            items = list(items.values())
        elif not isinstance(items, list):
            items = []
        for item in items:
            if not isinstance(item, dict):
                continue
            item_id = item.get("id")
            if not isinstance(item_id, str):
                continue
            key = (space, item_id)
            if key in seen:
                diagnostics.append(("bundle.id-collision", item_id,
                                    f'"{item_id}" in "{section}" of the product "{pid}" and '
                                    f'"{item_id}" in "{seen[key]}" would be one {space} of the '
                                    f'bundle. Give one of them an id of its own, in the '
                                    f'namespace of the product.'))
                continue
            seen[key] = section
            if interface:
                continue  # written by bundle_ui once every section is read
            if section == "roles":
                label = item.get("name") if isinstance(item.get("name"), str) else item_id
                put("roles", item_id, {"id": item_id, "label": label})
                perms = [{"Capability": c} for c in (item.get("capabilities") or [])
                         if isinstance(c, str)]
                if perms:
                    put("role-permissions", item_id, perms)
            elif section == "capabilities":
                nm = item.get("name")
                if not (isinstance(nm, str) and nm):
                    nm = item_id
                desc = item.get("description")
                put("capabilities", item_id,
                    {"id": item_id, "name": nm,
                     "description": desc if isinstance(desc, str) else ""})
            elif section in TYPED_ID_FIELD:
                put(bundle_section, item_id, _typed_entry(section, item_id, item))
            else:
                put(bundle_section, item_id, dict(item))
    if has_ui:
        for item_id, element in ui_section(pid, sections, diagnostics):
            put("ui", item_id, element)
    if diagnostics:
        raise BundleRefuse(diagnostics)

    final_content = {}
    for section in sorted(entries):
        ordered = sorted(entries[section], key=lambda kv: kv[0])
        if section in BUNDLE_MAP_SECTIONS:
            final_content[section] = {k: v for k, v in ordered}
        else:
            final_content[section] = [v for _k, v in ordered]
    bundle = {
        "content": final_content,
        "name": pname,
        "platform": {k: platform[k] for k in sorted(platform)},
        "product": pid,
        "version": version,
    }
    return json.dumps(bundle, sort_keys=True, indent=2, ensure_ascii=False) + "\n"
