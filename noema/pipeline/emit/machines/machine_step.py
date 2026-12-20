"""The `step` of a generated machine and the texts around it: a port of
specc's `crates/spec-compiler/src/backend/machines.rs` (`Gen::scope`, `view`,
`parse`, `value`, `literal`, `payload`, `arm`, `body` and the `step` of
`assemble`), function by function, over a behavior read from the native
specification:

  * transitions, states, variables: the notes of fragment 05 (`machine_<b>`
    step note, `<B>State` and `<B>Vars` notes);
  * the machine's description and its state names: `24-machines.nl`;
  * events, types and records: `ns.load` (typed sections of `20-spec-sections.nl`
    and the notes of `01-types.nl`).

Every refusal of the Rust renderer is an exception (`Refuse`): the machine is
then not written, as in specc, where its diagnostics stop the run.
"""

import json
import re
from pathlib import Path

from ..records_contracts_routes import native_spec as ns
from ..type_decls import types_emitter as TE
from ..web_e2e import web_ir
from ..web_e2e.web_expr import ParseError, TypeError_, parse as expr_parse, references, ty_text
from ..web_e2e.web_machines import Behavior as TimeBehavior
from ..web_e2e.web_machines import _number_text
from . import spec_expr_rust as rx

CROSS_BEHAVIOUR_READ = "specc.cross-behaviour-read"
EXPRESSION = "specc.machine-expression"
EMIT_LINK = "specc.emit-link"
EMIT_AFTER = "specc.emit-after"
EMIT_UNADDRESSED = "specc.emit-unaddressed"
TIMER_AFTER = "specc.timer-after"
EFFECT_UNSUPPORTED = "specc.effect-unsupported"
RESOURCE_EFFECT = "specc.resource-effect"
TIME_UNIT = "specc.time-unit"
EVENT_UNKNOWN = "specc.event-unknown"
STATE_UNKNOWN = "specc.state-unknown"
VARIABLE_UNKNOWN = "specc.variable-unknown"
LITERAL = "specc.machine-literal"
PAYLOAD_FIELD = "specc.payload-field"


class Refuse(Exception):
    def __init__(self, code, message):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message


# ---------------------------------------------------------------------------
# The specification the renderer reads (`ir::Spec`: events and types)

class StepSpec:
    def __init__(self, spec_dir):
        self.model = ns.load(spec_dir)
        self.spec_dir = Path(spec_dir)
        self.types = {t["id"]: t for t in self.model["types"]}
        self.events = self.model["events"]
        self._events = {}
        for e in self.events:
            self._events.setdefault(e["id"], e)
        self.docs = load_machine_docs(spec_dir)

    def type_decl(self, id_):
        return self.types.get(id_)

    def event(self, id_):
        return self._events.get(id_)

    def resolves(self, name):
        return web_ir.resolves(self, name)


def load_machine_docs(spec_dir):
    """{behavior id: {description, states: {state id: name}}} from `24-machines.nl`."""
    text = (Path(spec_dir) / "24-machines.nl").read_text(encoding="utf-8")
    typed = ns._Typed([text])
    out = {}
    for _d, v in typed.values("SpecMachineDoc"):
        j = typed.to_json(v)
        out[j["behavior"]] = {"description": j.get("description"),
                              "states": {s["id"]: s["name"] for s in j["states"]}}
    return out


# ---------------------------------------------------------------------------
# The behavior (`ir::Behavior`), from the notes of fragment 05

class Behavior(TimeBehavior):
    pass


def _skip_json(text, pos):
    value, end = json.JSONDecoder().raw_decode(text, pos)
    return value, end


def _split_top(text):
    """Split at `; ` outside strings and brackets."""
    parts, cur, depth, i, instr = [], [], 0, 0, False
    while i < len(text):
        ch = text[i]
        if instr:
            cur.append(ch)
            if ch == "\\":
                cur.append(text[i + 1])
                i += 1
            elif ch == '"':
                instr = False
        elif ch == '"':
            instr = True
            cur.append(ch)
        elif ch in "{[(":
            depth += 1
            cur.append(ch)
        elif ch in "}])":
            depth -= 1
            cur.append(ch)
        elif ch == ";" and depth == 0 and text[i:i + 2] == "; ":
            parts.append("".join(cur))
            cur = []
            i += 1
        else:
            cur.append(ch)
        i += 1
    if cur:
        parts.append("".join(cur))
    return parts


