#!/usr/bin/env python3
"""Strata generated-machine step bodies -> Noema language (.nl) terms (WG-6882 child).

Translates the `step` bodies of the 116 specc-generated machines ( behaviours with
level "implementation" and a non-client subject: 12 impl-shipped-stored in Rust
`machines` + 104 impl-target-stored in Rust `target_machines`; convert_behaviors.py
behavior_class, mirroring spec-compiler load.rs:158-181) from the hole stubs emitted
by convert_behaviors.py (strata.fn.machine_<snake id> in strata-machines.nl) into real
Noema step definitions against the already-emitted machine types. Those types are NOT
redefined here: per behaviour $<B>State / $<B>Vars / $<B>Event / $<B>Emitted /
$<B>Outcome / $<B>Emit / $<B>TimerCommand / $<B>EffectRef / $<B>StepResult in module
strata.types plus shared $Delivery / $Receiver / $MachineStepError and $Timestamp,
all emitted by convert_behaviors.py and strata-types.nl. Step signature (WG-6886):
(state: $<B>State, vars: $<B>Vars, event: $<B>Event, now: $Timestamp) -> $<B>StepResult.

Design (full evidence in REPORT.md beside this file):
- Control flow mirrors generated Rust exactly: a case on state whose arms each case on
  event (Rust: match (state, event), machines.rs:2568-2573 assemble / 1863-1867 arm),
  groups in state-declaration order then first-appearance event order
  (machines.rs:1066-1084), transitions in declaration order with first-enabled-wins
  if/else chaining (machines.rs:1808-1857), an unguarded transition terminating its
  group (later transitions in the group are dead and not generated, ibid. 1834-1840),
  the otherwise flag being declarative only (machines.rs:9-11; census: otherwise
  never co-occurs with a guard in the 116), faultOnly transitions excluded from the
  production step (machines.rs:1069,1077 grouping; 0 in the 116), and an
  Outcome::ignore fallback for every (state,event) with no enabled transition
  (machines.rs:1842, 2367-2371; runtime machine.rs:158-164).
- Expressions: guards and set/payload string values are strings in specc's
  expression language parsed by strata-spec-expr (ast.rs:77-83: Lit/Ref/Un/Bin only;
  machines.rs:1562-1594 parse, 662-706 MachineScope). Scope is exactly: bare variable
  names read the pre-step vars in guards and the sequentially updated next vars in
  effects (machines.rs:43-45, 1541-1559, 1885, 2065-2076), event.<field> reads the
  incoming payload, time reads now.0 in milliseconds (machines.rs:665-671), and any
  other dotted head is refused as a cross-behaviour read (machines.rs:1581-1591).
  Anything outside Lit/Ref/Un/Bin is refused by name (machine-expr-construct-<kind>).
  Elaborated with convert.py's Elab (elab(e, expected, env)) in that scope.
- Effects run in written order threading a pure next-vars value (let-bound rebuilds),
  so a later set or payload sees an earlier set (machines.rs:12-14, 1982-1990).
  Emits become $<B>Emit terms with a literal Receiver from `to` (machines.rs:1950-1975;
  specc's Effect::Emit.to is a JSON string, ir.rs:1046-1061, so receivers are never
  dynamic in the 116 - all 323 are literal strings), Delivery from the emitted event's
  delivery (machines.rs:1972-1975), delay converted by delay_ms (ir.rs:956-988:
  bare numbers in the behaviour's scenario time unit, duration strings carrying a
  unit; None -> refused), timers/cancels become TimerCommand Set/Cancel, and the
  EffectRef sequence numbers emits and timers together in effect order
  (runtime machine.rs:113-125, 167-215).
- Faults: specc maps checked-arithmetic overflow / division by zero to
  StepError::Rejected("transition <id> overflowed or divided by zero") and commits
  nothing (machines.rs:22-23, 701-705, 2377-2388; spec-expr check.rs:659-727,
  including the +- (2^53-1) safe bound for u64/i64 that native convert.py checked
  prims do not apply). Native decision (same stance as errors_op.py:24-30): checked
  kernel prims fault as machine failures and abort the step with nothing committed;
  the step therefore always returns Ok(...) and a divergence candidate is recorded
  instead of threading Result-mode through guards/sets/payloads. Transitions exposed
  to this divergence are counted in the census (checked-arith transitions).

Integration contract (coordinator): provide elab_machine_step(elab, behavior_dict,
machine_types) -> (term, ty). `elab` is a convert.py Elab instance (fresh per
behaviour: the first four elab.fresh calls must be the step parameters,
established inside this function as State/Vars/Event/Now, recorded on elab.mach_params
for the def head; helper defs, currently none, would go on elab.mach_helpers).
`machine_types` is a dict (see normalize_machine_types): {"spec": <full dump>} or
{"events": ..., "types": ..., "components": ..., "scenarios": ..., "behaviors"/"time_units": ...}
with events/types as ordered dicts by id or lists from the dump, or a path to a
dump JSON. Helpers are reached through the Elab instance's module namespace like
errors_op._ns (falling back to this module's `import convert as C`); Refuse is
convert.Refuse when importable. Type registration into that namespace (synthetic
TYPES entries for the machine/payload ADTs plus EQ_ABLE/CMP_ABLE fixpoint) is done
here, idempotently; see register_machine_types.

Python only: no cargo/lake builds, no noema-lang emit/commit/check. Census mode
(__main__) writes strata-machine-steps.nl + census.txt in this directory.
"""
import collections
import json
import pathlib
import re
import sys

TEMP_DIR = pathlib.Path(r"C:\Users\owner\AppData\Local\Temp\opencode")
SPEC_FULL = TEMP_DIR / "strata-spec-full.json"
OUT_DIR = pathlib.Path(r"C:\dev\noema\out\strata-store\native\work\machinesteps")

if str(TEMP_DIR) not in sys.path:
    sys.path.insert(0, str(TEMP_DIR))

try:
    import convert as _conv  # noqa: E402  (read-only reference translator)
except Exception:  # pragma: no cover - standalone without convert.py
    _conv = None

try:
    from strata_parse import parse as _parse  # noqa: E402
except Exception:  # pragma: no cover
    _parse = None


class _LocalRefuse(Exception):
    pass


Refuse = _conv.Refuse if _conv is not None else _LocalRefuse


def _ns(elab=None):
    """convert.py module namespace (helpers + TYPES/FNS), via the Elab class
    (errors_op._ns pattern). Falls back to this module's imported convert."""
    if elab is not None:
        mod = sys.modules.get(type(elab).__module__)
        if mod is not None and hasattr(mod, "render_ty"):
            return mod
    return _conv


# ---------- specc mirrors (convert_behaviors.py copies, citing load.rs) ----------

def _is_not_implemented(components, subject):
    impl = (components.get(subject) or {}).get("implementation") or {}
    return isinstance(impl, dict) and impl.get("status") == "not-implemented"


