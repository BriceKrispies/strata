"""Tests for swap.py's handling of the root manifest: the emitted crates build optimised, like every
dependency, but for the few UNOPTIMISED names with a reason."""
import pathlib
import re
import sys
import tempfile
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
    def test_the_block_is_placed_after_the_anchor_then_replaced(self):
        text = ANCHOR + "\n[profile.dev.package.ml-dsa]\nopt-level = 0\n"
        first = swap.with_profile(text, f"{swap.BEGIN}\n[profile.dev.package.nmk_a]\nopt-level = 0\n{swap.END}\n")
        self.assertEqual(emitted_profiles(first), {"nmk_a": "opt-level = 0\n"})
        second = swap.with_profile(first, f"{swap.BEGIN}\n{swap.END}\n")
        self.assertEqual(emitted_profiles(second), {})
        self.assertIn("[profile.dev.package.ml-dsa]", second)

    def test_the_block_holds_the_unoptimised_crates_only(self):
        with tempfile.TemporaryDirectory() as td:
            emitted = pathlib.Path(td)
            for name in list(swap.UNOPTIMISED) + ["nms_app"]:
                (emitted / name).mkdir()
                (emitted / name / "Cargo.toml").write_text("")
            block = swap.profile_block("substrate", emitted)
        self.assertEqual(emitted_profiles(block), {n: "opt-level = 0\n" for n in swap.UNOPTIMISED})

    def test_an_unoptimised_crate_no_emission_holds_is_refused(self):
        with tempfile.TemporaryDirectory() as td:
            with self.assertRaises(SystemExit) as e:
                swap.profile_block("substrate", pathlib.Path(td))  # an emission without the listed crate
        self.assertIn("which no emission holds", str(e.exception))

    def test_every_unoptimised_crate_is_a_labelled_stopgap(self):
        for name, why in swap.UNOPTIMISED.items():
            self.assertTrue(why.startswith("STOPGAP"), name)

    def test_the_manifest_optimises_every_emitted_crate_but_the_unoptimised(self):
        """The root manifest gives no Noema-emitted crate a profile of its own but UNOPTIMISED's: they
        build under `[profile.dev.package."*"]`, optimised, with the profile's debug information (the
        opt-level 0 stopgap for all of them ended with Noema PR #29; docs/design/noema-swap-in.md). The
        manifest from before (205 entries at opt-level 0, without debug information) fails this."""
        manifest = (swap.STRATA / "Cargo.toml").read_text(encoding="utf-8")
        self.assertEqual(emitted_profiles(manifest), {n: "opt-level = 0\n" for n in swap.UNOPTIMISED})
        star = re.search(r"^\[profile\.dev\.package\.\"\*\"\]\nopt-level = (\d)", manifest, re.M)
        self.assertIsNotNone(star)
        self.assertGreaterEqual(int(star.group(1)), 2)


if __name__ == "__main__":
    unittest.main()
