#!/usr/bin/env python3
"""Strata spec behaviour-model sections -> Noema language (.nl), WG-6894.

Input: strata-spec-full.json (sections scenarios, faults, failureModes,
faultModels, uiScenarios, imports). Output, written next to this file:

  strata-scenarios.nl   module strata.types - typed ADTs (below)
  census.txt            per-section counts, nested-shape census,
                        typed / fallback / refused accounting

This module is importable (build_registry / validate_* / emit / census_text);
running it as __main__ is the census mode: it re-derives every count below
from the dump, validates every item of the six sections against the schema,
writes strata-scenarios.nl and census.txt, and prints a summary.

Naming (brief): module strata.types; $SpecScenario, $SpecFault,
$SpecFailureMode, $SpecFaultModel, $SpecUiScenario, $SpecImport plus
Spec-prefixed nested types. The Spec prefix is load-bearing: $Scenario
already exists in strata-types.nl (the simulation-engine scenario type of
the spec `types` section, converted by convert.py), and $RunScenarioRequest
in work/boundary refers to that engine type, not to these spec scenarios.
Taken names were checked against strata-types.nl, work/boundary/*.nl and
work/behaviors/*.nl (see census.txt); no Spec* name collides.

Design decisions (each flagged where the coordinator may flip it):

1. ITEMS ARE VALIDATED, TYPES ARE EMITTED. Like work/boundary (records/
   contracts), this emits type definitions + doc notes only - no per-item
   instances and no entity decls. Per-item data already sits in
   work/specstore/seed-specstore.nl as note(JSON) objects strata.spec.<id>
   for all 1991 ids of these sections; seeding typed values from these
   types is integration work (see the report's integration notes). An item
   that does not fit its schema is REFUSED in census.txt, never approximated.

2. CROSS-REFERENCE ID STRINGS STAY str (documented per field in census.txt):
   scenario behaviors/faults/faultModel/workloads/premises/step.event,
   fault transition/event/realises/behavior/notify, failureMode target
   (mixed component/event/actor ids, 27 distinct), rate.source, bound.source,
   faultModel environment/modes, uiScenario verifies/browsers, import
   bind.to and bind element/event heads. They name objects of other
   sections/stores; typing them here would invent id types specc does not
   have for these sections.

3. CLOSED VOCABULARIES BECOME ENUM ADTs (values computed from the dump,
   first-appearance order): SpecFaultKind (10), SpecFailureModeKind (11),
   SpecFailureModeScope (4; reused for SpecFaultModelBound.scope - same
   scope vocabulary, corpus values {zone}), SpecFailureModelling (2,
   spellings exercised/not-modelled - Exegra's words), SpecRatePer (6),
   SpecTimeUnit (2), SpecImportLibrary (2). Single-valued string fields
   stay str (scenario output='metrics' x12, seed='4741' x12, tags=
   'generated-coverage' x15, routes.by='key' x253, rate.source=
   'a-planning-rates' x67): a one-variant enum carries no information the
   str does not, and these read as data, not vocabulary. horizon/stopAt
   stay str ('<n> <unit>' text, 13/3 occurrences; census records the
   distinct texts).

4. SCENARIO/FAULT PAYLOADS: `option(map(str, adt(strata.types.Value, [])))`.
   Evidence (census.txt): payload values in the corpus are only str/int/
   bool scalars (2716 scenario-step values + 104 fault values, 0 nested),
   which the existing $Value union (Str/Int(i64)/Bool/...) covers exactly;
   payload key sets are heterogeneous across the corpus (203 distinct
   scenario-step shapes + 43 fault shapes, 206 combined, for 1750 + 64
   payloads) because the keys are the referenced event's payload fields -
   per event the shape is constant (0 of 654 step events ever takes two
   payload shapes, absence included). A single Step/Fault ADT cannot index
   a payload variant by its string event reference, and the per-event
   payload ADTs already exist (work/behaviors strata-events.nl
   $<Event>Payload); the Value map is the same encoding the spec's own
   engine type uses (types section: scenario.schedule/faults are
   value-maps). This is a typed generic map, NOT a JSON-text str wrapper;
   it is counted in census.txt as the payload fields' fallback, with the
   shape evidence. 31 step events are import-library events
   (cellsq__/cellpg__/ctlpg__ heads, from the imports section) with no
   events-section entry; their payloads fit the same map.

5. UI STEPS ARE A VERB UNION. Each uiScenario step is a single-key object
   {verb: payload}; $SpecUiStep has one variant per verb (38), fields
   inline on the variant, snake() naming verbatim (camelCase spec fields
   stay camelCase: namePattern, timeoutMs, ...). Regular sub-objects are
   typed: SpecUiLocator {role, name?, namePattern?} (the within/element/
   a/b objects: exactly 3 shapes in 99 occurrences, unified by optionals;
   name/namePattern are never both present - not enforced by the type),
   SpecUiCookieAttributes (2 occurrences, one field set modulo hostPrefix),
   SpecUiClickItem {title} (4/4), SpecUiViewport {width,height} (1/1).
   Open-key string maps stay typed maps: goto/expectScreen params
   (map(str,str); keys slug|q by screen), apiCall headers and capture
   (map(str,str); all values str), expectLog.fields (map(str,str)).
   Genuinely heterogeneous nested JSON falls back to the typed $Json ADT
   as map(str, $Json): apiCall.body (74 occurrences, 30 top-level key
   shapes / 38 deep shapes incl. nested fields/Operations, empty {} x7)
   and apiCall.expectJson (32 occurrences, 12 shapes; dotted-path keys,
   scalar/list/null values).
   Per-verb field correlations the optionals flatten (fill by form+field
   vs by role+name, 110 vs 1; expectText text xor pattern) are recorded
   in census.txt, not enforced.

6. FAULT KIND/FIELD CORRELATION IS DOCUMENTED, NOT ENCODED. Census shows
   clean profiles per kind (enable/disable-transition carry transition;
   inject-event carries at+event; delay/duplicate carry by+event(+occurrence);
   pause-instance carries behavior+instance+window; crash-instance carries
   at+behavior+instance(+restartAfter/notify); retry-event carries
   attempts+event). One $SpecFault with optionals mirrors the spec JSON
   field-for-field; a per-kind union would be a second schema specc/
   Exegra does not state. The profile table is in census.txt.

7. IMPORT BINDS ARE A UNION: SpecImportBind :: Element(element,to,note)
   | Event(event,to,note) - exactly one of element/event in all 10 binds.

8. DERIVES follow convert.py's able logic locally (greatest fixpoint;
   ty_able semantics: bytes not able, list/set/option/map recurse, named
   spec types via convert.py's EQ_ABLE/CMP_ABLE tables, falling back to
   the derive actually emitted in strata-types.nl - $Value and $Json both
   carry [eq, cmp] there). Local Spec* types are fixed-pointed over
   themselves. (work/behaviors excluded map/set/json from able-ness in its
   local recomputation; convert.py itself derives map-containing types -
   $ViewData, $Json - so this module follows convert.py as briefed.)

9. INT WIDTHS: snapshot ints that are >= 0 across the corpus become u64
   (step at/on/until tick counts, occurrence/by/attempts/instance/
   restartAfter, maxSteps, rate value, maxConcurrent, UI count/level/
   timeoutMs/forMs/atLeast/expectStatus/width/height). Payload ints go
   through $Value.Int(i64) (one negative corpus value: limit=-1).

Refusals: every item is validated against its schema (allowed keys,
required keys, value types, enum membership, payload scalar-ness);
failures are named (unknown-field-*, missing-field-*, bad-enum-*,
payload-nested-value, ...) and listed per section in census.txt.
Schema drift between the hardcoded field tables and the dump (a verb or
enum value the tables do not know) is a build-time Refuse, not an item
refusal - it means this converter's census is stale.
"""
import collections
import json
import pathlib
import re
import sys

