#!/usr/bin/env python3
"""Strata spec behaviours + events -> Noema language (.nl) machine representations.

WG-6886 (parent WG-6882). Mirrors specc's generated Rust machines; see REPORT
in census.txt header notes / the WG report for file:line evidence. Summary:

- specc generates Rust only for `level: "implementation"` behaviours
  (spec-compiler/src/load.rs:158-160 skips the rest). Per generated machine it
  emits, inside one inline module: a `State` enum, a `Vars` struct, one payload
  struct per used event, per-machine `Event` and `Emitted` enums, and a unit
  struct implementing `strata_runtime::Machine` (or an inherent pure `step`
  for memory machines). backend/machines.rs:1-51, 2521-2620, 2632-2706.
- Client-subject implementation machines are diverted to JavaScript
  (load.rs:161-181; web.rs:1-24): no Rust machine struct, `step` returns an
  outcome-or-ignored object and throws on StepError.
- This module emits, for EVERY behaviour (model-level included, labelled as
  having no generated counterpart), the analogous Noema types in the single
  `strata.types` module (names prefixed with the behaviour's PascalCase id,
  since Rust scopes them per machine module), the shared per-event payload
  structs (deduplicated: Rust re-emits them per machine module), an outcome
  bundle mirroring runtime `Outcome`/`Emit`/`TimerCommand`/`EffectRef`
  (crates/runtime/src/machine.rs:75-143), and a hole step def
  `strata.fn.machine_<snake id>` with the generated signature shape
  (state, vars, event, now: Timestamp) -> StepResult/Outcome. The hole's doc
  note carries the full transition table (from/on/to/guard/effects).

Conventions imported from convert.py (parse_ty/render_ty/pascal/snake/nl_str,
EQ_ABLE/CMP_ABLE tables) with local copies as fallback. Python only: no
cargo/lake, no noema-lang emit/commit.
"""
import collections
import json
import pathlib
import re
import sys

import pathlib as _pl; sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))  # pipeline root (strata_paths)
from strata_paths import FULL as SPEC_FULL, OUT_ROOT, SPEC_FRAGMENTS_DIR, first_existing
EXISTING_TYPES_NL = first_existing([OUT_ROOT / "strata-types.nl", SPEC_FRAGMENTS_DIR / "01-types.nl"])
OUT_DIR = OUT_ROOT / "work" / "behaviors"
try:
    import convert as _conv  # noqa: E402  (read-only reference translator)
    parse_ty = _conv.parse_ty
    render_ty = _conv.render_ty
    pascal = _conv.pascal
    snake = _conv.snake
    nl_str = _conv.nl_str
    _EQ0 = dict(_conv.EQ_ABLE)
    _CMP0 = dict(_conv.CMP_ABLE)
    CONVENTIONS_SRC = "imported from convert.py (pipeline root, via strata_paths)"
except Exception as _exc:  # fallback: verbatim copies of convert.py:22-99, 162-193
    CONVENTIONS_SRC = f"local copies of convert.py conventions (import failed: {_exc!r})"
    _EQ0 = _CMP0 = None

    def pascal(s):
        parts = [p for p in s.split("-") if p]
        return "".join(p[:1].upper() + p[1:] for p in parts)

    def snake(s):
        return s.replace("-", "_")

    class Refuse(Exception):
        pass

    def nl_str(s):
        out = []
        for ch in s:
            if ch == '"':
                out.append('\\"')
            elif ch == "\\":
                out.append("\\\\")
            elif ch == "\n":
                out.append("\\n")
            elif ch == "\r":
                out.append("\\r")
            elif ch == "\t":
                out.append("\\t")
            elif ord(ch) < 0x20:
                raise Refuse("string-control-char")
            else:
                out.append(ch)
        return '"' + "".join(out) + '"'

    BUILTINS = {"string", "bool", "u8", "u16", "u32", "u64", "i32", "i64", "u128", "i128",
                "char", "f64", "f32", "bytes", "timestamp", "duration", "uuid", "int", "json"}

    def parse_ty(s):
        if s is None:
            return ("unit",)
        s = str(s).strip()
        if s in BUILTINS:
            return ("b", s)
        if s == "unit":
            return ("unit",)
        m = re.match(r"^(list|set|option|shared|boxed)<(.*)>$", s, re.S)
        if m:
            if m.group(1) in ("shared", "boxed"):
                return parse_ty(m.group(2))
            return (m.group(1), parse_ty(m.group(2)))
        m = re.match(r"^map<(.+)>$", s, re.S)
        if m:
            inner = m.group(1)
            parts, depth, cur = [], 0, ""
            for c in inner:
                if c == "<":
                    depth += 1
                elif c == ">":
                    depth -= 1
                if c == "," and depth == 0:
                    parts.append(cur)
                    cur = ""
                else:
                    cur += c
            parts.append(cur)
            return ("map", parse_ty(parts[0]), parse_ty(parts[1]))
        return ("named", s)

    NL_BUILTIN = {"string": "str", "bool": "bool", "u8": "u8", "u16": "u16", "u32": "u32",
                  "u64": "u64", "i32": "i32", "i64": "i64", "u128": "u128", "i128": "i128",
                  "char": "char", "f64": "f64", "f32": "f32", "bytes": "bytes", "int": "int"}

    def nl_ty_name(tid):
        if tid == "timestamp":
            return "strata.types.Timestamp"
        if tid == "duration":
            return "strata.types.DurationMs"
        if tid == "uuid":
            return "strata.types.Uuid"
        if tid == "json":
            return "strata.types.Json"
        return "strata.types." + pascal(tid)

    def render_ty(ty):
        k = ty[0]
        if k == "b":
            b = ty[1]
            if b in NL_BUILTIN:
                return NL_BUILTIN[b]
            return f"adt({nl_ty_name(b)}, [])"
        if k == "unit":
            return "unit"
        if k == "list":
            return f"array({render_ty(ty[1])})"
        if k == "set":
            return f"set({render_ty(ty[1])})"
        if k == "option":
            return f"option({render_ty(ty[1])})"
        if k == "map":
            return f"map({render_ty(ty[1])}, {render_ty(ty[2])})"
        if k == "named":
            return f"adt({nl_ty_name(ty[1])}, [])"
        if k in ("shared", "boxed"):
            return render_ty(ty[1])
        raise Refuse(f"render-{k}")


class Refuse(Exception):
    pass


PSEUDO_BUILTINS = ("timestamp", "duration", "uuid", "json")
# parse_ty kinds that carry a named spec type
def named_refs(ty):
    """Yield spec type ids referenced by a parse_ty tuple ('named' + pseudo builtins)."""
    k = ty[0]
    if k == "b":
        if ty[1] in PSEUDO_BUILTINS:
            yield ty[1]
    elif k == "named":
        yield ty[1]
    elif k in ("list", "set", "option"):
        yield from named_refs(ty[1])
    elif k == "map":
        yield from named_refs(ty[1])
        yield from named_refs(ty[2])
    elif k in ("shared", "boxed"):
        yield from named_refs(ty[1])


