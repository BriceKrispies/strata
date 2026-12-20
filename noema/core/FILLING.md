# Filling holes in the Noema-language core

A hole is a `def` of `noema/core/<crate>/<module>.nl` whose body is `hole(Ty, "<rust file>:<line>")`.
Filling it means replacing that body with the Noema translation of the Rust function its `doc` note
names (`rust <file>:<first>-<last> <path> [rules: ..]`). The signature line (`def .. :: ..`) never
changes. The language: `../noema/docs/noema-lang.md` (the card) and
`../noema/docs/noema-lang-reference.md` (every primitive and standard-library function, with types).

## Done means

1. `python3 noema/core/check.py <crate>` prints `PASS` (the Noema kernel type-checks every file).
2. `python3 noema/core/agree.py <crate> --def <id>` prints `PASS` for each filled hole: the fill
   agrees with the Rust function on every recorded call. (Who runs this step is set per wave.)

## After the swap: the `.nl` is the source

A crate swapped by `noema/core/swap.py` (the kernel: it holds `src/nm_bridge.rs`) no longer holds
the Rust of its swapped functions: their bodies call the Noema emission, and what only they used is
deleted. From then on:

- **To change a swapped function** (`noema/generated/rust/<crate>/swap-plan.json`, `exports`), edit
  its definition in `noema/core/<crate>/*.nl`, run `check.py <crate>`, then
  `python3 noema/core/swap.py <crate>` (re-emits, regenerates the bridge, rewrites nothing else) and
  the crate's tests. Editing its Rust body is pointless: the next swap writes it back.
