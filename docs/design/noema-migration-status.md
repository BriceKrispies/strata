# Strata on Noema: status

This file records progress on the plan in `noema-migration.md` (WG-7248). Plain files take the
place of Workgraph tasks: this file holds each task's state, findings and pending owner decisions,
and each wave report lives in `noema/core/kernel/waves/`.

States: **done**, **started**, **not started**, **owner** (waiting on an owner decision).

## Tasks

| Task | State | What exists |
| --- | --- | --- |
| WG-7252 emitters read only `noema/spec` | done (parity) | The generate area reads only the native spec (fragment `20-spec-sections.nl`, `native_spec.py`); the specc dump and oracle inputs are removed. `check_parity.py`: 26 of 29 files identical; 3 are listed in `KNOWN_DIVERGENT` (functions.rs, machines.rs, target_machines.rs); tenant_rule_language.rs is identical: `language.rs`'s `emit` is ported to `lang/lang_render.py`. The surfaces areas (fragment `21-deploy.nl`, `check_parity_surfaces.py`): deploy, catalogue, conformance, tokens and bundle are identical; web is identical (8 files that differed): specc's `web.rs` machine generator, `web_kernel.rs`, `rules.rs`, spec-expr's parser and `js.rs`, and `language.rs`'s `emit_js` are ported to `web_e2e/web_*.py`; the client machines' descriptions are now native spec data (fragment `23-web.nl`). Every surface area is identical. Not ported: `language.rs`'s cross-checks of a language against its types (they only refuse a malformed language). Finding: the native types' `encoding` and `constraints` live only in doc notes, which the port parses (the same flaw that blocks WG-7255), and native rule names are kebab-case where specc's are camel-case. e2e is identical (149 files): specc's `e2e.rs` is ported function by function to `web_e2e/e2e_lower.py`, with its fixed runtime text in `e2e_text.py` and the value it reads rebuilt from the native spec in `e2e_plan.py`; stopgap: the step fixtures' struct field lists come from the main spec's types because fragment 17 does not declare them. **All 29 generate files and every surface area are byte-identical** (`check_parity.py --strict`, `check_parity_surfaces.py`): specc's function rendering (`function/*.rs` with prettyplease, `fns/`), the rule language's Rust (`language.rs`, `lang/lang_render.py`) and the machines (`backend/machines.rs`, `machines/machine_step.py`) are ported; new native fragments `24-function-source.nl` (the body-language source of the 364 functions) and `25-machines.nl` (machine descriptions and state names). |
| WG-7255 `.nl` becomes the authority | done (spec side); AGENTS.md waits on the owner | No emitter reads doc-note text: every fact the notes held is typed data (new `26-types.nl` for type kind, constraints, encoding, shapes; new `27-behaviors.nl`; `SpecProduct.source`; records, contracts, events, functions and claims were already typed in 20/24), read through one module (`emit/spec_facts.py`). Before the notes were reduced to one-line pointers, every 02/04/06/07/15 note was rebuilt exactly from its typed item and the 05 facts compared (424 behaviors, 0 disagree). Guard: `test_no_doc_notes.py` (a seeded marker in every note leaves the emitters' inputs unchanged; a scan refuses note reads). The table of what lives where is `noema/spec/AUTHORITY.md`. Defects found in the old note readers (none changed a committed output) are listed there: auth descriptions cut at a comma, `tenantPolicies` read as `["true"]`, event descriptions cut at the first period, behavior names cut at an apostrophe, a key-order-dependent regex, client states never terminal. Parity: 29/29 and every surface area identical. Left: Strata's `AGENTS.md` still names `specifications/*.jsonc` and exegra as the way to edit the spec (owner decision). |
| WG-7253 gate stops running specc | owner | Needs the owner to say which specc checks and Exegra claims may be dropped. |
| WG-7254 D1 fault channel, D2 float format | D2 decided; D1 open | D2 (owner, 2026-12-20): port ryu (serde_json's float text) and serde_json's float reading to Noema's std, checked against Rust, then fill the hole in `json.of_std` and the float decoders. D1 not decided. |
| WG-7258 specc deleted | not started | Depends on 7252, 7253, 7254 and 7255. |
| WG-7257 generator home | owner | The skeleton generator stays in Strata for now (`noema/skeleton`); the plan recommends a Strata plugin in Noema. |
| WG-7251 skeleton generator | done (kernel) | `noema/skeleton` (Rust, syn) writes `noema/core/kernel/`: 57 modules, 140 types, 1,119 holes, 41 layers, 24 refusals by name. Output is deterministic. Since wave 1, rule `match-as-equations` translates 17 definitions whole and splits 82 by constructor, and `noema/core/reskeleton.py` merges a new skeleton without losing fills. |
| WG-7256 per-hole check | done (steps 1–3) | `noema/core/check.py` runs `noema-lang check` over the crate. `noema/core/agree.py` compares a filled definition with recorded kernel calls. `noema/core/record.sh` instruments the crate and records the calls; the corpus is in `noema/core/kernel/corpus/`. A seeded wrong fill fails both checks. |
| WG-7250 agent hierarchy | dry run done | Wave 1: 6 Haiku fillers, a stacked gate run and a bottleneck report (`noema/core/kernel/waves/wave-01.md`). The three roles ran in one session, because a subagent cannot start subagents. |
| WG-7259 kernel waves and swap-in | swap-in: 148 functions swapped | Swap-in (`docs/design/noema-swap-in.md`): Noema PR #24 adds `noema-emit-app --library` (exports as a library that host Rust calls, with a type table) and fixes a record-update lowering bug found by compiling the kernel. The bridge generator (`noema/skeleton/src/bridge.rs`) and `noema/core/swap.py kernel [--check]` emit the kernel to `noema/generated/rust/kernel/` (58 crates) and rewrite the bodies of 104 public kernel functions to call it; 474 stay Rust (`swap-plan.json` gives each reason: called by kept Rust, planted code, trait methods, borrowed results, unconvertible types, holes, generics). Kernel tests 347 pass (31 s, was 9 s: every call converts its arguments). Owner decisions 2026-12-20: KRN-012 admits the emitted crates (scanned, one named exception: the emitted runtime's per-thread state); planted bugs move into Noema (in progress); D2 is ryu ported to Noema's std (in progress, a Noema PR). Stopgaps: emitted crates build at opt-level 0 without debug info (a release build takes ~27 min on one 188 KB function, and rustc overflows its stack on debug info); `usize` converts through i128. Eight waves (`noema/core/kernel/waves/wave-01.md` .. `wave-08.md`) filled 1,116 of 1,119 holes; 3 are left, each blocked by design: D2 float text, a generic decoder nothing reaches, and serde's derived `Deserialize` (a generator rule still to write). `check.py kernel` passes. Agreement with recorded Rust calls: no value disagrees, and the whole transition path (`transition`, `decide_intent`, `World.step`, `summary.maintain`) agrees on 16 of 16 calls each. Many fills are unreadable to the gate (closure-holding receivers) or reached by no test, so they are checked only through callers or by type. Nothing is swapped in: the Rust kernel is still what runs. |
| WG-7260 other pure crates | swapped in | Swap-in (`docs/design/noema-swap-in.md`, "Findings of the other pure crates"): `swap.py <crate> [--check]` swaps projections (5 of 20 public functions; emitted prefix `nmj`), protocol (3 of 11, `nmp`), storage-api (16 of 117, `nma`), substrate (47 of 109, `nms`) and verification (12 of 46, `nmv`). Each emission repeats the kernel definitions it reaches, because two emissions cannot share crates (a Noema limitation). Rule *boundary-at-the-edge* now also reads Rust the translation refused (a connection, a `dyn` store). That fixed a 95 s `projections_slow` and keeps most of the I/O-called core in Rust. Held (STOPGAP): substrate `ProductBundle::from_json` (stack) and verification `lean::outcome_lines` (`alloc.total`). Three translation defects were fixed (a quadratic scan, a last-byte slice now refused by `check.py`, and a quadratic append). The substrate's emitted crates are scanned by `purity.rs`; no requirement text changed. Before the swap-in: Generator rule `dependency-crate` (`30b9a91`) reads the kernel, and storage-api or substrate where needed, as dependencies; every skeleton type-checks with them. Not generated: simulation, corpus and machine-store, which depend on backend, runtime, postgres or sqlite (shell crates). Wave 9 (`d4ff165`, 10 fillers) filled substrate to 12 holes and protocol to 8; both type-check. Agreement on substrate: 99 of 203 definitions agree with recorded Rust calls and none disagrees; the rest are reached by no test (56), take a type with no `Debug` in Rust (36: `Viewer`, `Narrow`, `ProductTarget`, `People`, `SectionData`), call a hole (6) or a definition the gate cannot resolve (3), take a closure (2), or are generic (1). Generator rule `deserialize-as-generated` (`884c92c`, `a17e235`) writes serde decoders; `check_de.py` compares them with `serde_json::from_value` on 367 kernel types and 6,726 samples: all agree. Wave 10 (`7bcaa94`, 10 fillers; report `noema/core/waves/wave-10.md`) filled storage-api from 179 holes to 5, projections from 29 to 1 and substrate to 9; every crate type-checks. Agreement: storage-api 96 and projections 17 definitions agree with Rust; three disagreed, and all three were fixed. The generator now also decodes internally tagged and untagged enums and integer map keys (`bd80a09`), and writes serde_json's direct text (rule `serialize-text-as-generated`); `check_de.py` checks decoders and writers on all five crates. Closure `&mut` arguments and `&mut dyn FnMut` parameters translate (`639eb71`). Wave 11 (5 fillers; report `noema/core/waves/wave-11.md`) left kernel 1, substrate 2, protocol 7, storage-api 4 and projections 1 holes: effects kept in Rust, the Debug text of a generic error, `Counts.of` (storage boundary) and the D2 float arm. Eight of its fills agree with Rust on recorded calls; the rest are generic or unreached and are checked by type and review. `agree.py` now derives equality for compared types with no `PartialEq` in Rust. Verification is ported too, at the owner's request (wave 12, `9c36969`, report `noema/core/waves/wave-12.md`): 291 of 292 holes filled, the crate type-checks, 108 definitions agree with recorded Rust calls; seven disagreed: four were real defects (newline escapes, a signed-number parse, and the generator draws, being fixed), and three are correct but exceed the step budget because Noema has no computed-once value for a Rust `OnceLock` table (owner decision); the last hole waits on Noema PR #23 (Unicode uppercase). |

## Noema changes made for this work

These are general Noema capabilities, not Strata-specific, so they go to Noema by pull request (BriceKrispies/noema#22, branch `claude/upbeat-volta-kd10v4`). They are not merged yet. Until they are, Strata's checks need a noema-lang built from that branch:

- noema-lang builds and runs on Linux. Before this it was Windows-only: `windows.h`, the Windows
  link libraries and PE stack flags, and an `fcntl64` link error in sqlite. On Linux it needs
  `ulimit -s unlimited`.
- New `noema-lang eval --in FILE --root ID [--fuel N]` command: evaluates closed definitions.
  `agree.py` uses it.
- After merging Noema's master, no executable linked on Linux: the allocation `--wrap` targets were
  defined only under `_WIN32`. Off Windows they now pass straight through.
- The generated docs check named the program `noema-lang.exe`; it now uses the platform's executable name.

## Findings

- **Spec ids are hard-wired to Eidovra.** `Noema/Lang/Elab.lean` accepts only the `eid.spec.` and
  `eid.claim.` ids, so a Strata `contract AC-…` reference is refused as `lang.dangling_id`. Strata
  cannot cite its own requirements from `.nl` until spec ids are namespaced per project. This is a
  Noema design question for the owner.
- **Kernel types missing from the native spec (fixed).** `Shape` and `EvalError`, which the rule
  language's generated module declares, were not native spec types. They refused 6 kernel definitions
  and blocked 429 holes behind them. Both are now declared in the native spec. The note grammar gained a
  `declared-by` segment, so the type emitter leaves them to their module, and a seeded case in
  `test_check_parity.py` refuses dropping it.
- **The old emitters were rewrites, not ports.** Their earlier "identical" counts were measured against
  prototype output, not against specc's output. Closing web and e2e needs ports of specc's spec-expr
  rendering (about 2,000 lines) and of `e2e.rs` (about 3,500 lines). Closing the 4 divergent generate
  files needs a port of specc's machines, function and language rendering.
- **Emitters read keys the spec data does not have:** `events[].role`, `events[].contract` and
  `contracts[].errors[].status`.
- **Parity depends on the rustfmt version.** It was measured with rustfmt 1.9.0.
- **The recorded calls cover only part of the kernel.** The kernel tests reach 670 of 1,119 holes, and
  490 of those have a recorded call that can be read back. Most of the rest fail because a value's type
  has no `Debug` (generic `impl Into<String>` parameters, types without Debug). A hole the tests never
  reach has nothing to agree with: it needs a new test, or the owner's agreement that the type check
  alone is enough.

- **Noema's reference card does not give a 128-bit literal's arity.** It takes two 64-bit words, low
  word first. The gap caused a defect in `agree.py` (now fixed and tested) and cost a filler a check run.
- **A `case` alternative names no constructor, and `_` cannot follow constructor patterns.** Wave 1's
  one wrong fill came from this, and so did most of its lookup cost. See the wave-1 report.

- **The spec's `ErrorKind` has 20 variants and the code's has 40.** Found in wave 2
  (`intent.DomainError.describe`). This is a spec/code divergence.
- **Raw identifiers were mis-named in the JSON encoders (fixed).** A field written `r#type` kept its
  `r#` as its JSON key, so five spec types (`AutomationStep`, `EditorFieldRule`, `EventFieldDef`,
  `PublicKey` and one more) were hashed and measured differently from Rust. `check_json.py` did not
  catch it, because none of its cases held such a field; the decoder check (`check_de.py`) did, and
  a generator test now refuses it.
- **The agreement gate could not read serde_json arrays (fixed).** Its `Array [..]` check skipped
  whitespace before testing for a space, so it never matched; every value holding a JSON array was
  unreadable. Test added in `test_agree.py`.
- **Substrate types without `Debug` hide fills from the gate.** 36 substrate definitions take a type
  that does not derive `Debug` in Rust, so their recorded calls cannot be read back. Deriving `Debug`
  on those types would let the gate check them; that is a change to Strata's Rust.
- **Labelled stopgaps in the decoders.** A JSON number that is not an integer (D2) and an integer map
  key in a form serde_json reports with a position (`"05"`, `"-0"`, `"1a"`) are refused at run time
  instead of giving Rust's error text. A typed decode through `serde_json::from_str` that fails adds
  ` at line L column C` to serde's text, which a decoded tree cannot give; fills write that branch as
  `refused(.., "serde-position")` until the owner decides whether serde's error text is contract.
- **Kernel behaviour with no Noema counterpart:** Rust `Debug` text in error messages, SHA-256, serde
  JSON length, and Unicode emoji properties (wave 2). Since then SHA-256 and the Unicode properties
  came with Noema PR #22, and serde JSON length is the length of the generated direct text (below).
- **Sorted JSON text is not serde_json's text (fixed in the generator).** A `Json` object is a sorted
  map, so the text of an encoded value is `to_value`'s, while `serde_json::to_string(&x)` on a typed
  value writes fields in declaration order and map entries in key order. The pure crates hash, measure
  or store `to_string` text in 25 places; wave 10's `Shape.hash` disagreed with Rust because of it.
  Rule `serialize-text-as-generated` writes a direct-text writer per type, checked against serde on
  every crate, and FILLING.md says which text to use where.
- **Integer map keys were decoded as strings (fixed).** serde reads a map key whose type is a newtype
  over an integer as a number in quotes. Caught by `check_de.py` on substrate's `RefTargets`, now that
  it runs on every crate; its samples now hold two-key maps, so key order is tested.
- **Private Rust types cannot be checked against serde.** The Rust printer of `check_de.py` cannot
  name a type private to its module (`projections.report.Acc`); it is reported `UNCHECKED`.

## Owner decisions pending

The decisions listed in the plan are still open: D1 and D2, which checks and claims may be dropped,
the `AGENTS.md` rewrite, fillers running the agreement check, and the generator's home. One more was
found during the work: how spec ids are namespaced in Noema (see Findings).

Found since:

- **Whether verification is ported at all.** Verification is the Lean differential-test harness. Its
  pure part, 151 holes, waits on one generic fixture helper (`lean::id<T: TryFrom<String>>`), and the
  rest runs Lean processes. Porting it needs dictionary passing or monomorphisation in the generator.
- **storage-api's boundary.** 144 of its refusals are functions over `dyn Store` (the database). The
  plan keeps the database in the Rust shell. This needs confirming, so that those functions stay Rust and
  only the 179 pure holes are filled.
- **Unicode version.** Noema's tables are Unicode 18; the Rust crates (`unicode-segmentation`,
  `unicode-properties`) use older data. The emoji and grapheme fills agree on every recorded call, but
  newer code points can differ.
- **D2 now blocks a kernel hole:** `json.of_std`'s float arm, the text of a float in parsed JSON.
- **Whether serde's error text is part of the contract.** Bundle, product and protocol messages
  surface `serde_json::from_str`'s error text, position included (see Findings: labelled stopgaps).
- **The protocol logger is shell.** `log.rs` writes to stdout and reads the clock; its 7 holes stay
  holes unless the owner wants an effect for them.
- **D1 is visible in fills:** u64 counters are written as wrapping adds in some places and checked adds
  in others.

## 2026-12-20: Noema PRs merged; translation complete

- Noema PRs #23 (`std.str.to_uppercase`), #24 (`noema-emit-app --library`), #25 (`std.json.f64_text`,
  D2) and #26 (local tail loops lowered as loops) are merged on Noema's master. Strata's tools need
  a noema-lang and noema-emit-app built from master at or after `af960dd0`.
- Verification's last hole, `lean_diff.verified_address`, is filled (`4f27bff`). Every pure crate
  is now fully translated, apart from the 11 effect holes the plan keeps in Rust.
- Remaining: the held kernel functions (retried with #26 and #27; still held, see below).

## 2026-12-20: Noema #27 adopted

- All six swapped crates are re-emitted with Noema master `72c2f69` (PR #27: moves at last use,
  in-place append and push, constants built once). Emitted text is `Arc<String>`; the bridge
  generator converts it. Every `swap.py <crate> --check` passes.
- Holds retried (criterion and numbers in `docs/design/noema-swap-in.md`, "Adopting Noema #27's
  emitter"): verification `lean::outcome_lines` swaps (13 of 46). The kernel's 14 holds and
  substrate's `ProductBundle::from_json` stay held with fresh measurements: `std.str.nfc` is linear
  now but about 60 us a character, the `query_plan` reads are 13 to 200 times slower, and
  `from_json` still overflows a 2 MiB thread. `transition` swaps when un-held, and then shows a
  translation defect (`dependencies.impact_between` does not stop its fixpoint early).

## 2026-12-21: translation speed

- Translation-level costs fixed (details, timings and checks in `docs/design/noema-swap-in.md`,
  "Translation speed"): `dependencies.impact_between` now stops its fixpoint when a pass adds
  nothing and works on a bound built once per transition (`bound_between`, `impact_over`): the
  500-query and 500-policy limit tests drop from about 90 s to 2.3 s (held: 0.07 s, 0.19 s).
  `query_plan.index_page`/`pair_page` sort with `std.array.sort` (they inserted into a set),
  `Reader.index` pops a stream's front in O(1), `rules.Lookup.page_of` binary-searches the cursor,
  `segments.evaluate_all` analyses the predicate once per segment, `composite.fold_char` decodes
  its table entries with `u8`/`u32` primitives.
- No hold is lifted: every held entry is still more than 3 times its held time (the query reads 35 s
  to minutes against 0.3 to 20 s; `evaluate_all` 4.5 times; `fold_char` 13.8 s against 0.3 s). The
  profiles now show only work the Rust does too, at the emitted code's per-operation cost; three
  emitter costs are recorded for Noema (zero-initialised `case` locals that allocate, `__nm_konst`
  hashing the constant's name, `Arc`'d sum values).
- New checks: `noema/core/noema-rev` pins the Noema revision (`72c2f69a`) and every tool refuses
  another build; `check.py` refuses a sort by insertion into a set; `noema/core/speed.py` is the
  hold criterion as a gate (per-test times recorded in `noema/core/<crate>/test-times.json`);
  `noema/core/check_impact.py` checks `impact_between` against a port of the Rust on graphs that
  reach dependents (the recorded calls all reach nothing).
- Pre-existing, not from this work: `projections_it`
  `feed::the_consumer_copy_is_the_store_under_redelivery` fails with the minimal input
  `[Profile(1), Snapshot, Erase(1), Restore, Pump, Profile(1)]` (a field read back `Null`), also at
  main `6a0a38a`. Fixed on `port/feed-erase` (not in the Noema translation; the hand-written
  Rust and its test model): the test's model called a personal value readable when its subject
  had *a* live key, but a restore brings back values sealed under the key the erasure destroyed,
  and a key made since must not open them (D-7727, PRV-2727), so the feed's `Null` was right. The
  property now runs through the sealed store, as every tenant's store does, and reads its model
  from what that store can open. That exposed a real divergence: `feed::cells` republished a token
  the store could not open (with its blind hashes) instead of publishing it empty as its doc says;
  it now publishes it empty. New requirement SCL-057 (07-claims.nl and requirements.jsonc, edited
  as text in step), checked by two scenario tests in `crates/projections/tests/feed.rs` and the
  property's two seeds.

## 2026-12-21: generated headers named a stale semantic hash

- **Defect.** Every generated file's header named semantic hash `03cb6e2626266d`, which was the hash when the
  Noema emitter suite landed. Every specification change since (Shape and EvalError, the typed behavior facts,
  KRN-012, SCL-057 and others) changed Exegra's hash, so 51 committed headers named a specification that no longer
  exists. Nothing noticed, because Exegra could not run in this container (no `node_modules`, Lean core not built);
  `scripts/spec-gate.mjs` would have failed.
- **Flaw behind it.** The emitter suite held the hash as a literal default in ten modules
  (`DEFAULT_SPEC_HASH = "03cb6e2626266d"`), so a run without `--spec-hash` wrote a hash nobody asked for.
- **Fix.** `noema/pipeline/emit/semantic_hash.py`: `regenerate.py` asks Exegra (through `scripts/spec-hash.mjs`,
  as `scripts/regenerate.mjs` does) when no `--spec-hash` is given, and refuses when Exegra cannot answer. The
  modules' defaults are a placeholder that refuses to be formatted into a header; four unused module-level
  headers that were built at import time with the default are gone. The 51 headers are regenerated with
  `scripts/regenerate.mjs` (Exegra hash `06b57f23c08c70`); only the header lines changed.
- **Check.** `noema/pipeline/emit/test_semantic_hash.py`: the placeholder refuses formatting, a header without a
  hash is refused, and no module of the suite holds a literal hash (a seeded literal fails it). Both parity gates
  and the suite's tests pass with Exegra's hash.
- **Exegra here.** `npm ci` in `../exegra`, Lean 4.35.0 (Exegra's pin, unlike Noema's 4.36.0) and
  `node tools/build-formal-wasm.js`, run under Node 24 (`/opt/node24/bin`). `exegra validate --project strata`:
  0 errors, 0 warnings, 0 gaps, including SCL-057's JSONC edit. `scripts/spec-hash.test.mjs` passes.

## 2026-12-21: Noema #28 and #29 adopted; the emitted crates build optimised

- **Pin.** `noema/core/noema-rev` moves to Noema master `7acec52e` (PR #28: `std.str.nfc`/`nfd`/`is_nfc`
  return normalised text unchanged; PR #29: emitted Rust split into functions rustc optimises in
  reasonable time). All six crates are re-swapped; `swap.py <crate> --check` passes for each. Details
  and numbers: `docs/design/noema-swap-in.md`, "Adopting Noema #29".
- **Profile.** The emitted crates build under `[profile.dev.package."*"]` (opt-level 2, line tables)
  instead of opt-level 0 without debug information. STOPGAP: one crate, `nms_strata_substrate_subscribe`,
  stays at opt-level 0 (`UNOPTIMISED` in `swap.py`): LLVM takes about 90 s on each of six 60 KB
  functions of `Selector::from_request`. A clean dev build of the backend takes 411 s (150 s with every
  emitted crate at opt-level 0; 886 s with that crate optimised); `kernel_it` takes 11.6 s (61.8 s).
- **Holds.** Kernel 215 of 578 swapped (was 208), seven holds (was 14): `segments::evaluate_all` and
  six segment functions swap; `World::step` (it stands for the seven nfc entries, which call each
  other), the five `query_plan` reads and `composite::fold_char` stay held, each with fresh numbers in
  `held.json`. Substrate 48 of 109 (was 47): `ProductBundle::from_json` swaps (it fits the 2 MiB test
  thread since #29's smaller frames). Verification 13 of 46, none held. Projections 5 of 20, protocol
  3 of 11, storage-api 16 of 117 (unchanged).
- **Translation costs fixed:** `is_emoji` split every grapheme of a text (the Rust reads two);
  `text_default_emoji` looked up `Emoji_Presentation` for every character; `fold_char`'s binary
  search used big-integer indices.
- **Skeleton defect fixed:** a hold in a call cycle (`World::step`, `operations::invoke`) was refused as
  stale, though removing it swapped the cycle (test `a_hold_in_a_cycle_is_not_stale`).
- **Crossing cost measured** (rule *boundary-at-the-edge* unchanged, the owner's decision): a swapped
  `ledger::header_of` costs about 2 us per record of the state it converts (19.8 ms at 10,000 records,
  against a 1.4 us Rust lookup).
- **Checks.** `npm run test:scripts` runs the Python tests under `noema/core` and `noema/pipeline/emit`
  (`scripts/noema-python.test.mjs`), but for three slow emitter tests it lists.
- **Noema findings** (for Noema's emitter and std): six 60 KB functions of one crate take LLVM about
  90 s each, and each is emitted twice (`_u` and `_l_3`); `std.char.is_emoji` and
  `is_emoji_presentation` (and `std.map.get`) search with `int` indices, which dominates the nfc and
  query-plan holds; `std.json` still reads members by non-tail recursion.

## 2026-12-21: Noema #30 adopted

- **Pin.** `noema/core/noema-rev` moves to Noema master `25d81291` (PR #30: constants, fieldless
  constructors and text literals in one thread-local table of typed slots per emitted crate). All six
  crates are re-swapped; `swap.py <crate> --check` and `check.py <crate>` pass for each. The bridge's
  interface is unchanged (`nm_bridge.rs` regenerated identical). Details: `docs/design/noema-swap-in.md`,
  "Adopting Noema #30".
- **KRN-012 scan.** Each emitted crate now names `thread_local`/`RefCell` for its slot table; the
  exception is split by crate: the runtime crate keeps its tokens (`HashMap` included), every other
  emitted crate may name only `thread_local`, `RefCell` and `Cell<` (a seeded `HashMap` is refused).
- **Defects found and fixed in Strata's tools:** the pin check refused a `noema-lang` Lake calls
  current (file times; now `lake build <target> --no-build`), and `swap.py` was not a fixed point of
  its own output (a second pass swapped `search::candidates_in`; it now repeats to a fixed point).
- **Holds.** Kernel 220 of 574 swapped (was 215 of 578): `query_plan::read_missing`,
  `read_missing_with_stats`, `read_named_planned` and `World::search` lift, after two translation
  costs were fixed (`index_page` keyed each comparison; `Reader.keyed`'s fold returned its accumulator
  whole, so the emitted code copied the keyed array at every push). Kept, with numbers in `held.json`:
  `World::step` (14 times: `std.char.is_emoji`, `std.str.nfc`), `World::read` (3.5 times:
  `std.array.sort`), `composite::fold_char` (5 to 7 times: per-call crossing). Substrate and
  verification hold nothing.
- **Times** (alone, load about 1): `kernel_it` 13.9 s; `projections_slow` commit path 20.2 s (25.3 s);
  verification lib test 39.9-42.2 s (49.8 s); `verification_slow` 79.4-83.7 s, under its 90 s cap alone
  but 156 s in a full `cargo test` while other sessions built; its longest test is now the Lean proof
  check (69-76 s).
- **Noema findings:** `std.array.sort`'s merge (allocated `int` range, `int` indices, slice copies,
  curried comparator); a `case` whose arm returns the scrutinee whole clones it, so other arms' fields
  are shared and appends copy (47 such arms remain in the kernel translation, none measured slow);
  text arguments passed by value (an `Arc` clone per call); unchanged: `std.char.is_emoji` and
  `std.str.nfc`.

## 2026-12-21: Noema #31 adopted; STOPGAP `UNOPTIMISED` removed

- **Pin.** `noema/core/noema-rev` moves to Noema master `9c6fa897` (PR #31: std's Unicode, emoji and map
  searches in machine integers, borrowed read-only text, one body per curried definition, `std.json`'s
  object loop). All six crates are re-swapped; `swap.py <crate> --check` and `check.py <crate>` pass for
  each. Swapped counts unchanged by the pin (kernel 220, substrate 48, protocol 3, storage-api 16,
  projections 5, verification 13). Details: `docs/design/noema-swap-in.md`, "Adopting Noema #31".
- **Stopgap removed.** `nms_strata_substrate_subscribe` no longer builds at opt-level 0. Its cost was
  the translation's: `Selector::from_request`'s UUID parse was written out inline, `lower_ascii` and
  `strSlice(N, 1, 36)` repeated about thirty times in one expression. It is now named once (`uuid_text`
  and three helpers in `noema/core/substrate/subscribe.nl`), checked by `agree.py` on 48 calls (32 new,
  of every form the uuid crate reads, recorded from it) and by a new substrate test that asks the uuid
  crate. The substrate's emitted Rust now builds in 18 s + 5 s at opt-level 2 (the crate alone took
  595-622 s with #30, 104 s with #31 before the change). `UNOPTIMISED` and the generated profile block
  are removed; `test_swap.py` refuses any profile of an emitted crate's own. No design-time check would
  catch the class yet (a duplication lint does not single it out): noted as open.
- **Holds.** Kernel 221 of 574 swapped (was 220): `composite::fold_char` lifts (0.48-0.69 s against
  0.34 s held; 2.2-2.5 s with #30). Kept with fresh numbers in `held.json`: `World::step` (8-9 times,
  was 14) and `World::read` (`every_plan_..` 10.0-13.9 s against 3.4 s, over its 11.2 s bound in 2 of 5
  runs).
- **Times** (alone): `kernel_it` 14.4-15.5 s; `projections_slow` commit path 22.0 s; verification lib
  test 48.9 s; `verification_slow` 88 s (cap 90 s; 166 s inside a full `cargo test`; mostly Lean); a
  backend build with every crate cleaned 651 s (not comparable with the earlier local-only numbers).
- **Noema findings:** unchanged `std.array.sort` and `std.str.nfc`/emoji searches behind the two holds;
  the partition regroups neighbouring modules when one translation shrinks (seven substrate crates
  became two), so emitted crate names are not stable; no common-subexpression sharing in emitted bodies.
