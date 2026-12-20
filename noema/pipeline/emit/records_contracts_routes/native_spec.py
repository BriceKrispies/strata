"""The specification model the generate area reads, built from the native
spec fragments (``noema/spec/*.nl``) alone.

The records/contracts/routes and G5 emitters were written against the
JSON dump of the JSONC specification (``strata-spec-full.json``). This
module builds the same structure, section by section and in the dump's
key spelling, from the typed native values of the fragments, so the
emitters keep one shape of input while the fragments are the only source
of facts (WG-7252). Doc notes are not read (WG-7255). Nothing here reads
the dump or any generated file.

Sections (only the facts the generate area reads):

- typed values: ``12-boundarydata.nl`` (components, relationships,
  capabilities, quotas, plans, roles, retentions, retries, token scopes,
  delegations, grants, feature flags, validations, languages) and
  ``08-intent-types.nl`` ``$spec_system`` (system id, name, generation,
  telemetry);
- ``01-types.nl`` declarations with their facts in ``26-types.nl``
  (types); ``20-spec-sections.nl`` (records, contracts, events);
  ``27-behaviors.nl`` (behaviours); ``15-functions.nl`` signatures with
  ``24-function-source.nl`` naming the specification functions.
"""

import re
from pathlib import Path

from ..web_e2e.nlparse import Con, Evaluator, parse_file


def _camel(snake_name):
    parts = snake_name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def _kebab_ctor(ctor):
    return re.sub(r"(?<=[a-z0-9])([A-Z])", r"-\1", ctor).lower()


class _Typed:
    """Evaluates the typed data values of some fragments into plain JSON."""

    def __init__(self, texts, only=None):
        if only is not None:
            # Keep the value defs of the named types (and the type lines):
            # the rest of a large fragment is not data this model reads.
            texts = [_select(t, only) for t in texts]
        self.parsed = [parse_file(t) for t in texts]
        registry, type_fields = {}, {}
        for p in self.parsed:
            registry.update(p["bodies"])
            type_fields.update(p["types"])
        self.type_fields = type_fields
        self.ev = Evaluator(registry, type_fields)

    def values(self, typename):
        out = []
        for p in self.parsed:
            for d in p["defs"]:
                body = p["bodies"].get(d)
                if body is None:
                    continue
                v = self.ev.eval_def(d)
                if isinstance(v, Con) and v.typename == typename:
                    out.append((d, v))
        return out

    def to_json(self, v, keys=None):
        """A Con as the dump writes it: a record as an object with camelCase
        keys (absent options left out), a field-less constructor as its
        kebab-case name."""
        if isinstance(v, Con):
            fields = self.type_fields.get(v.typename, {}).get(v.ctor)
            if not fields:
                return _kebab_ctor(v.ctor)
            out = {}
            for (fname, _ty), a in zip(fields, v.args):
                if a is None:
                    continue
                key = (keys or {}).get(fname, _camel(fname))
                out[key] = self.to_json(a)
            return out
        if isinstance(v, list):
            return [self.to_json(x) for x in v]
        if isinstance(v, dict):
            return {k: self.to_json(x) for k, x in v.items()}
        return v


def _select(text, typenames):
    """The module line, every type line and the value defs (signature and
    body) of the given types, from one fragment's text."""
    keep = []
    wanted = tuple(f"adt(strata.types.{t}, [])." for t in typenames)
    take_body = None
    for line in text.splitlines():
        if line.startswith("module ") or line.startswith("type "):
            keep.append(line)
        elif line.startswith("def $") and line.endswith(wanted):
            keep.append(line)
            take_body = "$" + line[len("def $"):].split(" ", 1)[0] + "("
        elif take_body is not None and line.startswith(take_body):
            keep.append(line)
            take_body = None
    return "\n".join(keep) + "\n"


BOUNDARY_SECTIONS = [
    ("components", "SpecComponent"),
    ("relationships", "SpecRelationship"),
    ("capabilities", "SpecCapability"),
    ("quotas", "SpecQuota"),
    ("plans", "SpecPlan"),
    ("roles", "SpecRole"),
    ("retentions", "SpecRetention"),
    ("retries", "SpecRetry"),
    ("tokenScopes", "SpecTokenScope"),
    ("delegations", "SpecDelegation"),
    ("grants", "SpecGrant"),
    ("featureFlags", "SpecFeatureFlag"),
    ("validations", "SpecValidation"),
    ("languages", "SpecLanguage"),
]


