#!/usr/bin/env python3
"""WG-6896: convert the remaining Strata spec sections to typed Noema (.nl).

Sections: caseTables (24 markdown tables), exampleFixtures (170 values),
and the performance model (resources 2, workloads 9, requestClasses 2)
in strata-spec-full.json.

Output (this directory):
  strata-remaining.nl  module strata.types  -- new $Spec* types for case
                         tables and the performance model, plus one typed
                         value def per case table / resource / workload /
                         request class.
  strata-fixtures.nl   module strata.fn     -- one $fixture_<id> def per
                         example fixture, elaborated as a typed construct
                         term over the already-emitted strata.types types.
                         Refused fixtures become hole stubs naming the
                         refusal (mirrors convert.py's refused-function
                         stubs); they are NOT counted as converted.
  census.txt           per-section typed / fallback / refused counts.

Split justification: strata-types.nl / strata-fns.nl already separate types
(module strata.types) from function-example values (module strata.fn).
Fixture values are function-example arguments (1,108 references in the
small dump), so they belong with the fn module; the new spec-data types
and their own values are self-contained in strata.types. Fixtures are also
by far the largest output (170 values, many tenant-state sized).

Usage:
  python convert_remaining.py           emit .nl files + census.txt
  python convert_remaining.py census    print/write census.txt only

Imports convert.py (read-only) for parse_ty/render_ty/pascal/snake/nl_str/
TYPES/FNS/variants_of/Refuse and its term helpers (prim/app/con_term/
con_option/ref_typed/eff_ty/cmp_term_for). No repo files are edited.
"""
import collections, json, re, sys
from decimal import Decimal, InvalidOperation
from pathlib import Path

sys.path.insert(0, r"C:\Users\owner\AppData\Local\Temp\opencode")
sys.setrecursionlimit(100000)
import convert as C  # noqa: E402  (loads strata-spec-dump.json; read-only)

Refuse = C.Refuse
FULL = Path(r"C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-full.json")
NATIVE = Path(r"C:\dev\noema\out\strata-store\native")
OUTDIR = Path(r"C:\dev\noema\out\strata-store\native\work\remaining")

full = json.load(open(FULL, encoding="utf-8"))
FIXTURES = full["exampleFixtures"]
CASE_TABLES = full["caseTables"]
RESOURCES = full["resources"]
WORKLOADS = full["workloads"]
REQUEST_CLASSES = full["requestClasses"]


# ---------------------------------------------------------------- names
def norm(s):
    """Variant/enum name matching across kebab/snake/PascalCase."""
    return re.sub(r"[-_]", "", str(s)).lower()


def camel_alt(name):
    """snake_case form of a camelCase field name (third lookup key)."""
    s = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name)
    return s.lower()


def pascal(s):
    return C.pascal(s)


def snake(s):
    return C.snake(s)


def spec_full(pascal_name, tyargs=()):
    inner = []
    for a in tyargs:
        inner.append(a)
    if inner:
        return f"adt(strata.types.{pascal_name}, [{', '.join(inner)}])"
    return f"adt(strata.types.{pascal_name}, [])"


def spec_con(pascal_name, ctor, args, tyargs=()):
    tyargs_s = ", ".join(tyargs)
    return f"con(strata.types.{pascal_name}, [{tyargs_s}], '{ctor}', [{', '.join(args)}])"


def str_lit(s):
    return f"lit(str({C.nl_str(s)}))"


def _f64_bits(x):
    # Noema f64 literals carry the IEEE-754 bit pattern as an integer
    # (probe-verified against noema-lang check; cf. ui-demo lit(f64(4624633867356078080)) = 15.0).
    import struct
    return struct.unpack(">Q", struct.pack(">d", float(x)))[0]


def f64_lit_from_text(text):
    return f"lit(f64({_f64_bits(Decimal(text))}))"


def f64_lit(x):
    return f"lit(f64({_f64_bits(x)}))"


def array_term(elem_ty, terms):
    er = C.render_ty(elem_ty)
    term = C.prim(f"arrEmpty({er})", [])
    for t in terms:
        term = C.prim(f"arrPush({er})", [term, t])
    return term


def set_term(elem_ty, terms, path):
    try:
        cmp_ = C.cmp_term_for(elem_ty)
    except Refuse:
        raise Refuse(f"set-elem-not-cmp {elem_ty} at {path}")
    arr = array_term(elem_ty, terms)
    return C.app(C.ref_typed("std.set.of_array", [C.render_ty(elem_ty)]), cmp_, arr)


def map_term(kty, vty, pairs, path):
    try:
        cmp_ = C.cmp_term_for(kty)
    except Refuse:
        raise Refuse(f"map-key-not-cmp {kty} at {path}")
    term = C.ref_typed("std.map.empty", [C.render_ty(kty), C.render_ty(vty)])
    for k, v in pairs:
        term = C.app(C.app(C.app(C.ref_typed("std.map.insert",
                                             [C.render_ty(kty), C.render_ty(vty)]),
                                  cmp_), term), k, v)
    return term


def option_term(elem_ty, inner_term):
    if inner_term is None:
        return C.con_option(elem_ty, None)
    return C.con_option(elem_ty, inner_term)


