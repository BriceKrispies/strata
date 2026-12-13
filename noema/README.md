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

## Regeneration (known debt)

The pipeline scripts still contain absolute paths into the old Noema
checkout (`C:\dev\noema\out\...` and the temp dir). Moving them here made
the layout canonical but not yet portable: fix the path constants
(`convert.py` DUMP/OUT, `work/*/convert_*.py` OUT dirs, `sys.path` inserts)
before relying on regeneration. The committed `.nl` fragments in `spec/`
are the source of truth meanwhile; the store is derived from them.

## Generation / parity (next phase)

`generated/` is the current `noema-emit-app` output (nm_* crates):
functional behaviour verified by differential drivers (85/85 spec examples
on the scalar subset), but it is **not** specc-shaped Rust. Making Noema
produce the same Rust specc produces — drop-in `strata-model` crates
verified by Strata's own tests — is the open parity phase; see
`pipeline/work/divergences.md` (esp. D1 fault channel, D2 float formatting,
D10 emission shape) for the decision list.