def load(spec_dir):
    spec_dir = Path(spec_dir)
    read = lambda n: (spec_dir / n).read_text(encoding="utf-8")
    model = {}
    typed = _Typed([read("12-boundarydata.nl"), read("08-intent-types.nl")])
    for section, typename in BOUNDARY_SECTIONS:
        model[section] = [typed.to_json(v) for _d, v in typed.values(typename)]
    system = [v for _d, v in typed.values("SpecSystem")]
    model["system"] = typed.to_json(system[0]) if system else {}
    from ..spec_facts import type_facts
    tfacts = type_facts(spec_dir)
    model["types"] = _types(read("01-types.nl"), tfacts)
    # records, contracts and events: the typed section values of
    # 20-spec-sections.nl (pipeline/work/generate_sections/convert_sections.py).
    sections = _Typed([read("20-spec-sections.nl")])
    for section, typename in (("records", "SpecRecord"), ("contracts", "SpecContract"),
                              ("events", "SpecEvent")):
        model[section] = [sections.to_json(v) for _d, v in sections.values(typename)]
    from ..type_decls import types_emitter as te
    _o, decls01 = te.parse_native(read("01-types.nl"))
    from ..spec_facts import section
    spec_ids = [f["id"] for f in section(spec_dir, "SpecFunction", "24-function-source.nl")]
    model["functions"] = _functions(read("15-functions.nl"), _TypeText(decls01, tfacts), spec_ids)
    # behaviours: transitions (emit/timer effects) and ignored events from
    # the typed behaviors section (27-behaviors.nl).
    from ..g5.emitters5 import behaviours_05
    model["behaviors"] = [dict(id=bid, **b) for bid, b in behaviours_05(spec_dir).items()]
    return model


# ---------------------------------------------------------------------------
# types (01-types.nl: declarations; 26-types.nl: their typed facts)
# ---------------------------------------------------------------------------
class _TypeText:
    """Native type trees back to the specification's type text."""

    def __init__(self, decls01, facts01):
        from ..type_decls import types_emitter as te
        self.te = te
        self.ids = {n: (facts01.get(n) or {}).get("id") or te.kebab_id(n) for n in decls01}

    def __call__(self, t, shared=(), path=()):
        inner = self._text(t, shared, path)
        return f"shared<{inner}>" if tuple(path) in shared else inner

    def _text(self, t, shared, path):
        k = t[0]
        if k == "prim":
            return self.te.PRIM_SPEC[t[1]]
        if k == "array":
            return f"list<{self(t[1], shared, path + ('list',))}>"
        if k == "set":
            return f"set<{self(t[1], shared, path + ('set',))}>"
        if k == "option":
            return f"option<{self(t[1], shared, path + ('option',))}>"
        if k == "map":
            return (f"map<{self(t[1], shared, path + ('map_key',))}, "
                    f"{self(t[2], shared, path + ('map_value',))}>")
        nm = t[1]
        fixed = {"Timestamp": "timestamp", "DurationMs": "duration", "Uuid": "uuid", "Json": "json"}
        if nm in fixed:
            return fixed[nm]
        return self.ids.get(nm) or self.te.kebab_id(nm)


