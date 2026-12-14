#!/usr/bin/env python3
"""Portable path resolution for the Strata -> Noema conversion pipeline (WG-6963).

Every pipeline module resolves its inputs and outputs through this module
instead of machine-absolute constants.  Layout assumed (the tracked repo):

    <strata-root>/                      STRATA_ROOT
      specifications/                   SPECIFICATIONS_DIR (source .jsonc)
      noema/
        spec/                           SPEC_FRAGMENTS_DIR (tracked .nl fragments)
        pipeline/                       PIPELINE_DIR (this file)
          reference/                    REFERENCE_DIR (generated dumps)
          work/<area>/                  per-area converters
          out/                          OUT_ROOT (default producer output root)

Environment overrides:
  NOEMA_STRATA_SPEC_DIR  specifications directory (default STRATA_ROOT/specifications)
  NOEMA_STRATA_OUT       producer output root    (default PIPELINE_DIR/out)

The output root preserves the old native layout under one root:
convert.py writes strata-types.nl/strata-fns.nl/refuse.txt at its top;
work modules write work/<area>/<their files>.  Set NOEMA_STRATA_OUT to a
scratch directory to regenerate without touching tracked files.
"""
import os
import pathlib

PIPELINE_DIR = pathlib.Path(__file__).resolve().parent
NOEMA_DIR = PIPELINE_DIR.parent
STRATA_ROOT = NOEMA_DIR.parent

SPECIFICATIONS_DIR = pathlib.Path(
    os.environ.get("NOEMA_STRATA_SPEC_DIR", STRATA_ROOT / "specifications")
)
REFERENCE_DIR = PIPELINE_DIR / "reference"
DUMP = REFERENCE_DIR / "strata-spec-dump.json"
FULL = REFERENCE_DIR / "strata-spec-full.json"

OUT_ROOT = pathlib.Path(
    os.environ.get("NOEMA_STRATA_OUT", PIPELINE_DIR / "out")
)
SPEC_FRAGMENTS_DIR = NOEMA_DIR / "spec"
GENERATED_DIR = NOEMA_DIR / "generated"


def out_path(*parts):
    """Producer output path under OUT_ROOT (old native layout)."""
    return OUT_ROOT.joinpath(*parts)


def first_existing(candidates):
    """First existing path among candidates, else the first candidate."""
    for c in candidates:
        if pathlib.Path(c).exists():
            return pathlib.Path(c)
    return pathlib.Path(candidates[0]) if candidates else None


def work_out(area, *parts):
    """Output path for a work/<area> module: OUT_ROOT/work/<area>/..."""
    return out_path("work", area, *parts)