def _is_target(b, components):
    r = b.get("realisation")
    if r == "target":
        return True
    if r == "shipped":
        return False
    return _is_not_implemented(components, b.get("subject"))


def behavior_class(b, components):
    """convert_behaviors.py:231-241, mirroring load.rs:158-181, 247-256."""
    if b.get("level") != "implementation":
        return "model"
    subject = components.get(b.get("subject")) or {}
    if subject.get("category") == "client":
        return "impl-client"
    mem = "memory" if ((b.get("storage") or {}).get("durability") == "memory") else "stored"
    return f"impl-{'target' if _is_target(b, components) else 'shipped'}-{mem}"


def effect_class(e):
    """convert_behaviors.py:244-274, mirroring load.rs effect() precedence:
    set (plain/sampled/no-to) | timer | cancel | emit | other-<k>."""
    if "set" in e:
        var = e.get("set")
        if "to" not in e:
            return "set-no-to", {"variable": var, "raw": e}
        if isinstance(e.get("to"), dict):
            return "set-sampled", {"variable": var, "to": e.get("to"), "raw": e}
        return "set", {"variable": var, "to": e.get("to"), "raw": e}
    if "timer" in e:
        return "timer", {"name": e.get("timer"), "after": e.get("after"),
                         "event": e.get("emit"), "payload": e.get("payload") or {}, "raw": e}
    if "cancel" in e:
        return "cancel", {"name": e.get("cancel"), "raw": e}
    if "emit" in e:
        link = [k for k in ("via", "size", "fanout")
                if k in e and e[k] is not None and e[k] is not False]
        return "emit", {"event": e.get("emit"), "to": e.get("to"), "target": e.get("target"),
                        "after": e.get("after"), "payload": e.get("payload") or {},
                        "link": link, "raw": e}
    for k in ("use", "acquire", "release"):
        if k in e:
            return f"other-{k}", {"kind": k, "raw": e}
    kind = next(iter(e), "empty")
    return f"other-{kind}", {"kind": kind, "raw": e}


def received_emitted_ids(b, events_by_id):
    """convert_behaviors.py:277-296 (machines.rs:957-995; faultOnly included;
    returned in events-section order). events_by_id must preserve dump order."""
    received, emitted = set(), set()
    for t in b.get("transitions") or []:
        received.add(t.get("on"))
        for e in t.get("effects") or []:
            kind, det = effect_class(e)
            if kind == "emit":
                emitted.add(det["event"])
            elif kind == "timer":
                received.add(det["event"])
    for s in b.get("states") or []:
        for ig in s.get("ignores") or []:
            received.add(ig)
    recv_unknown = sorted(x for x in received if x not in events_by_id)
    emit_unknown = sorted(x for x in emitted if x not in events_by_id)
    recv_known = [eid for eid in events_by_id if eid in received]
    emit_known = [eid for eid in events_by_id if eid in emitted]
    return recv_known, emit_known, recv_unknown, emit_unknown


def _var_repr_text(v):
    """repr text for a variable; no-repr fallback mirrors convert_behaviors.var_ty
    (only impl behaviours are stepped, and all 116 variables carry a repr)."""
    if v.get("repr") is not None:
        return v["repr"]
    t = v.get("type")
    if t == "boolean":
        return "bool"
    if t == "string":
        return "string"
    if t == "number":
        init = v.get("initial")
        if isinstance(init, float) and not float(init).is_integer():
            return "f64"
        return "int"
    raise Refuse(f"var-type-{t}")


def _named_refs(ty):
    k = ty[0]
    if k == "b":
        if ty[1] in ("timestamp", "duration", "uuid", "json"):
            yield ty[1]
    elif k == "named":
        yield ty[1]
    elif k in ("list", "set", "option", "shared", "boxed"):
        yield from _named_refs(ty[1])
    elif k == "map":
        yield from _named_refs(ty[1])
        yield from _named_refs(ty[2])


# ---------- scenario time units + delay_ms (load.rs:1470-1519, ir.rs:929-988) ----------

UNIT_NS = {"ns": 1, "us": 1_000, "ms": 1_000_000, "s": 1_000_000_000,
           "min": 60_000_000_000, "h": 3_600_000_000_000}


def scenario_time_units(scenarios, behaviors_by_id, bid):
    """Port of load.rs scenario_time_units (distinct units, specification order)."""
    def fmt2(s):
        if s.get("workloads") or s.get("seed") is not None or s.get("horizon") is not None:
            return True
        for x in s.get("behaviors") or []:
            b = behaviors_by_id.get(x)
            if b:
                if b.get("instances") is not None:
                    return True
                for t in b.get("transitions") or []:
                    for fx in t.get("effects") or []:
                        if any(k in fx for k in ("use", "acquire", "release", "timer", "cancel", "via")):
                            return True
        return False

    units = []
    for s in scenarios or []:
        if bid not in (s.get("behaviors") or []):
            continue
        u = s.get("timeUnit")
        if isinstance(u, str):
            unit = u
        elif fmt2(s):
            unit = "us"
        else:
            continue
        if unit not in units:
            units.append(unit)
    return units


def delay_ms(after, units):
    """Port of ir.rs Behavior::delay_ms: whole milliseconds or None (refused)."""
    # time_unit(): [] -> ms, [one] -> one, many -> no unit
    if len(units) > 1:
        return None
    unit = units[0] if units else "ms"
    if isinstance(after, bool):
        return None
    if isinstance(after, int):
        if after < 0 or unit not in UNIT_NS:
            return None
        ns = after * UNIT_NS[unit]
    elif isinstance(after, float):
        if not float(after).is_integer() or after < 0 or unit not in UNIT_NS:
            return None
        ns = int(after) * UNIT_NS[unit]
    elif isinstance(after, str):
        s = after.strip()
        split = next((i for i, c in enumerate(s) if not (c.isascii() and c.isdigit() or c == ".")), None)
        if split is None:
            return None
        num, u = s[:split], s[split:].strip()
        if u not in UNIT_NS:
            return None
        if "." in num:
            intp, frac = num.split(".", 1)
        else:
            intp, frac = num, ""
        if not intp.isdigit() or (frac and not frac.isdigit()):
            return None
        digits = int(intp + frac)
        scale = 10 ** len(frac)
        total = digits * UNIT_NS[u]
        if total % scale != 0:
            return None
        ns = total // scale
    else:
        return None
    if ns % 1_000_000 != 0:
        return None
    ms = ns // 1_000_000
    return ms if ms < (1 << 53) else None


# ---------- machine_types normalisation ----------

def _by_id_coll(v):
    if isinstance(v, dict):
        return v
    if isinstance(v, list):
        return {x["id"]: x for x in v if isinstance(x, dict) and x.get("id")}
    return {}


