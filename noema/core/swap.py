#!/usr/bin/env python3
"""Swap a crate's Rust for the Rust Noema emits from its translation (WG-7259, docs/design/noema-swap-in.md).

    python3 noema/core/swap.py kernel [--check] [--noema-lang PATH] [--emit PATH]

1. Builds the store: the specification store (check.py's, cached) with every noema/core/<crate>/*.nl
   committed on top.
2. Plans the swap with the skeleton generator (noema/skeleton, `--bridge-plan`): the public functions
   and methods whose Noema definition is filled and reaches no hole, whose signature the bridge can
   convert, whose Rust reaches no planted defect, and that no function staying Rust calls. The plan,
   with every public function kept Rust and its reason, is written to
   noema/generated/rust/<crate>/swap-plan.json. A swapped function whose Noema definition reaches a
   planted definition (noema/core/<crate>/planted/*.nl: a replacement holding a defect the tests must
   catch, feature planted-bugs) is marked with the planted definition's switch.
3. Emits those definitions as a library (`noema-emit-app --library --export ID=NAME ..`) into
   noema/generated/rust/<crate>/ (crates nmk_app, nmk_rt, ..; interface.txt). With planted
   definitions, a second store has them committed over the ones they replace, and the marked
   functions are emitted from it into noema/generated/rust/<crate>/planted/ (crates nmkp_app, ..),
   which the crate depends on only under its feature planted-bugs.
4. Generates the bridge (`--bridge-generate`): crates/<crate>/src/nm_bridge.rs, the conversions
   between the crate's types and the emitted ones (and, in its module `planted`, the planted
   emission's), and rewrites each swapped function's body to a call through it (signatures
   unchanged); a marked function calls the planted emission while its switch is on. The rewritten files and the bridge are formatted with rustfmt.
5. Without --check: removes what the swap left unused (the compiler's `dead_code` items, through the
   skeleton's `--remove-items`, and its `unused_imports` suggestions) until `cargo check` of the crate
   reports no warning. Removing Rust can leave a function with no Rust caller, which may then swap, so
   steps 1 to 5 repeat until a pass changes nothing (a fixed point; refused after MAX_PASSES).

--check writes nothing: it does steps 1 to 4 into a temporary directory from the committed sources
and fails if any output differs from what is committed (the swap is a fixed point of its own output).

noema-lang and noema-emit-app come from --noema-lang/--emit, $NOEMA_LANG/$NOEMA_EMIT, or
../noema/.lake/build/bin beside the Strata checkout, and must be builds of the Noema revision pinned in
noema/core/noema-rev: another is refused with the reason (check.noema_tool), never passed over. Standard library only.
"""
import argparse
import filecmp
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
STRATA = HERE.parents[1]
sys.path.insert(0, str(HERE))
import check  # noqa: E402  (the specification store, the large stack)

CRATES = {
    # crate (its directory under noema/core) -> (crate dir, module prefix, emitted crate prefix). Each
    # crate has its own emitted crate set: two emissions cannot share crates (a Noema limitation), so a
    # dependent crate's emission holds again the definitions it reaches of the crates it depends on
    # (the kernel's, storage-api's, substrate's: rule dependency-crate, noema/core/<crate>/skeleton.args).
    "kernel": ("crates/kernel", "strata.kernel", "nmk"),
    "projections": ("crates/projections", "strata.projections", "nmj"),
    "protocol": ("crates/protocol", "strata.protocol", "nmp"),
    "storage_api": ("crates/storage-api", "strata.storage_api", "nma"),
    "substrate": ("crates/substrate", "strata.substrate", "nms"),
    "verification": ("crates/verification", "strata.verification", "nmv"),
}


def package(crate):
    """The crate's Cargo package: `strata-` and its directory's name (`strata-storage-api`)."""
    return "strata-" + pathlib.PurePosixPath(CRATES[crate][0]).name


# A package's crate directory below the repository, to tell its compilations in cargo's messages.
CRATES_BY_PACKAGE = {package(c): CRATES[c][0] for c in CRATES}


