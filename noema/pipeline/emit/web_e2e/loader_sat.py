"""Loaders: native .nl fragments -> plain structures for the G4 emitters.

Emitter input is the .nl fragments only. Structured facts the fragments
carry in `doc(...)` notes (contract notes, event notes, machine notes)
are parsed with the marker-slicing conventions G2/G3 established; facts
carried as typed data terms are evaluated through `nlparse.Evaluator`.
Where a fact is absent, the loader leaves it None and the emitter names
the gap (see REPORT.md) instead of reading any dump or oracle file.
"""

import json
import pathlib
import re

from ..spec_facts import type_facts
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
        self.notes = {}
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
            self.notes.update(parsed["notes"])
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

    # -- contracts (06 order/notes + 03 type field lists) -----------------
    def contracts(self):
        if self._contracts is not None:
            return self._contracts
        types03 = {}
        for name, variants in self.files["03-contract-types.nl"]["types"].items():
            types03[name] = variants
        out = []
        for d in self.files["06-contracts.nl"]["defs"]:
            note = self.notes.get(d, "")
            c = parse_contract_note(note)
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

    # -- events (04 payload decls + notes) --------------------------------
    def events(self):
        if self._events is not None:
            return self._events
        types04 = self.files["04-events.nl"]["types"]
        payloads = {}
        for name, variants in types04.items():
            if name.endswith("Payload"):
                payloads[name] = variants
        out = []
        for tname, note in self.notes.items():
            if not note.startswith("event "):
                continue
            ev = parse_event_note(note)
            if ev is None:
                continue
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
            "SpecFlag": "flags", "SpecGrant": "grants",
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

    def system_name(self):
        return self.system().get("name") or "the system"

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

    # -- client machines (05 notes) ------------------------------------------
    def client_machines(self):
        types05 = self.files["05-machines.nl"]["types"]
        out = {}
        for name, note in self.notes.items():
            if "class impl-client" not in note or "transitions:" not in note:
                continue
            m = re.match(r"behavior (\S+) ", note)
            if not m:
                continue
            beh = m.group(1)
            pascal = "".join(p[:1].upper() + p[1:] for p in beh.split("-"))
            info = {
                "id": beh,
                "pascal": pascal,
                "initial": note.split("initial: ")[1].split(";")[0].strip()
                if "initial: " in note else None,
                "transitions": parse_transitions(note),
                "state_type": pascal + "State",
                "vars_type": pascal + "Vars",
                "event_type": pascal + "Event",
                "emitted_type": pascal + "Emitted",
                "types05": types05,
                "note": note,
            }
            m2 = re.search(r"states: ([^;]+)", note)
            states = [s.strip() for s in m2.group(1).split(",")] if m2 else []
            if not states:
                state_note = self.notes.get(info["state_type"], "")
                m3 = re.search(r"states: ([^;]+)", state_note)
                if m3:
                    states = [s.strip() for s in m3.group(1).split(",")]
                m4 = re.search(r"initial: (\S+)", state_note)
                if m4:
                    info["initial"] = m4.group(1)
            info["states"] = states
            out[beh] = info
        return out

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


def _fact_tokens(segment):
    """`key=value` tokens of a note segment; values bare, [listed] or "quoted"."""
    out = {}
    for m in re.finditer(r'([A-Za-z]+)=("[^"]*"|\[[^\]]*\]|[^\s;]+)', segment):
        out[m.group(1)] = m.group(2)
    return out


def _fact_list(raw):
    if raw is None:
        return []
    raw = raw.strip()
    if raw.startswith("[") and raw.endswith("]"):
        raw = raw[1:-1]
    return [s.strip().strip('"') for s in raw.split(",") if s.strip()]


# WG-6922 structured note segments (enrich2/g4_load_enriched.py), merged
# additively: _parse_structured_segments only ADDS new keys to the contract
# dict (authfacts, optin, optout, encodein, conform, conform_raw,
# contractx, errfacts) and never overwrites the lineage keys the canonical
# renderers read (auth/errors/error_kinds/conformance_*/encode). The
# enrich2 renderer (g4_other_enriched) is not carried; see suite REPORT.md.
# ---------- WG-6922 structured segments (grammar: convert_boundary.py) ----------

_SEG_HDRS = ("authfacts ", "optin ", "optout ", "encodein ", "conform ",
             "contractx ", "errfacts ")


