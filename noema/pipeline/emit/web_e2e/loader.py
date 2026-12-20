"""Loaders: native .nl fragments -> plain structures for the G4 emitters.

Emitter input is the .nl fragments only. Every fact is read from typed
data terms (evaluated through `nlparse.Evaluator` or `spec_facts`); no
`doc(...)` note text is parsed (see `noema/spec/AUTHORITY.md`).
Where a fact is absent, the loader leaves it None and the emitter names
the gap (see REPORT.md) instead of reading any dump or oracle file.
"""

import pathlib

from ..spec_facts import event_view, section, contract_scalars, contract_structured, contracts_by_def, type_facts
from .nlparse import Con, Evaluator, Refuse, enum_name, kebab, parse_file, ty_text, unbox


FRAGMENTS = [
    "01-types.nl", "02-records.nl", "03-contract-types.nl", "04-events.nl",
    "05-machines.nl", "06-contracts.nl", "07-claims.nl", "08-intent-types.nl",
    "09-intent-instances.nl", "10-scenario-types.nl", "11-scenario-instances.nl",
    "12-boundarydata.nl", "13-remaining.nl", "14-fixtures.nl", "15-functions.nl",
]


class NativeSpec:
    def __init__(self, spec_dir):
        self.dir = pathlib.Path(spec_dir)
        self.files = {}
        self.type_fields = {}
        self.registry = {}
        self.def_order = []
        self.sigs = {}
        for fname in FRAGMENTS:
            text = (self.dir / fname).read_text(encoding="utf-8", errors="replace")
            parsed = parse_file(text)
            self.files[fname] = parsed
            for tname, variants in parsed["types"].items():
                self.type_fields[tname] = variants
            for name, body in parsed["bodies"].items():
                self.registry[name] = body
            for d in parsed["defs"]:
                self.def_order.append(d)
            self.sigs.update(parsed["sigs"])
        self.ev = Evaluator(self.registry, self.type_fields)
        self.type_facts = type_facts(self.dir)
        self._contracts = None
        self._events = None
        self._boundary = None

    # -- generic evaluated buckets by result typename --------------------
    def eval_bucket(self, fragment_names, typename):
        """Evaluated Cons of `typename` from defs in the given fragments, in order."""
        out = []
        refused = []
        for fname in fragment_names:
            parsed = self.files[fname]
            for d in parsed["defs"]:
                sig = self.sigs.get(d)
                if sig is None or ty_text(sig) != kebab(typename):
                    continue
                try:
                    value = self.ev.eval_def(d)
                except Refuse as r:
                    refused.append((d, r.code, r.message))
                    continue
                if isinstance(value, Con) and value.typename == typename:
                    out.append(value)
        return out, refused

    def con_dict(self, con):
        return self.ev.fields_dict(con)

    # -- contracts (SpecContract section + 03 type field lists) -----------------
    def contracts(self):
        if self._contracts is not None:
            return self._contracts
        types03 = {}
        for name, variants in self.files["03-contract-types.nl"]["types"].items():
            types03[name] = variants
        typed = contracts_by_def(self.dir)
        out = []
        for d in self.files["06-contracts.nl"]["defs"]:
            c = contract_dict(typed[d])
            c["def"] = d
            base = None
            sig = self.sigs.get(d)
            if sig is not None:
                # arrow(adt(...Request...), [], adt(...Response...))
                try:
                    req = ty_text(sig[2][0])
                    base = req[:-len("-request")] if req.endswith("-request") else req
                except Exception:
                    base = None
            c["base_kebab"] = base
            if base:
                pascal = "".join(p[:1].upper() + p[1:] for p in base.split("-"))
                c["request_fields"] = field_list(types03.get(pascal + "Request"))
                c["response_fields"] = field_list(types03.get(pascal + "Response"))
                # WG-6922 (additive): authoritative optional flags.
                for f in c["request_fields"]:
                    f["decl_optional"] = f["optional"]
                    f["optional_spec"] = f["rust_name"] in c.get("optin", [])
                for f in c["response_fields"]:
                    f["decl_optional"] = f["optional"]
                    f["optional_spec"] = f["rust_name"] in c.get("optout", [])
                c["error_variants"] = error_variant_list(types03.get(pascal + "Error"))
            else:
                c["request_fields"] = []
                c["response_fields"] = []
                c["error_variants"] = []
            out.append(c)
        self._contracts = out
        return out

    # -- events (04 payload decls + SpecEvent section) --------------------------------
    def events(self):
        if self._events is not None:
            return self._events
        types04 = self.files["04-events.nl"]["types"]
        payloads = {}
        for name, variants in types04.items():
            if name.endswith("Payload"):
                payloads[name] = variants
        out = []
        for j in section(self.dir, "SpecEvent"):
            ev = event_view(j)
            pascal = "".join(p[:1].upper() + p[1:] for p in ev["id"].split("-"))
            ev["payload_type"] = pascal + "Payload"
            decl = payloads.get(ev["payload_type"])
            ev["decl_fields"] = field_list(decl)
            for f in ev["decl_fields"]:
                f["decl_optional"] = f["optional"]
                f["optional_spec"] = f["rust_name"] in ev.get("optpayload", [])
            out.append(ev)
        out.sort(key=lambda e: e["id"])
        self._events = out
        self.payloads = payloads
        return out

    # -- boundary data (12) ------------------------------------------------
    def boundary(self):
        if self._boundary is not None:
            return self._boundary
        buckets = {}
        refused = []
        wanted = {
            "SpecScreen": "screens", "SpecForm": "forms", "SpecAction": "actions",
            "SpecLiveBinding": "live_bindings", "SpecErrorMessage": "error_messages",
            "SpecComponent": "components", "SpecCapability": "capabilities",
            "SpecQuota": "quotas", "SpecPlan": "plans", "SpecRole": "roles",
            "SpecLanguage": "languages", "SpecRelationship": "relationships",
            "SpecTokenScope": "token_scopes", "SpecDelegation": "delegations",
            "SpecFlag": "flags", "SpecGrant": "grants", "SpecValidation": "validations",
        }
        for typename, key in wanted.items():
            values, refs = self.eval_bucket(["12-boundarydata.nl"], typename)
            buckets[key] = values
            refused.extend(refs)
        buckets["_refused"] = refused
        self._boundary = buckets
        return self._boundary

    def system(self):
        value = self.ev.eval_def("spec_system")
        return self.con_dict(value)

    def deploy_profile(self):
        """The deployment profile (21-deploy.nl, $spec_deploy_profile) as
        a field dict with its units as field dicts, or None when the
        fragment is absent. Parsed on demand: no other area reads it."""
        path = self.dir / "21-deploy.nl"
        if not path.exists():
            return None
        parsed = parse_file(path.read_text(encoding="utf-8"))
        types = dict(self.type_fields)
        types.update(parsed["types"])
        ev = Evaluator(parsed["bodies"], types)
        profile = ev.fields_dict(ev.eval_def("spec_deploy_profile"))
        profile["units"] = [ev.fields_dict(u) for u in profile["units"]]
        if profile["rollout"] is not None:
            profile["rollout"] = ev.fields_dict(profile["rollout"])
        return profile

    def telemetry_services(self):
        system = self.system()
        telemetry = self.con_dict(system["telemetry"])
        return [self.con_dict(s) for s in telemetry["services"]]

    def generation(self):
        system = self.system()
        return self.con_dict(system["generation"])

    # -- scenarios (11) -----------------------------------------------------
    def ui_scenarios(self):
        values, refused = self.eval_bucket(["11-scenario-instances.nl"], "SpecUiScenario")
        self.ui_refused = refused
        return values

    def scenarios(self):
        values, refused = self.eval_bucket(["11-scenario-instances.nl"], "SpecScenario")
        self.scenario_refused = refused
        return values

    # -- claims (07) --------------------------------------------------------
    def requirement_claims(self):
        values, refused = self.eval_bucket(["07-claims.nl"], "SpecRequirementClaim")
        self.claim_refused = refused
        return values

    def model_claims(self):
        values, refused = self.eval_bucket(["07-claims.nl"], "SpecModelClaim")
        return values

    # -- intent (09) ---------------------------------------------------------
    def intent_bucket(self, typename):
        values, refused = self.eval_bucket(["09-intent-instances.nl"], typename)
        return values, refused

    # -- perf (13) -----------------------------------------------------------
    def perf_bucket(self, typename):
        values, refused = self.eval_bucket(["13-remaining.nl"], typename)
        return values, refused


    def lang_census(self):
        defs15 = self.files["15-functions.nl"]["defs"]
        lang = [d for d in defs15 if d.startswith("lang_")]
        other = [d for d in defs15 if d.startswith("rule_")]
        return {"lang": lang, "rule": other, "total15": len(defs15)}