def _types(text, facts):
    from ..type_decls import types_emitter as te
    order, decls = te.parse_native(text)
    em = te.Emitter(decls, use_compat=False, type_facts=facts)
    text_of = _TypeText(decls, facts)
    ids = text_of.ids

    def field(owner, variant, f):
        note = facts.get(owner) or {}
        nk = f"{variant}.{f['name']}" if variant else f["name"]
        name = (note.get("fields") or {}).get(nk, f["name"])
        shared = tuple((note.get("shared") or {}).get(nk) or ())
        t = f["type"]
        opt = (note.get("optfields") or {}).get(nk)
        out = {"name": name}
        if t[0] == "option" and opt is None:
            out["type"] = text_of(t[1], shared, ("option",))
            out["optional"] = True
        elif t[0] == "option" and opt == "double":
            out["type"] = text_of(t, shared, ())
            out["optional"] = True
        else:
            out["type"] = text_of(t, shared, ())
        return out

    out = []
    for name in order:
        if name in te.PSEUDO:
            continue
        note = facts.get(name) or {}
        kind = note.get("kind") or {"newtype": "scalar"}.get(em.kind[name], em.kind[name])
        t = {"id": ids[name], "name": note.get("name", ids[name]), "kind": kind}
        if note.get("description") is not None:
            t["description"] = note["description"]
        if kind in ("id", "scalar"):
            t["repr"] = text_of(decls[name][0]["fields"][0]["type"])
        elif kind == "enum":
            t["values"] = note.get("values") or [te.variant_wire_preserve(v["name"]) for v in decls[name]]
        elif kind == "struct":
            t["fields"] = [field(name, None, f) for f in decls[name][0]["fields"]]
        else:
            variants = []
            for v in decls[name]:
                ident = te.pascal(v["name"]).replace("r#", "")
                shape, orig = (note.get("shapes") or {}).get(ident, ("", None))
                entry = {"name": orig or te.variant_wire_preserve(v["name"])}
                if shape in ("newtype", "tuple"):
                    entry[shape] = True
                if v["fields"]:
                    entry["fields"] = [field(name, ident, f) for f in v["fields"]]
                variants.append(entry)
            t["variants"] = variants
        out.append(t)
    return out


# ---------------------------------------------------------------------------
# functions (15-functions.nl: signatures and binders; 24-function-source.nl:
# which definitions are specification functions)
# ---------------------------------------------------------------------------
def _functions(text, text_of, spec_ids):
    """The signature facts of every specification function: its id (the
    SpecFunction values of 24-function-source.nl; its definition in
    15-functions.nl is named after it, snake_case), parameter names (the
    binders of its definition, without their numeric suffix) and types,
    return type and error union (`Result<T, E>` returns). Helper definitions
    that are not specification functions are left out. Order: 15's."""
    from ..type_decls import types_emitter as te
    by_def = {i.replace("-", "_"): i for i in spec_ids}
    sigs, heads, order = {}, {}, []
    for line in text.splitlines():
        if line.startswith("def $"):
            name, ty = line[len("def $"):].split(" :: ", 1)
            sigs[name] = ty.rstrip(".")
            order.append(name)
        elif line.startswith("$"):
            m = re.match(r"^\$([A-Za-z0-9_]+)\(([^)]*)\) := ", line)
            if m:
                heads[m.group(1)] = [b.strip() for b in m.group(2).split(",") if b.strip()]
    out = []
    for name in order:
        if name not in by_def:
            continue
        params, ret = _arrow(sigs[name])
        binders = heads.get(name, [])
        f = {"id": by_def[name], "params": []}
        for b, t in zip(binders, params):
            f["params"].append({"name": te.kebab_id(re.sub(r"\d+$", "", b)),
                                "type": text_of(_parse_ty(t))})
        rt = _parse_ty(ret)
        if rt[0] == "adt" and rt[1] == "Result":
            f["returns"] = text_of(rt[2][0])
            f["errors"] = text_of(rt[2][1])
        else:
            f["returns"] = text_of(rt)
        out.append(f)
    return out


def _parse_ty(s):
    """A native type text as a types_emitter tree, adt arguments included
    (types_emitter.parse_native_type reads only argument-free adts)."""
    from ..type_decls.types_emitter import split_top
    s = s.strip()
    m = re.match(r"^(array|set|option)\((.*)\)$", s, re.S)
    if m:
        return (m.group(1), _parse_ty(m.group(2)))
    m = re.match(r"^map\((.*)\)$", s, re.S)
    if m:
        k, v = split_top(m.group(1), ",")
        return ("map", _parse_ty(k), _parse_ty(v))
    m = re.match(r"^adt\(strata\.types\.([A-Za-z0-9_]+),\s*\[(.*)\]\)$", s, re.S)
    if m:
        return ("adt", m.group(1), tuple(_parse_ty(x) for x in split_top(m.group(2), ",") if x.strip()))
    return ("prim", s)


def _arrow(ty):
    """arrow(P1, [], arrow(P2, [], R)) -> ([P1, P2], R), as texts."""
    from ..type_decls.types_emitter import split_top
    params = []
    while ty.startswith("arrow(") and ty.endswith(")"):
        parts = split_top(ty[len("arrow("):-1], ",")
        params.append(parts[0].strip())
        ty = ",".join(parts[2:]).strip()
    return params, ty