def _split_bits(text):
    bits, cur, i, inq = [], [], 0, False
    while i < len(text):
        ch = text[i]
        if inq:
            cur.append(ch)
            if ch == "\\" and i + 1 < len(text):
                cur.append(text[i + 1]); i += 2; continue
            if ch == '"':
                inq = False
            i += 1; continue
        if ch == '"':
            inq = True; cur.append(ch)
        elif ch == " ":
            bits.append("".join(cur)); cur = []
        else:
            cur.append(ch)
        i += 1
    if cur:
        bits.append("".join(cur))
    return bits


def _bit_dict(text):
    out = {}
    for tok in _split_bits(text):
        if "=" in tok:
            k, v = tok.split("=", 1)
            out[k] = json.loads(v) if v.startswith('"') else v
    return out


def _segments(note):
    first = None
    for h in _SEG_HDRS:
        j = note.find("; " + h)
        if j >= 0 and (first is None or j < first[0]):
            first = (j, h)
    if first is None:
        return {}
    out = {}
    pos = first[0] + 2
    while pos < len(note):
        hdr = next(h for h in _SEG_HDRS if note.startswith(h, pos))
        start = pos + len(hdr)
        nxt = len(note); nhdr = None
        for h in _SEG_HDRS:
            j = note.find("; " + h, start)
            if j >= 0 and j < nxt:
                nxt, nhdr = j, h
        out[hdr.strip()] = note[start:nxt]
        if nhdr is None:
            break
        pos = nxt + 2
    return out


def _csv(v):
    return [x for x in v.split(",") if x] if v else []


def _boolv(v):
    return True if v == "true" else False if v == "false" else v


def _parse_structured_segments(note, c):
    segs = _segments(note)
    if "authfacts" in segs:
        raw = _bit_dict(segs["authfacts"])
        af = {}
        for k, v in raw.items():
            if k in ("requires", "roles"):
                af[k] = _csv(v)
            elif k == "tenantPolicies":
                af[k] = _boolv(v) if v in ("true", "false") else _csv(v)
            elif k in ("csrf", "origin"):
                af[k] = _boolv(v)
            else:
                af[k] = v
        c["authfacts"] = af
    else:
        c["authfacts"] = {}
    c["optin"] = _csv(segs.get("optin", ""))
    c["optout"] = _csv(segs.get("optout", ""))
    c["encodein"] = {}
    if "encodein" in segs:
        for entry in segs["encodein"].split(" | "):
            parts = _split_bits(entry)
            if parts:
                c["encodein"][parts[0]] = {k: _boolv(v) if k == "trim" else v
                                            for k, v in _bit_dict(" ".join(parts[1:])).items()}
    c["conform"] = {}
    c["conform_raw"] = {}
    if "conform" in segs:
        for k, v in _bit_dict(segs["conform"]).items():
            c["conform_raw"][k] = v
            try:
                c["conform"][k] = json.loads(v)
            except Exception:
                c["conform"][k] = None
    c["contractx"] = {}
    if "contractx" in segs:
        cx = {}
        for k, v in _bit_dict(segs["contractx"]).items():
            cx[k] = _boolv(v) if k == "readOnly" else v
        c["contractx"] = cx
    c["errfacts"] = []
    if "errfacts" in segs:
        for entry in segs["errfacts"].split(" | "):
            m = re.match(r"^(\S+) kind=(\S+)(?: type=(\S+))?(?: status=(\S+))? condition: (.*)$",
                         entry, re.S)
            if m:
                c["errfacts"].append({
                    "name": m.group(1), "kind": m.group(2), "type": m.group(3),
                    "status": int(m.group(4)) if m.group(4) else None,
                    "condition": m.group(5)})
    return c


