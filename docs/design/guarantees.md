# Guarantees: what the proofs can honestly say about site as data and tenant code

Status: design (ST-30), revised after review round 2, a consistency pass (round C), the owner's
second batch of decisions of 2026-11-28 (round C2), review round 3 and a final consistency pass (round C3). Companion to
`site-as-data.md`, `tenant-code.md`, `seeding.md`, `bff-kernel.md` and `isolation-aws.md`, which own
the designs this document reasons about. This document owns one question: for each piece of those
designs, what can be proved, what can only be tested, what can only be reviewed, and how a proof
stays attached to the code that runs.

Everything under "today" cites a file and line read for this document (code at `d4b49524`; later
commits on this branch touch only `docs/design`). The Lean build and the gate were **not re-run** for
this document. Proof status comes only from a passing `scripts/spec-gate.mjs` run: `lake build -v`
(written to `var/test-results/lake-build.txt`, checked for `sorry`), then the audit `lake env lean
Audit.lean` (`lean-audit.txt`), then `auditProblems` and `statementProblems`
(`spec-gate.mjs:499-519`). Those outputs are under the gitignored `/var` (`.gitignore:2`).
`lean/statements.txt` is not proof evidence: it pins what each theorem states (name, dependency
hash, statement; `gate-evidence.mjs:601-604`), written by a path that does not build
(`lean-audit.mjs:46-49`).

## 0. The short answer

- Strata's Lean proofs are about **models**. None of them is a proof about the Rust or the
  JavaScript that runs. `docs/verification.md:6-12` defines **Proven** as "machine-checked in Lean 4
  for the abstract model ... does not mean that the Rust kernel has the property". The compiled-Lean
  kernel is a spike that reverses bytes (`crates/lean-kernel-ffi/lean/StrataFfi.lean:1-15`), and no
  crate but the spike's own depends on it (only `Cargo.toml:37` names it).
- Only the **backend kernel** has a mechanical link between its Lean model and production code
  (besides the boundary codec of L4, section 1, whose crate nothing in production depends on):
  committed scenarios and a random differential. It covers the kernel's **writes** (22 intent kinds,
  `crates/verification/src/lean_diff.rs:32-55`) **and its reads**: records, named queries, search,
  aggregates, settings and ledger balances are a separate `read` line kind (`lean/Main.lean:11`,
  parsers from `:313`, `:792-849`), rendered by `lean_diff.rs:288-369`, inserted into every random case
  by `generate_reads` (`:3992-4006`, run at `correspondence.rs:346-351`), and present 351 times in the
  committed `lean/fixtures/scenarios.txt` (205 query, 43 records, 34 aggregate, 30 search, 20
  setting, 19 ledger). What is **outside** that link is everything after the kernel's read answer:
  the backend's view assembly (`crates/backend/src/ops.rs`), substrate's `project`, the BFF's
  `view_model`, and the browser. Everything in `lean/Strata/UI`, `Browser`, `Client` and `System` is
  connected to code by review only, and several of those models describe designs that are not built.
  The link shows the kernel agrees with the model; it does not show the model is right. The read
  model copies the kernel's paging, including its dependence on records the reader cannot see
  (`lean/Strata/Reads.lean:16-19`, `docs/verification.md:1238`), so **non-interference of reads is
  false of today's kernel** (section 3.4).
- For site as data, the proofs can give real guarantees about **decisions made from data by pure
  functions**: whether a composition is valid, what a viewer is served of it, whether a token set
  meets contrast, which screen an address resolves to, whether an upgrade can leave a screen with
  nothing to draw, which tenant and surface a request is for. Each becomes a guarantee about the
  running system only when the function that decides it is differential-tested against its model,
  as the kernel is. Some of today's cited theorems restate their definitions and give no guarantee
  at all (section 2, "definitional"); they are not quoted as guarantees here.
- For tenant code, the proofs say nothing about what tenant JavaScript does. What the **platform**
  does with whatever that code sends is bounded by the kernel's authorization and isolation **for
  the writes and reads the kernel model covers, for policies of the modelled shape**; sessions,
  storage and sockets are tested, not proved (`crates/verification/src/obligations.rs:81`, `:93`).
  All of it rests on two decisions made before the kernel runs, which tenant a request is for and
  which surface it may reach. Under `bff-kernel.md` 4.2 the backend makes both (host resolution and
  its surface gate), with the gateway kernel as defence in depth (section 3.2); today neither is
  tested against any model, and both rest on an origin boundary enforced by browsers, which is an
  assumption to review, not a theorem (section 4).

## 1. How a proof is connected to code in this repository

The repository uses six kinds of link. Every claim below is labelled with one.

| Link | What it is | Where |
|---|---|---|
| **L0 model only** | A Lean model and its theorems; the code it describes is related by prose and review | most of `lean/Strata/UI`, `Browser`, `Client`, `System` |
| **L1 Lean-to-Rust differential** | The Lean model is executable (`lake exe strata_model`); the Rust kernel and the model run the same scenarios and every outcome line, read answer and final state must match | `crates/verification/tests/correspondence.rs:110` (`the_lean_model_agrees_with_the_kernel`), `:340` (random sequences), `lean/fixtures/scenarios.txt`, `expected.txt`; the DRT run of 51,000 scenarios with 0 disagreements (`docs/formal-verification.md:329-334`), whose cases are `lean_diff::generate_reads` (`verification/src/lean.rs:249`, `:290`), so they include reads; `formal-verification.md:298-303` still names `lean_diff::generate` and is stale |
| **L2 spec-to-generated differential** | Generated machines (Rust in `crates/model/machines`, JS in `web/src/generated/client-*-flow-impl.js`) are stepped through Exegra's traces of the specification's scenarios. Of the generated Rust machines the backend runs only the outbox, through `strata_runtime::System` (`backend/src/outbox.rs:6`, `:38`); the rest tie the specification to code that mostly does not run (quotas, for example, are enforced by hand in `crate::quota` with generated limits, `backend/src/app.rs:171-173`, `:287`) | `crates/spec-compiler/tests/strata_differential.rs:1-8`, `crates/system-differential/src/lib.rs:1-9` |
| **L3 generated-to-hand-written differential** | The hand-written kernel against the functions specc generates from the specification | `crates/kernel/tests/generated_differential.rs:1-6` |
| **L4 byte fixtures** | Lean proves a codec lawful and evaluates fixtures; Rust asserts the same bytes | `lean/Strata/Codec/Fixtures.lean`, `crates/lean-kernel-ffi/src/codec.rs` (`docs/formal-verification.md:344-452`) |
| **L5 mirrored by comment** | The same constants written in Lean and in code, with a comment saying so, and no test comparing them | `lean/Strata/Client/Dom.lean:60-87` and `web/src/components/dom.js:14` |

What the gate enforces on the Lean side, whatever the link:

- A theorem counts for a requirement only with a `Verifies:` line, a built module and no `sorry`
  (`scripts/gate-evidence.mjs:1-11`). Only `propext`, `Classical.choice` and `Quot.sound` are allowed
  (`:545`). The gate's own audit applies that rule only to theorems a requirement names (`auditProblems`
  over the `Verifies:` sites, `spec-gate.mjs:514`). Every other theorem under `lean/Strata` is
  axiom-checked by the cargo test `the_lean_proofs_check_with_only_standard_axioms`
  (`crates/verification/tests/correspondence.rs:140-158`): `parse_audit` reads every `AXIOMS` line
  `Audit.lean` prints (`verification/src/lean.rs:5070-5099`), and the test asserts each theorem is
  `clean` with no `sorryAx`; it fails, not skips, without `lake` (`require_lake`, `correspondence.rs:33-44`).
  Whether the gate's `cargo-test.txt` includes `strata-verification` was not traced. Words that let a proof skip the kernel (`native_decide`, `axiom`, `implemented_by`,
  `extern`, `opaque`, `partial`, macros and notation) are refused anywhere under `lean/Strata`
  (`:551-555`).
- `lean/Audit.lean` is generated (`scripts/lean-audit.mjs:1-4`); Lean itself finds the `Verifies:`
  declarations and prints each statement and a hash of every Strata definition it rests on.
  `lean/statements.txt` pins those (written by `gate-evidence.mjs:601-604`, compared by
  `statementProblems`, `:607`, called at `spec-gate.mjs:515`), so a change to a definition a
  theorem uses shows up as a diff of what the theorem claims. A pin shows what a theorem claims, not
  that it is proved. A theorem with no `Verifies:` line is
  not pinned: of the theorems this document relies on, `held_is_own`, `protocol_refines`,
  `frames_readable`, `stepX_refines`, `writeSettingT_ok_auth`, the `SchemaChange*` theorems and
  `text_is_only_text` are not (`cut -f1 lean/statements.txt` has 123 names and none in
  `Strata.Browser` or `Strata.System`).
- For `SCL-` requirements a theorem must also name a `Witness:` (its hypotheses hold of one concrete
  case) and a `Broken:` variant (`gate-evidence.mjs:561`; `lean/Audit.lean`, `auditWitness`,
  `auditBroken`). These catch unsatisfiable hypotheses. They do **not** catch a theorem that merely
  restates its definitions: a witness of `check_iff` exists trivially, `auditBroken` accepts any
  negation that shares one Strata constant with the theorem (`Audit.lean:58-60`), and the "trivial"
  detector flags only a statement that is literally `True` (`gate-evidence.mjs:481`). `auditBroken`
  also refuses a broken variant proved from the theorem only when the variant's proof term names the
  theorem **directly** (`Audit.lean:55-57`, `getUsedConstants.contains thm`); a variant proved through
  a lemma that uses the theorem passes. Section 5.6 proposes a detector for restatements.

## 2. Inventory: what is proved today, read from the sources

There are about 2,380 theorems under `lean/Strata` (a count of `theorem` declarations), and 123
carry a `Verifies:` line (`lean/statements.txt`). The table covers the modules relevant to site as
data; the kernel core is summarised in its first row. "Kind" is **content** when the statement says
something beyond its definitions, **definitional** when it is its definition restated (proved by
unfolding and `simp`), and **near-definitional** when its substance is one short step from a
definition.

