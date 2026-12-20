# The skeleton generator (WG-7251)

`strata-nl-skeleton` reads one pure Strata crate's Rust source with syn (no build, no type
checking) and writes its skeleton in the Noema language: every type, and every function, method and
constant as a `def` with its real signature and a `hole`. It makes no judgement calls: what it cannot
map is a named refusal. Running it twice gives the same bytes.

```sh
cargo build --release --manifest-path noema/skeleton/Cargo.toml
noema/skeleton/target/release/strata-nl-skeleton --crate crates/kernel --spec noema/spec \
  --module-prefix strata.kernel --out NEW --crate-label crates/kernel \
  --with-module strata_model_core::tenant_rule_language=crates/model-core/src/tenant_rule_language.rs
python3 noema/core/reskeleton.py kernel --from NEW   # keeps every filled definition
python3 noema/core/check.py kernel        # every file passes noema-lang check against the spec store
python3 noema/core/check_debug.py && python3 noema/core/check_json.py   # generated text agrees with Rust
```

The crate is outside Strata's workspace (it has its own `[workspace]` and is excluded from the
root one).

## After the swap

`noema/core/swap.py` rewrites a crate (the kernel): the swapped functions' bodies call the Noema
emission, and the items only they used are deleted. Such a crate (it holds `src/nm_bridge.rs`) is no
longer the source of its translation, so the generator **refuses to read it**, by name: a skeleton
from it would be wrong (the deleted `ledger::Reach` took its `Debug` printer with it). Two ways in:

- the bridge modes (`--bridge-plan`, `--bridge-generate`), which `swap.py` runs on the swapped crate
  by design (the swap reads its own output, so it is idempotent and `--check` works);
