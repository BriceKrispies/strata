#!/usr/bin/env python3
"""Guard for WG-7255: no emitter reads the text of a doc note.

The `.nl` fragments are the authority only if every fact an emitter uses is
typed data. Doc notes are documentation for people; before WG-7255 several
emitters parsed facts out of them. These tests refuse that flaw:

* `SeededNoteText`: every `.nl` parser of the emitters skips a note and
  returns no trace of its text (a sentinel note is parsed and searched for).
* `NoNoteReaders`: no emitter source holds a note reader (a `notes` table
  read, a `doc("...")` note regex, or a `note` clause parser outside the
  known skipping parsers).
* `NotesDoNotReachEmitters`: the spec with every doc note's text replaced by
  a sentinel loads into exactly the same emitter inputs as the committed spec
  (type facts, sections, behavior views, contracts, events, client
  machines, the native model of `native_spec.load`).
* `MigrationIsCurrent`: the typed facts and the pointer notes are what the
  WG-7255 converters give (`convert_type_facts.py`, `convert_behaviors_section.py`
  and `reduce_notes.py` in `--check` mode), and the migrated notes held
  nothing their typed values do not (`check_notes_against_sections.py`,
  `check_behaviors_against_notes.py`).

    python3 -m pytest -q noema/pipeline/emit/test_no_doc_notes.py
"""

import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
PIPELINE = HERE.parent
SPEC = PIPELINE.parent / "spec"
AUTHORITY = PIPELINE / "work" / "authority"
sys.path.insert(0, str(PIPELINE))

SENTINEL = "SENTINEL-NOTE-TEXT kind enum; constraints maxLength=1; delivery: at-least-once"
NOTE_LINE = re.compile(r'^(note \S+ :: doc\(")((?:[^"\\]|\\.)*)("\)\.)$', re.M)

SAMPLE = f'''module strata.types.
type $T :: A(x: str) | B().
note $T :: doc("{SENTINEL}").
def $t :: adt(strata.types.T, []).
$t() := con(strata.types.T, [], 'B', []).
note $t :: doc("{SENTINEL}").
'''

SAMPLE_TYPES = f'''module strata.types.
type $T :: A(x: str) | B().
note $T :: doc("{SENTINEL}").
'''

SAMPLE_FNS = f'''module strata.fn.
def $f :: int.
$f() := lit(int(1)).
note $f :: doc("{SENTINEL}").
'''


class SeededNoteText(unittest.TestCase):
    def test_parsers_drop_note_text(self):
        from emit.web_e2e import nlparse
        from emit.fns import functions_emitter as fe
        results = {
            "nlparse.parse_file": nlparse.parse_file(SAMPLE),
            "functions_emitter.parse_types_file": fe.parse_types_file(SAMPLE_TYPES),
            "functions_emitter.parse_fns_file": fe.parse_fns_file(SAMPLE_FNS),
        }
        for name, result in results.items():
            with self.subTest(parser=name):
                self.assertNotIn("SENTINEL", repr(result), f"{name} returns note text")
        self.assertNotIn("notes", results["nlparse.parse_file"])


# Patterns of a note reader in emitter source. A match outside ALLOWED fails.
READERS = [
    (re.compile(r"""\[\s*["']notes["']\s*\]"""), "reads a parsed `notes` table"),
    (re.compile(r"""\.notes\b"""), "reads a `.notes` attribute"),
    (re.compile(r"""::\s*doc\\?\("""), "matches the `:: doc(` note clause"),
    (re.compile(r"""at_ident\(\s*["']note["']\s*\)"""), "parses a `note` clause"),
]
# The parsers that skip a note (proved by SeededNoteText): file -> pattern count.
ALLOWED = {
    ("web_e2e/nlparse.py", "parses a `note` clause"): 1,
    ("fns/functions_emitter.py", "parses a `note` clause"): 2,
}


# Patterns of a note reader in the skeleton generator's Rust (noema/skeleton/src), which reads the
# specification to write the crates' Noema: it wrote no validator once its constraint reader still
# read the notes this migration reduced to pointers. Writing a note (`note ${local} :: doc(`) is fine.
SKELETON = HERE.parent.parent / "skeleton" / "src"
RUST_READERS = [
    (re.compile(r'strip_prefix\("note '), "takes a `note` clause apart"),
    (re.compile(r'(?:split_once|find|split|contains|starts_with)\("doc\('), "looks for a `doc(` note"),
]