| Module | What it proves | Kind | Pinned | Main assumptions | Link to code |
|---|---|---|---|---|---|
| Kernel core (`Model.lean`, `Proofs.lean`, `References.lean`, `Uniqueness.lean`, slices 0-16; `Impl/*`, `Reads`, `Search`, `Aggregates`) | Invariant preservation; authorization (`unauthorized_cannot_mutate`); write isolation (`step_isolated`, `Proofs.lean:41-47`: an accepted step leaves every other tenant unchanged); the indexed executable kernel refines the spec (`stepX_refines`, `docs/formal-verification.md:498-506`) | content | partly (`stepX_refines` no) | The modules imported by `lean/Strata.lean` (constraints `:13`, ledger `:14-16`, workflows `:57`, reads, queries, search, aggregates `:58-68`, events `:90`). The assumption lists in `obligations.rs:110-117` and `docs/verification.md:209-210` ("no queries or events") are out of date | **L1** for writes (`lean_diff.rs:32-55`) and reads (section 0), in the fixture's world of two tenants plus one created; 327 of the 351 fixture reads address tenant 1 |
| `Settings.lean` | `write_setting` check order and resolution order; write shape and authorization (`writeSettingT_ok_auth`, `:287`) | content | no | Platform values a parameter; no timestamps (`Settings.lean:4-20`) | **L1** (`setting` intent and `read ... setting`) |
| `SchemaChange*.lean` | General `ChangeSchema`: refusals, strict changes leave conforming records, removing a type with records refused (`SchemaChangeProofs.lean:13-282`) | content | no | Slice 11 abstractions | **L1** (`schema` intent) |
| `Evolution/*` | Locality, compatibility, rewrite correctness, commutation of disjoint changes, `project_migrate` | content | partly | "Nothing here refers to the Rust code" (`Evolution/Proofs.lean:4-6`) | **L0** |
| `Need.lean` | What a store's page answer must be | content | no (`Need.lean:31-35`) | | **L0**; store tests check the store side |
| `Query/Plan`, `Redaction`, `Projection`, `Summary` | Pages concatenate to the scan; sound plans give the scan's rows; a read is a function of the reader's observable set (`redaction`, SCL-008); a hidden filter leaks (`hidden_filter_leaks`) | content | yes (SCL-) | A model of the contract, "not of `Strata.Reads`' executable planner" (`Query/Plan.lean:31-33`); `redaction` filters candidates by visibility **before** paging (`Query/Redaction.lean:111-121`, `candsOf p r.vis`), which the kernel does not (`kernel/src/query_plan.rs:1845-1856` examines hidden candidates) | **L0**, and `redaction` is false of the kernel until D-8703 (3.4). The kernel's read answers are **L1** against `Strata.Reads`, which shows field redaction matches; it does not show non-interference |
| `UI/Composition.lean` | `check_iff` (`:137`): the check equals `Valid`; `checked_bindings_resolve` (`:145`); refinement ends publishable; `incremental_valid` (`:329`); `orphan_valid` (`:374`), `orphan_removes_only_failing` (`:383`), `orphan_keeps_valid` (`:393`); `unguarded_removal_breaks` (`:355`) | `check_iff`: **definitional** (`unfold check Valid; simp [List.all_eq_true]`, `:137-140`). `checked_bindings_resolve`: near-definitional. `orphan_valid`: near-definitional (`orphan` is "filter by the check", `:362-363`; the content is that ids stay distinct). `orphan_removes_only_failing` and `orphan_keeps_valid`: near-definitional (`List.mem_filter` and `List.filter_eq_self`, `:383-398`). `incremental_valid`, `unguarded_removal_breaks`: content | 12 pinned (`statements.txt:76-87`): DS-001 (`check_iff`, `checked_bindings_resolve`, `:136`, `:144`), DS-002 (`publishable_*`, `:161`, `:169`), DS-003 (`bindAt_*`, `refine_*`, `:198-305`), DS-004 (`incremental_valid`, `:328`), DS-013 (the three `orphan_*`, `:373-392`); `unguarded_removal_breaks` not | `has` and `accepts` are free parameters, so what "resolves" means is unconstrained; props beyond `accepts`, nested containers and overlays other than dropping are not modelled (`:44-45`) | **L0**, design **not built** (no `placeholder` or `orphan` in `crates/kernel/src`, `crates/substrate/src`; screens declare a layout and sections, `web/src/kernel/compose.js:7-8`) |
| `UI/Visibility.lean` | `render_sound` (`:174`); a hidden node leaves no trace; `admin_needs_role` (`:406`); first-match variants; narrowing equals rendering | content, but `admin_needs_role` concludes only `HoldsRole dflt v` (`:306`: some role other than `pub` and `dflt`), not "a role the admin audience names" as its docstring says (`:403-405`), and `dflt` is a free parameter | 18 pinned (`statements.txt:103-120`), verifying DS-007..DS-012, DS-014, DS-019, DS-020 (`Verifies:` at `:173` to `:906`); `admin_needs_role` is DS-011 | Audiences abstract; grants a list | **L0**, design **not built** |
| `UI/Contrast.lean` | `onColour_meets_aa` (`:45`); `checkTheme_iff` (`:80`) | `onColour_meets_aa`: content. `checkTheme_iff`: **definitional** (`simp [List.all_eq_true]`, `:80-82`) | DS-005 (`onColour_meets_aa`, `search_finds`, `:44`, `:58`), DS-006 (`checkTheme_iff`, `:79`) | One luminance per token, one threshold 4.5; claims the implementation rounds conservatively (`:9-14`) | **L0**, and the code differs (finding 1) |
| `UI/Loop.lean` | Draft steps frame the tenant; preview within the viewer; no stale draft write; approval applies exactly the held diff; staged upgrades invisible until the last stage | content | partly | One live state; classification a hypothesis (`Loop.lean:24-27`) | **L0**; implementation tests are backlog (WG-5464..5472, `docs/workgraph/tasks.md` export of 2026-11-26) |
| `Browser/Session.lean`, `Page.lean` | For reachable states of `Allowed`: `held_is_own` (`:847`), a visitor sees no guarded page (`:874`), a person change drops the model (`:885`) | content | no | Slices 1-2 and parts of 3-13 (`docs/formal-verification.md:887-904`) | **L0**; no test runs `update.js` against it. It found a real bug by review (WG-5663) |
| `Client/Dom.lean` | The render creates only allowed element kinds, sets no handler, `style`, `srcdoc` or `formaction`, and sets URL attributes only to accepted values (`:308`, `:319`, `:329`) | `:308`, `:319`: content. `text_is_only_text` (`:329`): **definitional** (`rfl`) | two of three (`text_is_only_text` no) | Trusts the DOM APIs, CSP, Trusted Types and the adapter (`:24-27`) | **L5**, and the JS filter is wider than the model (finding 4) |
| `Client/Cache`, `Privacy`, `Queue`, `Drafts` | Cache coherence; one principal's data never opens for another; sign-out erases; queue at most once | content | partly | Privacy excludes "code running in the origin while the person is signed in" (`Privacy.lean:20`) | **L0** |
| `System/Spec`, `Protocol`, `Liveness` | `protocol_refines` (`:1523`); `frames_readable` (`:1584-1589`): a frame only for a committed event whose principal `K.readable e.post p`, a tenant-level predicate over an abstract `K` with static subscriptions; eventual reply and publication | content | no | The BFF "forwards ... and relays the backend's reply" (`Protocol.lean:9-10`); no host name; sessions static | **L0** |

Findings that matter for this design:

1. **The contrast model and the contrast code disagree.** `scripts/ui-tokens.mjs` computes luminance
   in floating point (`:61-67`), compares with each pair's own minimum (`:187`; 4.5 text, `specifications/ui-catalogue.jsonc:93-102`; 3
   non-text, `:103-106`) and lets named pairs fall to a floor
   (`acceptedShortfalls` read at `:172`, waiver at `:189-192`), keyed by pair and scheme only, whatever
   the values. The model has one threshold, no waivers, and one luminance per token. Section 3.5 gives a scheme that is
   conservative per pair and the theorem it supports.
2. **The UI models are ahead of the code**, and two of their headline theorems (`check_iff`,
   `checkTheme_iff`) are definitional. They are the specification site-as-data's composition must
   satisfy, not guarantees.
3. **The system protocol's BFF is not the real BFF.** The real BFF projects the view
   (`crates/bff/src/routes.rs:1502`), resolves theme precedence itself (`:1517-1522`), echoes request
   parameters, derives outputs, and for a tenant screen makes a **second** backend call for the title
   (`tenant_title`, `:3299-3313`, called from `:1530`). `observed_matches_spec`
   (`docs/formal-verification.md:1053-1064`) is a statement about the reply before all of that.
