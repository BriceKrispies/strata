"""Client machines to JavaScript modules for the browser's frontend kernel:
a port of specc's `crates/spec-compiler/src/web.rs` (`generate`'s machine
loop and `Gen`), function by function. The text of `machine-runtime.js`
is `web.RUNTIME` and is written by `web.emit_machine_runtime`.

A machine (`Behavior`) is a plain object:
  id, name, description, initial, states [{id, terminal, ignores}],
  variables [{name, repr, initial}], time_units,
  transitions [{id, from, to, on, guard, fault_only, effects}],
with effects ('set', variable, to) | ('emit', {event, to, target, after,
payload, link}) | ('timer', {name, after, event, payload}) |
('cancel', name) | ('other', kind).
"""

import json

from . import codetext
from . import web_expr as expr
from .web_expr import JsBinding, JsScope
from .web_ir import (
    BUILTINS, Field, expr_ty, integer_range, is_ident, js_check, js_type, key, member,
    object_type, object_type_value, parse_type, raw_ty, ref_resolves, resolves, sq,
    struct_members, type_text, typedef, unresolved_text, wire_name,
)

NAME = "specc.web-name"
CROSS_BEHAVIOUR_READ = "specc.cross-behaviour-read"
EXPRESSION = "specc.machine-expression"
RESOURCE_EFFECT = "specc.resource-effect"
EMIT_LINK = "specc.emit-link"
EMIT_AFTER = "specc.emit-after"
EMIT_UNADDRESSED = "specc.emit-unaddressed"
TIMER_AFTER = "specc.timer-after"
EFFECT_UNSUPPORTED = "specc.effect-unsupported"
EVENT_UNKNOWN = "specc.event-unknown"
STATE_UNKNOWN = "specc.state-unknown"
VARIABLE_UNKNOWN = "specc.variable-unknown"
LITERAL = "specc.machine-literal"
PAYLOAD_FIELD = "specc.payload-field"
NO_EVENTS = "specc.machine-no-events"

_UNIT_NS = {"ns": 1, "us": 1_000, "ms": 1_000_000, "s": 1_000_000_000,
            "min": 60_000_000_000, "h": 3_600_000_000_000}


class Behavior:
    """`ir::Behavior`, with its time unit and `delay_ms`."""

    def __init__(self, id_, name, description, initial, states, variables, transitions, time_units):
        self.id = id_
        self.name = name
        self.description = description
        self.initial = initial
        self.states = states
        self.variables = variables
        self.transitions = transitions
        self.time_units = time_units

    def time_unit(self):
        """The unit, or None when the scenarios disagree."""
        if not self.time_units:
            return "ms"
        if len(self.time_units) == 1:
            return self.time_units[0]
        return None

    def delay_ms(self, after):
        """A fixed delay in whole milliseconds, or None."""
        if isinstance(after, bool):
            return None
        if isinstance(after, int):
            unit = self.time_unit()
            if unit is None or after < 0 or unit not in _UNIT_NS:
                return None
            ns = after * _UNIT_NS[unit]
        elif isinstance(after, str):
            s = after.strip()
            split = next((i for i, c in enumerate(s) if not (c.isascii() and (c.isdigit() or c == "."))), None)
            if split is None:
                return None
            num, unit = s[:split], s[split:].strip()
            int_, _, frac = num.partition(".")
            if (not int_ or not (int_.isascii() and int_.isdigit())
                    or not (frac == "" or (frac.isascii() and frac.isdigit()))):
                return None
            digits = int(int_ + frac)
            scale = 10 ** len(frac)
            if unit not in _UNIT_NS:
                return None
            total = digits * _UNIT_NS[unit]
            if total % scale != 0:
                return None
            ns = total // scale
        else:
            return None
        if ns % 1_000_000 != 0:
            return None
        ms = ns // 1_000_000
        return ms if ms < (1 << 53) else None


def _json_text(v):
    """serde_json's `Value` Display (compact)."""
    return json.dumps(v, separators=(",", ":"), ensure_ascii=False)


def _number_text(n):
    """serde_json::Number's Display."""
    if isinstance(n, float):
        from .web_expr import _rust_f64
        t = _rust_f64(n)
        return t if ("." in t or "e" in t or t in ("inf", "-inf", "NaN")) else t + ".0"
    return str(n)