# ---------------------------------------------------------------- fixture elaborator
class ValueElab:
    def __init__(self):
        self.stats = collections.Counter()
        self.generic_nodes = 0  # plain value/plain-json/json generic nodes
        self.generic_examples = []  # (kind, path, python-type, sample)

    # -- entry
    def elab(self, v, ty, path="$"):
        k = ty[0]
        if k == "unit":
            if v is None:
                return "lit(unit())"
            raise Refuse(f"unit-value-not-null at {path}")
        if k == "b":
            return self.elab_builtin(v, ty[1], path)
        if k in ("shared", "boxed"):
            return self.elab(v, ty[1], path)
        if k == "option":
            if v is None:
                self.stats["option-null"] += 1
                return option_term(ty[1], None)
            return option_term(ty[1], self.elab(v, ty[1], path))
        if k == "list":
            if not isinstance(v, list):
                raise Refuse(f"list-value-not-array ({type(v).__name__}) at {path}")
            return array_term(ty[1], [self.elab(x, ty[1], f"{path}[{i}]")
                                      for i, x in enumerate(v)])
        if k == "set":
            if not isinstance(v, list):
                raise Refuse(f"set-value-not-array ({type(v).__name__}) at {path}")
            return set_term(ty[1], [self.elab(x, ty[1], f"{path}[{i}]")
                                    for i, x in enumerate(v)], path)
        if k == "map":
            if not isinstance(v, dict):
                raise Refuse(f"map-value-not-object ({type(v).__name__}) at {path}")
            pairs = []
            for ks, x in v.items():
                kt = self.elab_key(ks, ty[1], path)
                vt = self.elab(x, ty[2], f"{path}.{ks}")
                pairs.append((kt, vt))
            return map_term(ty[1], ty[2], pairs, path)
        if k == "result":
            return self.elab_result(v, ty, path)
        if k == "named":
            return self.elab_named(v, ty[1], path)
        raise Refuse(f"value-type-{k} at {path}")

    def elab_result(self, v, ty, path):
        if isinstance(v, dict) and len(v) == 1:
            key = next(iter(v))
            if norm(key) == "ok":
                return f"con(strata.types.Result, [{C.render_ty(ty[1])}, {C.render_ty(ty[2])}], 'Ok', [{self.elab(v[key], ty[1], path)}])"
            if norm(key) == "err":
                return f"con(strata.types.Result, [{C.render_ty(ty[1])}, {C.render_ty(ty[2])}], 'Err', [{self.elab(v[key], ty[2], path)}])"
        raise Refuse(f"result-value-shape at {path}")

    def elab_key(self, ks, kty, path):
        # JSON object keys are strings; int-repr key types arrive as digit strings.
        if kty[0] == "named":
            r = C.repr_of_named(kty[1])
            if r is not None and r[0] == "b" and r[1] in list(C.INT_WIDTHS) + ["int"]:
                if re.fullmatch(r"-?\d+", ks):
                    return self.elab(int(ks), kty, path)
        if kty == ("b", "bool"):
            if ks in ("true", "false"):
                return self.elab(ks == "true", kty, path)
        return self.elab(ks, kty, path)

    # -- builtins
    def elab_builtin(self, v, b, path):
        if b == "string":
            if isinstance(v, str):
                return str_lit(v)
            raise Refuse(f"str-value-not-string at {path}")
        if b == "bool":
            if isinstance(v, bool):
                return f"lit(bool({'true' if v else 'false'}))"
            raise Refuse(f"bool-value-not-bool at {path}")
        if b in C.INT_WIDTHS or b == "int":
            if isinstance(v, bool):
                raise Refuse(f"int-value-bool at {path}")
            if isinstance(v, float) and float(v).is_integer():
                self.stats["float-for-int"] += 1
                v = int(v)
            if isinstance(v, int):
                if b != "int":
                    lo, hi = C.RANGES[b]
                    if not (lo <= v <= hi):
                        raise Refuse(f"int-out-of-range-{b}({v}) at {path}")
                return f"lit({b}({v}))"
            raise Refuse(f"int-value-not-number ({type(v).__name__}) at {path}")
        if b in ("f64", "f32"):
            if isinstance(v, bool) or not isinstance(v, (int, float)):
                raise Refuse(f"float-value-not-number at {path}")
            return f"lit({b}({self._float_text(v)}))"
        if b == "timestamp":
            if isinstance(v, int) and not isinstance(v, bool):
                return C.con_term("timestamp", "Timestamp", [f"lit(i64({v}))"])
            raise Refuse(f"timestamp-value-not-int ({v!r:.60}) at {path}")
        if b == "duration":
            if isinstance(v, int) and not isinstance(v, bool):
                if v < 0:
                    raise Refuse(f"duration-negative at {path}")
                return C.con_term("duration", "DurationMs", [f"lit(u64({v}))"])
            raise Refuse(f"duration-value-not-int ({v!r:.60}) at {path}")
        if b == "uuid":
            if isinstance(v, str):
                return C.con_term("uuid", "Uuid", [str_lit(v)])
            raise Refuse(f"uuid-value-not-string at {path}")
        if b == "json":
            self.generic_nodes += 1
            self.stats["generic-json"] += 1
            self.generic_examples.append(("json", path, type(v).__name__, repr(v)[:60]))
            return self.elab_json(v, path)
        if b == "char":
            raise Refuse(f"char-value-unhandled ({v!r:.40}) at {path}")
        if b == "bytes":
            raise Refuse(f"bytes-value-unhandled ({type(v).__name__}) at {path}")
        raise Refuse(f"builtin-{b} at {path}")

    def _float_text(self, v):
        return str(_f64_bits(v))

    def elab_json(self, v, path):
        """Typed generic Json ADT for a plain-JSON value (type `json`)."""
        if v is None:
            return C.con_term("json", "JNull", [])
        if isinstance(v, bool):
            return C.con_term("json", "JBool", [f"lit(bool({'true' if v else 'false'}))"])
        if isinstance(v, (int, float)):
            return C.con_term("json", "JNum", [str_lit(self._json_num_text(v))])
        if isinstance(v, str):
            return C.con_term("json", "JStr", [str_lit(v)])
        if isinstance(v, list):
            arr = array_term(("b", "json"), [self.elab_json(x, path) for x in v])
            return C.con_term("json", "JList", [arr])
        if isinstance(v, dict):
            m = map_term(("b", "string"), ("b", "json"),
                         [(str_lit(k), self.elab_json(x, path)) for k, x in v.items()], path)
            return C.con_term("json", "JObject", [m])
        raise Refuse(f"json-value-shape at {path}")

    def _json_num_text(self, v):
        if isinstance(v, int):
            return str(v)
        return repr(float(v))

    # -- named types
    def elab_named(self, v, tid, path):
        if tid in ("timestamp", "duration", "uuid", "json"):
            return self.elab_builtin(v, tid, path)
        t = C.TYPES.get(tid)
        if t is None:
            raise Refuse(f"unknown-type-{tid} at {path}")
        kind = t.get("kind")
        self.stats[f"named-{kind}"] += 1
        if kind in ("id", "scalar"):
            vs = C.variants_of(tid)
            if len(vs) != 1 or len(vs[0][2]) != 1:
                raise Refuse(f"wrapper-arity-{tid} at {path}")
            _orig, ctor, fields = vs[0]
            _sn, _o, fty, opt = fields[0]
            ety = C.eff_ty(fty, opt)
            inner = self.elab(v, ety, path) if ety[0] != "option" else self._elab_maybe_option(v, ety, path)
            return C.con_term(tid, ctor, [inner])
        if kind == "enum":
            if not isinstance(v, str):
                raise Refuse(f"enum-{tid}-value-not-string at {path}")
            for orig, pasc, _f in C.variants_of(tid):
                if norm(v) == norm(orig) or norm(v) == norm(pasc):
                    return C.con_term(tid, pasc, [])
            raise Refuse(f"enum-{tid}-unknown-value-{v!r} at {path}")
        if kind == "struct":
            if not isinstance(v, dict):
                raise Refuse(f"struct-{tid}-value-not-object at {path}")
            _orig, ctor, fields = C.variants_of(tid)[0]
            return self.build_ctor(tid, ctor, fields, v, path)
        if kind == "union":
            return self.elab_union(v, tid, path)
        raise Refuse(f"type-kind-{kind}-{tid} at {path}")

    def _elab_maybe_option(self, v, ety, path):
        if v is None:
            return option_term(ety[1], None)
        return option_term(ety[1], self.elab(v, ety[1], path))

    def field_key(self, obj, orig, sn):
        if orig in obj:
            return orig
        if sn in obj:
            return sn
        ca = camel_alt(orig)
        if ca in obj:
            return ca
        return None

    def build_ctor(self, tid, ctor, fields, obj, path):
        args = []
        consumed = set()
        for sn, orig, fty, opt in fields:
            ety = C.eff_ty(fty, opt)
            key = self.field_key(obj, orig, sn)
            label = f"{tid}.{orig}" if tid else ctor
            if key is not None:
                consumed.add(key)
                raw = obj[key]
                if ety[0] == "option":
                    if raw is None:
                        self.stats[f"option-null-field"] += 1
                        args.append(option_term(ety[1], None))
                    else:
                        args.append(option_term(ety[1], self.elab(raw, ety[1], f"{path}.{key}")))
                else:
                    args.append(self.elab(raw, ety, f"{path}.{key}"))
            elif ety[0] == "option":
                self.stats["missing-option-field"] += 1
                args.append(option_term(ety[1], None))
            else:
                raise Refuse(f"missing-field-{label} at {path}")
        extras = sorted(set(obj.keys()) - consumed)
        if extras:
            raise Refuse(f"extra-fields-{tid or ctor}({ctor}):{extras} at {path}")
        return C.con_term(tid, ctor, args)

    # -- unions
    def match_variant(self, variants, name):
        for item in variants:
            if norm(name) == norm(item[0]) or norm(name) == norm(item[1]):
                return item
        return None

    def elab_union(self, v, tid, path):
        self.stats[f"union-{tid}"] += 1
        variants = C.variants_of(tid)
        # No plain-scalar invention for value/plain-json/json-number: the
        # fixture encodings are serde variant encodings (external tag, or a
        # bare string for a unit variant such as Value.Null = "null"), all
        # handled by the generic paths below. A plain scalar where a variant
        # is expected is a named refusal, not a guess.
        if isinstance(v, str):
            m = self.match_variant(variants, v)
            if m is None:
                raise Refuse(f"union-{tid}-unknown-variant-{v!r} at {path}")
            if m[2]:
                raise Refuse(f"union-{tid}-variant-{m[0]}-needs-fields at {path}")
            self.stats[f"union-enc-string:{tid}"] += 1
            return C.con_term(tid, m[1], [])
        if isinstance(v, dict):
            t = C.TYPES[tid]
            enc = t.get("encoding") or {}
            if enc.get("tag") == "internal":
                tagf = enc.get("tagField")
                if tagf in v and isinstance(v[tagf], str):
                    m = self.match_variant(variants, v[tagf])
                    if m is None:
                        raise Refuse(f"union-{tid}-unknown-tag-{v[tagf]!r} at {path}")
                    rest = {k: x for k, x in v.items() if k != tagf}
                    self.stats[f"union-enc-internal:{tid}"] += 1
                    return self.build_ctor(tid, m[1], m[2], rest, path)
            if len(v) == 1:
                key = next(iter(v))
                m = self.match_variant(variants, key)
                if m is not None:
                    self.stats[f"union-enc-external:{tid}"] += 1
                    return self.build_variant_payload(tid, m, v[key], path)
            # No flattened/untagged guessing: an object that is neither the
            # declared internal tag form nor a single-key external form is a
            # named refusal (this never occurs in the 170 fixtures).
            raise Refuse(f"union-{tid}-no-variant-match keys={sorted(v.keys())} at {path}")
        raise Refuse(f"union-{tid}-value-shape-{type(v).__name__} at {path}")

    def build_variant_payload(self, tid, variant, payload, path):
        orig, pasc, fields = variant
        if not fields:
            if payload is None or payload == {} or payload == []:
                self.stats[f"union-unit-payload:{tid}"] += 1
                return C.con_term(tid, pasc, [])
            raise Refuse(f"union-{tid}-unit-variant-{orig}-payload at {path}")
        if len(fields) == 1:
            sn, forig, fty, opt = fields[0]
            ety = C.eff_ty(fty, opt)
            struct_form = isinstance(payload, dict) and (
                payload == {} or set(payload.keys()) <= {forig, sn, camel_alt(forig)})
            if struct_form:
                return self.build_ctor(tid, pasc, fields, payload, path)
            inner = self._elab_maybe_option(payload, ety, path) if ety[0] == "option" \
                else self.elab(payload, ety, path)
            return C.con_term(tid, pasc, [inner])
        if not isinstance(payload, dict):
            raise Refuse(f"union-{tid}-variant-{orig}-payload-not-object at {path}")
        return self.build_ctor(tid, pasc, fields, payload, path)

    # (plain-scalar mappings for value/plain-json/json-number were removed:
    # unexercised by the fixtures and not a declared encoding.)


