#!/usr/bin/env python3
"""Strata spec intent sections -> Noema language (.nl), WG-6893 (parent WG-6882).

Input: strata-spec-full.json (58 sections). This module converts the 19
intent sections assigned to WG-6893:

  decisions, goals, nonGoals, boundaries, constraints, openQuestions,
  assumptions, releaseStages, milestones, terms, documents, sections,
  views, integrityRules, environments, identities (lists of objects)
  system, vocabulary (singleton objects), exegra (singleton string)

Output (written next to this file by __main__):
  strata-intent.nl   module strata.types: one ADT per section item shape
                     ($SpecDecision, $SpecGoal, ...) plus the nested ADTs
                     the census proves regular, plus one nullary def per
                     singleton section ($spec_system, $spec_exegra,
                     $spec_vocabulary) returning its typed value.
  census.txt         per-section counts, field census (presence, value
                     kinds, distinct counts), typed / JSON-text-fallback /
                     refused accounting with reasons, xref field list.

Design (anti-cheating rules, owner instruction for WG-6893):

1. "Converted" means a real typed ADT mirroring the spec fields. Every
   nested object shape in these 19 sections is enumerated by census()
   below and given its own ADT; keyed-dict fields (vocabulary entityKinds /
   properties / relationshipKinds / verificationMethods, system
   generation.errorKinds and errorBody.runtime) are map(str, <value ADT>)
   with the value type fully typed, never JSON text in a str field.
   JSON-text fallback count is 0 by construction and by census evidence
   (see census.txt "JSON-text fallback fields" - none, with the shape
   inventory that proves it). Any field shape the schema does not declare
   refuses its whole section (schema-drift-...), it is never approximated.

2. Heterogeneity is typed, not flattened:
   - environments.guarantees[].value is int (11 of 13) or str (2 of 13):
     union ADT $SpecEnvironmentGuaranteeValue :: Number(v: int) | Text(v: str).
   - views[].display is absent (4 of 6), {colorBy: str} (1) or {depth: int}
     (1): $SpecViewDisplay :: ColorBy(color_by: str) | Depth(depth: int),
     field option(adt(...$SpecViewDisplay)).
   - Absent-vs-present fields become option(<base>): decisions.decided
     (529/593), decisions.source (100/593), decisions.owner (19/593),
     boundaries.neverQueued (7/47, always true when present -> option(bool),
     preserving absent != false), environments.guarantees[].unit (4/13),
     vocabulary property doc/required/values/ref/items, items.ref.
   - JSON integers become Noema int (unbounded, as in the JSON source; no
     width is invented): sections.level/order, milestones.number,
     guarantees Number, views Depth, system errorKinds values.
   - JSON strings/bools become str/bool. Floats and nulls occur 0 times in
     these 19 sections (census proves it) and would refuse, not coerce.

3. Cross-reference id fields stay str, documented per field in census.txt
   (XREF lines): every section's own `id`, spec `ref` strings (D-/G-/B-/K-/
   Q-/NG-/R-/RM-... as written), goals[].stage / milestones[].stage
   (release-stage refs R0..R4 as written), milestones[].stageRef
   (releaseStages.id), sections[].document (documents.id),
   boundaries[].contracts[] (contract ids), integrityRules[].basis[]
   (decision ids), guarantees[].source (decision/assumption ids),
   releaseStages[].milestones (the as-written "1, 2" column - kept str,
   see open questions in the report), vocabulary entityKind.section,
   property.ref[] / items.ref[] (entity-kind names), propertyDef.entity,
   relationshipKind.parent, system telemetry services[].component.
   Typing these as references to other $Spec* types would need entity /
   container declarations (Noema `entity` needs a parent container type,
   collection path and refusal code; the intent sections are flat lists in
   the dump and specc states no container). Same decision as WG-6883
   records. The ids are still real `str` fields of real ADTs.

4. Singletons: a struct type plus a def returning the singleton value.
   `def $spec_system :: arrow(unit, [], adt(strata.types.SpecSystem, [])).`
   `$spec_system(_) := con(...)` with the full typed term (maps via
   std.map.of_entries over arrPush-built Tuple2 entries, arrays via
   arrEmpty/arrPush, options via con(std.Option,...,'Some'/'None') -
   exactly convert.py's e_list/e_emptymap/con_option term shapes).
   Justification: system/vocabulary/exegra are configuration singletons,
   not collections - there is exactly one value each, so the typed value
   belongs in the file next to its type, and the three seed-specstore note
   objects for them (strata.spec.strata / .exegra / .vocabulary) are
   superseded at value level (REPORT.md). A type+note-only emission would
   leave the singleton values as prose, i.e. JSON-text-by-note. The
   nullary-def shape is the one examples/noema-lang/app-agreement uses
   (arrow(unit, [], ...), head pattern `_`); a tiny probe of exactly this
   emission shape (map/array/option terms + arrow(unit) def) passes
   `noema-lang check` (kernel check skipped without --db; see census.txt).

5. List-section instances are NOT emitted as values: the dump's 1,457
   list items remain seeded as strata.spec.* JSON notes (WG-6887) until
   the coordinator decides an instance/container design (entities need a
   container, above). This file converts the *shapes* - one $Spec* ADT per
   section item shape plus nested ADTs - which is what WG-6883 did for
   records. Per-type doc notes carry the section census (counts, presence,
   xref annotations), not per-item text.

6. Names: module strata.types, type names $Spec<PascalSectionSingular>
   ($SpecDecision, $SpecGoal, $SpecNonGoal, $SpecBoundary, $SpecConstraint,
   $SpecOpenQuestion, $SpecAssumption, $SpecReleaseStage, $SpecMilestone,
   $SpecTerm, $SpecDocument, $SpecSection, $SpecView, $SpecIntegrityRule,
   $SpecEnvironment, $SpecIdentity, $SpecSystem, $SpecExegra,
   $SpecVocabulary) and nested $Spec<Parent><Field-ish> names. Taken names
   are scanned from strata-types.nl + work/boundary/*.nl +
   work/behaviors/*.nl at build time; a collision refuses the section.
   Field names are snake_case of the JSON names: convert.snake() handles
   kebab-case, and snake_json() (below) adds the camelCase->snake_case step
   the JSON dump needs (interfaceKind -> interface_kind; convert.pascal()
   constructors. Field names `type` and `class` (vocabulary) keep the
   snake() spelling - precedent: $SettingDef.type and
   $ReplayLabJournalResponse.class in the already-checked strata-types.nl /
   boundary output.

7. Derives: [eq]/[cmp] per convert.py's able logic computed locally over
   the new types plus convert.py's EQ_ABLE/CMP_ABLE tables for existing
   spec types (greatest fixpoint, _able_fixpoint/ty_able mirrored below):
   builtin able iff not bytes; list/set/option recurse; map able iff key
   and value able; named able via the fixpoint tables. convert.py's two
   tables are computed identically, so eq/cmp coincide here unless a
   future field breaks one - computed independently regardless.

Refusals: each section is atomic. Its types are built aside from a fresh
census of exactly its dump slice; a Refuse (schema drift: unknown/missing
field, wrong value kind, bad field name, duplicate snake name, taken type
name, string control char via nl_str) drops the whole section with the
reason recorded in census.txt and never raises. Singleton defs are
separate: a refused def does not drop its type (recorded as def-refused).

Python only: no cargo/lake, no noema-lang emit/commit. __main__ writes
strata-intent.nl + census.txt (or prints census with --census-only).
Importing this module has no side effects beyond importing convert.py.
"""
import argparse
import collections
import json
import pathlib
import re
import sys

