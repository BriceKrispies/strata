"""Tests for swap.py's handling of the root manifest: the emitted crates build like every dependency."""
import pathlib
import re
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import swap  # noqa: E402

OLD = (
    "[profile.dev.package.strata-spec-parts]\nopt-level = 1\n\n"
    f"{swap.BEGIN} (the Noema-emitted crates build unoptimised; see noema/core/swap.py)\n"
    "[profile.dev.package.nmk_app]\nopt-level = 0\ndebug = false\n"
    f"{swap.END}\n\n[profile.dev.package.ml-dsa]\nopt-level = 0\n"
)


class Profile(unittest.TestCase):
    def test_the_old_block_is_removed(self):
        self.assertEqual(swap.without_profile(OLD),
                         "[profile.dev.package.strata-spec-parts]\nopt-level = 1\n\n"
                         "[profile.dev.package.ml-dsa]\nopt-level = 0\n")

    def test_a_manifest_without_the_block_is_unchanged(self):
        text = "[profile.dev.package.\"*\"]\nopt-level = 2\n"
        self.assertEqual(swap.without_profile(text), text)

    def test_no_emitted_crate_has_a_profile_of_its_own(self):
        """The root manifest gives no Noema-emitted crate its own profile: they build under
        `[profile.dev.package."*"]`, optimised, with the profile's debug information (the opt-level 0
        stopgap ended with Noema PR #29; docs/design/noema-swap-in.md)."""
        manifest = (swap.STRATA / "Cargo.toml").read_text(encoding="utf-8")
        # each crate's emitted prefix, and the planted emission's (`nmk` and `nmkp`)
        prefixes = {q for _, _, p in swap.CRATES.values() for q in (p, p + "p")}
        own = re.findall(r"^\[profile\.[a-z]+\.package\.\"?(nm[a-z]*_[^\]\"]*)\"?\]", manifest, re.M)
        self.assertEqual([n for n in own if n.split("_")[0] in prefixes], [])
        self.assertNotIn(swap.BEGIN, manifest)
        star = re.search(r"^\[profile\.dev\.package\.\"\*\"\]\nopt-level = (\d)", manifest, re.M)
        self.assertIsNotNone(star)
        self.assertGreaterEqual(int(star.group(1)), 2)


if __name__ == "__main__":
    unittest.main()
