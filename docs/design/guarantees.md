# Guarantees: what the proofs can honestly say about site as data and tenant code

Status: design (ST-30), revised after review round 1. Companion to `site-as-data.md`, `tenant-code.md`,
`seeding.md`, `bff-kernel.md` and `isolation-aws.md`, which own the designs this document reasons
about. This document owns one question: for each piece of those designs, what can be proved, what
can only be tested, what can only be reviewed, and how a proof stays attached to the code that runs.

Everything under "today" cites a file and line read for this document (checkout `d4b49524`). The
Lean build was not re-run for this document; the evidence that the proofs check is the gate's audit
output (`lean/statements.txt`, written by `scripts/lean-audit.mjs --write`) and the gate's own
checks, described in section 1.

## 0. The short answer

- Strata's Lean proofs are about **models**. None of them is a proof about the Rust or the
  JavaScript that runs. `docs/verification.md:6-12` defines **Proven** as "machine-checked in Lean 4
  for the abstract model ... does not mean that the Rust kernel has the property". The compiled-Lean
  kernel is a spike that reverses bytes (`crates/lean-kernel-ffi/lean/StrataFfi.lean:1-15`), and no
  crate but the spike's own depends on it (only `Cargo.toml:37` names it).
- Only the **backend kernel** has a mechanical link between its Lean model and its code: committed
  scenarios and a random differential. It covers the kernel's **writes** (22 intent kinds,
  `crates/verification/src/lean_diff.rs:32-55`) **and its reads**: records, named queries, search,
  aggregates, settings and ledger balances are a separate `read` line kind (`lean/Main.lean:11`,
  parsers at `:311`, `:792-849`), rendered by `lean_diff.rs:288-369`, inserted into every random case
  by `generate_reads` (`:3992-4006`, run at `correspondence.rs:346-351`), and present 351 times in the
  committed `lean/fixtures/scenarios.txt` (205 query, 43 records, 34 aggregate, 30 search, 20
  setting, 19 ledger). What is **outside** that link is everything after the kernel's read answer:
  the backend's view assembly (`crates/backend/src/ops.rs`), substrate's `project`, the BFF's
  `view_model`, and the browser. Everything in `lean/Strata/UI`, `Browser`, `Client` and `System` is
  connected to code by review only, and several of those models describe designs that are not built.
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
  which surface it may reach. Those are gateway decisions (section 3.2), today untested by any
  model, and they in turn rest on an origin boundary enforced by browsers, which is an assumption to
  review, not a theorem (section 4).

## 1. How a proof is connected to code in this repository

The repository uses six kinds of link. Every claim below is labelled with one.

| Link | What it is | Where |
|---|---|---|
| **L0 model only** | A Lean model and its theorems; the code it describes is related by prose and review | most of `lean/Strata/UI`, `Browser`, `Client`, `System` |
| **L1 Lean-to-Rust differential** | The Lean model is executable (`lake exe strata_model`); the Rust kernel and the model run the same scenarios and every outcome line, read answer and final state must match | `crates/verification/tests/correspondence.rs:110` (`the_lean_model_agrees_with_the_kernel`), `:340` (random sequences), `lean/fixtures/scenarios.txt`, `expected.txt`; the DRT run of 51,000 scenarios with 0 disagreements (`docs/formal-verification.md:329-334`) |
| **L2 spec-to-generated differential** | Generated machines (Rust in `crates/model/machines`, JS in `web/src/generated/client-*-flow-impl.js`) are stepped through Exegra's traces of the specification's scenarios | `crates/spec-compiler/tests/strata_differential.rs:1-8`, `crates/system-differential/src/lib.rs:1-9` |
| **L3 generated-to-hand-written differential** | The hand-written kernel against the functions specc generates from the specification | `crates/kernel/tests/generated_differential.rs:1-6` |
| **L4 byte fixtures** | Lean proves a codec lawful and evaluates fixtures; Rust asserts the same bytes | `lean/Strata/Codec/Fixtures.lean`, `crates/lean-kernel-ffi/src/codec.rs` (`docs/formal-verification.md:344-452`) |
| **L5 mirrored by comment** | The same constants written in Lean and in code, with a comment saying so, and no test comparing them | `lean/Strata/Client/Dom.lean:60-87` and `web/src/components/dom.js:14` |

What the gate enforces on the Lean side, whatever the link:

- A theorem counts for a requirement only with a `Verifies:` line, a built module and no `sorry`
  (`scripts/gate-evidence.mjs:1-11`). Only `propext`, `Classical.choice` and `Quot.sound` are allowed
  (`:545`), and words that let a proof skip the kernel (`native_decide`, `axiom`, `implemented_by`,
  `extern`, `opaque`, `partial`, macros and notation) are refused anywhere under `lean/Strata`
  (`:551-555`).