def elaborate_fixture(fx):
    """Returns (term, stats, generic_nodes, generic_examples) or raises Refuse."""
    el = ValueElab()
    ty = C.parse_ty(fx.get("type"))
    term = el.elab(fx["value"], ty, "$")
    return term, el.stats, el.generic_nodes, el.generic_examples


# ---------------------------------------------------------------- fixture usage census
def fixture_usage():
    """Cross-reference {"fixture": id} nodes in function examples with the
    param/return type expected at that path. Returns census dict."""
    fx_by_id = {f["id"]: f for f in FIXTURES}
    refs_total = 0
    referenced = set()
    per_fixture = collections.Counter()
    agree = 0
    disagree = []
    unknown_expected = 0

    def expected_at(ety, node):
        # descend example node shape against expected type where possible
        if isinstance(node, dict) and "fixture" in node and set(node.keys()) <= {"fixture", "type"}:
            return ety
        return None

    def walk(node, ety, fnid, path):
        nonlocal refs_total, agree, unknown_expected
        if isinstance(node, dict) and "fixture" in node and set(node.keys()) <= {"fixture", "type"}:
            fid = node["fixture"]
            refs_total += 1
            per_fixture[fid] += 1
            referenced.add(fid)
            fx = fx_by_id.get(fid)
            if fx is None:
                disagree.append((fid, fnid, path, "unknown-fixture", None))
                return
            stated = C.parse_ty(fx.get("type"))
            if ety is None:
                unknown_expected += 1
            elif stated == ety:
                agree += 1
            else:
                disagree.append((fid, fnid, path, f"stated={fx.get('type')}", f"expected={ety}"))
            return
        if ety is None:
            if isinstance(node, dict):
                for k, x in node.items():
                    walk(x, None, fnid, path + "/" + str(k))
            elif isinstance(node, list):
                for i, x in enumerate(node):
                    walk(x, None, fnid, f"{path}[{i}]")
            return
        k = ety[0]
        if k in ("shared", "boxed"):
            walk(node, ety[1], fnid, path); return
        if k == "option":
            walk(node, ety[1], fnid, path); return
        if k in ("list", "set"):
            if isinstance(node, list):
                for i, x in enumerate(node):
                    walk(x, ety[1], fnid, f"{path}[{i}]")
            return
        if k == "map":
            if isinstance(node, dict):
                for kk, x in node.items():
                    walk(x, ety[2], fnid, path + "/" + str(kk))
            return
        if k == "named":
            t = C.TYPES.get(ety[1])
            if t and t.get("kind") == "struct" and isinstance(node, dict):
                vs = C.variants_of(ety[1])
                if vs:
                    fmap = {}
                    for sn, orig, fty, opt in vs[0][2]:
                        fmap[orig] = C.eff_ty(fty, opt)
                        fmap[sn] = C.eff_ty(fty, opt)
                    for kk, x in node.items():
                        walk(x, fmap.get(kk), fnid, path + "/" + str(kk))
                    return
            # union/other shapes: descend untyped
            if isinstance(node, dict):
                for kk, x in node.items():
                    walk(x, None, fnid, path + "/" + str(kk))
            elif isinstance(node, list):
                for i, x in enumerate(node):
                    walk(x, None, fnid, f"{path}[{i}]")
            return
        # builtin leaf: nothing nested
        return

    for fn in C.FNS.values():
        params = {p["name"]: C.parse_ty(p["type"]) for p in fn.get("params") or []}
        rty = C.parse_ty(fn.get("returns"))
        for ex in fn.get("examples") or []:
            if isinstance(ex, dict):
                args = ex.get("args") or {}
                if isinstance(args, dict):
                    for pname, node in args.items():
                        walk(node, params.get(pname), fn["id"], "/args/" + str(pname))
                if "result" in ex:
                    walk(ex["result"], rty, fn["id"], "/result")
    return {
        "refs_total": refs_total,
        "distinct_referenced": len(referenced & set(fx_by_id)),
        "unknown_fixture_refs": sorted(referenced - set(fx_by_id)),
        "unreferenced": sorted(set(fx_by_id) - referenced),
        "agree": agree,
        "unknown_expected": unknown_expected,
        "disagree": disagree,
        "per_fixture": per_fixture,
    }


