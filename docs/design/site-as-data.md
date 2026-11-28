# The entire site as data (data tier, no tenant code)

Workgraph ST-27. Status: design, revised after review round 2, a consistency pass (round C) and the
owner's second batch of decisions of 2026-11-28 (round C2: budget pools, rule-set window, crate split),
then review round 3 (object surfaces, pooled budget numbers, cache footprint, preview scope, `frozen`,
planes as separate processes, data shapes, tests) and a final consistency pass (round C3). Nothing here is built unless it carries a citation.

This doc covers the tier where a tenant changes its whole site (content, structure, look, navigation)
by writing **data only**: no JavaScript, no CSS text, no HTML. Companion docs own the rest and are
referenced, not repeated: `tenant-code.md` (tenant JS/CSS, the site and manage origins, sessions,
surfaces), `isolation-aws.md` (physical separation and the structural answer to phishing),
`bff-kernel.md` (the gateway kernel and its generated edge table), `guarantees.md` (what is proved and
how a proof is tied to code), `seeding.md` (producing many sites).

It builds on `docs/design-system.md` ("Screens as compositions", "Tenant-arranged layouts", "Tokens and
themes", "Visibility", "Serving and caching"). That doc already designs templates, regions, widgets,
overlays, theme seeds and per-class serving. Little of it is built. This doc says what is, adopts its
serving model, extends it to the platform's public screens, chrome and theme, and fixes limits, rule
evolution and the security model.

"Kernel" means the backend kernel `crates/kernel`; "frontend kernel" is `web/src/kernel`.

## 1. Today

### 1.1 What is data and what is code

| Piece | Today | Evidence |
|---|---|---|
| Records (posts, authors, categories) | Tenant data, written through the kernel | `tenants/tidewater/tenant.json` `records`; `crates/backend/src/seed.rs` |
| Publication record (name, tagline, about, colophon, accent, paper) | Tenant data, one record per tenant | `tenants/_templates/publication.json:58-75` (`singleton`, `accent_token`, `paper_token`) |
| Settings, incl. the preset `ui_theme` | Tenant data | `crates/substrate/src/theme.rs:19-41` |
| Schema: objects, queries, **views** with routes and sections | Tenant data, changed by `ChangeSchema` | `publication.json:170` (`queries`), `:202-345` (`views`; `/login`, `/desk`, `/desk/new`, `/desk/edit/:slug`, `/desk/settings`, `/lab`, `/reports`, `/settings` at `:282-344`); `ViewDef` `crates/model-core/src/types.rs:5264-5337` |
| Product screens, forms, actions, live bindings, error messages | Tenant data: `ui-element`s in `tenant-schema.ui` | `crates/kernel/src/ui.rs:1-34`; `UiElement` `types.rs:10635-10648` |
| Manifest and parts of those | Derived by substrate, hash-named | `crates/substrate/src/ui.rs:1-27`, `definition` `:321-350`; served by `crates/backend/src/ui.rs:18-74` |
| Layout of a product screen | Code: four kinds; pattern and region per section chosen by data-dependent heuristics | `UiScreenKind` `types.rs:10678-10691`; `compose` `web/src/kernel/compose.js:676-750` |
| Pattern renderers | Code, **7** patterns: aggregate-bars, data-table, form, notification-list, record-detail, record-list, stat-tile | `web/src/views/patterns/index.js:5-35` |
| Platform screens (17 routes) | Code generated from the spec | `web/src/generated/routes.js:13-29` |
| Data of platform screens | A **tenant view chosen by path**: the screen's contract calls `/api/view?path=...`, the backend picks the tenant view with `match_route` (most literal segments wins). `viewName` is used only for titles | contract `read-sign-in-view` in `web/src/generated/contracts.js:275-288`; `crates/backend/src/ops.rs:877`; `crates/substrate/src/project.rs:20-52`; `crates/bff/src/routes.rs:2401-2410` (`screens::view_info`) |
| Page builders, renderers | Code | `web/src/kernel/page-builders.js:17-36`; `web/src/views/renderers.js:48-72` |
| Navigation | Code, from spec `navLabel/navOrder/...` | `web/src/generated/screens.js:49,101`; `web/src/kernel/view.js:100-102` |
| Header and footer | Code; site name and tagline are data, read from each view's `site` section | `web/src/views/shell.js:32-85`; `update.js:439,447` |
| Theme | Names from fixed lists; CSS generated per preset at build time; the BFF reads the preset from the page view's `site` section | `theme.rs:14-17`, `resolve` `:94-113`; `routes.rs:1503-1523`, `data-*` on `<html>` `:2450-2453`; `web/src/main.js:61-64` |
| Token catalogue, contrast pairs, accepted shortfalls | Platform data, build time only | `specifications/ui-catalogue.jsonc:8` (shape), `:92-107` (`contrastPairs`), `:108` (`themes`), `:164-172` (fieldnotes `acceptedShortfalls`: 8 pairs per scheme, floors 2.6-2.9), `:225-258` (paper and accent variants); `ui-catalogue.jsonc:2` names `scripts/ui-tokens.mjs` as the reader |
| Rich text | Constrained Markdown, parsed to blocks, never HTML | `crates/substrate/src/markdown.rs:1-16`; `MAX_SOURCE_BYTES` `:11` |
| Query budgets | **Built**: per-tenant scan, time and cost per minute, charged per whole view before any read | `crates/backend/src/query_budget.rs:1-18`, `plan_budget` `:45-63`, `BoundCost` `:86-111`, `view_charge` `:131-147`; charged at `ops.rs:944-946` |
| Tenant files | Under `/files/` at **signed, expiring** addresses (at most 3,600 s), re-checked at delivery; `/assets` and `/media` are the frontend build directories, shared by all tenants | `crates/backend/src/files/address.rs:1-17`, `files/mod.rs:76`; `files/deliver.rs:1-12`; `routes.rs:3494-3495` |

So today content and data shape are tenant data; structure and look are mostly code. The one
data-driven structure path is the product interface definition (D-8250), with a fixed vocabulary
(`bundle.ui-unsupported`, `crates/spec-compiler/src/bundle_ui.rs:29-34,45`; `tenant-ui.js:14-18`).

Routing today: the frontend kernel opens a platform screen whose route matches literally, then a
tenant screen, then the catch-all (`update.js:247-252`); the kernel's screen check covers route syntax
(`route_params`, `kernel/src/ui.rs:116-136`), uniqueness among tenant screens and equality with the
view's route (`:190-227`); view routes are checked only for a leading `/` and string uniqueness
(`kernel/src/schema.rs:585-594`). Platform pages read the manifest only when no non-catch-all platform
route answers (`update.js:284-288`).

**How a schema is checked and replayed today.** Every `ChangeSchema` re-checks the whole resulting
schema: `TenantSchema::problems` runs every module's check, `ui::problems` last
(`kernel/src/schema.rs:686-701`), and any problem refuses the intent (`transition.rs:2404`). The store
journals every accepted intent with its exact context (`crates/simulation/src/journal.rs:1-9`);
replay steps each through the current kernel and records "the kernel now rejects it" as a mismatch
(`:96-122`); the Impact Lab's `basis` replays the journal to an earlier revision, which "must
reproduce every recorded delta" (`crates/backend/src/lab.rs:455-460`). So any check added later is
applied to all stored data and to all of history. Section 3.5 is the answer to that.

### 1.2 Defects to fix first, independent of this design

**D1. Every visitor is served the whole interface definition.** `of_site` loads the tenant and returns
one definition per site; the session plays no part (`crates/backend/src/ui.rs:5-7,19-34`). The
manifest lists every screen with its hash, so an anonymous visitor can fetch every part, including
screens marked `auth: session` (`UiAuth`, `types.rs:10712-10719`) and admin screens. Each part carries
the shapes of what it binds (`substrate/src/ui.rs:21-26`, `definition` `:321-350`). Minimal fix, before
class serving (section 4): the backend resolves the caller's identity from the forwarded token, omits
screens whose `auth` the caller does not meet and forms/actions whose operation the caller may not
invoke, and serves a part only if its hash is in that caller's filtered manifest.

**D2. `/api/ui` is unrated, uncached and unbounded.** It is under the `/api/` prefix that
`is_page_or_view` excludes from the per-source request rate (`routes.rs:2504-2520,2574`); the manifest
is served `uncached` (`:3268-3271`); every manifest or part request loads the tenant and builds the
whole definition (`backend/src/ui.rs:24-30`). Nothing caps UI elements or views per tenant, or
sections per view: `kernel/src/limits.rs` has `MAX_QUERIES` (`:19`) and `MAX_OBJECTS` but no view,
element or schema-bytes cap.

**D3. Platform screens take their data from whatever tenant view matches the path.** A tenant view
with more literal segments, or a redefined `login` view, changes what the sign-in, desk and settings
pages receive, and the BFF uses the matched view for the page `<title>` and meta description
(`routes.rs:2387-2422`). A tenant screen at `/login` passes the kernel check today because the
template's `login` view answers `/login` (`kernel/src/ui.rs:213-221`).

**D4. A view read can fall back to loading every record of every type it depends on.** When the
covering load does not settle within `MAX_ROUNDS` (32, `crates/storage-api/src/covering.rs:22`),
`view_state` loads `Need::AllOf` for every dependency (`crates/backend/src/view_load.rs:37-41`). The
query budget charges the view from the schema, not this load; its time is added afterwards
(`query_budget.rs:9-10`). Whether a tenant can shape sections so the covering load never settles is
suspected, not constructed.

**D5. The schema header is read twice per view and compared as text under one process-wide lock.**
`SchemaCache::decoded` compares the stored text with the cached text (`held == text`) while the guard
of the `entries` mutex is alive, and that mutex serves every tenant of the process
(`crates/storage-sqlite/src/lib.rs:938-961`). Every view read loads the header twice: in `ops::view`
(`header(app, identity)`, `ops.rs:874`) and again in `view_state` (`store.load(&ctx.tenant, &[])`,
`view_load.rs:29`). Today's largest header is about 440 KB (`lib.rs:934`). The cost grows with schema
size and serialises other tenants' loads, so it must be fixed before any cap above today's size
(section 2). Fix: compare a stored schema version or hash column, outside the lock; pass the header
loaded by `ops::view` into `view_state` (which also gives both reads one schema).

### 1.3 Where the pure functions live

`crates/bff` depends on `protocol`, `substrate`, `kernel` (types) and `runtime`
(`docs/architecture.md:40`); there is no BFF kernel today. Decided (owner decision 11, 2026-11-28;
`guarantees.md` 3.2, `bff-kernel.md` 3.6): substrate holds page content (every decision about what a
page or part contains) and a separate pure crate `crates/gateway-kernel` holds edge security. This doc
needs two things of that split: (a) the parts, manifests and bootstrap are substrate functions the BFF
serialises, and (b) the reserved-route projections are pure data generated from one table (5.2) into
`strata-model-core`, which the kernel, substrate and the gateway kernel can all read.

Two constraints from the code shape where things run:

- **The kernel cannot call substrate.** `crates/kernel/Cargo.toml` depends only on `strata-model-core`,
  serde, serde_json, sha2 and the Unicode crates; substrate imports the kernel (`substrate/src/ui.rs:33`).
- **The kernel holds no floats** (`kernel/src/settings.rs:197-198`); a float decision could differ by
  host and break replay (`docs/architecture.md:37`).

So pure steps that need floats or produce data (theme derivation, rich preset expansion) run in
substrate **before** the intent is built, and the kernel checks the result in integer arithmetic.

## 2. The site definition

The site definition is the set of interface elements in `tenant-schema.ui`, extended with new kinds.
Keeping it in the schema gives one writer (the kernel, under `ChangeSchema`), ownership by product
(`entity-kind` includes `ui-element`, `boundary.jsonc:2863`), a version, a notice to open pages
(`substrate/src/subscribe.rs:271,454`) and install/upgrade with dry run and step-up
(`backend/src/products.rs:10-12`).

| Variant | What | Part |
|---|---|---|
| `screen` (changed) | gains optional `body` (a block tree), `audience` (replaces `auth` from rule set 1) and `surface` (`site` or `manage`, required from rule set 1; see below); `kind` without `body` means one `auto-screen` block (3.6) | one part per screen per class |
| `shell` (new) | header, footer, side regions as block trees; one per audience variant | `shell` part |
| `nav` (new) | named menus: ordered entries with label, target, audience | inside the `shell` part |
| `theme` (new) | the resolved token map plus the seeds it came from (section 6); one per tenant | `theme` part, inlined in the bootstrap |
| `layout` (design-system.md) | a tenant overlay on a product screen | merged by substrate into the screen part |
| `form`, `action`, `live-binding`, `error-message`, `presentation` | unchanged | as today |

Every `ui-element` and every view also gains `rules` (the rule set it was accepted under, 3.5) and
`frozen`, which is **kernel-only state**: the kernel accepts a change of `frozen` only as 3.5 item 8
states (platform principal, superseded stamp), and specc refuses `frozen` in any bundle.

**Surface: required on views and screens, per operation on objects.** Owner decision 5 and
`tenant-code.md` 4.2 and 7 step 1 make `manage` the default surface of contracts, objects, views and
screens; an element moves to `site` only by an explicit entry. For views and screens this doc follows
`tenant-code.md` 4.2's key table: from rule set 1 the kernel refuses a view or screen with no `surface`
(`ui.surface.missing`), and the tools (author tool, specc, seed compiler) write `manage` when the
author names none, so "omitted means `manage`" holds at the tool level (`seeding.md` 2.1 relies on
that). For **object types** this doc adopts `tenant-code.md` 4.2 "Public reads" by reference:
`surface: {read, write}`, each a set, absent meaning `manage` both ways; `publication` fixed to
`{read: [site, manage], write: [manage]}`; `$`-prefixed platform stores `manage` both ways; a bundle
whose `site` view reads an object type without `site` in its `read` set is refused
(`bundle.surface-mismatch`). The rule set 1 migration (5.2 table, 8.3 step 2) writes `surface` on every
stored view, screen and object type before set 1 becomes current, so no default ever decides a stored
public page.

**Size.** The `ui` member sits in the tenant schema document, which storage reads on every load and
commit (D5). New kernel limits, checked on the canonical encoding (`canon`); aggregates follow 3.5
item 5 (an intent may not increase a total that is over its cap):

| Limit | Phase 1 (until D5 is fixed) | After D5, from a measurement | Note |
|---|---|---|---|
| `MAX_SCHEMA_BYTES` (whole schema document) | 1 MiB | set from `crates/ws-bench` per-request cost; target 4 MiB | today's largest is about 440 KB |
| `MAX_UI_BYTES` (encoded `ui` member) | 512 KiB | target 1 MiB | the aggregate; per-part caps in 3.3 |
| `MAX_UI_ELEMENTS` | 2,000 | | |
| `MAX_VIEWS` | 500 | | as `MAX_QUERIES` |
| Screens | 300 | | within `MAX_UI_BYTES` |
| `MAX_DECIDING_GROUPS` | 32 per tenant | | D-DS-24, in the kernel's table because the class space is exponential in it (section 4) |

Content-addressed bodies outside the header were considered and deferred (section 11).

### 2.1 Data shapes (proposed, for `boundary.jsonc` and `ui-catalogue.jsonc`)

**`audience`** (screen, block, shell variant, nav entry). Today `UiAuth` has only `anyone` and
`session` (`types.rs:10712-10719`), which cannot say "a manage-scope session" (5.1 rule 2).

```jsonc
"audience": "anyone"                                   // every visitor
          | "signed-in"                                // any session of the host's surface
          | "manage"                                   // a manage-scope session (tenant-code.md 4.2); only on M_t
          | { "session": "signed-in" | "manage", "roles": ["editor"] }   // and holds one of the roles
```

From rule set 1 `audience` replaces `auth` on screens (`auth: anyone` reads as `"anyone"`,
`auth: session` as `"signed-in"`). The kernel refuses `"manage"` (or `session: manage`) on a `site`
element and requires it on a `manage` screen (5.1 rule 2). `account` sessions match `"signed-in"` on
`M_t` but never `"manage"`. Absent on a block or nav entry means the enclosing element's audience.

**Block** (3.1): `{ id, block, slot?, props, bind?, audience?, children? }`. `slot` names one of the
parent's slots (absent: the parent's first slot).

