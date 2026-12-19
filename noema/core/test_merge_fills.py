import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from merge_fills import merge

BASE = """type $T :: A() | B().
def $f :: arrow(int, [], int).
$f(X) := hole(int, "f").
def $g :: arrow(int, [], int).
$g(X) := hole(int, "g").
"""


class MergeFills(unittest.TestCase):
    def test_neighbouring_fills_from_two_branches_merge(self):
        one = BASE.replace('$f(X) := hole(int, "f").', "$f(X) := X.")
        two = BASE.replace('$g(X) := hole(int, "g").', "$g(1) := 2.\n$g(X) := X.")
        text, taken = merge(BASE, BASE, {"one": one, "two": two})
        self.assertIn("$f(X) := X.\n", text)
        self.assertIn("$g(1) := 2.\n$g(X) := X.\n", text)
        self.assertEqual(taken, {"one": ["f"], "two": ["g"]})

    def test_one_definition_filled_two_ways_is_refused(self):
        one = BASE.replace('$f(X) := hole(int, "f").', "$f(X) := X.")
        two = BASE.replace('$f(X) := hole(int, "f").', "$f(X) := 0.")
        with self.assertRaises(ValueError):
            merge(BASE, BASE, {"one": one, "two": two})

    def test_a_change_outside_equations_is_refused(self):
        one = BASE.replace("A() | B()", "A() | C()")
        with self.assertRaises(ValueError):
            merge(BASE, BASE, {"one": one})

    def test_a_fill_already_in_the_working_tree_is_kept(self):
        cur = BASE.replace('$f(X) := hole(int, "f").', "$f(X) := X.")
        two = BASE.replace('$g(X) := hole(int, "g").', "$g(X) := 1.")
        text, _ = merge(BASE, cur, {"two": two})
        self.assertIn("$f(X) := X.\n", text)
        self.assertIn("$g(X) := 1.\n", text)


if __name__ == "__main__":
    unittest.main()
