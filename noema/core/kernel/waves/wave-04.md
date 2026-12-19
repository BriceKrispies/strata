# Kernel wave 4 (WG-7259)

Manager's report. Wave 4 tried every hole that was fillable at its base (`2b95eeb`) at once, in
answer to "can we do more in parallel": 20 Haiku fillers, one worktree and branch each (`wave4/<group>`),
merged one definition at a time with `merge_fills.py`.

## What ran

- **Assignment.** Every hole whose callees were filled or in the same group and whose Rust had no
  known blocker: about 560 definitions, split into 20 groups by module and call graph.
- **Alongside.** The generator learnt `loop-as-recursion` (loop notes on every hole with a loop),
  `constraint-as-validator` (`model.nl`, the model-core id constructors) and `debug-as-generated`
  (`debug.nl`, Rust `{:?}` text, checked against Rust by `check_debug.py`, 8/8). The last two landed
  after the fillers started, so wave 4's fillers still left `{:?}` holes.

## Results

**Stacked gate** (all 20 merged, `8398baf`):

- `merge_fills.py`: 540 definition changes from 20 branches, no conflicts.
- `check.py kernel`: "59 files, 215 holes left, kernel problems 0: PASS" (748 before).
- `agree.py` over the 565 definitions filled in wave 4: **159 pass. No fill disagreed with the
  Rust on a value.** The 406 that do not pass:
  - 258 have no recorded call (no Strata test reaches them directly).
  - 108 have recorded calls the gate cannot read back (mostly values of a type with no `Debug`
    recorder entry).
  - 37 reach a callee that is still a hole (all 37 "disagreements" are `FAILED ... hole:`).
  - 3 are generic and are not recorded per instantiation.

## Findings

- **agree.py wrote `\u{..}` escapes Noema does not read.** Noema's string escapes are `\" \\ \n \r \t
  \xHH` (`Noema/Lang/Term.lean`). A recorded value with a control character made the whole agreement
  run unreadable (0/565). Fixed to `\xHH`; `test_agree.py` now covers it.
- **Concurrent spec-store builds raced.** Rebuilding noema-lang mid-wave made several fillers build
  the store at once into one `.partial` file. `check.py` now takes a per-store lock (`4c41bfb`).
- **One filler batch did not parse.** The summary filler's uncommitted second batch had an unbound
  variable; it was discarded and its committed work merged.
- **Spec mismatch:** `ledger.Decided` is `(draft, output)` in the specification but
  `{ops, events, evidence, output}` in Rust. `operations.Run.absorb_transaction` is left as a hole
  until the owner decides which is right.
- **Overflow:** fillers wrote `u64 + 1` both as wrapping `iBin(add, u64)` and as checked
  `u64AddChecked`. Rust panics in debug builds and wraps in release; the kernel's behaviour needs
  stating (this is D1, the arithmetic-fault decision).

## What blocks the 215 left

By what the Rust body uses (a hole can have several):

| Blocker | Holes | Way through |
| --- | --- | --- |
| none known (large or reaching other holes) | 113 | wave 5 |
| `{:?}` | 52 | wave 5, with `debug.nl` |
| `.to_string()` (Display) | 37 | mostly id `Display` (the inner text); wave 5 |
| rule language (`tenant_rule_language`, `expr::eval/check/parse`) | 19 | translate model-core's rule language (WG-7260) |
| serde JSON | 15 | generated JSON encoders, as for `Debug` |
| SHA-256 (`canon.hash_of`) | 13 | SHA-256 in Noema's standard library, plus the JSON encoders |
| Unicode case and classes | 5 | `case_fold.SIMPLE_CASE_FOLD` is a 1,486-line table to translate mechanically |
