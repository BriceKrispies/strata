"""screens.js and screens.rs: specc's web_screens.rs ported (WG-7252).

The fixed module texts are specc's (specc_texts.SCREENS_JS/RS); the
rows come from the native screens and actions (12-boundarydata.nl).
Refusals mirror web_screens.rs's diagnostics.
"""

from .codetext import js_string as sq, rust_string as rs
from .specc_texts import SCREENS_JS, SCREENS_RS


def _is_path_word(word):
    return bool(word) and all((c.isascii() and c.isalnum()) or c in "_-" for c in word)


def parse_title(text):
    parts = []
    rest = text
    while "${" in rest:
        at = rest.find("${")
        if at > 0:
            parts.append(("text", rest[:at]))
        after = rest[at + 2:]
        end = after.find("}")
        if end < 0:
            raise ValueError("a `${` is never closed")
        path = after[:end].split(".")
        if not all(_is_path_word(w) for w in path):
            raise ValueError(f"`{after[:end]}` is not a dotted path")
        parts.append(("path", path))
        rest = after[end + 1:]
    if rest:
        parts.append(("text", rest))
    return parts


def parse_output(text):
    segments = text.split(";")
    head = segments[0].split()
    if len(head) != 3:
        raise ValueError(f"\"{text}\" is not \"<output> <kind> <from>\" with optional \";\"-separated arguments")
    output, kind, frm = head
    if not all((c.isascii() and c.isalnum()) or c == "_" for c in output):
        raise ValueError(f"output \"{output}\" uses characters other than letters, digits and _")
    if not all(_is_path_word(w) for w in frm.split(".")):
        raise ValueError(f"\"{frm}\" is not a dotted path")
    args = []
    for seg in segments[1:]:
        if "=" not in seg:
            raise ValueError(f"argument \"{seg.strip()}\" is not name=value")
        name, value = seg.split("=", 1)
        name, value = name.strip(), value.strip()
        if not name or not value:
            raise ValueError(f"argument \"{seg.strip()}\" is not name=value")
        args.append((name, value))
    if kind == "rows":
        if not args:
            raise ValueError(f"rows output \"{output}\" names no fields")
    elif kind == "choices":
        if any(n != "leading-label" for n, _ in args):
            raise ValueError(f"choices output \"{output}\" takes only leading-label")
    elif kind == "copy":
        if args or "." not in frm:
            raise ValueError(f"copy output \"{output}\" takes a path of a section and a field, and no arguments")
    elif kind == "theme-names":
        if args or frm not in ("accents", "papers"):
            raise ValueError(f"theme-names output \"{output}\" takes accents or papers, and no arguments")
    else:
        raise ValueError(f"output \"{output}\" has kind \"{kind}\", not rows, choices, copy or theme-names")
    return {"output": output, "kind": kind, "from": frm, "args": args}


def _addressable(route):
    return not route.startswith("*") and not any(p.startswith(":") for p in route.split("/"))


def _number(value):
    if float(value) == int(value) and abs(value) < 1e15:
        return str(int(value))
    return repr(float(value))


def _js_list(items):
    return "[" + ", ".join(sq(i) for i in items) + "]"


def _js_parts(parts):
    return "[" + ", ".join(sq(p[1]) if p[0] == "text" else "{ path: " + _js_list(p[1]) + " }" for p in parts) + "]"


def _rs_list(items):
    return "&[" + ", ".join(rs(i) for i in items) + "]"


def _rows(lines):
    return "".join(l + "\n" for l in lines)