def doc_str(s):
    """nl_str for doc text: sanitize stray control chars (counted by caller via census if needed)."""
    s = "".join(ch if (ch in "\n\t" or ord(ch) >= 0x20) else " " for ch in str(s))
    return nl_str(s)


def field_ty_nl(fty, opt):
    """convert.py:1076-1077 verbatim."""
    return f"option({render_ty(fty)})" if opt else render_ty(fty)


def adt_new(nl_name):
    return f"adt(strata.types.{nl_name}, [])"


# ---------- spec loading / classification (specc load.rs mirrors) ----------

def load_spec(path=SPEC_FULL):
    d = json.load(open(path, encoding="utf-8"))
    return d


def existing_type_names(path=EXISTING_TYPES_NL):
    txt = pathlib.Path(path).read_text(encoding="utf-8")
    return set(re.findall(r"^type \$(\w+)", txt, re.M))


def _is_not_implemented(components, subject):
    # load.rs:114-126: implementation.status == "not-implemented"
    impl = (components.get(subject) or {}).get("implementation") or {}
    return isinstance(impl, dict) and impl.get("status") == "not-implemented"


def _is_target(b, components):
    # load.rs:1023-1038 realisation_target(..., default=subject not-implemented);
    # invoked for behaviours at load.rs:167-174.
    r = b.get("realisation")
    if r == "target":
        return True
    if r == "shipped":
        return False
    return _is_not_implemented(components, b.get("subject"))


def _is_memory(b):
    # load.rs:1264-1279: storage.durability == "memory"
    return ((b.get("storage") or {}).get("durability") == "memory")


def behavior_class(b, components):
    """ specc classification: load.rs:158-181 (level/client diversion), 247-256
    (target split, then memory partition within shipped)."""
    if b.get("level") != "implementation":
        return "model"
    subject = components.get(b.get("subject")) or {}
    if subject.get("category") == "client":
        return "impl-client"
    tgt = "target" if _is_target(b, components) else "shipped"
    mem = "memory" if _is_memory(b) else "stored"
    return f"impl-{tgt}-{mem}"


def effect_class(e):
    """Mirror load.rs:1395-1463 effect() precedence exactly.

    Returns (kind, detail). kind in
    set | set-sampled | set-no-to | timer | cancel | emit | other-<k>.
    detail keys: set{variable,to} timer{name,after,event,payload}
    cancel{name} emit{event,to,target,after,payload,link} other{kind,raw}
    """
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
    """machines.rs:957-995 sets (faultOnly transitions included in received;
    timer events received; state ignores received), split known/unknown."""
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
    recv_known = [e["id"] for e in _event_order(events_by_id) if e["id"] in received]
    emit_known = [e["id"] for e in _event_order(events_by_id) if e["id"] in emitted]
    return recv_known, emit_known, recv_unknown, emit_unknown


def _event_order(events_by_id):
    # caller passes ordered dict (insertion = dump order)
    return list(events_by_id.values())


def var_ty(v):
    """Variable field type. specc keeps only repr (load.rs:1231-1242) and renders
    Vars fields from repr (machines.rs:914-955, 2118-2123). Model-level vars
    without repr have no generated counterpart: render from spec `type`
    (number->int for integer initials, bool, str) and tag the source."""
    if v.get("repr") is not None:
        return parse_ty(v["repr"]), "repr"
    t = v.get("type")
    if t == "number":
        init = v.get("initial")
        if isinstance(init, float) and not float(init).is_integer():
            return ("b", "f64"), "type-number-norepr-f64"
        return ("b", "int"), "type-number-norepr-int"
    if t == "boolean":
        return ("b", "bool"), "type-boolean"
    if t == "string":
        return ("b", "string"), "type-string"
    raise Refuse(f"var-type-{t}")


def _cross_ref_candidates(text, var_names):
    """Heuristic for machines.rs:1581-1591 (path len>=2 not starting `event`
    refused): dotted paths in guard/set/payload strings outside string
    literals whose head is not event/time/a variable."""
    if not isinstance(text, str):
        return []
    stripped = re.sub(r"'[^']*'", "''", text)
    out = set()
    for m in re.finditer(r"[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)+", stripped):
        full = m.group(0)
        head = full.split(".")[0]
        if head not in ("event", "time") and head not in var_names:
            out.add(full)
    return sorted(out)


def _json_compact(v):
    return json.dumps(v, ensure_ascii=False, separators=(", ", ": "))


def behavior_tags(b, events_by_id, types_by_id):
    """Specc-refusal / gap tags for one behaviour (machines.rs diagnostic codes
    and load.rs effect classification). Returns (tags list, counts dict)."""
    tags = []
    counts = collections.Counter()
    var_names = [v.get("name") for v in b.get("variables") or []]
    state_ids = {s.get("id") for s in b.get("states") or []}
    if b.get("initial") not in state_ids:
        tags.append(f"initial-state-unknown:{b.get('initial')}")
    recv_known, emit_known, recv_unk, emit_unk = received_emitted_ids(b, events_by_id)
    for x in recv_unk:
        tags.append(f"event-unknown-received:{x}")
    for x in emit_unk:
        tags.append(f"event-unknown-emitted:{x}")
    if not recv_known and not recv_unk:
        tags.append("no-received-events")
    for v in b.get("variables") or []:
        if "repr" not in v:
            counts["var-no-repr"] += 1
        if "initial" not in v:
            tags.append(f"var-missing-initial:{v.get('name')}")
        try:
            ty, _src = var_ty(v)
            for ref in named_refs(ty):
                if ref not in types_by_id and ref not in PSEUDO_BUILTINS:
                    tags.append(f"var-repr-unresolved:{v.get('name')}:{ref}")
        except Refuse as r:
            tags.append(f"var-{r}")
    for t in b.get("transitions") or []:
        counts["transitions"] += 1
        if t.get("guard"):
            counts["guard"] += 1
        if t.get("otherwise"):
            counts["otherwise"] += 1
        if t.get("faultOnly"):
            counts["faultOnly"] += 1
            tags.append("fault-only-transition") if "fault-only-transition" not in tags else None
        for end in ("from", "to"):
            if t.get(end) not in state_ids:
                tags.append(f"transition-state-unknown:{t.get('id')}:{t.get(end)}")
        for e in t.get("effects") or []:
            counts["effects"] += 1
            kind, det = effect_class(e)
            counts[f"effect-{kind}"] += 1
            if kind == "set" and det["variable"] not in var_names:
                tags.append(f"set-unknown-variable:{det['variable']}")
            if kind in ("set-sampled", "set-no-to"):
                tags.append(f"{kind}:{det.get('variable')}")
            if kind == "emit":
                if "to" not in e:
                    counts["emit-no-to"] += 1
                    tags.append("emit-unaddressed-no-to") if "emit-unaddressed-no-to" not in tags else None
                if det.get("target") == "reply":
                    counts["emit-target-reply"] += 1
                elif det.get("target") is not None:
                    tags.append(f"emit-target-other:{det.get('target')}")
                for lk in det["link"]:
                    tags.append(f"emit-link:{lk}")
                ev = events_by_id.get(det["event"])
                if ev is not None:
                    if "delivery" not in ev:
                        counts["emit-event-no-delivery"] += 1
                        tags.append(f"emit-event-delivery-missing:{det['event']}")
                    _payload_tags(det, ev, "emit", tags, counts)
                if "after" in e and e.get("after") is not None:
                    counts[f"emit-after-{type(e.get('after')).__name__}"] += 1
            if kind == "timer":
                if det["event"] not in events_by_id:
                    tags.append(f"event-unknown-timer:{det['event']}")
                else:
                    _payload_tags(det, events_by_id[det["event"]], "timer", tags, counts)
                counts[f"timer-after-{type(det.get('after')).__name__}"] += 1
            if kind.startswith("other-"):
                tags.append(f"{kind}-effect") if f"{kind}-effect" not in tags else None
            # cross-behaviour-read candidates in string expressions
            exprs = []
            if kind == "set" and isinstance(det.get("to"), str):
                exprs.append(det["to"])
            if kind in ("emit", "timer"):
                exprs += [x for x in (det.get("payload") or {}).values() if isinstance(x, str)]
            for x in exprs:
                for cand in _cross_ref_candidates(x, set(var_names)):
                    tags.append(f"cross-ref-candidate:{cand}")
        if isinstance(t.get("guard"), str):
            for cand in _cross_ref_candidates(t["guard"], set(var_names)):
                tags.append(f"cross-ref-candidate:{cand}")
    for ev_id in recv_known:
        if events_by_id[ev_id].get("elapsed"):
            tags.append(f"elapsed-event-received:{ev_id}")
    return sorted(set(tags)), counts


