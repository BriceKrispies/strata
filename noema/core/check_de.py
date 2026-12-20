"""Check the generated serde decoders (rule deserialize-as-generated, `json.de.*`) against Rust.

    python3 noema/core/check_de.py [--crate C]             # compare with the expected results
    python3 noema/core/check_de.py [--crate C] --refresh   # print the expected results from Rust again

The crate defaults to the kernel, whose expected results are `check_de_expected.jsonl`; another
crate's are `check_de_expected.<crate>.jsonl`.

The generator writes, beside the kernel's translation, `de_shapes.json`: each decodable type's serde
shape (variants, JSON names, field types, defaults). From it this builds, per type, a fixed set of
JSON samples: a valid value of each variant, and the ways serde can refuse one (a missing field, a
field of the wrong type, an unknown field, the array form too short and too long, an unknown
variant, a unit variant with content, a map with two keys, and values of the wrong JSON kind).

`check_de_expected.jsonl` holds, per type and sample, what Rust gives:
`serde_json::from_value::<T>(sample)`, as `ok <serde_json::to_string(&to_value(v))>` or
`err <Display text>`, and, for an `ok` value of a type that derives Serialize, its direct text
`serde_json::to_string(&v)` (fields in declaration order, map keys in their order), which the type's
writer `<json module>.str.<path>` (rule serialize-text-as-generated) must give. It is printed by a small crate built against strata-kernel and
strata-model-core (`--refresh`); change it only by printing it from Rust again. The Noema decoder of
each type is evaluated on the same samples with `noema-lang eval` (an `ok` value re-encoded by the
type's generated encoder and written as serde_json's text) and must give the same text.

Beside the types, the integer helpers are checked directly (`BUILTINS`): each integer width and map
keys of each width, on floats (serde's `floating point `X`` text, decision D2: adversarial values
and random bit patterns), integers at and past each range, and map keys serde_json reads with a
position (`01`, `1.5`, `-0`, `1x`, `-`, ..).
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
# Samples per evaluated root (`noema-lang eval` gives each root its own step budget).
CHUNK = 6
UUID = "6a0f3c1e-2280-4000-8000-000000000001"
WIDTHS = {"u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "int"}
J = "strata.kernel.json"


def _floats():
    """Floats for an integer field: adversarial values, then random finite bit patterns (fixed seed)."""
    import random
    import struct
    xs = [1.5, -1.5, 1e21, 1e-7, 5e-324, -0.0, 0.0, 1e300, 1e15, 1e16, 1e-5, 1e-6, 0.1, 0.30000000000000004,
          100.0, 1.7976931348623157e308, 2.2250738585072014e-308, 2.225073858507201e-308, 9007199254740993.0,
          1.2345678901234568e20, 123.456, -2.5e-10, 4.9406564584124654e-323, 1e22, 1e23, 8.98846567431158e307]
    rng = random.Random(20261220)
    while len(xs) < 90:
        x = struct.unpack("<d", rng.getrandbits(64).to_bytes(8, "little"))[0]
        if x == x and abs(x) != float("inf"):
            xs.append(x)
    return xs


INT_SAMPLES = [json.dumps(x) for x in _floats()] + [
    "0", "1", "255", "256", "-1", "-128", "-129", "300", "65536", "4294967296", "18446744073709551615",
    "18446744073709551616", "-9223372036854775808", "-9223372036854775809", "1e2", "1.0", "-0"]
KEYS = ["0", "1", "300", "-1", "-129", "1.5", "-0", "01", "00", "-01", "1e3", "1E400", "1.5e300", "0.0000001",
        "5e-324", "1x", "30x", "300x", "-", "", " 1", "1 ", "+1", "1.", "1e", "1e+", "x", "18446744073709551615",
        "18446744073709551616", "99999999999999999999", "-9223372036854775808", "-9223372036854775809",
        "340282366920938463463374607431768211455", "340282366920938463463374607431768211456",
        "-170141183460469231731687303715884105729", "-x", "0x", "1.5x"]
# Rust type, the Noema decoder (an expression), samples.
BUILTINS = {}
for _w, _rust in [("u8", "u8"), ("u16", "u16"), ("u32", "u32"), ("u64", "u64"), ("u128", "u128"), ("i8", "i8"),
                  ("i16", "i16"), ("i32", "i32"), ("i64", "i64"), ("i128", "i128"), ("int", "usize")]:
    _dec = f"ref({J}.de.int)" if _w == "int" else f"ref({J}.de.{_w})"
    BUILTINS[f"builtin.{_rust}"] = (_rust, _dec, INT_SAMPLES)
    BUILTINS[f"builtin.map.{_rust}"] = (
        f"std::collections::BTreeMap<{_rust}, bool>",
        f"app(app(app(ref({J}.de.map, [{_w}, bool]), cmp({_w})), ref({J}.de.key_{_w})), ref({J}.de.bool))",
        [json.dumps({k: True}) for k in KEYS])


def crate_dir(crate):
    return "crates/" + crate.replace("_", "-")


def expected_file(crate):
    return EXPECTED if crate == "kernel" else C.HERE / f"check_de_expected.{crate}.jsonl"


def pre_swap_args(crate):
    """`--pre-swap-rev REV` for a swapped crate (noema/core/<crate>/pre-swap-rev): the generator refuses
    to read a swapped crate's own source."""
    f = C.HERE / crate / "pre-swap-rev"
    if not f.exists():
        return []
    rev = [l.strip() for l in f.read_text().splitlines() if l.strip() and not l.startswith("#")]
    return ["--pre-swap-rev", rev[0]]