class Slot:
    """A named value an expression can read: a variable or a payload field."""

    def __init__(self, name, wire, type_name, optional, ty):
        self.name = name
        self.wire = wire
        self.type_name = type_name
        self.optional = optional
        self.ty = ty

    def omittable(self):
        return self.optional or self.type_name.lstrip().startswith("option<")


class MachineScope(JsScope):
    def __init__(self, vars_, payload, base, transition, used_overflow):
        self.vars = vars_
        self.payload = payload
        self.base = base
        self.transition = transition
        self.used_overflow = used_overflow

    def resolve_js(self, path):
        if path == ["time"]:
            return JsBinding("i64", "now")
        if len(path) == 1:
            name = path[0]
            slot = next((s for s in self.vars if s.name == name), None)
            if slot is None:
                return None
            return JsBinding(slot.ty, f"{self.base}{member(name)}")
        if len(path) == 2 and path[0] == "event":
            name = path[1]
            slot = next((s for s in self.payload if s.name == name), None)
            if slot is None:
                return None
            read = f"event.payload{member(slot.wire)}"
            if slot.optional or expr.is_option(slot.ty):
                if slot.optional:
                    ty = ("option", raw_ty(parse_type(slot.type_name)))
                else:
                    ty = slot.ty
                return JsBinding(ty, f"({read} ?? null)")
            return JsBinding(
                slot.ty,
                f"({read} ?? (() => {{ throw new StepError('absent', {sq(f'event field {name} is absent')}); }})())")
        return None

    def overflow_error_js(self):
        self.used_overflow[0] = True
        return f"overflow({sq(self.transition)})"


class EventInfo:
    def __init__(self, event, fields):
        self.event = event
        self.fields = fields

    def payload_type(self, spec, cases):
        items = [f"{key(f.wire)}{'?' if f.omittable() else ''}: "
                 f"{js_type(spec, cases, parse_type(f.type_name), False, 0)}" for f in self.fields]
        return object_type(items)


class _Literal(Exception):
    pass


def _is_int(v):
    return isinstance(v, int) and not isinstance(v, bool)


