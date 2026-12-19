#!/usr/bin/env python3
"""WG-6904 (G3) prototype emitter: native Noema machine spec -> specc-shaped
Rust `machines.rs` / `target_machines.rs` (full `Machine` trait impls).

Inputs (defaults, all under `noema/spec`):
  05-machines.nl          behaviour shapes ($<B>State/Vars/Event/Emitted/
                          Outcome/Emit/TimerCommand/EffectRef/StepResult),
                          machine unit types for the 116 generated machines,
                          and `machine_<b>` step defs (real kernel bodies
                          for the 116, `hole(...)` for 305 model + 3 client).
                          The doc notes on these types carry, per behaviour:
                          state ids + initial + terminal + ignores, variable
                          initials, event/emitted ids in order, storage /
                          transaction / instances JSON (unit notes), and the
                          transition list (step-def notes).
  04-events.nl            1,360 payload types; each note carries the event
                          id, name, description, payload field wire names,
                          delivery and `elapsed` flag.
  02-records.nl           storage record types (fields, key) for
                          from_record/to_record.
  01-types.nl             declared types used in payload/var/record fields.
  11-scenario-instances.nl scenario routes (see dispatch_emitter.py).
  types.rs text (passed    G1a emission, parsed for the Rust shapes of
                          types::* decls (variant shapes, Copy, string
                          enums) -- the same compat surface G1c used
                          (functions_emitter.py §1.3).

Reuse: naming/type-map/totality from the types area (G1a), the Tier-1
term parser, type tuples, inference helpers and literal/prim conventions
from the fns area (G1c). Nothing about naming or type
mapping is re-derived here.

Derivation rules are documented in REPORT.md (with backend citations);
in short, the storage conversion mirrors specc backend/machines.rs
`storage()` (record/key/held-vars/state-field), `initial` reads the
Vars-note initials, and `step` lowers the native kernel body: the body is
already a decision tree of StepResult Ok(Outcome{...}) leaves, which is
lowered to the oracle's `Outcome::to(...).emit(...)/.set_timer(...)`
builder (Outcome::ignore for `ignored: true` leaves) and its checked
arithmetic to `StepError::Rejected` via an `overflow(transition)` helper.

Usage:
  python machines_emitter.py [--out-dir .] [--spec-dir DIR] [--types-rs P]
      [--no-census] [--no-format]
Writes machines.rs.txt, target_machines.rs.txt and (unless --no-census)
machines-diff.txt (the diff census against the specc oracle files; the
oracle is used there for verification only, never as an emitter input).
"""

import argparse
import collections
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
from ..type_decls import types_emitter as TE          # noqa: E402
from ..fns import functions_emitter as FE      # noqa: E402
from . import dispatch_emitter as DE       # noqa: E402

DEFAULT_SPEC_DIR = None
DEFAULT_TYPES_RS = None
ORACLE_MACHINES = None
ORACLE_TARGET = None

SAFE_I64 = 9007199254740991


class RefuseM(Exception):
    """A machine (or construct) the prototype refuses, with a stable code."""

    def __init__(self, code, message):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message


# --------------------------------------------------------------------------
# small helpers (naming is TE's; type tuples are FE's)

def adt_short(name):
    return name.rsplit(".", 1)[-1]


def te_to_fe(t):
    k = t[0]
    if k == "prim":
        n = t[1]
        if n == "str":
            return FE.STR
        if n == "bool":
            return FE.BOOL
        if n == "int":
            return FE.INT
        if n in FE.INT_KINDS:
            return ("intkind", n)
        if n == "f64":
            return ("f64",)
        if n == "bytes":
            return ("bytes",)
        if n == "char":
            return ("char",)
        return ("adt", f"strata.types.{n}", ())
    if k in ("array", "set", "option"):
        return (k, te_to_fe(t[1]))
    if k == "map":
        return ("map", te_to_fe(t[1]), te_to_fe(t[2]))
    if k == "adt":
        if t[1] == "Option" and len(t[2]) == 1:
            return ("option", te_to_fe(t[2][0]))
        return ("adt", f"strata.types.{t[1]}",
                tuple(te_to_fe(a) for a in t[2]))
    raise RefuseM("INTERNAL", f"unknown TE type tree {t!r}")


def strip_one_option(ty):
    return ty[1] if ty[0] == "option" else ty


def field_optional(ty):
    """Native fragments collapse specc's `optional` flag into option(T)
    (G1a §1.6/§2): an option type here reads as an optional field."""
    return ty[0] == "option"


def extract_notes(text):
    """name (leading $ stripped) -> decoded doc string, from `note` lines."""
    out = {}
    for line in text.splitlines():
        if not line.startswith("note "):
            continue
        m = re.match(r"^note (\S+) ::", line)
        if not m:
            continue
        doc = None
        for k, v, _ln in FE.tokenize(line):
            if k == "STRING":
                doc = v
                break
        name = m.group(1)
        key = name[1:] if name.startswith("$") else name
        out[key] = doc
    return out


def parse_fe_decls(text):
    """FE-format decls from a types-only .nl file (01/04/02)."""
    _mod, raw = FE.parse_types_file(text)
    out = {}
    for d in raw:
        out[d["name"]] = [
            (vname, [(fn_, FE.to_ty(ft, "strata.types")) for fn_, ft in fields])
            for vname, fields in d["variants"]
        ]
    return out


def parse_enum_wires(types_rs_text):
    """types::* string-enum variant wire values, from the G1a emission:
    {TypeName: {VariantRustName: wire}} (compat surface, like G1c)."""
    out = {}
    for m in re.finditer(r"pub enum (\w+) \{", types_rs_text):
        name = m.group(1)
        # brace-match the enum body
        i = m.end()
        depth = 1
        while i < len(types_rs_text) and depth:
            if types_rs_text[i] == "{":
                depth += 1
            elif types_rs_text[i] == "}":
                depth -= 1
            i += 1
        body = types_rs_text[m.end():i - 1]
        wires = {}
        for chunk in FE._split_top(body):
            rm = re.search(r'rename\s*=\s*"((?:[^"\\]|\\.)*)"', chunk)
            vm = re.search(r"(?:^|[\s,])([A-Z]\w*)\s*(?:\(|\{|,|$)", chunk)
            if rm and vm:
                try:
                    wire = json.loads(f'"{rm.group(1)}"')
                except Exception:
                    wire = rm.group(1)
                wires[vm.group(1)] = wire
        if wires:
            out[name] = wires
    return out


def derived_uuid(name):
    """Version-8 uuid from two FNV-1a hashes of `name` (backend
    machines.rs:2797-2817, for SINGLETON_KEY of a uuid key)."""
    def h(basis):
        x = basis
        for byte in name.encode():
            x = ((x ^ byte) * 0x00000100000001B3) & 0xFFFFFFFFFFFFFFFF
        return x
    b = h(0xCBF29CE484222325).to_bytes(8, "big") + h(0x84222325CBF29CE4).to_bytes(8, "big")
    b = bytearray(b)
    b[6] = (b[6] & 0x0F) | 0x80
    b[8] = (b[8] & 0x3F) | 0x80
    hx = [f"{x:02x}" for x in b]
    return "{}-{}-{}-{}-{}".format(
        "".join(hx[0:4]), "".join(hx[4:6]), "".join(hx[6:8]),
        "".join(hx[8:10]), "".join(hx[10:16]))


# --------------------------------------------------------------------------
# spec loading

class Spec:
    def __init__(self, spec_dir, types_rs_path=None, types_rs_text=None):
        self.dir = Path(spec_dir)
        texts = {}
        for fname in ("01-types.nl", "02-records.nl", "04-events.nl",
                      "05-machines.nl", "11-scenario-instances.nl"):
            texts[fname] = (self.dir / fname).read_text(encoding="utf-8")
        self.texts = texts
        self.types_rs_text = types_rs_text if types_rs_text is not None else Path(types_rs_path).read_text(encoding="utf-8")
        self.rust_decls = FE.parse_rust_types(self.types_rs_text)
        self.enum_wires = parse_enum_wires(self.types_rs_text)

        # TE-format decls merged (01+04+02+05) for rend/totality/derives.
        te_decls = {}
        for fname in ("01-types.nl", "04-events.nl", "02-records.nl",
                      "05-machines.nl"):
            _d = TE.parse_native(texts[fname], collect_notes=False); d = _d[1]
            te_decls.update(d)
        self.te_decls = te_decls
        self.te = TE.Emitter(te_decls, use_compat=True)

        # FE-format decls merged (01+04+02 from FE's parser, 05 via TE).
        fe_decls = {}
        for fname in ("01-types.nl", "04-events.nl", "02-records.nl"):
            fe_decls.update(parse_fe_decls(texts[fname]))
        for name, variants in te_decls.items():
            if name not in fe_decls:
                fe_decls[name] = [
                    (v["name"], [(f["name"], te_to_fe(f["type"]))
                                 for f in v["fields"]])
                    for v in variants
                ]
        self.fe_decls = fe_decls

        self.notes = {}
        for fname in ("01-types.nl", "02-records.nl", "04-events.nl",
                      "05-machines.nl"):
            self.notes.update(extract_notes(texts[fname]))

        self.payloads = self._load_payloads(texts["04-events.nl"])
        self.payload_by_name = {p["short"]: p for p in self.payloads}
        self.records = self._load_records()
        self.record_by_id = {r["id"]: r for r in self.records.values()}
        self.behaviours = self._load_behaviours(texts["05-machines.nl"])
        self.routes11 = DE.extract_routes_11(texts["11-scenario-instances.nl"])

    # -- payload types (04) --------------------------------------------------
    def _load_payloads(self, text):
        _mod, raw = FE.parse_types_file(text)
        out = []
        for d in raw:
            short = d["name"]
            note = self.notes.get(short) or ""
            m = re.match(r"event (\S+) '(.*)':\s+(.*)$", note, re.S)
            if not m:
                raise RefuseM("PAYLOAD_NOTE", f"payload {short} note unparsable")
            eid, ename, rest = m.group(1), m.group(2), m.group(3)
            if rest.startswith("no payload fields declared"):
                desc = ""
                wires = []
                idx = -2
            else:
                idx = rest.find(" payload fields: [")
            if idx >= 0:
                desc = rest[:idx].strip()
                bm = re.search(r"payload fields: \[([^\]]*)\];", rest)
                wires = []
                if bm and bm.group(1).strip():
                    for part in bm.group(1).split(";"):
                        wires.append(part.strip().split(":")[0].strip())
            elif idx == -2:
                pass  # empty description, no wires (set above)
            else:
                idx = rest.find(" no payload fields declared")
                desc = (rest[:idx] if idx >= 0 else rest).strip()
                wires = []
            fields = [(fn_, FE.to_ty(ft, "strata.types"))
                      for _v, flds in [(d["variants"][0][0], d["variants"][0][1])]
                      for fn_, ft in flds] if d["variants"] else []
            # TE fields (same order) for rend
            te_fields = self.te_decls.get(short, [{}])[0].get("fields", []) \
                if self.te_decls.get(short) else []
            out.append({
                "short": short, "event_id": eid, "event_name": ename,
                "description": desc, "fields": fields, "te_fields": te_fields,
                "wires": wires,
                "elapsed": bool(re.search(r"elapsed: True\b", note)),
                "delivery": (re.search(r"delivery: ([^;]+)", note).group(1)
                             if re.search(r"delivery: ([^;]+)", note) else None),
            })
        return out

    # -- records (02) ---------------------------------------------------------
    def _load_records(self):
        out = {}
        _mod, raw = FE.parse_types_file(self.texts["02-records.nl"])
        for d in raw:
            short = d["name"]
            # <Record>Key companion decls carry no record note and are
            # skipped by the note regex below (a record whose own name
            # ends in "Key", e.g. RecSubjectKey, is not skipped).
            note = self.notes.get(short) or ""
            m = re.search(r"record (\S+) \(", note)
            if not m:
                continue
            km = re.search(r"key \[([^\]]*)\]", note)
            keys = [k.strip() for k in km.group(1).split(",")] if km else []
            te_variants = self.te_decls.get(short, [])
            te_fields = te_variants[0]["fields"] if te_variants else []
            fields = []
            fe_fields = d["variants"][0][1] if d["variants"] else []
            for i, (fn_, fty) in enumerate(fe_fields):
                fields.append({
                    "decl_name": fn_,
                    "fe_ty": FE.to_ty(fty, "strata.types"),
                    "te_ty": te_fields[i]["type"] if i < len(te_fields) else None,
                    "spec_name": "-".join(TE.words(fn_)),
                })
            out[short] = {"short": short, "id": m.group(1), "keys": keys,
                          "fields": fields}
        return out

    def record_field_by_spec(self, record, spec_name):
        target = TE.snake(spec_name)
        for f in record["fields"]:
            if TE.snake(f["decl_name"]) == target:
                return f
        return None

    # -- behaviours (05) ------------------------------------------------------
    def _parse_vars_note(self, note):
        """{var_name: initial_value} from a Vars doc note (REPORT §2.2)."""
        if note is None:
            return {}
        if "empty Vars struct" in note:
            return {}
        out = {}
        for m in re.finditer(
                r'(\w+) \([^()]*initial ("(?:[^"\\]|\\.)*"|[^\s,()]+)[^()]*\)'
                r' -> field (\w+)', note):
            var, tok = m.group(1), m.group(2)
            if tok.startswith('"'):
                val = json.loads(tok)
            elif tok == "true":
                val = True
            elif tok == "false":
                val = False
            elif tok == "null":
                val = None
            elif re.fullmatch(r"-?\d+", tok):
                val = int(tok)
            else:
                raise RefuseM("INITIAL", f"initial token {tok!r} for {var}")
            out[var] = val
        return out

    def _parse_transitions(self, note):
        out = []
        if not note:
            return out
        for m in re.finditer(
                r"\[(\d+)\] ([A-Za-z0-9_-]+): (\S+) -(\S+)->(\S+)"
                r"(?: \[([^\]]*)\])?;", note):
            bracket = m.group(6) or ""
            out.append({
                "n": int(m.group(1)), "id": m.group(2), "from": m.group(3),
                "on": m.group(4), "to": m.group(5),
                "fault_only": "faultOnly" in bracket,
                "guard": bracket,
            })
        return out

    def _load_behaviours(self, text):
        # step defs and equations, line by line (one clause per line)
        defs = {}
        bodies = {}
        holes = {}
        for line in text.splitlines():
            m = re.match(r"^def (strata\.fn\.machine_\w+) :: (.*)\.$", line)
            if m:
                defs[m.group(1)] = m.group(2)
                continue
            m = re.match(r"^(strata\.fn\.machine_\w+)\(([^)]*)\) := (.*)\.$", line)
            if m:
                name, binders, body = m.group(1), m.group(2), m.group(3)
                hm = re.match(r'hole\([^,]+, "([^"]+)"\)$', body)
                if hm:
                    holes[name] = hm.group(1)
                    bodies[name] = None
                else:
                    ast = FE.Parser(FE.tokenize(body + ".")).parse_seq()
                    bodies[name] = {"binders": [b.strip() for b in binders.split(",")],
                                    "ast": ast}
        behaviours = []
        # group by base prefix P: types named PState
        prefixes = []
        for name in self.te_decls:
            if name.endswith("State") and len(name) > 5:
                prefixes.append(name[:-5])
        # declaration order = State type order in 05 (TE merged dict keeps
        # insertion order: 01, 04, 02, then 05 in file order)
        for P in prefixes:
            state_note = self.notes.get(P + "State") or ""
            bm = re.search(r"behavior (\S+)", state_note)
            if not bm:
                continue
            bid = bm.group(1)
            nm = re.search(r"behavior \S+ '([^']*)'", state_note)
            def_name = "strata.fn.machine_" + TE.snake(bid)
            def_note = self.notes.get(def_name) or ""
            cm = re.search(r"class (\S+?);", def_note)
            cls = cm.group(1) if cm else None
            unit_note = self.notes.get(P)
            unit = None
            if unit_note and "machine unit struct" in unit_note:
                um = re.match(
                    r"machine unit struct for behavior (\S+) class (\S+) "
                    r"\(specc module (\S+?)::(\w+)\); NAME=([^;]+); "
                    r"storage: (\{.*?\}); transaction: (\{.*?\}); "
                    r"instances: (.*)$", unit_note)
                if not um:
                    raise RefuseM("UNIT_NOTE", f"{bid}: unit note unparsable")
                instances_raw = um.group(8).strip()
                unit = {
                    "module_kind": um.group(3),     # machines|target_machines
                    "module": um.group(4),
                    "storage": _loads_json(um.group(6), bid),
                    "transaction": _loads_json(um.group(7), bid),
                    "instances": None if instances_raw == "none"
                    else _loads_json(instances_raw, bid),
                }
            # states
            im = re.search(r"initial: ([^;]+);", state_note)
            sm = re.search(r"states: ([^;]+);", state_note) or \
                re.search(r"states: ([^;]+)$", state_note)
            state_ids = [s.strip() for s in sm.group(1).split(",")] if sm else []
            tm = re.search(r"terminal: ([^;]+?)(?:;|$)", state_note)
            terminal_ids = [s.strip() for s in tm.group(1).split(",")] if tm else []
            ignores = {}
            igm = re.search(r"ignores: (.*)$", state_note)
            if igm:
                for part in igm.group(1).split("; "):
                    mm = re.match(r"(\S+) ignores (.+)$", part.strip())
                    if mm:
                        ignores[mm.group(1)] = [e.strip() for e in
                                                  mm.group(2).split(",")]
            state_variants = [v["name"] for v in self.te_decls.get(P + "State", [])]
            # vars
            vars_fields = [(f["name"], te_to_fe(f["type"]), f["type"])
                           for f in (self.te_decls.get(P + "Vars", [{}])[0]
                                     .get("fields", []))] \
                if self.te_decls.get(P + "Vars") else []
            initials = self._parse_vars_note(self.notes.get(P + "Vars"))
            # events / emitted
            def _evlist(suffix):
                decl = self.te_decls.get(P + suffix, [])
                note = self.notes.get(P + suffix) or ""
                lm = re.search(r"\(in events-section order\): (.*)$", note)
                ids = [x.strip() for x in lm.group(1).split(",")] if lm else []
                outv = []
                for i, v in enumerate(decl):
                    payload_ty = None
                    if v["fields"]:
                        ft = te_to_fe(v["fields"][0]["type"])
                        if ft[0] == "adt":
                            payload_ty = adt_short(ft[1])
                    outv.append({"variant": v["name"],
                                 "payload": payload_ty,
                                 "event_id": ids[i] if i < len(ids) else None})
                return outv
            behaviours.append({
                "id": bid, "prefix": P, "name": nm.group(1) if nm else bid,
                "class": cls, "unit": unit,
                "state_ids": state_ids,
                "state_variants": state_variants,
                "initial_state_id": im.group(1).strip() if im else None,
                "terminal_ids": terminal_ids, "ignores": ignores,
                "vars": vars_fields,           # [(name, fe_ty, te_ty)]
                "initials": initials,
                "received": _evlist("Event"),
                "emitted": _evlist("Emitted"),
                "transitions": [
                    (t["id"], t["from"], t["on"], t["fault_only"])
                    for t in self._parse_transitions(def_note)],
                "transitions_full": self._parse_transitions(def_note),
                "step": bodies.get(def_name, "MISSING"),
                "hole": holes.get(def_name),
                "def_note": def_note,
            })
        return behaviours

    # -- type helpers over FE tuples ------------------------------------------
    def fe_decl(self, short):
        return self.fe_decls.get(short)

    def is_copy_fe(self, ty):
        k = ty[0]
        if k in ("bool", "int", "intkind", "f64", "char", "unit"):
            return True
        if k == "option":
            return self.is_copy_fe(ty[1])
        if k == "adt":
            short = adt_short(ty[1])
            if short in ("Timestamp", "DurationMs", "Uuid"):
                return True
            rd = self.rust_decls.get(short)
            if rd is not None:
                return bool(rd.get("copy"))
            if short.endswith("State"):
                return True
            return False
        return False

    def rust_ty_fe(self, ty):
        """Rust type for an FE type in *types::* position (payload/var/record
        fields go through TE.rend instead; this is for step-internal Vecs)."""
        k = ty[0]
        if k == "bool":
            return "bool"
        if k == "int":
            return "i64"
        if k == "intkind":
            return ty[1]
        if k == "str":
            return "String"
        if k == "char":
            return "char"
        if k == "f64":
            return "f64"
        if k == "bytes":
            return "Vec<u8>"
        if k == "unit":
            return "()"
        if k == "array":
            return f"Vec<{self.rust_ty_fe(ty[1])}>"
        if k == "set":
            return f"std::collections::BTreeSet<{self.rust_ty_fe(ty[1])}>"
        if k == "option":
            return f"Option<{self.rust_ty_fe(ty[1])}>"
        if k == "map":
            return (f"std::collections::BTreeMap<{self.rust_ty_fe(ty[1])}, "
                    f"{self.rust_ty_fe(ty[2])}>")
        if k == "adt":
            short, args = adt_short(ty[1]), ty[2]
            if short == "Timestamp":
                return "prelude::Timestamp"
            if short == "DurationMs":
                return "prelude::DurationMs"
            if short == "Uuid":
                return "uuid::Uuid"
            if short == "Json":
                return "serde_json::Value"
            if short == "Result" and len(args) == 2:
                return f"Result<{self.rust_ty_fe(args[0])}, {self.rust_ty_fe(args[1])}>"
            if short == "Option" and len(args) == 1:
                return f"Option<{self.rust_ty_fe(args[0])}>"
            base = f"types::{short}"
            if args:
                base += "<" + ", ".join(self.rust_ty_fe(a) for a in args) + ">"
            return base
        raise RefuseM("RUST_TY", f"no Rust type for FE type {ty!r}")