# ---------------------------------------------------------------- case tables
def split_row(line):
    s = line.strip()
    if s.startswith("|"):
        s = s[1:]
    if s.endswith("|") and not s.endswith("\\|"):
        s = s[:-1]
    cells, cur, i = [], "", 0
    while i < len(s):
        c = s[i]
        if c == "\\" and i + 1 < len(s) and s[i + 1] == "|":
            cur += "|"; i += 2; continue
        if c == "|":
            cells.append(cur.strip()); cur = ""; i += 1; continue
        cur += c; i += 1
    cells.append(cur.strip())
    return cells


def field_name_for_column(col, idx):
    base = re.sub(r"[^a-zA-Z0-9]+", "_", col).strip("_").lower()
    if not base:
        base = f"col{idx}"
    if base == "case":
        base = "case_id"
    if base[0].isdigit():
        base = "col_" + base
    return base


INT_RE = re.compile(r"-?\d+$")
DEC_RE = re.compile(r"-?\d+\.\d+$")
NUMLIST_RE = re.compile(r"-?\d+(?:\.\d+)?(?:\s*,\s*-?\d+(?:\.\d+)?)*$")


class ColumnPlan:
    def __init__(self, header, kind, elem_ty):
        self.header = header
        self.field = None
        self.kind = kind          # str | u64 | i64 | f64 | f64-list | option-str | option-f64 | option-f64list
        self.elem_ty = elem_ty    # tuple type for Some/array rendering

    def nl_type(self):
        if self.kind == "str":
            return "str"
        if self.kind == "u64":
            return "u64"
        if self.kind == "i64":
            return "i64"
        if self.kind == "f64":
            return "f64"
        if self.kind == "f64-list":
            return "array(f64)"
        if self.kind == "option-str":
            return "option(str)"
        if self.kind == "option-f64":
            return "option(f64)"
        if self.kind == "option-f64list":
            return "option(array(f64))"
        raise AssertionError(self.kind)

    def term(self, cell, table_id):
        k = self.kind
        if k == "str":
            return str_lit(cell)
        if k == "u64":
            return f"lit(u64({int(cell)}))"
        if k == "i64":
            return f"lit(i64({int(cell)}))"
        if k == "f64":
            return f64_lit_from_text(cell if "." in cell else cell + ".0")
        if k == "f64-list":
            parts = [p.strip() for p in cell.split(",")]
            return array_term(("b", "f64"),
                              [f64_lit_from_text(p if "." in p else p + ".0") for p in parts])
        if k == "option-str":
            if cell == "" or cell == "-":
                return C.con_option(("b", "string"), None)
            return C.con_option(("b", "string"), str_lit(cell))
        if k == "option-f64":
            if cell == "":
                return C.con_option(("b", "f64"), None)
            return C.con_option(("b", "f64"), f64_lit_from_text(cell if "." in cell else cell + ".0"))
        if k == "option-f64list":
            if cell == "":
                return C.con_option(("list", ("b", "f64")), None)
            parts = [p.strip() for p in cell.split(",")]
            arr = array_term(("b", "f64"),
                             [f64_lit_from_text(p if "." in p else p + ".0") for p in parts])
            return C.con_option(("list", ("b", "f64")), arr)
        raise AssertionError(k)


