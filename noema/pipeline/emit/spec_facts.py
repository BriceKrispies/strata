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
@lru_cache(maxsize=None)
def _section_cached(path, mtime, typename):
    typed = _Typed([Path(path).read_text(encoding="utf-8")], only=[typename])
    return [typed.to_json(v) for _d, v in typed.values(typename)]


def section(spec_dir, typename, fragment="20-spec-sections.nl"):
    """The values of one typed section (`SpecRecord`, `SpecContract`,
    `SpecEvent`...) as JSON objects with the section's camelCase keys, in
    fragment order."""
    path = Path(spec_dir) / fragment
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
