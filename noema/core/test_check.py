"""Tests for check.py's reading of noema-lang output."""
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check  # noqa: E402

OUT = """6691 objects (defn 2625, note 3912, type 154)
  strata.kernel.a.f [hole:crates/kernel/src/a.rs:3]
  [("strata.kernel.transition.create_record",
    Noema.Check.Diag.mismatch
      std.Map[strata.types.FieldId[], strata.types.FieldDef[]]
      std.Map[strata.types.FieldId[], strata.types.Value[]]
      "function argument")]
requiredProps (0):
kernel preview: 1 problems; obligations 0:
"""


class Diagnostics(unittest.TestCase):
    def test_a_type_error_names_its_definition_and_types(self):
        d = check.diagnostics(OUT)
        self.assertEqual(d[0], '  [("strata.kernel.transition.create_record",')
        self.assertIn("      std.Map[strata.types.FieldId[], strata.types.Value[]]", d)
        self.assertFalse(any("[hole:" in line for line in d))


if __name__ == "__main__":
    unittest.main()
