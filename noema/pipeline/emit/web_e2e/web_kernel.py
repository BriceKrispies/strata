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
