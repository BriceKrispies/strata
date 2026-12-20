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




class QuotedVariables(unittest.TestCase):
    def test_a_variable_written_as_text_is_refused(self):
        text = '$reverse(Self, Step) := prim(strAppend, [lit(str("step ")), lit(str("Step"))]).\n'
        found = check.quoted_variables("operations.nl", text)
        self.assertEqual(len(found), 1)
        self.assertIn('"Step"', found[0])

    def test_the_variable_itself_passes(self):
        text = '$reverse(Self, Step) := prim(strAppend, [lit(str("step ")), Step]).\n'
        self.assertEqual(check.quoted_variables("operations.nl", text), [])

    def test_a_text_s_last_byte_taken_as_a_text_is_refused(self):
        bad = '$f(S) := prim(strEq, [prim(strSlice, [S, prim(intSub, [N1, lit(int(1))]), lit(int(1))]), lit(str("x"))]).\n'
        self.assertEqual(len(check.last_byte_slices("lean_diff.nl", bad)), 1)
        ok = '$f(S) := app(app(ref(std.str.ends_with), S), lit(str("x"))).\n'
        self.assertEqual(check.last_byte_slices("lean_diff.nl", ok), [])

    def test_constructor_names_and_paths_are_not_variables(self):
        text = "$agents.Gate(Pass()) := lit(str(\"Pass\")).\n" \
               "$f(X) := case(X, [[] => con(strata.types.Uuid, [], 'Uuid', [lit(str(\"Uuid\"))])]).\n"
        self.assertEqual(check.quoted_variables("debug.nl", text), [])


class Dependencies(unittest.TestCase):
    def test_a_dependent_crate_is_checked_with_its_dependencies(self):
        files = check.dependency_files("protocol")
        dirs = {f.parent.name for f in files}
        self.assertEqual(dirs, {"kernel", "substrate"})
        self.assertIn("transition.nl", {f.name for f in files})

    def test_the_kernel_has_no_dependency(self):
        self.assertEqual(check.dependency_files("kernel"), [])

if __name__ == "__main__":
    unittest.main()