import pathlib as _pl; sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))  # pipeline root (strata_paths)
import convert as C  # parse_ty, render_ty, pascal, snake, nl_str, TYPES, EQ_ABLE, CMP_ABLE, ty_able, Refuse

from strata_paths import FULL as FULL_DUMP, OUT_ROOT, SPEC_FRAGMENTS_DIR, first_existing
OUT = OUT_ROOT / "work" / "scenarios"
SEED_NL = OUT_ROOT / "work" / "specstore" / "seed-specstore.nl"
_bound = sorted((OUT_ROOT / "work" / "boundary").glob("*.nl")) or [SPEC_FRAGMENTS_DIR / n for n in ("02-records.nl", "03-contract-types.nl")]
_behav = sorted((OUT_ROOT / "work" / "behaviors").glob("*.nl")) or [SPEC_FRAGMENTS_DIR / n for n in ("04-events.nl", "05-machines.nl")]
EXISTING_NL = [first_existing([OUT_ROOT / "strata-types.nl", SPEC_FRAGMENTS_DIR / "01-types.nl"])] + _bound + _behav

SECTIONS = ["scenarios", "faults", "failureModes", "faultModels", "uiScenarios", "imports"]

# ---------- local type tuples (convert.py tuples + namednew for Spec*) ----------
S = ("b", "string")
U64 = ("b", "u64")
BOOL = ("b", "bool")
JSON_TY = ("b", "json")            # renders adt(strata.types.Json, [])
VALUE_TY = ("named", "value")      # renders adt(strata.types.Value, [])


def OPT(t):
    return ("option", t)


def ARR(t):
    return ("list", t)


def MAPT(k, v):
    return ("map", k, v)


def NEW(name):
    return ("namednew", name)


def render_local(ty):
    if ty[0] == "namednew":
        return f"adt(strata.types.{ty[1]}, [])"
    if ty[0] == "list":
        return f"array({render_local(ty[1])})"
    if ty[0] in ("set", "option"):
        return f"{ty[0]}({render_local(ty[1])})"
    if ty[0] == "map":
        return f"map({render_local(ty[1])}, {render_local(ty[2])})"
    return C.render_ty(ty)


def doc_str(s):
    """nl_str for doc text: sanitize stray control chars (behaviors precedent)."""
    s = "".join(ch if (ch in "\n\t" or ord(ch) >= 0x20) else " " for ch in str(s))
    return C.nl_str(s)


def doc_note(subject, text):
    return f"note ${subject} :: doc({doc_str(text)})."


def is_u64(v):
    return isinstance(v, int) and not isinstance(v, bool) and 0 <= v < 2**64


def is_i64(v):
    return isinstance(v, int) and not isinstance(v, bool) and -(2**63) <= v < 2**63


def check_payload(p, where):
    """Scenario/fault payload: dict str -> scalar str/int/bool (fits $Value)."""
    if not isinstance(p, dict):
        raise C.Refuse(f"payload-not-object-{where}")
    for k, v in p.items():
        if not isinstance(k, str):
            raise C.Refuse(f"payload-key-not-str-{where}")
        if isinstance(v, bool) or isinstance(v, str):
            continue
        if is_i64(v):
            continue
        raise C.Refuse(f"payload-value-not-scalar-{where}.{k}={type(v).__name__}")


def require_keys(item, allowed, required, where):
    keys = set(item)
    extra = keys - set(allowed)
    if extra:
        raise C.Refuse(f"unknown-field-{where}:{sorted(extra)[0]}")
    for r in required:
        if r not in item:
            raise C.Refuse(f"missing-field-{where}:{r}")


def expect_str(v, where):
    if not isinstance(v, str):
        raise C.Refuse(f"bad-str-{where}")


def expect_str_list(v, where):
    if not isinstance(v, list) or any(not isinstance(x, str) for x in v):
        raise C.Refuse(f"bad-str-list-{where}")


def expect_u64(v, where):
    if not is_u64(v):
        raise C.Refuse(f"bad-u64-{where}={v!r}")


def expect_bool(v, where):
    if not isinstance(v, bool):
        raise C.Refuse(f"bad-bool-{where}")


def expect_str_map(v, where):
    if not isinstance(v, dict) or any(not isinstance(x, str) for x in v.values()):
        raise C.Refuse(f"bad-str-map-{where}")


def expect_json_map(v, where):
    if not isinstance(v, dict):
        raise C.Refuse(f"bad-json-object-{where}")


def type_check(v, kind, where):
    if kind == "str":
        expect_str(v, where)
    elif kind == "u64":
        expect_u64(v, where)
    elif kind == "bool":
        expect_bool(v, where)
    elif kind == "str_list":
        expect_str_list(v, where)
    elif kind == "str_map":
        expect_str_map(v, where)
    elif kind == "json_map":
        expect_json_map(v, where)
    elif kind == "locator":
        validate_locator(v, where)
    elif kind == "cookie_attrs":
        validate_cookie_attrs(v, where)
    elif kind == "click_item":
        validate_click_item(v, where)
    else:  # pragma: no cover - schema bug
        raise AssertionError(kind)


# ---------- enum vocabularies (computed from the dump, first-appearance order) ----------

def enum_values(items, field):
    seen = []
    for it in items:
        v = it.get(field)
        if isinstance(v, str) and v not in seen:
            seen.append(v)
    return seen


def pascal_ctor(v):
    p = C.pascal(v)
    if not p or not p[0].isalpha():
        raise C.Refuse(f"bad-enum-variant-{v!r}")
    return p


# ---------- registry ----------

class Registry:
    """Ordered Spec* type registry: name -> (variants, doc).
    variants: [(ctor, [(field, ty), ...]), ...]"""

    def __init__(self):
        self.order = []
        self.variants = {}
        self.docs = {}

    def add(self, name, variants, doc):
        if name in self.variants:
            raise C.Refuse(f"dup-type-{name}")
        self.order.append(name)
        self.variants[name] = variants
        self.docs[name] = doc

    def enum(self, name, values, doc):
        ctors = []
        seen = set()
        for v in values:
            c = pascal_ctor(v)
            if c in seen:
                raise C.Refuse(f"dup-enum-variant-{name}-{c}")
            seen.add(c)
            ctors.append((c, []))
        self.add(name, ctors, doc)


def validate_locator(v, where):
    if not isinstance(v, dict):
        raise C.Refuse(f"locator-not-object-{where}")
    require_keys(v, {"role", "name", "namePattern"}, {"role"}, where)
    expect_str(v["role"], f"{where}.role")
    for k in ("name", "namePattern"):
        if k in v:
            expect_str(v[k], f"{where}.{k}")


def validate_cookie_attrs(v, where):
    if not isinstance(v, dict):
        raise C.Refuse(f"cookie-attrs-not-object-{where}")
    require_keys(v, {"httpOnly", "secure", "sameSite", "path", "hostPrefix"},
                 {"httpOnly", "secure", "sameSite", "path"}, where)
    expect_bool(v["httpOnly"], f"{where}.httpOnly")
    expect_bool(v["secure"], f"{where}.secure")
    expect_str(v["sameSite"], f"{where}.sameSite")
    expect_str(v["path"], f"{where}.path")
    if "hostPrefix" in v:
        expect_bool(v["hostPrefix"], f"{where}.hostPrefix")


