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
Strata checkout, and must be a build of the Noema revision pinned in noema/core/noema-rev (refused
otherwise). On Linux it needs a large stack; the script raises the soft limit itself.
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


# The Noema revision whose binaries every script here must use (noema/core/noema-rev). A binary of
# another revision type-checks and emits differently, and one silently taken from a stale checkout
# failed with dangling references that named nothing about the build (docs/design/noema-swap-in.md,
# "The pinned Noema revision").
NOEMA_REV_FILE = HERE / "noema-rev"
# What a Noema binary is built from: its checkout's tracked files of these kinds.
NOEMA_SOURCES = ("*.lean", "lakefile.lean", "lakefile.toml", "lake-manifest.json", "lean-toolchain")


def pinned_noema_rev():
    lines = [l.strip() for l in NOEMA_REV_FILE.read_text(encoding="utf-8").splitlines()]
    revs = [l for l in lines if l and not l.startswith("#")]
    if len(revs) != 1 or not re.fullmatch(r"[0-9a-f]{40}", revs[0]):
        sys.exit(f"noema: {NOEMA_REV_FILE.relative_to(STRATA)} must hold one full commit id")
    return revs[0]


def git(root, *args):
    return subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True)


def lake_target(root, name):
    """The `lean_exe` target of `root`'s lakefile.lean whose exeName is `name`, or None."""
    lakefile = root / "lakefile.lean"
    if not lakefile.is_file():
        return None
    for m in re.finditer(r'lean_exe\s+(\S+)\s+where((?:\n[ \t]+.*)*)', lakefile.read_text(encoding="utf-8")):
        if re.search(r'exeName\s*:=\s*"' + re.escape(name) + '"', m.group(2)):
            return m.group(1)
    return None


def noema_build_problem(binary, pinned, lake=None):
    """Why `binary` is not a build of Noema at `pinned`, or None when it is.

    A Noema binary carries no revision, so it is read from where Lake puts it: `<checkout>/.lake/
    build/bin/<name>`. It is a build of `pinned` when the checkout's HEAD is `pinned`, no tracked
    source differs from HEAD, and the binary is up to date with the checkout. Lake answers the last
    (`lake build <target> --no-build`: its trace hashes exactly the sources the binary is built from).
    Without `lake` on the PATH, or with no `lean_exe` naming the binary, the binary must be newer than
    every tracked source instead: sound, but it also refuses a binary a move left current, because the
    move changed only sources it is not built from (Noema #30 changed the emitter, not noema-lang)."""
    bin_dir = binary.parent
    if not (bin_dir.name == "bin" and bin_dir.parent.name == "build" and bin_dir.parent.parent.name == ".lake"):
        return f"{binary} is not in a Noema checkout's .lake/build/bin, so its revision cannot be read"
    root = bin_dir.parent.parent.parent
    head = git(root, "rev-parse", "HEAD")
    if head.returncode != 0:
        return f"{root} (holding {binary.name}) is not a git checkout, so its revision cannot be read"
    head = head.stdout.strip()
    if head != pinned:
        return (f"{binary} is built from Noema {head[:12]}, not the pinned {pinned[:12]} "
                f"({NOEMA_REV_FILE.relative_to(STRATA)})")
    changed = git(root, "status", "--porcelain", "--untracked-files=no", "--", *NOEMA_SOURCES)
    if changed.returncode != 0 or changed.stdout.strip():
        first = changed.stdout.strip().splitlines()[:3] if changed.returncode == 0 else [changed.stderr.strip()]
        return f"{root} has changed Noema sources ({'; '.join(first)}), so {binary.name} is not a build of {pinned[:12]}"
    target = lake_target(root, binary.name)
    lake = shutil.which("lake") if lake is None else lake
    if target and lake:
        r = subprocess.run([lake, "build", target, "--no-build"], cwd=root, capture_output=True, text=True)
        if r.returncode != 0:
            return (f"Lake reports {binary} is not up to date with its checkout at {pinned[:12]} "
                    f"(`lake build {target} --no-build` in {root}); rebuild it (lake build {target})")
        return None
    tracked = git(root, "ls-files", "-z", "--", *NOEMA_SOURCES)
    built = binary.stat().st_mtime
    newer = [f for f in tracked.stdout.split("\0") if f and (root / f).is_file() and (root / f).stat().st_mtime > built]
    if newer:
        return (f"{binary} is older than {len(newer)} of its checkout's sources ({newer[0]}, ..): it was built "
                f"before the checkout moved to {pinned[:12]}; rebuild it (lake build)")
    return None


