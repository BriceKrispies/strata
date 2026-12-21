#!/usr/bin/env python3
"""Differential check of the kernel's `dependencies.impact_between` translation on random graphs.

    python3 noema/core/check_impact.py [--cases 60] [--seed 7]

The agreement check (agree.py) replays the calls Strata's tests recorded, and every recorded call of
`impact_between` (and of `transition.assess_changes`) reaches nothing: its result is the empty set,
so it could not tell a right fixpoint from a wrong one. This check draws graphs where dependents use
one another in chains and cycles, footprints that touch cells, object types and dependents, computes
the answer with a port of the Rust (crates/kernel/src/dependencies.rs:654-698 at the pre-swap
revision, below), and evaluates the Noema definition on each with `noema-lang eval`. It passes when
every case agrees. It was written when the translation was rewritten for speed (the fixpoint ran a
fixed number of passes; docs/design/noema-swap-in.md, "Translation speed"). Standard library only.
"""
import argparse
import pathlib
import random
import re
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check  # noqa: E402

D = "adt(strata.kernel.dependencies.DependentId, [])"
CELL = "tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))"
OBJ = "adt(strata.types.ObjectTypeId, [])"


def impact_between(fp, before, after):
    """The Rust `impact_between`, line for line: fp = (cells, objects, entities); a graph maps a
    dependent to (objects, cells, uses)."""
    cells, objects, entities = fp
    bound = [(i, was, after[i]) for i, was in sorted(before.items()) if i not in entities and i in after]
    reached = set()
    for i, was, now in bound:
        if (was[1] & now[1]) & cells or (was[0] & now[0]) & objects:
            reached.add(i)
    while True:
        grew = False
        for i, was, now in bound:
            if i in reached:
                continue
            if any(u in reached or u in entities for u in was[2] & now[2]):
                reached.add(i)
                grew = True
        if not grew:
            return reached


def dep_term(d):
    kind, name = d
    if kind == "Query":
        return f"con(strata.kernel.dependencies.DependentId, [], 'Query', [con(strata.types.QueryId, [], 'QueryId', [lit(str(\"{name}\"))])])"
    if kind == "Policy":
        return f"con(strata.kernel.dependencies.DependentId, [], 'Policy', [con(strata.types.PolicyId, [], 'PolicyId', [lit(str(\"{name}\"))])])"
    return (f"con(strata.kernel.dependencies.DependentId, [], 'Constraint', [con(strata.types.ObjectTypeId, [], 'ObjectTypeId', "
            f"[lit(str(\"o0\"))]), con(strata.types.ConstraintId, [], 'ConstraintId', [lit(str(\"{name}\"))])])")


def obj_term(o):
    return f"con(strata.types.ObjectTypeId, [], 'ObjectTypeId', [lit(str(\"{o}\"))])"


def cell_term(c):
    return f"con(std.Tuple2, [{OBJ}, adt(strata.types.FieldId, [])], 'Mk', [{obj_term(c[0])}, con(strata.types.FieldId, [], 'FieldId', [lit(str(\"{c[1]}\"))])])"


def set_term(ty, items):
    arr = f"prim(arrEmpty({ty}), [])"
    for x in items:
        arr = f"prim(arrPush({ty}), [{arr}, {x}])"
    return f"app(app(ref(std.set.of_array, [{ty}]), cmp({ty})), {arr})"


def graph_term(g):
    reads = "adt(strata.kernel.dependencies.Reads, [])"
    pair = f"adt(std.Tuple2, [{D}, {reads}])"
    arr = f"prim(arrEmpty({pair}), [])"
    for d, (objs, cells, uses) in sorted(g.items()):
        r = (f"con(strata.kernel.dependencies.Reads, [], 'Reads', [{set_term(OBJ, map(obj_term, sorted(objs)))}, "
             f"{set_term(CELL, map(cell_term, sorted(cells)))}, {set_term(D, map(dep_term, sorted(uses)))}])")
        arr = f"prim(arrPush({pair}), [{arr}, con(std.Tuple2, [{D}, {reads}], 'Mk', [{dep_term(d)}, {r}])])"
    return (f"con(strata.kernel.dependencies.DependencyGraph, [], 'DependencyGraph', "
            f"[app(app(ref(std.map.of_entries, [{D}, {reads}]), cmp({D})), {arr})])")


