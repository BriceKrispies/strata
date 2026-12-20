"""Kernel modules of web/src/generated: specc's web_kernel.rs ported
(WG-7252), one module at a time. Fixed texts are specc's (specc_texts);
the entries come from the native screens (12-boundarydata.nl).
"""

from .codetext import js_string as sq
from . import specc_texts


def route_params(route):
    return [s[1:] for s in route.split("/") if s.startswith(":")]


def _list(items):
    return "[" + ", ".join(sq(i) for i in items) + "]"


def _opt(v):
    return "null" if v is None else sq(v)


def refuse_route_ties(screens):
    routes = [(s["id"], [p for p in s["route"].split("/") if p])
              for s in screens if not s["route"].startswith("*")]
    out = []

    def literals(segs):
        return sum(1 for p in segs if not p.startswith(":"))
    for i, (a, sa) in enumerate(routes):
        for b, sb in routes[i + 1:]:
            overlap = len(sa) == len(sb) and all(
                x.startswith(":") or y.startswith(":") or x == y for x, y in zip(sa, sb))
            if overlap and literals(sa) == literals(sb):
                out.append(("specc.web-kernel", f"{b}: Screens \"{a}\" and \"{b}\" have routes that answer the same path with the same number of literal segments, so which one opens would depend on the order they are declared in."))
    return out


def routes(screens):
    """routes.js body (no header) and refusals. screens: dicts id, route,
    query, auth (or None), view_model (or None), kind (or None)."""
    entries = []
    refusals = []
    catch_alls = 0
    for s in screens:
        catch_all = s["route"].startswith("*")
        if catch_all:
            catch_alls += 1
            name = s["route"].lstrip("*")
            segments, params = [], ([name] if name else [])
        else:
            segments = [p for p in s["route"].split("/") if p]
            params = route_params(s["route"])
        entries.append(
            f"  {{ screen: {sq(s['id'])}, route: {sq(s['route'])}, segments: {_list(segments)}, "
            f"params: {_list(params)}, query: {_list(s['query'])}, auth: {sq(s['auth'] or 'none')}, "
            f"viewModel: {_opt(s['view_model'])}, kind: {_opt(s['kind'])}, catchAll: {'true' if catch_all else 'false'} }},")
    if catch_alls > 1:
        refusals.append(("specc.web-kernel", "More than one screen is the catch-all."))
    refusals += refuse_route_ties(screens)
    return specc_texts.ROUTES_JS.replace("@@ENTRIES@@", "\n".join(entries)), refusals


# ---------------------------------------------------------------------------
# The generator of contracts.js, forms.js, actions.js and live.js: a port of
# `Kernel` in `crates/spec-compiler/src/web_kernel.rs`, function by function.

import re

from . import codetext, web_expr as expr, web_kernel_text as text
from .web_expr import JsBinding, JsScope
from .web_ir import (
    expr_ty, js_type, key, member, object_type, parse_type, raw_ty, type_text, wire_name,
)
from .web_rules import NUMERIC_JS, Unsupported, one_of_fails, pattern_fails, range_fails

KERNEL = "specc.web-kernel"
ROUTE = "specc.web-kernel-route"
DUPLICATE_ID = "specc.duplicate-id"
IDENTIFIER_COLLISION = "specc.identifier-collision"
SPEC_ENTITY = "<spec>"

OVERFLOW = "(() => { throw new RangeError('integer overflow'); })()"


def camel(id_):
    return codetext.js_camel(id_)


class Claims:
    """`codetext::Claims`: names claimed in one generated file."""

    def __init__(self, file, reserved):
        self.file = file
        self.reserved = set(reserved)
        self.taken = {}

    def claim_unique(self, source, ident):
        if self.taken.get(ident) == source:
            return (DUPLICATE_ID, source,
                    f'"{source}" is declared more than once and would become the identifier `{ident}` twice in {self.file}; every id must be unique.')
        return self.claim(source, ident)

    def claim(self, source, ident):
        """None when claimed, else the diagnostic."""
        if ident in self.reserved:
            return (IDENTIFIER_COLLISION, source,
                    f'"{source}" becomes the identifier `{ident}` in {self.file}, which the file uses itself; rename it.')
        other = self.taken.get(ident)
        if other is not None and other != source:
            return (IDENTIFIER_COLLISION, source,
                    f'"{source}" and "{other}" both become the identifier `{ident}` in {self.file}; rename one.')
        if other is None:
            self.taken[ident] = source
        return None


class J:
    """A JSON object read by its Rust field names (snake_case for the
    camelCase keys, a trailing `_` for a keyword)."""

    def __init__(self, d):
        self._d = d

    @staticmethod
    def _key(name):
        name = name.rstrip("_")
        parts = name.split("_")
        return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])

    def get(self, name):
        return _wrap(self._d.get(self._key(name)))

    def __getattr__(self, name):
        return _wrap(self._d.get(J._key(name)))

    def sorted_map(self, name):
        """A BTreeMap field: its entries in key order."""
        return sorted((self._d.get(J._key(name)) or {}).items())


def _wrap(v):
    if isinstance(v, dict):
        return J(v)
    if isinstance(v, list):
        return [_wrap(x) for x in v]
    return v


class Slot:
    def __init__(self, name, wire, ty, optional):
        self.name = name
        self.wire = wire
        self.ty = ty
        self.optional = optional


class Root:
    def __init__(self, name, js, slots, direct=None):
        self.name = name
        self.js = js
        self.slots = slots
        self.direct = direct

    def base(self):
        return re.split(r"[.?\[]", self.js, 1)[0]

    def copy(self):
        return Root(self.name, self.js, list(self.slots), self.direct)


def rebase(roots, from_, to):
    out = []
    for r in roots:
        r = r.copy()
        if r.base() == from_:
            r.js = f"{to}{r.js[len(from_):]}"
        out.append(r)
    return out


def optional_member(name):
    m = member(name)
    return f"?{m}" if m.startswith(".") else f"?.{m}"


def candidates(spec, t):
    base = expr_ty(spec, t)
    if expr.is_option(base):
        return [base]
    return [base, ("option", base)]