class NoSkeletonNoteReaders(unittest.TestCase):
    def test_skeleton_sources(self):
        found = {}
        for path in sorted(SKELETON.glob("*.rs")):
            text = path.read_text(encoding="utf-8")
            for pattern, what in RUST_READERS:
                n = len(pattern.findall(text))
                if n:
                    found[(path.name, what)] = n
        self.assertEqual(found, {}, "skeleton sources that read doc-note text (WG-7255; "
                         "read the typed data instead, see noema/spec/AUTHORITY.md)")

    def test_skeleton_scan_sees_a_note_reader(self):
        seeded = 'let Some(rest) = line.strip_prefix("note $") else { continue };\nlet d = rest.split_once("doc(\\"");\n'
        self.assertTrue(all(p.search(seeded) for p, _ in RUST_READERS))


class NoNoteReaders(unittest.TestCase):
    def test_sources(self):
        found = {}
        for path in sorted(HERE.rglob("*.py")):
            rel = path.relative_to(HERE).as_posix()
            if path.name.startswith("test_") or "__pycache__" in rel:
                continue
            text = path.read_text(encoding="utf-8")
            for pattern, what in READERS:
                n = len(pattern.findall(text))
                if n:
                    found[(rel, what)] = n
        bad = {k: n for k, n in found.items() if ALLOWED.get(k) != n}
        self.assertEqual(bad, {}, "emitter sources that read doc-note text (WG-7255; "
                         "read the typed data instead, see noema/spec/AUTHORITY.md)")


def blank_notes(src, dst):
    shutil.copytree(src, dst, ignore=shutil.ignore_patterns("*.md"))
    n = 0
    for path in sorted(pathlib.Path(dst).glob("*.nl")):
        text = path.read_text(encoding="utf-8")
        new, k = NOTE_LINE.subn(lambda m: m.group(1) + SENTINEL + m.group(3), text)
        n += k
        path.write_text(new, encoding="utf-8", newline="\n")
    return n


def emitter_inputs(spec_dir):
    """What the emitters read from a spec dir, as plain values."""
    import importlib
    from emit import spec_facts
    importlib.reload(spec_facts)  # its caches are keyed by path and mtime
    from emit.web_e2e import loader, loader_sat, web_model
    from emit.records_contracts_routes import native_spec
    out = {
        "type_facts": spec_facts.type_facts(spec_dir),
        "behaviors": {k: {kk: vv for kk, vv in v.items()}
                      for k, v in spec_facts.behavior_views(spec_dir).items()},
        "contracts": spec_facts.contracts_by_def(spec_dir),
    }
    for typename in ("SpecRecord", "SpecEvent", "SpecContract", "SpecFunction", "SpecBehavior"):
        out[typename] = spec_facts.section(spec_dir, typename)
    for mod in (loader, loader_sat):
        spec = mod.NativeSpec(spec_dir)
        out[mod.__name__ + ".contracts"] = spec.contracts()
        out[mod.__name__ + ".events"] = spec.events()
    out["client_behaviors"] = [vars(b) for b in web_model.client_behaviors(loader.NativeSpec(spec_dir), spec_dir)]
    out["native_spec"] = native_spec.load(spec_dir)
    return out


class NotesDoNotReachEmitters(unittest.TestCase):
    def test_blanked_notes_same_inputs(self):
        with tempfile.TemporaryDirectory(prefix="blank-notes-") as tmp:
            blank = pathlib.Path(tmp) / "spec"
            self.assertGreater(blank_notes(SPEC, blank), 10000)
            want = emitter_inputs(SPEC)
            got = emitter_inputs(blank)
        for key in want:
            with self.subTest(input=key):
                self.assertTrue(want[key] == got[key], f"{key} depends on doc-note text")


class MigrationIsCurrent(unittest.TestCase):
    def test_converters(self):
        for script, args in (("convert_type_facts.py", ["--check"]),
                             ("convert_behaviors_section.py", ["--check"]),
                             ("reduce_notes.py", ["--check"]),
                             ("check_notes_against_sections.py", []),
                             ("check_behaviors_against_notes.py", [])):
            with self.subTest(script=script):
                p = subprocess.run([sys.executable, str(AUTHORITY / script), *args],
                                   capture_output=True, text=True)
                self.assertEqual(p.returncode, 0, p.stdout + p.stderr)


if __name__ == "__main__":
    unittest.main()