def tool(explicit, env, name):
    return check.noema_tool(explicit, env, name, "swap")


def run(cmd, **kw):
    r = subprocess.run([str(c) for c in cmd], capture_output=True, text=True, preexec_fn=check.raise_stack, **kw)
    if r.returncode != 0:
        sys.exit(f"swap: {' '.join(str(c) for c in cmd[:3])} .. failed:\n{r.stdout[-4000:]}{r.stderr[-4000:]}")
    return r


def planted_files(crate):
    """The crate's planted definitions (noema/core/<crate>/planted/*.nl, feature planted-bugs)."""
    return sorted((HERE / crate / "planted").glob("*.nl"))


def skeleton_bin():
    manifest = STRATA / "noema" / "skeleton" / "Cargo.toml"
    run(["cargo", "build", "--release", "--quiet", "--manifest-path", manifest])
    target = pathlib.Path(os.environ["CARGO_TARGET_DIR"]) if os.environ.get("CARGO_TARGET_DIR") else STRATA / "noema" / "skeleton" / "target"
    return target / "release" / "strata-nl-skeleton"


def skeleton_args(crate, crate_dir, prefix, scratch):
    extra = (HERE / crate / "skeleton.args").read_text().split() if (HERE / crate / "skeleton.args").exists() else []
    return ["--crate", crate_dir, "--spec", "noema/spec", "--module-prefix", prefix, "--out", scratch / "skeleton",
            "--crate-label", crate_dir, *extra, "--nl-dir", f"noema/core/{crate}", "--emit-prefix", CRATES[crate][2]]


def rustfmt(paths):
    """Formats each file on its own, through standard input: rustfmt given a path follows the file's
    `mod` declarations, which a rewritten `lib.rs` in the scratch tree names without the files."""
    for path in paths:
        path = pathlib.Path(path)
        r = subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"], input=path.read_text(encoding="utf-8"), cwd=STRATA,
                           capture_output=True, text=True)
        if r.returncode != 0:
            sys.exit(f"swap: rustfmt {path} failed:\n{r.stderr[-4000:]}")
        path.write_text(r.stdout, encoding="utf-8")


# The emitted crates build like every other dependency, under `[profile.dev.package."*"]` (opt-level
# 2, the profile's debug information). Until Noema PR #29 a generated block between these lines built
# every emitted crate at opt-level 0 without debug information (a STOPGAP: the emitted crates held
# functions of hundreds of kilobytes, a `case` over every constructor lowered into one body, that took
# more than twenty minutes to optimise, and thousands of locals in nested scopes that overflowed rustc's
# stack in its debug information). #29 splits those functions; docs/design/noema-swap-in.md, "Adopting
# Noema #29". The block now holds only the crates of UNOPTIMISED, each at opt-level 0 with its reason.
BEGIN = "# @generated by noema/core/swap.py: begin"
END = "# @generated by noema/core/swap.py: end"

# STOPGAP (docs/design/noema-swap-in.md, "Adopting Noema #29"): emitted crates that LLVM cannot optimise
# in reasonable time, built at opt-level 0. Each names the flaw and its measurement; an entry whose crate
# no emission holds is refused (profile_block), so it goes when Noema's lowering stops producing it.
UNOPTIMISED = {
    "nms_strata_substrate_subscribe": (
        "STOPGAP: six functions of Selector::from_request (the arms o8, o13 and o18 of the request "
        "parser, each emitted twice, as _u and _l_3, about 60 KB and 110 str.slice bounds checks each) "
        "take LLVM about 90 s each at opt-level 2: the crate takes 10 minutes alone (crate-local ThinLTO "
        "533 s of 595 s; 402 s with one codegen unit, 784 s at opt-level 1), the critical path of a "
        "clean dev build of the backend (886 s, against 150 s with every emitted crate at opt-level 0)"
    ),
}