def shapes(crate="kernel"):
    """Run the generator for the crate into a scratch directory; return its decoder shapes."""
    out = pathlib.Path(tempfile.mkdtemp())
    exe = ROOT / "noema/skeleton/target/release/strata-nl-skeleton"
    args = (C.HERE / crate / "skeleton.args").read_text().split()
    args += pre_swap_args(crate)
    subprocess.run([str(exe), "--crate", crate_dir(crate), "--spec", "noema/spec", "--module-prefix", f"strata.{crate}",
                    "--out", str(out), "--crate-label", crate_dir(crate), *args], cwd=ROOT, check=True, capture_output=True)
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
            if depth > 3:
                return {}
            # Two keys whose string order is not their order as integers ("10" < "9"), or, for
            # strings, given in reverse: the direct text writes a map in its key order.
            k = self.key(a[0])
            ks = ["9", "10"] if k == "1" else [k + "b", k] if k == "ab" else [k]
            return {x: self.valid(a[1], depth + 1) for x in ks}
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
        # A newtype over an integer is a number in quotes.
        return v if isinstance(v, str) else "1" if isinstance(v, int) and not isinstance(v, bool) else "ab"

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
        if sh.get("untagged"):
            return self.content(v, depth)
        if sh.get("tag"):
            c = self.content(v, depth)
            return {sh["tag"]: v["json"], **(c if isinstance(c, dict) else {})}
        if v["kind"] == "unit":
            return v["json"]
        return {v["json"]: self.content(v, depth)}

    def repeated(self, ty, value):
        """The value with a set's items repeated (a set, or a map's set values), or None."""
        h, a = head(ty)
        if h == "set" and isinstance(value, list) and value:
            return value + value[:1]
        if h == "map" and isinstance(value, dict) and value and head(a[1])[0] == "set":
            k = next(iter(value))
            r = self.repeated(a[1], value[k])
            return None if r is None else {**value, k: r}
        if h == "option" and value is not None:
            return self.repeated(a[0], value)
        return None

    def with_repeats(self, v, content):
        """Per set field of a named variant, its content with that set's items repeated: a set the
        specification reads as distinct refuses it, any other set takes it."""
        out = []
        if v["kind"] != "named" or not isinstance(content, dict):
            return out
        for n, ty in zip(v["names"], v["types"]):
            r = self.repeated(ty, content.get(n))
            if r is not None:
                out.append({**content, n: r})
        return out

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
                out += self.with_repeats(v, full)
                # A float where the first integer field is (D2), and a key serde_json reads with a
                # position where the first integer-keyed map is.
                for n, ty in zip(names, v["types"]):
                    if head(ty)[0] in WIDTHS:
                        out.append({**full, n: 1.5})
                        break
                for n, ty in zip(names, v["types"]):
                    h, a = head(ty)
                    if h == "map" and self.key(a[0]) == "1":
                        out += [{**full, n: {"1.5": full[n]["9"]}}, {**full, n: {"01": full[n]["9"]}}]
                        break
                seq = [full[n] for n in names]
                out += [seq, seq[:-1], seq + [1]]
            elif v["kind"] == "tuple" and len(v["types"]) > 1:
                seq = self.content(v, 0)
                out += [seq[:-1], seq + [1]]
        elif sh.get("tag"):
            tag = sh["tag"]
            for i, v in enumerate(sh["variants"]):
                full = self.of_shape(sh, 0, i)
                out += [full, v["json"], [v["json"]], {**full, "zz_extra": 1}]
                c = self.content(v, 0)
                if v["kind"] == "named":
                    seq = [v["json"]] + [c[n] for n in v["names"]]
                    out += [seq, seq[:-1], seq + [1], {k: x for k, x in full.items() if k != v["names"][0]},
                            {**full, v["names"][0]: [True]}]
                elif v["kind"] == "unit":
                    out.append([v["json"], 1])
                else:
                    out.append([v["json"], c])
            out += [{tag: 5}, {tag: None}, {tag: "zz_unknown"}, [5], [None], ["zz_unknown"], {"zz": 1}]
        elif sh.get("untagged"):
            for i, v in enumerate(sh["variants"]):
                out.append(self.of_shape(sh, 0, i))
                c = self.content(v, 0)
                if v["kind"] == "named":
                    out += [[c[n] for n in v["names"]], {**c, "zz_extra": 1}, {k: x for k, x in c.items() if k != v["names"][0]}]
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
                    out += [{v["json"]: r} for r in self.with_repeats(v, c)]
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