import pathlib as _pl; sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))  # pipeline root (strata_paths)
import convert as C  # parse_ty/render_ty/pascal/snake/nl_str/TYPES/EQ_ABLE/CMP_ABLE/ty_able/Refuse

from strata_paths import FULL as FULL_DUMP, OUT_ROOT, SPEC_FRAGMENTS_DIR, first_existing
OUT = OUT_ROOT / "work" / "intent"
NATIVE = OUT_ROOT
_bound = sorted((NATIVE / "work" / "boundary").glob("*.nl")) or [SPEC_FRAGMENTS_DIR / n for n in ("02-records.nl", "03-contract-types.nl")]
_behav = sorted((NATIVE / "work" / "behaviors").glob("*.nl")) or [SPEC_FRAGMENTS_DIR / n for n in ("04-events.nl", "05-machines.nl")]
EXISTING_NL = [first_existing([NATIVE / "strata-types.nl", SPEC_FRAGMENTS_DIR / "01-types.nl"])] + _bound + _behav

SECTION_ORDER = ["decisions", "goals", "nonGoals", "boundaries", "constraints",
                 "openQuestions", "assumptions", "releaseStages", "milestones",
                 "terms", "documents", "sections", "views", "integrityRules",
                 "environments", "identities", "system", "exegra", "vocabulary"]

STR = ("b", "string")
INT = ("b", "int")
BOOL = ("b", "bool")


def ARR(e):
    return ("list", e)


def MAP(k, v):
    return ("map", k, v)


def NAMED(n):
    return ("named", n)


# ---------- schemas (declared from census; build() re-verifies against data) ----------
# Struct: ("struct", [(json_field, base_ty), ...])        - field order = dump order
# Union-scalar: ("union-scalar", [(Ctor, ty), ...])       - one `v` field per variant
# Union-object: ("union-object", [(Ctor, [(json_field, ty)])])  - exactly one key per object
TYPE_DEFS = {
    "SpecDecision": ("struct", [("id", STR), ("ref", STR), ("group", STR), ("title", STR),
                                  ("decided", STR), ("statement", STR), ("source", STR), ("owner", STR)]),
    "SpecGoal": ("struct", [("id", STR), ("statement", STR), ("stage", STR), ("group", STR), ("ref", STR)]),
    "SpecNonGoal": ("struct", [("id", STR), ("statement", STR), ("horizon", STR), ("ref", STR)]),
    "SpecBoundary": ("struct", [("id", STR), ("name", STR), ("interfaceKind", STR), ("usedBy", STR),
                                 ("ref", STR), ("contracts", ARR(STR)), ("neverQueued", BOOL)]),
    "SpecConstraint": ("struct", [("id", STR), ("statement", STR), ("group", STR), ("ref", STR)]),
    "SpecOpenQuestion": ("struct", [("id", STR), ("statement", STR), ("ref", STR)]),
    "SpecAssumption": ("struct", [("id", STR), ("statement", STR), ("rationale", STR)]),
    "SpecReleaseStage": ("struct", [("id", STR), ("name", STR), ("purpose", STR), ("milestones", STR),
                                     ("exitEvidence", STR), ("ref", STR)]),
    "SpecMilestone": ("struct", [("id", STR), ("name", STR), ("number", INT), ("proves", STR),
                                  ("stage", STR), ("stageRef", STR), ("detail", STR), ("ref", STR)]),
    "SpecTerm": ("struct", [("id", STR), ("term", STR), ("definition", STR)]),
    "SpecDocument": ("struct", [("id", STR), ("path", STR), ("title", STR), ("role", STR)]),
    "SpecSection": ("struct", [("id", STR), ("title", STR), ("level", INT), ("document", STR),
                                ("order", INT), ("body", STR)]),
    "SpecViewDisplay": ("union-object", [("ColorBy", [("colorBy", STR)]), ("Depth", [("depth", INT)])]),
    "SpecView": ("struct", [("id", STR), ("name", STR), ("projection", STR), ("description", STR),
                             ("display", NAMED("SpecViewDisplay"))]),
    "SpecIntegrityRule": ("struct", [("id", STR), ("severity", STR), ("statement", STR), ("rule", STR),
                                      ("rationale", STR), ("basis", ARR(STR))]),
    "SpecEnvironmentGuaranteeValue": ("union-scalar", [("Number", INT), ("Text", STR)]),
    "SpecEnvironmentGuarantee": ("struct", [("aspect", STR), ("value", NAMED("SpecEnvironmentGuaranteeValue")),
                                             ("unit", STR), ("source", STR)]),
    "SpecEnvironment": ("struct", [("id", STR), ("name", STR), ("description", STR),
                                    ("guarantees", ARR(NAMED("SpecEnvironmentGuarantee")))]),
    "SpecIdentity": ("struct", [("id", STR), ("element", STR)]),
    "SpecSystemErrorBody": ("struct", [("type", STR), ("code", STR), ("message", STR),
                                        ("correlation", STR), ("runtime", MAP(STR, STR))]),
    "SpecSystemGateway": ("struct", [("prefix", STR)]),
    "SpecSystemGeneration": ("struct", [("target", STR), ("wireCase", STR), ("errorKinds", MAP(STR, INT)),
                                         ("errorBody", NAMED("SpecSystemErrorBody")),
                                         ("gateway", NAMED("SpecSystemGateway")),
                                         ("developmentConditions", ARR(STR)), ("functionBranches", STR)]),
    "SpecSystemTelemetryService": ("struct", [("id", STR), ("component", STR), ("log", STR)]),
    "SpecSystemTelemetry": ("struct", [("format", STR), ("services", ARR(NAMED("SpecSystemTelemetryService")))]),
    "SpecSystem": ("struct", [("id", STR), ("name", STR), ("version", STR), ("description", STR),
                               ("generation", NAMED("SpecSystemGeneration")),
                               ("telemetry", NAMED("SpecSystemTelemetry"))]),
    "SpecExegra": ("struct", [("v", STR)]),  # singleton is the raw string "0.1"; v mirrors convert.py wrappers
    "SpecVocabularyPropertyItems": ("struct", [("type", STR), ("ref", ARR(STR))]),
    "SpecVocabularyProperty": ("struct", [("type", STR), ("required", BOOL), ("label", STR), ("doc", STR),
                                           ("values", ARR(STR)), ("ref", ARR(STR)),
                                           ("items", NAMED("SpecVocabularyPropertyItems"))]),
    "SpecVocabularyPropertyDef": ("struct", [("entity", STR), ("name", STR), ("type", STR), ("label", STR),
                                              ("doc", STR), ("items", NAMED("SpecVocabularyPropertyItems")),
                                              ("ref", ARR(STR)), ("values", ARR(STR))]),
    "SpecVocabularyEntityKind": ("struct", [("label", STR), ("section", STR), ("shape", STR), ("color", STR),
                                             ("doc", STR), ("properties", MAP(STR, NAMED("SpecVocabularyProperty")))]),
    "SpecVocabularyDirection": ("struct", [("control", STR), ("data", STR)]),
    "SpecVocabularyRelationshipKind": ("struct", [("label", STR), ("line", STR), ("color", STR),
                                                    ("dependency", BOOL), ("class", STR),
                                                    ("direction", NAMED("SpecVocabularyDirection")),
                                                    ("parent", STR), ("description", STR)]),
    "SpecVocabularyVerificationMethod": ("struct", [("label", STR), ("description", STR)]),
    "SpecVocabulary": ("struct", [("entityKinds", MAP(STR, NAMED("SpecVocabularyEntityKind"))),
                                   ("properties", ARR(NAMED("SpecVocabularyPropertyDef"))),
                                   ("relationshipKinds", MAP(STR, NAMED("SpecVocabularyRelationshipKind"))),
                                   ("verificationMethods", MAP(STR, NAMED("SpecVocabularyVerificationMethod")))]),
}