- `lean/Audit.lean` is generated (`scripts/lean-audit.mjs:1-4`); Lean itself finds the `Verifies:`
  declarations and prints each statement and a hash of every Strata definition it rests on.
  `lean/statements.txt` pins those (`gate-evidence.mjs:601-604`), so a change to a definition a
  theorem uses shows up as a diff of what the theorem claims. A theorem with no `Verifies:` line is
  not pinned: of the theorems this document relies on, `held_is_own`, `protocol_refines`,
  `frames_readable`, `stepX_refines`, `writeSettingT_ok_auth`, the `SchemaChange*` theorems and
  `text_is_only_text` are not (`cut -f1 lean/statements.txt` has 123 names and none in
  `Strata.Browser` or `Strata.System`).
- For `SCL-` requirements a theorem must also name a `Witness:` (its hypotheses hold of one concrete
  case) and a `Broken:` variant (`gate-evidence.mjs:561`; `lean/Audit.lean`, `auditWitness`,
  `auditBroken`). These catch unsatisfiable hypotheses. They do **not** catch a theorem that merely
  restates its definitions: a witness of `check_iff` exists trivially, `auditBroken` accepts any
  negation that shares one Strata constant with the theorem (`Audit.lean:54-60`), and the "trivial"
  detector flags only a statement that is literally `True` (`gate-evidence.mjs:481`). Section 5.6
  proposes a detector for restatements.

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
| `Query/Plan`, `Redaction`, `Projection`, `Summary` | Pages concatenate to the scan; sound plans give the scan's rows; a read is a function of the reader's observable set (`redaction`, SCL-008); a hidden filter leaks (`hidden_filter_leaks`) | content | yes (SCL-) | A model of the contract, "not of `Strata.Reads`' executable planner" (`Query/Plan.lean:31-33`) | **L0** for the planner; the kernel's read answers themselves are **L1** |
| `UI/Composition.lean` | `check_iff` (`:137`): the check equals `Valid`; `checked_bindings_resolve` (`:145`); refinement ends publishable; `incremental_valid` (`:329`); `orphan_valid` (`:374`), `orphan_removes_only_failing` (`:383`), `orphan_keeps_valid` (`:393`); `unguarded_removal_breaks` (`:355`) | `check_iff`: **definitional** (`unfold check Valid; simp [List.all_eq_true]`, `:137-140`). `checked_bindings_resolve`: near-definitional. `orphan_valid`: near-definitional (`orphan` is "filter by the check", `:362-363`; the content is that ids stay distinct). `incremental_valid`, `unguarded_removal_breaks`: content | DS-001, DS-013 | `has` and `accepts` are free parameters, so what "resolves" means is unconstrained; props beyond `accepts`, nested containers and overlays other than dropping are not modelled (`:44-45`) | **L0**, design **not built** (no `placeholder` or `orphan` in `crates/kernel/src`, `crates/substrate/src`; screens declare a layout and sections, `web/src/kernel/compose.js:7-8`) |
| `UI/Visibility.lean` | `render_sound` (`:174`); a hidden node leaves no trace; `admin_needs_role` (`:406`); first-match variants; narrowing equals rendering | content, but `admin_needs_role` concludes only `HoldsRole dflt v` (`:306`: some role other than `pub` and `dflt`), not "a role the admin audience names" as its docstring says (`:403-405`), and `dflt` is a free parameter | DS-011 | Audiences abstract; grants a list | **L0**, design **not built** |
| `UI/Contrast.lean` | `onColour_meets_aa` (`:45`); `checkTheme_iff` (`:80`) | `onColour_meets_aa`: content. `checkTheme_iff`: **definitional** (`simp [List.all_eq_true]`, `:80-82`) | DS-006 | One luminance per token, one threshold 4.5; claims the implementation rounds conservatively (`:9-14`) | **L0**, and the code differs (finding 1) |
| `UI/Loop.lean` | Draft steps frame the tenant; preview within the viewer; no stale draft write; approval applies exactly the held diff; staged upgrades invisible until the last stage | content | partly | One live state; classification a hypothesis (`Loop.lean:24-27`) | **L0**; implementation tests are backlog (WG-5464..5472, `docs/workgraph/tasks.md` export of 2026-11-26) |
| `Browser/Session.lean`, `Page.lean` | For reachable states of `Allowed`: `held_is_own` (`:847`), a visitor sees no guarded page (`:874`), a person change drops the model (`:885`) | content | no | Slices 1-2 and parts of 3-13 (`docs/formal-verification.md:887-904`) | **L0**; no test runs `update.js` against it. It found a real bug by review (WG-5663) |
| `Client/Dom.lean` | The render creates only allowed element kinds, sets no handler, `style`, `srcdoc` or `formaction`, and sets URL attributes only to accepted values (`:308`, `:319`, `:329`) | content | two of three (`text_is_only_text` no) | Trusts the DOM APIs, CSP, Trusted Types and the adapter (`:24-27`) | **L5**, and the JS filter is wider than the model (finding 4) |
| `Client/Cache`, `Privacy`, `Queue`, `Drafts` | Cache coherence; one principal's data never opens for another; sign-out erases; queue at most once | content | partly | Privacy excludes "code running in the origin while the person is signed in" (`Privacy.lean:22-23`) | **L0** |
| `System/Spec`, `Protocol`, `Liveness` | `protocol_refines` (`:1523`); `frames_readable` (`:1584-1589`): a frame only for a committed event whose principal `K.readable e.post p`, a tenant-level predicate over an abstract `K` with static subscriptions; eventual reply and publication | content | no | The BFF "forwards ... and relays the backend's reply" (`Protocol.lean:9-10`); no host name; sessions static | **L0** |

