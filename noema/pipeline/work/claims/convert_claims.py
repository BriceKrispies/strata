#!/usr/bin/env python3
"""WG-6892: Strata spec `claims` section -> typed Noema (.nl), module strata.types.

Input:  C:\\Users\\owner\\AppData\\Local\\Temp\\opencode\\strata-spec-full.json  (`claims`, 3837 entities)
Output: strata-claims.nl (beside this script) + census.txt

Honest-conversion rule (owner instruction): every spec field becomes a typed
ADT field with a real Noema type. No field carries compact JSON text in a str.
The genuinely heterogeneous/free-form values in the corpus (data-case `with`
maps, trace-mutation payloads, relation-case tuples, journey act payloads)
become values of the existing typed $Json ADT (strata.types.Json) inside
map/array fields -- never JSON text. Prose/expression fields that are str in
the source (statement, rationale, boundaryDetail, the evaluate `expr`
mini-language text, relationship-kind names, ids) stay str; they are not JSON.

Design:
- kind=requirement (2944) -> $SpecRequirementClaim; kind=invariant/temporal/
  structural (893) -> $SpecModelClaim. Field sets genuinely differ (requirements
  carry ref/area/section/lifecycle/boundary/milestone/realisation/traces/...;
  model claims carry models/faultModel/faultBasis/assumptions/...), so two ADTs.
- `evaluate` (present on all 3837) -> one tagged union $SpecEvaluate with one
  variant per distinct method (22 methods in census), each variant's fields
  mirroring that method's spec keys; absent-in-corpus keys are option(...)
  only where the census shows them sometimes present within that method.
- Closed vocabularies in the corpus become enums (kind, lifecycle, realisation,
  check, faultBasis); an unseen value is a named refusal, not a silent str.
- Cross-reference fields stay str (ids into other dump sections): models ->
  sections/models (e.g. idn-003), ref (KRN-001 ...; always id.upper() for
  requirements), area/section/inSection, boundary, traces, checkedBy, cases,
  faultModel (faultModels section), assumptions, scenarios, behaviors, faults.

Per claim, one constant def holding the typed constructor value, plus a doc
note carrying the full statement/rationale prose, e.g.

  def $spec_requirement_krn_001 :: adt(strata.types.SpecRequirementClaim, []).
  $spec_requirement_krn_001 := con(strata.types.SpecRequirementClaim, [], 'SpecRequirementClaim', [...]).
  note $spec_requirement_krn_001 :: doc("claim krn-001 ref KRN-001 ...").

For requirement claims only, also one supplement property hole (never a
substitute for the typed data above):

  property 'strata.claim.krn-001' :: holds(hole(bool, "spec-requirement-statement-not-formalised")).

The bare form `property KRN-001 :: ...` does NOT lex (KRN is not a recognised
spec prefix; only REQ/AC/TEST/INV/ADR/SCN/WP/DEF are). The quoted-atom form
above was probed with `noema-lang check` and accepted; it lands on exactly the
id `claimOfSpecNote` derives from the seed note `strata.spec.krn-001`.
Set EMIT_PROPERTY_HOLES = False to drop those lines at integration.

Importing this module has no side effects. Run as __main__ for census+emit.
"""
import collections
import json
import pathlib
import re
import sys

sys.path.insert(0, r"C:\Users\owner\AppData\Local\Temp\opencode")
import convert as conv  # translator conventions: nl_str/pascal/snake/prim/app/ref_typed/con_term/con_option/render_ty/Refuse/EQ_ABLE/ty_able

FULL_DUMP = r"C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-full.json"
HERE = pathlib.Path(__file__).resolve().parent
OUT_NL = HERE / "strata-claims.nl"
OUT_CENSUS = HERE / "census.txt"

EMIT_PROPERTY_HOLES = True
PROPERTY_HOLE_REASON = "spec-requirement-statement-not-formalised"

# Siblings whose $Names must not be collided with (checked in census mode).
TAKEN_SCAN = [
    r"C:\dev\noema\out\strata-store\native\strata-types.nl",
    r"C:\dev\noema\out\strata-store\native\work\boundary\strata-records.nl",
    r"C:\dev\noema\out\strata-store\native\work\boundary\strata-contract-types.nl",
    r"C:\dev\noema\out\strata-store\native\work\behaviors\strata-events.nl",
    r"C:\dev\noema\out\strata-store\native\work\behaviors\strata-machines.nl",
]

Refuse = conv.Refuse

# --------------------------------------------------------------------------
# Noema type tuples (convert.py convention) and the ADT catalogue.
# Field lists are (snake_field_name, final_ty_tuple). option(...) is written
# explicitly in the tuple where the census shows the key only sometimes present.
# --------------------------------------------------------------------------
S_B = ("b", "string")
I_B = ("b", "int")
BOOL_B = ("b", "bool")
JSON_B = ("b", "json")


def named(tid):
    return ("named", tid)


def arr(elem):
    return ("list", elem)


def opt(elem):
    return ("option", elem)


def nmap(k, v):
    return ("map", k, v)


def _f(name, ty):
    return (name, ty)


