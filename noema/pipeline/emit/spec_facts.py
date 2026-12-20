"""Typed specification facts the emitters read (WG-7255).

Before WG-7255 the facts read here lived in the prose of `doc(...)` notes and the
emitters parsed them back with regexes. They are now typed values of their own
fragments; this module is the one place that reads them, and hands each emitter
the plain structure it consumed before:

- `26-types.nl` (`SpecType`): the facts of the declared types of `01-types.nl`;
- `20-spec-sections.nl` (`SpecRecord`, `SpecContract`, `SpecEvent`): records,
  contracts and events;
- `27-behaviors.nl` (`SpecBehavior...`): the machines of `05-machines.nl`;
- `24-function-source.nl` (`SpecFunction`): the specification functions.

Doc notes are documentation only: no emitter may read them
(`test_no_doc_note_parsing.py` refuses it).
"""

import copy
import json
from functools import lru_cache
from pathlib import Path

from .records_contracts_routes.native_spec import _Typed


def _member_key(m):
    return f"{m['variant']}.{m['field']}" if m.get("variant") is not None else m["field"]


def _type_note(j):
    """One SpecType value (as JSON) in the shape the type emitter's note parser gave."""
    note = {"id": j["id"], "kind": j["kind"]}
    if "declaredBy" in j:
        note["declared_by"] = j["declaredBy"]
    if "constraints" in j:
        c = j["constraints"]
        note["constraints"] = {k: c.get(k) for k in ("pattern", "minLength", "maxLength")}
    if "encoding" in j:
        note["encoding"] = dict(j["encoding"])
    if "wire" in j:
        note["wire"] = j["wire"]
    if "values" in j:
        note["values"] = list(j["values"])
    if "shapes" in j:
        note["shapes"] = {s["variant"]: (s["shape"], s["specName"]) for s in j["shapes"]}
    if "fields" in j:
        note["fields"] = {_member_key(f): f["name"] for f in j["fields"]}
    if "optfields" in j:
        note["optfields"] = {_member_key(f): f["form"] for f in j["optfields"]}
    if "shared" in j:
        note["shared"] = {_member_key(f): [tuple(p) for p in f["paths"]] for f in j["shared"]}
    if "name" in j:
        note["name"] = j["name"]
    if "description" in j:
        note["description"] = j["description"]
    return note


def type_facts_from_text(text):
    typed = _Typed([text])
    out = {}
    for _d, v in typed.values("SpecType"):
        j = typed.to_json(v)
        out[j["native"]] = _type_note(j)
    return out


@lru_cache(maxsize=None)
def _type_facts_cached(path, mtime):
    return type_facts_from_text(Path(path).read_text(encoding="utf-8"))


def type_facts(spec_dir):
    """{native type name: facts} for every declared type of 01-types.nl.

    facts: id, kind, and when stated declared_by, constraints {pattern,
    minLength, maxLength}, encoding {tag, tagField, variantCase}, wire, values,
    shapes {variant: (shape, spec name)}, fields {member: spec name}, optfields
    {member: required|double}, shared {member: [path tuple]}, name, description;
    a member is `field` or `Variant.field`."""
    path = Path(spec_dir) / "26-types.nl"
    return copy.deepcopy(_type_facts_cached(str(path), path.stat().st_mtime_ns))


# ---------------------------------------------------------------------------
# 20-spec-sections.nl: records, contracts, events (typed section values)
# ---------------------------------------------------------------------------
def _plain(typed, v):
    """A typed value as JSON (`_Typed.to_json`), with strata.types.Json values
    read back as the JSON values they state."""
    from .web_e2e.nlparse import Con
    if isinstance(v, Con):
        if v.typename == "Json":
            if v.ctor == "JNull":
                return None
            if v.ctor == "JNum":
                return json.loads(v.args[0])
            if v.ctor in ("JBool", "JStr"):
                return v.args[0]
            if v.ctor == "JList":
                return [_plain(typed, x) for x in v.args[0]]
            return {k: _plain(typed, x) for k, x in v.args[0].items()}
        fields = typed.type_fields.get(v.typename, {}).get(v.ctor)
        if not fields:
            return typed.to_json(v)
        out = {}
        for (fname, _ty), a in zip(fields, v.args):
            if a is None:
                continue
            out[_camel(fname)] = _plain(typed, a)
        return out
    if isinstance(v, list):
        return [_plain(typed, x) for x in v]
    return v


def _camel(snake_name):
    parts = snake_name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def section_from_text(text, typename):
    typed = _Typed([text], only=[typename])
    return [_plain(typed, v) for _d, v in typed.values(typename)]


