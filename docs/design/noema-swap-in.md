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
   `int` is the runtime's `Big`; `bool` and `unit` are `u8`; `char` is `u32`; text is `Arc<str>`; an array is
   `Arc<Vec<T>>`; an instance at type arguments has a hashed name (`Tstd_Map_074347ad`).

3. **The bridge (to build).** For each crate, generated from the same reading of the Rust that wrote the
   skeleton (`noema/skeleton`, which already maps every Rust type to its Noema type):
   - per (Rust type, Noema type) pair used at the boundary, a conversion each way, named by the type table;
     a record's fields by the names of the `.nl` declaration, a sum's constructors by their order;
   - every public function and method whose definition is filled and reaches no hole keeps its signature, and
     its body becomes: convert the arguments, call `nm_export_<name>`, convert the result back (a `&mut`
     argument is written back from the threaded result, as the skeleton threads it);
   - private items nothing calls any more are removed; items with a reachable hole (effects at the boundary)
     stay Rust.
   The emitted crates are committed under `noema/generated/rust/<crate>/` (excluded from the workspace's
   members, depended on by path), with the specification's hash, like the other generated files.

4. **The gate.** Strata's own tests of the crate, unchanged, run against the swapped crate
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
  catch. Swapping the bodies removes the planted defects, so those tests change meaning. Decision for the
  owner: plant them in the `.nl` (a Noema-side mutation), or retire the feature for swapped code and rely on
  agreement and the tests.
- **Generic functions** (`canon::canonical_json<T: Serialize>`) cannot be exported as one function: Noema
  exports monomorphic instances. Each instance the crate's callers use is exported under its own name, or the
  function stays Rust over swapped helpers.
