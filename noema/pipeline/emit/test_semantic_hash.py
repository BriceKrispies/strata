"""The emitter suite writes no semantic hash it was not given (semantic_hash.py).

A fixed default hash once stood in ten modules; it stopped naming the specification at the first
change after it was written. These tests refuse that class of defect: the placeholder cannot be
formatted into a header, and no module of the suite holds a literal hash.
"""
import pathlib
import re
import unittest

from emit.semantic_hash import MISSING, MissingSpecHash
from emit.fns import functions_emitter

HERE = pathlib.Path(__file__).resolve().parent
HASH = re.compile(r"""["'][0-9a-f]{14}["']""")


class NoDefaultHash(unittest.TestCase):
    def test_missing_refuses_formatting(self):
        with self.assertRaises(MissingSpecHash):
            f"{MISSING}"
        with self.assertRaises(MissingSpecHash):
            str(MISSING)

    def test_a_header_without_a_hash_is_refused(self):
        with self.assertRaises(MissingSpecHash):
            functions_emitter.contract_header()
        self.assertIn("(semantic hash 0123456789abcd)", functions_emitter.contract_header("0123456789abcd"))

    def test_no_module_holds_a_literal_hash(self):
        found = []
        for path in sorted(HERE.rglob("*.py")):
            if path.name.startswith("test_"):
                continue
            for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                if "semantic hash" in line.lower() or "spec_hash" in line.lower():
                    if HASH.search(line):
                        found.append(f"{path.relative_to(HERE)}:{n}: {line.strip()}")
        self.assertEqual(found, [], "a literal semantic hash in the emitter suite")


if __name__ == "__main__":
    unittest.main()