@lru_cache(maxsize=None)
def _section_cached(path, mtime, typename):
    return section_from_text(Path(path).read_text(encoding="utf-8"), typename)


SECTION_FRAGMENT = {"SpecBehavior": "27-behaviors.nl", "SpecFunction": "24-function-source.nl"}


def section(spec_dir, typename, fragment=None):
    """The values of one typed section (`SpecRecord`, `SpecContract`,
    `SpecEvent`...) as JSON objects with the section's camelCase keys, in
    fragment order."""
    path = Path(spec_dir) / (fragment or SECTION_FRAGMENT.get(typename, "20-spec-sections.nl"))
    return copy.deepcopy(_section_cached(str(path), path.stat().st_mtime_ns, typename))


def snake(spec_id):
    return spec_id.replace("-", "_")


def contract_structured(j):
    """The per-contract facts the web/e2e loaders take beyond the contract's
    own keys (WG-6922 vocabulary): authfacts, optin/optout (the snake names
    of optional inputs/outputs), encodein (how each input is encoded),
    conform/conform_raw (conformance example, probe and setup: the parsed
    JSON and its text), contractx (readOnly) and errfacts."""
    auth = j["auth"]
    af = {"scheme": auth["scheme"]}
    for k in ("requires", "roles", "csrf", "origin", "tenantPolicies", "stepUp", "secret"):
        if k in auth:
            af[k] = list(auth[k]) if isinstance(auth[k], list) else auth[k]
    encodein = {}
    for i in j.get("inputs") or []:
        if i.get("encode"):
            encodein[snake(i["name"])] = dict(i["encode"])
    conform_raw = {}
    for key, field in (("example", "conformanceExample"), ("probe", "conformanceProbe"),
                       ("setup", "conformanceSetup")):
        if j.get(field) is not None:
            conform_raw[key] = j[field]
    conform = {}
    for k, v in conform_raw.items():
        try:
            conform[k] = json.loads(v)
        except ValueError:
            conform[k] = None
    return {
        "authfacts": af,
        "optin": [snake(i["name"]) for i in j.get("inputs") or [] if i.get("optional")],
        "optout": [snake(o["name"]) for o in j.get("outputs") or [] if o.get("optional")],
        "encodein": encodein,
        "conform": conform,
        "conform_raw": conform_raw,
        "contractx": {"readOnly": j["readOnly"]} if "readOnly" in j else {},
        "errfacts": [{"name": e["name"], "kind": e["kind"], "type": e.get("type"),
                      "status": None, "condition": e["condition"]} for e in j.get("errors") or []],
    }


def contract_auth(j):
    """The contract's auth facts the loaders read under `auth`: scheme,
    description, and when stated requires, roles, csrf and origin."""
    auth = j["auth"]
    out = {"scheme": auth["scheme"], "description": auth["description"]}
    for k in ("requires", "roles", "csrf", "origin"):
        if k in auth:
            out[k] = list(auth[k]) if isinstance(auth[k], list) else auth[k]
    return out


def contract_scalars(j):
    """The scalar keys of a contract under the loaders' names."""
    c = {"id": j["id"], "name": j["name"], "ref": j["ref"],
         "implemented_by": j.get("implementedBy"), "exposure": j["exposure"],
         "deployment": j.get("deployment"), "bff_route": j.get("bffRoute"),
         "idempotent": j["idempotent"], "realisation": j["realisation"],
         "tenant_scope": j.get("tenantScope"),
         "errors": [e["name"] for e in j.get("errors") or []],
         "auth": contract_auth(j)}
    if "readOnly" in j:
        c["read_only"] = j["readOnly"]
    if "timeoutMs" in j:
        c["timeout_ms"] = j["timeoutMs"]
    return c


def contracts_by_def(spec_dir):
    """{06 def name (contract_<snake id>): SpecContract JSON}."""
    return {"contract_" + snake(c["id"]): c for c in section(spec_dir, "SpecContract")}


def event_view(j):
    """One event as the web/e2e loaders read it, from its typed SpecEvent
    value: id, description, fields [{name, type, optional, optional_spec}],
    delivery, elapsed, domain, logging, optpayload (the snake names of the
    optional payload fields)."""
    fields = [{"name": p["name"], "type": p["type"], "optional": bool(p.get("optional"))}
              for p in j.get("payload") or []]
    optpayload = [snake(f["name"]) for f in fields if f["optional"]]
    for f in fields:
        f["optional_spec"] = f["optional"]
    return {"id": j["id"], "description": j.get("description") or "", "fields": fields,
            "delivery": j.get("delivery"), "elapsed": bool(j.get("elapsed")),
            "domain": bool(j.get("domain")), "logging": j.get("logging"),
            "optpayload": optpayload}


