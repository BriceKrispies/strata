"""Merge filler branches into one tree, one definition at a time (WG-7250).

    python3 noema/core/merge_fills.py kernel --base REV BRANCH [BRANCH ...]

Fillers in a wave work in parallel worktrees started from one base revision, and each edits only
the equations of its own holes. A line-based git merge conflicts whenever two fillers touch
neighbouring definitions, so this merges by definition instead: for each definition, a branch's
equations replace the base's when the branch changed them. Two branches that both change one
definition, in different ways, are a conflict and nothing is written. Any change outside equations
(types, notes, signatures) is refused: fillers may only fill.

The result is written to the working tree; commit it yourself.
"""

import argparse
import pathlib
import subprocess
import sys

from reskeleton import groups, statements

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def show(rev, path):
    r = subprocess.run(["git", "show", f"{rev}:{path}"], cwd=ROOT, capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


def skeleton_lines(text):
    return [t for kind, _, t in statements(text) if kind != "eq"]


def merge(base, current, branches):
    """base, current: file texts; branches: {name: text}. Returns (text, {name: [keys]})."""
    b = groups(statements(base))
    cur_stmts = statements(current)
    cur = groups(cur_stmts)
    take, taken = {}, {}
    for name, text in branches.items():
        if skeleton_lines(text) != skeleton_lines(base):
            raise ValueError(f"{name} changed lines outside equations")
        g = groups(statements(text))
        if set(g) != set(b):
            raise ValueError(f"{name} added or removed definitions")
        for k, eqs in g.items():
            if eqs == b[k]:
                continue
            if k in take and take[k][1] != eqs:
                raise ValueError(f"${k} changed by both {take[k][0]} and {name}")
            if cur.get(k, b[k]) not in (b[k], eqs):
                raise ValueError(f"${k} changed by {name} and already changed in the working tree")
            take[k] = (name, eqs)
            taken.setdefault(name, []).append(k)
    out, done = [], set()
    for kind, key, text in cur_stmts:
        if kind != "eq":
            out.append(text)
        elif key not in done:
            done.add(key)
            out.extend(take[key][1] if key in take else cur[key])
    return "".join(out), taken


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("crate")
    ap.add_argument("--base", required=True)
    ap.add_argument("branches", nargs="+")
    args = ap.parse_args(argv)
    d = HERE / args.crate
    results, total = {}, {}
    for f in sorted(d.glob("*.nl")):
        rel = f.relative_to(ROOT).as_posix()
        base = show(args.base, rel)
        if base is None:
            continue
        texts = {br: t for br in args.branches if (t := show(br, rel)) is not None and t != base}
        if not texts:
            continue
        try:
            text, taken = merge(base, f.read_text(encoding="utf-8"), texts)
        except ValueError as e:
            print(f"merge_fills {args.crate}: {f.name}: {e}", file=sys.stderr)
            return 1
        results[f] = text
        for n, ks in taken.items():
            total[n] = total.get(n, 0) + len(ks)
    for f, t in results.items():
        f.write_text(t, encoding="utf-8")
    for n in args.branches:
        print(f"merge_fills {args.crate}: {n}: {total.get(n, 0)} definitions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
