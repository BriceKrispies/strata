"""Check the generated serde decoders (rule deserialize-as-generated, `json.de.*`) against Rust.

    python3 noema/core/check_de.py              # compare with check_de_expected.jsonl
    python3 noema/core/check_de.py --refresh    # print the expected results from Rust again

The generator writes, beside the kernel's translation, `de_shapes.json`: each decodable type's serde
shape (variants, JSON names, field types, defaults). From it this builds, per type, a fixed set of
JSON samples: a valid value of each variant, and the ways serde can refuse one (a missing field, a
field of the wrong type, an unknown field, the array form too short and too long, an unknown
variant, a unit variant with content, a map with two keys, and values of the wrong JSON kind).

`check_de_expected.jsonl` holds, per type and sample, what Rust gives:
`serde_json::from_value::<T>(sample)`, as `ok <serde_json::to_string(&to_value(v))>` or
`err <Display text>`. It is printed by a small crate built against strata-kernel and
strata-model-core (`--refresh`); change it only by printing it from Rust again. The Noema decoder of
each type is evaluated on the same samples with `noema-lang eval` (an `ok` value re-encoded by the
type's generated encoder and written as serde_json's text) and must give the same text.
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check as C  # noqa: E402
from agree import split_top  # noqa: E402

ROOT = C.HERE.parent.parent
EXPECTED = C.HERE / "check_de_expected.jsonl"
UUID = "6a0f3c1e-2280-4000-8000-000000000001"
WIDTHS = {"u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "int"}


def shapes():
    """Run the generator for the kernel into a scratch directory; return its decoder shapes."""
    out = pathlib.Path(tempfile.mkdtemp())
    exe = ROOT / "noema/skeleton/target/release/strata-nl-skeleton"
    args = (C.HERE / "kernel/skeleton.args").read_text().split()
    subprocess.run([str(exe), "--crate", "crates/kernel", "--spec", "noema/spec", "--module-prefix", "strata.kernel",
                    "--out", str(out), "--crate-label", "crates/kernel", *args], cwd=ROOT, check=True, capture_output=True)
    return json.loads((out / "de_shapes.json").read_text())


def head(ty):
    ty = ty.strip()
    if "(" not in ty:
        return ty, []
    h, rest = ty.split("(", 1)
    return h, [x.strip() for x in split_top(rest[:-1], ",")]


class Samples:
    def __init__(self, shapes):
        self.S = shapes

    def valid(self, ty, depth=0, variant=0):
        h, a = head(ty)
        if h == "str":
            return "ab"
        if h == "char":
            return "c"
        if h == "bool":
            return True
        if h == "unit":
            return None
        if h in WIDTHS:
            return 1
        if h == "option":
            return self.valid(a[0], depth + 1)
        if h in ("array", "set"):
            return [] if depth > 3 else [self.valid(a[0], depth + 1)]
        if h == "map":
            return {} if depth > 3 else {self.key(a[0]): self.valid(a[1], depth + 1)}
        if h == "tuple":
            return [self.valid(t, depth + 1) for t in a]
        if h == "adt":
            tid = a[0]
            if tid == "strata.types.Json":
                return {"x": [1, "y", None]}
            if tid == "strata.types.Uuid":
                return UUID
            sh = self.S.get(tid)
            if sh is None:
                return None
            return self.of_shape(sh, depth, variant)
        return None

    def key(self, ty):
        h, _ = head(ty)
        if h in WIDTHS:
            return "1"
        v = self.valid(ty, 9)
        return v if isinstance(v, str) else "ab"

    def simple_variant(self, sh, depth):
        """At depth, a variant whose fields do not recurse (a unit variant first)."""
        vs = sh["variants"]
        for i, v in enumerate(vs):
            if v["kind"] == "unit":
                return i
        for i, v in enumerate(vs):
            if all("adt(" not in t or "Json" in t or "Uuid" in t for t in v["types"]):
                return i
        return 0

    def content(self, v, depth):
        vals = [self.valid(t, depth + 1) for t in v["types"]]
        if v["kind"] == "unit":
            return None
        if v["kind"] == "tuple":
            return vals[0] if len(vals) == 1 else vals
        return dict(zip(v["names"], vals))

    def of_shape(self, sh, depth, variant=0):
        if depth > 4 and sh["enum"]:
            variant = self.simple_variant(sh, depth)
        if sh["try_from_string"]:
            return "ab"
        if sh["transparent"]:
            return self.valid(sh["variants"][0]["types"][0], depth + 1)
        v = sh["variants"][min(variant, len(sh["variants"]) - 1)]
        if not sh["enum"]:
            if v["kind"] == "unit":
                return None
            return self.content(v, depth)
        if v["kind"] == "unit":
            return v["json"]
        return {v["json"]: self.content(v, depth)}

    def of(self, tid):
        """The samples of a type: valid values and the ways serde refuses one."""
        sh = self.S[tid]
        adt = f"adt({tid}, [])"
        out = [None, True, 5, -5, "zz", [], {}]
        if self.valid(adt) == UUID:
            # uuid's parse_str forms and the errors InvalidUuid::into_err reports.
            out += ["", "{}", "!", "zz", "6A0F3C1E228040008000000000000001", "6A0F3C1E22804000800000000000000",
                    "{6a0f3c1e-2280-4000-8000-000000000001}", "URN:UUID:6a0f3c1e-2280-4000-8000-000000000001",
                    "urn:uuid:6a0f3c1e-2280-4000-8000-00000000000g", "F9168C5E-CEB2-4faa-B6BF-329BF39FA1E45",
                    "F9168C5E-CEB2-4faa-BBF-329BF39FA1E4", "F9168C5E-CEB2-4faa-BGBF-329BF39FA1E4",
                    "F9168C5E-CEB2F4faaFB6BFF329BF39FA1E4", "F9168C5E-CEB2-4faaFB6BFF329BF39FA1E4",
                    "F9168C5E-CEB2-4faa-B6BFF329BF39FA1E4", "F9168C5E-CEB2-4faa", "F9168C5E-CEB2-4faaXB6BFF329BF39FA1E4",
                    "{F9168C5E-CEB2-4faa9B6BFF329BF39FA1E41", "6a0f3c1e-2280-4000-8000-00000000000\u00e9",
                    "{6a0f3c1e-2280-4000-8000-00000000000}", "6a0f3c1e+2280-4000-8000-000000000001", "x" * 46]
        if not sh["enum"]:
            out.append(self.valid(adt))
            v = sh["variants"][0]
            if v["kind"] == "named" and not sh["transparent"] and not sh["try_from_string"]:
                full = self.content(v, 0)
                names = v["names"]
                for n in names[:4]:
                    out.append({k: x for k, x in full.items() if k != n})
                for n in names[:3]:
                    out.append({**full, n: [True]})
                out.append({**full, "zz_extra": 1})
                seq = [full[n] for n in names]
                out += [seq, seq[:-1], seq + [1]]
            elif v["kind"] == "tuple" and len(v["types"]) > 1:
                seq = self.content(v, 0)
                out += [seq[:-1], seq + [1]]
        else:
            for i, v in enumerate(sh["variants"]):
                out.append(self.of_shape(sh, 0, i))
                out.append(v["json"])
                if v["kind"] == "unit":
                    out.append({v["json"]: 1})
                elif v["kind"] == "tuple" and len(v["types"]) > 1:
                    out += [{v["json"]: []}, {v["json"]: self.content(v, 0)[:-1]}]
                elif v["kind"] == "named":
                    c = self.content(v, 0)
                    if c:
                        out.append({v["json"]: {k: x for k, x in c.items() if k != v["names"][0]}})
                    out.append({v["json"]: []})
            first = sh["variants"][0]["json"]
            out += ["zz_unknown", {"zz_unknown": None}, {first: None, "zz": None}]
        seen, uniq = set(), []
        for x in out:
            k = json.dumps(x, sort_keys=True)
            if k not in seen:
                seen.add(k)
                uniq.append(k)
        return uniq


def rust_path(tid, name):
    if tid in ("strata.types.Timestamp", "strata.types.DurationMs"):
        return f"strata_model_core::prelude::{name}"
    if tid.startswith("strata.types."):
        trl = (ROOT / "crates/model-core/src/tenant_rule_language.rs").read_text()
        mod = "tenant_rule_language" if re.search(rf"pub (struct|enum) {name}\b", trl) else "types"
        return f"strata_model_core::{mod}::{name}"
    rest = tid[len("strata.kernel."):]
    return "strata_kernel::" + rest.replace(".", "::")


def refresh(S, samples):
    """Print the expected results from Rust: a crate in a scratch directory, built against the workspace."""
    d = pathlib.Path(tempfile.mkdtemp())
    (d / "src").mkdir()
    (d / "Cargo.toml").write_text(
        '[package]\nname = "check-de"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\n'
        f'serde = "1"\nserde_json = "=1.0.154"\nstrata-kernel = {{ path = "{ROOT}/crates/kernel" }}\n'
        f'strata-model-core = {{ path = "{ROOT}/crates/model-core" }}\n[workspace]\n')
    lines = ["fn r<T: serde::de::DeserializeOwned + serde::Serialize>(id: &str, j: &str) {",
             " let v: serde_json::Value = serde_json::from_str(j).unwrap();",
             " let out = match serde_json::from_value::<T>(v) { Ok(x) => format!(\"ok {}\", serde_json::to_string(&serde_json::to_value(&x).unwrap()).unwrap()), Err(e) => format!(\"err {e}\") };",
             " println!(\"{}\", serde_json::json!([id, j, out]));", "}",
             "fn main() {"]
    for tid, ss in samples.items():
        p = rust_path(tid, S[tid]["name"])
        for s in ss:
            lines.append(f" r::<{p}>({json.dumps(tid)}, {json.dumps(s)});")
    lines.append("}")
    (d / "src/main.rs").write_text("\n".join(lines) + "\n")
    r = subprocess.run(["cargo", "run", "-q", "--release"], cwd=d, capture_output=True, text=True,
                       env={**__import__("os").environ, "CARGO_TARGET_DIR": str(ROOT / "target/check-de")})
    if r.returncode != 0:
        sys.exit(f"check_de: the Rust printer failed:\n{r.stderr[-3000:]}")
    EXPECTED.write_text(r.stdout, encoding="utf-8")
    print(f"check_de: wrote {EXPECTED.name} ({len(r.stdout.splitlines())} results)")


def _nl(text):
    t = "prim(arrEmpty(int), [])"
    for ch in text:
        t = f"prim(arrPush(int), [{t}, lit(int({ord(ch)}))])"
    return f"app(ref(std.unicode.encode), {t})"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--refresh", action="store_true")
    ap.add_argument("--type", action="append", help="only these types")
    args = ap.parse_args(argv)
    S = shapes()
    gen = Samples(S)
    samples = {tid: gen.of(tid) for tid in sorted(S) if not S[tid]["params"]}
    if args.refresh:
        refresh(S, samples)
        return 0
    want = {}
    for line in EXPECTED.read_text(encoding="utf-8").splitlines():
        tid, sample, result = json.loads(line)
        want.setdefault(tid, {})[sample] = result
    J = "strata.kernel.json"
    lines = ["module strata.kernel.decheck."]
    roots, order = [], {}
    for tid, ss in samples.items():
        if args.type and tid not in args.type:
            continue
        if tid not in want or any(s not in want[tid] for s in ss):
            print(f"STALE {tid}: samples changed; run with --refresh")
            continue
        sh = S[tid]
        enc = f"app(ref({J}.text), app(ref({sh['decoder'].replace('.de.', '.', 1)}), V))" if sh["serialize"] else 'lit(str(""))'
        name = re.sub(r"\W", "_", tid)
        acc = 'lit(str(""))'
        for s in ss:
            got = (f"case(app(ref({J}.from_str), {_nl(s)}), [[J] => case(app(ref({sh['decoder']}), J), "
                   f"[[V] => prim(strAppend, [lit(str(\"ok \")), {enc}]), [E] => prim(strAppend, [lit(str(\"err \")), E])]), [E] => lit(str(\"bad sample\"))])")
            exp = want[tid][s]
            if not sh["serialize"] and exp.startswith("ok "):
                exp = "ok "
            acc = f"prim(strAppend, [{acc}, ( prim(strEq, [{got}, {_nl(exp)}]) -> lit(str(\"1\")) ; lit(str(\"0\")) )])"
        lines.append(f"def ${name} :: arrow(unit, [], str).")
        lines.append(f"${name}(U) := {acc}.")
        roots.append(f"strata.kernel.decheck.{name}")
        order[name] = tid
    files = sorted((C.HERE / "kernel").glob("*.nl"))
    comb = pathlib.Path(tempfile.mkdtemp()) / "check_de.nl"
    comb.write_text("\n".join(f.read_text(encoding="utf-8") for f in files) + "\n" + "\n".join(lines) + "\n", encoding="utf-8")
    nl = C.noema_lang(None)
    db = C.spec_store(nl)
    bad = 0
    got = {}
    for i in range(0, len(roots), 40):
        cmd = ["eval", "--in", str(comb), "--db", str(db)]
        for r in roots[i:i + 40]:
            cmd += ["--root", r]
        r = C.run(nl, cmd)
        out = r.stdout + r.stderr
        got.update(re.findall(r'strata\.kernel\.decheck\.(\w+) = Noema\.Lit\.str\s*"([01]*)"', out))
        if not re.search(r"decheck\.\w+ = ", out):
            print(out[-2000:])
    for name, tid in order.items():
        g = got.get(name)
        n = len(samples[tid])
        if g == "1" * n:
            continue
        bad += 1
        if g is None:
            print(f"FAIL {tid}: no value (the evaluation failed)")
        else:
            print(f"FAIL {tid}:", [(samples[tid][i], want[tid][samples[tid][i]]) for i in range(n) if g[i] != "1"][:6])
    total = sum(len(samples[order[n]]) for n in order)
    print(f"check_de: {len(order) - bad}/{len(order)} types agree with serde ({total} samples)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