def public(crate, tid, name):
    """Whether the type is declared `pub` in its Rust module (always so outside a crate run)."""
    if crate == "kernel":
        return True
    mods = [m for m in tid.split(".")[2:-1] if m != "lib"]
    src = ROOT / crate_dir(crate) / "src"
    f = src.joinpath(*mods).with_suffix(".rs") if mods else src / "lib.rs"
    if not f.exists():
        f = src.joinpath(*mods, "mod.rs")
    return bool(re.search(rf"\bpub (struct|enum) {name}\b", f.read_text(encoding="utf-8")))


def rust_path(tid, name):
    for crate in ("substrate", "protocol", "storage_api", "projections"):
        if tid.startswith(f"strata.{crate}."):
            mods = tid.split(".")[2:-1]
            return "::".join([f"strata_{crate}", *[m for m in mods if m != "lib"], name])
    if tid in ("strata.types.Timestamp", "strata.types.DurationMs"):
        return f"strata_model_core::prelude::{name}"
    if tid.startswith("strata.types."):
        trl = (ROOT / "crates/model-core/src/tenant_rule_language.rs").read_text()
        mod = "tenant_rule_language" if re.search(rf"pub (struct|enum) {name}\b", trl) else "types"
        return f"strata_model_core::{mod}::{name}"
    rest = tid[len("strata.kernel."):]
    return "strata_kernel::" + rest.replace(".", "::")