def plan_columns(headers, rows, table_id):
    plans = []
    notes = []
    for ci, h in enumerate(headers):
        vals = [r[ci] for r in rows]
        nonsettled = [v for v in vals if v not in ("", "-")]
        empties = vals.count("")
        dashes = vals.count("-")
        def allmatch(rx, pool):
            return bool(pool) and all(rx.fullmatch(v) for v in pool)
        if not vals:
            plan = ColumnPlan(h, "option-str", ("b", "string"))
        elif allmatch(INT_RE, vals) and all(int(v) >= 0 for v in vals):
            plan = ColumnPlan(h, "u64", ("b", "u64"))
        elif allmatch(INT_RE, vals):
            plan = ColumnPlan(h, "i64", ("b", "i64"))
        elif allmatch(DEC_RE, vals):
            plan = ColumnPlan(h, "f64", ("b", "f64"))
        elif allmatch(NUMLIST_RE, vals) and any("," in v for v in vals):
            plan = ColumnPlan(h, "f64-list", ("list", ("b", "f64")))
        elif (empties or dashes) and allmatch(INT_RE, nonsettled) and nonsettled and \
                all(int(v) >= 0 for v in nonsettled):
            # numeric with empty cells -> option(u64) is not in kinds; use option-f64-free path below
            plan = ColumnPlan(h, "option-str", ("b", "string"))
            notes.append(f"{table_id}.{h}: numeric-with-empty kept option(str) (unseen shape)")
        elif empties and allmatch(re.compile(r"-?\d+(?:\.\d+)?$"), nonsettled) and nonsettled:
            plan = ColumnPlan(h, "option-f64", ("b", "f64"))
        elif empties and allmatch(NUMLIST_RE, nonsettled) and nonsettled:
            plan = ColumnPlan(h, "option-f64list", ("list", ("b", "f64")))
        elif not nonsettled:
            plan = ColumnPlan(h, "option-str", ("b", "string"))
        elif empties:
            plan = ColumnPlan(h, "option-str", ("b", "string"))
        elif dashes and table_id == "cases-budget-measurement" and h == "Telemetry":
            plan = ColumnPlan(h, "option-str", ("b", "string"))
            notes.append(f"{table_id}.{h}: '-' cells -> None (intro: '-' = no telemetry SLO)")
        else:
            plan = ColumnPlan(h, "str", ("b", "string"))
        plan.field = field_name_for_column(h, ci)
        plans.append(plan)
    # field-name collisions
    seen = {}
    for p in plans:
        if p.field in seen:
            raise Refuse(f"case-table {table_id}: duplicate field {p.field}")
        seen[p.field] = p.header
    return plans, notes


def parse_case_table(ct):
    lines = ct["body"].splitlines()
    blocks, cur = [], []
    for ln in lines:
        if ln.strip().startswith("|"):
            cur.append(ln)
        elif cur:
            blocks.append(cur); cur = []
    if cur:
        blocks.append(cur)
    if len(blocks) != 1:
        raise Refuse(f"case-table {ct['id']}: {len(blocks)} tables in body")
    block = blocks[0]
    if len(block) < 2:
        raise Refuse(f"case-table {ct['id']}: table too short")
    header = split_row(block[0])
    sep = split_row(block[1])
    if not all(re.fullmatch(r":?-{3,}:?", c) for c in sep):
        raise Refuse(f"case-table {ct['id']}: bad separator row {sep}")
    rows = []
    for li, ln in enumerate(block[2:], start=3):
        r = split_row(ln)
        if len(r) != len(header):
            raise Refuse(f"case-table {ct['id']}: row {li} has {len(r)} cells, header {len(header)}")
        rows.append(r)
    tidx = [i for i, l in enumerate(lines) if l.strip().startswith("|")]
    before = [l.strip() for l in lines[:tidx[0]] if l.strip() and not l.strip().startswith("#")]
    after = [l.strip() for l in lines[tidx[-1] + 1:] if l.strip()]
    discrepancies = []
    if header != ct.get("columns"):
        discrepancies.append(f"columns field {ct.get('columns')} != body header {header} (body header used)")
    if ct.get("rowCount") != len(rows):
        discrepancies.append(f"rowCount {ct.get('rowCount')} != parsed rows {len(rows)} (body rows used)")
    plans, notes = plan_columns(header, rows, ct["id"])
    return {
        "id": ct["id"], "title": ct.get("title", ""), "document": ct.get("document", ""),
        "path": ct.get("path", ""), "header": header, "rows": rows, "plans": plans,
        "intro": before, "outro": after, "discrepancies": discrepancies, "notes": notes,
    }


def case_row_type_name(table_id):
    slug = table_id[len("cases-"):] if table_id.startswith("cases-") else table_id
    return "SpecCaseTable" + pascal(slug) + "Row"


# ---------------------------------------------------------------- performance model
DURATION_RE = re.compile(r"^(\d+(?:\.\d+)?)\s*(us|µs|μs|ms|s|m|h)$")
DUR_US = {"us": 1, "µs": 1, "μs": 1, "ms": 1000, "s": 1000000, "m": 60000000, "h": 3600000000}


def parse_duration_us(text, where):
    m = DURATION_RE.fullmatch(str(text).strip())
    if not m:
        raise Refuse(f"perf duration unparseable {text!r} at {where}")
    us = Decimal(m.group(1)) * DUR_US[m.group(2)]
    if us != us.to_integral_value():
        raise Refuse(f"perf duration non-integral-us {text!r} at {where}")
    return int(us)


class Perf:
    def __init__(self):
        self.vocab = {}   # slot -> [values in first-appearance order]

    def enum_ctor(self, slot, value, where):
        vals = self.vocab.setdefault(slot, [])
        if value not in vals:
            vals.append(value)
        ctor = pascal(value)
        seen = {pascal(v): v for v in vals}
        if seen[ctor] != value:
            raise Refuse(f"perf enum collision {slot}:{ctor} at {where}")
        return ctor

    def duration_term(self, text, where):
        return spec_con("SpecPerfDuration", "SpecPerfDuration",
                        [f"lit(u64({parse_duration_us(text, where)}))"])

    def source_term(self, src, where):
        ctor = self.enum_ctor("source-kind", src["kind"], where)
        return spec_con("SpecPerfSource", "SpecPerfSource",
                        [spec_con("SpecPerfSourceKind", ctor, []), str_lit(src["ref"])])

    def id_term(self, type_name, value):
        return spec_con(type_name, type_name, [str_lit(value)])

    def resource_term(self, r):
        kind = self.enum_ctor("resource-kind", r["kind"], r["id"])
        disc = self.enum_ctor("discipline", r["discipline"], r["id"])
        return spec_con("SpecPerfResource", "SpecPerfResource", [
            self.id_term("SpecPerfResourceId", r["id"]),
            spec_con("SpecPerfResourceKind", kind, []),
            f"lit(u64({int(r['capacity'])}))",
            spec_con("SpecPerfDiscipline", disc, []),
            self.source_term(r["source"], r["id"]),
        ])

    def workload_term(self, w):
        kind = self.enum_ctor("workload-kind", w["kind"], w["id"])
        at = w["start"]["at"]
        if isinstance(at, str):
            at_term = spec_con("SpecPerfStartAt", "Instant", [self.duration_term(at, w["id"])])
        elif isinstance(at, dict) and set(at.keys()) == {"uniform"}:
            u = at["uniform"]
            at_term = spec_con("SpecPerfStartAt", "Uniform", [
                self.duration_term(u["lo"], w["id"]), self.duration_term(u["hi"], w["id"])])
        else:
            raise Refuse(f"perf workload {w['id']}: start.at shape {at!r}")
        start = spec_con("SpecPerfStart", "SpecPerfStart", [str_lit(w["start"]["event"]), at_term])
        return spec_con("SpecPerfWorkload", "SpecPerfWorkload", [
            self.id_term("SpecPerfWorkloadId", w["id"]),
            spec_con("SpecPerfWorkloadKind", kind, []),
            str_lit(w["event"]),
            f"lit(u64({int(w['count'])}))",
            str_lit(w["behavior"]),
            start,
            self.source_term(w["source"], w["id"]),
        ])

    def request_class_term(self, rc):
        ends = []
        for e in rc["ends"]:
            ctor = self.enum_ctor("outcome", e["outcome"], rc["id"])
            ends.append(spec_con("SpecPerfRequestEnd", "SpecPerfRequestEnd",
                                 [str_lit(e["event"]), spec_con("SpecPerfOutcome", ctor, [])]))
        return spec_con("SpecPerfRequestClass", "SpecPerfRequestClass", [
            self.id_term("SpecPerfRequestClassId", rc["id"]),
            str_lit(rc["start"]["event"]),
            str_lit(rc["key"]),
            array_term(("named", "spec-perf-request-end"), ends) if False else
            _array_term_spec("SpecPerfRequestEnd", ends),
        ])