def _payload_tags(det, ev, prefix, tags, counts):
    """machines.rs:1736-1762 payload() refusals, mirrored as tags."""
    declared = {f["name"]: f for f in ev.get("payload") or []}
    given = det.get("payload") or {}
    for k in given:
        if k not in declared:
            tags.append(f"{prefix}-payload-field-unknown:{ev['id']}.{k}")
            counts[f"{prefix}-payload-field-unknown"] += 1
    for fname, f in declared.items():
        ty = parse_ty(f["type"]) if f.get("type") else ("unit",)
        omittable = bool(f.get("optional")) or ty[0] == "option"
        if not omittable and fname not in given:
            tags.append(f"{prefix}-payload-field-missing:{ev['id']}.{fname}")
            counts[f"{prefix}-payload-field-missing"] += 1


# ---------- eq/cmp fixpoint over existing + new types ----------

def _ty_able_new(ty, new_table, existing_table):
    k = ty[0]
    if k == "b":
        return ty[1] not in ("bytes", "json")
    if k == "unit":
        return True
    if k in ("list", "option"):
        return _ty_able_new(ty[1], new_table, existing_table)
    if k in ("set", "map"):
        return False
    if k == "named":
        return bool(existing_table.get(ty[1], False))
    if k == "namednew":
        return bool(new_table.get(ty[1], False))
    return False


def _fixpoint(new_variants, eq0, cmp0):
    """new_variants: {nl_name: [[field_ty,...], ...]}. Greatest fixpoint,
    same rule as convert.py _able_fixpoint (162-185), over existing tables."""
    if eq0 is None:
        eq0, cmp0 = {}, {}
    eq = {n: True for n in new_variants}
    cmp_ = {n: True for n in new_variants}

    def run(table, base):
        changed = True
        while changed:
            changed = False
            for name, variants in new_variants.items():
                if not table[name]:
                    continue
                for fields in variants:
                    for fty in fields:
                        if not _ty_able_new(fty, table, base):
                            table[name] = False
                            changed = True
                            break
        return table

    return run(eq, eq0), run(cmp_, cmp0)


def _existing_able_fallback(types_by_id):
    """Recompute EQ/CMP over full-dump types when convert.py was not imported.
    Mirrors convert.py variants_of/_able_fixpoint over the full dump."""
    def variants_of(tid):
        if tid == "timestamp":
            return [[("b", "i64")]]
        if tid == "duration":
            return [[("b", "u64")]]
        if tid == "uuid":
            return [[("b", "string")]]
        if tid == "json":
            return [[("b", "bool")]]
        t = types_by_id.get(tid)
        if t is None:
            return [[("b", "bytes")]]  # unknown: not able
        kind = t.get("kind")
        if kind in ("id", "scalar"):
            return [[parse_ty(t.get("repr") or "string")]]
        if kind == "enum":
            return [[] for _ in t.get("values") or []]
        if kind == "struct":
            return [[parse_ty(f["type"]) for f in t.get("fields") or []]]
        if kind == "union":
            return [[parse_ty(f["type"]) for f in v.get("fields") or []]
                    for v in t.get("variants") or []]
        return [[("b", "bytes")]]

    def fix():
        able = {tid: True for tid in types_by_id}
        able.update({"timestamp": True, "duration": True, "uuid": True, "json": False})

        def ok(ty):
            if ty[0] == "b":
                return ty[1] not in ("bytes", "json")
            if ty[0] == "unit":
                return True
            if ty[0] in ("list", "option"):
                return ok(ty[1])
            if ty[0] in ("set", "map"):
                return False
            if ty[0] == "named":
                return able.get(ty[1], False)
            return False

        changed = True
        while changed:
            changed = False
            for tid in types_by_id:
                if not able[tid]:
                    continue
                for fields in variants_of(tid):
                    for fty in fields:
                        if not ok(fty):
                            able[tid] = False
                            changed = True
                            break
        return able

    able = fix()
    return able, dict(able)


# ---------- emission ----------

def _check_name(name, registry):
    if not name or not name[0].isalpha():
        raise Refuse(f"name-invalid-{name}")
    if name in registry:
        raise Refuse(f"name-collision-{name}")
    registry.add(name)


