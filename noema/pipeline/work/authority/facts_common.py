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


# The commit whose typed data replaced the notes of BASE_REV (WG-7255). The notes-against-typed
# checks are a proof about that migration: they compare BASE_REV's notes with the typed data as it
# was then, so a later change to the specification (a requirement reworded) is not a disagreement.
TYPED_REV = "55c803dce91ec0658975a24f098f6e42506db6f6"


def spec_at(rev):
    """The specification fragments at `rev`, unpacked into a new temporary directory (its path)."""
    import tempfile
    out = Path(tempfile.mkdtemp(prefix="spec-at-"))
    arc = subprocess.run(["git", "archive", rev, "noema/spec"], cwd=REPO, check=True,
                         capture_output=True).stdout
    subprocess.run(["tar", "-x", "-C", str(out)], input=arc, check=True)
    return out / "noema" / "spec"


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


class Schema(cs.Schema):
    """convert_sections.Schema with one more kind: a value at one of the
    `json_paths` (or of mixed kinds there) is typed as strata.types.Json, the
    JSON value of 01-types.nl, for objects whose keys are data (payloads,
    storage maps) and values that are one of several JSON kinds."""

    def __init__(self, json_paths=()):
        super().__init__()
        self.json_paths = set(json_paths)

    def infer(self, values, name, where):
        if where in self.json_paths:
            return ("json",)
        return super().infer(values, name, where)


def ty_text(ty):
    if ty[0] == "json":
        return "adt(strata.types.Json, [])"
    if ty[0] in ("array", "option"):
        return f"{ty[0]}({ty_text(ty[1])})"
    return cs.ty_text(ty)


def json_term(v):
    j = "strata.types.Json"
    if v is None:
        return f"con({j}, [], 'JNull', [])"
    if v is True or v is False:
        return f"con({j}, [], 'JBool', [lit(bool({'true' if v else 'false'}))])"
    if isinstance(v, int):
        return f"con({j}, [], 'JNum', [lit(str({cs.nl_str(str(v))}))])"
    if isinstance(v, float):
        return f"con({j}, [], 'JNum', [lit(str({cs.nl_str(repr(v))}))])"
    if isinstance(v, str):
        return f"con({j}, [], 'JStr', [lit(str({cs.nl_str(v)}))])"
    t = f"adt({j}, [])"
    if isinstance(v, list):
        acc = f"prim(arrEmpty({t}), [])"
        for x in v:
            acc = f"prim(arrPush({t}), [{acc}, {json_term(x)}])"
        return f"con({j}, [], 'JList', [{acc}])"
    if isinstance(v, dict):
        acc = f"ref(std.map.empty, [str, {t}])"
        for k, x in v.items():
            acc = (f"app(app(app(ref(std.map.insert, [str, {t}]), cmp(str), {acc}), "
                   f"lit(str({cs.nl_str(k)}))), {json_term(x)})")
        return f"con({j}, [], 'JObject', [{acc}])"
    raise Refuse(f"no JSON term for {type(v).__name__}")


def term(ty, v, schema):
    k = ty[0]
    if k == "json":
        return json_term(v)
    if k == "option":
        inner = ty_text(ty[1])
        if v is None:
            return f"con(std.Option, [{inner}], 'None', [])"
        return f"con(std.Option, [{inner}], 'Some', [{term(ty[1], v, schema)}])"
    if k == "array":
        et = ty_text(ty[1])
        acc = f"prim(arrEmpty({et}), [])"
        for x in v:
            acc = f"prim(arrPush({et}), [{acc}, {term(ty[1], x, schema)}])"
        return acc
    if k == "adt":
        name = ty[1]
        args = [term(fty, v.get(key), schema) for (_f, key, fty) in schema.types[name]]
        return f"con(strata.types.{name}, [], '{name}', [{', '.join(args)}])"
    return cs.term(ty, v, schema)


def block(items, root, prefix, docs, value_doc, singular=None, json_paths=()):
    """Type lines (with their doc notes) and one value def per item.

    items: JSON-like objects with camelCase keys; each has a "key" naming its def;
    docs: {type name: doc text}; value_doc(item) -> the plain-prose doc of the value."""
    saved = dict(cs.SINGULAR)
    cs.SINGULAR.update(singular or {})
    try:
        schema = Schema(json_paths)
        bare = [{k: v for k, v in it.items() if k != "key"} for it in items]
        schema.struct(bare, root, root)
        lines = []
        for name in schema.order:
            fields = ", ".join(f"{f}: {ty_text(ty)}" for f, _k, ty in schema.types[name])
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
            lines.append(f"${d}() := {term(('adt', root), b, schema)}.")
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