def validate_click_item(v, where):
    if not isinstance(v, dict):
        raise C.Refuse(f"click-item-not-object-{where}")
    require_keys(v, {"title"}, {"title"}, where)
    expect_str(v["title"], f"{where}.title")


# UI verb payload schema: verb -> [(json_key, nl_field, kind, required)]
# kind: str | u64 | bool | str_list | str_map | json_map | locator | cookie_attrs | click_item
# Scalar-payload verbs use the single pseudo-field (None, "value", kind, True).
VERB_FIELDS = {
    "goto": [("screen", "screen", "str", True), ("params", "params", "str_map", False),
             ("host", "host", "str", False)],
    "gotoPath": [("path", "path", "str", True)],
    "expectScreen": [("screen", "screen", "str", True), ("params", "params", "str_map", True)],
    "fill": [("form", "form", "str", False), ("field", "field", "str", False),
             ("role", "role", "str", False), ("name", "name", "str", False),
             ("value", "value", "str", True)],
    "click": [("role", "role", "str", True), ("name", "name", "str", False),
              ("namePattern", "namePattern", "str", False), ("within", "within", "locator", False)],
    "focus": [("role", "role", "str", True), ("name", "name", "str", True)],
    "submit": [("form", "form", "str", True)],
    "switchBrowser": [(None, "value", "str", True)],
    "press": [(None, "value", "str", True)],
    "mark": [(None, "value", "str", True)],
    "recordRequests": [(None, "value", "str", True)],
    "expectNoReload": [(None, "value", "str", True)],
    "expectStatus": [(None, "value", "u64", True)],
    "back": [],
    "reload": [],
    "goOffline": [],
    "goOnline": [],
    "axeScan": [],
    "expectNoOverflow": [],
    "expectTitle": [("text", "text", "str", True)],
    "expectText": [("text", "text", "str", False), ("pattern", "pattern", "str", False),
                   ("within", "within", "locator", False), ("timeoutMs", "timeoutMs", "u64", False)],
    "expectNoText": [("text", "text", "str", True)],
    "expectRole": [("role", "role", "str", True), ("name", "name", "str", False),
                   ("namePattern", "namePattern", "str", False), ("level", "level", "u64", False),
                   ("state", "state", "str", False), ("within", "within", "locator", False),
                   ("timeoutMs", "timeoutMs", "u64", False)],
    "expectCount": [("role", "role", "str", True), ("count", "count", "u64", True),
                    ("level", "level", "u64", False), ("name", "name", "str", False),
                    ("namePattern", "namePattern", "str", False), ("within", "within", "locator", False)],
    "expectAttribute": [("attribute", "attribute", "str", True), ("value", "value", "str", False),
                        ("pattern", "pattern", "str", False), ("role", "role", "str", False),
                        ("name", "name", "str", False), ("timeoutMs", "timeoutMs", "u64", False)],
    "expectCookie": [("name", "name", "str", True), ("absent", "absent", "bool", False),
                     ("attributes", "attributes", "cookie_attrs", False)],
    "setCookie": [("name", "name", "str", True), ("value", "value", "str", True),
                  ("host", "host", "str", True), ("attributes", "attributes", "cookie_attrs", True)],
    "capture": [("name", "name", "str", True), ("from", "from", "str", True),
                ("cookie", "cookie", "str", False), ("element", "element", "locator", False)],
    "clickAction": [("action", "action", "str", True), ("item", "item", "click_item", False),
                    ("confirm", "confirm", "bool", False)],
    "expectLog": [("service", "service", "str", True), ("event", "event", "str", True),
                  ("fields", "fields", "str_map", True)],
    "expectRequests": [("log", "log", "str", True), ("to", "to", "str", True),
                       ("atLeast", "atLeast", "u64", False), ("fromWorker", "fromWorker", "bool", False),
                       ("only", "only", "bool", False)],
    "expectNoRequest": [("log", "log", "str", True), ("path", "path", "str", True)],
    "emulate": [("colorScheme", "colorScheme", "str", False), ("mobile", "mobile", "bool", False),
                ("touch", "touch", "bool", False)],
    "waitFor": [("event", "event", "str", True)],
    "logScan": [("forbid", "forbid", "str_list", True)],
    "expectBeside": [("a", "a", "locator", True), ("b", "b", "locator", True),
                     ("side", "side", "str", True)],
    "expectNoEvent": [("event", "event", "str", True), ("forMs", "forMs", "u64", True)],
    "apiCall": [("method", "method", "str", True), ("path", "path", "str", True),
                ("as", "as", "str", False), ("anonymous", "anonymous", "bool", False),
                ("host", "host", "str", False), ("headers", "headers", "str_map", False),
                ("body", "body", "json_map", False), ("expectStatus", "expectStatus", "u64", False),
                ("expectJson", "expectJson", "json_map", False),
                ("expectBodyIncludes", "expectBodyIncludes", "str_list", False),
                ("expectBodyExcludes", "expectBodyExcludes", "str_list", False),
                ("capture", "capture", "str_map", False)],
}

KIND_TY = {
    "str": S, "u64": U64, "bool": BOOL,
    "str_list": ARR(S), "str_map": MAPT(S, S), "json_map": MAPT(S, JSON_TY),
    "locator": NEW("SpecUiLocator"), "cookie_attrs": NEW("SpecUiCookieAttributes"),
    "click_item": NEW("SpecUiClickItem"),
}


def verb_order(d):
    seen = []
    for u in d.get("uiScenarios") or []:
        for st in u.get("steps") or []:
            if isinstance(st, dict) and len(st) == 1:
                v = next(iter(st))
                if v not in seen:
                    seen.append(v)
    return seen