4. **The Dom proof is the tenant-facing proof closest to the code, and the code accepts more than
   the model.** In JS the filter is split: tags and attribute names in `h()` (`dom.js:79`), URLs in
   `setAttr` through `safeUrl` and `sitePath` (`dom.js:89-117`, `site-path.js:18-28`). `sitePath`
   uses the URL parser and an origin comparison and returns the parsed path, a superset of the model's
   `sameSitePath` (which `Dom.lean:110-114` admits). Checked with bun (reviewer's `sp.mjs`, re-run):
   `/.//evil.com`, `/..//evil.com`, `/%2e//evil.com`, `/%2e%2e//evil.com`, `/a/..//evil.com` and
   `/.///evil.com/x?y#z` all parse with `origin === o` and come back protocol-relative; `/.%2F/evil.com`
   and a tab do not. The model's `sameSitePath` refuses all of them. In production that is not an
   escape: the CSP's `img-src 'self'` and `form-action 'self'` (`routes.rs:2610`) block `src` and
   `action`, an `href` to another site is allowed anyway by the `https:` branch, and the sign-in `next`
   (`forms.js:308`, `sameSite`) reaches `history.pushState` (`main.js:95-96`), which refuses a
   cross-origin URL. Two caveats: the development server sends no CSP (`routes.rs:2609`), so there a
   tenant-data `src` of this form loads cross-site; and a `next` of this form probably reaches the
   kernel's `navigate` (`update.js:554-562`) before `pushState` throws, so worker and address bar may
   disagree (suspected, not traced). `site-path.js` is generated by specc from `spec.jsonc` (`:1`),
   so the fix is in the spec compiler (5.5). It is exactly the kind of gap a list-equality test would
   miss. `value`, `checked` and `selected` are set as properties
   (`dom.js:97-102`, `:130`, `:144`), outside the model's `Op`; the JS scheme test is case-insensitive, the model's
   is not.
5. **The frontend kernel's purity is by convention.** Kernel and substrate are scanned
   (`crates/verification/tests/purity.rs`); `web/src/kernel` is not.
6. **Requirements marked checked with nothing behind them.** `fe-020..fe-023` are
   `"realisation":"checked"` (`specifications/frontend.jsonc:46-49`) with no code, test or Lean file;
   only `fe-024..fe-026` have a model (`Client/Dom.lean:305-329`). Handed over by `tenant-code.md`
   (section 1). They should not be `checked` until something checks them (which value replaces it, for example `target`, is the specification owner's call; item 5 of 7).

## 3. The kernels, and where proofs attach

### 3.1 What exists, and what is proposed

| Kernel | Code | Pure? | Lean today |
|---|---|---|---|
| Backend kernel | `crates/kernel` (`transition`, `read`, `needs`, `apply_delta`) | Yes, scanned | Model + executable refinement + **L1** for writes and reads |
| Substrate | `crates/substrate` ("Pure interpreters over kernel data", `lib.rs:1`; bundle, project, markdown, theme, subscribe, ui, ...) | Yes, scanned | None |
| Frontend kernel | `web/src/kernel` (`update.js:1` "Pure: no fetch, no socket, no clock, no DOM") | By convention | `Browser/*`, `Client/*` (**L0**) |
| Generated machines | `crates/model/machines`; `web/src/generated/client-*-flow-impl.js` | Pure `step`, but the crate depends on `strata-runtime` (`bff-kernel.md` 3.6) | **L2** against Exegra; only the outbox runs in the backend (section 1) |
| **Gateway kernel (proposed)** | `crates/gateway-kernel`, designed in `bff-kernel.md` sections 3-4 | Would be scanned (`bff-kernel.md` 3.6) | None; `bff-kernel.md` 7.1 states T1-T8 |

### 3.2 Ownership: page content in substrate, edge security in a gateway kernel

**Decided (owner decision 11, 2026-11-28).** The first draft of this document named substrate the
BFF kernel and called the gateway's other decisions "shell". Review showed that wrong, and
`bff-kernel.md` 3.6 reached the same conclusion. The split, now the owner's decision:

1. **Substrate keeps page content.** Every decision about what a served page or part contains is one
   substrate function `f` of (definition, kernel read result, viewer, host): projection, Markdown,
   theme derivation and precedence, titles, derived outputs, echoed parameters, UI parts. The BFF
   serialises the result and does nothing else to it.
2. **The backend holds the authority; `crates/gateway-kernel` holds edge security as defence in
   depth** (`bff-kernel.md` 4.2). The backend resolves host to tenant and origin kind (site or
   manage, `site-as-data.md` 5.1, `tenant-code.md` 4.1) from `x-strata-host`, and its gate decides
   surface admission, sign-in method per surface (`isolation-aws.md` G3) and credential
   qualification for every manage request (`isolation-aws.md` 3.3, G2). The gateway kernel holds host routing,
   plane refusal, the kind-aware origin and CSRF checks, cookie attributes, the sign-in plans and
   WebSocket frame and connection limits. Its contract and placement are `bff-kernel.md`'s.

Why a separate crate rather than substrate. Substrate interprets kernel data; none of the edge
decisions does. Substrate is linked by `backend`, `protocol`, `storage-sqlite`, `corpus`,
`simulation` and `spec-compiler` (their `Cargo.toml`); browser policy there would couple all of them
to it. A separate crate lets a test forbid `backend` from depending on it (`bff-kernel.md` 3.6).
`substrate::gateway` (one crate, the same tests) was the fallback and is not taken.

Why the edge decisions rank high, not low. Every kernel guarantee is relative to `c.tenant`, and
which tenant that is, and which surface the request may reach, is decided before the kernel runs
(today in the BFF, `crates/bff/src/routes.rs:188`, `visit`; `:249`, `origin_allowed`; `hosts.rs`;
after `bff-kernel.md` step 7 in the backend, checked again by the gateway). A wrong answer there
voids isolation however correct the kernel is. These are small pure functions over finite inputs,
the cheapest place in the system to get an **L1**-style link (`bff-kernel.md` T1-T4 for the gateway,
T7 for the backend's half).

What has to move for the content rule to be true. Substrate does not hold every content decision
today: theme precedence (`routes.rs:1517-1522`), `echo_request`, `derive_outputs` and
`tenant_title`/`stated_title` (`:1526-1533`, `:3299`) are in the BFF. They move to substrate
(`bff-kernel.md` 3.6 agrees for `derive_outputs`, `echo_request`, `title_text` and `shape_page`).

**One snapshot.** `f` must take the definition and the data from one kernel snapshot. Today the BFF
reads `/internal/view`, then `/internal/ui` for a tenant screen's title (`routes.rs:1490-1533`,
`:3301`); a publish between the two gives a page whose title comes from a newer definition than its
data. The fix: the backend's view reply carries the screen's stated title (or the manifest hash it
was built under) from the same snapshot, and substrate computes the title from it. Without this no
theorem about `f` is a statement about one state. The rule fixes the BFF's reply, not the page: the
browser builds a tenant page from a part fetched by hash and a reply fetched separately, and keeps an
old part while its replacement loads (`acceptManifest`, `tenant-ui.js:46-67`). The page is therefore
`compose(part_h, reply)` with `h` the part's hash, and "old part over new data" is the interpreter's
totality (3.3, 4.2), not a disclosure question.

Consequences for the proofs:

1. The System protocol's BFF is refined twice: its forward step is allowed only when the gateway
   relation admits it, carrying the host's tenant (`bff-kernel.md` 7.1), and its reply step relays
   `f(reply)` with `f` a parameter, as `Kernel` already is (`System/Spec.lean:13`).
2. Theorems about `f` (disclosure, contrast, routing) and about the gateway (T1-T8) compose with
   `protocol_refines` without reasoning about the shell.
3. Each gets an executable Lean model and a line-by-line differential, by the kernel's method.

The generated machines are neither kernel: they are coordination flows tied to the specification
through Exegra, not Lean, and today their crate depends on `strata-runtime`, which the purity scan
forbids. `bff-kernel.md` 3.6 splits the gateway's state machines accordingly. The session copy and
the outage behaviour have spec machines, so after its step M (a pure `strata-machine-core` crate)
they are the generated machines, linked **L2**. The host list (`hosts_step`), the socket (`ws_step`)
and the per-request plans have no spec machine and are **hand-written pure steps** with an
**L1**-style Lean differential (`bff-kernel.md` 7.2), unless spec machines are written for them
(`bff-kernel.md` open question 6).

### 3.3 Who owns each new piece, and what could be stated

Names of designs are those of the companion docs. Difficulty: **S** days, **M** one to three weeks
with its differential, **L** a new model layer.

| Piece | Owner | Theorem that could be stated | Basis today | Difficulty |
|---|---|---|---|---|
| Composition check | Backend kernel (`ui::problems`, `site-as-data.md` 3.4) | With `has` and `accepts` concrete functions of the schema and the block catalogue: "every block of an accepted composition is allowed in its slot, and every binding names a field the current schema defines with the shape the block's fingerprint records". Not `check_iff`, which says nothing beyond its definition | `Composition.lean`, abstract | M, once the composition exists in the kernel |
| Composition under schema change | Backend kernel | "After any accepted schema change, every stored composition is valid; orphaning removed exactly the failing blocks and kept every passing one" (`incremental_valid`, `orphan_removes_only_failing`, `orphan_keeps_valid`, over the concrete check; two-catalogue variant per `site-as-data.md` 3.5) | `Composition.lean` | M |
| The interpreter | Frontend kernel (`compose.js`) | "For every part the kernel's check accepts and every view model, every node of the page model is a catalogue pattern and no slot renders the error fallback". Not "a total function": every Lean `def` is total and `partial` is refused (`gate-evidence.mjs:552`), so that wording would state nothing | none | M (model); the property test of 4.2 now |
| Disclosure | Kernel paging and refusals (D-8703), backend view assembly, substrate (`project`, `f`), BFF serialisation, socket notices | D1 (today, with its channels named) or D2 (target) of section 3.4 | `Query/Redaction.lean` (`redaction`, a contract model, false of the kernel today); kernel field redaction **L1** | M (D-8703 in the kernel and its Lean read model), S (test and site reply changes), L (substrate model, section 5.2) |
| Admin blocks | Backend kernel (grants), substrate (serving) | "An admin block is served to V only if V holds a role named in the enclosing strict audience, and no role in it is obtainable without an administrator's grant", with `dflt` derived from the kernel's grant rules and the derivation differential-tested | `admin_needs_role` (weaker, finding in section 2) | M |
| Token validation and contrast | Backend kernel, integer tables (`site-as-data.md` 6.2); the build check for presets uses the same tables | Section 3.5 | `Contrast.lean`, `ui-tokens.mjs` | S-M |
| Route precedence | Frontend kernel (`screenOf`, `update.js:247-253`; `matchTenantRoute`, `tenant-ui.js:142-170`), backend kernel (reserved prefixes and pattern uniqueness, `site-as-data.md` 5.2-5.3) | Over the resolver of `site-as-data.md` 5.3-5.4 (reserved prefixes, then tenant `site` screens, then yieldable platform screens, then not-found), not today's `screenOf`, which puts platform routes first. **R1 reserved**: no tenant screen answers a normalised path under a reserved-on-`S_t` prefix. **R2 order independence**: for route lists whose overlapping patterns all differ in literal count (the stamped routes, 5.3 rule 5), any two permutations of the route list give the same answer. **R3 most literal**: the answer is the unique matching tenant route with the most literal segments, else a yieldable platform screen, else not-found. Exception, named: grandfathered same-count overlaps (`site-as-data.md` 3.5 item 4) break by view id, so R2 and R3 hold only with view-id order fixed. A tenant `site` screen **does** answer the address of a yieldable platform screen (front page, article), by design. Every non-yieldable platform route on `S_t` lying under a reserved prefix is a build test over the edge table (5.2), not part of R1. Not a phishing control (section 6) | none | S |
| Live update of definitions | Substrate (`notice_with`), frontend kernel | Safety: "a notice about record r reaches V only if, **in the post-event state**, V may read r's before-image or its after-image, and it carries only r's object, id and version" (per record, over `notice_with`, `subscribe.rs:388-460`; `admit`, `:359-381`, is object-level only). Post-event, because `notice` evaluates both images on the state after the transition (`:383-386`, `visible_in(..., event.at)`, `:449-451`); a commit that changes roles and the record together is judged by the new roles. Kept as the code does it: evaluating the before-image on the pre-state would only matter for a commit that grants V a role, and V may read the record then anyway. Liveness: "every page that stays connected eventually holds the current manifest hash" | `Notice` (`subscribe.rs:256-300`); `frames_readable` (tenant-level, **L0**) | Safety S-M, liveness L |
| Upgrade never blank | Frontend kernel (`acceptManifest`, `held`, `tenant-ui.js:46-67`) | "A tenant screen listed before an upgrade whose part was held has a part to draw until its replacement arrives; a new screen shows the loading page" | none | M |
| Host to tenant, origin kind | Backend (resolution from `x-strata-host`, `bff-kernel.md` 4.2), with the gateway kernel (T1) | T1 of `bff-kernel.md` 7.1 (backend headers from validated inputs only); T7 (the backend executes an operation only for a binding whose kind `STRATA_SURFACE` admits); T4 (a host whose binding kind is not the plane's yields 421 and no call). That the site build has no manage row is a build test, not a theorem (`bff-kernel.md` 7.1). "No platform or manage host serves tenant-supplied files or code" is not a gateway theorem: it is `isolation-aws.md` G4, reviewed (4.3) | none | S |
| Origin, CSRF, cookies | Gateway kernel | T2 (origin binding, CSRF token over the site), stated **without an axiom**: `axiom` is refused under `lean/Strata` (`gate-evidence.mjs:551-555`) and any non-standard axiom fails both the gate (`:545`) and `the_lean_proofs_check_with_only_standard_axioms`. As `bff-kernel.md` 7.1 now states it: the MAC is symbolic (`mac : Key -> Msg -> Tag` a parameter of the model, attacker heads drawn from a knowledge set that never holds the token key), and unforgeability is a **hypothesis of T2**, a field of the model's `Mac` structure, so T2 is conditional on it. That HMAC-SHA-256 gives it is a reviewed assumption (4.3) | `origin_allowed` (`routes.rs:249`), tests only | S-M |
| Surface admission, sign-in method and credential qualification | Backend gate (T7); gateway kernel as defence in depth | `tenant-code.md` section 5 items 1, 2, 5, over the surfaces `site`, `account`, `manage`, `service`, `staff` (`isolation-aws.md` 3.4); the **method** dimension `method x surface -> allowed` (G3: only the passkey method lists `manage`); the **qualification** dimension `surface x standing -> allowed`, where standing (`full`, `replace-only` or `none`) is computed per request from the stored AAGUID and root key id of the session's credential against the loaded allow-list (`isolation-aws.md` 3.3, 3.7, G2: under owner decision 10 every manage credential must qualify, so a `manage` request is refused in a session whose credential has standing `none`, for example after its model left the allow-list, and `replace-only` admits only listing own passkeys, `enrol_replacement` and sign-out); the **account-scope** restriction for manage-capable accounts (G18: an account session may only issue site codes, list and revoke its own site and account sessions, and change its password and site factors); the **`staff`** table (G17: exactly the operations listed in `isolation-aws.md` 3.4, no session for a person) | none (one session for every method: module doc `signin/mod.rs:3-7`, `auth::start_session` at `:294`; registration unattested, `passkey.rs:322`) | S model; security is in the tagging (which operations are manage-only), reviewed. That standing `full` is given only to an attested allow-listed model is A2, reviewed (4.3) |
| Capped roles on the site surface | Backend kernel (`roles_of`, `tenant-code.md` 4.2) | `tenant-code.md` section 5 property 7: `owner ∉ rolesOf t (site p)` and `rolesOf t (site p) ⊆ {public} ∪ ceiling.roles t`, over the `rolesOf` clause of 4.2. That every authorization decision reads roles only through `rolesOf` is a code property, held by the wildcard-arm test and the owner-on-site generated tests, not proved | none (today one principal per person on every host, `rules.rs:181-261`) | S |
| Socket limits | Gateway kernel (`ws_step`) | T5 (frame size, queue bound, per-session cap) | `relay.rs`, tests | S-M |
| Definition history and rollback | Backend kernel (`ui-replace`, `site-as-data.md` 8.2) | Rollback is a new `ui-replace` re-checked under the current rule set and schema, and the owner may orphan failing elements (8.2). So: **H1** "a rollback to R0 accepted with no orphaning leaves the stored `ui` member equal to R0's (by canonical hash)"; **H2** "one accepted with orphaning leaves R0 minus exactly the elements the dry run listed", which over the concrete check composes with `orphan_removes_only_failing` and `orphan_keeps_valid`; **H3** "a rollback that fails the check without orphaning changes nothing". Not "serves exactly R0" | `UI/Loop.lean` (`approve_applies_held`), `Composition.lean` (`orphan_*`) | M |
| Tenant-code releases | Backend (release store and pointer), `tenant-code.md` 4.6-4.7 | **P1** "after the pointer moves to release R (publish, or rollback, which `tenant-code.md` 4.7 defines as moving the pointer to a retained, unblocked release), with site code enabled and no hold, the page names R's asset base, every file served under it is the byte string whose sha256 R's manifest lists for that path, and the one `Notice::Release` carries R's manifest hash". Release model and owner: `tenant-code.md` | none | M |
| Seeding determinism | Backend shell over the kernel (`seed.rs:1-5`) | No theorem adds weight (`obligations.rs:97-104` says so of `step_deterministic`); the test `installing_the_same_bundles_into_an_empty_store_gives_the_same_state` (`crates/backend/tests/service.rs:1012`) | test | S |

### 3.4 Disclosure, stated so that it is true

What a site viewer V receives, and what D1 and D2 range over: **view replies, aggregate replies,
manifests, parts and socket notices**. The page is `compose(part_h, reply)` (3.2), so a statement over
these outputs covers it.

**Outputs depend on more than one state.** A reply is `out(V, req, s, env)` with
`env = (now, budget, caches)`: visibility and queries read the clock (`site-as-data.md` 3.7), a read
is refused `throttled` according to the tenant's minute budget (`backend/src/query_budget.rs:1-14`,
charged per view at `ops.rs:944-946`), and under owner decision 12 an anonymous reply may come from
the backend's reply cache and an anonymous part from browser and `cf-site` caches
(`site-as-data.md` 3.7, 4). The budget and the caches are history: they hold what other principals
and earlier requests did. D1 and D2 therefore state only what they can quantify: **fresh, admitted
replies**, computed from `s` with the caches bypassed and a budget that admits the request, with
`now` equal in both worlds. Throttling is named as a channel (10), and the caches get their own
obligation (C1 below) and residual (channel 11). This is the scoping, not a model of the budget:
modelling the pool's minute state as an input would make every principal's reads part of `Obs`.

**Channels today.** Each row gives two states that agree on `Obs(V)` (the records V may read, with the
fields V may see, as `redaction` defines it; `revision` can be held equal by padding with hidden
writes) and still give V different outputs.

| # | Channel | Where | What V learns |
|---|---|---|---|
| 1 | **Page end.** A planned read buffers index pages of 200 candidates; when V's page fills, `next` is `None` only if every stream is done and empty, so a hidden candidate still buffered after V's last row gives `Some` | `kernel/src/query_plan.rs:1812-1826`, `:1863-1871` | A hidden record at or after V's last row in index order exists |
| 2 | **The candidate bound.** At 1,600 examined candidates the page ends whatever the plan order, and hidden candidates count toward the bound, so the number of rows V receives reveals the density of hidden records in the walk. In id order the cursor is also the last candidate examined, which may be hidden (the comment assumes ids are never hidden) | `:93`, `:1859-1861`, `:1876-1880` | Hidden density along the plan's order; in id order a hidden record's id |
| 3 | **Window refusals.** An aggregate over a type with more than 10,000 records is refused "whatever the reader may read of them"; a named-query scan likewise | `aggregates.rs:20-24`, `:485-495`; `query_plan.rs:30-32` (KRN-1288) | Whether the type holds more than 10,000 records |
| 4 | **Ledger listing.** The rank-scan bound counts accounts examined, readable or not | `ledger.rs:2166-2168`, refusal `:2284` | Roughly how many unreadable accounts lie in the walk |
| 5 | **`revision`** in every view and aggregate reply | `substrate/src/project.rs:847-848`, `:584-585`; `backend/src/ops.rs:963`; `kernel/src/aggregates.rs:658` | Number and timing of all tenant writes |
| 6 | **`schema_version`** in view and aggregate replies, in every manifest, and in `Notice::Schema` | `project.rs:847-848`; `substrate/src/ui.rs:77`, `:376`; `subscribe.rs:271`, `:454` | Number and timing of schema changes, admin-only ones included |
| 7 | **Per-record `version` and `updated_at`** of readable rows, and the `Upsert` notice for any update after which V can read the record | `web/src/generated/contracts.js:108-111`; `subscribe.rs:470-477` | That, and when, a readable record was written, including writes only to fields V cannot see; not what changed |
| 8 | **Configuration**: the tenant's theme configuration and the setting values a view reads | `bff/src/routes.rs:1518-1519` (`data.tenant_theme`); `project.rs:855-860` names the settings read; `Settings.lean` takes platform values as a parameter | Configuration, public by design; a platform default change alters replies with `Obs` fixed |
| 9 | **Segment log position.** `Notice::Segment { position }` carries the event's index in the tenant's one segment event log, which holds entry and exit events for every segment and person, those V cannot see included; the notice is gated on V reading that segment's members and that person, not the others. Segment events also come from the worker's time-based re-evaluation (`wakes`), so `revision` does not determine the position | `subscribe.rs:292-298`, `:339-345`; `kernel/src/segments.rs:345-346` | How many segment entries and exits, in any segment, happened between two notices |
| 10 | **Budget refusals.** Whether V gets rows or `throttled` depends on the pool's minute state: every other principal's reads in the pool, and each read's elapsed time, added after it ends, which grows with hidden candidates examined. The module comment says "the charge depends only on the schema and the request"; that holds for scan and cost, not for the time quota | `query_budget.rs:1-14` | Other principals' traffic; weakly, hidden-record work of reads in the same minute |
| 11 | **Caches (proposed, decision 12).** A reply-cache hit is the reply computed at fill time; it equals a fresh reply only if invalidation is exact, and today's replies carry `revision` (channel 5), which a hit would serve stale. A withdrawn anonymous part stays fetchable by hash from browsers and `cf-site` for up to 300 s | `site-as-data.md` 3.7, 4 | Under D2: only that a hash was public within the last 300 s |

`Ledger.sequence` in `Notice::Ledger` is per account, and every entry of an account V may read is
readable (`ledger.rs:2163`), so it is not a channel. The repository records channels 1-4 itself.
D-8703 ("What a reader observes of a read depends only on what the reader may see") is "Proposed,
not yet accepted" and "corrects the scan fallback and the aggregates, which count every record of the
type before visibility today" (`specifications/intent.jsonc:1919-1925`); the Lean read model "copies
the kernel's paging as it is, including what D-8703 later corrects (a page boundary and the window's
end show)" (`docs/verification.md:1238`). D-8703 puts only timing outside what a reader observes
(`intent.jsonc:1925`); it does not mention refusals by budget. `scanned` is counted after visibility
(`aggregates.rs:507-571`) and is not a channel. The two-call tenant page (3.2) is a consistency gap,
not a channel.

**What L1 does and does not show.** L1 shows the Rust kernel's read answers equal those of the
executable `Strata.Reads`, which has channels 1-4 too, so L1 confirms them as much as it confirms
redaction. **Field redaction in read answers: L1. Non-interference of reads: L0** (`redaction`,
SCL-008, over a contract model that filters candidates before paging, `Query/Redaction.lean:111-121`),
**false of the kernel until D-8703.**

**The projections, as data.** Each is a function of a store state (`strata_kernel::State` for one
tenant) and, for `Obs`, a principal, computed by the test harness with the kernel's own decisions
(`visible_in`, field redaction), never by re-implementing them. Proposed location: a test support
module `crates/backend/tests/support/disclosure.rs` returning `serde_json::Value`, compared by
equality.

```jsonc
// Obs(V, s): what V may read, as redaction defines it
{ "records": { "<object>": [ { "id": "r-1", "version": 3, "updated_at": 1764300000000,
                               "fields": { "<field V may see>": "<value>" } } ] }, // visible_in at env.now, sorted by id
  "ledger":  { "<account V may read>": { "entries": [ { "sequence": 1, "...": "..." } ] } },
  "segments":{ "<segment V may read members of>": [ "<person whose subject record V may read>" ] },
  "self":    { "roles": ["member"], "settings": { "<setting>": "<value resolved for V>" } } }
// Shape(s): everything the paging and bounds walk, readable or not (channels 1-4)
{ "objects": { "<object>": { "count": 10412,
               "index": { "<plan key>": [ ["r-1", "<key values>"], ["r-7", "<key values>"] ] } } }, // every plan order, in order
  "ledgers": { "<ledger>": { "rank": ["a-3", "a-9"] } } }
// Meta(s): channels 5, 6, 9
{ "revision": 812, "schema_version": 14, "segment_log_len": 207 }
// Conf(s): channel 8
{ "theme": { "...": "..." }, "settings": { "<setting>": { "<level>": "<value>" } } }
// Def(s): the schema and the stored `ui` member, by canonical hash
{ "schema": "sha256:...", "ui": "sha256:..." }
// Env, not state: held equal, or set, in both worlds
{ "now": 1764300000000, "budget": "unlimited", "caches": "bypassed" }
```

`Def_V(s)` for D2 is the narrowed manifest and parts V would be served (`site-as-data.md` 4), as
`{ "manifest": "<hash>", "parts": ["<hash>"] }`. The compared outputs `Out(V, s, env)` are the replies
to a fixed request script built from the definition: every view the definition routes to, with route
parameters drawn from ids in `Obs`, every aggregate, `/api/ui` and every part it lists, and the
notices V's subscriptions receive for one event script applied to both worlds.

**D1, what is true today (believed, not proved; checked by the perturbation test after the snapshot
fix of 3.2).** If `Obs(V, s1) = Obs(V, s2)` (with each readable record's `version` and `updated_at`,
channel 7), `Shape`, `Meta`, `Conf` and `Def` agree, and `env` is equal with caches bypassed, then
V's **admitted** view replies, aggregate replies, manifests and parts are equal, and so are V's notices
for an event applied to both. "Admitted" means not refused `throttled`; whether a reply is refused
is channel 10 and outside D1. D1 is weak on purpose: `Shape` is nearly everything about hidden records
except their field values. It is what the code does, with every channel in the statement.

**D2, the target.** `M2(s) = (Def(s).schema, Def_V(s), Conf(s))`. If `Obs(V, s1) = Obs(V, s2)` (`version`
and `updated_at` included), `M2(s1) = M2(s2)` and `env` is equal with caches bypassed, all of V's
admitted outputs on the site are equal. The schema is held equal because a read's plan and charge
depend on it; varying the schema under a fixed `Def_V` is `site-as-data.md` 4's class-part test.
Per channel:

| # | Decision | Change |
|---|---|---|
| 1-4 | **Changed** | Accept and implement D-8703 in the kernel **and** in `Strata.Reads` (L1 compares the two): the candidate bound counts readable candidates; a full page returns a cursor without looking further (a following page may be empty, which D-8702 already allows, `intent.jsonc:1917`); cursors name no record (D-8702); window and ledger bounds count readable records only. Restate `redaction` over `Strata.Reads` (or prove the contract model refines it) so that L1 carries non-interference. Size M. Cost: a type with few readable records among many hidden ones needs more store work; D-8712's query budget bounds it, at the price of channel 10 |
| 5 | **Changed** | Drop `revision` from view and aggregate replies served on the site. Manage keeps it (the reports page shows it, `web/src/views/reports.js:66`); no frontend kernel code reads it from a view reply (only `lab.js` and `settings.js`, which read other replies). Contract edit, size S. Rejected: round 1's per-viewer max-`version` stamp, which is not monotonic (deleting the newest row lowers it) and undefined for an aggregate or empty reply |
| 6 | **Changed** | Site manifests carry no `schema_version`; site notices carry the viewer's narrowed manifest hash (`Notice::Interface { hash }`, `site-as-data.md` 8.1), builders keep `Notice::Schema`. `manifestIsOlder` orders by `schema_version` (`tenant-ui.js:79-81`); replace it with latest-request-wins: the server only returns the current narrowed manifest, so a manifest reply is stale only if it answers an earlier request than the page's latest, and the frontend kernel numbers manifest requests as it does parts (`asked`, `tenant-ui.js:52-53`). Assumes a request is served from a snapshot no older than one the page has seen (one store today; read replicas would need a check). Rejected: a per-tenant publish sequence, which counts admin-only publishes. The ordering rule is stated in `site-as-data.md` 8.1 |
| 7 | **Accepted, named** | `version` is the optimistic-concurrency token (`check_version`, `kernel/src/transition.rs:884-899`) that site writes (comments, own profile) send back; a per-viewer version would break that, and `updated_at` is shown content. Suppressing `Upsert` when V's redacted record is unchanged gains nothing, since the next read shows the new `version`. The theorem includes them in `Obs` |
| 8 | **Accepted, named** | Configuration is public site structure; it is in `M2` |
| 9 | **Changed** | Site notices carry no `position`. Reading segment members (`segments-read`) is not among the visitor actions owner decision 5 keeps on the site, so the site socket refuses segment selectors; if an explicit entry moves it to `site`, the site's `Notice::Segment` drops `position` and the page re-reads the members, latest request wins, as for manifests. No frontend kernel code reads it (`update.js` has no segment case). Rejected: a per-subscription sequence, which adds state per socket for an ordering the re-read already gives. Size S |
| 10 | **Accepted, named** | Budget refusals stay outside D2. Covering them would need the time quota charged from the schema and request too, as the module comment already claims; the scan and cost quotas are. Owner question (section 9, Q10). The perturbation test runs each world on a fresh, unlimited budget |
| 11 | **Changed, with an obligation** | **C1 (cache exactness):** an anonymous reply-cache hit equals the fresh reply on the current state. It holds only once `revision` is off site replies (channel 5), so the reply cache ships with or after that change, and with `site-as-data.md` 3.7's invalidation on the view's full read footprint (`DependencyGraph::of`: query objects, read policies, field read rules and what they reach through references, not only `depends_on`), settings, restrictions and schema, its exclusion of clock-reading views, and its feed bound (a process more than 2 s behind the committed-event feed serves no hits). Tested, not proved: a warm-versus-cold test (4.2). The 300 s edge and browser life of a withdrawn anonymous part is accepted: it re-serves bytes that were public, never hidden state |

**The perturbation suites.** Until D-8703 lands, the main suite (4.2) uses D1 as its oracle: each
world gets a fresh, unlimited budget, caches are bypassed, `now` is fixed, and the generator varies
hidden field values and hidden records' non-key content, asserting first that the five projections
are equal and then that `Out` is. A second, **known-leak suite** (proposed
`crates/backend/tests/disclosure_known_leaks.rs`) varies `Shape` (hidden records next to page ends and
the 1,600 bound, a type pushed past 10,000 records with few readable, hidden ledger accounts) and
segment events V cannot see, and asserts today that V's outputs **differ**, which documents channels
1-4 and 9; each case flips to asserting equality as D-8703 and the channel 9 change land. Under D2 the
generator also varies `Shape`, `revision`, `schema_version` and the segment log freely.

### 3.5 Contrast, conservatively per pair

The model's soundness rule is role-dependent ("the lighter colour down, the darker up",
`Contrast.lean:11-13`), but `checkTheme` takes one `lum : τ → Nat` per token (`:76`), so it cannot
round a token down in one pair and up in another. Luminance is a weighted sum of three linearised
channels, so per-channel rounding alone does not bound the sum's direction. The scheme:

1. **Two tables per channel value** `v ∈ 0..255`, at scale `S` (for example `10^7`):
   `linLo[v] ≤ S·lin(v) ≤ linHi[v]`, where `lin` is the sRGB transfer function.
2. **Exact integer weights.** WCAG's coefficients are exact decimals, so `wR, wG, wB = 2126, 7152, 722`
   (sum 10000) introduce no error. Per colour,
   `lumLo = floor((wR·linLo[r] + wG·linLo[g] + wB·linLo[b]) / S)` and
   `lumHi = ceil((wR·linHi[r] + wG·linHi[g] + wB·linHi[b]) / S)`. Because the weights are
   non-negative, `lumLo ≤ 10000·L ≤ lumHi` follows from the table bounds by monotonicity alone.
3. **Orientation per pair, decided by the test.** A pair `(a, b)` with applicable minimum `n/d` passes
   if `d·(lumLo a + 500) ≥ n·(lumHi b + 500)` or the same with `a` and `b` swapped. If the first holds,
   then `(La + 0.05)/(Lb + 0.05) ≥ (lumLo a + 500)/(lumHi b + 500) ≥ n/d`, whichever colour is truly
   lighter. No token needs a fixed role. Minima as fractions: text `9/2`, non-text `3/1`; the shipped
   floors `29/10`, `13/5`, `14/5` (`site-as-data.md` 6.2 table).
