"""Tests for speed.py's comparison of a run with the record."""
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import speed  # noqa: E402

RECORD = {"binaries": {"kernel_it": {"seconds": 40.0, "tests": {"a": 0.1, "b": 10.0}}}}


class Compare(unittest.TestCase):
    def test_within_the_bound_passes(self):
        run = {"kernel_it": ({"a": ("ok", 1.0), "b": ("ok", 30.0)}, 45.0)}
        self.assertEqual(speed.compare(RECORD, run, 3, 1, 90), [])

    def test_a_test_past_the_bound_is_named_with_both_times(self):
        run = {"kernel_it": ({"a": ("ok", 0.2), "b": ("ok", 62.0)}, 70.0)}
        (line,) = speed.compare(RECORD, run, 3, 1, 90)
        self.assertTrue(line.startswith("SLOW kernel_it b: 62.00 s against 10.00 s"), line)

    def test_a_binary_past_its_cap_fails(self):
        run = {"kernel_it": ({"a": ("ok", 0.2)}, 106.0)}
        self.assertIn("BINARY kernel_it: 106.0 s, over the 90 s binary cap", speed.compare(RECORD, run, 3, 1, 90))

    def test_a_failed_or_unrecorded_test_is_reported(self):
        run = {"kernel_it": ({"a": ("FAILED", 0.2), "c": ("ok", 0.1)}, 1.0)}
        out = speed.compare(RECORD, run, 3, 1, 90)
        self.assertIn("FAILED kernel_it a", out)
        self.assertTrue(any(l.startswith("UNRECORDED kernel_it c") for l in out))


if __name__ == "__main__":
    unittest.main()
