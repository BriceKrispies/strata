#!/usr/bin/env python3
"""Negative tests of check_parity_surfaces.py: a seeded change to a fact
in a copy of noema/spec must make the parity check fail and name the
files that fact reaches. Standard library only.

    python3 noema/pipeline/emit/test_check_parity_surfaces.py
"""
import pathlib
import shutil
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import importlib  # noqa: E402

parity = importlib.import_module(HERE.name + ".check_parity_surfaces")
SPEC = HERE.parents[1] / "spec"


class SeededFacts(unittest.TestCase):
    def seeded(self, fragment, old, new):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        spec = pathlib.Path(tmp.name) / "spec"
        shutil.copytree(SPEC, spec)
        path = spec / fragment
        text = path.read_text(encoding="utf-8")
        self.assertEqual(text.count(old), 1, f"seed {old!r} must occur once in {fragment}")
        path.write_text(text.replace(old, new), encoding="utf-8", newline="\n")
        return spec

    def test_unchanged_spec_passes_for_the_seeded_areas(self):
        self.assertEqual(parity.check(["deploy", "tokens"]), [])

    def test_deploy_port_change_fails(self):
        spec = self.seeded("21-deploy.nl", "lit(u16(4101))", "lit(u16(4102))")
        problems = [p for _a, p in parity.check(["deploy"], spec_dir=spec)]
        self.assertIn("differs: deploy/compose.yaml", problems)
        self.assertIn("differs: deploy/kubernetes/tenant/runtime.yaml", problems)

    def test_missing_deploy_fragment_fails(self):
        spec = self.seeded("21-deploy.nl", "lit(u16(4101))", "lit(u16(4101))")
        (spec / "21-deploy.nl").unlink()
        problems = [p for _a, p in parity.check(["deploy"], spec_dir=spec)]
        self.assertTrue(any(p.startswith("REFUSAL [deploy] DEPLOY-PROFILE") for p in problems), problems)
        self.assertIn("committed but not written: deploy/compose.yaml", problems)

    def test_token_source_change_fails(self):
        spec = self.seeded("16-satellite-tokens.nl", '"specifications/ui-catalogue.jsonc"', '"specifications/ui.jsonc"')
        problems = [p for _a, p in parity.check(["tokens"], spec_dir=spec)]
        self.assertIn("differs: web/src/styles/generated/tokens-neutral.css", problems)

    def test_bundle_path_change_fails(self):
        spec = self.seeded("19-satellite-products.nl", "expected/thread.bundle.json", "expected/thread2.bundle.json")
        problems = [p for _a, p in parity.check(["bundle"], spec_dir=spec)]
        self.assertIn("written but not committed: crates/spec-compiler/tests/fixtures/products/expected/thread2.bundle.json", problems)
        self.assertIn("committed but not written: crates/spec-compiler/tests/fixtures/products/expected/thread.bundle.json", problems)


if __name__ == "__main__":
    unittest.main()
