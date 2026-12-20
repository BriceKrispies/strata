#!/usr/bin/env python3
"""Reduce the structured doc notes to plain prose pointers (WG-7255).

Before WG-7255 the doc notes of these fragments packed specification facts
into prose (`record rec-x (...); owner ...; key [...]; fields: ...`), and
emitters parsed them. Every such fact is now typed data, and each note was
proved to hold nothing more than its typed value:

    01-types.nl      SpecType values of 26-types.nl        (convert_type_facts.py read-back)
    02-records.nl    SpecRecord values of 20-spec-sections.nl  (check_notes_against_sections.py)
    04-events.nl     SpecEvent values of 20-spec-sections.nl   (check_notes_against_sections.py)
    05-machines.nl   SpecBehavior values of 27-behaviors.nl    (check_behaviors_against_notes.py)
    06-contracts.nl  SpecContract values of 20-spec-sections.nl (check_notes_against_sections.py)
    07-claims.nl     the claim's own typed value (the def the note documents)
    15-functions.nl  SpecFunction values of 24-function-source.nl (check_notes_against_sections.py)

This script rewrites each of those notes into one sentence that names its
subject and the typed value holding its facts, and nothing else: no tool
parses it. Notes that are documentation only (the runtime notes of 05, for
example) are left as they are. The subject id is read from the note as it
stood at `facts_common.BASE_REV`, so the rewrite is idempotent and `--check`
proves the committed fragments are its output.

    python3 noema/pipeline/work/authority/reduce_notes.py [--check]
"""

import argparse
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import facts_common as fc  # noqa: E402

sys.path.insert(0, str(fc.PIPELINE))
from emit import spec_facts  # noqa: E402


def _def(prefix, spec_id):
    return f"$spec_{prefix}_{fc.snake_id(spec_id)}"


def _type(name, old, facts):
    f = facts.get(name)
    if not f:
        return None
    return (f"Declared type {f['id']}. Its specification facts are the typed value "
            f"{_def('type', f['id'])} of 26-types.nl.")


def _match(pattern, fmt):
    def rule(name, old, _facts):
        m = re.match(pattern, old)
        return fmt(m.group(1)) if m else None
    return rule


RULES = {
    "01-types.nl": _type,
    "02-records.nl": _match(r"record (\S+) \(", lambda i: (
        f"Record {i}. Its specification facts are the typed value {_def('record', i)} "
        f"of 20-spec-sections.nl.")),
    "04-events.nl": _match(r"event (\S+) '", lambda i: (
        f"Payload of event {i}. The event's specification facts are the typed value "
        f"{_def('event', i)} of 20-spec-sections.nl.")),
    "05-machines.nl": _match(r"(?:behavior|machine unit struct for behavior) ([a-z0-9-]+)", lambda i: (
        f"Part of the machine of behavior {i}. The behavior's specification facts are the "
        f"typed value {_def('behavior', i)} of 27-behaviors.nl.")),
    "06-contracts.nl": _match(r"contract (\S+) \(", lambda i: (
        f"Contract {i}. Its specification facts are the typed value {_def('contract', i)} "
        f"of 20-spec-sections.nl.")),
    "07-claims.nl": _match(r"claim (\S+?);? ", lambda i: (
        f"Claim {i}. Its specification facts are the typed value of this name.")),
    "15-functions.nl": _match(r"Strata fn ([a-z0-9-]+): ", lambda i: (
        f"Specification function {i}. Its description and source are the typed value "
        f"{_def('function', i)} of 24-function-source.nl.")),
}

# The fragment each pointer names, to prove the named value exists.
TARGET = {"01-types.nl": "26-types.nl", "02-records.nl": "20-spec-sections.nl",
          "04-events.nl": "20-spec-sections.nl", "05-machines.nl": "27-behaviors.nl",
          "06-contracts.nl": "20-spec-sections.nl", "15-functions.nl": "24-function-source.nl"}


def reduce_fragment(fragment, text, old_notes, facts, defined):
    rule = RULES[fragment]
    out, changed, kept = [], 0, 0
    for line in text.split("\n"):
        m = fc.NOTE_LINE.match(line)
        if m:
            name = m.group(1)[1:] if m.group(1).startswith("$") else m.group(1)
            old = old_notes.get(name)
            new = rule(name, old, facts) if old is not None else None
            if new is None:
                kept += 1
            else:
                target = re.search(r"(\$spec_[a-z0-9_]+) of ", new)
                if target and target.group(1)[1:] not in defined:
                    raise fc.Refuse(f"{fragment} ${name}: {target.group(1)} is not defined")
                line = f"note {m.group(1)} :: doc({fc.cs.nl_str(new)})."
                changed += 1
        out.append(line)
    return "\n".join(out), changed, kept


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true", help="fail if a fragment differs from the rewrite")
    ap.add_argument("--spec-dir", default=str(fc.SPEC_DIR))
    args = ap.parse_args(argv)
    spec_dir = Path(args.spec_dir)
    facts = spec_facts.type_facts(spec_dir)
    defined = {}
    rc = 0
    for fragment in RULES:
        target = TARGET.get(fragment)
        if target and target not in defined:
            defined[target] = set(re.findall(r"^def \$(\S+) ::", (spec_dir / target).read_text(encoding="utf-8"), re.M))
        text = (spec_dir / fragment).read_text(encoding="utf-8")
        old_notes = fc.notes(fc.read_fragment(fragment))
        new, changed, kept = reduce_fragment(fragment, text, old_notes, facts, defined.get(target) or set(
            re.findall(r"^def \$(\S+) ::", text, re.M)))
        print(f"{fragment}: {changed} notes are pointers to typed data, {kept} documentation notes kept")
        rc |= fc.write_or_check(spec_dir, fragment, new, args.check, "reduce_notes.py")
    return rc


if __name__ == "__main__":
    sys.exit(main())