# (tid, [(CtorPascal, [fields])]) -- dependency order for emission.
TYPE_DEFS = [
    ("spec-claim-kind", [
        ("Requirement", []), ("Invariant", []), ("Temporal", []), ("Structural", []),
    ]),
    ("spec-lifecycle", [("Active", [])]),
    ("spec-realisation", [("Checked", []), ("Operational", []), ("Construction", [])]),
    ("spec-check-kind", [
        ("Test", []), ("ModelClaim", []), ("Differential", []), ("Budget", []),
    ]),
    ("spec-fault-basis", [("Fault", []), ("Restatement", [])]),
    ("spec-step-ref", [
        ("EventRef", [_f("event", S_B)]),
        ("TransitionRef", [_f("transition", S_B)]),
    ]),
    ("spec-component-set", [
        ("Single", [_f("value", S_B)]),
        ("Multiple", [_f("values", arr(S_B))]),
        ("TrustZone", [_f("value", S_B)]),
        ("Category", [_f("value", S_B)]),
        ("All", [_f("value", BOOL_B)]),
    ]),
    ("spec-mutate", [
        ("Drop", [_f("index", I_B)]),
        ("Swap", [_f("first", I_B), ("second", I_B)]),
        ("Replace", [_f("index", I_B), ("payload", nmap(S_B, JSON_B))]),
        ("Insert", [_f("index", I_B), ("event", S_B), ("payload", nmap(S_B, JSON_B)), ("time", I_B)]),
    ]),
    ("spec-negative", [
        ("FaultNegative", [_f("scenario", opt(S_B)), _f("faults", arr(S_B)), _f("note", opt(S_B))]),
        ("CaseNegative", [_f("case_name", S_B), _f("with_values", nmap(S_B, JSON_B)), _f("note", S_B)]),
        ("MutateNegative", [_f("mutate", named("spec-mutate")), _f("note", S_B)]),
    ]),
    ("spec-relation-param", [
        ("SpecRelationParam", [_f("name", S_B), _f("kinds", arr(S_B))]),
    ]),
    ("spec-relation", [
        ("SpecRelation", [_f("id", S_B), _f("statement", S_B),
                          _f("params", arr(named("spec-relation-param"))), _f("clauses", arr(S_B))]),
    ]),
    ("spec-case-expect", [
        ("RelationExpect", [_f("relation", S_B), _f("tuples", arr(arr(JSON_B)))]),
        ("RuleExpect", [_f("rule", S_B), _f("holds", BOOL_B)]),
    ]),
    ("spec-data-case", [
        ("SpecDataCase", [_f("name", S_B), _f("fixture", S_B),
                          _f("with_values", opt(nmap(S_B, JSON_B))),
                          _f("expect", arr(named("spec-case-expect")))]),
    ]),
    ("spec-journey-act", [
        ("SpecJourneyAct", [_f("step", I_B), _f("event", S_B), _f("payload", opt(nmap(S_B, JSON_B)))]),
    ]),
    ("spec-journey-expect", [
        ("SpecJourneyExpect", [_f("step", I_B), _f("expr", S_B)]),
    ]),
    ("spec-journey-link", [
        ("SpecJourneyLink", [_f("offline", S_B), _f("online", S_B)]),
    ]),
    ("spec-trace-ref", [
        ("SpecTraceRef", [_f("file", S_B), _f("digest", S_B)]),
    ]),
    ("spec-evaluate", [
        ("Property", []),
        ("Example", []),
        ("Proof", []),
        ("Conformance", []),
        ("Scenario", []),
        ("Budget", []),
        ("StateInvariant", [_f("scenarios", arr(S_B)), _f("expr", S_B), _f("negatives", arr(named("spec-negative")))]),
        ("Eventually", [_f("scenarios", arr(S_B)), _f("occurs", opt(named("spec-step-ref"))),
                        _f("expr", opt(S_B)), _f("negatives", arr(named("spec-negative")))]),
        ("Never", [_f("scenarios", arr(S_B)), _f("occurs", named("spec-step-ref")),
                   _f("trigger", opt(named("spec-step-ref"))), _f("negatives", arr(named("spec-negative")))]),
        ("QuietAfter", [_f("scenarios", arr(S_B)), _f("trigger", named("spec-step-ref")),
                        _f("forbidden", named("spec-step-ref")), _f("bound", I_B), _f("negatives", arr(named("spec-negative")))]),
        ("Precedes", [_f("scenarios", arr(S_B)), _f("first", named("spec-step-ref")),
                      _f("then", named("spec-step-ref")), _f("negatives", arr(named("spec-negative")))]),
        ("Within", [_f("scenarios", arr(S_B)), _f("trigger", named("spec-step-ref")),
                    _f("response", named("spec-step-ref")), _f("bound", I_B), _f("negatives", arr(named("spec-negative")))]),
        ("Refines", [_f("behavior", S_B), _f("scenarios", opt(arr(S_B)))]),
        ("LeanTheorem", [_f("package", S_B), _f("theorem", S_B), _f("about", arr(S_B))]),
        ("OnlyVia", [_f("from", named("spec-component-set")), _f("to", named("spec-component-set")),
                     _f("via", named("spec-component-set")), _f("kinds", opt(arr(S_B)))]),
        ("NoRelationship", [_f("from", named("spec-component-set")), _f("to", named("spec-component-set")),
                            _f("transitive", opt(BOOL_B)), _f("kinds", opt(arr(S_B)))]),
        ("Acyclic", [_f("kinds", arr(S_B)), _f("within", opt(arr(S_B)))]),
        ("DataModel", [_f("rules", arr(S_B)), _f("records", opt(arr(S_B)))]),
        ("DataCases", [_f("relations", arr(named("spec-relation"))), _f("cases", arr(named("spec-data-case"))),
                       _f("negatives", arr(named("spec-negative")))]),
        ("Journey", [_f("journey", S_B), _f("behaviors", arr(S_B)), _f("faults", opt(arr(S_B))),
                     _f("acts", arr(named("spec-journey-act"))), _f("link", opt(named("spec-journey-link"))),
                     _f("expect", arr(named("spec-journey-expect"))), _f("negatives", arr(named("spec-negative")))]),
        ("Replays", [_f("behaviors", arr(S_B)), _f("trace", named("spec-trace-ref")),
                     _f("open", BOOL_B), _f("bound", I_B), _f("negatives", arr(named("spec-negative")))]),
        ("ConformanceInterface", [_f("contract", S_B)]),
    ]),
    ("spec-requirement-claim", [
        ("SpecRequirementClaim", [
            _f("id", S_B),
            _f("ref", S_B),
            _f("kind", named("spec-claim-kind")),
            _f("statement", S_B),
            _f("rationale", S_B),
            _f("area", S_B),
            _f("section", S_B),
            _f("lifecycle", named("spec-lifecycle")),
            _f("boundary", S_B),
            _f("boundary_detail", opt(S_B)),
            _f("milestone", I_B),
            _f("realisation", named("spec-realisation")),
            _f("traces", opt(arr(S_B))),
            _f("in_section", opt(S_B)),
            _f("check_kind", opt(named("spec-check-kind"))),
            _f("checked_by", opt(arr(S_B))),
            _f("cases", opt(arr(S_B))),
            _f("seam", opt(I_B)),
            _f("evaluate", named("spec-evaluate")),
        ]),
    ]),
    ("spec-model-claim", [
        ("SpecModelClaim", [
            _f("id", S_B),
            _f("kind", named("spec-claim-kind")),
            _f("statement", S_B),
            _f("models", opt(S_B)),
            _f("area", opt(S_B)),
            _f("rationale", opt(S_B)),
            _f("evaluate", named("spec-evaluate")),
            _f("fault_model", opt(S_B)),
            _f("fault_basis", opt(named("spec-fault-basis"))),
            _f("assumptions", opt(arr(S_B))),
            _f("subjects", opt(arr(S_B))),
        ]),
    ]),
]

TID_OF = {tid: tid for tid, _ in TYPE_DEFS}

KIND_CTOR = {"requirement": "Requirement", "invariant": "Invariant",
             "temporal": "Temporal", "structural": "Structural"}
LIFECYCLE_CTOR = {"active": "Active"}
REALISATION_CTOR = {"checked": "Checked", "operational": "Operational", "construction": "Construction"}
CHECK_CTOR = {"test": "Test", "model-claim": "ModelClaim", "differential": "Differential", "budget": "Budget"}
FAULTBASIS_CTOR = {"fault": "Fault", "restatement": "Restatement"}

