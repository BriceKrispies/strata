#!/usr/bin/env python3
"""Put the specification functions of ``15-functions.nl`` in the
specification's declaration order (WG-7252).

specc writes ``functions.rs`` in the order the specification declares its
functions. The functions fragment was written in another order (helpers
and dependencies first), so the functions emitter took the order from the
committed ``crates/model-core/src/functions.rs``: generated output read
back as an input. With this module the order is a fact of the fragment
itself: the blocks of the specification functions (``def`` line,
definition, ``Strata fn <id>:`` note) are moved into declaration order,
and the helper blocks (no such note) keep their places. Noema resolves
references by name, so the order of definitions carries no meaning for
the language.

It also gives ``json-number-text`` the note every other specification
function has: its definition is a stated hole (divergence D2, no float
formatting primitive), and without the note the function was missing
from the fragment's list of specification functions.

Run (from the repository root):
    python3 noema/pipeline/work/generate_sections/order_functions.py [--dump PATH] [--check]

Running it twice gives the same bytes; ``--check`` writes nothing and
fails when the fragment is not in order. After WG-7255 the fragment is the
authority and this one-shot step leaves the build path with the dump.
"""

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PIPELINE = HERE.parents[1]
FRAGMENT = PIPELINE.parent / "spec" / "15-functions.nl"
DEFAULT_DUMP = PIPELINE / "reference" / "strata-spec-full.json"

NOTE = re.compile(r'^note \$([A-Za-z0-9_]+) :: doc\("Strata fn ([^:"]+):')


def nl_str(s):
    out = []
    for ch in s:
        out.append({'"': '\\"', "\\": "\\\\", "\n": "\\n", "\r": "\\r", "\t": "\\t"}.get(ch, ch))
    return '"' + "".join(out) + '"'


def reorder(text, functions):
    head, _sep, rest = text.partition("\n\n")
    blocks = rest.rstrip("\n").split("\n\n")
    ids = {}
    for i, b in enumerate(blocks):
        name = re.match(r"^def \$([A-Za-z0-9_]+) ::", b).group(1)
        m = NOTE.search(b.split("\n")[-1])
        if m:
            ids[m.group(2)] = i
        elif name.replace("_", "-") in {f["id"] for f in functions}:
            fid = name.replace("_", "-")
            f = next(f for f in functions if f["id"] == fid)
            b = b + f"\nnote ${name} :: doc({nl_str('Strata fn ' + fid + ': ' + f['description'])})."
            blocks[i] = b
            ids[fid] = i
    order = [f["id"] for f in functions]
    missing = [fid for fid in order if fid not in ids]
    if missing:
        raise SystemExit(f"specification functions without a block: {missing}")
    slots = sorted(ids.values())
    moved = list(blocks)
    for slot, fid in zip(slots, order):
        moved[slot] = blocks[ids[fid]]
    return head + "\n\n" + "\n\n".join(moved) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dump", default=str(DEFAULT_DUMP))
    ap.add_argument("--fragment", default=str(FRAGMENT))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    functions = json.loads(Path(a.dump).read_text(encoding="utf-8"))["functions"]
    path = Path(a.fragment)
    old = path.read_text(encoding="utf-8")
    new = reorder(old, functions)
    if a.check:
        if new != old:
            print(f"{path.name}: not in the specification's function order", file=sys.stderr)
            return 1
        return 0
    if new != old:
        path.write_text(new, encoding="utf-8", newline="\n")
        print(f"wrote {path.name}")
    else:
        print(f"{path.name}: unchanged")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
