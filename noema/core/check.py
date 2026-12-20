#!/usr/bin/env python3
"""Check a crate's Noema-language core against the native specification (WG-7256, step 1).

    python3 noema/core/check.py kernel [--holes] [--module ledger] [--noema-lang PATH]

1. Builds the specification store from noema/spec/*.nl (fragments committed in filename order),
   cached under noema/core/.cache ($NOEMA_CORE_CACHE overrides it, to share one across worktrees) by the SHA-256 of the fragments and of the noema-lang binary.
2. Reads every noema/core/<crate>/*.nl as one file (modules refer to each other's types) and runs
   `noema-lang check --db <a copy of the store>`: the kernel type-checks every definition.
3. Passes when the kernel reports 0 problems. With --module, also lists the holes left in that
   module; with --holes, all holes.

noema-lang comes from --noema-lang, $NOEMA_LANG, or ../noema/.lake/build/bin/noema-lang beside the
Strata checkout. On Linux it needs a large stack; the script raises the soft limit itself.
Standard library only.
"""
import argparse
import fcntl
import hashlib
import os
import pathlib
import re
import resource
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
STRATA = HERE.parents[1]
SPEC = STRATA / "noema" / "spec"
CACHE = pathlib.Path(os.environ["NOEMA_CORE_CACHE"]) if os.environ.get("NOEMA_CORE_CACHE") else HERE / ".cache"


def noema_lang(explicit):
    for cand in (explicit, os.environ.get("NOEMA_LANG"),
                 str(STRATA.parent / "noema" / ".lake" / "build" / "bin" / "noema-lang")):
        if cand and pathlib.Path(cand).is_file():
            return pathlib.Path(cand).resolve()
    sys.exit("check: noema-lang not found; pass --noema-lang or set NOEMA_LANG")


def raise_stack():
    try:
        soft, hard = resource.getrlimit(resource.RLIMIT_STACK)
        resource.setrlimit(resource.RLIMIT_STACK, (hard, hard))
    except (ValueError, OSError, AttributeError):
        pass


def run(nl, args):
    return subprocess.run([str(nl), *args], capture_output=True, text=True, preexec_fn=raise_stack)


