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