def _array_term_spec(pascal_name, terms):
    er = f"adt(strata.types.{pascal_name}, [])"
    term = C.prim(f"arrEmpty({er})", [])
    for t in terms:
        term = C.prim(f"arrPush({er})", [term, t])
    return term


def _array_term_str(terms):
    term = C.prim("arrEmpty(str)", [])
    for t in terms:
        term = C.prim("arrPush(str)", [term, t])
    return term


# ---------------------------------------------------------------- name collisions
def taken_names():
    taken = set()
    for p in NATIVE.glob("*.nl"):
        try:
            txt = p.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for m in re.finditer(r"(?:type|def|note|derive)\s+\$([A-Za-z0-9_]+)", txt):
            taken.add(m.group(1))
        for m in re.finditer(r"\$([A-Za-z0-9_]+)\s*(?:\(|::|:=)", txt):
            taken.add(m.group(1))
    return taken


# ---------------------------------------------------------------- emit
def emit_remaining(case_tables, perf_values, perf_vocab):
    lines = ["module strata.types.", ""]
    # generic case-table container + id
    lines.append("type $SpecCaseTableId :: SpecCaseTableId(v: str).")
    lines.append("type $SpecCaseTable(R) :: SpecCaseTable(id: adt(strata.types.SpecCaseTableId, []), title: str, document: str, path: str, columns: array(str), intro: array(str), outro: array(str), rows: array(R)).")
    lines.append("derive $SpecCaseTableId :: [eq, cmp].")
    lines.append("derive $SpecCaseTable :: [eq, cmp].")
    for ct in case_tables:
        rt = case_row_type_name(ct["id"])
        fields = ", ".join(f"{p.field}: {p.nl_type()}" for p in ct["plans"])
        lines.append(f"type ${rt} :: {rt}({fields}).")
        lines.append(f"derive ${rt} :: [eq, cmp].")
    # performance types (enum variants from observed vocab, first-appearance order)
    def enum_decl(slot, type_name):
        vals = perf_vocab.get(slot, [])
        ctors = " | ".join(f"{pascal(v)}()" for v in vals)
        return f"type ${type_name} :: {ctors}."
    lines.append("type $SpecPerfDuration :: SpecPerfDuration(us: u64).")
    lines.append(enum_decl("source-kind", "SpecPerfSourceKind"))
    lines.append("type $SpecPerfSource :: SpecPerfSource(kind: adt(strata.types.SpecPerfSourceKind, []), ref: str).")
    lines.append(enum_decl("resource-kind", "SpecPerfResourceKind"))
    lines.append(enum_decl("discipline", "SpecPerfDiscipline"))
    lines.append("type $SpecPerfResourceId :: SpecPerfResourceId(v: str).")
    lines.append("type $SpecPerfResource :: SpecPerfResource(id: adt(strata.types.SpecPerfResourceId, []), kind: adt(strata.types.SpecPerfResourceKind, []), capacity: u64, discipline: adt(strata.types.SpecPerfDiscipline, []), source: adt(strata.types.SpecPerfSource, [])).")
    lines.append(enum_decl("workload-kind", "SpecPerfWorkloadKind"))
    lines.append("type $SpecPerfStartAt :: Instant(at: adt(strata.types.SpecPerfDuration, [])) | Uniform(lo: adt(strata.types.SpecPerfDuration, []), hi: adt(strata.types.SpecPerfDuration, [])).")
    lines.append("type $SpecPerfStart :: SpecPerfStart(event: str, at: adt(strata.types.SpecPerfStartAt, [])).")
    lines.append("type $SpecPerfWorkloadId :: SpecPerfWorkloadId(v: str).")
    lines.append("type $SpecPerfWorkload :: SpecPerfWorkload(id: adt(strata.types.SpecPerfWorkloadId, []), kind: adt(strata.types.SpecPerfWorkloadKind, []), event: str, count: u64, behavior: str, start: adt(strata.types.SpecPerfStart, []), source: adt(strata.types.SpecPerfSource, [])).")
    lines.append(enum_decl("outcome", "SpecPerfOutcome"))
    lines.append("type $SpecPerfRequestEnd :: SpecPerfRequestEnd(event: str, outcome: adt(strata.types.SpecPerfOutcome, [])).")
    lines.append("type $SpecPerfRequestClassId :: SpecPerfRequestClassId(v: str).")
    lines.append("type $SpecPerfRequestClass :: SpecPerfRequestClass(id: adt(strata.types.SpecPerfRequestClassId, []), start_event: str, key: str, ends: array(adt(strata.types.SpecPerfRequestEnd, []))).")
    for tn in ["SpecPerfDuration", "SpecPerfSourceKind", "SpecPerfSource", "SpecPerfResourceKind",
               "SpecPerfDiscipline", "SpecPerfResourceId", "SpecPerfResource", "SpecPerfWorkloadKind",
               "SpecPerfStartAt", "SpecPerfStart", "SpecPerfWorkloadId", "SpecPerfWorkload",
               "SpecPerfOutcome", "SpecPerfRequestEnd", "SpecPerfRequestClassId", "SpecPerfRequestClass"]:
        lines.append(f"derive ${tn} :: [eq, cmp].")
    lines.append("")
    # case-table values
    for ct in case_tables:
        rt = case_row_type_name(ct["id"])
        row_terms = []
        for row in ct["rows"]:
            args = [p.term(cell, ct["id"]) for p, cell in zip(ct["plans"], row)]
            row_terms.append(spec_con(rt, rt, args))
        container = spec_con("SpecCaseTable", "SpecCaseTable", [
            spec_con("SpecCaseTableId", "SpecCaseTableId", [str_lit(ct["id"])]),
            str_lit(ct["title"]), str_lit(ct["document"]), str_lit(ct["path"]),
            _array_term_str([str_lit(c) for c in ct["header"]]),
            _array_term_str([str_lit(s) for s in ct["intro"]]),
            _array_term_str([str_lit(s) for s in ct["outro"]]),
            _array_term_spec(rt, row_terms),
        ], tyargs=[f"adt(strata.types.{rt}, [])"])
        dn = "case_table_" + snake(ct["id"])
        lines.append(f"def ${dn} :: adt(strata.types.SpecCaseTable, [adt(strata.types.{rt}, [])]).")
        lines.append(f"${dn} := {container}.")
        lines.append(f"note ${dn} :: doc({C.nl_str('Strata case table ' + ct['id'] + ': ' + ct['title'])}).")
        lines.append("")
    # performance values
    for dn, tyname, term in perf_values:
        lines.append(f"def ${dn} :: adt(strata.types.{tyname}, []).")
        lines.append(f"${dn} := {term}.")
        lines.append("")
    return "\n".join(lines) + "\n"