def build_registry(d):
    reg = Registry()

    # ----- enums (computed vocabularies) -----
    reg.enum("SpecTimeUnit", enum_values(d["scenarios"], "timeUnit"),
             "scenarios.timeUnit vocabulary (ms|us in this dump); ticks are logical "
             "time (specifications/README.md Behaviour models: Ticks).")
    reg.enum("SpecFaultKind", enum_values(d["faults"], "kind"),
             "faults.kind vocabulary; per-kind field profiles are in census.txt "
             "(decision 6 of convert_scenarios.py).")
    reg.enum("SpecFailureModeKind", enum_values(d["failureModes"], "kind"),
             "failureModes.kind vocabulary.")
    reg.enum("SpecFailureModeScope", enum_values(d["failureModes"], "scope"),
             "failureModes.scope vocabulary; reused for SpecFaultModelBound.scope "
             "(same scope words; bounds corpus value is zone only).")
    reg.enum("SpecFailureModelling", enum_values(d["failureModes"], "modelling"),
             "failureModes.modelling vocabulary: exercised = a scenario fault "
             "realises the mode (README Behaviour models); not-modelled carries "
             "a modellingNote saying what answers it instead.")
    reg.enum("SpecRatePer", enum_values([f["rate"] for f in d["failureModes"]], "per"),
             "failureModes.rate.per vocabulary (planning-estimate rates, assumption "
             "a-planning-rates).")
    reg.enum("SpecImportLibrary", enum_values(d["imports"], "library"),
             "imports.library vocabulary (external engines bound by imports.bind).")

    # ----- scenarios -----
    reg.add("SpecScenarioStep", [("SpecScenarioStep", [
        ("at", U64), ("event", S),
        ("payload", OPT(MAPT(S, VALUE_TY))), ("note", OPT(S)),
    ])],
        "scenarios.steps[] element: at = tick (logical time), event = events-section "
        "id (str cross-ref), payload = the event's payload fields as a $Value map "
        "(decision 4: 203 distinct key shapes corpus-wide, constant per event; "
        "values are str/int/bool scalars only), note = free text where present.")
    reg.add("SpecScenarioRoute", [("SpecScenarioRoute", [
        ("event", S), ("behavior", S), ("by", S), ("field", S),
    ])],
        "scenarios.routes[] element (253/253 one shape): routes a step event to a "
        "behavior payload field by key (by='key' in this dump); all four are str "
        "cross-references/keys.")
    reg.add("SpecScenarioMetrics", [("SpecScenarioMetrics", [
        ("quantiles", ARR(S)),
    ])],
        "scenarios.metrics (12 perf scenarios): quantile labels as written "
        "(['0.5','0.9','0.99'] in every occurrence).")
    reg.add("SpecScenario", [("SpecScenario", [
        ("id", S), ("name", S), ("description", OPT(S)),
        ("behaviors", ARR(S)), ("steps", ARR(NEW("SpecScenarioStep"))),
        ("faults", OPT(ARR(S))), ("faultModel", OPT(S)),
        ("timeUnit", OPT(NEW("SpecTimeUnit"))), ("routes", OPT(ARR(NEW("SpecScenarioRoute")))),
        ("tags", OPT(ARR(S))), ("horizon", OPT(S)), ("workloads", OPT(ARR(S))),
        ("seed", OPT(S)), ("maxSteps", OPT(U64)), ("output", OPT(S)),
        ("metrics", OPT(NEW("SpecScenarioMetrics"))), ("stopAt", OPT(S)),
        ("premises", OPT(ARR(S))),
    ])],
        "scenarios[] item (957): a runnable behaviour-model scenario - behaviors "
        "(str cross-refs) driven by timed event steps, optionally with fault ids, "
        "a faultModel id, routes and perf-only fields (timeUnit/horizon/workloads/"
        "seed/maxSteps/output/metrics/stopAt, the perf-* scenarios). faults/"
        "faultModel/workloads are str cross-references to the faults/faultModels/"
        "workloads sections; premises are assumption ids. Not the simulation-engine "
        "$Scenario of the types section (see module docstring).")

    # ----- faults -----
    reg.add("SpecFaultWindow", [("SpecFaultWindow", [("at", U64), ("until", U64)])],
            "faults.window (4 pause-instance faults, one shape): tick window "
            "[at, until) during which the instance is paused.")
    reg.add("SpecFault", [("SpecFault", [
        ("id", S), ("name", S), ("kind", NEW("SpecFaultKind")), ("description", S),
        ("transition", OPT(S)), ("event", OPT(S)), ("at", OPT(U64)),
        ("realises", OPT(S)), ("payload", OPT(MAPT(S, VALUE_TY))),
        ("occurrence", OPT(U64)), ("by", OPT(U64)), ("behavior", OPT(S)),
        ("instance", OPT(U64)), ("attempts", OPT(U64)),
        ("window", OPT(NEW("SpecFaultWindow"))), ("restartAfter", OPT(U64)),
        ("notify", OPT(S)),
    ])],
        "faults[] item (911): one fault injection Exegra can apply to a scenario. "
        "kind selects the profile (census.txt decision 6): enable/disable-transition "
        "carry transition; inject-event carries at+event(+payload); delay/drop/"
        "duplicate-event carry event(+by/occurrence); pause-instance carries "
        "behavior+instance+window; crash-instance at+behavior+instance; retry-event "
        "attempts+event. transition/event/behavior/notify/realises are str "
        "cross-references (realises names a failureModes id). payload is a $Value "
        "map as in SpecScenarioStep (43 shapes, 64 occurrences, values scalar).")

    # ----- failure modes -----
    reg.add("SpecFailureModeRate", [("SpecFailureModeRate", [
        ("value", U64), ("per", NEW("SpecRatePer")), ("source", S),
    ])],
        "failureModes.rate (67/67 one shape): planning-estimate rate value per "
        "SpecRatePer, source = assumption id (str cross-ref; a-planning-rates "
        "in this dump).")
    reg.add("SpecFailureMode", [("SpecFailureMode", [
        ("id", S), ("name", S), ("kind", NEW("SpecFailureModeKind")), ("target", S),
        ("scope", NEW("SpecFailureModeScope")), ("rate", NEW("SpecFailureModeRate")),
        ("description", S), ("modelling", NEW("SpecFailureModelling")),
        ("modellingNote", OPT(S)),
    ])],
        "failureModes[] item (67): a failure the design must survive, with planning "
        "rate and modelling status. target is a str cross-reference (27 distinct "
        "values naming components, events and actors heterogeneously in this dump).")

    # ----- fault models -----
    reg.add("SpecFaultModelBound", [("SpecFaultModelBound", [
        ("scope", NEW("SpecFailureModeScope")), ("maxConcurrent", U64), ("source", S),
    ])],
        "faultModels.bounds[] element (3/3 one shape): at most maxConcurrent modes "
        "of this scope exercised at once; source = decision id (str cross-ref).")
    reg.add("SpecFaultModel", [("SpecFaultModel", [
        ("id", S), ("name", S), ("environment", S), ("description", S),
        ("modes", ARR(S)), ("bounds", OPT(ARR(NEW("SpecFaultModelBound")))),
    ])],
        "faultModels[] item (5): a named set of failureModes ids (modes, str "
        "cross-refs) for one environment (str cross-ref), with optional "
        "concurrency bounds.")

    # ----- ui scenarios -----
    reg.add("SpecUiLocator", [("SpecUiLocator", [
        ("role", S), ("name", OPT(S)), ("namePattern", OPT(S)),
    ])],
        "UI element locator (within/element/a/b objects, 99 occurrences): role is "
        "required; exactly 3 shapes occur - {role}, {role,name}, {role,namePattern} "
        "- unified here by optionals (name and namePattern never co-occur).")
    reg.add("SpecUiCookieAttributes", [("SpecUiCookieAttributes", [
        ("httpOnly", BOOL), ("secure", BOOL), ("sameSite", S), ("path", S),
        ("hostPrefix", OPT(BOOL)),
    ])],
        "Cookie attributes object (expectCookie x1, setCookie x1): httpOnly/secure/"
        "sameSite/path in both; hostPrefix only in the expectCookie occurrence.")
    reg.add("SpecUiClickItem", [("SpecUiClickItem", [("title", S)])],
            "clickAction.item (4/4 one shape): the desk item acted on, by title.")
    reg.add("SpecUiViewport", [("SpecUiViewport", [("width", U64), ("height", U64)])],
            "uiScenarios.viewport (1 occurrence, ui-phone-layout).")

    verbs = verb_order(d)
    unknown_verbs = [v for v in verbs if v not in VERB_FIELDS]
    missing_verbs = [v for v in VERB_FIELDS if v not in verbs]
    if unknown_verbs or missing_verbs:
        raise C.Refuse(f"ui-verb-schema-drift unknown={unknown_verbs} missing={missing_verbs}")
    variants = []
    seen_ctors = set()
    for verb in verbs:
        ctor = pascal_ctor(verb)
        if ctor in seen_ctors:
            raise C.Refuse(f"ui-variant-collision-{ctor}")
        seen_ctors.add(ctor)
        fields = []
        for (jk, nl, kind, req) in VERB_FIELDS[verb]:
            ty = KIND_TY[kind]
            fields.append((nl, ty if req else OPT(ty)))
        variants.append((ctor, fields))
    reg.add("SpecUiStep", variants,
            "uiScenarios.steps[] element (935 steps): a single-key {verb: payload} "
            "object in the dump, one variant per verb (38 verbs, first-appearance "
            "order). Scalar payloads ride on field `value`; empty-object payloads "
            "(back/reload/goOffline/goOnline/axeScan/expectNoOverflow) are "
            "zero-field variants. apiCall.body/expectJson are the $Json fallback "
            "(decision 5); everything else is typed inline or via SpecUiLocator/"
            "SpecUiCookieAttributes/SpecUiClickItem.")
    reg.add("SpecUiScenario", [("SpecUiScenario", [
        ("id", S), ("name", S), ("description", S),
        ("steps", ARR(NEW("SpecUiStep"))), ("verifies", OPT(ARR(S))),
        ("browsers", OPT(ARR(S))), ("viewport", OPT(NEW("SpecUiViewport"))),
    ])],
        "uiScenarios[] item (46): a browser journey (Exegra UI scenario) - verb "
        "steps, optionally verifying requirement/claim ids (verifies, str "
        "cross-refs), named browser contexts (browsers, str) and a viewport.")

    # ----- imports -----
    reg.add("SpecImportVersions", [("SpecImportVersions", [("min", S), ("below", S)])],
            "imports.versions (5/5 one shape): version range as written "
            "(min inclusive, below exclusive; '2.0.0'/'3.0.0' in this dump).")
    reg.add("SpecImportBind", [
        ("Element", [("element", S), ("to", S), ("note", S)]),
        ("Event", [("event", S), ("to", S), ("note", S)]),
    ],
        "imports.bind[] element (10): binds one library element or event (str "
        "cross-ref into the library, e.g. sqlite__database) to a spec object "
        "(to, str cross-ref) with a note. Exactly one of element/event per bind.")
    reg.add("SpecImport", [("SpecImport", [
        ("id", S), ("library", NEW("SpecImportLibrary")), ("as", S),
        ("versions", NEW("SpecImportVersions")), ("description", S),
        ("bind", ARR(NEW("SpecImportBind"))),
    ])],
        "imports[] item (5): an external library bound into the spec under the "
        "alias `as` (str; cellsq/cellpg/... prefixes are the __ event heads seen "
        "in scenario steps), with a version range and element/event binds.")

    return reg


