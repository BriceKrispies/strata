#!/usr/bin/env python3
"""Emit typed instance defs for scenario/fault entities (WG-6894 follow-up).

The WG-6886-style schema module (convert_scenarios.py) defines the Spec* types;
this module constructs one typed value per spec entity as a strata.fn def:
  def $spec_scenario_<id> :: adt(strata.types.SpecScenario, []) := con(...).
Values are built recursively from the registry field specs (convert_scenarios
Registry), reusing its validators. Expectation: 1,991 defs, 0 refusals.
"""
import json, pathlib, re, sys
sys.path.insert(0, r"C:\Users\owner\AppData\Local\Temp\opencode")
sys.path.insert(0, r"C:\dev\noema\out\strata-store\native\work\scenarios")
import convert as C
import convert_scenarios as CS

DUMP = r"C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-full.json"
OUT = pathlib.Path(r"C:\dev\noema\out\strata-store\native\work\scenarios")

d = json.load(open(DUMP, encoding="utf-8"))
REG = CS.build_registry(d)
# verb -> ctor and ctor -> verb (ui steps)
VERB_BY_CTOR = {CS.pascal_ctor(v): v for v in CS.VERB_FIELDS}


def lit_str(v):
    return f"lit(str({C.nl_str(v)}))"


def con(tid_name, ctor, args):
    return f"con(strata.types.{tid_name}, [], '{ctor}', [{', '.join(args)}])"


def opt_none(elem_ty):
    return f"con(std.Option, [{CS.render_local(elem_ty)}], 'None', [])"


def opt_some(elem_ty, val):
    return f"con(std.Option, [{CS.render_local(elem_ty)}], 'Some', [{val}])"


def arr_term(items, elem_ty):
    term = C.prim(f"arrEmpty({CS.render_local(elem_ty)})", [])
    for it in items:
        term = C.prim(f"arrPush({CS.render_local(elem_ty)})", [term, value_term(it, elem_ty)])
    return term


def map_term(m, kty, vty):
    term = C.ref_typed("std.map.empty", [CS.render_local(kty), CS.render_local(vty)])
    for k in sorted(m.keys()):
        term = C.app(C.app(C.app(C.ref_typed("std.map.insert", [CS.render_local(kty), CS.render_local(vty)]),
                                 C.cmp_term_for(kty), term),
                           value_term(k, kty)),
                     value_term(m[k], vty))
    return term


def json_term(v):
    if v is None:
        return con("Json", "JNull", [])
    if isinstance(v, bool):
        return con("Json", "JBool", [f"lit(bool({'true' if v else 'false'}))"])
    if isinstance(v, int):
        return con("Json", "JNum", [lit_str(str(v))])
    if isinstance(v, float):
        return con("Json", "JNum", [lit_str(repr(v))])
    if isinstance(v, str):
        return con("Json", "JStr", [lit_str(v)])
    if isinstance(v, list):
        inner = ("b", "json")
        term = C.prim(f"arrEmpty({CS.render_local(inner)})", [])
        for it in v:
            term = C.prim(f"arrPush({CS.render_local(inner)})", [term, json_term(it)])
        return con("Json", "JList", [term])
    if isinstance(v, dict):
        return con("Json", "JObject", [map_term(v, ("b", "string"), ("b", "json"))])
    raise C.Refuse(f"json-value-{type(v).__name__}")


def value_term_value(v):
    if v is None:
        return con("Value", "Null", [])
    if isinstance(v, bool):
        return con("Value", "Bool", [f"lit(bool({'true' if v else 'false'}))"])
    if isinstance(v, int):
        inner = f"lit(i64({v}))" if v >= 0 else f"prim(iOfInt(i64), [lit(int({v}))])"
        return con("Value", "Int", [inner])
    if isinstance(v, str):
        return con("Value", "Str", [lit_str(v)])
    raise C.Refuse(f"value-scalar-{type(v).__name__}")


def fields_of_variant(variants, v, type_name):
    """Pick (ctor, fields) for dict v against variant list."""
    # ui-step style: single-key dict {verb: payload}
    if len(v) == 1:
        key = next(iter(v))
        ctor = CS.pascal_ctor(key)
        for (c, flds) in variants:
            if c == ctor:
                return c, flds, v[key], key
    # union by field-set inclusion (SpecImportBind)
    best = None
    for (c, flds) in variants:
        fnames = {fn for (fn, _t) in flds}
        if set(v.keys()) <= fnames:
            best = (c, flds, v, None)
            break
    if best is None:
        raise C.Refuse(f"variant-pick-{type_name}-{sorted(v.keys())}")
    return best