METHOD_ONLY_CTORS = {m: conv.pascal(m) for m in
                     ["property", "example", "proof", "conformance", "scenario", "budget"]}


# --------------------------------------------------------------------------
# eq/cmp ability, computed locally over our types + convert.py's tables
# (greatest fixpoint, mirroring convert._able_fixpoint / ty_able).
# --------------------------------------------------------------------------
def _able_table(kind):
    base = conv.EQ_ABLE if kind == "eq" else conv.CMP_ABLE
    able = dict(base)
    for tid, _ in TYPE_DEFS:
        able[tid] = True

    def ok(ty):
        if ty[0] == "b":
            return ty[1] != "bytes"
        if ty[0] == "unit":
            return True
        if ty[0] in ("list", "option", "set"):
            return ok(ty[1])
        if ty[0] == "map":
            return ok(ty[1]) and ok(ty[2])
        if ty[0] == "named":
            return able.get(ty[1], False)
        return False

    changed = True
    while changed:
        changed = False
        for tid, variants in TYPE_DEFS:
            if not able[tid]:
                continue
            for _ctor, fields in variants:
                for _fname, fty in fields:
                    if not ok(fty):
                        able[tid] = False
                        changed = True
                        break
    return able


EQ_LOCAL = _able_table("eq")
CMP_LOCAL = _able_table("cmp")


def derive_list(tid):
    out = []
    if conv.ty_able(("named", tid), EQ_LOCAL):
        out.append("eq")
    if conv.ty_able(("named", tid), CMP_LOCAL):
        out.append("cmp")
    return out


# --------------------------------------------------------------------------
# Term builders. `used_json` is a per-entity flag set when any $Json value is
# built (for the census subcount; $Json is a typed ADT, not a fallback).
# --------------------------------------------------------------------------
class Ctx:
    def __init__(self):
        self.used_json = False


def need_str(v, what):
    if not isinstance(v, str):
        raise Refuse(f"type-mismatch-{what}-expected-str-got-{type(v).__name__}")
    return v


def need_int(v, what):
    if isinstance(v, bool) or not isinstance(v, int):
        raise Refuse(f"type-mismatch-{what}-expected-int-got-{type(v).__name__}")
    return v


def need_bool(v, what):
    if not isinstance(v, bool):
        raise Refuse(f"type-mismatch-{what}-expected-bool-got-{type(v).__name__}")
    return v


def need_list(v, what):
    if not isinstance(v, list):
        raise Refuse(f"type-mismatch-{what}-expected-list-got-{type(v).__name__}")
    return v


def need_dict(v, what):
    if not isinstance(v, dict):
        raise Refuse(f"type-mismatch-{what}-expected-object-got-{type(v).__name__}")
    return v


def lit_str(v):
    return f"lit(str({conv.nl_str(need_str(v, 'str'))}))"


def lit_int(v):
    return f"lit(int({need_int(v, 'int')}))"


def lit_bool(v):
    return f"lit(bool({'true' if need_bool(v, 'bool') else 'false'}))"


class _RawTy:
    """A ty tuple whose render is precomputed (for std.Tuple2)."""
    def __init__(self, rendered):
        self.rendered = rendered


def render_ty(ty):
    if isinstance(ty, _RawTy):
        return ty.rendered
    return conv.render_ty(ty)


def arr_term(elem_ty, terms):
    """Array literal term, convert.py e_list convention (arrEmpty/arrPush fold)."""
    et = render_ty(elem_ty)
    term = conv.prim(f"arrEmpty({et})", [])
    for t in terms:
        term = conv.prim(f"arrPush({et})", [term, t])
    return term


def _arr_term2(elem_ty, terms):
    return arr_term(elem_ty, terms)


def arr_str_term(values, what):
    return arr_term(S_B, [lit_str(v) for v in need_list(values, what)])


def opt_term(elem_ty, term_or_none):
    # conv.con_option renders the elem ty via conv.render_ty; only plain
    # convert.py ty tuples reach here (never _RawTy).
    return conv.con_option(elem_ty, term_or_none)


def _tuple2_ty(k_ty, v_ty):
    return _RawTy(f"adt(std.Tuple2, [{render_ty(k_ty)}, {render_ty(v_ty)}])")


def map_term(k_ty, v_ty, entries):
    """entries: list of (raw_key, key_term, val_term). Sorted by raw key."""
    kt, vt = render_ty(k_ty), render_ty(v_ty)
    if not entries:
        return conv.ref_typed("std.map.empty", [kt, vt])
    pairs = []
    for _raw, kterm, vterm in sorted(entries, key=lambda e: e[0]):
        pairs.append(f"con(std.Tuple2, [{kt}, {vt}], 'Mk', [{kterm}, {vterm}])")
    arr = arr_term(_tuple2_ty(k_ty, v_ty), pairs)
    return conv.app(conv.app(conv.ref_typed("std.map.of_entries", [kt, vt]), f"cmp({kt})"), arr)


def json_term(ctx, v):
    ctx.used_json = True
    if v is None:
        return conv.con_term("json", "JNull", [])
    if isinstance(v, bool):
        return conv.con_term("json", "JBool", [lit_bool(v)])
    if isinstance(v, int):
        return conv.con_term("json", "JNum", [lit_str(str(v))])
    if isinstance(v, float):
        # No float occurs in the claims census; keep repr text faithful.
        return conv.con_term("json", "JNum", [lit_str(repr(v))])
    if isinstance(v, str):
        return conv.con_term("json", "JStr", [lit_str(v)])
    if isinstance(v, list):
        inner = _arr_term2(JSON_B, [json_term(ctx, x) for x in v])
        return conv.con_term("json", "JList", [inner])
    if isinstance(v, dict):
        entries = [(k, lit_str(k), json_term(ctx, val)) for k, val in v.items()]
        return conv.con_term("json", "JObject", [map_term(S_B, JSON_B, entries)])
    raise Refuse(f"json-type-{type(v).__name__}")


def json_map_term(ctx, v, what):
    need_dict(v, what)
    entries = [(k, lit_str(k), json_term(ctx, val)) for k, val in v.items()]
    return map_term(S_B, JSON_B, entries)


def enum_term(tid, ctor):
    return conv.con_term(tid, ctor, [])


def enum_from(table, v, what):
    need_str(v, what)
    if v not in table:
        raise Refuse(f"enum-value-not-in-census-{what}-{v}")
    return table[v]


def step_ref_term(v, what):
    need_dict(v, what)
    if set(v) == {"event"}:
        return conv.con_term("spec-step-ref", "EventRef", [lit_str(v["event"])])
    if set(v) == {"transition"}:
        return conv.con_term("spec-step-ref", "TransitionRef", [lit_str(v["transition"])])
    raise Refuse(f"stepref-shape-{what}-{sorted(v)}")


