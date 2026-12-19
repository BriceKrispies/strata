# Kernel wave 1 (WG-7259, dry run of WG-7250)

Manager's report. Wave 1 is the dry run the plan asks for: at least 5 fillers, a stacked gate
run and a bottleneck report.

## What ran

- **Hosting.** The three roles ran in one Claude Code session. The session acted as manager and
  orchestrator, and the fillers were 6 Haiku background subagents, one git worktree and branch each
  (`wave1/<module>`), all based on `c964930`. A subagent cannot start its own subagents, and the
  Workflow tool needs the owner's opt-in, so the orchestrator could not be a separate agent.
- **Assignment.** 40 layer-0 holes in 6 modules. Every hole had at least one recorded call that could
  be read back, so the agreement check could judge each one.
- **Filler rule.** Fillers ran only step 1 (`check.py kernel`). The orchestrator ran the agreement
  check (`agree.py`), because whether fillers may run it is still an owner decision (WG-7256).

## Results

| Module | Holes | Filled | Check runs | Filler time | Agreement (first gate) | Bounced |
| --- | --- | --- | --- | --- | --- | --- |
| types | 6 | 6 | 1 | 115 s | 6/6 | 0 |
| aggregates | 5 | 5 | 2 + 1 | 163 s + 32 s | 4/5 | 1 (`orderable`) |
| schema | 9 | 9 | 1 | 214 s | 9/9 | 0 |
| settings | 7 | 7 | 2 | 292 s | 7/7 | 0 |
| dependencies | 6 | 6 | 4 | 328 s | 6/6 | 0 |
| summary | 7 | 7 | 2 | 463 s | 0/7, then 7/7 | 0 (gate defect, see below) |
| **total** | **40** | **40** | **13** | **about 26 min of agent time; 8 min elapsed** | **39/40 after the gate fix** | **1** |

- **Stacked gate.** The six branches merge with no conflict. On the stack, `check.py kernel` gives
  "57 files, 1079 holes left, kernel problems 0: PASS" in 19 s, and `agree.py` passes 40 of 40 filled
  definitions in 122 s (six module runs).
- **Per-run cost.** One `check.py kernel` run takes about 19 s. One `agree.py --module` run takes about
  20 s, most of it loading the store and evaluating the crate.
- **Waiting.** No filler waited on another: each owned one file. The orchestrator gated each branch as
  soon as its filler reported.

## Defects the gate found

1. **A wrong fill, caught.** `aggregates.orderable` was true for `Bool` and false for `Int`. A
   `case` alternative names no constructor, and the filler took the order from the Rust `matches!`
   (`Int | Str | Time`) instead of the spec's declaration order (`Str, Int, Bool, Time, …`). The
   type check passed it; `agree.py` failed it on a recorded call. It went back to the filler with the
   output and came back fixed in one check run. This shows why the agreement step must stay: the type
   check alone would have let it through.
2. **A defect in the gate itself.** `agree.py` wrote 128-bit literals with one argument. The kernel
   takes two 64-bit words, low word first, so the whole `summary` case file was refused and every
   definition in the module read as failing. This is fixed in `agree.py`, and
   `noema/core/test_agree.py` now refuses the old form. The `summary` filler hit the same wall in its
   own fill and worked around it. The Noema reference card (`docs/noema-lang-reference.md`) does not
   give a 128-bit literal's arity: that is a finding for Noema.

## Bottleneck

**The top cost is looking things up, not writing them.** Every filler spent most of its time finding:

- constructor order and arity from the spec's `type` lines,
- struct field order (`summary` checked 5 struct arities by hand),
- literal forms the card does not show (128-bit integers),
- and the fact that `_` cannot be mixed with constructor patterns.

That last rule made `entity_of` and `is_setting_change` list all 62 `SchemaChange` constructors, and
`dependencies` used two of its four check runs finding it out. Filler time grows with the number of
constructors a hole matches over, not with the length of the Rust: `summary` (463 s) and
`dependencies` (328 s) had the large matches and the struct-heavy bodies.

Evidence: 7 of the 13 check runs were spent on parse or `pattern_shape` errors, not on meaning. The
only wrong meaning came from constructor order.

## Actions

Taken:

- Fixed `agree.py`'s 128-bit literal and added `test_agree.py`.
- `FILLING.md` now says to take constructor order from the spec, prefer one equation per
  constructor, that `_` cannot be mixed with constructor patterns, and how to write 128-bit literals.

Proposed (not done):

- **The skeleton writes the match (done after the wave).** The generator's new rule
  `match-as-equations` writes one equation per constructor, in declaration order, with the
  constructor named and its fields bound. A guard-free `matches!` is translated whole: 17 kernel
  definitions, `orderable` among them, are no longer holes, and the 11 with recorded calls agree.
  A `match` keeps one hole per constructor, pointing at its Rust arm: 82 holes are split this way.
  `noema/core/reskeleton.py` merges a new skeleton into the filled files, keeping all 40 wave-1 fills.
  After the merge, the kernel has 1,066 holes and passes `check.py`.
- **Noema: a default alternative.** A `_` arm after constructor arms would shorten the 62-arm
  matches. This is a language change, for the owner.
- **Gate cost.** Fillers could run `agree.py --def` on their own holes in about 20 s, which would
  have caught `orderable` before it reached the orchestrator. This is the open owner decision on the
  agreement check (WG-7256).

## Next wave

Layer 0 still has holes with recorded calls in other modules, and layer 1 opens up where its callees
are now filled. The next wave should take a larger assignment (about 10 fillers),
including split `match` holes, to measure whether the lookup cost falls.