def named_term(name, v):
    variants = REG.variants[name]
    if all(not flds for (_c, flds) in variants):
        # enum: v is the enum value string
        ctor = CS.pascal_ctor(v)
        if ctor not in {c for (c, _f) in variants}:
            raise C.Refuse(f"enum-value-{name}-{v}")
        return con(name, ctor, [])
    if len(variants) == 1:
        ctor, flds = variants[0]
        args = []
        for (fn, fty) in flds:
            if fn in v:
                args.append(value_term(v[fn], fty))
            elif fty[0] == "option":
                args.append(opt_none(fty[1]))
            else:
                raise C.Refuse(f"missing-field-{name}.{fn}")
        return con(name, ctor, args)
    # multi-variant union
    ctor, flds, payload, key = fields_of_variant(variants, v, name)
    if key is not None and ctor in VERB_BY_CTOR:
        verb = VERB_BY_CTOR[ctor]
        spec = CS.VERB_FIELDS[verb]
        if not flds:
            return con(name, ctor, [])
        if len(spec) == 1 and spec[0][0] is None:
            return con(name, ctor, [value_term(payload, flds[0][1])])
        # payload dict: json keys -> nl fields
        args = []
        by_nl = {nl: (jk, kind, req) for (jk, nl, kind, req) in spec}
        for (fn, fty) in flds:
            jk = by_nl[fn][0]
            if jk in payload:
                args.append(value_term(payload[jk], fty))
            elif fty[0] == "option":
                args.append(opt_none(fty[1]))
            else:
                raise C.Refuse(f"missing-verb-field-{verb}.{jk}")
        return con(name, ctor, args)
    # field-set union (SpecImportBind): fields match JSON keys directly
    args = []
    for (fn, fty) in flds:
        if fn in v:
            args.append(value_term(v[fn], fty))
        elif fty[0] == "option":
            args.append(opt_none(fty[1]))
        else:
            raise C.Refuse(f"missing-field-{name}.{fn}")
    return con(name, ctor, args)


def value_term(v, ty):
    k = ty[0]
    if k == "b":
        b = ty[1]
        if b == "string":
            return lit_str(v)
        if b == "u64":
            return f"lit(u64({v}))"
        if b == "i64":
            return f"lit(i64({v}))" if isinstance(v, int) and v >= 0 else f"prim(iOfInt(i64), [lit(int({v}))])"
        if b == "bool":
            return f"lit(bool({'true' if v else 'false'}))"
        if b == "i64" and isinstance(v, int) and v < 0:
            return f"prim(iOfInt(i64), [lit(int({v}))])"
        if b == "json":
            return json_term(v)
        raise C.Refuse(f"value-builtin-{b}")
    if k == "named":  # strata Value
        return value_term_value(v)
    if k == "namednew":
        return named_term(ty[1], v)
    if k == "option":
        if v is None:
            return opt_none(ty[1])
        return opt_some(ty[1], value_term(v, ty[1]))
    if k == "list":
        return arr_term(v, ty[1])
    if k == "map":
        return map_term(v, ty[1], ty[2])
    raise C.Refuse(f"value-kind-{k}")


def emit_entity(section, type_name, item, def_prefix):
    ty = CS.NEW(type_name)
    term = value_term(item, ty)
    did = item["id"]
    dname = f"{def_prefix}_{C.snake(did)}"
    return (f"def ${dname} :: {CS.render_local(ty)}.\n"
            f"${dname} := {term}.")


def main():
    # validators first (schema fit for every entity)
    CS.validate_all(d)
    chunks = []
    refused = {}
    jobs = [
        ("scenarios", "SpecScenario", "spec_scenario"),
        ("faults", "SpecFault", "spec_fault"),
        ("failureModes", "SpecFailureMode", "spec_failure_mode"),
        ("faultModels", "SpecFaultModel", "spec_fault_model"),
        ("uiScenarios", "SpecUiScenario", "spec_ui_scenario"),
        ("imports", "SpecImport", "spec_import"),
    ]
    total = 0
    for (sec, tname, prefix) in jobs:
        for item in d.get(sec) or []:
            total += 1
            try:
                chunks.append(emit_entity(sec, tname, item, prefix))
            except C.Refuse as e:
                refused[f"{sec}:{item.get('id')}"] = str(e)
            except Exception as e:
                refused[f"{sec}:{item.get('id')}"] = f"unexpected-{type(e).__name__}: {e}"
    text = "module strata.fn.\n\n" + "\n\n".join(chunks) + "\n"
    (OUT / "strata-scenario-instances.nl").write_text(text, encoding="utf-8")
    (OUT / "instances-census.txt").write_text(
        f"entities: {total}\nemitted: {len(chunks)}\nrefused: {len(refused)}\n" +
        "\n".join(f"{k}\t{v}" for k, v in sorted(refused.items())) + "\n", encoding="utf-8")
    print(f"instances: emitted {len(chunks)}/{total}, refused {len(refused)}")
    for k, v in list(sorted(refused.items()))[:15]:
        print(f"  REFUSED {k}\t{v}")


if __name__ == "__main__":
    main()
