import sys
import pathlib as _pl
sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))
sys.path.insert(0, str(_pl.Path(__file__).resolve().parent))
import convert, format_op
from convert import Refuse, parse_ty
from strata_parse import parse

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

el0 = convert.Elab({"id": "demo"})
def V(name, tytext):
    return (el0.fresh(name), parse_ty(tytext))
env = {
    "ts": V("ts", "timestamp"), "uu": V("uu", "uuid"), "ch": V("ch", "char"),
    "big": V("big", "u128"), "raw": V("raw", "int"), "by": V("by", "bytes"),
    "js": V("js", "json"), "st": V("st", "string"), "b": V("b", "bool"),
    "opts": (el0.fresh("opts"), ("option", ("b", "string"))),
    "lst": (el0.fresh("lst"), ("list", ("b", "string"))),
    "setu": (el0.fresh("setu"), ("set", ("b", "u64"))),
    "mp": (el0.fresh("mp"), ("map", ("b", "string"), ("b", "u64"))),
    "un": (el0.fresh("un"), ("unit",)),
    "flt": V("flt", "f64"),
}
cases = [
    ("format('{} {} {} {} {}', ts, uu, ch, big, raw)", "ok"),
    ("format('{:json}', opts)", "ok"),
    ("format('{:json}', lst)", "ok"),
    ("format('{:json}', setu)", "ok"),
    ("format('{:json}', ts)", "ok"),
    ("format('{:?}', lst)", "ok"),
    ("format('{:?}', un)", "ok"),
    ("format('{:?}', ch)", "ok"),
    ("format('{}', by)", "format-display-bytes"),
    ("format('{:json}', js)", "format-json-jsonvalue"),
    ("format('{:json}', ch)", "format-json-char"),
    ("format('{:?}', mp)", "format-debug-map"),
    ("format('{:?}', setu)", "format-debug-set"),
    ("format('{}', opts)", "format-display-option"),
    ("format('{:?}', flt)", "format-debug-float-f64"),
    ("format('{:json}', flt)", "format-json-float-f64"),
    ("format('x')", "ok"),
    ("format('{{}}', st)", "ok"),
    ("format('a{:json}b', opts)", "ok"),
]
bad = 0
for src, want in cases:
    el = convert.Elab({"id": "demo"})
    el.ctx = el0.ctx
    try:
        term, ty = format_op.elab_format(el, parse(src)[4], None, env)
        bal = balance_ok(term)
        helpers_bal = all(balance_ok(v) for v in getattr(el, "fmt_helpers", {}).values())
        status = "OK" if (want == "ok" and bal and helpers_bal) else "MISMATCH"
        if status != "OK": bad += 1
        print(status, src, "want", want, "bal", bal, helpers_bal, "helpers", list(getattr(el, 'fmt_helpers', {})))
        if src.startswith("format('{{}}'"):
            print("   term:", term)
    except Refuse as r:
        status = "OK" if str(r) == want else "MISMATCH"
        if status != "OK": bad += 1
        print(status, src, "want", want, "got", r)
print("bad =", bad)
