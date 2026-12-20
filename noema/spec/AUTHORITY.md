# The `.nl` fragments are the authority (WG-7255)

Every fact an emitter in `noema/pipeline/emit/` reads is typed data in these fragments: a type
plus `def`/value clauses, read through `nlparse.Evaluator` or `emit/spec_facts.py`. A
`note $X :: doc("...")` is documentation for people. No tool parses it.

`emit/test_no_doc_notes.py` enforces this. It checks four things:

1. The `.nl` parsers drop note text. A sentinel note is seeded and must not appear in the parse.
2. No emitter source reads a `notes` table, matches `:: doc(`, or parses a `note` clause, except in
   the parsers that skip notes.
3. If every note's text is replaced by a sentinel, the emitters get exactly the same inputs.
4. The converters below report "up to date" in `--check` mode, and the note checks below pass.

## Before: emitters that parsed doc notes, and where each fact lives now

| Consumer (before WG-7255) | Notes read | Facts it extracted | Typed home now |
|---|---|---|---|
| `type_decls/types_emitter.py` `parse_note` (also `regenerate.py`, `fns/spec_model.py`, `fns/bridge.py`, `web_e2e/web_language.py`, `lang/lang_render.py`) | 01 | id, kind, declared-by, constraints, union encoding, wire case, enum values, variant shape/spec name, field spec names, required/double-option fields, shared paths, name, description | **new** `26-types.nl` `SpecType` (+ `SpecTypeConstraints`, `SpecTypeEncoding`, `SpecTypeShape`, `SpecTypeField`, `SpecTypeOptfield`, `SpecTypeShared`) |
| `records_contracts_routes/emitters.py` `TypeFacts`, `native_spec.py` `_types`, `web_e2e/other.py` `_type_note`, `web_e2e/other_sat.py` `_note_facts` | 01 | kind, constraints, wire, field names | `26-types.nl` |
| `type_decls/boundary.py` | 01, 06 | type ids; contract implementedBy / deployment / realisation / error types | `26-types.nl`; `SpecContract` (`20-spec-sections.nl`) |
| `records_contracts_routes/emitters.py` record and contract notes | 02, 06 | record owner/key/retention/unique/indexes, field refersTo/onDelete/constraints/description; the contract note cross-check | `SpecRecord`, `SpecContract` (`20-spec-sections.nl`), already typed |
| `web_e2e/loader.py`, `loader_sat.py` contract and event notes | 06, 04 | auth, idempotent, bffRoute, timeoutMs, tenantScope, readOnly, encode, optional inputs/outputs, error facts; event description, delivery, elapsed, domain, logging, optional payload | `SpecContract`, `SpecEvent` (`20-spec-sections.nl`), already typed |
| `web_e2e/loader*.py` `client_machines`, `web.py`/`web_sat.py` `emit_client_machine` | 05 | client machine states, initial, transitions, effects, variable initials | dead code, removed (the live path is `web_model.client_behaviors`) |
| `web_e2e/web_model.py` `client_behaviors`, `_scenario_time_units` | 05 | name, states, ignores, variables, transitions, effects; the "format 2" test | **new** `27-behaviors.nl` `SpecBehavior` (+ `SpecBehaviorState`, `SpecBehaviorVariable`, `SpecBehaviorTransition`, `SpecBehaviorTransaction`), read through `spec_facts.behavior_views` |
| `machines/machines_emitter.py`, `machines/machine_step.py` | 04, 02, 05 | payload fields; record ids/keys; behavior class, states, variables, transitions, effects, unit storage/instances/transaction | `SpecEvent`, `SpecRecord`; `27-behaviors.nl` |
| `g5/emitters5.py` `parse_contract_notes_06`, `parse_machines_05`, `behaviours_05` | 06, 05 | contract derivation/ref; machine units, key field, received/emitted events | `SpecContract`; `27-behaviors.nl` (received/emitted derived as specc `load.rs` does) |
| `records_contracts_routes/native_spec.py` behaviours, functions | 05, 15 | behaviours; function docs | `27-behaviors.nl`; `SpecFunction` (`24-function-source.nl`) |
| `satellites/sat_load.py` products | 19 | product source | `SpecProduct.source` (`19-satellite-products.nl`, new field) |
| `fns/functions_emitter.py` `parse_fns_file` | 15 | function doc text (did not reach any committed output) | `SpecFunction.description` (`24-function-source.nl`) |
| `web_e2e/nlparse.py` `parse_file` | all | returned every note as `notes` | returns nothing for a note now |

