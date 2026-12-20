# Wave 11: the holes the closure and dictionary rules opened (WG-7260)

Manager's report. Five fillers, one worktree and branch each (`wave11/<group>`), on base `639eb71`,
which threads closure `&mut` arguments and reads `&mut dyn FnMut` parameters as `FnMut` state (ten
substrate definitions translate that were refused before). Three Sonnet fillers (`b0`, `b2`, `b3`) and
two Haiku fillers (`b1`, `b4`). This is the first wave whose fillers ran `agree.py --def` on their own
holes. Merged with `merge_fills.py --base 639eb71`.

## Results

| Group | Scope | Filled |
|---|---|---|
| b0 | substrate `parse_list`, `parse_map`, `read_*`, `ProductBundle.from_json`, `permission_from_json` | 7/7 |
| b1 | substrate `Bundle.from_json`, `install`, `install_into`, `InstallError.display.fmt`, `subscribe.tidy`; protocol `parse_client` | 6/6, `InstallError.display.fmt` in part (below) |
| b2 | substrate `run_planned`, `install_product`, `upgrade_product`, `remove_product` | 4/4 |
| b3 | substrate `staged.run`, `check_remaining`, `run_planned_staged` | 3/3 |
| b4 | kernel `declared_types.decodes`, `templates.remove_from`, `transition.remove_from`; storage_api `sealed.decode_plain` | 4/4 |

Holes after the merge: kernel 1, substrate 2, protocol 7, storage_api 4, projections 1. Every crate
passes `check.py`.

What is left, and why:

- **Effects, kept in Rust at the boundary by the plan:** protocol's logger (`Logger.*`, `emit_line`,
  `use_stdout`, `now_ms`), projections' `now_ms`, storage_api's `trait_methods` (`include_str!`),
  `read_differential.random` (strata-verification) and `RandomNonces.nonce_source.draw` (OS randomness).
- **The Debug text of a generic error:** `bundle.InstallError.display.fmt` and
  `product.ProductInstallError.display.fmt`, `Step` arm: Rust prints `{error:?}` of a generic `E`. The
  bound-as-dictionary rule makes `Display` a dictionary but not `Debug`; adding `Debug` (a `show`
  dictionary from the type's Debug printer) closes both.
- **`Counts.of`:** it runs `stats::apply`, which takes `&mut dyn StatRows`, the storage boundary that is
  an open decision.
- **`json.of_std`, float arm:** waits on D2.

## Agreement with Rust

- **Pass:** `ProductBundle.from_json` 16/16, `Bundle.from_json` 7/7, `install_into` 7/7 (through
  `install`), `read_settings`, `read_declarations`, `read_definitions` 16/16 each, `permission_from_json`
  7/7, and `Bundle.schema_changes` 7/7 (its hole dependency is filled now). `parse_list` and `parse_map`
  are generic and are exercised through `ProductBundle.from_json` and the `read_*` functions.
- **No agreement result:** `run_planned`, `install_product`, `upgrade_product`, `remove_product`,
  `staged.*`, `tidy`, `decodes`, `decode_plain` and the two `remove_from` are generic, and no recorded
  call reaches them (the recorder does not instrument generic functions, and their callers are not
  recorded either). `parse_client` is reached by no test. These are checked by type and by review
  against the Rust; `tidy` (sort and dedup as a set) and the four b4 fills were read line by line.
- **The two `remove_from` helpers are not called yet:** `templates.apply` and `transition`'s schema
  changes were filled before the helpers could be translated and inline the same logic. Behaviour is the
  same; a later pass may route them through the helper.

## Gate defect found and fixed

`agree.py` compared every result with `eq(T)`, but the generator derives equality only for types that
derive `PartialEq` in Rust (rule `std-trait-as-functions`), so a result such as `ProductBundle`,
`Bundle` or `InstallError` made every case stick on "unknown definition". Two fillers reported it, one
as a defect of its own fill. The case module now derives the equality of each compared type that lacks
one, and of its field types (`missing_eq`, test `MissingEquality`). Structural equality is what the
comparison means: Rust records a value, not an identity.

## Process

- b2, b3 and b4 finished in under 4 minutes each; b0 took 10, b1 14 (its `install` fill is one
  47 KB equation built by a script).
- Every filler ran `agree.py` on its holes, as the brief allowed. It found no disagreement this wave,
  but it surfaced the gate defect above within minutes instead of at the manager's merge.
- Two fillers noted that FILLING.md did not say how generic definitions and their type parameters are
  written, or that `agree.py` skips them; both are in FILLING.md now ("wave 11").