def normalize_machine_types(machine_types):
    """Accept: None (loads SPEC_FULL if present), a path to a dump JSON,
    {"spec": dump}, or {"events","types","components","scenarios","behaviors",
    "time_units"/"timeUnits"} with id-dicts or lists. Returns a ctx dict."""
    spec = None
    if machine_types is None:
        if SPEC_FULL.exists():
            spec = json.load(open(SPEC_FULL, encoding="utf-8"))
        else:
            return {"events_by_id": {}, "types_by_id": {}, "components": {},
                    "scenarios": [], "behaviors_by_id": {}, "time_units": {}}
    elif isinstance(machine_types, (str, pathlib.Path)):
        spec = json.load(open(machine_types, encoding="utf-8"))
    elif isinstance(machine_types, dict) and "spec" in machine_types:
        spec = machine_types["spec"]
    elif isinstance(machine_types, dict):
        units = machine_types.get("time_units") or machine_types.get("timeUnits") or {}
        return {"events_by_id": _by_id_coll(machine_types.get("events") or machine_types.get("events_by_id")),
                "types_by_id": _by_id_coll(machine_types.get("types") or machine_types.get("types_by_id")),
                "components": _by_id_coll(machine_types.get("components")),
                "scenarios": machine_types.get("scenarios") or [],
                "behaviors_by_id": _by_id_coll(machine_types.get("behaviors")),
                "time_units": units}
    else:
        raise Refuse("machine-types-form")
    return {"events_by_id": _by_id_coll(spec.get("events")),
            "types_by_id": _by_id_coll(spec.get("types")),
            "components": _by_id_coll(spec.get("components")),
            "scenarios": spec.get("scenarios") or [],
            "behaviors_by_id": _by_id_coll(spec.get("behaviors")),
            "time_units": {}}


def _units_for(ctx, bid):
    if bid in (ctx.get("time_units") or {}):
        return list(ctx["time_units"][bid])
    if ctx.get("scenarios"):
        return scenario_time_units(ctx["scenarios"], ctx.get("behaviors_by_id") or {}, bid)
    return []


# ---------- synthetic type registration in the convert namespace ----------

def _register(ns, tid, tdef):
    if tid in ns.TYPES:
        cur = ns.TYPES[tid]
        if cur.get("_machine_registered"):
            return
        raise Refuse(f"type-id-collision:{tid}")
    tdef = dict(tdef)
    tdef["_machine_registered"] = True
    ns.TYPES[tid] = tdef


def _tdef_field_tys(ns, tdef):
    """Variant field-type lists of a TYPES-shaped def (mirrors ns.variants_of)."""
    kind = tdef.get("kind")
    out = []
    if kind == "enum":
        return [[] for _ in tdef.get("values") or []]
    if kind == "struct":
        return [[ns.eff_ty(ns.parse_ty(f["type"]), bool(f.get("optional")))
                 for f in tdef.get("fields") or []]]
    if kind == "union":
        for v in tdef.get("variants") or []:
            out.append([ns.eff_ty(ns.parse_ty(f["type"]), bool(f.get("optional")))
                        for f in v.get("fields") or []])
        return out
    if kind in ("id", "scalar"):
        return [[ns.parse_ty(tdef.get("repr") or "string")]]
    return [[("b", "bytes")]]


def _able_local(ty, table):
    k = ty[0]
    if k == "b":
        return ty[1] != "bytes"
    if k == "unit":
        return True
    if k in ("list", "option", "set"):
        return _able_local(ty[1], table)
    if k == "map":
        return _able_local(ty[1], table) and _able_local(ty[2], table)
    if k == "named":
        return bool(table.get(ty[1], False))
    if k == "result":
        return _able_local(ty[1], table) and _able_local(ty[2], table)
    return False


def _fixpoint(ns, registry):
    """registry: {tid: [field_ty ... per variant flattened]}. Prunes EQ/CMP
    entries for registered tids over the existing ns tables (convert.py rule)."""
    for attr in ("EQ_ABLE", "CMP_ABLE"):
        base = dict(getattr(ns, attr, {}) or {})
        table = {tid: True for tid in registry}

        def merged():
            m = dict(base)
            m.update(table)
            return m

        changed = True
        while changed:
            changed = False
            for tid, variants in registry.items():
                if not table[tid]:
                    continue
                m = merged()
                if not all(_able_local(fty, m) for fields in variants for fty in fields):
                    table[tid] = False
                    changed = True
        getattr(ns, attr).update(table)