class UiScope(JsScope):
    def __init__(self, spec, cases, used, roots):
        self.spec = spec
        self.cases = cases
        self.used = used
        self.roots = roots

    def struct_slots(self, t):
        while t[0] == "option":
            t = t[1]
        if t[0] != "declared":
            return None
        id_ = t[1]
        decl = self.spec.type_decl(id_)
        if decl is None or decl["kind"] != "struct":
            return None
        case = self.cases.get(id_, "kebab-case")
        return [Slot(f["name"], wire_name(case, f["name"]), parse_type(f["type"]), bool(f.get("optional")))
                for f in decl.get("fields", [])]

    def walk(self, path):
        if not path:
            return None
        first, rest = path[0], path[1:]
        root = next((r for r in self.roots if r.name == first), None)
        if root is None:
            return None
        self.used.add(root.base())
        if not rest:
            if root.direct is not None:
                return (root.js, root.direct, False)
            return None
        name, rest = rest[0], rest[1:]
        slot = next((s for s in root.slots if s.name == name), None)
        if slot is None:
            return None
        js = f"{root.js}{optional_member(slot.wire)}"
        ty = slot.ty
        optional = slot.optional
        for part in rest:
            slots = self.struct_slots(ty)
            if slots is None:
                return None
            s = next((x for x in slots if x.name == part), None)
            if s is None:
                return None
            js += optional_member(s.wire)
            optional = optional or s.optional or ty[0] == "option"
            ty = s.ty
        return (js, ty, optional)

    def resolve_js(self, path):
        w = self.walk(path)
        if w is None:
            return None
        js, t, optional = w
        if optional and t[0] != "option":
            ty = ("option", raw_ty(t))
        else:
            ty = expr_ty(self.spec, t)
        return JsBinding(ty, js)

    def overflow_error_js(self):
        return OVERFLOW


class BffRoute:
    def __init__(self, method, path, shape, op=None, object_=None):
        self.method = method
        self.path = path
        self.shape = shape  # 'json' | 'view' | 'records'
        self.op = op
        self.object = object_


def parse_route(text_):
    words = text_.split()
    if len(words) < 2:
        return None
    method, path, rest = words[0], words[1], words[2:]
    if method not in ("GET", "POST") or not path.startswith("/"):
        return None
    if not rest:
        shape = ("json", None, None)
    elif rest == ["view"] and method == "GET":
        shape = ("view", None, None)
    elif len(rest) == 3 and rest[0] == "records" and method == "POST":
        shape = ("records", rest[1], rest[2])
    else:
        return None
    return BffRoute(method, path, *shape)


def list_item(t):
    k = t[0]
    if k in ("list", "set"):
        return t[1]
    if k == "option":
        return list_item(t[1])
    return None


def route_params_of(route):
    return [s[1:] for s in route.split("/") if s.startswith(":")]


def json_js(v):
    if isinstance(v, str):
        return sq(v)
    if isinstance(v, bool):
        return "true" if v else "false"
    if v is None:
        return "null"
    from .web_machines import _number_text
    if isinstance(v, (int, float)):
        return _number_text(v)
    import json
    return json.dumps(v, separators=(",", ":"), ensure_ascii=False)


def _lines(items):
    return "".join(f"{l}\n" for l in items)