def profile_block(crate, emitted):
    """The root manifest's generated profile lines: the crates of UNOPTIMISED at opt-level 0, among
    `emitted` for `crate` (the emission being written or checked) and the committed
    noema/generated/rust/<other>/ for the others. An UNOPTIMISED entry no emission holds is refused."""
    roots = [emitted] + [STRATA / "noema" / "generated" / "rust" / other for other in sorted(CRATES) if other != crate]
    names = {p.name for r in roots for d in (r, r / "planted") if d.is_dir() for p in d.iterdir() if (p / "Cargo.toml").is_file()}
    gone = sorted(n for n in UNOPTIMISED if n not in names)
    if gone:
        sys.exit(f"swap: UNOPTIMISED names {', '.join(gone)}, which no emission holds: remove the entry (noema/core/swap.py)")
    lines = [f"{BEGIN} (Noema-emitted crates LLVM cannot optimise in reasonable time; see UNOPTIMISED in noema/core/swap.py)"]
    for n in sorted(UNOPTIMISED):
        lines += [f"[profile.dev.package.{n}]", "opt-level = 0"]
    return "\n".join(lines + [END]) + "\n"


def with_profile(manifest_text, block):
    """The root manifest with the generated block replaced (or added after the last profile)."""
    if BEGIN in manifest_text:
        a = manifest_text.index(BEGIN)
        b = manifest_text.index(END, a) + len(END) + 1
        return manifest_text[:a] + block + manifest_text[b:]
    anchor = "[profile.dev.package.strata-spec-parts]\nopt-level = 1\n"
    if anchor not in manifest_text:
        sys.exit("swap: the root Cargo.toml has no [profile.dev.package.strata-spec-parts] to place the block after")
    return manifest_text.replace(anchor, anchor + "\n" + block, 1)


def same_tree(a, b):
    """The relative paths whose contents differ between two directory trees (target/ ignored)."""
    def files(root):
        return {p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file() and "target" not in p.relative_to(root).parts}
    fa, fb = files(a), files(b) if b.exists() else set()
    return sorted(p for p in fa | fb if p not in fa or p not in fb or not filecmp.cmp(a / p, b / p, shallow=False))


def export_id(e):
    """The definition an export names: the function's own, or the monomorphic companion the plan
    generated for it (`cross.instance`: a polymorphic definition at `unit` for every type variable it
    holds abstract; noema/skeleton/src/crossing.rs)."""
    return ((e.get("cross") or {}).get("instance") or {}).get("id", e["id"])


def commit_instances(nl, db, plan, scratch):
    """Commits the plan's companion definitions (one module each) to the store, before the emission."""
    texts = [inst["nl"] for e in plan["exports"] for inst in [(e.get("cross") or {}).get("instance")] if inst]
    if texts:
        f = scratch / "instances.nl"
        f.write_text("\n".join(texts), encoding="utf-8")
        run([nl, "commit", "--in", f, "--db", db, "--author", "swap", "--message", "monomorphic companions of the swap (bridge)"])


