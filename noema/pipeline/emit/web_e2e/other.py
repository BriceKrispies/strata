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

from .loader import NativeSpec
from .web import DEFAULT_SPEC_HASH, SPEC_HASH, conformance_header, js_str, parse_route, rs_header, specc_header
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


def _type_note(spec: NativeSpec, typename):
    """The parsed `type <id>; kind ...` note of a 01-types declaration, or
    None for a declaration the specification does not declare (the
    native-only prelude: Timestamp, DurationMs, Uuid, Json, Result)."""
    from ..type_decls.types_emitter import parse_note
    raw = spec.notes.get(typename, "")
    if not raw.startswith("type "):
        return None
    return parse_note(raw)


def _spec_type_text(node, shared=(), path=()):
    """A native type node as the specification writes it: option<>,
    list<>, set<>, map<> and shared<> spelled out (shared paths in the
    01 notes' vocabulary: top / option / list / set / map_key / map_value)."""
    inner = _spec_type_text_bare(node, shared, path)
    return f"shared<{inner}>" if tuple(path) in shared else inner


def _spec_type_text_bare(node, shared, path):
    if node[0] == "call":
        head, args = node[1], node[2]
        if head == "option":
            return f"option<{_spec_type_text(args[0], shared, path + ('option',))}>"
        if head == "array":
            return f"list<{_spec_type_text(args[0], shared, path + ('list',))}>"
        if head == "set":
            return f"set<{_spec_type_text(args[0], shared, path + ('set',))}>"
        if head == "map":
            return (f"map<{_spec_type_text(args[0], shared, path + ('map_key',))}, "
                    f"{_spec_type_text(args[1], shared, path + ('map_value',))}>")
    return ty_text(node)


def _spec_field(note, key, field_name, node):
    """`name?:type` of one declared field: an option(...) field is the
    specification's optional field unless the note's optfields say the
    option is the declared type itself (`required`: option<T> and not
    optional; `double`: option<T> and optional)."""
    name = (note.get("fields") or {}).get(key, field_name)
    shared = tuple((note.get("shared") or {}).get(key, ()))
    mode = (note.get("optfields") or {}).get(key)
    is_option = node[0] == "call" and node[1] == "option"
    if is_option and mode is None:
        optional, text = True, _spec_type_text(node[2][0], shared, ("option",))
    else:
        optional, text = mode == "double", _spec_type_text(node, shared)
    return f"{md_escape(name)}{'?' if optional else ''}:{md_escape(text)}"


def _type_shape(spec: NativeSpec, typename):
    """One-line shape of a declared type (specc catalogue.rs shape()),
    from its native declaration and its 01 note."""
    variants = spec.type_fields.get(typename)
    note = _type_note(spec, typename)
    if not variants or note is None:
        return "?"
    kind = note.get("kind")
    if kind in ("id", "scalar"):
        fields = next(iter(variants.values()))
        return f"{kind} {md_escape(_spec_type_text(fields[0][1]))}"
    if kind == "enum":
        values = note.get("values") or [kebab(v) for v in variants]
        return "|".join(md_escape(v) for v in values)
    if kind == "struct":
        fields = next(iter(variants.values()))
        return "{" + ", ".join(_spec_field(note, fn, fn, ft) for fn, ft in fields) + "}"
    return "|".join(_variant_text(note, ctor, fields) for ctor, fields in variants.items())


def _variant_text(note, ctor, fields):
    """One union variant (catalogue.rs variant()): `name`, `name(type)`
    for a newtype, or `name{fields}`; names and shapes from the 01 note."""
    shape, orig = (note.get("shapes") or {}).get(ctor, ("unit" if not fields else "struct", kebab(ctor)))
    name = md_escape(orig or kebab(ctor))
    if not fields:
        return name
    if shape == "newtype":
        shared = tuple((note.get("shared") or {}).get(f"{ctor}.{fields[0][0]}", ()))
        return f"{name}({md_escape(_spec_type_text(fields[0][1], shared))})"
    return name + "{" + ", ".join(_spec_field(note, f"{ctor}.{fn}", fn, ft) for fn, ft in fields) + "}"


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

    # The ids the specification declares (a `type <id>;` note in 01);
    # the native-only prelude types are not catalogue types.
    by_kebab = {}
    for tname in spec.type_fields:
        tnote = _type_note(spec, tname)
        if tnote is not None:
            by_kebab[tnote["id"]] = tname
    declared = set(by_kebab)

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
                text = _variant_text(_type_note(spec, pascal) or {}, ctor, fields)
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
              "u64": (0, 18446744073709551615), "i64": (-9223372036854775808, 9223372036854775807),
              "i32": (-2147483648, 2147483647), "int": (-9223372036854775808, 9223372036854775807)}