def field_list(variants):
    """One struct variant's fields -> [{name, type_text, optional, ty}].

    `optional` is collapsed into option(T) in the native decls (G3 §1.2);
    the spec's separate `optional` flag is an enrichment gap.
    """
    if not variants:
        return []
    # struct-like: single variant (or first); fields from it.
    fields = next(iter(variants.values()))
    out = []
    for fname, fty in fields:
        optional = fty[0] == "call" and fty[1] == "option"
        out.append({
            "name": fname.replace("_", "-"),
            "rust_name": fname,
            "type": ty_text(fty),
            "optional": optional,
            "ty": fty,
        })
    return out


def error_variant_list(variants):
    if not variants:
        return []
    out = []
    for ctor, fields in variants.items():
        payload_ty = ty_text(fields[0][1]) if fields else None
        out.append({"name": kebab(ctor), "pascal": ctor, "payload_type": payload_ty})
    return out


def contract_dict(j):
    """One contract as the web/catalogue emitters read it, from its typed
    SpecContract value (20-spec-sections.nl): the scalar keys, auth, encode
    (how the endpoint takes each input it names: web_kernel contracts'
    `encoded(value, how)`) and the WG-6922 structured keys
    (`spec_facts.contract_structured`)."""
    c = contract_scalars(j)
    c["encode"] = {}
    for i in j.get("inputs") or []:
        enc = i.get("encode") or {}
        how = {}
        if enc.get("trim"):
            how["trim"] = True
        if "split" in enc:
            how["split"] = enc["split"]
        if enc.get("as") == "number":
            how["number"] = True
        if enc.get("empty") in ("omit", "null"):
            how["empty"] = enc["empty"]
        if how:
            c["encode"][i["name"]] = how
    c.update(contract_structured(j))
    return c