4. **Shortfalls, as `site-as-data.md` 6.2 item 3 defines them.** A pair listed in the base preset's
   `acceptedShortfalls` for a scheme is held to its floor instead of its minimum only when the pair's
   two values occur **together in one shipped combination** (preset, paper variant, accent variant,
   scheme) of that preset; the generated table holds the finite set of such value pairs and the test is
   membership. Measured with the reviewer's `contrast-waivers.mjs` (re-run for this revision): 100
   waived pair instances, all in fieldnotes; 40 equal the base preset's values and 60 (papers `stone`
   and `chalk`, for example `border-strong` on `surface-sunk` = `#86857a`/`#dcdbd4`, ratio 2.677) do
   not, so round 1's "both equal the base values" rule would have refused a shipped preset. Under the
   membership rule all 100 pass the integer check against their floors.

**A waived pair is not WCAG AA.** It meets its floor (2.6 to 2.9), below the 3:1 that WCAG 2.2
asks of non-text contrast. A guarantee quoted outward says "every declared pair meets WCAG AA, except
the listed border pairs of the shipped presets, which meet their stated floors".

**What Lean can state.** The Lean project has no Mathlib and no reals (`lean/lake-manifest.json`:
`"packages": []`; toolchain `v4.36.0`). WCAG's transfer function raises to the power 2.4, so the
luminance of almost every colour is irrational, and round 1's "`L : τ → ℚ` the WCAG luminance" named
something no rational function is. The theorem is stated over natural-number interval arithmetic,
for **every** assignment of channel values inside the certified intervals:

```lean
-- Generated (5.5): the scale and the two tables as list literals of 256 entries each.
def S : Nat := 10000000
theorem S_pos : 0 < S := by decide
def linLoTable : List Nat := [0, 3035, 6071, ...]      -- 256 entries
def linHiTable : List Nat := [0, 3036, 6072, ...]
def linLo (v : Fin 256) : Nat := linLoTable.getD v.val 0
def linHi (v : Fin 256) : Nat := linHiTable.getD v.val 0
theorem tables_len : linLoTable.length = 256 ∧ linHiTable.length = 256 := by decide

structure Colour where (r g b : Fin 256) deriving DecidableEq
inductive PairKind | text | nonText
structure Pair (τ : Type) where (a b : τ) (kind : PairKind)
def minimum : PairKind → Nat × Nat | .text => (9, 2) | .nonText => (3, 1)
-- One shortfall: the two tokens, the two values that occur together in a shipped combination, the floor.
structure Shortfall (τ : Type) where (a b : τ) (ca cb : Colour) (floor : Nat × Nat)
def applicable [DecidableEq τ] (sf : List (Shortfall τ)) (tok : τ → Colour) (p : Pair τ) : Nat × Nat :=
  match sf.find? (fun s => s.a == p.a && s.b == p.b && s.ca == tok p.a && s.cb == tok p.b) with
  | some s => s.floor | none => minimum p.kind
def lumLo (c : Colour) : Nat := (2126 * linLo c.r + 7152 * linLo c.g + 722 * linLo c.b) / S
def lumHi (c : Colour) : Nat := (2126 * linHi c.r + 7152 * linHi c.g + 722 * linHi c.b + S - 1) / S
def passes (nd : Nat × Nat) (lo hi : Nat) : Bool := nd.1 * (hi + 500) ≤ nd.2 * (lo + 500)
def checkThemeB [DecidableEq τ] (tok : τ → Colour) (sf : List (Shortfall τ)) (pairs : List (Pair τ)) : Bool :=
  pairs.all fun p => let nd := applicable sf tok p
    passes nd (lumLo (tok p.a)) (lumHi (tok p.b)) || passes nd (lumLo (tok p.b)) (lumHi (tok p.a))

-- x v / K stands for lin(v); a luminance at scale 10000·K is a weighted sum of three x values
def lumAt (x : Fin 256 → Nat) (c : Colour) : Nat := 2126 * x c.r + 7152 * x c.g + 722 * x c.b
theorem checkThemeB_sound [DecidableEq τ] (tok : τ → Colour) (sf : List (Shortfall τ))
    (pairs : List (Pair τ)) (K : Nat) (x : Fin 256 → Nat)
    (hx : ∀ v, linLo v * K ≤ S * x v ∧ S * x v ≤ linHi v * K)
    (h : checkThemeB tok sf pairs = true) :
    ∀ p ∈ pairs, (applicable sf tok p).2 * (lumAt x (tok p.a) + 500 * K) ≥ (applicable sf tok p).1 * (lumAt x (tok p.b) + 500 * K) ∨
                 (applicable sf tok p).2 * (lumAt x (tok p.b) + 500 * K) ≥ (applicable sf tok p).1 * (lumAt x (tok p.a) + 500 * K)
```

The table digits above are placeholders. `getD` keeps `linLo` total without a proof argument, and
`tables_len` rules out the default. No `0 < K` hypothesis: the proof uses `S_pos` (from
`S·⌊N/S⌋ ≤ N`, `K·lumLo a ≤ lumAt x a` and `lumAt x b ≤ K·lumHi b`), and `K = 0` makes the conclusion
trivially true. `n, d` are written as projections, not a `let` pattern, so the statement printed in
`statements.txt` has no `match`.

`applicable` is the floor when the pair's value pair is in the shortfall set, else the minimum. The conclusion is the WCAG ratio formula applied to the
arbitrary values `x`, which the check never reads; the check reads only the tables. That is the content.
The proof is `Nat` monotonicity; no `native_decide`.

What ties `x` to WCAG lies outside the theorem, and each piece says how it is checked:

1. **The tables enclose sRGB's transfer function.** Option A (preferred if feasible): Lean proves for
   every `v`, by `decide` on `Nat` (GMP-backed in the kernel), the predicates
   `32946·linLo v ≤ 10·v·S ≤ 32946·linHi v` for `v ≤ 10` (the linear segment `10v/32946`, exact) and
   `linLo v^5 · 269025^12 ≤ S^5 · (1000v + 14025)^12 ≤ linHi v^5 · 269025^12` above it, since
   `(v/255 + 0.055)/1.055 = (1000v + 14025)/269025` and `2.4 = 12/5`. Reading these as
   `linLo v / S ≤ lin(v) ≤ linHi v / S` uses only that `t ↦ t^5` is increasing on non-negative
   reals: a reviewed step, not in Lean. 512 checks. Plain `decide` evaluates the `Decidable` instance
   with the elaborator's `whnf` and commonly hits recursion or heartbeat limits on a 256-way `Fin`
   quantifier, so the realistic routes are `decide +kernel` (the kernel's defeq check, GMP-backed; it
   does not use `ofReduceBool`, so `FORBIDDEN_LEAN` allows it) or one lemma per `v` generated with the
   tables; elaboration time not verified either way. Option B: the
   tables are trusted data in the hypotheses and the test of item 3 is their only check.
2. **The real luminance is covered.** The conclusion is linear in `x/K` and holds for every rational
   point of the box `hx` describes, so it holds at the real point inside it (reviewed, one line).
3. **The constants are WCAG's: an exhaustive test** in the preset build check, (a) that for all 256
   channel values the floating-point `lin(v)·S` of WCAG's formula lies in `[linLo v, linHi v]` with at
   least one unit to spare each way (`ui-tokens.mjs`'s threshold 0.03928 and WCAG 2.2's 0.04045
   select the same 8-bit values, `v ≤ 10`), and (b) that over every shipped combination and pair the
   integer check never passes a pair the float formula fails, with the count of float passes it refuses
   reported (0 of 1,120 pair instances today, review round 2). The margin reported is defined as the
   smallest `ratio − applicable minimum` over the pair instances the integer check accepts, computed
   both ways: with the float ratio it is 0.015 (linen light `surface-sunk`, 2.615 against the floor
   2.6, `site-as-data.md` 6.2) and with the integer lower bound 0.0128 (2.6128). Round 2's "0.0296"
   had no stated metric and is withdrawn.

The kernel holds the tables as generated integer constants (`site-as-data.md` 6.2: no floats in the
kernel, `kernel/src/settings.rs:197-198`), so the same check runs at every `ChangeSchema` and in the
build check for presets, and the executable Lean model runs it for the differential.

## 4. Provable, testable, only reviewable

### 4.1 Provable (with the link that makes it a guarantee)

Pure decisions over finite, declared vocabularies: the composition check and orphaning, audience
selection, the contrast check of 3.5, route resolution, manifest and part handling, notice
admission per record, release selection by hash, the backend's host resolution and surface gate
(with its method, qualification, account-scope and `staff` dimensions, 3.3), and the gateway's
origin, CSRF, plane and socket decisions. Each becomes a guarantee about the running code only with an **L1** or **L4** link
(section 5). Until then the label is "Proven (model)" in the sense of `docs/verification.md:6-12`.

### 4.2 Testable, not provable

