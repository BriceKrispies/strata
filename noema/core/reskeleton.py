"""Bring a crate's .nl files up to a new skeleton without losing filled definitions (WG-7251).

    noema/skeleton/target/release/strata-nl-skeleton ... --out NEW
    python3 noema/core/reskeleton.py kernel --from NEW [--dry-run]

The skeleton generator writes holes; fillers replace them. When the generator learns a new rule,
its fresh output must be merged with the filled files, not written over them. For each definition:

- the filled equations are kept when the current file has anything other than the generator's
  single `$f(..) := hole(..).` equation;
- otherwise the new skeleton's equations are taken, so a new rule reaches every unfilled hole.

A file whose new skeleton has no hole at all (`model.nl`, `debug.nl`, `json.nl`: written whole by the
generator) is taken as it is: nothing in it was a hole, so nothing in it is a fill to keep.

Types, derives, notes and signatures always come from the new skeleton, as do holes.json,
refusals.json and summary.json. A definition the current files fill but the new skeleton does not
declare is an error: nothing is written.
"""

import argparse
import pathlib
import re
import shutil
import sys

HERE = pathlib.Path(__file__).resolve().parent
EQ = re.compile(r"^\$([\w.]+?)(?:\(| :=)")


def statements(text):
    """The file as (kind, key, text) statements. Equations run from a `$` line to a line ending
    in `.`; everything else is one line."""
    out, buf = [], None
    for line in text.splitlines(keepends=True):
        if buf is not None:
            buf.append(line)
            if line.rstrip().endswith("."):
                out.append(("eq", buf_key, "".join(buf)))
                buf = None
            continue
        m = EQ.match(line)
        if m:
            buf_key = m.group(1)
            if line.rstrip().endswith("."):
                out.append(("eq", buf_key, line))
            else:
                buf = [line]
            continue
        out.append(("line", None, line))
    if buf is not None:
        raise ValueError(f"unterminated equation for ${buf_key}")
    return out


def groups(stmts):
    g = {}
    for kind, key, text in stmts:
        if kind == "eq":
            g.setdefault(key, []).append(text)
    return g


def unfilled(eqs):
    return len(eqs) == 1 and ":= hole(" in eqs[0] and eqs[0].count("hole(") == 1


def merge(old_text, new_text):
    old = groups(statements(old_text))
    new_stmts = statements(new_text)
    declared = groups(new_stmts)
    missing = [k for k, eqs in old.items() if k not in declared and not unfilled(eqs)]
    if missing:
        raise ValueError("filled but not in the new skeleton: " + ", ".join(sorted(missing)))
    out, done, kept = [], set(), []
    for kind, key, text in new_stmts:
        if kind != "eq":
            out.append(text)
            continue
        if key in done:
            continue
        done.add(key)
        if key in old and not unfilled(old[key]):
            out.extend(old[key])
            kept.append(key)
        else:
            out.extend(declared[key])
    return "".join(out), kept


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("crate")
    ap.add_argument("--from", dest="src", required=True, help="the generator's fresh output directory")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args(argv)
    dst = HERE / args.crate
    src = pathlib.Path(args.src)
    results, kept = {}, 0
    for f in sorted(src.glob("*.nl")):
        cur = dst / f.name
        old = cur.read_text(encoding="utf-8") if cur.exists() else ""
        new = f.read_text(encoding="utf-8")
        if ":= hole(" not in new:
            results[f.name] = new
            continue
        try:
            text, k = merge(old, new)
        except ValueError as e:
            print(f"reskeleton {args.crate}: {f.name}: {e}", file=sys.stderr)
            return 1
        results[f.name] = text
        kept += len(k)
    stale = sorted(p.name for p in dst.glob("*.nl") if p.name not in results)
    if stale:
        print(f"reskeleton {args.crate}: files not in the new skeleton: {', '.join(stale)}", file=sys.stderr)
        return 1
    changed = [n for n, t in results.items() if not (dst / n).exists() or (dst / n).read_text(encoding="utf-8") != t]
    if not args.dry_run:
        for n, t in results.items():
            (dst / n).write_text(t, encoding="utf-8")
        for n in ("holes.json", "refusals.json", "summary.json"):
            if (src / n).exists():
                shutil.copyfile(src / n, dst / n)
    print(f"reskeleton {args.crate}: {len(results)} files, {len(changed)} changed, {kept} filled definitions kept")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
