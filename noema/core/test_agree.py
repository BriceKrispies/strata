"""Tests for agree.py's literal writing (WG-7256).

The wave-1 gate first wrote 128-bit literals with one argument, so every case
file that touched an i128 was refused and a whole module read as failing.
The kernel's 128-bit literal takes two 64-bit words, low word first.

Run: python3 -m unittest noema/core/test_agree.py
"""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import agree  # noqa: E402


def lit(text, ty):
    return agree.read(text, agree.parse_ty(ty), agree.Builder(agree.Types([])))


class IntLiterals(unittest.TestCase):
    def test_128_bit_literals_are_two_words_low_first(self):
        self.assertEqual(lit("7", "u128"), "lit(u128(7, 0))")
        self.assertEqual(lit(str(1 << 64), "u128"), "lit(u128(0, 1))")
        m = (1 << 64) - 1
        self.assertEqual(lit("-5", "i128"), f"lit(i128({m - 4}, {m}))")
        self.assertEqual(lit(str((1 << 127) - 1), "i128"), f"lit(i128({m}, {(1 << 63) - 1}))")

    def test_narrow_literals_are_one_twos_complement_word(self):
        self.assertEqual(lit("-1", "i64"), f"lit(i64({(1 << 64) - 1}))")
        self.assertEqual(lit("200", "u8"), "lit(u8(200))")


class StringLiterals(unittest.TestCase):
    def test_control_characters_use_noemas_escapes(self):
        # Noema reads \" \\ \n \r \t \xHH and nothing else (Noema/Lang/Term.lean); a \u{..}
        # escape made the whole agreement run unreadable in wave 4.
        self.assertEqual(agree.nl_str("a\x01\r\x7f\"\\\n\t"), '"a\\x01\\r\\x7f\\"\\\\\\n\\t"')


if __name__ == "__main__":
    unittest.main()


class JsonDebug(unittest.TestCase):
    """serde_json::Value's Debug: `Array [..]` and `Object {"k": v}`, nested in each other and in a struct."""

    def test_an_array_inside_an_object_and_a_struct(self):
        v = agree.DebugParser('X { f: Array [Object {"id": String("x")}], g: Object {} }').parse()
        self.assertEqual(v[0], "struct")
        f = dict(v[2])["f"]
        self.assertEqual(f[:2], ("named", "Array"))
        self.assertEqual(f[2][0][0], "list")

    def test_an_empty_array(self):
        self.assertEqual(agree.DebugParser("Array []").parse(), ("named", "Array", [("list", [])]))


class MissingEquality(unittest.TestCase):
    """A compared type whose Rust declaration has no PartialEq gets its equality derived in the case
    module, with every field type that lacks one (a `derive` may come before the types it needs); std
    and derived types are left out."""

    def test_derives_what_lacks_eq(self):
        import tempfile
        with tempfile.TemporaryDirectory() as td:
            f = pathlib.Path(td) / "m.nl"
            f.write_text(
                "module strata.x.m.\n"
                "type $Inner :: Inner(a: str).\n"
                "type $Kept :: Kept(b: int).\n"
                "derive $Kept :: [eq].\n"
                "type $Outer :: Outer(i: option(adt(strata.x.m.Inner, [])), k: adt(strata.x.m.Kept, [])).\n",
                encoding="utf-8",
            )
            types = agree.Types([f])
            res = agree.parse_ty("adt(strata.types.Result, [adt(strata.x.m.Outer, []), str])")
            self.assertEqual(agree.missing_eq(res, types, []), ["strata.x.m.Outer", "strata.x.m.Inner"])