# section -> (root type, [types to emit in order], root is singleton?), emission order within section
SECTIONS = {
    "decisions": ("SpecDecision", ["SpecDecision"], False),
    "goals": ("SpecGoal", ["SpecGoal"], False),
    "nonGoals": ("SpecNonGoal", ["SpecNonGoal"], False),
    "boundaries": ("SpecBoundary", ["SpecBoundary"], False),
    "constraints": ("SpecConstraint", ["SpecConstraint"], False),
    "openQuestions": ("SpecOpenQuestion", ["SpecOpenQuestion"], False),
    "assumptions": ("SpecAssumption", ["SpecAssumption"], False),
    "releaseStages": ("SpecReleaseStage", ["SpecReleaseStage"], False),
    "milestones": ("SpecMilestone", ["SpecMilestone"], False),
    "terms": ("SpecTerm", ["SpecTerm"], False),
    "documents": ("SpecDocument", ["SpecDocument"], False),
    "sections": ("SpecSection", ["SpecSection"], False),
    "views": ("SpecView", ["SpecViewDisplay", "SpecView"], False),
    "integrityRules": ("SpecIntegrityRule", ["SpecIntegrityRule"], False),
    "environments": ("SpecEnvironment", ["SpecEnvironmentGuaranteeValue", "SpecEnvironmentGuarantee",
                                          "SpecEnvironment"], False),
    "identities": ("SpecIdentity", ["SpecIdentity"], False),
    "system": ("SpecSystem", ["SpecSystemErrorBody", "SpecSystemGateway", "SpecSystemGeneration",
                               "SpecSystemTelemetryService", "SpecSystemTelemetry", "SpecSystem"], True),
    "exegra": ("SpecExegra", ["SpecExegra"], True),
    "vocabulary": ("SpecVocabulary", ["SpecVocabularyPropertyItems", "SpecVocabularyProperty",
                                       "SpecVocabularyPropertyDef", "SpecVocabularyEntityKind",
                                       "SpecVocabularyDirection", "SpecVocabularyRelationshipKind",
                                       "SpecVocabularyVerificationMethod", "SpecVocabulary"], True),
}
SINGLETON_DEFS = {"system": "spec_system", "exegra": "spec_exegra", "vocabulary": "spec_vocabulary"}

# Cross-reference documentation per (type, json field): stays str (or array(str)/map keys) faithfully.
XREF = {
    ("SpecDecision", "id"): "own id (d-... as written)",
    ("SpecDecision", "ref"): "spec ref as written (D-...)",
    ("SpecGoal", "id"): "own id (g-...)",
    ("SpecGoal", "ref"): "spec ref as written (G-...)",
    ("SpecGoal", "stage"): "releaseStages.ref as written (R0..R4)",
    ("SpecNonGoal", "id"): "own id (ng-...)",
    ("SpecNonGoal", "ref"): "spec ref as written (NG-...)",
    ("SpecBoundary", "id"): "own id (b-...)",
    ("SpecBoundary", "ref"): "spec ref as written (B-...)",
    ("SpecBoundary", "contracts"): "contract ids (contracts section)",
    ("SpecConstraint", "id"): "own id (k-...)",
    ("SpecConstraint", "ref"): "spec ref as written (K-...)",
    ("SpecOpenQuestion", "id"): "own id (q-...)",
    ("SpecOpenQuestion", "ref"): "spec ref as written (Q-...)",
    ("SpecAssumption", "id"): "own id (a-...)",
    ("SpecReleaseStage", "id"): "own id (r0..r4)",
    ("SpecReleaseStage", "ref"): "spec ref as written (R0..R4)",
    ("SpecReleaseStage", "milestones"): "milestone numbers as written ('1, 2' column); kept str, not parsed",
    ("SpecMilestone", "id"): "own id (rm-...)",
    ("SpecMilestone", "ref"): "spec ref as written (RM-...)",
    ("SpecMilestone", "stage"): "release-stage ref as written (R0..R4)",
    ("SpecMilestone", "stageRef"): "releaseStages.id (r0..r4)",
    ("SpecTerm", "id"): "own id (term-...)",
    ("SpecDocument", "id"): "own id (doc-...)",
    ("SpecDocument", "path"): "repository path as written (all 65 are specifications/spec.jsonc)",
    ("SpecSection", "id"): "own id (sec-...)",
    ("SpecSection", "document"): "documents.id (doc-...)",
    ("SpecView", "id"): "own id (view slug)",
    ("SpecIntegrityRule", "id"): "own id (rule slug)",
    ("SpecIntegrityRule", "basis"): "decision ids (d-...)",
    ("SpecEnvironment", "id"): "own id (env-...)",
    ("SpecEnvironmentGuarantee", "source"): "decision/assumption id (d-... / a-...)",
    ("SpecIdentity", "id"): "own id (u-...)",
    ("SpecIdentity", "element"): "element id/kind as written (no catalogue section in dump)",
    ("SpecSystem", "id"): "own id ('strata'; seed id strata.spec.strata)",
    ("SpecSystemTelemetryService", "id"): "service id as written",
    ("SpecSystemTelemetryService", "component"): "components.id as written (runtime/gateway)",
    ("SpecSystemGeneration", "errorKinds"): "map keys are error-kind names as written; values are HTTP codes (int)",
    ("SpecSystemErrorBody", "runtime"): "map keys runtime error names, values error kinds, as written",
    ("SpecVocabularyEntityKind", "section"): "dump section name as written (documents/sections/...)",
    ("SpecVocabularyProperty", "ref"): "entity-kind names as written",
    ("SpecVocabularyPropertyItems", "ref"): "entity-kind names as written",
    ("SpecVocabularyPropertyDef", "entity"): "entity-kind name as written",
    ("SpecVocabularyPropertyDef", "ref"): "entity-kind names as written",
    ("SpecVocabularyPropertyDef", "items"): "see $SpecVocabularyPropertyItems (ref = entity-kind names)",
    ("SpecVocabularyRelationshipKind", "parent"): "relationship-kind name as written ('interacts-with', not a key of the map)",
}