def register_machine_types(ns, b, events_by_id, types_by_id):
    """Register synthetic TYPES entries for one behaviour's machine ADTs and the
    payload structs of its received/emitted events (idempotent; shapes exactly
    as emitted in strata-machines.nl / strata-events.nl, whose type names are
    pascal(synthetic tid)). Returns the info dict used by the builder."""
    pascal, snake = ns.pascal, ns.snake
    bid = b["id"]
    bp = pascal(bid)
    # missing spec types (dumps are identical in this corpus; harmless if absent)
    for tid, t in (types_by_id or {}).items():
        if tid not in ns.TYPES:
            ns.TYPES[tid] = t
    var_list = []
    seen_var_fields = set()
    for v in b.get("variables") or []:
        rtext = _var_repr_text(v)
        vty = ns.parse_ty(rtext)
        for ref in _named_refs(vty):
            if ref not in types_by_id and ref not in ("timestamp", "duration", "uuid", "json"):
                raise Refuse(f"var-repr-unresolved:{v.get('name')}:{ref}")
        fn = snake(v["name"])
        if fn in seen_var_fields:
            raise Refuse(f"var-field-name-collision:{fn}")
        seen_var_fields.add(fn)
        var_list.append((v["name"], rtext, vty))
    state_ids = [s.get("id") for s in b.get("states") or []]
    if len({pascal(s) for s in state_ids}) != len(state_ids):
        raise Refuse("state-variant-collision")
    recv_known, emit_known, recv_unk, emit_unk = received_emitted_ids(b, events_by_id)
    registry = {}

    def reg(tid, tdef):
        _register(ns, tid, tdef)
        registry[tid] = _tdef_field_tys(ns, ns.TYPES[tid])

    # shared host types (convert_behaviors SHARED_TYPES shapes)
    reg("delivery", {"id": "delivery", "kind": "enum",
                     "values": ["AtMostOnce", "AtLeastOnce"]})
    reg("receiver", {"id": "receiver", "kind": "struct",
                     "fields": [{"name": "v", "type": "string"}]})
    reg("machine-step-error", {"id": "machine-step-error", "kind": "union", "variants": [
        {"name": "NoTransition", "fields": [{"name": "state", "type": "string"},
                                            {"name": "event", "type": "string"}]},
        {"name": "Terminal", "fields": [{"name": "state", "type": "string"}]},
        {"name": "Rejected", "fields": [{"name": "reason", "type": "string"}]}]})
    # payload structs for received + emitted events
    payload_tid_by_event = {}
    for eid in dict.fromkeys(recv_known + emit_known):
        ev = events_by_id[eid]
        ptid = eid + "-payload"
        payload_tid_by_event[eid] = ptid
        fields = []
        seen = set()
        for f in ev.get("payload") or []:
            if f.get("type") is None:
                raise Refuse(f"payload-type-missing:{eid}.{f.get('name')}")
            fn = snake(f["name"])
            if fn in seen:
                raise Refuse(f"payload-field-name-collision:{eid}.{fn}")
            seen.add(fn)
            fields.append({"name": f["name"], "type": f["type"],
                           "optional": bool(f.get("optional"))})
        reg(ptid, {"id": ptid, "kind": "struct", "fields": fields})
    state_tid, vars_tid = bid + "-state", bid + "-vars"
    event_tid, emitted_tid = bid + "-event", bid + "-emitted"
    outcome_tid, emit_tid = bid + "-outcome", bid + "-emit"
    timer_tid, effectref_tid = bid + "-timer-command", bid + "-effect-ref"
    stepresult_tid = bid + "-step-result"
    reg(state_tid, {"id": state_tid, "kind": "enum",
                    "values": [pascal(s) for s in state_ids]})
    reg(vars_tid, {"id": vars_tid, "kind": "struct",
                   "fields": [{"name": n, "type": rt} for (n, rt, _t) in var_list]})
    for tid, eids in ((event_tid, recv_known), (emitted_tid, emit_known)):
        reg(tid, {"id": tid, "kind": "union", "variants": [
            {"name": pascal(eid),
             "fields": [{"name": "payload", "type": eid + "-payload"}]} for eid in eids]})
    reg(outcome_tid, {"id": outcome_tid, "kind": "struct", "fields": [
        {"name": "state", "type": state_tid}, {"name": "vars", "type": vars_tid},
        {"name": "emits", "type": f"list<{emit_tid}>"},
        {"name": "timers", "type": f"list<{timer_tid}>"},
        {"name": "sequence", "type": f"list<{effectref_tid}>"},
        {"name": "ignored", "type": "bool"}]})
    reg(emit_tid, {"id": emit_tid, "kind": "struct", "fields": [
        {"name": "receiver", "type": "receiver"}, {"name": "delivery", "type": "delivery"},
        {"name": "event", "type": emitted_tid}, {"name": "after_ms", "type": "option<u64>"}]})
    reg(timer_tid, {"id": timer_tid, "kind": "union", "variants": [
        {"name": "Set", "fields": [{"name": "name", "type": "string"},
                                   {"name": "after_ms", "type": "u64"},
                                   {"name": "event", "type": event_tid}]},
        {"name": "Cancel", "fields": [{"name": "name", "type": "string"}]}]})
    reg(effectref_tid, {"id": effectref_tid, "kind": "union", "variants": [
        {"name": "Emit", "fields": [{"name": "index", "type": "u64"}]},
        {"name": "Timer", "fields": [{"name": "index", "type": "u64"}]}]})
    reg(stepresult_tid, {"id": stepresult_tid, "kind": "union", "variants": [
        {"name": "Ok", "fields": [{"name": "outcome", "type": outcome_tid}]},
        {"name": "Err", "fields": [{"name": "error", "type": "machine-step-error"}]}]})
    _fixpoint(ns, registry)
    return {"bid": bid, "bp": bp, "vars": var_list,
            "var_index": {n: i for i, (n, _r, _t) in enumerate(var_list)},
            "state_ids": state_ids,
            "received": recv_known, "emitted": emit_known,
            "received_unknown": recv_unk, "emitted_unknown": emit_unk,
            "payload_tid_by_event": payload_tid_by_event,
            "state_tid": state_tid, "vars_tid": vars_tid, "event_tid": event_tid,
            "emitted_tid": emitted_tid, "outcome_tid": outcome_tid,
            "emit_tid": emit_tid, "timer_tid": timer_tid,
            "effectref_tid": effectref_tid, "stepresult_tid": stepresult_tid}


# ---------- machine expression inspection (spec-expr scope) ----------

_ALLOWED_KINDS = {"num", "str", "bool", "null", "ref", "un", "bin"}


def _walk_refs(e):
    k = e[0]
    if k == "ref":
        yield e[1]
    elif k == "bin":
        yield from _walk_refs(e[2])
        yield from _walk_refs(e[3])
    elif k == "un":
        yield from _walk_refs(e[2])


def _check_construct(e):
    if e[0] not in _ALLOWED_KINDS:
        raise Refuse(f"machine-expr-construct-{e[0]}")
    k = e[0]
    if k == "bin":
        _check_construct(e[2])
        _check_construct(e[3])
    elif k == "un":
        _check_construct(e[2])


def _check_refs(ast, var_names):
    _check_construct(ast)
    for path in _walk_refs(ast):
        if len(path) >= 2 and path[0] != "event":
            raise Refuse(f"cross-behaviour-read:{'.'.join(path)}")
        if len(path) >= 3:
            raise Refuse(f"event-path-deep:{'.'.join(path)}")
        if len(path) == 1 and path[0] == "event":
            raise Refuse("event-bare-ref")
        if len(path) == 1 and path[0] not in var_names and path[0] != "time":
            raise Refuse(f"unresolved-ref:{path[0]}")


def _uses_time(ast):
    return any(p[:1] == ["time"] for p in _walk_refs(ast))


def _has_checked_arith(e):
    k = e[0]
    if k == "bin":
        return e[1] in ("+", "-", "*", "/", "%") or _has_checked_arith(e[2]) or _has_checked_arith(e[3])
    if k == "un":
        return e[1] == "-" or _has_checked_arith(e[2])
    return False


def _literal_ast(v):
    """JSON literal (set/payload non-string values) -> strata_parse-shaped AST.
    Nested strings inside arrays are literals here, unlike top-level strings
    which are expressions (machines.rs literal() vs value())."""
    if isinstance(v, bool):
        return ("bool", v)
    if isinstance(v, int):
        return ("num", str(v)) if v >= 0 else ("un", "-", ("num", str(-v)))
    if isinstance(v, float):
        return ("num", str(int(v)) if float(v).is_integer() else repr(v))
    if isinstance(v, str):
        return ("str", v)
    if v is None:
        return ("null",)
    if isinstance(v, list):
        return ("list", [_literal_ast(x) for x in v])
    raise Refuse("literal-object-unsupported")


def _parse_expr(ns, src):
    parse = getattr(ns, "parse", None) or _parse
    if parse is None:
        raise Refuse("expr-parser-unavailable")
    try:
        return parse(src)
    except Exception as ex:
        raise Refuse(f"expr-parse-error:{str(ex)[:80]}")


# ---------- builder ----------

