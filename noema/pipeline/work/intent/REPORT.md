# WG-6893 report - Strata intent sections -> typed Noema definitions

Parent WG-6882. Deliverables in this directory (`out/strata-store/native/work/intent/`):

| file | what |
|---|---|
| `convert_intent.py` | importable converter (guard `__main__`; `--census-only` prints census and writes nothing; default run writes the two files below). Python only, imports `convert.py` read-only. |
| `strata-intent.nl` | 131 lines, 118,828 bytes: module `strata.types`, 34 types, 34 derive lines, 37 doc notes, 3 singleton defs. |
| `census.txt` | per-section counts, full field census (presence/kinds/distinct/range, xref per field), nested-shape inventory, refusal taxonomy. |
| `probe.nl` | tiny probe (kept as evidence): one `arrow(unit,…)` singleton def with map/array/option terms; passes `noema-lang check --in probe.nl` (9 objects, 0 holes/refusals, kernel check skipped without `--db`). No emit/commit was run. |

Run: `python convert_intent.py` (regenerates both outputs beside it).

## Totals (coordinator-recomputable from census.txt)

- Items: **1,460** (1,457 list items + 3 singleton values).
  Typed **1,460 (100.0%)**, JSON-text-fallback **0**, refused **0**.
- Types: **34** (19 section roots + 15 nested), every one `[eq, cmp]`
  (convert.py fixpoint; all field types are str/int/bool/array/option/map
  over able types, so nothing is un-derivable).
- Schema fields: 150 counted once per variant across the 34 types
  (per-section field counts in census.txt); fallback fields: none.

## Design decisions per section

Field order = dump order; field names = snake_case of JSON names
(`convert.snake` + camelCase split in `snake_json`); absent-in-some-items
fields become `option(...)` from measured presence. JSON ints -> Noema
`int` (unbounded, no invented width). All scalar label/xref fields stay
`str` (see "Cross-references" below).

| section (items) | type(s) | decision notes |
|---|---|---|
| decisions (593) | `$SpecDecision` | `decided` 529/593, `source` 100/593, `owner` 19/593 (only value `owner`), all `option(str)`. `decided` is date text `YYYY-MM-DD`, kept `str` (not `Timestamp` i64-ms). |
| goals (149) | `$SpecGoal` | flat; `stage` ∈ R0..R4 is an xref to releaseStages.ref (stays str). |
| nonGoals (29) | `$SpecNonGoal` | flat; `horizon` is prose lead-in text, stays str. |
| boundaries (47) | `$SpecBoundary` | `contracts: array(str)` (contract-id xrefs); `neverQueued: option(bool)` present 7/47, always `true` when present - `option(bool)` preserves absent ≠ false. Feeds integrityRules. |
| constraints (35) | `$SpecConstraint` | flat. |
| openQuestions (20) | `$SpecOpenQuestion` | flat (`id, statement, ref`). |
| assumptions (15) | `$SpecAssumption` | flat; no `ref` field exists (unlike most sections). |
| releaseStages (5) | `$SpecReleaseStage` | `milestones` kept `str` as written (`"1, 2"` column; vocabulary itself documents it as-written). See open questions. |
| milestones (17) | `$SpecMilestone` | `number: int` 1..17; `stage` (R-ref) and `stageRef` (r-id) both str xrefs, kept distinct as in source. |
| terms (106) | `$SpecTerm` | flat. |
| documents (65) | `$SpecDocument` | `path` is one distinct value (`specifications/spec.jsonc` ×65), still a real `str` field. |
| sections (360) | `$SpecSection` | `level: int` 1..11, `order: int` 1..3009, `document` xref to documents.id. `body` is the Markdown text - a `str` field of the ADT, exactly as in source (not converted prose). |
| views (6) | `$SpecView`, `$SpecViewDisplay` | `display` absent 4/6; present shapes are mutually exclusive single-key objects -> union `ColorBy(color_by: str) \| Depth(depth: int)`, field `option(adt(...))`. |
| integrityRules (2) | `$SpecIntegrityRule` | `basis: array(str)` decision-id xrefs; `rule`/`severity` text as written. |
| environments (4) | `$SpecEnvironment`, `$SpecEnvironmentGuarantee`, `$SpecEnvironmentGuaranteeValue` | guarantees (13 objects): `value` is `int` ×11 / `str` ×2 -> union `Number(v: int) \| Text(v: str)` (typed, not text); `unit: option(str)` 4/13; `source` xref stays str. |
| identities (4) | `$SpecIdentity` | `id` (`u-…`) + `element` slug, both str. Semantics of `element` flagged below. |
| system (1) | `$SpecSystem` + 5 nested | `generation.errorKinds: map(str, int)` (HTTP codes), `errorBody.runtime: map(str, str)`, `gateway{prefix}`, `telemetry.services[]` own ADT. + `$spec_system` def. |
| exegra (1) | `$SpecExegra` | Census correction to the brief: the dump value is the **string** `"0.1"`, not an object. Newtype `SpecExegra(v: str)` + `$spec_exegra` def. |
| vocabulary (1) | `$SpecVocabulary` + 7 nested | keyed dicts -> `map(str, <value ADT>)`: entityKinds (12), relationshipKinds (1: `controls`), verificationMethods (6); `properties` in entityKinds is `map(str, $SpecVocabularyProperty)` (76 objects), top-level `properties` is `array($SpecVocabularyPropertyDef)` (50 objects) - two ADTs mirroring the two source shapes exactly (the top-level list has no `required` field; entityKind properties do). `direction{control,data}` own ADT. Field names `type`/`class` kept (precedent in strata-types.nl). + `$spec_vocabulary` def. |