def refresh(S, samples, crate="kernel"):
    """Print the expected results from Rust: a crate in a scratch directory, built against the workspace."""
    d = pathlib.Path(tempfile.mkdtemp())
    (d / "src").mkdir()
    (d / "Cargo.toml").write_text(
        '[package]\nname = "check-de"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\n'
        f'serde = "1"\nserde_json = "=1.0.154"\nstrata-kernel = {{ path = "{ROOT}/crates/kernel" }}\n'
        f'strata-model-core = {{ path = "{ROOT}/crates/model-core" }}\n'
        + (f'strata-{crate.replace("_", "-")} = {{ path = "{ROOT}/{crate_dir(crate)}" }}\n' if crate != "kernel" else "")
        + '[workspace]\n'
        # The kernel depends on its Noema emission (noema/generated/rust/kernel), whose crates take
        # tens of minutes to optimise (docs/design/noema-swap-in.md); the printer only runs serde.
        + '[profile.release]\nopt-level = 0\ndebug = false\n')
    # A type that derives no Serialize is printed as `ok` alone.
    lines = ["fn r<T: serde::de::DeserializeOwned + serde::Serialize>(id: &str, j: &str) {",
             " let v: serde_json::Value = serde_json::from_str(j).unwrap();",
             " match serde_json::from_value::<T>(v) {",
             "  Ok(x) => println!(\"{}\", serde_json::json!([id, j, format!(\"ok {}\", serde_json::to_string(&serde_json::to_value(&x).unwrap()).unwrap()), serde_json::to_string(&x).unwrap()])),",
             "  Err(e) => println!(\"{}\", serde_json::json!([id, j, format!(\"err {e}\")])),", " }", "}",
             "fn d<T: serde::de::DeserializeOwned>(id: &str, j: &str) {",
             " let v: serde_json::Value = serde_json::from_str(j).unwrap();",
             " let out = match serde_json::from_value::<T>(v) { Ok(_) => \"ok \".to_string(), Err(e) => format!(\"err {e}\") };",
             " println!(\"{}\", serde_json::json!([id, j, out]));", "}",
             "fn main() {"]
    for tid, ss in samples.items():
        if tid in BUILTINS:
            p, f = BUILTINS[tid][0], "d"
        else:
            p = rust_path(tid, S[tid]["name"])
            f = "r" if S[tid]["serialize"] else "d"
        for s in ss:
            lines.append(f" {f}::<{p}>({json.dumps(tid)}, {json.dumps(s)});")
    lines.append("}")
    (d / "src/main.rs").write_text("\n".join(lines) + "\n")
    r = subprocess.run(["cargo", "run", "-q", "--release"], cwd=d, capture_output=True, text=True,
                       env={**__import__("os").environ, "CARGO_TARGET_DIR": str(ROOT / "target/check-de")})
    if r.returncode != 0:
        sys.exit(f"check_de: the Rust printer failed:\n{r.stderr[-3000:]}")
    expected_file(crate).write_text(r.stdout, encoding="utf-8")
    print(f"check_de: wrote {expected_file(crate).name} ({len(r.stdout.splitlines())} results)")