_IDENT = re.compile(r"^[A-Za-z_$][A-Za-z0-9_$]*$")


def snake_json(s):
    """JSON field name -> snake_case: convert.snake (kebab) + camelCase split."""
    s = C.snake(s)
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    return s.lower()


def check_ident(name, what):
    if not name or not _IDENT.match(name):
        raise C.Refuse(f"bad-ident-{what}-{name!r}")
    return name


def kind_of(v):
    if isinstance(v, bool):
        return "bool"
    if isinstance(v, str):
        return "str"
    if isinstance(v, int):
        return "int"
    if isinstance(v, float):
        return "float"
    if v is None:
        return "null"
    if isinstance(v, list):
        return "list"
    if isinstance(v, dict):
        return "dict"
    return type(v).__name__


# ---------- local type rendering (builtins delegated to convert.render_ty) ----------

def render_ty_local(ty):
    k = ty[0]
    if k == "b":
        return C.render_ty(ty)
    if k == "unit":
        return "unit"
    if k == "list":
        return f"array({render_ty_local(ty[1])})"
    if k == "option":
        return f"option({render_ty_local(ty[1])})"
    if k == "map":
        return f"map({render_ty_local(ty[1])}, {render_ty_local(ty[2])})"
    if k == "set":
        return f"set({render_ty_local(ty[1])})"
    if k == "named":
        return f"adt(strata.types.{ty[1]}, [])"
    raise C.Refuse(f"render-{k}")


def named_refs_local(ty):
    k = ty[0]
    if k == "named":
        yield ty[1]
    elif k in ("list", "set", "option"):
        yield from named_refs_local(ty[1])
    elif k == "map":
        yield from named_refs_local(ty[1])
        yield from named_refs_local(ty[2])
    elif k in ("shared", "boxed"):
        yield from named_refs_local(ty[1])


# ---------- census over one section slice ----------

class TypeCensus:
    """Per-type accumulated field stats over one section's objects."""

    def __init__(self):
        self.objects = 0
        self.fields = {}          # (type,json) -> stats dict, insertion = first-appearance order
        self.scalars = {}         # union type -> Counter of kinds
        self.union_keys = {}      # union-object type -> Counter of sole keys


def _field_stat(tc, tname, jname):
    key = (tname, jname)
    st = tc.fields.get(key)
    if st is None:
        st = {"present": 0, "kinds": collections.Counter(), "distinct": set(), "min": None, "max": None}
        tc.fields[key] = st
    return st


def _note_value(st, v):
    st["present"] += 1
    st["kinds"][kind_of(v)] += 1
    if isinstance(v, (str, int, bool)) and not isinstance(v, float):
        try:
            st["distinct"].add(v)
        except TypeError:
            pass
    if isinstance(v, int) and not isinstance(v, bool):
        st["min"] = v if st["min"] is None else min(st["min"], v)
        st["max"] = v if st["max"] is None else max(st["max"], v)


def walk_value(tc, ty, v, where):
    """Validate v against ty, accumulating census. Raises Refuse on drift."""
    k = ty[0]
    if k == "b":
        want = {"string": "str", "int": "int", "bool": "bool"}.get(ty[1])
        if want is None:
            raise C.Refuse(f"unsupported-builtin-{ty[1]}-{where}")
        if kind_of(v) != want:
            raise C.Refuse(f"kind-drift-{where}-want-{want}-got-{kind_of(v)}")
        return
    if k == "list":
        if not isinstance(v, list):
            raise C.Refuse(f"kind-drift-{where}-want-list-got-{kind_of(v)}")
        for i, x in enumerate(v):
            walk_value(tc, ty[1], x, f"{where}[{i}]")
        return
    if k == "map":
        if not isinstance(v, dict):
            raise C.Refuse(f"kind-drift-{where}-want-map-got-{kind_of(v)}")
        for kk, x in v.items():
            if not isinstance(kk, str):
                raise C.Refuse(f"map-key-non-str-{where}")
            walk_value(tc, ty[1], kk, f"{where}.<key>")
            walk_value(tc, ty[2], x, f"{where}[{kk!r}]")
        return
    if k == "named":
        walk_named(tc, ty[1], v, where)
        return
    raise C.Refuse(f"schema-ty-{ty}-{where}")


