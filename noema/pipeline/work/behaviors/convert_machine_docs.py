#!/usr/bin/env python3
"""The texts of the generated machines -> typed Noema values in fragment
``25-machines.nl`` (WG-7252).

Why: specc's machine renderer (``crates/spec-compiler/src/backend/machines.rs``)
writes a machine's description into the header of its module and the name of
each state into the doc comment of the state's variant. The step notes of
fragment 05 carry the machine's display name, its state ids, the states that
ignore events, its variables and its transitions, but neither the description
nor the state names. Both are specification text, so they belong in the
native specification, in the form the neighbouring data has (a typed value
per item, as ``20-spec-sections.nl`` and the client machines'
``SpecBehaviorDoc`` in ``23-web.nl``).

One value per implementation-level behavior that specc generates a Rust
machine for, that is, every one whose ``subject`` is not a client component
(those are the client machines of ``23-web.nl``). Values are in the order of
the behaviors section.

Run (from the repository root):
    python3 noema/pipeline/work/behaviors/convert_machine_docs.py [--dump PATH] [--check]

``--check`` writes nothing and fails when the fragment differs from what
it would write. After WG-7255 the fragment is the authority and this
converter leaves the build path with the dump.
"""

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PIPELINE = HERE.parents[1]
SPEC_DIR = PIPELINE.parent / "spec"
DEFAULT_DUMP = PIPELINE / "reference" / "strata-spec-full.json"
FRAGMENT = "25-machines.nl"


def nl_str(s):
    out = []
    for ch in s:
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20:
            raise SystemExit("a text has a control character")
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def snake(ident):
    return ident.replace("-", "_")


def term_array(element_ty, terms):
    acc = f"prim(arrEmpty({element_ty}), [])"
    for t in terms:
        acc = f"prim(arrPush({element_ty}), [{acc}, {t}])"
    return acc


def render(dump):
    client = set()
    web = (SPEC_DIR / "23-web.nl").read_text(encoding="utf-8")
    for m in re.finditer(r'lit\(str\("([^"]+)"\)\), lit\(str\(', web):
        client.add(m.group(1))
    behaviors = [b for b in dump["behaviors"]
                 if b.get("level") == "implementation" and b["id"] not in client]
    lines = ["module strata.types.", ""]
    lines.append("type $SpecMachineStateDoc :: SpecMachineStateDoc(id: str, name: str).")
    lines.append("derive $SpecMachineStateDoc :: [eq, cmp].")
    lines.append('note $SpecMachineStateDoc :: doc("The display name of one state of a generated machine: specc writes it into the doc comment of the state\'s variant (WG-7252).").')
    lines.append("type $SpecMachineDoc :: SpecMachineDoc(behavior: str, description: option(str), states: array(adt(strata.types.SpecMachineStateDoc, []))).")
    lines.append("derive $SpecMachineDoc :: [eq, cmp].")
    lines.append('note $SpecMachineDoc :: doc("The description of a generated machine and the display names of its states: specc writes them into the header of the machine\'s module and the doc comments of its state variants. The step notes of fragment 05 carry the machine\'s name, state ids, variables and transitions but not these texts (WG-7252).").')
    seen = set()
    for b in behaviors:
        d = "spec_machine_doc_" + snake(b["id"])
        if d in seen:
            raise SystemExit(f"duplicate value def {d}")
        seen.add(d)
        st = "adt(strata.types.SpecMachineStateDoc, [])"
        states = term_array(st, [
            f"con(strata.types.SpecMachineStateDoc, [], 'SpecMachineStateDoc', [lit(str({nl_str(s['id'])})), lit(str({nl_str(s['name'])}))])"
            for s in b["states"]])
        if b.get("description") is None:
            desc = "con(std.Option, [str], 'None', [])"
        else:
            desc = f"con(std.Option, [str], 'Some', [lit(str({nl_str(b['description'])}))])"
        lines.append(f"def ${d} :: adt(strata.types.SpecMachineDoc, []).")
        lines.append(f"${d}() := con(strata.types.SpecMachineDoc, [], 'SpecMachineDoc', [lit(str({nl_str(b['id'])})), {desc}, {states}]).")
        lines.append(f'note ${d} :: doc("description and state names of behavior {b["id"]} (typed value of SpecMachineDoc).").')
    return "\n".join(lines) + "\n", len(behaviors)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dump", default=str(DEFAULT_DUMP))
    ap.add_argument("--spec-dir", default=str(SPEC_DIR))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    dump = json.loads(Path(a.dump).read_text(encoding="utf-8"))
    new, count = render(dump)
    path = Path(a.spec_dir) / FRAGMENT
    old = path.read_text(encoding="utf-8") if path.exists() else None
    if a.check:
        if new != old:
            print(f"{FRAGMENT}: differs from the dump's behaviors", file=sys.stderr)
            return 1
        return 0
    if new != old:
        path.write_text(new, encoding="utf-8", newline="\n")
        print(f"wrote {FRAGMENT} ({count} machines)")
    else:
        print(f"{FRAGMENT}: unchanged")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