def _loads_json(s, bid):
    try:
        return json.loads(s)
    except Exception as e:
        raise RefuseM("UNIT_JSON", f"{bid}: bad JSON in unit note: {e}")


# --------------------------------------------------------------------------
# step renderer

class StepRenderer:
    """Lowers one native step body (kernel term) to a Rust expression of
    type Result<Outcome<Self>, StepError>, following G1c conventions
    (clone-on-use, parenthesised operands) with the machine-specific
    Outcome-bundle interception and Rejected mapping documented in
    REPORT.md §3."""

    TOP_VARS = {"State1": "*state", "Vars2": "vars.clone()",
                "Event3": "event.clone()", "Now4": "now.clone()"}
    IBIN = {"addChecked": "add", "subChecked": "sub", "mulChecked": "mul",
            "div": "div", "rem": "rem"}
    ICMP = {"lt": "<", "le": "<=", "gt": ">", "ge": ">=", "eq": "=="}

    def __init__(self, spec, behaviour):
        self.spec = spec
        self.b = behaviour
        self.P = behaviour["prefix"]
        self.used_overflow = False
        self.leaf_counts = collections.Counter()
        self.overflow_named = 0
        self.overflow_fallback = 0
        self.outcome_leaves = 0
        self.ignore_leaves = 0
        # machine-local type shorts
        self.local_types = {self.P + s for s in
                            ("State", "Vars", "Event", "Emitted", "Outcome",
                             "Emit", "TimerCommand", "EffectRef", "StepResult")}
        self.payload_shorts = {e["payload"] for e in
                               behaviour["received"] + behaviour["emitted"]
                               if e["payload"]}

    # -- type helpers ---------------------------------------------------------
    def adt_ty(self, short):
        return ("adt", f"strata.types.{short}", ())

    def is_machine_ty(self, ty, suffix=None):
        if ty[0] != "adt":
            return False
        short = adt_short(ty[1])
        return short in self.local_types and (suffix is None or short == self.P + suffix)

    def match_cases(self, ty):
        """[{rust_name(qualified pattern head or None), shape, fields:[FEty],
        rust_fields:[(rname, rtystr)|None], native}] mirroring FE."""
        if ty[0] == "option":
            return [
                {"native": "None", "rust": "None", "shape": "unit", "fields": []},
                {"native": "Some", "rust": "Some", "shape": "tuple",
                 "fields": [ty[1]], "rust_fields": [(None, None)]},
            ]
        if ty[0] != "adt":
            raise FE.Refuse(f"match on non-enumerated type {FE.ty_text(ty)}")
        short, args = adt_short(ty[1]), ty[2]
        if short == "Result" and len(args) == 2:
            return [
                {"native": "Ok", "rust": "Ok", "shape": "tuple", "fields": [args[0]],
                 "rust_fields": [(None, None)]},
                {"native": "Err", "rust": "Err", "shape": "tuple", "fields": [args[1]],
                 "rust_fields": [(None, None)]},
            ]
        if short in ("Timestamp", "DurationMs"):
            inner = ("intkind", "i64") if short == "Timestamp" else ("intkind", "u64")
            qual = ("prelude::Timestamp" if short == "Timestamp"
                    else "prelude::DurationMs")
            return [{"native": short, "rust": qual, "shape": "tuple",
                     "fields": [inner], "rust_fields": [(None, None)]}]
        # machine-local types
        if short == self.P + "State":
            return [{"native": v, "rust": f"State::{TE.ident_str(self._pascal(v))}",
                     "shape": "unit", "fields": []}
                    for v in self.b["state_variants"]]
        if short in (self.P + "Event", self.P + "Emitted"):
            key = "received" if short.endswith("Event") and not short.endswith("Emitted") else "emitted"
            enum_name = "Event" if key == "received" else "Emitted"
            cases = []
            for e in self.b[key]:
                pty = self.adt_ty(e["payload"]) if e["payload"] else ("unit",)
                cases.append({
                    "native": e["variant"],
                    "rust": f"{enum_name}::{TE.ident_str(self._pascal(e['variant']))}",
                    "shape": "tuple", "fields": [pty],
                    "rust_fields": [(None, None)]})
            return cases
        if short == self.P + "Vars":
            fields = [ty_ for _n, ty_, _te in self.b["vars"]]
            rfields = [(TE.ident_str(TE.snake(n)), None) for n, _t, _te in self.b["vars"]]
            return [{"native": self.P + "Vars", "rust": "Vars", "shape": "struct",
                     "fields": fields, "rust_fields": rfields}]
        if short in self.payload_shorts:
            pinfo = self.spec.payload_by_name[short]
            fields = [ft for _n, ft in pinfo["fields"]]
            rfields = [(TE.ident_str(TE.snake(n)), None) for n, _ft in pinfo["fields"]]
            return [{"native": short, "rust": short, "shape": "struct",
                     "fields": fields, "rust_fields": rfields}]
        if short in (self.P + "StepResult",):
            raise FE.Refuse("case on StepResult value (nested step) not lowered")
        # bundles / shared local types via their 05 decls
        if short in self.local_types or short in ("Receiver", "Delivery", "MachineStepError"):
            decl = self.spec.fe_decls.get(short)
            if decl is None:
                raise FE.Refuse(f"match on undeclared bundle type {short}")
            qual = {"Receiver": "strata_runtime::Receiver",
                    "MachineStepError": "StepError"}.get(short, short)
            cases = []
            for vname, vfields in decl:
                if len(vfields) == 0:
                    shape, rfields = "unit", []
                elif len(decl) == 1:
                    shape = "struct"
                    rfields = [(TE.ident_str(TE.snake(fn_)), None) for fn_, _ in vfields]
                else:
                    shape = "tuple"
                    rfields = [(None, None)] * len(vfields)
                rust = qual if len(decl) == 1 else f"{qual}::{TE.ident_str(self._pascal(vname))}"
                cases.append({"native": vname, "rust": rust, "shape": shape,
                              "fields": [ft for _n, ft in vfields],
                              "rust_fields": rfields})
            return cases
        # types::* via G1c rust decl shapes
        decl = self.spec.fe_decls.get(short)
        rd = self.spec.rust_decls.get(short)
        if decl is None or rd is None:
            raise FE.Refuse(f"match on undeclared type {short}")
        if rd["kind"] == "struct":
            fields = [ft for _n, ft in decl[0][1]]
            if rd.get("tuple_fields"):
                return [{"native": decl[0][0], "rust": f"types::{short}",
                         "shape": "tuple", "fields": fields,
                         "rust_fields": rd["fields"]}]
            return [{"native": decl[0][0], "rust": f"types::{short}",
                     "shape": "struct", "fields": fields,
                     "rust_fields": rd["fields"]}]
        if len(decl) != len(rd["variants"]):
            raise FE.Refuse(f"variant count mismatch for {short}")
        cases = []
        for (nv, nfields), (rv, shape, rfields) in zip(decl, rd["variants"]):
            cases.append({"native": nv, "rust": f"types::{short}::{rv}",
                          "shape": shape, "fields": [ft for _n, ft in nfields],
                          "rust_fields": rfields})
        return cases

    @staticmethod
    def _pascal(name):
        return TE.pascal(name)

    # -- inference --------------------------------------------------------------
    def con_type(self, e):
        ty_node = e[1]
        name = ty_node[1] if ty_node[0] == "var" else "?"
        name = FE.norm_type_name(name, "strata.types")
        targs = []
        if e[2][0] == "list":
            targs = [FE.to_ty(a, "strata.types") for a in e[2][1]]
        if name == "std.Option" and len(targs) == 1:
            return ("option", targs[0]), e[3][1], e[4][1]
        return ("adt", name, tuple(targs)), e[3][1], e[4][1]

    @staticmethod
    def prim_spec(e):
        spec = e[1]
        if spec[0] == "var":
            return spec[1], []
        if spec[0] == "call":
            return spec[1], spec[2]
        return "?", []

    def _lit_ty(self, inner):
        if inner[0] == "call":
            kind = inner[1]
            if kind == "int":
                return FE.INT
            if kind == "bool":
                return FE.BOOL
            if kind == "str":
                return FE.STR
            if kind in FE.INT_KINDS:
                return ("intkind", kind)
            if kind == "char":
                return ("char",)
            if kind == "f64":
                return ("f64",)
            if kind == "bytes":
                return ("bytes",)
            if kind == "unit":
                return ("unit",)
            raise FE.Refuse(f"literal kind {kind}")
        if inner[0] == "var" and inner[1] in ("true", "false"):
            return FE.BOOL
        raise FE.Refuse(f"literal {inner!r}")

    def infer(self, e, env):
        k = e[0]
        if k == "var":
            if e[1] in env:
                return env[e[1]]
            raise FE.Refuse(f"unbound variable {e[1]}")
        if k == "str":
            return FE.STR
        if k == "num":
            return FE.INT
        if k == "unit":
            return ("unit",)
        if k == "lit":
            return self._lit_ty(e[1])
        if k == "let":
            vt = self.infer(e[2], env)
            env2 = dict(env)
            env2[e[1]] = vt
            return self.infer(e[3], env2)
        if k == "seq":
            self.infer(e[1], env)
            return self.infer(e[2], env)
        if k == "ite":
            out = FE.UNKNOWN
            for c, t in e[1]:
                self.infer(c, env)
                out = FE.join_ty(out, self.infer(t, env))
            return FE.join_ty(out, self.infer(e[2], env))
        if k == "case":
            sty = self.infer(e[1], env)
            cases = self.match_cases(sty)
            if len(cases) != len(e[2]):
                raise FE.Refuse(
                    f"case arm count {len(e[2])} != variants {len(cases)} "
                    f"for {FE.ty_text(sty)}")
            out = FE.UNKNOWN
            for (binders, body), case in zip(e[2], cases):
                if len(binders) != len(case["fields"]):
                    raise FE.Refuse(
                        f"case binders {binders} != fields of {case['native']}")
                env2 = dict(env)
                for bn, bt in zip(binders, case["fields"]):
                    env2[bn] = bt
                out = FE.join_ty(out, self.infer(body, env2))
            return out
        if k == "primT":
            return self._prim_ty(e[2], env)
        if k == "con":
            ty, _ctor, _args = self.con_type(e)
            for a in e[4][1]:
                self.infer(a, env)
            return ty
        if k == "prim":
            return self._prim_ty(e, env)
        if k == "call" and e[1] == "app":
            head, args = FE.Programme.collect_spine(e) \
                if hasattr(FE, "Programme") else (e[2][0], e[2][1:])
            if head[0] == "eq":
                for a in args:
                    self.infer(a, env)
                return FE.BOOL
            raise FE.Refuse(f"app of {head!r} in step body")
        if k == "call":
            raise FE.Refuse(f"bare call {e[1]} as a value")
        raise FE.Refuse(f"cannot infer type of {k} node")

    def _prim_ty(self, e, env):
        name, sargs = self.prim_spec(e)
        args = e[2]

        def sty(i):
            return FE.to_ty(sargs[i], "strata.types") if i < len(sargs) else FE.UNKNOWN

        if name == "boolNot":
            return FE.BOOL
        if name == "iBin":
            return sty(1)
        if name == "iCmp":
            return FE.BOOL
        if name in ("strEq", "intEq", "intLt", "intLe", "strLt"):
            return FE.BOOL
        if name == "arrEmpty":
            return ("array", sty(0))
        if name == "arrPush":
            return self.infer(args[0], env)
        raise FE.Refuse(f"prim {name} type in step body")

    # -- rendering ---------------------------------------------------------------
    def rident(self, kernel_name):
        return TE.ident_str(TE.snake(kernel_name))

    def transition_for(self, ctx):
        if ctx.get("transition"):
            self.overflow_named += 1
            return ctx["transition"]
        self.overflow_fallback += 1
        return self.b["id"]

    def pair_transitions(self, ctx):
        return [tid for (tid, frm, on, _f) in self.b["transitions"]
                if frm == ctx.get("state_id") and on == ctx.get("event_id")]

    def render(self, e, env, want=None, ctx=None):
        ctx = ctx or {}
        k = e[0]
        if k == "var":
            # The kernel's `time` is Timestamp-typed; the step parameter is
            # the runtime Time. Where a Timestamp is wanted, convert
            # (oracle: `prelude::Timestamp(now.0)`); where its i64 is wanted
            # the body cases on it first (case(Now4,...) -> Timestamp(inner)
            # pattern on the converted value, _case passes want=sty).
            if e[1] == getattr(self, "now_name", None) and want is not None \
                    and want[0] == "adt" and adt_short(want[1]) == "Timestamp":
                return "prelude::Timestamp(now.0)"
            if e[1] in self.TOP_VARS:
                return self.TOP_VARS[e[1]]
            # Outcome<Self> is not Clone: a bundle variable moves.
            if self.is_machine_ty(env.get(e[1], FE.UNKNOWN), "Outcome"):
                return self.rident(e[1])
            return f"{self.rident(e[1])}.clone()"
        if k == "str":
            return f"{FE.esc_str(e[1])}.to_string()"
        if k == "num":
            return e[1]
        if k == "unit":
            return "()"
        if k == "lit":
            return self._lit(e, want)
        if k == "let":
            vt = self.infer(e[2], env)
            env2 = dict(env)
            env2[e[1]] = vt
            return (f"{{ let {self.rident(e[1])} = "
                    f"{self.render(e[2], env, None, ctx)}; "
                    f"{self.render(e[3], env2, want, ctx)} }}")
        if k == "seq":
            return (f"{{ {self.render(e[1], env, None, ctx)}; "
                    f"{self.render(e[2], env, want, ctx)} }}")
        if k == "ite":
            return self._ite(e, env, want, ctx)
        if k == "case":
            return self._case(e, env, want, ctx)
        if k == "con":
            return self._con(e, env, want, ctx)
        if k == "primT":
            ctx2 = dict(ctx)
            if e[1]:
                ctx2["transition"] = e[1]
            return self.render(e[2], env, want, ctx2)
        if k == "prim":
            return self._prim(e, env, want, ctx)
        if k == "call" and e[1] == "app":
            return self._app(e, env, want, ctx)
        if k == "call":
            raise FE.Refuse(f"bare call {e[1]} as a value in step body")
        raise FE.Refuse(f"cannot render {k} node in step body")

    def _lit(self, e, want):
        inner = e[1]
        if inner[0] == "var":
            if inner[1] in ("true", "false"):
                return inner[1]
            raise FE.Refuse(f"literal {inner[1]}")
        kind, args = inner[1], inner[2]
        raw = args[0] if args else ("num", "0")
        if kind == "str":
            return f"{FE.esc_str(raw[1])}.to_string()"
        if kind == "bool":
            return raw[1] if raw[0] == "var" else "true"
        if kind == "char":
            return f"'{FE.esc_char(raw[1])}'"
        if kind in FE.INT_KINDS or kind == "int":
            suffix = None
            if want is not None and FE.is_numeric(want):
                suffix = FE.numeric_kind(want)
            elif kind in FE.INT_KINDS:
                suffix = kind
            else:
                suffix = "i64"
            if "." in raw[1] or "e" in raw[1].lower():
                raise FE.Refuse(f"fractional integer literal {raw[1]}")
            return f"{raw[1]}{suffix}"
        raise FE.Refuse(f"literal kind {kind}")

    def _str_lit_value(self, e, env, ctx):
        """The raw string of a lit(str(...)) node (receiver/timer names)."""
        if e[0] == "lit" and e[1][0] == "call" and e[1][1] == "str" and e[1][2]:
            return e[1][2][0][1]
        return None

    def _ite(self, e, env, want, ctx):
        arms, els = e[1], e[2]
        parts = []
        for i, (c, t) in enumerate(arms):
            ctx2 = dict(ctx)
            if not ctx2.get("transition"):
                pair = self.pair_transitions(ctx2)
                if i < len(pair):
                    ctx2["transition"] = pair[i]
            ce = self.render(c, env, FE.BOOL, ctx2)
            te = self.render(t, env, want, ctx2)
            parts.append((ce, te))
        ctxe = dict(ctx)
        if not ctxe.get("transition"):
            pair = self.pair_transitions(ctxe)
            idx = len(arms)
            if idx < len(pair):
                ctxe["transition"] = pair[idx]
            elif pair:
                ctxe["transition"] = pair[-1]
        ee = self.render(els, env, want, ctxe)
        out = f"if {parts[0][0]} {{ {parts[0][1]} }}"
        for ce, te in parts[1:]:
            out += f" else if {ce} {{ {te} }}"
        out += f" else {{ {ee} }}"
        return out

    def _case(self, e, env, want, ctx):
        sty = self.infer(e[1], env)
        cases = self.match_cases(sty)
        if len(cases) != len(e[2]):
            raise FE.Refuse(
                f"case arm count {len(e[2])} != variants {len(cases)} "
                f"for {FE.ty_text(sty)}")
        scrut = self.render(e[1], env, sty, ctx)
        arm_strs = []
        for idx, ((binders, body), case) in enumerate(zip(e[2], cases)):
            if len(binders) != len(case["fields"]):
                raise FE.Refuse(
                    f"case binders {binders} != fields of {case['native']}")
            env2 = dict(env)
            for bn, bt in zip(binders, case["fields"]):
                env2[bn] = bt
            ctx2 = dict(ctx)
            short = adt_short(sty[1]) if sty[0] == "adt" else ""
            if short == self.P + "State":
                ctx2["state_id"] = self.b["state_ids"][idx] \
                    if idx < len(self.b["state_ids"]) else None
                ctx2["transition"] = None
            elif short == self.P + "Event":
                evs = self.b["received"]
                ctx2["event_id"] = evs[idx]["event_id"] if idx < len(evs) else None
                ctx2["transition"] = None
            pat = self._pattern(case, binders)
            arm_strs.append(f"{pat} => {{ {self.render(body, env2, want, ctx2)} }}")
        return f"match {scrut} {{ " + ", ".join(arm_strs) + " }"

    def _pattern(self, case, binders):
        shape = case["shape"]
        rust = case["rust"]
        if shape == "unit":
            return rust
        if shape == "tuple":
            bs = ", ".join("_" if self.rident(b) == "_" else self.rident(b)
                           for b in binders)
            # unused binders: kernel binder names are unique per site; keep
            # them all (a leading underscore is not added: clone-on-use may
            # still reference them; unused ones warn only).
            return f"{rust}({bs})"
        if shape == "struct":
            parts = []
            for (rname, _rt), bn in zip(case["rust_fields"], binders):
                parts.append(f"{rname}: {self.rident(bn)}")
            return f"{rust} {{ " + ", ".join(parts) + " }"
        raise FE.Refuse(f"case shape {shape}")

    # Outcome bundle handling --------------------------------------------------
    @staticmethod
    def _unwrap_array(e):
        elems = []
        while e[0] == "prim":
            name, _sargs = StepRenderer.prim_spec(e)
            if name == "arrPush":
                elems.append(e[2][1])
                e = e[2][0]
            elif name == "arrEmpty":
                break
            else:
                raise FE.Refuse(f"Outcome array prim {name}")
        else:
            raise FE.Refuse("Outcome array not arrPush/arrEmpty chain")
        elems.reverse()
        return elems

    def _con_parts(self, e):
        ty, ctor, _args = self.con_type(e)
        return ty, ctor, e[4][1]

    def _render_outcome(self, e, env, ctx):
        """con(<B>Outcome, [state, vars, emits, timers, sequence, ignored])
        -> Outcome::to(...)/Outcome::ignore(...) builder expression."""
        _ty, _ctor, args = self._con_parts(e)
        if len(args) != 6:
            raise FE.Refuse(f"Outcome con with {len(args)} args")
        state_e, vars_e, emits_e, timers_e, seq_e, ignored_e = args
        emits = self._unwrap_array(emits_e)
        timers = self._unwrap_array(timers_e)
        seq = self._unwrap_array(seq_e)
        ignored = (ignored_e[0] == "lit" and ignored_e[1][0] == "call"
                   and ignored_e[1][1] == "bool" and ignored_e[1][2]
                   and ignored_e[1][2][0] == ("var", "true"))
        self.outcome_leaves += 1
        # transition naming for checked arithmetic inside this leaf
        ctx2 = dict(ctx)
        pair = self.pair_transitions(ctx2)
        ordinal = self.leaf_counts[(ctx2.get("state_id"), ctx2.get("event_id"))]
        if not ignored:
            self.leaf_counts[(ctx2.get("state_id"), ctx2.get("event_id"))] += 1
            if ordinal < len(pair):
                ctx2["transition"] = pair[ordinal]
        state_r = self.render(state_e, env, self.adt_ty(self.P + "State"), ctx2)
        vars_r = self.render(vars_e, env, self.adt_ty(self.P + "Vars"), ctx2)
        if ignored:
            self.ignore_leaves += 1
            if emits or timers or seq:
                raise FE.Refuse("ignored Outcome with non-empty effects")
            return f"Outcome::ignore({state_r}, {vars_r})"
        out = f"Outcome::to({state_r}, {vars_r})"
        for s in seq:
            _t, ctor, sargs = self._con_parts(s)
            if ctor not in ("Emit", "Timer"):
                raise FE.Refuse(f"EffectRef ctor {ctor}")
            idx_expr = sargs[0]
            if idx_expr[0] != "lit":
                raise FE.Refuse("EffectRef index not a literal")
            inner = idx_expr[1]
            idx = int(inner[2][0][1])
            if ctor == "Emit":
                out += self._emit_call(emits[idx], env, ctx2)
            else:
                out += self._timer_call(timers[idx], env, ctx2)
        if not seq:
            # effects without a sequence: emit then timer order (backend
            # Outcome::effects fallback); not expected in this corpus.
            for em in emits:
                out += self._emit_call(em, env, ctx2)
            for tm in timers:
                out += self._timer_call(tm, env, ctx2)
        return out

    def _emit_call(self, e, env, ctx):
        _ty, ctor, args = self._con_parts(e)
        if len(args) != 4:
            raise FE.Refuse(f"Emit con with {len(args)} args")
        receiver_e, delivery_e, event_e, after_e = args
        _rt, rctor, rargs = self._con_parts(receiver_e)
        if rctor != "Receiver":
            raise FE.Refuse(f"Emit receiver ctor {rctor}")
        raw = self._str_lit_value(rargs[0], env, ctx)
        receiver = FE.esc_str(raw) if raw is not None else \
            self.render(rargs[0], env, FE.STR, ctx)
        _dt, dctor, _dargs = self._con_parts(delivery_e)
        delivery = f"Delivery::{dctor}"
        event_r = self.render(event_e, env, self.adt_ty(self.P + "Emitted"), ctx)
        _ot, octor, oargs = self._con_parts(after_e)
        if octor == "None":
            return f".emit({receiver}, {delivery}, {event_r})"
        if octor == "Some":
            ms = self.render(oargs[0], env, ("intkind", "u64"), ctx)
            return (f".emit_after({receiver}, {delivery}, {event_r}, "
                    f"Duration::from_millis({ms}))")
        raise FE.Refuse(f"Emit after ctor {octor}")

    def _timer_call(self, e, env, ctx):
        _ty, ctor, args = self._con_parts(e)
        if ctor == "Set":
            if len(args) != 3:
                raise FE.Refuse(f"TimerCommand::Set with {len(args)} args")
            name_e, after_e, event_e = args
            raw = self._str_lit_value(name_e, env, ctx)
            name = FE.esc_str(raw) if raw is not None else \
                self.render(name_e, env, FE.STR, ctx)
            after = self.render(after_e, env, ("intkind", "u64"), ctx)
            event_r = self.render(event_e, env, self.adt_ty(self.P + "Event"), ctx)
            return (f".set_timer({name}, Duration::from_millis({after}), "
                    f"{event_r})")
        if ctor == "Cancel":
            raw = self._str_lit_value(args[0], env, ctx)
            name = FE.esc_str(raw) if raw is not None else \
                self.render(args[0], env, FE.STR, ctx)
            return f".cancel_timer({name})"
        raise FE.Refuse(f"TimerCommand ctor {ctor}")

    # constructors ---------------------------------------------------------------
    def _con(self, e, env, want, ctx):
        ty, ctor, args = self.con_type(e)
        short = adt_short(ty[1]) if ty[0] == "adt" else "?"
        full = ty[1] if ty[0] == "adt" else "?"
        # StepResult
        if short == self.P + "StepResult":
            if ctor == "Ok":
                arg = args[0]
                if arg[0] == "con":
                    aty, _ac, _aa = self.con_type(arg)
                    if adt_short(aty[1]) == self.P + "Outcome":
                        return f"Ok({self._render_outcome(arg, env, ctx)})"
                return f"Ok({self.render(arg, env, want, ctx)})"
            if ctor == "Err":
                return f"Err({self.render(args[0], env, None, ctx)})"
            raise FE.Refuse(f"StepResult ctor {ctor}")
        if short == self.P + "Outcome":
            return self._render_outcome(e, env, ctx)
        if short == "MachineStepError":
            if ctor == "Rejected":
                return f"StepError::Rejected({self.render(args[0], env, FE.STR, ctx)})"
            if ctor == "Terminal":
                return (f"StepError::Terminal {{ state: "
                        f"{self.render(args[0], env, FE.STR, ctx)} }}")
            if ctor == "NoTransition":
                return (f"StepError::NoTransition {{ state: "
                        f"{self.render(args[0], env, FE.STR, ctx)}, event: "
                        f"{self.render(args[1], env, FE.STR, ctx)} }}")
            raise FE.Refuse(f"MachineStepError ctor {ctor}")
        if short == self.P + "Emit":
            # generic construction (outside an Outcome bundle)
            _rt, _rc, rargs = self._con_parts(args[0])
            raw = self._str_lit_value(rargs[0], env, ctx)
            receiver = FE.esc_str(raw) if raw is not None else \
                self.render(rargs[0], env, FE.STR, ctx)
            _dt, dctor, _da = self._con_parts(args[1])
            event_r = self.render(args[2], env, self.adt_ty(self.P + "Emitted"), ctx)
            _ot, octor, oargs = self._con_parts(args[3])
            after = "None" if octor == "None" else \
                f"Some(Duration::from_millis({self.render(oargs[0], env, ('intkind', 'u64'), ctx)}))"
            return (f"strata_runtime::Emit {{ receiver: "
                    f"strata_runtime::Receiver::new({receiver}), "
                    f"delivery: Delivery::{dctor}, event: {event_r}, "
                    f"after: {after} }}")
        if short == self.P + "TimerCommand":
            if ctor == "Set":
                raw = self._str_lit_value(args[0], env, ctx)
                name = FE.esc_str(raw) if raw is not None else \
                    self.render(args[0], env, FE.STR, ctx)
                after = self.render(args[1], env, ("intkind", "u64"), ctx)
                event_r = self.render(args[2], env, self.adt_ty(self.P + "Event"), ctx)
                return (f"strata_runtime::TimerCommand::Set {{ name: {name}.to_string(), "
                        f"after: Duration::from_millis({after}), event: {event_r} }}")
            return (f"strata_runtime::TimerCommand::Cancel {{ name: "
                    f"{self.render(args[0], env, FE.STR, ctx)}.to_string() }}")
        if short == self.P + "EffectRef":
            idx = self.render(args[0], env, ("intkind", "u64"), ctx)
            return f"strata_runtime::EffectRef::{ctor}(({idx}) as usize)"
        if short == "Receiver":
            return (f"strata_runtime::Receiver::new("
                    f"{self.render(args[0], env, FE.STR, ctx)})")
        if short == "Delivery":
            return f"Delivery::{ctor}"
        if short == self.P + "State":
            return f"State::{TE.ident_str(self._pascal(ctor))}"
        if short in (self.P + "Event", self.P + "Emitted"):
            enum_name = "Event" if short == self.P + "Event" else "Emitted"
            arg = self.render(args[0], env, None, ctx) if args else "()"
            return f"{enum_name}::{TE.ident_str(self._pascal(ctor))}({arg})"
        if short == self.P + "Vars":
            parts = []
            for i, (fname, fty, _te) in enumerate(self.b["vars"]):
                if i < len(args):
                    av = self.render(args[i], env, fty, ctx)
                else:
                    av = "None"
                parts.append(f"{TE.ident_str(TE.snake(fname))}: {av}")
            return "Vars { " + ", ".join(parts) + " }"
        if short in self.payload_shorts:
            pinfo = self.spec.payload_by_name[short]
            if not pinfo["fields"]:
                return f"{short} {{}}"
            parts = []
            for i, (fname, fty) in enumerate(pinfo["fields"]):
                av = self.render(args[i], env, fty, ctx) if i < len(args) else "None"
                parts.append(f"{TE.ident_str(TE.snake(fname))}: {av}")
            return f"{short} {{ " + ", ".join(parts) + " }"
        if short == "Timestamp":
            return f"prelude::Timestamp({self.render(args[0], env, ('intkind', 'i64'), ctx)})"
        if short == "DurationMs":
            return f"prelude::DurationMs({self.render(args[0], env, ('intkind', 'u64'), ctx)})"
        if full == "std.Option":
            if ctor == "None":
                return "None"
            return f"Some({self.render(args[0], env, want[1] if want and want[0] == 'option' else None, ctx)})"
        if short == "Result":
            return f"{ctor}({self.render(args[0], env, None, ctx)})"
        # types::* by G1c rust shape
        decl = self.spec.fe_decls.get(short)
        rd = self.spec.rust_decls.get(short)
        if decl is None or rd is None:
            raise FE.Refuse(f"con of undeclared type {short}")
        if rd["kind"] == "struct":
            if rd.get("tuple_fields"):
                a0 = self.render(args[0], env, decl[0][1][0][1], ctx) if args else "()"
                return f"types::{short}({a0})"
            parts = []
            for i, ((rname, _rt), (fn_, fty)) in enumerate(
                    zip(rd["fields"], decl[0][1])):
                av = self.render(args[i], env, fty, ctx) if i < len(args) else "None"
                parts.append(f"{rname}: {av}")
            return f"types::{short} {{ " + ", ".join(parts) + " }"
        # enum variant: zip native variant by name order with rust variants
        for (nv, nfields), (rv, shape, rfields) in zip(decl, rd["variants"]):
            if nv == ctor or self._pascal(nv) == self._pascal(ctor):
                if shape == "unit":
                    return f"types::{short}::{rv}"
                if shape == "tuple":
                    rendered = ", ".join(
                        self.render(a, env, fty, ctx)
                        for a, (_fn, fty) in zip(args, nfields))
                    return f"types::{short}::{rv}({rendered})"
                parts = []
                for i, (((_rn, _rt), (fn_, fty))) in enumerate(
                        zip(rfields, nfields)):
                    av = self.render(args[i], env, fty, ctx) if i < len(args) else "None"
                    parts.append(f"{_rn}: {av}")
                return f"types::{short}::{rv} {{ " + ", ".join(parts) + " }"
        raise FE.Refuse(f"con variant {ctor} not in types::{short}")

    # prims / applications ---------------------------------------------------------
    def _prim(self, e, env, want, ctx):
        name, sargs = self.prim_spec(e)
        args = e[2]

        def sty(i):
            return FE.to_ty(sargs[i], "strata.types") if i < len(sargs) else FE.UNKNOWN

        if name == "boolNot":
            return f"!({self.render(args[0], env, FE.BOOL, ctx)})"
        if name in ("strEq", "intEq", "intLt", "intLe", "strLt"):
            sym = {"strEq": "==", "intEq": "==", "intLt": "<",
                   "intLe": "<=", "strLt": "<"}[name]
            ot = self.infer(args[0], env)
            return (f"({self.render(args[0], env, ot, ctx)}) {sym} "
                    f"({self.render(args[1], env, ot, ctx)})")
        if name in ("intAdd", "intSub", "intMul", "intDiv", "intMod"):
            meth = {"intAdd": "add", "intSub": "sub", "intMul": "mul",
                    "intDiv": "div", "intMod": "rem"}[name]
            return self._checked(args, FE.INT, meth, env, ctx)
        if name == "iBin":
            opw = sargs[0][1] if sargs and sargs[0][0] == "var" else "?"
            if opw not in self.IBIN:
                raise FE.Refuse(f"iBin operation {opw}")
            return self._checked(args, sty(1), self.IBIN[opw], env, ctx)
        if name == "iCmp":
            opw = sargs[0][1] if sargs and sargs[0][0] == "var" else "lt"
            if opw not in self.ICMP:
                raise FE.Refuse(f"iCmp operation {opw}")
            ty = sty(1)
            return (f"({self.render(args[0], env, ty, ctx)}) "
                    f"{self.ICMP[opw]} ({self.render(args[1], env, ty, ctx)})")
        if name == "arrEmpty":
            ety = sty(0)
            return f"Vec::<{self._rust_ty_bundle(ety)}>::new()"
        if name == "arrPush":
            at = self.infer(args[0], env)
            elem = at[1] if at[0] in ("array", "set") else FE.UNKNOWN
            return (f"{{ let mut __v = {self.render(args[0], env, at, ctx)}; "
                    f"__v.push({self.render(args[1], env, elem, ctx)}); __v }}")
        raise FE.Refuse(f"prim {name} not in the machine-step subset")

    def _rust_ty_bundle(self, ty):
        if ty[0] != "adt":
            return self.spec.rust_ty_fe(ty)
        short = adt_short(ty[1])
        if short == self.P + "Emit":
            return "strata_runtime::Emit<Emitted>"
        if short == self.P + "TimerCommand":
            return "strata_runtime::TimerCommand<Event>"
        if short == self.P + "EffectRef":
            return "strata_runtime::EffectRef"
        if short == self.P + "Outcome":
            return "Outcome<Self>"
        if short in ("State", "Vars", "Event", "Emitted") or short in self.local_types:
            return short[len(self.P):] if short.startswith(self.P) else short
        if short in self.payload_shorts:
            return short
        return self.spec.rust_ty_fe(ty)

    def _checked(self, args, ty, meth, env, ctx):
        """checked_<meth> with the safe-integer filter for u64/i64 kinds
        (2^53-1 bound, as the oracle's spec-expr layer applies) and the
        Rejected mapping `overflow(transition)` (REPORT §3.4)."""
        self.used_overflow = True
        a = self.render(args[0], env, ty, ctx)
        b = self.render(args[1], env, ty, ctx)
        filt = ""
        if ty == ("intkind", "u64"):
            filt = ".filter(|__v| *__v <= 9007199254740991u64)"
        elif ty == ("intkind", "i64"):
            filt = (".filter(|__v| (-9007199254740991i64"
                    "..=9007199254740991i64).contains(__v))")
        transition = self.transition_for(ctx)
        return (f"({a}).checked_{meth}({b}){filt}"
                f".ok_or(overflow({FE.esc_str(transition)}))?")

    def _app(self, e, env, want, ctx):
        head, args = FE.Programme.collect_spine(e)
        if head[0] == "eq":
            ty_node = head[1]
            ty = FE.to_ty(ty_node, "strata.types")
            return (f"({self.render(args[0], env, ty, ctx)}) == "
                    f"({self.render(args[1], env, ty, ctx)})")
        raise FE.Refuse(f"app of {head!r} in step body")

    # -- transition annotation for overflow() names ---------------------------
    # The native body loses transition names at checked-arithmetic sites
    # (they sit in `let` bindings for the next Vars, or in guards). This
    # pass walks the body in render order tracking (state, event) from the
    # State/Event cases and the transition from ite arms / Outcome leaves
    # (ordinal among the pair's transitions in the step-def note), and wraps
    # each iBin prim as ('primT', transition_id_or_None, prim_node).
    @staticmethod
    def _outcome_ignored(args):
        if len(args) != 6:
            return False
        e = args[5]
        return (e[0] == "lit" and e[1][0] == "call" and e[1][1] == "bool"
                and e[1][2] and e[1][2][0] == ("var", "true"))

    def _leaf_transition(self, ctx, counters):
        pair = self.pair_transitions(ctx)
        key = (ctx.get("state_id"), ctx.get("event_id"))
        ordinal = counters.get(key, 0)
        counters[key] = ordinal + 1
        return pair[ordinal] if ordinal < len(pair) else None

    def _first_leaf_transition(self, e, ctx, env, counters):
        """Transition of the first non-ignored Outcome leaf in `e` (render
        order), simulating the annotation walk on a counters copy."""
        counters = dict(counters)
        k = e[0] if isinstance(e, tuple) and e else None
        if k == "case":
            sty = self.infer(e[1], env)
            cases = self.match_cases(sty)
            short = adt_short(sty[1]) if sty[0] == "adt" else ""
            for idx, ((binders, body), case) in enumerate(zip(e[2], cases)):
                env2 = dict(env)
                for bn, bt in zip(binders, case["fields"]):
                    env2[bn] = bt
                ctx2 = dict(ctx)
                if short == self.P + "State":
                    ctx2["state_id"] = self.b["state_ids"][idx] \
                        if idx < len(self.b["state_ids"]) else None
                    ctx2["transition"] = None
                elif short == self.P + "Event":
                    evs = self.b["received"]
                    ctx2["event_id"] = evs[idx]["event_id"] if idx < len(evs) else None
                    ctx2["transition"] = None
                r = self._first_leaf_transition(body, ctx2, env2, counters)
                if r is not None:
                    return r
                # counters advanced by the simulation; keep them local
            return None
        if k == "ite":
            pair = self.pair_transitions(ctx)
            for i, (_c, t) in enumerate(e[1]):
                ctx2 = dict(ctx)
                if not ctx2.get("transition") and i < len(pair):
                    ctx2["transition"] = pair[i]
                r = self._first_leaf_transition(t, ctx2, env, counters)
                if r is not None:
                    return r
            ctx2 = dict(ctx)
            if not ctx2.get("transition"):
                if len(e[1]) < len(pair):
                    ctx2["transition"] = pair[len(e[1])]
                elif pair:
                    ctx2["transition"] = pair[-1]
            return self._first_leaf_transition(e[2], ctx2, env, counters)
        if k == "let":
            vt = self.infer(e[2], env)
            env2 = dict(env)
            env2[e[1]] = vt
            return self._first_leaf_transition(e[3], ctx, env2, counters)
        if k == "seq":
            return (self._first_leaf_transition(e[1], ctx, env, counters)
                    or self._first_leaf_transition(e[2], ctx, env, counters))
        if k == "con":
            ty, _ctor, args = self.con_type(e)
            if ty[0] == "adt" and adt_short(ty[1]) == self.P + "Outcome" \
                    and not self._outcome_ignored(args):
                return self._leaf_transition(ctx, counters) \
                    or ctx.get("transition")
            for a in args:
                r = self._first_leaf_transition(a, ctx, env, counters)
                if r is not None:
                    return r
            return None
        if isinstance(e, tuple):
            for x in e[1:]:
                if isinstance(x, (tuple, list)):
                    r = self._first_leaf_transition(x, ctx, env, counters)
                    if r is not None:
                        return r
            return None
        if isinstance(e, list):
            for x in e:
                r = self._first_leaf_transition(x, ctx, env, counters)
                if r is not None:
                    return r
        return None

    def _annotate(self, e, ctx, env, counters):
        if isinstance(e, list):
            return [self._annotate(x, ctx, env, counters) for x in e]
        if not isinstance(e, tuple) or not e or not isinstance(e[0], str):
            if isinstance(e, tuple):
                return tuple(self._annotate(x, ctx, env, counters) for x in e)
            return e
        k = e[0]
        if k in ("var", "str", "num", "atom", "unit", "lit"):
            return e
        if k == "case":
            sty = self.infer(e[1], env)
            cases = self.match_cases(sty)
            scrut = self._annotate(e[1], ctx, env, counters)
            short = adt_short(sty[1]) if sty[0] == "adt" else ""
            arms = []
            for idx, ((binders, body), case) in enumerate(zip(e[2], cases)):
                env2 = dict(env)
                for bn, bt in zip(binders, case["fields"]):
                    env2[bn] = bt
                ctx2 = dict(ctx)
                if short == self.P + "State":
                    ctx2["state_id"] = self.b["state_ids"][idx] \
                        if idx < len(self.b["state_ids"]) else None
                    ctx2["transition"] = None
                elif short == self.P + "Event":
                    evs = self.b["received"]
                    ctx2["event_id"] = evs[idx]["event_id"] if idx < len(evs) else None
                    ctx2["transition"] = None
                arms.append((binders, self._annotate(body, ctx2, env2, counters)))
            return ("case", scrut, arms)
        if k == "ite":
            pair = self.pair_transitions(ctx)
            out_arms = []
            for i, (c, t) in enumerate(e[1]):
                ctx2 = dict(ctx)
                if not ctx2.get("transition") and i < len(pair):
                    ctx2["transition"] = pair[i]
                out_arms.append((self._annotate(c, ctx2, env, counters),
                                 self._annotate(t, ctx2, env, counters)))
            ctxe = dict(ctx)
            if not ctxe.get("transition"):
                if len(e[1]) < len(pair):
                    ctxe["transition"] = pair[len(e[1])]
                elif pair:
                    ctxe["transition"] = pair[-1]
            return ("ite", out_arms, self._annotate(e[2], ctxe, env, counters))
        if k == "let":
            vt = self.infer(e[2], env)
            env2 = dict(env)
            env2[e[1]] = vt
            tid = self._first_leaf_transition(e[3], ctx, env2, counters) \
                or ctx.get("transition")
            ctxv = dict(ctx)
            if tid:
                ctxv["transition"] = tid
            return ("let", e[1],
                    self._annotate(e[2], ctxv, env, counters),
                    self._annotate(e[3], ctx, env2, counters))
        if k == "con":
            ty, _ctor, args = self.con_type(e)
            ctx2 = dict(ctx)
            if ty[0] == "adt" and adt_short(ty[1]) == self.P + "Outcome" \
                    and not self._outcome_ignored(args):
                tid = self._leaf_transition(ctx2, counters)
                if tid:
                    ctx2["transition"] = tid
            return ("con", e[1], e[2], e[3],
                    ("list", [self._annotate(a, ctx2, env, counters) for a in args]))
        if k == "prim":
            name, _sargs = self.prim_spec(e)
            ann_args = [self._annotate(a, ctx, env, counters) for a in e[2]]
            node = ("prim", e[1], ann_args)
            if name == "iBin":
                return ("primT", ctx.get("transition"), node)
            return node
        # generic recursion (seq, call/app, eq/cmp wrappers, ...)
        out = [e[0]]
        for x in e[1:]:
            out.append(self._annotate(x, ctx, env, counters))
        return tuple(out)

    def render_step(self):
        ast = self.b["step"]["ast"]
        binders = self.b["step"]["binders"]     # [State1, Vars2, Event3, Now4]
        self.now_name = binders[3]
        env = {
            binders[0]: self.adt_ty(self.P + "State"),
            binders[1]: self.adt_ty(self.P + "Vars"),
            binders[2]: self.adt_ty(self.P + "Event"),
            binders[3]: self.adt_ty("Timestamp"),
        }
        uses_now = self._uses_var(ast, binders[3])
        annotated = self._annotate(ast, {}, env, {})
        body = self.render(annotated, env, None, {})
        return body, uses_now

    @staticmethod
    def _uses_var(e, name):
        if isinstance(e, list):
            return any(StepRenderer._uses_var(x, name) for x in e)
        if not isinstance(e, tuple):
            return False
        if e and e[0] == "var" and len(e) > 1 and e[1] == name:
            return True
        # walk every element: arm tuples are (binders, body) / (cond, then),
        # whose first element is itself a node
        return any(StepRenderer._uses_var(x, name) for x in e)