def build(crate, nl, emit, scratch):
    """Steps 1 to 4 into `scratch`: returns (plan, emitted dir, bridge file, rewritten dir)."""
    crate_dir, prefix, cprefix = CRATES[crate]
    db = scratch / "store.db"
    shutil.copyfile(check.spec_store(nl), db)
    combined = scratch / f"{crate}.nl"
    # The crates it depends on first (rule dependency-crate), as check.py reads them.
    files = check.dependency_files(crate) + sorted((HERE / crate).glob("*.nl"))
    combined.write_text("\n".join(f.read_text(encoding="utf-8") for f in files), encoding="utf-8")
    run([nl, "commit", "--in", combined, "--db", db, "--author", "swap"])
    skel = skeleton_bin()
    plan_path = scratch / "swap-plan.json"
    run([skel, *skeleton_args(crate, crate_dir, prefix, scratch), "--bridge-plan", plan_path], cwd=STRATA)
    plan = json.loads(plan_path.read_text())
    commit_instances(nl, db, plan, scratch)
    emitted = scratch / "emitted"
    exports = [a for e in plan["exports"] for a in ("--export", f"{export_id(e)}={e['name']}")]
    run([emit, "--db", db, "--out", emitted, "--library", *exports, "--crate-prefix", cprefix])
    shutil.copyfile(plan_path, emitted / "swap-plan.json")
    planted = [e for e in plan["exports"] if e.get("planted")]
    if planted:
        # The planted emission: the same store with the planted definitions committed over the ones
        # they replace (an authorised change, by name), exporting the swapped functions that reach one.
        pdb = scratch / "planted.db"
        shutil.copyfile(db, pdb)
        ptext = scratch / f"{crate}-planted.nl"
        ptext.write_text("\n".join(f.read_text(encoding="utf-8") for f in planted_files(crate)), encoding="utf-8")
        authorize = [a for p in plan["planted"] for a in ("--authorize", p["id"])]
        run([nl, "commit", "--in", ptext, "--db", pdb, "--author", "swap", "--message", "planted defects (feature planted-bugs)", *authorize])
        pexports = [a for e in planted for a in ("--export", f"{export_id(e)}={e['name']}")]
        run([emit, "--db", pdb, "--out", emitted / "planted", "--library", *pexports, "--crate-prefix", cprefix + "p"])
    bridge = scratch / "nm_bridge.rs"
    rewritten = scratch / "rewritten"
    run([skel, *skeleton_args(crate, crate_dir, prefix, scratch), "--bridge-generate", plan_path, "--emitted", emitted,
         "--bridge-rs", bridge, "--rewrite-into", rewritten], cwd=STRATA)
    rustfmt([bridge, *sorted(rewritten.rglob("*.rs"))])
    return plan, emitted, bridge, rewritten


BRIDGE_MOD = "mod nm_bridge;"


def with_bridge_mod(lib_text):
    """The crate root with its `mod nm_bridge;` (the generated bridge), after the last top-level
    module declaration; unchanged when it is there."""
    lines = lib_text.split("\n")
    if BRIDGE_MOD in (l.strip() for l in lines):
        return lib_text
    last = max(i for i, l in enumerate(lines) if l.startswith(("mod ", "pub mod ")) and l.rstrip().endswith(";"))
    return "\n".join(lines[:last + 1] + ["", "// The bridge to the crate's Noema emission (noema/core/swap.py).", BRIDGE_MOD] + lines[last + 1:])


def cargo_warnings(package, allow_stale=False):
    """The compiler's warnings for the package's own sources, as JSON diagnostics, and how many
    compilations of the library each was reported by. `--all-targets` compiles the library more than
    once (as itself and as its unit tests, and again with the features its own tests enable); a
    warning reported by fewer of them than compiled the library holds in only some, such as an
    import that only a `#[cfg(test)]` module uses."""
    r = subprocess.run(["cargo", "check", "-p", package, "--all-targets", "--message-format=json"], cwd=STRATA, capture_output=True, text=True)
    out = []
    lib_builds = 0
    for line in r.stdout.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("reason") == "compiler-artifact" and f"/{CRATES_BY_PACKAGE.get(package, '')}#" in m.get("package_id", "") \
                and "lib" in m.get("target", {}).get("kind", []):
            lib_builds += 1
        if m.get("reason") != "compiler-message":
            continue
        # The package's own messages: its emitted crates are path dependencies whose generated code
        # rustc warns about too (`unused_comparisons` on an unsigned bound check), not the swap's to clean.
        if f"/{CRATES_BY_PACKAGE.get(package, '')}#" not in m.get("package_id", ""):
            continue
        d = m["message"]
        if d["level"] == "error" and not (stale_import(d) and allow_stale):
            sys.exit(f"swap: the swapped crate does not compile:\n{d['rendered']}")
        if d["level"] in ("warning", "error") and d.get("spans"):
            out.append(d)
    return r, out, lib_builds


def stale_import(d):
    """An import of a crate item that the last round removed (E0432): rustc's dead-code lint is
    transitive, so an item used only by a dead item goes in the same round as it, and the `use` that
    named it for the dead item is left naming nothing."""
    return (d.get("code") or {}).get("code") == "E0432" and "unresolved import `crate::" in d["message"]


def in_src(spans):
    return all("/src/" in s["file_name"] for s in spans)