**Catalogue entry**, one per block, compiled into the kernel table and the JS table:

```jsonc
"record-card": { "family": "data", "binds": ["section"], "children": "row-template", "slots": [],
  "props": { "title": { "type": "field", "required": true }, "body": { "type": "field" },
             "meta":  { "type": "field-list", "max": 4 },
             "size":  { "type": "enum", "values": ["lead", "regular"], "default": "regular" } } },
"split": { "family": "layout", "binds": [], "children": "blocks", "slots": ["main", "aside"], "props": {
             "ratio": { "type": "enum", "values": ["2:1", "3:1", "1:1"] } } }
```

Prop types are a closed list: `field` and `field-list` (names in the bound section's shape), `text`
(one line, 200 bytes), `markdown` (20 KB, `markdown.rs`), `enum`, `int` (with `min`, `max`), `bool`,
`target` (section 7), `file` (a file id). No free-form object.

**`bind` variants**, a closed union:

| Variant | Used by | Checked against |
|---|---|---|
| `{ "section": s }` | data blocks | a section of the screen's view (or, in the shell, of the site view) |
| `{ "section": s, "field": f }` | `field` | a `single` section and a field of its shape |
| `{ "nav": id }` | `menu` | a `nav` element |
| `{ "platform": "site-name" \| "account" \| "languages" \| "search" }` | navigation blocks | a fixed list of platform sources |
| `{ "form": id }`, `{ "action": id }` | `form`, `action-button`, `row-actions` | existing `form` and `action` elements |

**View reply**, new members beside today's (`ops.rs` `view`):

```jsonc
{ "...": "today's members",
  "shell": { "sections": { "site": { "...": "rows" } } },          // site view, same snapshot (3.2); null on M_t
  "assets": { "<file id>": { "url": "/files/...", "expires_at": 1764331200000 } },   // 3.1
  "manifest_hash": "sha256:..." }                                    // the viewer's narrowed manifest (8.1)
```

**Notices**: `Notice::Interface { hash: String }` (the narrowed manifest hash) and
`Notice::Release { hash: String }` join `Notice` in `subscribe.rs` (8.1).

**Theme token table** (catalogue schema, 6.1), one row per token:
`{ "type": "colour" | "length" | "number" | "duration" | "fixed", "unit"?: "rem" | "px" | "em" | "ms",
"range"?: [min, max], "tenant": bool }`, where `tenant: false` means base preset value only. The
generated table holds ranges in thousandths of the unit, and the kernel parses a stored value (6.1)
to the same scale, so it compares integers.

**Rule-set parameter table**, generated into the kernel crate, one row per set, never deleted:
`{ "set": 1, "catalogue": <catalogue version>, "limits": { "MAX_UI_BYTES": 524288, ... },
"reserved": <edge-table projection hash>, "checks": ["ui.route.reserved", "ui.route.prefix", ...] }`.
A check's `since` is the first set that lists it.

## 3. The composition model

### 3.1 Blocks

A screen body is a tree of typed blocks `{ id, block, slot?, props, bind?, audience?, children? }`
(shapes in 2.1). `id` is
unique in its screen and is what overlays address. `block` names an entry of a new `blocks` section in
`specifications/ui-catalogue.jsonc`, compiled into a Rust table in the kernel crate and a JS table for
the interpreter (the pattern the token table uses today).

| Family | Blocks (first catalogue) | Binds | Children |
|---|---|---|---|
| Layout | `stack`, `columns` (2-4 tracks, fixed ratios), `split`, `grid` (fixed counts), `section`, `disclosure` | nothing | yes |
| Content | `heading` (1-4), `text` (constrained Markdown), `image` (a file, below), `link-list`, `divider`, `notice` (tone tokens) | static | no |
| Data-bound, existing patterns | `record-list`, `record-detail`, `data-table`, `stat-tile`, `aggregate-bars`, `notification-list` | a view section | `record-list` may hold a row template |
| Data-bound, **new renderers** | `record-card` (today drawn only inside record-list), `field` (one field of a single section), `pager` (today part of `listNode`, `compose.js:565-613`) | a view section | `record-card` may hold a row template |
| Forms and actions | `form`, `action-button`, `row-actions` | form, action | no |
| Navigation | `menu`, `breadcrumbs`, `site-name`, `search-box`, `account-tools`, `language-switch` | nav, platform source | no |
| Whole screen | `auto-screen`: today's `compose` over every section of the view | the view | no; only as the sole body block |

**Images.** `image` binds a file id (static) or a file field of a section, never a URL. A part is
content-addressed and shared by a class, so it cannot carry signed, expiring addresses. The backend
mints addresses at read time: for bound images inside the view read; for static images, the view reply
gains an `assets` map (file id to address) for the file ids the screen and shell parts name. `Scope`
describes an address, not a permission (`address.rs:28-35`), and an author can name any file id of the
tenant, a member's private upload included. So the backend mints an address only after the file read
check for **this viewer** (`files/access.rs`: readable when some referring record and field are
readable to the principal), at read time, because readability can change after publish; a file the
viewer may not read is left out of `assets` and the block draws nothing. Files named in an anonymous
class's parts must also be `Scope::Public`. A page open past an address's expiry re-reads the view. SVG and other markup stay refused at upload (`files/sniff.rs:6`).

Front page body sketch:

```jsonc
{ "id": "publication_site__home", "route": "/", "view": "home", "surface": "site", "rules": 1,
  "title": "${data.site.fields.name}", "auth": "anyone", "query": [],
  "body": { "id": "root", "block": "split", "children": [
    { "id": "lead", "block": "record-card", "bind": { "section": "featured" },
      "props": { "title": "title", "body": "body", "meta": ["author", "published_at"], "size": "lead" } },
    { "id": "recent", "block": "record-list", "bind": { "section": "recent" },
      "props": { "title": "title", "summary": "excerpt", "empty": "Nothing yet." } },
    { "id": "topics", "block": "link-list", "slot": "aside", "bind": { "section": "categories" },
      "props": { "label": "name", "target": { "screen": "publication_site__topic", "params": { "slug": "slug" } } } } ] } }
```

### 3.2 Bindings and the read path

**A block binds only what the screen's own view reads.** A `section` binding names a section of the
screen's view, never a query, record id or another tenant's anything.

- **No new read path.** The view is read as today (`view_load.rs`, `substrate/src/view_needs.rs`), each
  section through the kernel's `read` under the viewer's `Context`; substrate projects the rows
  (`project.rs:810-830`: principals never sent, unreadable references become `{"ref": null}`).
- **Shape checking.** Field names in props are checked at define time against the section's shape
  (already fingerprinted per part, `substrate/src/ui.rs:22-26`).
- **Surface.** A `site` screen binds a `site` view. Forms and actions whose operation the backend's
  surface gate classifies as `manage` (`tenant-code.md` 4.2) are dropped from parts served on `S_t` by
  narrowing (section 4); the author tool warns at define time.
- **The shell's data.** The shell binds a dedicated **site view** (view id `site`). The backend's view
  reply gains a `shell` member: the site view read in the same request, from the same snapshot, under
  one budget admission (`view_charge(page) + view_charge(site)`). The kernel restricts the site view to
  single sections and sections of at most 24 rows on `Window` or `Index` plans (no scans). Its
  `depends_on` joins the page's, so the existing live binding re-reads both. It reads `publication`,
  which `tenant-code.md` 4.2 fixes to `{read: [site, manage], write: [manage]}`, so the site plane
  serves it and never writes it.
- **The site view's route.** `ViewDef` requires a unique route starting with `/` (`schema.rs:585-594`).
  The site view gets the reserved route `/_strata/site`, created by the `publication_site` install
  (8.3 step 5). The kernel's reserved-prefix refusal exempts exactly the view id `site` at that route;
  since reserved prefixes are tested before any tenant route (5.3 rule 4), `/api/view?path=/_strata/site`
  answers not-found, and the backend reads the site view only by id, as it reads platform-bound views
  (5.2). It takes nothing from the tenant's route space.
- **Consumers of today's per-view `site` section** must move: the BFF theme resolution
  (`routes.rs:1503-1523`) reads the `theme` element; the BFF first-paint description (`routes.rs:2421`)
  and the frontend chrome (`update.js:439,447`) read `shell`; the desk settings form (`update.js:418`)
  and the publication page builders (`publication-pages.js:114,156-158`) keep the `site` section on
  their own views until those screens are deleted or moved (8.3).

### 3.3 Limits and cost

Structure, checked by the kernel at define time (all rule set 1):

| Limit | Value | Basis |
|---|---|---|
| Nesting | 4 layout blocks, 6 blocks deep | design-system.md "nest at most four deep" |
| Blocks per screen (after overlay) | 200 | order of `MAX_SCHEMA_CHANGES` |
| Encoded screen part | 64 KiB; shell 64 KiB; theme 16 KiB | inside `MAX_UI_BYTES` |
| Static `text` | 20 KB Markdown | below `markdown::MAX_SOURCE_BYTES` (`markdown.rs:11`) |
| Labels, titles | 200 bytes, one line | `MAX_TEXT` (`kernel/src/ui.rs:47`) |
| Nav | 100 entries per menu, 8 menus | new |
| **Queries per view** (sections + marks + joins) | 24, of which at most 2 on a `Scan` plan | `view_charge` charges every section, mark and join query (`query_budget.rs:131-147`), so a section cap alone bounds nothing |
| Rows per section | the query's page, at most `MAX_PAGE_SIZE` 200 | `limits.rs:31`; scans at most `MAX_SCAN_RECORDS` 10,000 (`:33`) |

The scan count is plan-dependent only through `plan_query`, which is a kernel function of the schema
(`kernel/src/query_plan.rs`), so the kernel can enforce it.

**Cost uses the budget that exists.** Each view read is charged before any record is read:
`view_charge` sums every query under `BoundCost` (a window charges a page of 200, an index plan
`MAX_PLAN_CANDIDATES` = 1,600, a scan 10,000 scan and **20,000 cost**, weight 2;
`query_budget.rs:86-111`; `query_plan.rs:90-93`). Over the minute's quota the whole read is
`throttled`; a charge alone past a quota is `invalid` (`query_budget.rs:5-9`). Decisions:

1. **Whole-view refusal stays.** Per-section admission was rejected: the charge is taken from the
   schema alone so a refusal reveals nothing about records (`:12-13`); partial admission would need an
   order of sections and makes pages draw differently under load.
2. **Define-time check, against the pool.** The kernel enforces the plan-independent caps above. The
   backend's publish preflight checks each view's page charge (view plus site view) against the
   **smallest share it can be charged to** (3.7), not the whole quota: a `manage` view against the
   manage reserve, a `site` view open only to sessions against the site signed-in pool, and a `site`
   view whose audience admits anonymous visitors against **a quarter of the anonymous pool**. It
   names the view, its charge and the share. On the default plan the last bound is 37,500, so an
   anonymous page holds at most one scan there (two scans alone cost 40,000); the 2-scan cap applies
   to other views and larger plans. A plan downgrade runs the same preflight and lists the views it
   would refuse.
3. **Shell is counted.** A page's charge is its view plus the site view (3.2).
4. **D4 is closed** by bounding the fallback: `view_state` refuses to fall back when the dependencies
   hold more than `queries x MAX_SCAN_RECORDS` records (the store counts) and returns `unavailable`.
   This refusal depends on record counts, which the budget design otherwise avoids
   (`query_budget.rs:12-13`): a reader learns that the dependencies of a view it may open hold more
   than that many records in total, hidden ones included. Accepted and stated; the bound is at least
   10,000 records, and the alternative (an always-unbounded load) is the defect.
5. **Anonymous load, stated with pooled numbers.** Default plan: cost 500,000 per minute
   (`query_budget.rs:57-61`); anonymous pool 150,000 (3.7). The template's `categories` and `authors`
   queries order by `name` with no filter, which `plan_query` plans as a scan
   (`query_plan.rs:304-311`), so the home page is publication window 200 + `featured_post` and
   `recent_posts` 1,600 each (an equality on `status` ordered by `published_at`, served by the pair
   index, `query_plan.rs:415-421`; plans not run) + `categories` 20,000 = 23,400, plus 200 for the site
   view: **23,600**. The anonymous pool admits about **6 uncached home reads a minute** for the whole
   tenant; a page with no scan (search: 200 + 1,600 + 200 = 2,000) about 75. With the per-source share
   of 3.7 (47,200 here) one source gets 2 uncached home reads or 23 uncached searches a minute. One
   source may make 600 page and view requests a minute (`crates/bff/src/limits.rs:20-28`), so the
   reply cache, not the budget, is what serves anonymous traffic. Today the budget is one per tenant
   (`ops.rs:944-946`), about 21 uncached home reads a minute shared with the owner's desk.

### 3.4 Validation and where each step runs

| Step | Runs in | When |
|---|---|---|
| Author-time catalogue lookups, codes `ui.catalogue.unknown`, `ui.block.placement`, `ui.block.binding`, `ui.block.limit`, `ui.route.reserved`, `ui.route.prefix`, `ui.control.credential`, `ui.surface.missing`,
`bundle.surface-mismatch`, `bundle.frozen-reserved`; `bundle.ui-unsupported` stays for undrawn features | specc (`bundle_ui.rs`) | bundle build |
| Theme derivation from seeds (floats, OKLCH) | substrate, called by the author tool, specc, or the backend theme endpoint | **before** the intent |
| Rule-set stamping of changed elements; field-removal orphaning edits | substrate change planner | before the intent |
| Structure, bindings, limits, reserved routes, theme types and integer contrast, stamps, all per rule set | kernel `ui::problems` (`kernel/src/ui.rs:585`) and the view part of `schema::problems` | every `ChangeSchema` |
| Plan-dependent cost preflight | backend shell | publish |
| Tolerance: an unknown block, a frozen element or a missing section draws nothing | frontend kernel | draw |

The kernel decides intents; it does not rewrite them (`kernel/src/transition.rs:2404`).

`Composition.lean` models a flat widget list (`check_iff`, `incremental_valid`, `orphan_valid`). Trees,
per-slot counts, row templates and the rule-set stamps of 3.5 need the model extended; that is
`guarantees.md`'s (its 3.3, "Composition model and its check").

### 3.5 Rule sets: a new check never locks out stored data or history

Every check this doc adds narrows what is accepted today, and stored data already violates several:

- reserved routes: the enterprise `assets` product defines seven views and six screens under
  `/assets/...` (`tests/corpus/enterprise/assets.jsonc:130-167`); the template has views at `/login`,
  `/desk`, `/desk/new`, `/desk/edit/:slug`, `/desk/settings`, `/lab`, `/reports`, `/settings`
  (`publication.json:282-344`). A scan of every route in `tests/corpus/enterprise/*.jsonc` and
  `tenants/` finds no other collision (first segments are the product ids, `/desk`, and the template's
  public paths);
- caps, pattern uniqueness, view route grammar, required `surface` on views and screens and the
  `manage` default on objects, the block catalogue, contrast pairs, the `/apps/` rule on `M_t` (5.1).

With the whole-schema re-check, the release that adds any of them would refuse every later schema
change of an affected tenant, and replay would re-decide history under it (1.1). The rules:

1. **Numbered rule sets.** Every check a release adds or tightens in `ui::problems` or the view part
   of `schema::problems` belongs to a rule set `k`: a `since` number on the check plus versioned
   parameter tables (catalogue version, limits, reserved projection). Today's checks are set 0. The
   kernel crate keeps every set; they are tables and `since` gates, not copies of code.
2. **A stamp per element.** Every `ui-element` and view carries `rules: k` (absent means 0). An element
   that the intent defines or changes must carry `rules = ctx.rules` and pass that set. An unchanged
   element must pass the set of its own stamp. The kernel checks stamps; substrate's change planner
   writes them. **This needs a kernel refactor first:** `TenantSchema::problems` returns unattributed
   strings and the transition reports only `problems[0]` (`schema.rs:686-701`, `transition.rs:2404-2406`).
   Per-element stamps, rule 4's "pair with one changed element" and rule 5's "no increase" need
   `problems_between(prior, next, rules) -> Vec<Problem>` with `Problem { code, element: Option<ElementRef>,
   set, message }`, the prior schema passed in so the kernel knows which elements changed and what a
   total was, and every problem reported (the transition's evidence already carries a list). It is its
   own task in 8.3 step 2.
3. **The deciding set is in the context.** `Context` gains `rules`, defaulting to 0 on decode, as
   `verified_address` does (`model-core/src/types.rs:5657-5670`). The backend sets it to
   `CURRENT_RULES` on every live intent; it is server-built like `tenant` and `now`, never tenant input.
   The journal records the exact context, so replay and the Lab's `basis` decide each entry under the
   set it was decided under, and old entries read 0. A kernel refuses a context naming a set it does not
   know; replay by an older kernel reports such entries as decided by a newer kernel (as it lists other
   `kernel_version`s today, `journal.rs:90-92`), not as mismatches.
4. **Relational rules** (route pattern uniqueness, reserved prefixes, bindings): checked under
   `ctx.rules` for every pair in which at least one element changed; a pair of unchanged elements under
   the older stamp. Overlaps among grandfathered routes are broken by view id order in both matchers
   (5.3).
5. **Aggregates** (byte caps, counts): an intent that leaves a total over the current cap is accepted
   only if it does not increase that total.
6. **Serving declines; writing never blocks.** Where a serving rule would need a stored element changed
   (a `site` view under a reserved prefix, a `manage` screen outside `/apps/`), the server does not draw
   it and the kernel still accepts every unrelated intent.
7. **Expand, then contract.** A release that introduces set `k+1` first ships knowing it with
   `CURRENT_RULES = k` (it accepts and draws `k+1` stamps on unchanged elements); the next release makes
   `k+1` current. Rolling back one release is then always safe. Deploy tooling refuses a rollback to a
   release that does not know the highest stamp in any store (one query per cell). Schema changes are
   `manage`-surface contracts (`tenant-code.md` 4.2), so only the manage plane writes schemas
   (`isolation-aws.md` 4.5); a site plane on an older release only reads, and draws nothing for an
   element whose stamp it does not know.
8. **A window that closes.** The interpreter may drop what only set `k` allowed on a date fixed when
   `k+1` becomes current: 90 days later (decided, owner decision 13, 2026-11-28). Before it, a backend worker job, as the platform principal,
   builds per tenant one `ChangeSchema` with `expected_version`, recorded in the change audit
   (`backend/src/change_audit.rs`) with a notice to every owner:
   - tenant-owned elements: substrate `ui::orphan(schema, rules) -> (changes, report)` rewrites them to
     pass the current set (failing overlay entries and blocks are dropped and listed);
   - the theme: re-derived by substrate from its stored seeds against the current set; if that fails,
     the base preset with the tenant's accent variant. Never dropped;
   - platform-shipped products (the template, `publication_site`, the corpus products): a
     platform-pushed upgrade in the same release;
   - third-party product-owned elements still failing on the date: **frozen** (`frozen: true`): kept,
     not drawn, reported to the owner and the publisher.

   `frozen` is kernel-only state. The kernel accepts `frozen: true` only when `ctx.principal` is
   `Principal::PlatformJob`, the identity this job runs as (8.2; `seeding.md` 2.6: distinct from
   `Principal::System`, `types.rs:5422-5429`, which jobs and automations act as), **and** the
   element's stamp is below `ctx.rules`; specc refuses `frozen` in any bundle
   (`bundle.frozen-reserved`), so a seeding or provisioning install, which also commits as
   `PlatformJob`, cannot carry it. A frozen element is exempt only from its own stamped set's per-element
   checks (the reason it was frozen); it **still counts** toward every aggregate cap (bytes, elements,
   screens). It reserves no route and takes no part in relational checks while frozen, because it is not
   drawn. Unfreezing is a define of the element under `ctx.rules`, by whoever may define it, with every
   check including the relational ones against all live elements; so two frozen elements whose routes
   collide cannot both come back.
   No tenant waits on a publisher past the date. Replay is unaffected, because sets are never deleted
   from the kernel.
9. **Schema changes that remove a field a block names**: refused while a product-owned block names it;
   a tenant overlay entry that names it is orphaned in the same intent by explicit remove edits the
   change planner adds.
10. **Platform paths stop narrowing tenant routes.** After set 1, new platform paths on `S_t` go only
    under `/_strata/` or `/.well-known/`, and tenant screens on `M_t` only under `/apps/` (5.1-5.2). A
    new platform route then needs no new rule set.

Widenings need none of this, except that rule 7 still applies (a release that adds a block is a
narrowing for the release before it). Adding a theme token is a widening because a missing token
resolves to the base preset's value (6.1). Adding a contrast pair is a set `k+1` rule, so it applies
to a theme when the theme next changes.

`incremental_valid` assumes the rules never narrow; the per-element-stamp variant, and a replay
theorem ("deciding every journalled entry under its recorded set reproduces the recorded deltas"),
are `guarantees.md`'s to state. A test replays a journal holding the template install (set 0) on the
release that makes set 1 current and expects full agreement.

### 3.6 One fixed interpreter and presets

`compose(part, model, ctx)` stays the single pure entry in the frontend kernel (`compose.js:676`) and
gains a tree walk. Layout blocks become layout nodes; data blocks reuse the node builders
(`compose.js:472-676`) with props choosing roles instead of `rolesOf`; output is still a page model of
pattern nodes with values formatted (`compose.js:1-5`).

**Presets do not expand into per-section blocks.** Today a section's region depends on the data and
on the other sections (`compose.js:723-749`). A static tree written at define time cannot reproduce
that. So a screen with `kind` and no `body` is drawn as one `auto-screen` block, which is today's
`compose` unchanged. Existing parts keep their hashes, and the migration is exact by construction.

### 3.7 Anonymous reads and budget pools

Two changes, so that one anonymous client cannot hold a tenant's pages, or its owner, at `throttled`.

Both are decided (owner decision 12, 2026-11-28: a 40% manage reserve plus the anonymous reply
cache).

**An anonymous view-reply cache in the backend.** An anonymous read is the same for every anonymous
visitor: one anonymous principal, settings resolved for it, the same subject-rights restrictions
(`ops.rs:929-946`). So a reply is reusable, keyed by `(tenant, view id, route params, the normalised
request including page and cursor, schema version, build id)`. It ships with or after `revision` is
removed from site replies (`guarantees.md` 3.4 channel 5, obligation C1), since a hit would serve a
stale one.

**Invalidation by the full read footprint.** The view's `depends_on` holds only the section, mark and
join query objects and `include` targets (`ops.rs:887-913`), but read authorisation evaluates policies
and field read rules that look into other records (`visible_in` -> `authorize_needing(..., Some(lookup))`,
`kernel/src/read.rs:97-119`) and expressions read through references (`Expr::Through`,
`Expr::AncestorOf`, `types.rs:4915-4960`). A post visible "while its author is active" would stay
cached after the author is suspended. So the key for invalidation is the view's **read footprint**:
the object types of every cell read by the view's queries, by the read policies and field read rules
of every object type those queries return or include, and by everything those reach through
references, taken from `DependencyGraph::of` (`kernel/src/dependencies.rs:1-10`, which already records
policy and read-rule read sets at field level, a read through a reference counting both cells),
computed once per schema version. An entry is dropped when a committed event touches an object type in
the footprint, or when the tenant's settings, restrictions or schema change. Exactness has one more
exception: visibility and queries can read the clock (`Expr::Now`, `query_plan.rs:1274`;
`visible_in(..., ctx.now)`, `:1446`). A view whose footprint includes a clock read is not cached,
decided from the schema once per schema version. A hit charges nothing. The cache is per process,
bounded per tenant (proposed 2,000 entries, 32 MiB), least recently used first.

**Budget pools.** The tenant's minute budget (cost, scan and time alike) is split by the request's
surface and session, which the backend knows (`tenant-code.md` 4.1-4.2). Default plan figures:

| Pool | Share | Default plan (cost per minute) | Charged by | Preflight share (3.3 item 2) |
|---|---|---|---|---|
| manage | 40% reserve (decided) | 200,000 | manage plane | 200,000 |
| site signed-in | 30% | 150,000 | site plane | 150,000 |
| site anonymous | 30% | 150,000 | site plane | 37,500 (a quarter) |

No pool borrows from another: the pools are charged on different planes, so borrowing would need a
cross-plane counter for no gain the reserve does not already give. Within the anonymous pool `P`, one
source (the BFF's `x-strata-source`) may spend at most
`s = min(P/2, max(P/8, 2·C))`, where `C` is the largest page charge among the tenant's `site` views
open to anonymous visitors, recomputed per schema version. The preflight keeps `C ≤ P/4`, so
`s ≥ 2·C`: every source can make at least two uncached reads of the costliest page a minute, and at
least two sources are needed to drain the pool (template: `C` = 23,600, `s` = 47,200; 3.3 item 5).
Over `s` or over the pool, the read is `throttled` with the next minute as retry time. A grandfathered
view with `C > s` (stored before the preflight) is charged to the pool only, without the per-source
share, and listed to the owner by the 8.3 step 2 dry run. So a cache-defeating client (varying cursors
or search terms) throttles only anonymous reads, and only after several sources; the owner's desk stays
usable. Residual: many sources together can still drain the anonymous pool; the edge rate rules
(`isolation-aws.md` 4.4) are the control there.

**Across processes and planes.** Budget windows are counted in process memory today
(`query_budget.rs:13-14`), and site and manage are separate planes with several processes each
(`isolation-aws.md` 4.5, `bff-kernel.md` 4.5). So:

- **Counters are shared, per plane.** Each pool's minute counter (and each anonymous source's) is a
  counter document in the tenant's database, added through `quota_add(kind, key, delta)`, which both
  runtime roles may execute and no role may write directly (`isolation-aws.md` 4.5, "Quota counters").
  One round trip per uncached read, which already goes to the store; a hit adds none. The function
  prefixes the key with the calling role's plane, so a compromised site runtime cannot spend the
  manage reserve (`isolation-aws.md` 4.5, "Quota counters"). This departs from `quota.rs`'s rule that
  windows of a minute or less are counted in memory (`quota.rs:15-18`), for the budget only. Rejected:
  per-process counters with the quota divided by the process count, which drift with autoscaling and
  with uneven balancing of one source.
- **Caches are per process; invalidation comes from the event log.** Each backend process that holds
  reply caches follows the store's committed-event sequence, the same feed live notices need once a
  manage-plane commit must reach site-plane sockets (`hub.rs:1-7` is in-process today and publishes
  from the outbox after commit). The feed carries a heartbeat each second; a process that has not
  advanced past a heartbeat for **2 seconds**, or cannot read the feed, serves no hits until it catches
  up (it reads uncached and charges the pool). Staleness after a commit is therefore at most 2 s plus
  the time to apply one batch, on every process of either plane. The class and narrowing caches of
  section 4 are keyed by content hashes and need no feed.
- **T13 holds per tenant, not per process**, because the counters are shared.

**Live re-reads.** The frontend kernel coalesces re-reads of one view to one per two seconds; after a
notice the first anonymous re-read misses and the rest hit.

## 4. Serving per audience class

This adopts design-system.md "Serving and caching" (`docs/design-system.md:1085-1115`) and fixes D1 for
good.

- **The interface class** of a request: surface (`site` or `manage`, from the host kind,
  `tenant-code.md` 4.1), signed in or not, and the deciding role groups the viewer holds (at most
  `MAX_DECIDING_GROUPS`, section 2); on `M_t`, also the session scope (`account` or `manage`), which
  decides `"manage"` audiences (2.1).
- **Other principals** (design-system.md "Serving and caching", `:1110-1112`): automation principals
  are refused by `/internal/ui`; an agent acting for a person (`Context.agent`) is served that person's
  class narrowed by its delegation, and writes only as that person with the agent recorded as actor.
  The delegation's narrowing is one more input to the audience vector, so it is cached the same way.
- **Class parts.** The backend calls a substrate function `definition_for(schema, class)`. It drops
  screens of the other surface and frozen elements, applies declared audiences (screen `audience` and
  `auth`, block, shell variant and nav entry audiences) and prunes empty containers. The class part
  keeps the **data audiences** of its elements: the Read audience of each section's object type and the
  invoker audience of each form's or action's operation (`Visibility.lean` `dataAud`, `:565-567`).
- **Narrowing is cached by audience vector.** A class part holds a finite list of distinct data
  audiences `D1..Dn`. A viewer's **audience vector** is one bit per `Di`, `sees v Di`, which is
  exactly what `narrow` reads (`Visibility.lean:800-810`). Narrowed parts and the narrowed manifest are
  cached keyed by `(class key, vector)`, so two viewers with the same class and vector share them; the
  part guard is then a lookup, not a narrowing. Computing a vector is `n` membership tests over the
  viewer's roles. `Visibility.lean` states the pipeline: `narrow_class_eq_render` and
  `renderClass_shared` (`:42-45,821,871`).
- **What the viewer sees is computed on the narrowed result:** the manifest lists only the hashes of
  that viewer's narrowed parts; the **part guard** serves a part only if its hash is in the viewer's own
  narrowed manifest; served parts carry no audiences or group names; class parts never leave the
  backend.
- **Keys and misses.** Class parts are cached keyed by `(tenant, interface hash, definition format
  version, class)`; the interface hash is design-system.md's closed-list hash (`:1115-1121`); the
  definition format version is bumped by a release whose catalogue or substrate change alters parts at
  an unchanged schema, and the bootstrap carries the build id so a page holding an older manifest
  refetches. After an eviction or restart, a part request whose hash is in the viewer's freshly
  computed narrowed manifest is built (bounded by the part caps, and counted against the per-source
  request rate); any other hash is 404 and the client refetches the manifest. Caches are bounded by
  entries and bytes.
- **HTTP caching.** Anonymous parts: `public, max-age=300`, not `immutable`, so a part that a publish
  withdraws (a confidential text published to `anyone` by mistake) stops being served by browsers
  within five minutes; `cf-site` may cache `/api/ui/parts/*` for the same time, keyed by host and path
  only. That is safe because a hash names its bytes: an edge copy can only ever be the anonymous part it
  was. Signed-in parts: `private, no-store`. Every manifest, anonymous included: `private, no-cache`
  with the narrowed manifest hash as entity tag; `cf-site` passes `/api/ui` and `/api/view` through
  uncached with cookies (`isolation-aws.md` 4.4, G16). `/api/ui` and
  `/api/ui/parts/*` count in the per-source request rate (D2, 5.2).
- **What remains public by design:** the anonymous class's parts, i.e. the public site's structure,
  static text and the shapes of sections an anonymous visitor may read.

What is not proved: the code against the model. design-system.md lists "the gateway's filtering" as
not proved of the code (`:2002-2005`). The tie is a perturbation test (`guarantees.md` 4.2): two
definitions differing only in blocks hidden from class C give C byte-identical manifests and parts.

## 5. Routing

### 5.1 Origins, and tenant screens on `M_t`

Per owner decision 6, every tenant's current host becomes its **site** origin `S_t` and a new **manage**
origin `M_t` serves sign-in, account, factors, desk, settings, Lab, reports and admin (`tenant-code.md`
4.1-4.3). This applies to data-tier tenants too, so no credential screen is drawn on a tenant-styled
origin. `M_t` never applies the tenant's theme, shell or blocks to platform pages.

**Tenant screens on `M_t`** (product admin screens: the corpus products' boards, libraries, settings)
are allowed only under these rules, all kernel checks of rule set 1 or serving rules:

1. **One prefix.** A `manage` screen's route is `/apps/<product id>/...`, never anything else; the
   platform owns every other path on `M_t`. The `cf-manage` WAF allowlist (`isolation-aws.md` 4.4) is
   the manage half of the edge table plus `/apps/*`.
2. **Manage sessions only.** A `manage` screen's audience must be `"manage"` or `{ "session":
   "manage", ... }` (2.1); it is never served to an anonymous visitor, an account session or a
   site-scope session. The people who type site passwords on `M_t` (site members signing in,
   `isolation-aws.md` 3.3) therefore never see tenant-composed content there, and the people who do
   see it hold no typed credential that opens manage: only attested, device-bound keys from an
   allow-listed model open a manage session, and synced passkeys never do (owner decision 10;
   `isolation-aws.md` C2-C5, G3).
3. **No credential controls.** A form on a `manage` screen may not use the `password` control
   (`UiControl::Password`, `types.rs:10785-10795`), code `ui.control.credential`. The tenant UI model
   has no `autocomplete` hint at all (`UiField` is `name`, `input`, `label`, `control`, `options`,
   `trim`, `types.rs:10761-10776`; hints exist only in platform views, `web/src/views/pages.js:308,315`),
   and none may be added to it: a generated test fails if `ui-field` gains an `autocomplete` member. A
   `text` control can still ask for a secret; rule 2 bounds who can be asked and what they hold.
4. **Marked as tenant content.** The platform frame draws the region inside a labelled boundary naming
   the product; the platform's own navigation, account controls and sign-in never appear inside it.
5. **Drawn by platform code only.** The region is the platform interpreter over data, under the
   platform preset; no tenant theme, shell, block styling, script or stylesheet.

**Reconciliation with `isolation-aws.md`.** Its "platform code only" (4.2) and "no tenant byte is ever
served under the manage domain" (C1, G4) are about tenant-supplied *files and code* (G4's evidence and
work are file delivery and `cf-manage` origins). `M_t` already draws tenant *records* (desk article
titles, member names); this doc adds tenant UI definitions as data, drawn by platform code, only under
`/apps/`, only to manage sessions. `isolation-aws.md` states that reading in G4 and 3.6.

### 5.2 One route table, generated

There is one source: `bff-kernel.md`'s generated edge table (its 4.3), one row per `(plane, method,
path)`, which gains rows for routes that are not contracts (static mounts `/assets`, `/media`; the
`/login` redirect; the `/_t/` and `/_strata/` rows) and the columns this doc needs: `surface` (a set
drawn from `site`, `account`, `manage`, `service`; `staff` is the control plane's and never in a
gateway table), `reserved_site`, `reserved_manage` and `rated`. A path served on both planes is two
rows, one per plane, each listing only its plane's contracts. Every key is `snake_case`; its other
columns (`plane`, `headers`, `body_cap`, `access`, `selection`, ...) are `bff-kernel.md`'s. Every list
in this doc set is a projection of it: the kernel's reserved prefixes (generated into
`strata-model-core`, which the kernel may read), the frontend kernel's JS table, the `cf-manage` WAF
allowlist, and `is_page_or_view` (the `rated` column: pages, `/api/view`, `/api/search`, `/api/ui`,
`/api/ui/parts/*`, `/api/session`, and `/_strata/sign-in`, `session`, `release`, `preview`, which
today it cannot rate because it excludes `/api/`, `routes.rs:2504-2520`). `/_t/` and `/_strata/sdk.*`
(static, immutable) are **not** rated, so a 500-file release behind a shared address does not count
as 500 pages (`tenant-code.md` 4.8). `tenant-code.md` 4.3's 404 list is the same projection.

Reserved on `S_t` (each entry reserves the path and every path under it):

| Prefix | Owner |
|---|---|
| `/api`, `/ws` | site contracts (`tenant-code.md` 4.2) |
| `/_strata`, `/.well-known` | platform; **every future platform path on `S_t` goes here** (3.5 item 10) |
| `/_t` | release assets, the CDN seam of owner decision 9 |
| `/files`, `/assets`, `/media` | file delivery and build assets (`routes.rs:3490-3495`); `/assets` and `/media` move under `/_strata/` later |
| `/login` (303 to `/_strata/sign-in`), `/account`, `/desk`, `/settings`, `/lab`, `/reports`, `/invite`, `/recovery`, `/federation`, `/scim`, `/token`, `/introspect`, `/keys`, `/webhooks` | account, manage and service routes: 404 on `S_t` (`tenant-code.md` 4.3; `/account` is the account scope on `M_t`, `tenant-code.md` 4.2). No stored template or corpus route is under `/account` (searched `specifications`, `tenants`, `web/src`, `crates/bff`) |

Reserved on `M_t`: everything except `/apps/`.

**"Under"** is a literal prefix of segments: a route falls under a prefix when its first segments are
literals equal to the prefix's segments. `/:slug` falls under nothing, and at run time reserved
prefixes are tested before any tenant route (5.3 rule 4), so `/:slug` never answers `/login`. The kernel
refuses (`ui.route.reserved`) a `site` view or screen under a reserved-on-`S_t` prefix, and
(`ui.route.prefix`) a `manage` screen outside `/apps/`.

**Platform screens bind views by id, not by path (fixes D3).** On `M_t` the backend resolves a platform
screen's view by the fixed view id the spec names (`viewName`), never by `match_route`, and returns
only the sections the screen's contract declares as outputs (for sign-in, the `site` singleton,
`contracts.js:288`). These platform-bound `manage` views (the template's `login`, `desk`, `desk_new`,
`desk_edit`, `desk_settings`, `lab`, `reports`, `settings`) are exempt from the `/apps/` rule; their
routes are not used on `M_t`.

**Data migration of rule set 1** (8.3 step 2), by the 3.5 job and platform-pushed upgrades:

| Stored | Becomes |
|---|---|
| Template object `publication` | `surface: {read: [site, manage], write: [manage]}`, fixed (`tenant-code.md` 4.2 "Public reads" item 2) |
| Template objects `post`, `author`, `category` | `surface: {read: [site, manage], write: [manage]}` (`tenant-code.md` 4.2 table); rows and fields a site reader sees are still decided by policies and read rules under capped roles, so drafts stay hidden |
| `$members` and other `$` stores | `manage` both ways, fixed |
| Every object type of the 14 corpus products and other installed products | `manage` both ways |
| Template views `/`, `/posts/:slug`, `/topics`, `/topics/:slug`, `/authors`, `/authors/:slug`, `/search`, `/about` | `surface: site`; each reads only `publication`, `post`, `author`, `category` (`publication.json:202-282`), all site-readable above, so none is refused by `bundle.surface-mismatch` |
| Template views `/login`, `/desk`, `/desk/new`, `/desk/edit/:slug`, `/desk/settings`, `/lab`, `/reports`, `/settings` | `surface: manage`, platform-bound |
| `assets` product views and screens under `/assets/...` | `surface: manage`, routes `/apps/assets/...` (also fixes today's defect: on a full page load `/assets` is the build directory, `nest_service(ServeDir)`, which answers before the SPA fallback, `routes.rs:3494-3496`) |
| The other 13 corpus products (`/crm/...`, `/people/...`, ...) | `surface: manage`, routes `/apps/<product>/...` |

### 5.3 One path matcher and one route grammar

Three matchers disagree today: the Rust `match_route` drops empty segments, does not decode parameters
and requires equal segment counts (`project.rs:26-52`); the JS `matchTenantRoute` decodes and refuses
empty segments (`tenant-ui.js:142-178`); the platform router strips trailing slashes (`update.js:159`);
ties break by view-id order in Rust and manifest order in JS. One specification, implemented in
`substrate::route` (canonical) and `web/src/kernel/route.js`:

1. **Grammar, for views and screens alike** (today's screen grammar, `route_params`,
   `kernel/src/ui.rs:116-136`, applied to views from set 1): `/` then segments that are lower-case
   letters, digits, `-` and `_`, or a parameter `:name`. No empty segment, `%`, `?`, `#`, `.` or `..`,
   and no wildcard; `match_route` compares `**` as a literal today, so the reserved table's prefix
   notation is a property of the table, not a matcher feature.
2. A request path is split on `/`; a single trailing `/` is dropped; an empty interior segment matches
   nothing (404).
3. Literal segments compare byte for byte on the raw segment; a parameter is percent-decoded once,
   after matching; a malformed escape matches nothing.
4. Reserved prefixes are tested on the normalised path before any tenant route.
5. **Precedence:** most literal segments wins (as `match_route`, `project.rs:48`); two routes whose
   patterns overlap with the same literal count (`/posts/:a` and `/posts/:b`; `/a/:x` and `/:y/b`) are
   refused by the kernel from set 1, so order never decides for stamped routes. Grandfathered overlaps
   (3.5 item 4) break by view id order in both implementations.

The edge table uses this grammar too, plus one extension only platform rows may use: a trailing
wildcard segment, ranked below a non-wildcard pattern at equal literal count, with `GET /*page` last
(`bff-kernel.md` 4.3). Tenant routes never get it, so rules 1 and 5 are unchanged for them.

A conformance test runs one path corpus (`tests/routes/corpus.json`) through both implementations and
the gateway's reserved-prefix projection, including parameter patterns against reserved names and the
edge table's rows.

### 5.4 Precedence on `S_t`

1. Reserved prefixes (platform, never tenant).
2. Tenant `site` screens (by 5.3).
3. Yieldable platform public screens (front page, article, topics, ...) while the tenant has no screen
   there; deleted after migration (8.3).
4. The tenant's not-found screen, else the platform's.

Every page now needs the manifest; the BFF inlines the viewer's manifest, shell part and theme part
into the bootstrap (8.1).

## 6. Theme as validated tokens

### 6.1 Shape

The `theme` element stores the **resolved token map** for both schemes, plus the seeds it came from:

```jsonc
{ "theme": {
    "base": "fieldnotes", "rules": 1,
    "seeds": { "accent": "#3f6b4a", "neutral": "warm", "density": "regular" },
    "tokens": { "light": { "surface": "#f4f1ea", "accent": "#3f6b4a", "radius-1": "2px", ... },
                "dark":  { ... } } } }
```

`tokens` is tenant-supplied data, typically produced by substrate's derivation from `seeds`. The kernel
checks `tokens`; `seeds` are kept for re-editing and for the 3.5 job's repair, and are not a guarantee.
A later change to the derivation recolours no tenant because the stored map is what is served.

**No reader trusts `seeds`.** The kernel does not check them beyond the `ui` byte cap (`MAX_UI_BYTES`, section 2);
the author tool and the seed compiler refuse invalid ones before an intent exists (`seeding.md` 2.4,
`seed.theme-seed-invalid`), which is a convenience, not a control. The served theme part carries
`tokens` only. The one consumer, the 3.5 job, derives new `tokens` from them, which the kernel checks
like any others, and falls back to the base preset when derivation fails.

**Both schemes are required.** The visitor's light/dark toggle is chrome a shell cannot remove
(section 7), so a theme that offered one scheme would meet a toggle with nothing to show.

**A missing token resolves to the base preset's value**, at check and at serve time. Adding a token to
the catalogue is therefore a widening (3.5).

Token types, against the catalogue's real types (35 colour, 28 length, 5 number, 4 family, 3 shadow,
2 duration, 1 easing; `ui-catalogue.jsonc:12-90`):

| Tokens | Accepted | Why |
|---|---|---|
| Colour, except the `Fixed` group | `#rrggbb`, stored lower-case | |
| `Fixed` group: `swatch-*`, `qr-ground` (`:39-47`) | the base preset's value only (platform-only) | swatches name the accent choices; a dark `qr-ground` makes platform QR codes unreadable |
| Fixed-unit length (`text-xs`, `text-sm`, `space-*`, `radius-*`, `border-*`, `size-control`, `width-*`) | a number with the token's one unit (`rem` or `px`, as the presets use it) within the token's range | the range cap is what refuses a pill radius (D-DS-31) |
| `tracking-display` | a number with `em`, in a range (proposed -0.05 to 0.05) | presets use `-0.01em` and `-0.022em` (`:121,187`) |
| Fluid length: `text-md` to `text-3xl`, `gutter` | the base preset's value only, until the catalogue gains named fluid scales | presets use `clamp(... rem + ... vw, ...)` (`:128,182-186,193`); accepting `clamp` and `vw` would reopen the CSS-function grammar |
| Number (`leading-*`, `density`, `image-dim`), duration (`ms`) | a number in range | |
| Family, shadow, easing | the base preset's value only, until the catalogue gains named scales | shadows are per-preset strings; family pairings are a design-system.md proposal |

No free strings, no `url()`, `var()` or `calc()`, no fonts by URL. Every range is a catalogue addition
and must include every shipped preset's value (a generated test).

### 6.2 The kernel's check, in integers

In the kernel crate, from a generated table of the catalogue (token types and ranges, `contrastPairs`,
each shipped combination's values, `acceptedShortfalls`):

1. Every token of both schemes is present (after base fill-in) and of its type and range.
2. Every pair of `contrastPairs` (text 4.5, non-text 3) meets its minimum in both schemes, by the
   conservative integer scheme of `guarantees.md` 3.5: per-channel lower and upper tables at a fixed
   scale, exact integer weights 2126/7152/722, the lower luminance rounded down and the upper rounded
   up, and the orientation chosen per pair by the test, so a pair the integer test accepts passes the
   real formula whichever colour is lighter.
3. **Shortfalls.** A pair listed in the base preset's `acceptedShortfalls` for a scheme is held to its
   floor instead of its minimum only when the pair's two values occur **together in one shipped
   combination** (preset, paper variant, accent variant, scheme) of that preset. The generated table
   holds, per shortfall pair, the finite set of such value pairs; the test is membership. A tenant can
   keep any shipped paper as it is, but cannot mix tokens from different variants into a combination
   the floor was never measured for, and cannot introduce a shortfall.

Measured over every shipped combination (a scratch script over `ui-catalogue.jsonc`, float formula):
every pair below its minimum is one that `acceptedShortfalls` lists, accent variants change none of
them, and each is over its floor:

| Paper | Scheme | `border-strong` and `control-border` on | Ratio | Floor |
|---|---|---|---|---|
| linen (default) | light | `surface` / `surface-sunk` | 2.948 / 2.615 | 2.9 / 2.6 |
| linen | dark | `surface-raised`, `surface-overlay` | 2.995 | 2.8 |
| stone | light | `surface-sunk` | 2.677 | 2.6 |
| stone | dark | `surface-raised`, `surface-overlay` | 2.965 | 2.8 |
| chalk | light | `surface-sunk` | 2.759 | 2.6 |
| chalk | dark | `surface-raised`, `surface-overlay` | 2.879 | 2.8 |

Neutral has no pair below its minimum. Reviewer B's integer reproduction of the scheme passes every
shipped pair with a tightest margin of 2.6128 against the floor 2.6, so the margin is small and a test
asserts that every shipped combination passes the integer check.

Proved today: `onColour_meets_aa`, `search_finds`, `checkTheme_iff` (`Contrast.lean:44-83`), which take
one luminance per token and are not this check. The theorem to add is `guarantees.md` 3.5's
`checkThemeB` over lower and upper bounds, plus the 3:1 minimum and the shortfall membership; the
`Contrast.lean` header (which describes float rounding, `:11-14`) is updated with it. This puts the
tenant contrast check in the kernel, where `guarantees.md` 3.3 now places it.

### 6.3 From tokens to styles, with no CSS text

- Stylesheets stay platform files that read only custom properties. No CSS is generated from tenant
  values anywhere.
- The token map travels as JSON (theme part, bootstrap). The main thread checks each value against its
  type again and writes it with `documentElement.style.setProperty` (CSSOM, allowed under
  `style-src 'self'` with no `'unsafe-inline'`, `routes.rs:2610`).
- **Per scheme.** Inline custom properties override every `[data-scheme]` and `prefers-color-scheme`
  rule, so the main thread holds both maps and re-applies the active scheme's map on `system_theme`
  (`main.js:130`) and on the visitor's toggle (`shell.js:64`).
- **Reduced motion.** The same override would defeat the generated rule that sets `--dur-quick` and
  `--dur-settle` to `0ms` under `prefers-reduced-motion` (`tokens-fieldnotes.css:277-282`; catalogue
  `"reduced": "0ms"`, `ui-catalogue.jsonc:83-84`). So the main thread writes each token's catalogue
  `reduced` value while `matchMedia('(prefers-reduced-motion: reduce)')` matches, and re-applies on its
  change.
- **The Dom model must grow.** `Client/Dom.lean` proves no attribute named `style` is ever set
  (`script_output_sets_no_handler_style_or_url`, `:16-21`). Add an op `setToken(name, value)` with
  `name` from the catalogue token list and `value` from the typed grammar, and a theorem that no other
  style write exists (`guarantees.md`).
- First paint: the token map goes into the bootstrap JSON, never into a `<style>` element or attribute.
  The `data-accent`/`data-paper`/`data-theme` attributes (`routes.rs:2450-2453`) stay during migration.

**Authority changes.** Today accent and paper are fields of the publication record, writable by
whoever its policies allow (the desk settings form, `update.js:418`). As a `ui-element` the theme is
published like the rest of the definition (8.2): owner, step-up. This is a product change to announce.

Rejected: a per-tenant stylesheet generated on the server (a serializer bug becomes CSS injection);
other colour syntaxes; `clamp()`/`vw` in the length grammar; per-component restyling (tier-2 CSS,
`tenant-code.md`); constructable stylesheets (`replaceSync` takes CSS text).

## 7. Navigation, header, footer and chrome

The `shell` replaces the masthead and colophon (`shell.js:32-85`):

```jsonc
{ "shell": { "audience": "anyone", "view": "site",
    "header": { "id": "h", "block": "stack", "children": [
      { "id": "name", "block": "site-name" },
      { "id": "main", "block": "menu", "bind": { "nav": "main" } },
      { "id": "find", "block": "search-box", "props": { "target": { "screen": "publication_site__search" } } },
      { "id": "me", "block": "account-tools" } ] },
    "footer": { "id": "f", "block": "columns", "children": [
      { "id": "colophon", "block": "field", "bind": { "section": "site", "field": "colophon" } },
      { "id": "legal", "block": "menu", "bind": { "nav": "legal" } } ] } } }
```

```jsonc
{ "nav": { "id": "main", "entries": [
    { "label": "Essays", "target": { "screen": "publication_site__home" }, "current": ["/", "/posts/:slug"] },
    { "label": "Desk", "target": { "platform": "screen-desk" }, "audience": "session" },
    { "label": "Mastodon", "target": { "href": "https://example.social/@x" } } ] } }
```

- A target is a tenant screen id with params, a platform screen id (resolved to its `M_t` address), or an
  absolute `https:` or `mailto:` URL. That rule is a **new kernel check**: `safeUrl` also accepts
  `http:` (`web/src/components/dom.js:89-92`). `current` entries use the route grammar of 5.3.
- Shell variants and nav entries are selected per class when parts are built (section 4); first match
  wins as `Visibility.lean` `select_sees`, `select_first` model it.
- **Platform chrome a shell cannot remove:** the live-connection status, toasts and announcements, the
  skip link, and the visitor's light/dark toggle. `account-tools` draws the platform's sign-in/out
  control (which goes to `/_strata/sign-in`); a tenant may place it, not replace it.
- The generated navigation (`screens.js:49`) becomes the default `nav` of the `publication_site`
  product. Platform entries (`Desk`, `Settings`) may be placed or hidden, not pointed elsewhere.

## 8. Live update, publishing, migration

### 8.1 Flow and notices

Today a `ChangeSchema` commit emits `SchemaChanged`, which becomes `Notice::Schema { version }`
(`subscribe.rs:271,454`); the page refetches the manifest (`update.js:625`), keeps parts still listed,
holds a replaced part until its successor arrives (`tenant-ui.js` `acceptManifest`, `held`) and ignores
an older manifest (`manifestIsOlder`). Verified for the accent in a headless browser (shared brief; not
re-run here).

Proposed, following design-system.md's serving model (`:1096-1105`):

- **Interface notices carry the viewer's manifest hash, not the schema version.** On a schema commit
  the backend recomputes the narrowed manifest hash for each `(class, vector)` key held by a connected
  socket (bounded by the distinct keys connected) and sends `Notice::Interface { hash }` only to
  connections whose hash changed. An admin-only change therefore refetches nothing on public pages, and
  a non-builder never learns the schema version. Builders (manage sessions with schema rights) keep
  `Notice::Schema { version }`.
- **`Notice::Release { hash }`** (the notice `tenant-code.md` 4.9 refers to): emitted when a release is
  published, to every connection of that tenant on `S_t`; it carries the release manifest hash only.
- Every page holds its class's narrowed manifest; the bootstrap inlines `{ manifest, shell part, theme part }`.
- **Manifest ordering: latest request wins** (`guarantees.md` 3.4, channel 6). Site manifests carry
  no `schema_version`, so `manifestIsOlder` (`tenant-ui.js:79-81`) goes. The server only ever returns
  the current narrowed manifest, so the frontend kernel numbers its manifest requests, as it numbers
  part requests (`asked`, `tenant-ui.js:52-53`), and drops a reply that answers an earlier request than
  the latest one it sent. This assumes a request is served from a snapshot no older than one the page
  has seen (one store today; read replicas would need a check, `guarantees.md` open question 9).
- **Stale bootstrap.** A publish between the BFF building the HTML and the socket subscribing sends no
  notice, and the first `welcome` re-reads the view, not the manifest (`update.js:598-604`). The view
  reply gains the viewer's `manifest_hash` from the same snapshot; the frontend kernel refetches the
  manifest whenever it differs from the held one, and on a build id change (section 4).
- A notice may change the viewer's class or vector (membership, `update.js:629`): the manifest is
  refetched.
- Changed `shell` and `theme` parts apply without reload (theme by re-applying the active scheme's map,
  shell by redrawing the frame).

### 8.2 Draft, preview, publish, rollback

- **Draft.** One interface draft per tenant outside tenant state, compare-and-swap, as design-system.md
  specifies (`Loop.lean` `draft_steps_frame`, `no_stale_draft_write`). Not built: there is no interface
  draft store in `crates/backend` (only content drafts).
- **Preview is drawn only on `S_t`, with site rights only.** The author starts it on `M_t`; `M_t`
  issues a single-use, 60-second preview code carried to `S_t/_strata/preview` and redeemed like the
  site code (`tenant-code.md` 4.2 steps 3-4: bodyless 303, burnt on first presentation, bound to a
  verifier cookie; a `site_codes` row with `purpose: preview` and the draft revision). It yields a
  **site-scope** session row (`site_sessions`, `purpose: preview`, 15 minutes) for `Principal::Site`
  of the author, so its data is exactly what the site plane would serve that author as a site
  session: object types with `site` in their `read` set, roles capped by the site ceiling (never
  `owner`), the personal-data rule (`tenant-code.md` 4.2). It differs from a site session in two ways
  only: `definition_for` reads the **draft** definition instead of the published one, with surface
  `site` (the draft's `manage` screens are dropped), and every write is refused (`forbidden`). Manage
  data cannot appear in a preview by construction: the site plane serves no `manage` row
  (`STRATA_SURFACE=site`, `bff-kernel.md` 4.2, `isolation-aws.md` 4.5). Cookie `__Host-strata_preview`, `Secure; HttpOnly;
  SameSite=Lax; Path=/; Max-Age=900` (`Lax` as the site cookie, owner decision 4, because it is set at
  the end of a navigation that began on `M_t`). Its request token is the site token (`isolation-aws.md`
  C10); script on the page, a third-party origin the owner declared (decision 7) included, gains the
  draft definition, which is tenant data every owner reads on `M_t` anyway, and the author's capped
  site reads, which that script already has while the author browses `S_t` signed in. Preview tests:
  8.4. `M_t` never draws the tenant's theme, shell or blocks (5.1).
- **Publish is one change.** A new schema change kind `ui-replace` carries the whole canonical `ui`
  member, counts as one change against `MAX_SCHEMA_CHANGES` and is bounded by `MAX_UI_BYTES`; the
  kernel diffs it against the stored member to find the changed elements it stamps-checks, ownership-
  checks and rule-checks. A definition publish is therefore always atomic: visitors never see an
  intermediate site. Owner with step-up; per owner decision 1, an audit entry, a notice to every owner,
  one-click rollback and an optional per-tenant "require two owners" setting. Installs that also add
  objects, queries or views past 200 changes use design-system.md's staged path with the `ui-replace`
  as the **last** stage, so no screen is drawn before its data exists (`seeding.md` relies on this for
  full products). The 3.5 job uses the same shape.
- **Every schema commit goes through one function.** `commit_schema(app, intent, authority)` in the
  backend, where `Authority` can be constructed only by the step-up check (owner plus fresh step-up,
  `products.rs:10-12`, `lab_apply.rs:13-14`) or as the platform job principal (the 3.5 job, seeding and
  provisioning through `seed.rs` and `provision.rs`). That principal is `Principal::PlatformJob`
  (`seeding.md` 2.6): distinct from `Principal::System`, the identity jobs and automations act as, and
  constructible, with its `Authority`, only by the install module and the 3.5 job; no contract, route,
  job kind or automation step can name it. A test asserts that nothing else passes an
  `Intent::ChangeSchema` to `execute`: today intents are built in backend modules (`change_audit.rs`,
  `inbox.rs`, `lab.rs`, `lab_apply.rs`, `ledger.rs`, `settings.rs`, `worker/commands.rs`) and in
  substrate (`affordance.rs`, `bundle.rs`, `product.rs`, `staged.rs`, `stages.rs`), and executed by
  `seed.rs`, `provision.rs` and `product_segments.rs`, so a list of builders would miss executors and
  any new substrate builder.
- **Rollback.** Keep the last 20 published `ui` members (canonical encoding, by hash) in a definition
  history outside the schema. Rollback publishes an old one as a new `ui-replace`; its changed elements
  are re-stamped with the current set and must pass it. The dry run lists elements that fail; the owner
  chooses to orphan them (3.5 item 8, tenant-owned only) or not to roll back.
- **Products vs tenant edits.** Product-owned screens change by upgrade; tenant edits to them are
  overlays, so an upgrade never silently drops a tenant change.

### 8.3 Migration of fieldnotes and tidewater

Both use `tenants/_templates/publication.json`; they differ in records and `accent`/`paper`
(`fieldnotes/tenant.json:25-26`: `moss`, `linen`; `tidewater/tenant.json:17-18`: `ink`, `stone`).
Neither sets a preset, so both resolve to fieldnotes (`routes.rs:1517-1522`).

1. **Fix D1-D5.**
   a. **D1 first, as its own task:** the backend resolves the caller's identity in `/internal/ui`,
      which `of_site` does not do today (`backend/src/ui.rs:5-7,19-34`), then filters the manifest and
      guards parts (1.2).
   b. The phase-1 limits of section 2, the 3.3 caps, the definition and narrowing caches, the
      `/api/ui` rate, D4's bound, D5's header compare.
   c. The anonymous reply cache with footprint invalidation (after `revision` leaves site replies)
      and a **two-pool** budget: anonymous 30% with the per-source share, signed-in 70%; counters
      shared through `quota_add` (3.7). Surfaces do not exist yet, so the manage reserve waits for
      step 2.
2. **Rule set 1, expand then contract (3.5 item 7).** First the kernel refactor of 3.5 item 2
   (attributed problems, prior schema passed in). Release A knows set 1; release B makes it current
   and runs the 3.5 job with the data migration of 5.2 (explicit `surface` on every view, screen and
   object type, corpus products under `/apps/`), whose dry run lists anonymous views over the
   preflight share (3.7). With it: the origin split (`tenant-code.md` 7), the surface gate, the
   edge-table projections, platform screens binding views by id, one matcher, and the budget split
   into the three pools of 3.7 (signed-in 70% becomes manage 40% and site signed-in 30%), each charged
   on its own plane. A replay test over a pre-migration journal must agree fully.
3. Ship the catalogue, tree interpreter, `shell`/`nav`/`theme`, class serving; inactive while no tenant
   has them. Mark public platform screens yieldable.
4. Build `publication_site` whose screens reproduce today's pages (custom bodies, or `auto-screen` where
   the page is a product screen today). Prove parity with `scripts/shots.mjs` per tenant, including
   pages with empty and non-empty sections.
5. **Install it into both tenants by the normal path, with a theme that passes the kernel check.** The
   install also defines the site view (id `site`, route `/_strata/site`, 3.2). The
   base preset comes from the record's `theme` field, else the `ui_theme` setting, else fieldnotes. The
   `tokens` are that preset's values for the tenant's paper and accent variant, with `{token}`
   references resolved (`ui-catalogue.jsonc:8`), checked by a test against `tokens-<preset>.css`. Why
   that passes 6.1-6.2 for both tenants:

   | Check | fieldnotes (linen, moss) | tidewater (stone, ink) |
   |---|---|---|
   | Colours | `#rrggbb` from the preset and variant | same |
   | `Fixed` group | base values | base values |
   | Fixed-unit lengths | `rem`/`px` values; ranges include every preset value by construction | same |
   | `tracking-display` | `-0.022em`, in range | same |
   | Fluid lengths (`text-md`..`text-3xl`, `gutter`) | equal the base preset's `clamp(...)` values | same |
   | Family, shadow, easing, durations | base values; `120ms`, `520ms` in range | same |
   | Contrast minima | all pairs pass except the six linen shortfall pairs per scheme (6.2 table) | all pass except stone's (6.2 table) |
   | Shortfalls | each value pair occurs in the shipped (fieldnotes, linen, moss) combination; ratios 2.615-2.995 over floors 2.6-2.9 | each occurs in (fieldnotes, stone, ink); 2.677 and 2.965 over 2.6 and 2.8 |

6. Keep reading `accent`/`paper` for one release, then drop the fields and constraints, the per-view
   `site` sections and the BFF's `site`-section theme path.
7. Delete the yieldable platform screens, builders, renderers and generated public navigation.

### 8.4 Tests this design adds

Already stated above: the replay test (3.5, 8.3 step 2), the route conformance corpus (5.3), the
perturbation test (section 4), cache-key tests (T6), `shots.mjs` parity (8.3 step 4), every shipped
theme combination passing the integer check (6.2), the `commit_schema` caller test (8.2). New:

| Test | Asserts |
|---|---|
| Pool accounting | a read on each surface and session charges only its pool; anonymous traffic never charges the manage counter; two processes of one plane share one counter; a site-role `quota_add` cannot touch a manage key |
| Per-source share | with `C` = 23,600 a third uncached home read from one source in a minute is `throttled` while a second source is served; the preflight refuses an anonymous view with page charge over `P/4` and names it |
| Footprint invalidation | a cached anonymous reply of a view whose policy reads the author through a reference is dropped when the author record changes so the row becomes unreadable; the next read is a miss and omits the row. Also: a clock-reading view is never cached |
| Feed lag | a process whose event feed is held back past 2 s serves no hits; it serves hits again after catching up |
| Rollback guard | deploy tooling refuses a rollback to a release that does not know the highest `rules` stamp in a store |
| Main-thread token re-validation | a theme part carrying a hostile value (`"red; background:url(x)"`, `var(--x)`, an out-of-range length) reaching the main thread is not written by `setToken` and is reported |
| `frozen` | `frozen: true` from a tenant principal, from `System`, or from `PlatformJob` on an element stamped `ctx.rules`, is refused; a bundle carrying `frozen` is refused at specc; frozen elements count toward `MAX_UI_BYTES`; an unfreeze colliding with a live route is refused |
| Preview scope | a preview session reads no object type outside the `site` read sets, no draft post for an author without an `edit` pair, no `manage` screen of the draft, and every write is refused; its cookie attributes are exactly those of 8.2 |
| Object surfaces | after migration every template public view reads its rows on `S_t`; a bundle whose `site` view reads a `manage`-read type is refused (`bundle.surface-mismatch`) |

## 9. Security in the data tier

Attacker: a tenant owner, or an agent for one, who can write any definition the kernel accepts and any
records, and can lure visitors (its own, or people who also hold accounts at other tenants); also any
anonymous HTTP client. Goals: run script, read data they should not, exhaust shared capacity, harvest
credentials, learn admin structure.

| # | Threat | Control | Evidence today / work needed |
|---|---|---|---|
| T1 | XSS through values, props, labels | No block takes HTML; text nodes only; allowed elements and attribute names; URL policy; constrained Markdown | `Client/Dom.lean` (three theorems); `markdown.rs:1-6`; CSP with Trusted Types (`routes.rs:2610`). Work: new blocks render through `dom.js` and join the Dom model's element list |
| T2 | CSS injection through tokens | Typed tokens checked in the kernel and again on the main thread; `setProperty` on custom properties only; no generated CSS; no `clamp`/`calc`/`var`/`url` | Today: names from fixed lists, test with `"><script>` and `url(//evil)` (`theme.rs:87-113,137-142`). Work: 6.1-6.3, `setToken` in the Dom model |
| T3 | Hostile links and images | Targets are screen ids or `https:`/`mailto:`; images are file ids with addresses minted per read; markup files refused | `safeUrl` accepts `http:` too (`dom.js:89-92`); `sniff.rs:6`. Work: kernel target check, `assets` map |
| T4 | Exhaustion by huge definitions | Byte, element, view, screen, block, depth caps; header compared by version outside the lock (D5); class and narrowing caches; bounded rebuild on a miss; `/api/ui` rated | None exist today (D2, D5). Work: 8.3 step 1 |
| T5 | Expensive pages | Blocks add no reads; per-view budget with the shell counted; queries-per-view and scan caps; publish preflight; bounded fallback | `query_budget.rs`, `ops.rs:944-946`; fallback unbounded today (D4) |
| T6 | Cross-tenant leak through bindings | Names resolve only in the tenant's schema; reads under `ctx.tenant`; part guard per viewer manifest; every cache key includes tenant | `backend/src/ui.rs:5-7,67-73`. Work: cache-key tests for class, narrowing and anonymous reply caches |
| T7 | Phishing by imitating platform screens | Structural (owner decision 3): no credential screen on `S_t`; sign-in only on `M_t`, which never draws tenant theme, shell or blocks; reserved prefixes; platform screens read views by id; manage opens only with attested, device-bound keys from an allow-listed model, never synced passkeys, and nothing typed (owner decision 10) | Today sign-in is on the tenant's styled origin and fed by a path-matched tenant view (D3). Work: `tenant-code.md` 4.1-4.2, `isolation-aws.md` 3, section 5. Residual: a lookalike form on `S_t` can collect a site-member password of that tenant, bounded as `isolation-aws.md` C3 |
| T8 | Disclosure of restricted structure or schema | Parts built per class and narrowed per audience vector; part guard; no audiences in served parts; anonymous parts withdrawable within 300 s | Today every part goes to every visitor (D1). Work: section 4; perturbation test |
| T9 | Admin UI exposed by restructuring | Platform admin stays code on `M_t`; tenant admin screens are `manage`, under `/apps/`, manage sessions only | `admin_needs_role`, `admin_never_to_default_member` are model theorems; not built |
| T10 | Unauthorised definition change | `commit_schema` with an `Authority` only step-up or the platform job can make; audit, owner notice, optional two owners | `products.rs:10-12`. Owned by the backend shell |
| T11 | Replay of an old definition to a client | Latest-request-wins manifest ordering (8.1); content hashes; build id | Today `tenant-ui.js` `manifestIsOlder` (by `schema_version`), `acceptManifest`. Work: request numbering for manifests |
| T12 | Stale site after publish | `manifest_hash` on every view reply; interface notices | Window exists today (`update.js:598-604`) |
| T13 | One anonymous client drains a tenant's budget, locking out its pages and its owner | Anonymous reply cache invalidated by the full read footprint; budget pools with a 40% manage reserve, counters shared per plane; per-source share `s ≥ 2·C` with the preflight at `P/4`; edge rate rules | Today one budget per tenant (`ops.rs:944-946`), about 21 uncached home reads a minute against a 600-a-minute source rate, counted per process (`query_budget.rs:13-14`). Work: 3.7, tests 8.4 |
| T14 | A tenant form on `M_t` asks for a secret under the trusted domain | `/apps/` prefix only; `"manage"` audience only; no `password` control and no hint field in the tenant UI model; labelled tenant region; manage opens only with attested device-bound keys (owner decision 10) | No such check today (`kernel/src/ui.rs` has none; `UiControl::Password` exists). Work: 5.1 rules 1-5. Residual: a `text` control can ask a manage user for their site password, bounded as C3 |
| T16 | Tenant or third-party script on `S_t` reads the preview token and uses it for more than the draft | Preview session is site scope (`Principal::Site`, capped roles, `site` read sets), reads only the draft definition beyond a site session, refuses every write; the site plane serves no `manage` row | Not built. Work: 8.2, preview tests 8.4 |
| T17 | A tenant sets `frozen` to escape checks and caps | `frozen` kernel-only (`PlatformJob` and a superseded stamp), refused in bundles; frozen elements still count toward aggregate caps; unfreeze fully checked | Not built; `Context` carries no authority but carries `principal` (`types.rs:5657-5680`). Work: 3.5 item 8, tests 8.4 |
| T18 | Stale cached reply shows a record that has become hidden | Footprint invalidation from `DependencyGraph`; clock-reading views uncached; no hits from a process more than 2 s behind the event feed | Today `depends_on` misses policy reads (`ops.rs:887-913`, `read.rs:97-119`). Work: 3.7, tests 8.4 |
| T15 | A platform release locks tenants out or breaks replay | Rule sets with per-element stamps, context-recorded set, expand-then-contract releases, a closing window with freeze | Not built; today every new check applies to all data and history (1.1). Work: 3.5 |

Owners: T1, T3 frontend kernel and main thread (Dom model); T2 kernel plus main thread; T4 kernel
(caps), storage (D5) and backend (caches); T5, T6, T13 kernel `read` plus backend loading, caches and
budget; T7, T14 kernel (route and control refusals) plus `tenant-code.md` and `isolation-aws.md`
(origins, credentials); T8 substrate `definition_for` plus the backend's part guard; T9 kernel; T10
backend shell; T15, T17 kernel and the backend job; T16 backend (site sessions) and gateway (redeem);
T18 kernel (`DependencyGraph`) and backend caches. Every Lean citation above is a model of the design;
none is linked to an implementation today (`guarantees.md` section 2).

## 10. Where the code lives

| Work | Crate / module | Kind |
|---|---|---|
| `shell`, `nav`, `theme`, `screen.body`, `surface`, `rules`, `frozen`; `Context.rules`; `ui-replace` | `specifications/boundary.jsonc` (`ui-element` `:2866`, `ui-screen` `:2867`), generated into `model-core` | spec |
| Block catalogue, token units, ranges and scales, shortfall value pairs | `specifications/ui-catalogue.jsonc`, generated Rust (kernel crate) and JS tables | spec |
| Edge table columns and non-contract rows; reserved projections | specc, per `bff-kernel.md` 4.3; projections into `model-core` | spec |
| Structure, limits, reserved routes, `/apps/` rule, credential controls, route grammar and pattern uniqueness, theme and integer contrast check, rule sets and stamps, `frozen` rule, `audience` checks, required view/screen `surface` | `crates/kernel/src/ui.rs`, `schema.rs`, `limits.rs` | kernel |
| Attributed problems: `problems_between(prior, next, rules) -> Vec<Problem>` replacing `TenantSchema::problems` strings and the `problems[0]` report | `crates/kernel/src/schema.rs:686-701`, `transition.rs:2404-2406` | kernel refactor |
| Read footprint of a view for cache invalidation | `crates/kernel/src/dependencies.rs` (`DependencyGraph`), called by the backend per schema version | kernel (pure), backend |
| Theme derivation, `definition_for`, narrowing by vector, `ui::orphan`, change planner stamps, canonical route matcher | `crates/substrate/src/ui.rs`, `theme.rs`, new `route.rs` | substrate |
| Header compare by version, one header per view read | `crates/storage-sqlite/src/lib.rs`, `crates/backend/src/view_load.rs` | storage, backend |
| Class, narrowing and anonymous reply caches and their event-feed follower; part guard; budget pools on shared `quota_add` counters; view `shell`, `assets` (with the viewer's file read check), `manifest_hash`; fallback bound; pool preflight; draft store; history; `commit_schema`; rule-set job; interface notices; preview sessions | `crates/backend` (`ui.rs`, `ops.rs`, `query_budget.rs`, `quota.rs`, `hub.rs`, `view_load.rs`, `files/access.rs`, new `interface_drafts.rs`, `worker`) | backend shell |
| Bootstrap inlining and theme from the element | `substrate::shape_page`, sealed by the gateway (`bff-kernel.md` 3.6) | substrate |
| `/api/ui` rate via `rated`, preview redemption | `crates/bff`, then the gateway kernel (`bff-kernel.md`) | gateway |
| Author-time checks, new codes (incl. `bundle.surface-mismatch`, `bundle.frozen-reserved`); writing `surface: manage` when omitted | `crates/spec-compiler/src/bundle_ui.rs` | specc |
| Precedence, manifest always, `manifest_hash` refetch, re-read coalescing, tree interpreter, JS matcher | `web/src/kernel/update.js`, `tenant-ui.js`, `compose.js`, new `route.js` | frontend kernel |
| New renderers, shell renderer, per-scheme and reduced-motion token application | `web/src/views/patterns/`, `shell.js`, `main.js` | main thread |
| `publication_site` product | location decided by `seeding.md` | data |

## 11. Alternatives rejected

- **Blocks that carry their own queries.** Every block becomes a read path to authorise and budget, and
  the covering load loses its one-snapshot property.
- **A separate site-definition store.** Duplicates versioning, ownership, notices and checks.
- **Screen bodies as content-addressed blobs outside the schema header.** Keeps the header small but
  adds a second store and breaks one-commit atomicity of a publish. Revisit if `MAX_UI_BYTES` after D5
  is too small for `seeding.md`'s full product.
- **Audience as a browser-side filter over one public definition.** Leaks admin structure and schema
  shapes.
- **Theme derivation inside the kernel check.** The kernel cannot call substrate and holds no floats.
- **Expanding presets into per-section blocks.** Region placement depends on the data (3.6).
- **Per-section budget admission.** See 3.3.
- **Applying new checks only to changed elements, with no stamps.** An element changed under set `k+1`
  is unchanged in the next intent and would then be judged by whichever set the kernel picks; replay
  would still re-decide history under today's rules. Stamps plus the recorded context fix both.
- **A tenant-level rule-set version.** Cannot express a schema that holds elements accepted under
  different sets, which every tenant has during a migration.
- **No tenant screens on `M_t`.** Forces product admin screens (member lists, bulk edits) onto `S_t`,
  which `tenant-code.md` 4.2 classifies `manage` regardless; the `/apps/` region keeps them on `M_t`
  without tenant code or styling there.
- **Allowing `clamp()` and `vw` in theme lengths.** A CSS-function grammar in the data tier, for a
  look the named fluid scales give.
- **A per-tenant budget with no pools.** One anonymous client locks out the owner (T13).
- **Same-origin sign-in with a locked frame for data-tier tenants.** A tenant-styled origin can surround
  any frame with lookalike content.
- **Free CSS-like style props on blocks.** A styling language that bypasses the contrast check.

## 12. Open questions

1. Closed (owner decision 12, 2026-11-28): a 40% manage reserve plus the anonymous reply cache (3.7).
   The 30/30 site split, the per-source formula and the `P/4` preflight are tuning values; on the
   default plan they allow one scan per anonymous page. Is that acceptable for the default plan, or
   should the default cost quota rise?
2. Is `MAX_UI_BYTES` (target 1 MiB after D5) enough for `seeding.md`'s engagement product, or do bodies
   move to blobs?
3. The window before the interpreter drops a superseded rule set is decided at 90 days (owner
   decision 13, 2026-11-28; 3.5 item 8). Still open: does freezing third-party product elements need
   the publisher's consent?
4. Clock-dependent views are not cached (3.7). Should they get a short time to live, accepting that a
   record whose visibility window has closed stays visible to anonymous visitors for that long?
5. Should a tenant's not-found screen that fails its check or read fall back to the platform's
   (proposed: yes, always)?
6. Fonts beyond the vendored pairings: platform-reviewed additions only, or tenant font files (binary
   assets, arguably tier 2)?
7. Does `M_t` show the tenant's name and logo at all, and how is the `/apps/` region labelled, given
   `isolation-aws.md`'s answer to what the user checks?
8. How many published definitions to keep for rollback (proposed 20), and can the event log already
   reconstruct a past `ui` member (not verified)?
9. Closed (owner decision 11, 2026-11-28): `crates/gateway-kernel` for edge security, substrate for
   page content (1.3).
10. Is a 2-second bound on cache staleness across processes (3.7) right, and does the cross-plane
    committed-event feed that live notices need have an owner doc (today `hub.rs` is in-process)?

### Cross-document items

Owned by the other docs. Every item is **done** (round C3); the list is kept as the record.

- `tenant-code.md`: nothing. Its section 9 round 3 item 1 is applied here: object rows in 5.2, 8.3
  step 2, the site view's `publication` read (3.2), `bundle.surface-mismatch` (section 2), the `rated`
  exemption of `/_t/` and `/_strata/sdk.` (5.2).
- `bff-kernel.md`: its section 11 items 5-6 are applied in 5.2 (surface set with `account`, two rows
  per plane, `snake_case`, `plane` and `headers`). **Done** there: 4.3 reads `publication` as `{read:
  [site, manage], write: [manage]}` (`tenant-code.md` 4.2 "Public reads").
- `isolation-aws.md`: **done** in its 4.5 and 3.2: (a) `quota_add` prefixes the counter key with the
  caller role's plane, so the site runtime cannot spend the manage reserve (3.7); (b) the C9 row covers
  the preview code (`purpose: preview`) and the C10 row the preview session's site token (8.2); (c)
  `site_codes` and `site_sessions` gain `purpose`.
- `guarantees.md`: **done** in its 3.4 channel 11: obligation C1 names the full read footprint
  (`DependencyGraph`) instead of `depends_on`, and the 2-second feed bound.
- `seeding.md`: nothing; its 2.1 "an omitted one is `manage`" holds at the tool level (section 2). Its
  item for 8.2 (`Principal::PlatformJob`) is applied there and in 3.5 item 8 (`frozen`).

## Review log

| Round | Finding | Severity | Resolution |
|---|---|---|---|
| 1 | A-F1 budgets exist | blocker | Fixed: 1.1 table, 3.3 rewritten on `query_budget.rs` (whole-view refusal kept, define-time preflight, anonymous spend), T5 |
| 1 | A-F2 whole-type fallback load | major | Fixed: D4 in 1.2, bound in 3.3 item 4, T5 |
| 1 | A-F3 Visibility vs one public definition | major | Fixed: adopted class-part serving (section 4); Lean citations labelled model-only in section 9 |
| 1 | A-F4 platform pages read tenant views by path | major | Fixed: 1.1 row corrected, D3, 5.2 (view `surface`, reserved prefixes on views, platform screens bind views by id and read only declared sections) |
| 1 | A-F5 preset expansion cannot be exact | major | Fixed: 3.6, presets become one `auto-screen` block; no expansion, hashes unchanged |
| 1 | A-F6 fieldnotes fails the tenant check; type table wrong | major | Fixed: 6.2 item 3 (base-preset shortfalls for unchanged tokens only); 6.1 table rewritten to catalogue types. The finding's count of six shortfalls is eight (`ui-catalogue.jsonc:164-172`) |
| 1 | A-F7 consumers of the per-view `site` section | major | Fixed: 3.2 lists each consumer and its new source; 8.3 step 6 |
| 1 | A-F8 seven patterns, three new renderers | minor | Fixed: 1.1, 3.1 |
| 1 | A-F9 `setProperty` outside the Dom model | minor | Fixed: 6.3 `setToken` op; T2 |
| 1 | A-F10 `/api/ui` unrated, uncached, no totals caps | minor | Fixed: D2, section 2 caps, section 4 cache and rate, 8.3 step 1 |
| 1 | A-F11 reserved list misses server namespaces | minor | Fixed: 5.2 one generated table shared with `is_page_or_view` |
| 1 | A-F12 citations and wording | minor | Fixed: `markdown.rs:11`, `ui-catalogue.jsonc:2`, runtime claim removed, `http:` in `safeUrl`, renderer lines dropped, theme toggle in chrome (7), per-scheme application (6.3), migration reads `theme`/`ui_theme` (8.3 step 5) |
| 1 | B-F1 one definition served to all | blocker | Fixed: stated as present defect D1 with a minimal fix; section 4 class serving; T8 |
| 1 | B-F2 kernel cannot call substrate, no floats | major | Fixed: 1.3, 3.4 table (derivation and expansion before the intent), 6.2 integer check with conservative tables |
| 1 | B-F3 who writes `derived` | major | Fixed: 6.1, `tokens` is tenant-supplied and checked; seeds advisory; hash dropped |
| 1 | B-F4 whole-schema re-check bricks tenants; orphaning has no implementer | major | Fixed: 3.5 (widen-only, two-catalogue window, platform worker job with audit and owner notice, product-owned elements reported); `incremental_valid` no longer cited as covering it |
| 1 | B-F5 schema growth | major | Fixed: section 2 `MAX_UI_BYTES`, `MAX_SCHEMA_BYTES` and counts; blobs as rejected-for-now alternative |
| 1 | B-F6 views route independently; three matchers | major | Fixed: 5.2 (views refused on reserved prefixes), 5.3 one normalisation, pattern uniqueness, conformance corpus |
| 1 | B-F7 T7 over-claims; conflicts with tenant-code.md | major | Fixed: 5.1 sign-in on `M_t` for every tier (owner decision 6), `M_t` never draws tenant theme; T7 reworded with the residual and pointer to `isolation-aws.md`; `password` refusal kept as a lint |
| 1 | B-F8 `/media` is the build directory | major | Fixed: 3.1 images bind file ids, addresses minted per read; T3 |
| 1 | B-F9 stale inlined manifest | minor | Fixed: 8.1 `schema_version` comparison on view replies; T12 |
| 1 | B-F10 step-up is per endpoint | minor | Fixed: 8.2 endpoint test over every `ChangeSchema` builder; T10 owned by backend shell; 6.3 theme authority change |
| 1 | B-F11 cache key misses platform version | minor | Fixed: section 4 key includes definition format version; build id refetch |
| 1 | B-F12 Dom and Contrast proofs | minor | Fixed: 6.2, 6.3, last paragraph of section 9 |
| 1 | B-F13 `/api/ui` outside the rate | minor | Fixed: D2, section 4 |
| 1 | B-F14 site view not counted | minor | Fixed: 3.2 (site view read in the same request, restricted shape), 3.3 item 3 |
| 2 | B-F1 every new rule is a narrowing; replay and rollback | blocker | Verified (route scan: `assets` and the template are the only collisions; replay and `basis` as cited). Fixed: 3.5 rewritten as rule sets with per-element stamps, `Context.rules` recorded in the journal, relational and aggregate rules, serving declines instead of writes blocking, expand-then-contract releases with a rollback guard, closing window with freeze; data migration table in 5.2; `/_strata/` and `/apps/` as the only places new platform paths go; replay test in 3.5 and 8.3 step 2; T15. The template has no `/desk/**` view (it lists `/desk`, `/desk/new`, `/desk/edit/:slug`, `/desk/settings`); 1.1 corrected |
| 2 | B-F2 theme grammar refuses presets; shortfalls vs tidewater; `Fixed` group | major | Verified (fluid `clamp` values, `em` tracking, stone/chalk ratios re-measured). Fixed: 6.1 per-token units, fluid tokens base-only, `tracking-display` in `em`, `Fixed` group platform-only; 6.2 item 3 "one shipped combination" as a value-pair membership table; measured table; 8.3 step 5 shows both tenants pass |
| 2 | B-F3 tenant manage screens vs "platform code only" | major | Fixed: 5.1 rules (only `/apps/<product>/`, manage sessions only, no credential controls as a kernel check, labelled region, platform interpreter only) and the reconciliation with `isolation-aws.md` C1/G4 (files and code, not records); T14; cross-document item. Rejected "no tenant screens on `M_t`" (section 11) |
| 2 | B-F4 anonymous load, number off | major | Verified (cost weight 2, quota 500,000, 600/min source rate, one budget per tenant). Fixed: 3.3 item 5 corrected to about 24; new 3.7 (anonymous reply cache with clock-dependent views excluded, pools with a manage reserve, per-source share, re-read coalescing); T13. The reviewer's "exact" holds only for clock-independent views (`Expr::Now`, `visible_in(..., ctx.now)`) |
| 2 | B-F5 4 MiB on a hot path under a global lock | major | Verified (`lib.rs:938-961`, two loads per view). Fixed: D5; section 2 phase-1 caps (1 MiB / 512 KiB) until the header is compared by version outside the lock and loaded once, then caps from a `ws-bench` measurement |
| 2 | B-F6 window cannot close; theme in the orphan job | major | Fixed: 3.5 item 8 (fixed date, freeze for third-party product elements, theme repaired from seeds, never dropped); missing tokens resolve to base (6.1) so adding a token widens; new contrast pairs are rule-set rules applied on the theme's next change |
| 2 | B-F7 narrowing is per viewer | major | Verified against `Visibility.lean` `dataAud` and `narrow`. Fixed: section 4 narrowing cached by audience vector; bounded rebuild on a miss counted against the source rate, 404 otherwise; `MAX_DECIDING_GROUPS` in the kernel limits (section 2) |
| 2 | B-F8 reduced motion; one-scheme themes | minor | Fixed: 6.3 reduced-motion application; 6.1 both schemes required |
| 2 | B-F9 immutable public parts; manifest caching | minor | Fixed: section 4 `public, max-age=300`, manifest `private, no-cache`, `cf-site` behaviours; cross-document item for `isolation-aws.md` |
| 2 | B-F10 where preview draws | minor | Fixed: 8.2 preview only on `S_t` via a single-use preview code, read-only draft session |
| 2 | B-F11 matcher terms | minor | Fixed: 5.2 "under" as literal segment prefix; 5.3 one grammar for views and screens, no wildcard, precedence and grandfathered ties. Partly rebutted: the template holds no `**` route; the `**` was this doc's notation only |
| 2 | B-F12 two reserved lists; rating `/api/ui` | minor | Fixed: 5.2 one table (`bff-kernel.md`'s) with `surface`, `reserved_site`, `reserved_manage`, `rated` columns; `/invite`, `/recovery` merged; every list a projection |
| 2 | B-F13 `Contrast.lean` citation | minor | Fixed: 6.2 follows `guarantees.md` 3.5 (lower/upper tables, directional rounding of the weighted sum, `checkThemeB`); margin and integer test stated |
| 2 | B-F14 step-up path test enumerates builders | minor | Verified (backend and substrate builders, three executors). Fixed: 8.2 `commit_schema` with an `Authority` only step-up or the platform job constructs; test on `execute` callers |
| 2 | B-F15 section caps vs reads; staged intermediates | minor | Fixed: 3.3 caps queries per view (sections, marks, joins) and scans across them; 8.2 `ui-replace` makes a definition publish atomic, staged installs put it last |
| 2 | B-F16 consistency | minor | Fixed here: 1.3 dependency on a pure function only; surface default (section 2) and site screens dropping manage forms (3.2); notices by manifest hash and `Notice::Release` (8.1); open question 1 replaced. Other docs' stale references listed under "Cross-document items" for their authors (this revision changes only this file). Rebutted in part: `guarantees.md` 3.3 already places the contrast check in the kernel |
| C | Surface default disagreed with owner decision 5 and `tenant-code.md` 4.2/7 | major | Fixed: section 2 table and "Surface default": absent `surface` means `manage` from rule set 1; the set 1 migration writes it explicitly on every stored element, so the default never decides a stored public page; 3.5 list reworded |
| C | Manifest ordering owed by `guarantees.md` 3.4 channel 6 | major | Fixed: 8.1 states latest-request-wins (request numbering, `manifestIsOlder` removed, snapshot assumption, `guarantees.md` Q9); T11 updated |
| C | Theme `seeds` trust owed by `seeding.md` | minor | Fixed: 6.1 "No reader trusts `seeds`": unchecked beyond `MAX_UI_BYTES`, refused only by tools, not served, the 3.5 job's output kernel-checked |
| C | Edge table alignment owed by `bff-kernel.md` 11 | minor | Fixed: 5.2 cites its 4.3, `surface` a set, other columns theirs, `rated` adds `/api/session`; 5.3 notes the platform-only trailing wildcard and its precedence, corpus covers edge rows; section 10 puts bootstrap inlining in `substrate::shape_page` |
| C | Stale cross-references and resolved items | minor | Fixed: 5.1 reconciliation now cites `isolation-aws.md` G4 and 3.6; section 4 cites `isolation-aws.md` 4.4/G16; "Cross-document items" reduced to what is still open; the transitional combined host line removed |
| C2 | Owner decision 12: budget pools | consistency | Applied: 3.7 states the 40% manage reserve and the anonymous reply cache as decided; open question 1 closed (the 30/30 site split and 1/8 per-source share left as tuning values) |
| C2 | Owner decision 13: rule-set window | consistency | Applied: 3.5 item 8 fixes the window at 90 days; open question 3 keeps only the publisher-consent question |
| C2 | Owner decision 11: crate split | consistency | Applied: 1.3 states the split as decided; open question 9 closed |
| C2 | `/account` owed by `tenant-code.md` 4.3 and 9 item 1 | consistency | Applied: 5.2 reserved-on-`S_t` row gains `/account` (the account scope lives on `M_t`, so `S_t` must 404 it and no tenant route may take it); no stored route under `/account` (searched) |
| C2 | Cross-document items | consistency | `tenant-code.md` entry reduced to "nothing": its section 6 has no request of this doc, `/account` applied |
| 3 | F1 object surfaces: `publication` fixed `manage`, public pages read nothing | blocker | Verified (`publication.json:208`, every view's `site` section). Adopted `tenant-code.md` 4.2 "Public reads" by reference: per-operation `{read, write}`, `publication` `{read: [site, manage], write: [manage]}` fixed, `post`/`author`/`category` site-readable, `$` stores `manage`, `bundle.surface-mismatch` (section 2); object rows added to the 5.2 migration table and 8.3 step 2; site view's `publication` read stated (3.2) |
| 3 | F2 per-source share below one scan page; preflight against the whole quota | major | Verified (`query_budget.rs:57-61,96-108`; `categories` and `authors` plan as scans, `query_plan.rs:304-311`). Fixed: per-source share `s = min(P/2, max(P/8, 2·C))`; preflight per pool, anonymous views at `P/4` (37,500 default), so one scan per anonymous page on the default plan; over-share reads `throttled`; grandfathered views pool-only; 3.3 item 5 restated (home 23,600, 6 uncached a minute per tenant, 2 per source). Decision 12's 40% reserve kept; borrowing dropped |
| 3 | F3 cache invalidation misses policy reads | major | Verified (`ops.rs:887-913`, `read.rs:97-119`, `dependencies.rs:1-10`). Fixed: invalidation by the view's read footprint from `DependencyGraph` (queries, policies, field read rules, reference reach), per schema version; clock exclusion over the footprint; T18; test in 8.4 |
| 3 | F4 preview token carries manage-scope reads on `S_t` | major | Fixed by scoping, not moving: the preview session is a site-scope session of `Principal::Site(author)` (site read sets, capped roles), differing only in reading the draft definition with surface `site` and refusing writes; cookie `__Host-strata_preview` `Lax`; request token is the C10 site token; T16; `isolation-aws.md` C9/C10 qualifier listed as owed. Preview stays at `/_strata/preview`, which `tenant-code.md` 4.3 and `bff-kernel.md` 4.3 already route |
| 3 | F5 `frozen` settable by tenants | major | Fixed: kernel-only; accepted only from `Principal::System` on an element stamped below `ctx.rules`; specc refuses it in bundles (`bundle.frozen-reserved`, since provisioning runs as `System`); frozen elements count toward aggregates; unfreeze is a fully checked define (3.5 item 8); T17; tests |
| 3 | F6 pools and cache specified in-process across separate planes | major | Verified (`query_budget.rs:13-14`, `hub.rs:1-7`, `isolation-aws.md` 4.5 `quota_add`). Fixed: pool counters shared per plane through `quota_add` with plane-prefixed keys (owed by `isolation-aws.md`); no cross-plane borrowing; caches per process invalidated from the committed-event feed with a 2 s heartbeat bound, no hits when behind; open question 10 |
| 3 | F7 "passkey-only" understates decision 10 | minor | Fixed: 5.1 rule 2, T7, T14 say attested device-bound keys from an allow-listed model, never synced passkeys |
| 3 | F8 surface default vs `tenant-code.md`; surface set | minor | Fixed: views and screens require `surface` from set 1 (`ui.surface.missing`), tools write `manage`; objects absent means `manage`; 5.2 set is `site`, `account`, `manage`, `service`, two rows per plane (also `bff-kernel.md` 11 items 5-6: `snake_case`, `plane`, `headers`) |
| 3 | F9 site view's route undefined | minor | Fixed: reserved route `/_strata/site`, exempt by view id, read by id only, created by the `publication_site` install (3.2, 8.3 step 5) |
| 3 | F10 credential `autocomplete` hints do not exist | minor | Verified (`types.rs:10761-10776`). Fixed: refusal is the `password` control only; a generated test forbids adding a hint field to `ui-field` (5.1 rule 3) |
| 3 | F11 static image minting by scope only | minor | Fixed: addresses minted after the viewer's file read check (`files/access.rs`) at read time (3.1) |
| 3 | F12 D4 bound is record-count dependent | minor | Accepted and stated in 3.3 item 4 |
| 3 | F13 pools before surfaces | minor | Fixed: 8.3 step 1c ships a two-pool budget (anonymous, signed-in); step 2 splits in the manage reserve with surfaces; D1 identity resolution in `/internal/ui` is its own first task (1a) |
| 3 | F14 citation nits | minor | Fixed: `serde_json` in 1.3; `slot` in the block shape (3.1, 2.1); agents acting for a person in section 4 |
| 3 | Readiness: data shapes, kernel refactor, order, tests | readiness | Added 2.1 (`audience` incl. `"manage"`, block and catalogue entry with props schemas, `bind` variants, `slot`, view reply `shell`/`assets`/`manifest_hash`, notices, token table, rule-set table); 3.5 item 2 and section 10 state the attributed-problems refactor; 8.3 order; 8.4 tests (pools, per-source, footprint, feed lag, rollback guard, token re-validation, `frozen`, preview, object surfaces) |
| 3 | Owed by `tenant-code.md` 9 item 1 and `bff-kernel.md` 11 items 5-6 | consistency | Applied (section 2, 3.2, 5.2, 8.3); cross-document items rewritten with what `bff-kernel.md`, `isolation-aws.md` and `guarantees.md` now owe |
| C3 | `seeding.md` item for 8.2: name the platform job principal | consistency | Applied: 8.2 names `Principal::PlatformJob` (distinct from `System`, constructible only by the install module and the 3.5 job, never nameable by a contract, route, job kind or automation step) |
| C3 | 3.5 item 8 accepted `frozen` only from `Principal::System`, while 8.2 and `seeding.md` 2.6 run the 3.5 job as `PlatformJob` | consistency | Fixed: `frozen` accepted only from `PlatformJob` on an element stamped below `ctx.rules`; the bundle refusal still keeps seeding and provisioning installs (also `PlatformJob`) from carrying it; 8.4 test row and T17 updated. Round 3 F5's row kept as history |
| C3 | Cross-document items | consistency | Every item marked done (`bff-kernel.md` 4.3, `isolation-aws.md` 3.2 and 4.5, `guarantees.md` 3.4 channel 11); 3.7's "owed by `isolation-aws.md`" now cites its 4.5 "Quota counters" row |