# --------------------------------------------------------------------------
# literals for `initial` / from_record defaults

def render_literal(spec, value, ty):
    """A JSON initial value as a Rust value of FE type `ty` (backend
    machines.rs `literal`, scalar fragment)."""
    if ty[0] == "option":
        if value is None:
            return "None"
        return f"Some({render_literal(spec, value, ty[1])})"
    if ty == FE.BOOL:
        if not isinstance(value, bool):
            raise RefuseM("LITERAL", f"bool initial {value!r}")
        return "true" if value else "false"
    if ty[0] == "intkind":
        if not isinstance(value, int) or isinstance(value, bool):
            raise RefuseM("LITERAL", f"int initial {value!r}")
        return f"{value}{ty[1]}"
    if ty == FE.INT:
        return f"{value}i64"
    if ty == FE.STR:
        if not isinstance(value, str):
            raise RefuseM("LITERAL", f"str initial {value!r}")
        return f"String::from({FE.esc_str(value)})"
    if ty[0] == "adt":
        short = adt_short(ty[1])
        if short == "Timestamp":
            return f"prelude::Timestamp({value}i64)"
        if short == "DurationMs":
            return f"prelude::DurationMs({value}u64)"
        decl = spec.fe_decls.get(short)
        if decl and len(decl) == 1 and len(decl[0][1]) == 1:
            inner = decl[0][1][0][1]
            return f"types::{short}({render_literal(spec, value, inner)})"
        raise RefuseM("LITERAL", f"initial {value!r} for ADT {short}")
    raise RefuseM("LITERAL", f"initial {value!r} for type {FE.ty_text(ty)}")


