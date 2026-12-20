"""The specification model the web area reads (WG-7252): the dump-shaped
model of `records_contracts_routes.native_spec` plus the page sections the
web kernel generates from (`screens`, `forms`, `actions`, `liveBindings`,
`errorMessages`), read from the typed values of `12-boundarydata.nl` and
written in the key spelling of the JSONC specification, which is what
`web_kernel.rs` deserialises (`Ui`).

Additive: nothing here changes what another module reads.
"""

from pathlib import Path

from ..records_contracts_routes import native_spec as ns

UI_SECTIONS = [
    ("screens", "SpecScreen"),
    ("forms", "SpecForm"),
    ("actions", "SpecAction"),
    ("liveBindings", "SpecLiveBinding"),
    ("errorMessages", "SpecErrorMessage"),
]


def _jsonc_shape(v):
    """The native encoding of two JSONC spellings, put back: a form field's
    `derive` (the native field is `derive_from`, the JSON key `derive`) and a
    live binding's `when.any` entry that is an expression text (the native
    union `Text(expr)`), which the JSONC writes as the string itself."""
    if isinstance(v, list):
        return [_jsonc_shape(x) for x in v]
    if isinstance(v, dict):
        out = {}
        for k, x in v.items():
            if k == "deriveFrom":
                k = "derive"
            if k == "any" and isinstance(x, list):
                x = [e["expr"] if isinstance(e, dict) and list(e) == ["expr"] else e for e in x]
            out[k] = _jsonc_shape(x)
        return out
    return v


def load_ui(spec_dir):
    typed = ns._Typed([(Path(spec_dir) / "12-boundarydata.nl").read_text(encoding="utf-8")])
    return {section: [_jsonc_shape(typed.to_json(v)) for _d, v in typed.values(typename)]
            for section, typename in UI_SECTIONS}


def load(spec_dir):
    """The dump-shaped model with the page sections added."""
    model = ns.load(spec_dir)
    model.update(load_ui(spec_dir))
    return model


# ---------------------------------------------------------------------------
# Client machines: implementation-level behaviors whose subject is a client
# component (`load.rs` `behaviors`), read from the machine notes of
# `05-machines.nl` and the descriptions of `23-web.nl`.

import re

from .web_machines import Behavior
from .nlparse import Con, Evaluator, enum_name, kebab, parse_file

_TOKEN = r"[A-Za-z0-9_-]+"


def _pascal_id(id_):
    return "".join(p[:1].upper() + p[1:] for p in id_.split("-"))


def _json_or_text(raw):
    import json
    try:
        return json.loads(raw)
    except ValueError:
        return raw


def _split_effects(text):
    from .loader import split_effects
    return split_effects(text)


def _effect(text):
    """One effect of a step note as `web_machines` reads it."""
    import json
    m = re.match(r'set (' + _TOKEN + r') := (".*")$', text)
    if m:
        return ("set", m.group(1), json.loads(m.group(2)))
    m = re.match(r"emit (" + _TOKEN + r")(?: to=(" + _TOKEN + r"))?(?: payload=(\{.*\}))?$", text)
    if m:
        payload = json.loads(m.group(3)) if m.group(3) else {}
        return ("emit", {"event": m.group(1), "to": m.group(2), "target": None, "after": None,
                         "payload": list(payload.items()), "link": []})
    m = re.match(r"timer (" + _TOKEN + r") after=(.*?) emit (" + _TOKEN + r") source=(\{.*\})$", text)
    if m:
        after_raw = m.group(2).strip()
        return ("timer", {"name": m.group(1), "after": json.loads(after_raw), "event": m.group(3),
                          "payload": []})
    m = re.match(r"cancel (" + _TOKEN + r")$", text)
    if m:
        return ("cancel", m.group(1))
    return ("other", text.split(" ", 1)[0])