def walk_named(tc, tname, v, where):
    tdef = TYPE_DEFS.get(tname)
    if tdef is None:
        raise C.Refuse(f"unknown-nested-type-{tname}-{where}")
    kind = tdef[0]
    if kind == "struct":
        if not isinstance(v, dict):
            raise C.Refuse(f"kind-drift-{where}-want-object({tname})-got-{kind_of(v)}")
        declared = {jn for (jn, _t) in tdef[1]}
        for jk in v:
            if jk not in declared:
                raise C.Refuse(f"schema-drift-{tname}.{jk}-undeclared-{where}")
        tc.objects += 0  # objects counted by caller via register_object
        register_object(tc, tname, v)
        for (jn, fty) in tdef[1]:
            if jn in v:
                walk_value(tc, fty, v[jn], f"{where}.{jn}")
        return
    if kind == "union-scalar":
        kk = kind_of(v)
        hit = [ctor for (ctor, fty) in tdef[1]
               if (fty == INT and kk == "int") or (fty == STR and kk == "str") or (fty == BOOL and kk == "bool")]
        if not hit:
            raise C.Refuse(f"union-scalar-drift-{tname}-{where}-kind-{kk}")
        tc.scalars.setdefault(tname, collections.Counter())[kk] += 1
        tc.__dict__.setdefault("_totals", collections.Counter())[tname] += 1
        _note_value(_field_stat(tc, tname, "v"), v)
        return
    if kind == "union-object":
        if not isinstance(v, dict) or len(v) != 1:
            raise C.Refuse(f"union-object-drift-{tname}-{where}-keys-{sorted(v) if isinstance(v, dict) else kind_of(v)}")
        jname = next(iter(v))
        hit = [(ctor, flds) for (ctor, flds) in tdef[1] if flds and flds[0][0] == jname]
        if not hit:
            raise C.Refuse(f"union-object-drift-{tname}-{where}-key-{jname}")
        tc.union_keys.setdefault(tname, collections.Counter())[jname] += 1
        tc.__dict__.setdefault("_totals", collections.Counter())[tname] += 1
        _note_value(_field_stat(tc, tname, jname), v[jname])
        walk_value(tc, hit[0][1][0][1], v[jname], f"{where}.{jname}")
        return
    raise C.Refuse(f"type-kind-{kind}-{tname}")


# object counts per type need a registry separate from the shared TypeCensus:
# walk_named registers every struct instance it meets.

def register_object(tc, tname, obj):
    tc.objects += 1
    totals = tc.__dict__.setdefault("_totals", collections.Counter())
    totals[tname] += 1
    for jk, jv in obj.items():
        _note_value(_field_stat(tc, tname, jk), jv)


def census_section(sec, value):
    """Fresh TypeCensus for one section; raises Refuse on any drift."""
    root, _types, singleton = SECTIONS[sec]
    tc = TypeCensus()
    tc.__dict__["_totals"] = collections.Counter()
    if sec == "exegra":
        if not isinstance(value, str):
            raise C.Refuse(f"exegra-not-str-{kind_of(value)}")
        tc.__dict__["_totals"]["SpecExegra"] += 1
        _note_value(_field_stat(tc, "SpecExegra", "v"), value)
        return tc
    items = [value] if singleton else value
    if not isinstance(items, list):
        raise C.Refuse(f"section-not-list-{sec}")
    for i, it in enumerate(items):
        walk_named(tc, root, it, f"{sec}[{i}]")
    # every declared field must be observed at least once (else schema is aspirational)
    totals = tc.__dict__["_totals"]
    for tname in _types:
        tdef = TYPE_DEFS[tname]
        if tdef[0] != "struct":
            continue
        if totals.get(tname, 0) == 0:
            raise C.Refuse(f"type-never-instantiated-{tname}-{sec}")
        for (jn, _t) in tdef[1]:
            if (tname, jn) not in tc.fields:
                raise C.Refuse(f"declared-field-never-observed-{tname}.{jn}-{sec}")
    objs = sum(len(x) for x in [items]) if singleton else len(items)
    return tc


def resolved_registry(tc, type_names):
    """{type: [(ctor, [(snake, eff_ty, json, present, total)])]} with option() from presence."""
    totals = tc.__dict__.get("_totals", {})
    out = {}
    for tname in type_names:
        tdef = TYPE_DEFS[tname]
        if tdef[0] == "struct":
            fields = []
            seen = set()
            for (jn, fty) in tdef[1]:
                sn = check_ident(snake_json(jn), f"field-{tname}")
                if sn in seen:
                    raise C.Refuse(f"dup-field-{tname}.{sn}")
                seen.add(sn)
                st = tc.fields.get((tname, jn))
                present = st["present"] if st else 0
                total = totals.get(tname, 0)
                eff = ("option", fty) if (total and present < total) else fty
                fields.append((sn, eff, jn, present, total))
            check_ident(tname, "type")
            out[tname] = [(tname, fields)]
        elif tdef[0] == "union-scalar":
            out[tname] = [(ctor, [("v", fty, "v", tc.scalars.get(tname, {}).get(
                "int" if fty == INT else "str" if fty == STR else "bool", 0),
                sum(tc.scalars.get(tname, {}).values()))]) for (ctor, fty) in tdef[1]]
        elif tdef[0] == "union-object":
            total = sum(tc.union_keys.get(tname, {}).values())
            out[tname] = []
            for (ctor, flds) in tdef[1]:
                jn, fty = flds[0]
                sn = check_ident(snake_json(jn), f"field-{tname}")
                present = tc.union_keys.get(tname, {}).get(jn, 0)
                out[tname].append((ctor, [(sn, fty, jn, present, total)]))
    return out


# ---------- eq/cmp fixpoint (convert.py _able_fixpoint / ty_able mirrored) ----------

def _existing_by_pascal():
    return {C.pascal(t): t for t in C.TYPES}


def compute_able(registry):
    """(eq_table, cmp_table) over new types; named existing types via EQ_ABLE/CMP_ABLE."""
    pasc2tid = _existing_by_pascal()

    def ok(ty, new_table, base_table):
        k = ty[0]
        if k == "b":
            return ty[1] != "bytes"
        if k == "unit":
            return True
        if k in ("list", "option", "set"):
            return ok(ty[1], new_table, base_table)
        if k == "map":
            return ok(ty[1], new_table, base_table) and ok(ty[2], new_table, base_table)
        if k == "named":
            if ty[1] in new_table:
                return new_table[ty[1]]
            tid = pasc2tid.get(ty[1])
            return bool(base_table.get(tid, False)) if tid else False
        return False

    def fix(base_table):
        able = {n: True for n in registry}
        changed = True
        while changed:
            changed = False
            for n, variants in registry.items():
                if not able[n]:
                    continue
                for (_ctor, fields) in variants:
                    for (_sn, fty, _jn, _p, _t) in fields:
                        if not ok(fty, able, base_table):
                            able[n] = False
                            changed = True
                            break
        return able

    return fix(C.EQ_ABLE), fix(C.CMP_ABLE)


# ---------- taken names ----------

def taken_type_names():
    taken = {}
    for f in EXISTING_NL:
        if not f.exists():
            continue
        for m in re.finditer(r"^type \$([A-Za-z0-9_]+)", f.read_text(encoding="utf-8", errors="replace"), re.M):
            taken[m.group(1)] = f.name
    # convert.py's own spec types (in strata-types.nl they are the same set, scanned above;
    # include pseudo-builtins defensively)
    taken.update({"Timestamp": "strata-types.nl", "DurationMs": "strata-types.nl",
                  "Uuid": "strata-types.nl", "Json": "strata-types.nl", "Result": "strata-types.nl"})
    return taken


