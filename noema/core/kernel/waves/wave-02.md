# Kernel wave 2 (WG-7259)

Manager's report. Wave 2 doubled the number of fillers to 10 and was the first wave to run on the
`match-as-equations` skeleton.

## What ran

- **Fillers.** 10 Haiku fillers, each with one worktree and branch (`wave2/<group>`), all based on
  `0141370`.
- **Assignment.** 112 holes whose callees were filled, and each with a recorded call that can be read
  back. Grouped by module, at most 15 per filler. 25 of the holes were already split by constructor.
- **Rules.** The same as wave 1: fillers ran only `check.py`, and the orchestrator (this session) ran
  `agree.py`. The orchestrator, gate and report again ran in one session.
- **Before the wave.** noema-lang was rebuilt after Noema's master was merged in
  (BriceKrispies/noema#22), and the shared spec store was rebuilt once before the fillers started.

## Results

| Group | Holes | Filled | Left as hole | Check runs | Filler time | Gate (own branch) |
| --- | --- | --- | --- | --- | --- | --- |
| ledger | 15 | 15 | 0 | 9 | 824 s | 15/15 |
| segments | 13 | 13 | 0 | 4 | 497 s | 13/13 |
| query_plan | 12 | 11 | 1 | 1 | 204 s | 11/12 |
| summary | 10 | 10 | 0 | 11 | 571 s | 8/10 (2 reach `state` holes) |
| blocks | 9 | 9 | 0 | 1 + 1 | 168 s + 53 s | 9/9 after one bounce |
| evolution | 10 | 9 | 1 | 1 | 300 s | 9/10 |
| definitions | 11 | 10 | 1 | 1 | 201 s | 10/11 |
| state | 11 | 9 | 2 | 5 | 491 s | 9/11 |
| templates | 10 | 9 | 1 | 2 | 264 s | 8/10 |
| misc | 11 | 9 | 2 | 1 | 261 s | 8/11 |
| **total** | **112** | **104** | **8** | **37** | **about 63 min of agent time; 15.6 min elapsed** | |

**Stacked gate.** The ten branches merge with no conflict.

- `check.py kernel`: "57 files, 962 holes left, kernel problems 0: PASS".
- `agree.py` over all 112 definitions: 101 pass, in 21 s.
- **No fill disagreed with the Rust on a value.** The 11 that do not pass:
  - **8 left as holes, each for a stated reason** (next section).
  - **3 fills that reach a hole.** Their recorded calls stop at a callee that is still a hole:
    `summary.admitted` and `aggregates.value_in` reach `state.Record.get`, and
    `automation.automation_principal` reaches `automation.AUTOMATION_PREFIX`. They type-check, but
    they are unverified until those callees are filled.
  - `summary.unready` failed on its own branch for the same reason and passes in the stack, where
    `state.Coverage.covers` is filled.
- **One bounce.** `blocks.rfc3339` was in the blocks filler's list but not filled. It came back filled
  and passing.

## Holes left, and why (findings)

| Hole | Reason | Kind |
| --- | --- | --- |
| `query_plan.order_value`, `evolution.recode` | They call `expr::attribute` and `expr::eval`, which the skeleton refuses (`EvalError` is not a native type). | skeleton: call graph (fixed, see below) |
| `intent.DomainError.describe` | The spec's `ErrorKind` has 20 variants and the Rust `ErrorKind` (model-core) has 40. The spec is missing InsufficientState, Evaluation, InvalidIntent, LimitExceeded, IdempotencyMismatch, SelfAction, LastOwner, ConflictingRoles, ScopeUnknownField, ViewReadOnly, AudienceNotPermitted, ApproverPermission, HoldExpired, StaleHold, AgentCeilingDenies, AgentDenied, AgentAdminPower and AppendOnly. | **spec/code divergence** |
| `templates.apply`, `products.apply` | The error arm is `format!("{other:?} ..")`: Rust `Debug` text of a `SchemaChange`. Nothing in Noema prints a value as Rust `Debug` does. The same pattern is in `ledger.rs`, `search.rs` and `ui.rs`. | missing capability: Debug text |
| `canon.hash_bytes` | SHA-256 in hex. Noema's standard library has only blake3. | missing primitive |
| `limits.encoded_len` | The length of `serde_json::to_string(value)`: serde's externally tagged JSON, with its escaping. | missing capability: serde JSON text |
| `normalise.text_default_emoji` | Unicode emoji properties (`unicode-properties`). There is no table in Noema or in the repo. | missing data |

## Bottlenecks

1. **The call graph missed edges, so blocked holes looked ready.** Five of the 11 non-passing
   definitions trace to this: `order_value`, `recode`, `admitted`, `value_in` and
   `automation_principal`. The graph dropped three kinds of edge:
   - calls to refused items (`expr::eval`);
   - constants read inside `format!`;
   - a parameter's method whose name the std-name stoplist hid (`record.get()`).
   **Fixed** in `75b1473`. The graph now reads macro arguments and format-string captures, resolves a
   method on a parameter of known type exactly, and gives each hole a `blocked_by` list naming the
   refused items it reaches, transitively. That list then showed that **445 of 1,102 holes are
   blocked**, and 429 of them by `expr::eval` alone, because `EvalError` and `Shape` are not native
   spec types. Adding those two types to the native spec is the next step, at the owner's
   direction.
2. **Finding the failing definition took bisecting.** 21 of the 37 check runs went to bisecting a
   type error (summary 8, ledger 5, state 3, and others). The old noema-lang printed only
   "typeErrors". The noema-lang rebuilt from Noema's master names the definition and the mismatch.
   Parse errors gave a position in a deleted temporary file, and `check.py` now maps them to
   `noema/core/<crate>/<file>.nl:LINE:COL`.
3. **Looking things up.** Fillers asked for the same few facts again and again:
   - argument order of `arrFold` (the accumulator comes first), `strSlice` (start and length) and
     `starts_with`;
   - that `con` takes the bare type name, not `adt(..)`;
   - option patterns (`None` as `[]`, then `Some` as `[X]`);
   - field positions in large structs (TenantSchema has 25 fields).
   The constructor-order mistake from wave 1 did not recur: the split holes had their heads
   generated.

## Actions

Taken:

- Call graph fixed and `blocked_by` added (`75b1473`). `check.py` reports source positions.
- `FILLING.md` gains the facts listed under bottleneck 3.

Proposed:

- **Native spec types `Shape` and `EvalError`** (the owner asked for this after wave 2). **Done:**
  blocked holes fell from 445 to 197, and the next blocker is `object_meta.object`, a nested `&mut`
  (rule `mut-ref-nested`), with 195 holes behind it.
- **A generated `Debug` text function per type.** The skeleton knows each type's Rust shape, and
  derived `Debug` output is deterministic, so the generator can write `$<Type>.debug` and the error
  arms can be filled. This is a skeleton capability (WG-7251), not a filler task.
- **Spec: `ErrorKind`.** The spec is 20 variants short of the code. This is a spec/code divergence
  for the owner.
- **Owner decisions:** whether the kernel's SHA-256, serde JSON length and emoji table become Noema
  standard-library capabilities or stay Rust behind an effect boundary.
