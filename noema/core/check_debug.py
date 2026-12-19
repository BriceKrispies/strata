"""Check generated Debug text (rule debug-as-generated) against Rust's own output.

    python3 noema/core/check_debug.py

Each case evaluates a `strata.kernel.debug` function with `noema-lang eval` and compares it with
the text `format!("{:?}", v)` printed for the same value. The expected strings were printed by Rust
(strata-model-core plus uuid 1) from the same values; change one only by printing it from Rust again.
"""
import sys, pathlib, tempfile
sys.path.insert(0, 'noema/core'); import check as C
def s(text):
    t = "prim(arrEmpty(int), [])"
    for ch in text: t = f"prim(arrPush(int), [{t}, lit(int({ord(ch)}))])"
    return f"app(ref(std.unicode.encode), {t})"
def arr(ty, xs):
    t = f"prim(arrEmpty({ty}), [])"
    for x in xs: t = f"prim(arrPush({ty}), [{t}, {x}])"
    return t
V = lambda c, *a: f"con(strata.types.Value, [], '{c}', [{', '.join(a)}])"
VT = "adt(strata.types.Value, [])"
D = "strata.kernel.debug"
cases = {
 "value": (f"app(ref({D}.types.Value), {V('List', arr(VT, [V('Str', s(chr(97)+chr(34)+'b'+chr(10)+chr(9)+chr(92)+chr(39)+chr(1)+chr(127)+'é')), V('Int', 'prim(iBin(sub, i64), [lit(i64(0)), lit(i64(3))])'), V('Null'), V('Bool', 'lit(bool(true))'), V('Ref', 'con(strata.types.RecordId, [], \'RecordId\', [lit(u64(7))])')]))})",
           'List([Str("a\\"b\\n\\t\\\\\'\\u{1}\\u{7f}é"), Int(-3), Null, Bool(true), Ref(RecordId(7))])'),
 "kind": (f"app(ref({D}.types.ErrorKind), con(strata.types.ErrorKind, [], 'UnknownField', []))", "UnknownField"),
 "check": (f"app(ref({D}.types.Check), con(strata.types.Check, [], 'Check', [{s('r')}, lit(bool(false)), {s('d')}]))", 'Check { rule: "r", passed: false, detail: "d" }'),
 "map": (f"app(app(app(ref({D}.map, [str, i64]), ref({D}.str)), ref({D}.i64)), app(app(app(app(ref(std.map.insert, [str, i64]), cmp(str)), app(app(app(app(ref(std.map.insert, [str, i64]), cmp(str)), ref(std.map.empty, [str, i64])), {s('b')}), lit(i64(2)))), {s('a')}), prim(iBin(sub, i64), [lit(i64(0)), lit(i64(1))])))", '{"a": -1, "b": 2}'),
 "set": (f"app(app(ref({D}.set, [u32]), ref({D}.u32)), app(app(app(ref(std.set.insert, [u32]), cmp(u32)), app(app(app(ref(std.set.insert, [u32]), cmp(u32)), ref(std.set.empty, [u32])), lit(u32(3)))), lit(u32(1))))", "{1, 3}"),
 "tuple": (f"app(app(app(app(app(ref({D}.tuple4, [option(u8), option(i64), char, char]), app(ref({D}.option, [u8]), ref({D}.u8))), app(ref({D}.option, [i64]), ref({D}.i64))), ref({D}.char)), ref({D}.char)), con(std.Tuple4, [option(u8), option(i64), char, char], 'Mk', [con(std.Option, [u8], 'Some', [lit(u8(1))]), con(std.Option, [i64], 'None', []), lit(char(120)), lit(char(39))]))", "(Some(1), None, 'x', '\\'')"),
 "segment": (f"app(ref({D}.types.SegmentId), con(strata.types.SegmentId, [], 'SegmentId', [con(strata.types.Uuid, [], 'Uuid', [{s('67e55044-10b1-426f-9247-bb680e5fe0c8')}])]))", "SegmentId(67e55044-10b1-426f-9247-bb680e5fe0c8)"),
 "result": (f"app(app(app(ref({D}.types.Result, [u64, str]), ref({D}.u64)), ref({D}.str)), con(strata.types.Result, [u64, str], 'Err', [{s('no')}]))", 'Err("no")'),
}
lines = ["module strata.kernel.dbgcheck."]
roots = []
for k, (term, want) in cases.items():
    lines.append(f"def ${k} :: arrow(unit, [], bool).")
    lines.append(f"${k}(U) := app(app(eq(str), {term}), {s(want)}).")
    lines.append(f"def ${k}_text :: arrow(unit, [], str).")
    lines.append(f"${k}_text(U) := {term}.")
    roots += [f"strata.kernel.dbgcheck.{k}", f"strata.kernel.dbgcheck.{k}_text"]
files = sorted(pathlib.Path('noema/core/kernel').glob('*.nl'))
comb = pathlib.Path(tempfile.mkdtemp()) / 'check_debug.nl'
comb.write_text("\n".join(f.read_text() for f in files) + "\n" + "\n".join(lines) + "\n")
nl = C.noema_lang(None); db = C.spec_store(nl)
cmd = ["eval", "--in", str(comb), "--db", str(db)]
for r in roots: cmd += ["--root", r]
r = C.run(nl, cmd)
out = r.stdout + r.stderr
bad = [k for k in cases if f"strata.kernel.dbgcheck.{k} = Noema.Lit.bool true" not in out]
for k in cases:
    print(("FAIL " if k in bad else "PASS ") + k)
if bad:
    print(out[-4000:])
print(f"check_debug: {len(cases) - len(bad)}/{len(cases)} pass")
sys.exit(1 if bad else 0)
