#!/usr/bin/env python3
"""Emit typed instance defs for intent list sections (WG-6893 follow-up).

convert_intent.py emits the Spec* types + singleton defs; this module constructs
one typed value per list entity as an arrow(unit) def (the probed singleton form):
  def $spec_<singular>_<slug> :: arrow(unit, [], adt(strata.types.SpecX, [])).
  $spec_<singular>_<slug>(_) := <con term>.
Reuses convert_intent's census/registry/value_term machinery unchanged.
"""
import json, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2]))
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from strata_paths import OUT_ROOT
import convert as C
import convert_intent as CI

OUT = OUT_ROOT / "work" / "intent"
SINGULAR = {
    "decisions": "decision", "goals": "goal", "nonGoals": "non_goal",
    "boundaries": "boundary", "constraints": "constraint",
    "openQuestions": "open_question", "assumptions": "assumption",
    "releaseStages": "release_stage", "milestones": "milestone",
    "terms": "term", "documents": "document", "sections": "section",
    "views": "view", "integrityRules": "integrity_rule",
    "environments": "environment", "identities": "identity",
}

d = CI.load_dump()
taken = CI.taken_def_names()
chunks = []
refused = {}
total = 0
for sec in CI.SECTION_ORDER:
    root, type_names, singleton = CI.SECTIONS[sec]
    if singleton:
        continue
    tc = CI.census_section(sec, d[sec])
    registry = CI.resolved_registry(tc, type_names)
    for item in d[sec]:
        total += 1
        eid = item.get("id", "<no-id>")
        try:
            term = CI.named_value_term(root, item, sec, registry)
            dname = f"spec_{SINGULAR[sec]}_{C.snake(eid)}"
            if dname in taken:
                raise C.Refuse(f"dup-def-{dname}")
            taken.add(dname)
            ret = f"adt(strata.types.{root}, [])"
            chunks.append(f"def ${dname} :: arrow(unit, [], {ret}).\n${dname}(_) := {term}.")
        except C.Refuse as e:
            refused[f"{sec}:{eid}"] = str(e)
        except Exception as e:
            refused[f"{sec}:{eid}"] = f"unexpected-{type(e).__name__}: {e}"
text = "module strata.fn.\n\n" + "\n\n".join(chunks) + "\n"
OUT.mkdir(parents=True, exist_ok=True)
(OUT / "strata-intent-instances.nl").write_text(text, encoding="utf-8")
(OUT / "instances-census.txt").write_text(
    f"entities: {total}\nemitted: {len(chunks)}\nrefused: {len(refused)}\n" +
    "\n".join(f"{k}\t{v}" for k, v in sorted(refused.items())) + "\n", encoding="utf-8")
print(f"intent instances: emitted {len(chunks)}/{total}, refused {len(refused)}")
for k, v in list(sorted(refused.items()))[:15]:
    print(f"  REFUSED {k}\t{v}")
