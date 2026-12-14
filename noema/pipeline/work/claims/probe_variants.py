import json, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2]))
from strata_paths import OUT_ROOT
import convert_claims as cc

d = json.load(open(cc.FULL_DUMP, encoding="utf-8"))
claims = d["claims"]
# one real claim per evaluate method (first in dump order), plus the rare
# eventually-expr form, plus requirements exercising check/cases/seam/traces-absent.
picked = {}
for cl in claims:
    m = cl["evaluate"]["method"]
    picked.setdefault(m, cl)
extra_ids = []
for want in [
    next(cl for cl in claims if cl["evaluate"]["method"] == "eventually" and "expr" in cl["evaluate"]),
    next(cl for cl in claims if "seam" in cl),
    next(cl for cl in claims if "cases" in cl and cl["kind"] == "requirement"),
    next(cl for cl in claims if cl["kind"] == "requirement" and "traces" not in cl),
    next(cl for cl in claims if cl["kind"] == "requirement" and "check" in cl),
    next(cl for cl in claims if cl["id"] == "m-client-live-impl-trace-parity"),
    next(cl for cl in claims if cl["id"] == "m-role-closure-every-path-cases"),
    next(cl for cl in claims if cl["id"] == "m-ui-guarded-screens-signed-out-journey"),
    next(cl for cl in claims if cl["id"] == "m-public-no-direct-storage"),
    next(cl for cl in claims if cl["id"] == "m-kernel-reaches-nothing"),
]:
    extra_ids.append(want["id"])
sel = list(picked.values())
seen = {c["id"] for c in sel}
for cl in claims:
    if cl["id"] in extra_ids and cl["id"] not in seen:
        sel.append(cl); seen.add(cl["id"])
lines = cc.type_clauses()
# Probe-only: $Json lives in strata-types.nl (committed before this fragment at
# integration); declare it here so `check` without --db can derive over it.
lines.insert(1, "type $Json :: JNull | JBool(v: bool) | JNum(v: str) | JStr(v: str) | JList(v: array(adt($Json, []))) | JObject(v: map(str, adt($Json, []))).")
lines.insert(2, "derive $Json :: [eq, cmp].")
for cl in sel:
    cl_lines, _ = cc.claim_clauses(cl)
    lines.extend(cl_lines)
out = OUT_ROOT / "work" / "claims" / "probe-variants.nl"
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
print(f"probe claims: {len(sel)} methods: {sorted(picked)}")
print(f"wrote {out} ({out.stat().st_size} bytes)")
for cl in sel:
    print(" ", cl["id"], cl["kind"], cl["evaluate"]["method"])
