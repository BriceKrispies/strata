#!/usr/bin/env python3
"""Strata spec sections records, contracts and events -> typed Noema values
in their own fragment, ``20-spec-sections.nl`` (WG-7252).

Why: the generate area (``noema/pipeline/emit``, ``regenerate.py
generate``) read these three sections from the JSON dump because the
fragments carry them only as flattened doc notes (``02-records.nl``,
``06-contracts.nl``, ``04-events.nl``), and that note grammar cannot be
parsed back without loss: a description that contains ``; description:``
or `` | `` is indistinguishable from the next segment, and some facts
(the personal-data class of a record field, an error's HTTP status
default, a payload field's sensitivity...) are not in the notes at all.
WG-6895 gave the boundary-data sections the native form this module
uses: one typed ADT per item shape and one closed value per item,
``def $spec_<section>_<id> :: adt(strata.types.Spec<Item>, []).``
(``12-boundarydata.nl``). With these values in the fragments, the
generate area reads every fact from ``noema/spec`` (records_contracts_
routes/native_spec.py).

Shapes are inferred from the items (one census per section, as in
convert_intent.py): an object is a struct ADT named after its path
(``SpecRecordField``, ``SpecContractAuth``...), with its fields in
first-appearance order; a key absent from some items is ``option``; a
JSON string, integer or boolean is ``str``, ``int`` or ``bool``; a list is
``array``. Cross-references stay ``str`` (WG-6895 decision 2). Field
names are the snake_case of the JSON keys, and every key must come back
from its field name by camelCase, so the values read back exactly (the
module refuses a key that does not). Anything the census cannot type
(mixed kinds, floats, nulls, an empty list with no element evidence)
refuses the run rather than being approximated.

Run (from the repository root):
    python3 noema/pipeline/work/generate_sections/convert_sections.py [--dump PATH] [--check]

It writes ``20-spec-sections.nl`` (records, then contracts, then events),
a fragment of its own so that the readers of 02/03/04, which expect only
domain types there, are not disturbed; 12-boundarydata.nl holds the other
sections in the same form. Running it twice gives the same bytes.
``--check`` writes nothing and fails when the fragment differs from what
it would write. After WG-7255 the fragments are the authority and
this converter leaves the build path with the dump.
"""

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PIPELINE = HERE.parents[1]
SPEC_DIR = PIPELINE.parent / "spec"
DEFAULT_DUMP = PIPELINE / "reference" / "strata-spec-full.json"

# section key, root type, value-def prefix, target fragment, singular names
# of list-valued object fields (path -> name part).
FRAGMENT = "20-spec-sections.nl"
SECTIONS = [
    ("records", "SpecRecord", "spec_record_"),
    ("contracts", "SpecContract", "spec_contract_"),
    ("events", "SpecEvent", "spec_event_"),
]
SINGULAR = {"fields": "Field", "indexes": "Index", "guards": "Guard", "inputs": "Input",
            "outputs": "Output", "errors": "Error", "payload": "Payload"}


class Refuse(Exception):
    pass


def snake(key):
    s = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", key).replace("-", "_").lower()
    if not re.fullmatch(r"[a-z][a-z0-9_]*", s):
        raise Refuse(f"key {key!r} has no field name")
    return s


def camel(name):
    parts = name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def pascal_part(key):
    return SINGULAR.get(key) or "".join(p[:1].upper() + p[1:] for p in snake(key).split("_"))


def nl_str(s):
    out = []
    for ch in s:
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
        elif ord(ch) < 0x20:
            raise Refuse("string-control-char")
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