def _transition_line(idx, t):
    flags = []
    if t.get("guard"):
        flags.append(f"guard: {t['guard']}")
    if t.get("otherwise"):
        flags.append("otherwise")
    if t.get("faultOnly"):
        flags.append("faultOnly")
    effs = []
    for e in t.get("effects") or []:
        kind, det = effect_class(e)
        if kind == "set":
            effs.append(f"set {det['variable']} := {_json_compact(det.get('to'))}")
        elif kind == "set-sampled":
            effs.append(f"set {det['variable']} := {_json_compact(det.get('to'))} (SAMPLED)")
        elif kind == "set-no-to":
            effs.append(f"set {det.get('variable')} := <no-to> {_json_compact(det.get('raw'))}")
        elif kind == "emit":
            s = f"emit {det['event']}"
            if det.get("to") is not None:
                s += f" to={det['to']}"
            if det.get("target") is not None:
                s += f" target={det['target']}"
            if det.get("after") is not None:
                s += f" after={_json_compact(det['after'])}"
            if det.get("payload"):
                s += f" payload={_json_compact(det['payload'])}"
            if det["link"]:
                s += f" link={','.join(det['link'])}"
            if "source" in e:
                s += f" source={_json_compact(e['source'])}"
            effs.append(s)
        elif kind == "timer":
            s = f"timer {det['name']} after={_json_compact(det.get('after'))} emit {det['event']}"
            if det.get("payload"):
                s += f" payload={_json_compact(det['payload'])}"
            if "source" in e:
                s += f" source={_json_compact(e['source'])}"
            effs.append(s)
        elif kind == "cancel":
            effs.append(f"cancel {det['name']}")
        else:
            effs.append(_json_compact(det.get("raw")))
    mid = (" [" + "; ".join(flags) + "]") if flags else ""
    return (f"[{idx}] {t.get('id')}: {t.get('from')} -{t.get('on')}->{t.get('to')}{mid}; "
            f"effects: {'; '.join(effs) if effs else 'none'}")


# Structured payload fact (WG-6922): in the event doc note, between the
# `domain:` segment and any `logging:` segment (logging stays last - the
# G4 loader anchors it at end-of-note):
#   optpayload <snake,>...    events[].payload[] with optional=true, in
#                             spec order; segment only when nonempty.
# The list is the authoritative `optional` flag, independent of the
# option(...) wrapper the payload decl carries (required option<T> and
# optional T collapse there; optional option<T> double-wraps). The legacy
# `(optional)` text in the `payload fields: [...]` inventory is unchanged.

def _optpayload_names(payload):
    """snake() names of optional payload fields, or None on a bad token."""
    out = []
    for f in payload or []:
        if f.get("optional"):
            n = snake(f["name"])
            if any(ch in n for ch in ' ;,=|"') or "\n" in n or "\t" in n:
                return None
            out.append(n)
    return out


def emit_events(spec, registry):
    """strata-events.nl body (module strata.types already written by caller is
    NOT included; returns (lines, records, new_variants))."""
    types_by_id = {t["id"]: t for t in spec.get("types") or []}
    events = spec.get("events") or []
    lines = []
    records = []
    new_variants = {}
    for ev in events:
        rec = {"id": ev["id"], "refused": None, "fields": 0, "used_by": 0}
        records.append(rec)
        pname = pascal(ev["id"]) + "Payload"
        try:
            _check_name(pname, registry)
        except Refuse as r:
            rec["refused"] = str(r)
            continue
        field_strs = []
        field_tys = []
        seen = set()
        ok = True
        inv = []
        for f in ev.get("payload") or []:
            if f.get("type") is None:
                rec["refused"] = f"payload-type-missing-{f.get('name')}"
                ok = False
                break
            ty = parse_ty(f["type"])
            bad = [ref for ref in named_refs(ty)
                   if ref not in types_by_id and ref not in PSEUDO_BUILTINS]
            if bad:
                rec["refused"] = f"payload-type-unresolved-{f.get('name')}:{bad[0]}"
                ok = False
                break
            fn = snake(f["name"])
            if fn in seen:
                rec["refused"] = f"payload-field-name-collision-{fn}"
                ok = False
                break
            seen.add(fn)
            opt = bool(f.get("optional"))
            field_strs.append(f"{fn}: {field_ty_nl(ty, opt)}")
            field_tys.append(("option", ty) if opt else ty)
            finv = f"{f['name']}: {f['type']}"
            if opt:
                finv += " (optional)"
            if f.get("sensitive"):
                finv += f" (sensitive={f['sensitive']})"
            inv.append(finv)
        if not ok:
            registry.discard(pname)
            continue
        ctor = f"{pname}({', '.join(field_strs)})" if field_strs else f"{pname}()"
        lines.append(f"type ${pname} :: {ctor}.")
        # derive placeholder; filled after fixpoint by caller via marker lines
        lines.append(f"derive ${pname} :: [eq, cmp].  # ABLE-EQCMP:{pname}")
        desc = (ev.get("description") or "").strip()
        doc = (f"event {ev['id']} '{ev.get('name')}': {desc} "
               f"payload fields: [{'; '.join(inv)}]" if inv else
               f"event {ev['id']} '{ev.get('name')}': {desc} no payload fields declared "
               f"(empty payload struct, as generated)")
        doc += (f"; delivery: {ev.get('delivery') or 'none'}; elapsed: {bool(ev.get('elapsed'))}; "
                f"domain: {bool(ev.get('domain'))}")
        optnames = _optpayload_names(ev.get("payload"))
        if optnames is None:
            rec["refused"] = f"optpayload-token-{ev.get('id')}"
            registry.discard(pname)
            continue
        if optnames:
            doc += "; optpayload " + ",".join(optnames)
        if ev.get("logging") is not None:
            doc += f"; logging: {_json_compact(ev.get('logging'))}"
        lines.append(f"note ${pname} :: doc({doc_str(doc)}).")
        new_variants[pname] = [field_tys]
        rec["fields"] = len(field_tys)
        rec["emitted_type"] = pname
    return lines, records, new_variants


SHARED_TYPES = [
    ("Delivery", "AtMostOnce() | AtLeastOnce()",
     "runtime Delivery (crates/runtime/src/machine.rs:31-50): emitter delivery guarantee "
     "from event.delivery; generated step maps at-least-once to AtLeastOnce else AtMostOnce "
     "(spec-compiler/src/backend/machines.rs:1972-1975)"),
    ("Receiver", "Receiver(v: str)",
     "runtime Receiver (crates/runtime/src/machine.rs:52-67): emit addressee id "
     "(effect to); transparent string wrapper in Rust"),
    ("MachineStepError", "NoTransition(state: str, event: str) | Terminal(state: str) | Rejected(reason: str)",
     "runtime StepError (crates/runtime/src/machine.rs:357-389): no-transition / terminal / "
     "rejected (checked-arithmetic overflow and other generated refusals)"),
]