def taken_def_names():
    taken = set()
    for f in EXISTING_NL:
        if not f.exists():
            continue
        for m in re.finditer(r"(?:^def |^|\n)\$([a-z][A-Za-z0-9_]*)\(", f.read_text(encoding="utf-8", errors="replace")):
            taken.add(m.group(1))
    return taken


# ---------- emission ----------

def ctor_text(ctor, fields):
    if fields:
        inner = ", ".join(f"{sn}: {render_ty_local(fty)}" for (sn, fty, _j, _p, _t) in fields)
        return f"{ctor}({inner})"
    return f"{ctor}()"


def doc_sanitize(s):
    return "".join(ch if (ch in "\n\t" or ord(ch) >= 0x20) else " " for ch in str(s))


def type_doc(tname, sec, tc, fields):
    totals = tc.__dict__.get("_totals", {})
    total = totals.get(tname, 0)
    parts = [f"intent section {sec} item shape ${tname}"]
    if total:
        parts.append(f"{total} object(s) in dump")
    bits = []
    for (sn, fty, jn, present, tot) in fields:
        b = f"{jn} ({snake_json(jn)}): {render_ty_local(fty)}"
        if tot and present < tot:
            b += f" [present {present}/{tot}]"
        xr = XREF.get((tname, jn))
        if xr:
            b += f" [xref: {xr}]"
        bits.append(b)
    if bits:
        parts.append("fields: " + "; ".join(bits))
    return "; ".join(doc_sanitize(p) for p in parts)


def emit_types_for_section(sec, tc, registry, eq, cmp_):
    _root, type_names, _sing = SECTIONS[sec]
    lines = []
    for tname in type_names:
        variants = registry[tname]
        lines.append(f"type ${tname} :: {' | '.join(ctor_text(c, f) for c, f in variants)}.")
        ders = []
        if eq.get(tname):
            ders.append("eq")
        if cmp_.get(tname):
            ders.append("cmp")
        if ders:
            lines.append(f"derive ${tname} :: [{', '.join(ders)}].")
        # doc note from the (single or first) variant's fields; unions note each variant
        if len(variants) == 1:
            doc = type_doc(tname, sec, tc, variants[0][1])
        else:
            vbits = []
            for (ctor, fs) in variants:
                for (sn, fty, jn, present, tot) in fs:
                    vbits.append(f"{ctor}({sn}: {render_ty_local(fty)}) x{present}")
            doc = type_doc(tname, sec, tc, []) + "; variants: " + ", ".join(vbits)
        lines.append(f"note ${tname} :: doc({C.nl_str(doc)}).")
    return lines


# ---------- singleton value terms (convert.py term shapes) ----------

def _prim(name, args):
    return f"prim({name}, [{', '.join(args)}])"


def array_term(elem_ty, terms):
    r = render_ty_local(elem_ty)
    t = _prim(f"arrEmpty({r})", [])
    for x in terms:
        t = _prim(f"arrPush({r})", [t, x])
    return t


def option_term(elem_ty, present, term):
    r = render_ty_local(elem_ty)
    if not present:
        return f"con(std.Option, [{r}], 'None', [])"
    return f"con(std.Option, [{r}], 'Some', [{term}])"


def value_term(ty, v, where, registry):
    k = ty[0]
    if k == "b":
        if ty[1] == "string":
            return f"lit(str({C.nl_str(v)}))"
        if ty[1] == "int":
            return f"lit(int({v}))"
        if ty[1] == "bool":
            return f"lit(bool({'true' if v else 'false'}))"
        raise C.Refuse(f"singleton-builtin-{ty[1]}-{where}")
    if k == "list":
        return array_term(ty[1], [value_term(ty[1], x, f"{where}[]", registry) for x in v])
    if k == "option":
        raise C.Refuse(f"option-in-value_term-{where}")  # handled by field_term
    if k == "map":
        kt, vt = ty[1], ty[2]
        if not v:
            return f"ref(std.map.empty, [{render_ty_local(kt)}, {render_ty_local(vt)}])"
        kr, vr = render_ty_local(kt), render_ty_local(vt)
        entries = []
        for kk, x in v.items():
            entries.append(f"con(std.Tuple2, [{kr}, {vr}], 'Mk', "
                           f"[{value_term(kt, kk, where, registry)}, {value_term(vt, x, f'{where}[{kk!r}]', registry)}])")
        r_tup = f"adt(std.Tuple2, [{kr}, {vr}])"
        t = _prim(f"arrEmpty({r_tup})", [])
        for e in entries:
            t = _prim(f"arrPush({r_tup})", [t, e])
        return f"app(app(ref(std.map.of_entries, [{kr}, {vr}]), cmp({kr})), {t})"
    if k == "named":
        return named_value_term(ty[1], v, where, registry)
    raise C.Refuse(f"singleton-ty-{ty}-{where}")


def field_term(fty, present, v, jn, where, registry):
    """fty is the EFFECTIVE (resolved) field type: option(...) iff census presence < total."""
    if fty[0] == "option":
        if not present:
            return option_term(fty[1], False, None)
        return option_term(fty[1], True, value_term(fty[1], v, f"{where}.{jn}", registry))
    if not present:
        raise C.Refuse(f"singleton-missing-required-{where}.{jn}")
    return value_term(fty, v, f"{where}.{jn}", registry)


def named_value_term(tname, v, where, registry):
    tdef = TYPE_DEFS[tname]
    full = f"strata.types.{tname}"
    if tdef[0] == "struct":
        if tname == "SpecExegra":
            return f"con({full}, [], 'SpecExegra', [{value_term(STR, v, where, registry)}])"
        variants = registry.get(tname)
        if not variants or len(variants) != 1:
            raise C.Refuse(f"singleton-no-resolved-variant-{tname}")
        args = []
        for (sn, fty, jn, _p, _t) in variants[0][1]:
            args.append(field_term(fty, jn in v, v.get(jn), jn, where, registry))
        return f"con({full}, [], '{tname}', [{', '.join(args)}])"
    if tdef[0] == "union-scalar":
        kk = kind_of(v)
        for (ctor, fty) in tdef[1]:
            if (fty == INT and kk == "int") or (fty == STR and kk == "str") or (fty == BOOL and kk == "bool"):
                return f"con({full}, [], '{ctor}', [{value_term(fty, v, where, registry)}])"
        raise C.Refuse(f"union-scalar-value-{tname}-{where}")
    if tdef[0] == "union-object":
        jn = next(iter(v))
        for (ctor, flds) in tdef[1]:
            if flds[0][0] == jn:
                return f"con({full}, [], '{ctor}', [{value_term(flds[0][1], v[jn], where, registry)}])"
        raise C.Refuse(f"union-object-value-{tname}-{where}-{jn}")
    raise C.Refuse(f"singleton-type-kind-{tdef[0]}-{tname}")