## JSON-text fallback list (with evidence)

**None - zero fields.** Every nested shape was enumerated by walking the
dump (census.txt "JSON-text fallback fields (evidence)" inventory):
views.display (2 shapes), guarantees (value int/str split, unit optional),
system.generation/errorBody/gateway/telemetry (+services), and all four
vocabulary subtrees (entityKinds×properties×items, properties list,
relationshipKinds×direction, verificationMethods). Each maps to a declared
ADT/map/union above; the converter's census walk *refuses* any field or
shape not declared in its schemas, so a future dump drift fails loudly
instead of silently degrading to text. Value-kind census over the 19
sections: only str/int/bool/list/dict occur (no floats, no nulls); the
only control character anywhere is `\n`, escaped by `nl_str`.

## Cross-reference id fields (stay `str`, per field)

Documented in census.txt on every field line (`XREF[...]`) and in each
type's doc note. Summary: every section's own `id`; spec `ref` strings
(D-/G-/NG-/B-/K-/Q-/R-/RM-… as written); `goals[].stage`,
`milestones[].stage` (release-stage refs), `milestones[].stageRef`
(releaseStages.id), `sections[].document` (documents.id),
`boundaries[].contracts[]` (contract ids), `integrityRules[].basis[]`
(decision ids), `guarantees[].source` (decision/assumption ids),
`releaseStages[].milestones` (as-written number column, see open
questions), `identities[].element`, telemetry `services[].component`
(component ids), `errorKinds`/`runtime` map keys, and vocabulary
`entityKind.section`, `property[.items].ref[]`, `propertyDef.entity`,
`relationshipKind.parent`. Rationale: Noema `entity` needs a parent
container + collection path + refusal code; these flat dump lists state
no container (same decision as WG-6883 records), so references are typed
`str` fields of real ADTs, not invented entity links.

## Singletons (decision + justification)