`12-boundarydata.nl` notes were read by no emitter.

## Proof that the notes held nothing more than the typed data

| Fragment | Notes | Check | Result |
|---|---|---|---|
| 01 | 542 | `work/authority/convert_type_facts.py`: the `26-types.nl` values are generated from the notes and read back unchanged | lossless by construction. The JSON dump is stale for types (`Shape`, `EvalError` came later), so these notes were the only source. |
| 02, 04, 06, 15 | 228, 1360, 441, 364 | `work/authority/check_notes_against_sections.py`: each note is re-rendered from its typed item with the original converter's renderer | 0 disagree |
| 07 | 3837 | same script; each claim note is rendered from its own typed value (`convert_claims.doc_text`) | 0 disagree |
| 05 | 4353 | `work/authority/check_behaviors_against_notes.py`: every State, Vars, Event, Emitted, unit and step fact is compared with `behavior_views` | 424 behaviors, 0 disagree |

`work/authority/convert_behaviors_section.py` writes `27-behaviors.nl` from the behaviors section
of `pipeline/reference/strata-spec-full.json`. For behaviors the dump matches `05-machines.nl`,
which has not changed since it was converted.

## The notes now

`work/authority/reduce_notes.py` rewrote these notes into one sentence each, naming the subject
and the typed value that holds its facts:

- 01: 542 notes
- 02: 228 notes
- 04: 1360 notes
- 05: 4353 notes
- 06: 441 notes
- 07: 3837 notes
- 15: 364 notes

An example: `Record rec-tenant. Its specification facts are the typed value $spec_record_rec_tenant of 20-spec-sections.nl.`

These notes stay as they are. They are documentation only and repeat no typed value except where
noted:

| Fragment | Notes kept | Why |
|---|---|---|
| 05 | `Delivery`, `Receiver`, `MachineStepError` | They describe the runtime types (with source citations) |
| 08, 10, 16-19, 20, 21, 23-27 | type docs, and "typed value of X" pointers | They say what a type or value is |
| 12 | "boundary data … (typed value of X)" | They point to the value next to them |
| 13 | `case_table_*`: "Strata case table <id>: <title>" | A human label. They repeat the id and title of the value next to them. No tool reads them. |
| 14 | fixture notes ("Example value of type T, shared by N example arguments") | Provenance of the conversion. The count is derived, not a fact. |

## Defects found in the old note readers

The parsers were lossy. The notes themselves never disagreed with the typed data: every note
re-renders exactly. None of these defects changed a committed output, and parity did not depend
on any of them.

| Reader | Defect |
|---|---|
| `web_e2e/loader.py` | Lost the auth description of 28 contracts whose description contains a comma. |
| `web_e2e/loader_sat.py` | Read the boolean `tenantPolicies` as `["true"]` (121 contracts). |
| `web_e2e/loader*.py` | Cut 1358 event descriptions at the first period. Read an absent delivery as `"none"` (827 events). |
| `machines/machines_emitter.py` | Cut the names of 6 behaviors at an apostrophe, e.g. "The tenant's definition". |
| `g5/emitters5.py` | The key-field regex assumed JSON key order, so `instances` written `{"key", "storedIn"}` never matched. |
| `web_e2e/web_model.py` | Guessed specc's "format 2" (`load.rs` `scenario_time_units`) with a regex on step-note text. It now applies the rule itself: non-null `instances`, or an effect keyed `use`, `acquire`, `release`, `timer`, `cancel` or `via`. |
| `web_e2e/web_model.py` | Client states were never terminal. They now come from the typed `terminal` list. |
| `web_e2e/other_sat.py` | Read a "kind <word>" fact out of the prose of 39 notes that are not type notes (04 events, 18 satellites and others). |
