# Strata in Noema (native spec conversion, WG-6882)

The Strata specification (`specifications/spec.jsonc` and its parts at
`5e84e23c`) converted wholesale into the Noema language and held as Noema
objects. This directory is the native form: the specification in
`noema-lang` fragments, the translator pipeline that produced them, the
canonical store, and the current Rust emission.

## Layout

- `spec/` — the native spec as 15 ordered `.nl` fragments (the commit order
  into the store is filename order):
  01 types, 02 records, 03 contract types, 04 events, 05 machines
  (types + step bodies), 06 contracts, 07 claims, 08 intent types,
  09 intent instances, 10 scenario types, 11 scenario instances,
  12 boundary data, 13 remaining (case tables + performance model),
  14 fixtures, 15 functions.
- `pipeline/` — the translators that produced `spec/`: `convert.py`
  (functions/types core, entry point), `strata_parse.py` (body-language
  parser), and `work/` (per-area modules: errors_op, format_op,
  language_op, convert_boundary, convert_behaviors, convert_steps,
  convert_claims, convert_intent, convert_scenarios, convert_boundarydata,
  convert_remaining, seed_specstore) with their censuses and reports.
  `work/divergences.md` is the parity register.
- `store/strata-native.db` — the canonical Noema store (gitignored):
  types → records → contract types → events → machines → contracts →
  claims → intent → scenarios → boundary data → remaining → fixtures →
  functions, committed in that order. Built from strata `5e84e23c`
  (spec semantic hash `03cb6e2626266d`).
- `generated/` — current Rust emission from the store via noema-emit-app
  (gitignored, parity pending — see below).

## Status

- Every spec entity (11,532 across 58 sections) has a typed native form:
  typed ADT instances for the data sections, seeded-then-superseded notes
  replaced by typed values. Nothing remains only as JSON-text seed notes
  except the archived reference copy in `pipeline/reference/`.
- Functions: **363/364** translated and kernel-clean. Sole refusal:
  `json-number-text` (`format-display-float-f64` — no `strOfFloat` prim in
  Noema; needs a kernel proposal).
- Machines: shapes for all 424 behaviours; real step bodies for the 116
  specc-generated machines; model/client steps remain stated holes (specc
  generates no Rust step for them).
- Contracts: 441 typed shapes + signatures; handler bodies are holes by
  design (implementing components' work).
- Dispatch tables and `from_record`/`to_record` storage conversions are not
  yet translated (follow-up, scoped in `pipeline/work/machinesteps/REPORT.md`).

## Regeneration

Portable since WG-6963: `pipeline/strata_paths.py` resolves every path
relative to the pipeline (env overrides `NOEMA_STRATA_SPEC_DIR` /
`NOEMA_STRATA_OUT`); `pipeline/make_dumps.py` regenerates the committed
reference dumps in `pipeline/reference/` from `specifications/*.jsonc`
(in-place regeneration is hash-identical). Converters reproduce the
landed fragments with six named residuals (producer-vs-tracked derive
lines in 02/03/04, claims `property` holes in 07, the 05 steps merge,
CRLF-vs-LF) — the tracked fragments win; do not adopt producer output
for those lines without re-verification. The store
(`store/strata-native.db`, gitignored) was rebuilt from fragments 01–19
(rev 20, 52,628 objects); snapshot equivalence vs the previous rev 23
was proven line-by-line with exactly one differing object (the V1
pattern literal `{10}` → `{10,}`, whose root cause was a defect in the
old temp-dir dump generation, now fixed at source). The committed
`.nl` fragments remain the source of truth; the store is derived.

## Generation / parity

The specc-shaped emitter prototypes (types, functions, records,
contracts, routes, machines, the remaining generated files, web, e2e,
catalogue, conformance, deploy, tokens, bundles, scenarios) are proven
by drop-in tests: an all-emissions Strata copy passes the model crates,
kernel/backend/BFF/substrate suites, and the full workspace (one
hand-written BFF test-harness race excepted); Playwright step-fixtures
pass 99/99 and the generated journeys are at parity with the
oracle-generated stack (remaining red journeys fail identically with
oracle files — Strata app/spec divergences at this commit). The
emitter suite lives under `pipeline/emit/` behind one regeneration
driver (`python noema/pipeline/emit/regenerate.py <generate|web|e2e|
catalogue|conformance|deploy|tokens|bundle|scenarios> --out-dir DIR`;
landed-location regeneration verified against the assembled copy:
228 files byte-identical, 8 CRLF-only, 1 known header exception).
See `pipeline/work/divergences.md` for
the register (D1 fault channel and D2 float formatting remain latent,
unexercised divergences; PF-1/2/3, LAN-1, EMIT-HDR-1 and V1 are closed).
The older `generated/` nm_* emission remains as the differential
harness it was built as.