class Kernel:
    def __init__(self, spec, ui, machines):
        self.spec = spec
        self.ui = ui
        self.machines = machines
        self.cases = spec.type_cases()
        self.case = spec.wire_case
        self.routes_ = {}
        self.out = []
        self.used = set()
        self.encodes = False
        self.screens = [J(s) for s in ui["screens"]]
        self.forms_ = [J(f) for f in ui["forms"]]
        self.actions_ = [J(a) for a in ui["actions"]]
        self.live_bindings = [J(b) for b in ui["liveBindings"]]
        for c in spec.contracts:
            text_ = c.bff_route
            if text_ is None:
                continue
            w = text_.split()
            if len(w) == 3 and w[0] == "POST" and w[1].startswith("/") and w[2] == "records":
                continue
            r = parse_route(text_)
            if r is not None:
                self.routes_[c.id] = r
            else:
                self.out.append((ROUTE, c.id,
                                 f'Contract "{c.id}" names BFF route "{text_}", which is not "GET|POST /path" optionally followed by "view" (GET) or "records <op> <object>" (POST).'))

    # -- helpers -----------------------------------------------------------
    def forget_reads(self):
        self.used.clear()

    def reads(self, base):
        return base in self.used

    def refuse(self, entity, message):
        self.out.append((KERNEL, entity, message))

    def contract(self, id_):
        return self.spec.contract(id_)

    def screen(self, id_):
        return next((s for s in self.screens if s.id == id_), None)

    def contract_case(self, c):
        return self.spec.contract_case(c)

    def slots(self, c, outputs):
        case = self.contract_case(c)
        fields = c.outputs if outputs else c.inputs
        return [Slot(f.name, wire_name(case, f.name), parse_type(f.type_name if f.type_name is not None else "json"),
                     f.optional) for f in fields]

    def _scope(self, roots):
        return UiScope(self.spec, self.cases, self.used, roots)

    def screen_roots(self, screen):
        params = route_params_of(screen.route)

        def strings(names, optional):
            return [Slot(n, n, parse_type("string"), optional) for n in names]

        query = screen.query or []
        route = strings(params, False) + strings(query, True)
        vm = self.contract(screen.view_model) if screen.view_model is not None else None
        view = self.slots(vm, True) if vm is not None else []
        local = [Slot(l.name, l.name, parse_type(l.get("type")), True) for l in (screen.local or [])]
        principal = [Slot(n, n, parse_type("string"), False) for n in ("id", "tenant")]
        return [
            Root("route", "scope.route", route),
            Root("query", "scope.query", strings(query, True)),
            Root("view", "scope.view", view),
            Root("local", "scope.local", local),
            Root("principal", "scope.principal", principal),
        ]

    def form_root(self, form, js):
        c = self.contract(form.contract)
        inputs = self.slots(c, False) if c is not None else []
        slots = []
        for f in form.fields:
            inp = next((i for i in inputs if i.name == f.input), None)
            if inp is None:
                continue
            slots.append(Slot(f.name, wire_name(self.case, f.name), inp.ty, inp.optional))
        return Root("form", js, slots)

    def response_root(self, contract):
        c = self.contract(contract)
        return Root("response", "scope.response", self.slots(c, True) if c is not None else [])

    def compile(self, entity, what, src, roots, types):
        try:
            parsed = expr.parse(src)
        except expr.ParseError as e:
            self.refuse(entity, f"{what} (`{src}`) does not parse: {e.message}.")
            return None
        scope = self._scope(list(roots))
        try:
            if not types:
                return expr.to_js(parsed, scope)
            last = None
            for ty in types:
                try:
                    return expr.to_js_as(parsed, scope, ty)
                except expr.TypeError_ as e:
                    last = e
            raise last
        except expr.TypeError_ as e:
            self.refuse(entity, f"{what} (`{src}`) cannot be generated: {e.message}.")
            return None

    def template(self, entity, what, text_, roots):
        scope = self._scope(list(roots))
        parts = []
        rest = text_
        while True:
            start = rest.find("${")
            if start < 0:
                break
            if start > 0:
                parts.append(sq(rest[:start]))
            after = rest[start + 2:]
            end = after.find("}")
            if end < 0:
                self.refuse(entity, f'{what} has an unclosed placeholder: "{text_}".')
                return None
            path = after[:end].strip().split(".")
            w = scope.walk(path)
            if w is not None:
                parts.append(f"text({w[0]})")
            else:
                self.refuse(entity, f"{what} reads `{after[:end].strip()}`, which is not in scope.")
                return None
            rest = after[end + 1:]
        if rest != "" or not parts:
            parts.append(sq(rest))
        return " + ".join(parts)

    def view_path(self, screen, path, base):
        if path.startswith("view."):
            path = path[len("view."):]
        roots = self.screen_roots(screen)
        for r in roots:
            if r.name == "view":
                r.js = base
        scope = self._scope(roots)
        w = scope.walk(["view"] + path.split("."))
        return None if w is None else (w[0], w[1])

    # -- contracts.js --------------------------------------------------------
    def used_contracts(self):
        used = set()
        for s in self.screens:
            if s.view_model is not None:
                used.add(s.view_model)
        for f in self.forms_:
            used.add(f.contract)
        for a in self.actions_:
            used.add(a.contract)
        for b in self.machines:
            for t in b.transitions:
                for e in t["effects"]:
                    if e[0] == "emit" and e[1]["to"] is not None:
                        to = e[1]["to"]
                        if self.contract(to) is not None and to in self.routes_:
                            used.add(to)
        return [c for c in self.spec.contracts if c.id in used]

    def object_jsdoc(self, slots):
        items = []
        for s in slots:
            option = s.ty[0] == "option"
            items.append(f"{key(s.wire)}{'?' if (s.optional or option) else ''}: "
                         f"{js_type(self.spec, self.cases, s.ty, False, 0)}")
        return object_type(items)

    def encoded(self, contract, slot):
        return self.encoded_from(contract, slot, f"inputs{member(slot.wire)}")

    def encoded_from(self, contract, slot, read):
        c = self.contract(contract)
        enc = None
        if c is not None:
            inp = next((i for i in c.inputs if i.name == slot.name), None)
            if inp is not None:
                enc = inp.encode
        if not enc:
            return read
        how = []
        if enc.get("trim") is True:
            how.append("trim: true")
        if enc.get("split") is not None:
            how.append(f"split: {sq(enc['split'])}")
        if enc.get("as") == "number":
            how.append("number: true")
        if enc.get("empty") is not None:
            how.append(f"empty: {sq(enc['empty'])}")
        if not how:
            return read
        self.encodes = True
        return f"encoded({read}, {{ {', '.join(how)} }})"

    def contracts(self):
        used = self.used_contracts()
        out = text.CONTRACTS_HEAD
        requests, table, decoders = [], [], []
        claims = Claims("contracts.js", ["BFF", "decode", "defined", "encoded", "pick", "request", "text", "viewPath"])
        for c in used:
            route = self.routes_.get(c.id)
            if route is None:
                self.out.append((ROUTE, c.id,
                                 f'Contract "{c.id}" is called by the web application but names no bffRoute, so there is no request to build for it.'))
                continue
            name = camel(c.id)
            try:
                pascal = codetext.pascal(c.id)
            except ValueError:
                pascal = name
            decoder = f"decode{pascal}"
            clash = False
            for ident in (name, decoder):
                d = claims.claim_unique(c.id, ident)
                if d is not None:
                    self.out.append(d)
                    clash = True
            if clash:
                continue
            doc_id, doc_name = codetext.js_doc_text(c.id), codetext.js_doc_text(c.name)
            inputs = self.slots(c, False)
            outputs = self.slots(c, True)
            input_t = self.object_jsdoc(inputs)
            output_t = self.object_jsdoc(outputs)
            if route.shape == "json":
                doc_route = f"{route.method} {route.path}"
            elif route.shape == "view":
                doc_route = f"{route.method} {route.path} (the view endpoint)"
            else:
                doc_route = f"{route.method} {route.path} ({route.op} {route.object})"
            doc_route = codetext.js_doc_text(doc_route)
            write = "true" if route.method == "POST" else "false"
            method = sq(route.method)
            path = sq(route.path)
            if route.shape == "json":
                table.append(f"  {sq(c.id)}: {{ method: {method}, path: {path}, shape: 'json', op: null, object: null }},")
            elif route.shape == "view":
                table.append(f"  {sq(c.id)}: {{ method: {method}, path: {path}, shape: 'view', op: null, object: null }},")
            else:
                table.append(f"  {sq(c.id)}: {{ method: {method}, path: {path}, shape: 'records', op: {sq(route.op)}, object: {sq(route.object)} }},")
            if route.shape == "json":
                if route.method == "POST":
                    items = [f"{key(s.wire)}: {self.encoded(c.id, s)}" for s in inputs]
                    body = ", body: {}" if not items else f", body: defined({{ {', '.join(items)} }})"
                else:
                    body = ""
                out += (f"/**\n * Contract `{doc_id}`: {doc_name}. {doc_route}.\n * @param {{{input_t}}} inputs\n"
                        f" * @returns {{Request}}\n */\nexport function {name}(inputs) {{\n"
                        f"  return {{ method: {method}, path: {path}{body}, write: {write} }};\n}}\n\n")
                requests.append(f"    case {sq(c.id)}:\n      return {name}(inputs);")
            elif route.shape == "view":
                route_names = set()
                for s in self.screens:
                    if s.view_model == c.id:
                        if s.route.startswith("*"):
                            route_names.add(s.route.lstrip("*"))
                        else:
                            route_names.update(route_params_of(s.route))
                query = [f"[{sq(s.wire)}, inputs{member(s.wire)}]" for s in inputs if s.name not in route_names]
                out += (f"/**\n * Contract `{doc_id}`: {doc_name}. {doc_route}; the address carries the route parameters.\n"
                        f" * @param {{string}} address\n * @param {{{input_t}}} inputs\n * @returns {{Request}}\n */\n"
                        f"export function {name}(address, inputs) {{\n"
                        f"  return {{ method: {method}, path: viewPath(address, [{', '.join(query)}]), write: false }};\n}}\n\n")
                requests.append(f"    case {sq(c.id)}:\n      return {name}(address, inputs);")
            else:
                id_ = next((s for s in inputs if s.ty == ("declared", "record-id") and s.name != "expected-version"), None)
                version = next((s for s in inputs if s.name == "expected-version"), None)
                fields = [f"{key(s.wire)}: {self.encoded(c.id, s)}" for s in inputs
                          if (id_ is None or s.name != id_.name) and s.name != "expected-version"]
                body = [f"op: {sq(route.op)}", f"object: {sq(route.object)}"]
                if id_ is not None:
                    body.append(f"id: inputs{member(id_.wire)}")
                if route.op != "delete":
                    body.append(f"fields: defined({{ {', '.join(fields)} }})")
                if version is not None:
                    body.append(f"expected_version: inputs{member(version.wire)}")
                out += (f"/**\n * Contract `{doc_id}`: {doc_name}. {doc_route}.\n * @param {{{input_t}}} inputs\n"
                        f" * @returns {{Request}}\n */\nexport function {name}(inputs) {{\n"
                        f"  return {{ method: {method}, path: {path}, body: {{ {', '.join(body)} }}, write: true }};\n}}\n\n")
                requests.append(f"    case {sq(c.id)}:\n      return {name}(inputs);")
            # The decoder.
            if route.shape == "records":
                uses_inputs = False
                uses_body = False
                items = []
                for o in outputs:
                    if o.ty == ("declared", "record-id"):
                        uses_body = True
                        frm = "body?.id"
                    elif o.name == "version":
                        uses_body = True
                        frm = "body?.version"
                    elif any(i.name == o.name for i in inputs):
                        frm = f"body?.fields{optional_member(o.wire)}"
                    else:
                        uses_body = True
                        frm = f"body{optional_member(o.wire)}"
                    items.append(f"{key(o.wire)}: {frm}")
                b_ = "body" if uses_body else "_body"
                i_ = "inputs" if uses_inputs else "_inputs"
                ret = "{}" if not items else "{ " + ", ".join(items) + " }"
                out += (f"/**\n * The outputs of `{doc_id}` from the records endpoint's reply (`{{id, version}}`) and the inputs it repeats.\n"
                        f" * @param {{any}} {b_}\n * @param {{any}} {i_}\n * @returns {{{output_t}}}\n */\n"
                        f"export function {decoder}({b_}, {i_}) {{\n  return {ret};\n}}\n\n")
            else:
                names = [sq(o.wire) for o in outputs]
                out += (f"/**\n * The outputs of `{doc_id}` from its reply.\n * @param {{any}} body\n"
                        f" * @param {{any}} [_inputs]\n * @returns {{{output_t}}}\n */\n"
                        f"export function {decoder}(body, _inputs) {{\n"
                        f"  return /** @type {{any}} */ (pick(body, [{', '.join(names)}]));\n}}\n\n")
            decoders.append(f"    case {sq(c.id)}:\n      return {decoder}(body, inputs);")
        out += (text.CONTRACTS_TAIL.replace("@@ARG1@@", "\n".join(requests))
                .replace("@@ARG2@@", "\n".join(decoders)).replace("@@ARG3@@", "\n".join(table)))
        helpers_end = "  return v;\n}\n\n"
        if not self.encodes:
            start = out.find("/**\n * A value as text: empty when absent.")
            end = out.find(helpers_end)
            if start >= 0 and end >= 0:
                out = out[:start] + out[end + len(helpers_end):]
        return out

    # -- forms.js -------------------------------------------------------------
    def numeric(self, t):
        inner = t[1] if t[0] == "option" else t
        return expr_ty(self.spec, inner) in ("u8", "u16", "u32", "u64", "i32", "i64", "f64")

    def forms(self):
        table, code, cases = [], [], []
        claims = Claims("forms.js", ["CODE", "FORMS", "bothResponses", "empty", "followUp", "held", "hrefFor",
                                     "initialValues", "input", "inputs", "of", "options", "sameSite", "slug",
                                     "submitted", "succeeded", "text", "validate"])
        for form in self.forms_:
            screen = self.screen(form.screen)
            if screen is None:
                self.refuse(form.id, f'Form "{form.id}" names screen "{form.screen}", which is not declared.')
                continue
            contract = self.contract(form.contract)
            if contract is None:
                self.refuse(form.id, f'Form "{form.id}" names contract "{form.contract}", which is not declared.')
                continue
            inputs = self.slots(contract, False)
            input_case = self.contract_case(contract)
            name = camel(form.id)
            d = claims.claim_unique(form.id, name)
            if d is not None:
                self.out.append(d)
                continue
            fields = []
            for f in form.fields:
                items = [f"name: {sq(wire_name(self.case, f.name))}",
                         f"input: {sq(wire_name(input_case, f.input))}",
                         f"label: {sq(f.label if f.label is not None else f.name)}",
                         f"control: {sq(f.control)}"]
                if f.derive is not None:
                    items.append(f"derived: {sq('until-edited' if f.until == 'edited' else 'always')}")
                fields.append("{ " + ", ".join(items) + " }")
            success = form.on_success
            holds = []
            if success is not None:
                holds = [sq(s.wire) for _, s in self.overlay_slots(form.id, success, screen)]
            on_error = form.on_error
            show = on_error.show if on_error is not None and on_error.show is not None else "inline"
            navigates = success is not None and success.navigate is not None
            table.append(
                f"  {sq(form.id)}: {{ screen: {sq(form.screen)}, contract: {sq(form.contract)}, "
                f"submitLabel: {sq(form.submit_label if form.submit_label is not None else '')}, "
                f"show: {sq(show)}, navigates: {'true' if navigates else 'false'}, "
                f"then: {sq(form.then.contract) if form.then is not None else 'null'}, "
                f"holds: [{', '.join(holds)}], fields: [\n    {(',' + chr(10) + '    ').join(fields)},\n  ] }},")

            roots = self.screen_roots(screen)
            lines = []

            # initial
            initial = []
            self.forget_reads()
            options_read = False
            for f in form.fields:
                wire = wire_name(self.case, f.name)
                if f.control == "checkbox":
                    value = "false"
                elif f.control == "number":
                    value = "null"
                elif f.options is not None:
                    value = json_js(f.options[0].get("value")) if f.options else "''"
                elif f.options_from is not None:
                    options_read = True
                    value = f"this.options{member(wire)}(view)[0]?.value ?? ''"
                else:
                    value = "''"
                if f.initial is not None:
                    got = self.initial_value(form, f, f.initial, screen, roots, value)
                    if got is not None:
                        value = got
                initial.append(f"{key(wire)}: {value}")
            initial = ", ".join(initial)
            view_line = "    const view = scope?.view;\n" if (options_read or self.reads("view")) else ""
            lines.append(f"  /** @param {{any}} scope */\n  initial(scope) {{\n{view_line}    return this.derive({{ {initial} }}, [], scope ?? {{}});\n  }},")

            # options
            options = []
            for f in form.fields:
                fname = key(wire_name(self.case, f.name))
                if f.options is not None:
                    items = [f"{{ value: {json_js(o.get('value'))}, label: {sq(o.label)} }}" for o in f.options]
                    options.append(f"    {fname}: (/** @type {{any}} */ _view) => [{', '.join(items)}],")
                elif f.options_from is not None:
                    frm = f.options_from
                    got = self.view_path(screen, frm.path, "view")
                    if got is None:
                        self.refuse(form.id, f'Field "{f.name}" of form "{form.id}" takes its options from "{frm.path}", which is not a path into the view model of screen "{screen.id}".')
                        continue
                    js, t = got
                    item = list_item(t)
                    if frm.value is not None and frm.label is not None and item is not None:
                        slots = self._scope([]).struct_slots(item) or []

                        def wire_of(n, slots=slots):
                            s = next((x for x in slots if x.name == n), None)
                            return s.wire if s is not None else wire_name(self.case, n)
                        pair = f"{{ value: o{member(wire_of(frm.value))}, label: String(o{member(wire_of(frm.label))}) }}"
                    else:
                        pair = "{ value: o, label: String(o) }"
                    options.append(f"    {fname}: (/** @type {{any}} */ view) => (({js}) ?? []).map((/** @type {{any}} */ o) => ({pair})),")
            lines.append("  options: {\n" + "\n".join(options) + "\n  },")

            # derive
            form_root = self.form_root(form, "next")
            derive_lines = []
            self.forget_reads()
            reads_edited = False
            for f in form.fields:
                src = f.derive
                if src is None:
                    continue
                wire = wire_name(self.case, f.name)
                droots = rebase(roots, "scope", "context")
                droots.append(form_root.copy())
                what = f'The derivation of field "{f.name}" of form "{form.id}"'
                js = self.compile(form.id, what, src, droots, [])
                if js is None:
                    continue
                value = f"slug(text({js}))" if f.transform == "slug" else js
                if f.until == "edited":
                    reads_edited = True
                    guard = f"if (!edited.includes({sq(wire)})) "
                else:
                    guard = ""
                derive_lines.append(f"    {guard}next{member(wire)} = {value};")
            e_ = "edited" if reads_edited else "_edited"
            c_ = "context" if self.reads("context") else "_context"
            lines.append(f"  /**\n   * @param {{Record<string, any>}} values\n   * @param {{string[]}} {e_}\n   * @param {{any}} {c_}\n   */\n"
                         f"  derive(values, {e_}, {c_}) {{\n    const next = {{ ...values }};\n{_lines(derive_lines)}    return next;\n  }},")

            # validate
            checks = []
            for f in form.fields:
                inp = next((i for i in inputs if i.name == f.input), None)
                if inp is None:
                    self.refuse(form.id, f'Field "{f.name}" of form "{form.id}" fills input "{f.input}", which contract "{form.contract}" does not declare.')
                    continue
                wire = wire_name(self.case, f.name)
                for v in self.spec.validations:
                    if v.get("contract") != form.contract or v.get("input") != f.input:
                        continue
                    message = sq(v.get("message") if v.get("message") is not None else "This value is not accepted.")
                    value = f"values{member(wire)}"
                    rule = {"max-length": "maxLength", "one-of": "oneOf"}.get(v["rule"], v["rule"])
                    fails = None
                    if rule == "required":
                        fails = f"empty({value})"
                    elif rule == "pattern":
                        if v.get("pattern") is not None:
                            try:
                                fails = pattern_fails(v["pattern"], value)
                            except Unsupported as why:
                                self.out.append((KERNEL, v["id"],
                                                 f'The pattern of validation "{v["id"]}" cannot be given the same meaning in the page as on the server: it uses {why}.'))
                    elif rule == "maxLength":
                        n = v.get("maxLength")
                        if n is not None:
                            if v.get("unit") == "bytes":
                                fails = f"new TextEncoder().encode(String({value})).length > {n}"
                            else:
                                fails = f"(Array.isArray({value}) ? {value}.length : [...String({value})].length) > {n}"
                    elif rule == "range":
                        fails = range_fails(value, v.get("min"), v.get("max"))
                    elif rule == "oneOf":
                        fails = one_of_fails(value, v.get("values") or [])
                    elif rule == "custom":
                        src = v.get("expr")
                        if src is None:
                            continue
                        request = []
                        for g in form.fields:
                            i = next((x for x in inputs if x.name == g.input), None)
                            if i is None:
                                continue
                            request.append(Slot(i.name, wire_name(self.case, g.name), i.ty, i.optional))
                        vroots = [Root("request", "values", request), Root("value", value, [], inp.ty)]
                        what = f'The expression of validation "{v["id"]}"'
                        js = self.compile(v["id"], what, src, vroots, ["bool"])
                        fails = f"!({js})" if js is not None else None
                    if fails is None:
                        continue
                    applies = "" if (rule == "required" or not inp.optional) else f"!empty({value}) && "
                    m = member(wire)
                    checks.append(f"    if (errors{m} === undefined && {applies}({fails})) errors{m} = {message};")
            vv = "values" if checks else "_values"
            lines.append(f"  /** @param {{Record<string, any>}} {vv} */\n  validate({vv}) {{\n    /** @type {{Record<string, string>}} */\n"
                         f"    const errors = {{}};\n{_lines(checks)}    return errors;\n  }},")

            # inputs
            items = [f"{key(wire_name(input_case, f.input))}: values{member(wire_name(self.case, f.name))}"
                     for f in form.fields]
            aroots = [r.copy() for r in roots]
            aroots.append(self.form_root(form, "values"))
            self.forget_reads()
            for input_, src in form.sorted_map("arguments"):
                slot = next((i for i in inputs if i.name == input_), None)
                if slot is None:
                    self.refuse(form.id, f'Form "{form.id}" gives argument "{input_}", which contract "{form.contract}" does not declare.')
                    continue
                what = f'Argument "{input_}" of form "{form.id}"'
                js = self.compile(form.id, what, src, aroots, candidates(self.spec, slot.ty))
                if js is not None:
                    items.append(f"{key(slot.wire)}: {js}")
            uses_scope = self.reads("scope")
            s_ = "scope" if uses_scope else "_scope"
            lines.append(f"  /**\n   * @param {{Record<string, any>}} values\n   * @param {{any}} {s_}\n   */\n  inputs(values, {s_}) {{\n    return {{ {', '.join(items)} }};\n  }},")

            # submitted
            raw = []
            for f in form.fields:
                wire = wire_name(self.case, f.name)
                read = f"raw{member(wire)}"
                if f.control == "checkbox":
                    value = f"{read} === true"
                elif f.control == "number":
                    value = read
                elif f.normalize == "trim":
                    value = f"String({read} ?? '').trim()"
                else:
                    value = f"String({read} ?? '')"
                raw.append(f"{key(wire)}: {value}")
            lines.append(f"  /** @param {{Record<string, any>}} raw */\n  submitted(raw) {{\n    return {{ {', '.join(raw)} }};\n  }},")

            # then
            self.forget_reads()
            roots.append(self.form_root(form, "scope.form"))
            then_roots = list(roots)
            then_roots.append(self.response_root(form.contract))
            then_js = "null"
            th = form.then
            if th is not None:
                second = self.contract(th.contract)
                if second is None:
                    self.refuse(form.id, f'Form "{form.id}" makes a second call to contract "{th.contract}", which is not declared.')
                else:
                    sinputs = self.slots(second, False)
                    items = []
                    for input_, src in th.sorted_map("arguments"):
                        slot = next((i for i in sinputs if i.name == input_), None)
                        if slot is None:
                            self.refuse(form.id, f'The second call of form "{form.id}" gives argument "{input_}", which contract "{second.id}" does not declare.')
                            continue
                        what = f'Argument "{input_}" of the second call of form "{form.id}"'
                        js = self.compile(form.id, what, src, then_roots, candidates(self.spec, slot.ty))
                        if js is not None:
                            items.append(f"{key(slot.wire)}: {js}")
                    inner = "{}" if not items else "{ " + ", ".join(items) + " }"
                    then_js = f"{{ contract: {sq(second.id)}, inputs: {inner} }}"
            s_ = "scope" if self.reads("scope") else "_scope"
            lines.append(f"  /**\n   * @param {{any}} {s_}\n   * @returns {{{{ contract: string, inputs: Record<string, any> }} | null}}\n   */\n  then({s_}) {{\n    return {then_js};\n  }},")

            # succeeded
            roots.append(self.form_response_root(form))
            lines.append(self.outcome(form.id, f'form "{form.id}"', success, roots, screen))

            code.append(f"/** Form `{codetext.js_doc_text(form.id)}` of screen `{codetext.js_doc_text(form.screen)}`: calls `{codetext.js_doc_text(form.contract)}`. */\n"
                        f"const {name} = {{\n" + "\n".join(lines) + "\n};\n")
            cases.append(f"  {sq(form.id)}: {name},")
        return (text.FORMS.replace("@@TABLE@@", "\n".join(table)).replace("@@NUMERIC@@", NUMERIC_JS)
                .replace("@@CODE@@", "\n".join(code)).replace("@@CASES@@", "\n".join(cases)))

    def initial_value(self, form, f, ini, screen, roots, fallback):
        got = self.view_path(screen, ini.path, "view")
        if got is None:
            self.refuse(form.id, f'Field "{f.name}" of form "{form.id}" takes its initial value from "{ini.path}", which is not a path into the view model of screen "{screen.id}".')
            return None
        js, t = got
        text_control = f.control not in ("checkbox", "number")
        w = ini.get("where")
        if w is None:
            if ini.join is not None:
                return f"{js} == null ? {fallback} : ({js}).join({sq(ini.join)})"
            if text_control and self.numeric(t):
                return f"{js} == null ? {fallback} : String({js})"
            return f"({js}) ?? {fallback}"
        what = f'The item the initial value of field "{f.name}" of form "{form.id}" is taken from'
        equals = self.compile(form.id, what, w.equals, roots, [])
        if equals is None:
            return None
        item = list_item(t)
        slots = (self._scope([]).struct_slots(item) if item is not None else None) or []
        items = self._scope([Root("item", "o", slots)])

        def walk(path):
            return items.walk(["item"] + path.split("."))
        fw = walk(w.field)
        vw = walk(ini.value) if ini.value is not None else None
        if fw is None or vw is None:
            self.refuse(form.id, f'Field "{f.name}" of form "{form.id}" takes its initial value from an item of "{ini.path}" by fields "{w.field}" and "{ini.value if ini.value is not None else ""}", which its items do not have.')
            return None
        field, value, value_t = fw[0], vw[0], vw[1]
        shown = f"String({value})" if (text_control and self.numeric(value_t)) else value
        return (f"((/** @type {{any}} */ o) => (o == null ? {fallback} : {shown}))"
                f"((({js}) ?? []).find((/** @type {{any}} */ o) => {field} != null && {field} === ({equals})))")

    def form_response_root(self, form):
        root = self.response_root(form.contract)
        second = self.contract(form.then.contract) if form.then is not None else None
        if second is not None:
            more = self.slots(second, True)
            root.slots = [s for s in root.slots if not any(m.name == s.name for m in more)]
            root.slots.extend(more)
        return root

    def outcome(self, entity, what, outcome, roots, screen):
        navigate = "null"
        toast = "null"
        view = "null"
        self.forget_reads()
        if outcome is not None:
            items = []
            o_view = dict(outcome.sorted_map("view"))
            for output, slot in self.overlay_slots(entity, outcome, screen):
                src = o_view.get(output)
                if src is None:
                    continue
                w = f'The view-model value "{output}" the success of {what} sets'
                js = self.compile(entity, w, src, roots, candidates(self.spec, slot.ty))
                if js is not None:
                    items.append(f"{key(slot.wire)}: {js}")
            if items:
                view = "{ " + ", ".join(items) + " }"
            n = outcome.navigate
            if n is not None:
                params = []
                target = self.screen(n.screen) if n.screen is not None else None
                for param, src in n.sorted_map("params"):
                    w = f'Navigation parameter "{param}" of {what}'
                    js = self.compile(entity, w, src, roots, [])
                    if js is not None:
                        params.append(f"{key(param)}: {js}")
                if target is not None and not params:
                    fallback = f"hrefFor({sq(target.id)}, {{}})"
                elif target is not None:
                    fallback = f"hrefFor({sq(target.id)}, {{ {', '.join(params)} }})"
                else:
                    fallback = "null"
                if n.path is not None:
                    w = f"The navigation address of {what}"
                    js = self.compile(entity, w, n.path, roots, [])
                    navigate = f"sameSite({js}, {fallback})" if js is not None else fallback
                else:
                    navigate = fallback
            if outcome.toast is not None:
                js = self.template(entity, f"The toast of {what}", outcome.toast, roots)
                if js is not None:
                    toast = js
        s_ = "scope" if self.reads("scope") else "_scope"
        return (f"  /** @param {{any}} {s_} */\n  succeeded({s_}) {{\n"
                f"    return {{ navigate: {navigate}, toast: {toast}, view: {view} }};\n  }},")

    def overlay_slots(self, entity, o, screen):
        o_view = dict(o.sorted_map("view"))
        if not o_view:
            return []
        target = None
        if o.navigate is not None and o.navigate.screen is not None:
            target = self.screen(o.navigate.screen)
        if target is None:
            target = screen
        vm = self.contract(target.view_model) if target.view_model is not None else None
        if vm is None:
            self.refuse(entity, f'The success of "{entity}" sets values of the view model of screen "{target.id}", which names no view-model contract.')
            return []
        slots = self.slots(vm, True)
        for name in sorted(o_view):
            if not any(s.name == name for s in slots):
                self.refuse(entity, f'The success of "{entity}" sets "{name}", which is not an output of view-model contract "{vm.id}".')
        return [(s.name, s) for s in slots if s.name in o_view]

    # -- actions.js -------------------------------------------------------------
    def actions(self):
        table, code, cases = [], [], []
        claims = Claims("actions.js", ["ACTIONS", "CODE", "actionsOn", "args", "confirmText", "hrefFor", "label",
                                       "of", "placeResult", "rows", "sameSite", "subject", "succeeded", "text",
                                       "visible"])
        for a in self.actions_:
            screen = self.screen(a.screen)
            if screen is None:
                self.refuse(a.id, f'Action "{a.id}" names screen "{a.screen}", which is not declared.')
                continue
            contract = self.contract(a.contract)
            if contract is None:
                self.refuse(a.id, f'Action "{a.id}" names contract "{a.contract}", which is not declared.')
                continue
            inputs = self.slots(contract, False)
            name = camel(a.id)
            d = claims.claim_unique(a.id, name)
            if d is not None:
                self.out.append(d)
                continue
            roots = self.screen_roots(screen)
            lines = []

            item_slots = []
            if a.for_each is not None:
                path = a.for_each
                got = self.view_path(screen, path, "view")
                if got is not None:
                    js, t = got
                    item = list_item(t)
                    item_slots = (self._scope([]).struct_slots(item) if item is not None else None) or []
                    lines.append(f"  /** @param {{any}} view @returns {{any[]}} */\n  rows(view) {{\n    return ({js}) ?? [];\n  }},")
                else:
                    self.refuse(a.id, f'Action "{a.id}" repeats over "{path}", which is not a path into the view model of screen "{screen.id}".')
            else:
                lines.append("  /** @param {any} _view @returns {any[]} */\n  rows(_view) {\n    return [];\n  },")
            roots.append(Root("item", "scope.item", list(item_slots)))
            if a.form is not None:
                form = next((f for f in self.forms_ if f.id == a.form), None)
                if form is not None:
                    roots.append(self.form_root(form, "scope.form"))
                else:
                    self.refuse(a.id, f'Action "{a.id}" reads form "{a.form}", which is not declared.')

            item_roots = [Root("item", "item", list(item_slots))]
            self.forget_reads()
            label = self.template(a.id, f'The label of action "{a.id}"', a.label, item_roots)
            if label is None:
                label = "''"
            label_reads_item = self.reads("item")
            self.forget_reads()
            if a.confirm is not None:
                confirm = self.template(a.id, f'The confirmation of action "{a.id}"', a.confirm, item_roots)
                if confirm is None:
                    confirm = "''"
            else:
                confirm = "null"

            def item_param(reads):
                return "item" if reads else "_item"
            p = item_param(label_reads_item)
            lines.append(f"  /** @param {{any}} {p} */\n  label({p}) {{\n    return {label};\n  }},")
            p = item_param(self.reads("item"))
            lines.append(f"  /** @param {{any}} {p} @returns {{string | null}} */\n  confirmText({p}) {{\n    return {confirm};\n  }},")

            items = []
            self.forget_reads()
            for input_, src in a.sorted_map("arguments"):
                slot = next((i for i in inputs if i.name == input_), None)
                if slot is None:
                    self.refuse(a.id, f'Action "{a.id}" gives argument "{input_}", which contract "{a.contract}" does not declare.')
                    continue
                what = f'Argument "{input_}" of action "{a.id}"'
                js = self.compile(a.id, what, src, roots, candidates(self.spec, slot.ty))
                if js is not None:
                    items.append(f"{key(slot.wire)}: {js}")
            s_ = "scope" if self.reads("scope") else "_scope"
            body = "{}" if not items else "{ " + ", ".join(items) + " }"
            lines.append(f"  /** @param {{any}} {s_} */\n  args({s_}) {{\n    return {body};\n  }},")

            lines.append(self.visibility(a, contract, inputs))

            roots.append(self.response_root(a.contract))
            lines.append(self.outcome(a.id, f'action "{a.id}"', a.on_success, roots, screen))

            places_outputs = False
            if a.result is not None:
                r = a.result
                out_ = next((o for o in contract.outputs if o.name == r.output), None)
                if out_ is not None:
                    w = wire_name(self.contract_case(contract), out_.name)
                    places_outputs = True
                    place = f"{{ ...local, {key(r.into)}: outputs{optional_member(w)} }}"
                else:
                    self.refuse(a.id, f'Action "{a.id}" keeps output "{r.output}", which contract "{a.contract}" does not declare.')
                    place = "local"
            else:
                place = "local"
            o_ = "outputs" if places_outputs else "_outputs"
            lines.append(f"  /**\n   * @param {{Record<string, any>}} local\n   * @param {{any}} {o_}\n   */\n  placeResult(local, {o_}) {{\n    return {place};\n  }},")

            result = "null" if a.result is None else f"{{ into: {sq(a.result.into)}, output: {sq(a.result.output)} }}"
            screens = [sq(a.screen)]
            if a.also_on is not None:
                for s in self.screens:
                    if s.id != a.screen and (s.auth if s.auth is not None else "none") == a.also_on.auth:
                        screens.append(sq(s.id))
            on_error = a.on_error
            show = on_error.show if on_error is not None and on_error.show is not None else "toast"
            navigates = a.on_success is not None and a.on_success.navigate is not None
            table.append(
                f"  {sq(a.id)}: {{ screen: {sq(a.screen)}, screens: [{', '.join(screens)}], contract: {sq(a.contract)}, "
                f"forEach: {sq(a.for_each) if a.for_each is not None else 'null'}, "
                f"form: {sq(a.form) if a.form is not None else 'null'}, "
                f"confirm: {'true' if a.confirm is not None else 'false'}, "
                f"confirmAnnounce: {sq(a.confirm_announce) if a.confirm_announce is not None else 'null'}, "
                f"optimistic: {'true' if a.optimistic else 'false'}, result: {result}, show: {sq(show)}, "
                f"navigates: {'true' if navigates else 'false'} }},")
            code.append(f"/** Action `{codetext.js_doc_text(a.id)}` of screen `{codetext.js_doc_text(a.screen)}`: calls `{codetext.js_doc_text(a.contract)}`. */\n"
                        f"const {name} = {{\n" + "\n".join(lines) + "\n};\n")
            cases.append(f"  {sq(a.id)}: {name},")
        return (text.ACTIONS.replace("@@TABLE@@", "\n".join(table)).replace("@@CODE@@", "\n".join(code))
                .replace("@@CASES@@", "\n".join(cases)))

    def visibility(self, a, contract, inputs):
        policies = [p for p in (self.spec.model.get('policies') or []) if p.get("contract") == contract.id]
        roots = [Root("request", "inputs", list(inputs)),
                 Root("principal", "scope.principal", [Slot(n, n, parse_type("string"), False) for n in ("id", "tenant")])]
        lines = []
        self.forget_reads()
        for verdict in ("deny", "allow"):
            for p in policies:
                if p.get("effect") != verdict:
                    continue
                src = p.get("condition")
                if src is None:
                    condition = "true"
                else:
                    reads_record = False
                    try:
                        refs = []
                        expr.references(expr.parse(src), refs)
                        reads_record = any(r and r[0] == "record" for r in refs)
                    except expr.ParseError:
                        reads_record = False
                    if reads_record:
                        condition = "true"
                    else:
                        what = f'The condition of policy "{p["id"]}"'
                        condition = self.compile(a.id, what, src, roots, ["bool"])
                        if condition is None:
                            condition = "true"
                subject = p.get("subject") or {}

                def opt(v):
                    return "null" if v is None else sq(v)
                lines.append(f"    // policy {codetext.js_comment_text(p['id'])}\n"
                             f"    if (subject(scope.principal, {opt(subject.get('principal'))}, {opt(subject.get('role'))}) && ({condition})) return {'true' if verdict == 'allow' else 'false'};")
        default = (self.spec.model.get("policyDefault") or {}).get(contract.id) != "deny"
        body = "\n".join(lines)
        s_ = "scope" if lines else "_scope"
        i_ = "inputs" if self.reads("inputs") else "_inputs"
        body = "" if not body else body + "\n"
        return (f"  /**\n   * @param {{any}} {s_}\n   * @param {{Record<string, any>}} {i_}\n   * @returns {{boolean}}\n   */\n"
                f"  visible({s_}, {i_}) {{\n{body}    return {'true' if default else 'false'};\n  }},")

    # -- live.js ------------------------------------------------------------------
    def live(self):
        table = []
        by_screen = {}
        order = []
        self.forget_reads()
        for b in self.live_bindings:
            screen = self.screen(b.screen)
            if screen is None:
                self.refuse(b.id, f'Live binding "{b.id}" names screen "{b.screen}", which is not declared.')
                continue
            event = self.spec.event(b.event)
            if event is None:
                self.refuse(b.id, f'Live binding "{b.id}" names event "{b.event}", which is not declared.')
                continue
            table.append(f"  {{ id: {sq(b.id)}, screen: {sq(b.screen)}, event: {sq(b.event)}, refresh: {sq(b.refresh)} }},")
            case = self.spec.event_case(event)
            payload = [Slot(f.name, wire_name(case, f.name),
                            parse_type(f.type_name if f.type_name is not None else "json"), f.optional)
                       for f in event.payload]
            roots = self.screen_roots(screen)
            for r in roots:
                if r.name == "view":
                    r.js = "view"
            roots.append(Root("event", "payload", payload))
            if b.when is None:
                condition = "true"
            else:
                condition = self.condition(b.id, screen, b._d["when"], roots)
                if condition is None:
                    condition = "false"
            if b.screen not in order:
                order.append(b.screen)
            by_screen.setdefault(b.screen, []).append(f"        case {sq(b.event)}:\n          return {condition};")
        cases = []
        for s in order:
            cases.append(f"    case {sq(s)}:\n      switch (event) {{\n" + "\n".join(by_screen[s]) +
                         "\n        default:\n          return false;\n      }")
        body = "\n".join(cases)
        return (text.LIVE.replace("@@ARG1@@", "\n".join(table))
                .replace("@@P@@", "payload" if self.reads("payload") else "_payload")
                .replace("@@V@@", "view" if self.reads("view") else "_view")
                .replace("@@BODY@@", body))

    def condition(self, entity, screen, w, roots):
        if isinstance(w, str):
            js = self.compile(entity, "A condition of the binding", w, roots, ["bool"])
            return None if js is None else f"({js})"
        if isinstance(w, dict):
            if isinstance(w.get("value"), str) and isinstance(w.get("in"), str):
                v = self.compile(entity, "A membership value of the binding", w["value"], roots, [])
                if v is None:
                    return None
                got = self.view_path(screen, w["in"], "view")
                if got is None:
                    self.refuse(entity, f'Live binding "{entity}" tests membership in "{w["in"]}", which is not a path into the view model of screen "{screen.id}".')
                    return None
                return f"(({got[0]}) ?? []).includes({v})"
            for k, op in (("any", " || "), ("all", " && ")):
                if isinstance(w.get(k), list):
                    parts = []
                    for i in w[k]:
                        part = self.condition(entity, screen, i, roots)
                        if part is None:
                            return None
                        parts.append(part)
                    return f"({op.join(parts)})"
        self.refuse(entity, f'Live binding "{entity}" has a condition that is not an expression, {{value, in}}, {{any}} or {{all}}.')
        return None
