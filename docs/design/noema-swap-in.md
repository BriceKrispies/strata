# Swapping the Noema code into Strata (WG-7259, WG-7260)

The pure crates (kernel, substrate, protocol, storage-api, projections, verification) are translated into
Noema (`noema/core/<crate>/*.nl`), and each translated definition agrees with the Rust it came from on the calls
recorded from Strata's tests (`noema/core/agree.py`). This note is how the translated code replaces the Rust:
each crate keeps its public API, and the bodies behind it become Rust that Noema emits from the `.nl`.

## The pieces

1. **Noema emits a library.** `noema-emit-app --library --export ID=NAME ...` (Noema PR #24) lowers the
   exported definitions and everything they reach to a graph of Rust crates (`<prefix>_app`, `_rt`, `_std`,
   one per namespace cut), with one `pub fn nm_export_<NAME>` per export. Its `interface.txt` lists every
   export and every algebraic type instance as `type <code name> = <program type>` (for example
   `type Tstd_Option_d6ed177d = std.Option[strata.types.X[]]`), which is what a host needs to convert its values.
   - Application rules do not apply to a library: the totality check (no abort, no recursion without a
     declared bound) is reported, not enforced. A library's recursion is the caller's Rust recursion, as in
     the Rust it replaces, and a Noema `fail` is a panic in the caller's thread.
   - Holes and the scan's refusals still refuse: a definition with a hole reachable from it cannot be
     exported, so effects stay Rust.
   - Byte buffers are lowered (Noema master, `Codegen.Kernel`: arrays of `u8`).

2. **The emitted code's types.** A record is a struct with positional fields `f_0, f_1, ..` in the order of the
   `.nl` declaration; a sum is an `enum` behind an `Arc` with constructors `C0, C1, ..` in declaration order;
   `int` is the runtime's `Big`; `bool` and `unit` are `u8`; `char` is `u32`; text is `Arc<String>` (`Arc<str>`
   before Noema #27); an array is
   `Arc<Vec<T>>`; an instance at type arguments has a hashed name (`Tstd_Map_074347ad`).

3. **The bridge (built, WG-7259).** `python3 noema/core/swap.py kernel` (`--check` fails if the committed
   output is stale) builds the store, plans, emits, generates the bridge and rewrites the swapped bodies.
   The generator is the skeleton's (`noema/skeleton`, `src/bridge.rs`, modes `--bridge-plan`,
   `--bridge-generate`, `--remove-items`), from the same reading of the Rust and the same type mapping:
   - **Plan** (`noema/generated/rust/kernel/swap-plan.json`, every public function kept Rust with its
     class and reason). A public function or inherent method is swapped when its Noema definition is
     filled and reaches no hole and no scan refusal (`refused(T, "float-d2")` counts as a hole); its
     signature converts (no generics, closures, `impl Trait` or borrowed result); its Rust reaches no
     planted defect (`cfg(feature = "planted-bugs")`, through the Rust call graph) that a planted
     Noema definition does not carry (see *Planted defects*); it is not held (`held.json`, a
     stopgap, see *Held in Rust*); and **no function that stays Rust calls it** (rule
     *boundary-at-the-edge*). The last rule is a design choice: a value
     is converted at each crossing, in time linear in its size, so a Rust caller that stays (the
     transition, while D2 is open) calling a swapped helper in a loop would convert the tenant's state
     at every call. Crossings happen only where a caller outside the crate hands a value in.
   - **Conversions**: traits `ToNm<N>` / `OfNm<N>` in `crates/kernel/src/nm_bridge.rs`, structural for
     the Rust containers (`&`, `Box`, `Arc`, `Rc`, `Vec`, slices, arrays, `String`, integers, `usize` as
     `Big`, `bool`/`()` as `u8`, `char` as `u32`, `Vec<u8>` as `bytes`) and one pair per emitted type
     instance from `interface.txt` (Option, Result, Map, Set, tuples, `std.Ordering`, `serde_json::Value`
     as `Json`, `uuid::Uuid` as `Uuid`, and each declared type: a record's fields by the `.nl` field names,
     a sum's constructors by position). Which declared types convert is a greatest fixed point, per
     direction: a type that borrows (`Lookup<'a>`) converts into Noema but is never read back.
   - **Bodies**: `crate::nm_bridge::of(&crate::nm_bridge::call(|| nmk_app::nm_export_<name>(to(a), ..)))`;
     a `&mut` argument is written back from the threaded result (`*m = of(&r.f_1)`). `call` restarts
     the runtime's guards (fuel, depth, allocation total) for each call, as for a root call.
   - **Cleanup**: what the swap left unused (the compiler's `dead_code` items and `unused_imports`) is
     removed until `cargo check -p strata-kernel --all-targets` warns about nothing; the files are
     formatted with rustfmt, so `cargo fmt --check` and `clippy -D warnings` pass.
   - The emitted crates are committed under `noema/generated/rust/kernel/`. They build like every
     dependency, under `[profile.dev.package."*"]` (opt-level 2, the profile's debug information);
     until Noema #29 a generated profile block built them at opt-level 0 without debug information (see
     the findings and *Adopting Noema #29*). From #29 to #31 the block held one substrate crate
     (STOPGAP `UNOPTIMISED`); since *Adopting Noema #31* there is no block and no emitted crate has a
     profile of its own (`test_swap.py` refuses one).
4. **Planted defects (built, owner decision 2026-12-20: plant them in Noema).** The kernel's
   `planted-bugs` feature plants defects its tests must catch. A planted defect lives in two places:
   in the Rust (`summary::keyed_time` under `cfg(feature = "planted-bugs")`, for the functions that
   stay Rust) and in Noema, as a **planted definition**: `noema/core/<crate>/planted/*.nl` holds
   replacement definitions (today `strata.kernel.summary.keyed_time`, which keys a time a day
   later); `planted/switches.json` gives each its switch, the crate's `fn() -> bool` (typed data:
   the skeleton reads no doc note, WG-7255; the switch was a doc note until the guard
   `noema/pipeline/emit/test_no_doc_notes.py` caught the reader). The switch stays Rust (`summary::key_bug_planted`, set by the testkit's `plant_key_bug`).
   - **Checks** (skeleton, by name): a planted definition must replace a definition of the
     translation, at the same type, whose Rust body plants a defect; it must name its switch; a
     definition is planted once; a planted file declares no type. A Rust planted site no planted
     definition replaces keeps every function whose Rust reaches it in Rust (class `planted`).
   - **Plan.** Which swapped functions reach a planted definition is read from the Noema references
     (exact), not the Rust call graph (which resolves methods by name and over-approximates: it had
     `World::read` reach `keyed_time` through `object_meta::publication_problems` → `aggregates::run`,
     a call the Rust does not make). `swap-plan.json` marks each such export with `planted: <switch>`
     and lists the planted definitions. A function reaching the planted definitions of two switches
     is refused (one planted emission cannot keep them apart).
   - **Emission.** `swap.py` commits the planted files over a copy of the store, as an authorised
     change of each planted definition (`noema-lang commit --authorize <id>`; the store refuses an
     unauthorised change of a committed definition), and emits the marked functions from it with
     `--crate-prefix nmkp` into `noema/generated/rust/<crate>/planted/`. The kernel depends on
     `nmkp_app`/`nmkp_rt` only under its feature `planted-bugs` (optional dependencies). `--check`
     compares the planted emission too.
   - **Bridge.** `nm_bridge.rs` holds a second set of conversions in `mod planted`
     (`cfg(feature = "planted-bugs")`), generated from the planted emission's `interface.txt` like the
     first; the traits are shared. A marked function's body starts with
     `#[cfg(feature = "planted-bugs")] if <switch>() { return <call nmkp_app::nm_export_..>; }`.
   - **Test.** `summaries::a_swapped_function_carries_the_planted_key_bug`: the swapped
     `World::aggregate` agrees with its Rust twin `aggregates::run` with and without the bug planted,
     and the bug changes its answer. With the dispatch removed it fails. (The two older planted-bug
     tests go through `aggregates::run` and the transition, which stay Rust, so they do not reach the
     planted emission yet.)
5. **The gate.** Strata's own tests of the crate, unchanged, run against the swapped crate
   (`cargo test -p <crate>`), then the stack gate.

## Findings so far (kernel, `transition` alone)

- Lowering `strata.kernel.transition.transition` and everything it reaches: 3,825 call-graph nodes, 4,194
  declarations, 18.7 MB of Rust in 56 crates, in 16 seconds. The 69 totality findings are recursion through
  local functions and non-tail recursion, which the Rust it replaces has too.
- **Compile time.** A release build (opt-level 3, 4 cores) spends more than 20 minutes in one crate:
  `nmk_strata_kernel_debug_cyc_1`, whose rule-language evaluator is one function of 188 KB with 6,031 locals
  declared at its head (the lowering flattens a `case` over every constructor into one body). Rust's own
  `eval` is a `match` calling helpers. To look at in Noema's lowering: split a large `case` into one function
  per arm, or declare locals per block.
- **Planted bugs.** The kernel has a `planted-bugs` feature: defects planted in the Rust that its tests must
  catch. Swapping the bodies removes the planted defects, so those tests change meaning. Decided
  (owner, 2026-12-20): plant them in Noema; built as *Planted defects* above.
- **Generic functions** (`canon::canonical_json<T: Serialize>`) cannot be exported as one function: Noema
  exports monomorphic instances. Each instance the crate's callers use is exported under its own name, or the
  function stays Rust over swapped helpers.

## Findings of the first swap (WG-7259)

- **What is swapped.** 104 of the kernel's 578 public functions and methods (`swap-plan.json`). Kept
  Rust: 242 called by Rust that stays, 92 reach a planted defect, 54 are trait methods (the `...Ext`
  traits among them), 45 return a borrow, 15 need a type that does not convert (`DeclaredType`,
  `PreflightBudget`, `Recount`, `Verify` have private fields; `ledger_chain::Refusal`/`Break` hold
  `&'static str`; `rules::Subject` borrows), 14 reach a hole, 12 are generic.
- **`transition` is not swapped, for two independent reasons.** It reaches the D2 hole
  (`json.of_std`, through `json.from_str`), and its Rust reaches the planted key bug
  (`summary::keyed_time`, through `summary::maintain` / `group_keys`). With D2 replaced by a `fail`
  and the planted code removed (an experiment in a copy, not committed), 156 functions swap but
  `transition` still does not: `TenantSchema::problems` (a method of the `TenantSchemaExt` trait,
  which the bridge does not swap yet) stays Rust and calls it. In that experiment
  `World::read`/`search`/`aggregate` swap, and then a `kernel_it` test overflows the 2 MiB test-thread
  stack in the unoptimised emitted code; with `RUST_MIN_STACK=256 MiB` the suite passes except the
  planted-bug test (expected: the defect was removed), in 189 s instead of 9 s.
- **Planted bugs (owner decision).** A function whose Rust reaches a planted defect stays Rust, so
  `summaries::the_verify_recount_does_not_share_group_keys` and
  `the_verify_recount_catches_a_planted_key_derivation_bug` keep their meaning. They are what keeps
  92 functions, the transition among them, in Rust. Superseded by *Planted defects* (below).
- **Compile time.** The workspace builds every dependency at opt-level 2 in dev; at that level the
  emitted crates took more than 10 minutes each for the largest (and opt-level 1 too:
  `nmk_strata_kernel_agents_cyc_2` passed 9 minutes), so they build at opt-level 0. A clean
  `cargo build -p strata-kernel` (4 cores) takes 59 s, 41 s of it CPU in the 58 emitted crates.
  `cargo test -p strata-kernel`: `kernel_it` 31 s instead of 9 s (still under the 90 s binary cap).
- **Noema lowering: rustc overflows its stack on the emitted code's debug information.** At
  `debuginfo=line-tables-only`, rustc (1.96, LLVM 22) crashes with SIGSEGV in
  `DwarfCompileUnit::createAndAddScopeChildren` compiling `nmk_strata_kernel_composite`: each of the
  thousands of `let`s of one lowered function opens a lexical scope nested in the one before, and
  LLVM recurses once per scope. The emitted crates build with `debug = false`. To fix in Noema: declare
  a function's locals in one scope, or split large functions (the `case` over every constructor).
- **Unoptimised frames are large.** The same long functions at opt-level 0 make deep Noema recursion
  overflow a 2 MiB thread stack (above). The runtime's own stack guard (32 MiB from the root) does
  not fire first, because the thread's stack is smaller than the guard.
- **Holes and refusals.** `check.py` reports one hole (`json.of_std`), but the kernel also holds
  refusals the emitter refuses like a hole: `refused(T, "float-d2")` in `json.de.int_in` and
  `refused(T, "json-key")` in `json.de.key_number`. `check.py` should list them with the holes.
- **Byte buffers.** Noema lowers `bytes` (master, `Codegen.Kernel`, and the emitter used here); the
  bridge pairs it with `Vec<u8>`. The types that hold bytes (`Secret`, `WrappedSecret`,
  `IdentityAssertion`) still have no generated `Debug` or JSON printer (the skeleton refuses `bytes`
  there); no kernel export reaches them.
- **Agreement after the swap.** A swapped function's Rust body is gone, so `agree.py` can no longer
  record its calls from Rust: its agreement evidence is what was recorded before the swap.

### Purity (KRN-012): an owner decision before this can merge

`crates/verification/tests/purity.rs` holds the kernel to an exact dependency list and scans its
source for ambient capabilities. After the swap:

- `the_kernel_names_no_ambient_capability` passes. The bridge first named `HashMap`/`HashSet`
  (conversions the kernel never used); the generator now refuses those types, so the scanned
  source stays clean.
- `the_kernel_depends_only_on_serialisation_hashing_and_its_generated_types` **fails**: the kernel
  now depends on `nmk_app`, `nmk_rt` (the emitted code) and `uuid` (already in model-core's
  allowance; the bridge's `Uuid` conversion must live in the kernel). The test is left as it is,
  because widening it changes a decided requirement.
- The emitted crates would not pass the scan themselves: `nmk_rt` keeps thread-local state for
  fuel, allocation counting, the depth stack and the lazy-value cache (`thread_local!`, `Cell`,
  `RefCell`, a `HashMap` cache that is sorted before any iteration that matters), and `nmk_std` and
  several namespace crates hold `thread_local!` constants. None of it reaches I/O, the clock or
  randomness, and the bridge sets fuel to `u64::MAX` on every call, but it is global mutable state
  in the KRN-012 sense.

The decision for the owner: either (a) KRN-012 admits the emitted runtime as a named exception,
with a scan of the emitted crates that allows exactly the runtime's thread-local counters and
caches (and a requirement on Noema that the emitted runtime's state is unobservable in results),
or (b) the emitter offers a mode without that state (constants computed eagerly, no fuel or lazy
cache), and the scan extends unchanged to the emitted crates. Until then the branch fails that one
test.

## Findings of the planted swap (owner decision 2026-12-20)

- **What is swapped.** 144 of the kernel's 578 public functions and methods (was 104). Kept Rust:
  288 called by Rust that stays, 54 trait methods, 45 return a borrow, 15 need a type that does not
  convert, 14 reach a hole, 12 generic, 6 held (below), and none for a planted defect: the planted
  key bug is carried by `noema/core/kernel/planted/summary.nl`. One export, `World::aggregate`,
  reaches it and calls the planted emission while the bug is planted.
- **The 92 functions once kept for the planted defect.** 36 now swap (and 4 more that only they
  called). 6 could swap and are held (below). 50 stay Rust through *boundary-at-the-edge*; following
  each chain of callers that stay Rust to its end: `TenantSchema::problems`, a `TenantSchemaExt`
  trait method (15); private helpers of the transition, which stays Rust for the D2 hole
  (`change_schema`, `decide_unguarded`, `update_record`, `apply_change`, `decide_intent`,
  `erase_subject`: 15); public functions that reach the D2 hole (`transition::plan_migration`,
  `query_plan::explain_query`: 6); the held functions (6);
  `summary::Recount::add` (`Recount` has private fields: 1); private helpers of segments, search,
  evolution and query_plan (7). `swap-plan.json` names the immediate caller of each.
- **The Rust call graph over-approximates.** It resolves a method call by its name, so it had 88
  functions reach `keyed_time` whose Noema definitions do not (for instance `World::read` through
  `object_meta::publication_problems` → `aggregates::run`). The planted marking reads the Noema
  references instead.
- **Held in Rust (STOPGAP, `noema/core/kernel/held.json`).** Freeing the 92 let `World::read`,
  `World::search`, `query_plan::read_missing`, `read_missing_with_stats`, `read_named_planned` and
  `segments::evaluate_all` swap. Then five `query_plan` tests of `kernel_it` overflow the 2 MiB
  test-thread stack (the index read, `Reader.index`, is a loop lowered as non-tail recursion, one
  frame per candidate, and the frames of the unoptimised emitted code are large), and with a 256 MiB
  stack `kernel_it` passes in 196 s instead of 30 s:
  `a_field_the_reader_may_not_read_does_not_show_through_rows_order_or_pages` 194 s instead of
  3.4 s, `every_sound_plan_and_every_statistics_choice_return_the_scan` 131 s,
  `segments::incremental_membership_equals_a_fresh_evaluation_after_random_changes` 83 s instead of
  1 s (all of it in `segments::evaluate_all`). Those six are held in Rust, each with its reason; the
  skeleton refuses an entry that would not swap anyway, so the list cannot go stale silently. The
  flaws are Noema's: a loop must lower to a loop (or a tail call the target makes a jump), and the
  emitted crates must be cheap enough to optimise (the large-`case` finding above).
- **Compile time.** A clean `cargo test -p strata-kernel --no-run` (4 cores, debug): 68 s and 75 s
  before (two runs), 88 s after (user time 172-190 s before, 227 s after). The planted emission adds
  31 crates, 4.9 MB of Rust, built only with `planted-bugs`, which the kernel's own tests enable.
- **The planted emission duplicates the runtime and the standard library** (`nmkp_rt`, `nmkp_std*`):
  the emitter has no way to share crates between two emissions. A Noema finding: emit the planted
  variant against the first emission's crates, or plant a definition behind a runtime switch.

## Findings of the trait swap and the last D2 refusals (WG-7259)

- **D2 closed in the decoders.** serde_json prints a float in an error (`invalid type: floating
  point `X`, expected ...`) through its own `JsonUnexpected`, with zmij (`1e+21`, `1e-7`, `-0.0`),
  not serde's `WithDecimalPoint`: the same text as Noema's `std.f64.to_text`. The generated
  decoders (`noema/skeleton/src/de.rs`) read a non-integer number with `std.json.integer` and visit
  it as serde does; an integer map key follows serde_json's `MapKeyDeserializer` step for step
  (first byte, number parse with position, visitor error at the bytes read, then the trailing-byte
  check; 128-bit keys by `scan_integer128`). `check_de.py` checks 9442 results against Rust,
  including adversarial floats and keys. No `refused(.., "float-d2")` or `"json-key"` is left.
  A float held in `Json` (`JNum`, serde_json's text) is printed in the error as that text: it is
  never parsed back, since serde_json's parser (without `float_roundtrip`) is not the inverse of
  the shortest printing (`-7.123135103657027e+267`, `1.7144583766825481e-268` and
  `-8.47071590396681e-245` read back one unit in the last place away; random bit patterns in
  `check_de.py` found them). A map key is a text and is parsed once, as serde_json parses it.
- **Trait methods swap.** A method of a trait the crate declares (an extension trait such as
  `TenantSchemaExt`) is swapped like a free function: its callers in the crate are edges of the
  call graph, so *boundary-at-the-edge* sees them. A method of a trait declared elsewhere (std's
  `Display`, `Ord`, another crate's evaluator) stays Rust (class `foreign-trait`, 27): Rust the
  graph does not read calls it. Trait default methods are rewritten in the trait's own file.
- **`transition` swaps, and is held.** With trait methods swapping, the plan swaps 386 functions,
  `transition::transition` and `World::step` among them, and every functional kernel test passes
  but one: `record_rules_differential::the_page_refuses_only_drafts_the_kernel_refuses` fails with
  `alloc.total`. The transition normalises texts with `std.str.nfc`, whose emission copies its whole
  output for every character (`std.unicode.reorder_step` reads the fields of its state tuple while
  the tuple is live, so `std.array.concat` and the push copy): `normalise::normalised` takes 2.2 s
  for 8000 ASCII characters and fails at 16000, a text the kernel accepts up to 65536 bytes. The
  seven public functions whose Noema code reaches `std.str.nfc` and that were not swapped before
  (`normalised`, `normalise_fields`, `transition`, `transition_pinned`, `plan_migration`,
  `World::step`, `operations::invoke`) are held, and with them everything they call (259 kept as
  called by Rust). `bulk::decide_batch` reaches it too, but an earlier swap replaced it (below).
- **A swap cannot be undone from the swapped crate.** Holding `bulk::decide_batch` left its body
  calling an export the emission no longer had. The bridge plan now refuses, by name, to keep in
  Rust a function whose body already calls the emission: its Rust (and the private Rust it called,
  removed as dead) exists only in the pre-swap source. `bulk::decide_batch` stays swapped and is a
  known defect: a batch of long texts reaches the quadratic `std.str.nfc`.
- **Held for slowness, re-measured with Noema #26.** Local tail loops now lower as loops, so the
  index read no longer overflows the 2 MiB test thread, but un-held it makes three `query_plan`
  tests take 278 to 417 s (4 to 14 s held) and a 10001-record scan fails with `alloc.total` in
  `std.array.sort`/`merge`: the five entries stay held with the new measurements.
  `composite::fold_char` is held: its emission rebuilds a 17.8 KB table literal at each call
  (`Arc::<str>::from("...")`), 30 s for the 1.1 million calls of the Unicode case-fold test.
  Holding keeps only a function's own Rust entry: swapped callers run the Noema code all the same,
  so `composite::fold` and `composite::key` still run the emitted `fold_char` (about 27 µs a
  character, the table copy), and `bulk::decide_batch` the quadratic `std.str.nfc`.
- **Translation defects the agreement check could not see.** Three newly swapped definitions were
  wrong, found by `kernel_it`, not by `agree.py` (which reads 0 cases of `steps_problems` and of
  the rule language's `order`: their values have no readable Debug):
  `definitions.steps_problems` dropped the "is not a name" and "has the name of an input" checks;
  the rule language's `order` lacked `comparable` (null compared, so `now > record.due` on a
  record without `due` failed); `composite.fold_char` built its 1484-entry table at every call and
  searched it linearly (now a binary search over a hex string).
- **Quadratic text building in the generated JSON.** `json.text` appended strings, and a string
  append copies both sides: a 65537-character text reached the 4 GiB allocation limit. The text is
  now written into one byte array (`json.text_to`, `json.escape_to`) and turned into a string once.
- **The call graph read a local as a function.** A one-segment path naming a local or parameter
  (`let mut needs`, a binding `problems`) linked every function of that name. Locals now shadow.
- **Counts.** 189 of 578 public functions and methods swapped (148 before). Kept: called by Rust
  that stays 259, borrowed result 52, foreign trait 27, type 18, generic 17, held 14, Noema type 1,
  rule 1. `kernel_it`: 348 passed in 34 s.
- **The skeleton reads no doc note.** The planted switch was read from a doc note
  (`planted switch ... --`), which `noema/pipeline/emit/test_no_doc_notes.py` refuses; it is typed
  data now, `noema/core/<crate>/planted/switches.json`.
- **After the swap the `.nl` is the source.** The skeleton generator refuses, by name, a crate that
  holds `src/nm_bridge.rs` unless `--pre-swap-rev REV` names the source before the swap
  (`noema/core/<crate>/pre-swap-rev`); see `noema/skeleton/README.md` and `noema/core/FILLING.md`.

## Borrowed results and generic parameters (WG-7259, built)

The plan used to keep every function whose result borrows (52) or that is generic (17) in Rust.
Both are now general capabilities of the bridge generator (`noema/skeleton/src/crossing.rs`; the
plan writes each export's `cross` into `swap-plan.json`, the generator applies it). Signatures do
not change.

### Borrowed results: resolution by value against the borrowed arguments

- **Design.** The Noema definition already computes the *value* of the part the Rust returned
  (`option(UiElement)` for `Option<&'a UiElement>`). The bridge reads that value back owned (the
  *shadow*: each `&T` as `T`, `&str` as `String`, an owned part as `Own<T>`, an
  `impl Iterator<Item = X>` as a `Vec`) and resolves each borrowed leaf against the *places* of
  the arguments the result's lifetime names: every field, element, map key and value, through
  `Box`/`Arc`/`Rc`, enumerated by a generated `NmPlaces` impl per declared type (structural impls
  for the containers). A `&T` leaf is the first place of type `T` equal (`PartialEq`) to the Noema
  value; a `&str` leaf the first occurrence of the text in a text of the arguments. The search
  starts where the previous leaf was found, so a result whose parts come in the arguments' order
  (a list, an iterator over a map) is resolved in one pass.
- **Which arguments.** Rust's lifetimes decide: a named lifetime names the parameters whose type
  holds it (`&'a X`, `Option<&'a X>`, a struct holding it, such as `Lookup<'a>`, whose reference
  fields are the roots, and an iterator parameter's collected items); an elided one the receiver,
  or the one borrowed parameter. A `'static` result is resolved against the text constants the Rust
  body names (call-graph edges) and its string literals; the rewritten body names exactly those, so
  the swap reads its own output back unchanged (`--check`).
- **Checked by construction.** The bridge can return only a reference into an argument (or a
  constant the body named), and only one whose value equals the Noema value; a value found nowhere
  panics with the type's name (never a wrong reference). Every call is that check, so the kernel's
  tests, which call the swapped functions with the recorded inputs and more, are the evidence. Equal
  places are interchangeable: a caller sees the same value; only pointer identity can differ, and
  the workspace compares no pointers (`ptr::eq` appears nowhere).
- **Why not a path computed by Noema** (the first design considered: derive from each definition
  a companion returning an index, a field selector or a byte range). It needs a program
  transformation of every definition the result flows through (a `map.get` inside a fold inside
  a `case`), which neither the generator nor the emitter has; the value search needs nothing of
  Noema, and its cost, linear in the borrowed arguments, is the cost the crossing already pays
  converting them.
- **Refused by name** (class `borrowed-result`, reason `borrowed: ..`): a slice result (a slice is
  no place of a value: `definitions::step_outputs`), a struct or map holding borrows
  (`summary::declared`, `templates::list`, `Recount::new`, `Verify::new`), a `&mut` result, a
  leaf type without a derived `PartialEq`, a borrowed result beside a written-back `&mut`
  argument, a `'static` result whose body names no text constant or literal.

### Generic and `impl Trait` parameters: cross where the crossing does not depend on the type

- `impl Into<String>` / `impl AsRef<str>` / `impl ToString`: through the conversion
  (`Check::pass`, `DomainError::new`).
- `impl Iterator<Item = X>` / `impl IntoIterator<Item = X>` (rule iterator-as-array): collected
  into a `Vec` once; its items are also the places of a borrowed result
  (`ledger_expiry::due_accounts`, `query_plan::index_page`).
- `T: Serialize` (rule serialize-as-json): `serde_json::to_value`, the JSON tree the Noema
  definition takes (`canon::hash_of`).
- **Parametricity instead of one export per instantiation.** A type parameter with marker bounds
  only, which the Noema definition holds abstract (a type variable never named in its equations,
  so no operation is instantiated at it, and absent from its result), cannot change the result:
  every instantiation answers the same. The plan generates one companion definition
  (`strata.kernel.nm_inst.<export>`, the definition at `unit`; `swap.py` commits it before the
  emission). Finding: `noema-emit-app --export` of a polymorphic definition is not refused; it
  instantiates the type variables silently (`segment_reference`'s second parameter comes out as
  `u8`), which is sound only for a parametric definition. The companion makes the instance
  explicit and the plan checks the parametricity; the emitter should refuse the silent case and the Rust passes `()`
  (`definitions::segment_reference`, `schedule_reference`).
- **Per-instantiation dispatch (`NmInst`) is not built**: dispatching a generic Rust signature to
  one export per concrete type needs a bound on the type parameter (a trait the instantiations
  implement) or `T: 'static` for `Any`; an unchanged signature has neither. The one function that
  would need it stays Rust: `search::run<S: Source>` (rule single-impl-bound: its Noema
  definition is specialised to `SnapshotSource`, and `strata-storage-api` implements `Source` for
  `StoreSource`). A dictionary-bounded parameter (`T: Ord`, which the skeleton passes as `cmp_t`)
  is refused the same way.

### Findings of the borrowed and generic swap (WG-7259)

- **Counts.** 208 of 578 public functions and methods swapped (189 before). Kept: called by Rust
  that stays 302 (259), foreign trait 27, type 19 (18), held 14, borrowed result 5 (52), generic 1
  (17), Noema type 1, rule 1. Of the 52 borrowed results, 13 swap, 33 are called by Rust that
  stays, `declared_types::lookup` needs `DeclaredType` (private fields: class `type`), and 5 keep
  a `borrowed:` reason (a slice result: `definitions::step_outputs`; a struct or map holding
  borrows: `summary::declared`, `templates::list`, `summary::Recount::new`,
  `summary_check::Verify::new`). Of the 17 generic functions, 4 swap, 12 are called by Rust that
  stays (the parametric `segment_reference`/`schedule_reference` and the JSON-taking
  `canon::hash_of`/`canonical_json` among them: their capabilities are built and unit-tested, and
  a trial emission of the companion `strata.kernel.nm_inst.definitions__segment_reference`
  committed and emitted), and `search::run` keeps its reason. The new swaps freed 2 more
  (`query_plan::stat_key`, `field_stats_of`) whose only Rust callers they were.
- **Nothing newly held.** `kernel_it` (350 tests, 2 new in `tests/bridge_resolution.rs`) runs in
  49 to 55 s on the shared machine; the same binary before the change ran in 50 s in the same
  session (the longest tests within noise: `every_sound_plan_and_every_statistics_choice_return_the_scan`
  19.9 s against 17.5 s). `query_plan::field_stats`/`type_stats` reach `std.array.sort`, which
  fails at 10001 records in the held scan; no test reaches them at that size.
- **Struct results that hold borrows** (`TemplateEntry<'a>`, `Declared<'a>`) are the next
  capability: resolve each reference field of the emitted record as a leaf (`templates::list`
  would swap; `summary::declared` is called by Rust that stays).

## Findings of the other pure crates (WG-7260)

`swap.py <crate> [--check]` now swaps every translated pure crate. `CRATES` gives each its crate
directory, Noema module prefix and emitted-crate prefix: kernel `nmk`, projections `nmj`, protocol
`nmp`, storage-api `nma`, substrate `nms`, verification `nmv`. Each emission is committed under
`noema/generated/rust/<crate>/`, each crate has its own `src/nm_bridge.rs`, and the root manifest's
generated profile block (opt-level 0, no debug information) listed the emitted crates of all six (since
*Adopting Noema #29* only the crates LLVM cannot optimise in reasonable time).
`noema/core/<crate>/pre-swap-rev` records each crate's pre-swap revision (`1be53f1` for the five new
ones), so the skeleton still reads the Rust it was generated from.

- **Dependency crates.** A crate's translation reads the kernel (and storage-api or substrate where
  the crate uses them) as dependency modules (rule *dependency-crate*). The plan counts the holes of
  the dependency's translation that a definition reaches, and names a dependency's type by its own
  crate path (`strata_kernel::world::World`, `strata_model_core::...`). A conversion at a crate's
  bridge goes between the Rust type, the kernel's included, and the crate's own emitted type. The
  emission includes the dependency's definitions again (the substrate emission holds the kernel
  definitions it reaches): two emissions cannot share crates. This is a known Noema limitation,
  noted and not solved.
- **Counts** (public functions and methods; kernel unchanged at 208 of 578):

  | crate | swapped | kept Rust |
  | --- | --- | --- |
  | projections | 5 of 20 | called by Rust that stays 14, borrowed result 1 |
  | protocol | 3 of 11 | reaches a hole 8 (the logger's clock and stdout, `ws::parse_client`'s serde position) |
  | storage-api | 16 of 117 | called by Rust that stays 82, foreign trait 11, type 4, reaches a hole 3 (randomness, `Counts::of`), borrowed result 1 |
  | substrate | 47 of 109 | called by Rust that stays 37, generic 10, type 6, foreign trait 5, reaches a hole 2 (`from_json` of a generic bundle), held 1, borrowed result 1 |
  | verification | 12 of 46 | called by Rust that stays 13, type 9, generic 8, borrowed result 2, foreign trait 1, held 1 |

- **Defect: rule *boundary-at-the-edge* did not see Rust the translation refused.** The call graph
  had edges only between definitions, and a refused function is no definition. A refused function
  holds a `Connection`, a `dyn Store` or a one-argument result alias, and it stays Rust. So its
  calls of swapped functions were invisible. `ProjectionDb::build_step` and `apply_event` call the
  swapped `Shape::row` once a row, and each call converted the whole shape. `projections_slow` went
  from 20.2 s to 94.9 s, past the 90 s cap for one binary. The skeleton now resolves the calls of
  every refused function and method of the crate (`rust_callers`), and the plan keeps what they call
  in Rust (`called-by-rust`, reason "`<path>` stays Rust (the translation refused it) and calls it").
  The test is `what_refused_rust_calls_stays_rust`. Projections, storage-api and verification were
  re-swapped from the pre-swap source, so far fewer of their functions swap (they had 17, 83 and 15).
  These crates are a pure core under an I/O shell, and the shell calls the core directly, so the rule
  keeps most of the core in Rust. Swapping more of it means translating the shell's logic away from
  its effects, or deciding (owner) that a crossing per call is acceptable for small values.
- **A stale hold is now refused** when the rule already keeps the function in Rust. Three
  verification holds were dropped this way: `lean::kernel_output`, `drt::parse_cases` and
  `lean::compare_outputs`. Their findings stand (below).
- **Held (STOPGAP, `held.json`)**:
  - substrate `product::ProductBundle::from_json`: overflows the 2 MiB test-thread stack. 13 of 49
    `substrate_it` staged-upgrade tests abort. `std.json` reads an object's members by non-tail
    recursion; the unoptimised frames are about 6 KB, so 348 frames reach 2 MiB.
  - verification `lean::outcome_lines`: fails with `alloc.total` (4 GiB) after about 25 s on the
    committed correspondence fixtures. It joins lines by appending to an immutable text, which is
    quadratic, and it pushes into an array held in a live state tuple, which copies it at every
    push.
- **Translation defects found by the swapped tests, fixed in the `.nl`**, with a check where one
  was missing:
  - storage-api `conformance::spec_cases` exceeded `alloc.total`: a per-character fold built every
    line of the specification. It now scans bytes and slices only the section line.
  - verification `lean_diff::lean_intents` and `lean_error_names` failed with "str.slice: not on
    character boundaries": they took a text's last byte as a one-byte text. They now use
    `std.str.ends_with`. `check.py` refuses `strSlice(S, len-1, 1)` (test
    `test_a_text_s_last_byte_taken_as_a_text_is_refused`).
  - verification `lean::expand_fills` exceeded `alloc.total` by appending texts in a fold. It now
    accumulates bytes.
- **Generator defects fixed while generalising** (skeleton tests in `bridge.rs`):
  - the plan followed method-name edges out of a dependency's definitions into the crate's
    (`a_dependency_does_not_call_the_crate_and_its_holes_count`);
  - an `arrow(..)` Noema type did not parse;
  - a reaches-hole reason named every hole instead of those reached;
  - the cleanup moved a `use` that only tests needed behind `#[cfg(test)]`, and refused by name a
    dead item that tests still use.
- **Purity.** Only the kernel has a purity requirement (KRN-012). `purity.rs` already tested the
  substrate's dependency list without a requirement behind it. That list now admits `nms_app`,
  `nms_rt` and `uuid`, and a new test scans the substrate's emitted crates like the kernel's. No
  requirement text changed. The other crates are not required pure (storage-api, projections and
  protocol hold effects by design), and their emissions are not scanned.
- **Noema findings** (not fixed here):
  - the emitted code compares unsigned values with `< 0`, so rustc warns `unused_comparisons` in
    `nmv_*` (the cleanup reads only the crate's own warnings);
  - quadratic text appends and pushes inside a live tuple (the holds above);
  - `std.json`'s recursion depth;
  - the kernel's own swap costs time in its callers. `projections_slow`'s commit-path test takes
    45 s, against 19 s at `1be53f1` (the kernel's 189-function swap). The time is spent in
    `query_plan::stat_key`, which the borrowed-and-generic swap freed (canonical JSON through the
    emission), and in the kernel bridge's `Resolve`. None of it is in the projections swap. The
    binary takes 49.7 s, under the cap. The verification lib test
    `the_generator_places_schema_changes_the_kernel_reads` takes about 98 s at the pre-swap
    revision of these crates too, in kernel conversions.

## Adopting Noema #27's emitter (WG-7259, WG-7260)

Noema PR #27 (master `72c2f69`) moves a value at its last use, appends and pushes in place when the
value is uniquely owned (`Arc::get_mut`, `Arc::unwrap_or_clone`), and builds each constant once per
thread in a table (`__NM_KONST`: `thread_local!` `RefCell<HashMap<_, Box<dyn Any>, BuildHasherDefault<_>>>`,
only looked up, never iterated). It is breaking for hosts: emitted text is `Arc<String>`.

- **Bridge.** The generator's text conversions (`noema/skeleton/src/bridge.rs`) go to and from
  `Arc<String>`; the Rust side keeps `String`, `str`, `Cow<str>`, `Arc<str>` and `Box<str>`. All six
  crates are re-swapped with the new emitter, and every `swap.py <crate> --check` passes.
- **Generator defect found by the retry:** an iterator result (`definitions::uniques`, `impl
  Iterator<Item = &UniqueDef>`) resolved into a type nothing named (`resolve::<Vec<UniqueDef>, _, _>(..)
  .into_iter()`, E0282). It names `Vec<_>` now (test
  `an_iterator_result_is_a_resolved_vec_and_owned_parts_are_read_back`). No swapped function had
  such a result before the holds were lifted.
- **Purity (KRN-012).** `purity.rs` passes unchanged: the constant table names `thread_local`,
  `RefCell` and `HashMap`, which the named exception already admits as the runtime's per-thread
  caches, and `Box<dyn Any>`/`BuildHasherDefault` are not scanned tokens. The requirement text
  ("per-thread counters and caches, which no result can observe") covers it; nothing changed.
- **Criterion for lifting a hold.** With the entry swapped, every test of the crate passes on the
  2 MiB test thread, no test takes more than 3 times as long as with it held, and the test binary
  stays under the 90 s binary cap (`scripts/test-tiers.json`). Measured on the shared 4-core machine,
  debug build (emitted crates at opt-level 0), `--report-time`.
- **Lifted:** verification `lean::outcome_lines` (#27's in-place append and push). Its two tests
  take 21.1-22.1 s and 12.6-14.1 s swapped, 18.1-20.8 s and 11.9-14.2 s held; before #27 it failed
  with `alloc.total`. Verification: 13 of 46 swapped.
- **Kept held, re-measured** (each entry's reason in `held.json` carries its numbers):
  - kernel, the seven `std.str.nfc` entries (`transition`, `transition_pinned`, `plan_migration`,
    `World::step`, `operations::invoke`, `normalised`, `normalise_fields`). #27 makes `std.str.nfc`
    linear: `normalised` takes 0.44 s on 8000 ASCII characters (2.2 s before), 3.8 s on 65536 (an
    `alloc.total` failure before) and 5.2 s on 30000 `e`+U+0301. That is still about 60 us a
    character, and building `nmk_std_char_cyc` and `nmk_rt` at opt-level 2 does not change it: per
    character a binary search over a hex-text table (`std.unicode.decomp_find`, `pair_find`), with no
    ASCII quick check. Swapped, `record_rules_differential::the_page_refuses_only_drafts_the_kernel_refuses`
    does not finish in 590 s (7.7 s held), and `kernel_it` without it takes 132 s (49 s held).
    **`transition` swaps when un-held** (440 of 578 functions), and then
    `limits::a_schema_of_500_named_queries_is_accepted_and_one_of_501_is_refused` takes 92 s (0.15 s):
    **translation defect**, `dependencies.impact_between` runs its fixpoint for every dependent plus
    one pass, inserting into a sorted-array set, instead of stopping when nothing grows, and the
    transition calls it once per change (stack samples: `assess_changes` -> `impact_between` ->
    `std.set.has`). Not fixed here: it only shows while `transition` swaps, which nfc prevents.
  - kernel, the five `query_plan` entries (`read_missing`, `read_missing_with_stats`,
    `read_named_planned`, `World::read`, `World::search`): 631 s, 286 s, 276 s and 64 s for four
    `query_plan` tests (4.9 s, 20 s, 8 s, 0.3 s held). The 10001-record scan no longer fails in
    `std.array.sort` (15.6 s against 0.12 s): #27 fixed the allocation, not the speed.
  - kernel `segments::evaluate_all`: its test 80 s against 13 s (6.2 times), `kernel_it` 106 s.
  - kernel `composite::fold_char`: #27 builds the 17.8 KB table once, but a call still costs about
    25 us (the binary search's int arithmetic, unoptimised): its test 26-28 s against 0.3-0.7 s. At
    opt-level 2 `composite::fold` takes about 9 us a character. So the table copy was not the cost.
  - substrate `ProductBundle::from_json`: still overflows the 2 MiB test thread (`std.json`'s
    member recursion is not tail recursion; #27 does not touch it). With `RUST_MIN_STACK=4 MiB`
    `substrate_it` passes in 12.2 s (0.55 s held).
- **Re-measured, already swapped.** `composite::fold`/`key` run the emitted `fold_char`: 1.6-1.7 s
  for 65536 characters (about 25 us a character, as before #27), `composite::keys_order_as_the_folded_tuples`
  1.9-2.0 s. `bulk::decide_batch` reaches `std.str.nfc`, now linear (about 60 us a character);
  `bulk::a_job_may_declare_a_bound_of_1000_changes_and_not_1001` 9.3-10.1 s. `kernel_it` 40.5 s
  against 43.7 s with the old emitter, back to back. `projections_slow`
  `a_report_over_records_committed_through_the_store_completes_in_pages` 51 s (binary 50 s, under
  the cap); stack samples put it in the kernel's swapped `query_plan::stat_key` (canonical JSON in
  the emission). The verification lib test `the_generator_places_schema_changes_the_kernel_reads`
  87-101 s.
- **Noema findings.** The emitted `nmv_*` crates still print 17 `unused_comparisons` warnings
  (unsigned `< 0`). Unoptimised emitted code is 25 to 60 us per character in the Unicode tables:
  the remaining holds are speed, and a lowering that rustc can optimise in reasonable time (the
  large-`case` finding) is what would lift most of them; `std.str.nfc` also needs an ASCII
  quick check.
- **Counts.** Kernel 208 of 578 (unchanged; 14 held), projections 5 of 20, protocol 3 of 11,
  storage-api 16 of 117, substrate 47 of 109 (1 held), verification 13 of 46 (was 12; 0 held).

## Translation speed

Some swapped functions were far slower than the Rust they replace. Part of that is the emitted code
(built unoptimised, and its per-operation costs: see *Emitter costs found* below), which Noema's own
work addresses; part was the translations themselves doing more work than the Rust. This section is
the second part: each translation-level cost found by profiling (gdb stack samples of the kernel's test
binary with the held entries un-held), its fix, and the check that now catches its class.

### Fixes

Times are single tests run alone (`--test-threads 1`) on the shared 4-core machine, debug build, the
held entry swapped; "held" is the same test with the entry held (Rust).

| Definition | Translation cost | Fix | Test: before, after (held) |
| --- | --- | --- | --- |
| `dependencies.impact_between` | Ran its fixpoint for `|bound| + 1` passes whatever happened, recomputed every dependent's shared uses on every pass, and looked each dependent of `before` up in `after` (`std.map.get`) for every change. Comparing two `DependentId`s costs about 60 zero-initialised locals in the emitted code. | Loops while a pass grows the set, as the Rust `loop`. Split into `bound_between` (the two graphs merged in one pass in id order, the shared cells, objects and uses intersected once, each use with its index) and `impact_over` (one footprint, by indices: no `DependentId` comparison but a binary search per touched entity). `transition.assess_changes` builds the bound once for all its changes, and builds the working graph once per adaptable change (it built it twice; the Rust once). | `limits::a_schema_of_500_named_queries_is_accepted_and_one_of_501_is_refused`: 92 s (earlier measurement), 2.3 s (0.07 s). The 500 policies test: 90 s, 2.3 s (0.19 s). |
| `query_plan.index_page`, `pair_page` | Sorted the candidates by inserting them one by one into a set (`std.set.of_array` with a written comparator): quadratic, and it would drop candidates the comparator calls equal. | `std.array.sort` (a stable merge sort, as `sort_by`). | (with the next two) `query_plan::an_index_read_examines_at_most_1600_candidates_and_its_cursor_is_a_position`: 46.9 s, 35.5 s (0.30 s). |
| `query_plan.Reader.index` | Took a stream's front by slicing the rest of its page (`arrSlice(B, 1, len - 1)`), a copy of up to a page of records per candidate, where the Rust pops a `VecDeque`. | The `Stream` type holds `head`, the index of the buffer's front: taking it is O(1). | as above |
| `rules.Lookup.page_of` | Read every record of the type (`std.map.values`), filtered those after the cursor, then sliced: O(n) per page. | Binary search for the first id after the cursor in the map's entries, then slice the page: O(log n + page). | as above |
| `segments.evaluate_all` | `evaluate` analysed the segment's predicate (`reads_of` -> `analyze`) for every record; the Rust does too, but there it costs microseconds. | `evaluate_reading` takes the reads; `evaluate_all` computes them once per segment. | `segments::incremental_membership_equals_a_fresh_evaluation_after_random_changes`: 88 s, 43 s (9.7 s): 4.5 times, still held. |
| `composite.fold_char` | Decoded each probed table entry's six hex digits with `int` arithmetic over an allocated `std.array.range(0, 6)`. | Six unrolled digits with `u8`/`u32` primitives, compared as `u32`. | `composite::the_fold_is_the_simple_case_fold_of_unicode_16`: 26-28 s (earlier), 13.8 s (0.3 s). The rest is the emitted binary search: `int` indices (`Big`), the per-call constant-table lookup (`__nm_konst` hashes the constant's name), unoptimised. |

Correctness: `check.py kernel` passes; `agree.py` passes for `impact_between`, `impact`,
`assess_changes`, `evaluate`, `evaluate_all`, `fold_char` and `fold`. `Reader.index`, `read_named`
and `read_named_with` cannot be replayed (`Lookup` has no `Debug`), and `index_page` and `pair_page`
have no recorded calls: the query-plan fixes are checked by Strata's own tests only. **Every recorded call of `impact_between` and
`assess_changes` reaches nothing (the result is the empty set)**, so the agreement check could not
tell a right fixpoint from a wrong one: `noema/core/check_impact.py` compares the translation with a
port of the Rust on 60 random graphs with chains and cycles of uses (32 reach a dependent; a seeded
one-pass fixpoint fails 13 of them). With every hold lifted (an experiment, not committed), the
whole `kernel_it` but `record_rules_differential` passes against the swapped crate, which runs these
translations through Strata's own tests (`query_plan::*`, `dependencies::*`, `segments::*`,
`composite::*`, `limits::*`).

### What is left is the emitted code

After the fixes, the stack samples of the held tests show only work the Rust does too, at the
emitted code's cost per operation:

- the query reads: the rule language's evaluation of each candidate's filter and read policy
  (`expr.holds` -> `model_core.tenant_rule_language.eval`) and the `Debug` text `authorize_needing`
  builds for its checks (as the Rust does);
- `segments.evaluate_all`: the same evaluation of the segment predicate per record;
- `transition`: spread over `apply_change`, `plan_migration` and `impact_over`.

**Emitter costs found** (for Noema's emitter work; not changed here): (1) every local of every
`case` alternative is zero-initialised at function entry, and the zero of a newtype over text
allocates (`Arc::new(String::new())`): the derived `DependentId` comparison initialises about 60 such
locals per call, the rule language's `eval` (27 constructors) more; this dominated `impact_between`
until it stopped comparing ids. (2) `__nm_konst` hashes the constant's name on each use, so
`fold_char` pays a `HashMap` lookup with string hashing per call. (3) Sum types sit behind an `Arc`, so
each `std.Ordering` a comparison returns is an allocation.

### Catching the class at design time

- **`check.py` refuses a sort by insertion** (`SORT BY INSERTION`): `std.set.of_array` given a
  comparator the translation writes. Test: `noema/core/test_check.py` (the old `index_page` is
  refused).
- **`noema/core/speed.py`, the hold criterion as a gate.** `speed.py <crate> --record` writes the
  crate's per-test times with the committed swap (`noema/core/<crate>/test-times.json`); `speed.py
  <crate>` runs the tests again and fails a test past 3 times its recorded time plus 1 s, and a binary
  past the binary cap of `scripts/test-tiers.json`. To try a hold: record, remove the entry, swap,
  run. A record is per machine; on a shared machine the floor absorbs the noise of short tests.
  Tests: `noema/core/test_speed.py`, run by `npm run test:scripts` since *Adopting Noema #29* (the gate
  itself is not: it runs a crate's test binaries).
- A static comparison of each definition's shape with its Rust (loops, collections) was not
  built: the translation rules map Rust collections to sorted arrays, so most shapes differ by
  design, and the defects above were each found in one profile. The timing gate catches the effect
  whatever its shape.

### The pinned Noema revision

`swap.py` fell back silently to `../noema/.lake/build/bin`, where an old branch's build lived, and
failed with dangling references that said nothing about the build. Now `noema/core/noema-rev` pins
the Noema revision (master `72c2f69a`), and `check.noema_tool` (used by `check.py`, `agree.py`,
`swap.py` and the other checks) refuses a `noema-lang` or `noema-emit-app` whose checkout is at
another revision, has changed Lean sources, or is not up to date with its checkout, naming the
reason. Tests in `test_check.py`. Move the pin and re-run every swap together. Whether a binary is up
to date was first read from file times (older than any tracked Lean source: refused); since *Adopting
Noema #30* Lake answers it (`lake build <target> --no-build`), because #30 changed only the emitter's
sources and the time rule refused a `noema-lang` that Lake rightly calls current. The time rule is the
fallback without `lake` on the PATH.

### Gates and a pre-existing failure

With the fixes (kernel 208 swapped, 14 held; storage-api and verification re-swapped, because
their emissions repeat the changed kernel definitions): `swap.py <crate> --check` passes for all six
crates; `check.py` passes for kernel, storage_api and verification; the kernel's tests pass
(`kernel_it` 61.8 s, under its cap), and so do verification's (with `lake`), substrate's,
storage-api's and protocol's. `projections_it`
`feed::the_consumer_copy_is_the_store_under_redelivery` fails with the minimal input
`[Profile(1), Snapshot, Erase(1), Restore, Pump, Profile(1)]`, `redeliver = []`: the consumer's copy
reads the profile's `name` back as `Null` after an erase and restore. It fails the same way at main
`6a0a38a`, so it predates this work; it is a defect to trace in the feed's erase/restore design,
not recorded here as a regression seed.

## Adopting Noema #29 (WG-7259, WG-7260)

Noema master `7acec52e` brings PR #28 (`std.str.nfc`, `nfd` and `is_nfc` return text already in the
form unchanged) and PR #29 (emitted Rust split: large branches in functions of their own, identical
arms merged, locals declared in the narrowest block, unsigned `< 0` folded). `noema/core/noema-rev`
pins it, and all six crates are re-swapped with it (`swap.py <crate> --check` passes for each).

### The emitted crates build optimised

The generated profile block built every emitted crate at opt-level 0 without debug information
(a STOPGAP: functions of hundreds of kilobytes, and nested scopes that overflowed rustc in its debug
information). Both flaws are gone with #29, so the emitted crates build under
`[profile.dev.package."*"]` like every dependency: opt-level 2, the profile's line tables.
`noema/core/test_swap.py` refuses a profile of an emitted crate's own (the old manifest fails it with
205 entries) but for `UNOPTIMISED` below.

Measured on the shared 4-core machine, `-j 3`, a clean build of the local crates (third-party crates
already built):

| | emitted crates at opt-level 0, no debug information | opt-level 2, line tables | opt-level 3 |
| --- | --- | --- | --- |
| `cargo test -p strata-kernel --no-run` | 74 s | 254 s | 299 s |
| `kernel_it` (the 14 old holds) | 20.0 s | 12.1 s (10.6 s recorded) | 15.3 s |
| `cargo build -p strata-backend` | 150 s | 886 s; 411 s with `UNOPTIMISED` | not measured |

- Level 2 is the workspace's level for dependencies; level 3 built slower and ran no faster.
- **STOPGAP `UNOPTIMISED`** (`noema/core/swap.py`). 622 s of the backend's 886 s is one crate,
  `nms_strata_substrate_subscribe`: six functions of `Selector::from_request` (the request parser's
  arms `o8`, `o13`, `o18`, each emitted twice, as `_u` and `_l_3`; about 60 KB and 110 `str.slice`
  bounds checks each) take LLVM about 90 s each (`-Z llvm-time-trace`). Crate-local ThinLTO is 533 s of
  595 s; one codegen unit takes 402 s, opt-level 1 784 s, no ThinLTO 866 s, so no profile setting
  but opt-level 0 helps. It is not on a hot path. The generated block keeps only the crates of
  `UNOPTIMISED` at opt-level 0, each with its measurement; an entry no emission holds is refused.
  Noema findings: a function of 60 KB that LLVM takes 90 s on, and each such function emitted twice.
- **The trade-off.** A clean dev build of the backend takes 411 s instead of 150 s. Incremental builds
  do not pay it (the emitted crates change only when a crate is re-swapped). The tests gain it back
  and more: `kernel_it` 11.6 s (61.8 s in the last record at opt-level 0 with Noema 72c2f69),
  `projections_slow` 25 s (50 s), the verification lib test 50 s (87-101 s), and eight holds lift
  (below). The default is opt-level 2 with that one exception.

### Holds retried

With the criterion of *Adopting Noema #27's emitter* (`noema/core/speed.py`), the record taken with
the 14 kernel holds at opt-level 2. Lifting every kernel hold swaps 478 of 578 functions, and
every `kernel_it` test passes, in 153 s (99 s after the fixes below); what failed the gate, by entry:

- **Three translation costs, fixed** (each checked with `agree.py` and `check.py kernel`):
  - `model_core.tenant_rule_language.is_emoji` split every grapheme of the text and compared their
    count with 1; the Rust reads at most two graphemes. It now asks `is_emoji_grapheme` of the whole
    text first and counts graphemes only when that holds (the same answer: a text of one grapheme is
    that grapheme). `normalise.emoji_form` asks it of every stored emoji-form text.
  - `normalise.text_default_emoji` looked up `Emoji_Presentation` for every character (`boolAnd`
    evaluates both arguments); it now asks it of an `Emoji=Yes` character only.
  - `composite.fold_char`'s binary search ran on `int` indices (`Big`): a dozen big-integer
    operations a probe. `fold_find` and `fold_hex` search with `u32` indices, as the Rust's `usize`.
    The coordinator's profile (`__nm_blt` 40% of instructions) suggested a linear scan; the
    translation was already a binary search with the Rust's complexity, and the cost was the big
    integers of each probe.
- **Lifted:** kernel `segments::evaluate_all`, and with it `segments::analyze`, `evaluate`,
  `indexable`, `next_wake`, `person_of` and `reads_of` (kernel 215 of 578, was 208):
  `segments::incremental_membership_equals_a_fresh_evaluation_after_random_changes` 2.5 s (1.8 s
  held; 43 s at opt-level 0). Substrate `ProductBundle::from_json` (48 of 109, none held):
  `substrate_it` passes on the 2 MiB thread in 1.2 s (0.5 s held), and `staged_upgrade` passes with
  512 KiB test threads, not 256 KiB (the frames of the same non-tail recursion are smaller since
  #29). The recursion is unchanged; a quarter of the default stack holds a bundle at the product
  entity limits.
- **Kept held, re-measured** (seven entries; each entry's reason in `held.json` has the numbers):
  - `world::World::step` stands for the seven `std.str.nfc` entries: World::step and
    `operations::invoke` call each other, and the rest stay Rust by rule *boundary-at-the-edge*.
    Swapped, `record_rules_differential::the_page_refuses_only_drafts_the_kernel_refuses` takes 130 s
    before the fixes, 78 s after the `is_emoji` fix and 70 s after the `text_default_emoji` fix (3.1 s held): per character, `emoji_form` asks
    `std.char.is_emoji` and `is_emoji_presentation` (binary searches over hex-text tables with `int`
    indices, in Noema's std) and `std.str.nfc` normalises text not in NFC. And
    `computed::a_write_that_would_recompute_too_many_referring_records_is_refused` takes 1.65 s
    (0.09 s): a swapped `World::step` converts the whole `World`, every tenant, at each step, where the
    Rust shares untouched tenants by `Arc`. That second cost grows with the tenants, not the work.
  - the five `query_plan` entries: 4 to 28 times their held time (25.5 s against 3.35 s for the
    largest; 3.1 s against 0.11 s for `limits::a_scan_over_more_than_the_scan_bound_...`), from 35 s
    to minutes at opt-level 0. Stack samples: the emitted rule-language evaluation per candidate, the
    `Debug` text `authorize_needing` builds, `std.map.get`'s `int` binary search, `Arc::make_mut`
    copies in `Reader.keyed`; `World::read` and `World::search` also convert the whole world.
  - `composite::fold_char`: 2.3 s against 0.33 s for 1.1 million calls from Rust (5.3 s before its
    fix, 13.8 s at opt-level 0); per call the bridge (guards, `catch_unwind`), the constant table's
    lookup and `strByteAt`'s `int` bounds checks.
- **A skeleton defect found by the retry.** The stale-hold check took as roots every public function
  that stays Rust, including those kept only because a held function calls them. Holding
  `World::step` kept `operations::invoke` in Rust, and that made the hold look stale; removing it
  swapped both. Roots are now the functions that stay Rust for a reason of their own (test
  `a_hold_in_a_cycle_is_not_stale`).
- **Re-measured, already swapped:** `bulk::a_job_may_declare_a_bound_of_1000_changes_and_not_1001`
  0.82 s (9.3-10.1 s); `composite::keys_order_as_the_folded_tuples` 0.22 s (1.9-2.0 s);
  `projections_slow` `a_report_over_records_committed_through_the_store_completes_in_pages` 25.3 s,
  the binary 25.3 s (41-51 s); the verification lib test
  `the_generator_places_schema_changes_the_kernel_reads` 49.8 s (87-101 s), its stack samples in the
  conversions of `segments::plan_change`, which verification's `segment_record_pass` calls from
  outside the kernel once a pass.

### Crossing cost and rule *boundary-at-the-edge* (measured, rule unchanged)

The rule keeps in Rust what Rust that stays calls, because each crossing converts its arguments.
With optimised emitted code the conversion is still the cost: `ledger::header_of(&State, ..)`
(swapped; the Rust does one map lookup, 0.2-1.4 us) costs 25 us a call on the empty notes world,
163 us with 100 records, 1.6 ms with 1,000 and 19.8 ms with 10,000, about 2 us a record; a call
with a one-character text (`composite::fold("a")`) costs 2.5 us. Swapping a function Rust calls once
a row or once a record would make that loop quadratic in the state, as `Shape::row` did
(`projections_slow` 95 s). The measurements support keeping the rule (the owner's decision); they
also show that the edges that remain (`World::state`, `World::step`, `segments::plan_change`) are
priced by the size of what they convert, not by their work.

### Checks

- `npm run test:scripts` runs the Python tests of `noema/core` and `noema/pipeline/emit`
  (`scripts/noema-python.test.mjs`, about 2 s; `test_check_parity.py`, `test_check_parity_surfaces.py`
  and `test_no_doc_notes.py` are listed as slow, at 40 s a case, 90 s and 80 s, and run by hand). A
  new test file runs unless listed. `speed.py` and `check_impact.py` are not run there: the first runs
  a crate's test binaries, the second needs a pinned Noema build. The gate's script glob
  (`scripts/spec-gate.mjs`, `(gate|test)-*.test.mjs`) does not pick the file up.
- `test_check.py` and `test_agree.py` called `unittest.main()` before their last classes, so running
  the file as a script skipped them; discovery ran them.

### Gates and a pre-existing overrun

`swap.py <crate> --check` passes for all six crates; `check.py` passes for all six; the tests of
kernel, substrate, storage-api, projections and protocol pass, verification's with `lake` (Lean
4.36.0, `lean/lean-toolchain`), and the backend's with `--features strata-backend/development`;
clippy `-D warnings` passes on the six crates and `cargo fmt --check` on the hand-written crates;
`speed.py kernel` and `speed.py substrate` pass against the committed records; `npm run test:scripts`
passes. **`verification_slow` is over the 90 s binary cap**: 101 s with its default test threads
(`random_sequences_run_the_same_on_the_lean_model_and_the_kernel` 62.7 s alone, between the Lean model
process, the Rust transition and `segments::plan_change`'s conversions). At the starting revision
`01c13c4`, measured the same way back to back, it took 185 s (that test 138 s), so the overrun
predates this work and this work nearly halves it; `scripts/test-tiers.json` still records 7.97 s.

## Adopting Noema #30 (WG-7259, WG-7260)

Noema master `25d81291` brings PR #30: each emitted crate keeps its constants, fieldless constructors
and text literals in one thread-local table of typed `RefCell` slots (no `HashMap` lookup, hash or
downcast per use; a fieldless constructor or a text literal is a reference count, not an allocation),
and a text literal only read prints as a Rust string literal. `noema/core/noema-rev` pins it and all
six crates are re-swapped; `swap.py <crate> --check` and `check.py <crate>` pass for each.

### What changed for Strata

- **The bridge.** Nothing: the interface the bridge reads (`interface.txt`'s types, the export
  signatures) is unchanged, so `nm_bridge.rs` was regenerated identical and the bridge generator
  (`noema/skeleton/src/bridge.rs`) needed no change. The swapped counts did not move either (kernel
  215, substrate 48, protocol 3, storage-api 16, projections 5, verification 13) until the holds below.
- **The purity scan (KRN-012).** Every emitted crate, not only the runtime, now names `thread_local`
  and `RefCell` for its slot table. The scan passed unchanged, because its exception admitted the
  runtime's tokens in every emitted crate. It is now split by crate (`crates/verification/tests/purity.rs`):
  the runtime crate (`<prefix>_rt`) may name its counters' and caches' tokens (`thread_local`, `RefCell`,
  `Cell<`, `HashMap`, `HashSet`); every other emitted crate only `thread_local`, `RefCell` and `Cell<`, so
  a `HashMap` there, gone since #30, is refused (seeded in `the_emitted_exception_admits_only_the_runtime_state`).
  KRN-012's text ("the emitted runtime's per-thread counters and caches") still describes the exception:
  the slot tables are caches no result can observe. No requirement text changed.
- **The pin check.** See *The pinned Noema revision*: the time rule refused the 7acec52e-era
  `noema-lang` though #30 did not touch it; Lake now answers.

### `swap.py` was not a fixed point (fixed)

`swap.py kernel --check` failed right after `swap.py kernel`: the pass's cleanup removed
`world::SnapshotSource::candidates`, dead once `World::search` swapped, and with no Rust caller left
`search::candidates_in` may swap, which only a second pass did. The docstring's "idempotent on its own
output" was a claim nothing enforced. `swap.py` now repeats a pass (plan, emit, bridge, rewrite,
cleanup) until one changes nothing, refusing after 8 passes; `--check` stays one pass, so it now
checks a fixed point. Tests: `test_swap.py` (`FixedPoint`). Kernel: 220 swapped, 354 stay Rust; 4 public
functions were removed as unused.

### Holds retried

Criterion as before (`noema/core/speed.py kernel`: every test within 3 times its held time plus 1 s,
`kernel_it` under its 90 s cap), against a record taken with Noema #30 and the seven holds. The shared
machine was loaded (other sessions building), so the record's times are 10 to 30 % above *Adopting
Noema #29*'s; each lift was tried as a group, then narrowed.

| Entry | Swapped, the worst test (held) | Verdict |
| --- | --- | --- |
| `query_plan::read_missing`, `read_missing_with_stats` | every `query_plan` test within its bound (`a_field_..` 7.0 s against 5.1 s) | **lifted** |
| `query_plan::read_named_planned` | gate passes | **lifted** |
| `world::World::search` | gate passes | **lifted** (with it, `search::candidates_in`) |
| `world::World::read` | `query_plan::a_field_the_reader_may_not_read_..` 17.9 s (5.1 s), 3.5 times | kept |
| `world::World::step` | `record_rules_differential::the_page_refuses_only_drafts_the_kernel_refuses` 62.6-65.1 s (4.5 s), 14 times; `computed::a_write_that_would_recompute_..` 1.6-2.5 s (0.16 s) | kept |
| `composite::fold_char` | `composite::the_fold_is_the_simple_case_fold_of_unicode_16` 2.2-2.5 s (0.33-0.51 s), 5 to 7 times | kept |

Kernel 220 of 574 swapped (was 215 of 578); substrate and verification hold nothing. Two
translation costs found by stack samples of the query reads, fixed (`check.py kernel` passes;
`agree.py` has no readable call for either, so Strata's `query_plan` tests are the check, and they
pass with both swapped):

- `query_plan.index_page` looked each candidate's field up (`Record.get`: `std.map.get` and a clone)
  on every comparison of its sort, as the Rust does by reference. It now keys each record once and
  sorts the pairs, as `pair_page` does.
- `Reader.keyed` folded with an accumulator `(Result, Reader)` whose error arm returned the
  accumulator whole (`[_] => Acc`). The emitted code therefore cloned the accumulator before matching
  it, the keyed array was shared, and every push copied it (`Arc::make_mut`): quadratic in the window.
  `limits::a_scan_over_more_than_the_scan_bound_..` took 3.6 s against 0.24 s with `World::read` swapped
  because of it. The arm now rebuilds the error from its parts and the array moves. **The pattern is a
  class:** 47 arms in 41 other definitions of the kernel's translation return an accumulator named
  `Acc` whole; none was measured slow, and no check refuses the pattern yet (the speed gate is what
  found this one). Whether it is fixed in each translation or in Noema's emitter (finding 2 below) is
  open.

What is left in the held entries is Noema's std and the crossing (stack samples, in `held.json`):

- `World::read`: 16 of 44 samples in `std.array.sort`'s merge (a `std.array.range` of `int` positions
  allocated per merge, `int` index arithmetic, a slice copied at each level, two closure calls and an
  `Arc` per comparison), 8 in the `Debug` text `rules.authorize_needing` builds (as the Rust does), 7
  converting records where Strata's tests call `index_page` from Rust.
- `World::step`: 22 of 39 samples in `normalise.emoji_form` (`std.char.is_emoji` and
  `is_emoji_presentation`, each a `std.unicode.range_find` binary search with `int` indices), 16 in
  `std.str.nfc`; and the whole `World` converted at each step.
- `fold_char`: per call the bridge (guards, `catch_unwind`) and the constant slot; per probe an `Arc`
  clone and drop of the table text (`fold_hex` takes it by value) and a fuel tick. #30's slot did not
  change it measurably.

### Measurements (Noema #30)

Alone on the 4-core machine at load about 1 (debug build, emitted crates at opt-level 2):

| Binary or test | #29 | #30 |
| --- | --- | --- |
| `kernel_it` | 11.6 s (14 holds; 10.6 s recorded) | 13.7-14.4 s, 13.9 s alone (3 holds, 220 swapped) |
| `projections_slow` `a_report_over_records_committed_through_the_store_completes_in_pages` | 25.3 s | 20.2 s (binary 20.2 s) |
| verification lib `the_generator_places_schema_changes_the_kernel_reads` | 49.8 s | 39.9-42.2 s |
| `verification_slow` | 101 s (over the 90 s cap) | 79.4 s and 83.7 s alone; 156 s inside a full `cargo test` run while other sessions built |

`verification_slow` is under its cap alone, but its longest test is now
`the_lean_proofs_check_with_only_standard_axioms` (69-76 s, `lake` checking the Lean model), with
`random_sequences_run_the_same_on_the_lean_model_and_the_kernel` at 54.6 s (62.7 s): the binary's
time is mostly Lean, not the swap, and it is within 10 s of the cap, so a loaded machine puts it over.
`scripts/test-tiers.json` still records 7.97 s for it.

### Gates

`swap.py <crate> --check` and `check.py <crate>` pass for all six; `cargo test` of the six crates and
the backend (`--features strata-backend/development`, verification with `lake`) passes;
`cargo clippy --no-deps -D warnings` on the six and `cargo fmt --check` on the hand-written crates pass;
`speed.py kernel` and `speed.py substrate` pass (records re-taken); `npm run test:scripts` passes (150
tests).

### Noema findings (not changed here)

1. `std.array.sort`/`merge`: per merge an allocated `std.array.range` of `int`, `int` index arithmetic
   per element, a slice copy per level, a curried comparator (two dynamic calls and an `Arc` per
   comparison). It is what keeps `World::read` held.
2. A `case` over a value that one arm returns whole clones the scrutinee, so the fields the other arms
   take are shared and an append to them copies the array (`Reader.keyed`). Moving the scrutinee into
   the arm that takes it apart, when the whole is used only in another arm, would remove the class.
3. A text argument is passed by value: a callee in a loop (`fold_hex` per probe) costs an `Arc` clone
   and drop per call.
4. Unchanged from #29: `std.char.is_emoji`/`is_emoji_presentation` search with `int` indices and
   `std.str.nfc` dominate `World::step`'s hold.


## Adopting Noema #31 (WG-7259, WG-7260)

Noema master `9c6fa897` brings PR #31: std's Unicode, emoji and `std.map` searches run on machine
integers, read-only text arguments are borrowed, a curried definition is emitted once (no `_u`/`_l_N`
twin), and `std.json` reads an object's members in a loop. `noema/core/noema-rev` pins it and all six
crates are re-swapped; `swap.py <crate> --check` and `check.py <crate>` pass for each. The bridge and
the rewritten Rust did not change; the emitted Rust shrank (284 files, 72,176 lines in, 140,616 out).

### `UNOPTIMISED` removed: the UUID parse named once

`nms_strata_substrate_subscribe` built at opt-level 0 (STOPGAP `UNOPTIMISED`, *Adopting Noema #29*).
#31 halved it (576 KB to 316 KB: no twin bodies) and it then took 104 s at opt-level 2 (595-622 s
before). What was left was the translation's own: `Selector::from_request` reads a segment id as
`serde_json::from_value::<SegmentId>`, which is `uuid::Uuid::parse_str` (four forms: 32 hex digits,
hyphenated, braced, `urn:uuid:` in any case) then `Uuid`'s `Display`. The translation wrote that out
inline, in one expression: per form the hex check, then `lower_ascii` of the joined digits once per
group (five times), the braced and URN forms re-slicing `strSlice(N, 1, 36)` or `strSlice(N, 9, 36)`
about thirty times. The arms `o8`, `o13` and `o18` were 33-60 KB of straight-line code with a bounds
check per slice.

`noema/core/substrate/subscribe.nl` now names each part once: `uuid_text` (the four forms of an ASCII
text), `uuid_hyphenated`, `uuid_simple` (lowers the digits once) and `uuid_hex`, each noted "no Rust
counterpart", as `fold_find` is. Checked:

- `check.py substrate` passes;
- `agree.py` agrees on the 16 recorded calls and on 32 more, of every form and of near misses (wrong
  braces, a misplaced hyphen, a non-hex digit, a non-ASCII text of the right length, the URN prefix in
  mixed case), recorded from the uuid crate (1.29.3, Strata's lock) by a scratch program; the old
  translation agrees on all 48 too, so the change keeps its meaning;
- new test `subscribe::tests::a_segment_id_is_read_in_every_form_the_uuid_crate_reads` asks the uuid
  crate itself for 23 texts, since the recorded calls held only the hyphenated form and one refusal.

With the parse named, the substrate's namespaces weigh under Noema's crate bound (1 MB) together, so
Noema's partition (`codegen/Codegen/Partition.lean`, step 2) groups them into `nms_strata_substrate_1`
(1.09 MB) and `_2` (187 KB) instead of one crate per module. At opt-level 2 they build in 18 s and
5 s. `UNOPTIMISED`, the generated profile block in the root `Cargo.toml` and the code that wrote it are
removed; `test_swap.py` refuses any profile of an emitted crate's own, and a seeded manifest with the
old lines shows the check is not vacuous.

**What would catch the class next time.** Nothing at design time yet. Repeated subterms are common in
the translations (a scan of every definition finds larger duplicated weight in
`DependencyGraph.of`, `project_record` and `footprint`, which LLVM handles quickly), so a duplication
lint would not single this one out; the cost came from duplicated text slicing with its bounds checks
in one straight-line body. The guard that exists is the build itself: no emitted crate may be exempted
from optimisation, so a crate LLVM chokes on shows up as a slow build, not as a quiet profile entry.
A compile-time budget per emitted crate would make it a check (not built).

### Holds retried

Criterion as before (`speed.py kernel`), against a record taken with Noema #31 and the three holds
(`kernel_it` 15.3 s). All three lifted together fail (`kernel_it` 55.6-63.5 s); narrowed:

| Entry | Swapped, the worst test (held) | Verdict |
| --- | --- | --- |
| `composite::fold_char` | `composite::the_fold_is_the_simple_case_fold_of_unicode_16` 0.48-0.69 s (0.34 s); 2.2-2.5 s with #30 | **lifted** |
| `world::World::read` | `query_plan::every_plan_returns_the_rows_of_a_scan_in_the_same_order_across_pages` 10.0-13.9 s (3.4 s; bound 11.2 s), over the bound in 2 of 5 runs; `query_plan::a_field_the_reader_may_not_read_..` 18.6-19.1 s (7.0 s), within | kept |
| `world::World::step` | `record_rules_differential::the_page_refuses_only_drafts_the_kernel_refuses` 32.9-37.4 s (4.0 s), 8-9 times (14 with #30); `computed::a_write_that_would_recompute_..` 1.96-2.84 s (0.08 s) | kept |

Kernel 221 of 574 swapped (was 220). `fold_char` lifted on #31's borrowed text: its table text is no
longer cloned and dropped at each probe. `World::step` nearly halved with the machine-integer emoji
searches but stays far over; what is left is `std.str.nfc` and the per-character table searches, and
the whole `World` converted at each step. `World::read` is unchanged in kind: `std.array.sort`'s merge,
which #31 did not touch. Both reasons in `held.json` carry the numbers; the #30 stack samples were not
re-taken.

### Measurements (Noema #31)

Alone on the 4-core machine at load about 1 (debug build, emitted crates at opt-level 2, `-j 3`):

| Binary, test or build | #30 | #31 |
| --- | --- | --- |
| `kernel_it` | 13.9 s (3 holds, 220 swapped) | 14.4-15.5 s (2 holds, 221 swapped); 15.3 s with 3 holds |
| `projections_slow` `a_report_over_records_committed_through_the_store_completes_in_pages` | 20.2 s | 22.0 s (binary 22.0 s) |
| verification lib `the_generator_places_schema_changes_the_kernel_reads` | 39.9-42.2 s | 48.9 s |
| `verification_slow` | 79.4-83.7 s alone | 88 s alone; 166 s inside the full `cargo test` run below |
| the substrate's emitted Rust at opt-level 2 | `nms_strata_substrate_subscribe` 595-622 s (kept at opt-level 0) | `nms_strata_substrate_1` 18.1 s, `_2` 4.6 s |
| `cargo build -p strata-backend`, every crate cleaned (third-party included) | not measured | 651 s |

- The backend build is not comparable with *Adopting Noema #29*'s 411 s and 886 s, which cleaned only
  the local crates: `cargo clean -p` of the local packages rebuilt the third-party crates too (444 of
  638 units, 780 s of their compile time), and touching sources did not force a rebuild. Its largest
  units are emitted kernel and verification crates of 28-35 s each; no emitted crate is near the
  minutes the stopgap was for.
- `verification_slow` is within its 90 s cap alone by 2 s: its longest tests are Lean
  (`the_lean_proofs_check_with_only_standard_axioms` 79.9 s, three model runs of 60-67 s), not the swap.
  Inside a full run it is far over. This predates the work (*Adopting Noema #30*); `scripts/test-tiers.json`
  still records 7.97 s for it.
- The verification lib test and `projections_slow` are 10-20 % slower than #30's record; neither path
  changed in this work (no hold there moved), and the machine's load varied across the session, so the
  difference is not attributed.

### Gates

`swap.py <crate> --check` and `check.py <crate>` pass for all six; `cargo test` of the six crates and
the backend (`--features strata-backend/development`, verification with `lake`, Lean 4.36.0) passes
(528 s); `cargo clippy --no-deps --all-targets -D warnings` on the six and the gate's
`cargo fmt --check` on the hand-written crates pass; `speed.py kernel` and `speed.py substrate` pass
(records re-taken with the committed swap); `npm run test:scripts` passes (150 tests).

### Noema findings (not changed here)

1. Unchanged from #30: `std.array.sort`/`merge` keeps `World::read` held; `std.str.nfc` and the
   per-character emoji table searches keep `World::step` held.
2. Unchanged from #30: a `case` whose arm returns its scrutinee whole clones it (`Reader.keyed`).
3. The partition's grouping depends on the weight of a whole namespace subtree, so a smaller
   translation of one module can regroup its neighbours (here seven substrate crates became two).
   Not a defect, but the emitted crate names are not stable across translation changes; anything that
   names an emitted crate (as `UNOPTIMISED` did) breaks on unrelated edits.
4. The emitter does not share repeated pure subterms of one body (no common-subexpression step), so a
   translation that repeats a text operation pays for it in code size and LLVM time; Strata names
   such parts by hand.