def draw(rng):
    deps = [("Query", f"q{i}") for i in range(rng.randint(1, 9))] + [("Policy", f"p{i}") for i in range(rng.randint(0, 3))] \
        + [("Constraint", f"c{i}") for i in range(rng.randint(0, 2))]
    objs = ["o0", "o1", "o2"]
    cells = [(o, f) for o in objs for f in ("f0", "f1")]

    def graph(keep):
        g = {}
        for d in deps:
            if rng.random() < keep:
                g[d] = ({o for o in objs if rng.random() < 0.2}, {c for c in cells if rng.random() < 0.15},
                        {u for u in deps if u != d and rng.random() < 0.25})
        return g
    before = graph(0.9)
    after = {d: (r if rng.random() < 0.7 else (r[0], r[1], {u for u in deps if u != d and rng.random() < 0.25}))
             for d, r in before.items() if rng.random() < 0.9}
    after.update({d: r for d, r in graph(0.2).items() if d not in after})
    fp = ({c for c in cells if rng.random() < 0.1}, {o for o in objs if rng.random() < 0.08},
          {d for d in deps if rng.random() < 0.1})
    return fp, before, after


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cases", type=int, default=60)
    ap.add_argument("--seed", type=int, default=7)
    ap.add_argument("--noema-lang", dest="nl")
    args = ap.parse_args(argv)
    rng = random.Random(args.seed)
    lines, roots, expect = [], [], []
    for n in range(args.cases):
        fp, before, after = draw(rng)
        want = impact_between(fp, before, after)
        expect.append(len(want))
        fpt = (f"con(strata.kernel.dependencies.Footprint, [], 'Footprint', [{set_term(CELL, map(cell_term, sorted(fp[0])))}, "
               f"{set_term(OBJ, map(obj_term, sorted(fp[1])))}, {set_term(D, map(dep_term, sorted(fp[2])))}, {set_term(CELL, [])}])")
        call = f"app(app(app(ref(strata.kernel.dependencies.impact_between), {fpt}), {graph_term(before)}), {graph_term(after)})"
        lines.append(f"def $c{n} :: arrow(unit, [], bool).")
        lines.append(f"$c{n}(U) := app(app(eq(set({D})), {call}), {set_term(D, map(dep_term, sorted(want)))}).")
        roots.append(f"strata.kernel.impactcheck.c{n}")
    reaching = sum(1 for k in expect if k)
    nl = check.noema_lang(args.nl)
    db = check.spec_store(nl)
    files = check.dependency_files("kernel") + sorted((HERE / "kernel").glob("*.nl"))
    with tempfile.TemporaryDirectory() as td:
        combined = pathlib.Path(td) / "impact.nl"
        combined.write_text("\n".join(f.read_text(encoding="utf-8") for f in files)
                            + "\nmodule strata.kernel.impactcheck.\n" + "\n".join(lines) + "\n", encoding="utf-8")
        cmd = ["eval", "--in", str(combined), "--db", str(db), "--fuel", "100000000"]
        for r in roots:
            cmd += ["--root", r]
        r = check.run(nl, cmd)
    out = r.stdout + r.stderr
    verdict = dict(re.findall(r"^(strata\.kernel\.impactcheck\.c\d+)\s+(.*)$", out, re.M))
    bad = [c for c in roots if verdict.get(c, "").strip() != "= Noema.Lit.bool true"]
    for c in bad[:10]:
        print(f"DISAGREE {c}: {verdict.get(c, 'no verdict')}")
    if len(verdict) < len(roots):
        print(out.strip()[:3000])
    print(f"check_impact: {len(roots) - len(bad)}/{len(roots)} agree ({reaching} reach a dependent, "
          f"most {max(expect)}): {'PASS' if not bad else 'FAIL'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