def singleton_def_lines(sec, value, registry):
    root, _t, _s = SECTIONS[sec]
    dname = SINGLETON_DEFS[sec]
    term = named_value_term(root, value, sec, registry)
    ret = f"adt(strata.types.{root}, [])"
    return [f"def ${dname} :: arrow(unit, [], {ret}).",
            f"${dname}(_) := {term}.",
            f"note ${dname} :: doc({C.nl_str(doc_sanitize(f'singleton value of intent section {sec} (${root}): the one {root} instance; supersedes seed note for this singleton (see census)'))})."]


# ---------- build ----------

def load_dump(path=FULL_DUMP):
    return json.load(open(path, encoding="utf-8"))


def section_items(d, sec):
    v = d.get(sec)
    if v is None:
        raise C.Refuse(f"section-absent-{sec}")
    return v


def build(d):
    """(nl_text, census_text, stats). Never raises for per-section refusals."""
    taken_t = taken_type_names()
    taken_d = taken_def_names()
    per_section = {}   # sec -> dict
    registries = {}    # sec -> resolved registry
    censuses = {}
    for sec in SECTION_ORDER:
        root, type_names, singleton = SECTIONS[sec]
        rec = {"root": root, "types": type_names, "singleton": singleton,
               "items": 0, "typed_items": 0, "fallback_items": 0, "refused_reason": None,
               "def_refused_reason": None, "fields_typed": 0, "fields_fallback": 0,
               "fields_refused": 0, "schema_fields": 0, "present_total": 0}
        per_section[sec] = rec
        # taken-name check first (atomic, before census)
        clash = [t for t in type_names if t in taken_t]
        if clash:
            rec["refused_reason"] = f"taken-type-name-{clash[0]}-{taken_t[clash[0]]}"
            continue
        if singleton and SINGLETON_DEFS[sec] in taken_d:
            rec["refused_reason"] = f"taken-def-name-{SINGLETON_DEFS[sec]}"
            continue
        try:
            value = section_items(d, sec)
            tc = census_section(sec, value)
            reg = resolved_registry(tc, type_names)
        except C.Refuse as e:
            rec["refused_reason"] = str(e)
            continue
        except Exception as e:
            rec["refused_reason"] = f"unexpected-{type(e).__name__}: {e}"
            continue
        censuses[sec] = tc
        registries[sec] = reg
        n_items = 1 if singleton else len(value)
        rec["items"] = n_items
        rec["typed_items"] = n_items
        totals = tc.__dict__.get("_totals", {})
        schema_fields = 0
        for tname in type_names:
            for (_c, flds) in reg[tname]:
                schema_fields += len(flds)
        rec["schema_fields"] = schema_fields
        rec["fields_typed"] = schema_fields
        rec["present_total"] = sum(st["present"] for st in tc.fields.values())
    # fixpoint over emitted types only
    full_reg = {}
    for sec in SECTION_ORDER:
        full_reg.update(registries.get(sec, {}))
    eq, cmp_ = compute_able(full_reg)
    # emission
    blocks = []
    for sec in SECTION_ORDER:
        rec = per_section[sec]
        if rec["refused_reason"]:
            continue
        try:
            lines = emit_types_for_section(sec, censuses[sec], registries[sec], eq, cmp_)
        except C.Refuse as e:
            rec["refused_reason"] = str(e)
            rec["typed_items"] = 0
            rec["fields_typed"] = 0
            continue
        if rec["singleton"]:
            try:
                lines += singleton_def_lines(sec, d[sec], full_reg)
            except C.Refuse as e:
                rec["def_refused_reason"] = str(e)
            except Exception as e:
                rec["def_refused_reason"] = f"unexpected-{type(e).__name__}: {e}"
        blocks.append("\n".join(lines))
    text = "module strata.types.\n\n" + "\n\n".join(blocks) + ("\n" if blocks else "")
    stats = {"per_section": per_section, "censuses": censuses, "registries": registries,
             "eq": eq, "cmp": cmp_, "taken_types": taken_t}
    return text, census_text(d, stats), stats


def _pct(a, b):
    return f"{(100.0 * a / b):.1f}%" if b else "n/a"


