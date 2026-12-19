"""Run the copied G4 emitters against the converted satellite fragments.

Renderer modules are imported from the web_e2e area and used unmodified. This module is
glue only: it loads fragments through sat_load, calls emit_tokens /
emit_e2e(expect_fail_prefix='violates-') / emit_conformance(
expect_fail_prefix='violates-') / emit_bundle, remaps output paths to the
oracle trees (documented per area). The driver writes the files;
this module only returns {strata-relative path: text} dicts.

Oracle files are not read here.
"""

import pathlib
import re

from ..web_e2e.nlparse import Refuse  # noqa: E402
from ..web_e2e.other_sat import BundleRefuse, emit_bundle, emit_conformance, emit_tokens  # noqa: E402
from ..web_e2e.e2e import emit_e2e  # noqa: E402
from ..web_e2e.web_sat import DEFAULT_SPEC_HASH  # noqa: E402
from ..web_e2e.loader_sat import NativeSpec  # noqa: E402
from . import sat_load  # noqa: E402


def slug(text):
    return re.sub(r"[^A-Za-z0-9]+", "_", str(text)).strip("_").lower()


def run_tokens(spec_dir, spec_hash=DEFAULT_SPEC_HASH):
    """Satellite tokens (16) -> (files, refusals); files are
    web/src/styles/generated/tokens-*.css."""
    spec_dir = pathlib.Path(spec_dir)
    spec, catalogue = sat_load.load_tokens(spec_dir / "16-satellite-tokens.nl")
    try:
        files = emit_tokens(catalogue, spec_hash=spec_hash)
    except Refuse as r:
        return {}, [("tokens", r.code, r.message)]
    return files, []


def run_steps(spec_dir, spec_hash=DEFAULT_SPEC_HASH):
    """Step fixtures (17) -> (files, refusals) remapped to
    tests/e2e/step-checks/ (emit_e2e writes the main-suite tree; remap
    only, no content edit)."""
    spec_dir = pathlib.Path(spec_dir)
    spec = sat_load.StepSpec(spec_dir / "17-satellite-stepfixtures.nl")
    scenarios = spec.bucket("SpecStepFixtureScenario")
    files, refs = emit_e2e(spec, origin=None, expect_fail_prefix="violates-", scenarios=scenarios, spec_hash=spec_hash)
    refusals = [("step-fixtures", code, msg) for code, msg in refs]
    remapped = {}
    for rel, text in files.items():
        assert rel.startswith("tests/e2e/generated/")
        remapped["tests/e2e/step-checks/" + rel[len("tests/e2e/generated/"):]] = text
    return remapped, refusals


def run_conformance(spec_dir, spec_hash=DEFAULT_SPEC_HASH):
    """Conformance fixtures (18) -> (files, refusals) at
    crates/bff/tests/conformance/fixtures/generated/contracts.rs
    (emit_conformance returns the main-suite path; remap only)."""
    spec_dir = pathlib.Path(spec_dir)
    spec, contracts = sat_load.load_conformance(spec_dir / "18-satellite-conformancefixtures.nl")
    (rel, text), refs = emit_conformance(spec, expect_fail_prefix="violates-", contracts_subset=contracts, spec_hash=spec_hash)
    refusals = [("conformance-fixtures", code, msg) for code, msg in refs]
    assert rel == "crates/bff/tests/conformance/generated/contracts.rs"
    rel = "crates/bff/tests/conformance/fixtures/generated/contracts.rs"
    return {rel: text}, refusals


def run_bundles(spec_dir, spec_hash=DEFAULT_SPEC_HASH):
    """Satellite products (19) -> (files, refusals): the tenant bundle of
    every product fixture fragment 19 names a committed bundle file for
    ($SpecProductBundleFile), at that path. specc writes a bundle only
    when asked for one product (`specc bundle --product`, run by
    crates/spec-compiler/tests/bundle.rs and by hand per
    web/test/fixtures/hot-reload/README.md); regenerate.mjs passes no
    product (specifications/products does not exist), so the committed
    bundles are these goldens and nothing else."""
    spec_dir = pathlib.Path(spec_dir)
    fragment = spec_dir / "19-satellite-products.nl"
    _spec, products = sat_load.load_products(fragment)
    by_rel = dict(products)
    out = {}
    refusals = []
    for rel, path in sat_load.load_bundle_files(fragment):
        product = by_rel.get(rel)
        if product is None:
            refusals.append(("bundle", "BUNDLE-PRODUCT-UNKNOWN", f"{path}: no product fixture {rel} in fragment 19"))
            continue
        try:
            out[path] = emit_bundle(product)
        except BundleRefuse as r:
            for code, entity, message in r.diagnostics:
                refusals.append((f"products/{rel}", code, f"{entity}: {message}" if entity else message))
        except Refuse as r:
            refusals.append((f"products/{rel}", r.code, r.message))
    return out, refusals


def run_conformance_main(spec_dir, spec_hash=DEFAULT_SPEC_HASH):
    """Main-spec conformance -> (files, refusals) at
    crates/bff/tests/conformance/generated/contracts.rs."""
    spec_dir = pathlib.Path(spec_dir)
    spec = NativeSpec(spec_dir)
    (rel, text), refs = emit_conformance(spec, spec_hash=spec_hash)
    refusals = [("conformance-main", code, msg) for code, msg in refs]
    return {rel: text}, refusals


def run_e2e_main(spec_dir, origin="http://127.0.0.1:4200", spec_hash=DEFAULT_SPEC_HASH):
    """Main-spec e2e journeys -> (files, refusals) at tests/e2e/generated/.
    (The prototype remapped keys under an emitted main/ tree; the driver
    writes the strata-tree paths directly.)"""
    spec_dir = pathlib.Path(spec_dir)
    spec = NativeSpec(spec_dir)
    files, refs = emit_e2e(spec, origin=origin, spec_hash=spec_hash)
    refusals = [("e2e-main", code, msg) for code, msg in refs]
    return files, refusals
