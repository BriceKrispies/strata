# Divergence register — native Strata spec vs specc-generated Rust (WG-6882)

Every known point where the Noema-native translation's generated Rust will differ
from specc's, or where semantics are not identical. Status: OPEN = needs parity
work or owner decision at generation time; JUSTIFIED = reasoned functionally
same, recorded here so the parity phase can verify rather than rediscover.

## D1. Fault channel representation (OPEN — owner/kernel decision)

- specc: checked arithmetic/conversion failures are values: `Result<R, Fault>`
  (no declared errors) or `Err(Failure::Fault(Fault{op}))` (errors declared).
- Native: signatures carry no Fault component (`Result<R,E>` for errors fns,
  plain `R` otherwise); checked kernel prims fault as machine failures.
- Observable difference: a faulting call returns an Err value in specc Rust,
  but fails evaluation natively. Parity holds only for non-faulting executions.
  (errors_op REPORT Q4; same stance pre-existing in convert.py slices.)
- Resolution options at generation: (a) accept + scope parity claims to
  non-faulting executions; (b) add Fault merging to native signatures
  (translator change: wrap return types in a Failure ADT mirroring specc);
  (c) kernel-level fault-as-value prims (kernel change, owner-gated).
  Owner decision needed before claiming identical behaviour for faultable fns.

## D2. Float formatting (OPEN — kernel/stdlib gap)

- No `strOfFloat` prim and no std float-formatting def; Rust/serde print the
  shortest round-trip decimal (Ryu). Exact binary expansion generated in terms
  would NOT match (`0.1` -> 55 digits), so format Display/Debug/Json on
  f64/f32 is refused by name (1 corpus fn: json-number-text; Debug/Json float
  classes 0 corpus uses today).
- Resolution: a `strOfFloat` kernel prim or a proven Ryu in std (kernel
  proposal per BRIEF: propose to owner first). Until then these stay refused.

## D3. Debug string approximation (JUSTIFIED, bounded)

- format_op `ALLOW_DEBUG_STR_APPROX=True`: Rust `escape_debug` exact for ASCII,
  C1 controls (via std.char.is_control), Zl/Zp/Zs; other non-ASCII (combining
  marks, Cf/Co) passes through unescaped (std has no such tables).
- Corpus Debug string values are ASCII identifier-like: exact there.
  Divergence materializes only for strings containing such characters in
  `{:?}` positions. Flip the flag off => refuse `format-debug-str` instead.

## D4. JSON set ordering (JUSTIFIED, 0 uses)

- serde_json prints BTreeSet elements sorted; native fmt_json over a set uses
  stored order. std.set stored order is cmp-sorted (set invariant), so orders
  coincide unless the cmp differs from Rust Ord derivation. 0 corpus uses of
  `{:json}` on sets (2 total Json holes, both str).

## D5. Char Debug (JUSTIFIED, 0 uses)

- Exegra debugValue writes char bare; Rust derived Debug quotes it (`'x'`).
  Translator follows Exegra (reference semantics). 0 corpus uses.

## D6. Id/scalar constraint enforcement (OPEN — semantic widening)

- specc: building a constrained id from a dynamic string checks pattern/
  maxLength and faults on violation; string *literals* are checked at compile
  time (translator mirrors the literal check).
- Native: `con(...)` wraps any string; dynamic constructions from
  unvalidated input can produce ids specc would fault on. Values that came
  from specc-generated Rust already satisfy constraints, so round-trips agree.
- Resolution options: translator wraps dynamic constructions in a checker
  def (pattern match per id type — patterns are regexes, most are simple
  char-class/length checks generatable as predicates); or accept + scope
  parity to valid inputs. Decide at parity phase; count of dynamic id
  constructions in corpus is the sizing input.

## D7. UUID representation (JUSTIFIED with D6 caveat)

- specc uuid repr is the uuid crate type; native models it as a newtype over
  str. Display prints the stored hyphenated text (identical for values
  originating from specc). Parsing/validation of arbitrary strings follows D6.

## D8. sortBy complexity (JUSTIFIED functionally)

- Native sortBy is stable insertion sort (filter-count + insert_at), O(n^2);
  specc emits Rust sort_by (stable, O(n log n)). Same output order (stable
  w.r.t. key, ties keep source order — verified against specc semantics:
  insertion after equals). Performance only; adversarial inputs (very large
  lists) could time out natively where Rust would not.

## D9. Recursion widening (OPEN — translator accepts more than specc)

- specc restricts self-recursion to structural recursion (decreasing union
  parameter) and refuses cycles. The native translator accepts any call graph
  the kernel types; emitted Rust could recurse unbounded where specc refuses
  to compile. Corpus functions are specc-checked already (all 364 compile
  under specc), so no corpus fn is expected to exploit the widening; the
  divergence is about the translator's acceptance, not current outputs.

## D10. Emission shape (OPEN — the parity phase's central question)

- Noema emit-app prints nm_* crates: Arc-based values, `k_<id>` functions,
  __nm_fail process-exit faults, struct{f0,f1} for named-field ADTs,
  enum wrappers. specc prints idiomatic Rust against strata-runtime
  (serde derives, BTreeMap/Set, tuple structs for ids, Result/Failure).
- Textual identity via emit-app is impossible. Options for generation phase:
  (a) accept nm_* shape + adapt hand-written consumers (kernel/backend/bff
  currently bind strata-model APIs — large migration);
  (b) write a Strata-target emitter plugin in Noema that prints specc-shaped
  Rust from native defs (the WG-6288 target-contract route; specc's backend
  emitters rewritten as Noema emitter definitions);
  (c) hybrid: nm_* for pure functions (behaviour parity via differential
  drivers), specc-shaped emitter only where consumers bind (types/records).
- This is an owner decision; the register recommends (c) scoped by consumer
  census at generation time.

## D11. Machine steps (OPEN until WG-6891 lands)

- Step bodies for 116 generated machines: guard/set/emit/timer elaboration,
  delay conversion (spec `after` to ms), overflow -> StepError::Rejected
  mapping vs kernel fault (same class as D1), dispatch tables and
  from_record/to_record storage conversions not yet translated.
- Model-level behaviours (305) have no generated Rust; native holes there
  have no parity counterpart (correctly absent, not a divergence).

## D12. Contract handlers (JUSTIFIED holes, generation scope)

- 441 contract defs are holes (handlers are implementing components' work);
  specc routes.rs generates routing/client stubs around them. Parity for
  routes area is emitter work (D10), not translation work.

## D13. Shared/boxed transparency (JUSTIFIED)

- `shared<T>`/`boxed<T>` render as plain `T` natively (immutable values;
  specc itself treats shared<T> as T to the body language). Ownership/memory
  shape differs in emitted Rust (Arc cloning vs value copies); semantics same.

## D14. Field-name loss in emission (OPEN, cosmetic unless consumers bind)

- Named fields emit as positional f0/f1/... in nm_* Rust. If D10(b/c) is
  chosen, the Strata emitter must restore specc field names (they are in the
  native type decls' #names sidecars).