# ---------- derives (convert.py able logic, applied locally) ----------

def _strata_types_derives():
    """{$Name: (eq, cmp)} parsed from the already-emitted strata-types.nl."""
    out = {}
    p = EXISTING_NL[0]
    if not p.exists():
        return out
    for m in re.finditer(r"^derive \$(\w+) :: \[([^\]]*)\]\.", p.read_text(encoding="utf-8"), re.M):
        ders = [x.strip() for x in m.group(2).split(",") if x.strip()]
        out[m.group(1)] = ("eq" in ders, "cmp" in ders)
    return out


def able_tables(reg):
    """(EQ, CMP) greatest-fixpoint tables over reg types, convert.py rules:
    a type is able iff every field type is able; bytes fields are not able;
    named spec types consult convert.py's tables, then the derives already
    emitted in strata-types.nl (for ids the small dump lacks)."""
    emitted = _strata_types_derives()

    def existing(spec_id, cmp_):
        table = C.CMP_ABLE if cmp_ else C.EQ_ABLE
        if spec_id in table:
            return bool(table[spec_id])
        d = emitted.get(C.pascal(spec_id))
        if d is not None:
            return d[1] if cmp_ else d[0]
        return False

    def fixpoint(cmp_):
        table = {n: True for n in reg.order}

        def ok(ty):
            k = ty[0]
            if k == "b":
                return ty[1] != "bytes"
            if k == "unit":
                return True
            if k in ("list", "set", "option"):
                return ok(ty[1])
            if k == "map":
                return ok(ty[1]) and ok(ty[2])
            if k == "named":
                return existing(ty[1], cmp_)
            if k == "namednew":
                return table.get(ty[1], False)
            return False

        changed = True
        while changed:
            changed = False
            for n in reg.order:
                if not table[n]:
                    continue
                for _ctor, fields in reg.variants[n]:
                    if any(not ok(t) for _f, t in fields):
                        table[n] = False
                        changed = True
                        break
        return table

    return fixpoint(False), fixpoint(True)


# ---------- emission ----------

def ctor_text(ctor, fields):
    if fields:
        inner = ", ".join(f"{C.snake(fn)}: {render_local(t)}" for fn, t in fields)
        return f"{ctor}({inner})"
    return f"{ctor}()"


def emit(reg):
    eq, cmp_ = able_tables(reg)
    blocks = []
    for name in reg.order:
        variants = reg.variants[name]
        head = " | ".join(ctor_text(c, f) for c, f in variants)
        lines = [f"type ${name} :: {head}."]
        ders = []
        if eq.get(name):
            ders.append("eq")
        if cmp_.get(name):
            ders.append("cmp")
        if ders:
            lines.append(f"derive ${name} :: [{', '.join(ders)}].")
        lines.append(doc_note(name, reg.docs[name]))
        blocks.append("\n".join(lines))
    return "module strata.types.\n\n" + "\n\n".join(blocks) + "\n", eq, cmp_


def existing_type_names():
    names = {}
    for p in EXISTING_NL:
        if not p.exists():
            continue
        for m in re.finditer(r"^type \$(\w+)", p.read_text(encoding="utf-8", errors="replace"), re.M):
            names.setdefault(m.group(1), str(p))
    return names


# ---------- per-item validation (schema fit; refusal reasons) ----------

SCENARIO_ALLOWED = {"id", "name", "description", "behaviors", "steps", "faults",
                    "faultModel", "timeUnit", "routes", "tags", "horizon", "workloads",
                    "seed", "maxSteps", "output", "metrics", "stopAt", "premises"}
FAULT_ALLOWED = {"id", "name", "kind", "description", "transition", "event", "at",
                 "realises", "payload", "occurrence", "by", "behavior", "instance",
                 "attempts", "window", "restartAfter", "notify"}


def validate_scenario(s, time_units):
    w = f"scenario-{s.get('id')}"
    require_keys(s, SCENARIO_ALLOWED, {"id", "name", "behaviors", "steps"}, w)
    expect_str(s["id"], f"{w}.id"); expect_str(s["name"], f"{w}.name")
    if "description" in s: expect_str(s["description"], f"{w}.description")
    expect_str_list(s["behaviors"], f"{w}.behaviors")
    if not isinstance(s["steps"], list):
        raise C.Refuse(f"bad-steps-{w}")
    for i, st in enumerate(s["steps"]):
        sw = f"{w}.steps[{i}]"
        if not isinstance(st, dict):
            raise C.Refuse(f"step-not-object-{sw}")
        require_keys(st, {"at", "event", "payload", "note"}, {"at", "event"}, sw)
        expect_u64(st["at"], f"{sw}.at"); expect_str(st["event"], f"{sw}.event")
        if "payload" in st: check_payload(st["payload"], sw)
        if "note" in st: expect_str(st["note"], f"{sw}.note")
    for k in ("faults", "tags", "workloads", "premises"):
        if k in s: expect_str_list(s[k], f"{w}.{k}")
    for k in ("faultModel", "horizon", "seed", "output", "stopAt", "description"):
        if k in s: expect_str(s[k], f"{w}.{k}")
    if "timeUnit" in s and s["timeUnit"] not in time_units:
        raise C.Refuse(f"bad-enum-{w}.timeUnit={s['timeUnit']!r}")
    if "maxSteps" in s: expect_u64(s["maxSteps"], f"{w}.maxSteps")
    if "routes" in s:
        if not isinstance(s["routes"], list):
            raise C.Refuse(f"bad-routes-{w}")
        for r in s["routes"]:
            if not isinstance(r, dict):
                raise C.Refuse(f"route-not-object-{w}")
            require_keys(r, {"event", "behavior", "by", "field"},
                         {"event", "behavior", "by", "field"}, f"{w}.route")
            for k in ("event", "behavior", "by", "field"):
                expect_str(r[k], f"{w}.route.{k}")
    if "metrics" in s:
        m = s["metrics"]
        if not isinstance(m, dict):
            raise C.Refuse(f"metrics-not-object-{w}")
        require_keys(m, {"quantiles"}, {"quantiles"}, f"{w}.metrics")
        expect_str_list(m["quantiles"], f"{w}.metrics.quantiles")