def emit_machines(spec, registry):
    types_by_id = {t["id"]: t for t in spec.get("types") or []}
    events_by_id = {}
    for e in spec.get("events") or []:
        events_by_id[e["id"]] = e
    components = {c["id"]: c for c in spec.get("components") or []}
    lines = []
    records = []
    new_variants = {}
    # shared host types first
    for name, ctors, doc in SHARED_TYPES:
        _check_name(name, registry)
        lines.append(f"type ${name} :: {ctors}.")
        lines.append(f"derive ${name} :: [eq, cmp].  # ABLE-EQCMP:{name}")
        lines.append(f"note ${name} :: doc({doc_str(doc)}).")
        fields = [[("b", "string"), ("b", "string")], [("b", "string")], [("b", "string")]] \
            if name == "MachineStepError" else \
            [[("b", "string")]] if name == "Receiver" else [[], []]
        new_variants[name] = fields

    for b in spec.get("behaviors") or []:
        rec = {"id": b["id"], "refused": [], "class": behavior_class(b, components),
               "subject": b.get("subject"), "types": [], "step": None}
        records.append(rec)
        bp = pascal(b["id"])
        cls = rec["class"]

        def refuse_type(name, reason):
            rec["refused"].append(f"{name}:{reason}")

        # --- State enum (machines.rs:2630-2655) ---
        state_name = bp + "State"
        state_ids = [s.get("id") for s in b.get("states") or []]
        variants = [pascal(sid) for sid in state_ids]
        try:
            _check_name(state_name, registry)
            if len(variants) != len(set(variants)):
                raise Refuse("state-variant-collision")
            if any(not v or not v[0].isalpha() for v in variants):
                raise Refuse("state-variant-invalid")
            ctor_str = " | ".join(f"{v}()" for v in variants) if variants else "."
            lines.append(f"type ${state_name} :: {ctor_str}.")
            lines.append(f"derive ${state_name} :: [eq, cmp].  # ABLE-EQCMP:{state_name}")
            terminal = [s["id"] for s in b.get("states") or [] if s.get("terminal")]
            ignores = {s["id"]: s.get("ignores") for s in b.get("states") or [] if s.get("ignores")}
            doc = (f"behavior {b['id']} '{b.get('name')}' subject {b.get('subject')} class {cls}; "
                   f"initial: {b.get('initial')}; states: {', '.join(state_ids)}")
            if terminal:
                doc += f"; terminal: {', '.join(terminal)}"
            if ignores:
                doc += "; ignores: " + "; ".join(
                    f"{k} ignores {', '.join(v)}" for k, v in ignores.items())
            lines.append(f"note ${state_name} :: doc({doc_str(doc)}).")
            new_variants[state_name] = [[] for _ in variants]
            rec["types"].append(state_name)
        except Refuse as r:
            refuse_type(state_name, str(r))
            state_name = None

        # --- Vars struct (machines.rs:2657-2661; fields from repr) ---
        vars_name = bp + "Vars"
        _vars_added = False
        try:
            _check_name(vars_name, registry)
            _vars_added = True
            field_strs, field_tys, inv = [], [], []
            seen = set()
            for v in b.get("variables") or []:
                ty, src = var_ty(v)
                bad = [ref for ref in named_refs(ty)
                       if ref not in types_by_id and ref not in PSEUDO_BUILTINS]
                if bad:
                    raise Refuse(f"var-repr-unresolved-{v.get('name')}:{bad[0]}")
                fn = snake(v["name"])
                if fn in seen:
                    raise Refuse(f"var-field-name-collision-{fn}")
                seen.add(fn)
                field_strs.append(f"{fn}: {render_ty(ty)}")
                field_tys.append(ty)
                inv.append(f"{v['name']} (type {v.get('type')}"
                           + (f", repr {v.get('repr')}" if v.get("repr") else f", no repr -> {src}")
                           + f", initial {_json_compact(v.get('initial'))}) -> field {fn}")
            ctor = f"{bp}Vars({', '.join(field_strs)})" if field_strs else f"{bp}Vars()"
            lines.append(f"type ${vars_name} :: {ctor}.")
            lines.append(f"derive ${vars_name} :: [eq, cmp].  # ABLE-EQCMP:{vars_name}")
            doc = (f"behavior {b['id']} variables: [{'; '.join(inv)}]" if inv else
                   f"behavior {b['id']} variables: none (empty Vars struct, as generated)")
            lines.append(f"note ${vars_name} :: doc({doc_str(doc)}).")
            new_variants[vars_name] = [field_tys]
            rec["types"].append(vars_name)
        except Refuse as r:
            refuse_type(vars_name, str(r))
            if _vars_added:
                registry.discard(vars_name)
            vars_name = None

        # --- per-behaviour Event / Emitted enums (machines.rs:2230-2242, 2673-2706) ---
        recv_known, emit_known, recv_unk, emit_unk = received_emitted_ids(b, events_by_id)
        enum_names = {}
        for label, ids, suffix in (("Event", recv_known, "Event"), ("Emitted", emit_known, "Emitted")):
            ename = bp + suffix
            try:
                _check_name(ename, registry)
                if ids:
                    vstrs = []
                    vtys = []
                    seen = set()
                    for eid in ids:
                        v = pascal(eid)
                        if v in seen:
                            raise Refuse(f"event-variant-collision-{v}")
                        seen.add(v)
                        vstrs.append(f"{v}(payload: {adt_new(pascal(eid) + 'Payload')})")
                        vtys.append([("namednew", pascal(eid) + "Payload")])
                    lines.append(f"type ${ename} :: {' | '.join(vstrs)}.")
                else:
                    vtys = []
                    lines.append(f"type ${ename} :: .")
                lines.append(f"derive ${ename} :: [eq, cmp].  # ABLE-EQCMP:{ename}")
                doc = f"behavior {b['id']} {label.lower()} events (in events-section order): {', '.join(ids) if ids else 'none'}"
                lines.append(f"note ${ename} :: doc({doc_str(doc)}).")
                new_variants[ename] = vtys
                enum_names[label] = ename
                rec["types"].append(ename)
            except Refuse as r:
                refuse_type(ename, str(r))
                enum_names[label] = None

        # --- machine unit struct: only where specc generates one
        #     (impl stored machines.rs:2521; impl memory inherent :2590;
        #      client -> JS module web.rs, model -> nothing) ---
        if cls.startswith("impl-") and cls != "impl-client":
            try:
                _check_name(bp, registry)
                lines.append(f"type ${bp} :: {bp}().")
                lines.append(f"derive ${bp} :: [eq, cmp].  # ABLE-EQCMP:{bp}")
                stor = b.get("storage")
                trans = b.get("transaction")
                inst = b.get("instances")
                stor_txt = _json_compact(stor) if stor is not None else "none"
                doc = (f"machine unit struct for behavior {b['id']} class {cls} "
                       f"(specc module {'target_machines' if 'target' in cls else 'machines'}::{snake(b['id'])}); "
                       f"NAME={b['id']}; storage: {stor_txt}; "
                       f"transaction: {_json_compact(trans) if trans is not None else 'none'}; "
                       f"instances: {_json_compact(inst) if inst is not None else 'none'}")
                lines.append(f"note ${bp} :: doc({doc_str(doc)}).")
                new_variants[bp] = [[]]
                rec["types"].append(bp)
                rec["machine_unit"] = True
            except Refuse as r:
                refuse_type(bp, str(r))
                rec["machine_unit"] = False
        else:
            rec["machine_unit"] = False

        # --- outcome bundle (runtime machine.rs:75-143) ---
        bundle_ok = bool(state_name and vars_name and enum_names.get("Event")
                         and enum_names.get("Emitted"))
        bundle = []
        if bundle_ok:
            bundle = [
                (bp + "Outcome",
                 f"{bp}Outcome(state: {adt_new(state_name)}, "
                 f"vars: {adt_new(vars_name)}, "
                 f"emits: array({adt_new(bp + 'Emit')}), "
                 f"timers: array({adt_new(bp + 'TimerCommand')}), "
                 f"sequence: array({adt_new(bp + 'EffectRef')}), ignored: bool)",
                 [[("namednew", state_name),
                   ("namednew", vars_name),
                   ("list", ("namednew", bp + "Emit")),
                   ("list", ("namednew", bp + "TimerCommand")),
                   ("list", ("namednew", bp + "EffectRef")),
                   ("b", "bool")]]),
                (bp + "Emit",
                 f"{bp}Emit(receiver: {adt_new('Receiver')}, delivery: {adt_new('Delivery')}, "
                 f"event: {adt_new(enum_names['Emitted'])}, after_ms: option(u64))",
                 [[("namednew", "Receiver"), ("namednew", "Delivery"),
                   ("namednew", enum_names["Emitted"]),
                   ("option", ("b", "u64"))]]),
                (bp + "TimerCommand",
                 f"Set(name: str, after_ms: u64, event: {adt_new(enum_names['Event'])}) "
                 f"| Cancel(name: str)",
                 [[("b", "string"), ("b", "u64"),
                   ("namednew", enum_names["Event"])], [("b", "string")]]),
                (bp + "EffectRef", "Emit(index: u64) | Timer(index: u64)",
                 [[("b", "u64")], [("b", "u64")]]),
            ]
            if cls != "impl-client":
                bundle.append(
                    (bp + "StepResult",
                     f"Ok(outcome: {adt_new(bp + 'Outcome')}) | Err(error: {adt_new('MachineStepError')})",
                     [[("namednew", bp + "Outcome")], [("namednew", "MachineStepError")]]))
        else:
            refuse_type(bp + "Outcome", "step-types-incomplete")
        for bname, ctor_str, vtys in bundle:
            try:
                _check_name(bname, registry)
                lines.append(f"type ${bname} :: {ctor_str}.")
                lines.append(f"derive ${bname} :: [eq, cmp].  # ABLE-EQCMP:{bname}")
                doc = (f"behavior {b['id']} outcome-bundle type mirroring runtime "
                       f"(crates/runtime/src/machine.rs) for class {cls}")
                lines.append(f"note ${bname} :: doc({doc_str(doc)}).")
                new_variants[bname] = vtys
                rec["types"].append(bname)
            except Refuse as r:
                refuse_type(bname, str(r))
                bundle_ok = False

        # --- step def (hole) ---
        tags, counts = behavior_tags(b, events_by_id, types_by_id)
        rec["tags"] = tags
        rec["counts"] = dict(counts)
        rec["received"] = recv_known
        rec["emitted"] = emit_known
        rec["received_unknown"] = recv_unk
        rec["emitted_unknown"] = emit_unk
        if cls == "model":
            reason = "machine-step:model-level-no-generated-step"
            ret_name = bp + "StepResult"
        elif cls == "impl-client":
            reason = "machine-step:client-js-step-not-translated"
            ret_name = bp + "Outcome"
        elif cls.endswith("-memory"):
            reason = "machine-step:memory-pure-step-not-translated"
            ret_name = bp + "StepResult"
        elif "target" in cls:
            reason = "machine-step:target-stored-step-not-translated"
            ret_name = bp + "StepResult"
        else:
            reason = "machine-step:stored-step-not-translated"
            ret_name = bp + "StepResult"
        rec["step_reason"] = reason
        if state_name and vars_name and enum_names.get("Event") and bundle_ok:
            ret_ty = adt_new(ret_name)
            param_tys = [adt_new(state_name), adt_new(vars_name),
                         adt_new(enum_names["Event"]), adt_new("Timestamp")]
            ty_s = ret_ty
            for pt in reversed(param_tys):
                ty_s = f"arrow({pt}, [], {ty_s})"
            fn_name = "machine_" + snake(b["id"])
            lines.append(f"def strata.fn.{fn_name} :: {ty_s}.")
            lines.append(f"strata.fn.{fn_name}(State1, Vars2, Event3, Now4) := "
                         f"hole({ret_ty}, {doc_str(reason)}).")
            gen = ("none (model-level; specc load.rs skips non-implementation behaviours)"
                   if cls == "model" else
                   "JavaScript module (web.rs client machines); no Rust Machine impl"
                   if cls == "impl-client" else
                   f"Rust {'target_machines' if 'target' in cls else 'machines'}::{snake(b['id'])} "
                   f"({'Machine::step' if cls.endswith('-stored') else 'inherent pure step'})")
            header = (f"behavior {b['id']} '{b.get('name')}' subject {b.get('subject')} class {cls}; "
                      f"specc-generated: {gen}; initial: {b.get('initial')}; "
                      f"received: {len(recv_known)} known"
                      + (f" + unknown {', '.join(recv_unk)}" if recv_unk else "")
                      + f"; emitted: {len(emit_known)} known"
                      + (f" + unknown {', '.join(emit_unk)}" if emit_unk else "")
                      + f"; specc-tags: {', '.join(tags) if tags else 'none'}; transitions:")
            table = [header] + [_transition_line(i + 1, t)
                                for i, t in enumerate(b.get("transitions") or [])]
            lines.append(f"note strata.fn.{fn_name} :: doc({doc_str(chr(10).join(table))}).")
            rec["step"] = f"strata.fn.{fn_name}"
        else:
            rec["step"] = None
            rec["refused"].append(f"step:step-types-incomplete")
    return lines, records, new_variants