def component_set_term(v, what):
    if isinstance(v, str):
        return conv.con_term("spec-component-set", "Single", [lit_str(v)])
    if isinstance(v, list):
        return conv.con_term("spec-component-set", "Multiple", [arr_str_term(v, what)])
    if isinstance(v, dict):
        if set(v) == {"trustZone"}:
            return conv.con_term("spec-component-set", "TrustZone", [lit_str(v["trustZone"])])
        if set(v) == {"category"}:
            return conv.con_term("spec-component-set", "Category", [lit_str(v["category"])])
        if set(v) == {"all"}:
            return conv.con_term("spec-component-set", "All", [lit_bool(v["all"])])
        raise Refuse(f"component-set-shape-{what}-{sorted(v)}")
    raise Refuse(f"component-set-type-{what}-{type(v).__name__}")


def mutate_term(ctx, m):
    need_dict(m, "mutate")
    keys = set(m)
    if keys == {"drop"}:
        return conv.con_term("spec-mutate", "Drop", [lit_int(m["drop"])])
    if keys == {"swap"}:
        vals = need_list(m["swap"], "mutate.swap")
        if len(vals) != 2:
            raise Refuse(f"mutate-swap-arity-{len(vals)}")
        return conv.con_term("spec-mutate", "Swap", [lit_int(vals[0]), lit_int(vals[1])])
    if keys == {"replace"}:
        r = need_dict(m["replace"], "mutate.replace")
        if set(r) != {"index", "payload"}:
            raise Refuse(f"mutate-replace-keys-{sorted(r)}")
        return conv.con_term("spec-mutate", "Replace",
                             [lit_int(r["index"]), json_map_term(ctx, r["payload"], "mutate.replace.payload")])
    if keys == {"insert"}:
        r = need_dict(m["insert"], "mutate.insert")
        if set(r) != {"index", "event", "payload", "time"}:
            raise Refuse(f"mutate-insert-keys-{sorted(r)}")
        return conv.con_term("spec-mutate", "Insert",
                             [lit_int(r["index"]), lit_str(r["event"]),
                              json_map_term(ctx, r["payload"], "mutate.insert.payload"), lit_int(r["time"])])
    raise Refuse(f"mutate-shape-{sorted(keys)}")


def negative_term(ctx, n):
    need_dict(n, "negative")
    keys = set(n)
    if keys == {"mutate", "note"}:
        return conv.con_term("spec-negative", "MutateNegative",
                             [mutate_term(ctx, n["mutate"]), lit_str(n["note"])])
    if keys == {"case", "with", "note"}:
        return conv.con_term("spec-negative", "CaseNegative",
                             [lit_str(n["case"]), json_map_term(ctx, n["with"], "negative.with"), lit_str(n["note"])])
    if keys <= {"scenario", "faults", "note"} and "faults" in keys:
        scen = opt_term(S_B, lit_str(n["scenario"]) if "scenario" in n else None)
        note = opt_term(S_B, lit_str(n["note"]) if "note" in n else None)
        return conv.con_term("spec-negative", "FaultNegative",
                             [scen, arr_str_term(n["faults"], "negative.faults"), note])
    raise Refuse(f"negative-shape-{sorted(keys)}")


def negatives_term(ctx, ev):
    return _arr_term2(named("spec-negative"),
                      [negative_term(ctx, n) for n in need_list(ev.get("negatives", []), "evaluate.negatives")])


def scenarios_term(v):
    return arr_str_term(v, "evaluate.scenarios")


def relation_param_term(p):
    need_dict(p, "relation.params[]")
    if set(p) != {"name", "kinds"}:
        raise Refuse(f"relation-param-keys-{sorted(p)}")
    return conv.con_term("spec-relation-param", "SpecRelationParam",
                         [lit_str(p["name"]), arr_str_term(p["kinds"], "relation.param.kinds")])


def relation_term(r):
    need_dict(r, "relation")
    if set(r) != {"id", "statement", "params", "clauses"}:
        raise Refuse(f"relation-keys-{sorted(r)}")
    return conv.con_term("spec-relation", "SpecRelation",
                         [lit_str(r["id"]), lit_str(r["statement"]),
                          _arr_term2(named("spec-relation-param"),
                                     [relation_param_term(p) for p in need_list(r["params"], "relation.params")]),
                          arr_str_term(r["clauses"], "relation.clauses")])


def case_expect_term(ctx, e):
    need_dict(e, "case.expect[]")
    keys = set(e)
    if keys == {"relation", "tuples"}:
        tuples = []
        for tup in need_list(e["tuples"], "expect.tuples"):
            need_list(tup, "expect.tuples[]")
            tuples.append(_arr_term2(JSON_B, [json_term(ctx, x) for x in tup]))
        return conv.con_term("spec-case-expect", "RelationExpect",
                             [lit_str(e["relation"]), _arr_term2(arr(JSON_B), tuples)])
    if keys == {"rule", "holds"}:
        return conv.con_term("spec-case-expect", "RuleExpect",
                             [lit_str(e["rule"]), lit_bool(e["holds"])])
    raise Refuse(f"case-expect-shape-{sorted(keys)}")


def data_case_term(ctx, c):
    need_dict(c, "evaluate.cases[]")
    keys = set(c)
    if not keys <= {"name", "fixture", "with", "expect"} or not {"name", "fixture", "expect"} <= keys:
        raise Refuse(f"data-case-keys-{sorted(keys)}")
    with_t = opt_term(nmap(S_B, JSON_B),
                      json_map_term(ctx, c["with"], "case.with") if "with" in c else None)
    return conv.con_term("spec-data-case", "SpecDataCase",
                         [lit_str(c["name"]), lit_str(c["fixture"]), with_t,
                          _arr_term2(named("spec-case-expect"),
                                     [case_expect_term(ctx, e) for e in need_list(c["expect"], "case.expect")])])


def journey_act_term(ctx, a):
    need_dict(a, "journey.acts[]")
    keys = set(a)
    if not keys <= {"step", "event", "payload"} or not {"step", "event"} <= keys:
        raise Refuse(f"journey-act-keys-{sorted(keys)}")
    payload = opt_term(nmap(S_B, JSON_B),
                       json_map_term(ctx, a["payload"], "act.payload") if "payload" in a else None)
    return conv.con_term("spec-journey-act", "SpecJourneyAct",
                         [lit_int(a["step"]), lit_str(a["event"]), payload])


def journey_expect_term(e):
    need_dict(e, "journey.expect[]")
    if set(e) != {"step", "expr"}:
        raise Refuse(f"journey-expect-keys-{sorted(e)}")
    return conv.con_term("spec-journey-expect", "SpecJourneyExpect", [lit_int(e["step"]), lit_str(e["expr"])])


