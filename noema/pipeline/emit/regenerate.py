#!/usr/bin/env python3
"""Single regeneration driver for the consolidated Strata emitter suite.

Mirrors the specc regeneration subcommands over the native Noema spec
fragments (``noema/spec/*.nl``):

    python regenerate.py <command> --out-dir DIR [options]

Commands:
    generate      model Rust (29 files): types, functions, tenant-rule
                  language (Rust), records/contracts/routes, machines,
                  and the G5 lib/prelude/support files, under crates/.
    web           web kernel JS + screens.rs (web/src/generated/) plus
                  tenant-rule-language.js from the lang area.
    e2e           generated journeys (tests/e2e/generated/, --origin) and
                  the satellite step-checks (tests/e2e/step-checks/).
    catalogue     specifications/catalogue.md.
    conformance   conformance-main (crates/bff/tests/conformance/generated/)
                  and conformance-fixtures (.../fixtures/generated/).
    deploy        deploy/compose.yaml, deploy/kubernetes/**,
                  deploy/monitoring/budget-alerts.yaml.
    tokens        satellite design tokens (web/src/styles/generated/).
    bundle        satellite product bundles (bundles/*.bundle.json).
    scenarios     expected-scenarios.rs from a trace input (--trace,
                  required; see below).

Common arguments (accepted before or after the subcommand):
    --spec-dir DIR        native spec fragment dir. Default: resolved
                          relative to this file (``noema/spec`` in the
                          tracked layout strata/noema/pipeline/emit/).
    --spec-hash HASH      semantic hash written into specc contract
                          headers (default 03cb6e2626266d).
    --out-dir DIR         output root mirroring the strata tree (required).
    --dump PATH           strata-spec-full.json dump (records/contracts/
                          routes and G5 areas). Default: searched beside
                          the spec dir (strata-spec-full.json).
    --oracle-functions P  specc oracle functions.rs, read only for the
                          functions area's function order. Default:
                          <repo>/crates/model-core/src/functions.rs when
                          present; otherwise the functions area runs
                          without an oracle (native order).
    --no-format           skip rustfmt for the machines/G5 areas. The
                          canonical outputs are rustfmt-formatted; with
                          this flag they differ in formatting only. When
                          rustfmt is unavailable the same applies (with a
                          warning). No cargo is ever invoked.

Per-command arguments:
    e2e:        --origin URL (default http://127.0.0.1:4200)
    scenarios:  --trace PATH (required): a trace JSON as consumed by
                web_e2e.other_sat.emit_scenarios_from_trace. The trace is
                a runtime input produced outside this suite (in the
                prototypes it was the spec-compiler machines fixture
                lease-run.trace.json); it cannot be derived from the spec
                fragments in this suite. --machine-paths PATH optionally
                supplies a JSON {machine_id: rust_path} map; the default
                is the prototype's canned lease fixture mapping.

Determinism: files are written sorted, UTF-8, LF newlines throughout
(coordinator landing decision, WG-6961: the strata repo is LF per
``.gitattributes``; the fns/G2 prototype mains' platform-default CRLF
bytes in the assembled proof copy differ from this driver's output only
by CR characters in those eight files). Oracle files, where read at
all (functions order), are verification/order inputs only, never
emission inputs.
"""
import argparse
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
DEFAULT_SPEC_HASH = "03cb6e2626266d"
DEFAULT_ORIGIN = "http://127.0.0.1:4200"


# --------------------------------------------------------------------------
# area helpers (in-memory texts, no sibling scratch files)
# --------------------------------------------------------------------------
def _types_text(spec_dir, spec_hash):
    """Canonical types.rs text: enriched emitter, pure native mode
    (notes + decls, compat table only as fallback for note-less
    fragments). Byte-identical in compat/fallback modes when notes are
    present (probed)."""
    from .type_decls import types_emitter as types_mod
    from .type_decls import boundary as boundary_mod
    text = (pathlib.Path(spec_dir) / "01-types.nl").read_text(encoding="utf-8")
    order, decls, notes = types_mod.parse_native(text)
    emitter = types_mod.Emitter(decls, use_compat=False, notes=notes, spec_hash=spec_hash,
                                boundary=boundary_mod.boundary_types(spec_dir))
    return emitter.emit(order)


