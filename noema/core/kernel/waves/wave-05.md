# Kernel wave 5 (WG-7259)

Manager's report. Wave 5 ran 9 Haiku fillers, one worktree and branch each (`wave5/<group>`), on the
holes unblocked by the generated `debug.nl`, `json.nl`, `canon.nl` (SHA-256 from Noema's `std.crypto`)
and the rule-language module (`model_core.tenant_rule_language.nl`). Merged one definition at a time
with `merge_fills.py --base 41a9209`.

## Results

**Stacked gate** (`165dfc9`):

- `check.py kernel`: 61 files, 198 holes left, kernel problems 0: PASS.
- 74 definitions filled.
- `agree.py` over the 74: **23 pass. No fill disagreed with the Rust on a value.** The 51 that do not pass:
  - 22 have no recorded call (no Strata test reaches them).
  - 28 have recorded calls the gate cannot read back (a value of a type with no `Debug`).
  - 1 (`summary.served_groups`) reaches a callee that is still a hole (`aggregates.rs:305`).

## Findings

- **`agents.policy_of` looks wrong** (filled in an earlier wave): it returns `Deny` for every intent,
  where the Rust returns `Direct` for create/update/delete. No test reaches it, so the agreement gate
  could not catch it. To re-check.
- **`operations` used `strata.fn.lang_print`** for `Expr` Display; it should call
  `model_core.tenant_rule_language.Expr.display.fmt`. To re-check.
- **Missing capabilities** that block holes (none Strata-specific; owner decision whether they become
  Noema standard library or stay in Rust):
  - JSON parsing (`serde_json::from_str`): 6 holes directly.
  - Unicode tables (`is_alphanumeric`, `to_lowercase`, emoji, graphemes): 15 holes directly.
  - `case_fold.SIMPLE_CASE_FOLD`: a 1,486-line table, translatable mechanically.
- **`World.search`** needs `search::run` with a `Source` trait the skeleton does not carry.
- **Fillers inlined `AggregateKind::as_str` and `EntityKind::as_str`** instead of calling them.
- **Spec mismatch** (still open): `ledger.Decided`.
- **Overflow** of u64 `+1` depends on D1.

## Coverage

The agreement gate can only vouch for definitions Strata's tests reach with readable values. Of the
fills so far, most pass only the type check. This is the "policy for unverifiable holes" decision.