def generate(screens, actions):
    """screens: dicts id, route, kind, auth, view_name (or None), title
    (or None), nav_label/nav_order/nav_area/nav_visible_to (or None),
    nav_current, on_enter, sign_in, view_outputs; actions: dicts id,
    screen, for_each, confirm, ui_name, ui_ask, ui_marker, ui_row_key,
    ui_label_key. Returns ((screens_js, screens_rs), refusals)."""
    out = []

    def refuse(entity, message):
        out.append(("specc.web-screens", f"{entity}: {message}"))

    infos = []
    views = set()
    for s in screens:
        guarded = (s["auth"] or "none") != "none"
        view = s["view_name"] if s["view_name"] is not None else s["id"]
        if not view:
            refuse(s["id"], f"Screen \"{s['id']}\" has an empty viewName.")
        elif view in views:
            refuse(s["id"], f"Screen \"{s['id']}\" shows view \"{view}\", which another screen shows too; set viewName so each screen has its own.")
        else:
            views.add(view)
        if guarded and s["view_name"] is None:
            refuse(s["id"], f"Screen \"{s['id']}\" is guarded by a session and states no viewName, so the client cannot tell its view from the others.")
        if guarded and s["title"] is None:
            refuse(s["id"], f"Screen \"{s['id']}\" is guarded by a session and states no title, so its page has no title.")
        title = None
        if s["title"] is not None:
            try:
                title = parse_title(s["title"])
            except ValueError as e:
                refuse(s["id"], f"The title of screen \"{s['id']}\" is not valid: {e}.")
        outputs = []
        for text in s["view_outputs"]:
            try:
                o = parse_output(text)
            except ValueError as e:
                refuse(s["id"], f"A view output of screen \"{s['id']}\" is not valid: {e}.")
                continue
            if any(p["output"] == o["output"] for p in outputs):
                refuse(s["id"], f"Screen \"{s['id']}\" derives the view output \"{o['output']}\" twice.")
            else:
                outputs.append(o)
        seen = set()
        for name in s["on_enter"]:
            if not name.strip() or name in seen:
                refuse(s["id"], f"Screen \"{s['id']}\" names an empty or repeated section in onEnter.")
            seen.add(name)
        infos.append({"screen": s, "view": view, "guarded": guarded, "title": title, "outputs": outputs})

    navs = []
    for info in infos:
        s = info["screen"]
        stated = (s["nav_label"] is not None or s["nav_order"] is not None or s["nav_area"] is not None
                  or s["nav_visible_to"] is not None or s["nav_current"])
        if not stated:
            continue
        label, order, area, visible_to = s["nav_label"], s["nav_order"], s["nav_area"], s["nav_visible_to"]
        if None in (label, order, area, visible_to):
            refuse(s["id"], f"Screen \"{s['id']}\" states part of a navigation entry; navLabel, navOrder, navArea and navVisibleTo are all required.")
            continue
        if not label.strip():
            refuse(s["id"], f"The navigation label of screen \"{s['id']}\" is empty.")
        if area not in ("menu", "tools"):
            refuse(s["id"], f"The navigation area of screen \"{s['id']}\" is \"{area}\", not menu or tools.")
        if visible_to not in ("anyone", "session"):
            refuse(s["id"], f"The navigation of screen \"{s['id']}\" is visible to \"{visible_to}\", not anyone or session.")
        if not _addressable(s["route"]):
            refuse(s["id"], f"Screen \"{s['id']}\" is in the navigation but its route \"{s['route']}\" has no address of its own.")
        if info["guarded"] and visible_to != "session":
            refuse(s["id"], f"Screen \"{s['id']}\" is guarded by a session, so its navigation entry must be visible to session, not \"{visible_to}\".")
        bad = next((p for p in s["nav_current"] if not p.startswith("/") or p == "*"), None)
        if bad is not None:
            refuse(s["id"], f"The navigation of screen \"{s['id']}\" is current on \"{bad}\", which is not a path starting with /.")
        navs.append({"screen": s["id"], "href": s["route"], "label": label, "order": order,
                     "area": area, "visible_to": visible_to,
                     "current": list(s["nav_current"]) or [s["route"]]})
    navs.sort(key=lambda n: float(n["order"]))  # stable, as Rust's sort_by

    sign_ins = [i for i in infos if i["screen"]["sign_in"]]
    for extra in sign_ins[1:]:
        refuse(extra["screen"]["id"], f"Screen \"{extra['screen']['id']}\" is a second sign-in screen; only one screen may be.")
    for info in sign_ins:
        if not _addressable(info["screen"]["route"]) or info["guarded"]:
            refuse(info["screen"]["id"], f"The sign-in screen \"{info['screen']['id']}\" must have a route without parameters and no session guard.")
    if not sign_ins:
        guarded = next((i for i in infos if i["guarded"]), None)
        if guarded is not None:
            refuse(guarded["screen"]["id"], f"Screen \"{guarded['screen']['id']}\" is guarded by a session but no screen has signIn, so a visitor has nowhere to sign in.")

    rows_out = []
    names = set()
    screen_ids = {s["id"] for s in screens}
    for a in actions:
        stated = any(a[k] is not None for k in ("ui_name", "ui_ask", "ui_marker", "ui_row_key", "ui_label_key"))
        if not stated:
            continue
        if None in (a["ui_name"], a["ui_marker"], a["ui_row_key"], a["ui_label_key"]):
            refuse(a["id"], f"Action \"{a['id']}\" states part of a row button; uiName, uiMarker, uiRowKey and uiLabelKey are all required.")
            continue
        if a["for_each"] is None:
            refuse(a["id"], f"Action \"{a['id']}\" is a row button but has no forEach.")
        if a["screen"] not in screen_ids:
            refuse(a["id"], f"Action \"{a['id']}\" names screen \"{a['screen']}\", which is not declared.")
        if a["confirm"] is not None and a["ui_ask"] is None:
            refuse(a["id"], f"Action \"{a['id']}\" asks for a second press (confirm) but states no uiAsk, the name of the first.")
        elif a["confirm"] is None and a["ui_ask"] is not None:
            refuse(a["id"], f"Action \"{a['id']}\" states uiAsk but has no confirm.")
        for n in [a["ui_name"]] + ([a["ui_ask"]] if a["ui_ask"] is not None else []):
            if not n or n in names:
                refuse(a["id"], f"Action \"{a['id']}\" gives its button the name \"{n}\", which is empty or another button's.")
            names.add(n)
        rows_out.append(a)

    if out:
        return None, out

    screen_lines = []
    for i in infos:
        s = i["screen"]
        kind = "null" if s["kind"] is None else sq(s["kind"].rsplit(".", 1)[-1])
        screen_lines.append(
            f"  {{ screen: {sq(s['id'])}, view: {sq(i['view'])}, kind: {kind}, route: {sq(s['route'])}, "
            f"auth: {sq(s['auth'] or 'none')}, title: {'null' if i['title'] is None else _js_parts(i['title'])}, "
            f"onEnter: {_js_list(s['on_enter'])}, signIn: {'true' if s['sign_in'] else 'false'} }},")
    nav_lines = [
        f"  {{ screen: {sq(n['screen'])}, href: {sq(n['href'])}, label: {sq(n['label'])}, order: {_number(n['order'])}, "
        f"area: {sq(n['area'])}, visibleTo: {sq(n['visible_to'])}, current: {_js_list(n['current'])} }},"
        for n in navs]
    row_lines = [
        f"  {{ action: {sq(r['id'])}, screen: {sq(r['screen'])}, name: {sq(r['ui_name'])}, "
        f"ask: {'null' if r['ui_ask'] is None else sq(r['ui_ask'])}, marker: {sq(r['ui_marker'])}, "
        f"rowKey: {sq(r['ui_row_key'])}, labelKey: {sq(r['ui_label_key'])}, confirm: {'true' if r['confirm'] is not None else 'false'} }},"
        for r in rows_out]
    sign_in = sign_ins[0] if sign_ins else None
    js = (SCREENS_JS
          .replace("@@SCREENS@@", _rows(screen_lines))
          .replace("@@NAVIGATION@@", _rows(nav_lines))
          .replace("@@ROWS@@", _rows(row_lines))
          .replace("@@SIGN_IN_SCREEN@@", "null" if sign_in is None else sq(sign_in["screen"]["id"]))
          .replace("@@SIGN_IN_PATH@@", "null" if sign_in is None else sq(sign_in["screen"]["route"])))

    views_rs = []
    for i in infos:
        if i["title"] is None:
            title = "None"
        else:
            title = "Some(&[" + ", ".join(
                f"TitlePart::Text({rs(p[1])})" if p[0] == "text" else f"TitlePart::Path({_rs_list(p[1])})"
                for p in i["title"]) + "])"
        outputs = "".join(
            "            ViewOutput { output: %s, kind: %s, from: %s, args: &[%s] },\n" % (
                rs(o["output"]), rs(o["kind"]), rs(o["from"]),
                ", ".join(f"({rs(n)}, {rs(v)})" for n, v in o["args"]))
            for o in i["outputs"])
        views_rs.append(
            f"    ViewInfo {{\n        view: {rs(i['view'])},\n        title: {title},\n        outputs: &[\n{outputs}        ],\n    }},\n")
    return (js, SCREENS_RS.replace("@@VIEWS@@", "".join(views_rs))), []