class Schema:
    """Inferred shapes: types[name] = [(field, key, ty)]; ty is
    ('str',) | ('int',) | ('bool',) | ('array', ty) | ('option', ty) | ('adt', name)."""

    def __init__(self):
        self.types = {}
        self.order = []

    def infer(self, values, name, where):
        kinds = {type(v).__name__ for v in values}
        if len(kinds) != 1:
            raise Refuse(f"{where}: mixed value kinds {sorted(kinds)}")
        kind = kinds.pop()
        if kind == "str":
            return ("str",)
        if kind == "bool":
            return ("bool",)
        if kind == "int":
            return ("int",)
        if kind == "list":
            items = [x for v in values for x in v]
            if not items:
                raise Refuse(f"{where}: every list is empty; no element type")
            return ("array", self.infer(items, name, where + "[]"))
        if kind == "dict":
            self.struct(values, name, where)
            return ("adt", name)
        raise Refuse(f"{where}: value kind {kind} is not typed by this converter")

    def struct(self, objs, name, where):
        if name in self.types:
            raise Refuse(f"{where}: type name {name} inferred twice")
        keys = []
        for o in objs:
            for k in o:
                if k not in keys:
                    keys.append(k)
        self.types[name] = None
        self.order.append(name)
        fields = []
        seen = set()
        for k in keys:
            f = snake(k)
            if camel(f) != k:
                raise Refuse(f"{where}.{k}: key does not come back from field name {f}")
            if f in seen:
                raise Refuse(f"{where}.{k}: duplicate field {f}")
            seen.add(f)
            present = [o[k] for o in objs if k in o]
            ty = self.infer(present, name + pascal_part(k), f"{where}.{k}")
            if len(present) != len(objs):
                ty = ("option", ty)
            fields.append((f, k, ty))
        self.types[name] = fields


def ty_text(ty):
    k = ty[0]
    if k in ("str", "int", "bool"):
        return k
    if k == "array":
        return f"array({ty_text(ty[1])})"
    if k == "option":
        return f"option({ty_text(ty[1])})"
    return f"adt(strata.types.{ty[1]}, [])"


def term(ty, v, schema):
    k = ty[0]
    if k == "str":
        return f"lit(str({nl_str(v)}))"
    if k == "int":
        return f"lit(int({int(v)}))"
    if k == "bool":
        return f"lit(bool({'true' if v else 'false'}))"
    if k == "option":
        inner = ty_text(ty[1])
        if v is None:
            return f"con(std.Option, [{inner}], 'None', [])"
        return f"con(std.Option, [{inner}], 'Some', [{term(ty[1], v, schema)}])"
    if k == "array":
        et = ty_text(ty[1])
        acc = f"prim(arrEmpty({et}), [])"
        for x in v:
            acc = f"prim(arrPush({et}), [{acc}, {term(ty[1], x, schema)}])"
        return acc
    name = ty[1]
    args = [term(fty, v.get(key), schema) for (_f, key, fty) in schema.types[name]]
    return f"con(strata.types.{name}, [], '{name}', [{', '.join(args)}])"


def block(section, root, prefix, items):
    schema = Schema()
    schema.struct(items, root, section)
    lines = []
    for name in schema.order:
        fields = ", ".join(f"{f}: {ty_text(ty)}" for f, _k, ty in schema.types[name])
        lines.append(f"type ${name} :: {name}({fields}).")
        lines.append(f"derive ${name} :: [eq, cmp].")
        what = (f"one item of the specification section {section}" if name == root
                else f"a nested object of the specification section {section}")
        lines.append(f'note ${name} :: doc({nl_str(f"{what}, as the section writes it (WG-7252); fields are the snake_case of its keys, a key absent from some items is an option.")}).')
    seen = set()
    for item in items:
        d = prefix + snake(item["id"])
        if d in seen:
            raise Refuse(f"{section}: duplicate value def {d}")
        seen.add(d)
        lines.append(f"def ${d} :: adt(strata.types.{root}, []).")
        lines.append(f"${d}() := {term(('adt', root), item, schema)}.")
    return "\n".join(lines) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dump", default=str(DEFAULT_DUMP))
    ap.add_argument("--spec-dir", default=str(SPEC_DIR))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    d = json.loads(Path(a.dump).read_text(encoding="utf-8"))
    status = 0
    new = "module strata.types.\n\n" + "\n".join(
        block(section, root, prefix, d[section]) for section, root, prefix in SECTIONS)
    path = Path(a.spec_dir) / FRAGMENT
    old = path.read_text(encoding="utf-8") if path.exists() else None
    if a.check:
        if new != old:
            print(f"{FRAGMENT}: differs from the dump's records/contracts/events", file=sys.stderr)
            status = 1
    elif new != old:
        path.write_text(new, encoding="utf-8", newline="\n")
        print(f"wrote {FRAGMENT} (" + ", ".join(f"{sec}: {len(d[sec])}" for sec, _r, _p in SECTIONS) + ")")
    else:
        print(f"{FRAGMENT}: unchanged")
    return status


if __name__ == "__main__":
    raise SystemExit(main())