def use_leaves(text, start):
    """The leaves of the `use` item that starts at byte `start` of `text`: (full path, byte start,
    byte end) of each name, through nested groups, and the item's end (after its `;`)."""
    import re
    tokens = [(m.group(0), m.start()) for m in re.finditer(r"::|[A-Za-z_][A-Za-z0-9_]*|[{},;*]", text[start:])]
    tokens = [(t, start + at) for t, at in tokens]
    assert tokens[0][0] == "use"
    leaves = []

    def tree(i, prefix):
        path = list(prefix)
        while True:
            t, at = tokens[i]
            if t == "{":
                i += 1
                while tokens[i][0] != "}":
                    i = tree(i, path)
                    if tokens[i][0] == ",":
                        i += 1
                return i + 1
            if t == "::":
                i += 1
                continue
            if t in (",", "}", ";"):
                return i
            # A name, possibly renamed (`x as y`): the leaf spans the name.
            if i + 2 < len(tokens) and tokens[i + 1][0] == "as":
                leaves.append(("::".join(path + [t]) + " as " + tokens[i + 2][0], at, tokens[i + 2][1] + len(tokens[i + 2][0])))
                i += 3
                continue
            if tokens[i + 1][0] != "::":
                leaves.append(("::".join(path + [t]), at, at + len(t)))
            path.append(t)
            i += 1

    end = tree(1, [])
    return leaves, tokens[end][1] + 1


def test_only_import(path, span):
    """Edits moving one name of a `use` to a `#[cfg(test)]` import of its own, after the item: the
    name is removed as an unused one is, and the import added with its full path."""
    b = path.read_bytes()
    text = b.decode("utf-8")
    start, end = span["byte_start"], span["byte_end"]
    item = text.rfind("use ", 0, start)
    line_start = text.rfind("\n", 0, item) + 1
    if item < 0 or text[line_start:item].strip() not in ("", "pub", "pub(crate)"):
        sys.exit(f"swap: {path}:{span['line_start']}: an import used only by tests outside a plain `use` item")
    leaves, item_end = use_leaves(text, item)
    # The span is the name (in a group) or the whole path (`use a::b::C;`).
    found = [l for l in leaves if (l[1] <= start and end <= l[2]) or (start <= l[1] and l[2] <= end)]
    if len(found) != 1:
        sys.exit(f"swap: {path}:{span['line_start']}: cannot read the path of the import used only by tests")
    full = found[0][0]
    remove = unused_name(path, span)
    attr = text.rfind("\n", 0, max(line_start - 1, 0)) + 1
    if line_start > 0 and text[attr:line_start].strip() == "#[cfg(test)]":
        # Already an import of the tests only, and still unused: it goes, with its attribute.
        if remove["byte_start"] <= item and remove["byte_end"] >= item_end:
            return [(attr, remove["byte_end"], "")]
        return [(remove["byte_start"], remove["byte_end"], "")]
    if remove["byte_start"] <= item and remove["byte_end"] >= item_end:
        # The whole item goes: put the cfg on it instead.
        return [(line_start, line_start, "#[cfg(test)]\n")]
    return [(remove["byte_start"], remove["byte_end"], ""), (item_end, item_end, f"\n#[cfg(test)]\nuse {full};")]


def unused_name(path, span):
    """An edit removing an unused name of a `use` (as a rustfix suggestion would)."""
    b = path.read_bytes()
    start, end = span["byte_start"], span["byte_end"]
    line_start = b.rfind(b"\n", 0, start) + 1
    line_end = b.find(b"\n", end)
    line = b[line_start:line_end]
    if line.strip() == b"use " + b[start:end] + b";":
        return {"file_name": span["file_name"], "byte_start": line_start, "byte_end": line_end + 1, "suggested_replacement": ""}
    if b[end:end + 2] == b", ":
        end += 2
    elif b[start - 2:start] == b", ":
        start -= 2
    return {"file_name": span["file_name"], "byte_start": start, "byte_end": end, "suggested_replacement": ""}