- **A function that stays Rust** (`kept`) is changed in Rust, and its `.nl` definition by hand to
  match (the agreement check can no longer record a swapped function's calls).
- **The skeleton generator refuses to read a swapped crate** (by name), since a skeleton from it
  would be wrong (`ledger::Reach`'s printer vanished with the deleted type). To regenerate the
  whole-generated modules (`json.nl`, `debug.nl`, `model.nl`) after a generator change, read the
  crate before the swap: `--pre-swap-rev $(grep -v '^#' noema/core/<crate>/pre-swap-rev)` (see
  `noema/skeleton/README.md`, *After the swap*), then merge with `reskeleton.py`.
- **A swapped function cannot go back to Rust from the swapped crate** (`held.json` included): the
  bridge plan refuses, by name, to keep a function whose body already calls the emission. Restore
  its Rust from the pre-swap source first.
- **Mind the emitted cost.** A string append copies both sides, and a fold state read through a
  tuple's fields is copied when the tuple is live: build long text in one `array(u8)` accumulator
  (as `json.text_to` does) and look tables up by halves, not by building them per call.

## Conventions (the skeleton's translation rules; noema/skeleton/README.md)

- Every function is curried: `def $f :: arrow(A, [], arrow(B, [], R)).` and `$f(X, Y) := ..`; a call is
  `app(app(ref($f), X), Y)`. A constant or a function of no arguments takes `unit`: `$c(Unit) := ..`,
  called `app(ref($c), lit(unit))`.
- `$name` is `<module prefix>.name`; another module's def is named in full
  (`ref(strata.kernel.state.Record.field)`), a spec type as `adt(strata.types.X, [])`.
- `mut-threading`: a `&mut T` parameter arrives as a `T`, and the def returns the Rust result
  followed by the final value of each such parameter, as one `tuple(..)` (only the value when the
  Rust result is `()` and one parameter is threaded). Build it with
  `con(std.Tuple2, [R, T], 'Mk', [Result, NewT])`.
- `usize`/`isize` are `int`. `Vec`, slices are `array`; `BTreeMap` is `map` (`std.map.*`, which take
  `cmp(K)` first); `BTreeSet` is `set`; `Option` is `option` (`None`/`Some`, type `std.Option`).
- Structs are one constructor named after the type with the fields in Rust order: read a field by
  matching the whole constructor in the head, `$f(Point(X, Y)) := ..`, or with
  `case(P, [[X, Y] => ..])`. An enum is matched with one equation per constructor, or a `case` with
  one alternative per constructor in declaration order. A `case` alternative names no constructor,
  so take the order from the spec's `type` line (`noema/spec/01-types.nl`), not from the Rust match:
  wave 1's one wrong fill swapped `Str` and `Int` this way. Prefer one equation per constructor,
  which names each one. A `_` alternative cannot be mixed with constructor patterns
  (`pattern_shape`), so every constructor is listed.
- A hole whose Rust body is a `match` on a parameter is already split into one equation per
  constructor (rule `match-as-equations`): fill each right-hand side from the Rust arm its reason
  names, and keep the equation heads as they are.
- 128-bit literals take two 64-bit words, low word first: `lit(i128(Lo, Hi))`. For a small value,
  `prim(iOfInt(i128), [lit(int(N))])` also works.
- Equality and order of any closed type: `app(app(eq(T), A), B)`, `app(app(cmp(T), A), B)`.
- Rust integer arithmetic that can overflow (`+` on `u64`) is not `int` arithmetic: use the fixed-width
  primitives of the reference for `u64`/`i64` values, and keep `int` for `usize`.
- A Rust `panic!`/`unreachable!`/`expect` path is `fail(Ty, "message")`.
- Do not invent a function: when the Rust calls a helper that is still a hole, call its def anyway
  (`app(ref(..), ..)`); the agreement check reports the hole by name if a recorded call reaches it.

## Facts fillers looked up (waves 1 to 3)

- `con(strata.types.Value, [], 'Null', [])`: `con` takes the bare type name; type arguments use
  `adt(..)`, `option(..)` and the other type forms.
- Options: `case(O, [[] => <None>, [X] => <Some X>])`, with `None` first.
- `arrFold(T, S)` calls its function with the accumulator first, then the element. `arrMap(T, S)` maps
  `T` to `S`. Closures (`fn`) may use the enclosing equation's variables.
- `strSlice(S, Start, Length)` takes a start and a length, not an end. `std.str.starts_with(S, Prefix)`.
- Struct patterns are positional, with every field: count the fields on the spec's `type` line
  (TenantSchema has 25). A wrong count is a type error at that definition.
- Rust `Debug` output (`{:?}`) has no Noema counterpart yet: leave such a hole and say so.
- `check.py` usually names the definition with a type error (not always: a bare `typeErrors` means
  read your own changes), and gives a parse error's position as `noema/core/<crate>/<file>.nl:LINE:COL`.
  It reports only the first parse error, so build long expressions from named pieces, or generate
  them with a script in your worktree's `.scratch/` and check bracket balance before you run it.
- `arrFold(T, S)`: `S` is the accumulator type, e.g. `arrFold(elem, array(elem))` for an array result.
- Rust `find`/`find_map`: an `arrFold` with an `option(..)` accumulator that keeps the first match.
- Tuples: build `con(std.Tuple2, [A, B], 'Mk', [X, Y])`; take apart with `case(P, [[X, Y] => ..])`.
- Newtype ids (`PrincipalId(v)`, `WorkflowId(v)`) match in a head or a case as `PrincipalId(S)`;
  their `Display` is the inner string.
- A method is a definition named `Type.method` with `self` first: `app(ref(strata.kernel.summary.Acc.is_zero), A)`.
- `strSlice` counts bytes; `std.str.prefix_chars` counts chars (Rust `chars().take(n)`).
- Saturating `i64` arithmetic: compute in `int` and clamp to the `i64` range. `std.int.div_euclid`
  and `std.int.rem_euclid` work on `int`.
- Sorted, deduplicated output (Rust `BTreeSet` collect): `std.set.of_array` then `std.set.elements`.
- A large `case` (SchemaChange has 62 constructors, Expr 27) must list every constructor in the
  spec's order: generate it from the spec's `type` line.
- A Rust index that panics when out of range becomes `fail(T, "index out of bounds")` behind a guard.
- A callee that is still a hole is fine to call: fill your own holes and leave the rest.

## Loops (rule `loop-as-recursion`)

Noema has no loop statement. A `fn` names itself (`fn(Self, X, Dom, [Eff], Cod, Body)`), so a loop
is a self-recursive function whose argument is the state the loop carries. The note of a definition
with loops lists each one: `[loops: L73 loop carries year: i64; exits return | L82 for (nested 1)
carries first: i64; exits exhausted, return]`.

- **The state** is the `carries` list. One variable: the `fn`'s argument. Several: curry them
  (`fn(F, A, TA, [], arrow(TB, [], R), fn(G, B, TB, [], R, Body))`, applied `app(app(F, A0), B0)`) or
  pass a tuple. A `?` type is one the generator could not read: take it from the Rust.
- **An iteration** is the body. `continue` and the end of the body call `Self` with the new state;
  `break v`, `return v` and a false `while` condition give the result without calling `Self`.
- **A `for` loop** with no `break` or `return` is an `arrFold` over the collection, carrying the state
  as the accumulator. With an early exit, recurse over an index (or `0..n`) instead.
- **A `return` inside a nested loop** leaves the whole function: let the inner loop's result be the
  outer loop's result in that branch.
- **Parenthesise a `fn` body that has a let** (`X is V, Body`): `fn(Self, X, T, [], R, (Y is .., ..))`.
  Without the parentheses, the let's commas read as more arguments of `fn`.

Worked example, `summary_check.month_start` (Rust `summary_check.rs:71`): the outer `loop` carries
`year` and walks it up or down; the inner `for m in 0..12` carries `first` and returns from the whole
function. It is filled in `noema/core/kernel/summary_check.nl` and passes the agreement check.

## Facts fillers looked up (wave 4)

- Newtype patterns (`Pid(S)`) are accepted in an equation's head but not in a `case` alternative:
  there, match the single field positionally, `case(Id, [[S] => ..])`.
- `std.Result` order is `Ok` then `Err`. In an `arrFold` keeping the first `Some`, the `Some` arm
  returns the accumulator itself, not its payload.
- `std.set.diff(cmp, A, B)` is `A` minus `B`. `arrSlice(T)` takes a start and a length.
- No `join` exists for string arrays: fold with an `option(str)` accumulator (`None`, then
  `Some(A ++ sep ++ S)`), so an empty first piece still gets its separator.
- `std.unicode.encode(array(int))` gives UTF-8 text from code points; `std.char.code(char)` gives a
  code point.

## Model-core constructors (rule `constraint-as-validator`)

`FieldId::new(x)`, `PrincipalId::new(x)`, `ObjectTypeId::new(x)`, `SettingId::new(x)`, `LedgerUnit::new(x)` and
every other constrained identifier are generated in `noema/core/kernel/model.nl`:
`app(ref(strata.kernel.model.FieldId.new), X)` gives `Result(FieldId, TypeConstraintViolation)` exactly as
the Rust does. Call it; never skip the check or build the id with `con` when the Rust calls `::new`.

- `.ok()`: `case(R, [[V] => Some(V), [_] => None])`. `.is_err()`, `.expect(..)` (a `fail` on `Err`) likewise.
- `.map_err(|e| e.to_string())`: `app(ref(strata.kernel.model.TypeConstraintViolation.to_string), E)`.
- `.as_str()`, `String::from(id)`, `Display`: the inner string, `case(Id, [[S] => S])`.

## Debug text (rule `debug-as-generated`)

`{:?}` is no longer a reason to leave a hole. `noema/core/kernel/debug.nl` holds Rust's derived `Debug`
text for every type that has one, generated and checked against Rust (`noema/core/check_debug.py`):

- A type of the specification: `app(ref(strata.kernel.debug.types.ErrorKind), K)`. A kernel type:
  `strata.kernel.debug.<module>.<Name>` (`debug.ledger.Limits`).
- A generic type takes its parameters' printers first:
  `app(app(app(ref(strata.kernel.debug.types.Result, [u64, str]), ref(strata.kernel.debug.u64)), ref(strata.kernel.debug.str)), R)`.
- Structural values: `debug.str`, `debug.char`, `debug.bool`, `debug.int`, `debug.u8`..`debug.i128`,
  `app(ref(strata.kernel.debug.option, [T]), PrintT)`, likewise `array`, `set`, `map` (key then value
  printer) and `tuple2`..`tuple4` (one printer per element).
- `{x:?}` of a `String` is `app(ref(strata.kernel.debug.str), X)`: it adds the quotes and escapes.
- A type listed in `refusals.json` with class `no-debug` has no printer (no `Debug` in Rust, a float
  field, `bytes`): leave that hole and name it.

## JSON and hashing (rules `serialize-as-generated`, `serialize-as-json`)

serde JSON and SHA-256 are no longer reasons to leave a hole. `noema/core/kernel/json.nl` holds serde's
JSON tree (the specification's `Json`) for every type that derives `Serialize`, checked against Rust by
`noema/core/check_json.py`; `canon` is filled over it, and SHA-256 is `std.crypto.sha256_hex`.

- `canon::hash_of(&x)` / `canonical_json(&x)`: pass the tree,
  `app(ref(strata.kernel.canon.hash_of), app(ref(strata.kernel.json.types.Value), X))`. A kernel type:
  `strata.kernel.json.<module>.<Name>`. Tuples: `json.tuple2`..`tuple5` with one encoder per element,
  like `debug.tuple*` (`hash_of(&("strata-ledger-genesis", account))` is a `tuple2` of `json.str` and the
  account's encoder).
- `json!({...})` builds a `Json` directly: `con(strata.types.Json, [], 'JObject', [M])` from
  `std.map.insert` with `cmp(str)`; numbers are `JNum` with their decimal text.
- `serde_json::to_string(&x)` is `app(ref(strata.kernel.json.text), <tree>)`; its length (`.len()`) is
  `prim(strByteLen, [..])`.
- Json constructors, in order: `JNull | JBool(bool) | JNum(str) | JStr(str) | JList(array(Json)) |
  JObject(map(str, Json))`.
- **Parsing JSON text:** `serde_json::from_str::<Value>(s)` is `app(ref(strata.kernel.json.from_str), S)`.
  - It returns `Result(Json, str)`, Ok first. The `Err` holds serde_json's error Display text, so
    `format!("...{e}")` uses it as it is.
  - `check_json.py` compares it with serde_json.
  - A float in the input is read as serde_json reads it and written back as it writes it
    (`std.json.f64_text`, decision D2): `JNum` holds that text.

## The rule language (rules `extern-module`, `dyn-trait-as-record`, `formatter-as-str`)

`model_core.tenant_rule_language.nl` is model-core's rule language (parser, printer, checker, evaluator),
read with the kernel. The rule language is no longer a reason to leave a kernel hole:

- `language::eval(expr, &Scopes::new(env))` is
  `app(app(ref(strata.kernel.model_core.tenant_rule_language.eval), E), app(ref(strata.kernel.expr.Scopes.as_env), app(ref(strata.kernel.expr.Scopes.new), Env)))`.
  `language::holds` and `language::check` (with `TypeEnv.as_type_env`) likewise.
- A trait object is a record of functions: call a method by taking its field,
  `case(R, [[Record_, Follow, Ancestor, Param, Now, Principal, HasRole] => app(Param, Name)])`; a method of
  no argument takes `lit(unit)`: `app(Now, lit(unit))`.
- `Expr`'s `Display` (`{expr}`, `.to_string()`) is
  `strata.kernel.model_core.tenant_rule_language.Expr.display.fmt`, not the specification's `lang_print`.
- A `&mut fmt::Formatter` parameter is the text so far, threaded like `&mut String`: `write!(f, ..)`
  appends to it.

## Facts fillers looked up (wave 5)

- `arrEmpty` and `arrLen` take the element type as their type argument.
- A nullary constructor's pattern lists no fields: `[]`, not `_`.
- To fold over a map's values, take `std.map.values` first; `arrFold` does not take a map.
- `std.str.find` returns -1 when the needle is absent.
- Call the existing `as_str` definitions (`AggregateKind.as_str`, `EntityKind.as_str`) rather than
  inlining their text.
- `Display` of an `Expr` is `model_core.tenant_rule_language.Expr.display.fmt`, not `strata.fn.lang_print`.

## Decoding a JSON string (`json.decodes.*`)

- `serde_json::from_value::<T>(Value::String(text)).is_ok()` is `app(ref(strata.kernel.json.decodes.types.T), Text)`
  (generated; checked against Rust by `check_decodes.py`). `declared_types.decodes::<T>` in the
  `declared!` table is that function for each `T`.
- `serde_json::from_value(Value::String(hyphenated))` for a Uuid id built from hex digits the code
  itself formats always succeeds: construct it directly, `con(strata.types.SegmentId, [], 'SegmentId',
  [con(strata.types.Uuid, [], 'Uuid', [Text])])`.

## Facts fillers looked up (wave 6)

- `std.array.sort(Cmp, Arr)`: the comparator comes first. Ordering constructors are Lt, Eq, Gt.
- u32 `Display`: `prim(strOfInt, [prim(iToInt(u32), [X])])`; comparison `prim(iCmp(gt, u32), [A, B])`.
- `Principal` has no derived eq: test it with a case over its constructors.
- `Value` derives eq and cmp in the specification, so `cmp(adt(strata.types.Value, []))` is Rust's Ord.
- A case over `Value` lists all seven constructors in order (Null, Bool, Int, Str, Time, Ref, List).
- A JSON encoder takes the element type as its type argument: `ref(strata.kernel.json.option, [T])`
  applied to the encoder of `T`.

## Facts fillers looked up (wave 7)

- **Variables start with an uppercase letter.** Never write a variable's name as text: `lit(str("Step"))` is
  the string "Step", not the variable `Step`. `check.py` refuses a definition that does both.
- **Matching an enum:** `case` over an enum lists one alternative per constructor, in the specification's
  order, with no default arm. Write `_` for each field of a constructor you ignore.
- **Errors in a loop's result:** in a loop whose result is `Result(T, E)`, an `Err` arm is built with the
  payload type `T` (`con(strata.types.Result, [T, E], 'Err', [..])`), not with `Result(T, E)`. Getting it
  wrong is reported as a "case alternative" mismatch.
- **Kernel-only types:** types that are not in the specification (`Validation`, `Failure`, `Draft`,
  `Recomputed`) have field counts you must read from the kernel's `.nl`. They cannot be looked up by
  specification arity.
- **Map and set functions:**
  - `std.map.size` takes `[K, V]` and then the map.
  - `std.set.elements` returns a sorted array.
  - `ref(std.map.empty, [K, V])` and `ref(std.set.empty, [A])` are values; do not apply them.
  - `std.set.has` and `std.set.insert` take `cmp(A)` first.
- **Identifiers:** `model.FieldId.new` returns `Result(FieldId, TypeConstraintViolation)`.
- **Integer conversion:** `prim(iToInt, [X])` turns a `u32` into an `int`.
- **Unicode and JSON** are in noema-lang's standard library (PR #22):
  - `std.char.is_alphabetic`, `is_numeric`, `is_alphanumeric` and the emoji predicates.
  - `std.str.to_lowercase`, `std.str.graphemes` and `grapheme_count`.
  - The `std.json` parser.

## Facts fillers looked up (wave 8)

- **Where some ids live:**
  - `DomainError.new`, `DomainError.with` and `Check.fail` are in module `intent`:
    `strata.kernel.intent.DomainError.new`.
  - `Coverage.covers` is `strata.kernel.state.Coverage.covers`.
  - `insufficient` is `strata.kernel.rules.insufficient`.
- **Folding over a map in key order:** use `std.map.entries` with `[K, V]`; it returns an array of key and
  value tuples, sorted by key.
- **Numbers:**
  - The i128 value -1 is `prim(iUn(neg, i128), [prim(iOfInt(i128), [lit(int(1))])])`.
  - An `int` becomes an `i64` with `prim(iOfInt(i64), [X])`.
- **Characters:**
  - A character as a string: `app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), app(ref(std.char.code), C)]))`.
  - Character equality: `prim(charCmp(eq), [A, B])`.
- **Splitting a string:** there is no split primitive. Fold over the characters with a
  `(parts, current)` accumulator. Rust's `split` keeps empty parts.
- **Arrays:**
  - A middle slice: `prim(arrSlice(T), [A, Start, Length])`.
  - Indexes: `app(app(ref(std.array.range), lit(int(0))), N)`.
- **Layouts:**
  - `TenantSchema`: objects at index 1, policies at 6, scoped_roles at 21.
  - `FieldType.ref_target` returns `option(tuple(ObjectTypeId, OnDelete, bool))`.
- **Long functions:** build the body in a script, one function per Rust block, and check each piece's
  brackets before you splice it in.

## Decoding JSON into a type (rule `deserialize-as-generated`, `json.de.*`)

Every type that derives `Deserialize` has a decoder, generated and checked against serde on every
crate's types (`check_de.py`; internally tagged and untagged enums included): `<json module>.de.<module>.<Name>` of type
`Json -> Result(T, str)`, the error serde's `Display` text exactly (`missing field `x``,
`unknown variant ...`, `invalid type: ...`). The json module is the type's crate's:
`strata.kernel.json.de.types.Permission`, `strata.kernel.json.de.query_plan.IndexPosition`,
`strata.substrate.json.de.bundle.Bundle`. A generic type's decoder takes its parameters' decoders
first. Helpers in `strata.kernel.json.de`: `str`, `bool`, `char`, `unit`, `u8`..`i128`, `int`
(`usize`), `option(A)`, `array(A)`, `set(A)` (cmp, decoder), `map(K, V)` (cmp, key decoder,
value decoder), `tuple2`..`tuple5`, `identity` (Json itself), `types.Uuid`.

- An integer decoder given a float gives serde_json's `invalid type: floating point `X`, expected u64`,
  `X` the f64 as serde_json writes it (`std.f64.to_text`: serde_json prints `Unexpected::Float`
  itself, not through serde's `WithDecimalPoint`). An integer map key is read as serde_json's
  `MapKeyDeserializer` reads it (`key_u64` ..: its number parser, errors with their column, `expected
  key to be a number in quotes`). No decoder holds a refusal any more (`check_de.py` checks both on
  adversarial floats and keys).

- `serde_json::from_value::<T>(v)`: the decoder applied to `v`; `e.to_string()` is the `Err` text.
- `serde_json::from_value::<T>(...).ok()` / `.is_ok()`: case on the decoder's result.
- `serde_json::from_str::<T>(text)`: `strata.kernel.json.from_str` (exact, its syntax errors carry
  serde_json's line and column), then the decoder. When the *decoder* fails, serde_json appends
  ` at line L column C` of where its parser stood, which a decoded tree cannot give: write that
  branch as `refused(<the result type>, "serde-position")` and say so in your report. (Whether the
  text is part of the contract is the owner's open decision.) If the Rust discards the error
  (`.ok()`, `.is_err()`, `Err(_)`), use the decoder's result directly: it is exact.
- `serde_json::from_slice(bytes)`: the bytes' text (`strOfBytes`), then as `from_str`.
- `serde_json::to_value(&x)`: the encoder `strata.<crate>.json.<module>.<Name>(x)`; it does not fail
  for these types, so `to_value(..)?` is `Ok` of it.

## Writing JSON text (rule `serialize-text-as-generated`, `json.str.*`)

A `Json` value's objects are sorted maps, so `strata.kernel.json.text` of an encoded value is the
text of `serde_json::to_value(&x)`: keys in string order. `serde_json::to_string(&x)` on a typed
value writes it directly instead: a struct's fields in declaration order (an internal tag first),
and a map's entries in its key order (an integer key 10 after 9). The two texts differ, and so does
any hash or length of them. Every type with an encoder has a writer that gives `to_string`'s text
exactly, checked against serde on every crate's types (`check_de.py`):
`<json module>.str.<module>.<Name>` of type `T -> str`, e.g. `strata.kernel.json.str.types.Record`,
`strata.projections.json.str.typed.Shape`. A generic type's writer takes its parameters' writers.

- `serde_json::to_string(&x)` / `to_vec(&x)` where `x` has a Rust type that derives Serialize: the
  writer (`to_vec`: `std.str.bytes` of it; its `.len()` is `strByteLen` of the writer's text). It
  does not fail for these types.
- `serde_json::to_string(&v)` where `v` is a `serde_json::Value` (or `json!(..)`): `strata.kernel.json.text`
  of the `Json`. Here the sorted order is right: `serde_json::Map` sorts its keys.
- Never `strata.kernel.json.text` of an encoder's result in place of `to_string` on a typed value:
  wave 10's `Shape.hash` did that and hashed different text.

## Facts fillers looked up (wave 9)

- `con` takes the bare type name for every type, the crate's own included:
  `con(strata.substrate.ui.ManifestEntry, [], 'ManifestEntry', [..])`. A generic type's
  constructor takes its type arguments: `con(strata.types.Result, [unit, str], 'Ok', [lit(unit)])`.
- A tuple value is `con(std.Tuple2, [A, B], 'Mk', [X, Y])` (`Tuple3`..`Tuple8` likewise).
- An ordering is matched with three `[]` alternatives (Lt, Eq, Gt); `con(std.Ordering, [], 'Lt', [])`.
- `std.array.sort` is stable; `std.array.range(a, b)` is half-open; `std.str.find` gives a byte
  index, or -1.
- `std.map.get`, `std.map.has`, `std.map.get_or` and `std.map.remove` take the cmp first, then the
  map, then the key. `std.str.ends_with(S, Suffix)` takes the string first.
- `lit(u8(N))`, `lit(bool(true))`, `lit(char(34))` are literals; `app(F, A, B)` with several
  arguments is accepted.
- substrate's `SectionData` has 10 fields (substrate project.nl), not the kernel's 5.
- `TypeConstraintViolation`'s derived Debug text is
  `TypeConstraintViolation { type_id: "..", constraint: ".." }` (no printer is generated for it:
  model-core's own type); its Display is `a value of type {type_id} breaks its {constraint}
  constraint`.

## Facts fillers looked up (wave 11)

- **Generic definitions.** A definition with type parameters (`def $f(TK, TV) :: ..`) uses them by name in
  type positions and in `ref(std.map.get, [TK, TV])`; a call of a generic definition gives its type
  arguments: `ref($run_planned, [TE, TExecuteSt])`.
- **Dictionaries.** A dictionary parameter stands for a Rust trait bound: `CmpK : K -> K -> ordering` is
  passed wherever `std.map.*` or `std.set.*` wants `cmp(K)`; `DeT : Json -> Result(T, str)` decodes. A
  map key decoder over `str` is `fn(.., K, str, .., app(DeK, JStr(K)))`.
- **Closures with `&mut` arguments and `FnMut` state.** A closure parameter `Fn(&mut A, B) -> R` is
  `A -> B -> tuple(R, A)` (just `A` when `R` is unit). An `impl FnMut` or `&mut dyn FnMut` parameter
  comes with a state argument: call it as `app(Execute, S, Ctx, Intent)` and thread the state it returns.
- **`?` inside a loop:** an `arrFold` whose accumulator is `Result(state, failure)` and whose `Err` arm
  passes the accumulator through.
- **Tuples of four:** `con(std.Tuple4, [A, B, C, D], 'Mk', [..])`, type `tuple(A, B, C, D)`.
- **Agreement (`agree.py --def`):** a generic definition is not recorded per instantiation, so it has no
  agreement result of its own; its recorded callers exercise it. A compared type with no `PartialEq` in
  Rust (so no `derive .. :: [eq]`) is compared structurally: the case module derives its equality.
