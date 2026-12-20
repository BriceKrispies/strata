"""Shared helpers of the WG-7255 converters: structured doc notes -> typed values.

Before WG-7255 several declarations of ``noema/spec`` carried structured facts
(constraints, encodings, wire names, machine states, transitions...) packed into
the prose of a ``note $X :: doc("...")`` clause, and the emitters parsed them
back out of the text. The converters of this directory turn those facts into
typed values of their own fragments, in the form ``20-spec-sections.nl`` uses
(one struct ADT per object shape, one closed value per item; shapes inferred by
``convert_sections.Schema``), and the emitters read the typed values instead.

The converters' input is the doc notes as they stood when they were the only
home of these facts: by default the fragment at ``BASE_REV`` (the last commit
before the migration), read through ``git show``, so ``--check`` keeps working
after the notes are gone. ``--from-dir DIR`` reads a working tree instead.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PIPELINE = HERE.parents[1]
REPO = PIPELINE.parents[1]
SPEC_DIR = PIPELINE.parent / "spec"
# The last commit whose fragments carried the structured doc notes (WG-7255 base).
BASE_REV = "6385a14b4ccf075be7919029e4887cbbba1fb76b"

sys.path.insert(0, str(PIPELINE / "work" / "generate_sections"))
import convert_sections as cs  # noqa: E402

NOTE_LINE = re.compile(r'^note (\S+) :: doc\("((?:[^"\\]|\\.)*)"\)\.$')


class Refuse(Exception):
    pass


def unescape(s):
    """The text of a Noema string literal body (the escapes cs.nl_str writes)."""
    out, i = [], 0
    while i < len(s):
        ch = s[i]
        if ch == "\\" and i + 1 < len(s):
            nxt = s[i + 1]
            out.append({"n": "\n", "t": "\t", "r": "\r", '"': '"', "\\": "\\"}.get(nxt, nxt))
            i += 2
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def read_fragment(name, rev=BASE_REV, from_dir=None):
    if from_dir:
        return (Path(from_dir) / name).read_text(encoding="utf-8")
    return subprocess.run(["git", "show", f"{rev}:noema/spec/{name}"], cwd=REPO, check=True,
                          capture_output=True, text=True).stdout


def notes(text):
    """{declared name (leading $ dropped): note text} in fragment order."""
    out = {}
    for line in text.splitlines():
        m = NOTE_LINE.match(line)
        if m:
            name = m.group(1)
            out[name[1:] if name.startswith("$") else name] = unescape(m.group(2))
    return out


def snake_id(s):
    return re.sub(r"[^a-z0-9]+", "_", s.lower()).strip("_")


def block(items, root, prefix, docs, value_doc, singular=None):
    """Type lines (with their doc notes) and one value def per item.

    items: JSON-like objects with camelCase keys; each has a "key" naming its def;
    docs: {type name: doc text}; value_doc(item) -> the plain-prose doc of the value."""
    saved = dict(cs.SINGULAR)
    cs.SINGULAR.update(singular or {})
    try:
        schema = cs.Schema()
        bare = [{k: v for k, v in it.items() if k != "key"} for it in items]
        schema.struct(bare, root, root)
        lines = []
        for name in schema.order:
            fields = ", ".join(f"{f}: {cs.ty_text(ty)}" for f, _k, ty in schema.types[name])
            lines.append(f"type ${name} :: {name}({fields}).")
            lines.append(f"derive ${name} :: [eq, cmp].")
            if name not in docs:
                raise Refuse(f"no doc for inferred type {name}")
            lines.append(f"note ${name} :: doc({cs.nl_str(docs[name])}).")
        seen = set()
        for it, b in zip(items, bare):
            d = prefix + it["key"]
            if d in seen:
                raise Refuse(f"duplicate value def {d}")
            seen.add(d)
            lines.append(f"def ${d} :: adt(strata.types.{root}, []).")
            lines.append(f"${d}() := {cs.term(('adt', root), b, schema)}.")
            lines.append(f"note ${d} :: doc({cs.nl_str(value_doc(it))}).")
        return "\n".join(lines) + "\n"
    finally:
        cs.SINGULAR.clear()
        cs.SINGULAR.update(saved)


def write_or_check(spec_dir, fragment, text, check, what):
    path = Path(spec_dir) / fragment
    old = path.read_text(encoding="utf-8") if path.exists() else None
    if check:
        if text != old:
            print(f"{fragment}: differs from what {what} gives", file=sys.stderr)
            return 1
        print(f"{fragment}: up to date")
        return 0
    if text != old:
        path.write_text(text, encoding="utf-8", newline="\n")
        print(f"wrote {fragment}")
    else:
        print(f"{fragment}: unchanged")
    return 0


def dumps(v):
    return json.dumps(v, sort_keys=True)