Findings that matter for this design:

1. **The contrast model and the contrast code disagree.** `scripts/ui-tokens.mjs` computes luminance
   in floating point (`:61-67`), compares with each pair's own minimum (`:177-187`; 4.5 text, 3
   non-text, `specifications/ui-catalogue.jsonc:92-95`) and lets named pairs fall to a floor
   (`acceptedShortfalls`, `:164-170`, applied at `ui-tokens.mjs:188-193`). The model has one
   threshold, no waivers, and one luminance per token. Section 3.5 gives a scheme that is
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
   `sameSitePath` (which `Dom.lean:110-114` admits). Checked for this revision with bun:
   `new URL('/.//evil.com', o).pathname` is `//evil.com` with `origin === o`, so `sitePath` returns a
   protocol-relative address that the model's `sameSitePath` refuses. Today that is not an escape:
   the CSP's `img-src 'self'` (`routes.rs:2610`) blocks it for `src`, an `href` to another site is
   allowed anyway by the `https:` branch, and the sign-in `next` (`forms.js:308`, `sameSite`) reaches
   `history.pushState` (`main.js:95-96`), which refuses a cross-origin URL. It is exactly the kind of
   gap a list-equality test would miss. `value`, `checked` and `selected` are set as properties
   (`dom.js:97-102`, `:130`, `:144`), outside the model's `Op`; the JS scheme test is case-insensitive, the model's
   is not.
5. **The frontend kernel's purity is by convention.** Kernel and substrate are scanned
   (`crates/verification/tests/purity.rs`); `web/src/kernel` is not.

## 3. The kernels, and where proofs attach

### 3.1 What exists, and what is proposed

| Kernel | Code | Pure? | Lean today |
|---|---|---|---|
| Backend kernel | `crates/kernel` (`transition`, `read`, `needs`, `apply_delta`) | Yes, scanned | Model + executable refinement + **L1** for writes and reads |
| Substrate | `crates/substrate` ("Pure interpreters over kernel data", `lib.rs:1`; bundle, project, markdown, theme, subscribe, ui, ...) | Yes, scanned | None |
| Frontend kernel | `web/src/kernel` (`update.js:1` "Pure: no fetch, no socket, no clock, no DOM") | By convention | `Browser/*`, `Client/*` (**L0**) |
| Generated machines | `crates/model/machines`; `web/src/generated/client-*-flow-impl.js` | Pure `step` | **L2** against Exegra |
| **Gateway kernel (proposed)** | `crates/gateway-kernel`, designed in `bff-kernel.md` sections 3-4 | Would be scanned (`bff-kernel.md` 3.4) | None; `bff-kernel.md` 7.1 states T1-T6 |

### 3.2 Ownership: page content in substrate, edge security in a gateway kernel

**Recommended, owner to confirm.** The first draft of this document named substrate the BFF kernel
and called the gateway's other decisions "shell". Review showed that wrong, and `bff-kernel.md` 3.5
reached the same conclusion. The split adopted here:

1. **Substrate keeps page content.** Every decision about what a served page or part contains is one
   substrate function `f` of (definition, kernel read result, viewer, host): projection, Markdown,
   theme derivation and precedence, titles, derived outputs, echoed parameters, UI parts. The BFF
   serialises the result and does nothing else to it.
2. **`crates/gateway-kernel` owns edge security decisions**: host to tenant and origin kind
   (site or manage, `site-as-data.md` 5.1, `tenant-code.md` 4.1), origin and CSRF checks, cookie
   attributes, session scope and surface admission, sign-in method per surface (`isolation-aws.md`
   G3), and WebSocket frame and connection limits. Its contract and placement are `bff-kernel.md`'s.

Why a separate crate rather than substrate. Substrate interprets kernel data; none of the edge
decisions does. Substrate is linked by `backend`, `protocol`, `storage-sqlite`, `corpus`,
`simulation` and `spec-compiler` (their `Cargo.toml`); browser policy there would couple all of them
to it. A separate crate lets a test forbid `backend` from depending on it (`bff-kernel.md:256-257`).
`substrate::gateway` with the same tests is the fallback if the owner prefers one crate.

Why the edge decisions rank high, not low. Every kernel guarantee is relative to `c.tenant`, and
which tenant that is, and which surface the request may reach, is decided before the kernel runs
(today in `crates/bff/src/routes.rs:188`, `visit`; `:249`, `origin_allowed`; `hosts.rs`). A wrong
answer there voids isolation however correct the kernel is. These are small pure functions over
finite inputs, the cheapest place in the system to get an **L1**-style link.