def _resolve_dump(spec_dir, dump):
    if dump:
        return pathlib.Path(dump)
    spec_dir = pathlib.Path(spec_dir)
    for cand in (spec_dir / "strata-spec-full.json",
                 spec_dir.parent / "strata-spec-full.json",
                 HERE.parent / "reference" / "strata-spec-full.json",
                 HERE / "strata-spec-full.json"):
        if cand.exists():
            return cand
    raise SystemExit(
        "error: --dump not given and no strata-spec-full.json found beside "
        f"the spec dir ({spec_dir}) or in pipeline/reference; pass --dump PATH")


def _resolve_oracle_functions(explicit):
    candidates = []
    if explicit:
        candidates.append(pathlib.Path(explicit))
    else:
        candidates.append(HERE.parents[2] / "crates/model-core/src/functions.rs")
        candidates.append(HERE.parents[1] / "crates/model-core/src/functions.rs")
    for cand in candidates:
        if cand.exists():
            return cand.read_text(encoding="utf-8")
    print("warning: no oracle functions.rs found; functions area uses native order",
          file=sys.stderr)
    return None


def _functions_text(spec_dir, types_text, spec_hash, oracle_text):
    from .fns import functions_emitter as fns_mod
    spec_dir = pathlib.Path(spec_dir)
    prog = fns_mod.Programme(
        (spec_dir / "15-functions.nl").read_text(encoding="utf-8"),
        (spec_dir / "01-types.nl").read_text(encoding="utf-8"),
        types_text, oracle_text)
    text, refusals, _emitted = fns_mod.emit_functions(prog, spec_hash=spec_hash)
    text = text.replace("__SUPPORT_BRIDGES__", fns_mod.SUPPORT_BRIDGES_TEXT.strip("\n"))
    return text, refusals


def _lang_texts(spec_dir, types_text, spec_hash):
    from .lang import lang_emitter as lang_mod
    return lang_mod.generate(spec_dir, types_text, spec_hash=spec_hash)


def _load_main_spec(spec_dir):
    from .web_e2e import loader as loader_mod
    return loader_mod.NativeSpec(spec_dir)


def _load_sat_spec(spec_dir):
    from .web_e2e import loader_sat as loader_sat_mod
    return loader_sat_mod.NativeSpec(spec_dir)


def rustfmt(text):
    """`text` formatted by `rustfmt --edition 2021` from PATH, as specc does
    (spec-compiler emit.rs `rustfmt`). Like specc, a missing or failing
    rustfmt refuses the run rather than writing unformatted code."""
    import subprocess
    try:
        p = subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"],
                           input=text.encode("utf-8"), capture_output=True)
    except OSError as e:
        raise SystemExit(f"error: rustfmt could not be started ({e}); the generate "
                         "area formats its output with the rustfmt on PATH (pass --no-format "
                         "to write unformatted text, which is not the canonical output)")
    if p.returncode != 0:
        raise SystemExit("error: rustfmt refused an emitted module: "
                         + p.stderr.decode("utf-8", "replace")[:2000])
    return p.stdout.decode("utf-8")


