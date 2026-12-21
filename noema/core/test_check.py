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


class NoemaRevision(unittest.TestCase):
    """check.noema_build_problem: a Noema binary is used only when it is a build of the pinned revision."""

    def setUp(self):
        import os
        import subprocess
        import tempfile
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "noema"
        (self.root / ".lake" / "build" / "bin").mkdir(parents=True)
        (self.root / "Main.lean").write_text("def main := 1\n")
        env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t",
                   GIT_COMMITTER_EMAIL="t@t")
        git = lambda *a: subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True,
                                        text=True, env=env).stdout.strip()
        git("init", "-q")
        git("add", "Main.lean")
        git("commit", "-q", "-m", "one")
        self.rev = git("rev-parse", "HEAD")
        self.binary = self.root / ".lake" / "build" / "bin" / "noema-lang"
        self.binary.write_text("")
        os.utime(self.root / "Main.lean", (1, 1))

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_build_of_the_pinned_revision_passes(self):
        self.assertIsNone(check.noema_build_problem(self.binary, self.rev))

    def test_another_revision_is_refused(self):
        problem = check.noema_build_problem(self.binary, "0" * 40)
        self.assertIn("not the pinned 000000000000", problem)

    def test_a_changed_source_is_refused(self):
        (self.root / "Main.lean").write_text("def main := 2\n")
        self.assertIn("changed Noema sources", check.noema_build_problem(self.binary, self.rev))

    def test_a_binary_older_than_a_source_is_refused(self):
        import os
        os.utime(self.binary, (0, 0))
        self.assertIn("older than 1 of its checkout's sources", check.noema_build_problem(self.binary, self.rev, lake=""))

    def lake_says(self, code):
        """A lakefile naming the binary, and a stand-in `lake` that answers `code` to --no-build."""
        import os
        (self.root / "lakefile.lean").write_text(
            'lean_exe other where\n  exeName := "noema-other"\n\n'
            'lean_exe noemalang where\n  exeName := "noema-lang"\n  root := `Main\n')
        lake = pathlib.Path(self.tmp.name) / "lake"
        lake.write_text(f'#!/bin/sh\n[ "$1 $2 $3" = "build noemalang --no-build" ] || exit 9\nexit {code}\n')
        os.chmod(lake, 0o755)
        return str(lake)

    def test_a_binary_lake_calls_current_passes_though_a_source_is_newer(self):
        # Noema #30 changed the emitter's sources, not noema-lang's: the old noema-lang is current.
        import os
        os.utime(self.binary, (0, 0))
        self.assertIsNone(check.noema_build_problem(self.binary, self.rev, lake=self.lake_says(0)))

    def test_a_binary_lake_calls_stale_is_refused(self):
        problem = check.noema_build_problem(self.binary, self.rev, lake=self.lake_says(1))
        self.assertIn("Lake reports", problem)
        self.assertIn("lake build noemalang", problem)

    def test_without_lake_a_binary_older_than_a_source_is_refused(self):
        import os
        self.lake_says(0)
        os.utime(self.binary, (0, 0))
        self.assertIn("older than", check.noema_build_problem(self.binary, self.rev, lake=""))

    def test_a_binary_outside_a_checkout_is_refused(self):
        other = pathlib.Path(self.tmp.name) / "noema-lang"
        other.write_text("")
        self.assertIn("cannot be read", check.noema_build_problem(other, self.rev))

    def test_the_pin_is_one_full_commit_id(self):
        import re
        self.assertRegex(check.pinned_noema_rev(), re.compile(r"^[0-9a-f]{40}$"))


class SortsByInsertion(unittest.TestCase):
    def test_a_set_built_with_a_written_comparator_is_refused(self):
        text = ("$page(Rs) := app(ref(std.set.elements, [adt(strata.types.Record, [])]), app(app(ref(std.set.of_array, "
                "[adt(strata.types.Record, [])]), fn(_, A, adt(strata.types.Record, []), [], arrow(adt(strata.types.Record, []), "
                "[], ordering), fn(_, B, adt(strata.types.Record, []), [], ordering, lit(unit)))), Rs)).\n")
        found = check.sorts_by_insertion("query_plan.nl", text)
        self.assertEqual(len(found), 1)
        self.assertIn("std.array.sort", found[0])

    def test_a_set_of_a_type_with_its_order_passes(self):
        text = "$ids(Xs) := app(app(ref(std.set.of_array, [str]), cmp(str)), Xs).\n"
        self.assertEqual(check.sorts_by_insertion("rules.nl", text), [])


if __name__ == "__main__":
    unittest.main()