# --------------------------------------------------------------------------
# storage conversion (from_record / to_record / key / state field)

class StoragePlan:
    pass


def plan_storage(spec, b):
    """Mirrors backend machines.rs storage() (lines 1170-1462) over native
    facts: storage JSON from the unit note, record fields from 02-records,
    variable types/initials from 05. Raises RefuseM on the backend's
    refusal conditions (whole machine skipped, named in the census)."""
    unit = b["unit"]
    storage = unit["storage"] or {}
    instances = unit["instances"]
    plan = StoragePlan()
    plan.storage = storage
    plan.instances = instances
    plan.creates = bool(storage.get("creates"))
    record_id = storage.get("record")
    record = spec.record_by_id.get(record_id) if record_id else None
    if record is None:
        raise RefuseM("STORAGE", f"{b['id']}: record {record_id!r} not in 02-records")
    plan.record = record
    # key: storage.key (str | list) or instances {key, storedIn}; whole key
    key_spec = storage.get("key")
    if key_spec is None and instances:
        key_spec = instances.get("key")
    if isinstance(key_spec, str):
        key_spec = [key_spec]
    if not key_spec:
        raise RefuseM("STORAGE", f"{b['id']}: no record key")
    key_fields = []
    for k in key_spec:
        f = spec.record_field_by_spec(record, k)
        if f is None:
            raise RefuseM("STORAGE", f"{b['id']}: key field {k} not in record")
        key_fields.append(f)
    if list(key_spec) != list(record["keys"]):
        raise RefuseM("KEY_WHOLE", f"{b['id']}: key {key_spec} != record key {record['keys']}")
    plan.key_spec = key_spec
    plan.key_fields = key_fields
    # held vars
    explicit = storage.get("fields") or {}
    owned = {}   # decl_name -> description
    for kf, ks in zip(key_fields, key_spec):
        owned[kf["decl_name"]] = "the key"
    held = []    # (var_name, fe_ty, record_field, fit) fit=(kind, optional, base_ty)
    for (vname, vty, _te) in b["vars"]:
        f_spec = explicit.get(vname, vname)
        f = spec.record_field_by_spec(record, f_spec)
        if f is None:
            raise RefuseM("VARIABLE_UNMAPPED",
                          f"{b['id']}: variable {vname} held in no field "
                          f"(record has no {f_spec!r}, storage.fields does not map it)")
        if f["decl_name"] in owned:
            raise RefuseM("FIELD_UNKNOWN",
                          f"{b['id']}: field {f['decl_name']} already holds "
                          f"{owned[f['decl_name']]}, variable {vname} cannot")
        owned[f["decl_name"]] = f'variable "{vname}"'
        fit = _fit(spec, vty, f)
        if fit is None:
            raise RefuseM("FIELD_TYPE",
                          f"{b['id']}: variable {vname} ({FE.ty_text(vty)}) does not fit "
                          f"field {f['decl_name']} ({FE.ty_text(f['fe_ty'])})")
        held.append({"var": vname, "ty": vty, "field": f, "fit": fit})
    plan.held = held
    plan.owned = owned
    # state field
    state_field_spec = storage.get("state", "state")
    state_values = storage.get("stateValues")
    state_decl = spec.record_field_by_spec(record, state_field_spec)
    stores_state = ("state" in storage or "stateValues" in storage
                    or len(b["state_ids"]) > 1
                    or (state_decl is not None
                        and state_decl["decl_name"] not in owned))
    plan.state_code = ("Unstored", None)
    plan.state_field = None
    if stores_state:
        if state_decl is None:
            raise RefuseM("STATE_FIELD",
                          f"{b['id']}: record {record_id} has no field "
                          f"{state_field_spec!r} to hold the state")
        if state_decl["decl_name"] in owned:
            raise RefuseM("STATE_FIELD",
                          f"{b['id']}: state field held by {owned[state_decl['decl_name']]}")
        plan.state_field = state_decl
        plan.state_code = _state_storage(spec, b, state_decl, state_values)
    # creates-unfilled
    if plan.creates:
        for f in record["fields"]:
            if field_optional(f["fe_ty"]):
                continue
            if f["decl_name"] in owned:
                continue
            if plan.state_field is not None and f["decl_name"] == plan.state_field["decl_name"]:
                continue
            raise RefuseM("CREATES_UNFILLED",
                          f"{b['id']}: creates records of {record_id} but required "
                          f"field {f['decl_name']} is unfilled")
    return plan


