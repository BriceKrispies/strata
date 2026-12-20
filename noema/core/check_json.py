"""Check generated JSON (rules serialize-as-generated, serialize-as-json) and canon against Rust.

    python3 noema/core/check_json.py

Each case evaluates `canon.canonical_json` or `canon.hash_of` over a `strata.kernel.json` encoder with
`noema-lang eval` and compares it with what `strata_kernel::canon` printed for the same value. The
expected strings were printed by Rust (strata-kernel, strata-model-core, uuid 1); change one only by
printing it from Rust again.
"""
import pathlib
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check as C  # noqa: E402


def s(text):
    t = "prim(arrEmpty(int), [])"
    for ch in text:
        t = f"prim(arrPush(int), [{t}, lit(int({ord(ch)}))])"
    return f"app(ref(std.unicode.encode), {t})"


def arr(ty, xs):
    t = f"prim(arrEmpty({ty}), [])"
    for x in xs:
        t = f"prim(arrPush({ty}), [{t}, {x}])"
    return t


def neg(ty, n):
    return f"prim(iBin(sub, {ty}), [lit({ty}(0)), lit({ty}({n}))])"


V = lambda c, *a: f"con(strata.types.Value, [], '{c}', [{', '.join(a)}])"  # noqa: E731
VT = "adt(strata.types.Value, [])"
J = "strata.kernel.json"
K = "strata.kernel.canon"
canon = lambda enc, v: f"app(ref({K}.canonical_json), app({enc}, {v}))"  # noqa: E731
STRMAP = f"app(app(app(app(ref(std.map.insert, [str, i64]), cmp(str)), app(app(app(app(ref(std.map.insert, [str, i64]), cmp(str)), ref(std.map.empty, [str, i64])), {s('b')}), lit(i64(2)))), {s('a')}), {neg('i64', 1)})"

