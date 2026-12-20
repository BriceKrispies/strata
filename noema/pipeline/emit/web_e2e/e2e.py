"""E2E emitter: journey specs, the shared Journey runtime and the Playwright config.

A port of specc `e2e.rs` (see `e2e_lower.py`, which holds the ported functions, and
`e2e_text.py`, which holds the runtime and config text). `e2e_plan.py` rebuilds the value the
Rust reads from the native specification, so the emitter reads only the native spec.
"""

from .nlparse import Con
from . import e2e_lower, e2e_plan

# The path specc wrote into the header of the main specification's files.
MAIN_SPEC_PATH = "specifications/spec.jsonc"


def json_plain(value):
    """$Json/$Value Con -> plain JSON value."""
    if isinstance(value, Con):
        if value.ctor == "JNull":
            return None
        if value.ctor == "JBool":
            return bool(value.args[0])
        if value.ctor == "JNum":
            raw = str(value.args[0])
            try:
                return int(raw)
            except ValueError:
                return float(raw)
        if value.ctor == "JStr":
            return str(value.args[0])
        if value.ctor == "JList":
            return [json_plain(v) for v in value.args[0]]
        if value.ctor == "JObject":
            return {k: json_plain(v) for k, v in value.args[0].items()}
        if value.ctor == "Str":
            return str(value.args[0])
        if value.ctor == "Int":
            return int(value.args[0])
        if value.ctor == "Bool":
            return bool(value.args[0])
        if value.ctor == "Null":
            return None
        if value.ctor == "List":
            return [json_plain(v) for v in value.args[0]]
        if len(value.args) == 1:
            return json_plain(value.args[0])
        return value.ctor
    if isinstance(value, dict):
        return {k: json_plain(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [json_plain(v) for v in value]
    return value


def requirement_claims(spec):
    """`[{id, ref, kind}]` of the requirement claims, as `e2e.load` reads `claims`."""
    if not hasattr(spec, "requirement_claims"):
        return []
    out = []
    for c in spec.requirement_claims():
        d = spec.ev.fields_dict(c)
        out.append({"id": d["id"], "ref": d["ref"], "kind": "requirement"})
    return out


def emit_e2e(spec, origin="http://127.0.0.1:4200", expect_fail_prefix=None, scenarios=None, spec_hash=None):
    """(files, refusals): the files keyed `tests/e2e/generated/<name>`; e2e carries no hash."""
    spec_path = spec.header_source() if hasattr(spec, "header_source") else MAIN_SPEC_PATH
    types = None
    if hasattr(spec, "path"):
        # A fixture fragment declares the step type only: the structs it names from the main
        # specification (locators, click items, cookie attributes) are declared there.
        from ..satellites import sat_load
        types, _facts = sat_load._main_spec_types(spec.path.parent)
    top = e2e_plan.top_of(spec, scenarios, requirement_claims(spec), types)
    try:
        generated = e2e_lower.generate_with(spec_path, top, e2e_lower.Options(origin, expect_fail_prefix))
    except e2e_lower.Refused as r:
        return {}, [(f"E2E-{d.entity}", f"{d.code}: {d.message}") for d in r.diagnostics]
    return {f"tests/e2e/generated/{name}": text for name, text in generated.items()}, []