def _fit(spec, var_ty, field):
    """backend fit(): how a variable of `var_ty` is held in record `field`.
    Returns ('option',) | ('same', optional) | ('declared', optional, base)
    or None."""
    fty = field["fe_ty"]
    optional = field_optional(fty)
    base = strip_one_option(fty)
    if var_ty[0] == "option":
        inner = var_ty[1]
        if optional and base == inner:
            return ("option",)
        return None
    if base == var_ty:
        return ("same", optional)
    # declared: field base is a declared newtype whose representation is var_ty
    if base[0] == "adt":
        short = adt_short(base[1])
        decl = spec.fe_decls.get(short)
        rd = spec.rust_decls.get(short)
        if decl and rd and rd["kind"] == "struct" and rd.get("tuple_fields"):
            inner = decl[0][1][0][1] if decl[0][1] else None
            if inner is not None and inner == var_ty:
                return ("declared", optional, base)
    return None


def _state_storage(spec, b, state_decl, state_values):
    """backend state_storage(): ('Ids',) | ('Strings', [(variant, value)])
    | ('Enum', base_short, [(variant, rust_variant)], partial)."""
    fty = state_decl["fe_ty"]
    if field_optional(fty):
        raise RefuseM("STATE_FIELD", f"{b['id']}: state field is optional")
    base = strip_one_option(fty)
    stored = []
    for sid in b["state_ids"]:
        if state_values and sid in state_values:
            stored.append(state_values[sid])
        else:
            stored.append(sid)
    if len(set(stored)) != len(stored):
        raise RefuseM("STATE_FIELD", f"{b['id']}: two states stored as one value")
    variants = [TE.pascal(v) for v in b["state_variants"]]
    if base == FE.STR:
        if state_values is None:
            return ("Ids", None)
        return ("Strings", list(zip(variants, stored)))
    if base[0] == "adt":
        short = adt_short(base[1])
        wires = spec.enum_wires.get(short)
        rd = spec.rust_decls.get(short)
        if wires and rd and rd.get("string_enum"):
            wire_to_variant = {w: v for v, w in wires.items()}
            pairs = []
            for variant, value in zip(variants, stored):
                if value not in wire_to_variant:
                    raise RefuseM("STATE_FIELD",
                                  f"{b['id']}: state value {value!r} not in enum {short}")
                pairs.append((variant, wire_to_variant[value]))
            partial = len(wires) > len(stored)
            return ("Enum", short, pairs, partial)
    raise RefuseM("STATE_FIELD",
                  f"{b['id']}: state field type {FE.ty_text(base)} is neither string nor enum")