def spec_store(nl):
    h = hashlib.sha256()
    h.update(nl.read_bytes())
    fragments = sorted(SPEC.glob("*.nl"))
    for f in fragments:
        h.update(f.name.encode())
        h.update(f.read_bytes())
    key = h.hexdigest()[:16]
    db = CACHE / f"spec-{key}.db"
    if db.exists():
        return db
    CACHE.mkdir(parents=True, exist_ok=True)
    # Many fillers share one cache (NOEMA_CORE_CACHE) and run checks at once. Without a lock, two
    # builds of one key share the .partial file and delete each other's half-built store, so a
    # fragment is refused for a type an earlier fragment declared. One builder per key; the others
    # wait, then use its store.
    with open(CACHE / f"spec-{key}.lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if db.exists():
            return db
        tmp = CACHE / f"spec-{key}.db.partial"
        if tmp.exists():
            tmp.unlink()
        for f in fragments:
            r = run(nl, ["commit", "--in", str(f), "--db", str(tmp), "--author", "strata-spec"])
            if r.returncode != 0:
                sys.exit(f"check: the specification fragment {f.name} was refused:\n{r.stdout}{r.stderr}")
            print(f"spec store: {f.name}: {r.stdout.strip().splitlines()[-1]}", file=sys.stderr)
        tmp.rename(db)
    return db


def locate(out, combined, starts, crate):
    """Rewrite `<combined file>:LINE:COL` positions as `noema/core/<crate>/<file>.nl:LINE:COL` (a
    dependency's file under its own crate's directory)."""
    def one(m):
        n = int(m.group(1))
        first, name = max((s for s in starts if s[0] <= n), default=(1, "?"))
        return f"noema/core/{name}:{n - first + 1}:{m.group(2)}"
    return re.sub(re.escape(combined) + r":(\d+):(\d+)", one, out)


def diagnostics(out):
    """The kernel's diagnostic lines: the indented lines of noema-lang's output that are not holes."""
    return [line for line in out.splitlines() if line.startswith(" ") and "[hole:" not in line]


_STRING = re.compile(r'"(?:[^"\\]|\\.)*"|\'[^\']*\'')
_QUOTED = re.compile(r'lit\(str\("([A-Z][A-Za-z0-9_]*)"\)\)')
_VARIABLE = re.compile(r'(?<![.\w])([A-Z][A-Za-z0-9_]*)\b(?!\()')


def quoted_variables(name, text):
    """Definitions that write one of their own variables' names as a string literal.

    A filler that means the variable `Step` and writes `lit(str("Step"))` makes a definition that
    type-checks and gives the wrong text (`"step Step reverses ..."`). A variable is a capitalised
    name outside quotes that is not a constructor pattern (`Pass()`) or part of a path; a
    definition may not also hold that name as a string, so rename the variable when the text is
    meant (`rfc3339`'s `"Z"`)."""
    found = []
    for n, line in enumerate(text.splitlines(), 1):
        if not line.startswith("$"):
            continue
        quoted = set(_QUOTED.findall(line))
        if not quoted:
            continue
        both = quoted & set(_VARIABLE.findall(_STRING.sub('""', line)))
        if both:
            found.append(f"QUOTED VARIABLE {name}:{n}: {line.split('(')[0]} writes "
                         + ", ".join(f'"{v}"' for v in sorted(both)) + " as text and as a variable")
    return found


_LAST_BYTE = re.compile(r'prim\(strSlice, \[[A-Za-z0-9_]+, prim\(intSub, \[[A-Za-z0-9_]+, lit\(int\(1\)\)\]\), lit\(int\(1\)\)\]\)')


def last_byte_slices(name, text):
    """Definitions that take a text's last byte as a text (`strSlice(S, len - 1, 1)`).

    A text whose last character takes more than one byte is not cut on a character boundary there,
    and the slice fails (`str.slice: not on character boundaries`): the swapped
    `lean_diff.lean_intents` failed so on Main.lean, where the Rust's `lines()` reads it. Test the
    ending with `std.str.ends_with`, or the byte with `strByteAt`."""
    found = []
    for n, line in enumerate(text.splitlines(), 1):
        if line.startswith("$") and _LAST_BYTE.search(line):
            found.append(f"LAST BYTE {name}:{n}: {line.split('(')[0]} slices a text's last byte as a text, "
                         "which fails when the last character takes more than one byte; use std.str.ends_with or strByteAt")
    return found


def dependency_files(crate):
    """The `.nl` files of the crates `crate` depends on (rule dependency-crate): each
    `--with-crate NAME=DIR=PREFIX=NLDIR` in `noema/core/<crate>/skeleton.args`, NLDIR relative to the
    repository root. A dependent crate is checked and evaluated together with them."""
    args = HERE / crate / "skeleton.args"
    if not args.exists():
        return []
    words = args.read_text(encoding="utf-8").split()
    out = []
    for i, w in enumerate(words[:-1]):
        if w == "--with-crate":
            nl_dir = HERE.parent.parent / words[i + 1].split("=")[3]
            out += sorted(nl_dir.glob("*.nl"))
    return out


def own_prefix(crate):
    """The prefix of a crate's own definitions: `strata.<crate>.`."""
    return f"strata.{crate}."


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("crate", help="the directory under noema/core, e.g. kernel")
    ap.add_argument("--module", help="list the holes left in this Rust module (e.g. ledger)")
    ap.add_argument("--holes", action="store_true", help="list every hole left")
    ap.add_argument("--noema-lang", dest="nl")
    args = ap.parse_args(argv)
    nl = noema_lang(args.nl)
    core = HERE / args.crate
    own_files = sorted(core.glob("*.nl"))
    if not own_files:
        sys.exit(f"check: no .nl files in {core}")
    files = dependency_files(args.crate) + own_files
    db = spec_store(nl)
    with tempfile.TemporaryDirectory() as td:
        td = pathlib.Path(td)
        combined = td / f"{args.crate}.nl"
        texts = [f.read_text(encoding="utf-8") for f in files]
        combined.write_text("\n".join(texts), encoding="utf-8")
        # Line where each file starts in the combined text, to report positions in the source file.
        starts, line = [], 1
        for f, text in zip(files, texts):
            starts.append((line, f.relative_to(HERE).as_posix()))
            line += text.count("\n") + 1
        work_db = td / "check.db"
        shutil.copyfile(db, work_db)
        r = run(nl, ["check", "--in", str(combined), "--db", str(work_db)])
    out = locate(r.stdout + r.stderr, str(combined), starts, args.crate)
    m = re.search(r"kernel preview: (\d+) problems", out)
    problems = int(m.group(1)) if m else None
    # A dependency's holes are its own crate's to fill.
    holes = [h for h in re.findall(r"([\w.]+) \[hole:([^\]]*)\]", out) if h[0].startswith(own_prefix(args.crate))]
    refused = [line for line in out.splitlines() if line.startswith("REFUSED")]
    quoted = [q for f, text in zip(files, texts) if f in own_files for q in quoted_variables(f.name, text) + last_byte_slices(f.name, text)]
    for line in quoted:
        print(line)
    for line in refused:
        print(line)
    if problems is None:
        # A read error (position and message) comes before any kernel check.
        print(out.strip())
    elif problems or refused:
        # The kernel's diagnostics (which definition, expected and found types) are the indented
        # lines that are not holes; print them so a type error names its cause.
        for line in diagnostics(out):
            print(line)
    if args.holes or args.module:
        prefix = f"strata.{args.crate}." + (args.module.replace("::", ".") + "." if args.module else "")
        for d, where in holes:
            if d.startswith(prefix):
                print(f"hole {d} ({where})")
    left = len(holes)
    ok = r.returncode == 0 and problems == 0 and not quoted
    print(f"check {args.crate}: {len(own_files)} files, {left} holes left, "
          f"{'kernel problems ' + str(problems) if problems is not None else 'not read'}: {'PASS' if ok else 'FAIL'}")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
