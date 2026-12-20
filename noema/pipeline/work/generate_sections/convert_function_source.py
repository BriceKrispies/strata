#!/usr/bin/env python3
"""The body-language source of the specification functions -> typed Noema
values in their own fragment, ``24-function-source.nl`` (WG-7252).

Why: specc writes ``functions.rs`` from the functions as the specification
states them: parameters and return type as type texts, the error union, the
lets and the body as body-language source (``function/syntax.rs`` parses it,
``function/typing.rs`` types it, ``function/rust.rs`` renders it with its Form
tracking). ``15-functions.nl`` holds only the translated (lowered) bodies and a
doc note per function, which lose that source; the emitter had to lower the
translated terms with its own clone-on-use rendering. This fragment carries
what specc reads, in the typed form of ``20-spec-sections.nl``: one item
``SpecFunction`` per function, in the specification's order.

Not carried: the examples. specc generates the functions of the model-core
crate without them (``function::emit_without_examples``: Exegra evaluates
every example), so no generated file reads them.

The key ``let`` of a function is written ``lets`` here (``let`` is a word the
language keeps).

Run (from the repository root):
    python3 noema/pipeline/work/generate_sections/convert_function_source.py [--dump PATH] [--check]

Running it twice gives the same bytes; ``--check`` writes nothing and fails
when the fragment differs from what it would write.
"""

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from convert_sections import SPEC_DIR, DEFAULT_DUMP, block  # noqa: E402

FRAGMENT = "24-function-source.nl"


def items_of(functions):
    out = []
    for f in functions:
        g = {k: v for k, v in f.items() if k not in ("examples", "let")}
        if "let" in f:
            g["lets"] = f["let"]
        out.append(g)
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dump", default=str(DEFAULT_DUMP))
    ap.add_argument("--spec-dir", default=str(SPEC_DIR))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    d = json.loads(Path(a.dump).read_text(encoding="utf-8"))
    new = "module strata.types.\n\n" + block("functions", "SpecFunction", "spec_function_",
                                              items_of(d["functions"]))
    path = Path(a.spec_dir) / FRAGMENT
    old = path.read_text(encoding="utf-8") if path.exists() else None
    if a.check:
        if new != old:
            print(f"{FRAGMENT}: differs from the dump's functions", file=sys.stderr)
            return 1
    elif new != old:
        path.write_text(new, encoding="utf-8", newline="\n")
        print(f"wrote {FRAGMENT} ({len(d['functions'])} functions)")
    else:
        print(f"{FRAGMENT}: unchanged")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