def _state_write(plan, b):
    kind = plan.state_code[0]
    if kind == "Ids":
        return "state.id().to_string()"
    if kind == "Strings":
        pairs = plan.state_code[1]
        arms = ", ".join(f'State::{TE.ident_str(v)} => {FE.esc_str(val)}'
                         for v, val in pairs)
        return f"match state {{ {arms} }}.to_string()"
    if kind == "Enum":
        _k, short, pairs, _partial = plan.state_code
        arms = ", ".join(f"State::{TE.ident_str(v)} => types::{short}::{rv}"
                         for v, rv in pairs)
        return f"match state {{ {arms} }}"
    return None


def _state_read(plan, b):
    kind = plan.state_code[0]
    msg = f"{{:?}} is not a state of machine `{b['id']}`"
    if kind == "Unstored":
        only = TE.pascal(b["state_variants"][0]) if b["state_variants"] else ""
        return [f"let state = State::{TE.ident_str(only)};"]
    rf = TE.ident_str(TE.snake(plan.state_field["decl_name"]))
    if kind == "Ids":
        return [f"let state = State::from_id(&record.{rf}).ok_or_else(|| "
                f"RecordError(format!({FE.esc_str(msg)}, record.{rf})))?;"]
    if kind == "Strings":
        pairs = plan.state_code[1]
        arms = [f"{FE.esc_str(val)} => State::{TE.ident_str(v)}" for v, val in pairs]
        arms.append(f'other => {{ return Err(RecordError(format!('
                    f'"{{other:?}} is not a state of machine `{b["id"]}`"))); }}')
        return [f"let state = match record.{rf}.as_str() {{ " + ", ".join(arms) + " };"]
    if kind == "Enum":
        _k, short, pairs, partial = plan.state_code
        arms = [f"types::{short}::{rv} => State::{TE.ident_str(v)}" for v, rv in pairs]
        if partial:
            arms.append(f'other => {{ return Err(RecordError(format!('
                        f'"{{other:?}} is not a state of machine `{b["id"]}`"))); }}')
        return [f"let state = match &record.{rf} {{ " + ", ".join(arms) + " };"]
    raise RefuseM("STATE_FIELD", f"{b['id']}: bad state code {kind}")


def storage_code(spec, b, plan):
    """(key_ty_text, key_doc_field, read_state_lines, from_fields,
    to_fields, creates, uses_previous, uses_state, reads_record,
    max_instances_text, singleton_text)"""
    record = plan.record
    record_ty = TE.pascal(record["id"])
    # key type
    key_tys = []
    for kf in plan.key_fields:
        key_tys.append(spec.rust_ty_fe(kf["fe_ty"]))
    key_ty = key_tys[0] if len(key_tys) == 1 else "(" + ", ".join(key_tys) + ")"
    held_by_decl = {h["field"]["decl_name"]: h for h in plan.held}
    # from_fields
    from_fields = []
    for h in plan.held:
        rf = TE.ident_str(TE.snake(h["field"]["decl_name"]))
        vf = TE.ident_str(TE.snake(h["var"]))
        fit = h["fit"]
        if fit[0] == "option":
            expr = f"record.{rf}" + ("" if spec.is_copy_fe(h["ty"]) else ".clone()")
        elif fit[0] == "same" and not fit[1]:
            expr = f"record.{rf}" + ("" if spec.is_copy_fe(h["ty"]) else ".clone()")
        elif fit[0] == "same" and fit[1]:
            initial = render_literal(spec, b["initials"][h["var"]], h["ty"]) \
                if h["var"] in b["initials"] else "Default::default()"
            some_arm = "*v" if spec.is_copy_fe(h["ty"]) else "v.clone()"
            expr = (f"match &record.{rf} {{ Some(v) => {some_arm}, "
                    f"None => {initial} }}")
        elif fit[0] == "declared":
            _k, optional, base = fit
            def inner(base_expr):
                return f"{base_expr}.0" + ("" if spec.is_copy_fe(h["ty"]) else ".clone()")
            if not optional:
                expr = inner(f"record.{rf}")
            else:
                initial = render_literal(spec, b["initials"][h["var"]], h["ty"]) \
                    if h["var"] in b["initials"] else "Default::default()"
                expr = (f"match &record.{rf} {{ Some(v) => {inner('v')}, "
                        f"None => {initial} }}")
        else:
            raise RefuseM("INTERNAL", f"bad fit {fit}")
        from_fields.append(f"{vf}: {expr}")
    # to_fields
    to_fields = []
    uses_previous = False
    uses_state = False
    for f in record["fields"]:
        rf = TE.ident_str(TE.snake(f["decl_name"]))
        # key?
        if f in plan.key_fields:
            at = plan.key_fields.index(f)
            copy = spec.is_copy_fe(strip_one_option(f["fe_ty"])) \
                and not field_optional(f["fe_ty"])
            if len(plan.key_fields) == 1:
                value = "*key" if copy else "key.clone()"
            else:
                value = f"key.{at}" if copy else f"key.{at}.clone()"
        elif plan.state_field is not None and f["decl_name"] == plan.state_field["decl_name"]:
            uses_state = True
            value = _state_write(plan, b)
        elif f["decl_name"] in held_by_decl:
            h = held_by_decl[f["decl_name"]]
            vf = TE.ident_str(TE.snake(h["var"]))
            value = f"vars.{vf}" if spec.is_copy_fe(h["ty"]) else f"vars.{vf}.clone()"
            fit = h["fit"]
            if fit[0] == "declared":
                _k, optional, base = fit
                bshort = adt_short(base[1])
                value = f"types::{bshort}({value})"
                if optional:
                    value = f"Some({value})"
            elif fit[0] == "same" and fit[1]:
                value = f"Some({value})"
        else:
            uses_previous = True
            fcopy = spec.is_copy_fe(f["fe_ty"])
            if not plan.creates:
                value = f"previous.{rf}" if fcopy else f"previous.{rf}.clone()"
            else:
                value = (f"previous.and_then(|p| p.{rf})" if fcopy
                         else f"previous.and_then(|p| p.{rf}.clone())")
        to_fields.append(f"{rf}: {value}")
    reads_record = bool(plan.held) or plan.state_code[0] != "Unstored"
    # MAX_INSTANCES / SINGLETON_KEY (backend machines.rs:2244-2266, 2319-2327)
    max_text = ""
    if plan.instances and plan.instances.get("max") is not None and plan.creates:
        max_text = (f"        const MAX_INSTANCES: Option<u64> = "
                    f"Some({plan.instances['max']}u64);\n")
    singleton_text = ""
    if plan.creates and not (plan.instances and plan.instances.get("key")):
        j = _singleton_key_json(spec, plan, b)
        if j is None:
            raise RefuseM("SINGLETON_KEY",
                          f"{b['id']}: creating unkeyed machine, key has no fixed value")
        singleton_text = (f"        const SINGLETON_KEY: Option<&'static str> = "
                          f"Some({FE.esc_str(j)});\n")
    return {
        "record_ty": record_ty, "key_ty": key_ty,
        "key_field_doc": "`, `".join(plan.key_spec),
        "read_state": _state_read(plan, b),
        "from_fields": from_fields, "to_fields": to_fields,
        "creates": plan.creates, "uses_previous": uses_previous,
        "uses_state": uses_state, "reads_record": reads_record,
        "max_text": max_text, "singleton_text": singleton_text,
    }


def _singleton_value(spec, ty, machine_id):
    if ty[0] == "option":
        return None
    if ty == FE.STR:
        return machine_id.replace("-", "_")
    if ty[0] == "intkind" or ty == FE.INT:
        return 0
    if ty[0] == "adt":
        short = adt_short(ty[1])
        if short == "Uuid":
            return derived_uuid(machine_id)
        decl = spec.fe_decls.get(short)
        rd = spec.rust_decls.get(short)
        if decl and rd and rd["kind"] == "struct" and rd.get("tuple_fields") \
                and decl[0][1]:
            return _singleton_value(spec, decl[0][1][0][1], machine_id)
    return None


def _singleton_key_json(spec, plan, b):
    parts = []
    for kf in plan.key_fields:
        v = _singleton_value(spec, kf["fe_ty"], b["id"])
        if v is None:
            return None
        parts.append(v)
    if not parts:
        return None
    value = parts[0] if len(parts) == 1 else parts
    return json.dumps(value)


# --------------------------------------------------------------------------
# machine module generation

ISOLATIONS = {"serializable": "Serializable",
              "read-committed": "ReadCommitted", "snapshot": "Snapshot"}


def _doc(text):
    return [f"/// {line}" if line else "///" for line in text.split("\n")]


def _field_lines(spec, owner_short, fields, wires=None, safe=True):
    """Struct field lines for Vars/payloads: (doc, serde attrs, pub name: ty).
    fields = [(native_name, fe_ty, te_ty)]"""
    lines = []
    for i, (fname, fty, tety) in enumerate(fields):
        rust_name = TE.ident_str(TE.snake(fname))
        wire = wires[i] if wires and i < len(wires) else fname
        # Field types in a machine module qualify types::* decls (TE.rend
        # is unqualified: it renders inside types.rs itself). Boxing/Arc
        # positions live inside the types::* decls, never at these use
        # sites (types::* decls cannot reference machine-local owners).
        rust_ty = spec.rust_ty_fe(fty)
        attrs = []
        if wire != TE.snake(fname):
            attrs.append(f"rename = {FE.esc_str(wire)}")
        is_opt = fty[0] == "option"
        if is_opt:
            attrs += ["default", 'skip_serializing_if = "Option::is_none"']
        safe_name = None
        if safe:
            inner = strip_one_option(fty)
            if inner == ("intkind", "u64"):
                safe_name = "prelude::safe_opt_u64" if is_opt else "prelude::safe_u64"
            elif inner == ("intkind", "i64"):
                safe_name = "prelude::safe_opt_i64" if is_opt else "prelude::safe_i64"
        if safe_name:
            lines.append(f'#[serde(deserialize_with = "{safe_name}")]')
        lines.append(f"/// Field `{wire}`.")
        if attrs:
            lines.append("#[serde(" + ", ".join(attrs) + ")]")
        lines.append(f"pub {rust_name}: {rust_ty},")
    return lines