_TOKEN = r"[A-Za-z0-9_.-]+"


def _attrs(text, pos):
    """` key=value` pairs from `pos`; values are JSON or a token."""
    out = {}
    while pos < len(text):
        m = re.compile(r" ([a-z]+)=").match(text, pos)
        if not m:
            break
        key = m.group(1)
        pos = m.end()
        if key in ("after", "payload", "source", "demand"):
            if text[pos] in '{["' or text[pos].isdigit() or text[pos] == "-":
                out[key], pos = _skip_json(text, pos)
            else:
                m2 = re.compile(r"\S+").match(text, pos)
                out[key] = m2.group(0)
                pos = m2.end()
        else:
            m2 = re.compile(r"\S+").match(text, pos)
            out[key] = m2.group(0)
            pos = m2.end()
    return out, pos


def _effect(text):
    m = re.match(r"set (" + _TOKEN + r") := ", text)
    if m:
        value, _ = _skip_json(text, m.end())
        return ("set", m.group(1), value)
    m = re.match(r"emit (" + _TOKEN + r")", text)
    if m:
        attrs, _ = _attrs(text, m.end())
        link = [attrs[k] for k in ("via", "size", "fanout") if k in attrs]
        return ("emit", {"event": m.group(1), "to": attrs.get("to"), "target": attrs.get("target"),
                         "after": attrs.get("after"), "payload": attrs.get("payload") or {},
                         "link": link})
    m = re.match(r"timer (" + _TOKEN + r") after=", text)
    if m:
        after, pos = _skip_json(text, m.end())
        m2 = re.compile(r" emit (" + _TOKEN + r")").match(text, pos)
        attrs, _ = _attrs(text, m2.end())
        return ("timer", {"name": m.group(1), "after": after, "event": m2.group(1),
                          "payload": attrs.get("payload") or {}})
    m = re.match(r"cancel (" + _TOKEN + r")$", text)
    if m:
        return ("cancel", m.group(1))
    return ("other", text.split(" ", 1)[0])


def parse_transitions(note):
    out = []
    tail = note.split("transitions:\n", 1)[1] if "transitions:\n" in note else ""
    for line in tail.split("\n"):
        m = re.match(r"\[\d+\] (\S+): (\S+) -(\S+)->(\S+)( \[.*?\])?; effects: (.*)$", line)
        if not m:
            continue
        bracket = (m.group(5) or "").strip()
        guard = None
        if bracket.startswith("[guard: "):
            guard = bracket[len("[guard: "):-1]
        text = m.group(6).strip()
        effects = [] if text in ("", "none") else [_effect(p) for p in _split_top(text)]
        out.append({"id": m.group(1), "from": m.group(2), "to": m.group(4), "on": m.group(3),
                    "guard": guard, "fault_only": bracket == "[faultOnly]", "effects": effects})
    return out


def parse_variables(note):
    out = []
    m = re.search(r"variables: \[(.*)\]\s*$", note or "", re.S)
    if not m:
        return out
    body = m.group(1)
    pos = 0
    entry = re.compile(r"(\S+) \(type (.*?), (?:repr (.*?)|no repr[^,]*?), initial ")
    while True:
        em = entry.match(body, pos)
        if not em:
            break
        initial, end = _skip_json(body, em.end())
        fm = re.compile(r"\) -> field (\S+?)(?:; |$)").match(body, end)
        out.append({"name": em.group(1), "repr": em.group(3), "initial": initial})
        pos = fm.end()
    return out


