"""Loader glue (WG-6923): evaluated satellite fragments -> G4 renderer inputs.

The consolidated web_e2e renderer modules are used unmodified. This module is
the only adaptation layer: it parses one satellite fragment with the G4
nlparse evaluator (with f64 bit-patterns preserved exactly, see below),
evaluates its instances in declaration order, and reshapes them into the
input shapes emit_tokens / emit_e2e / emit_conformance / emit_bundle expect.
Every reshaping choice that can affect output is documented at the site.
"""

import pathlib
import re
import struct
import sys

sys.setrecursionlimit(100000)

from ..spec_facts import type_facts  # noqa: E402
from ..web_e2e.nlparse import Con, Evaluator, Refuse, kebab, parse_file, ty_text  # noqa: E402
from ..web_e2e.e2e import json_plain  # noqa: E402


class BitsEvaluator(Evaluator):
    """nlparse evaluator that keeps f64 literals as their IEEE754 bit patterns.

    The fragments encode f64 the 13-remaining.nl way, lit(f64(<bits>)): the
    Tier-0 number syntax admits integers only. Stock nlparse _eval_lit would
    turn the bits into float(bits), which rounds values needing more than 53
    mantissa bits (e.g. 2.9). Preserving the bits here and decoding in the
    loader keeps contrast minima/floors exact.
    """

    def _eval_lit(self, inner):
        if inner[0] == "call" and inner[1] == "f64":
            return ("__f64bits__", int(self.eval(inner[2][0])))
        return super()._eval_lit(inner)


def f64_decode(value):
    if isinstance(value, tuple) and len(value) == 2 and value[0] == "__f64bits__":
        return struct.unpack(">d", struct.pack(">Q", value[1]))[0]
    return value


