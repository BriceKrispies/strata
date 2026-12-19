"""Tests for reskeleton.py: a new skeleton reaches unfilled holes and never overwrites a fill."""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import reskeleton  # noqa: E402

OLD = """module m.

def $f :: arrow(bool, [], bool).
$f(X) := hole(bool, "a.rs:1").
note $f :: doc("f").

def $g :: arrow(bool, [], bool).
$g(X) := case(X,
  [[] => lit(bool(true))]).
note $g :: doc("g").
"""

NEW = """module m.

def $f :: arrow(adt(T, []), [], bool).
$f(A()) := lit(bool(true)).
$f(B()) := lit(bool(false)).
note $f :: doc("f, new").

def $g :: arrow(bool, [], bool).
$g(X) := hole(bool, "a.rs:5").
note $g :: doc("g, new").
"""


class Merge(unittest.TestCase):
    def test_new_rule_reaches_unfilled_and_fill_is_kept(self):
        text, kept = reskeleton.merge(OLD, NEW)
        self.assertEqual(kept, ["g"])
        self.assertIn("$f(A()) := lit(bool(true)).\n$f(B()) := lit(bool(false)).", text)
        self.assertIn("$g(X) := case(X,\n  [[] => lit(bool(true))]).", text)
        self.assertNotIn('hole(bool, "a.rs:5")', text)
        self.assertIn('note $g :: doc("g, new")', text)

    def test_partly_filled_split_is_kept(self):
        old = NEW.replace('$f(B()) := lit(bool(false)).', '$f(B()) := hole(bool, "x").')
        text, kept = reskeleton.merge(old, NEW.replace("lit(bool(true)).\n$f(B())", 'hole(bool, "y").\n$f(B())'))
        self.assertIn("f", kept)
        self.assertIn("$f(A()) := lit(bool(true)).", text)

    def test_fill_missing_from_new_skeleton_is_refused(self):
        with self.assertRaises(ValueError):
            reskeleton.merge(OLD, NEW.replace("$g(X) :=", "$h(X) :="))

    def test_a_generated_file_without_holes_is_taken_whole(self):
        # json.nl once came out at 3.6 GB; the fixed generator's version must replace it, not merge
        # with it as if its definitions were fills.
        import tempfile
        with tempfile.TemporaryDirectory() as td:
            td = pathlib.Path(td)
            src, dst = td / "new", reskeleton.HERE / "_test_crate"
            src.mkdir()
            dst.mkdir()
            try:
                (dst / "gen.nl").write_text("module g.\n\ndef $a :: str.\n$a := lit(str(\"old\")).\n")
                (src / "gen.nl").write_text("module g.\n\ndef $a :: str.\n$a := lit(str(\"new\")).\n")
                self.assertEqual(reskeleton.main(["_test_crate", "--from", str(src)]), 0)
                self.assertIn('"new"', (dst / "gen.nl").read_text())
            finally:
                for f in dst.glob("*"):
                    f.unlink()
                dst.rmdir()

    def test_statements_round_trip(self):
        self.assertEqual("".join(s[2] for s in reskeleton.statements(OLD)), OLD)


if __name__ == "__main__":
    unittest.main()