- `--pre-swap-rev REV`: the crate's source at REV, a revision before the swap, is read instead
  (`git archive` into a temporary directory, the crate's siblings linked beside it). The kernel's
  is `noema/core/kernel/pre-swap-rev`:

```sh
noema/skeleton/target/release/strata-nl-skeleton --crate crates/kernel --spec noema/spec \
  --module-prefix strata.kernel --out NEW --crate-label crates/kernel $(cat noema/core/kernel/skeleton.args) \
  --pre-swap-rev "$(grep -v '^#' noema/core/kernel/pre-swap-rev)"
python3 noema/core/reskeleton.py kernel --from NEW   # takes the whole-generated modules, keeps every fill
```

From then on a swapped function is changed in its `.nl` (then `check.py`, `swap.py`, the crate's
tests); a function that stays Rust in Rust and in its `.nl`. **Limitation:** Rust changed after the
pre-swap revision (a new type, a changed derive) is not seen by the generator; the lasting fix is
that the `.nl` becomes the source of the crate's types as well, which it is not yet.
`--instrument` (record.sh) is refused on a swapped crate too: a swapped function's agreement
evidence is what was recorded before the swap. A swapped crate read as a dependency
(`--with-crate`) is read as it is: only its public names are resolved, and the swap keeps them.
The bridge plan (`--bridge-plan`, run by `swap.py` on the swapped crate) refuses, by name, to keep in
Rust a function an earlier swap replaced (its body calls `nm_export_..`): its Rust is gone, so
holding it (`held.json`) or a new caller that stays Rust needs its Rust restored from the pre-swap
source first. A planted definition's switch is typed data, `noema/core/<crate>/planted/switches.json`
(definition id to the crate's `fn() -> bool`); the generator reads no doc note.

## Output (`noema/core/<crate>/`)

- `<module>.nl`: one file per Rust module, `module strata.<crate>.<module>.`. Each `def` carries a
  `doc` note `rust <file>:<first>-<last line> <rust path> [rules: ..] -- <rustdoc>`, and its hole's
  reason is `<file>:<line>`, so a filler finds the original without a lookup.
- `holes.json`: every hole with its call-graph dependencies, its strongly connected component and its
  layer (one more than the deepest layer it calls), ordered by layer, module and id: a wave is a set
  of holes of one layer, grouped by module.
- `refusals.json`: file, line, item, construct, class, reason. Each class is one translation-rule
  task.
- `summary.json`: counts, refusals by class, holes by rule.
- After the files hold fills, regenerate into a scratch directory and merge with
  `python3 noema/core/reskeleton.py <crate> --from DIR`. A definition the files have filled is kept;
  an unfilled single hole takes the new skeleton's equations.

## Translation rules

A rule is written once here and in the generator, and named in the `doc` note of every def it
applies to.

| Rule | Rust | Noema |
|---|---|---|
| (native types) | a type `strata-model-core` generates | the spec's native type, `adt(strata.types.X, ..)` |
| (local types) | a kernel struct or enum | `type $X :: X(field: Ty, ..)` (struct: one constructor named after it; tuple fields unnamed); `derive [eq]` for `PartialEq`, `[cmp]` for `PartialOrd`/`Ord` |
| (containers) | `Vec`, `VecDeque`, slices, arrays; `Option`; `BTreeMap`; `BTreeSet`; tuples; `()`; `Result<T, E>` | `array`; `option`; `map`; `set`; `tuple` (2 to 8); `unit`; `adt(strata.types.Result, [T, E])` |
| (indirection) | `&T`, `Box`, `Arc`, `Rc`, `Cow` | `T` (values; sharing is not observable in pure code) |
| `usize-as-int` | `usize`, `isize` | `int` |
| `hashmap-as-ordered-map` | `HashMap`, `HashSet` | `map`, `set` (ordered: iteration order becomes key order) |
| `mut-threading` | a `&mut T` parameter (or `&mut self`) | the parameter is `T`, and the result carries its final value after the Rust result: `R`, then the threaded values, as one `tuple` (just the value when the Rust result is `()` and one value is threaded) |
| `fnmut-as-state` | a parameter `impl FnMut(A..) -> R` or `&mut impl FnMut(..)` (a closure that changes what it captures) | a fold step over a state type the caller chooses: `arrow(S, [], arrow(A.., [], S))` (`tuple(R, S)` when `R` is not `()`), followed by a parameter for the state, whose final value the function returns. `aggregates::walk` is `$walk(TVisitSt) :: Expr -> step -> TVisitSt -> TVisitSt`; a caller passes what its closure captured as the state |
| `single-impl-bound` | `fn f<S: Tr>(s: &mut S)` where the crate has exactly one `impl Tr for X` | `S` is `X`, and `S::Assoc` is that impl's associated type (`search::run` over `world::SnapshotSource`) |
| `asref-str-as-str` | `fn f<S: AsRef<str>>(names: &[S])` | `S` is `str`: every Rust string type is Noema's `str`, and the body only reads the text (`lean::op_outcomes`) |
| `const-as-unit-arrow` | `const X: T` / `static X: T` | `def $X :: arrow(unit, [], T)`, `$X(Unit) := ..`. A value made only of literals (str, int, char, bool, and arrays and tuples of them, `&[..]` included) is written whole, e.g. `case_fold.SIMPLE_CASE_FOLD` |
| `fn-trait-as-arrow` | `impl Fn(A) -> B`, `F: Fn(A) -> B`, `fn(A) -> B` | `arrow(A, [], B)` |
| `iterator-as-array` | `impl Iterator<Item = T>`, `I: IntoIterator<Item = T>` | `array(T)` (materialised) |
| `into-string-as-str` | `impl Into<String>`, `impl ToString`, `impl AsRef<str>` | `str` |
| `alias-expanded` | a non-generic `type X = Y;` | `Y` |
| `extension-trait-as-functions` | a trait implemented exactly once in the crate (the `...Ext` traits on model types) | its methods as defs `$<module>.<Type>.<method>`, the trait's default methods included |
| `display-as-str` | `impl Display for T` | `def $<Type>.display.fmt :: arrow(T, [], str)` |
| `match-as-equations` | a body that is one guard-free `match x {..}` or `matches!(x, ..)` on a parameter of enum (or `Option`) type | one equation per constructor in the type's declaration order, with the constructor named and its fields bound. `matches!` is translated whole (`lit(bool(..))`) and is no longer a hole; a `match` keeps one hole per constructor whose reason is `<file>:<line of the arm> <Constructor>`. Added after wave 1, where the one wrong fill came from constructor order. |
| `const-literal` | a `const`/`static` whose initializer is a literal of its type: an integer expression of literals (`+ - *`, unary `-`), a string, a bool, a char, or an array of such | the value itself, e.g. `$DAY_MS(Unit) := lit(u64(86400000)).`; translated whole and not a hole (150 kernel constants). Added before wave 3: constants take no arguments, so no test records a call to them and the agreement check could never judge a filled one |
| `mut-ref-as-value` | a `&mut T` held in a struct field, or inside an `Option` parameter | `T`; a field holds the value itself, and an `Option<&mut T>` parameter is threaded as `option(T)` like a `&mut T` |
| `mut-return-as-lens` | an accessor returning a `&mut T` (also in `Option` or `Result`) borrowed from its one `&mut` parameter | the accessor reads the part (the parameter by value, nothing threaded), and a generated `$<id>.put` (kind `lens-put`, no Rust body) takes the same parameters and the changed part and gives the whole back. A caller's assignment through the returned reference is a `.put` call, and every caller of the accessor depends on its `.put` |
| `loop-as-recursion` | a `loop`, `while` or `for` in a body | the body stays a hole, but the generator finds each loop and records it in the note (`[loops: L73 loop carries year: i64; exits return]`) and in `holes.json` (`loops`): its line, kind and nesting depth; the state it carries (the locals and parameters it assigns, or changes through a mutating method, that were declared before it), each with its Noema type where the Rust states or implies it and `?` otherwise; and its exits (`return`, `break`, `break-value`, `continue`, `?`, plus `condition` for `while` and `exhausted` for `for`). A returned accumulator (`out`, `Ok(out)`, `Some(out)`) takes the return type. The filler writes the loop as a self-recursive `fn` whose argument is that state; see FILLING.md |
| `constraint-as-validator` | a model-core newtype constructor the kernel calls (`FieldId::new(text)`) | written whole into `model.nl` (module `strata.kernel.model`) from the specification's type constraints (`constraints pattern=.. maxLength=..` in the type's note): `$T.new(str)` gives `Result(T, TypeConstraintViolation)`, checking `maxLength` in chars and then the pattern, as model-core's `validate` does; `$T.matches(str)` runs the pattern compiled to a DFA (`src/model.rs`: the subset `^..$`, classes, groups, `\|`, `* + ? {m,n}`; anything else is refused by name). `$TypeConstraintViolation.to_string` is its `Display` text. A unit test checks every spec pattern's DFA against the `regex` crate |
| `debug-as-generated` | `{:?}` of a value (`format!("{:?}", v)`, a `{other:?}` in a message) | written whole into `debug.nl` (module `strata.kernel.debug`, `src/debug.rs`): for every specification or crate type whose Rust declaration derives `Debug`, `debug.<scope>.<Name>` gives Rust's derived text (`Name`, `Name(a, b)`, `Name { f: a }`; Rust's variant names, matched to the Noema constructors by position). A generic type takes one printer per parameter first. Helpers: `debug.str`/`char` (`escape_debug`), `bool`, `unit`, `int`, `u8`..`i128`, `ordering`, `array`, `option`, `set`, `map`, `tuple2`..`tuple4`; `uuid::Uuid` prints its hyphenated text bare. Refused by name (class `no-debug`): a type without `Debug`, with a float field (D2) or `bytes`, or whose shapes disagree. **Stopgap:** a non-ASCII char prints as itself, where Rust escapes the unprintable and grapheme-extending ones. `noema/core/check_debug.py` compares the output with Rust's |
| `serialize-as-generated` | serde's `Serialize` (`serde_json::to_value`, `canon::hash_of`) | written whole into `json.nl` (module `strata.kernel.json`, `src/json.rs`): for every type that derives `Serialize`, `json.<scope>.<Name>` gives the JSON tree as the specification's `Json`. Reads `rename`, `rename_all` (kebab, snake, lower, upper), `skip_serializing_if = "Option::is_none"`, `transparent`, `into = "String"` and `tag`; enums are otherwise externally tagged. Objects are sorted by key (`serde_json` without `preserve_order`). Helpers for the structural forms, `json.key` (a map key's text), `json.text` (`serde_json`'s compact text). Refused by name (class `no-json`): no `Serialize`, floats (D2), `bytes`, another attribute. Each object field is bound to a name, so the text grows linearly with the fields. `noema/core/check_json.py` compares with Rust | It also writes `json.decodes.<T>(Text) :: bool` for each type that reads a JSON string (`serde_json::from_value::<T>(Value::String(text)).is_ok()`): an externally tagged enum (a unit variant's name), a `try_from = "String"` type with a model constructor (`model.T.new` accepts it), a transparent `str` newtype (always); checked by `noema/core/check_decodes.py` (27/27 declared types, 369 samples). And `json.from_str` (`serde_json::from_str::<Value>`): noema-lang's `std.json.parse` read into `Json` (`json.of_std`), with the error as serde_json's Display text. A float's text is D2, so that arm is a hole. `check_json.py` compares six inputs with serde_json.
| `serialize-as-json` | a type parameter bounded by `Serialize` and not `Deserialize` | the specification's `Json`: the function takes the value's JSON tree, so `canon::hash_of(&x)` is `canon.hash_of(json.<T>(x))` |
| `extern-module` | a module of another crate the crate calls into (`--with-module strata_model_core::tenant_rule_language=FILE`) | read as a local module, `model_core::tenant_rule_language` (`strata.kernel.model_core.tenant_rule_language`, file `model_core.tenant_rule_language.nl`): the crate's paths into it become local, and its own `crate::types` is the specification. A type the specification declares (`Shape`, `EvalError`) is the specification's; the module's declaration only feeds `debug.nl` and `json.nl` |
| `dependency-crate` | another workspace crate this one uses (`--with-crate strata_kernel=crates/kernel=strata.kernel=noema/core/kernel`; a module that crate reads in turn: `--with-module strata_model_core::tenant_rule_language=FILE@strata_kernel`) | read whole under its name, so `strata_kernel::World`, `use strata_kernel::*` and imported functions resolve to the dependency's own ids (`strata.kernel.world.World`); nothing of it is written, and its holes and refusals are its own. The call graph resolves `module::f` and imported names through the same `use` resolution. `debug.nl` and `json.nl` hold only the crate's own types (`<prefix>.debug`, `<prefix>.json`) and call the dependencies' functions; `model.nl` is the kernel's. `check.py` and `agree.py` read the dependencies' `.nl` from `skeleton.args` and type-check them together | substrate (208 holes), verification (283) and protocol (12, with substrate as a second dependency) type-check with the kernel |
| `dyn-trait-as-record` | a trait of the crates read whose methods all take `&self` and have no generics (`Env`, `Record`, `TypeEnv`), and `&dyn T` / `Box<dyn T>` | a record type with one arrow field per method, without the receiver (a method of no other argument takes `unit`, so the record stays lazy). Each `impl T for X` adds `$X.as_<t>`, written whole: the record of X's methods applied to X |
| `formatter-as-str` | `&mut fmt::Formatter`, `fmt::Result` | the text written so far, threaded as `&mut String` is; `fmt::Result` is `unit` (formatting into text cannot fail) |
| (std traits) | `Default`, `From<X>`, `TryFrom`, `FromStr`, `Ord`, `PartialOrd`, `PartialEq` impls | their methods as defs `$<Type>.<trait>[_<x>].<method>`; `Eq`, `Clone`, `Copy`, `Error` impls carry nothing |

Multi-parameter functions are curried, `arrow(A, [], arrow(B, [], R))`, as in the native spec.
Generic parameters with only marker bounds (`Clone`, `Debug`, `Serialize`, ..) become declaration
type variables `T<Name>`.

Names resolve through each module's `use` items, re-exports and renames
(`pub use ...::TransitionResult as Transition`), as Rust resolves them.

## Refusal classes (kernel, first measurement)

| Class | Count | What it needs |
|---|---|---|
| `non-native-model-type` | 6 | The tenant rule language's `Shape` and `EvalError` are written by the lang emitter as fixed Rust text, not declared in the native spec. A spec gap: declare them natively. |
| `mut-ref-nested` | 5 | A `&mut` returned or held in a type (`invitation_mut`, `declarations_mut`, the query plan `Reader`). Rule: a lens (getter + setter pair) or rewrite the callers. |
| `trait-impl` | 3 | `expr.rs` implements the tenant rule language's `Record`, `Env` and `TypeEnv` traits: dispatch over a trait. Rule: the language's evaluator takes a record of functions (a dictionary). |
| `generic-trait-bound` | 2 | `search::run` over `S: Source`: same dictionary rule. |
| `generic-structural-bound` | 2 | `K: Ord` helpers: pass `cmp(K)` explicitly. |
| `macro` | 2 | `declared!` (a local macro generating declarations) and a `thread_local!` (a cache; not pure). |
| `associated-type`, `refused-dependency`, `fnmut`, `unknown-type` | 1 each | `SnapshotSource::Error`; the `Reader` type above; `aggregates::walk`'s FnMut visitor; `TenantState::records_of`'s concrete std iterator type. |

## Call graph

Edges come from call expressions and paths in bodies, resolved by owner type, module path and name.
Method calls are resolved by name only (there are no types), and names the standard library also
uses (`get`, `insert`, `len`, ..) are not linked; a missed edge shows up in the per-hole check,
which refuses to emit a fill that still reaches a hole.

Edges come from calls, function and constant reads (also inside macro arguments and format-string
captures such as `{NAME}`), and method calls. A method call whose receiver is a parameter of a known
type resolves to that type's method exactly; other method calls fall back to name matching, minus
the names the standard library uses. A call to a refused item is not an edge: the caller's
`blocked_by` in `holes.json` names it, transitively, and a wave must not assign a blocked hole.
Wave 2 found the earlier graph missing all three (refused callees, constants read in `format!`,
and `record.get()` on a parameter): those holes looked ready and their fills could not pass.
A one-segment path whose name the body binds (a `let`, `match`, closure or `for` pattern, or a
parameter) reads the local, so it is not an edge unless it is called: the trait swap found
`let mut needs = ..` in `search::decide_loaded` linked to `transition::needs`, and a `problems`
binding in `RenderError`'s `Display` linked to every `problems` function, which kept 200 functions,
the transition among them, in Rust (*boundary-at-the-edge*).

## The bridge (WG-7259, `src/bridge.rs`)

`python3 noema/core/swap.py <crate> [--check]` drives three modes of the same binary, so the bridge pairs
each Rust type with the Noema type this generator gave it:

- `--bridge-plan FILE --nl-dir noema/core/<crate>`: which public functions and methods are
  swapped for their Noema emission, and why each other one stays Rust (classes `reaches-hole` (a hole or
  a scan refusal), `type`, `generic`, `borrowed-result`, `foreign-trait`, `planted`, `held`,
  `called-by-rust`; rule *boundary-at-the-edge*: a function that stays Rust never calls a swapped one,
  and its reason names the chain of callers that keeps it; Rust the translation refused, a function
  holding a connection or a `dyn` store, is Rust that stays, and the calls of its body are read too). A
  hold in `held.json` that the rule already keeps in Rust is refused as stale. A method of an impl of a trait the crate
  declares (an extension trait, default methods included) is swapped like a free function; a method of
  a trait declared elsewhere (`Ord`, `Display`, the rule language's `Env`) stays Rust (`foreign-trait`):
  Rust the call graph does not read calls it (std's collections and formatting, another crate's
  evaluator), so the crossings would be invisible to *boundary-at-the-edge*.
- `--emit-prefix P` (both modes): the crate's emitted-crate prefix (`nmk` kernel, `nmj` projections,
  `nmp` protocol, `nma` storage-api, `nms` substrate, `nmv` verification; `swap.py`'s `CRATES`). Each
  `--with-crate` dependency's translation is read with the crate's: its types convert at the crate's
  bridge (named by the dependency's crate path, `strata_kernel::world::World`), and its holes reached
  keep a function in Rust. A dependency's definitions are emitted again in the crate's own emission
  (two emissions cannot share crates: a known Noema limitation).
- `--bridge-generate PLAN --emitted DIR --bridge-rs FILE --rewrite-into DIR`: the conversions `ToNm`/`OfNm`
  for every type instance of the emission's `interface.txt` (records by `.nl` field name, sums by
  constructor position; a greatest fixed point of the declared types that convert, per direction) and the
  swapped functions' new bodies.
- Borrowed results and generic parameters (`src/crossing.rs`; `docs/design/noema-swap-in.md`,
  "Borrowed results and generic parameters"): a borrowed result is read back owned and each
  borrowed part resolved, by value, against the places (`NmPlaces`) of the arguments its lifetime
  names, or, for `'static`, the text constants and literals its body names; `impl Into<String>`,
  `AsRef<str>`, `ToString`, iterator parameters (collected), `T: Serialize` (its JSON tree) and type
  parameters the Noema definition holds abstract (a companion instance at `unit`,
  `<prefix>.nm_inst.<export>`, which `swap.py` commits) cross without dispatching on the type. The
  plan writes each export's `cross`; what cannot cross keeps a precise reason (`borrowed: a slice
  result`, `borrowed: a struct holding borrows`, a trait-bounded type parameter).
- `--remove-items FILE LINE..`: removes the items the compiler reports unused after a swap.

The module `nm_bridge` it writes into the crate is skipped when the crate is read.