def journey_link_term(v):
    need_dict(v, "journey.link")
    if set(v) != {"offline", "online"}:
        raise Refuse(f"journey-link-keys-{sorted(v)}")
    return conv.con_term("spec-journey-link", "SpecJourneyLink", [lit_str(v["offline"]), lit_str(v["online"])])


def trace_ref_term(v):
    need_dict(v, "evaluate.trace")
    if set(v) != {"file", "digest"}:
        raise Refuse(f"trace-ref-keys-{sorted(v)}")
    return conv.con_term("spec-trace-ref", "SpecTraceRef", [lit_str(v["file"]), lit_str(v["digest"])])


def _req_keys(ev, allowed, required, ctor_name):
    keys = set(ev) - {"method"}
    if not required <= keys or not keys <= allowed:
        raise Refuse(f"evaluate-{ctor_name}-keys-{sorted(keys)}")


def evaluate_term(ctx, ev):
    need_dict(ev, "evaluate")
    method = need_str(ev.get("method"), "evaluate.method")
    if method in METHOD_ONLY_CTORS:
        _req_keys(ev, set(), set(), method)
        return conv.con_term("spec-evaluate", METHOD_ONLY_CTORS[method], [])
    if method == "state-invariant":
        _req_keys(ev, {"scenarios", "expr", "negatives"}, {"scenarios", "expr", "negatives"}, method)
        return conv.con_term("spec-evaluate", "StateInvariant",
                             [scenarios_term(ev["scenarios"]), lit_str(ev["expr"]), negatives_term(ctx, ev)])
    if method == "eventually":
        _req_keys(ev, {"scenarios", "occurs", "expr", "negatives"}, {"scenarios", "negatives"}, method)
        has_o, has_e = "occurs" in ev, "expr" in ev
        if has_o == has_e:
            raise Refuse(f"evaluate-eventually-occurs-xor-expr-{sorted(ev)}")
        return conv.con_term("spec-evaluate", "Eventually",
                             [scenarios_term(ev["scenarios"]),
                              opt_term(named("spec-step-ref"), step_ref_term(ev["occurs"], "eventually.occurs") if has_o else None),
                              opt_term(S_B, lit_str(ev["expr"]) if has_e else None),
                              negatives_term(ctx, ev)])
    if method == "never":
        _req_keys(ev, {"scenarios", "occurs", "trigger", "negatives"}, {"scenarios", "occurs", "negatives"}, method)
        return conv.con_term("spec-evaluate", "Never",
                             [scenarios_term(ev["scenarios"]), step_ref_term(ev["occurs"], "never.occurs"),
                              opt_term(named("spec-step-ref"), step_ref_term(ev["trigger"], "never.trigger") if "trigger" in ev else None),
                              negatives_term(ctx, ev)])
    if method == "quiet-after":
        _req_keys(ev, {"scenarios", "trigger", "forbidden", "bound", "negatives"},
                  {"scenarios", "trigger", "forbidden", "bound", "negatives"}, method)
        return conv.con_term("spec-evaluate", "QuietAfter",
                             [scenarios_term(ev["scenarios"]), step_ref_term(ev["trigger"], "quiet-after.trigger"),
                              step_ref_term(ev["forbidden"], "quiet-after.forbidden"), lit_int(ev["bound"]),
                              negatives_term(ctx, ev)])
    if method == "precedes":
        _req_keys(ev, {"scenarios", "first", "then", "negatives"}, {"scenarios", "first", "then", "negatives"}, method)
        return conv.con_term("spec-evaluate", "Precedes",
                             [scenarios_term(ev["scenarios"]), step_ref_term(ev["first"], "precedes.first"),
                              step_ref_term(ev["then"], "precedes.then"), negatives_term(ctx, ev)])
    if method == "within":
        _req_keys(ev, {"scenarios", "trigger", "response", "bound", "negatives"},
                  {"scenarios", "trigger", "response", "bound", "negatives"}, method)
        return conv.con_term("spec-evaluate", "Within",
                             [scenarios_term(ev["scenarios"]), step_ref_term(ev["trigger"], "within.trigger"),
                              step_ref_term(ev["response"], "within.response"), lit_int(ev["bound"]),
                              negatives_term(ctx, ev)])
    if method == "refines":
        _req_keys(ev, {"behavior", "scenarios"}, {"behavior"}, method)
        return conv.con_term("spec-evaluate", "Refines",
                             [lit_str(ev["behavior"]),
                              opt_term(arr(S_B), scenarios_term(ev["scenarios"]) if "scenarios" in ev else None)])
    if method == "lean-theorem":
        _req_keys(ev, {"package", "theorem", "about"}, {"package", "theorem", "about"}, method)
        return conv.con_term("spec-evaluate", "LeanTheorem",
                             [lit_str(ev["package"]), lit_str(ev["theorem"]), arr_str_term(ev["about"], "lean.about")])
    if method == "only-via":
        _req_keys(ev, {"from", "to", "via", "kinds"}, {"from", "to", "via"}, method)
        return conv.con_term("spec-evaluate", "OnlyVia",
                             [component_set_term(ev["from"], "only-via.from"), component_set_term(ev["to"], "only-via.to"),
                              component_set_term(ev["via"], "only-via.via"),
                              opt_term(arr(S_B), arr_str_term(ev["kinds"], "only-via.kinds") if "kinds" in ev else None)])
    if method == "no-relationship":
        _req_keys(ev, {"from", "to", "transitive", "kinds"}, {"from", "to"}, method)
        return conv.con_term("spec-evaluate", "NoRelationship",
                             [component_set_term(ev["from"], "no-relationship.from"), component_set_term(ev["to"], "no-relationship.to"),
                              opt_term(BOOL_B, lit_bool(ev["transitive"]) if "transitive" in ev else None),
                              opt_term(arr(S_B), arr_str_term(ev["kinds"], "no-relationship.kinds") if "kinds" in ev else None)])
    if method == "acyclic":
        _req_keys(ev, {"kinds", "within"}, {"kinds"}, method)
        return conv.con_term("spec-evaluate", "Acyclic",
                             [arr_str_term(ev["kinds"], "acyclic.kinds"),
                              opt_term(arr(S_B), arr_str_term(ev["within"], "acyclic.within") if "within" in ev else None)])
    if method == "data-model":
        _req_keys(ev, {"rules", "records"}, {"rules"}, method)
        return conv.con_term("spec-evaluate", "DataModel",
                             [arr_str_term(ev["rules"], "data-model.rules"),
                              opt_term(arr(S_B), arr_str_term(ev["records"], "data-model.records") if "records" in ev else None)])
    if method == "data-cases":
        _req_keys(ev, {"relations", "cases", "negatives"}, {"relations", "cases", "negatives"}, method)
        return conv.con_term("spec-evaluate", "DataCases",
                             [_arr_term2(named("spec-relation"),
                                         [relation_term(r) for r in need_list(ev["relations"], "data-cases.relations")]),
                              _arr_term2(named("spec-data-case"),
                                         [data_case_term(ctx, c) for c in need_list(ev["cases"], "data-cases.cases")]),
                              negatives_term(ctx, ev)])
    if method == "journey":
        _req_keys(ev, {"journey", "behaviors", "faults", "acts", "link", "expect", "negatives"},
                  {"journey", "behaviors", "acts", "expect", "negatives"}, method)
        return conv.con_term("spec-evaluate", "Journey",
                             [lit_str(ev["journey"]), arr_str_term(ev["behaviors"], "journey.behaviors"),
                              opt_term(arr(S_B), arr_str_term(ev["faults"], "journey.faults") if "faults" in ev else None),
                              _arr_term2(named("spec-journey-act"), [journey_act_term(ctx, a) for a in need_list(ev["acts"], "journey.acts")]),
                              opt_term(named("spec-journey-link"), journey_link_term(ev["link"]) if "link" in ev else None),
                              _arr_term2(named("spec-journey-expect"), [journey_expect_term(e) for e in need_list(ev["expect"], "journey.expect")]),
                              negatives_term(ctx, ev)])
    if method == "replays":
        _req_keys(ev, {"behaviors", "trace", "open", "bound", "negatives"},
                  {"behaviors", "trace", "open", "bound", "negatives"}, method)
        return conv.con_term("spec-evaluate", "Replays",
                             [arr_str_term(ev["behaviors"], "replays.behaviors"), trace_ref_term(ev["trace"]),
                              lit_bool(ev["open"]), lit_int(ev["bound"]), negatives_term(ctx, ev)])
    if method == "conformance-interface":
        _req_keys(ev, {"contract"}, {"contract"}, method)
        return conv.con_term("spec-evaluate", "ConformanceInterface", [lit_str(ev["contract"])])
    raise Refuse(f"evaluate-method-not-in-census-{method}")