def parse_contract_note(note):
    c = {"id": None, "name": None, "ref": None, "implemented_by": None,
         "exposure": None, "deployment": None, "bff_route": None,
         "idempotent": None, "realisation": None, "tenant_scope": None,
         "errors": [], "error_kinds": [], "auth": {},
         "conformance_example": None, "conformance_probe": None,
         "conformance_setup": None}
    m = re.match(r"contract (\S+) \((.*)\); ref ", note)
    if m:
        c["id"] = m.group(1)
        c["name"] = m.group(2)
    m = re.search(r"; ref ([^;]+);", note)
    if m:
        c["ref"] = m.group(1).strip()
    m = re.search(r"auth \{([^}]*)\}", note)
    if m:
        body = m.group(1)
        for key in ("scheme", "description"):
            mm = re.search(rf"{key}=([^,]*?)(?=, [a-zA-Z]+=|$)", body)
            if mm:
                c["auth"][key] = mm.group(1).strip()
        for key in ("requires", "roles"):
            mm = re.search(rf"{key}=\[([^\]]*)\]", body)
            if mm:
                c["auth"][key] = [s.strip() for s in mm.group(1).split(",") if s.strip()]
        for key in ("csrf", "origin", "stepUp", "secret"):
            mm = re.search(rf"{key}=(true|false)", body)
            if mm:
                c["auth"][key] = mm.group(1) == "true"
        mm = re.search(r"tenantPolicies=\[([^\]]*)\]", body)
        if mm:
            c["auth"]["tenantPolicies"] = [s.strip() for s in mm.group(1).split(",") if s.strip()]
    m = re.search(r"; idempotent (true|false);", note)
    if m:
        c["idempotent"] = m.group(1) == "true"
    for key, field in (("implementedBy", "implemented_by"), ("realisation", "realisation"),
                       ("exposure", "exposure"), ("tenantScope", "tenant_scope")):
        m = re.search(rf"; {key} ([^;]+?)(?=; |$)", note)
        if m:
            c[field] = m.group(1).strip()
    m = re.search(r"; deployment ([^;]+?)(?=; |$)", note)
    if m:
        c["deployment"] = m.group(1).strip()
    m = re.search(r"errors \[([^\]]*)\]", note)
    if m:
        c["errors"] = [s.strip() for s in m.group(1).split(",") if s.strip()]
    m = re.search(r"; bffRoute ([^;]+)", note)
    if m:
        c["bff_route"] = m.group(1).strip()
    m = re.search(r"; readOnly (true|false)", note)
    if m:
        c["read_only"] = m.group(1) == "true"
    m = re.search(r"; timeoutMs (\d+)", note)
    if m:
        c["timeout_ms"] = int(m.group(1))
    # Structured fact segments (WG-6921/6922): authfacts / errfacts / conform.
    # authfacts supersedes the flattened auth{} text above when present.
    m = re.search(r"(?:^|; )authfacts ([^;]+);", note)
    if m:
        toks = _fact_tokens(m.group(1))
        if "scheme" in toks:
            c["auth"]["scheme"] = toks["scheme"].strip('"')
        for key in ("requires", "roles"):
            if key in toks:
                c["auth"][key] = _fact_list(toks[key])
        for key in ("csrf", "origin"):
            if toks.get(key) in ("true", "false"):
                c["auth"][key] = toks[key] == "true"
        if "stepUp" in toks:
            # Presence is the fact (specc: step_up = auth.stepUp is some).
            c["auth"]["stepUp"] = toks["stepUp"].strip('"')
        if "tenantPolicies" in toks:
            c["auth"]["tenantPolicies"] = _fact_list(toks["tenantPolicies"])
    m = re.search(r"(?:^|; )errfacts (.+)$", note)
    if m:
        facts = []
        for entry in m.group(1).split(" | "):
            entry = entry.strip().rstrip('").').strip()
            em = re.match(r"(\S+)\s+kind=(\S+)(?:\s+type=(\S+))?", entry)
            if em:
                facts.append({"name": em.group(1), "kind": em.group(2),
                              "type": em.group(3)})
        if facts:
            c["error_facts"] = facts
            c["errors"] = [f["name"] for f in facts]
            c["error_kinds"] = [f["kind"] for f in facts]
    # conform segments: `conform example="..." probe="..." setup="...";`
    # (JSON texts as quoted strings; decoded here to the JSON text).
    cpos = note.find(" conform ")
    if cpos >= 0:
        seg = note[cpos + 1:]
        import json as _json
        for key, field in (("example", "conformance_example"),
                           ("probe", "conformance_probe"),
                           ("setup", "conformance_setup")):
            mm = re.search(rf'\b{key}="((?:[^"\\]|\\.)*)"', seg)
            if mm:
                try:
                    c[field] = _json.loads('"' + mm.group(1) + '"')
                except Exception:
                    c[field] = mm.group(1)
    return _parse_structured_segments(note, c)


