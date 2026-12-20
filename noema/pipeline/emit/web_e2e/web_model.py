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
# component (`load.rs` `behaviors`), read from the typed behaviors section
# (`27-behaviors.nl`, `spec_facts.behavior_views`) and the descriptions of
# `23-web.nl`.

from .. import spec_facts
from .web_machines import Behavior
from .nlparse import Con, Evaluator, enum_name, kebab, parse_file


def _effect(e):
    """One effect of the behaviors section as `web_machines` reads it."""
    kind = spec_facts.effect_kind(e)
    if kind == "set":
        return ("set", e["set"], e.get("to"))
    if kind == "emit":
        link = [e[k] for k in ("via", "size", "fanout")
                if k in e and e[k] is not None and e[k] is not False]
        return ("emit", {"event": e["emit"], "to": e.get("to"), "target": e.get("target"),
                         "after": e.get("after"), "payload": list((e.get("payload") or {}).items()),
                         "link": link})
    if kind == "timer":
        return ("timer", {"name": e["timer"], "after": e.get("after"), "event": e.get("emit"),
                          "payload": list((e.get("payload") or {}).items())})
    if kind == "cancel":
        return ("cancel", e["cancel"])
    return ("other", next(iter(e), ""))


def _transitions(view):
    return [{"id": t["id"], "from": t["from"], "to": t["to"], "on": t["on"], "guard": t["guard"],
             "fault_only": t["fault_only"], "effects": [_effect(e) for e in t["effects"]]}
            for t in view["transitions"]]


def _states(view):
    """The initial state and the states with their terminal flag and the events they ignore."""
    return view["initial"], [{"id": i, "terminal": i in view["terminal"],
                              "ignores": view["ignores"].get(i, [])} for i in view["states"]]


def _variables(view):
    return [{"name": v["name"], "repr": v["repr"], "initial": v["initial"]} for v in view["variables"]]


_FORMAT2_KEYS = ("use", "acquire", "release", "timer", "cancel", "via")


def _scenario_time_units(native, behavior_id):
    """The distinct time units of the scenarios that run the behavior
    (`load.rs` `scenario_time_units`)."""
    views = spec_facts.behavior_views(native.dir)

    def format2(d):
        if d["workloads"] or d["seed"] is not None or d["horizon"] is not None:
            return True
        for bid in d["behaviors"]:
            b = (views.get(bid) or {}).get("section")
            if b is None:
                continue
            if b.get("instances") is not None:
                return True
            if any(k in fx for t in b.get("transitions") or [] for fx in t.get("effects") or []
                   for k in _FORMAT2_KEYS):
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
    for id_, view in spec_facts.behavior_views(spec_dir).items():
        if view["class"] != "impl-client":
            continue
        initial, states = _states(view)
        out.append(Behavior(
            id_, view["name"], descriptions.get(id_), initial, states,
            _variables(view), _transitions(view), _scenario_time_units(native, id_)))
    return out