class Gen:
    def __init__(self, spec, b, pascal):
        self.spec = spec
        self.b = b
        self.pascal = pascal
        self.out = []
        self.vars = []
        self.received = []
        self.emitted = []
        self.used_overflow = [False]
        self.has_cancel = False
        self.timer_events = set()
        self.cases = spec.type_cases()

    def refuse(self, code, message):
        self.out.append((code, self.b.id, message))

    def ty_name(self, suffix):
        return f"{self.pascal}{suffix}"

    def machine(self):
        b = self.b
        spec = self.spec
        errors_before = len(self.out)
        if not b.states:
            self.refuse(STATE_UNKNOWN, f'Machine "{b.id}" has no states.')
            return None

        def state_known(id_):
            return any(s["id"] == id_ for s in b.states)

        initial = None
        if b.initial is not None:
            if state_known(b.initial):
                initial = b.initial
            else:
                self.refuse(STATE_UNKNOWN,
                            f'The initial state "{b.initial}" of machine "{b.id}" is not one of its states.')
        else:
            self.refuse(STATE_UNKNOWN, f'Machine "{b.id}" names no initial state.')

        # Variables.
        for v in b.variables:
            repr_ = v["repr"]
            if repr_ is None:
                self.refuse("ready.repr-missing", f'Variable "{v["name"]}" of machine "{b.id}" has no repr.')
                continue
            if not resolves(spec, repr_):
                self.refuse("ready.repr-unresolved",
                            f'Variable "{v["name"]}" of machine "{b.id}" has {unresolved_text(repr_)}.')
                continue
            if any(s.name == v["name"] for s in self.vars):
                self.refuse(NAME, f'Machine "{b.id}" declares variable "{v["name"]}" twice.')
                continue
            self.vars.append(Slot(v["name"], v["name"], repr_, False, expr_ty(spec, parse_type(repr_))))

        # Events: what the machine receives and emits, in the order of the events section.
        received_ids = set()
        emitted_ids = set()
        for t in b.transitions:
            if t["fault_only"]:
                self.refuse("ready.fault-only",
                            f'Transition "{t["id"]}" of machine "{b.id}" is faultOnly; production code has no faults to enable it.')
            received_ids.add(t["on"])
            for e in t["effects"]:
                if e[0] == "emit":
                    emitted_ids.add(e[1]["event"])
                elif e[0] == "timer":
                    received_ids.add(e[1]["event"])
        for s in b.states:
            for e in s["ignores"]:
                received_ids.add(e)
        for id_ in sorted(received_ids) + sorted(emitted_ids):
            if spec.event(id_) is None:
                self.refuse(EVENT_UNKNOWN, f'Machine "{b.id}" names event "{id_}", which is not declared.')
        for e in spec.events:
            receives = e.id in received_ids
            emits = e.id in emitted_ids
            if not receives and not emits:
                continue
            info = self.event_info(e)
            if info is None:
                continue
            if emits and e.delivery not in ("at-most-once", "at-least-once"):
                self.refuse("ready.delivery-missing",
                            f'Event "{e.id}", which machine "{b.id}" emits, declares no delivery (at-most-once or at-least-once).')
            if receives:
                self.received.append(info)
            if emits:
                self.emitted.append(info)
        if not self.received and len(self.out) == errors_before:
            self.refuse(NO_EVENTS, f'Machine "{b.id}" receives no event, so it can never step.')
        for t in b.transitions:
            for state, what in ((t["from"], "source"), (t["to"], "target")):
                if not state_known(state):
                    self.refuse(STATE_UNKNOWN,
                                f'The {what} state "{state}" of transition "{t["id"]}" is not a state of machine "{b.id}".')

        # The initial variables.
        initial_vars = []
        for v in b.variables:
            slot = next((s for s in self.vars if s.name == v["name"]), None)
            if slot is None:
                continue
            t = parse_type(slot.type_name)
            try:
                if v["initial"] is not None:
                    value = self.literal(v["initial"], t)
                elif t[0] == "option":
                    value = "null"
                else:
                    raise _Literal("no initial value is given")
                initial_vars.append(f"{key(v['name'])}: {value}")
            except _Literal as reason:
                self.refuse(LITERAL,
                            f'The initial value of variable "{v["name"]}" of machine "{b.id}" cannot be written: {reason}.')

        # The step: a switch on the state, then on the event.
        state_cases = []
        empty_states = []
        for s in b.states:
            ons = []
            if not s["terminal"]:
                for t in b.transitions:
                    if t["from"] == s["id"] and not t["fault_only"] and t["on"] not in ons:
                        ons.append(t["on"])
            if not ons:
                empty_states.append(s["id"])
                continue
            lines = [f"    case {sq(s['id'])}:", "      switch (event.event) {"]
            for on in ons:
                group = [t for t in b.transitions
                         if t["from"] == s["id"] and t["on"] == on and not t["fault_only"]]
                code = self.group(on, group)
                if code is None:
                    continue
                lines.append(f"        case {sq(on)}: {{")
                lines.extend(f"          {l}" for l in code)
                lines.append("        }")
            lines.append("        default:")
            lines.append("          break;")
            lines.append("      }")
            lines.append("      break;")
            state_cases.append("\n".join(lines))
        if empty_states:
            lines = [f"    case {sq(s)}:" for s in empty_states]
            lines.append("      break;")
            state_cases.append("\n".join(lines))

        if len(self.out) > errors_before:
            return None
        if initial is None:
            return None
        return self.assemble(initial, initial_vars, state_cases)

    def event_info(self, e):
        b = self.b
        fields = []
        for f in e.payload:
            type_name = f.type_name if (f.type_name is not None and resolves(self.spec, f.type_name)) else None
            if type_name is None:
                self.refuse("ready.payload-type-unresolved",
                            f'Payload field "{f.name}" of event "{e.id}", which machine "{b.id}" uses, has {unresolved_text(f.type_name)}.')
                continue
            if any(s.name == f.name for s in fields):
                self.refuse(NAME, f'Event "{e.id}" declares payload field "{f.name}" twice.')
                continue
            fields.append(Slot(f.name, wire_name(self.spec.event_case(e), f.name), type_name, f.optional,
                               expr_ty(self.spec, parse_type(type_name))))
        return EventInfo(e, fields)

    def scope(self, payload, transition, base):
        return MachineScope(self.vars, payload, base, transition, self.used_overflow)

    def parse(self, src, what):
        b = self.b
        try:
            parsed = expr.parse(src)
        except expr.ParseError as e:
            self.refuse(EXPRESSION, f'{what} of machine "{b.id}" (`{src}`) does not parse: {e.message}.')
            return None
        refs = []
        expr.references(parsed, refs)
        ok = True
        for r in refs:
            if len(r) >= 2 and r[0] != "event":
                self.refuse(CROSS_BEHAVIOUR_READ,
                            f'{what} of machine "{b.id}" reads `{".".join(r)}` in `{src}`: another behavior\'s variable, an aggregate or a resource, which one machine\'s step cannot read.')
                ok = False
        return parsed if ok else None

    def value(self, src, expected, scope, what):
        parsed = self.parse(src, what)
        if parsed is None:
            return None
        try:
            return expr.to_js_as(parsed, scope, expected)
        except expr.TypeError_ as e:
            self.refuse(EXPRESSION, f'{what} of machine "{self.b.id}" (`{src}`) cannot be generated: {e.message}.')
            return None

    def delay(self, src, scope, what, timer):
        parsed = self.parse(src, what)
        if parsed is None:
            return None
        for ty in ("u64", "u32", "u16", "u8"):
            try:
                return expr.to_js_as(parsed, scope, ty)
            except expr.TypeError_:
                pass
        self.refuse(TIMER_AFTER,
                    f'{what} of machine "{self.b.id}" sets timer "{timer}" with a delay `{src}` that is not an unsigned integer number of milliseconds.')
        return None

    def literal(self, value, t):
        spec = self.spec
        k = t[0]
        if k == "option":
            if value is None:
                return "null"
            return self.literal(value, t[1])
        if k in ("list", "set") and isinstance(value, list):
            return "[" + ", ".join(self.literal(i, t[1]) for i in value) + "]"
        if k == "builtin":
            b = t[1]
            if b == "bool" and isinstance(value, bool):
                return "true" if value else "false"
            if b in ("string", "uuid") and isinstance(value, str):
                return sq(value)
            if b == "f64" and isinstance(value, (int, float)) and not isinstance(value, bool):
                return _number_text(value)
            if isinstance(value, (int, float)) and not isinstance(value, bool):
                r = integer_range(b)
                if r is None:
                    raise _Literal(f"{_number_text(value)} is not a literal of this type")
                if not _is_int(value):
                    raise _Literal(f"{_number_text(value)} is not an integer")
                safe = (1 << 53) - 1
                low, high = max(r[0], -safe), min(r[1], safe)
                if value < low or value > high:
                    raise _Literal(f"{value} does not fit the type (JavaScript holds integers exactly up to 2^53 - 1)")
                return str(value)
        if k == "declared":
            id_ = t[1]
            decl = spec.type_decl(id_)
            if decl is None:
                raise _Literal(f'"{id_}" is not declared')
            kind = decl["kind"]
            if kind in ("id", "scalar"):
                r = decl.get("repr")
                if r not in BUILTINS:
                    raise _Literal(f'"{id_}" has no built-in repr')
                return self.literal(value, ("builtin", r))
            if kind == "enum" and isinstance(value, str) and value in decl.get("values", []):
                return sq(value)
            if kind == "struct" and isinstance(value, dict):
                fields = decl.get("fields", [])
                for k2 in value:
                    if not any(f["name"] == k2 for f in fields):
                        raise _Literal(f'"{k2}" is not a field of "{id_}"')
                case = self.cases.get(id_, "kebab-case")
                items = []
                for f in fields:
                    if f["name"] in value:
                        items.append(f"{key(wire_name(case, f['name']))}: "
                                     f"{self.literal(value[f['name']], parse_type(f['type']))}")
                    elif f.get("optional"):
                        pass
                    else:
                        raise _Literal(f'field "{f["name"]}" is missing')
                return "{}" if not items else "{ " + ", ".join(items) + " }"
            raise _Literal(f'{_json_text(value)} is not a literal of type "{id_}"')
        raise _Literal(f"{_json_text(value)} is not a literal of this type")

    def payload(self, info, entries, scope, what):
        b = self.b
        ok = True
        for k, _ in entries:
            if not any(f.name == k for f in info.fields):
                self.refuse(PAYLOAD_FIELD,
                            f'{what} of machine "{b.id}" gives payload field "{k}", which its event does not declare (or whose type does not resolve).')
                ok = False
        items = []
        for f in info.fields:
            found = next(((True, v) for k, v in entries if k == f.name), None)
            fwhat = f'{what}, payload field "{f.name}",'
            value = None
            if found is None:
                if f.optional:
                    continue
                if f.omittable():
                    value = "null"
                else:
                    self.refuse(PAYLOAD_FIELD,
                                f'{what} of machine "{b.id}" gives no value for payload field "{f.name}", which is required.')
                    value = None
            else:
                v = found[1]
                if v is None and f.optional:
                    continue
                if isinstance(v, str):
                    value = self.value(v, f.ty, scope, fwhat)
                else:
                    try:
                        value = self.literal(v, parse_type(f.type_name))
                    except _Literal as reason:
                        self.refuse(LITERAL, f'{fwhat} of machine "{b.id}" cannot be written: {reason}.')
                        value = None
            if value is not None:
                items.append(f"{key(f.wire)}: {value}")
            else:
                ok = False
        return object_type_value(items) if ok else None

    def group(self, on, group):
        info = next((e for e in self.received if e.event.id == on), None)
        if info is None:
            return None
        lines = []
        unconditional = False
        for t in group:
            guard = None
            if t["guard"] is not None:
                g = t["guard"]
                what = f'The guard of transition "{t["id"]}"'
                parsed = self.parse(g, what)
                scope = self.scope(info.fields, t["id"], "vars")
                js = None
                if parsed is not None:
                    try:
                        js = expr.to_js_as(parsed, scope, "bool")
                    except expr.TypeError_ as e:
                        self.out.append((EXPRESSION, self.b.id,
                                         f'{what} of machine "{self.b.id}" (`{g}`) cannot be generated: {e.message}.'))
                if js is None:
                    return None
                guard = js
            body = self.body(t, info.fields)
            if body is None:
                return None
            if guard is not None:
                lines.append(f"if ({guard}) {{")
                lines.extend(f"  {l}" for l in body)
                lines.append("}")
            else:
                lines.extend(body)
                unconditional = True
                break
        if not unconditional:
            lines.append("break;")
        return lines

    def body(self, t, payload_fields):
        b = self.b
        lines = [
            f"// {codetext.js_comment_text(t['id'])}",
            "const next = { ...vars };",
            f"/** @type {{{self.ty_name('Emit')}[]}} */",
            "const emits = [];",
            f"/** @type {{{self.ty_name('Timer')}[]}} */",
            "const timers = [];",
        ]
        ok = True
        for i, e in enumerate(t["effects"]):
            what = f'Effect {i + 1} of transition "{t["id"]}"'
            kind = e[0]
            if kind == "set":
                variable, to = e[1], e[2]
                slot = next((v for v in self.vars if v.name == variable), None)
                if slot is None:
                    self.refuse(VARIABLE_UNKNOWN,
                                f'{what} of machine "{b.id}" sets "{variable}", which is not one of its variables.')
                    ok = False
                    continue
                if isinstance(to, str):
                    scope = self.scope(payload_fields, t["id"], "next")
                    value = self.value(to, slot.ty, scope, what)
                else:
                    try:
                        value = self.literal(to, parse_type(slot.type_name))
                    except _Literal as reason:
                        self.refuse(LITERAL,
                                    f'{what} of machine "{b.id}" sets "{variable}" to a value that cannot be written: {reason}.')
                        value = None
                if value is not None:
                    lines.append(f"next{member(variable)} = {value};")
                else:
                    ok = False
            elif kind == "emit":
                d = e[1]
                event, to, target, after, payload, link = (
                    d["event"], d["to"], d["target"], d["after"], d["payload"], d["link"])
                if link:
                    self.refuse(EMIT_LINK,
                                f'{what} of machine "{b.id}" emits "{event}" over a link ({", ".join(link)}); a client machine emits to its receiver directly.')
                    ok = False
                delay = 0 if after is None else b.delay_ms(after)
                if delay is None:
                    self.refuse(EMIT_AFTER,
                                f'{what} of machine "{b.id}" emits "{event}" after a delay that is not a whole number of milliseconds; generated code delays an emit by a fixed number of milliseconds only.')
                    ok = False
                    continue
                receiver = to
                if receiver is None:
                    if target == "reply":
                        how = "replies to the sender"
                    elif target is not None:
                        how = f'is addressed by target "{target}"'
                    else:
                        how = "is addressed by scenario routes"
                    self.refuse(EMIT_UNADDRESSED,
                                f'{what} of machine "{b.id}" emits "{event}", which {how}; generated code addresses an emit only by its "to" (a component or contract id).')
                    ok = False
                    continue
                info = next((x for x in self.emitted if x.event.id == event), None)
                if info is None:
                    ok = False
                    continue
                delivery = "at-least-once" if info.event.delivery == "at-least-once" else "at-most-once"
                scope = self.scope(payload_fields, t["id"], "next")
                p = self.payload(info, payload, scope, what)
                if p is None:
                    ok = False
                    continue
                after_ms = f", afterMs: {delay}" if delay > 0 else ""
                lines.append(f"emits.push({{ to: {sq(receiver)}, delivery: {sq(delivery)}, event: {sq(event)}, payload: {p}{after_ms} }});")
            elif kind == "timer":
                d = e[1]
                name, after, event, payload = d["name"], d["after"], d["event"], d["payload"]
                if isinstance(after, dict) and isinstance(after.get("expr"), str):
                    src = after["expr"]
                    scope = self.scope(payload_fields, t["id"], "next")
                    delay = self.delay(src, scope, what, name)
                    if delay is None:
                        ok = False
                        continue
                    info = next((x for x in self.received if x.event.id == event), None)
                    if info is None:
                        ok = False
                        continue
                    p = self.payload(info, payload, scope, what)
                    if p is None:
                        ok = False
                        continue
                    self.timer_events.add(event)
                    lines.append(f"timers.push({{ set: {sq(name)}, afterMs: {delay}, event: {sq(event)}, payload: {p} }});")
                    continue
                millis = b.delay_ms(after) if after is not None else None
                if millis is None:
                    self.refuse(TIMER_AFTER,
                                f'{what} of machine "{b.id}" sets timer "{name}" with an "after" that is not a whole number of milliseconds.')
                    ok = False
                    continue
                if millis > (1 << 53) - 1:
                    self.refuse(TIMER_AFTER,
                                f'{what} of machine "{b.id}" sets timer "{name}" with an "after" beyond JavaScript\'s exact integers.')
                    ok = False
                    continue
                info = next((x for x in self.received if x.event.id == event), None)
                if info is None:
                    ok = False
                    continue
                scope = self.scope(payload_fields, t["id"], "next")
                p = self.payload(info, payload, scope, what)
                if p is None:
                    ok = False
                    continue
                self.timer_events.add(event)
                lines.append(f"timers.push({{ set: {sq(name)}, afterMs: {millis}, event: {sq(event)}, payload: {p} }});")
            elif kind == "cancel":
                self.has_cancel = True
                lines.append(f"timers.push({{ cancel: {sq(e[1])} }});")
            else:
                other = e[1]
                code = RESOURCE_EFFECT if other in ("use", "acquire", "release") else EFFECT_UNSUPPORTED
                self.refuse(code, f'{what} of machine "{b.id}" is a "{other}" effect, which a client machine cannot express.')
                ok = False
        if not ok:
            return None
        lines.append(f"return {{ state: {sq(t['to'])}, vars: next, emits, timers }};")
        return lines

    def assemble(self, initial, initial_vars, state_cases):
        b = self.b
        spec = self.spec
        state_t, vars_t, event_t, emit_t, timer_t, outcome_t = (
            self.ty_name("State"), self.ty_name("Vars"), self.ty_name("Event"),
            self.ty_name("Emit"), self.ty_name("Timer"), self.ty_name("Outcome"))
        out = []
        out.append("// @ts-check\n")
        out.append(codetext.js_line_comments("", f"Machine `{b.id}`: {b.name}."))
        if b.description is not None:
            out.append(codetext.js_line_comments("", b.description))
        out.append(f"// Specification behavior `{b.id}`, an implementation-level machine run in the browser.\n")
        out.append("\n")
        if self.used_overflow[0]:
            out.append("import { check, overflow, StepError } from './machine-runtime.js';\n\n")
        else:
            out.append("import { check, StepError } from './machine-runtime.js';\n\n")

        states = [" | ".join(sq(s["id"]) for s in b.states)]
        out.append(typedef(f"The states of machine `{b.id}`.", state_t, states))
        vars_items = [f"{key(v.name)}: {js_type(spec, self.cases, parse_type(v.type_name), False, 0)}"
                      for v in self.vars]
        out.append(typedef(f"The variables of machine `{b.id}`.", vars_t, [object_type(vars_items)]))
        events = []
        for e in self.received:
            payload = e.payload_type(spec, self.cases)
            if not e.fields:
                events.append(f"{{ event: {sq(e.event.id)}, payload?: {payload} }}")
            else:
                events.append(f"{{ event: {sq(e.event.id)}, payload: {payload} }}")
        out.append(typedef(f"The events machine `{b.id}` receives, including those its timers fire.",
                           event_t, events))
        emits = []
        for e in self.emitted:
            delivery = "at-least-once" if e.event.delivery == "at-least-once" else "at-most-once"
            emits.append(f"{{ to: string, delivery: {sq(delivery)}, event: {sq(e.event.id)}, "
                         f"payload: {e.payload_type(spec, self.cases)}, afterMs?: number }}")
        out.append(typedef(f"An event machine `{b.id}` asks the kernel to deliver.", emit_t, emits))
        timers = [f"{{ set: string, afterMs: number, event: {sq(e.event.id)}, payload: {e.payload_type(spec, self.cases)} }}"
                  for e in self.received if e.event.id in self.timer_events]
        if self.has_cancel:
            timers.append("{ cancel: string }")
        out.append(typedef(
            f"A timer command of machine `{b.id}`: set (replacing a timer of the same name) or cancel.",
            timer_t, timers))
        out.append(typedef(
            "What a step does: the new state and variables with what to emit and which timers to change, or nothing at all when the event is ignored.",
            outcome_t,
            [f"{{ state: {state_t}, vars: {vars_t}, emits: {emit_t}[], timers: {timer_t}[] }}",
             "{ ignored: true }"]))

        out.append("/**\n * What each event the machine receives must hold, as the Rust machine's decode requires it.\n"
                   " * @type {Map<string, import('./machine-runtime.js').Check>}\n */\n")
        out.append("const PAYLOADS = new Map([\n")
        for e in self.received:
            members, omittable = struct_members(
                [(f.wire, f.type_name, f.omittable()) for f in e.fields],
                lambda t: js_check(spec, self.cases, parse_type(t), 0))
            out.append(f"  [{sq(e.event.id)}, check.payload({members}{omittable})],\n")
        out.append("]);\n\n")

        out.append("/**\n * The state and variables of a new instance.\n"
                   " * @param {string} [_key] The instance key; unused, the state lives in the kernel.\n"
                   f" * @returns {{{{ state: {state_t}, vars: {vars_t} }}}}\n */\n")
        out.append("export function initial(_key) {\n")
        out.append(f"  return {{ state: {sq(initial)}, vars: {object_type_value(initial_vars)} }};\n}}\n\n")

        out.append("/**\n * Steps the machine on an event at `now`, milliseconds since the Unix epoch.\n"
                   f" * @param {{{state_t}}} state\n * @param {{{vars_t}}} vars\n * @param {{{event_t}}} event\n"
                   f" * @param {{number}} now\n * @returns {{{outcome_t}}}\n"
                   " * @throws {StepError} when arithmetic overflows or divides by zero, or the event is not one the machine receives or its payload is not of the declared types (integers beyond +-(2^53 - 1) included).\n */\n")
        out.append("export function step(state, vars, event, now) {\n")
        out.append("  const payloadCheck = PAYLOADS.get(event.event);\n")
        out.append(f"  if (payloadCheck === undefined) throw new StepError('invalid-event', `machine {b.id} receives no event ${{event.event}}`);\n")
        out.append("  payloadCheck(event.payload, event.event);\n")
        out.append("  switch (state) {\n")
        for c in state_cases:
            out.append(c)
            out.append("\n")
        out.append("    default:\n")
        out.append(f"      throw new StepError('unknown-state', `machine {b.id} has no state ${{state}}`);\n")
        out.append("  }\n")
        out.append("  return { ignored: true };\n}\n")
        return "".join(out)


def generate_machine(spec, b, header):
    """One machine's file text and refusals: `(text, diagnostics)`. `header`
    is the generated-file header line (`rust_header`)."""
    from .codetext import pascal
    valid = bool(b.id) and all(c.isascii() and (c.isalnum() or c in "-_") for c in b.id)
    try:
        p = pascal(b.id)
    except ValueError:
        p = None
    if not valid or p is None:
        return None, [(NAME, b.id, f'Machine "{b.id}" cannot name a file: use ASCII letters, digits, - and _.')], p
    gen = Gen(spec, b, p)
    body = gen.machine()
    if body is None:
        return None, gen.out, p
    return f"{header}\n{body}", gen.out, p