def build_behavior(b, spec, step_spec, native):
    """`ir::Behavior` of the existing machine record `b` (machines_emitter)."""
    docs = step_spec.docs.get(b["id"], {})
    state_names = docs.get("states", {})
    states = []
    for sid in b["state_ids"]:
        states.append({"id": sid, "name": state_names.get(sid),
                       "terminal": sid in b["terminal_ids"],
                       "ignores": b["ignores"].get(sid, [])})
    from ..web_e2e import web_model
    time_units = web_model._scenario_time_units(native, b["id"])
    beh = Behavior(b["id"], b["name"], docs.get("description"), b["initial_state_id"], states,
                   parse_variables(spec.notes.get(b["prefix"] + "Vars")),
                   parse_transitions(b["def_note"]), time_units)
    return beh


# ---------------------------------------------------------------------------
# Types: `resolve.rs` references over the specification

def builtin_ty(name):
    return name


def raw_ty(t):
    k = t[0]
    if k == "builtin":
        return t[1]
    if k == "declared":
        return ("named", t[1])
    if k == "option":
        return ("option", raw_ty(t[1]))
    if k in ("list", "set"):
        return ("list", raw_ty(t[1]))
    return ("named", web_ir.type_text(t))  # map, shared


def ty_is_copy(ty):
    if isinstance(ty, str):
        return ty not in ("string", "bytes")
    if ty[0] in ("named", "list"):
        return False
    return ty_is_copy(ty[1])


class View:
    def __init__(self, ty, unwrap=0, wraps=()):
        self.ty = ty
        self.unwrap = unwrap
        self.wraps = list(wraps)

    def read(self, base):
        return base + ".0" * self.unwrap

    def wrap(self, value):
        t = value
        for w in reversed(self.wraps):
            t = f"{w}({t})"
        return t


def rust_declared(id_):
    return "types::" + TE.ident_str(TE.pascal(id_))


def view(spec, t):
    k = t[0]
    if k == "builtin":
        if t[1] == "timestamp":
            return View("i64", 1, ["prelude::Timestamp"])
        if t[1] == "duration":
            return View("u64", 1, ["prelude::DurationMs"])
        return View(builtin_ty(t[1]))
    if k == "declared":
        decl = spec.type_decl(t[1])
        repr_ = None
        if decl is not None and decl.get("kind") in ("id", "scalar"):
            r = decl.get("repr")
            if r in web_ir.BUILTINS:
                repr_ = r
        if repr_ is not None:
            inner = view(spec, ("builtin", repr_))
            return View(inner.ty, inner.unwrap + 1, [rust_declared(t[1])] + inner.wraps)
        return View(("named", t[1]))
    return View(raw_ty(t))


class Slot:
    def __init__(self, name, field, type_name, optional, view_):
        self.name = name
        self.field = field
        self.type_name = type_name
        self.optional = optional
        self.view = view_


class MachineScope:
    def __init__(self, gen, vars_, base, payload, transition, used_payload):
        self.gen = gen
        self.vars = vars_
        self.base = base
        self.payload = payload
        self.transition = transition
        self.used_payload = used_payload

    def resolve(self, path):
        if path == ["time"]:
            self.gen.used_time = True
            return ("i64", "now.0")
        if len(path) == 1:
            slot = next((s for s in self.vars if s.name == path[0]), None)
            if slot is None:
                return None
            return (slot.view.ty, slot.view.read(f"{self.base}.{slot.field}"))
        if len(path) == 2 and path[0] == "event":
            slot = next((s for s in self.payload if s.name == path[1]), None)
            if slot is None:
                return None
            self.used_payload[0] = True
            if slot.optional:
                ty = ("option", raw_ty(web_ir.parse_type(slot.type_name)))
                return (ty, f"payload.{slot.field}")
            return (slot.view.ty, slot.view.read(f"payload.{slot.field}"))
        return None

    def overflow_error(self):
        self.gen.used_overflow = True
        return f"overflow({rx.string_literal(self.transition)})"


class NoScope:
    def resolve(self, path):
        return None

    def overflow_error(self):
        return "unreachable"


def unit_text(b):
    u = b.time_unit()
    if u is not None:
        return f"scenario time unit {u}"
    return "its scenarios disagree on the time unit: " + ", ".join(b.time_units)


class EventInfo:
    def __init__(self, event, variant, payload_struct, fields):
        self.event = event
        self.variant = variant
        self.payload_struct = payload_struct
        self.fields = fields