def noema_tool(explicit, env, name, who):
    """The Noema binary `name`: from the explicit path, $env, or ../noema/.lake/build/bin beside the
    Strata checkout, the first that exists. It must be a build of the pinned revision: any other is
    refused with the reason, never passed over for the next candidate."""
    for cand in (explicit, os.environ.get(env), str(STRATA.parent / "noema" / ".lake" / "build" / "bin" / name)):
        if cand and pathlib.Path(cand).is_file():
            binary = pathlib.Path(cand).resolve()
            problem = noema_build_problem(binary, pinned_noema_rev())
            if problem:
                sys.exit(f"{who}: refusing {name}: {problem}. Point ${env} at a build of the pinned revision.")
            return binary
    sys.exit(f"{who}: {name} not found; pass it or set ${env}")


def noema_lang(explicit):
    return noema_tool(explicit, "NOEMA_LANG", "noema-lang", "check")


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


_SET_OF_ARRAY = "app(app(ref(std.set.of_array, "


def _second_argument(line, at):
    """The text of the second argument of the term `f(a, b, ..)` that starts at `at`."""
    depth, quoted, start, args, i = 0, False, line.index("(", at) + 1, [], line.index("(", at) + 1
    while i < len(line):
        c = line[i]
        if quoted:
            if c == "\\":
                i += 1
            elif c == '"':
                quoted = False
        elif c == '"':
            quoted = True
        elif c in "([":
            depth += 1
        elif c in ")]":
            if depth == 0:
                args.append(line[start:i])
                break
            depth -= 1
        elif c == "," and depth == 0:
            args.append(line[start:i])
            start = i + 1
        i += 1
    return args[1].strip() if len(args) > 1 else ""


def _all(text, needle):
    at = text.find(needle)
    while at >= 0:
        yield at
        at = text.find(needle, at + 1)


def sorts_by_insertion(name, text):
    """Definitions that sort an array by building a set with a comparator they write
    (`std.set.elements(std.set.of_array(fn(A, B) .., Xs))`).

    `std.set.of_array` inserts one element at a time into a sorted array, so n elements cost n
    binary searches and n insertions that move the elements after them: quadratic, where the Rust
    `sort_by` it translates is O(n log n). It also drops elements its comparator calls equal, which
    `sort_by` keeps. The query plan's `index_page` and `pair_page` sorted their candidates so, and an
    index read of 2000 records took minutes (docs/design/noema-swap-in.md, "Translation speed").
    Sort with `std.array.sort` (stable, like `sort_by`); a set built with `cmp(T)` is a set and is
    not refused."""
    found = []
    for n, line in enumerate(text.splitlines(), 1):
        # `app(app(ref(std.set.of_array, [T]), C), Xs)`: the inner `app` takes the comparator second.
        if line.startswith("$") and any(_second_argument(line, at + 4).startswith("fn(")
                                        for at in _all(line, _SET_OF_ARRAY)):
            found.append(f"SORT BY INSERTION {name}:{n}: {line.split('(')[0]} sorts with std.set.of_array and a "
                         "comparator it writes, which is quadratic and drops equal elements; use std.array.sort")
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
    quoted = [q for f, text in zip(files, texts) if f in own_files for q in quoted_variables(f.name, text) + last_byte_slices(f.name, text) + sorts_by_insertion(f.name, text)]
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