# --------------------------------------------------------------------------
# commands: each returns (files {relpath: text}, refusals [(area, code, msg)])
# --------------------------------------------------------------------------
def cmd_generate(args):
    from .records_contracts_routes import emitters as g2_mod
    from .machines import machines_emitter as g3_mod
    from .g5 import emitters5 as g5_mod
    spec_dir = pathlib.Path(args.spec_dir)
    dump_path = _resolve_dump(spec_dir, args.dump)
    files = {}
    refusals = []

    types_text = _types_text(spec_dir, args.spec_hash)
    files["crates/model-core/src/types.rs"] = types_text

    oracle_text = _resolve_oracle_functions(args.oracle_functions)
    functions_text, f_refusals = _functions_text(spec_dir, types_text, args.spec_hash, oracle_text)
    files["crates/model-core/src/functions.rs"] = functions_text
    refusals += [("functions", name, reason) for name, reason in sorted(f_refusals.items())]

    rust_text, _js_text, rust_refusals, _js_refused = _lang_texts(spec_dir, types_text, args.spec_hash)
    files["crates/model-core/src/tenant_rule_language.rs"] = rust_text
    refusals += [("lang-rs", name, reason) for name, reason in sorted(rust_refusals.items())]

    g2_files, g2_refusals, _checks = g2_mod.generate(spec_dir, dump_path, spec_hash=args.spec_hash)
    g2_dest = {
        "records.rs": "crates/model/records/src/records.rs",
        "quotas.rs": "crates/model/records/src/quotas.rs",
        "retentions.rs": "crates/model/records/src/retentions.rs",
        "telemetry.rs": "crates/model/records/src/telemetry.rs",
        "contracts.rs": "crates/model/contracts/src/contracts.rs",
        "routes.rs": "crates/model/routes/src/routes.rs",
        "deps.rs": "crates/model/routes/src/deps.rs",
    }
    for name, text in g2_files.items():
        files[g2_dest[name]] = text
    refusals += [("records-contracts-routes", "REFUSAL", r) for r in g2_refusals]

    spec = g3_mod.Spec(spec_dir, types_rs_text=types_text)
    machines_text, target_text, _gen, g3_refusals, _notes = g3_mod.generate_files(spec, spec_hash=args.spec_hash)
    if not args.no_format:
        # Formatted before the G5 area scans them (lib.rs crate refs).
        machines_text, target_text = rustfmt(machines_text), rustfmt(target_text)
    files["crates/model/machines/src/machines.rs"] = machines_text
    files["crates/model/target-machines/src/target_machines.rs"] = target_text
    refusals += [("machines", r["id"], r["message"]) for r in g3_refusals]

    previous_texts = {
        "types": types_text,
        "records": g2_files["records.rs"],
        "contracts": g2_files["contracts.rs"],
        "machines": machines_text,
        "target_machines": target_text,
        "retentions": g2_files["retentions.rs"],
        "quotas": g2_files["quotas.rs"],
        "telemetry": g2_files["telemetry.rs"],
        "routes": g2_files["routes.rs"],
        "deps": g2_files["deps.rs"],
    }
    g5_files = g5_mod.generate(
        spec_dir, dump_path, previous_texts,
        functions_text=functions_text, contracts_text=g2_files["contracts.rs"],
        spec_hash=args.spec_hash, use_rustfmt=not args.no_format)
    for dest, text in g5_files.items():
        files[f"crates/{dest}"] = text
    if not args.no_format:
        # specc formats every module it writes exactly once with rustfmt
        # (spec-compiler emit.rs rust_file/rustfmt). rustfmt is not
        # idempotent on every input, so each file is formatted once: the
        # machines and G5 files above already were.
        done = {"crates/model/machines/src/machines.rs",
                "crates/model/target-machines/src/target_machines.rs"}
        done |= {f"crates/{dest}" for dest in g5_files}
        files = {rel: (text if rel in done else rustfmt(text)) for rel, text in files.items()}
    return files, refusals


def cmd_web(args):
    from .web_e2e import web as web_mod
    spec = _load_main_spec(args.spec_dir)
    files, refusals = web_mod.emit_web(spec, spec_hash=args.spec_hash)
    # tenant-rule-language.js comes from the lang area (emit_web names the
    # refusal; the driver resolves it here).
    types_text = _types_text(args.spec_dir, args.spec_hash)
    _rust, js_text, _rr, _jr = _lang_texts(args.spec_dir, types_text, args.spec_hash)
    files["web/src/generated/tenant-rule-language.js"] = js_text
    refusals = [r for r in refusals if r[0] != "LANG-JS"]
    return files, [("web", code, msg) for code, msg in refusals]


def cmd_e2e(args):
    from .satellites import sat_run
    from .web_e2e import e2e as e2e_mod
    spec = _load_sat_spec(args.spec_dir)
    files, refs = e2e_mod.emit_e2e(spec, origin=args.origin, spec_hash=args.spec_hash)
    refusals = [("e2e-main", code, msg) for code, msg in refs]
    step_files, step_refs = sat_run.run_steps(args.spec_dir, spec_hash=args.spec_hash)
    files.update(step_files)
    refusals += step_refs
    return files, refusals


def cmd_catalogue(args):
    from .web_e2e import other as other_mod
    spec = _load_main_spec(args.spec_dir)
    path, text = other_mod.emit_catalogue(spec, spec_hash=args.spec_hash)
    return {path: text}, []


def cmd_conformance(args):
    from .satellites import sat_run
    files, refusals = sat_run.run_conformance_main(args.spec_dir, spec_hash=args.spec_hash)
    fixture_files, fixture_refs = sat_run.run_conformance(args.spec_dir, spec_hash=args.spec_hash)
    files.update(fixture_files)
    refusals += fixture_refs
    return files, refusals


def cmd_deploy(args):
    from .web_e2e import other as other_mod
    spec = _load_main_spec(args.spec_dir)
    files, refs = other_mod.emit_deploy(spec, spec_hash=args.spec_hash)
    return files, [("deploy", code, msg) for code, msg in refs]


def cmd_tokens(args):
    from .satellites import sat_run
    return sat_run.run_tokens(args.spec_dir, spec_hash=args.spec_hash)


def cmd_bundle(args):
    from .satellites import sat_run
    return sat_run.run_bundles(args.spec_dir, spec_hash=args.spec_hash)


