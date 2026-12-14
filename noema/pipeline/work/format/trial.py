import sys, collections, pathlib
import pathlib as _pl; sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))  # pipeline root (strata_paths)
sys.path.insert(0, str(_pl.Path(__file__).resolve().parent))
from strata_paths import OUT_ROOT
import convert
import format_op

orig = convert.Elab.e_plain_op
def patched(self, name, args, expected, env):
    if name == "format":
        return format_op.elab_format(self, args, expected, env)
    return orig(self, name, args, expected, env)
convert.Elab.e_plain_op = patched

def balance_ok(s):
    depth = 0; i = 0; instr = False; esc = False
    while i < len(s):
        c = s[i]
        if instr:
            if esc: esc = False
            elif c == "\\": esc = True
            elif c == '"': instr = False
        else:
            if c == '"': instr = True
            elif c in "([": depth += 1
            elif c in ")]":
                depth -= 1
                if depth < 0: return False
        i += 1
    return depth == 0 and not instr

def term_after(s, kw):
    # crude: check every prim(/app(/case(/lit( in s is balanced overall (handled by balance_ok)
    return balance_ok(s)

ok = []; refuses = {}; helpers_all = {}
bad_balance = []
for f in convert.d["functions"]:
    el = convert.Elab(f)
    try:
        out = el.elab_function(f)
        ok.append(f["id"])
        for k, v in getattr(el, "fmt_helpers", {}).items():
            helpers_all.setdefault(k, v)
        if not balance_ok(out):
            bad_balance.append(f["id"])
    except convert.Refuse as r:
        refuses[f["id"]] = str(r)
    except RecursionError:
        refuses[f["id"]] = "recursion"
    except Exception as e:
        refuses[f["id"]] = f"OTHER:{type(e).__name__}:{e}"

print(f"ok {len(ok)}/364  refused {len(refuses)}")
print("bad balance:", bad_balance)
print("helpers:", len(helpers_all))
for k in sorted(helpers_all):
    if not balance_ok(helpers_all[k]):
        print("HELPER UNBALANCED", k)
print("refusal census:")
for reason, n in collections.Counter(refuses.values()).most_common():
    print(f"  {n:4d}  {reason}")
# functions that contain format and still refuse: why?
fmt_fns = set()
import json
from strata_parse import parse
def walk(e, fn):
    if isinstance(e, tuple):
        fn(e)
        for x in e[1:]: walk(x, fn)
    elif isinstance(e, list):
        for x in e: walk(x, fn)
for f in convert.d["functions"]:
    for src in ([x["expr"] for x in f.get("let") or []] + [f.get("body") or ""]):
        if not src: continue
        walk(parse(src), lambda e: fmt_fns.add(f["id"]) if e and e[0] == "op" and e[1] == "format" else None)
still = {k: v for k, v in refuses.items() if k in fmt_fns}
print(f"\nformat-containing functions: {len(fmt_fns)}; ok {len(fmt_fns)-len(still)}; still refused {len(still)}")
for reason, n in collections.Counter(still.values()).most_common():
    print(f"  {n:4d}  {reason}")
for fid in sorted(still)[:15]:
    print("  sample", fid, still[fid])
_trial_out = OUT_ROOT / "work" / "format" / "trial-helpers.nl"
_trial_out.parent.mkdir(parents=True, exist_ok=True)
_trial_out.write_text(
    format_op.emit_helpers(helpers_all), encoding="utf-8")
print("wrote trial-helpers.nl")