def parse_event_note(note):
    m = re.match(r"event (\S+) '", note)
    if not m:
        return None
    ev = {"id": m.group(1), "description": "", "fields": [],
          "delivery": None, "elapsed": False, "domain": False, "logging": None}
    m2 = re.search(r"payload fields: \[([^\]]*)\]", note)
    if m2:
        for part in m2.group(1).split(";"):
            part = part.strip()
            if not part:
                continue
            fname, _, ftype = part.partition(":")
            ftype = ftype.strip()
            optional = "(optional)" in ftype
            ftype = re.sub(r"\s*\([^)]*\)\s*$", "", ftype).strip()
            ev["fields"].append({"name": fname.strip(), "type": ftype, "optional": optional})
    m3 = re.search(r"; delivery: ([^;]+)", note)
    if m3:
        ev["delivery"] = m3.group(1).strip()
    ev["elapsed"] = "; elapsed: True" in note
    ev["domain"] = "; domain: True" in note
    m4 = re.search(r'; logging: (\{.*\})$', note)
    if m4:
        import json
        try:
            ev["logging"] = json.loads(m4.group(1))
        except Exception:
            ev["logging"] = None
    # WG-6922 optpayload (additive; enriched loader): authoritative
    # payload `optional` list from the note, tagged onto field dicts.
    m6 = re.search(r"; optpayload ([^;]+)", note)
    if m6:
        ev["optpayload"] = [s.strip() for s in m6.group(1).split(",") if s.strip()]
    else:
        ev.setdefault("optpayload", [])
    for f in ev["fields"]:
        f["optional_spec"] = f["name"].replace("-", "_") in ev["optpayload"]
    # description between the quoted name and payload/delivery markers
    m5 = re.match(r"event \S+ '[^']*':\s*(.*?)(?: payload fields:| no payload|\.|; delivery:)", note, re.S)
    ev["description"] = m5.group(1).strip() if m5 else ""
    return ev


def parse_transitions(note):
    """Machine-note transition list -> structured transitions.

    Line shape: [n] tid: from -event->to [guard: expr|otherwise]; effects: ...
    Effects: `set X := "expr"` | `emit ev to=R [payload={...}]` |
    `timer name after=<n|{...}> emit ev source={...}` | `cancel name` | none.
    """
    out = []
    tail = note.split("transitions:\n", 1)[1] if "transitions:\n" in note else ""
    for line in tail.split("\n"):
        line = line.strip()
        m = re.match(r"\[\d+\] (\S+): (\S+) -(\S+)->(\S+) \[(?:guard: ([^\]]*)|(otherwise))\]; effects: (.*)$", line)
        if not m:
            continue
        effects = []
        eff_text = m.group(7).strip()
        if eff_text and eff_text != "none":
            for part in split_effects(eff_text):
                effects.append(parse_effect(part))
        out.append({
            "id": m.group(1), "from": m.group(2), "event": m.group(3),
            "to": m.group(4),
            "guard": None if m.group(6) else m.group(5),
            "effects": effects,
        })
    return out


def split_effects(text):
    parts = []
    depth = 0
    cur = ""
    i = 0
    while i < len(text):
        ch = text[i]
        if ch in "{[(":
            depth += 1
        elif ch in "}])":
            depth -= 1
        if ch == ";" and depth == 0 and text[i:i + 2] == "; ":
            parts.append(cur.strip())
            cur = ""
            i += 2
            continue
        cur += ch
        i += 1
    if cur.strip():
        parts.append(cur.strip())
    return parts


def parse_effect(text):
    m = re.match(r'set (\S+) := "(.*)"$', text)
    if m:
        return {"kind": "set", "var": m.group(1), "expr": m.group(2)}
    m = re.match(r"emit (\S+) to=(\S+)(?: payload=(\{.*\}))?$", text)
    if m:
        import json
        return {"kind": "emit", "event": m.group(1), "to": m.group(2),
                "payload": json.loads(m.group(3)) if m.group(3) else {}}
    m = re.match(r"timer (\S+) after=(.*) emit (\S+) source=(\{.*\})$", text)
    if m:
        import json
        after_raw = m.group(2).strip()
        after = json.loads(after_raw) if after_raw.startswith("{") else int(after_raw)
        return {"kind": "timer", "name": m.group(1), "after": after,
                "event": m.group(3), "source": json.loads(m.group(4))}
    m = re.match(r"cancel (\S+)$", text)
    if m:
        return {"kind": "cancel", "name": m.group(1)}
    return {"kind": "unknown", "text": text}
