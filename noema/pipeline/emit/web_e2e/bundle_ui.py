"""Bundle UI binding (specc bundle_ui.rs port, WG-6928).

Each interface entity of a product file (screens, forms, actions, live
bindings, error messages, presentations) becomes a typed ui-element bound
to the product's views/operations/objects. Refusals are collected as
(code, entity, message) diagnostics with the specc rule codes:
bundle.ui-unresolved, bundle.ui-unsupported, ui.binding.unknown-object,
ui.binding.unknown-field, ui.binding.unknown-display, ui.binding.shape.
"""

DISPLAY_TYPES = {
    "text", "rich-text", "datetime", "date", "duration", "count", "number",
    "money", "percent", "boolean", "status", "choice", "person", "reference",
    "references", "tags", "language", "media", "url", "email", "code",
}
LAYOUTS = ("list", "detail", "editor", "settings")
CONTROLS = {"text", "textarea", "password", "checkbox", "select", "radio",
            "date", "number"}
NOTICE_KINDS = ("upsert", "remove", "schema", "membership")
UI_SECTIONS = ("screens", "forms", "actions", "liveBindings",
               "errorMessages", "presentations")

UI_UNRESOLVED = "bundle.ui-unresolved"
UI_UNSUPPORTED = "bundle.ui-unsupported"
BINDING_UNKNOWN_OBJECT = "ui.binding.unknown-object"
BINDING_UNKNOWN_FIELD = "ui.binding.unknown-field"
BINDING_UNKNOWN_DISPLAY = "ui.binding.unknown-display"
BINDING_SHAPE = "ui.binding.shape"


def _items(sections, section):
    out = []
    for item in sections.get(section) or []:
        if isinstance(item, dict) and isinstance(item.get("id"), str):
            out.append((item["id"], item))
    return out


def _text(mapping, key):
    v = mapping.get(key) if isinstance(mapping, dict) else None
    return v if isinstance(v, str) else None


class _Product:
    def __init__(self, sections):
        self.views = {}
        for vid, view in _items(sections, "views"):
            route = _text(view, "route")
            if route is not None:
                self.views[vid] = route
        self.operations = {}
        for oid, op in _items(sections, "operations"):
            inputs = set()
            for inp in op.get("inputs") or []:
                if isinstance(inp, dict) and isinstance(inp.get("name"), str):
                    inputs.add(inp["name"])
            self.operations[oid] = inputs
        self.screens = {sid for sid, _m in _items(sections, "screens")}
        self.forms = {}
        for fid, form in _items(sections, "forms"):
            self.forms[fid] = _text(form, "screen") or ""
        self.actions = {aid for aid, _m in _items(sections, "actions")}
        self.objects = {}
        for oid, obj in _items(sections, "objects"):
            names = set()
            fields = obj.get("fields")
            if isinstance(fields, dict):
                names = set(fields.keys())
            elif isinstance(fields, list):
                for f in fields:
                    if isinstance(f, dict):
                        n = f.get("name") or f.get("id")
                        if isinstance(n, str):
                            names.add(n)
            self.objects[oid] = names