# --------------------------------------------------------------------------
# Claim-level conversion.
# --------------------------------------------------------------------------
REQ_REQUIRED = {"id", "kind", "statement", "rationale", "evaluate", "ref", "area",
                "section", "lifecycle", "boundary", "milestone", "realisation"}
REQ_OPTIONAL = {"boundaryDetail", "traces", "inSection", "check", "checkedBy", "cases", "seam"}
MODEL_REQUIRED = {"id", "kind", "statement", "evaluate"}
MODEL_OPTIONAL = {"models", "area", "rationale", "faultModel", "faultBasis", "assumptions", "subjects"}


def _coverage(cl, required, optional, adt_name):
    keys = set(cl)
    if not required <= keys:
        raise Refuse(f"{adt_name}-missing-required-{sorted(required - keys)}")
    extra = keys - required - optional
    if extra:
        raise Refuse(f"{adt_name}-unknown-field-{sorted(extra)}")


def requirement_term(ctx, cl):
    _coverage(cl, REQ_REQUIRED, REQ_OPTIONAL, "SpecRequirementClaim")
    args = [
        lit_str(cl["id"]),
        lit_str(cl["ref"]),
        enum_term("spec-claim-kind", enum_from(KIND_CTOR, cl["kind"], "kind")),
        lit_str(cl["statement"]),
        lit_str(cl["rationale"]),
        lit_str(cl["area"]),
        lit_str(cl["section"]),
        enum_term("spec-lifecycle", enum_from(LIFECYCLE_CTOR, cl["lifecycle"], "lifecycle")),
        lit_str(cl["boundary"]),
        opt_term(S_B, lit_str(cl["boundaryDetail"]) if "boundaryDetail" in cl else None),
        lit_int(cl["milestone"]),
        enum_term("spec-realisation", enum_from(REALISATION_CTOR, cl["realisation"], "realisation")),
        opt_term(arr(S_B), arr_str_term(cl["traces"], "traces") if "traces" in cl else None),
        opt_term(S_B, lit_str(cl["inSection"]) if "inSection" in cl else None),
        opt_term(named("spec-check-kind"),
                 enum_term("spec-check-kind", enum_from(CHECK_CTOR, cl["check"], "check")) if "check" in cl else None),
        opt_term(arr(S_B), arr_str_term(cl["checkedBy"], "checkedBy") if "checkedBy" in cl else None),
        opt_term(arr(S_B), arr_str_term(cl["cases"], "cases") if "cases" in cl else None),
        opt_term(I_B, lit_int(cl["seam"]) if "seam" in cl else None),
        evaluate_term(ctx, cl["evaluate"]),
    ]
    return conv.con_term("spec-requirement-claim", "SpecRequirementClaim", args)


def model_term(ctx, cl):
    _coverage(cl, MODEL_REQUIRED, MODEL_OPTIONAL, "SpecModelClaim")
    args = [
        lit_str(cl["id"]),
        enum_term("spec-claim-kind", enum_from(KIND_CTOR, cl["kind"], "kind")),
        lit_str(cl["statement"]),
        opt_term(S_B, lit_str(cl["models"]) if "models" in cl else None),
        opt_term(S_B, lit_str(cl["area"]) if "area" in cl else None),
        opt_term(S_B, lit_str(cl["rationale"]) if "rationale" in cl else None),
        evaluate_term(ctx, cl["evaluate"]),
        opt_term(S_B, lit_str(cl["faultModel"]) if "faultModel" in cl else None),
        opt_term(named("spec-fault-basis"),
                 enum_term("spec-fault-basis", enum_from(FAULTBASIS_CTOR, cl["faultBasis"], "faultBasis")) if "faultBasis" in cl else None),
        opt_term(arr(S_B), arr_str_term(cl["assumptions"], "assumptions") if "assumptions" in cl else None),
        opt_term(arr(S_B), arr_str_term(cl["subjects"], "subjects") if "subjects" in cl else None),
    ]
    return conv.con_term("spec-model-claim", "SpecModelClaim", args)


def def_name_for(cl):
    slug = need_str(cl.get("id"), "id").replace("-", "_")
    if not re.fullmatch(r"[a-z0-9_]+", slug):
        raise Refuse(f"bad-slug-{cl.get('id')}")
    prefix = "spec_requirement_" if cl.get("kind") == "requirement" else "spec_model_"
    return prefix + slug


