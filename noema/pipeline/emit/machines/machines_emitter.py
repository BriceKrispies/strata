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
        max_text = (f"    const MAX_INSTANCES: Option<u64> = "
                    f"Some({plan.instances['max']}u64);\n")
    singleton_text = ""
    if plan.creates and not (plan.instances and plan.instances.get("key")):
        j = _singleton_key_json(spec, plan, b)
        if j is None:
            raise RefuseM("SINGLETON_KEY",
                          f"{b['id']}: creating unkeyed machine, key has no fixed value")
        singleton_text = (f"    const SINGLETON_KEY: Option<&'static str> = "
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


def _field_lines(spec, owner_short, fields, wires=None, safe=True, doc_word="Field"):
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
        lines.append(f"/// {doc_word} `{wire}`.")
        if attrs:
            lines.append("#[serde(" + ", ".join(attrs) + ")]")
        lines.append(f"pub {rust_name}: {rust_ty},")
    return lines


def _step_context(spec):
    """The specification the step renderer reads, loaded once per run."""
    if getattr(spec, "_step_context", None) is None:
        from . import machine_step as MS
        from ..web_e2e.loader import NativeSpec
        spec._step_context = (MS.StepSpec(spec.dir), NativeSpec(spec.dir))
    return spec._step_context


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
    from . import machine_step as MS
    step_spec, native = _step_context(spec)
    gen = MS.Gen(step_spec, MS.build_behavior(b, spec, step_spec, native))
    try:
        step_body = gen.step_match()
    except MS.Refuse as e:
        raise RefuseM(e.code, f"{b['id']}: {e.message}")
    renderer = gen
    now_param = "now" if gen.used_time else "_now"

    sections = []
    # -- State
    lines = [f"/// The states of machine `{b['id']}`.",
             "#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]",
             "pub enum State {"]
    for sid, vname in zip(b["state_ids"], b["state_variants"]):
        # backend/machines.rs `assemble`: " State `id`: name.{terminal}{ignores}"
        sname = next(s["name"] for s in gen.b.states if s["id"] == sid)
        doc = f"State `{sid}`: {sname}."
        if sid in b["terminal_ids"]:
            doc += " Terminal."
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
        for fl in _field_lines(spec, P + "Vars", b["vars"], safe=False, doc_word="Variable"):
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
        impl.append(f"                    {FE.esc_str('machine `' + b['id'] + '` does not create records of `' + plan.record['id'] + '`, and the key has none')}")
        impl.append("                        .to_string(),")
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

    # backend/machines.rs `module_doc`: the name, the description, then the id (render::Doc).
    doc_paras = [b["name"]]
    if gen.b.description:
        doc_paras.append(gen.b.description)
    doc_paras.append(f"Specification behavior `{b['id']}`, an implementation-level machine.")
    mod_doc = _doc("\n\n".join(" ".join(p.split()) for p in doc_paras))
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
    "//!\n"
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


_ITEM_KEYWORDS = ("pub ", "impl ", "impl<", "fn ", "struct ", "enum ", "trait ", "const ",
                  "static ", "type ", "mod ", "use ")
_PRETTYPLEASE_MARGIN = 89


def prettyplease_layout(text):
    """The layout specc's printer gives `text` where it matters to the
    output: prettyplease writes no blank lines and breaks an attribute that
    passes its margin (89) over several lines, one list item to a line."""
    out = []
    for line in text.split("\n"):
        if not line.strip():
            continue
        stripped = line.lstrip()
        indent = line[:len(line) - len(stripped)]
        if stripped.startswith("#[derive(") and len(line) > _PRETTYPLEASE_MARGIN:
            items = stripped[len("#[derive("):-len(")]")].split(", ")
            out.append(indent + "#[derive(")
            out.extend(f"{indent}    {i}," for i in items)
            out.append(indent + ")]")
        else:
            out.append(line)
    return "\n".join(out)


def separate_items(text):
    """Port of specc emit.rs `separate_items`: one blank line before every
    item that the printer left directly after the previous one."""
    out = []
    previous = ""
    for line in text.split("\n"):
        trimmed = line.lstrip()
        starts_item = (trimmed.startswith("///") or trimmed.startswith("#[")
                       or any(trimmed.startswith(k) for k in _ITEM_KEYWORDS))
        prev = previous.lstrip()
        prev_continues = (prev == "" or prev.startswith("///") or prev.startswith("//!")
                          or prev.startswith("#[") or prev.startswith("#![")
                          or prev.endswith("{") or prev.endswith("(") or prev.endswith(","))
        same_indent = len(line) - len(trimmed) == len(previous) - len(prev)
        if starts_item and not prev_continues and same_indent:
            out.append("")
        out.append(line)
        previous = line
    return "\n".join(out)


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
    machines_text = (_shipped_header(spec_hash) + "\n"
                     + separate_items(prettyplease_layout("\n".join(g["text"] for g in shipped)))
                     + "\n\n" + ship_dispatch + "\n")

    # target dispatch: whole system in declaration order
    all_paths = []
    for g in generated:
        prefix = "super" if g["class"] == "target" else "crate::machines"
        all_paths.append((g["id"], g["module"], g["unit_ty"], prefix))
    tgt_rows, tgt_ref = DE.routing_rows(
        all_behaviours, events, spec.routes11, [g["id"] for g in generated])
    tgt_dispatch = DE.dispatch_module(all_paths, tgt_rows)
    target_text = (_target_header(spec_hash) + "\n"
                   + separate_items(prettyplease_layout("\n".join(g["text"] for g in target)))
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