def _nl(text):
    t = "prim(arrEmpty(int), [])"
    for ch in text:
        t = f"prim(arrPush(int), [{t}, lit(int({ord(ch)}))])"
    return f"app(ref(std.unicode.encode), {t})"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--refresh", action="store_true")
    ap.add_argument("--crate", default="kernel")
    ap.add_argument("--type", action="append", help="only these types")
    ap.add_argument("--jobs", type=int, default=max(1, min(4, (__import__("os").cpu_count() or 2) - 1)),
                    help="evaluations run side by side (default: the cores less one, at most 4)")
    args = ap.parse_args(argv)
    crate = args.crate
    S = shapes(crate)
    # The kernel's shapes too, so a sample can hold a kernel type.
    gen = Samples({**(shapes() if crate != "kernel" else {}), **S})
    own = "strata.types." if crate == "kernel" else f"strata.{crate}."
    samples = {tid: gen.of(tid) for tid in sorted(S) if not S[tid]["params"] and (crate == "kernel" or tid.startswith(own))}
    # A private type cannot be named from the printing crate: it is left unchecked, and said so.
    hidden = [tid for tid in samples if not public(crate, tid, S[tid]["name"])]
    for tid in hidden:
        print(f"UNCHECKED {tid}: private to its Rust module, so the Rust printer cannot name it")
        del samples[tid]
    if crate == "kernel":
        # The integer helpers, checked directly (their decoders are expressions, not a type's).
        for bid, (_, dec, ss) in BUILTINS.items():
            samples[bid] = ss
            S[bid] = {"decoder_expr": dec, "serialize": False, "name": bid}
    if args.refresh:
        refresh(S, samples, crate)
        return 0
    want = {}
    direct = {}
    for line in expected_file(crate).read_text(encoding="utf-8").splitlines():
        tid, sample, result, *text = json.loads(line)
        want.setdefault(tid, {})[sample] = result
        if text:
            direct.setdefault(tid, {})[sample] = text[0]
    mod = f"strata.{crate}.decheck"
    lines = [f"module {mod}."]
    roots, order, checks = [], {}, {}
    for tid, ss in samples.items():
        if args.type and tid not in args.type:
            continue
        if tid not in want or any(s not in want[tid] for s in ss):
            print(f"STALE {tid}: samples changed; run with --refresh")
            continue
        sh = S[tid]
        dec = sh.get("decoder_expr") or f"ref({sh['decoder']})"
        enc = f"app(ref({J}.text), app(ref({sh['decoder'].replace('.de.', '.', 1)}), V))" if sh["serialize"] else 'lit(str(""))'
        name = re.sub(r"\W", "_", tid)
        # A root per chunk of samples: the step budget is per root, and a large type's samples
        # together can exceed it.
        parts = []
        acc = 'lit(str(""))'
        for si, s in enumerate(ss):
            if si and si % CHUNK == 0:
                parts.append(acc)
                acc = 'lit(str(""))'
            got = (f"case(app(ref({J}.from_str), {_nl(s)}), [[J] => case(app({dec}, J), "
                   f"[[V] => prim(strAppend, [lit(str(\"ok \")), {enc}]), [E] => prim(strAppend, [lit(str(\"err \")), E])]), [E] => lit(str(\"bad sample\"))])")
            exp = want[tid][s]
            if not sh["serialize"] and exp.startswith("ok "):
                exp = "ok "
            acc = f"prim(strAppend, [{acc}, ( prim(strEq, [{got}, {_nl(exp)}]) -> lit(str(\"1\")) ; lit(str(\"0\")) )])"
            # The direct text, by the type's writer.
            d = direct.get(tid, {}).get(s)
            if d is not None:
                w = sh["decoder"].replace(".de.", ".str.", 1)
                same = (f"case(app(ref({J}.from_str), {_nl(s)}), [[J] => case(app({dec}, J), "
                        f"[[V] => prim(strEq, [app(ref({w}), V), {_nl(d)}]), [E] => lit(bool(false))]), [E] => lit(bool(false))])")
                acc = f"prim(strAppend, [{acc}, ( {same} -> lit(str(\"1\")) ; lit(str(\"0\")) )])"
            checks.setdefault(tid, []).append((s, exp))
            if d is not None:
                checks[tid].append((s, "text " + d))
        parts.append(acc)
        for k, part in enumerate(parts):
            lines.append(f"def ${name}__{k} :: arrow(unit, [], str).")
            lines.append(f"${name}__{k}(U) := {part}.")
            roots.append(f"{mod}.{name}__{k}")
        order[name] = (tid, len(parts))
    files = C.dependency_files(crate) + sorted((C.HERE / crate).glob("*.nl"))
    comb = pathlib.Path(tempfile.mkdtemp()) / "check_de.nl"
    comb.write_text("\n".join(f.read_text(encoding="utf-8") for f in files) + "\n" + "\n".join(lines) + "\n", encoding="utf-8")
    nl = C.noema_lang(None)
    db = C.spec_store(nl)
    bad = 0
    got = {}
    def batch(i):
        cmd = ["eval", "--in", str(comb), "--db", str(db), "--fuel", "50000000"]
        for r in roots[i:i + 40]:
            cmd += ["--root", r]
        r = C.run(nl, cmd)
        return r.stdout + r.stderr

    # Batches run side by side (each `noema-lang eval` is one thread and about 1 GB).
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        for out in pool.map(batch, range(0, len(roots), 40)):
            got.update(re.findall(re.escape(mod) + r'\.(\w+) = Noema\.Lit\.str\s*"([01]*)"', out))
            if not re.search(r"decheck\.\w+ = ", out):
                print(out[-2000:])
    for name, (tid, n_parts) in order.items():
        pieces = [got.get(f"{name}__{k}") for k in range(n_parts)]
        g = None if any(x is None for x in pieces) else "".join(pieces)
        cs = checks[tid]
        if g == "1" * len(cs):
            continue
        bad += 1
        if g is None:
            print(f"FAIL {tid}: no value (the evaluation failed)")
        else:
            print(f"FAIL {tid}:", [cs[i] for i in range(len(cs)) if g[i] != "1"][:6])
    total = sum(len(samples[order[n][0]]) for n in order)
    texts = sum(len(checks[order[n][0]]) for n in order) - total
    print(f"check_de: {len(order) - bad}/{len(order)} types agree with serde ({total} samples, {texts} direct texts)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