def _apply_derives(lines, eq, cmp_):
    """Replace internal derive-marker lines with real derive clauses (or drop
    them when not derivable, mirroring convert.py emit_types). Markers never
    reach the output: Noema has no comments."""
    out = []
    for ln in lines:
        if "# ABLE-EQCMP:" in ln:
            name = ln.rsplit("ABLE-EQCMP:", 1)[1].strip()
            ders = []
            if eq.get(name):
                ders.append("eq")
            if cmp_.get(name):
                ders.append("cmp")
            if ders:
                out.append(f"derive ${name} :: [{', '.join(ders)}].")
        else:
            out.append(ln)
    return out


def build_census(spec, ev_records, beh_records, eq0, cmp0):
    types_by_id = {t["id"]: t for t in spec.get("types") or []}
    events = spec.get("events") or []
    events_by_id = {e["id"]: e for e in events}
    components = {c["id"]: c for c in spec.get("components") or []}
    L = []
    add = L.append
    add("STRATA BEHAVIOURS + EVENTS -> NOEMA (.nl)  CENSUS  (WG-6886)")
    add(f"spec dump: {SPEC_FULL}")
    add(f"type conventions: {CONVENTIONS_SRC}")
    add(f"existing native types (not redefined): {EXISTING_TYPES_NL} "
        f"({len(existing_type_names())} types)")
    add("")
    add("== REPRESENTATION (see report for file:line evidence) ==")
    add("events: one shared payload struct type per event in strata-events.nl "
        "(module strata.types), mirroring specc per-event payload structs "
        "(backend/machines.rs:2213-2227) deduplicated across machines.")
    add("machines: per behaviour State enum / Vars struct / Event+Emitted enums / "
        "outcome bundle in strata-machines.nl (module strata.types), machine unit "
        "type only for specc-generated Rust machines, hole step def "
        "strata.fn.machine_<id> with the generated signature shape.")
    add("")
    # ---- events ----
    add("== EVENTS ==")
    add(f"total events: {len(events)}")
    add(f"emitted payload types: {sum(1 for r in ev_records if not r.get('refused'))}; "
        f"refused: {sum(1 for r in ev_records if r.get('refused'))}")
    add(f"with payload fields: {sum(1 for e in events if e.get('payload'))}; "
        f"empty payload (empty struct): {sum(1 for e in events if not e.get('payload'))}")
    add(f"delivery: {dict(collections.Counter(e.get('delivery') for e in events))}")
    add(f"elapsed=true: {sum(1 for e in events if e.get('elapsed'))}; "
        f"domain=true: {sum(1 for e in events if e.get('domain'))}; "
        f"logging present: {sum(1 for e in events if e.get('logging') is not None)}")
    pfields = [f for e in events for f in (e.get("payload") or [])]
    add(f"payload fields total: {len(pfields)}; optional: {sum(1 for f in pfields if f.get('optional'))}; "
        f"sensitive: {sum(1 for f in pfields if f.get('sensitive'))}")
    add("payload field types (top 25): " + ", ".join(
        f"{t}={n}" for t, n in collections.Counter(f.get("type") for f in pfields).most_common(25)))
    used = set()
    for b in spec.get("behaviors") or []:
        rk, ek, _ru, _eu = received_emitted_ids(b, events_by_id)
        used.update(rk); used.update(ek)
    add(f"events used by >=1 behaviour (on/emit/timer/ignores): {len(used)}; "
        f"unused by any behaviour: {len(events) - len(used)}")
    for r in ev_records:
        if r.get("refused"):
            add(f"EVENT REFUSED {r['id']}\t{r['refused']}")
    add("")
    add("-- per-event accounting (id, payload-field count, delivery, emitted type) --")
    rec_by_id = {r["id"]: r for r in ev_records}
    for e in events:
        r = rec_by_id.get(e["id"], {})
        add(f"event\t{e['id']}\tfields={len(e.get('payload') or [])}\t"
            f"delivery={e.get('delivery') or 'none'}\telapsed={bool(e.get('elapsed'))}\t"
            f"type={r.get('emitted_type') or 'REFUSED:' + str(r.get('refused'))}")
    add("")
    # ---- behaviours ----
    add("== BEHAVIOURS ==")
    beh = spec.get("behaviors") or []
    add(f"total behaviours: {len(beh)}")
    by_class = collections.Counter(behavior_class(b, components) for b in beh)
    for cls, n in sorted(by_class.items()):
        add(f"class {cls}: {n}")
    add("class key: model = no level:implementation (specc generates nothing); "
        "impl-shipped-stored = Rust machines module (12 generated + dispatch); "
        "impl-target-stored = Rust target_machines module (104 generated + dispatch); "
        "impl-client = JavaScript web machines (3); *-memory = inherent pure step "
        "(0 non-client in this dump; load.rs partitions memory within shipped only).")
    add(f"realisation as written: {dict(collections.Counter(b.get('realisation') for b in beh))}")
    add(f"level as written: {dict(collections.Counter(b.get('level') for b in beh))}")
    add(f"with variables: {sum(1 for b in beh if b.get('variables'))}; "
        f"no variables (empty Vars): {sum(1 for b in beh if not b.get('variables'))}")
    add(f"variables total: {sum(len(b.get('variables') or []) for b in beh)}; "
        f"with repr: {sum(1 for b in beh for v in (b.get('variables') or []) if 'repr' in v)}; "
        f"without repr: {sum(1 for b in beh for v in (b.get('variables') or []) if 'repr' not in v)}")
    add("variable spec types: " + str(dict(collections.Counter(
        v.get("type") for b in beh for v in (b.get("variables") or [])))))
    add("variable reprs: " + str(dict(collections.Counter(
        v.get("repr") for b in beh for v in (b.get("variables") or []) if "repr" in v))))
    add(f"initial forms: {dict(collections.Counter(type(b.get('initial')).__name__ for b in beh))} "
        f"(all are state-id strings); initial not in states: "
        f"{sum(1 for b in beh if b.get('initial') not in {s.get('id') for s in b.get('states') or []})}")
    add("subjects (behaviour count): " + ", ".join(
        f"{s}={n}" for s, n in collections.Counter(b.get("subject") for b in beh).most_common()))
    add(f"states per behaviour distribution: {dict(sorted(collections.Counter(len(b.get('states') or []) for b in beh).items()))}")
    add(f"terminal states total: {sum(1 for b in beh for s in (b.get('states') or []) if s.get('terminal'))}; "
        f"states with ignores: {sum(1 for b in beh for s in (b.get('states') or []) if s.get('ignores'))}")
    tot_trans = sum(len(b.get("transitions") or []) for b in beh)
    add(f"transitions total: {tot_trans}; with guard: {sum(1 for b in beh for t in (b.get('transitions') or []) if t.get('guard'))}; "
        f"with effects: {sum(1 for b in beh for t in (b.get('transitions') or []) if t.get('effects'))}; "
        f"otherwise: {sum(1 for b in beh for t in (b.get('transitions') or []) if t.get('otherwise'))}; "
        f"faultOnly: {sum(1 for b in beh for t in (b.get('transitions') or []) if t.get('faultOnly'))}")
    ek = collections.Counter()
    for b in beh:
        for t in b.get("transitions") or []:
            for e in t.get("effects") or []:
                kind, _det = effect_class(e)
                ek[kind] += 1
    add("effects by specc classification (load.rs effect()): " + str(dict(sorted(ek.items()))))
    add("")
    add("-- specc-refusal / gap tags by class (tags a generated Rust machine or a "
        "stepped-to-host translation would hit; model-level behaviours are expected to carry most) --")
    tag_by_class = {}
    for r in beh_records:
        c = tag_by_class.setdefault(r["class"], collections.Counter())
        for tag in r.get("tags") or []:
            key = tag.split(":")[0]
            c[key] += 1
        for k, v in (r.get("counts") or {}).items():
            c[f"count:{k}"] += v
    for cls in sorted(tag_by_class):
        add(f"class {cls}: " + (", ".join(f"{k}={v}" for k, v in sorted(tag_by_class[cls].items())) or "none"))
    add("")
    add("== EMITTED vs REFUSED ==")
    add(f"events: emitted {sum(1 for r in ev_records if not r.get('refused'))}, "
        f"refused {sum(1 for r in ev_records if r.get('refused'))}")
    add(f"behaviours: types emitted for "
        f"{sum(1 for r in beh_records if r['types'])} of {len(beh_records)}; "
        f"machine unit types emitted for {sum(1 for r in beh_records if r.get('machine_unit'))}; "
        f"step defs emitted (all hole): {sum(1 for r in beh_records if r.get('step'))}; "
        f"step defs refused: {sum(1 for r in beh_records if not r.get('step'))}")
    add("step hole reasons: " + str(dict(collections.Counter(
        r.get("step_reason") for r in beh_records))))
    for r in beh_records:
        if r["refused"]:
            add(f"BEHAVIOUR TYPE REFUSAL {r['id']}\t{'; '.join(r['refused'])}")
    add("")
    add("-- per-behaviour accounting (id, class, subject, states, vars, transitions, "
        "received/emitted known counts, types emitted, machine unit, step, specc tags) --")
    for r in beh_records:
        add(f"behavior\t{r['id']}\tclass={r['class']}\tsubject={r['subject']}\t"
            f"types={len(r['types'])}\tmachine-unit={'yes' if r.get('machine_unit') else 'no'}\t"
            f"step={r.get('step') or 'REFUSED'}\treason={r.get('step_reason')}\t"
            f"received={len(r.get('received') or [])}"
            + (f"(+unknown {len(r.get('received_unknown') or [])})" if r.get("received_unknown") else "")
            + f"\temitted={len(r.get('emitted') or [])}"
            + (f"(+unknown {len(r.get('emitted_unknown') or [])})" if r.get("emitted_unknown") else "")
            + f"\ttags=[{', '.join(r.get('tags') or [])}]"
            + (f"\trefused=[{'; '.join(r['refused'])}]" if r["refused"] else ""))
    add("")
    add("== INTEGRATION REQUESTS ==")
    add("1. Commit order: strata-events.nl + strata-machines.nl types land in module "
        "strata.types alongside existing strata-types.nl (no name collisions verified "
        "against its 544 types); step defs are strata.fn.* fully-qualified heads in a "
        "strata.types-prefixed file - confirm the front end accepts qualified def heads "
        "here (precedent: examples/noema-lang/app-agreement/view-cases.nl:1), else split "
        "step defs into their own module strata.fn. file at integration time.")
    add("2. Outcome bundle is per-behaviour monomorphic (Rust Outcome<M> is generic over "
        "the machine). If integration prefers one $Outcome(A,B,C,D) parametrized type "
        "(Tier1 type T(A)), regenerate bundle from this module's templates.")
    add("3. Step translation (replacing holes) needs: guard/set/payload expression "
        "elaboration (convert.py Elab over machine scope), checked-arithmetic overflow "
        "to StepError::Rejected, delay_ms conversion (ir.rs:956-988 needs scenario "
        "timeUnits), emit addressing decisions for model-level emits (no `to`), and "
        "initial-value defs mirroring Machine::initial (machines.rs:2539-2541).")
    add("4. Host effects with no Outcome field (resource use/acquire/release, emit "
        "links, reply addressing, sampled sets) need a runtime-trait decision "
        "(new Outcome field vs refusal) before any model-level behaviour with those "
        "effects can step to host.")
    add("5. Dispatch/routing tables (machines.rs dispatch modules) and storage "
        "conversions (from_record/to_record, Key/Record types) are out of scope here; "
        "storage/transaction/instances facts are recorded in machine-unit and step "
        "doc notes for that follow-up.")
    return "\n".join(L) + "\n"


