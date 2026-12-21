"""Tests for swap.py: the root manifest builds every emitted crate optimised, like every dependency, and
swap.py's passes reach a fixed point."""
import pathlib
import re
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import swap  # noqa: E402

ANCHOR = "[profile.dev.package.strata-spec-parts]\nopt-level = 1\n"


def emitted_profiles(manifest):
    """The emitted crates the manifest gives a profile of their own: {name: its lines}."""
    prefixes = {q for _, _, p in swap.CRATES.values() for q in (p, p + "p")}  # each crate's, and the planted emission's
    out = {}
    for m in re.finditer(r"^\[profile\.[a-z]+\.package\.\"?([A-Za-z0-9_-]+)\"?\]\n((?:[a-z-]+ = .*\n)*)", manifest, re.M):
        if m.group(1).split("_")[0] in prefixes:
            out[m.group(1)] = m.group(2)
    return out


class Profile(unittest.TestCase):
    def test_the_manifest_gives_no_emitted_crate_a_profile_of_its_own(self):
        """The root manifest gives no Noema-emitted crate a profile of its own: they build under
        `[profile.dev.package."*"]`, optimised, with the profile's debug information. The manifest before
        Noema PR #29 (205 entries at opt-level 0, without debug information) fails this, and so does the
        one from #29 to #31 (nms_strata_substrate_subscribe at opt-level 0, STOPGAP UNOPTIMISED;
        docs/design/noema-swap-in.md, "Adopting Noema #31")."""
        manifest = (swap.STRATA / "Cargo.toml").read_text(encoding="utf-8")
        self.assertEqual(emitted_profiles(manifest), {})
        star = re.search(r"^\[profile\.dev\.package\.\"\*\"\]\nopt-level = (\d)", manifest, re.M)
        self.assertIsNotNone(star)
        self.assertGreaterEqual(int(star.group(1)), 2)

    def test_a_profile_of_an_emitted_crate_is_seen(self):
        """The check is not vacuous: a manifest with the old stopgap's lines is refused."""
        seeded = ANCHOR + "\n[profile.dev.package.nms_strata_substrate_subscribe]\nopt-level = 0\n"
        self.assertEqual(emitted_profiles(seeded), {"nms_strata_substrate_subscribe": "opt-level = 0\n"})
        self.assertEqual(emitted_profiles(ANCHOR + "\n[profile.dev.package.ml-dsa]\nopt-level = 0\n"), {})


class FixedPoint(unittest.TestCase):
    """swap.main repeats a pass until one changes nothing: a pass's cleanup can leave a function with no
    Rust caller (World::search swapped left search::candidates_in uncalled), which the next pass swaps."""

    def run_main(self, results, *args):
        calls = []

        def fake_pass(crate, nl, emit, check_only):
            calls.append(check_only)
            return results[len(calls) - 1] if len(calls) <= len(results) else ["x.rs"]

        saved = swap.swap_pass, swap.tool
        swap.swap_pass, swap.tool = fake_pass, (lambda *a: "noema")
        try:
            return swap.main(["kernel", *args]), calls
        finally:
            swap.swap_pass, swap.tool = saved

    def test_passes_repeat_until_one_changes_nothing(self):
        code, calls = self.run_main([["a.rs"], ["search.rs"], []])
        self.assertEqual((code, calls), (0, [False, False, False]))

    def test_a_swap_with_no_fixed_point_is_refused(self):
        with self.assertRaises(SystemExit) as e:
            self.run_main([])
        self.assertIn("no fixed point", str(e.exception.code))

    def test_check_is_one_pass_that_writes_nothing(self):
        code, calls = self.run_main([["search.rs"]], "--check")
        self.assertEqual((code, calls), (1, [True]))


if __name__ == "__main__":
    unittest.main()