class _Builder:
    def __init__(self, elab, ns, b, ctx, info, cls):
        self.elab = elab
        self.ns = ns
        self.b = b
        self.ctx = ctx
        self.info = info
        self.cls = cls
        self.units = _units_for(ctx, b["id"])
        self.stats = collections.Counter()
        self._empty = {}

    # term helpers
    def lit_str(self, s):
        return f"lit(str({self.ns.nl_str(str(s))}))"

    def lit_u64(self, n):
        return f"lit(u64({int(n)}))"

    def lit_bool(self, v):
        return f"lit(bool({'true' if v else 'false'}))"

    def arr(self, elem_ty, elems):
        rt = self.ns.render_ty(elem_ty)
        t = self.ns.prim(f"arrEmpty({rt})", [])
        for e in elems:
            t = self.ns.prim(f"arrPush({rt})", [t, e])
        return t

    def empty_arr(self, key, elem_ty):
        if key not in self._empty:
            self._empty[key] = self.arr(elem_ty, [])
        return self._empty[key]

    def con(self, tid, ctor, args):
        return self.ns.con_term(tid, ctor, args)

    def outcome(self, state_term, vars_term, emits, timers, seq, ignored):
        info = self.info
        return self.con(info["outcome_tid"], info["bp"] + "Outcome", [
            state_term, vars_term,
            self.arr(("named", info["emit_tid"]), emits),
            self.arr(("named", info["timer_tid"]), timers),
            self.arr(("named", info["effectref_tid"]), seq),
            self.lit_bool(ignored)])

    def ok(self, outcome_term):
        return self.con(self.info["stepresult_tid"], "Ok", [outcome_term])

    def ignore_term(self, state_id, params):
        _sv, vars_var, _ev, _now = params
        st = self.con(self.info["state_tid"], self.ns.pascal(state_id), [])
        return self.ok(self.outcome(
            st, vars_var, [], [], [], True))

    # environments
    def make_env(self, struct_var, payload_var, payload_tid, now_var):
        env = {}
        varty = ("named", self.info["vars_tid"])
        for (vname, _rt, _t) in self.info["vars"]:
            env[vname] = self.elab.field_access(struct_var, varty, vname)
        env["event"] = (payload_var, ("named", payload_tid))
        env["time"] = (now_var, ("b", "timestamp"))
        return env

    # expression elaboration with named, transition-scoped refusals
    def elab_expr_text(self, src, expected, env, label):
        ast = _parse_expr(self.ns, src)
        try:
            _check_refs(ast, set(self.info["var_index"]))
        except Refuse as r:
            raise Refuse(f"{label}:{r}")
        if _has_checked_arith(ast):
            self.stats["checked-arith-exprs"] += 1
        try:
            term, _ty = self.elab.elab(ast, expected, env)
        except Refuse as r:
            raise Refuse(f"{label}:{r}")
        return term

    def elab_typed(self, ast, expected, env, label):
        try:
            term, _ty = self.elab.elab(ast, expected, env)
            return term
        except Refuse as first:
            if expected is not None and expected[0] == "option":
                try:
                    term, _ty = self.elab.elab(ast, expected[1], env)
                    return self.ns.con_option(expected[1], term)
                except Refuse:
                    pass
            raise Refuse(f"{label}:{first}")

    def elab_literal(self, raw, expected, env, label):
        try:
            ast = _literal_ast(raw)
        except Refuse as r:
            raise Refuse(f"{label}:{r}")
        return self.elab_typed(ast, expected, env, label)

    # values (set / payload field)
    def elab_value(self, raw, declared_ty, opt_flag, env, label):
        """Mirror machines.rs payload()/value(): strings are expressions at the
        field type (Some-wrapped when the field is optional), other JSON values
        are literals."""
        eff = self.ns.eff_ty(declared_ty, opt_flag)
        if isinstance(raw, str):
            return self.elab_expr_text(raw, eff, env, label)
        return self.elab_literal(raw, eff, env, label)

    def payload_term(self, event_id, entries, env, label):
        ns = self.ns
        ev = self.ctx["events_by_id"][event_id]
        declared = ev.get("payload") or []
        names = {f["name"] for f in declared}
        for k in entries:
            if k not in names:
                raise Refuse(f"{label}:payload-field-unknown:{event_id}.{k}")
        args = []
        for f in declared:
            fname = f["name"]
            fty = ns.parse_ty(f["type"])
            opt = bool(f.get("optional"))
            eff = ns.eff_ty(fty, opt)
            flabel = f"{label}:payload:{event_id}.{fname}"
            if fname not in entries:
                if eff[0] == "option":
                    args.append(ns.con_option(eff[1], None))
                    continue
                raise Refuse(f"{flabel}:payload-field-missing:{event_id}.{fname}")
            raw = entries[fname]
            if raw is None:
                if eff[0] == "option":
                    args.append(ns.con_option(eff[1], None))
                    continue
                raise Refuse(f"{flabel}:payload-literal-null:{event_id}.{fname}")
            if isinstance(raw, str):
                self.stats["payload-exprs"] += 1
            args.append(self.elab_value(raw, fty, opt, env, flabel))
        ptid = self.info["payload_tid_by_event"][event_id]
        return self.con(ptid, ns.pascal(event_id) + "Payload", args)

    def rebuild_vars(self, prev_var, idx, new_term):
        binders = [self.elab.fresh("F") for _ in self.info["vars"]]
        args = list(binders)
        args[idx] = new_term
        ctor = self.con(self.info["vars_tid"], self.info["bp"] + "Vars", args)
        return f"case({prev_var}, [[{', '.join(binders)}] => {ctor}])"

    # one transition body -> Ok(outcome) term (with let-bound next-vars)
    def transition_body(self, t, payload_var, payload_tid, params):
        _sv, vars_var, _ev, now_var = params
        info, ns = self.info, self.ns
        tid = t.get("id")
        bindings = []
        next_var = vars_var
        emits, timers, seq = [], [], []
        emit_idx = timer_idx = 0
        for i, e in enumerate(t.get("effects") or []):
            label = f"{tid}:effect{i + 1}"
            kind, det = effect_class(e)
            env = self.make_env(next_var, payload_var, payload_tid, now_var)
            if kind == "set":
                var = det["variable"]
                if var not in info["var_index"]:
                    raise Refuse(f"{label}:set-unknown-variable:{var}")
                self.stats["effect-set"] += 1
                idx = info["var_index"][var]
                vty = info["vars"][idx][2]
                if isinstance(det["to"], str):
                    vterm = self.elab_expr_text(det["to"], vty, env, f"{label}:set:{var}")
                else:
                    vterm = self.elab_literal(det["to"], vty, env, f"{label}:set:{var}")
                nv = self.elab.fresh("Next")
                bindings.append((nv, self.rebuild_vars(next_var, idx, vterm)))
                next_var = nv
            elif kind == "emit":
                self.stats["effect-emit"] += 1
                if det["link"]:
                    raise Refuse(f"{label}:emit-link:{','.join(det['link'])}")
                if det.get("to") is None:
                    tgt = det.get("target")
                    raise Refuse(f"{label}:emit-unaddressed-no-to:{det['event']}"
                                 + (f":target={tgt}" if tgt else ""))
                if not isinstance(det["to"], str):
                    raise Refuse(f"{label}:emit-to-nonliteral")
                ev = self.ctx["events_by_id"].get(det["event"])
                if ev is None:
                    raise Refuse(f"{label}:event-unknown-emitted:{det['event']}")
                delivery = ev.get("delivery")
                if delivery not in ("at-most-once", "at-least-once"):
                    raise Refuse(f"{label}:emit-delivery-missing:{det['event']}")
                after = det.get("after")
                if after is None:
                    ms = 0
                else:
                    ms = delay_ms(after, self.units)
                    if ms is None:
                        raise Refuse(f"{label}:emit-after-not-whole-ms:{after!r}:units={self.units}")
                if ms > 0:
                    self.stats["effect-emit-delayed"] += 1
                pterm = self.payload_term(det["event"], det["payload"], env, label)
                emitted_term = self.con(info["emitted_tid"], ns.pascal(det["event"]), [pterm])
                recv = self.con("receiver", "Receiver", [self.lit_str(det["to"])])
                dterm = self.con("delivery", "AtLeastOnce" if delivery == "at-least-once" else "AtMostOnce", [])
                after_opt = (ns.con_option(("b", "u64"), None) if ms == 0
                             else ns.con_option(("b", "u64"), self.lit_u64(ms)))
                emits.append(self.con(info["emit_tid"], info["bp"] + "Emit",
                                      [recv, dterm, emitted_term, after_opt]))
                seq.append(self.con(info["effectref_tid"], "Emit", [self.lit_u64(emit_idx)]))
                emit_idx += 1
            elif kind == "timer":
                self.stats["effect-timer"] += 1
                ms = delay_ms(det.get("after"), self.units) if det.get("after") is not None else None
                if ms is None:
                    raise Refuse(f"{label}:timer-after-not-whole-ms:{det.get('after')!r}:units={self.units}")
                if det["event"] not in self.ctx["events_by_id"]:
                    raise Refuse(f"{label}:event-unknown-timer:{det['event']}")
                pterm = self.payload_term(det["event"], det["payload"], env, label)
                ev_term = self.con(info["event_tid"], ns.pascal(det["event"]), [pterm])
                timers.append(self.con(info["timer_tid"], "Set",
                                       [self.lit_str(det["name"]), self.lit_u64(ms), ev_term]))
                seq.append(self.con(info["effectref_tid"], "Timer", [self.lit_u64(timer_idx)]))
                timer_idx += 1
            elif kind == "cancel":
                self.stats["effect-cancel"] += 1
                timers.append(self.con(info["timer_tid"], "Cancel", [self.lit_str(det["name"])]))
                seq.append(self.con(info["effectref_tid"], "Timer", [self.lit_u64(timer_idx)]))
                timer_idx += 1
            elif kind in ("set-sampled", "set-no-to"):
                raise Refuse(f"{label}:{kind}:{det.get('variable')}")
            else:
                raise Refuse(f"{label}:effect-unsupported:{kind}")
        st = self.con(info["state_tid"], ns.pascal(t.get("to")), [])
        body = self.ok(self.outcome(st, next_var, emits, timers, seq, False))
        for var, term in reversed(bindings):
            body = f"({var} is {term}, {body})"
        return body

    def group_chain(self, group, state_id, payload_var, payload_tid, params):
        _sv, vars_var, _ev, now_var = params
        env = self.make_env(vars_var, payload_var, payload_tid, now_var)
        branches = []
        unguarded_body = None
        for t in group:
            tid = t.get("id")
            gterm = None
            if t.get("guard"):
                self.stats["guards"] += 1
                if isinstance(t["guard"], str):
                    ast = _parse_expr(self.ns, t["guard"])
                    if _uses_time(ast):
                        self.stats["transitions-using-time"] += 1
                    if _has_checked_arith(ast):
                        self.stats["transitions-checked-arith"] += 1
                gterm = self.elab_expr_text(t["guard"], ("b", "bool"), env, f"{tid}:guard")
            # checked-arith exposure in set/payload strings (counted at expr level too)
            body = self.transition_body(t, payload_var, payload_tid, params)
            self.stats["transitions-generated"] += 1
            if gterm is None:
                unguarded_body = body
                break
            branches.append((gterm, body))
        chain = unguarded_body if unguarded_body is not None else self.ignore_term(state_id, params)
        for gterm, body in reversed(branches):
            chain = f"( {gterm} -> {body} ; {chain} )"
        return chain

    def build(self, params):
        info, ns, b = self.info, self.ns, self.b
        transitions = b.get("transitions") or []
        live = [t for t in transitions if not t.get("faultOnly")]
        self.stats["transitions-total"] = len(transitions)
        self.stats["transitions-faultonly-skipped"] = len(transitions) - len(live)
        # groups: state order, then first-appearance event order (machines.rs:1066-1084)
        groups = {}
        for sid in info["state_ids"]:
            seen = []
            for t in live:
                if t.get("from") == sid and t.get("on") not in seen:
                    seen.append(t.get("on"))
            for on in seen:
                grp = [t for t in live if t.get("from") == sid and t.get("on") == on]
                # truncate after first unguarded (machines.rs arm() break)
                cut = []
                for t in grp:
                    cut.append(t)
                    if not t.get("guard"):
                        break
                self.stats["transitions-dead-skipped"] += len(grp) - len(cut)
                groups[(sid, on)] = cut
        self.stats["groups"] = len(groups)
        _sv, _vars_var, event_var, _now = params
        state_alts = []
        for sid in info["state_ids"]:
            ev_alts = []
            for eid in info["received"]:
                binder = self.elab.fresh("Payload")
                grp = groups.get((sid, eid))
                if grp:
                    term = self.group_chain(grp, sid, binder,
                                            info["payload_tid_by_event"][eid], params)
                else:
                    term = self.ignore_term(sid, params)
                ev_alts.append(f"[{binder}] => {term}")
            ev_case = f"case({event_var}, [{', '.join(ev_alts)}])"
            state_alts.append(f"[ ] => {ev_case}")
        return f"case({_sv}, [{', '.join(state_alts)}])"