def convert(spec):
    """Returns (events_text, machines_text, census_text, ev_records, beh_records)."""
    events_by_id = {e["id"]: e for e in spec.get("events") or []}
    if _EQ0 is None:
        eq0, cmp0 = _existing_able_fallback({t["id"]: t for t in spec.get("types") or []})
    else:
        eq0, cmp0 = _EQ0, _CMP0
    registry = set(existing_type_names())
    ev_lines, ev_records, ev_variants = emit_events(spec, registry)
    used_by = collections.Counter()
    for b in spec.get("behaviors") or []:
        rk, ek, _ru, _eu = received_emitted_ids(b, events_by_id)
        for x in set(rk) | set(ek):
            used_by[x] += 1
    for r in ev_records:
        r["used_by"] = used_by.get(r["id"], 0)
    m_lines, beh_records, m_variants = emit_machines(spec, registry)
    all_variants = dict(m_variants)
    all_variants.update(ev_variants)
    eq, cmp_ = _fixpoint(all_variants, eq0, cmp0)
    ev_lines = _apply_derives(ev_lines, eq, cmp_)
    m_lines = _apply_derives(m_lines, eq, cmp_)
    events_text = "module strata.types.\n\n" + "\n".join(ev_lines) + "\n"
    machines_text = "module strata.types.\n\n" + "\n".join(m_lines) + "\n"
    census_text = build_census(spec, ev_records, beh_records, eq0, cmp0)
    return events_text, machines_text, census_text, ev_records, beh_records


def main(argv=None):
    spec = load_spec()
    events_text, machines_text, census_text, ev_records, beh_records = convert(spec)
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    (OUT_DIR / "strata-events.nl").write_text(events_text, encoding="utf-8")
    (OUT_DIR / "strata-machines.nl").write_text(machines_text, encoding="utf-8")
    (OUT_DIR / "census.txt").write_text(census_text, encoding="utf-8")
    ev_ok = sum(1 for r in ev_records if not r.get("refused"))
    print(f"events: emitted {ev_ok}/{len(ev_records)} payload types")
    print(f"behaviours: {len(beh_records)} accounted; "
          f"step defs (hole) {sum(1 for r in beh_records if r.get('step'))}; "
          f"machine unit types {sum(1 for r in beh_records if r.get('machine_unit'))}")
    print("step hole reasons:")
    for reason, n in collections.Counter(r.get("step_reason") for r in beh_records).most_common():
        print(f"  {n:4d}  {reason}")
    print(f"wrote {OUT_DIR / 'strata-events.nl'}")
    print(f"wrote {OUT_DIR / 'strata-machines.nl'}")
    print(f"wrote {OUT_DIR / 'census.txt'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