What has to move for the content rule to be true. Substrate does not hold every content decision
today: theme precedence (`routes.rs:1517-1522`), `echo_request`, `derive_outputs` and
`tenant_title`/`stated_title` (`:1526-1533`, `:3299`) are in the BFF. They move to substrate
(`bff-kernel.md` 3.5 agrees for `derive_outputs`, `echo_request`, `title_text`).

**One snapshot.** `f` must take the definition and the data from one kernel snapshot. Today the BFF
reads `/internal/view`, then `/internal/ui` for a tenant screen's title (`routes.rs:1490-1533`,
`:3301`); a publish between the two gives a page whose title comes from a newer definition than its
data. The fix: the backend's view reply carries the screen's stated title (or the manifest hash it
was built under) from the same snapshot, and substrate computes the title from it. Without this no
theorem about `f` is a statement about one state.

Consequences for the proofs:

1. The System protocol's BFF is refined twice: its forward step is allowed only when the gateway
   relation admits it, carrying the host's tenant (`bff-kernel.md` 7.1), and its reply step relays
   `f(reply)` with `f` a parameter, as `Kernel` already is (`System/Spec.lean:15`).
2. Theorems about `f` (disclosure, contrast, routing) and about the gateway (T1-T6) compose with
   `protocol_refines` without reasoning about the shell.
3. Each gets an executable Lean model and a line-by-line differential, by the kernel's method.

The generated machines cannot be either kernel: they are the backend's coordination flows, tied to
the specification through Exegra, not Lean. The gateway's three state machines (host list, session
copy, socket) are better generated the same way and get **L2** (`bff-kernel.md` 7.2).

### 3.3 Who owns each new piece, and what could be stated

Names of designs are those of the companion docs. Difficulty: **S** days, **M** one to three weeks
with its differential, **L** a new model layer.

| Piece | Owner | Theorem that could be stated | Basis today | Difficulty |
|---|---|---|---|---|
| Composition check | Backend kernel (`ui::problems`, `site-as-data.md` 3.4) | With `has` and `accepts` concrete functions of the schema and the block catalogue: "every block of an accepted composition is allowed in its slot, and every binding names a field the current schema defines with the shape the block's fingerprint records". Not `check_iff`, which says nothing beyond its definition | `Composition.lean`, abstract | M, once the composition exists in the kernel |
| Composition under schema change | Backend kernel | "After any accepted schema change, every stored composition is valid; orphaning removed exactly the failing blocks and kept every passing one" (`incremental_valid`, `orphan_removes_only_failing`, `orphan_keeps_valid`, over the concrete check; two-catalogue variant per `site-as-data.md` 3.5) | `Composition.lean` | M |
| The interpreter | Frontend kernel (`compose.js`) | "Every node of the page model is a catalogue pattern; the page model is a total function of (part, view model)" | none | M (model); totality testable now |
| Disclosure | Backend view assembly, substrate (`project`, `f`), BFF serialisation | D1 or D2 of section 3.4 | `Query/Redaction.lean` (`redaction`); kernel reads **L1** | S (test), L (substrate model, section 5.2) |
| Admin blocks | Backend kernel (grants), substrate (serving) | "An admin block is served to V only if V holds a role named in the enclosing strict audience, and no role in it is obtainable without an administrator's grant", with `dflt` derived from the kernel's grant rules and the derivation differential-tested | `admin_needs_role` (weaker, finding in section 2) | M |
| Token validation and contrast | Backend kernel, integer tables (`site-as-data.md` 6.2); the build check for presets uses the same tables | Section 3.5 | `Contrast.lean`, `ui-tokens.mjs` | S-M |
| Route precedence | Frontend kernel (`screenOf`, `update.js:247-253`; `matchTenantRoute`, `tenant-ui.js:142-170`), backend kernel (reserved prefixes and pattern uniqueness, `site-as-data.md` 5.2-5.3) | **Anti-shadowing**: "no tenant screen answers an address a reserved prefix or a non-catch-all platform route matches; every address resolves to at most one tenant screen, independent of manifest order". It is not a phishing control (section 6) | none | S |
| Live update of definitions | Substrate (`notice_with`), frontend kernel | Safety: "a notice about record r reaches V only if V could read r before or after the event, and carries only r's object, id and version" (per record, over `notice_with`, `subscribe.rs:388-460`; `admit`, `:359-381`, is object-level only). Liveness: "every page that stays connected eventually holds the current manifest hash" | `Notice` (`subscribe.rs:256-300`); `frames_readable` (tenant-level, **L0**) | Safety S-M, liveness L |
| Upgrade never blank | Frontend kernel (`acceptManifest`, `held`, `tenant-ui.js:46-67`) | "A tenant screen listed before an upgrade whose part was held has a part to draw until its replacement arrives; a new screen shows the loading page" | none | M |
| Host to tenant, origin kind | Gateway kernel | T1 of `bff-kernel.md` 7.1 (tenant only from host); "no platform or manage host maps to tenant-supplied assets" (T4) | none | S |
| Origin, CSRF, cookies | Gateway kernel | T2 (origin binding, CSRF token over the site) | `origin_allowed` (`routes.rs:249`), tests only | S-M |
| Surface admission and sign-in method | Gateway kernel, backend gate | `tenant-code.md` section 5 items 1, 2, 5; the method dimension `method x surface -> allowed` (`isolation-aws.md` section 5): only the passkey method lists `manage` | none (`signin/mod.rs:75-81` makes one session for every method) | S model; security is in the tagging, reviewed |
| Socket limits | Gateway kernel (`ws_step`) | T5 (frame size, queue bound, per-session cap) | `relay.rs`, tests | S-M |
| Releases and rollback | Backend kernel | "Publishing R serves the content with R's hash; rolling back to R0 serves exactly R0's content" | `UI/Loop.lean` (`approve_applies_held`), `Evolution` (`project_migrate`) | M |
| Seeding determinism | Backend shell over the kernel (`seed.rs:1-5`) | No theorem adds weight (`obligations.rs:97-104` says so of `step_deterministic`); the test `installing_the_same_bundles_into_an_empty_store_gives_the_same_state` (`crates/backend/tests/service.rs:1012`) | test | S |

