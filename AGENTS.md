# Working on Strata

Strata is generated from its specification (`specifications/`), which exegra validates, models
and compiles. The specification is the design. Code is its consequence.

## Standing rule: every defect is a design flaw

A bug, a gap, a failing test or a spec/code mismatch counts as evidence that the design is
wrong or incomplete. Do not tape over it in code.

- **Shift left.** Find the decision, requirement, model or contract that allowed the defect,
  and fix it there first: the specification, then its exegra model and claims, then the
  generated code, and only then hand-written code. A fix that leaves the specification unable
  to tell right from wrong is not finished.
- **The design is fluid.** No decision is sacred, decided ones included. If the cleanest fix is
  a different architecture, propose that architecture. Prefer one general capability to several
  special cases. A decided decision changes only with the owner's agreement, so bring it to
  them with the evidence.
- **No bandaids.** Retries, sleeps, special cases, flags and "good enough for now" patches that
  hide a flaw are not fixes. When a stopgap is truly unavoidable, label it as one in the code,
  record the underlying flaw in the specification, and tell the owner.
- **"Checked" is not "built".** A requirement marked checked may only mean that a Lean or exegra
  model was proved. Before you rely on something, confirm the code does what the specification
  says. Report every divergence you find, in either direction, as a finding.
- **Make the specification able to catch it next time.** Every fixed defect gets a requirement,
  claim, scenario or test, so the same class of flaw is refused at design time.
- **Report honestly.** Say what is specified, what is built, and what is proved. Name every
  stopgap, unverified step and pre-existing failure.

## Where things are

- **Specification:** `specifications/*.jsonc` (JSON with `//` comments). `catalogue.md` and
  `README.md` give an overview.
- **Edit the specification with exegra** (`node cli/exegra.js apply --file ops.json`; validate
  with `validate`, check claims with `evaluate <claim>`). A claim must not be vacuous, and its
  negatives (seeded defects) must fail.
- **Regenerate after a specification change:** `node scripts/regenerate.mjs`, with
  `EXEGRA_HOME` and `EXEGRA_SPECS` set. Generated files carry the specification's semantic hash.
- **Tests:**
  - Rust: `cargo test --workspace --features strata-backend/development`.
  - Web: `npm run test:web`.
  - Scripts and gates: `npm run test:scripts`.
  - Browser: `npm run e2e`.
  - A new Rust test binary must be added to `scripts/test-tiers.json`.