class Gen:
    """The step rendering of one machine (`Gen`)."""

    def __init__(self, spec, b):
        self.spec = spec
        self.b = b
        self.used_time = False
        self.used_overflow = False
        self.has_emits = False
        self.has_timers = False
        self.received = []
        self.emitted = []
        self.vars = []
        self.states = [TE.ident_str(TE.pascal(s["id"])) for s in b.states]

    def refuse(self, code, message):
        raise Refuse(code, message)

    # -- variables, events ----------------------------------------------------
    def collect(self):
        b = self.b
        for v in b.variables:
            if v["repr"] is None:
                self.refuse("ready.repr-missing", f'Variable "{v["name"]}" of machine "{b.id}" has no repr.')
            if not self.spec.resolves(v["repr"]):
                self.refuse("ready.repr-unresolved",
                            f'Variable "{v["name"]}" of machine "{b.id}" has '
                            + web_ir.unresolved_text(v["repr"]) + ".")
            t = web_ir.parse_type(v["repr"])
            self.vars.append(Slot(v["name"], TE.ident_str(TE.snake(v["name"])), v["repr"], False,
                                  view(self.spec, t)))
        received_ids, emitted_ids = set(), set()
        for t in b.transitions:
            if t["fault_only"]:
                self.refuse("ready.fault-only", f'Transition "{t["id"]}" of machine "{b.id}" is faultOnly.')
            received_ids.add(t["on"])
            for e in t["effects"]:
                if e[0] == "emit":
                    emitted_ids.add(e[1]["event"])
                elif e[0] == "timer":
                    received_ids.add(e[1]["event"])
        for s in b.states:
            received_ids.update(s["ignores"])
        for id_ in sorted(received_ids) + sorted(emitted_ids):
            if self.spec.event(id_) is None:
                self.refuse(EVENT_UNKNOWN, f'Machine "{b.id}" names event "{id_}", which is not declared.')
        for e in self.spec.events:
            receives = e["id"] in received_ids
            emits = e["id"] in emitted_ids
            if not receives and not emits:
                continue
            info = self.event_info(e)
            if receives:
                self.received.append(info)
            if emits:
                self.emitted.append(info)

    def event_info(self, e):
        b = self.b
        variant = TE.pascal(e["id"])
        fields = []
        for f in e.get("payload") or []:
            tn = f.get("type")
            if tn is None or not self.spec.resolves(tn):
                self.refuse("ready.payload-type-unresolved",
                            f'Payload field "{f["name"]}" of event "{e["id"]}", which machine "{b.id}" uses, has '
                            + web_ir.unresolved_text(tn) + ".")
            fields.append(Slot(f["name"], TE.ident_str(TE.snake(f["name"])), tn,
                               bool(f.get("optional")), view(self.spec, web_ir.parse_type(tn))))
        return EventInfo(e, TE.ident_str(variant), TE.ident_str(variant + "Payload"), fields)

    # -- expressions ------------------------------------------------------------
    def scope(self, payload, transition, base, used_payload):
        return MachineScope(self, self.vars, base, payload, transition, used_payload)

    def parse(self, src, what):
        b = self.b
        try:
            parsed = expr_parse(src)
        except ParseError as e:
            self.refuse(EXPRESSION, f"{what} of machine \"{b.id}\" (`{src}`) does not parse: {e.message}.")
        refs = []
        references(parsed, refs)
        for r in refs:
            if len(r) >= 2 and r[0] != "event":
                self.refuse(CROSS_BEHAVIOUR_READ,
                            f'{what} of machine "{b.id}" reads `{".".join(r)}` in `{src}`: another '
                            "behavior's variable, an aggregate or a resource, which one machine's step cannot read.")
        return parsed

    def value(self, src, target, scope, what):
        parsed = self.parse(src, what)
        try:
            tokens = rx.to_rust_as(parsed, scope, target.ty)
        except TypeError_ as e:
            self.refuse(EXPRESSION, f'{what} of machine "{self.b.id}" (`{src}`) cannot be generated: {e.message}.')
        if parsed.kind[0] == "ref" and not ty_is_copy(target.ty):
            tokens = f"{tokens}.clone()"
        return target.wrap(tokens)

    def literal(self, value, t):
        """A literal JSON value as a value of type `t`; a `ValueError` is the
        `Err(reason)` of the Rust function."""
        spec = self.spec
        k = t[0]
        if k == "option":
            if value is None:
                return "None"
            return f"Some({self.literal(value, t[1])})"
        if k == "set" and isinstance(value, list):
            items = [self.literal(i, t[1]) for i in value]
            return "[%s].into_iter().collect::<std::collections::BTreeSet<_>>()" % ", ".join(items)
        if k == "list" and isinstance(value, list):
            if not value:
                return "Vec::new()"
            return "vec![%s]" % ", ".join(self.literal(i, t[1]) for i in value)
        if k == "builtin" and t[1] == "bool" and isinstance(value, bool):
            return "true" if value else "false"
        if k == "builtin" and t[1] == "string" and isinstance(value, str):
            return f"String::from({rx.string_literal(value)})"
        if k == "builtin" and isinstance(value, (int, float)) and not isinstance(value, bool):
            v = view(spec, t)
            text = _number_text(value)
            try:
                parsed = expr_parse(text)
                tokens = rx.to_rust_as(parsed, NoScope(), v.ty)
            except (ParseError, TypeError_) as e:
                raise ValueError(e.message)
            return v.wrap(tokens)
        if k == "declared":
            decl = spec.type_decl(t[1])
            if decl is None:
                raise ValueError(f'"{t[1]}" is not declared')
            name = rust_declared(t[1])
            kind = decl.get("kind")
            if kind in ("id", "scalar"):
                repr_ = decl.get("repr")
                if repr_ not in web_ir.BUILTINS:
                    raise ValueError(f'"{t[1]}" has no built-in repr')
                if isinstance(value, str):
                    self.check_constraints(decl, t[1], value)
                inner = self.literal(value, ("builtin", repr_))
                return f"{name}({inner})"
            if kind == "enum" and isinstance(value, str) and value in decl.get("values", []):
                return f"{name}::{TE.ident_str(TE.pascal(value))}"
            raise ValueError(f'{json.dumps(value)} is not a literal of type "{t[1]}"')
        raise ValueError(f"{json.dumps(value)} is not a literal of this type")

    def check_constraints(self, decl, id_, text):
        c = decl.get("constraints") or {}
        length = len(text)
        pattern = c.get("pattern")
        if pattern:
            try:
                ok = re.search("^(?:" + pattern + ")$", text) is not None
            except re.error:
                ok = True
            if not ok:
                raise ValueError(f'{json.dumps(text)} does not match the pattern "{pattern}" of type "{id_}", '
                                 "which the generated type would refuse to decode")
        if c.get("maxLength") is not None and length > c["maxLength"]:
            raise ValueError(f'{json.dumps(text)} is longer than the maxLength of type "{id_}"')
        if c.get("minLength") is not None and length < c["minLength"]:
            raise ValueError(f'{json.dumps(text)} is shorter than the minLength of type "{id_}"')

    def payload(self, info_fields, payload_struct, entries, scope, what):
        b = self.b
        for k in entries:
            if not any(f.name == k for f in info_fields):
                self.refuse(PAYLOAD_FIELD, f'{what} of machine "{b.id}" gives payload field "{k}", which its '
                                           "event does not declare (or whose type does not resolve).")
        fields = []
        for f in info_fields:
            fwhat = f'{what}, payload field "{f.name}",'
            t = web_ir.parse_type(f.type_name)
            omittable = f.optional or t[0] == "option"
            if f.name not in entries:
                if not omittable:
                    self.refuse(PAYLOAD_FIELD, f'{what} of machine "{b.id}" gives no value for payload field '
                                               f'"{f.name}", which is required.')
                value = "None"
            else:
                entry = entries[f.name]
                if entry is None and f.optional:
                    value = "None"
                elif isinstance(entry, str):
                    v = self.value(entry, f.view, scope, fwhat)
                    value = f"Some({v})" if f.optional else v
                else:
                    try:
                        v = self.literal(entry, t)
                    except ValueError as e:
                        self.refuse(LITERAL, f'{fwhat} of machine "{b.id}" cannot be written: {e}.')
                    value = f"Some({v})" if f.optional else v
            fields.append(f"{f.field}: {value}")
        return "%s { %s }" % (payload_struct, ", ".join(fields))

    # -- transitions ------------------------------------------------------------
    def arm(self, state, on, group):
        info = next((e for e in self.received if e.event["id"] == on), None)
        if info is None:
            return None
        variant, payload_fields = info.variant, info.fields
        used_payload = [False]
        branches = []
        unconditional = False
        for t in group:
            guard = None
            if t["guard"] is not None:
                what = f'The guard of transition "{t["id"]}"'
                scope = self.scope(payload_fields, t["id"], "vars", used_payload)
                parsed = self.parse(t["guard"], what)
                try:
                    guard = rx.to_rust_as(parsed, scope, "bool")
                except TypeError_ as e:
                    self.refuse(EXPRESSION, f'{what} of machine "{self.b.id}" (`{t["guard"]}`) cannot be '
                                            f"generated: {e.message}.")
            body = self.body(t, payload_fields, used_payload)
            last = guard is None
            branches.append((guard, body))
            if last:
                unconditional = True
                break
        ignore = "Ok(Outcome::ignore(*state, vars.clone()))"
        if unconditional:
            chain = branches.pop()[1]
        else:
            chain = ignore
        while branches:
            guard, body = branches.pop()
            if guard is None:
                guard = "true"
            chain = "if %s { %s } else { %s }" % (guard, body, chain)
        payload = "payload" if used_payload[0] else "_"
        return "(State::%s, Event::%s(%s)) => { %s }" % (state, variant, payload, chain)

    def body(self, t, payload_fields, used_payload):
        b = self.b
        idx = next((i for i, s in enumerate(b.states) if s["id"] == t["to"]), None)
        if idx is None:
            self.refuse(STATE_UNKNOWN, f'The target state "{t["to"]}" of transition "{t["id"]}" is not a '
                                       f'state of machine "{b.id}".')
        target = self.states[idx]
        sets = sum(1 for e in t["effects"] if e[0] == "set")
        base = "next" if sets > 0 else "vars"
        statements, chain = [], []
        for i, e in enumerate(t["effects"]):
            what = f'Effect {i + 1} of transition "{t["id"]}"'
            scope = self.scope(payload_fields, t["id"], base, used_payload)
            kind = e[0]
            if kind == "set":
                variable, to = e[1], e[2]
                slot = next((v for v in self.vars if v.name == variable), None)
                if slot is None:
                    self.refuse(VARIABLE_UNKNOWN, f'{what} of machine "{b.id}" sets "{variable}", which is not '
                                                  "one of its variables.")
                if isinstance(to, str):
                    value = self.value(to, slot.view, scope, what)
                else:
                    try:
                        value = self.literal(to, web_ir.parse_type(slot.type_name))
                    except ValueError as err:
                        self.refuse(LITERAL, f'{what} of machine "{b.id}" sets "{variable}" to a value that '
                                             f"cannot be written: {err}.")
                statements.append(f"next.{slot.field} = {value};")
            elif kind == "emit":
                d = e[1]
                event = d["event"]
                if d["link"]:
                    self.refuse(EMIT_LINK, f'{what} of machine "{b.id}" emits "{event}" over a link.')
                after = d["after"]
                delay = 0 if after is None else b.delay_ms(after)
                if delay is None:
                    self.refuse(EMIT_AFTER, f'{what} of machine "{b.id}" emits "{event}" after a delay that is '
                                            f"not a whole number of milliseconds in its time unit ({unit_text(b)}).")
                receiver = d["to"]
                if receiver is None:
                    self.refuse(EMIT_UNADDRESSED, f'{what} of machine "{b.id}" emits "{event}", which is not '
                                                  "addressed by its \"to\".")
                info = next((x for x in self.emitted if x.event["id"] == event), None)
                if info is None:
                    self.refuse(EVENT_UNKNOWN, f'Machine "{b.id}" emits "{event}", which is not declared.')
                delivery = ("Delivery::AtLeastOnce" if info.event.get("delivery") == "at-least-once"
                            else "Delivery::AtMostOnce")
                p = self.payload(info.fields, info.payload_struct, d["payload"], scope, what)
                self.has_emits = True
                value = f"Emitted::{info.variant}({p})"
                if sets > 0:
                    local = f"emitted_{i + 1}"
                    statements.append(f"let {local} = {value};")
                    value = local
                recv = rx.string_literal(receiver)
                if delay > 0:
                    self.has_timers = True
                    chain.append(f".emit_after({recv}, {delivery}, {value}, Duration::from_millis({delay}))")
                else:
                    chain.append(f".emit({recv}, {delivery}, {value})")
            elif kind == "timer":
                d = e[1]
                millis = b.delay_ms(d["after"]) if d["after"] is not None else None
                if millis is None:
                    self.refuse(TIMER_AFTER, f'{what} of machine "{b.id}" sets timer "{d["name"]}" with an '
                                             f'"after" that is not a whole number of milliseconds in its time '
                                             f"unit ({unit_text(b)}).")
                info = next((x for x in self.received if x.event["id"] == d["event"]), None)
                if info is None:
                    self.refuse(EVENT_UNKNOWN, f'Machine "{b.id}" fires "{d["event"]}", which is not declared.')
                p = self.payload(info.fields, info.payload_struct, d["payload"], scope, what)
                self.has_timers = True
                value = f"Event::{info.variant}({p})"
                if sets > 0:
                    local = f"timer_{i + 1}"
                    statements.append(f"let {local} = {value};")
                    value = local
                chain.append(f".set_timer({rx.string_literal(d['name'])}, Duration::from_millis({millis}), {value})")
            elif kind == "cancel":
                chain.append(f".cancel_timer({rx.string_literal(e[1])})")
            else:
                code = RESOURCE_EFFECT if e[1] in ("use", "acquire", "release") else EFFECT_UNSUPPORTED
                self.refuse(code, f'{what} of machine "{b.id}" is a "{e[1]}" effect, which the runtime cannot express.')
        outcome = f"Outcome::to(State::{target}, next)" if sets > 0 else f"Outcome::to(State::{target}, vars.clone())"
        stm = " ".join(statements)
        ok = f"Ok({outcome} {' '.join(chain)})"
        if sets > 0:
            return f"let mut next = vars.clone(); {stm} {ok}"
        return f"{stm} {ok}"

    # -- the step ---------------------------------------------------------------
    def step_match(self):
        """The `match (state, event)` of `step`, as source text."""
        b = self.b
        self.collect()
        arms, covered = [], 0
        state_idx = {s["id"]: i for i, s in enumerate(b.states)}
        for t in b.transitions:
            for st, what in ((t["from"], "source"), (t["to"], "target")):
                if st not in state_idx:
                    self.refuse(STATE_UNKNOWN, f'The {what} state "{st}" of transition "{t["id"]}" is not a '
                                               f'state of machine "{b.id}".')
        for si, s in enumerate(b.states):
            seen = []
            for t in b.transitions:
                if t["from"] == s["id"] and not t["fault_only"] and t["on"] not in seen:
                    seen.append(t["on"])
            for on in seen:
                group = [t for t in b.transitions if t["from"] == s["id"] and t["on"] == on
                         and not t["fault_only"]]
                arm = self.arm(self.states[si], on, group)
                if arm is not None:
                    arms.append(arm)
                    covered += 1
        if self.used_time and b.time_unit() != "ms":
            self.refuse(TIME_UNIT, f'Machine "{b.id}" reads time, but {unit_text(b)}; generated code\'s time '
                                   'counts milliseconds, so its scenarios must use "timeUnit": "ms".')
        total_pairs = len(b.states) * len(self.received)
        fallback = "_ => Ok(Outcome::ignore(*state, vars.clone()))," if covered < total_pairs else ""
        return "match (state, event) { %s %s }" % (" ".join(arms), fallback)
