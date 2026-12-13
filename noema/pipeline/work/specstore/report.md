# WG-6887 report — Strata spec-store seed for the non-typed sections

Parent: WG-6882. Deliverables in this directory (`out/strata-store/native/work/specstore/`):

| file | what |
|---|---|
| `seed_specstore.py` | importable generator + structural validator (guard `__main__`; Python only, no lake/noema-lang run) |
| `seed-specstore.nl` | 8,175 Tier 0 note clauses, 5,624,234 bytes, SHA-256 `32a02361640a6adacae8e8aa47011bd9fffab49c9abfd1613b1a3f3d39d72e6a` |
| `census.txt` | per-section counts/bytes, collisions, refusals (written by the module's `__main__`) |
| `report.md` | this report |

Run: `python seed_specstore.py [--dump PATH] [--out PATH] [--census PATH]`
(default dump: `C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-full.json`;
outputs default beside the script). Importing the module has no side effects.

## Coverage: all 58 dump sections accounted

The dump has 58 top-level sections / 11,532 entities (3 singleton sections count
as 1 entity each). Partition is by whole section:

- **Seeded here: 52 sections, 8,175 entities, 0 refused.**
- **Already covered elsewhere (excluded wholesale, not duplicated): 6 sections,
  3,357 entities** —
  `types` (540), `records` (228), `contracts` (441): boundary typed conversion;
  `functions` (364): WG-6875;
  `behaviors` (424), `events` (1,360): WG-6886.
- Seeded JSON (per-entity compact sum) = 4,511,507 bytes; the excluded sections
  account for the remaining 4,530,656 of the dump's 9,042,163 JSON bytes.
  Largest seeded sections: `claims` 3,837 entities / 2,261,176 JSON bytes /
  2,778,680 emitted bytes; `scenarios` 957; `faults` 911; `decisions` 593.
  Full per-section table is in `census.txt`.

### Sections beyond the brief's named list — coordinator please confirm

The brief named 30 seeded sections. The other 22 seeded sections are seeded
because they are in the dump, are not in the already-covered list, and leaving
them out would leave spec sections unaccounted: `components`, `relationships`,
`validations`, `screens`, `forms`, `actions`, `liveBindings`, `retentions`,
`copies`, `errorMessages`, `languages`, `featureFlags`, `delegations`,
`tokenScopes`, `grants`, `roles`, `plans`, `capabilities`, `quotas`, `meters`,
`retries`, `exampleFixtures`. These are the boundary/frontend/performance
remainder plus function fixtures. **Risk to check before integrating:** if any
other workstream intends to *type* one of these 22 (rather than
types/records/contracts only), its typed file must not also emit
`strata.spec.*` notes for the same entities — a duplicated object id in one
snapshot is refused by `parseObjects` (`Noema/Lang/Store.lean`). Seeding them
as notes now is the safe default: the entities exist in the store with full
fidelity and can be re-typed later under the same or a new id scheme.

Area-part items inside shared sections, by id prefix (dump counts):
`fe-` claims 106 and `ds-` claims 211 are seeded (they sit in `claims`);
`ds-` items in `faults` (31) and `scenarios` (63) are seeded with those
sections; all `perf-` items in `resources`/`requestClasses`/`workloads` are
seeded (25 seeded objects carry `perf-` ids in total). The `ds-` items inside
the covered sections — `events` 96, `behaviors` 35 — are **not** seeded here:
the covered sections were excluded wholesale to avoid splitting one section's
id space across two workstreams. If WG-6886 is *not* covering those `ds-`
behaviours/events, say so and they can be added by removing the section from
`COVERED` in the module (nothing else changes).

One manifest discrepancy: `specifications/spec.jsonc` lists a `presentations`
section (→ `boundary.jsonc`), but the dump has no `presentations` key. It is
therefore not counted in the 58. Coordinator: confirm the dump exporter drops
it because it is empty/absent, or re-export with it.

## Naming scheme and rationale

One note object per entity:

```
object('strata.spec.<slug>', note('strata.spec.<slug>', "<compact JSON of the entity>")).
```

- **Slug = `slugOf(id)`** exactly as in `Noema.Lang.Elab` (lower-case, `_`→`-`,
  `:`→`.`), no invented REQ-/AC- renaming. E.g. goal `g-1` →
  `strata.spec.g-1`; claim `m-link-accepted-once` →
  `strata.spec.m-link-accepted-once`; frontend claim `fe-001` →
  `strata.spec.fe-001`. The original id (and for claims also the upper-case
  `ref`, e.g. `"FE-001"`) is preserved verbatim inside the JSON note text.
- **Singletons:** `exegra` (the string `"0.1"`, no id) → `strata.spec.exegra`,
  note text `"0.1"` (a JSON string, so the type is not lost);
  `vocabulary` (no id) → `strata.spec.vocabulary`;
  `system` (id `strata`) → `strata.spec.strata` by the literal id rule.
  `strata.spec.system` would read better and is free, but it would break the
  "slug of the entity's id" rule — flagging as a coordinator choice; changing
  it is a one-line change in `_source_id` if wanted.
- **Order:** emitted in object-id order (the canonical snapshot order of
  `Noema/Lang/Store.lean`), one clause per line, ids always single-quoted as
  in `seed-spec-strata.nl`. (The Lean printer will later unquote ids that are
  bare-atom-valid, e.g. `strata.spec.kernel` — a semantic no-op; see
  integration notes.)
- **Note text = compact JSON, full fidelity:** `json.dumps(entity,
  ensure_ascii=False, separators=(",", ":"))`, field order as in the dump,
  no fields dropped, numbers/booleans/null preserved as JSON values.

### The REQ/AC mapping question (flagged, not decided)

`claims` mixes kinds — requirement 2,944 / invariant 433 / temporal 420 /
structural 40 — under ids like `m-…`, `krn-…`, `fe-…`, `ds-…`, `ten-…`.
Per the brief I did **not** invent a mapping to REQ-/AC-/TEST- tokens
(`Noema.Lang.Surface.specPrefixes`). On this dump `slugOf` is injective over
all 11,532 ids (see collisions), and the original id survives inside the note,
so the mapping id→slug is bijectively recoverable from store content alone.
If the coordinator later wants requirement claims under sugared spec tokens,
that needs an explicit id→token table (and a collision check against the six
slice ids in `seed-spec-strata.nl`, `ac-strata-*`/`test-strata-*`), because
gate code derives claim ids from spec-note slugs (`claimOfSpecNote`,
`Elab.lean:64`) — renaming slugs after typed files exist would break that
derivation unless the typed side is regenerated too.

### Collision census

**Zero collisions.** Every seeded slug is unique across the 52 seeded
sections, and the module also checks the covered sections: 3,357 covered
entities, 0 global (seeded+covered) collision groups. No entity was
disambiguated on this dump. The resolution path is implemented and tested on
synthetic in-memory data: a colliding group is disambiguated for *every*
member as `<slug>.<slugOf(section)>`, and any remainder (duplicate id inside
one section, or a disambiguated slug owned naturally by another entity) is
numbered `-2`, `-3`, … in dump order. Census records any use, by name.

Also verified: no seeded slug starts with `ac-` or `test-`, so none of these
notes will be misread by the gate audit's AC/TEST special cases
(`Gate.lean:207-216`); and the overlap with the pre-existing
`seed-spec-strata.nl` is 0 of its 6 ids (computed by the module when the
sibling file is present).

## Escaping and refusals

Tier 0 string escaping follows `Term.lean` (`escapeInto`/`lexQuoted`):
`\"`, `\\`, `\n`, `\r`, `\t` short; other C0 controls and DEL as `\xHH`.
JSON encoding already escapes C0 controls (`\uXXXX`/`\n` in the JSON text,
which the Tier 0 escaper then backslash-escapes), so on this dump **0 seeded
entities needed a `\xHH` escape and 0 were refused**. Refusal-by-name is
implemented for: missing/non-string `id` in a list element, ids containing
control characters or lone surrogates, non-JSON values (`allow_nan=False`),
and note text that cannot be UTF-8 encoded (lone surrogates) — each would be
named in `census.txt` with section/index/id/reason. For the record, the
dump's only raw DEL/U+0001-bearing entity sits in the covered `functions`
section; had it been seeded, DEL would have escaped as `\x7f`.

## Sections I judge should be typed .nl instead (coordinator decides)

Seeded as notes now for completeness; these are the candidates to re-type,
in the order I would do them:

1. **`claims`** — the strongest candidate. Structured `kind`/`models`/
   `evaluate` (method, scenarios, expr, negatives)/`faultModel` fields, and
   it is the requirement core other files gate against. Typing needs the
   WG-6886 behaviour/scenario/fault vocabulary and the function expression
   language, so it should follow those. Note the gate derives
   `strata.claim.<slug>` from the spec note (`claimOfSpecNote`), so typed
   claim props would *pair with* these notes, not replace them.
2. **`vocabulary`** — one 26 KB opaque singleton that defines entity kinds,
   properties, relationship kinds and verification methods: the spec's own
   schema vocabulary. As typed enums/defs it would be enforceable; as a note
   it is inert text that typed converters must re-read from JSON.
3. **`scenarios` / `faults` / `imports` / `failureModes` / `faultModels` /
   `uiScenarios`** — behaviour-model adjacent; WG-6886's typed
   behaviours/events will reference scenario/fault ids, so a typed form
   following WG-6886 would make those references checkable instead of textual.
4. **`components` / `relationships`** (57/174) — a typed graph over the
   vocabulary's kinds.
5. **`caseTables`** (24) — tabular rows; typed lists would preserve cell
   typing, notes preserve order/content exactly.
6. **`exampleFixtures`** (170) — fixtures the WG-6875 function examples
   reference; typing them with the functions would close that loop.
7. **Frontend remainder** (`screens`, `forms`, `actions`, `liveBindings`) —
   a typed UI model is plausible later; the notes keep every reference string
   intact meanwhile.

Everything else I judge correctly seeded as notes: the prose sections
(`goals`, `nonGoals`, `decisions`, `terms`, `documents`, `sections`,
`assumptions`, `constraints`, `openQuestions`, `boundaries`, `releaseStages`,
`milestones`, `views`, `environments`, `integrityRules`, `identities` —
statements and rationale are the content), and the small heterogeneous
boundary/performance data (`copies`, `errorMessages`, `languages`,
`featureFlags`, `delegations`, `tokenScopes`, `grants`, `roles`, `plans`,
`capabilities`, `quotas`, `meters`, `retries`, `validations`, `retentions`,
`resources`, `requestClasses`, `workloads`), where typing would need a new
schema per section for little gain over exact JSON text.

## Integration notes for the coordinator

1. **Commit order: this seed first.** Commit `seed-specstore.nl` into the
   store before any typed `.nl` file that references `strata.spec.*` ids
   (WG-6886 behaviours/events referencing claims/scenarios/faults, typed
   boundary files referencing vocabulary/components, etc.), so gate lookups
   resolve. The typed files that exist today (`strata-types.nl`,
   `strata-fns.nl`) contain no `strata.spec.` references, so nothing already
   landed depends on this order — but do not land referencing typed files
   first.
2. **Placement/name:** copy to `out/strata-store/native/seed-specstore.nl`
   (distinct from the slice `seed-spec-strata.nl`; overlap verified 0).
   `parseObjects` refuses a duplicated id within a committed text, so the
   seed and any typed file emitting spec notes must be disjoint — see the
   22-section warning above.
3. **First `fmt` is expected to touch lines cosmetically:** canonical
   printing sorts by id (already sorted) and unquotes bare-atom-valid ids
   (`strata.spec.strata`, `strata.spec.kernel`, `strata.spec.exegra`, …).
   No semantic change; both quoted and bare forms parse to the same id.
4. **Do not run the generator blindly on a new dump without checking the
   census:** section partition is the `COVERED` table in the module; a new
   section in a future dump is seeded by default and counted, a renamed
   covered section would silently become seeded — the census totals make
   that visible (58 sections / entity reconciliation line).
5. No lake/cargo/noema-lang commit was run for this workstream (per
   constraints); the coordinator's commit + `fmt`/`roundtrip` on the combined
   store is the remaining check. The file is 5.6 MB / 8,175 clauses, within
   the reader's size-based fuel.

## Verification performed (Python only)

- Module `__main__` validates before writing: structural parse (balanced
  quotes/parens per clause, clause shape, id equality, no duplicates) plus
  full round-trip — every note text unescaped, JSON-parsed, and compared
  equal to the source entity. 0 errors.
- Independent reconstruction check (separate regex/JSON decode path, not the
  module's escaper): 8,175 lines, ids unique and sorted, decoded entities
  equal the dump's seeded entities exactly — 0 missing, 0 extra, 0 mismatches.
- Negative tests: the validator rejects unbalanced parens, unterminated
  strings, duplicate ids, object/note id mismatch, bad escapes, `%` comments
  outside strings, and raw tabs inside strings; the escaper refuses lone
  surrogates and round-trips quotes/backslashes/controls/unicode.
- Determinism: rebuild-and-render reproduces the emitted file byte-for-byte
  (SHA-256 above); census totals reconcile (8,175 emitted + 0 refused +
  3,357 covered = 11,532 dump entities).