PLACEHOLDER = "conformance-probe"
QUOTA_CALLS = 100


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
    if t.startswith("list<") and t.endswith(">"):
        return f"Ty::List(&{ty_expr(t[5:-1], reached)})"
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
    if t.startswith("option<"):
        return "Ty::Any"
    reached.append(t)
    return f"Ty::Named({rs_str(t)})"


def decl_expr(spec: NativeSpec, typename, reached):
    variants = spec.type_fields.get(typename)
    if not variants:
        return "Decl::Alias(Ty::Any)"
    if len(variants) == 1:
        fields = next(iter(variants.values()))
        if len(fields) == 1:
            fty = ty_text(fields[0][1])
            return f"Decl::Alias({ty_expr(fty, reached)})"
        fl = ", ".join(
            f"Field {{ wire: {rs_str(fn)}, ty: {ty_expr(ty_text(ft), reached)}, optional: {str(ft[0] == 'call' and ft[1] == 'option').lower()} }}"
            for fn, ft in fields)
        return f"Decl::Struct(&[{fl}])"
    if all(not fs for fs in variants.values()):
        vals = ", ".join(rs_str(kebab(v)) for v in variants.keys())
        return f"Decl::Enum(&[{vals}])"
    parts = []
    for ctor, fields in variants.items():
        wire = rs_str(snake(ctor))
        if not fields:
            content = "Content::Unit"
        elif len(fields) == 1:
            content = f"Content::Newtype({ty_expr(ty_text(fields[0][1]), reached)})"
        else:
            fl = ", ".join(
                f"Field {{ wire: {rs_str(fn)}, ty: {ty_expr(ty_text(ft), reached)}, optional: {str(ft[0] == 'call' and ft[1] == 'option').lower()} }}"
                for fn, ft in fields)
            content = f"Content::Fields(&[{fl}])"
        parts.append(f"Variant {{ wire: {wire}, content: {content} }}")
    return f"Decl::Union(Tag::External, &[{', '.join(parts)}])"


def fill_path(path):
    out = []
    for seg in path.split("/"):
        if seg.startswith(":") or seg.startswith("*"):
            out.append(PLACEHOLDER)
        else:
            out.append(seg)
    return "/".join(out)