def generate_machine(spec, b):
    """One machine module (without the file header), or RefuseM."""
    if b["unit"] is None:
        raise RefuseM("NO_UNIT", f"{b['id']}: no machine unit type")
    if b["hole"]:
        raise RefuseM("HOLE", f"{b['id']}: step is hole({b['hole']})")
    if b["step"] == "MISSING":
        raise RefuseM("NO_STEP", f"{b['id']}: no step def")
    if len(b["state_ids"]) != len(b["state_variants"]):
        raise RefuseM("STATE_IDS",
                      f"{b['id']}: {len(b['state_ids'])} state ids vs "
                      f"{len(b['state_variants'])} variants")
    P = b["prefix"]
    module = TE.snake(b["id"])
    unit_ty = TE.pascal(b["id"])
    storage = b["unit"]["storage"]
    isolation_name = (b["unit"]["transaction"] or {}).get("isolation")
    isolation = ISOLATIONS.get(isolation_name)
    if isolation is None:
        raise RefuseM("ISOLATION", f"{b['id']}: isolation {isolation_name!r}")
    plan = plan_storage(spec, b)
    sc = storage_code(spec, b, plan)
    record_ty = sc["record_ty"]

    # step (rendered first: failures here refuse the whole machine)
    renderer = StepRenderer(spec, b)
    try:
        step_body, uses_now = renderer.render_step()
    except FE.Refuse as e:
        raise RefuseM("STEP", f"{b['id']}: {e}")
    now_param = "now" if uses_now else "_now"

    sections = []
    # -- State
    lines = [f"/// The states of machine `{b['id']}`.",
             "#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]",
             "pub enum State {"]
    for sid, vname in zip(b["state_ids"], b["state_variants"]):
        doc = f"State `{sid}`."
        if sid in b["ignores"]:
            doc += " Ignores " + ", ".join(f"`{e}`" for e in b["ignores"][sid]) + "."
        lines.append(f"    /// {doc}")
        lines.append(f"    #[serde(rename = {FE.esc_str(sid)})]")
        lines.append(f"    {TE.ident_str(TE.pascal(vname))},")
    lines.append("}")
    lines.append("")
    lines.append("impl State {")
    lines.append("    /// The state's id in the specification.")
    lines.append("    pub fn id(self) -> &'static str {")
    lines.append("        match self {")
    for sid, vname in zip(b["state_ids"], b["state_variants"]):
        lines.append(f"            State::{TE.ident_str(TE.pascal(vname))} => {FE.esc_str(sid)},")
    lines.append("        }")
    lines.append("    }")
    lines.append("")
    lines.append("    /// The state with this id in the specification.")
    lines.append("    pub fn from_id(id: &str) -> Option<State> {")
    lines.append("        match id {")
    for sid, vname in zip(b["state_ids"], b["state_variants"]):
        lines.append(f"            {FE.esc_str(sid)} => Some(State::{TE.ident_str(TE.pascal(vname))}),")
    lines.append("            _ => None,")
    lines.append("        }")
    lines.append("    }")
    lines.append("}")
    sections.append("\n".join(lines))

    # -- Vars
    vderives = spec.te.derives(P + "Vars")
    lines = ["/// The variables of the machine.", f"#[derive({vderives})]"]
    if not b["vars"]:
        lines.append("pub struct Vars {}")
    else:
        lines.append("pub struct Vars {")
        for fl in _field_lines(spec, P + "Vars", b["vars"], safe=False):
            lines.append("    " + fl if fl.startswith("///") or fl.startswith("#[")
                         else "    " + fl)
        lines.append("}")
    sections.append("\n".join(lines))

    # -- payloads (received order, then emitted-only)
    seen_payloads = []
    for e in b["received"] + b["emitted"]:
        if e["payload"] and e["payload"] not in seen_payloads:
            seen_payloads.append(e["payload"])
    for pshort in seen_payloads:
        pinfo = spec.payload_by_name.get(pshort)
        if pinfo is None:
            raise RefuseM("PAYLOAD", f"{b['id']}: payload {pshort} not in 04-events")
        doc1 = f"The payload of event `{pinfo['event_id']}`: {pinfo['event_name']}."
        lines = _doc(doc1)
        if pinfo["description"]:
            lines.append("///")
            lines += [f"/// {d}" for d in pinfo["description"].split("\n")]
        lines.append(f"#[derive({spec.te.derives(pshort)})]")
        te_fields = pinfo["te_fields"]
        fields = []
        for i, (fn_, fty) in enumerate(pinfo["fields"]):
            tety = te_fields[i]["type"] if i < len(te_fields) else None
            fields.append((fn_, fty, tety))
        wires = pinfo["wires"] if len(pinfo["wires"]) == len(fields) else None
        if not fields:
            lines.append(f"pub struct {TE.ident_str(pshort)} {{}}")
        else:
            lines.append(f"pub struct {TE.ident_str(pshort)} {{")
            for fl in _field_lines(spec, pshort, fields, wires=wires, safe=True):
                lines.append("    " + fl)
            lines.append("}")
        sections.append("\n".join(lines))

    # -- Event / Emitted enums
    def _event_enum(enum_name, entries, doc):
        if not entries:
            # oracle shape for an empty enum: no serde tag attr, and the
            # derives are exactly this set (backend empty-enum derives)
            return (f"/// {doc}\n"
                    "#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]\n"
                    f"pub enum {enum_name} {{}}")
        lines = [f"/// {doc}",
                 f"#[derive({spec.te.derives(P + enum_name)})]",
                 '#[serde(tag = "event", content = "payload")]',
                 f"pub enum {enum_name} {{"]
        for e in entries:
            pinfo = spec.payload_by_name.get(e["payload"]) if e["payload"] else None
            eid = e["event_id"] or (pinfo["event_id"] if pinfo else "?")
            ename = pinfo["event_name"] if pinfo else ""
            lines.append(f"    /// Event `{eid}`: {ename}.")
            lines.append(f"    #[serde(rename = {FE.esc_str(eid)})]")
            lines.append(f"    {TE.ident_str(TE.pascal(e['variant']))}({TE.ident_str(e['payload'])}),")
        lines.append("}")
        return "\n".join(lines)

    sections.append(_event_enum("Event", b["received"],
                                f"The events machine `{b['id']}` receives, including those its timers fire."))
    sections.append(_event_enum("Emitted", b["emitted"],
                                f"The events machine `{b['id']}` emits."))

    # -- Key, unit struct, overflow
    sections.append(
        f"/// The instance key: field `{sc['key_field_doc']}` of record `{plan.record['id']}`.\n"
        f"pub type Key = {sc['key_ty']};")
    sections.append(
        f"/// Machine `{b['id']}`, stored in record `{plan.record['id']}` by `{sc['key_field_doc']}`.\n"
        "#[derive(Debug, Clone, Copy, Default)]\n"
        f"pub struct {TE.ident_str(unit_ty)};")
    if renderer.used_overflow:
        sections.append(
            "/// The refusal of a step whose arithmetic overflows or divides by zero.\n"
            "fn overflow(transition: &str) -> StepError {\n"
            "    StepError::Rejected(format!(\"transition {transition} overflowed or divided by zero\"))\n"
            "}")

    # -- Machine impl
    impl = []
    impl.append(f"impl Machine for {TE.ident_str(unit_ty)} {{")
    impl.append(f"    const NAME: &'static str = {FE.esc_str(b['id'])};")
    impl.append(f"    const RECORD: &'static str = {FE.esc_str(plan.record['id'])};")
    impl.append(f"    const ISOLATION: Isolation = Isolation::{isolation};")
    impl.append(f"    const CREATES: bool = {'true' if sc['creates'] else 'false'};")
    if sc["max_text"]:
        impl.append(sc["max_text"].rstrip("\n"))
    if sc["singleton_text"]:
        impl.append(sc["singleton_text"].rstrip("\n"))
    impl.append("")
    impl.append("    type State = State;")
    impl.append("    type Vars = Vars;")
    impl.append("    type Event = Event;")
    impl.append("    type Emitted = Emitted;")
    impl.append("    type Key = Key;")
    impl.append(f"    type Record = records::{record_ty};")
    impl.append("")
    # initial
    init_state = None
    for sid, vname in zip(b["state_ids"], b["state_variants"]):
        if sid == b["initial_state_id"]:
            init_state = vname
    if init_state is None:
        raise RefuseM("INITIAL_STATE", f"{b['id']}: initial {b['initial_state_id']!r}")
    init_fields = []
    for (vname, vty, _te) in b["vars"]:
        if vname not in b["initials"]:
            raise RefuseM("INITIAL", f"{b['id']}: no initial for variable {vname}")
        init_fields.append(
            f"{TE.ident_str(TE.snake(vname))}: "
            f"{render_literal(spec, b['initials'][vname], vty)}")
    impl.append("    fn initial(_key: &Key) -> (State, Vars) {")
    impl.append("        (State::" + TE.ident_str(TE.pascal(init_state)) + ", Vars { "
                + ", ".join(init_fields) + " })")
    impl.append("    }")
    impl.append("")
    # from_record
    record_param = "record" if sc["reads_record"] else "_record"
    impl.append(f"    fn from_record({record_param}: &records::{record_ty}) -> Result<(State, Vars), RecordError> {{")
    for rl in sc["read_state"]:
        impl.append("        " + rl)
    impl.append("        Ok((state, Vars { " + ", ".join(sc["from_fields"]) + " }))")
    impl.append("    }")
    impl.append("")
    # to_record
    state_param = "state" if sc["uses_state"] else "_state"
    vars_param = "vars" if b["vars"] else "_vars"
    previous_param = "previous" if sc["uses_previous"] else "_previous"
    impl.append("    fn to_record(")
    impl.append("        key: &Key,")
    impl.append(f"        {state_param}: &State,")
    impl.append(f"        {vars_param}: &Vars,")
    impl.append(f"        {previous_param}: Option<&records::{record_ty}>,")
    impl.append(f"    ) -> Result<records::{record_ty}, RecordError> {{")
    if sc["uses_previous"] and not sc["creates"]:
        impl.append("        let Some(previous) = previous else {")
        impl.append("            return Err(")
        impl.append("                RecordError(")
        impl.append(f"                    {FE.esc_str('machine `' + b['id'] + '` does not create records of `' + plan.record['id'] + '`, and the key has none')}.to_string(),")
        impl.append("                ),")
        impl.append("            );")
        impl.append("        };")
    impl.append(f"        Ok(records::{record_ty} {{ " + ", ".join(sc["to_fields"]) + " })")
    impl.append("    }")
    impl.append("")
    # is_elapsed
    elapsed_variants = []
    for e in b["received"]:
        pinfo = spec.payload_by_name.get(e["payload"]) if e["payload"] else None
        if pinfo and pinfo["elapsed"]:
            elapsed_variants.append(TE.pascal(e["variant"]))
    impl.append("    fn is_elapsed(event: &Event) -> bool {")
    if elapsed_variants:
        pats = " | ".join(f"Event::{TE.ident_str(v)}(_)" for v in elapsed_variants)
        impl.append(f"        matches!(event, {pats})")
    else:
        impl.append("        let _ = event;")
        impl.append("        false")
    impl.append("    }")
    impl.append("")
    impl.append(f"    fn validate_record(record: &records::{record_ty}) -> Result<(), String> {{")
    impl.append("        record.validate().map_err(|violation| violation.to_string())")
    impl.append("    }")
    if b["terminal_ids"]:
        terms = [v for sid, v in zip(b["state_ids"], b["state_variants"])
                 if sid in b["terminal_ids"]]
        pats = " | ".join(f"State::{TE.ident_str(TE.pascal(v))}" for v in terms)
        impl.append("")
        impl.append("    fn is_terminal(state: &State) -> bool {")
        impl.append(f"        matches!(state, {pats})")
        impl.append("    }")
    impl.append("")
    impl.append("    fn step(")
    impl.append("        state: &State,")
    impl.append("        vars: &Vars,")
    impl.append("        event: &Event,")
    impl.append(f"        {now_param}: Time,")
    impl.append("    ) -> Result<Outcome<Self>, StepError> {")
    impl.append("        " + step_body)
    impl.append("    }")
    impl.append("}")
    sections.append("\n".join(impl))

    body_text = "\n\n".join(sections)
    # imports, computed from usage in the body (backend `Uses`)
    imports = []
    if "Duration::" in body_text:
        imports.append("use std::time::Duration;")
        imports.append("")
    imports.append("use serde::{Deserialize, Serialize};")
    imports.append("")
    runtime = ["Isolation", "Machine", "Outcome", "RecordError", "StepError", "Time"]
    if "Delivery::" in body_text:
        runtime = ["Delivery"] + runtime
    imports.append("use strata_runtime::{" + ", ".join(runtime) + "};")
    imports.append("")
    crate_mods = []
    if "prelude::" in body_text:
        crate_mods.append("prelude")
    crate_mods.append("records")
    if "types::" in body_text:
        crate_mods.append("types")
    imports.append("use crate::{" + ", ".join(crate_mods) + "};")

    mod_doc = _doc(f"{b['name']}\n\nSpecification behavior `{b['id']}`, an implementation-level machine.")
    indented_body = "\n".join(("    " + ln) if ln.strip() else ln
                               for ln in body_text.split("\n"))
    indented_imports = "\n".join(("    " + ln) if ln.strip() else ln
                                  for ln in imports)
    text = ("\n".join(mod_doc) + f"\npub mod {module} {{\n"
            + indented_imports + "\n\n" + indented_body + "\n}")
    return {
        "text": text, "module": module, "unit_ty": unit_ty,
        "id": b["id"], "renderer": renderer,
    }


# --------------------------------------------------------------------------
# file generation

# WG-6937 (EMIT-HDR-1): specc contract header (spec-compiler emit.rs
# HEADER_MARKERS / main.rs header_source()). spec_hash is the explicit
# semantic-hash input, mirroring specc's --spec-hash (regenerate.mjs passes
# Exegra's checkoutHash); the default is the current platform semantic hash.
# Emitter provenance stays in this file's docstring/comments, not in the
# emitted file's first line.
DEFAULT_SPEC_HASH = "03cb6e2626266d"


def specc_header(marker="//", spec_hash=DEFAULT_SPEC_HASH, include_hash=True):
    src = f"specifications/spec.jsonc (semantic hash {spec_hash})" if include_hash else "specifications/spec.jsonc"
    return f"{marker} @generated by specc from {src}. Do not edit; change the specification and regenerate."


def contract_header(spec_hash=DEFAULT_SPEC_HASH):
    return specc_header("//", spec_hash, True)


def contract_header_no_hash():
    return specc_header("//", DEFAULT_SPEC_HASH, False)


def _shipped_header(spec_hash=DEFAULT_SPEC_HASH):
    return (contract_header(spec_hash) + "\n"
    "//! The shipped implementation-level machines of the specification: for each, its states, variables and events, and its `strata_runtime::Machine` (a machine held in memory has a pure `step` instead); and the routing table that delivers events between the stored ones (`dispatch`). Machines the specification marks as target are in `target_machines`, behind the `target-models` feature.\n"
    "#![allow(clippy::bool_comparison, clippy::nonminimal_bool, clippy::cmp_owned)]"
)
def _target_header(spec_hash=DEFAULT_SPEC_HASH):
    return (contract_header(spec_hash) + "\n"
    "//! The machines the specification marks as target: they model the enterprise target, not code that ships, so they are compiled only with the `target-models` feature, which tests and differentials enable.\n"
    "//! `dispatch` is the routing table of the whole system, shipped machines (from `machines`) and target machines together, as Exegra runs the specification.\n"
    "#![allow(clippy::bool_comparison, clippy::nonminimal_bool, clippy::cmp_owned)]"
)


SHIPPED_HEADER = _shipped_header()  # compat for importers
TARGET_HEADER = _target_header()

def classify(b):
    """'shipped' | 'target' | 'client-js' | 'model' for a behaviour."""
    if b["unit"]:
        return "shipped" if b["unit"]["module_kind"] == "machines" else "target"
    if b["class"] == "impl-client":
        return "client-js"
    return "model"


def generate_files(spec, spec_hash=DEFAULT_SPEC_HASH):
    """Returns (machines_text, target_text, generated, refusals, notes)"""
    generated = []
    refusals = []
    for b in spec.behaviours:
        cls = classify(b)
        if cls not in ("shipped", "target"):
            continue
        try:
            g = generate_machine(spec, b)
        except RefuseM as e:
            refusals.append({"id": b["id"], "code": e.code, "message": e.message})
            continue
        g["class"] = cls
        g["behaviour"] = b
        generated.append(g)
    shipped = [g for g in generated if g["class"] == "shipped"]
    target = [g for g in generated if g["class"] == "target"]
    all_behaviours = [g["behaviour"] for g in generated]

    def _paths(gs, prefix):
        return [(g["id"], g["module"], g["unit_ty"], prefix) for g in gs]

    # shipped dispatch: shipped machines only, declaration order (native order)
    events = [{"id": p["event_id"], "elapsed": p["elapsed"],
               "wire_fields": p["wires"] or [fn_ for fn_, _ in p["fields"]]}
              for p in spec.payloads]
    ship_rows, ship_ref = DE.routing_rows(
        all_behaviours, events, spec.routes11, [g["id"] for g in shipped])
    ship_dispatch = DE.dispatch_module(_paths(shipped, "super"), ship_rows)
    machines_text = (_shipped_header(spec_hash) + "\n\n"
                     + "\n\n".join(g["text"] for g in shipped)
                     + "\n\n" + ship_dispatch + "\n")

    # target dispatch: whole system in declaration order
    all_paths = []
    for g in generated:
        prefix = "super" if g["class"] == "target" else "crate::machines"
        all_paths.append((g["id"], g["module"], g["unit_ty"], prefix))
    tgt_rows, tgt_ref = DE.routing_rows(
        all_behaviours, events, spec.routes11, [g["id"] for g in generated])
    tgt_dispatch = DE.dispatch_module(all_paths, tgt_rows)
    target_text = (_target_header(spec_hash) + "\n\n"
                   + "\n\n".join(g["text"] for g in target)
                   + "\n\n" + tgt_dispatch + "\n")

    notes = {"dispatch_refusals_shipped": ship_ref,
             "dispatch_refusals_target": tgt_ref,
             "ship_rows": len(ship_rows), "target_rows": len(tgt_rows)}
    return machines_text, target_text, generated, refusals, notes


def maybe_rustfmt(texts):
    """Format emitted Rust with rustfmt when available (cosmetic only)."""
    fmt = shutil.which("rustfmt")
    if not fmt:
        return texts
    out = []
    for text in texts:
        try:
            p = subprocess.run([fmt, "--edition", "2021"],
                               input=text.encode("utf-8"),
                               capture_output=True, timeout=120)
            out.append(p.stdout.decode("utf-8")
                       if p.returncode == 0 and p.stdout else text)
        except Exception:
            out.append(text)
    return out


# --------------------------------------------------------------------------
# diff census (VERIFICATION ONLY: the oracle is read here, never by the
# emitter above)

