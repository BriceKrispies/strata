#!/usr/bin/env python3
"""The structured doc notes of ``01-types.nl`` -> typed values in ``26-types.nl`` (WG-7255).

Why: every declared type of ``01-types.nl`` carried, in one doc note, the facts the
emitters need beyond its native declaration: its specification id, kind,
constraints, union encoding, wire case, enum values, variant shapes and spec
names, original field names, optional-field forms, shared<> paths, display name
and description (grammar of ``pipeline/convert.py`` ``_type_note``). Those facts
lived only in the prose, and five emitters parsed them back with five different
regexes. This converter states them as one ``SpecType`` value per type, keyed by
the native declaration name (``native``), and the emitters read
``emit/spec_facts.py`` ``type_facts``.

Run (from the repository root):
    python3 noema/pipeline/work/authority/convert_type_facts.py [--from-dir DIR] [--check]

The input is the doc notes of ``01-types.nl`` at ``facts_common.BASE_REV`` (or of
``--from-dir``). Every item is read back through the same mapping the emitters use
and compared with the parsed note; a fact that does not come back refuses the run.
"""

import argparse
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import facts_common as fc  # noqa: E402

FRAGMENT = "26-types.nl"

_NOTE_MARKERS = [
    "; kind ", "; declared-by ", "; constraints ", "; encoding ", "; wire ", "; values ",
    "; shapes ", "; fields ", "; optfields ", "; shared ", "; name: ",
    "; description: ",
]


def parse_note(payload):
    """The note grammar as the type emitter read it before WG-7255 (types_emitter.parse_note)."""
    if not payload.startswith("type "):
        raise fc.Refuse(f"not a type note: {payload[:80]}")
    segs = {}
    pos = len("type ")
    cur = "type"
    for marker in _NOTE_MARKERS:
        idx = payload.find(marker, pos)
        if idx == -1:
            continue
        segs[cur] = payload[pos:idx]
        cur = marker[2:].rstrip(": ").strip()
        pos = idx + len(marker)
    segs[cur] = payload[pos:]
    note = {"id": segs["type"].strip()}
    if "kind" in segs:
        note["kind"] = segs["kind"].strip()
    if "declared-by" in segs:
        note["declared_by"] = segs["declared-by"].strip()
    if "constraints" in segs:
        cons = {"pattern": None, "minLength": None, "maxLength": None}
        for tok in segs["constraints"].split(" "):
            k, _, v = tok.partition("=")
            if k in cons:
                cons[k] = int(v) if k != "pattern" else v
        note["constraints"] = cons
    if "encoding" in segs:
        enc = {}
        for tok in segs["encoding"].split(" "):
            k, _, v = tok.partition("=")
            enc[k] = v
        note["encoding"] = enc
    if "wire" in segs:
        note["wire"] = segs["wire"].strip()
    if "values" in segs:
        note["values"] = segs["values"].split(",") if segs["values"] else []
    if "shapes" in segs:
        shapes = {}
        for entry in segs["shapes"].split(","):
            ident, _, rest = entry.partition("=")
            shape, _, orig = rest.partition(":")
            shapes[ident] = (shape, orig)
        note["shapes"] = shapes
    for seg_name in ("fields", "optfields"):
        if seg_name in segs:
            entries = {}
            for entry in segs[seg_name].split(","):
                k, _, v = entry.partition("=")
                entries[k] = v
            note[seg_name] = entries
    if "shared" in segs:
        shared = {}
        for entry in segs["shared"].split(","):
            k, _, v = entry.partition("=")
            shared[k] = [() if p == "top" else tuple(p.split(".")) for p in v.split("+")]
        note["shared"] = shared
    if "name" in segs:
        note["name"] = segs["name"]
    if "description" in segs:
        note["description"] = segs["description"]
    return note


def _member(key):
    variant, dot, field = key.partition(".")
    return {"variant": variant, "field": field} if dot else {"field": key}