### 3.4 Disclosure, stated so that it is true

The first draft proposed "two tenant states that agree on everything V may read give V
byte-identical view replies". That is false today:

- Every view model carries `revision` and `schema_version` (`crates/substrate/src/project.rs:847-848`),
  and so does every aggregate (`:584-585`). The view's `revision` starts as `tenant.revision`
  (`crates/backend/src/ops.rs:963`); the aggregate's is `tenant.revision` (`crates/kernel/src/aggregates.rs:658`).
  Any write advances it, including one to a record V cannot read. A test that compares bytes fails
  on its first run; one that exempts `revision` silently accepts a channel through which V learns how
  many hidden writes happened, and roughly when. `schema_version` does the same for schema changes.
- A tenant screen's page comes from two backend calls (section 3.2), so it is not a function of one
  state.
- `scanned` is counted after visibility (`aggregates.rs:507-571`), so it is not a leak (reviewer's
  check, re-read here).

Two statements, and which this design adopts:

**D1, true of today's code modulo the snapshot fix (not proved, testable now).** Let `Obs(V, s)` be
V's observable set in state `s` (the records and fields the kernel's read lets V see, as `redaction`
defines it), and let `M(s) = (revision, schema_version, definition)`, where the definition is public
structure today (every part goes to every visitor, `site-as-data.md` D1). If `Obs(V, s1) = Obs(V, s2)`
and `M(s1) = M(s2)`, V's view replies and page models in `s1` and `s2` are equal. This theorem names
its leak: `M` is part of the statement, so a reader sees that V learns the tenant-wide revision.

**D2, the target, needs a code change.** Replace `revision` in replies served to a site viewer with a
per-viewer stamp, the maximum `version` over the rows the reply contains (each row already carries
its `version`, so the stamp tells V nothing the rows do not), and replace `schema_version` with the
hash of the viewer's class part once `site-as-data.md` section 4 lands. Then `M` shrinks to the
definition as served to V's class, and D2 is "equal observable sets and equal served definitions
give equal replies". `revision` is part of the generated view contract today
(`web/src/generated/contracts.js:111`, `web/src/kernel/types.js:47`) but no frontend kernel code reads it
from a view reply (a search of `web/src/kernel` finds it only in `lab.js` and `settings.js`, which read
other replies); the reports page displays it (`web/src/views/reports.js:66`), which is a manage
screen. So the change is a contract edit plus the reports page, size S. Cursors (`next`) must be
checked to be functions of visible rows; not verified.

This document adopts **D2** as the theorem to state, and D1 as the perturbation test's oracle until
the change lands. The perturbation test (section 4.2) generates pairs of worlds that differ only
outside `Obs(V)`; under D1 it holds `revision` and `schema_version` equal by construction, under D2 it
lets them differ.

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
3. **Orientation per pair, decided by the test.** A pair `(a, b)` with minimum `n/d` (4.5 = 9/2,
   3 = 3/1) passes if `d·(lumLo a + 500) ≥ n·(lumHi b + 500)` or the same with `a` and `b` swapped.
   If the first holds, then `(La + 0.05)/(Lb + 0.05) ≥ (lumLo a + 500)/(lumHi b + 500) ≥ n/d`, whichever
   colour is truly lighter. No token needs a fixed role.
4. **Per-pair minima and shortfalls** as `site-as-data.md` 6.2 defines them: a shortfall applies only
   when both tokens equal the base preset's values.

The Lean statement, replacing `checkTheme_iff` as the cited theorem: with `L : τ → ℚ` the WCAG
luminance and hypotheses `lumLo t ≤ 10000·L t ≤ lumHi t` for every token, `checkThemeB lumLo lumHi pairs = true`
implies, for every `(a, b, n/d)` in `pairs`, that the rational WCAG ratio of `L a` and `L b` is at least
`n/d`. This is content: its right side is the real WCAG ratio over rationals, not the check restated.
The hypotheses are discharged by the tables:

