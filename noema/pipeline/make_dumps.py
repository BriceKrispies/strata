#!/usr/bin/env python3
"""Regenerate the pipeline's spec dumps from specifications/*.jsonc (WG-6963).

Outputs (in pipeline/reference/ by default):
  strata-spec-full.json   the manifest-resolved specification: every section
                          of specifications/spec.jsonc (its specParts, in
                          manifest order), plus deploy.jsonc merged at the
                          top level (its keys containerfile/context/rollout/
                          units are not spec sections; no consumer reads
                          them from the dump today -- --no-deploy omits them).
  strata-spec-dump.json   the subset the small-dump consumers actually read:
                          functions/types/exampleFixtures/records (census in
                          the WG-6963 report: convert.py reads types+functions
                          directly and re-exports them; language_op reads
                          exampleFixtures+records; the rest read via convert).

Merge rule mirrors scripts/spec-parts.mjs assembleParts:
  * array sections are concatenated in manifest order;
  * a non-array section may appear in one part only;
  * an entity id given twice for a multi-part array section is refused.

JSONC reading mirrors scripts/jsonc.mjs: // and /* */ comments are stripped
outside strings and trailing commas are dropped.  The assembled value is
written as compact JSON (the temp dumps' format), not the canonical text
assembly of spec-parts.mjs: consumers json.load it, so byte shape only
matters for size/diff against the old temp dumps.

Usage:
  python make_dumps.py [--spec-dir DIR] [--out-dir DIR] [--no-deploy]
Defaults: spec-dir = $NOEMA_STRATA_SPEC_DIR or <strata-root>/specifications
(resolved relative to this file), out-dir = pipeline/reference.
"""
import argparse
import json
import os
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from strata_paths import PIPELINE_DIR, REFERENCE_DIR, SPECIFICATIONS_DIR  # noqa: E402

DUMP_KEYS = ["functions", "types", "exampleFixtures", "records"]
MANIFEST_KEY = "specParts"
PLACEMENT_KEY = "specSections"


class DumpError(Exception):
    pass


def strip_jsonc(src):
    """Strip // and /* */ comments outside strings (scripts/jsonc.mjs)."""
    out = []
    i, n = 0, len(src)
    in_str = False
    while i < n:
        c = src[i]
        if in_str:
            out.append(c)
            if c == "\\":
                if i + 1 < n:
                    out.append(src[i + 1])
                i += 2
                continue
            if c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            in_str = True
            out.append(c)
            i += 1
            continue
        if c == "/" and i + 1 < n and src[i + 1] == "/":
            while i < n and src[i] != "\n":
                i += 1
            continue
        if c == "/" and i + 1 < n and src[i + 1] == "*":
            end = src.find("*/", i + 2)
            if end < 0:
                raise DumpError("unterminated block comment")
            i = end + 2
            continue
        out.append(c)
        i += 1
    s = "".join(out)
    # Drop trailing commas outside strings. The mjs regex runs on the whole
    # text; commas inside strings before } or ] are vanishingly unlikely in
    # this corpus, but scan properly anyway.
    out = []
    i, n = 0, len(s)
    in_str = False
    while i < n:
        c = s[i]
        if in_str:
            out.append(c)
            if c == "\\" and i + 1 < n:
                out.append(s[i + 1])
                i += 2
                continue
            if c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            in_str = True
            out.append(c)
            i += 1
            continue
        if c == ",":
            j = i + 1
            while j < n and s[j] in " \t\r\n":
                j += 1
            if j < n and s[j] in "}]":
                i += 1
                continue
        out.append(c)
        i += 1
    return "".join(out)


def parse_jsonc(path):
    text = pathlib.Path(path).read_text(encoding="utf-8-sig")
    try:
        return json.loads(strip_jsonc(text))
    except json.JSONDecodeError as e:
        raise DumpError(f"{path}: invalid JSONC: {e}") from e