def doc_text(cl):
    if cl.get("kind") == "requirement":
        txt = (f"claim {cl['id']} ref {cl['ref']} (area {cl['area']}; section {cl['section']}; "
               f"milestone {cl['milestone']}; boundary {cl['boundary']}"
               + (f"; inSection {cl['inSection']}" if "inSection" in cl else "")
               + f"); statement: {cl['statement']} rationale: {cl['rationale']}")
        if "boundaryDetail" in cl:
            txt += f" boundary detail: {cl['boundaryDetail']}"
        return txt
    txt = (f"claim {cl['id']}; kind {cl['kind']}; models {cl.get('models', '(none)')}; "
           f"statement: {cl['statement']}")
    if "rationale" in cl:
        txt += f" rationale: {cl['rationale']}"
    return txt


def claim_clauses(cl):
    """Returns (lines, used_json). Raises Refuse on any unconvertible shape."""
    ctx = Ctx()
    name = def_name_for(cl)
    if cl.get("kind") == "requirement":
        term, tid = requirement_term(ctx, cl), "spec-requirement-claim"
    elif cl.get("kind") in ("invariant", "temporal", "structural"):
        term, tid = model_term(ctx, cl), "spec-model-claim"
    else:
        raise Refuse(f"kind-not-in-census-{cl.get('kind')}")
    ty = conv.nl_ty_name(tid)
    lines = [
        f"def ${name} :: adt({ty}, []).",
        f"${name} := {term}.",
        f"note ${name} :: doc({conv.nl_str(doc_text(cl))}).",
    ]
    if EMIT_PROPERTY_HOLES and cl.get("kind") == "requirement":
        lines.append(
            f"property 'strata.claim.{cl['id']}' :: holds(hole(bool, \"{PROPERTY_HOLE_REASON}\")).")
    return lines, ctx.used_json


def type_clauses():
    lines = ["module strata.types.", ""]
    for tid, variants in TYPE_DEFS:
        name = conv.pascal(tid)
        ctor_strs = []
        for ctor, fields in variants:
            if fields:
                inner = ", ".join(f"{fname}: {render_ty(fty)}" for fname, fty in fields)
                ctor_strs.append(f"{ctor}({inner})")
            else:
                ctor_strs.append(f"{ctor}()")
        lines.append(f"type ${name} :: {' | '.join(ctor_strs)}.")
        dl = derive_list(tid)
        if dl:
            lines.append(f"derive ${name} :: [{', '.join(dl)}].")
    lines.append("")
    return lines


# --------------------------------------------------------------------------
# Census + emission.
# --------------------------------------------------------------------------
def shape_str(v):
    if isinstance(v, dict):
        return "{" + ",".join(f"{k}:{shape_str(v[k])}" for k in sorted(v)) + "}"
    if isinstance(v, list):
        if not v:
            return "[]"
        return "[" + "|".join(sorted({shape_str(x) for x in v})) + "]"
    return type(v).__name__


def census_of(claims):
    by_kind = collections.Counter(cl.get("kind") for cl in claims)
    field_counts = collections.Counter()
    field_types = collections.defaultdict(collections.Counter)
    for cl in claims:
        for k, v in cl.items():
            field_counts[k] += 1
            field_types[k][type(v).__name__] += 1
    field_sets = collections.defaultdict(collections.Counter)
    for cl in claims:
        field_sets[cl.get("kind")][tuple(sorted(cl))] += 1
    method_counts = collections.Counter(cl["evaluate"].get("method") for cl in claims)
    method_keysets = collections.defaultdict(collections.Counter)
    for cl in claims:
        ev = cl["evaluate"]
        method_keysets[ev.get("method")][tuple(sorted(ev))] += 1
    eval_shapes = collections.Counter(shape_str(cl["evaluate"]) for cl in claims)
    enum_fields = {}
    for f in ["kind", "lifecycle", "realisation", "check", "faultBasis", "area", "section",
              "boundary", "faultModel", "milestone", "seam"]:
        enum_fields[f] = collections.Counter(cl[f] for cl in claims if f in cl)
    return {
        "by_kind": by_kind, "field_counts": field_counts, "field_types": field_types,
        "field_sets": field_sets, "method_counts": method_counts,
        "method_keysets": method_keysets, "eval_shapes": eval_shapes,
        "enum_fields": enum_fields,
    }


def taken_names():
    names = set()
    for p in TAKEN_SCAN:
        try:
            t = pathlib.Path(p).read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        names |= set(re.findall(r"type \$([A-Za-z0-9_]+)", t))
        names |= set(re.findall(r"def \$([A-Za-z0-9_]+)", t))
    return names


def convert_all(claims):
    """Returns (lines, outcomes) where outcomes maps id -> (status, reason, used_json)."""
    lines = type_clauses()
    outcomes = {}
    seen_defnames = set()
    for cl in claims:
        cid = cl.get("id", "?")
        try:
            name = def_name_for(cl)
            if name in seen_defnames:
                raise Refuse(f"def-name-collision-{name}")
            seen_defnames.add(name)
            cl_lines, used_json = claim_clauses(cl)
            lines.extend(cl_lines)
            outcomes[cid] = ("fully-typed", "", used_json)
        except Refuse as e:
            outcomes[cid] = ("refused", str(e), False)
    return lines, outcomes


