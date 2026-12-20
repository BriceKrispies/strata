#!/usr/bin/env python3
"""Negative tests for check_parity.py: a seeded change to one fact of a
spec fragment must make the parity gate fail and name the file it
changes. Each case copies noema/spec to a temporary directory, edits one
fact there and runs the gate on the copy; the real fragments are never
touched.

    python3 noema/pipeline/emit/test_check_parity.py

Python standard library only (unittest). Each case regenerates the
generate area, about 40 s.
"""

import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
SPEC = HERE.parents[1] / "spec"
GATE = HERE / "check_parity.py"

# (fragment, fact as written, seeded fact, committed file it must break)
SEEDS = [
    # a type another generated module declares (the rule language's Shape) must stay out of types.rs
    # (its `declared_by` fact is typed data in 26-types.nl since WG-7255)
    ("26-types.nl",
     """[str], 'Some', [lit(str("language tenant-rule-language"))])]).""",
     """[str], 'None', [])]).""",
     "crates/model-core/src/types.rs"),
    # a validation message in the typed boundary data
    ("12-boundarydata.nl",
     'lit(str("Enter your name and password."))',
     'lit(str("Enter your name and passphrase."))',
     "crates/model/contracts/src/validations.rs"),
    # a record's name in the typed sections added for WG-7252
    ("20-spec-sections.nl",
     'lit(str("rec-tenant")), lit(str("Tenant")), lit(str("control-plane"))',
     'lit(str("rec-tenant")), lit(str("Tenant account")), lit(str("control-plane"))',
     "crates/model/records/src/records.rs"),
    # a function's body-language source (24-function-source.nl, the input of the function renderer)
    ("24-function-source.nl",
     'lit(str("fold(r in sortBy(r in items, r), acc = [], if any(a in acc, a == r) then acc else concat(acc, [r]))"))',
     'lit(str("fold(r in sortBy(r in items, r), acc = [], if any(a in acc, a != r) then acc else concat(acc, [r]))"))',
     "crates/model-core/src/functions.rs"),
]


def run_gate(spec_dir):
    return subprocess.run([sys.executable, str(GATE), "--spec-dir", str(spec_dir)],
                          capture_output=True, text=True)


class SeededFactFails(unittest.TestCase):
    def test_seeds(self):
        for fragment, fact, seeded, broken in SEEDS:
            with self.subTest(fragment=fragment, broken=broken):
                with tempfile.TemporaryDirectory(prefix="parity-seed-") as tmp:
                    spec = pathlib.Path(tmp) / "spec"
                    shutil.copytree(SPEC, spec)
                    path = spec / fragment
                    text = path.read_text(encoding="utf-8")
                    self.assertIn(fact, text, f"seed fact not found in {fragment}")
                    path.write_text(text.replace(fact, seeded, 1), encoding="utf-8", newline="\n")
                    p = run_gate(spec)
                self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
                self.assertIn(f"differs: {broken}", p.stderr)


if __name__ == "__main__":
    unittest.main()
