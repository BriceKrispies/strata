#!/usr/bin/env python3
"""The speed gate of a swapped crate (docs/design/noema-swap-in.md, "Translation speed").

    python3 noema/core/speed.py kernel --record     # record the crate's per-test times as they are now
    python3 noema/core/speed.py kernel              # compare against the record, fail past the bound
    python3 noema/core/speed.py kernel --test query_plan::   # only the tests whose names hold this text

A translation that is correct can still be much slower than the Rust it replaces (a fixpoint run for a
fixed number of passes, a sort by repeated insertion, a deque popped by copying the rest of the page).
The agreement check (agree.py) cannot see that, and the crate's tests only see it once a test times
out. This gate makes the hold criterion of noema/core/<crate>/held.json a check:

1. `--record` runs every test binary of the crate (`cargo test -p <package> --no-run`, then each
   binary with libtest's `--report-time`, as `cargo test` runs them: the crate directory as working
   directory, its default test threads) and writes noema/core/<crate>/test-times.json: each test's
   seconds and each binary's. Record it with the committed swap, where every slow translation is held.
2. Without `--record` it runs the same binaries and compares: a test fails when it takes more than
   `bound` times its recorded time plus `floor` seconds (the record's, 3 and 1 by default: the
   hold criterion's three times, with a floor for the noise of short tests on a shared machine), and a
   binary fails when it takes longer than `binaryCapSeconds` of scripts/test-tiers.json. A test that
   fails, or that the record does not hold, is reported too.

To try lifting a hold: record, remove the entry from held.json, `swap.py <crate>`, then run this.
Every failure names the test and both times, so a slow translation is found the first time its
entry is swapped, not when a test binary passes its cap. Standard library only.
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
STRATA = HERE.parents[1]
sys.path.insert(0, str(HERE))
import swap  # noqa: E402  (the crates and their packages)

DEFAULT_BOUND = 3.0
DEFAULT_FLOOR = 1.0
_TIMED = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)(?: <([0-9.]+)s>)?")


def binaries(crate):
    """The crate's test executables, built if needed: (target name, path)."""
    r = subprocess.run(["cargo", "test", "-p", swap.package(crate), "-j", "2", "--no-run", "--message-format=json"],
                       cwd=STRATA, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"speed: cargo test --no-run failed:\n{r.stderr[-4000:]}")
    found = []
    for line in r.stdout.splitlines():
        try:
            m = json.loads(line)
        except json.JSONDecodeError:
            continue
        if m.get("reason") == "compiler-artifact" and m.get("executable") and m.get("profile", {}).get("test"):
            found.append((m["target"]["name"], m["executable"]))
    return sorted(set(found))


def run_binary(path, crate, test_filter):
    """Each test's (outcome, seconds) and the binary's wall time."""
    env = dict(os.environ, RUSTC_BOOTSTRAP="1")  # libtest's --report-time is unstable: allowed at run time only
    cmd = [path, "-Z", "unstable-options", "--report-time"] + ([test_filter] if test_filter else [])
    start = time.monotonic()
    r = subprocess.run(cmd, cwd=STRATA / swap.CRATES[crate][0], capture_output=True, text=True, env=env)
    wall = time.monotonic() - start
    tests = {}
    for line in r.stdout.splitlines():
        m = _TIMED.match(line)
        if m and m.group(2) != "ignored":
            tests[m.group(1)] = (m.group(2), float(m.group(3)) if m.group(3) else 0.0)
    return tests, wall


def binary_cap():
    return json.loads((STRATA / "scripts" / "test-tiers.json").read_text())["binaryCapSeconds"]


def compare(record, measured, bound, floor, cap):
    """The failures of `measured` ({binary: (tests, wall)}) against `record`, one line each."""
    out = []
    for target, (tests, wall) in sorted(measured.items()):
        if wall > cap:
            out.append(f"BINARY {target}: {wall:.1f} s, over the {cap} s binary cap")
        held = record.get("binaries", {}).get(target, {}).get("tests", {})
        for name, (outcome, secs) in sorted(tests.items()):
            if outcome != "ok":
                out.append(f"FAILED {target} {name}")
                continue
            if name not in held:
                out.append(f"UNRECORDED {target} {name}: {secs:.2f} s (record again)")
                continue
            limit = bound * held[name] + floor
            if secs > limit:
                out.append(f"SLOW {target} {name}: {secs:.2f} s against {held[name]:.2f} s recorded "
                           f"({secs / max(held[name], 1e-3):.1f} times; the bound is {bound:g} times + {floor:g} s)")
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("crate", choices=sorted(swap.CRATES))
    ap.add_argument("--record", action="store_true", help="write noema/core/<crate>/test-times.json")
    ap.add_argument("--test", help="only the tests whose names hold this text")
    args = ap.parse_args(argv)
    times_file = HERE / args.crate / "test-times.json"
    measured = {}
    for target, path in binaries(args.crate):
        tests, wall = run_binary(path, args.crate, args.test)
        measured[target] = (tests, wall)
        print(f"{target}: {len(tests)} tests, {wall:.1f} s")
    if args.record:
        if args.test:
            sys.exit("speed: --record records every test; drop --test")
        failed = [f"{t} {n}" for t, (tests, _) in measured.items() for n, (o, _) in tests.items() if o != "ok"]
        if failed:
            sys.exit("speed: not recorded, tests failed: " + ", ".join(failed[:10]))
        rev = subprocess.run(["git", "rev-parse", "HEAD"], cwd=STRATA, capture_output=True, text=True).stdout.strip()
        times_file.write_text(json.dumps({
            "description": "Per-test seconds of the crate's test binaries with the committed swap (noema/core/speed.py "
                           "--record): the base the speed gate compares a swap with. Debug build, libtest --report-time, "
                           "on the machine named; record again after a change of machine or of the held entries.",
            "recorded": datetime.date.today().isoformat(),
            "revision": rev,
            "machine": f"{os.uname().nodename}, {os.cpu_count()} cores",
            "bound": DEFAULT_BOUND,
            "floor": DEFAULT_FLOOR,
            "binaries": {t: {"seconds": round(w, 2), "tests": {n: s for n, (_, s) in sorted(tests.items())}}
                         for t, (tests, w) in sorted(measured.items())},
        }, indent=2) + "\n", encoding="utf-8")
        print(f"recorded {times_file.relative_to(STRATA)}")
        return 0
    if not times_file.exists():
        sys.exit(f"speed: no record {times_file.relative_to(STRATA)}; run with --record first")
    record = json.loads(times_file.read_text(encoding="utf-8"))
    problems = compare(record, measured, record.get("bound", DEFAULT_BOUND), record.get("floor", DEFAULT_FLOOR),
                       binary_cap())
    for line in problems:
        print(line)
    print(f"speed {args.crate}: {'FAIL' if problems else 'PASS'}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