def validate_fault(f, kinds, realisable_modes=None):
    w = f"fault-{f.get('id')}"
    require_keys(f, FAULT_ALLOWED, {"id", "name", "kind", "description"}, w)
    expect_str(f["id"], f"{w}.id"); expect_str(f["name"], f"{w}.name")
    expect_str(f["description"], f"{w}.description")
    if f["kind"] not in kinds:
        raise C.Refuse(f"bad-enum-{w}.kind={f['kind']!r}")
    for k in ("transition", "event", "realises", "behavior", "notify"):
        if k in f: expect_str(f[k], f"{w}.{k}")
    for k in ("at", "occurrence", "by", "instance", "attempts", "restartAfter"):
        if k in f: expect_u64(f[k], f"{w}.{k}")
    if "payload" in f: check_payload(f["payload"], w)
    if "window" in f:
        win = f["window"]
        if not isinstance(win, dict):
            raise C.Refuse(f"window-not-object-{w}")
        require_keys(win, {"at", "until"}, {"at", "until"}, f"{w}.window")
        expect_u64(win["at"], f"{w}.window.at"); expect_u64(win["until"], f"{w}.window.until")


def validate_failure_mode(fm, kinds, scopes, modellings, pers):
    w = f"failureMode-{fm.get('id')}"
    require_keys(fm, {"id", "name", "kind", "target", "scope", "rate", "description",
                      "modelling", "modellingNote"},
                 {"id", "name", "kind", "target", "scope", "rate", "description", "modelling"}, w)
    for k in ("id", "name", "target", "description"):
        expect_str(fm[k], f"{w}.{k}")
    if fm["kind"] not in kinds: raise C.Refuse(f"bad-enum-{w}.kind={fm['kind']!r}")
    if fm["scope"] not in scopes: raise C.Refuse(f"bad-enum-{w}.scope={fm['scope']!r}")
    if fm["modelling"] not in modellings:
        raise C.Refuse(f"bad-enum-{w}.modelling={fm['modelling']!r}")
    if "modellingNote" in fm: expect_str(fm["modellingNote"], f"{w}.modellingNote")
    r = fm["rate"]
    if not isinstance(r, dict):
        raise C.Refuse(f"rate-not-object-{w}")
    require_keys(r, {"value", "per", "source"}, {"value", "per", "source"}, f"{w}.rate")
    expect_u64(r["value"], f"{w}.rate.value"); expect_str(r["source"], f"{w}.rate.source")
    if r["per"] not in pers: raise C.Refuse(f"bad-enum-{w}.rate.per={r['per']!r}")


def validate_fault_model(m, scopes):
    w = f"faultModel-{m.get('id')}"
    require_keys(m, {"id", "name", "environment", "description", "modes", "bounds"},
                 {"id", "name", "environment", "description", "modes"}, w)
    for k in ("id", "name", "environment", "description"):
        expect_str(m[k], f"{w}.{k}")
    expect_str_list(m["modes"], f"{w}.modes")
    if "bounds" in m:
        if not isinstance(m["bounds"], list):
            raise C.Refuse(f"bad-bounds-{w}")
        for b in m["bounds"]:
            if not isinstance(b, dict):
                raise C.Refuse(f"bound-not-object-{w}")
            require_keys(b, {"scope", "maxConcurrent", "source"},
                         {"scope", "maxConcurrent", "source"}, f"{w}.bound")
            if b["scope"] not in scopes:
                raise C.Refuse(f"bad-enum-{w}.bound.scope={b['scope']!r}")
            expect_u64(b["maxConcurrent"], f"{w}.bound.maxConcurrent")
            expect_str(b["source"], f"{w}.bound.source")


def validate_ui_step(st, where):
    if not isinstance(st, dict) or len(st) != 1:
        raise C.Refuse(f"ui-step-not-single-key-{where}")
    verb, payload = next(iter(st.items()))
    spec = VERB_FIELDS.get(verb)
    if spec is None:
        raise C.Refuse(f"ui-verb-unknown-{where}:{verb}")
    if spec == [(None, "value", "str", True)] or (len(spec) == 1 and spec[0][0] is None):
        type_check(payload, spec[0][2], f"{where}.{verb}")
        return verb
    if not spec:  # empty-object verbs: payload must be {}
        if payload != {}:
            raise C.Refuse(f"ui-empty-payload-not-empty-{where}:{verb}")
        return verb
    if not isinstance(payload, dict):
        raise C.Refuse(f"ui-payload-not-object-{where}:{verb}")
    allowed = {jk for jk, _nl, _k, _r in spec}
    require_keys(payload, allowed, {jk for jk, _nl, _k, req in spec if req}, f"{where}.{verb}")
    for jk, _nl, kind, _req in spec:
        if jk in payload:
            type_check(payload[jk], kind, f"{where}.{verb}.{jk}")
    return verb


def validate_ui_scenario(u):
    w = f"uiScenario-{u.get('id')}"
    require_keys(u, {"id", "name", "description", "steps", "verifies", "browsers", "viewport"},
                 {"id", "name", "description", "steps"}, w)
    for k in ("id", "name", "description"):
        expect_str(u[k], f"{w}.{k}")
    if not isinstance(u["steps"], list):
        raise C.Refuse(f"bad-steps-{w}")
    for i, st in enumerate(u["steps"]):
        validate_ui_step(st, f"{w}.steps[{i}]")
    if "verifies" in u: expect_str_list(u["verifies"], f"{w}.verifies")
    if "browsers" in u: expect_str_list(u["browsers"], f"{w}.browsers")
    if "viewport" in u:
        vp = u["viewport"]
        if not isinstance(vp, dict):
            raise C.Refuse(f"viewport-not-object-{w}")
        require_keys(vp, {"width", "height"}, {"width", "height"}, f"{w}.viewport")
        expect_u64(vp["width"], f"{w}.viewport.width")
        expect_u64(vp["height"], f"{w}.viewport.height")


