"""The native specification as the JSON value `e2e.rs` reads (`load` takes the sections
screens, forms, actions, events, liveBindings, claims, system.telemetry and uiScenarios).

Only what `e2e.rs` reads is rebuilt: the native spec holds the same facts as typed terms, and
each function here names the JSON section it stands for. An absent option is an absent key, as
in the JSON; a `Json` value is its plain value. Objects are Python dicts; the lowering walks them
in key order, as `serde_json`'s map does.
"""

from .nlparse import Con, Refuse, unbox
from .web_sat import camel_key
from .e2e_lower import ID_INVALID  # noqa: F401  (re-exported for callers that report codes)


def _kebab(ctor):
    out = []
    for i, c in enumerate(ctor):
        if c.isupper() and i:
            out.append("-")
        out.append(c.lower())
    return "".join(out)


def json_value(spec, value, types=None):
    """A native value as the JSON value it was written as."""
    if isinstance(value, Con):
        t = value.typename
        if t == "Json":
            return _json(value)
        if value.ctor in ("Some",) and len(value.args) == 1:
            return json_value(spec, value.args[0], types)
        if value.ctor == "None" and t in ("Option",):
            return None
        fields = (types if types is not None else spec.type_fields).get(t, {}).get(value.ctor)
        if fields is not None and fields and len(value.args) == len(fields):
            out = {}
            for (name, _ty), arg in zip(fields, value.args):
                a = unbox(arg) if not isinstance(arg, Con) else arg
                if a is None or (isinstance(a, Con) and a.ctor == "None" and a.typename == "Option"):
                    continue
                out[camel_key(name)] = json_value(spec, a, types)
            return out
        if not value.args:
            return _kebab(value.ctor)
        if len(value.args) == 1:
            return json_value(spec, value.args[0], types)
        return [json_value(spec, a, types) for a in value.args]
    if isinstance(value, dict):
        return {k: json_value(spec, v, types) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [json_value(spec, v, types) for v in value]
    return value


def _json(con):
    c = con.ctor
    if c in ("JNull", "Null"):
        return None
    if c in ("JBool", "Bool"):
        return bool(con.args[0])
    if c in ("JNum", "Int"):
        raw = str(con.args[0])
        try:
            return int(raw)
        except ValueError:
            return float(raw)
    if c in ("JStr", "Str"):
        return str(con.args[0])
    if c in ("JList", "List"):
        return [_json(v) if isinstance(v, Con) else v for v in con.args[0]]
    if c == "JObject":
        return {k: (_json(v) if isinstance(v, Con) else v) for k, v in con.args[0].items()}
    raise ValueError(f"unknown Json constructor {c}")


# The steps whose payload is a scalar (`value`), and those with no keys.
FLAG_STEPS = {"Reload", "Back", "GoOffline", "GoOnline", "AxeScan", "ExpectNoOverflow"}
SCALAR_STEPS = {"Press", "ExpectStatus", "Mark", "ExpectNoReload", "RecordRequests", "SwitchBrowser"}


def step_json(spec, con, types=None):
    """One native `SpecUiStep` as the single-key object it was written as."""
    key = con.ctor[:1].lower() + con.ctor[1:]
    d = spec.ev.fields_dict(con)
    if con.ctor in SCALAR_STEPS:
        return {key: d["value"]}
    if con.ctor in FLAG_STEPS:
        # Steps with no keys: `true` or `{}` (the fixture schema carries the flag as `value`).
        return {key: True if d.get("value") else {}}
    payload = {}
    for k, v in d.items():
        if v is None:
            continue
        if isinstance(v, Con) and v.typename != "Json":
            payload[k] = json_value(spec, v, types)
        elif isinstance(v, Con):
            payload[k] = _json(v)
        else:
            payload[k] = json_value(spec, v, types)
    return {key: payload}


def _opt(out, key, value):
    if value is not None:
        out[key] = value


def scenario_json(spec, con, types=None):
    d = spec.ev.fields_dict(con)
    out = {"id": d["id"], "name": d["name"], "steps": [step_json(spec, s, types) for s in d["steps"]]}
    if d.get("verifies") is not None:
        out["verifies"] = list(d["verifies"])
    if d.get("browsers") is not None:
        out["browsers"] = list(d["browsers"])
    if d.get("viewport") is not None:
        out["viewport"] = json_value(spec, d["viewport"], types)
    return out


def top_of(spec, scenarios=None, claims=None, types=None):
    """The specification value for `e2e.load`.

    `claims` is `[{id, ref, kind}]` (the main specification's requirement claims); a fixture
    specification names none."""
    b = spec.boundary()
    top = {}
    types = {**(types or {}), **spec.type_fields}
    screens = []
    for c in b["screens"]:
        d = spec.ev.fields_dict(c)
        s = {"id": d["id"], "route": d["route"]}
        if d.get("query") is not None:
            s["query"] = list(d["query"])
        screens.append(s)
    top["screens"] = screens
    forms = []
    for c in b["forms"]:
        d = spec.ev.fields_dict(c)
        f = {"id": d["id"], "fields": []}
        if d.get("submit_label") is not None:
            f["submitLabel"] = d["submit_label"]
        elif d.get("submitLabel") is not None:
            f["submitLabel"] = d["submitLabel"]
        for fc in d.get("fields") or []:
            fd = spec.ev.fields_dict(fc)
            fo = {"name": fd["name"]}
            if fd.get("label") is not None:
                fo["label"] = fd["label"]
            ctl = fd.get("control")
            if ctl is not None:
                fo["control"] = json_value(spec, ctl)
            if fd.get("options") is not None:
                fo["options"] = [{"value": o["value"], "label": o["label"]}
                                 for o in (spec.ev.fields_dict(x) for x in fd["options"])]
            of = fd.get("options_from", fd.get("optionsFrom"))
            if of is not None:
                fo["optionsFrom"] = json_value(spec, of)
            f["fields"].append(fo)
        forms.append(f)
    top["forms"] = forms
    actions = []
    for c in b["actions"]:
        d = spec.ev.fields_dict(c)
        a = {"id": d["id"], "label": d["label"]}
        if d.get("confirm") is not None:
            a["confirm"] = d["confirm"]
        fe = d.get("for_each", d.get("forEach"))
        if fe is not None:
            a["forEach"] = fe
        actions.append(a)
    top["actions"] = actions
    top["events"] = [({"id": e["id"], "logging": e["logging"]} if e["logging"] else {"id": e["id"]})
                     for e in spec.events()]
    top["system"] = {"telemetry": {"services": [
        {k: v for k, v in (("id", s.get("id")), ("log", s.get("log"))) if v is not None}
        for s in spec.telemetry_services()]}}
    bindings = []
    for c in b["live_bindings"]:
        try:
            d = spec.ev.fields_dict(c)
            screen, event = d["screen"], d["event"]
        except Refuse:
            # The step-fixture fragment carries SpecLiveBinding values without the type's
            # field list (it lives in the main spec): the fields are positional, in the
            # type's declared order (id, screen, event, ...).
            screen, event = c.args[1], c.args[2]
        bindings.append({"screen": screen, "event": event})
    top["liveBindings"] = bindings
    top["claims"] = list(claims or [])
    top["uiScenarios"] = [scenario_json(spec, c, types) for c in (scenarios if scenarios is not None else spec.ui_scenarios())]
    return top