| Property | Test kind |
|---|---|
| Disclosure end to end through the kernel's paging, view assembly, `project`, the BFF and the socket | **Perturbation test** with D1 as oracle now, D2 after the changes (3.4): two worlds that agree on `Obs(V)` (and, under D1, on `Shape`, `Meta`, `Conf`, `Def`), checked by computing the projections of 3.4 first; compare `Out(V)`. Each world runs on a fresh, unlimited budget with caches bypassed and `now` fixed, so throttled and cached replies are out of scope by construction (channels 10, 11). Plus the known-leak suite of 3.4 for channels 1-4 and 9. It is the only near-term evidence for disclosure past the kernel's read |
| Cache exactness (C1, 3.4) | **Warm versus cold**: one world, a random interleaving of anonymous reads and committed writes (hidden and visible, settings, restrictions, schema changes); every reply served with the reply cache on equals the reply with it bypassed. Lands with the reply cache, after `revision` is off site replies |
| Interpreter coverage, old part over new data | Property test over generated parts the kernel's check accepts and generated view models, including a held part paired with a reply whose shape changed: every node is a catalogue pattern and no slot renders the error fallback (3.3) |
| Seeding determinism and seeds at scale | Install twice, compare the store hash (`service.rs:1012`); generator purity (`seeding.md`); kernel invariants on the seeded state |
| Hot reload of definitions | Golden manifests and parts (`crates/substrate/tests/hot_reload_fixtures.rs:106`); browser test of an open page restyled without reload |
| Contrast tables and WCAG constants | The exhaustive test of 3.5 item 3 (always; the only check of the tables under Option B) |
| Dom adapter and sinks | Existing: `web/test/no-sinks.test.js`, `dom-vocabulary.test.js`, `tests/e2e/xss-fuzz.spec.js`. Added: a corpus test that every value `safeUrl` returns satisfies the model's acceptance, with the six protocol-relative variants of finding 4 (it fails today) |
| Frontend kernel purity | A source scan of `web/src/kernel` like `purity.rs` (does not exist) |

### 4.3 Only reviewable

- Same-origin policy, cookie scoping (`__Host-`, `HttpOnly`, `SameSite`), CSP and Trusted Types
  enforcement, `frame-ancestors`, WebAuthn's rpId and origin binding (`isolation-aws.md` 3.1).
- That DNS, TLS, CloudFront and the load balancers send a manage host only to the manage plane and
  never serve tenant bytes under it (`isolation-aws.md` 4.4, G4); that the host list the gateway
  kernel receives is the deployed one.
- Attestation (`isolation-aws.md` 3.3, A2): that the FIDO MDS entries and vendor chains behind the
  allow-list are truthful, so standing `full` means a key that cannot leave its authenticator. Every
  manage credential must qualify (owner decision 10), so no manage access rests on a passkey
  provider's account recovery.
- The organisational controls: that `staff` requests arrive only from `ops` over PrivateLink (G17's
  network half), and that no DNS change, certificate or manage-plane image happens without a second
  person (G19: SCPs on `dns` and `shared-services`, protected refs, signed promoted images,
  `isolation-aws.md` 4.7). Checked by AWS Config rules and review, not by any model.
- That the visitor-token MAC is unforgeable without the key (HMAC-SHA-256 as used): the `Mac`
  hypothesis T2 is conditional on (3.3, `bff-kernel.md` 7.1).
- The trusted computing base the repository names (`docs/formal-verification.md:182-193`).
- That a theorem's statement says what the requirement means. Pinning makes it reviewable; the
  definitional detector of 5.6 flags the worst case; neither reviews it.

### 4.4 What the proofs mean on a site with tenant JavaScript

On a page that runs tenant JavaScript:

- **Still meaningful**: the kernel's authorization, isolation and invariants for the writes and reads
  it models (**L1**), for policies of the modelled shape, because tenant code reaches data only
  through requests the platform authorizes as some principal. Sessions, storage and the socket path
  are covered by tests, not proofs (`obligations.rs:93`). `frames_readable` is an **L0** statement
  about a modelled socket, not a bound on the real one. Rate and write quotas apply: limits generated
  from the specification, enforcement hand-written in `crate::quota` and tested (not L2, section 1).
- **Void on that page**: `Client/Dom`, `Browser/*`, `Client/Privacy` (which excludes code in the
  origin, `Privacy.lean:20`), `UI/Visibility` as a statement about the screen
  (`tenant-code.md` section 5 agrees).
- **Specification statements scoped, not proved**: NG-3's last sentence, D-FE-14's title, gwy-250
  (script only by declared hash or nonce), gwy-251 (no framing by other origins), gwy-253 (Trusted
  Types required) and gwy-257 (sign-in and sign-out carry a request token) are reworded by
  `tenant-code.md` step 1 to exclude a `site` host with `code: enabled` (its section 5 table). None
  is a theorem. gwy-250 is not met today on platform pages either: the CSP is `script-src 'self'`
  (`routes.rs:2610`), which allows by origin, not by hash or nonce, so it must not be reported as
  met anywhere until the CSP changes.
- **Conditional on host resolution, the surface gate and the origin boundary**: that a request from
  tenant code is attributed to the right tenant and surface (backend resolution and gate, T7; gateway
  kernel T1, T4 as defence in depth), and that no platform credential is ever in reach of a tenant
  page (`isolation-aws.md` 3.1-3.2: the only manage credential is a WebAuthn assertion bound to the
  manage origin, made by a qualifying, attested credential for every manage role, G2).