def validate_import(im, libraries):
    w = f"import-{im.get('id')}"
    require_keys(im, {"id", "library", "as", "versions", "description", "bind"},
                 {"id", "library", "as", "versions", "description", "bind"}, w)
    expect_str(im["id"], f"{w}.id"); expect_str(im["as"], f"{w}.as")
    expect_str(im["description"], f"{w}.description")
    if im["library"] not in libraries:
        raise C.Refuse(f"bad-enum-{w}.library={im['library']!r}")
    v = im["versions"]
    if not isinstance(v, dict):
        raise C.Refuse(f"versions-not-object-{w}")
    require_keys(v, {"min", "below"}, {"min", "below"}, f"{w}.versions")
    expect_str(v["min"], f"{w}.versions.min"); expect_str(v["below"], f"{w}.versions.below")
    if not isinstance(im["bind"], list):
        raise C.Refuse(f"bad-bind-{w}")
    for b in im["bind"]:
        if not isinstance(b, dict):
            raise C.Refuse(f"bind-not-object-{w}")
        heads = [k for k in ("element", "event") if k in b]
        if len(heads) != 1:
            raise C.Refuse(f"bind-head-not-exactly-one-{w}:{sorted(b)}")
        require_keys(b, {"element", "event", "to", "note"},
                     {heads[0], "to", "note"}, f"{w}.bind")
        for k in b:
            expect_str(b[k], f"{w}.bind.{k}")


def validate_all(d):
    stats = {}
    time_units = set(enum_values(d["scenarios"], "timeUnit"))
    fault_kinds = set(enum_values(d["faults"], "kind"))
    fm_kinds = set(enum_values(d["failureModes"], "kind"))
    fm_scopes = set(enum_values(d["failureModes"], "scope"))
    fm_mod = set(enum_values(d["failureModes"], "modelling"))
    rate_pers = set(enum_values([f["rate"] for f in d["failureModes"]], "per"))
    libraries = set(enum_values(d["imports"], "library"))
    checks = {
        "scenarios": lambda it: validate_scenario(it, time_units),
        "faults": lambda it: validate_fault(it, fault_kinds),
        "failureModes": lambda it: validate_failure_mode(it, fm_kinds, fm_scopes, fm_mod, rate_pers),
        "faultModels": lambda it: validate_fault_model(it, fm_scopes),
        "uiScenarios": validate_ui_scenario,
        "imports": lambda it: validate_import(it, libraries),
    }
    for sec in SECTIONS:
        refused = {}
        for it in d.get(sec) or []:
            try:
                checks[sec](it)
            except C.Refuse as e:
                refused[it.get("id", "<no-id>")] = str(e)
            except Exception as e:
                refused[it.get("id", "<no-id>")] = f"unexpected-{type(e).__name__}: {e}"
        stats[sec] = {"total": len(d.get(sec) or []), "typed": len(d.get(sec) or []) - len(refused),
                      "refused": refused}
    return stats


# ---------- census helpers ----------

def shape(v):
    if isinstance(v, dict):
        return ("dict", tuple(sorted((k, shape(val)) for k, val in v.items())))
    if isinstance(v, list):
        if not v:
            return ("list-empty",)
        es = {shape(x) for x in v}
        if len(es) == 1:
            return ("list", next(iter(es)))
        return ("list-mixed", tuple(sorted(str(x) for x in es)))
    if isinstance(v, bool):
        return ("bool",)
    if isinstance(v, int):
        return ("int",)
    if isinstance(v, float):
        return ("float",)
    if isinstance(v, str):
        return ("str",)
    if v is None:
        return ("null",)
    return (type(v).__name__,)


def shape_counts(values):
    """Counter of shapes over an iterable of values, with first example id kept by caller."""
    c = collections.Counter()
    for v in values:
        c[str(shape(v))] += 1
    return c


def payload_shape_counts(payloads):
    c = collections.Counter()
    for p in payloads:
        if p is None:
            c["<absent>"] += 1
        else:
            c[str(tuple(sorted((k, type(v).__name__) for k, v in p.items())))] += 1
    return c


def seed_ids():
    if not SEED_NL.exists():
        return set()
    txt = SEED_NL.read_text(encoding="utf-8", errors="replace")
    return set(re.findall(r"object\('strata\.spec\.([^']+)'", txt))