def _generated_expr_texts(b, transitions):
    """Guard/set-string/payload-string texts of the given transitions."""
    out = []
    for t in transitions:
        if isinstance(t.get("guard"), str):
            out.append(t["guard"])
        for e in t.get("effects") or []:
            kind, det = effect_class(e)
            if kind == "set" and isinstance(det.get("to"), str):
                out.append(det["to"])
            if kind in ("emit", "timer"):
                out += [x for x in (det.get("payload") or {}).values() if isinstance(x, str)]
    return out


def elab_machine_step(elab, behavior_dict, machine_types=None):
    """Elaborate one generated machine's step body. Returns (term, ty) with
    ty = ("named", <bid>-step-result). Registers synthetic types in the convert
    namespace, sets elab.mach_params (the four parameter variables, in order),
    elab.mach_helpers ({}, reserved) and elab.mach_stats (census counters).
    Raises convert.Refuse with a named reason on any specc/native refusal."""
    ns = _ns(elab)
    if ns is None:
        raise Refuse("convert-namespace-unavailable")
    if not hasattr(elab, "mach_helpers"):
        elab.mach_helpers = {}
    b = behavior_dict
    ctx = normalize_machine_types(machine_types)
    events_by_id, types_by_id = ctx["events_by_id"], ctx["types_by_id"]
    components = ctx["components"] or {}
    if components:
        cls = behavior_class(b, components)
    elif b.get("level") != "implementation":
        cls = "model"
    elif b.get("realisation") == "target":
        cls = "impl-target-stored"
    else:
        cls = "impl-shipped-stored"
    bid = b.get("id", "<unknown>")
    if cls == "model":
        raise Refuse("machine-step:model-level-no-generated-step")
    if cls == "impl-client":
        raise Refuse("machine-step:client-js-step-not-translated")
    try:
        info = register_machine_types(ns, b, events_by_id, types_by_id)
    except Refuse as r:
        raise Refuse(f"{bid}:{r}")
    state_ids = info["state_ids"]
    if not state_ids:
        raise Refuse(f"{bid}:state-unknown:no-states")
    if b.get("initial") not in state_ids:
        raise Refuse(f"{bid}:initial-state-unknown:{b.get('initial')}")
    if info["received_unknown"]:
        raise Refuse(f"{bid}:event-unknown-received:{','.join(info['received_unknown'])}")
    if info["emitted_unknown"]:
        raise Refuse(f"{bid}:event-unknown-emitted:{','.join(info['emitted_unknown'])}")
    if not info["received"]:
        raise Refuse(f"{bid}:no-received-events")
    for t in b.get("transitions") or []:
        for end in ("from", "to"):
            if t.get(end) not in state_ids:
                raise Refuse(f"{bid}:transition-state-unknown:{t.get('id')}:{end}={t.get(end)}")
    # parameters first: State1/Vars2/Event3/Now4 on a fresh Elab (hole parity)
    params = [elab.fresh("State"), elab.fresh("Vars"), elab.fresh("Event"), elab.fresh("Now")]
    elab.mach_params = params
    builder = _Builder(elab, ns, b, ctx, info, cls)
    elab.mach_stats = builder.stats
    # time-unit check over generated (non-faultOnly, non-dead) transitions,
    # mirroring machines.rs:1085-1096 (only when `time` is actually read)
    live = [t for t in (b.get("transitions") or []) if not t.get("faultOnly")]
    generated = []
    seen_ung = set()
    for t in live:
        key = (t.get("from"), t.get("on"))
        if key in seen_ung:
            continue
        generated.append(t)
        if not t.get("guard"):
            seen_ung.add(key)
    uses_time = False
    for src in _generated_expr_texts(b, generated):
        try:
            if _uses_time(_parse_expr(ns, src)):
                uses_time = True
                break
        except Refuse:
            pass  # the real refusal is raised during elaboration below
    units = builder.units
    if uses_time and units not in ([], ["ms"]):
        raise Refuse(f"{bid}:time-unit-mismatch:units={units}:machine reads time")
    builder.stats["behaviours-using-time"] = 1 if uses_time else 0
    builder.stats["transitions-total"] = len(b.get("transitions") or [])
    builder.stats["transitions-faultonly-skipped"] = sum(
        1 for t in (b.get("transitions") or []) if t.get("faultOnly"))
    body = builder.build(params)
    return (body, ("named", info["stepresult_tid"]))


