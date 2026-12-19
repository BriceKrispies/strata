# Kernel wave 6 (WG-7259)

Manager's report. Nine Haiku fillers, one worktree and branch each (`wave6/<group>`), on the 83 holes
fillable at `2904bf3`. Merged one definition at a time with `merge_fills.py --base 2904bf3`.

## Results

- 81 of 83 filled: computed 3/4, triggers 2/2, expr 19/19, queryevo 5/5, rules 3/3, ledger 11/12,
  rule language 28/28, transition 3/3, operations 7/7.
  - Left: `declared_types.TYPES` (no JSON-string decoder then; now generated, see below) and
    `world.World.search` (`search::run` was refused; now translated, see below).
- **Stacked gate** (`83e9e8b`): `check.py kernel`: 118 holes left (199 before), PASS.
- **Agreement**, re-run over all 921 filled holes on the new corpus: **396 pass, none disagrees with
  the Rust on a value.** The rest:
  - 293 have no recorded call.
  - 197 have calls the gate cannot read back. Most are receivers or arguments that hold closures or
    references and derive no Debug (`Run`, `Lookup`, `Draft`, `Env`), which no replay can rebuild.
    These fills are only checked through a caller, and the gate does not track that yet.
  - 32 reach a callee that is still a hole.
  - 3 are generic.

## Changes the wave led to

- **Generator:**
  - `const-as-unit-arrow` writes literal tables whole, tuples included: `case_fold.SIMPLE_CASE_FOLD`,
    1,486 entries. `composite.fold` and `fold_char` agree with Rust (2/2).
  - `serialize-as-generated` adds `json.decodes.<T>`, whether a JSON string decodes as `T`, for enums,
    `try_from = "String"` ids and transparent `str` newtypes. `check_decodes.py`: 27/27 declared types
    agree with serde over 369 samples.
  - New rule `single-impl-bound`: a type parameter bounded by a trait with one impl in the crate is that
    impl (`search::run` with `S = world::SnapshotSource`).
- **check.py:** prints the kernel's diagnostics (definition, expected and found types) on a type error.
  Before, fillers re-ran noema-lang by hand. A test covers it.
- **Recorder:**
  - `record.sh` reads `noema/core/<crate>/skeleton.args` and instruments model-core's rule language too.
  - The corpus is re-recorded: 740 definitions, 8,413 calls, 347 tests pass.
  - Before this, the 44 rule-language and `expr` trait fills had no calls at all.

## Findings

- **Withdrawn:** wave 5's "`agents.policy_of` looks wrong". The fill matches the Rust table (Direct for
  create/update/delete, Approval for settings).
- **Over-strict blocker scan (fixed):** my scan for Unicode holes matched the text "graphemes" inside the
  printer and parser. Those holes went to wave 7.
- **Two printers for one thing:** `operations` calls the specification's `strata.fn.lang_print`, and the
  rest call the rule language's `Expr.display.fmt`. They should agree, since the Rust printer is generated
  from the same specification, but no check proves it.
- **Overflow (D1, open):** fillers wrote u64 `+= 1` as a wrapping add. Strata's release profile wraps and
  its debug profile panics.
- **Still blocked on missing capabilities:**
  - Unicode: graphemes, emoji, `is_alphanumeric`, lowercasing.
  - JSON text parsing.
  - Two agents are adding both to Noema's standard library, for PR #22.