def assemble(parts):
    """parts: [(file_name, value)] in manifest order. Mirrors assembleParts."""
    sections = {}  # key -> {"array": bool, "items": list, "files": [..]}
    order = []
    for fname, value in parts:
        if not isinstance(value, dict):
            raise DumpError(f"{fname}: top level is not an object")
        if MANIFEST_KEY in value:
            raise DumpError(f"{fname} is a manifest; a part holds sections, not a list of parts")
        seen_here = set()
        for key, val in value.items():
            if key in seen_here:
                raise DumpError(f'{fname} names the section "{key}" twice')
            seen_here.add(key)
            is_array = isinstance(val, list)
            sec = sections.get(key)
            if sec is not None and (not is_array or not sec["array"]):
                raise DumpError(
                    f'the section "{key}" is in both {sec["files"][0]} and {fname}; '
                    "only an array section may be in more than one part"
                )
            if sec is None:
                sec = {"array": is_array, "items": [], "files": []}
                sections[key] = sec
                order.append(key)
            sec["files"].append(fname)
            sec["items"].extend(val if is_array else [val])
    # Duplicate entity ids across parts of a multi-part array section.
    for key in order:
        sec = sections[key]
        if not sec["array"] or len(sec["files"]) < 2:
            continue
        owner = {}
        for fname, value in parts:
            if key not in value:
                continue
            for item in value[key]:
                eid = item.get("id") if isinstance(item, dict) else None
                if not isinstance(eid, str):
                    continue
                first = owner.get(eid)
                if first is not None and first != fname:
                    raise DumpError(
                        f'the id "{eid}" of section "{key}" is in both {first} and {fname}'
                    )
                owner[eid] = fname
    return {k: (sections[k]["items"] if sections[k]["array"] else sections[k]["items"][0])
            for k in order}


def build_full(spec_dir, with_deploy=True):
    spec_dir = pathlib.Path(spec_dir)
    manifest_path = spec_dir / "spec.jsonc"
    manifest = parse_jsonc(manifest_path)
    if MANIFEST_KEY not in manifest:
        raise DumpError(f"{manifest_path}: not a manifest (no {MANIFEST_KEY})")
    others = [k for k in manifest if k not in (MANIFEST_KEY, PLACEMENT_KEY)]
    if others:
        raise DumpError(
            f"{manifest_path} is a manifest and lists parts, so it holds no section "
            f"of its own; found {others}"
        )
    names = manifest[MANIFEST_KEY]
    if not isinstance(names, list) or not names or not all(isinstance(p, str) and p for p in names):
        raise DumpError(f'{manifest_path}: "{MANIFEST_KEY}" must be a non-empty list of part file names')
    if len(set(names)) != len(names):
        raise DumpError(f"{manifest_path} lists a part twice")
    parts = []
    for name in names:
        p = spec_dir / name
        if not p.exists():
            raise DumpError(f"{manifest_path} lists the part {name}, which does not exist ({p})")
        parts.append((name, parse_jsonc(p)))
    if with_deploy:
        deploy_path = spec_dir / "deploy.jsonc"
        if deploy_path.exists():
            parts.append((str(deploy_path), parse_jsonc(deploy_path)))
    return assemble(parts)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--spec-dir", type=pathlib.Path, default=SPECIFICATIONS_DIR)
    ap.add_argument("--out-dir", type=pathlib.Path, default=REFERENCE_DIR)
    ap.add_argument("--deploy", action=argparse.BooleanOptionalAction, default=True,
                    help="merge deploy.jsonc at the top level (default: yes)")
    args = ap.parse_args(argv)

    full = build_full(args.spec_dir, with_deploy=args.deploy)
    missing = [k for k in DUMP_KEYS if k not in full]
    if missing:
        raise DumpError(f"full spec is missing small-dump keys: {missing}")
    dump = {k: full[k] for k in DUMP_KEYS}

    args.out_dir.mkdir(parents=True, exist_ok=True)
    for name, value in (("strata-spec-full.json", full), ("strata-spec-dump.json", dump)):
        path = args.out_dir / name
        text = json.dumps(value, ensure_ascii=False, separators=(",", ":")) + "\n"
        path.write_text(text, encoding="utf-8", newline="\n")
        total = sum(len(v) for v in value.values() if isinstance(v, list))
        print(f"wrote {path} ({path.stat().st_size} bytes, {len(value)} keys, {total} list entities)")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except DumpError as e:
        print(f"make_dumps: {e}", file=sys.stderr)
        sys.exit(2)