# ---------- census / fragment generation ----------

def _doc_str(ns, s):
    s = "".join(ch if (ch in "\n\t" or ord(ch) >= 0x20) else " " for ch in str(s))
    return ns.nl_str(s)


def _def_type_line(ns, b, info):
    ret = ns.render_ty(("named", info["stepresult_tid"]))
    parts = [ns.render_ty(("named", info["state_tid"])),
             ns.render_ty(("named", info["vars_tid"])),
             ns.render_ty(("named", info["event_tid"])),
             ns.render_ty(("b", "timestamp"))]
    ty_s = ret
    for pt in reversed(parts):
        ty_s = f"arrow({pt}, [], {ty_s})"
    return f"def strata.fn.machine_{ns.snake(b['id'])} :: {ty_s}."


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    spec_path = SPEC_FULL
    for a in argv:
        if a.endswith(".json"):
            spec_path = pathlib.Path(a)
    ns = _ns()
    if ns is None:
        print("convert.py not importable; cannot elaborate")
        return 1
    spec = json.load(open(spec_path, encoding="utf-8"))
    components = _by_id_coll(spec.get("components"))
    events_by_id = _by_id_coll(spec.get("events"))
    types_by_id = _by_id_coll(spec.get("types"))
    ctx = {"events_by_id": events_by_id, "types_by_id": types_by_id,
           "components": components, "scenarios": spec.get("scenarios") or [],
           "behaviors_by_id": _by_id_coll(spec.get("behaviors")), "time_units": {}}
    behaviours = spec.get("behaviors") or []
    by_class = collections.Counter(behavior_class(b, components) for b in behaviours)
    fragment = ["module strata.fn.", ""]
    records = []
    totals = collections.Counter()
    refusal_taxonomy = collections.Counter()
    for b in behaviours:
        cls = behavior_class(b, components)
        rec = {"id": b["id"], "class": cls, "status": None, "reasons": []}
        records.append(rec)
        ntrans = len(b.get("transitions") or [])
        rec["transitions"] = ntrans
        if cls == "impl-client":
            rec["status"] = "classified-client"
            rec["reasons"] = ["machine-step:client-js-step-not-translated"]
            totals["client-classified"] += 1
            continue
        if cls == "model":
            rec["status"] = "model-not-generated"
            totals["model-not-generated"] += 1
            continue
        elab = ns.Elab({"id": b["id"]})
        try:
            term, _ty = elab_machine_step(elab, b, ctx)
        except Refuse as r:
            rec["status"] = "refused"
            rec["reasons"] = [str(r)]
            key = str(r).split(":", 2)[-1].split(":")[0] if ":" in str(r) else str(r)
            refusal_taxonomy[key] += 1
            totals["refused"] += 1
            continue
        except Exception as ex:  # census must not crash on one behaviour
            rec["status"] = "refused"
            rec["reasons"] = [f"internal-error:{type(ex).__name__}:{ex}"]
            refusal_taxonomy["internal-error"] += 1
            totals["refused"] += 1
            continue
        rec["status"] = "emitted"
        rec["stats"] = dict(getattr(elab, "mach_stats", {}))
        rec["params"] = list(getattr(elab, "mach_params", []))
        totals["emitted"] += 1
        for k, v in rec["stats"].items():
            totals[k] += v
        info = register_machine_types(ns, b, events_by_id, types_by_id)
        fragment.append(_def_type_line(ns, b, info))
        fragment.append(f"strata.fn.machine_{ns.snake(b['id'])}({', '.join(rec['params'])}) := {term}.")
        st = rec["stats"]
        doc = (f"WG-6882 machine step for behavior {b['id']} class {cls}: "
               f"{st.get('transitions-generated', 0)} generated transitions in {st.get('groups', 0)} "
               f"(state,event) groups; guards {st.get('guards', 0)}; "
               f"effects set={st.get('effect-set', 0)} emit={st.get('effect-emit', 0)} "
               f"timer={st.get('effect-timer', 0)} cancel={st.get('effect-cancel', 0)}; "
               f"faultOnly skipped {st.get('transitions-faultonly-skipped', 0)}; "
               f"dead-after-unguarded skipped {st.get('transitions-dead-skipped', 0)}; "
               f"checked-arithmetic exprs {st.get('checked-arith-exprs', 0)} fault natively "
               f"instead of StepError::Rejected (convert_steps REPORT).")
        fragment.append(f"note strata.fn.machine_{ns.snake(b['id'])} :: doc({_doc_str(ns, doc)}).")
        fragment.append("")
    frag_path = OUT_DIR / "strata-machine-steps.nl"
    frag_path.write_text("\n".join(fragment) + "\n", encoding="utf-8")
    # ---- census ----
    L = []
    add = L.append
    add("STRATA MACHINE STEPS -> NOEMA (.nl)  CENSUS  (WG-6882 child)")
    add(f"spec dump: {spec_path}")
    add(f"types/step types already emitted (not redefined): "
        f"C:\\dev\\noema\\out\\strata-store\\native\\work\\behaviors\\strata-machines.nl + strata-events.nl")
    add("translator: convert_steps.py elab_machine_step(elab, behavior, machine_types),")
    add("helpers via _ns(elab) (errors_op pattern) over convert.py Elab; Refuse = convert.Refuse.")
    add("")
    add("== POPULATION ==")
    add(f"behaviours total: {len(behaviours)}")
    for cls, n in sorted(by_class.items()):
        add(f"class {cls}: {n}")
    add("generated machines in scope (impl-*-stored; no impl memory in this dump): "
        f"{by_class.get('impl-shipped-stored', 0) + by_class.get('impl-target-stored', 0)} "
        f"= shipped {by_class.get('impl-shipped-stored', 0)} + target {by_class.get('impl-target-stored', 0)}")
    add(f"client classified separately (JS web machines, not attempted): {by_class.get('impl-client', 0)}")
    add(f"model (specc generates nothing): {by_class.get('model', 0)}")
    add("")
    add("== GENERATED STEP ACCOUNTING ==")
    add(f"emitted: {totals['emitted']}; refused: {totals['refused']}")
    gen = [r for r in records if r["class"] in ("impl-shipped-stored", "impl-target-stored",
                                                "impl-shipped-memory", "impl-target-memory")]
    add(f"transitions in generated behaviours: {sum(r['transitions'] for r in gen)}")
    add(f"transitions generated (elaborated): {totals['transitions-generated']}")
    add(f"faultOnly transitions skipped: {totals['transitions-faultonly-skipped']}")
    add(f"dead transitions after first unguarded in group skipped: {totals['transitions-dead-skipped']}")
    add(f"(state,event) groups: {totals['groups']}; transitions with guard: {totals['guards']}")
    add(f"effects: set={totals['effect-set']} emit={totals['effect-emit']} "
        f"(delayed emit-after>0: {totals['effect-emit-delayed']}) "
        f"timer={totals['effect-timer']} cancel={totals['effect-cancel']}")
    add(f"payload string expressions elaborated: {totals['payload-exprs']}; "
        f"checked-arithmetic expressions (native-fault divergence exposure): {totals['checked-arith-exprs']}")
    add(f"behaviours reading time: {totals['behaviours-using-time']}")
    _impl = [b for b in behaviours if behavior_class(b, components) in
             ("impl-shipped-stored", "impl-target-stored", "impl-shipped-memory", "impl-target-memory")]
    _t_arith = _t_time = 0
    _elapsed = []
    _units_dist = collections.Counter()
    for _b in _impl:
        _units_dist[tuple(_units_for(ctx, _b["id"]))] += 1
        _rk, _ek, _ru, _eu = received_emitted_ids(_b, events_by_id)
        if any((events_by_id.get(e) or {}).get("elapsed") for e in _rk):
            _elapsed.append(_b["id"])
        for _t in _b.get("transitions") or []:
            _has_a = _has_t = False
            for _src in _generated_expr_texts(_b, [_t]):
                try:
                    _ast = _parse_expr(ns, _src)
                except Refuse:
                    continue
                if _has_checked_arith(_ast):
                    _has_a = True
                if _uses_time(_ast):
                    _has_t = True
            _t_arith += 1 if _has_a else 0
            _t_time += 1 if _has_t else 0
    add(f"transitions with a checked-arithmetic-capable guard/set/payload expression: {_t_arith} "
        f"of {totals['transitions-generated']} generated (native-fault divergence exposure)")
    add(f"transitions reading time: {_t_time}")
    add(f"scenario time_units distribution over generated behaviours: {dict(_units_dist)} "
        f"([] defaults to ms, ir.rs time_unit)")
    add(f"behaviours receiving an elapsed (timer) event - informational, stepped as ordinary "
        f"received events: {len(_elapsed)}: {', '.join(_elapsed)}")
    add("proper emit effects with no `to` in generated set: "
        f"{sum(1 for b in behaviours if behavior_class(b, components) in ('impl-shipped-stored','impl-target-stored') for t in b.get('transitions') or [] for e in t.get('effects') or [] if effect_class(e)[0] == 'emit' and effect_class(e)[1].get('to') is None)}")
    add("(timer effects carry an `emit` key naming their event; they are not emits.)")
    add("")
    add("== REFUSAL TAXONOMY (behaviour-level; first reason per refused behaviour) ==")
    if refusal_taxonomy:
        for k, n in sorted(refusal_taxonomy.items()):
            add(f"{k}: {n}")
    else:
        add("none")
    add("")
    add("== CLIENT CLASSIFICATION (separate, not attempted) ==")
    for r in records:
        if r["class"] == "impl-client":
            add(f"client\t{r['id']}\ttransitions={r['transitions']}\treason={r['reasons'][0]}")
    add("")
    add("== PER-BEHAVIOUR ACCOUNTING (generated set) ==")
    for r in gen:
        st = r.get("stats") or {}
        add(f"behavior\t{r['id']}\tclass={r['class']}\tstatus={r['status']}\t"
            f"transitions={r['transitions']}\tgenerated={st.get('transitions-generated', 0)}\t"
            f"groups={st.get('groups', 0)}\tguards={st.get('guards', 0)}\t"
            f"set={st.get('effect-set', 0)}\temit={st.get('effect-emit', 0)}\t"
            f"timer={st.get('effect-timer', 0)}\tcancel={st.get('effect-cancel', 0)}\t"
            + ("reason=" + "; ".join(r["reasons"]) if r["reasons"] else "reason=none"))
    census_path = OUT_DIR / "census.txt"
    census_path.write_text("\n".join(L) + "\n", encoding="utf-8")
    print(f"emitted {totals['emitted']}, refused {totals['refused']}, "
          f"client {totals['client-classified']}, model {totals['model-not-generated']}")
    print(f"wrote {frag_path}")
    print(f"wrote {census_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