def clean(crate, skel):
    """Removes what the swap left unused until `cargo check` of the crate warns about nothing."""
    removed = False
    for _ in range(40):
        r, warnings, lib_builds = cargo_warnings(package(crate), allow_stale=removed)
        reported = {}
        for d in warnings:
            primary = tuple((s["file_name"], s["line_start"], s["column_start"]) for s in d["spans"] if s["is_primary"])
            reported[((d.get("code") or {}).get("code"), primary)] = reported.get(((d.get("code") or {}).get("code"), primary), 0) + 1
        if r.returncode != 0 and not any(stale_import(d) for d in warnings):
            sys.exit(f"swap: cargo check failed:\n{r.stderr[-4000:]}")
        dead, edits, other = {}, {}, []
        seen = set()
        for d in warnings:
            code = (d.get("code") or {}).get("code")
            primary = [s for s in d["spans"] if s["is_primary"]]
            key = (code, tuple((s["file_name"], s["line_start"], s["column_start"]) for s in primary))
            if key in seen:
                continue
            seen.add(key)
            # Items, one or several in a message ("methods `a` and `b` are never used", "multiple
            # methods are never used"), and named fields never read (removed with their initializers).
            words = d["message"].split(" ")
            kinds = ("function", "method", "constant", "static", "struct", "enum", "type", "associated", "multiple", "field")
            if code == "dead_code" and words[0].rstrip("s") in kinds \
                    and ("never used" in d["message"] or "never constructed" in d["message"] or (words[0].startswith("field") and "never read" in d["message"])):
                if lib_builds > 1 and reported[key] < lib_builds and in_src(primary):
                    # Dead in the library, alive where its tests use it: removing it would break them.
                    sys.exit("swap: an item the swap left unused is still used by the crate's unit tests; "
                             "decide whether the tests or the item go:\n" + d["rendered"])
                for s in primary:
                    dead.setdefault(s["file_name"], set()).add(s["line_start"])
            elif stale_import(d):
                # The name goes from its `use`, as an unused import's does.
                for s in primary:
                    s2 = unused_name(STRATA / s["file_name"], s)
                    edits.setdefault(s2["file_name"], set()).add((s2["byte_start"], s2["byte_end"], s2["suggested_replacement"]))
            elif code == "unused_imports" and lib_builds > 1 and reported[key] < lib_builds and in_src(primary):
                # Unused in the library itself but used where some compilation of it uses it (a
                # `#[cfg(test)]` module, through `use super::*`): the name moves to a `#[cfg(test)]`
                # import of its own.
                for s in primary:
                    for e in test_only_import(STRATA / s["file_name"], s):
                        edits.setdefault(s["file_name"], set()).add(e)
            elif code in ("unused_imports", "unused_mut"):
                # unused_mut: a by-value parameter the Rust body changed, which the swapped body
                # passes on unchanged (`fn with(mut self, ..)`); the binding's `mut` goes.
                fixes = [s for c in d.get("children", []) for s in c.get("spans", []) if s.get("suggested_replacement") is not None]
                if not fixes and code == "unused_imports":
                    # No suggestion: drop the name with its separating comma, or the whole `use` line.
                    fixes = [unused_name(STRATA / s["file_name"], s) for s in primary]
                if not fixes:
                    other.append(d["rendered"])
                for s in fixes:
                    edits.setdefault(s["file_name"], set()).add((s["byte_start"], s["byte_end"], s["suggested_replacement"]))
            else:
                other.append(d["rendered"])
        if other:
            sys.exit("swap: the swapped crate has warnings the swap cannot remove:\n" + "\n".join(other[:20]))
        if not dead and not edits:
            return
        # One kind of edit a round: a removal shifts the lines and bytes the other kind was given at.
        # The `use` edits first: an unused import of a dead item must go before the item does, or the
        # crate no longer compiles (`use crate::query_plan::filter_access` once filter_access went).
        if edits:
            dead = {}
        for f, spans in edits.items():
            p = STRATA / f
            b = p.read_bytes()
            # Edits that overlap one already taken wait for the next round's diagnostics.
            taken = []
            for start, end, new in sorted(spans):
                if not taken or start >= taken[-1][1]:
                    taken.append((start, end, new))
            for start, end, new in reversed(taken):
                b = b[:start] + new.encode() + b[end:]
            p.write_bytes(b)
        for f, lines in dead.items():
            run([skel, "--remove-items", STRATA / f, *sorted(lines)])
            removed = True
        rustfmt(sorted({STRATA / f for f in list(dead) + list(edits)}))
    sys.exit("swap: unused items remain after 40 rounds")


