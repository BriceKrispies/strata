import sys, json
import pathlib as _pl; sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))  # pipeline root (strata_paths)
sys.path.insert(0, str(_pl.Path(__file__).resolve().parent))
import convert
import language_op as L

SITE_FNS = ["null-value","policy-step","clear-breaks","constraint-checks","defaults",
"text-starts-with","workflow-step","scoped-policy-step","scoped-step","named-read",
"redact","decide-run","object-problems","policy-problems","workflow-problems",
"query-problems","scope-predicate-problem","expr-problem","truth-problem","policy-check-text"]

orig_plain = convert.Elab.e_plain_op
def patched(self, name, args, expected, env):
    if name in ("eval", "check", "print"):
        return L.elab_language_op(self, name, args, expected, env)
    return orig_plain(self, name, args, expected, env)
convert.Elab.e_plain_op = patched
try:
    for fid in SITE_FNS:
        f = convert.FNS[fid]
        el = convert.Elab(f)
        try:
            out = el.elab_function(f)
            print("OK  ", fid, "helpers:", len(getattr(el, "lang_helpers", {})),
                  sorted(getattr(el, "lang_helpers", {}).keys())[:6], "... outlen", len(out))
        except convert.Refuse as r:
            print("REFUSE", fid, "=>", r, "| lang_helpers:", len(getattr(el, "lang_helpers", {})))
        except RecursionError:
            print("RECURSION", fid)
finally:
    convert.Elab.e_plain_op = orig_plain
