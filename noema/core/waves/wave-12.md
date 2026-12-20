# Wave 12: the verification crate (WG-7260)

Manager's report. The owner asked for verification to be ported too. `noema/skeleton` generated the
crate (`1cf45f5`): 292 holes. A new rule, `asref-str-as-str`, reads a parameter bounded by
`AsRef<str>` as `str`, which made 8 functions translatable. Still refused, and kept in Rust as the
plan keeps effects: everything that takes a `Path` (it runs `lake` or the Lean model, or reads and
writes files), the two `dyn RecordEngine` functions, and types with no Debug or JSON in Rust. The
calls the crate's tests make were recorded for the gate (`48b922c`: 186 definitions, 2,185 calls).

Ten Haiku fillers, split by Rust line count (`lean` in five parts, `lean_diff` in four, the small
modules in one), on base `1cf45f5`. Merged with `merge_fills.py` as `9c36969`.

## Results

| Group | Scope | Filled |
|---|---|---|
| v0 | lean: Lcg, scenarios, fixture fields | 33/33 |
| v1 | lean: ledger and member text | 47/47 |
| v2 | lean: fixtures, segments, KernelRecords | 31/31 |
| v3 | lean: parsing, show_world, run_segment_op | 34/34 |
| v4 | lean: kernel_output (the scenario interpreter) and shapes | 25/25 |
| v5 | lean_diff: Op rendering, generators | 34/35 |
| v6 | lean_diff: schema ops, reads | 17/17 |
| v7 | lean_diff: ledger and settings | 28/28 |
| v8 | lean_diff: invokes, triggers, segments, reductions | 24/24 |
| v9 | drt, evidence, invariants, obligations | 16/16 |

One hole is left: `lean_diff.verified_address` calls `str::to_uppercase`, and Noema had only ASCII
uppercase. Noema PR #23 adds `std.str.to_uppercase` with Rust's full mapping. The crate type-checks.

## Agreement with Rust

Over the merged crate: **108 definitions agree** (lean 85, lean_diff 19, drt 1, invariants 3).
105 are reached by no recorded call, 66 take or return a type with no Debug in Rust, and 5 are
generic. **Seven disagreed**, and every one was a real defect:

- `lean.scenarios` (v0): newlines written as a backslash and `n`. Bounced and fixed; it agrees.
- `lean.numbered_segment_ids`, `segment_id`, `fixture_trigger_changes` (v2): not a translation
  defect. Each agrees with Rust at a larger step budget (2 to 3 billion steps). Rust computes the
  segment-id table once (`OnceLock`); the translation recomputes it on every call, about 10,000
  SHA-256 digests evaluated in Noema. Finding: Noema has no way to hold a value computed once (a
  memoised constant), so a Rust `OnceLock`/`LazyLock` becomes repeated work. Recorded for the owner
  (below); no stopgap table was added.
- `lean_diff.with_ledger` (v7): its i64 parser read a leading sign as a digit, so a negative amount
  never parsed and a repeat kept it. Fixed (`2f14d1b`); 16/16 agree.
- `lean_diff.generate`, `generate_reads` (v5): the random draws diverge (an empty list token, then
  a different op). Bounced.
- `lean.write_full_scenario`: its own body is right; it disagreed through the generator above.

## Process

- The first wave to fill a crate with recorded calls on the side: the gate caught the newline
  defect, which a type check cannot see, and the filler's own report had recorded the wrong escape
  as a "fact".
- Fillers again lacked string helpers (`split`, `lines`, integer parsing) and wrote them inline; a
  shared set of string helpers in Noema's library would remove that repetition.
- v8 found that a nested dispatch helper copied its default body into every alternative (3.7 MB);
  it rewrote it as one dispatch.

## Open for the owner

- **Computed-once values.** Rust's `OnceLock`/`LazyLock` caches (here the segment-id table) have no
  Noema counterpart, so the translation is correct but recomputes. Options: a Noema construct for a
  derived constant evaluated once (with a claim that it equals its derivation), or leave it as cost.

## Follow-up: the last hole (2026-12-20)

`lean_diff.verified_address` was filled once Noema PR #23 (`std.str.to_uppercase`) merged. Its
own calls cannot be replayed (`Lcg` has no `Debug`), so it is checked through its callers:
`lean_diff.generate` 16/16, `generate_reads` 16/16 and `lean.write_full_scenario` 4/4 agree with
Rust. The first fill passed the type check but failed agreement: `strSlice` takes an offset and a
length, not an end. Verification now has 0 holes.