Struct type(s) **plus** a nullary def returning the full typed value:
`def $spec_system :: arrow(unit, [], adt(strata.types.SpecSystem, [])).`
`$spec_system(_) := con(...)` - the `arrow(unit,…)`/`_` shape from
`examples/noema-lang/app-agreement/view-cases.nl`, term shapes from
convert.py (`arrEmpty`/`arrPush`, `std.map.of_entries` over Tuple2
entries with `cmp(str)`, `con(std.Option,…,'Some'/'None')`). Justification:
each singleton section has exactly one value, so the typed value belongs
in the file; type+note-only would leave the values as prose in a doc
note, i.e. JSON-text-by-note. The tiny probe of exactly this shape
passes `noema-lang check` (see header table); the full file was **not**
checked/emitted (beyond the allowed tiny probes), so the coordinator's
merge should run the kernel check on it.

## Integration notes (seed-specstore supersession)

Verified against `work/specstore/seed-specstore.nl`: all **1,460**
entities of these 19 sections are currently seeded there as
`object('strata.spec.<slug>', note(..., "<compact JSON>"))` (593 decisions,
149 goals, …, 360 sections, …, `strata.spec.strata` for system,
`strata.spec.exegra`, `strata.spec.vocabulary` - each exactly once).

- **Superseded by this file (value level): the 3 singleton seed objects**
  `strata.spec.strata`, `strata.spec.exegra`, `strata.spec.vocabulary`.
  When landing `strata-intent.nl`, drop those three `object(...)` lines
  from the seed (no object-id clash either way - the typed defs are
  `strata.types.spec_system` etc. - but keeping both would leave two
  canonical representations of the same singleton).
- **Not superseded: the 1,457 list-section seed objects.** This file
  converts the shapes (types); it does not emit instances, and no
  `$Spec*` type here carries `strata.spec.*` note links. Those seeds stay
  as the instance record until an instance/container design exists
  (entity decls need a container - see open questions). Landing this file
  therefore conflicts with nothing in the seed.
- Placement: the file is `module strata.types.` like WG-6883's
  `strata-records.nl`/`strata-contract-types.nl`; append it to the
  types module at merge. Name-collision scan at build time (7,616 types
  in strata-types.nl + boundary + behaviors): **no collisions** with the
  34 `$Spec*` names or the three `$spec_*` defs.

## Open questions for the coordinator

1. **`releaseStages[].milestones`** (`"1, 2"` text): kept `str` (source
   column as written; vocabulary documents it so). Parsing to
   `array(int)` is possible (values are comma lists of 1..14) but loses
   as-written fidelity - flip if you want it parsed.
2. **Closed-vocabulary string fields left `str`**: `documents[].role`
   (6 values, enumerated in vocabulary itself), `goals[].stage` /
   `milestones[].stage` (5, but xrefs - rule says str),
   `integrityRules[].severity` (1 distinct value), `views[].projection`
   (5), vocabulary `property.type` (7 tag values),
   `verificationMethods` map keys, etc. Enums for role/projection/
   property-type are easy wins if wanted; census.txt gives distinct
   counts per field. Taken: str (faithful mirror; enums would reject
   future dump values instead of refusing visibly).
3. **`decisions[].decided`** date text kept `str`. A `$SpecDate`-style
   newtype over `str` is a trivial add if a date type is wanted;
   `Timestamp` (i64 epoch ms) would misrepresent it.
4. **`identities[].element`** semantics are opaque from the dump (4
   `u-…` ids with element slugs `change-set-text`, `state-need`,
   `cover-gateway-session-flow-impl-outage-1/2`). Kept as str pair;
   confirm provenance before any instance design built on them.
5. **Instances/containers**: emitting the 1,457 list items as typed
   values needs a container/entity design decision (parent type +
   collection path + refusal codes), as WG-6883 found for records.
   Not attempted here.
6. **`$SpecVocabularyProperty` vs `$SpecVocabularyPropertyDef`** are
   deliberately separate (two source shapes). A single unified ADT with
   `option(entity)`/`option(name)` is possible if the coordinator prefers
   one descriptor type.