def _strip_comments(text):
    lines = []
    for ln in text.splitlines():
        s = ln.strip()
        if s.startswith("//"):
            continue
        # drop trailing // comments outside strings (doc lines already gone;
        # remaining // in code is a comment in this corpus)
        out = []
        i = 0
        in_str = False
        while i < len(ln):
            c = ln[i]
            if in_str:
                out.append(c)
                if c == "\\" and i + 1 < len(ln):
                    out.append(ln[i + 1])
                    i += 2
                    continue
                if c == '"':
                    in_str = False
                i += 1
                continue
            if c == '"':
                in_str = True
                out.append(c)
                i += 1
                continue
            if c == "/" and i + 1 < len(ln) and ln[i + 1] == "/":
                break
            out.append(c)
            i += 1
        lines.append("".join(out))
    return "\n".join(lines)


def _tokens(text):
    text = _strip_comments(text)
    return re.findall(
        r'"(?:[^"\\]|\\.)*"|[A-Za-z_][A-Za-z0-9_]*|\d[\w.]*|->|=>|::|='
        r'|[^\s]', text)


def _module_segments(text):
    """[(name, segment_text)] for top-level `pub mod X { ... }` in order."""
    segs = []
    for m in re.finditer(r"(?m)^pub mod (\w+) \{", text):
        i = m.end()
        depth = 1
        while i < len(text) and depth:
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
            i += 1
        segs.append((m.group(1), text[m.start():i]))
    return segs


def _norm_ws(s):
    return " ".join(s.split())


def _segment_facts(seg):
    facts = {}
    facts["consts"] = {k: _norm_ws(v) for k, v in re.findall(
        r"const (\w+)(?::[^=;]+)?\s*=\s*([^;]+);", seg)}
    facts["assoc"] = dict(re.findall(r"type (\w+) = ([^;]+);", seg))
    facts["methods"] = sorted(set(re.findall(r"fn (\w+)\s*\(", seg)))
    derives = {}
    for m in re.finditer(r"#\[derive\(([^)]*)\)\]\s*\n?\s*pub (?:struct|enum) (\w+)",
                         seg):
        derives[m.group(2)] = _norm_ws(m.group(1))
    facts["derives"] = derives
    facts["items"] = sorted(set(re.findall(r"pub (?:struct|enum) (\w+)", seg)))
    # State variants+wires
    facts["state_variants"] = re.findall(
        r'rename = "([^"]+)"\]\s*\n\s*(\w+),', seg)
    facts["builder_calls"] = {
        k: seg.count(k)
        for k in (".emit(", ".emit_after(", ".set_timer(", ".cancel_timer(",
                  "Outcome::to(", "Outcome::ignore(")}
    facts["overflow_names"] = collections.Counter(
        re.findall(r'overflow\("([^"]+)"\)', seg))
    facts["checked_ops"] = collections.Counter(
        re.findall(r"checked_(add|sub|mul|div|rem)\(", seg))
    facts["safe_filters"] = seg.count("9007199254740991")
    # full Rust shapes (fields/variants incl. types) via G1c's parser
    shapes = {}
    for tname, entry in FE.parse_rust_types(seg).items():
        shapes[tname] = (
            entry["kind"],
            tuple((fn_, _norm_ws(ft)) for fn_, ft in entry["fields"]),
            tuple((vn, shape, tuple((fn_, _norm_ws(ft)) for fn_, ft in vfields))
                  for vn, shape, vfields in entry["variants"]),
        )
    facts["rust_shapes"] = shapes
    # serde renames per field/variant, in order (wire names)
    facts["wires"] = re.findall(r'rename = "([^"]+)"', seg)
    facts["safe_attrs"] = re.findall(r'deserialize_with = "([^"]+)"', seg)
    return facts


def _dispatch_facts(seg):
    rows = []
    cur = None
    for m in re.finditer(
            r'\(\s*"([^"]+)",\s*&\[|Routing::(every|by_key)\(\s*"([^"]+)"'
            r'(?:,\s*"([^"]+)")?', seg):
        if m.group(1):
            cur = (m.group(1), [])
            rows.append(cur)
        elif cur is not None:
            cur[1].append((m.group(3), m.group(4)))
    members = re.findall(
        r"Member::of::<\s*([\w:\s]+?)::(\w+)::(\w+)\s*,?\s*>", seg)
    return rows, members


METHODS = ("initial", "from_record", "to_record", "is_elapsed",
           "validate_record", "is_terminal", "step", "log_emitted")


def _method_tokens(seg):
    """{method_name: [tokens]} by brace-matching over the token stream
    (string literals are single tokens, so format-string braces are safe)."""
    toks = _tokens(seg)
    out = {}
    i = 0
    while i < len(toks) - 1:
        if toks[i] == "fn" and toks[i + 1] in METHODS:
            name = toks[i + 1]
            j = i + 2
            while j < len(toks) and toks[j] != "{":
                j += 1
            if j >= len(toks):
                break
            depth = 0
            k = j
            while k < len(toks):
                if toks[k] == "{":
                    depth += 1
                elif toks[k] == "}":
                    depth -= 1
                    if depth == 0:
                        break
                k += 1
            out[name] = toks[i:k + 1]
            i = k + 1
        else:
            i += 1
    return out


def census(generated_texts, oracle_texts):
    """Category-counted diff census per file. generated_texts /
    oracle_texts = (machines_text, target_text) pairs."""
    out = []
    labels = ["machines.rs", "target_machines.rs"]
    for label, gtext, otext in zip(labels, generated_texts, oracle_texts):
        gsegs = dict(_module_segments(gtext))
        osegs = dict(_module_segments(otext))
        gorder = [n for n, _s in _module_segments(gtext)]
        oorder = [n for n, _s in _module_segments(otext)]
        out.append(f"=== {label} ===")
        out.append(f"modules: oracle={len(oorder)} generated={len(gorder)} "
                   f"missing={sorted(set(oorder) - set(gorder))} "
                   f"extra={sorted(set(gorder) - set(oorder))}")
        out.append(f"module order identical (common subsequence): "
                   f"{[x for x in oorder if x in gsegs] == [x for x in gorder if x in osegs]}")
        cat = collections.Counter()
        for name in oorder:
            if name == "dispatch":
                continue  # compared structurally below
            if name not in gsegs:
                cat["module-missing"] += 1
                continue
            gf = _segment_facts(gsegs[name])
            of = _segment_facts(osegs[name])
            gtoks, otoks = _tokens(gsegs[name]), _tokens(osegs[name])
            if gtoks == otoks:
                cat["identical-tokens"] += 1
                continue
            diffs = []
            if gf["consts"] != of["consts"]:
                for k in sorted(set(gf["consts"]) | set(of["consts"])):
                    if gf["consts"].get(k) != of["consts"].get(k):
                        diffs.append(
                            f"const {k}: gen={gf['consts'].get(k)!r} "
                            f"oracle={of['consts'].get(k)!r}")
            if gf["assoc"] != of["assoc"]:
                diffs.append(f"assoc-types differ")
            if gf["methods"] != of["methods"]:
                diffs.append(f"methods gen={gf['methods']} oracle={of['methods']}")
            if gf["items"] != of["items"]:
                diffs.append(f"items gen={gf['items']} oracle={of['items']}")
            if gf["derives"] != of["derives"]:
                for k in sorted(set(gf["derives"]) | set(of["derives"])):
                    if gf["derives"].get(k) != of["derives"].get(k):
                        diffs.append(f"derive {k}: gen={gf['derives'].get(k)!r} "
                                     f"oracle={of['derives'].get(k)!r}")
            if gf["state_variants"] != of["state_variants"]:
                diffs.append("state-variants/wires differ")
            if gf["rust_shapes"] != of["rust_shapes"]:
                for tn in sorted(set(gf["rust_shapes"]) | set(of["rust_shapes"])):
                    if gf["rust_shapes"].get(tn) != of["rust_shapes"].get(tn):
                        diffs.append(f"rust-shape {tn} differs")
            if gf["wires"] != of["wires"]:
                diffs.append(
                    f"wire-names differ (gen-only={sorted((collections.Counter(gf['wires']) - collections.Counter(of['wires'])).elements())[:6]} "
                    f"oracle-only={sorted((collections.Counter(of['wires']) - collections.Counter(gf['wires'])).elements())[:6]})")
            if gf["safe_attrs"] != of["safe_attrs"]:
                diffs.append(f"safe-decoders gen={gf['safe_attrs']} oracle={of['safe_attrs']}")
            gm = _method_tokens(gsegs[name])
            om = _method_tokens(osegs[name])
            for mn in METHODS:
                if mn not in gm and mn not in om:
                    continue
                if gm.get(mn) == om.get(mn):
                    cat[f"method-identical:{mn}"] += 1
                else:
                    cat[f"method-different:{mn}"] += 1
                    if mn != "step" and mn in gm and mn in om:
                        gt, ot = gm[mn], om[mn]
                        for ii in range(min(len(gt), len(ot))):
                            if gt[ii] != ot[ii]:
                                diffs.append(
                                    f"method {mn} first token diff at {ii}: "
                                    f"gen={gt[max(0,ii-2):ii+3]} "
                                    f"oracle={ot[max(0,ii-2):ii+3]}")
                                break
                        else:
                            diffs.append(
                                f"method {mn} token length diff gen={len(gt)} "
                                f"oracle={len(ot)}")
            # token multiset distance
            gc, oc = collections.Counter(gtoks), collections.Counter(otoks)
            only_g = sum((gc - oc).values())
            only_o = sum((oc - gc).values())
            cat["token-different"] += 1
            out.append(f"module {name}: token-diff gen-only={only_g} "
                       f"oracle-only={only_o}"
                       f" builder(gen)={gf['builder_calls']} "
                       f"builder(oracle)={of['builder_calls']}"
                       f" checked(gen)={dict(gf['checked_ops'])} "
                       f"checked(oracle)={dict(of['checked_ops'])}"
                       f" safe-filter gen={gf['safe_filters']} oracle={of['safe_filters']}")
            if gf["overflow_names"] != of["overflow_names"]:
                out.append(f"  overflow names differ: "
                           f"gen-only={sorted((gf['overflow_names'] - of['overflow_names']).elements())[:8]} "
                           f"oracle-only={sorted((of['overflow_names'] - gf['overflow_names']).elements())[:8]}")
            for d in diffs:
                out.append(f"  DIFF {d}")
        # dispatch
        for side, segs in (("generated", gsegs), ("oracle", osegs)):
            pass
        grows, gmembers = _dispatch_facts(gsegs.get("dispatch", ""))
        orows, omembers = _dispatch_facts(osegs.get("dispatch", ""))
        out.append(f"dispatch rows: oracle={len(orows)} generated={len(grows)}")
        gmap = {e: tuple(r) for e, r in grows}
        omap = {e: tuple(r) for e, r in orows}
        out.append(f"  events missing-in-generated: {sorted(set(omap) - set(gmap))}")
        out.append(f"  events extra-in-generated: {sorted(set(gmap) - set(omap))}")
        route_diffs = [e for e in set(gmap) & set(omap) if gmap[e] != omap[e]]
        out.append(f"  rows with routing diffs ({len(route_diffs)}): {sorted(route_diffs)[:20]}")
        for e in sorted(route_diffs)[:10]:
            out.append(f"    {e}: gen={gmap[e]} oracle={omap[e]}")
        out.append(f"  members oracle={len(omembers)} generated={len(gmembers)} "
                   f"order-equal={[m[1] for m in omembers] == [m[1] for m in gmembers]}")
        out.append(f"categories: {dict(cat)}")
    return "\n".join(out) + "\n"


# --------------------------------------------------------------------------

def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--spec-dir", default=None)
    ap.add_argument("--types-rs", default=None)
    ap.add_argument("--out-dir", default=str(HERE))
    ap.add_argument("--spec-hash", default=DEFAULT_SPEC_HASH)
    ap.add_argument("--no-census", action="store_true")
    ap.add_argument("--no-format", action="store_true")
    ap.add_argument("--oracle-machines", default=None)
    ap.add_argument("--oracle-target", default=None)
    args = ap.parse_args(argv)

    if not args.spec_dir or not args.types_rs:
        ap.error("--spec-dir and --types-rs are required (or use regenerate.py)")
    spec = Spec(args.spec_dir, args.types_rs)
    by_class = collections.Counter(classify(b) for b in spec.behaviours)
    print(f"behaviours: {len(spec.behaviours)} classes={dict(by_class)}")
    clients = [b["id"] for b in spec.behaviours if classify(b) == "client-js"]
    print(f"client-js behaviours (no Rust emission): {clients}")
    print(f"routes extracted from 11: {len(spec.routes11)}")

    machines_text, target_text, generated, refusals, notes = generate_files(spec, spec_hash=args.spec_hash)
    print(f"generated machines: {len(generated)} "
          f"(shipped={sum(1 for g in generated if g['class'] == 'shipped')}, "
          f"target={sum(1 for g in generated if g['class'] == 'target')}) density "
          f"ship_rows={notes['ship_rows']} target_rows={notes['target_rows']}")
    for r in refusals:
        print(f"REFUSAL {r['id']} [{r['code']}] {r['message']}")
    for r in notes["dispatch_refusals_shipped"] + notes["dispatch_refusals_target"]:
        print(f"DISPATCH-REFUSAL {r}")

    texts = [machines_text, target_text]
    if not args.no_format:
        texts = maybe_rustfmt(texts)
    out_dir = Path(args.out_dir)
    (out_dir / "machines.rs.txt").write_text(texts[0], encoding="utf-8", newline="\n")
    (out_dir / "target_machines.rs.txt").write_text(texts[1], encoding="utf-8", newline="\n")
    print(f"wrote {out_dir / 'machines.rs.txt'} ({len(texts[0])} bytes)")
    print(f"wrote {out_dir / 'target_machines.rs.txt'} ({len(texts[1])} bytes)")

    if not args.no_census:
        om = Path(args.oracle_machines) if args.oracle_machines else None
        ot = Path(args.oracle_target) if args.oracle_target else None
        if om is not None and ot is not None and om.exists() and ot.exists():
            cen = census(texts, (om.read_text(encoding="utf-8"),
                                 ot.read_text(encoding="utf-8")))
            header = (
                f"# WG-6904 G3 diff census (generated by machines_emitter.py --census; "
                f"oracle = verification only)\n"
                f"# generated machines: {len(generated)}; refusals: {len(refusals)}\n")
            for r in refusals:
                header += f"# REFUSAL {r['id']} [{r['code']}] {r['message']}\n"
            header += f"# client-js behaviours: {clients}\n\n"
            (out_dir / "machines-diff.txt").write_text(
                header + cen, encoding="utf-8", newline="\n")
            print(f"wrote {out_dir / 'machines-diff.txt'}")
        else:
            print("oracle files not found; census skipped")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())


