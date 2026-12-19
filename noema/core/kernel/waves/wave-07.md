# Kernel wave 7 (WG-7259)

Manager's report. Thirteen Haiku fillers, one worktree and branch each (`wave7/<group>`), on the 105
holes fillable at `83e9e8b`. Merged one definition at a time with `merge_fills.py --base 83e9e8b`.

## Results

- 100 of 105 filled:

  | Group | Filled |
  |---|---|
  | rule language | 12/12 |
  | mix2 (includes `Run.update`) | 14/14 |
  | segments | 11/11 |
  | mix4 | 10/13 |
  | mix1 | 8/9 |
  | query_plan | 7/7 |
  | ledger | 7/7 |
  | mix3 | 7/7 |
  | transition_a | 6/6 |
  | transition_b | 5/5 |
  | mix5 | 5/5 |
  | mix0 | 4/5 |
  | mix6 | 4/4 |

  - **Left:**
    - `summary.maintain`: the filler's three drafts kept collapsing into placeholder branches, so it shipped none.
    - `summary.non_local`, `summary.fields_read` and `read.audience_needs`: these need `aggregates.walk`, which was translated after the wave started.
    - `declared_types.decodes`: generic over `T`. It stays a hole; `TYPES` uses the decoder for each type instead.
  - `aggregates.depends_on` and `audience.scan` were written with the walk inlined. They should call `walk` now.
- **Two bounces:**
  - mix2's `Run.update` came back filled.
  - transition_b's `ExistingData` arm came back fixed.
- **Stacked gate** (`ce3e53c`): `check.py kernel` passes with 19 holes left (118 before).
  - `check_debug` passes 8/8, `check_json` 8/8 and `check_decodes` 27/27, on noema-lang rebuilt with PR #22.
- **Agreement over the 100 definitions:**
  - 45 pass.
  - 14 have no recorded call.
  - 28 are unreadable (`Run`, `Draft` and `Lookup` receivers).
  - 9 reach a callee that is still a hole: the transition entry points through `summary.maintain`, and `template_problems` through `blocks.analyse`.
  - 2 disagreed with Rust on a value, and both are fixed (next section).

## The two disagreements: a variable written as text

`operations.invoke` and `transition.decide_unguarded` gave the wrong check text. The causes were
in callees filled in earlier waves, which the gate could not read directly:

- `rules.validate_record` (wave 6) wrote `lit(str("NameS"))` where it meant the variable `NameS`.
- `operations`' `Run.reverse`, `Run.reverse_transaction` and `Run.post_transaction` wrote `"Step"`,
  `"Posting"` and `"Transaction"` the same way.

The fills type-checked, because a string is a string. All four are fixed, and both definitions now agree on
16 of 16 cases.

**So the class is refused at design time.** `check.py` now fails a definition that holds one of its own
variable names as a string literal (`quoted_variables`, with tests). `rfc3339`'s variable `Z` is renamed
so that its `"Z"` suffix is not mistaken for it.

**The gate explains itself now.** `agree.py` used to report only `= false`. It now prints the value the
definition gave beside Rust's record, and `--dump DIR` writes both in full. Comparing the two showed
`required:NameS.slug` within a minute.

## Findings

- **Callers are the only check for unreadable fills.** These two bugs sat in unreadable definitions
  and surfaced only when a readable caller reached them. A fill whose receiver holds closures is checked
  only through its callers, so a wave's agreement count understates what it verifies.
- **`summary.maintain`** (`summary.rs:632-772`, 140 lines) is the largest remaining hole. Every
  transition entry point reaches it, so `transition`, `transition_pinned`, `decide_intent` and
  `World.step` cannot be checked against Rust until it is filled.
- **Overflow (D1, open):** fills still mix wrapping and checked u64 arithmetic.