- Option A (preferred if feasible): prove the tables in Lean. Above the linear segment
  `lin(v) = ((v/255 + 0.055)/1.055)^2.4`, and `2.4 = 12/5`, so `linLo[v]/S ≤ x^(12/5)` is the integer
  inequality `linLo[v]^5 · 269025^12 ≤ S^5 · (1000v + 14025)^12`; for `v ≤ 10` the function is
  `10v/32946`, exact. 512 such checks by `decide` rely on the Lean kernel's GMP-backed `Nat`
  arithmetic, not on `native_decide`. Feasibility (elaboration time) not verified.
- Option B: an exhaustive test of all 512 entries against the float formula with a one-unit margin
  each way, and the tables taken as trusted data in the theorem's hypotheses.

The kernel holds the tables as generated integer constants (`site-as-data.md` 6.2: no floats in the
kernel, `kernel/src/settings.rs:197-198`), so the same check runs at every `ChangeSchema` and in the
build check for presets, and the executable Lean model runs it for the differential.

## 4. Provable, testable, only reviewable

### 4.1 Provable (with the link that makes it a guarantee)

Pure decisions over finite, declared vocabularies: the composition check and orphaning, audience
selection, the contrast check of 3.5, route resolution, manifest and part handling, notice
admission per record, release selection by hash, and the gateway's host, origin, CSRF, surface and
socket decisions. Each becomes a guarantee about the running code only with an **L1** or **L4** link
(section 5). Until then the label is "Proven (model)" in the sense of `docs/verification.md:6-12`.

### 4.2 Testable, not provable

| Property | Test kind |
|---|---|
| Disclosure end to end through view assembly, `project`, the BFF and the browser | **Perturbation test** with D1 as oracle now, D2 after the change (3.4): two worlds that differ only outside `Obs(V)`; compare V's `/api/view` replies and page models. It is the only near-term evidence for disclosure past the kernel's read |
| Interpreter totality, old part over new data | Property test over generated parts and view models, including a held part paired with a reply whose shape changed |
| Seeding determinism and seeds at scale | Install twice, compare the store hash (`service.rs:1012`); generator purity (`seeding.md`); kernel invariants on the seeded state |
| Hot reload of definitions | Golden manifests and parts (`crates/substrate/tests/hot_reload_fixtures.rs:106`); browser test of an open page restyled without reload |
| Contrast tables | Option B of 3.5 if Option A is not feasible |
| Dom adapter and sinks | Existing: `web/test/no-sinks.test.js`, `dom-vocabulary.test.js`, `tests/e2e/xss-fuzz.spec.js`. Added: a corpus test that every value `safeUrl` returns satisfies the model's acceptance (it fails today on `/.//evil.com`, finding 4) |
| Frontend kernel purity | A source scan of `web/src/kernel` like `purity.rs` (does not exist) |

### 4.3 Only reviewable

- Same-origin policy, cookie scoping (`__Host-`, `HttpOnly`, `SameSite`), CSP and Trusted Types
  enforcement, `frame-ancestors`, WebAuthn's rpId and origin binding (`isolation-aws.md` 3.1).
- That DNS, TLS, CloudFront and the load balancers send a manage host only to the manage plane and
  never serve tenant bytes under it (`isolation-aws.md` 4.4, G4); that the host list the gateway
  kernel receives is the deployed one.
- The trusted computing base the repository names (`docs/formal-verification.md:182-193`).
- That a theorem's statement says what the requirement means. Pinning makes it reviewable; the
  definitional detector of 5.6 flags the worst case; neither reviews it.

### 4.4 What the proofs mean on a site with tenant JavaScript

On a page that runs tenant JavaScript:

- **Still meaningful**: the kernel's authorization, isolation and invariants for the writes and reads
  it models (**L1**), for policies of the modelled shape, because tenant code reaches data only
  through requests the platform authorizes as some principal. Sessions, storage and the socket path
  are covered by tests, not proofs (`obligations.rs:93`). `frames_readable` is an **L0** statement
  about a modelled socket, not a bound on the real one. Rate and write quotas apply (**L2**).
- **Void on that page**: `Client/Dom`, `Browser/*`, `Client/Privacy` (which excludes code in the
  origin, `Privacy.lean:22-23`), `UI/Visibility` as a statement about the screen
  (`tenant-code.md` section 5 agrees).
- **Conditional on the gateway and the origin boundary**: that a request from tenant code is
  attributed to the right tenant and surface (gateway kernel, T1, T4, surface admission), and that no
  platform credential is ever in reach of a tenant page (`isolation-aws.md` 3.1-3.2: the only manage
  credential is a WebAuthn assertion bound to the manage origin).