def emit_fixtures(results):
    lines = ["module strata.fn.", ""]
    for fx, status, term_or_reason, _stats, _gen, _ex in results:
        dn = "fixture_" + snake(fx["id"])
        ty_s = C.render_ty(C.parse_ty(fx["type"]))
        lines.append(f"def ${dn} :: {ty_s}.")
        if status == "refused":
            reason = term_or_reason
            lines.append(f"${dn} := hole({ty_s}, {C.nl_str('refused:' + reason)}).")
        else:
            lines.append(f"${dn} := {term_or_reason}.")
        desc = fx.get("description") or ""
        if desc:
            lines.append(f"note ${dn} :: doc({C.nl_str(desc)}).")
        lines.append("")
    return "\n".join(lines) + "\n"


# ---------------------------------------------------------------- census + main
def build_all():
    taken = taken_names()
    # fixtures
    results = []
    fx_stats = collections.Counter()
    fx_refusals = []
    union_enc = collections.Counter()
    for fx in FIXTURES:
        try:
            term, stats, gen, examples = elaborate_fixture(fx)
            status = "fallback" if gen else "typed"
            results.append((fx, status, term, stats, gen, examples))
            fx_stats[status] += 1
            fx_stats[f"generic-nodes:{gen > 0}"] += 1
            for k, c in stats.items():
                fx_stats[f"elab:{k}"] += c
                if k.startswith("union-enc-"):
                    union_enc[k] += c
            fx_stats["missing-option-fields"] += stats.get("missing-option-field", 0)
            fx_stats["null-option-fields"] += stats.get("option-null-field", 0)
        except Refuse as r:
            results.append((fx, "refused", str(r), None, 0, []))
            fx_stats["refused"] += 1
            fx_refusals.append((fx["id"], fx.get("type"), str(r)))
        except RecursionError:
            results.append((fx, "refused", "recursion-limit", None, 0, []))
            fx_stats["refused"] += 1
            fx_refusals.append((fx["id"], fx.get("type"), "recursion-limit"))
    generic_agg = collections.Counter()
    generic_samples = {}
    for fx, _status, _term, _stats, _gen, examples in results:
        for kind, path, pytype, sample in examples:
            last = re.split(r"[.\[]", path)[-1] or path
            key = (kind, last, pytype)
            generic_agg[key] += 1
            lst = generic_samples.setdefault(key, [])
            if len(lst) < 2:
                lst.append((fx["id"], path, sample))
    usage = fixture_usage()
    # case tables
    parsed_tables = []
    ct_refusals = []
    ct_rows = 0
    ct_notes = []
    for ct in CASE_TABLES:
        try:
            p = parse_case_table(ct)
            parsed_tables.append(p)
            ct_rows += len(p["rows"])
            for d in p["discrepancies"]:
                ct_notes.append(f"{ct['id']}: {d}")
            for n in p["notes"]:
                ct_notes.append(n)
        except Refuse as r:
            ct_refusals.append((ct["id"], str(r)))
    # performance
    perf = Perf()
    perf_values = []
    perf_refusals = []
    for r in RESOURCES:
        try:
            perf_values.append(("resource_" + snake(r["id"]), "SpecPerfResource", perf.resource_term(r)))
        except Refuse as e:
            perf_refusals.append((r["id"], str(e)))
    for w in WORKLOADS:
        try:
            perf_values.append(("workload_" + snake(w["id"]), "SpecPerfWorkload", perf.workload_term(w)))
        except Refuse as e:
            perf_refusals.append((w["id"], str(e)))
    for rc in REQUEST_CLASSES:
        try:
            perf_values.append(("request_class_" + snake(rc["id"]), "SpecPerfRequestClass", perf.request_class_term(rc)))
        except Refuse as e:
            perf_refusals.append((rc["id"], str(e)))
    # name collisions of the names we will emit
    new_names = set()
    for p in parsed_tables:
        new_names.add(case_row_type_name(p["id"]))
        new_names.add("case_table_" + snake(p["id"]))
    for dn, _t, _term in perf_values:
        new_names.add(dn)
    for fx, _s, _t, _st, _g, _e in results:
        new_names.add("fixture_" + snake(fx["id"]))
    new_names |= {"SpecCaseTableId", "SpecCaseTable", "SpecPerfDuration", "SpecPerfSourceKind",
                  "SpecPerfSource", "SpecPerfResourceKind", "SpecPerfDiscipline", "SpecPerfResourceId",
                  "SpecPerfResource", "SpecPerfWorkloadKind", "SpecPerfStartAt", "SpecPerfStart",
                  "SpecPerfWorkloadId", "SpecPerfWorkload", "SpecPerfOutcome", "SpecPerfRequestEnd",
                  "SpecPerfRequestClassId", "SpecPerfRequestClass"}
    collisions = sorted(n for n in new_names if n in taken)
    census = {
        "fixtures": {"results": results, "stats": fx_stats, "refusals": fx_refusals,
                     "usage": usage, "union_enc": union_enc,
                     "generic_agg": generic_agg, "generic_samples": generic_samples},
        "case_tables": {"parsed": parsed_tables, "refusals": ct_refusals, "rows": ct_rows, "notes": ct_notes},
        "perf": {"values": perf_values, "refusals": perf_refusals, "vocab": perf.vocab},
        "collisions": collisions,
        "taken_count": len(taken),
    }
    return census