class _Check:
    def __init__(self, product_id, diagnostics):
        self.product = product_id
        self.out = diagnostics

    def unresolved(self, entity, message):
        self.out.append((UI_UNRESOLVED, entity, message))

    def unsupported(self, entity, feature):
        self.out.append((UI_UNSUPPORTED, entity,
                         f"uses {feature}, which the interpreter of the web application "
                         f"does not draw yet (D-8250). Remove it from the element, or add "
                         f"it to the interpreter and to the element's type in the platform "
                         f"specification first."))

    def features(self, entity, mapping, unsupported):
        for key, feature in unsupported:
            if isinstance(mapping, dict) and key in mapping:
                self.unsupported(entity, feature)

    def binding(self, code, entity, message):
        self.out.append((code, entity, message))

    def outcome(self, entity, product, on):
        outcome = {}
        if not isinstance(on, dict):
            return outcome
        toast = _text(on, "toast")
        if toast is not None:
            outcome["toast"] = toast
        navigate = on.get("navigate")
        if isinstance(navigate, dict):
            if "params" in navigate or "path" in navigate:
                self.unsupported(entity, "a navigation with parameters after success")
            screen = _text(navigate, "screen")
            if screen is not None:
                if screen in product.screens:
                    outcome["navigate"] = screen
                else:
                    self.unresolved(entity,
                                    f'navigates to "{screen}", which is not a screen of the product; name one of its screens.')
        return outcome

    @staticmethod
    def display(on):
        if isinstance(on, dict) and _text(on, "show") == "toast":
            return "toast"
        return "inline"

    def operation(self, entity, product, mapping):
        contract = _text(mapping, "contract") or ""
        if contract in product.operations:
            return contract, product.operations[contract]
        self.unresolved(entity,
                        f'submits to "{contract}", which is not an operation of the product. '
                        f"In a tenant a product's write is its composite operation: declare it "
                        f'in "operations" under that id, with the inputs the element fills.')
        return None

    def screen_ref(self, entity, product, mapping):
        screen = _text(mapping, "screen") or ""
        if screen not in product.screens:
            self.unresolved(entity,
                            f'is on "{screen}", which is not a screen of the product.')
        return screen

    def screen(self, sid, mapping, product):
        route = _text(mapping, "route") or ""
        view = None
        for vid in sorted(product.views):
            if product.views[vid] == route:
                view = vid
                break
        if view is None:
            self.unresolved(sid,
                            f'answers the route "{route}", which no view of the product answers. '
                            f'A tenant screen shows the view of its route: declare a view with '
                            f'"route": "{route}" in "views".')
        kind = _text(mapping, "kind")
        layout = kind.rsplit(".", 1)[-1] if kind else "list"
        if layout not in LAYOUTS:
            self.unsupported(sid, f'the layout "{layout}" (the interpreter draws {", ".join(LAYOUTS)})')
        auth_raw = _text(mapping, "auth") or "none"
        if auth_raw == "none":
            auth = "anyone"
        elif auth_raw == "session":
            auth = "session"
        else:
            self.unsupported(sid, f'the access "{auth_raw}" (a screen is open to anyone or to a signed-in person)')
            auth = "session"
        self.features(sid, mapping, (
            ("local", "screen-local values"),
            ("onEnter", "sections loaded on entry"),
            ("viewOutputs", "derived view outputs"),
        ))
        title = _text(mapping, "title")
        if title is None:
            title = _text(mapping, "name") or ""
        query = mapping.get("query")
        if query is None:
            query = []
        return {"Screen": {
            "route": route, "view": view or "", "title": title,
            "kind": layout, "auth": auth, "query": query,
        }}

    def form(self, fid, mapping, product):
        screen = self.screen_ref(fid, product, mapping)
        operation = self.operation(fid, product, mapping)
        fields = []
        for field in mapping.get("fields") or []:
            if not isinstance(field, dict):
                continue
            name = _text(field, "name") or ""
            at = f"{fid}.{name}"
            inp = _text(field, "input") or name
            if operation is not None and inp not in operation[1]:
                self.unresolved(at,
                                f'fills the input "{inp}", which the operation "{operation[0]}" does not take; '
                                f"add it to the operation's inputs or remove the field.")
            self.features(at, field, (
                ("derive", "a derived value"),
                ("initial", "an initial value read from the view model"),
                ("optionsFrom", "choices read from the view model"),
            ))
            control = _text(field, "control") or "text"
            if control not in CONTROLS:
                self.unsupported(at, f'the control "{control}"')
            out = {"name": name, "input": inp,
                   "label": _text(field, "label") or name, "control": control}
            options = field.get("options")
            if isinstance(options, list):
                out["options"] = [
                    {"value": _text(o, "value") or "", "label": _text(o, "label") or ""}
                    for o in options if isinstance(o, dict)]
            normalize = _text(field, "normalize")
            if normalize == "trim":
                out["trim"] = True
            elif normalize is not None:
                self.unsupported(at, f'the normalisation "{normalize}"')
            fields.append(out)
        return {"Form": {
            "screen": screen,
            "operation": operation[0] if operation else "",
            "fields": fields,
            "submit-label": _text(mapping, "submitLabel") or "Submit",
            "on-success": self.outcome(fid, product, mapping.get("onSuccess")),
            "on-error": self.display(mapping.get("onError")),
        }}

    def action(self, aid, mapping, product):
        screen = self.screen_ref(aid, product, mapping)
        operation = self.operation(aid, product, mapping)
        self.features(aid, mapping, (
            ("forEach", "a per-row action"),
            ("alsoOn", "an action offered on other screens"),
            ("optimistic", "an optimistic action"),
            ("result", "a result kept on the screen"),
            ("confirmAnnounce", "an announcement of a confirmation"),
        ))
        form = _text(mapping, "form")
        if form is not None:
            if form not in product.forms:
                self.unresolved(aid, f'reads the form "{form}", which is not a form of the product.')
            elif product.forms[form] != screen:
                self.unresolved(aid, f'reads the form "{form}", which is on another screen.')
        arguments = mapping.get("arguments")
        if not isinstance(arguments, dict):
            arguments = {}
        if operation is not None:
            for inp in arguments:
                if inp not in operation[1]:
                    self.unresolved(aid,
                                    f'fills the input "{inp}", which the operation "{operation[0]}" does not take.')
        for inp, source in arguments.items():
            src = source if isinstance(source, str) else ""
            readable = (src.startswith("form.") and form is not None) or src.startswith("route.")
            if not readable:
                self.unsupported(aid, f'the argument "{inp}" from "{src}" (an argument is form.<field> of the form the action reads, or route.<param>)')
        out = {"screen": screen, "label": _text(mapping, "label") or aid,
               "operation": operation[0] if operation else ""}
        if form is not None:
            out["form"] = form
        out["arguments"] = dict(arguments)
        confirm = _text(mapping, "confirm")
        if confirm is not None:
            out["confirm"] = confirm
        out["on-success"] = self.outcome(aid, product, mapping.get("onSuccess"))
        out["on-error"] = self.display(mapping.get("onError"))
        return {"Action": out}

    def live(self, lid, mapping, product):
        screen = self.screen_ref(lid, product, mapping)
        if (_text(mapping, "refresh") or "whole") != "whole":
            self.unsupported(lid, "a partial refresh")
        kinds = set()
        objects = False
        event_raw = _text(mapping, "event") or ""
        if event_raw == "ui-notice-received":
            condition = mapping.get("when")
            if condition is None:
                kinds.update(NOTICE_KINDS)
                objects = True
            else:
                holds, kinds_found, objects_found = self._when_tracked(condition)
                kinds = kinds_found
                objects = objects_found
                if not holds:
                    self.unsupported(lid, "a condition other than event.kind == '<kind>', the object of the event in depends-on, and any of those")
            event = "notice"
        elif event_raw == "ui-session-ended":
            event = "session-ended"
        else:
            self.unsupported(lid, f'the event "{event_raw}" (a tenant screen listens to ui-notice-received and ui-session-ended)')
            event = "notice"
        return {"LiveBinding": {
            "screen": screen, "event": event,
            "kinds": sorted(kinds), "objects": objects,
        }}

    def _when_tracked(self, condition):
        kinds = set()
        state = {"objects": False}

        def walk(cond):
            if isinstance(cond, str):
                text = cond.strip()
                prefix = "event.kind == '"
                if text.startswith(prefix) and text.endswith("'") and len(text) > len(prefix):
                    kind = text[len(prefix):-1]
                    kinds.add(kind)
                    return kind in NOTICE_KINDS
                return False
            if isinstance(cond, dict):
                if len(cond) == 1 and "any" in cond:
                    subs = cond["any"]
                    if not isinstance(subs, list):
                        return False
                    return all(walk(s) for s in subs)
                if (len(cond) == 2 and cond.get("value") == "event.object"
                        and cond.get("in") == "depends-on"):
                    state["objects"] = True
                    return True
            return False

        holds = walk(condition)
        return holds, kinds, state["objects"]

    def presentation(self, pid, mapping, product):
        obj = _text(mapping, "object") or ""
        known = product.objects.get(obj)
        if known is None:
            self.binding(BINDING_UNKNOWN_OBJECT, pid,
                         f'describes "{obj}", which is not an object type of the product; name one of its objects.')

        def has_field(field):
            return known is None or field in known

        out = {"object": obj}
        title = _text(mapping, "title")
        if title is not None:
            if not has_field(title):
                self.binding(BINDING_UNKNOWN_FIELD, pid,
                             f'takes its title from "{title}", which is not a field of "{obj}".')
            out["title"] = title
        fields = {}
        declared_map = mapping.get("fields")
        if isinstance(declared_map, dict):
            for name, declared in declared_map.items():
                if not has_field(name) and name not in ("created_by", "created_at", "updated_at"):
                    self.binding(BINDING_UNKNOWN_FIELD, pid,
                                 f'declares the field "{name}", which "{obj}" does not have.')
                if not isinstance(declared, dict):
                    self.binding(BINDING_SHAPE, pid,
                                 f'the field "{name}" is not an object with a "display".')
                    continue
                display = _text(declared, "display") or ""
                if display not in DISPLAY_TYPES:
                    self.binding(BINDING_UNKNOWN_DISPLAY, pid,
                                 f'draws "{name}" as "{display}", which is not a display type of the design system.')
                field = {"display": display}
                props = declared.get("props")
                if props is not None:
                    if isinstance(props, dict) and all(isinstance(v, str) for v in props.values()):
                        field["props"] = dict(props)
                    else:
                        self.binding(BINDING_SHAPE, pid,
                                     f'the props of "{name}" are not an object of strings.')
                fields[name] = field
        out["fields"] = fields
        return {"Presentation": out}

    def message(self, mid, mapping, product):
        message = {"on": _text(mapping, "on") or "check",
                   "kinds": mapping.get("kinds") if mapping.get("kinds") is not None else [],
                   "text": _text(mapping, "text") or ""}
        fallback = _text(mapping, "fallback")
        if fallback is not None:
            message["fallback"] = fallback
        field = _text(mapping, "field")
        if field is not None:
            message["field"] = field
        applies = [a for a in (mapping.get("appliesTo") or []) if isinstance(a, str)]
        for owner in applies:
            if owner not in product.forms and owner not in product.actions:
                self.unresolved(mid,
                                f'applies to "{owner}", which is not a form or an action of the product.')
        message["applies-to"] = applies
        return {"ErrorMessage": message}


def ui_section(product_id, sections, diagnostics):
    """[(id, element)] for the interface sections, diagnostics appended."""
    declared = _Product(sections)
    check = _Check(product_id, diagnostics)
    elements = []
    for section in UI_SECTIONS:
        for eid, mapping in _items(sections, section):
            if section == "screens":
                element = check.screen(eid, mapping, declared)
            elif section == "forms":
                element = check.form(eid, mapping, declared)
            elif section == "actions":
                element = check.action(eid, mapping, declared)
            elif section == "liveBindings":
                element = check.live(eid, mapping, declared)
            elif section == "presentations":
                element = check.presentation(eid, mapping, declared)
            else:
                element = check.message(eid, mapping, declared)
            elements.append((eid, element))
    return elements
