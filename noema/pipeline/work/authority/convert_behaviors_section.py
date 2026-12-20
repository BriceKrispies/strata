#!/usr/bin/env python3
"""The behaviors section of the specification -> typed values in ``27-behaviors.nl`` (WG-7255).

Why: the machines of ``05-machines.nl`` carried their specification facts only
in doc notes: the ``<B>State`` note (name, subject, class, initial state,
states, terminal states, ignored events), the ``<B>Vars`` note (variables with
their types, representations and initial values), the ``<B>Event`` and
``<B>Emitted`` notes (event ids), the unit note (storage, transaction,
instances) and the step note (every transition with its guard, flags and
effects). Seven emitters parsed those texts back with their own regexes. This
converter states the behaviors section as one ``SpecBehavior`` value per
behavior, in the form ``20-spec-sections.nl`` gives records, contracts and
events (shapes inferred by ``convert_sections.Schema``; field names are the
snake_case of the section's keys). Objects whose keys are data or whose kinds
vary (storage, instances, refinement, transition effects, variable initial
values) are typed as ``strata.types.Json`` values.

The facts the notes derived from the section (the class of a machine, its
specc module, its received and emitted events in events-section order, the
Rust field of each variable) are derived from these values by
``emit/spec_facts.py`` (``behavior_view``), with the rules the notes'
converter (``work/behaviors/convert_behaviors.py``) applied; the comparison of
every derived fact with the notes is ``check_behaviors_against_notes.py``.

Run (from the repository root):
    python3 noema/pipeline/work/authority/convert_behaviors_section.py [--dump PATH] [--check]

The input is the behaviors section of the dump the 05 notes were converted
from (``fragment 05`` is unchanged since that conversion). Every value is read
back through ``spec_facts.section`` and must equal the section item.
"""

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import facts_common as fc  # noqa: E402

FRAGMENT = "27-behaviors.nl"
DEFAULT_DUMP = fc.PIPELINE / "reference" / "strata-spec-full.json"
JSON_PATHS = {
    "SpecBehavior.storage", "SpecBehavior.instances", "SpecBehavior.refinement",
    "SpecBehavior.transitions[].effects[]", "SpecBehavior.variables[].initial",
}
SINGULAR = {"states": "State", "variables": "Variable", "transitions": "Transition"}
DOCS = {
    "SpecBehavior": "One item of the specification section behaviors, as the section writes it (WG-7255): a state machine with its subject component, level, initial state, states, variables and transitions; implementation machines also state their realisation, the model they refine and how, their storage, transaction and instances. Fields are the snake_case of the section's keys; a key absent from some items is an option; storage, instances and refinement are JSON values (their keys are data).",
    "SpecBehaviorState": "A state of a behavior: id, display name, the events it ignores and whether it is terminal (WG-7255).",
    "SpecBehaviorVariable": "A variable of a behavior: name, type (number, bool, string...), representation and initial value (a JSON value: number, boolean or text) (WG-7255).",
    "SpecBehaviorTransaction": "The transaction a stored machine's step runs in: scope and isolation (WG-7255).",
    "SpecBehaviorTransition": "A transition of a behavior: id, from and to states, the event it is on, its guard (an expression of the body language) or otherwise, faultOnly, and its effects, each a JSON object as the section writes it (set/to, emit/to/payload, timer/after/emit, cancel...) (WG-7255).",
}


def build(dump_path):
    d = json.loads(Path(dump_path).read_text(encoding="utf-8"))
    items = []
    for b in d["behaviors"]:
        it = {"key": fc.snake_id(b["id"])}
        it.update(b)
        items.append(it)
    body = fc.block(items, "SpecBehavior", "spec_behavior_", DOCS,
                    lambda it: f"behavior {it['id']} (typed value of SpecBehavior).",
                    singular=SINGULAR, json_paths=JSON_PATHS)
    return d["behaviors"], "module strata.types.\n\n" + body


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dump", default=str(DEFAULT_DUMP))
    ap.add_argument("--spec-dir", default=str(fc.SPEC_DIR))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    section, new = build(a.dump)
    sys.path.insert(0, str(fc.PIPELINE))
    from emit import spec_facts
    back = spec_facts.section_from_text(new, "SpecBehavior")
    if back != section:
        bad = [x["id"] for x, y in zip(section, back) if x != y]
        raise fc.Refuse(f"behaviors do not read back: {bad[:5]} ({len(back)} vs {len(section)})")
    return fc.write_or_check(a.spec_dir, FRAGMENT, new, a.check, "the behaviors section")


if __name__ == "__main__":
    raise SystemExit(main())