def census_text(c):
    out = []
    out.append("WG-6896 remaining-sections census")
    out.append("==================================")
    out.append("")
    out.append("Sources: strata-spec-full.json (caseTables/exampleFixtures/resources/workloads/requestClasses);")
    out.append("types/functions from strata-spec-dump.json via convert.py (TYPES/FNS/variants_of).")
    out.append("")
    # fixtures
    fx = c["fixtures"]
    st = fx["stats"]
    out.append("exampleFixtures (170)")
    out.append(f"  typed (full elaboration over stated type): {st.get('typed', 0)}")
    out.append(f"  fallback (typed, with >=1 generic plain-value/plain-json/json node): {st.get('fallback', 0)}")
    out.append(f"  refused (hole stub, named reason): {st.get('refused', 0)}")
    out.append(f"  missing-option-field instances (absent -> None): {st.get('missing-option-fields', 0)}")
    out.append(f"  null-option-field instances (null -> None): {st.get('null-option-fields', 0)}")
    by_type = collections.Counter(f["type"] for f in FIXTURES)
    out.append("  stated types:")
    for tname, n in sorted(by_type.items()):
        out.append(f"    {n:3d}  {tname}")
    out.append(f"  all fixtures carry a stated type: {all(f.get('type') for f in FIXTURES)}")
    out.append(f"  stated types in TYPES: {sum(1 for t in by_type if t in C.TYPES)}/{len(by_type)} "
               "(the rest are option<...>/list<...> wrappers, parsed by parse_ty)")
    u = fx["usage"]
    out.append("  fixture type-derivation / usage census (function examples in small dump):")
    out.append(f"    fixture references total: {u['refs_total']}")
    out.append(f"    distinct fixtures referenced: {u['distinct_referenced']}, unreferenced: {len(u['unreferenced'])} {u['unreferenced']}")
    out.append(f"    references whose expected type (param/return at that path) equals stated type: {u['agree']}")
    out.append(f"    references with undeterminable expected type: {u['unknown_expected']}")
    out.append(f"    disagreements: {len(u['disagree'])}")
    for d in u["disagree"][:40]:
        out.append(f"      {d}")
    out.append(f"    unknown fixture ids referenced: {u['unknown_fixture_refs']}")
    out.append("  union encoding encounters during elaboration:")
    for k in sorted(fx["union_enc"]):
        out.append(f"    {fx['union_enc'][k]:6d}  {k}")
    out.append("  elaborator stats (all counters, for audit):")
    for k in sorted(st):
        if k.startswith("elab:"):
            out.append(f"    {st[k]:6d}  {k[5:]}")
    out.append("  generic fallback nodes by site (kind, path-last-component, python type):")
    if fx.get("generic_agg"):
        for k in sorted(fx["generic_agg"]):
            out.append(f"    {fx['generic_agg'][k]:6d}  {k}  e.g. {fx['generic_samples'].get(k)}")
    else:
        out.append("    none")
    if fx["refusals"]:
        out.append("  REFUSED fixtures (id, stated type, reason):")
        for fid, ty, reason in fx["refusals"]:
            out.append(f"    {fid}\t{ty}\t{reason}")
    else:
        out.append("  refused fixtures: none")
    out.append("")
    # case tables
    ct = c["case_tables"]
    out.append(f"caseTables ({len(CASE_TABLES)})")
    out.append(f"  typed tables: {len(ct['parsed'])} (rows total {ct['rows']}), refused: {len(ct['refusals'])}")
    kind_counts = collections.Counter()
    text_cols = []
    for p in ct["parsed"]:
        for plan in p["plans"]:
            kind_counts[plan.kind] += 1
            if plan.kind == "str":
                text_cols.append(f"{p['id']}.{plan.field} (header {plan.header!r})")
    out.append("  column kinds across parsed tables:")
    for k in sorted(kind_counts):
        out.append(f"    {kind_counts[k]:3d}  {k}")
    out.append("  f64 cells are emitted as lit(f64(<IEEE-754 bits>)) -- the Noema f64 literal form")
    out.append("  (probe-verified; a decimal fraction inside f64(...) is refused by noema-lang check).")
    out.append("  prose (str) columns -- every cell is free text; keeping str is the cell's native type:")
    for t in text_cols:
        out.append(f"    {t}")
    out.append("  discrepancies / notes (body used as evidence where source fields disagree):")
    for n in ct["notes"]:
        out.append(f"    {n}")
    if ct["refusals"]:
        out.append("  REFUSED case tables:")
        for tid, reason in ct["refusals"]:
            out.append(f"    {tid}\t{reason}")
    out.append("")
    # perf
    pf = c["perf"]
    out.append("performance model (resources/workloads/requestClasses)")
    out.append(f"  typed values: {len(pf['values'])} of {len(RESOURCES) + len(WORKLOADS) + len(REQUEST_CLASSES)} "
               f"(resources {len(RESOURCES)}, workloads {len(WORKLOADS)}, requestClasses {len(REQUEST_CLASSES)}), "
               f"refused: {len(pf['refusals'])}")
    out.append("  enum vocabularies (first-appearance order):")
    for slot in sorted(pf["vocab"]):
        out.append(f"    {slot}: {pf['vocab'][slot]}")
    out.append("  durations: parsed to integer microseconds (SpecPerfDuration.us); units seen are us/ms only.")
    for rid, reason in pf["refusals"]:
        out.append(f"  REFUSED {rid}: {reason}")
    out.append("")
    out.append(f"name collisions with existing native/*.nl definitions: {c['collisions'] or 'none'} "
               f"(scanned {c['taken_count']} taken names)")
    out.append("")
    out.append("Seed ids superseded on integration (work/specstore/seed-specstore.nl):")
    out.append("  strata.spec.<case-table id>, strata.spec.<fixture id>, strata.spec.<perf id>")
    out.append("  objects hold JSON-text notes; the typed defs in strata-remaining.nl /")
    out.append("  strata-fixtures.nl replace them (integrator to drop/repoint those seed objects).")
    return "\n".join(out) + "\n"


def main():
    census_only = len(sys.argv) > 1 and sys.argv[1] == "census"
    c = build_all()
    text = census_text(c)
    OUTDIR.mkdir(parents=True, exist_ok=True)
    (OUTDIR / "census.txt").write_text(text, encoding="utf-8")
    if not census_only:
        remaining = emit_remaining(c["case_tables"]["parsed"], c["perf"]["values"], c["perf"]["vocab"])
        fixtures = emit_fixtures(c["fixtures"]["results"])
        (OUTDIR / "strata-remaining.nl").write_text(remaining, encoding="utf-8")
        (OUTDIR / "strata-fixtures.nl").write_text(fixtures, encoding="utf-8")
        print(f"strata-remaining.nl: {len(remaining)} bytes")
        print(f"strata-fixtures.nl:  {len(fixtures)} bytes")
    print(text)


if __name__ == "__main__":
    main()