The honest product wording: "Whatever code a tenant ships, the platform's kernel decides every read
and write it makes, as the person using it, inside that tenant, and no credential that opens the
platform's management is ever typed or held where a tenant page can reach it. What that code shows
its own visitors is the tenant's responsibility." The second clause holds for every manage role,
because every manage credential is an attested, device-bound key (`isolation-aws.md` 3.3, owner
decision 10). Option (c), under which the clause would have held for power roles only (non-power
roles on synced passkeys, phishable through the provider's account recovery), is rejected.

## 5. Keeping proofs connected to the implementation

1. **Executable model plus differential (L1).** Extend `lean/Main.lean` and
   `crates/verification/src/lean.rs` with operations for each new kernel decision (define a
   composition, publish and roll back a release, validate a token set with 3.5's check), add them to
   `GENERATED_INTENTS` (`lean_diff.rs:32-55`; `correspondence.rs:366` fails when the model gains an
   intent the generator lacks), and require coverage (`docs/formal-verification.md:320-328`).
2. **Substrate (size L).** There is no Lean model of `project` or of view assembly, and `Composition`
   has no executable concrete form, so `strata_model --substrate` printing page models is a new model
   layer, not an extension. Until it exists the perturbation test is the evidence for disclosure.
3. **Gateway kernel (size S-M).** `lean/Strata/Gateway/Edge.lean` and a generator over heads drawn
   from the edge table, both emitting JSON decisions compared line by line (`bff-kernel.md` 7.2). This
   is the cheapest new **L1** in this list and, with the backend's half (T7, same method), protects
   the precondition of every kernel guarantee. The file is under `lean/Strata`, so nothing in it may
   use `axiom` (`gate-evidence.mjs:551-555`): T2's MAC is a parameter and unforgeability a hypothesis
   of T2 (3.3), matching `bff-kernel.md` 7.1.
4. **Frontend kernel: trace validation.** Make `Browser/Session.lean`'s `Allowed` decidable, run
   `update.js` under bun on generated message sequences, and check each `(s, m, s', effects)` step.
5. **One source for shared constants (replace L5).** Generate Dom tags and attributes, contrast pairs,
   minima and tables, and the pattern catalogue for both Lean and code from one specification file.
   Until then, a test that parses `Dom.lean:60-87` and compares it with `ALLOWED_TAGS`/`ALLOWED_ATTRS`.
   List equality alone does not transfer the Dom theorems, because URLs are filtered elsewhere
   (finding 4): also either model `urlOk` as "`sitePath` returns non-null" with the URL parser trusted,
   or narrow `sitePath` to refuse a result that starts with `//` (which covers every variant of
   finding 4) and then to `sameSitePath`. `web/src/generated/site-path.js` is generated, so the
   narrowing is a change to specc's emitter (`crates/spec-compiler`) or the `spec.jsonc` input it reads,
   followed by regeneration; editing the generated file would be overwritten.
6. **Pin, and flag restatements.**
   - A `Verifies:` line on every theorem this document cites (section 1 lists the unpinned ones).
   - `Witness:` and `Broken:` for every disclosure, authorization and gateway requirement (extend
     `WITNESS_PREFIXES`, `gate-evidence.mjs:561`).
   - **Definitional detector.** `lean/Audit.lean` is generated from the `AUDIT_LEAN` string in
     `scripts/gate-evidence.mjs` (`:558`) and checked for freshness (`spec-gate.mjs:504-505`), so the
     change is to that string, then regeneration with `scripts/lean-audit.mjs`. Three edits:
     1. `AUDIT_LEAN` gains a function and one field in the `AUDIT` row:

        ```lean
        /-- Whether one fixed, bounded script re-proves the statement: "unfold-simp", "simp_all" or "". -/
        def auditShallow (thm : Name) : TermElabM String := do
          let env ← getEnv
          let type := (← getConstInfo thm).type
          let ids := (type.getUsedConstants.filter fun n =>
            (`Strata).isPrefixOf n && ((env.find? n).map (·.isDefinition)).getD false).map mkIdent
          let attempt (tac : TSyntax `tactic) : TermElabM Bool :=
            withoutModifyingState <| withOptions (fun o => o.setNat `maxHeartbeats 20000) do
              let goal ← mkFreshExprMVar type
              try return (← Tactic.run goal.mvarId! (Tactic.evalTactic tac)).isEmpty
              catch _ => return false
          if ← attempt (← `(tactic| (intros; unfold $ids*; simp))) then return "unfold-simp"
          if ← attempt (← `(tactic| (intros; unfold $ids*; simp_all))) then return "simp_all"
          return ""
        ```

        and the row adds `("shallow", toJson (← liftTermElabM (auditShallow name)))`. `Audit.lean`
        is outside `lean/Strata`, so `FORBIDDEN_LEAN` does not apply to it (it already uses
        `partial def` and `run_cmd`).
     2. `parseAudit` (`gate-evidence.mjs:564`) keeps `shallow: row.shallow ?? null`.
     3. `evaluateEvidence` (`:729`) gives a Lean site whose audit row has a non-empty `shallow` the
        outcome `definitional`, collects those sites in a `definitional` list beside `trivial`
        (`:739`, `:759`), and judges a requirement whose only passing Lean proofs are definitional as
        proven but reports it in that list and in the summary line (`:864`: "N proven, of which M
        only by definitional theorems"). It relabels, it does not fail the gate. `docs/verification.md`
        is hand-written: it gains a sixth label, **Definitional**, in its table (`:6-12`), and the
        requirement lines change from the gate report (open question 5).

     Predicted, over today's `Verifies:` theorems: the first attempt flags `check_iff` and
     `checkTheme_iff`; only the second could flag `orphan_removes_only_failing` and
     `orphan_keeps_valid` (they need a hypothesis); neither flags `checked_bindings_resolve`,
     `orphan_valid` or `incremental_valid`. `text_is_only_text` has no `Verifies:` line, so the audit
     never sees it until it is pinned (first bullet); then the first attempt flags it. So today it
     relabels DS-006 only: DS-001 keeps `checked_bindings_resolve`, DS-013 keeps `orphan_valid`
     (both near-definitional, so the detector alone overstates them) and DS-004 keeps
     `incremental_valid` (content) (`Composition.lean:136-145`, `:328`, `:373-392`). The
     near-definitional theorems it misses are why the Kind column of section 2 is kept by review. It is
     a heuristic: it misses a restatement that needs one more lemma, and it flags an easy but
     meaningful theorem, which is why it relabels rather than refuses. The remedy for a flagged
     requirement is a statement whose conclusion the check does not read (as 3.5's
     `checkThemeB_sound`) or an **L1** link.
7. **Byte fixtures (L4)** for anything that crosses a boundary by hash: manifests, parts, releases.

Rejected: proving the JavaScript or the Rust directly (the owner chose compiled Lean over Aeneas or
Verus, `docs/formal-verification.md:197-200`); treating a model theorem as a guarantee without a
differential, which is how finding 1 happened.

## 6. Threat model, by guarantee

| Attacker and capability | Threat | Control | Evidence or work |
|---|---|---|---|
| Tenant owner or agent writing definitions | A block bound to data its viewers may not read | Kernel binding check; reads under the viewer | Field redaction in read answers **L1**; non-interference of reads **L0** (`redaction`), false of the kernel until D-8703 (3.4 channels 1-4); past the read, the perturbation test (S) and D2; binding check M |
| Same | Admin block shown to members | Strict audiences, `dflt` derived from grant rules | `admin_needs_role` (**L0**, weaker than its docstring); not built |
| Same | A definition that breaks after a schema change | Orphaning; held parts | `orphan_removes_only_failing`, `orphan_keeps_valid` (**L0**); `held` (`tenant-ui.js:54-66`), no property test |
| Same | Unreadable theme | Kernel contrast check (3.5) | Not enforced for tenant values today; preset check has waivers and floats (finding 1) |
| Same | Answering a reserved platform path, or making resolution depend on manifest order | Reserved prefixes first; most-literal precedence with same-count overlaps refused (`site-as-data.md` 5.3-5.4). Taking over a yieldable platform address (front page, article) is allowed by design | R1-R3 of 3.3 (grandfathered overlaps excepted); today `update.js:248-249` puts platform routes first (catch-all excepted); no proof, S |
| Same | **Collecting credentials with a lookalike form** on an unclaimed address, using the interpreter's `password` control (`tenant-ui.js:15-16`; `UiControl::Password`, `model-core/src/types.rs:10792-10794`) or a `text` control | Structural (`isolation-aws.md` 3.1): no manage credential can be typed (manage needs a passkey bound to the manage origin, C2, G2-G3), and every manage credential is a qualifying, attested one (G2, owner decision 10); sign-in pages only on `M_t` (`site-as-data.md` 5.1). Refusing credential controls on `manage` screens (`site-as-data.md` 5.1 rule 3) bounds who can be asked on `M_t`; it does nothing against a lookalike on `S_t` | Not held today: every sign-in method yields the same session (`signin/mod.rs:3-7`, `:294`). Residual: a site-member password for that tenant, and the same password if the person reused it at another tenant (accounts appear tenant-scoped, `signin/mod.rs:121`; not fully verified). Route precedence does nothing here |
| Tenant JavaScript | Acting as the platform or another tenant | Backend host resolution and surface gate (T7); gateway kernel (origin and CSRF, plane) as defence in depth; origin separation; kernel authorization | Kernel **L1**; gateway T1-T8 (S-M, 5.3); origins reviewable (`tenant-code.md`, `isolation-aws.md`) |
| Tenant JavaScript | Reading its own members' data and sending it out | None by design | Product terms (4.4) |
| Member of tenant A | Reading tenant B's records, definitions or notices | Tenant from host and session (gateway); kernel reads under `ctx.tenant` | The model's read takes one tenant's state (`Main.lean:941`); the Rust `read` takes the whole `State` with a context (`kernel/src/read.rs:157-161`), so confinement there rests on the read differential, the storage conformance test `tenants_are_isolated` (`storage-api/src/conformance.rs:473`) and `a_session_of_one_tenant_is_nobody_on_another` (`backend/tests/service.rs:754`). `step_isolated` is a write property and is not cited here. Host-to-tenant: gateway T1, not yet modelled |
| Member of tenant A | Learning hidden state of their own tenant through paging, refusals and metadata: hidden records near V's page ends, hidden density at the bound, a type's size past 10,000, tenant-wide write, schema-change and segment-event volume | D-8703 in the kernel; drop `revision`, `schema_version` and segment `position` from site replies, manifests and notices (D2, 3.4) | Leaks today through channels 1-6 and 9 of 3.4. Residual by decision: per-record `version` and `updated_at` (channel 7); budget refusals, which depend on other principals' reads and on reads' elapsed time (channel 10); a withdrawn anonymous part for up to 300 s (channel 11) |
| A reader of the documentation | Taking a model theorem, or a definitional one, for a guarantee | Labels, pins, definitional detector | Section 2 "Kind" and "Pinned" columns; 5.6 |

## 7. Theorems and tests to add, in order

| # | Item (and link) | Owner | Difficulty | Why this order |
|---|---|---|---|---|
| 1 | Host to tenant and origin kind (backend resolution, T7; gateway T1, T4), origin and CSRF (T2, symbolic MAC, no axiom), surface admission with its method, qualification (per-request standing), account-scope and `staff` dimensions (3.3; `isolation-aws.md` G2, G3, G17, G18), capped roles on the site surface (3.3, `tenant-code.md` section 5 property 7); executable models and line differentials | Backend gate, gateway kernel | S-M | Precondition of every kernel guarantee; small pure functions; today tests only |
| 2 | Disclosure: (b) perturbation test with D1 and the known-leak suite (3.4 data shapes), now; (c) the single-snapshot title fix; (d) drop `revision`, `schema_version` and segment `position` from site replies, manifests and notices, `Notice::Interface` on the site, latest-request-wins for manifests, before or with the anonymous reply cache (C1); (a) implement D-8703 in the kernel and in `Strata.Reads` and restate `redaction` over `Strata.Reads`. **(a) is gated on an owner decision: accepting D-8703 (open question 2)**, which is "Proposed, not yet accepted"; (b)-(d) do not wait for it. D2 becomes the oracle only after (a) and (d) | Kernel, Lean read model, backend, substrate, BFF, frontend kernel | M (a), S each (b-d) | Today's kernel fails non-interference (3.4); the test is the only near-term evidence past the read |
| 3 | Contrast per 3.5: lo/hi tables, per-pair minima, membership shortfalls and orientation, `checkThemeB_sound`, tables by Option A or B, the exhaustive WCAG test; kernel check differential-tested | Backend kernel | S-M | Fixes a present mismatch; prerequisite for tenant-chosen colours |
| 4 | Dom: list equality, the `safeUrl` corpus test, narrow `sitePath` in specc's emitter; "two content theorems" (`text_is_only_text` is definitional) | Frontend, spec compiler | S | Makes the closest tenant-facing proof true of the code |
| 5 | Pins and the definitional detector (5.6); `fe-020..fe-023` off `checked` (finding 6) | Gate, specification | S | Stops definitional and empty requirements counting as Proven or checked |
| 6 | Notice safety per record over `notice_with`, differential-tested | Substrate | S-M | Small; replaces the tenant-level `frames_readable` as the cited bound |
| 7 | R1-R3 of 3.3 over the `site-as-data.md` 5.3-5.4 resolver (`substrate::route` and `web/src/kernel/route.js`), with same-count overlap refusal in the kernel; differential over `tests/routes/corpus.json` | Substrate, frontend, kernel | S | Small; not a phishing control. Waits for the 5.3 matcher |
| 8 | Composition check and orphaning on concrete types, with content-bearing statements, in the executable model and DRT | Kernel | M | When site-as-data's composition lands |
| 9 | Admin audiences with `dflt` derived from grant rules; strengthen `admin_needs_role` | Kernel, substrate | M | Needs 8 |
| 10 | Upgrade never blank, interpreter totality (property test first) | Frontend | M | Needs trace validation (5.4) |
| 11 | H1-H3 for definition rollback (over the concrete check, composing with `orphan_*`); P1 for tenant-code releases (3.3) | Kernel, backend | M | Needs `ui-replace` and the definition history (`site-as-data.md` 8.2), and the release store (`tenant-code.md` 4.6) |
| 12 | Substrate executable model (5.2) | Substrate | L | Turns the perturbation test into a proof of `f` |
| 13 | Live definition liveness | System, frontend | L | A reload recovers |

Seeding gets tests, not theorems (`seeding.md`).

## 8. Trade-offs

- **Model-first versus code-first.** Lean for designs before code catches design errors cheaply
  (`docs/design-system.md:2240-2372`) but produces theorems nobody can cite as guarantees. Kept for
  design; a link is required before a theorem is quoted outward.
- **Scoping disclosure to fresh, admitted replies.** Modelling the budget pool and the caches as
  inputs would make other principals' traffic part of what V is said to observe, and the statement
  would say little. Scoping D1 and D2 to fresh, admitted replies keeps them per-request functions of
  state; the caches get an exactness obligation (C1) and throttling stays a named channel.
- **D1 versus D2.** D1 is what the code does, with every channel in the statement, and so weak that
  it protects only hidden field values. D2 needs D-8703 in the kernel (M; reads that page past many
  hidden records cost more store work) and small reply, manifest and notice changes (S). It keeps
  per-record `version` and `updated_at` as a named channel because the version is the write
  concurrency token.
- **Integer luminance.** Rounding conservatively rejects a few pairs that pass the real test (none of
  the shipped ones). The gain is a check whose soundness for every channel value inside the certified
  intervals is a Lean theorem; that the intervals enclose WCAG's transfer function is proved up to a
  reviewed monotonicity step (Option A) or tested exhaustively (Option B), and the constants are
  checked against WCAG's formula by test either way.
- **A second pure crate.** The gateway kernel adds a crate and a purity scan entry. Rejected
  alternative: substrate as the one BFF kernel, which would couple six crates to browser policy and
  hide the edge decisions under "shell".
- **Trace validation for the frontend kernel.** It covers only generated inputs, but runs the code
  that ships, today.
- **Perturbation tests for disclosure.** They cover the whole path on generated worlds; a substrate
  model would cover all inputs of `f` but not the shell.

## 9. Open questions

1. Closed (owner decision 11, 2026-11-28): substrate for page content, `crates/gateway-kernel` for
   edge security (3.2).
2. **Owner decision needed, gates item 2(a) of 7.** Accept D-8703 (currently "Proposed, not yet accepted", `intent.jsonc:1919-1925`), and the
   site reply changes of D2 (no `revision` or `schema_version` on the site)? And accept per-record
   `version`/`updated_at` as a permanent named channel (3.4, channel 7)?
3. Option A or B for the contrast tables (3.5)? A is worth one day's attempt.
4. Does the owner accept "Proven (model)" as a public label, or only **L1**-linked theorems?
5. Should requirements whose only theorems are flagged shallow be shown as "Definitional" in
   `docs/verification.md` immediately?
6. Are platform accounts strictly per tenant, so that a site-member password phished on one tenant
   opens nothing elsewhere unless the person reused it? (`isolation-aws.md` C3 assumes so.)
7. Closed (round 2): view cursors and page ends are **not** functions of visible rows today
   (`query_plan.rs:1863-1880`; D-8703; `docs/verification.md:1238`); 3.4 channels 1-2.
8. The obligation and assumption texts in `obligations.rs:110-117` and `docs/verification.md:209-210`
   predate the read differential and the query, constraint, workflow and event modules, and
   `fe-020..fe-023` claim `checked` with nothing behind them (finding 6): fix them with this work or
   separately?
9. Do read replicas, if introduced, serve a manifest request from a snapshot older than one the page
   has seen? Latest-request-wins (3.4, channel 6) assumes not.
10. Owner: should budget refusals be covered by D2 (3.4, channel 10)? That needs the time quota
    charged from the schema and request, as `query_budget.rs:11-12` already claims of the whole charge,
    instead of from elapsed time; refusals would still depend on other principals' reads in the pool.

## Review log

| Round | Finding | Severity | Resolution |
|---|---|---|---|
| 1 | B-F1 reads are in L1 | major | Accepted, verified (`Main.lean:11`, `lean_diff.rs:288-369`, `:3992-4006`, 351 fixture reads). Corrected in 0, 2, 3.1, 4.2, 6, 7; old Q6 removed; gap relocated to view assembly, `project`, BFF, browser |
| 1 | B-F2 `step_isolated` scope | major | Accepted (`Proofs.lean:41-47`, `obligations.rs:81`, `:93`). Not cited for reads; read confinement row rewritten; 0 and 4.4 qualified |
| 1 | B-F3 disclosure vs `revision`, two-call page | major | Accepted (`project.rs:847-848`, `ops.rs:963`, `routes.rs:3299-3313`). New 3.4: D1 true modulo named metadata, D2 after a contract change; one-snapshot rule in 3.2 |
| 1 | B-F4 ownership | major | Accepted: substrate for content, `crates/gateway-kernel` for edge security, recommended, owner to confirm (3.2); gateway items first in 7 |
| 1 | B-F5 contrast not conservative | major | Accepted. New 3.5: lo/hi tables, exact weights, orientation per pair, rational theorem; owner moved to the kernel per `site-as-data.md` 6.2 |
| 1 | B-F6 definitional theorems | major | Accepted. "Kind" column; not quoted as guarantees; definitional detector proposed (5.6); section 1 states what Witness and Broken do not catch |
| 1 | B-F7 route precedence vs password | major | Accepted (`tenant-ui.js:15-16`, `types.rs:10792`). Precedence renamed anti-shadowing; new credential row pointing to `isolation-aws.md`'s structural control |
| 1 | B-F8 `admin_needs_role` | minor | Accepted; conclusion and `dflt` derivation in 3.3, 6, 7 |
| 1 | B-F9 notice safety | minor | Accepted; per-record statement over `notice_with`, S-M; `frames_readable` marked L0 |
| 1 | B-F10 unpinned theorems | minor | Accepted; "Pinned" column, list in 1, item 5 of 7 |
| 1 | B-F11 Dom transfer | minor | Accepted, and extended: `sitePath('/.//evil.com')` returns `//evil.com` (checked with bun); corpus test and narrowing in 4.2, 5.5, 7 |
| 1 | B-F12 stale model scope | minor | Accepted; scope from `lean/Strata.lean` imports; both stale texts named; Q8 |
| 1 | B-F13 substrate L1 sizing | minor | Accepted; sized L (5.2), perturbation test named as the near-term evidence |
| 2 | F1 D1 false today (paging, bound cursor, 10,000 refusals, ledger) | blocker | Accepted, verified (`query_plan.rs:93`, `:1812-1880`; `aggregates.rs:20-24`, `:485-495`; `ledger.rs:2166-2168`; D-8703 proposed, `intent.jsonc:1919-1925`; `verification.md:1238`). 3.4 rewritten: channel table 1-8; D1 restated with `Shape`, `Meta`, `Conf`, `Def`; D2 needs D-8703 in kernel and `Strata.Reads`; known-leak suite; Q7 closed; item 2 of 7 starts with D-8703 |
| 2 | F2 contrast theorem over a non-existent rational WCAG luminance | major | Accepted (no Mathlib, `lake-manifest.json`). `checkThemeB_sound` stated over `Nat` intervals for every channel assignment inside the tables; the fifth-power reading and the real point are named reviewed steps; WCAG constants tied by an exhaustive test; "real WCAG ratio" removed from 3.5 and 5.6 |
| 2 | F3 shortfall rule contradicts `site-as-data.md` 6.2 | major | Accepted, re-measured (100 waived, 60 not equal to base). Membership rule copied; floors as `29/10`, `13/5`, `14/5`; conclusion is the applicable minimum; waived pairs stated as not AA |
| 2 | F4 gateway machines "generated, L2"; T-ids; section number | major | Accepted (`bff-kernel.md` 3.6, 7.1). Hand-written pure steps with L1-style differential; T4 wording; T1-T8; 3.6 |
| 2 | F5 `statements.txt` as proof evidence | major | Accepted (`gate-evidence.mjs:601-604`, `lean-audit.mjs:46-49`, `spec-gate.mjs:499-519`). Header names the gate's lake build and audit, not re-run; axiom rule limited to `Verifies:` theorems (1) |
| 2 | F6 D2 leaves manifest, notice and row channels | major | Accepted, decided per channel (3.4 D2 table): `revision` dropped on the site (stamp rejected); manifest `schema_version` dropped, latest-request-wins ordering, `Notice::Interface` per `site-as-data.md` 8.1; per-row `version`/`updated_at` accepted and named (concurrency token, `transition.rs:884-899`); `Upsert` fires for hidden-field writes (verified, `subscribe.rs:470-477`); threat row narrowed |
| 2 | F7 "L1 (redaction included)" | major | Accepted (`Redaction.lean:111-121` vs `query_plan.rs:1845-1856`). Field redaction L1, non-interference L0 and false until D-8703, in 0, 2, 3.3, 3.4, 6 |
| 2 | F8 quotas L2 | minor | Accepted (`machines.rs:2345-2350`, `app.rs:171-173`, `outbox.rs`). 4.4 reworded; L2 row says the backend runs only the outbox |
| 2 | F9 snapshot fixes the reply, not the page | minor | Accepted. `compose(part_h, reply)` in 3.2; D1/D2 over replies, manifests, parts and notices |
| 2 | F10 more definitional theorems; detector prediction | minor | Accepted (`Dom.lean:329`, `Composition.lean:383-398`). Kind column; `simp_all` second attempt; predicted relabel DS-006 only, survivors near-definitional (DS-013 kept by `orphan_valid`). Round 3 correction: the claim that no `Verifies:` names `incremental_valid` was false; it verifies DS-004 |
| 2 | F11 `auditBroken` direct use only | minor | Accepted (`Audit.lean:55-57`); added to 1 |
| 2 | F12 `sitePath` wider, generated | minor | Accepted, re-run (`sp.mjs`): six variants; `form-action`, dev server without CSP, suspected `navigate` divergence; fix in specc (5.5, 7) |
| 2 | F13 `fe-020..fe-023` hand-off | minor | Accepted (`frontend.jsonc:46-49`); finding 6, item 5 of 7, Q8 |
| 2 | F14 L4 is also mechanical | minor | Accepted; section 0 names the codec, which nothing in production runs |
| 2 | F15 citation drift | minor | Accepted: `signin/mod.rs:3-7`, `:294`; `ui-tokens.mjs:172`, `:187`, `:189-192`; `statementProblems` `:607`, `spec-gate.mjs:515`; `Main.lean:313`; stale `formal-verification.md:298-303` noted in 1 |
| C | Passkey qualification and G17-G19 owed by `isolation-aws.md` 5 | major | Fixed: 3.2 item 2 and the 3.3 surface row gain the qualification dimension `capability x qualifying -> allowed`, the account-scope restriction (G18) and the `staff` table (G17); 4.3 adds attestation (A2, A2') and the organisational controls (G17 network half, G19) as reviewable; 4.4, 6 and the product wording qualified for option (c) |
| C | Authority split owed by `bff-kernel.md` 11 items 2 and 5 | major | Fixed: host to tenant, surface admission, sign-in method and qualification are backend authority (T7), the gateway kernel defence in depth; section 0, 3.2, 3.3 rows, 4.1, 5.3, 6 and item 1 of 7 updated; G4 named as the owner of "no tenant files under manage hosts" |
| C | Generated machines owed by `bff-kernel.md` 11 item 4 | minor | Fixed: 3.2, session copy and outage generated with L2 after step M; host list, socket and plans hand-written with an L1-style differential |
| C | Stale references | minor | Fixed: `bff-kernel.md` 3.5 and `:256-257` are 3.6; `site-as-data.md` 8.1 now states the manifest ordering (3.4 channel 6); the credential row cites `site-as-data.md` 5.1 rule 3 instead of the removed T7 lint; `tenant-code.md` line citation replaced by its section |
| C2 | Owner decision 10: every manage credential is option (a) of `isolation-aws.md` 3.3 | consistency | Applied: 3.2 item 2, 3.3 surface row (qualification is `surface x qualifying`, `manage` only when qualifying; tagging of qualifying capabilities dropped), 4.3 (A2' removed), 4.4 conditional and product wording, section 6 credential row; option (c) appears only as rejected |
| C2 | Owner decision 11: gateway-kernel split decided | consistency | Applied: 3.2 "Decided (owner decision 11, 2026-11-28)", `substrate::gateway` fallback not taken; open question 1 closed. Round 1 log row B-F4 kept as history |
| 3 | F1 segment notice `position` is a ninth channel | major | Accepted, verified (`subscribe.rs:292-298`, `:339-345`; `segments.rs:345-346`; no segment case in `update.js`). Channel 9 added; `segment_log_len` in `Meta` for D1; D2 drops `position` on the site (site socket refuses segment selectors under decision 5; latest-request-wins if one is moved); `Ledger.sequence` checked and not a channel (`ledger.rs:2163`); known-leak suite covers it |
| 3 | F2 D1/D2 over one state vs throttling and decision 12 caches | major | Accepted (`query_budget.rs:1-14`; `site-as-data.md` 3.7, 4). 3.4 now states outputs as `out(V, req, s, env)` and scopes D1/D2 to fresh, admitted replies with `now` equal; channel 10 (budget refusals) named and accepted, Q10 for covering it; channel 11 (caches) with obligation C1 (hit equals fresh reply), which requires `revision` off site replies first; perturbation test runs on fresh unlimited budgets with caches bypassed; warm-versus-cold test added (4.2) |
| 3 | F3 anti-shadowing contradicts 5.4 precedence; "at most one" trivial | major | Accepted (`site-as-data.md` 5.3 rule 5, 5.4). Restated as R1 (reserved prefixes), R2 (permutation independence for stamped routes), R3 (unique most-literal match, then yieldable platform, then not-found), grandfathered same-count overlaps named as the exception; a tenant screen taking a yieldable address is by design; section 6 row and item 7 updated |
| 3 | F4 rollback "exactly R0" vs orphaning in 8.2 | major | Accepted (`site-as-data.md` 8.2). Row split: H1-H3 for definition rollback (exact when no orphaning, R0 minus the listed elements otherwise, no change on refusal), P1 for tenant-code releases (`tenant-code.md` 4.6-4.7, pointer move); item 11 updated |
| 3 | F5 T2 needs an axiom | major | Accepted (`gate-evidence.mjs:545`, `:551-555`; `correspondence.rs:140-158`). 3.3, 5.3 and item 1: MAC symbolic, unforgeability a hypothesis of T2 (a field of the `Mac` structure) and a reviewed assumption (4.3), matching `bff-kernel.md` 7.1 as revised in its round 3 |
| 3 | F6 other theorems' axioms are gated by a cargo test | minor | Accepted, verified (`lean.rs:5070-5099`, `:5352-5357`; `correspondence.rs:33-44`, `:140-158`). Section 1 rewritten; inclusion of `strata-verification` in `cargo-test.txt` not traced |
| 3 | F7 Pinned column and round 2 log claim | minor | Accepted (`statements.txt:76-120`, `Verifies:` lines). Composition 12 pinned over DS-001..004, DS-013; Contrast DS-005, DS-006; Visibility 18 over DS-007..012, 014, 019, 020. Round 2 F10 row was wrong: `incremental_valid` verifies DS-004 (`Composition.lean:328`); 5.6 prediction now names DS-004 |
| 3 | F8 notice "before" vs post-event state | minor | Accepted (`subscribe.rs:383-386`, `:449-451`). Statement now over the post-event state, as the code does; kept, with the reason |
| 3 | F9 vacuous totality; `AUDIT_LEAN`; `decide` limits | minor | Accepted. Interpreter row states coverage (catalogue patterns, no error fallback); 5.6 gives the detector as an `AUDIT_LEAN` edit with `auditShallow`, the `parseAudit` field and the `evaluateEvidence` label; 3.5 names `decide +kernel` or per-`v` lemmas |
| 3 | F10 contrast margin 0.0296 | minor | Accepted. Metric defined (smallest ratio minus applicable minimum over accepted instances); 0.015 float and 0.0128 integer, as `site-as-data.md` 6.2; 0.0296 withdrawn |
| 3 | F11 channel 2 understated | minor | Accepted (`query_plan.rs:1859-1861`). Channel 2 is the candidate bound for every order (row count shows hidden density), id-order cursor a symptom |
| 3 | F12 citation drift | minor | Accepted: `Privacy.lean:20`, `ui-catalogue.jsonc:93-102` and `:103-106`, `System/Spec.lean:13` |
| 3 | Readiness 1-5 | readiness | 3.5 gives Lean signatures (`S`, `S_pos`, list-literal tables with `getD` and a length lemma, `Colour`, `Pair`, `Shortfall`, `applicable`, `lumLo`/`lumHi`, `checkThemeB`, `checkThemeB_sound` without `hK`); 3.4 gives `Obs`, `Shape`, `Meta`, `Conf`, `Def`, `Env` and `Out` as JSON shapes with a proposed harness location; known-leak suite at `crates/backend/tests/disclosure_known_leaks.rs` (proposed); items 7 and 11 concrete; detector as an `AUDIT_LEAN` change (5.6); item 2(a) marked as gated on the owner accepting D-8703 (Q2) |
| C3 | `isolation-aws.md` 9 round 3 item: per-request standing | consistency | Applied: 3.3 surface row is `surface x standing -> allowed` with `full`, `replace-only` (own passkey list, `enrol_replacement`, sign-out) and `none`, computed per request from the stored AAGUID and root key id against the loaded allow-list; 4.3 and 7 item 1 follow. Round C and C2 rows kept as history |
| C3 | `tenant-code.md` 9 item 3: property 7 and spec rows | consistency | Applied: new 3.3 row "Capped roles on the site surface" (Lean over `rolesOf`, the single-path property tested, not proved); 4.4 bullet scoping NG-3, D-FE-14, gwy-250/251/253/257, with gwy-250 unmet on platform pages today; 7 item 1 includes capped roles |
| C3 | `site-as-data.md` item: C1 footprint and feed bound | consistency | Applied: 3.4 channel 11 names the full read footprint (`DependencyGraph::of`) and the 2 s feed bound |