def _transitions(note):
    out = []
    tail = note.split("transitions:\n", 1)[1] if "transitions:\n" in note else ""
    for line in tail.split("\n"):
        line = line.strip()
        m = re.match(r"\[\d+\] (" + _TOKEN + r"): (" + _TOKEN + r") -(" + _TOKEN + r")->(" + _TOKEN
                     + r") \[(?:guard: ([^\]]*)|(otherwise))\]; effects: (.*)$", line)
        if not m:
            continue
        effects = []
        text = m.group(7).strip()
        if text and text != "none":
            effects = [_effect(part) for part in _split_effects(text)]
        out.append({"id": m.group(1), "from": m.group(2), "to": m.group(4), "on": m.group(3),
                    "guard": None if m.group(6) else m.group(5), "fault_only": False,
                    "effects": effects})
    return out


def _states(note):
    """States, initial state and the events each state ignores, from the `State` note."""
    m = re.search(r"initial: (" + _TOKEN + r")", note)
    initial = m.group(1) if m else None
    m = re.search(r"states: ([^;]+)", note)
    ids = [s.strip() for s in m.group(1).split(",") if s.strip()] if m else []
    ignores = {}
    tail = note.split("; ignores: ", 1)[1] if "; ignores: " in note else ""
    for seg in tail.split("; "):
        im = re.match(r"(" + _TOKEN + r") ignores (.*)$", seg.strip())
        if im:
            ignores[im.group(1)] = [x.strip() for x in im.group(2).split(",") if x.strip()]
    return initial, [{"id": i, "terminal": False, "ignores": ignores.get(i, [])} for i in ids]


def _variables(note):
    out = []
    m = re.search(r"variables: \[(.*)\]\s*$", note, re.S)
    for entry in re.finditer(r"(" + _TOKEN + r") \(type [^,)]+, (?:repr ([^,)]+)|no repr[^,)]*), initial ([^)]*)\) -> field",
                             m.group(1) if m else ""):
        out.append({"name": entry.group(1), "repr": entry.group(2),
                    "initial": _json_or_text(entry.group(3).strip())})
    return out


_FORMAT2_EFFECT = re.compile(r"; (?:use|acquire|release|timer|cancel) |via=")


def _scenario_time_units(native, behavior_id):
    """The distinct time units of the scenarios that run the behavior
    (`load.rs` `scenario_time_units`)."""
    notes = {}
    for name, note in native.notes.items():
        m = re.match(r"behavior (" + _TOKEN + r") '", note) if "transitions:" in note else None
        if m:
            notes[m.group(1)] = note

    def format2(d):
        if d["workloads"] or d["seed"] is not None or d["horizon"] is not None:
            return True
        for bid in d["behaviors"]:
            note = notes.get(bid)
            if note is not None and _FORMAT2_EFFECT.search(note.split("transitions:\n", 1)[1]):
                return True
        return False

    units = []
    for s in native.scenarios():
        d = native.con_dict(s)
        if behavior_id not in d["behaviors"]:
            continue
        if d["timeUnit"] is not None:
            unit = kebab(enum_name(d["timeUnit"]))
        elif format2(d):
            unit = "us"
        else:
            continue
        if unit not in units:
            units.append(unit)
    return units


def client_behaviors(native, spec_dir):
    """The client machines (`load_with_client_machines`'s second result)."""
    parsed = parse_file((Path(spec_dir) / "23-web.nl").read_text(encoding="utf-8"))
    ev = Evaluator(parsed["bodies"], parsed["types"])
    descriptions = {}
    for d in parsed["defs"]:
        v = ev.eval_def(d)
        if isinstance(v, Con) and v.typename == "SpecBehaviorDoc":
            fields = ev.fields_dict(v)
            descriptions[fields["behavior"]] = fields["description"]
    out = []
    for name, note in native.notes.items():
        if "class impl-client" not in note or "transitions:" not in note:
            continue
        m = re.match(r"behavior (" + _TOKEN + r") '([^']*)' subject ", note)
        if not m:
            continue
        id_, display = m.group(1), m.group(2)
        pascal = _pascal_id(id_)
        initial, states = _states(native.notes.get(pascal + "State", ""))
        out.append(Behavior(
            id_, display, descriptions.get(id_), initial, states,
            _variables(native.notes.get(pascal + "Vars", "")), _transitions(note),
            _scenario_time_units(native, id_)))
    return out