The honest product wording: "Whatever code a tenant ships, the platform's kernel decides every read
and write it makes, as the person using it, inside that tenant, and no credential that opens the
platform's management is ever typed or held where a tenant page can reach it. What that code shows
its own visitors is the tenant's responsibility."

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
   is the cheapest new **L1** in this list and protects the precondition of every kernel guarantee.
4. **Frontend kernel: trace validation.** Make `Browser/Session.lean`'s `Allowed` decidable, run
   `update.js` under bun on generated message sequences, and check each `(s, m, s', effects)` step.
5. **One source for shared constants (replace L5).** Generate Dom tags and attributes, contrast pairs,
   minima and tables, and the pattern catalogue for both Lean and code from one specification file.
   Until then, a test that parses `Dom.lean:60-87` and compares it with `ALLOWED_TAGS`/`ALLOWED_ATTRS`.
   List equality alone does not transfer the Dom theorems, because URLs are filtered elsewhere
   (finding 4): also either model `urlOk` as "`sitePath` returns non-null" with the URL parser trusted,
   or narrow `sitePath` to refuse a result that starts with `//` and then to `sameSitePath`.
6. **Pin, and flag restatements.**
   - A `Verifies:` line on every theorem this document cites (section 1 lists the unpinned ones).
   - `Witness:` and `Broken:` for every disclosure, authorization and gateway requirement (extend
     `WITNESS_PREFIXES`, `gate-evidence.mjs:561`).
   - **Definitional detector.** `lean/Audit.lean` gains `auditShallow`: for each `Verifies:`
     declaration, try to re-prove its statement with one fixed, heartbeat-bounded script (`intros`,
     `unfold` every Strata definition the statement names, `simp`). If it succeeds, the row is
     `shallow`, and the gate reports a requirement whose only theorems are shallow as
     "Definitional", not "Proven". It would flag `check_iff` and `checkTheme_iff` (whose proofs are
     exactly that script) and not `orphan_valid` or `incremental_valid`. It is a heuristic: it misses
     a restatement that needs one more lemma, and it flags an easy but meaningful theorem, which is
     why it relabels rather than refuses. The remedy for a flagged requirement is a statement against
     an independent specification (as 3.5's rational WCAG ratio) or an **L1** link.
7. **Byte fixtures (L4)** for anything that crosses a boundary by hash: manifests, parts, releases.

Rejected: proving the JavaScript or the Rust directly (the owner chose compiled Lean over Aeneas or
Verus, `docs/formal-verification.md:197-200`); treating a model theorem as a guarantee without a
differential, which is how finding 1 happened.

## 6. Threat model, by guarantee

| Attacker and capability | Threat | Control | Evidence or work |
|---|---|---|---|
| Tenant owner or agent writing definitions | A block bound to data its viewers may not read | Kernel binding check; reads under the viewer | Kernel read answers are **L1** (redaction included); past the read, the perturbation test (S) and D2 (3.4); binding check M |
| Same | Admin block shown to members | Strict audiences, `dflt` derived from grant rules | `admin_needs_role` (**L0**, weaker than its docstring); not built |
| Same | A definition that breaks after a schema change | Orphaning; held parts | `orphan_removes_only_failing`, `orphan_keeps_valid` (**L0**); `held` (`tenant-ui.js:54-66`), no property test |
| Same | Unreadable theme | Kernel contrast check (3.5) | Not enforced for tenant values today; preset check has waivers and floats (finding 1) |
| Same | Shadowing a platform route | Reserved prefixes and precedence (anti-shadowing) | `update.js:248-249` (catch-all excepted); no proof, S |
| Same | **Collecting credentials with a lookalike form** on an unclaimed address, using the interpreter's `password` control (`tenant-ui.js:15-16`; `UiControl::Password`, `model-core/src/types.rs:10792-10794`) or a `text` control | Structural (`isolation-aws.md` 3.1): no manage credential can be typed (manage needs a passkey bound to the manage origin, C2, G2-G3); sign-in pages only on `M_t` (`site-as-data.md` 5.1). Refusing `password` in tenant forms (`site-as-data.md` T7) is a lint, not a control | Not held today: every sign-in method yields the same session (`signin/mod.rs:75-81`). Residual: a site-member password for that tenant, and the same password if the person reused it at another tenant (accounts appear tenant-scoped, `signin/mod.rs:121`; not fully verified). Route precedence does nothing here |
| Tenant JavaScript | Acting as the platform or another tenant | Gateway kernel (tenant from host, surface admission, origin and CSRF), origin separation, kernel authorization | Kernel **L1**; gateway T1-T5 (S-M, 5.3); origins reviewable (`tenant-code.md`, `isolation-aws.md`) |
| Tenant JavaScript | Reading its own members' data and sending it out | None by design | Product terms (4.4) |
| Member of tenant A | Reading tenant B's records, definitions or notices | Tenant from host and session (gateway); kernel reads under `ctx.tenant` | The model's read takes one tenant's state (`Main.lean:941`); the Rust `read` takes the whole `State` with a context (`kernel/src/read.rs:157-161`), so confinement there rests on the read differential, the storage conformance test `tenants_are_isolated` (`storage-api/src/conformance.rs:473`) and `a_session_of_one_tenant_is_nobody_on_another` (`backend/tests/service.rs:754`). `step_isolated` is a write property and is not cited here. Host-to-tenant: gateway T1, not yet modelled |
| Member of tenant A | Learning the volume and timing of hidden writes | D2 (per-viewer stamp) | Leaks today through `revision` (3.4) |
| A reader of the documentation | Taking a model theorem, or a definitional one, for a guarantee | Labels, pins, definitional detector | Section 2 "Kind" and "Pinned" columns; 5.6 |

## 7. Theorems and tests to add, in order

| # | Item (and link) | Owner | Difficulty | Why this order |
|---|---|---|---|---|
| 1 | Gateway: host to tenant and origin kind (T1, T4), origin and CSRF (T2), surface and method admission; executable model and line differential | Gateway kernel | S-M | Precondition of every kernel guarantee; small pure functions; today tests only |
| 2 | Disclosure: perturbation test with D1 now; the single-snapshot title fix; the `revision` contract change, then D2 as the oracle | Backend, substrate, BFF | S each | The gap past the kernel's read; the test is the only near-term evidence |
| 3 | Contrast per 3.5: lo/hi tables, per-pair minima and orientation, rational theorem, tables by Option A or B; kernel check differential-tested | Backend kernel | S-M | Fixes a present mismatch; prerequisite for tenant-chosen colours |
| 4 | Dom: list equality, the `safeUrl` corpus test, narrow `sitePath`; pin `text_is_only_text`; "two pinned theorems" until then | Frontend | S | Makes the closest tenant-facing proof true of the code |
| 5 | Pins and the definitional detector (5.6) | Gate | S | Stops definitional theorems counting as Proven |
| 6 | Notice safety per record over `notice_with`, differential-tested | Substrate | S-M | Small; replaces the tenant-level `frames_readable` as the cited bound |
| 7 | Route anti-shadowing and order independence, with pattern uniqueness in the kernel | Frontend, kernel | S | Small; not a phishing control |
| 8 | Composition check and orphaning on concrete types, with content-bearing statements, in the executable model and DRT | Kernel | M | When site-as-data's composition lands |
| 9 | Admin audiences with `dflt` derived from grant rules; strengthen `admin_needs_role` | Kernel, substrate | M | Needs 8 |
| 10 | Upgrade never blank, interpreter totality (property test first) | Frontend | M | Needs trace validation (5.4) |
| 11 | Releases and rollback by hash | Kernel | M | Needs the release model |
| 12 | Substrate executable model (5.2) | Substrate | L | Turns the perturbation test into a proof of `f` |
| 13 | Live definition liveness | System, frontend | L | A reload recovers |

Seeding gets tests, not theorems (`seeding.md`).

## 8. Trade-offs

- **Model-first versus code-first.** Lean for designs before code catches design errors cheaply
  (`docs/design-system.md:2240-2372`) but produces theorems nobody can cite as guarantees. Kept for
  design; a link is required before a theorem is quoted outward.
- **D1 versus D2.** D1 is true now and honest about its leak; D2 needs a contract change but removes a
  real covert channel. The change is small because no frontend kernel code reads `revision` from a view.
- **Integer luminance.** Rounding conservatively rejects a few pairs that pass the real test. The gain
  is a check whose soundness is a theorem against the rational WCAG ratio, with the transfer function
  either proved (Option A) or tested exhaustively (Option B).
- **A second pure crate.** The gateway kernel adds a crate and a purity scan entry. Rejected
  alternative: substrate as the one BFF kernel, which would couple six crates to browser policy and
  hide the edge decisions under "shell".
- **Trace validation for the frontend kernel.** It covers only generated inputs, but runs the code
  that ships, today.
- **Perturbation tests for disclosure.** They cover the whole path on generated worlds; a substrate
  model would cover all inputs of `f` but not the shell.

## 9. Open questions

1. Owner: confirm the split of 3.2 (substrate for page content, `crates/gateway-kernel` for edge
   security), or choose the `substrate::gateway` fallback.
2. Is the `revision` contract change of D2 acceptable now, and is `schema_version` acceptable in `M`
   until class parts land?
3. Option A or B for the contrast tables (3.5)? A is worth one day's attempt.
4. Does the owner accept "Proven (model)" as a public label, or only **L1**-linked theorems?
5. Should requirements whose only theorems are flagged shallow be shown as "Definitional" in
   `docs/verification.md` immediately?
6. Are platform accounts strictly per tenant, so that a site-member password phished on one tenant
   opens nothing elsewhere unless the person reused it? (`isolation-aws.md` C3 assumes so.)
7. Are view cursors functions of visible rows only (3.4)?
8. The obligation and assumption texts in `obligations.rs:110-117` and `docs/verification.md:209-210`
   predate the read differential and the query, constraint, workflow and event modules: update them
   with this work or separately?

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