def plain_value(value):
    """Evaluated value -> plain Python (f64 bits decoded, Cons left as Cons)."""
    if isinstance(value, tuple) and len(value) == 2 and value[0] == "__f64bits__":
        return f64_decode(value)
    if isinstance(value, dict):
        return {k: plain_value(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [plain_value(v) for v in value]
    return value


# WG-6944 loader seam (webfix/emitters/g4b/glue/sat_load.py), narrowed in
# consolidation to the conformance-fragment loader only: the seam-merged
# fragment 18 references main-spec types (SpecSystemErrorBody etc.) whose
# fragment-local copies were dropped, so ConfSpec resolves them from the
# sibling main fragments (01-15 beside the satellite fragment). Applying
# the seam to every satellite fragment changes step-fixture locator
# rendering (tuple targets become field dicts; 9/101 step-checks differed
# in probing), so load_tokens / StepSpec / load_products keep the
# fragment-local behaviour that reproduces the canonical outputs.
_MAIN_FRAGMENT = re.compile(r"^(0[1-9]|1[0-5])-[^/\\]+\.nl$")
_EXTERNAL_CACHE = {}


def _main_spec_types(directory):
    """(type_fields, type facts) of the main spec fragments beside a satellite:
    the declarations of fragments 01-15 and the typed facts of 26-types.nl
    (`spec_facts.type_facts`). Fragment-local decls win (the caller merges
    local over these)."""
    key = str(pathlib.Path(directory).resolve()).lower()
    if key in _EXTERNAL_CACHE:
        return _EXTERNAL_CACHE[key]
    types, facts = {}, {}
    directory = pathlib.Path(directory)
    if directory.is_dir():
        for path in sorted(directory.glob("*.nl")):
            if not _MAIN_FRAGMENT.match(path.name):
                continue
            parsed = parse_file(path.read_text(encoding="utf-8", errors="replace"))
            types.update(parsed["types"])
        if (directory / "26-types.nl").exists():
            facts = type_facts(directory)
    _EXTERNAL_CACHE[key] = (types, facts)
    return types, facts


class SatSpec:
    """One satellite fragment: parsed types + evaluated instance buckets."""

    def __init__(self, fragment_path, external_main_types=False):
        self.path = pathlib.Path(fragment_path)
        text = self.path.read_text(encoding="utf-8")
        parsed = parse_file(text)
        self.parsed = parsed
        if external_main_types:
            ext_types, ext_facts = _main_spec_types(self.path.parent)
            self.type_fields = {**ext_types, **parsed["types"]}
            # a satellite's own declarations carry no type facts
            self.type_facts = {k: v for k, v in ext_facts.items() if k not in parsed["types"]}
        else:
            self.type_fields = parsed["types"]
            self.type_facts = {}
        self.registry = parsed["bodies"]
        self.sigs = parsed["sigs"]
        self.def_order = parsed["defs"]
        self.ev = BitsEvaluator(self.registry, self.type_fields)
        self.refusals = []

    def source_path(self, defname):
        """The header source path a fixture fragment states ($sat_*_source)."""
        return self.ev.eval_def(defname)

    def bucket_named(self, typename):
        """[(defname, Con)] for one result type, in declaration order."""
        out = []
        for d in self.def_order:
            sig = self.sigs.get(d)
            if sig is None or ty_text(sig) != kebab(typename):
                continue
            try:
                value = self.ev.eval_def(d)
            except Refuse as r:
                self.refusals.append((d, r.code, r.message))
                continue
            if isinstance(value, Con) and value.typename == typename:
                out.append((d, value))
        return out

    def bucket(self, typename):
        return [v for _d, v in self.bucket_named(typename)]

    def fields(self, con):
        return self.ev.fields_dict(con)

    def eval_named(self, name):
        return plain_value(self.ev.eval_def(name))


# ---------------------------------------------------------------------------
# 16 tokens -> emit_tokens catalogue dict
# ---------------------------------------------------------------------------

def _token_value_map(con_list, spec):
    out = {}
    for con in con_list:
        d = spec.fields(con)
        out[d["token"]] = d["value"]
    return out


def load_tokens(fragment):
    spec = SatSpec(fragment)
    tokens = []
    for con in spec.bucket("SpecToken"):
        d = spec.fields(con)
        tok = {"id": d["id"], "group": d["group"], "type": kebab(d["type"].ctor)}
        if d["reduced"] is not None:
            tok["reduced"] = d["reduced"]
        tokens.append(tok)
    pairs = []
    for con in spec.bucket("SpecContrastPair"):
        d = spec.fields(con)
        pairs.append({"fg": d["fg"], "on": list(d["on"]), "min": f64_decode(d["min"])})
    themes = []
    for con in spec.bucket("SpecTheme"):
        d = spec.fields(con)
        variants = {}
        for dim_con in d["variants"]:
            dd = spec.fields(dim_con)
            options = {}
            for opt_con in dd["options"]:
                od = spec.fields(opt_con)
                vd = spec.fields(od["values"])
                options[od["name"]] = {
                    "light": _token_value_map(vd["light"], spec),
                    "dark": _token_value_map(vd["dark"], spec)}
            variants[dd["dim"]] = options
        theme = {
            "id": d["id"], "summary": d["summary"],
            "shared": _token_value_map(d["shared"], spec),
            "light": _token_value_map(d["light"], spec),
            "dark": _token_value_map(d["dark"], spec),
            "variants": variants,
            "defaults": _token_value_map(d["defaults"], spec),
            "acceptedShortfalls": [
                {"pair": spec.fields(a)["pair"], "scheme": spec.fields(a)["scheme"],
                 "floor": f64_decode(spec.fields(a)["floor"]), "reason": spec.fields(a)["reason"]}
                for a in d["accepted_shortfalls"]],
        }
        if d["from"] is not None:
            theme["from"] = d["from"]
        themes.append(theme)
    catalogue = {
        "version": spec.eval_named("sat_ui_catalogue_version"),
        "defaultTheme": spec.eval_named("sat_ui_catalogue_default_theme"),
        "source": spec.eval_named("sat_tokens_source"),
        "tokens": tokens,
        "contrastPairs": pairs,
        "themes": themes,
        "bindings": [json_plain(c) for c in spec.bucket("SatJson")],
        "templates": [],
    }
    # bindings/templates were converted as SatJson defs in source order
    # (binding first, then template); split by the def notes' ids.
    named = spec.bucket_named("SatJson")
    catalogue["bindings"] = [json_plain(c) for name, c in named if "_ui_binding_" in name]
    catalogue["templates"] = [json_plain(c) for name, c in named if "_ui_template_" in name]
    return spec, catalogue


# ---------------------------------------------------------------------------
# 17 step fixtures -> emit_e2e spec adapter
# ---------------------------------------------------------------------------

class StepSpec(SatSpec):
    """Adapter exposing the g4_load.NativeSpec surface emit_e2e uses."""

    def header_source(self):
        return self.source_path("sat_step_source")

    def telemetry_services(self):
        system = self.bucket("SpecStepSystem")[0]
        telemetry = self.fields(self.fields(system)["telemetry"])
        return [self.fields(s) for s in telemetry["services"]]

    def boundary(self):
        return {
            "screens": self.bucket("SpecStepScreen"),
            "forms": self.bucket("SpecStepForm"),
            "actions": self.bucket("SpecStepAction"),
            "live_bindings": self.bucket("SpecLiveBinding"),
        }

    def events(self):
        out = []
        for con in self.bucket("SpecStepEvent"):
            d = self.fields(con)
            logging = None
            if d["logging"] is not None:
                lg = self.fields(d["logging"])
                logging = {
                    "logged": lg["logged"], "service": lg["service"], "level": lg["level"],
                    "name": lg["name"], "tenant": lg["tenant"],
                    "fields": [{"field": self.fields(f)["field"]} for f in lg["fields"]],
                }
            out.append({"id": d["id"], "logging": logging})
        return out


# ---------------------------------------------------------------------------
# 18 conformance fixtures -> emit_conformance spec adapter + contract dicts
# ---------------------------------------------------------------------------

class ConfSpec(SatSpec):
    def __init__(self, fragment_path):
        super().__init__(fragment_path, external_main_types=True)

    def header_source(self):
        return self.source_path("sat_conf_source")

    def generation(self):
        system = self.bucket("SpecFixtureSystem")[0]
        gen = self.fields(self.fields(system)["generation"])
        # The oracle renders ERROR_STATUS from a BTreeMap (sorted by kind);
        # the evaluated map preserves source order, so the adapter sorts.
        error_kinds = {k: gen["errorKinds"][k] for k in sorted(gen["errorKinds"])}
        return {"error_kinds": error_kinds, "error_body": gen["errorBody"],
                "wire_case": gen["wireCase"]}

    def system_name(self):
        system = self.bucket("SpecFixtureSystem")[0]
        return self.fields(system)["name"]

    def boundary(self):
        return {"quotas": self.bucket("SpecFixtureQuota"),
                "roles": self.bucket("SpecFixtureRole"),
                "screens": []}


def load_conformance(fragment):
    """Returns (adapter spec, G4-shaped contract dicts).

    Glue choices (documented in REPORT.md): errors are the wire *kinds* in
    source order (no de-duplication - the renderer is what it is); rust_name
    is the field name with '-' -> '_' (the G4 convention for wire names);
    read_only is the source flag where stated, else False (absent only on
    the POST contracts, where the oracle also renders false).
    """
    spec = ConfSpec(fragment)
    contracts = []
    for con in spec.bucket("SpecFixtureContract"):
        d = spec.fields(con)
        auth = spec.fields(d["auth"])

        def field_dicts(items):
            out = []
            for f in items:
                fd = spec.fields(f)
                out.append({
                    "name": fd["name"],
                    "rust_name": fd["name"].replace("-", "_"),
                    "type": fd["type"],
                    "optional": False,
                })
            return out

        contracts.append({
            "id": d["id"], "name": d["name"], "ref": d["ref"],
            "deployment": d["deployment"], "bff_route": d["bffRoute"],
            "auth": {
                "scheme": auth["scheme"],
                "requires": list(auth["requires"]) if auth["requires"] is not None else [],
                "roles": list(auth["roles"]) if auth["roles"] is not None else [],
                "csrf": auth["csrf"], "origin": auth["origin"], "stepUp": auth["stepUp"],
            },
            "read_only": bool(d["readOnly"]) if d["readOnly"] is not None else False,
            "tenant_scope": d["tenantScope"],
            "request_fields": field_dicts(d["inputs"]),
            "response_fields": field_dicts(d["outputs"]),
            "errors": [spec.fields(e)["kind"] for e in d["errors"]],
            "error_kinds": [spec.fields(e)["kind"] for e in d["errors"]],
            "error_names": [spec.fields(e)["name"] for e in d["errors"]],
            "conformance_example": d["conformanceExample"],
            # The fixture fragment types no probe/setup (the source states
            # none; the oracle's probes are its examples).
            "conformance_probe": None,
            "conformance_setup": None,
            "realisation": d["realisation"], "implemented_by": d["implementedBy"],
            "exposure": d["exposure"],
            "postconditions": list(d["postconditions"]),
        })
    return spec, contracts


# ---------------------------------------------------------------------------
# 19 products -> emit_bundle product dicts
# ---------------------------------------------------------------------------

def load_products(fragment):
    """[(source_relpath, product_dict)] in declaration (= converter file) order."""
    spec = SatSpec(fragment)
    out = []
    for defname, con in spec.bucket_named("SpecProduct"):
        d = spec.fields(con)
        h = spec.fields(d["header"])
        header = {"id": h["id"], "name": h["name"]}
        if h["description"] is not None:
            header["description"] = h["description"]
        if h["version"] is not None:
            header["version"] = h["version"]
        if h["platform"] is not None:
            p = spec.fields(h["platform"])
            header["platform"] = {k: p[k] for k in ("min", "below") if p[k] is not None}
        if h["imports"] is not None:
            im = spec.fields(h["imports"])
            header["imports"] = {"spec": im["spec"], "entities": list(im["entities"])}
        sections = {}
        for sec_con in d["sections"]:
            sd = spec.fields(sec_con)
            sections[sd["section"]] = [json_plain(item) for item in sd["items"]]
        out.append((d["source"], {"product": header, "sections": sections}))
    return spec, out


def load_bundle_files(fragment):
    """[(product source relpath, committed bundle path)] from the
    $SpecProductBundleFile entries of fragment 19, in declaration order."""
    spec = SatSpec(fragment)
    return [(spec.fields(con)["product"], spec.fields(con)["path"])
            for _d, con in spec.bucket_named("SpecProductBundleFile")]
