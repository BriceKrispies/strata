# Wave 10: storage_api, projections and the serde holes (WG-7260)

Manager's report. Ten fillers, one worktree and branch each (`wave10/<group>`), on base `7edc9bc`:
nine Haiku fillers on storage_api (`a0`..`a7`) and projections (`a8`), and one Sonnet filler on the
holes blocked by serde (`a9`). Merged with `merge_fills.py --base 7edc9bc` as `7bcaa94`.

## Results

| Group | Scope | Filled |
|---|---|---|
| a0 | storage_api jobs | 43 equations; all of `jobs.nl` |
| a1 | storage_api lib | 25/25 |
| a2 | storage_api ledger_audit, archive | 8/8 definitions (41 equations) |
| a3 | storage_api sealed, schedules, audit_chain | 28/29; `sealed.decode_plain` is generic over `T` |
| a4 | storage_api resident, memory, segment_jobs | 21/21 |
| a5 | storage_api writer, scope, bulk, admission | 27/27 |
| a6 | storage_api stats and the rest | 25/27; `RandomNonces` draws OS randomness, `stats::apply` has no translation |
| a7 | storage_api conformance | 24/26; `trait_methods` reads `lib.rs` with `include_str!`, `read_differential.random` calls strata-verification |
| a8 | projections | 28/29; `bulk.now_ms` reads the wall clock |
| a9 | serde holes | 5/12; the rest needed generator capabilities (below) |

Holes after the merge: storage_api 179 → 5, projections 29 → 1, substrate 12 → 9. Every crate passes
`check.py`.

**a9's `parse_client` was not merged.** It decoded the internally tagged `ClientMessage` by hand, and
nothing could check that against serde. The generator writes that decoder now (below).

## Agreement with Rust

Run on every storage_api and projections module with the corpora recorded for this wave
(`agree.py --module M --max-cases 16`).

- **storage_api:** 96 pass. **projections:** 17 pass.
- **Three disagreed**, and each was a real defect:
  - `audit_chain.verify_audit_chain` reported the expected sequence number where Rust reports the
    line that broke the chain. Bounced to a3; fixed (`baff009`), 8/8 calls agree.
  - `admission.held_record` sliced its detail to 256 bytes even when it was shorter. Bounced to a5;
    fixed, 1/1 agrees.
  - `typed.Shape.hash` hashed different text from Rust. This was a missing generator capability,
    not a filler error (below). Fixed in the generator; 16/16 agree.
- **Unchecked:** 61 definitions no test reaches; 22 whose arguments have a type without `Debug`; one
  generic; and the three that stop at a hole by design (`now_ms`, `trait_methods`, `random`).

## Generator work this wave forced

- **Decoders for internally tagged and untagged enums** (`bd80a09`). serde's behaviour was measured
  first: the tag may be an object key or an array's first element, a too-long array reports
  `n elements in sequence`, an untagged enum tries each variant and keeps none of their errors.
  Gained: `ClientMessage`, `ServerMessage`, `MembersRequest`, `Mutation` (protocol);
  `PermissionSpec`, `RoleSpec`, `Bundle`, `RowAffordance`, `Notice` (substrate); `FeedBody`,
  `FeedRow` (projections).
- **Integer map keys** (`bd80a09`). A map key whose type is a newtype over an integer
  (`BTreeMap<RecordId, _>`) was decoded as a string; serde reads a number in quotes. Caught by
  `check_de` on substrate's `RefTargets`.
- **`check_de.py` covers every crate**, with expected results per crate printed from Rust. A type
  private to its Rust module cannot be named by the printer and is reported `UNCHECKED`
  (`projections.report.Acc`).
- **Direct JSON text** (rule `serialize-text-as-generated`, `json.str.*`). `Shape.hash` showed that
  `strata.kernel.json.text` of an encoded value is the text of `to_value`, keys sorted, while
  `serde_json::to_string(&x)` writes a struct's fields in declaration order and a map's entries in
  its key order. The pure crates call `to_string` or `to_vec` on typed values in 25 places, for
  hashes, lengths and stored text. Every type with an encoder now has a writer that gives
  `to_string`'s text, checked against serde in `check_de.py` on every crate. Six fills that used the
  sorted text were switched to the writers: `limits.encoded_len` and `Shape.hash` now agree with Rust,
  and `rules.validate_record`, `InstalledRecord.to_json`, `encode_cursor` and
  `Viewer.may_read_field` cannot be replayed (no test reaches them, or no `Debug`). Fills that build
  a `json!` value keep the sorted text, which is right for them.

## Holes left and what blocks them

| Crate | Left | Blocked by |
|---|---|---|
| substrate | 9 | `parse_list`/`parse_map` (generic with an ordering bound); `deserialize_with` fields (SettingDef, AutomationDef, TenantOperationDef, PolicyDef, QueryDef, WorkflowDef, Permission); `install` takes an `FnMut` |
| protocol | 8 | `parse_client`, now unblocked by the generated `ClientMessage` decoder; the rest are in the protocol logger (shell) |
| storage_api | 5 | `decode_plain` (generic decoder argument), `RandomNonces` (OS randomness), `stats::apply` (no translation), `trait_methods` (`include_str!`), `read_differential.random` (strata-verification) |
| projections | 1 | `now_ms` (wall clock) |

## Process notes

- Fillers ran only `check.py`, as briefed. Two of the three disagreements would have been caught by
  the filler had it run `agree.py`; the bounced fillers did run it and fixed their fills in one turn.
  This is more evidence for the open decision to let fillers run the agreement check.
- Bounced fillers ran `agree.py` in their worktrees only by copying in the corpus, which is not
  committed on their base. The next wave's base should include the corpora.
- Briefs said to add no commit trailers; three fillers pointed out that this conflicts with the
  session's attribution lines. Filler commits are squashed by `merge_fills.py`, and the merge commits
  carry the trailers.
