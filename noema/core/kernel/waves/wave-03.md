# Kernel wave 3 (WG-7259)

Manager's report. Wave 3 was the first wave after the nested `&mut` rules (`mut-ref-as-value`,
`mut-return-as-lens`) and the `const-literal` rule, and the first merged by definition.

## What ran

- **Fillers.** 10 Haiku fillers, one worktree and branch each (`wave3/<group>`), all based on `366bef8`.
- **Assignment.** 95 holes. Each was either directly checkable (callees filled, readable recorded calls)
  or a callee of such a hole in the same group. `normalise.case_fold` was left out (a 1,486-line table).
- **Rules.** The same as wave 2. Fillers were also told not to write scripts outside their worktree,
  after a wave-2 script in the shared scratchpad shadowed Python's `bisect`.
- **Merge.** `noema/core/merge_fills.py` (new) merges branches one definition at a time, so fillers
  can share a file. It refuses changes outside equations and a definition filled two ways.

## Results

| Group | Holes | Filled | Left | Check runs | Gate (own branch) |
| --- | --- | --- | --- | --- | --- |
| ledger | 11 | 11 | 0 | 5 | in stack |
| object_meta | 7 | 7 (`apply`: 11 of 56 arms) | 45 `apply` arms | 1 | in stack |
| products | 7 | 6 | 1 | 3 | in stack |
| segments | 11 | 10 | 1 (`reads_of`) | 4 | in stack |
| definitions | 9 | 9 | 0 | 4 | 5/5 |
| search | 9 | 8 (`apply`: 2 arms) | `tokens_of`, other `apply` arms | 7 | in stack |
| aggregates | 11 | 9 | 2 | 2 | 4/9 (5 reach holes) |
| evolution | 8 | 8 | 0 | 2 | in stack |
| query_plan | 12 | 12 | 0 | 2 | 10/10 |
| blocks | 10 | 10 | 0 | 4 | in stack |

**Stacked gate** (all ten merged, `4edcd11`):

- `check.py kernel`: "57 files, 749 holes left, kernel problems 0: PASS".
- `agree.py` over the 95 assigned definitions: **64 pass. No fill disagreed with the Rust on a value.**
  The 31 that do not pass:
  - 17 have no recorded call: no Strata test reaches them directly. Most are checked through a caller
    that passes (e.g. `object_meta.object` and `.put` through `object_meta.apply`).
  - 3 have recorded calls the gate cannot read back (`products.entity`, `DomainError.new`,
    `triggers.reads`: the value's type has no `Debug` in the recorder).
  - 11 reach a callee that is still a hole (`settings.resolve`, `segments.reads_of`,
    `search.tokens_of`, `aggregates.depends_on`, `state.Record.get`, `summary_check.month_start`).

## Left with a reason

- **Rust `{:?}` Debug text in a message** (FILLING.md): the catch-all arms of `object_meta.apply` (45)
  and `search.apply`. Same finding as wave 2: Noema needs a Debug rendering, or the messages change.
- **`search.tokens_of`**: needs Unicode `is_alphanumeric` and `to_lowercase`; Noema has ASCII only.
- **`products.ledger_limit_ref`**: parses with the newtype constructors (`LedgerUnit::new` ...), whose
  pattern and length rules live in model-core and have no Noema counterpart. Two fillers made the same
  judgement call the other way (`ledger_transaction.max_legs`, `automation.automation_roles`,
  `duties.effective`): they skipped a `::new` validation because the value is a valid constant or a
  key of a validated map. Both are correct for the inputs that can reach them, but **the spec does not
  state the invariant**. Finding: the newtype constraints belong in the native spec, so fills can
  call one validator.
- **`aggregates.depends_on`**: needs `aggregates.walk`, which the generator refused.
- **`summary_check.month_start`**: an unbounded `loop` over years; the def takes one argument, so a
  faithful version needs a helper the skeleton does not declare. Finding: the generator should
  translate `loop` with loop-carried state into a recursive helper.

## Manager's corrections

- **`search.field_tokens(List)`**: the filler joined with a space and a leading separator, believing
  `.nl` strings have no escapes. They do (the spec uses `\n`). Rewritten to join exactly as
  `pieces.join("\n")`. FILLING.md now says so.

## Bottlenecks (for the next wave)

- **Waves were too narrow.** Assigning only holes whose callees were filled kept waves at about 100
  holes. A filler does not need its callees filled: it calls them by id. Wave 4 therefore assigns
  every fillable hole (691) at once, to 20 fillers, and the gate runs in dependency order afterwards.
- **Bracket balance** was the most common failure (about half of all failed check runs). Fillers that
  generated long bodies with a script and a balance check did best. FILLING.md now says so.
- **`check.py` sometimes says only `typeErrors`**, with no definition, when the error has no source
  position (two fillers lost time here). Wrong struct-pattern arity is the usual cause.
- **Field positions of large structs** (TenantSchema has 25) are counted by hand. A generated table
  in FILLING.md would remove a class of errors.
