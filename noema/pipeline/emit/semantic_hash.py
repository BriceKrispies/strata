"""The specification's semantic hash, as every generated header names it.

The hash is Exegra's: `scripts/spec-hash.mjs` (checkoutHash) asks Exegra for this checkout's
specification, exactly as `scripts/regenerate.mjs` and `scripts/spec-gate.mjs` do, so a file the
emitter suite writes carries the same hash the gate checks.

There is no default. An emitter function called without a hash gets `MISSING`, which refuses to be
formatted into a header: a header can never name a hash that is not the specification's. (A fixed
default hash once stood here; it went stale at the first specification change after it was written,
and nothing noticed while Exegra could not run.)
"""
import os
import pathlib
import subprocess

REPO = pathlib.Path(__file__).resolve().parents[3]


class MissingSpecHash(RuntimeError):
    pass


class _Missing:
    """Stands for "no semantic hash was given"; formatting it into text raises."""

    def _refuse(self, *_args):
        raise MissingSpecHash(
            "no semantic hash: pass --spec-hash, or let regenerate.py ask Exegra (EXEGRA_HOME, default ../exegra)")

    __str__ = _refuse
    __format__ = _refuse

    def __repr__(self):
        return "MISSING"

    def __bool__(self):
        return False


MISSING = _Missing()


def from_exegra(root=REPO, project=None):
    """This checkout's semantic hash as Exegra reports it (scripts/spec-hash.mjs). Raises with
    Exegra's reason when it cannot say (Exegra missing, its Lean core not built, or it read another
    checkout's specification)."""
    exegra_home = pathlib.Path(os.environ.get("EXEGRA_HOME") or (root.parent / "exegra")).resolve()
    project = project or os.environ.get("EXEGRA_PROJECT") or "strata"
    script = (
        "import { checkoutHash } from './scripts/spec-hash.mjs';"
        "const r = checkoutHash(process.argv[1], process.cwd(), process.argv[2]);"
        "if (r.mismatch) { console.error('exegra read another specification: ' + JSON.stringify(r.mismatch)); process.exit(2); }"
        "if (!r.hash) { console.error(r.reason); process.exit(1); }"
        "console.log(r.hash);"
    )
    p = subprocess.run(["node", "--input-type=module", "-e", script, str(exegra_home), project],
                       cwd=root, capture_output=True, text=True)
    if p.returncode != 0 or not p.stdout.strip():
        raise MissingSpecHash(f"Exegra could not give the semantic hash: {(p.stderr or p.stdout).strip()}")
    return p.stdout.strip()