# A pass of the swap removes the Rust it left unused (clean), and that can leave a function with no Rust
# caller, which rule boundary-at-the-edge then lets swap: World::search swapped made
# world::SnapshotSource::candidates dead, and with it search::candidates_in swaps. The swap repeats until
# a pass changes nothing, so its output is a fixed point and --check (one pass) agrees with it.
MAX_PASSES = 8


def swap_pass(crate, nl, emit, check_only):
    """One pass: plan, emit, bridge and rewrite from the committed sources; the files that differ. With
    check_only it writes nothing; otherwise it writes them and removes what the swap left unused."""
    crate_dir = STRATA / CRATES[crate][0]
    target = STRATA / "noema" / "generated" / "rust" / crate
    with tempfile.TemporaryDirectory() as td:
        scratch = pathlib.Path(td)
        plan, emitted, bridge, rewritten = build(crate, nl, emit, scratch)
        stale = [f"noema/generated/rust/{crate}/{p}" for p in same_tree(emitted, target)]
        bridge_at = crate_dir / "src" / "nm_bridge.rs"
        if not bridge_at.exists() or not filecmp.cmp(bridge, bridge_at, shallow=False):
            stale.append(str(bridge_at.relative_to(STRATA)))
        # The crate root declares the bridge module.
        lib = rewritten / "src" / "lib.rs"
        if not lib.exists():
            lib.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(crate_dir / "src" / "lib.rs", lib)
        lib.write_text(with_bridge_mod(lib.read_text(encoding="utf-8")), encoding="utf-8")
        for p in sorted(rewritten.rglob("*.rs")):
            at = crate_dir / p.relative_to(rewritten)
            if not filecmp.cmp(p, at, shallow=False):
                stale.append(str(at.relative_to(STRATA)))
        manifest = STRATA / "Cargo.toml"
        new_manifest = with_profile(manifest.read_text(), profile_block(crate, emitted))
        if new_manifest != manifest.read_text():
            stale.append("Cargo.toml")
        print(f"swap {crate}: {len(plan['exports'])} functions swapped, {len(plan['kept'])} public functions stay Rust")
        if check_only or not stale:
            return stale
        if target.exists():
            shutil.rmtree(target)
        shutil.copytree(emitted, target)
        shutil.copyfile(bridge, bridge_at)
        manifest.write_text(new_manifest)
        for p in sorted(rewritten.rglob("*.rs")):
            shutil.copyfile(p, crate_dir / p.relative_to(rewritten))
        clean(crate, skeleton_bin())
        print(f"written: {len(stale)} files changed")
        return stale


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("crate", choices=sorted(CRATES))
    ap.add_argument("--check", action="store_true", help="fail if the committed swap is stale; write nothing")
    ap.add_argument("--noema-lang", dest="nl")
    ap.add_argument("--emit")
    args = ap.parse_args(argv)
    nl = tool(args.nl, "NOEMA_LANG", "noema-lang")
    emit = tool(args.emit, "NOEMA_EMIT", "noema-emit-app")
    if args.check:
        stale = swap_pass(args.crate, nl, emit, True)
        if stale:
            print("STALE: " + ", ".join(stale[:20]) + (" .." if len(stale) > 20 else ""))
            print("run: python3 noema/core/swap.py " + args.crate)
            return 1
        print("PASS: the committed swap is current")
        return 0
    for _ in range(MAX_PASSES):
        if not swap_pass(args.crate, nl, emit, False):
            print(f"swap {args.crate}: a fixed point (a further pass changes nothing)")
            return 0
    sys.exit(f"swap {args.crate}: no fixed point after {MAX_PASSES} passes")


if __name__ == "__main__":
    sys.exit(main())