# ---------------------------------------------------------------------------
# 27-behaviors.nl: the machines (typed SpecBehavior values) and the facts
# specc derives from them (the rules of work/behaviors/convert_behaviors.py,
# which mirror specc load.rs / backend/machines.rs).
# ---------------------------------------------------------------------------
def pascal_id(spec_id):
    return "".join(p[:1].upper() + p[1:] for p in spec_id.split("-") if p)


def behavior_class(b, components):
    """specc's classification of a machine (load.rs:158-181, 247-256): model,
    impl-client, or impl-{target|shipped}-{stored|memory}."""
    if b.get("level") != "implementation":
        return "model"
    subject = components.get(b.get("subject")) or {}
    if subject.get("category") == "client":
        return "impl-client"
    r = b.get("realisation")
    if r == "target":
        target = True
    elif r == "shipped":
        target = False
    else:
        impl = subject.get("implementation") or {}
        target = isinstance(impl, dict) and impl.get("status") == "not-implemented"
    mem = "memory" if (b.get("storage") or {}).get("durability") == "memory" else "stored"
    return f"impl-{'target' if target else 'shipped'}-{mem}"


def effect_kind(e):
    """The kind of a transition effect as specc's load.rs effect() reads it
    (precedence set, timer, cancel, emit)."""
    for k in ("set", "timer", "cancel", "emit"):
        if k in e:
            return k
    return "other"


def _received_emitted(b, event_order):
    received, emitted = set(), set()
    for t in b.get("transitions") or []:
        received.add(t.get("on"))
        for e in t.get("effects") or []:
            k = effect_kind(e)
            if k == "emit":
                emitted.add(e.get("emit"))
            elif k == "timer":
                received.add(e.get("emit"))
    for s in b.get("states") or []:
        for ig in s.get("ignores") or []:
            received.add(ig)
    return ([e for e in event_order if e in received], [e for e in event_order if e in emitted])


@lru_cache(maxsize=None)
def _behavior_views_cached(spec_dir, mtime):
    typed12 = _Typed([(Path(spec_dir) / "12-boundarydata.nl").read_text(encoding="utf-8")],
                     only=["SpecComponent"])
    components = {}
    for _d, v in typed12.values("SpecComponent"):
        c = typed12.to_json(v)
        components[c["id"]] = c
    event_order = [e["id"] for e in section(spec_dir, "SpecEvent")]
    out = {}
    for b in section(spec_dir, "SpecBehavior"):
        cls = behavior_class(b, components)
        received, emitted = _received_emitted(b, event_order)
        unit = None
        if cls.startswith("impl-") and cls != "impl-client":
            unit = {"module_kind": "target_machines" if "target" in cls else "machines",
                    "module": snake(b["id"]), "storage": b.get("storage"),
                    "transaction": b.get("transaction"), "instances": b.get("instances")}
        out[b["id"]] = {
            "id": b["id"], "name": b.get("name"), "subject": b.get("subject"),
            "level": b.get("level"), "class": cls, "pascal": pascal_id(b["id"]),
            "initial": b.get("initial"),
            "states": [s["id"] for s in b.get("states") or []],
            "terminal": [s["id"] for s in b.get("states") or [] if s.get("terminal")],
            "ignores": {s["id"]: list(s["ignores"]) for s in b.get("states") or []
                        if s.get("ignores")},
            "variables": [{"name": v["name"], "type": v.get("type"), "repr": v.get("repr"),
                           "initial": v.get("initial"), "field": snake(v["name"])}
                          for v in b.get("variables") or []],
            "received": received, "emitted": emitted, "unit": unit,
            "transitions": [{"n": i, "id": t["id"], "from": t["from"], "on": t["on"],
                             "to": t["to"], "guard": t.get("guard"),
                             "otherwise": bool(t.get("otherwise")),
                             "fault_only": bool(t.get("faultOnly")),
                             "effects": list(t.get("effects") or [])}
                            for i, t in enumerate(b.get("transitions") or [], 1)],
            "section": b,
        }
    return out


def behavior_views(spec_dir):
    """{behavior id: view} in the order of the behaviors section. A view holds
    the section item (`section`) and what specc derives from it: class
    (`behavior_class`), unit (module_kind machines|target_machines, module,
    storage, transaction, instances; None unless a stored or memory
    implementation machine), received / emitted (the event ids, in
    events-section order), states / terminal / ignores, variables (with
    their Rust field) and numbered transitions."""
    path = Path(spec_dir) / "27-behaviors.nl"
    return copy.deepcopy(_behavior_views_cached(str(Path(spec_dir)), path.stat().st_mtime_ns))
