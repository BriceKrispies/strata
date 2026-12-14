#!/usr/bin/env python3
import json, sys
sys.path.insert(0, str(__import__("pathlib").Path(__file__).resolve().parent))
from strata_paths import DUMP, OUT_ROOT
from strata_parse import parse

d = json.load(open(DUMP, encoding="utf-8"))
refused = set()
for line in open(OUT_ROOT / "refuse.txt", encoding="utf-8"):
    refused.add(line.split("\t")[0])
translated = [f["id"] for f in d["functions"] if f["id"] not in refused]

def calls_in(node, out):
    if isinstance(node, tuple):
        if node and node[0] == "call":
            out.add(node[1])
        for x in node:
            calls_in(x, out)
    elif isinstance(node, list):
        for x in node:
            calls_in(x, out)

graph = {}
for f in d["functions"]:
    s = set()
    for lb in f.get("let") or []:
        calls_in(parse(lb["expr"]), s)
    calls_in(parse(f.get("body") or ""), s)
    graph[f["id"]] = s

def closure_reaches_hole(fid, seen=None):
    if fid not in translated:
        return True
    if seen is None:
        seen = set()
    if fid in seen:
        return False
    seen.add(fid)
    return any(closure_reaches_hole(c, seen) for c in graph.get(fid, ()))

free = [f for f in translated if not closure_reaches_hole(f)]
print(f"translated={len(translated)} hole_free={len(free)}")
print(" ".join(free))
open(OUT_ROOT / "holefree.txt", "w").write("\n".join(free))
