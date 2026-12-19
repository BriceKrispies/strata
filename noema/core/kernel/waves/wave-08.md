# Kernel wave 8 (WG-7259)

Manager's report. Five fillers, one worktree and branch each (`wave8/<group>`), on the 18 holes
fillable at `91bd710`. Four were Haiku. `summary.maintain` went to a Sonnet filler, because a Haiku
filler failed at it in wave 7. Merged with `merge_fills.py --base 91bd710`.

## Results

- 17 of 18 filled. Every filler passed `check.py` on its first or second run.

  | Group | Filled | Holes |
  |---|---|---|
  | rlu | 8/8 | the rule language's `graphemes`, `is_emoji`, `is_emoji_grapheme` and four emoji properties, and the `Lower` arm of `eval` |
  | normu | 3/3 | `normalise.emoji_form`, `text_default_emoji`, `search.tokens_of` |
  | blocks | 2/2 | `blocks.analyse`, `render` |
  | misc | 3/4 | `summary.non_local`, `fields_read`, `read.audience_needs` |
  | maintain | 1/1 | `summary.maintain`, 140 lines of Rust |

- **What made this wave possible:**
  - The Unicode and JSON primitives in Noema PR #22, with noema-lang rebuilt from it.
  - The generated `json.from_str`.
  - `aggregates.walk`, translated by rule `fnmut-as-state`.
- **Stacked gate** (`90ac487`): `check.py kernel` passes with **3 holes left** (19 before, 1,119 at the start).
  `check_debug` passes 8/8, `check_json` 14/14 and `check_decodes` 27/27.
- **Agreement:**
  - **The whole transition path now agrees with Rust.** `transition`, `transition_pinned`, `decide_intent`,
    `transition_unheld`, `World.step` and `summary.maintain` pass 16 of 16 recorded calls each. Before
    `maintain` was filled, all of them stopped at it.
  - `blocks.analyse` (15 calls) and `templates.template_problems` (14) agree.
  - The emoji and grapheme functions (16 each), `emoji_form` (13), `text_default_emoji` (14),
    `normalised` and `normalise_fields` (16), `tokens_of` (2), `fields_read` and `audience_needs` (1)
    agree.
  - No value disagreed with Rust.
  - Unchecked: `blocks.render` and the rule language's `eval` (their arguments have no Debug), and
    `summary.non_local` (no test reaches it).

## The three holes left

Each is blocked by a design decision or a missing generator capability, not by the filling:

| Hole | Blocked by |
|---|---|
| `json.of_std`, its float arm | serde_json prints a float with ryu, and the float text is decision **D2** (open). Only a JSON body that holds a float reaches it. |
| `declared_types.decodes` | It is generic over `T` (`from_value::<T>`). `TYPES` calls the per-type decoders `json.decodes.*` instead, so nothing reaches it. |
| `query_plan.field_stats_of` | It decodes each key with `serde_json::from_str::<Value>`, serde's *derived* `Deserialize` of the kernel's `Value`. |

The last one needs a new generator rule, **deserialize-as-generated**: the inverse of the `json.<T>`
encoders, accepting exactly what serde's derive accepts. That is more than what `Serialize` writes:
sequence-form structs, unknown fields, and integers of either sign within range. The other crates
(protocol, corpus, storage-api) deserialize a great deal, so this rule is shared WG-7260 work. Its
check is `check_decodes.py`, extended from strings to whole JSON values.

## Findings

- **Withdrawn:** a filler reported that `normalise.normalised` could never select its `Emoji` arm. It can:
  `case` alternatives match constructors by position, so two `[] =>` arms are `Nfc` and `Emoji`.
  `normalised` agrees on 16 of 16 calls.
- **Harder holes go to a stronger filler.** One 140-line function with nested early returns defeated a
  Haiku filler three times, and one Sonnet run with a plan (one generated piece per Rust block) filled it
  first time. Brief a long function with that plan, and send it to a stronger filler.