def emit_conformance(spec: NativeSpec, expect_fail_prefix=None, contracts_subset=None, spec_hash=DEFAULT_SPEC_HASH):
    contracts = contracts_subset if contracts_subset is not None else spec.contracts()
    generation = spec.generation()
    error_kinds = [(k, v) for k, v in generation["error_kinds"].items()]
    error_body = spec.ev.fields_dict(generation["error_body"])["type"]
    quotas_by_contract = {}
    for con in spec.boundary()["quotas"]:
        d = spec.ev.fields_dict(con)
        quotas_by_contract[d["contract"]] = d

    plans = []
    skipped = []
    reached = []
    for c in contracts:
        if c["deployment"] != "shipped" or not c["bff_route"]:
            continue
        route = parse_route_conf(c["bff_route"])
        if route is None:
            skipped.append((c["id"], "route", f"bffRoute {c['bff_route']!r} cannot be parsed"))
            continue
        shape_kind = route["shape"]["kind"]
        scheme = c["auth"].get("scheme") or ""
        expect_fail = None
        if expect_fail_prefix and c["id"].startswith(expect_fail_prefix):
            expect_fail = c["id"][len(expect_fail_prefix):]
        # reply members
        if shape_kind == "records":
            shape = "Shape::Records"
            reply_fields = []
            for f in c["response_fields"]:
                wire = f["rust_name"]
                frm = "RecordFrom::Id" if wire == "id" else "RecordFrom::Version" if wire == "version" else f"RecordFrom::Field({rs_str(wire)})"
                reply_fields.append(("records", frm, f["type"], f["optional"]))
            reply = "Reply::Records(&[" + ", ".join(
                f"RecordOutput {{ from: {frm}, ty: {ty_expr(t, reached)}, optional: {str(o).lower()} }}"
                for _k, frm, t, o in reply_fields) + "])"
        elif any(o["type"] == SOCKET_TYPE for o in c["response_fields"]):
            shape = "Shape::Socket"
            reply = "Reply::Socket"
        elif shape_kind == "view":
            shape = "Shape::View"
            reply = "Reply::Members(&[" + ", ".join(
                f"Field {{ wire: {rs_str(w)}, ty: {ty_expr(t, reached)}, optional: {str(o).lower()} }}"
                for w, t, o in VIEW_PROJECTION) + "])"
        else:
            shape = "Shape::Json"
            reply = "Reply::Members(&[" + ", ".join(
                f"Field {{ wire: {rs_str(f['rust_name'])}, ty: {ty_expr(f['type'], reached)}, optional: {str(f['optional']).lower()} }}"
                for f in c["response_fields"]) + "])"
        if route["method"] == "GET" and any(o["type"] == SOCKET_TYPE for o in c["response_fields"]):
            shape = "Shape::Socket"
        tenant_input = None
        for f in c["request_fields"]:
            if f["type"] == TENANT_TYPE:
                tenant_input = f["rust_name"]
                break
        # probe request: placeholders (no native example/probe vocabulary)
        probe_path = fill_path(route["path"])
        if route["method"] == "GET":
            query = ", ".join(f"({rs_str(f['rust_name'])}, {rs_str(PLACEHOLDER)})"
                              for f in c["request_fields"] if route_params_names(route["path"], f["rust_name"]) is False)
            probe = f"Request {{ path: {rs_str(probe_path)}, query: &[{query}], body: None }}"
        else:
            body = "{}"
            probe = f"Request {{ path: {rs_str(probe_path)}, query: &[], body: Some({rs_str(body)}) }}"
        quota = quotas_by_contract.get(c["id"])
        quota_expr = "None"
        if quota is not None:
            limit = quota["limit"]
            if limit is not None and limit <= QUOTA_CALLS:
                skipped.append((c["id"], "quota", f"quota limit {limit} is exhaustible but no success call exists (no native conformanceExample)"))
            elif limit is not None:
                skipped.append((c["id"], "quota", f"quota limit {limit} exceeds {QUOTA_CALLS} calls"))
        skipped.append((c["id"], "success", "no conformanceExample inputs in the native spec (vocabulary property not converted)"))
        plans.append({
            "contract": c, "route": route, "shape": shape, "scheme": scheme, "reply": reply,
            "tenant_input": tenant_input, "probe": probe, "expect_fail": expect_fail,
            "quota_expr": quota_expr,
        })

    # TYPES closure over reply types + error body.
    reached_types = []
    for t in reached:
        if t not in reached_types:
            reached_types.append(t)
    if error_body and error_body not in reached_types:
        reached_types.append(error_body)
    type_entries = []
    seen = set()
    queue = list(reached_types)
    while queue:
        tname_kebab = queue.pop(0)
        if tname_kebab in seen:
            continue
        seen.add(tname_kebab)
        pascal = pascal_id(tname_kebab)
        if pascal not in spec.type_fields:
            continue
        sub_reached = []
        expr = decl_expr(spec, pascal, sub_reached)
        for s in sub_reached:
            if s not in seen and s not in queue:
                queue.append(s)
        type_entries.append(f"TypeDecl {{ id: {rs_str(tname_kebab)}, decl: {expr} }}")
    type_entries.sort()

    roles_entries = []
    for con in spec.boundary()["roles"]:
        d = spec.ev.fields_dict(con)
        caps = ", ".join(rs_str(x) for x in d["capabilities"])
        roles_entries.append(f"({rs_str(d['id'])}, &[{caps}])")

    def rlist(items):
        return "&[" + ", ".join(rs_str(x) for x in items) + "]"

    lines = [conformance_header()]
    lines.append("//! The contract conformance suite: one test per shipped contract that\n")
    lines.append("//! names a bffRoute, driven through the running BFF and backend\n")
    lines.append("//! (`crate::harness::conform`) and compared with its declaration.\n\n")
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
    lines.append("pub const COVERED: &[&str] = " + rlist([p["contract"]["id"] for p in plans]) + ";\n\n")
    lines.append("/// The checks that are not made: (contract, check, reason).\n")
    lines.append("pub const SKIPPED: &[(&str, &str, &str)] = &[" + ", ".join(
        f"({rs_str(a)}, {rs_str(b)}, {rs_str(c)})" for a, b, c in skipped) + "];\n\n")
    refusals = []
    for p in plans:
        c = p["contract"]
        name = c["id"].replace("-", "_").upper()
        scheme = p["scheme"]
        scheme_expr = "Scheme::Anonymous" if scheme == "anonymous" else "Scheme::Session" if scheme == "session" else f"Scheme::Other({rs_str(scheme)})"
        route = p["route"]
        ref = c["ref"] or "no ref"
        lines.append(f"/// Contract `{c['id']}` ({ref}): {c['bff_route']}.\n")
        lines.append(
            f"pub const {name}: Contract = Contract {{ id: {rs_str(c['id'])}, method: {rs_str(route['method'])}, "
            f"shape: {p['shape']}, scheme: {scheme_expr}, requires: {rlist(c['auth'].get('requires', []))}, "
            f"roles: {rlist(c['auth'].get('roles', []))}, origin: {str(bool(c['auth'].get('origin'))).lower()}, "
            f"csrf: {str(bool(c['auth'].get('csrf'))).lower()}, step_up: {str(bool(c['auth'].get('stepUp'))).lower()}, "
            f"read_only: {str(bool(c.get('read_only'))).lower()}, tenant_input: {('Some(' + rs_str(p['tenant_input']) + ')') if p['tenant_input'] else 'None'}, "
            f"probe: {p['probe']}, success: None, setup: &[], reply: {p['reply']}, "
            f"errors: {rlist(c['errors'])}, step_up_error: {('Some(' + rs_str('step-up-required') + ')') if 'step-up-required' in c['errors'] else 'None'}, "
            f"quota: {p['quota_expr']} }};\n\n")
        lines.append("#[tokio::test]\n")
        if p["expect_fail"]:
            lines.append(f"#[should_panic(expected = {rs_str('[' + p['expect_fail'] + ']')})]\n")
        lines.append(f"async fn {c['id'].replace('-', '_')}() {{\n    conform(&SPEC, &{name}).await;\n}}\n\n")
    refusals.append(("CONF-EXAMPLE", "success/probe/setup come from vocabulary properties "
                    "(contracts[].conformanceExample/.conformanceProbe/.conformanceSetup) not carried by "
                    "the native fragments; probes use placeholders and success is SKIPPED per contract"))
    refusals.append(("CONF-ERRKIND", "Contract.errors kinds (contracts[].errors[].kind) not carried natively; "
                    "error names emitted instead"))
    refusals.append(("CONF-READONLY", "read_only (contracts[].readOnly) is carried in 06 notes after bffRoute and emitted; contracts stating it only as spec JSON elsewhere would be missed"))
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
        shape = {"kind": "json"}  # mutation: harness reads body as the one input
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
    plan = {"system": system["id"], "units": units, "links": sorted(links), "budgets": budgets,
            "containerfile": None, "context": "..", "profiled": False, "progress": DEFAULT_PROGRESS}
    refusals = apply_deploy_profile(plan, spec.deploy_profile())
    return plan, refusals