def cmd_scenarios(args):
    from .web_e2e import other_sat as other_sat_mod
    trace = json.loads(pathlib.Path(args.trace).read_text(encoding="utf-8"))
    if args.machine_paths:
        machine_paths = json.loads(pathlib.Path(args.machine_paths).read_text(encoding="utf-8"))
    else:
        # Prototype canned fixture mapping (g4_emitters.scenarios_fixture).
        machine_paths = {"lease": "strata_spec_compiler_machines_fixture::machines::lease::Lease"}
    text = other_sat_mod.emit_scenarios_from_trace(trace, machine_paths, spec_hash=args.spec_hash)
    return {"crates/spec-compiler/tests/fixtures/machines/expected-scenarios.rs": text}, []


# (The prototype mains for functions and records/contracts/routes used
# platform-default CRLF writes; landed output is LF — see docstring.)

COMMANDS = {
    "generate": cmd_generate,
    "web": cmd_web,
    "e2e": cmd_e2e,
    "catalogue": cmd_catalogue,
    "conformance": cmd_conformance,
    "deploy": cmd_deploy,
    "tokens": cmd_tokens,
    "bundle": cmd_bundle,
    "scenarios": cmd_scenarios,
}


# --------------------------------------------------------------------------
# argument handling
# --------------------------------------------------------------------------
def _default_spec_dir():
    for cand in (HERE.parents[1] / "spec", HERE.parents[0] / "spec", HERE.parents[2] / "spec"):
        if cand.is_dir():
            return str(cand)
    return str(HERE.parents[1] / "spec")


def build_parser():
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--spec-dir", default=argparse.SUPPRESS)
    common.add_argument("--spec-hash", default=argparse.SUPPRESS)
    common.add_argument("--out-dir", default=argparse.SUPPRESS)
    common.add_argument("--dump", default=argparse.SUPPRESS)
    common.add_argument("--oracle-functions", default=argparse.SUPPRESS)
    common.add_argument("--no-format", action="store_true", default=argparse.SUPPRESS)

    ap = argparse.ArgumentParser(prog="regenerate.py", parents=[common],
                                 description="Consolidated Strata emitter suite driver. See module docstring.")
    sub = ap.add_subparsers(dest="command", required=True)
    for name in COMMANDS:
        sp = sub.add_parser(name, parents=[common], help=f"run the {name} area")
        if name == "e2e":
            sp.add_argument("--origin", default=DEFAULT_ORIGIN)
        if name == "scenarios":
            sp.add_argument("--trace", required=True, help="trace JSON input (required; not derivable from the spec fragments)")
            sp.add_argument("--machine-paths", default=None, help="JSON {machine_id: rust_path} map (default: canned lease fixture)")
    return ap


def main(argv=None):
    ap = build_parser()
    args = ap.parse_args(argv)
    args.spec_dir = getattr(args, "spec_dir", None) or _default_spec_dir()
    args.spec_hash = getattr(args, "spec_hash", None) or DEFAULT_SPEC_HASH
    args.dump = getattr(args, "dump", None)
    args.oracle_functions = getattr(args, "oracle_functions", None)
    args.no_format = bool(getattr(args, "no_format", False))
    out_dir = getattr(args, "out_dir", None)
    if not out_dir:
        ap.error("--out-dir is required")
    out_dir = pathlib.Path(out_dir)

    files, refusals = COMMANDS[args.command](args)
    for rel, text in sorted(files.items()):
        dest = out_dir / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(text, encoding="utf-8", newline="\n")
        print(f"wrote {rel} ({len(text.encode('utf-8'))} bytes)")
    for area, code, msg in refusals:
        print(f"REFUSAL [{area}] {code}: {msg}", file=sys.stderr)
    print(f"{args.command}: wrote {len(files)} files to {out_dir} ({len(refusals)} refusals)")
    return 0


if __name__ == "__main__" and __package__ in (None, ""):
    # Script mode (`python regenerate.py ...`): load this file as part of
    # its package (the suite root directory, named `emit` when landed at
    # strata/noema/pipeline/emit/) so package-relative imports work from
    # any working directory. The suite root's parent goes on sys.path;
    # no other path manipulation is needed anywhere in the suite.
    import importlib
    _here = pathlib.Path(__file__).resolve().parent
    sys.path.insert(0, str(_here.parent))
    _mod = importlib.import_module(_here.name + ".regenerate")
    raise SystemExit(_mod.main())
elif __name__ == "__main__":
    raise SystemExit(main())
