#!/usr/bin/env python3
import json, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from strata_paths import DUMP, OUT_ROOT, GENERATED_DIR
d = json.load(open(DUMP, encoding="utf-8"))
free = {l.strip() for l in open(OUT_ROOT / "holefree.txt", encoding="utf-8") if l.strip()}
ALLOWED = {"u64","i64","u32","i32","string","bool","list<string>","list<u64>","list<i64>","option<u64>","option<i64>","option<string>"}
def has_fix(v):
    if isinstance(v, dict): return "fixture" in v or any(has_fix(x) for x in v.values())
    if isinstance(v, list): return any(has_fix(x) for x in v)
    return False
def rust_str(s):
    out = []
    for ch in s:
        if ch == '"': out.append('\\"')
        elif ch == "\\": out.append("\\\\")
        elif ch == "\n": out.append("\\n")
        elif ch == "\r": out.append("\\r")
        elif ch == "\t": out.append("\\t")
        elif ord(ch) < 0x20 or ord(ch) == 0x7f: out.append(f"\\u{{{ord(ch):x}}}")
        else: out.append(ch)
    return '"' + "".join(out) + '"'
def marshal(v, ty):
    if ty == "string": return f"Arc::from({rust_str(v)})"
    if ty == "bool": return "1u8" if v else "0u8"
    if ty.startswith("list<"):
        inner = ty[5:-1]
        items = ", ".join(marshal(x, inner) for x in v)
        return f"Arc::new(vec![{items}])"
    if ty.startswith("option<"):
        raise AssertionError("option not in subset")
    return str(v)  # numbers
def expect(v, ty):
    if ty == "string": return f"{rust_str(v)}"
    if ty == "bool": return "1u8" if v else "0u8"
    if ty.startswith("list<"):
        inner = ty[5:-1]
        if inner == "string":
            if not v: return "Vec::<String>::new()"
            return "vec![" + ", ".join(expect(x, inner) + ".to_string()" for x in v) + "]"
        return "vec![" + ", ".join(expect(x, inner) for x in v) + "]"
    return str(v)

lines = ["use std::sync::Arc;", "fn main() {"]
total = 0
for f in d["functions"]:
    if f["id"] not in free: continue
    tys = [p["type"] for p in f.get("params") or []] + [f.get("returns")]
    if not all(t in ALLOWED for t in tys): continue
    if any(t.startswith("option<") for t in tys): continue
    exs = f.get("examples") or []
    if any(has_fix(e.get("args")) or has_fix(e.get("result")) for e in exs): continue
    fn = "nm_export_" + f["id"].replace("-", "_")
    ptypes = [p["type"] for p in f.get("params") or []]
    pnames = [p["name"] for p in f.get("params") or []]
    rty = f.get("returns")
    for e in exs:
        args = ", ".join(marshal(e["args"][n], t) for n, t in zip(pnames, ptypes))
        call = f"nm_app::{fn}({args})"
        if rty == "string":
            lines.append(f'assert_eq!({call}.to_string(), {expect(e["result"], rty)});')
        elif rty.startswith("list<"):
            inner = rty[5:-1]
            if inner == "string":
                lines.append(f'assert_eq!({call}.iter().map(|x| x.to_string()).collect::<Vec<_>>(), {expect(e["result"], rty)});')
            else:
                lines.append(f'assert_eq!({call}.as_slice(), &{expect(e["result"], rty)});')
        else:
            lines.append(f"assert_eq!({call}, {expect(e['result'], rty)});")
        total += 1
lines.append(f'println!("differential AGREE ({total} examples)");')
lines.append("}")
(lambda p: (p.parent.mkdir(parents=True, exist_ok=True), p.write_text("\n".join(lines) + "\n", encoding="utf-8")))(GENERATED_DIR / "nm_app" / "examples" / "differential.rs")
print("examples:", total)
