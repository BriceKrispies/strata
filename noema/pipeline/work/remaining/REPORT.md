# WG-6896 report — remaining spec sections in typed Noema form

Parent WG-6882. Deliverables in this directory (`out/strata-store/native/work/remaining/`):

| file | contents |
|---|---|
| `convert_remaining.py` | importable converter; `__main__` emits both `.nl` files + `census.txt`; arg `census` writes census only. Imports `convert.py` read-only (no edits to it or any repo file). |
| `strata-remaining.nl` | module `strata.types`: 42 new `$Spec*` types + typed values for 24 case tables and 13 performance items (37 value defs, 192,298 bytes). |
| `strata-fixtures.nl` | module `strata.fn`: 170 `$fixture_<id>` defs (2,343,632 bytes). |
| `census.txt` | generated per-section typed/fallback/refused counts with evidence. |

## Counts (typed / fallback / refused)

| section | typed | fallback | refused |
|---|---|---|---|
| exampleFixtures (170) | 170 | 0 | 0 |
| caseTables (24 tables, 388 rows) | 24 | 0 tables (see prose columns) | 0 |
| performance model (2+9+2) | 13 | 0 | 0 |

"Fallback" for fixtures means a subvalue built through the generic
`json`/`plain-json` mapping; that code path exists (typed `Json` ADT) but is
never exercised by these fixtures (0 encounters in the elaborator stats).
Refused fixtures would be emitted as `hole(...)` stubs naming the reason,
mirroring `convert.py`'s refused-function stubs; there are none, and the
emitted fixtures file contains no `hole(` at all.

## Fixture census and design decisions

- All 170 fixtures carry a stated `type` (29 distinct; 23 are named types in
  `strata.types`, the other 6 are `option<…>`/`list<…>` wrappers).
- Usage cross-reference against function examples in the small dump:
  1,108 `{"fixture": …}` references to 166 distinct fixtures; expected type
  at every reference path (param/return, descending maps/lists/structs)
  equals the stated type — 1,108 agree, 0 disagree, 0 undeterminable.
  4 fixtures are unreferenced: `fx-ancestry-cycle`, `fx-ancestry-four-level`,
  `fx-org-example-cycle`, `fx-org-example-paths`.
- Elaboration is by stated type over the already-emitted `strata.types`
  types, using `convert.py`'s `variants_of`/`render_ty`/`con_term`/
  `con_option` and the same array/set/map construction patterns as the fn
  converter (`arrEmpty`/`arrPush`, `std.set.of_array` with `cmp(…)`,
  `std.map.empty`/`std.map.insert`). Encodings encountered, all counted in
  `census.txt`: external-tagged unions (3,338), unit-variant strings (2,542,
  incl. `Value.Null` as `"null"` — 60 sites), declared internal tags (0 in
  these fixtures). Struct fields match declared fields exactly wherever
  present (extra fields would be a named refusal; none occurred).
- Missing optional fields become `None` (6,948 instances, mostly
  `tenant-schema`/`field-def` optionals omitted by the fixture generator);
  explicit `null` option fields likewise (402).
- No invented encodings: plain-scalar mappings for `value`/`plain-json`/
  `json-number` and flattened-union guessing were removed after audit —
  they were unexercised, and a plain scalar in a variant slot is now a named
  refusal. String constraints (pattern/maxLength) are not re-enforced,
  consistent with `convert.py` v1's recorded limitation.

Fixture location decision: `strata.fn` (`$fixture_<snake id>`), mirroring
`strata-fns.nl`, because fixtures are function-example arguments (1,108
references). Case-table/performance values sit with their new types in
`strata-remaining.nl` (`strata.types`), because those types are new here
rather than already emitted. The split also keeps the 2.3 MB fixture file
separate from the 192 KB of new spec types.

## Case tables