def census_text(d, reg, eq, cmp_, stats):
    L = []
    add = L.append
    taken = existing_type_names()
    collisions = [n for n in reg.order if n in taken]
    add("STRATA BEHAVIOUR-MODEL SECTIONS -> NOEMA (.nl)  CENSUS  (WG-6894)")
    add(f"source: {FULL_DUMP}")
    add("conventions: convert.py (parse_ty/render_ty/pascal/snake/nl_str/TYPES/EQ_ABLE/CMP_ABLE/ty_able) "
        "imported as module; local namednew fixpoint for eq/cmp (decision 8).")
    add(f"existing type names checked (strata-types.nl + work/boundary/*.nl + work/behaviors/*.nl): "
        f"{len(taken)}; collisions with emitted Spec* names: {collisions or 'none'}")
    add(f"emitted types: {len(reg.order)} ({', '.join(reg.order)})")
    n_eq = sum(1 for n in reg.order if eq.get(n)); n_cmp = sum(1 for n in reg.order if cmp_.get(n))
    add(f"derives: eq {n_eq}/{len(reg.order)}, cmp {n_cmp}/{len(reg.order)}; "
        f"neither: {[n for n in reg.order if not eq.get(n) and not cmp_.get(n)] or 'none'}")
    add("")
    add("== PER-SECTION ACCOUNTING (typed = item validates against its Spec* ADT schema) ==")
    seed = seed_ids()
    for sec in SECTIONS:
        st = stats[sec]
        items = d.get(sec) or []
        pref = collections.Counter(str(it.get("id", "?")).split("-")[0] for it in items)
        area = {p: pref.get(p, 0) for p in ("fe", "ds", "perf")}
        in_seed = sum(1 for it in items if it.get("id") in seed)
        add(f"-- {sec}: total {st['total']}; typed {st['typed']}; refused {len(st['refused'])}; "
            f"area-prefixed fe={area['fe']} ds={area['ds']} perf={area['perf']} "
            f"(converted by section regardless of prefix); "
            f"seeded in work/specstore/seed-specstore.nl as strata.spec.<id> note(JSON): {in_seed}/{st['total']}")
        for rid, reason in sorted(st["refused"].items()):
            add(f"   REFUSED {rid}\t{reason}")
    add(f"seed superseded ids: all {sum(stats[s]['total'] for s in SECTIONS)} section ids "
        f"({sum(1 for s in SECTIONS for it in (d.get(s) or []) if it.get('id') in seed)} found in seed, "
        f"no id occurs in two of the six sections); typed types supersede the JSON-text "
        f"seed notes for these ids at integration (instances are not emitted here - decision 1).")
    add("")
    add("== FALLBACK ACCOUNTING (typed-generic / JSON fields, per-field evidence) ==")
    # scenarios payload
    sc_payloads = [st.get("payload") for s in d["scenarios"] for st in s["steps"]]
    sc_present = [p for p in sc_payloads if p is not None]
    sc_shapes = payload_shape_counts(sc_present)
    sc_vals = collections.Counter(type(v).__name__ for p in sc_present for v in p.values())
    events_by_id = {e["id"]: e for e in d.get("events") or []}
    per_event = collections.defaultdict(set)
    unknown_events = collections.Counter()
    for s in d["scenarios"]:
        for st in s["steps"]:
            per_event[st["event"]].add(str(shape(st.get("payload"))))
            if st["event"] not in events_by_id:
                unknown_events[st["event"]] += 1
    multi = [e for e, sh in per_event.items() if len(sh) > 1]
    add(f"scenarios.steps[].payload -> option(map(str, $Value)) [TYPED-GENERIC fallback]: "
        f"{len(sc_present)}/{len(sc_payloads)} steps carry a payload; "
        f"{len(sc_shapes)} distinct key+value-type shapes; value types {dict(sc_vals)} "
        f"(0 nested dict/list values); per-event payload shape constant for "
        f"{len(per_event) - len(multi)}/{len(per_event)} step events "
        f"(events with >1 shape incl. absence: {len(multi)}); "
        f"{len(unknown_events)} step events are import-library events absent from the "
        f"events section ({sum(unknown_events.values())} steps).")
    top = sc_shapes.most_common(5)
    add("   most frequent payload shapes: " + "; ".join(f"{n}x {sh}" for sh, n in top))
    f_payloads = [f.get("payload") for f in d["faults"] if "payload" in f]
    f_shapes = payload_shape_counts(f_payloads)
    f_vals = collections.Counter(type(v).__name__ for p in f_payloads for v in p.values())
    overlap = len(set(sc_shapes) & set(f_shapes))
    add(f"faults[].payload -> option(map(str, $Value)) [TYPED-GENERIC fallback]: "
        f"{len(f_payloads)} faults carry a payload (all kind=inject-event); "
        f"{len(f_shapes)} distinct shapes; value types {dict(f_vals)}; "
        f"shapes shared with scenario payloads: {overlap}.")
    # UI apiCall fallbacks
    bodies = []; expect_jsons = []; api_calls = 0
    for u in d["uiScenarios"]:
        for st in u["steps"]:
            if "apiCall" in st:
                api_calls += 1
                if "body" in st["apiCall"]: bodies.append(st["apiCall"]["body"])
                if "expectJson" in st["apiCall"]: expect_jsons.append(st["apiCall"]["expectJson"])
    add(f"uiScenarios apiCall.body -> option(map(str, $Json)) [JSON fallback]: "
        f"{len(bodies)}/{api_calls} apiCalls carry a body; {len(payload_shape_counts(bodies))} "
        f"top-level key shapes / {len(shape_counts(bodies))} deep shapes "
        f"(incl. empty {{}} x{sum(1 for b in bodies if b == {})}, nested fields/"
        f"Operations dicts and lists - no single field set covers the corpus).")
    add(f"uiScenarios apiCall.expectJson -> option(map(str, $Json)) [JSON fallback]: "
        f"{len(expect_jsons)}/{api_calls} apiCalls carry expectJson; "
        f"{len(shape_counts(expect_jsons))} distinct shapes (dotted-path keys; scalar, "
        f"list and null values - $Value has no null-list/object shape for these).")
    add("all other fields of all six sections are fully typed (closed ADTs, optionals, "
        "arrays, str cross-reference ids, or map(str,str)/map(str,$Value) as above); "
        "JSON-text (str) fallback fields: none.")
    add("")
    add("== NESTED-SHAPE CENSUS ==")
    all_steps = [st for s in d["scenarios"] for st in s["steps"]]
    add(f"-- scenarios.steps[] ({len(all_steps)} steps): outer keys at/event always; "
        f"payload {sum(1 for st in all_steps if 'payload' in st)}, "
        f"note {sum(1 for st in all_steps if 'note' in st)} "
        f"(payload counts above; {len(shape_counts(all_steps))} distinct whole-step "
        f"shapes with payload key sets expanded).")
    keyc = collections.Counter()
    for st in all_steps:
        for k in st: keyc[k] += 1
    add(f"   step key counts: {dict(keyc)}; at range [{min(st['at'] for s in d['scenarios'] for st in s['steps'])}, "
        f"{max(st['at'] for s in d['scenarios'] for st in s['steps'])}], all int >= 0.")
    add("-- scenarios.routes[]: " + str(dict(shape_counts(
        [r for s in d["scenarios"] for r in (s.get("routes") or [])]))))
    add("-- scenarios.metrics: " + str(dict(shape_counts(
        [s["metrics"] for s in d["scenarios"] if "metrics" in s]))))
    add("-- faults.window: " + str(dict(shape_counts(
        [f["window"] for f in d["faults"] if "window" in f]))))
    add("-- faults kind x extra-field profile:")
    combo = collections.Counter()
    for f in d["faults"]:
        keys = tuple(sorted(k for k in f if k not in ("id", "name", "description", "kind")))
        combo[(f["kind"], keys)] += 1
    for (kind, keys), n in sorted(combo.items()):
        add(f"   {n:4d}  {kind}: {keys}")
    add("-- failureModes.rate: " + str(dict(shape_counts([f["rate"] for f in d["failureModes"]]))))
    add("-- faultModels.bounds[]: " + str(dict(shape_counts(
        [b for m in d["faultModels"] for b in (m.get("bounds") or [])]))))
    add("-- uiScenarios.steps[] by verb (steps, distinct payload shapes):")
    verb_steps = collections.defaultdict(list)
    for u in d["uiScenarios"]:
        for st in u["steps"]:
            verb, payload = next(iter(st.items()))
            verb_steps[verb].append(payload)
    for verb in sorted(verb_steps, key=lambda v: -len(verb_steps[v])):
        shapes = shape_counts(verb_steps[verb])
        add(f"   {verb}: {len(verb_steps[verb])} steps, {len(shapes)} payload shapes")
    add("-- uiScenarios locator objects (within/element/a/b):")
    locs = []
    for u in d["uiScenarios"]:
        for st in u["steps"]:
            verb, payload = next(iter(st.items()))
            if isinstance(payload, dict):
                for lf in ("within", "element", "a", "b"):
                    if lf in payload:
                        locs.append(payload[lf])
    for sh, n in shape_counts(locs).most_common():
        add(f"   {n:3d}  {sh}")
    add("-- imports.bind[]: " + str(dict(shape_counts(
        [b for im in d["imports"] for b in im["bind"]]))))
    add("-- imports.versions: " + str(dict(shape_counts([im["versions"] for im in d["imports"]]))))
    add("")
    add("== CROSS-REFERENCE str FIELDS (stay str, decision 2) ==")
    add("scenarios: behaviors[], faults[], faultModel, workloads[], premises[], steps[].event, "
        "routes[].event/behavior/by/field")
    add("faults: transition, event, realises (failureModes id), behavior, notify")
    add("failureModes: target, rate.source; faultModels: environment, modes[], bounds[].source")
    add("uiScenarios: verifies[], browsers[]; imports: bind[].to, bind element/event heads, as")
    add("")
    add("== REFUSAL TAXONOMY ==")
    tax = collections.Counter()
    for sec in SECTIONS:
        for reason in stats[sec]["refused"].values():
            tax[reason] += 1
    if tax:
        for r, n in sorted(tax.items()):
            add(f"  {n:4d}  {r}")
    else:
        add("  (no per-item refusals: every item of the six sections validates against its Spec* schema)")
    return "\n".join(L) + "\n"


def main():
    d = json.load(open(FULL_DUMP, encoding="utf-8"))
    reg = build_registry(d)
    text, eq, cmp_ = emit(reg)
    stats = validate_all(d)
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "strata-scenarios.nl").write_text(text, encoding="utf-8")
    (OUT / "census.txt").write_text(census_text(d, reg, eq, cmp_, stats), encoding="utf-8")
    for sec in SECTIONS:
        st = stats[sec]
        print(f"{sec}: typed {st['typed']}/{st['total']}, refused {len(st['refused'])}")
        for rid, reason in sorted(st["refused"].items()):
            print(f"  REFUSED {rid}\t{reason}")
    print(f"types: {len(reg.order)}; eq {sum(1 for n in reg.order if eq.get(n))}, "
          f"cmp {sum(1 for n in reg.order if cmp_.get(n))}")
    print(f"wrote {OUT / 'strata-scenarios.nl'} and {OUT / 'census.txt'}")


if __name__ == "__main__":
    main()