def render_census(claims, cen, outcomes, lines):
    total = len(claims)
    fully = [i for i, (s, _r, _j) in outcomes.items() if s == "fully-typed"]
    refused = [(i, r) for i, (s, r, _j) in outcomes.items() if s == "refused"]
    json_entities = [i for i, (s, _r, j) in outcomes.items() if s == "fully-typed" and j]
    out = []
    out.append("WG-6892 census -- Strata spec `claims` section -> typed Noema (strata-claims.nl)")
    out.append(f"source: {FULL_DUMP}")
    out.append(f"entities: {total}")
    out.append("")
    out.append("== kinds ==")
    for k, n in sorted(cen["by_kind"].items(), key=lambda kv: -kv[1]):
        out.append(f"  {k}: {n}")
    out.append("")
    out.append("== top-level fields (presence, python types) ==")
    for f, n in cen["field_counts"].most_common():
        out.append(f"  {f}: {n} {dict(cen['field_types'][f])}")
    out.append("")
    out.append("== field sets by kind ==")
    for kind in sorted(cen["field_sets"]):
        out.append(f"  kind={kind} total={sum(cen['field_sets'][kind].values())} distinct={len(cen['field_sets'][kind])}")
        for fs, n in cen["field_sets"][kind].most_common():
            out.append(f"    {n} x {list(fs)}")
    out.append("")
    out.append("== closed-vocabulary fields (distinct values) ==")
    for f, counter in cen["enum_fields"].items():
        top = counter.most_common(8)
        out.append(f"  {f}: {len(counter)} distinct; top: {top}")
    out.append("")
    out.append("== evaluate.method census ==")
    for m, n in cen["method_counts"].most_common():
        out.append(f"  {m}: {n}")
        for ks, kn in cen["method_keysets"][m].most_common():
            out.append(f"      {kn} x keys={list(ks)}")
    out.append(f"  distinct deep evaluate shapes: {len(cen['eval_shapes'])}")
    out.append("")
    out.append("== outcome counts (reconciles to entities) ==")
    out.append(f"  fully typed (no JSON-text fallback field): {len(fully)}")
    out.append(f"    of which carrying at least one $Json-typed value (typed ADT, not text): {len(json_entities)}")
    out.append(f"  with any JSON-text fallback field: 0 (none by construction; see below)")
    out.append(f"  refused: {len(refused)}")
    out.append(f"  check: {len(fully)} + 0 + {len(refused)} = {len(fully) + len(refused)} (entities {total})")
    if refused:
        out.append("  refusals:")
        for i, r in refused:
            out.append(f"    {i}: {r}")
    out.append("")
    out.append("== JSON-text fallback fields ==")
    out.append("  NONE. Every field is a typed Noema field (str/int/bool/array/map/option/named ADT).")
    out.append("  Genuinely heterogeneous sub-values (census evidence below) use the existing")
    out.append("  typed $Json ADT (strata.types.Json: JNull/JBool/JNum/JStr/JList/JObject),")
    out.append("  never JSON text in a str:")
    out.append("    - evaluate.data-cases cases[].with and negatives[].with: map(str,$Json);")
    out.append("      values observed: str, list[str], int, null (14 negatives, 1 case).")
    out.append("    - evaluate.replays negatives[].mutate replace/insert payloads: map(str,$Json);")
    out.append("      payload keys/values vary per mutation (after/n/seq...).")
    out.append("    - data-cases expect tuples: array(array($Json)); elements observed str and int.")
    out.append("    - journey acts[].payload: option(map(str,$Json)); keys/ints vary.")
    out.append("  str-typed fields that are NOT JSON anywhere in the corpus (source-site note):")
    out.append("    statement/rationale/boundaryDetail (prose), evaluate expr/rule/clauses")
    out.append("    (spec mini-language text), ids and cross-reference lists (traces, checkedBy,")
    out.append("    scenarios, behaviors, faults, assumptions, cases, kinds, rules, subjects).")
    out.append("")
    out.append("== refusal taxonomy (converter raises Refuse with these names; none fired if 0 above) ==")
    for t in ["kind-not-in-census-*", "enum-value-not-in-census-*", "evaluate-method-not-in-census-*",
              "evaluate-<method>-keys-* (unknown/missing evaluate keys)",
              "*Claim-missing-required-* / *Claim-unknown-field-*",
              "stepref-shape-*", "component-set-shape-*", "negative-shape-*", "mutate-shape-*",
              "relation-keys-*", "data-case-keys-*", "case-expect-shape-*", "journey-*-keys-*",
              "type-mismatch-*", "string-control-char (from convert.nl_str)", "bad-slug-*",
              "def-name-collision-*"]:
        out.append(f"  {t}")
    out.append("")
    out.append("== cross-reference fields kept as str (target dump sections) ==")
    out.append("  id -> own identity (also def name slug); ref -> display form of id (id.upper(), requirements only)")
    out.append("  models -> sections/components models ids (e.g. idn-003); area/section/inSection -> sections/areas")
    out.append("  boundary -> boundaries (b-*); traces -> goals/keys (k-*, g-*, d-* ...); checkedBy -> test paths")
    out.append("  cases -> caseTables; faultModel -> faultModels; assumptions -> assumptions section")
    out.append("  evaluate.scenarios -> scenarios; evaluate.behavior(s)/subjects -> behaviors; faults -> faults")
    out.append("")
    out.append("== collision scan ==")
    taken = taken_names()
    ours = {conv.pascal(tid) for tid, _ in TYPE_DEFS}
    defnames = {def_name_for(cl) for cl in claims if isinstance(cl.get("id"), str) and re.fullmatch(r"[a-z0-9-]+", cl["id"] or "")}
    out.append(f"  taken $Names in scanned siblings: {len(taken)}")
    out.append(f"  our type names colliding: {sorted(ours & taken) or 'none'}")
    out.append(f"  our def names colliding: {sorted(defnames & taken) or 'none'}")
    out.append("")
    out.append(f"== emitted file ==")
    out.append(f"  lines: {len(lines)}")
    n_props = sum(1 for ln in lines if ln.startswith("property "))
    out.append(f"  property holes emitted (requirements only, supplement): {n_props if EMIT_PROPERTY_HOLES else 0}")
    out.append("")
    return "\n".join(out) + "\n"


def structural_check(lines):
    """Cheap per-line balance check (quotes/parens/brackets), string-aware."""
    problems = []
    for i, ln in enumerate(lines, 1):
        if not ln.strip():
            continue
        depth_p = depth_b = 0
        in_str = False
        esc = False
        for ch in ln:
            if in_str:
                if esc:
                    esc = False
                elif ch == "\\":
                    esc = True
                elif ch == '"':
                    in_str = False
                continue
            if ch == '"':
                in_str = True
            elif ch == "(":
                depth_p += 1
            elif ch == ")":
                depth_p -= 1
            elif ch == "[":
                depth_b += 1
            elif ch == "]":
                depth_b -= 1
            if depth_p < 0 or depth_b < 0:
                problems.append((i, "negative-depth"))
                break
        if in_str or depth_p or depth_b:
            problems.append((i, f"unbalanced str={in_str} p={depth_p} b={depth_b}"))
        if not ln.rstrip().endswith("."):
            problems.append((i, "no-end-mark"))
    return problems


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    dump = json.load(open(FULL_DUMP, encoding="utf-8"))
    claims = dump["claims"]
    cen = census_of(claims)
    lines, outcomes = convert_all(claims)
    problems = structural_check(lines)
    refused = [(i, r) for i, (s, r, _j) in outcomes.items() if s == "refused"]
    text = "\n".join(lines) + "\n"
    OUT_NL.write_text(text, encoding="utf-8", newline="\n")
    census_text = render_census(claims, cen, outcomes, lines)
    census_text += "== structural self-check ==\n"
    census_text += f"  unbalanced/no-end-mark lines: {len(problems)}\n"
    for p in problems[:20]:
        census_text += f"    line {p[0]}: {p[1]}\n"
    census_text += f"  refused entities: {len(refused)}\n"
    OUT_CENSUS.write_text(census_text, encoding="utf-8", newline="\n")
    fully = sum(1 for s, _r, _j in outcomes.values() if s == "fully-typed")
    print(f"claims {len(claims)}: fully-typed {fully}, json-text-fallback 0, refused {len(refused)}")
    print(f"wrote {OUT_NL} ({len(text)} bytes, {len(lines)} lines)")
    print(f"wrote {OUT_CENSUS}")
    if problems:
        print(f"WARNING structural problems: {len(problems)}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
