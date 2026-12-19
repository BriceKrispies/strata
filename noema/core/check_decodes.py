"""Check the generated JSON-string decoders (rule serialize-as-generated, `decodes.*`) against Rust.

    python3 noema/core/check_decodes.py

`check_decodes_expected.tsv` holds, per declared type (crates/kernel/src/declared_types.rs) and sample
string, whether `serde_json::from_value::<T>(Value::String(text)).is_ok()`. It was printed by
`check_decodes_printer.rs` (a `main.rs` for a crate depending on strata-model-core and serde_json);
change it only by printing it from Rust again. Each type's decoder is evaluated over every sample with
`noema-lang eval` and must give the same answers.
"""
import json
import re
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


def main():
    rows = [line.split("\t") for line in (C.HERE / "check_decodes_expected.tsv").read_text(encoding="utf-8").splitlines() if line]
    samples, want = [], {}
    for ty, text, ok in rows:
        t = json.loads(text)
        if t not in samples:
            samples.append(t)
        want.setdefault(ty, {})[t] = ok == "true"
    arr = "prim(arrEmpty(str), [])"
    for t in samples:
        arr = f"prim(arrPush(str), [{arr}, {s(t)}])"
    lines = ["module strata.kernel.decodescheck.", "def $samples :: arrow(unit, [], array(str)).", f"$samples(U) := {arr}."]
    roots = []
    for ty in want:
        f = f"strata.kernel.json.decodes.types.{ty}"
        lines.append(f"def ${ty} :: arrow(unit, [], str).")
        lines.append(f"${ty}(U) := prim(arrFold(str, str), [app(ref(strata.kernel.decodescheck.samples), lit(unit)), lit(str(\"\")), fn(_, Acc, str, [], arrow(str, [], str), fn(_, X, str, [], str, prim(strAppend, [Acc, (app(ref({f}), X) -> lit(str(\"1\")) ; lit(str(\"0\")))])))]).")
        roots.append(f"strata.kernel.decodescheck.{ty}")
    files = sorted((C.HERE / "kernel").glob("*.nl"))
    comb = pathlib.Path(tempfile.mkdtemp()) / "check_decodes.nl"
    comb.write_text("\n".join(f.read_text(encoding="utf-8") for f in files) + "\n" + "\n".join(lines) + "\n", encoding="utf-8")
    nl = C.noema_lang(None)
    db = C.spec_store(nl)
    cmd = ["eval", "--in", str(comb), "--db", str(db)]
    for r in roots:
        cmd += ["--root", r]
    r = C.run(nl, cmd)
    out = r.stdout + r.stderr
    got = dict(re.findall(r'strata\.kernel\.decodescheck\.(\w+) = Noema\.Lit\.str\s*"([01]*)"', out))
    bad = 0
    for ty in want:
        exp = "".join("1" if want[ty][t] else "0" for t in samples)
        g = got.get(ty)
        if g == exp:
            print(f"PASS {ty}")
            continue
        bad += 1
        if g is None:
            print(f"FAIL {ty}: no value\n{out[-800:]}")
        else:
            print(f"FAIL {ty}: Rust and Noema differ on", [(samples[i], exp[i]) for i in range(len(exp)) if i >= len(g) or g[i] != exp[i]][:10])
    print(f"check_decodes: {len(want) - bad}/{len(want)} pass ({len(samples)} samples each)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