def apply_deploy_profile(plan, profile):
    """specc deploy.rs apply_profile over the native profile
    (20-deploy.nl). Returns the refusals specc reports as
    deploy.profile-shape / deploy.profile-unit-unknown diagnostics."""
    if profile is None:
        return []
    refusals = []
    plan["profiled"] = True
    plan["containerfile"] = profile["containerfile"]
    plan["context"] = profile["context"] if profile["context"] is not None else ".."
    if profile["rollout"] is not None:
        seconds = profile["rollout"]["progress_deadline_seconds"]
        if isinstance(seconds, int) and 0 < seconds < 2 ** 32:
            plan["progress"] = seconds
        else:
            refusals.append(("deploy.profile-shape",
                             "rollout.progressDeadlineSeconds must be a positive whole number of seconds"))
    ids = {u["id"] for u in plan["units"]}
    for entry in profile["units"]:
        uid = entry["unit"]
        unit = next((u for u in plan["units"] if u["id"] == uid), None)
        if unit is None:
            refusals.append(("deploy.profile-unit-unknown",
                             f"{uid}: the profile configures a unit that the specification does not deploy."))
            continue
        unit["configured"] = True
        if entry["target"] is not None:
            unit["target"] = entry["target"]
        if entry["port"] is not None:
            if 0 < entry["port"] < 65536:
                unit["port"] = entry["port"]
            else:
                refusals.append(("deploy.profile-shape", f"\"{uid}\": port is not a port number"))
        if entry["health"] is not None:
            unit["health"] = entry["health"]
        unit["env"].update(entry["env"])
        unit["volumes"] = list(entry["volumes"])
        unit["publish"] = list(entry["publish"])
        other = entry["share_network_with"]
        if other is not None:
            if other == uid or other not in ids:
                refusals.append(("deploy.profile-shape",
                                 f"\"{uid}\": shareNetworkWith \"{other}\" is not another deployed unit"))
            else:
                unit["shares_network_with"] = other
    return refusals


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
    return [u for u in plan["units"] if u["implemented"] and (not plan["profiled"] or u["configured"])]


