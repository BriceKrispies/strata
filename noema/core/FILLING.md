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

## Facts fillers looked up (waves 1 and 2)

- `con(strata.types.Value, [], 'Null', [])`: `con` takes the bare type name; type arguments use
  `adt(..)`, `option(..)` and the other type forms.
- Options: `case(O, [[] => <None>, [X] => <Some X>])`, with `None` first.
- `arrFold(T, S)` calls its function with the accumulator first, then the element. `arrMap(T, S)` maps
  `T` to `S`. Closures (`fn`) may use the enclosing equation's variables.
- `strSlice(S, Start, Length)` takes a start and a length, not an end. `std.str.starts_with(S, Prefix)`.
- Struct patterns are positional, with every field: count the fields on the spec's `type` line
  (TenantSchema has 25). A wrong count is a type error at that definition.
- Rust `Debug` output (`{:?}`) has no Noema counterpart yet: leave such a hole and say so.
- `check.py` names the definition with a type error, and gives a parse error's position as
  `noema/core/<crate>/<file>.nl:LINE:COL`.