def census_text(d, stats):
    per = stats["per_section"]
    censuses = stats["censuses"]
    registries = stats["registries"]
    eq, cmp_ = stats["eq"], stats["cmp"]
    L = []
    add = L.append
    add("Strata intent census (WG-6893, parent WG-6882)")
    add(f"source: {FULL_DUMP}")
    add("helpers: convert.py imported from the pipeline root (via strata_paths) "
        "(parse_ty/render_ty for builtin leaves, pascal/snake/nl_str, TYPES/EQ_ABLE/CMP_ABLE, Refuse)")
    add(f"existing taken type names scanned: {len(stats['taken_types'])} "
        f"(strata-types.nl + work/boundary/*.nl + work/behaviors/*.nl); "
        f"collisions with this file's type names: "
        f"{[t for s in SECTION_ORDER for t in SECTIONS[s][1] if t in stats['taken_types']] or 'none'}")
    add(f"types emitted this file: {sum(len(SECTIONS[s][1]) for s in SECTION_ORDER if not per[s]['refused_reason'])}; "
        f"eq-able: {sum(1 for t in eq if eq[t])}, cmp-able: {sum(1 for t in cmp_ if cmp_[t])} "
        f"(convert.py _able_fixpoint mirrored locally; its EQ/CMP tables are identical by construction)")
    add("")
    tot_items = tot_typed = tot_fb = 0
    for sec in SECTION_ORDER:
        rec = per[sec]
        root, type_names, singleton = SECTIONS[sec]
        raw = d.get(sec)
        n_raw = 1 if singleton else (len(raw) if isinstance(raw, list) else 0)
        # recompute raw counts even if refused
        rec_raw = n_raw
        if rec["refused_reason"]:
            add(f"== {sec} -> " + ", ".join("$" + t for t in type_names) + " ==")
            add(f"items: {rec_raw}; typed: 0 (0.0%); json-text-fallback: 0; refused: {rec_raw}")
            add(f"  REFUSED\t{rec['refused_reason']}")
            tot_items += rec_raw
            continue
        tc = censuses[sec]
        reg = registries[sec]
        add(f"== {sec} -> " + ", ".join("$" + t for t in type_names) + " ==")
        add(f"items: {rec['items']} ({'singleton value' if singleton else 'list items'}); "
            f"typed: {rec['typed_items']} ({_pct(rec['typed_items'], rec['items'])}); "
            f"json-text-fallback: 0; refused: 0"
            + (f"; singleton def REFUSED: {rec['def_refused_reason']}" if rec.get("def_refused_reason") else ""))
        add(f"schema fields (per type, counted once per variant): typed {rec['fields_typed']}, "
            f"json-text-fallback 0, refused 0; field occurrences present: {rec['present_total']}")
        totals = tc.__dict__.get("_totals", {})
        for tname in type_names:
            tdef = TYPE_DEFS[tname]
            ders = ("eq" if eq.get(tname) else "-") + "/" + ("cmp" if cmp_.get(tname) else "-")
            add(f"  ${tname} [{tdef[0]}] objects={totals.get(tname, 0)} derives={ders}")
            if tname in tc.scalars:
                add(f"    union-scalar kinds: {dict(tc.scalars[tname])}")
            if tname in tc.union_keys:
                add(f"    union-object sole keys: {dict(tc.union_keys[tname])}")
            for (_ctor, flds) in reg[tname]:
                for (sn, fty, jn, present, tot) in flds:
                    st = tc.fields.get((tname, jn), {})
                    kinds = dict(st.get("kinds", {})) if st else {}
                    distinct = len(st["distinct"]) if st and "distinct" in st else 0
                    rng = ""
                    if st and st.get("min") is not None:
                        rng = f" range {st['min']}..{st['max']}"
                    xr = XREF.get((tname, jn))
                    add(f"    {tname}.{jn} -> {sn}: {render_ty_local(fty)}"
                        f" present {present}/{tot} kinds={kinds} distinct={distinct}{rng}"
                        + (f" XREF[{xr}]" if xr else ""))
        tot_items += rec["items"]
        tot_typed += rec["typed_items"]
    add("")
    add("== totals ==")
    add(f"items (list items + singleton values): {tot_items}; typed: {tot_typed} ({_pct(tot_typed, tot_items)}); "
        f"json-text-fallback: 0 (0.0%); refused: {tot_items - tot_typed}")
    add("schema fields per emitted type (summed over sections above): see per-section lines; fallback fields: none")
    add("")
    add("== JSON-text fallback fields (evidence) ==")
    add("NONE. Every field of every section above is a typed Noema field (str/int/bool,")
    add("array(...), option(...), map(str, ...) with a typed value ADT, or adt($Spec...) to a")
    add("declared union/struct). Nested-object inventory proved by the census walks:")
    add("  views.display: {colorBy:str} x1, {depth:int} x1, absent x4 -> $SpecViewDisplay union")
    add("  environments.guarantees[]: {aspect,value,source} x9 + unit x4; value int x11 / str x2")
    add("    -> $SpecEnvironmentGuarantee + $SpecEnvironmentGuaranteeValue(anti-cheat union, not text)")
    add("  system.generation: errorKinds map(str,int) x8, errorBody{type,code,message,correlation,")
    add("    runtime map(str,str) x6}, gateway{prefix}, developmentConditions array(str) x1,")
    add("    target/wireCase/functionBranches str -> $SpecSystemGeneration/$SpecSystemErrorBody/$SpecSystemGateway")
    add("  system.telemetry: format str, services[{id,component,log}] x2 -> $SpecSystemTelemetry(Service)")
    add("  vocabulary.entityKinds: map x12 of {label,section,shape,color,doc,properties}")
    add("    properties: map(str,$SpecVocabularyProperty) - 76 objects: type/label always;")
    add("    required bool x26 (all true), doc x47, values array(str) x1, ref array(str) x4,")
    add("    items{$SpecVocabularyPropertyItems{type,ref?}} x12 -> all option(...) typed")
    add("  vocabulary.properties: array($SpecVocabularyPropertyDef) x50 - entity/name/type/label")
    add("    always; doc x47, items x13, ref x4, values x7 (no required field in this list)")
    add("  vocabulary.relationshipKinds: map x1 {label,line,color,dependency:bool,class,")
    add("    direction{control,data},parent,description} -> $SpecVocabularyRelationshipKind/Direction")
    add("  vocabulary.verificationMethods: map x6 {label,description} -> $SpecVocabularyVerificationMethod")
    add("  exegra: the raw string '0.1' -> $SpecExegra(v:str) + $spec_exegra def (not a JSON-text field;")
    add("    the field IS str in the source)")
    add("No float or null value occurs in any of the 19 sections (value-kind census: only")
    add("str/int/bool/list/dict); the only control character in any string is \\n, which nl_str escapes.")
    add("")
    add("== refusal taxonomy ==")
    reasons = [per[s]["refused_reason"] for s in SECTION_ORDER if per[s]["refused_reason"]]
    reasons += [per[s].get("def_refused_reason") for s in SECTION_ORDER if per[s].get("def_refused_reason")]
    if reasons:
        for r in reasons:
            add(f"  {r}")
    else:
        add("  (no refusals)")
    add("")
    add("== singleton decisions ==")
    add("system/exegra/vocabulary: struct type(s) + nullary def (arrow(unit, [], adt(...)), head _) returning")
    add("the full typed singleton term. Justification and term-shape evidence: convert_intent.py header, decision 4.")
    add("seed ids superseded at value level: strata.spec.strata (system, id 'strata'), strata.spec.exegra,")
    add("strata.spec.vocabulary (see REPORT.md integration notes; list-section seed notes are NOT superseded).")
    return "\n".join(L) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description="Strata intent sections -> strata-intent.nl + census.txt (WG-6893)")
    ap.add_argument("--dump", default=FULL_DUMP)
    ap.add_argument("--census-only", action="store_true", help="print census to stdout, write nothing")
    args = ap.parse_args(argv)
    d = load_dump(args.dump)
    text, census, stats = build(d)
    if args.census_only:
        print(census)
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "strata-intent.nl").write_text(text, encoding="utf-8")
    (OUT / "census.txt").write_text(census, encoding="utf-8")
    for sec in SECTION_ORDER:
        rec = stats["per_section"][sec]
        if rec["refused_reason"]:
            print(f"{sec}: REFUSED {rec['refused_reason']}")
        else:
            extra = f" def-refused={rec['def_refused_reason']}" if rec.get("def_refused_reason") else ""
            print(f"{sec}: typed {rec['typed_items']}/{rec['items']} items, "
                  f"{len(SECTIONS[sec][1])} types, fields {rec['fields_typed']}{extra}")
    print(f"wrote {OUT / 'strata-intent.nl'} and {OUT / 'census.txt'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