def _networks_of(plan, unit, runnable_ids):
    zone_of = {u["id"]: u["zone"] for u in plan["units"]}
    out = set()
    for frm, to in plan["links"]:
        if frm in runnable_ids and to in runnable_ids and unit["id"] in (frm, to):
            out.add(_zone_network(zone_of.get(to, "")))
    return sorted(out)


def _dependencies(plan, unit, runnable_ids):
    edges = [(f, t) for f, t in plan["links"] if f in runnable_ids and t in runnable_ids]
    for u in plan["units"]:
        owner = u["shares_network_with"]
        if owner is not None and u["id"] in runnable_ids and owner in runnable_ids:
            edges.append((u["id"], owner))
    edges = sorted(set(edges))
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
    unstarted = [u["id"] for u in plan["units"] if u["implemented"] and u["id"] not in runnable_ids]
    if unstarted:
        out.append("# Not in this stack, because the deployment profile does not say how to start them: "
                   + ", ".join(unstarted) + ".\n")
    out.append("services:\n")
    used = set()
    volumes = set()
    for unit in units:
        networks = _networks_of(plan, unit, runnable_ids)
        publish = [p for u in plan["units"]
                   if u["id"] == unit["id"] or u["shares_network_with"] == unit["id"]
                   for p in u["publish"]]
        out.append(f"  {unit['id']}:\n")
        out.append(f"    image: {_q(unit['image'])}\n")
        out.append(f"    container_name: {_q(plan['system'] + '-' + unit['id'])}\n")
        if plan["containerfile"] is not None:
            out.append("    build:\n")
            out.append(f"      context: {_q(plan['context'])}\n")
            out.append(f"      dockerfile: {_q(plan['containerfile'])}\n")
            out.append(f"      target: {_q(unit['target'])}\n")
        if unit["shares_network_with"] is None:
            out.append(f"    expose:\n      - \"{unit['port']}\"\n")
        if publish:
            out.append("    ports:\n")
            for p in publish:
                out.append(f"      - {_q(p)}\n")
        if unit["env"]:
            out.append("    environment:\n")
            for k in sorted(unit["env"]):
                out.append(f"      {k}: {_q(unit['env'][k])}\n")
        if unit["volumes"]:
            out.append("    volumes:\n")
            for v in unit["volumes"]:
                out.append(f"      - {_q(v)}\n")
                source = v.split(":")[0]
                if source and not source.startswith(("/", ".", "~")):
                    volumes.add(source)
        if unit["health"] is not None:
            url = f"http://127.0.0.1:{unit['port']}{unit['health']}"
            out.append(f"    healthcheck:\n      test: [\"CMD\", \"wget\", \"-q\", \"-O\", \"/dev/null\", {_q(url)}]\n")
            out.append("      interval: 5s\n      timeout: 3s\n      retries: 24\n      start_period: 5s\n")
        waits = _dependencies(plan, unit, runnable_ids)
        if waits:
            out.append("    depends_on:\n")
            for dep in waits:
                healthy = any(u["id"] == dep and u["health"] is not None for u in plan["units"])
                condition = "service_healthy" if healthy else "service_started"
                out.append(f"      {dep}:\n        condition: {condition}\n")
        out.append("    labels:\n")
        out.append(f"      strata.trust-zone: {_q(unit['zone'])}\n")
        if unit["shares_network_with"] is not None:
            out.append(f"    network_mode: {_q('service:' + unit['shares_network_with'])}\n")
        elif networks:
            out.append("    networks:\n")
            for n in networks:
                out.append(f"      - {n}\n")
        elif not publish:
            out.append("    network_mode: none\n")
        used.update(networks)
    if not used:
        out.append("networks: {}\n")
    else:
        out.append("networks:\n")
        for n in sorted(used):
            out.append(f"  {n}: {{}}\n")
    if volumes:
        out.append("volumes:\n")
        for v in sorted(volumes):
            out.append(f"  {v}: {{}}\n")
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
    plan, refusals = deploy_plan(spec)
    header = "# @generated by specc from specifications/spec.jsonc. Do not edit; change the specification and regenerate.\n"  # deploy: no --spec-hash in regenerate.mjs
    files = {
        "deploy/compose.yaml": header + deploy_compose(plan),
        "deploy/kubernetes/namespaces.yaml": header + deploy_namespaces(plan),
        "deploy/monitoring/budget-alerts.yaml": header + deploy_alerts(plan),
    }
    for unit in plan["units"]:
        files[f"deploy/kubernetes/{unit['zone']}/{unit['id']}.yaml"] = header + deploy_unit_manifest(plan, unit)
    if spec.deploy_profile() is None:
        refusals = refusals + [("DEPLOY-PROFILE", "noema/spec/20-deploy.nl is absent: the units are emitted "
                                "with the defaults (port 8080, progressDeadlineSeconds 600, no build block).")]
    if refusals:
        # A refused profile writes nothing, as specc refuses the whole run.
        return {}, refusals
    return files, []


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
    out = [f"/* @generated by specc from specifications/spec.jsonc (preset {theme['id']}). Do not edit; change the specification and regenerate. */\n",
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
    out.append("\n".join(fallback).rstrip().replace("\n", "\n  "))
    out.append("  }")
    reduced = [t for t in catalogue["tokens"] if "reduced" in t]
    if reduced:
        out.append("  @media (prefers-reduced-motion: reduce) {")
        out.append(block(scope, [(t["id"], t["reduced"]) for t in reduced]).rstrip().replace("\n", "\n  "))
        out.append("  }")
    out.append("}")
    return re.sub(r"\n\n\n+", "\n\n", "\n".join(out) + "\n")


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
# 8. Bundle assembly (bundle.rs places + deterministic JSON).
#    Pure over a product-file-shaped dict; no native product inputs exist.
# --------------------------------------------------------------------------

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


def emit_bundle(product):
    """Assemble <product>.bundle.json bytes from a product-file dict.

    product: {'product': {'id','name','version','platform':{'min','below'?}},
              'sections': {section: [items] or {id: item}}}
    UI binding (bundle_ui) is out of prototype scope: interface sections
    are copied as ui elements keyed by id (documented divergence).
    """
    header = product.get("product", {})
    version = header.get("version")
    if not version:
        raise Refuse("bundle.version-missing", "the product header has no version")
    if not re.fullmatch(r"\d+\.\d+\.\d+", str(version)):
        raise Refuse("bundle.version-missing", f"version {version!r} is not MAJOR.MINOR.PATCH")
    platform = header.get("platform") or {}
    if "min" not in platform:
        raise Refuse("bundle.version-missing", "the product header has no platform.min")
    content = {}
    spaces = {}
    def put(section, space, ident, value):
        key = (space, ident)
        if key in spaces:
            raise Refuse("bundle.id-collision", f"{ident} would be two {space} entities")
        spaces[key] = section
        bucket = content.setdefault(section, {})
        if section in BUNDLE_MAP_SECTIONS:
            bucket[ident] = value
        else:
            bucket.setdefault("_list", []).append((ident, value))
    for section, items in sorted(product.get("sections", {}).items()):
        if section in BUNDLE_DOC_SECTIONS:
            continue
        if section not in BUNDLE_PLACES:
            raise Refuse("bundle.section-no-place", f"section {section} has no place in a bundle")
        bundle_section, space = BUNDLE_PLACES[section]
        if section == "roles":
            for item in items if isinstance(items, list) else items.values():
                rid = item["id"]
                put("roles", space, rid, {"id": rid, "label": item.get("name", rid)})
                perms = [{"Capability": c} for c in item.get("capabilities", [])]
                put("role-permissions", "role-permission", rid, perms)
            continue
        if isinstance(items, dict):
            entries = sorted(items.items())
        else:
            entries = sorted(((it.get("id"), it) for it in items), key=lambda kv: kv[0] or "")
        for ident, item in entries:
            if bundle_section in BUNDLE_MAP_SECTIONS:
                value = dict(item)
            else:
                value = dict(item)
            put(bundle_section, space, ident, value)
    final_content = {}
    for section in sorted(content):
        bucket = content[section]
        if section in BUNDLE_MAP_SECTIONS:
            final_content[section] = {k: bucket[k] for k in sorted(bucket)}
        else:
            final_content[section] = [v for _i, v in sorted(bucket.get("_list", []), key=lambda kv: kv[0] or "")]
    bundle = {
        "content": final_content,
        "name": header.get("name", header.get("id")),
        "platform": {k: platform[k] for k in sorted(platform)},
        "product": header.get("id"),
        "version": version,
    }
    return json.dumps(bundle, sort_keys=True, indent=2, ensure_ascii=False) + "\n"