One row ADT per table (`$SpecCaseTable<Slug>Row`, 24 types) plus one generic
container `$SpecCaseTable(R)` (`id`, `title`, `document`, `path`, `columns`,
`intro`, `outro`, `rows`). The markdown body is parsed (heading excluded;
intro/outro prose kept as `array(str)` lines — 0 outro lines in the data);
there is no whole-body text blob. Column typing is evidence-based per
column over all rows: `u64` (Bound, Instances), `f64` (Objective),
`array(f64)` (Bounds), `option(f64)` (Threshold), `option(str)` where cells
are empty or, for `cases-budget-measurement.Telemetry` only, `-` (56 cells;
the table intro defines `-` = measured by drill/benchmark, not telemetry).
The other 95 columns are free prose in every cell and are `str` — the
cells' native type; `census.txt` lists each. `f64` cells are emitted as
`lit(f64(<IEEE-754 bits>))`, the Noema literal form (see Open questions).

Source discrepancies (body used as evidence): `rowCount` is stale in 3
tables — `cases-copy-classes` 8 vs 21 parsed rows, `cases-agent-safety-corpus`
21 vs 22, `cases-budget-measurement` 61 vs 64. Declared `columns` match the
body headers in all 24 tables.

## Performance model

Regular ADTs generated from the observed vocabularies (first-appearance
order): `$SpecPerfResource`/`$SpecPerfWorkload`/`$SpecPerfRequestClass`
with id newtypes, `$SpecPerfSource`, `$SpecPerfStartAt`
(`Instant`/`Uniform`), `$SpecPerfDuration(us: u64)`, and enums
source-kind `assumed|measurement`, resource-kind `pool|threads`, discipline
`fifo`, workload-kind `population`, outcome `ok|timeout`. Durations parse
to integer microseconds (units seen: `us`, `ms` only; `200 ms` → 200000).
Value defs: `$resource_perf_writer`, `$workload_perf_8`, …,
`$request_class_perf_write`, … (13).

## Verification (Python + `noema-lang check` only; no builds, no emit/commit)

- `strata-remaining.nl` checks standalone: 224 objects, 0 holes.
- Types + fixtures combined check: 2,416 objects, 0 holes in 1,250 defs
  (fixtures alone cannot resolve `strata.types.*` without `--db`, as
  expected). Types + remaining + fixtures combined: 2,640 objects,
  587 types, 0 holes in 1,371 defs.
- Independent recounts: 170 unique fixture defs matching source ids;
  per-table row-constructor counts match a separate body-row recount;
  telemetry bucket bounds decode from emitted f64 bits to exactly
  `[0.005 … 10]` and `[1 … 256]`; perf durations spot-checked
  (`1 us`, `200 ms` → 200000).
- Name collisions scanned against all existing `native/*.nl` definitions
  (983 taken names): none for any new `$Spec*`, `$case_table_*`,
  `$resource_*`/`$workload_*`/`$request_class_*`, `$fixture_*` name.

## Integration notes

- Seed ids superseded: `work/specstore/seed-specstore.nl` holds JSON-text
  note objects `strata.spec.<id>` for all 207 items converted here
  (24 case tables + 170 fixtures + 13 perf items; verified present, 8,175
  seed objects total). Our defs have different ids
  (`strata.types.…`, `strata.fn.$fixture_…`, `strata.types.$case_table_…`),
  so nothing collides mechanically — the integrator should drop or repoint
  those 207 seed note objects when committing the typed files, or the
  JSON-text copies remain alongside the typed forms.
- Commit order that checks cleanly: `strata-types.nl` (existing) +
  `strata-remaining.nl` (module `strata.types`) + `strata-fixtures.nl`
  (module `strata.fn`), per the combined check above.

## Open questions

1. Stale `rowCount` in the 3 case tables above — fix upstream in the spec,
   or accept body-derived counts (as emitted here)?
2. `convert.py` emits decimal fractions inside `lit(f64(…))` (e.g.
   `f64(1.5)`), which current `noema-lang check` refuses ("a number is a
   decimal integer"); the accepted form is the integer bit pattern. This
   affects the existing fn conversion, not only this workstream — flagging
   for the parent, since `convert.py` was read-only here.
3. `cases-budget-measurement.Telemetry` `-` → `None` rests on the table
   intro's definition; confirm that reading at integration.