CASES = {
    "value": (
        canon(f"ref({J}.types.Value)", V("List", arr(VT, [V("Str", s('a"\n\x01\x7fé\\')), V("Int", neg("i64", 5)), V("Ref", "con(strata.types.RecordId, [], 'RecordId', [lit(u64(3))])"), V("Null"), V("Bool", "lit(bool(true))"), V("Time", "lit(i64(7))")]))),
        '{"List":[{"Str":"a\\"\\n\\u0001\x7fé\\\\"},{"Int":-5},{"Ref":3},"Null",{"Bool":true},{"Time":7}]}',
    ),
    "tuple_hash": (
        f"app(ref({K}.hash_of), app(app(app(app(app(ref({J}.tuple4, [str, u64, option(str), option(u32)]), ref({J}.str)), ref({J}.u64)), app(ref({J}.option, [str]), ref({J}.str))), app(ref({J}.option, [u32]), ref({J}.u32))), con(std.Tuple4, [str, u64, option(str), option(u32)], 'Mk', [{s('x')}, lit(u64(5)), con(std.Option, [str], 'Some', [{s('y')}]), con(std.Option, [u32], 'None', [])])))",
        "9c9ea3b0d2dfc39c2210ba4249def9b48ff6b9e7643964e92d238409f9f412aa",
    ),
    "struct": (canon(f"ref({J}.types.Check)", f"con(strata.types.Check, [], 'Check', [{s('r')}, lit(bool(false)), {s('d')}])"), '{"detail":"d","passed":false,"rule":"r"}'),
    "kebab": (canon(f"ref({J}.bulk.BulkKind)", "con(strata.kernel.bulk.BulkKind, [], 'Update', [])"), '"update"'),
    "map": (canon(f"app(app(ref({J}.map, [str, i64]), ref({J}.str)), ref({J}.i64))", STRMAP), '{"a":-1,"b":2}'),
    "hash_bytes": (f"app(ref({K}.hash_bytes), app(ref(std.str.bytes), {s('abc')}))", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
    "result": (canon(f"app(app(ref({J}.types.Result, [u64, str]), ref({J}.u64)), ref({J}.str))", f"con(strata.types.Result, [u64, str], 'Err', [{s('no')}])"), '{"Err":"no"}'),
    "uuid_newtype": (canon(f"ref({J}.types.SegmentId)", f"con(strata.types.SegmentId, [], 'SegmentId', [con(strata.types.Uuid, [], 'Uuid', [{s('67e55044-10b1-426f-9247-bb680e5fe0c8')}])])"), '"67e55044-10b1-426f-9247-bb680e5fe0c8"'),
}

# serde_json::from_str::<Value> (json.from_str): "ok " and the compact text of what it read, or "err "
# and serde_json's error Display. Printed by serde_json 1.0.154 (`to_string(&from_str(input)?)`).
FROM_STR = [
    ('[{"type":"paragraph","children":[{"text":"hi"}]},{"type":"x","n":-3,"big":18446744073709551615}]',
     'ok [{"children":[{"text":"hi"}],"type":"paragraph"},{"big":18446744073709551615,"n":-3,"type":"x"}]'),
    (' { "b" : [ true , false , null ] , "a" : "\\u00e9\\n" } ', 'ok {"a":"é\\n","b":[true,false,null]}'),
    ("[1, 2,]", "err trailing comma at line 1 column 7"),
    ('{"a":1}\n x', "err trailing characters at line 2 column 2"),
    ("", "err EOF while parsing a value at line 1 column 0"),
    ('["\\ud800"]', "err unexpected end of hex escape at line 1 column 9"),
    # Floats (owner decision D2): serde_json 1.0.154 writes an f64 with zmij 1.0.23.
    ("[1.5,0.1,1e21,1e-7,-0.0,2.5e+16,1000000000000000.0,0.00001]",
     "ok [1.5,0.1,1e+21,1e-7,-0.0,2.5e+16,1000000000000000.0,0.00001]"),
    ('{"w":123456789012345678901234,"x":-1.0e-300,"y":5e-324,"z":1.7976931348623157e308}',
     'ok {"w":1.2345678901234567e+23,"x":-1e-300,"y":5e-324,"z":1.7976931348623157e+308}'),
    ("[1e400]", "err number out of range at line 1 column 6"),
    ("[0.30000000000000004, 3.0, 1E2]", "ok [0.30000000000000004,3.0,100.0]"),
    # Escaping and nesting (the text is written as bytes; serde_json escapes only `"`, `\` and bytes
    # below 0x20, so U+007F and multi-byte characters stay as they are).
    (r'["q\"b\\s/\b\f\n\r\t\u0001\u001f' + "\x7f é😀" + r'", {}, [], {"k\t\"":[1,{},[[]]],"":""}]',
     r'ok ["q\"b\\s/\b\f\n\r\t\u0001\u001f' + "\x7f é😀" + r'",{},[],{"":"","k\t\"":[1,{},[[]]]}]'),
    (r'{"\u0000":"\u000b\u001e"}', r'ok {"\u0000":"\u000b\u001e"}'),
]
JT = "adt(strata.types.Json, [])"
for i, (text, want) in enumerate(FROM_STR):
    CASES[f"from_str_{i}"] = (
        f"case(app(ref({J}.from_str), {s(text)}), [[V] => prim(strAppend, [{s('ok ')}, app(ref({J}.text), V)]), "
        f"[E] => prim(strAppend, [{s('err ')}, E])])",
        want,
    )


def main():
    lines = ["module strata.kernel.jsoncheck."]
    roots = []
    for k, (term, want) in CASES.items():
        lines.append(f"def ${k} :: arrow(unit, [], bool).")
        lines.append(f"${k}(U) := app(app(eq(str), {term}), {s(want)}).")
        lines.append(f"def ${k}_text :: arrow(unit, [], str).")
        lines.append(f"${k}_text(U) := {term}.")
        roots += [f"strata.kernel.jsoncheck.{k}", f"strata.kernel.jsoncheck.{k}_text"]
    files = sorted((C.HERE / "kernel").glob("*.nl"))
    comb = pathlib.Path(tempfile.mkdtemp()) / "check_json.nl"
    comb.write_text("\n".join(f.read_text(encoding="utf-8") for f in files) + "\n" + "\n".join(lines) + "\n", encoding="utf-8")
    nl = C.noema_lang(None)
    db = C.spec_store(nl)
    cmd = ["eval", "--in", str(comb), "--db", str(db)]
    for r in roots:
        cmd += ["--root", r]
    r = C.run(nl, cmd)
    out = r.stdout + r.stderr
    bad = [k for k in CASES if f"strata.kernel.jsoncheck.{k} = Noema.Lit.bool true" not in out]
    for k in CASES:
        print(("FAIL " if k in bad else "PASS ") + k)
    if bad:
        print(out[-4000:])
    print(f"check_json: {len(CASES) - len(bad)}/{len(CASES)} pass")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