def item_of(native, note):
    it = {"key": fc.snake_id(note["id"]), "native": native, "id": note["id"], "kind": note["kind"]}
    if "declared_by" in note:
        it["declaredBy"] = note["declared_by"]
    if "constraints" in note:
        it["constraints"] = {k: v for k, v in note["constraints"].items() if v is not None}
    if "encoding" in note:
        enc = note["encoding"]
        if set(enc) - {"tag", "tagField", "variantCase"}:
            raise fc.Refuse(f"{native}: encoding keys {sorted(enc)}")
        it["encoding"] = dict(enc)
    if "wire" in note:
        it["wire"] = note["wire"]
    if "values" in note:
        it["values"] = list(note["values"])
    if "shapes" in note:
        it["shapes"] = [{"variant": k, "shape": s, "specName": o} for k, (s, o) in note["shapes"].items()]
    if "fields" in note:
        it["fields"] = [dict(_member(k), name=v) for k, v in note["fields"].items()]
    if "optfields" in note:
        it["optfields"] = [dict(_member(k), form=v) for k, v in note["optfields"].items()]
    if "shared" in note:
        it["shared"] = [dict(_member(k), paths=[list(p) for p in v]) for k, v in note["shared"].items()]
    if "name" in note:
        it["name"] = note["name"]
    if "description" in note:
        it["description"] = note["description"]
    return it


DOCS = {
    "SpecType": "The specification facts of one declared type of 01-types.nl beyond its native declaration (WG-7255): native is the name of the declaration, id the specification id, kind one of id/scalar/enum/struct/union; declared_by names the generated module that declares the type instead of model-core's types.rs; constraints, encoding (union tag, tag field and variant case), wire (the case of field names), values (an enum's wire values), shapes (each union variant's shape and spec name), fields (original spec names of fields whose native name differs), optfields (fields whose optionality the native option does not state: required or double), shared (the shared<> paths of a field: [] is the field itself), name and description.",
    "SpecTypeConstraints": "The value constraints of an id or scalar type (WG-7255).",
    "SpecTypeEncoding": "The serde encoding of a union type: tag (external/internal), tagField, variantCase (WG-7255).",
    "SpecTypeShape": "One union variant of a type: its Rust identifier (variant), its shape (struct, newtype, unit, tuple) and its specification name, empty when it is the identifier's own (WG-7255).",
    "SpecTypeField": "The specification name of one field of a type (of a union variant when variant is set) (WG-7255).",
    "SpecTypeOptfield": "A field of a type whose optionality its native type does not state: form required (an option that is always present) or double (optional flag and option type both) (WG-7255).",
    "SpecTypeShared": "The shared<> (Arc) paths of one field of a type: each path names the type positions (option, list, set, map_key, map_value) from the field down to the shared one; [] is the field itself (WG-7255).",
}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--from-dir", help="read 01-types.nl from this directory instead of BASE_REV")
    ap.add_argument("--rev", default=fc.BASE_REV)
    ap.add_argument("--spec-dir", default=str(fc.SPEC_DIR))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    text = fc.read_fragment("01-types.nl", a.rev, a.from_dir)
    parsed = {n: parse_note(t) for n, t in fc.notes(text).items()}
    items = [item_of(n, note) for n, note in parsed.items()]
    body = fc.block(items, "SpecType", "spec_type_", DOCS,
                    lambda it: f"facts of type {it['id']} ({it['native']}) (typed value of SpecType).",
                    singular={"shapes": "Shape", "optfields": "Optfield", "shared": "Shared",
                              "fields": "Field"})
    new = "module strata.types.\n\n" + body
    # read back through the emitters' mapping: every parsed fact must return
    sys.path.insert(0, str(fc.PIPELINE))
    from emit import spec_facts
    back = spec_facts.type_facts_from_text(new)
    if back != parsed:
        bad = [n for n in parsed if back.get(n) != parsed[n]]
        raise fc.Refuse(f"facts do not read back for {bad[:5]}")
    return fc.write_or_check(a.spec_dir, FRAGMENT, new, a.check, "the 01-types.nl notes")


if __name__ == "__main__":
    raise SystemExit(main())
