# The entire site as data (data tier, no tenant code)

Workgraph ST-27. Status: design, revised after review round 1. Nothing here is built unless it
carries a citation.

This doc covers the tier where a tenant changes its whole site (content, structure, look, navigation)
by writing **data only**: no JavaScript, no CSS text, no HTML. Companion docs own the rest and are
referenced, not repeated: `tenant-code.md` (tenant JS/CSS, the site and manage origins, sessions),
`isolation-aws.md` (physical separation and the structural answer to phishing, being drafted),
`guarantees.md` (what is proved and how a proof is tied to code), `seeding.md` (producing many sites).

It builds on `docs/design-system.md` ("Screens as compositions", "Tenant-arranged layouts", "Tokens and
themes", "Visibility", "Serving and caching"). That doc already designs templates, regions, widgets,
overlays, theme seeds and per-class serving. Little of it is built. This doc says what is, adopts its
serving model, extends it to the platform's public screens, chrome and theme, and fixes limits and the
security model.

"Kernel" means the backend kernel `crates/kernel`; "frontend kernel" is `web/src/kernel`.

## 1. Today

### 1.1 What is data and what is code

| Piece | Today | Evidence |
|---|---|---|
| Records (posts, authors, categories) | Tenant data, written through the kernel | `tenants/tidewater/tenant.json` `records`; `crates/backend/src/seed.rs` |
| Publication record (name, tagline, about, colophon, accent, paper) | Tenant data, one record per tenant | `tenants/_templates/publication.json:58-75` (`singleton`, `accent_token`, `paper_token`) |
| Settings, incl. the preset `ui_theme` | Tenant data | `crates/substrate/src/theme.rs:19-41` |
| Schema: objects, queries, **views** with routes and sections | Tenant data, changed by `ChangeSchema` | `publication.json:170` (`queries`), `:202-345` (`views`, including `/login`, `/desk/**`, `/lab`, `/reports`, `/settings` at `:284-340`); `ViewDef` `crates/model-core/src/types.rs:5264-5337` |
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
| Token catalogue, contrast pairs, accepted shortfalls | Platform data, build time only | `specifications/ui-catalogue.jsonc:8` (shape), `:92-107` (`contrastPairs`), `:108` (`themes`), `:164-172` (fieldnotes `acceptedShortfalls`: 8 pairs, floors 2.6-2.9); `ui-catalogue.jsonc:2` names `scripts/ui-tokens.mjs` as the reader |
| Rich text | Constrained Markdown, parsed to blocks, never HTML | `crates/substrate/src/markdown.rs:1-16`; `MAX_SOURCE_BYTES` `:11` |
| Query budgets | **Built**: per-tenant scan, time and cost per minute, charged per whole view before any read | `crates/backend/src/query_budget.rs:1-18`, `plan_budget` `:45-63`, `view_charge` `:131-147`; charged at `ops.rs:944-946` |
| Tenant files | Under `/files/` at **signed, expiring** addresses (at most 3,600 s), re-checked at delivery; `/media` is the frontend build directory, shared by all tenants | `crates/backend/src/files/address.rs:1-17`, `files/mod.rs:76`; `files/deliver.rs:1-12`; `routes.rs:3496` |

So today content and data shape are tenant data; structure and look are mostly code. The one
data-driven structure path is the product interface definition (D-8250), with a fixed vocabulary
(`bundle.ui-unsupported`, `crates/spec-compiler/src/bundle_ui.rs:29-34,45`; `tenant-ui.js:14-18`).

Routing today: the frontend kernel opens a platform screen whose route matches literally, then a
tenant screen, then the catch-all (`update.js:247-252`); the kernel's screen check covers only route
syntax, uniqueness among tenant screens and equality with the view's route (`kernel/src/ui.rs:190-227`);
view routes are checked only for a leading `/` and string uniqueness (`kernel/src/schema.rs:588-592`).
Platform pages read the manifest only when no non-catch-all platform route answers (`update.js:284-288`).

### 1.2 Defects to fix first, independent of this design

These hold today and are worth fixing before any of the redesign.

**D1. Every visitor is served the whole interface definition.** `of_site` loads the tenant and returns
one definition per site; the session plays no part (`crates/backend/src/ui.rs:5-7,19-34`). The
manifest lists every screen with its hash, so an anonymous visitor can fetch every part, including
screens marked `auth: session` (`UiAuth`, `types.rs:10712-10719`) and admin screens. Each part carries
the shapes of what it binds: object types, field ids, types and required flags, and the operations and
inputs of its forms and actions (`substrate/src/ui.rs:21-26`, `definition` `:321-350`). So admin-only
blocks, labels, action ids and the schema of admin-only objects are public. Minimal fix, before class
serving (section 4): the backend resolves the caller's identity from the forwarded token, omits screens
whose `auth` the caller does not meet and forms/actions whose operation the caller may not invoke, and
serves a part only if its hash is in that caller's filtered manifest.

**D2. `/api/ui` is unrated, uncached and unbounded.** It is under the `/api/` prefix that
`is_page_or_view` excludes from the per-source request rate (`routes.rs:2504-2520,2574`); the manifest
is served `uncached` (`:3268-3271`); every manifest or part request loads the tenant and builds the
whole definition (`backend/src/ui.rs:24-30`), so a random-hash part request costs a full build. Nothing
caps UI elements or views per tenant, or sections per view: `kernel/src/limits.rs` has `MAX_QUERIES`
(`:19`) and `MAX_OBJECTS` but no view, element or schema-bytes cap.

**D3. Platform screens take their data from whatever tenant view matches the path.** A tenant view
with more literal segments, or a redefined `login` view, changes what the sign-in, desk and settings
pages receive, and the BFF uses the matched view for the page `<title>` and meta description
(`routes.rs:2387-2422`). A tenant screen at `/login` passes the kernel check today because the
template's `login` view answers `/login` (`kernel/src/ui.rs:213-221`).

**D4. A view read can fall back to loading every record of every type it depends on.** When the
covering load does not settle within `MAX_ROUNDS` (32, `crates/storage-api/src/covering.rs:22`),
`view_state` loads `Need::AllOf` for every dependency (`crates/backend/src/view_load.rs:9-10,37-41`).
The query budget charges the view from the schema (`view_charge`), not this load; its time is added
afterwards (`query_budget.rs:9-10`). Whether a tenant can shape sections so the covering load never
settles is suspected, not constructed.

### 1.3 Is there a BFF kernel?

No. `crates/bff` depends on `protocol`, `substrate`, `kernel` (types) and `runtime`
(`docs/architecture.md:40`). `guarantees.md` section 3.2 reads this in full and proposes naming
**substrate** the BFF kernel (every page-shaping decision is one substrate function the BFF only
serialises); this doc follows that. Two constraints from the code shape where things run:

- **The kernel cannot call substrate.** `crates/kernel/Cargo.toml` depends only on `strata-model-core`,
  serde, sha2 and the Unicode crates; substrate imports the kernel (`substrate/src/ui.rs:33`). Anything
  the kernel decides must be in the kernel crate.
- **The kernel holds no floats** (`kernel/src/settings.rs:197-198`). A float decision inside a kernel
  check could differ by host and break journal replay (`docs/architecture.md:37`).

So pure steps that need floats or produce data (theme derivation, rich preset expansion) run in
substrate **before** the intent is built, and the kernel checks the result in integer arithmetic.

## 2. The site definition

The site definition is the set of interface elements in `tenant-schema.ui`, extended with new kinds.
Keeping it in the schema gives one writer (the kernel, under `ChangeSchema`), ownership by product
(`entity-kind` includes `ui-element`, `boundary.jsonc:2863`), the 200-change cap (`limits.rs:21`), a
version, a schema notice to every open page (`substrate/src/subscribe.rs:271,454`) and install/upgrade
with dry run and step-up (`backend/src/products.rs:10-12`).

| Variant | What | Part |
|---|---|---|
| `screen` (changed) | gains optional `body` (a block tree), `audience` and `surface` (`site` default, or `manage`); `kind` without `body` means one `auto-screen` block (3.6) | one part per screen per class |
| `shell` (new) | header, footer, side regions as block trees; one per audience variant | `shell` part |
| `nav` (new) | named menus: ordered entries with label, target, audience | inside the `shell` part |
| `theme` (new) | the resolved token map plus the seeds it came from (section 6); one per tenant | `theme` part, inlined in the bootstrap |
| `layout` (design-system.md) | a tenant overlay on a product screen | merged by substrate into the screen part |
| `form`, `action`, `live-binding`, `error-message`, `presentation` | unchanged | as today |

**Size.** The `ui` member sits in the tenant schema document, which storage reads on every load and
commit and compares as text against the cached copy (`crates/storage-sqlite/src/lib.rs:933-961`;
today's largest is about 440 KB for fourteen enterprise products, `:934`). Per-part caps alone would
let it grow to tens of MiB. New kernel limits, checked on the canonical encoding (`canon`):

| Limit | Value | Note |
|---|---|---|
| `MAX_UI_BYTES` (encoded `ui` member) | 1 MiB | the aggregate; per-screen caps are derived from it |
| `MAX_SCHEMA_BYTES` (whole schema document) | 4 MiB | about 9x today's largest; protects the hot header whatever grows |
| `MAX_UI_ELEMENTS` | 2,000 | |
| `MAX_VIEWS` | 500 | as `MAX_QUERIES` |
| Screens | 300 | within `MAX_UI_BYTES` |

Content-addressed bodies outside the header were considered and deferred (section 11).

## 3. The composition model

### 3.1 Blocks

A screen body is a tree of typed blocks `{ id, block, props, bind?, audience?, children? }`. `id` is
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
gains an `assets` map (file id to address) for the file ids the screen and shell parts name. Files in
an anonymous class's parts must be public (`Scope::Public`, `address.rs:28-35`), whose addresses are
content-derived and edge-cacheable (`copy-edge-public-media`, `boundary.jsonc:10079`). A page open past
an address's expiry re-reads the view. SVG and other markup stay refused at upload (`files/sniff.rs:6`).

Front page body sketch:

```jsonc
{ "id": "publication_site__home", "route": "/", "view": "home", "title": "${data.site.fields.name}",
  "auth": "anyone", "query": [],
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
  (`project.rs:810-830`: principals never sent, unreadable references become `{"ref": null}`). Which
  records and fields a viewer receives is the kernel's decision, whatever the tenant writes.
- **Shape checking.** Field names in props are checked at define time against the section's shape
  (already fingerprinted per part, `substrate/src/ui.rs:22-26`).
- **The shell's data.** The shell binds a dedicated **site view** (view id `site`). The backend's view
  reply gains a `shell` member: the site view read in the same request, from the same snapshot, under
  one budget admission (`view_charge(page) + view_charge(site)`). The site view is restricted by the
  kernel to single sections and sections of at most 24 rows on `Window` or `Index` plans (no scans),
  so its charge is small and a post write does not fan out into large re-reads. Its `depends_on` joins
  the page's, so the existing live binding re-reads both.
- **Consumers of today's per-view `site` section** must move: the BFF theme resolution
  (`routes.rs:1503-1523`) reads the `theme` element instead; the BFF first-paint description
  (`routes.rs:2421`) and the frontend chrome (`update.js:439,447`) read `shell`; the desk settings form
  (`update.js:418`) and the publication page builders (`publication-pages.js:114,156-158`) keep the
  `site` section on their own views until those screens are deleted or moved (8.3).
- **Who is served a block** is decided when parts are built per audience class (section 4), not in the
  browser.

### 3.3 Limits and cost

Structure, checked by the kernel at define time:

| Limit | Value | Basis |
|---|---|---|
| Nesting | 4 layout blocks, 6 blocks deep | design-system.md "nest at most four deep" |
| Blocks per screen (after overlay) | 200 | order of `MAX_SCHEMA_CHANGES` |
| Encoded screen part | 64 KiB; shell 64 KiB; theme 16 KiB | inside `MAX_UI_BYTES` |
| Static `text` | 20 KB Markdown | below `markdown::MAX_SOURCE_BYTES` (`markdown.rs:11`) |
| Labels, titles | 200 bytes, one line | `MAX_TEXT` (`kernel/src/ui.rs:47`) |
| Nav | 100 entries per menu, 8 menus | new |
| Sections per view | 16, of which at most 2 on a `Scan` plan | new; nothing bounds it today (D2) |
| Rows per section | the query's page, at most `MAX_PAGE_SIZE` 200 | `limits.rs:31`; scans at most `MAX_SCAN_RECORDS` 10,000 (`:33`) |

**Cost uses the budget that exists.** Each view read is charged before any record is read:
`view_charge` sums every section's query plus marks and joins under `BoundCost` (a window charges a
page, an index plan `MAX_PLAN_CANDIDATES`, a scan 10,000 counted twice for cost;
`query_budget.rs:86-111,131-147`). Over the minute's quota the whole read is `throttled`; a charge
alone past a quota is `invalid` (`:5-9`). Decisions:

1. **Whole-view refusal stays.** A refused page shows the frame's error state. Per-section admission
   was rejected: the charge is taken before any read from the schema alone so a refusal reveals nothing
   about records (`:12-13`); partial admission would need an order of sections and makes pages draw
   differently under load.
2. **Define-time check.** `view_charge` depends only on the schema, so it is the worst case. The kernel
   cannot see plans (they are backend configuration), so it enforces the plan-independent caps above;
   the backend's publish preflight refuses a view whose `view_charge` alone exceeds the tenant's current
   plan quota (the same rule that would make every read `invalid`), naming the view and the quota.
3. **Shell is counted.** A page's charge is its view plus the site view (3.2).
4. **D4 is closed** by bounding the fallback: `view_state` refuses to fall back when the dependencies
   hold more than `sections x MAX_SCAN_RECORDS` records (the store counts) and returns `unavailable`
   for that view; the fallback's time is already charged afterwards.
5. **Consequence to state plainly.** Anonymous reads spend the tenant's budget. On the default plan
   (scan 500,000 per minute, `:57-61`) a page with one scan section can be read about 50 times a minute
   before every page of that tenant throttles. Public sites need index-backed sections or a cache of
   anonymous view replies (open question 3).

### 3.4 Validation and where each step runs

| Step | Runs in | When |
|---|---|---|
| Author-time catalogue lookups, new codes `ui.catalogue.unknown`, `ui.block.placement`, `ui.block.binding`, `ui.block.limit`, `ui.route.reserved`; `bundle.ui-unsupported` stays for undrawn features | specc (`bundle_ui.rs`) | bundle build |
| Theme derivation from seeds (floats, OKLCH) | substrate, called by the author tool, specc, or the backend shell's theme endpoint | **before** the intent |
| Rich preset expansion (if any beyond `auto-screen`) | substrate, same callers | before the intent |
| Structure, bindings, limits, reserved routes, theme types and integer contrast | kernel `ui::problems` (`kernel/src/ui.rs:585-604`) | every `ChangeSchema` (install, upgrade, owner edits, agents, seeding through the normal path, `seed.rs`) |
| Plan-dependent cost preflight | backend shell | publish |
| Tolerance: an unknown block or missing section draws nothing | frontend kernel | draw |

The kernel decides intents; it does not rewrite them (`kernel/src/transition.rs:2404`). Whatever
substrate produced arrives in the intent and is checked as data.

`Composition.lean` models a flat widget list (`check_iff`, `incremental_valid`, `orphan_valid`). Trees,
per-slot counts and row templates need the model extended; that, and tying it to the kernel check, is
`guarantees.md`'s (its section 3.3, "Composition model and its check").

### 3.5 Catalogue evolution and orphaning

The kernel re-checks the whole schema on every `ChangeSchema`: `TenantSchema::problems` runs
`ui::problems` over every element (`kernel/src/schema.rs:690-701`) and any problem refuses the intent
(`transition.rs:2404`). If a platform release narrowed the catalogue, every tenant whose stored site no
longer passes would have every later schema change refused, including unrelated product installs.

Rules:

1. **A catalogue only widens within a major version.** Adding blocks, props or tokens, or loosening a
   limit, needs nothing.
2. **A narrowing is a two-release migration.** Release N+1 carries catalogues N and N+1. The kernel
   checks elements **changed by the intent** against N+1 and unchanged elements against N. A backend
   worker job, run as the platform principal, builds for each tenant one `ChangeSchema` with
   `expected_version` (substrate `ui::orphan(schema, catalogue) -> (changes, report)`): it drops failing
   **tenant overlay** entries and tenant-owned blocks, and records the report in the change audit
   (`backend/src/change_audit.rs`) with a notice to every owner. **Product-owned** elements that fail are
   not touched: the product's next upgrade must fix them, and the job reports the tenant as blocked on
   that product. Release N+2 drops catalogue N once the job reports every tenant migrated.
3. **Schema changes that remove a field a block names**: refused while a product-owned block names it;
   a tenant overlay entry that names it is orphaned in the same intent, which the change planner
   (substrate, before the intent) adds as explicit remove edits, so the kernel still only accepts or
   refuses.

The "changed against N+1, unchanged against N" rule is not what `incremental_valid` states (that rule
assumes the catalogue does not narrow); `guarantees.md` needs the two-catalogue variant modelled.

### 3.6 One fixed interpreter and presets

`compose(part, model, ctx)` stays the single pure entry in the frontend kernel (`compose.js:676`) and
gains a tree walk. Layout blocks become layout nodes; data blocks reuse the node builders
(`compose.js:472-676`) with props choosing roles instead of `rolesOf`; output is still a page model of
pattern nodes with values formatted (`compose.js:1-5`).

**Presets do not expand into per-section blocks.** Today a section's region depends on the data and
on the other sections: notifications go aside depending on how many lists there are, lists go aside
when small and others are non-empty, and the template is `split` only when both columns end up
non-empty (`compose.js:723-749`). A static tree written at define time cannot reproduce that. So a
screen with `kind` and no `body` is drawn as one `auto-screen` block, which is today's `compose`
unchanged. No expansion runs anywhere, the kernel checks `kind` as today, existing parts keep their
hashes, and the migration is exact by construction. A tenant that wants control writes a `body`.

## 4. Serving per audience class

This adopts design-system.md "Serving and caching" (`docs/design-system.md:1085-1115`) and fixes D1 for
good.

- **The interface class** of a request: surface (`site` or `manage`, from the host kind, `tenant-code.md`
  4.1), signed in or not, and the deciding role groups the viewer holds (the per-screen deciding-group
  cap of D-DS-24, 32 groups per tenant).
- **Class parts.** The backend (it holds the session and the schema) calls a substrate function
  `definition_for(schema, class)`. It drops screens of the other surface, applies declared audiences
  (screen `audience` and `auth`, block, shell variant and nav entry audiences), and prunes empty
  containers. Per request it **narrows** the class part by the viewer's data audiences (forms and
  actions whose operation the viewer may not invoke; section shapes of object types the viewer may not
  read) and prunes again. `Visibility.lean` states this pipeline: `narrow_class_eq_render` (the narrowed
  class part equals rendering for that viewer alone) and `renderClass_shared` (viewers agreeing on every
  declared audience share the class part), `Visibility.lean:42-45,821,871`.
- **What the viewer sees is computed on the narrowed result:** the manifest lists only the hashes of
  that viewer's narrowed parts; the **part guard** serves a part only if its hash is in the viewer's own
  manifest; served parts carry no audiences or group names; class parts never leave the backend.
- **Caching.** Class parts are cached in the backend keyed by `(tenant, interface hash, definition
  format version, class)`. The interface hash is design-system.md's closed-list hash over schema members
  (`:1115-1121`). The definition format version covers catalogue and substrate changes that alter parts
  at an unchanged schema; it is bumped by the release, and the bootstrap carries the build id so a page
  holding a manifest from an older build refetches it. A part request is answered from the cached hash
  set, never by a build.
- **Anonymous parts** are `public, immutable`; the anonymous manifest is revalidated with its hash as
  entity tag. Everyone else: `no-store`. `/api/ui` and `/api/ui/parts/*` count in the per-source request
  rate (D2).
- **What remains public by design:** the anonymous class's parts, i.e. the public site's structure,
  static text and the shapes of sections an anonymous visitor may read. Static text in a block with a
  narrow audience is served only to that audience; a lint still warns when such text looks like data.

What is not proved: the code against the model. design-system.md itself lists "the gateway's
filtering" as not proved of the code (`:2002-2005`). The tie is a perturbation test (`guarantees.md`
4.2): two definitions differing only in blocks hidden from class C give C byte-identical manifests and
parts.

## 5. Routing

### 5.1 Origins

Per owner decision 6, every tenant's current host becomes its **site** origin `S_t` and a new **manage**
origin `M_t` serves sign-in, account, factors, desk, settings, Lab, reports and admin (`tenant-code.md`
4.1-4.3, including the redirect-based sign-in with one-time codes). This applies to data-tier tenants
too, so no credential screen is drawn on a tenant-styled origin. `M_t` pages use the platform preset
only; the tenant's theme, shell and blocks are never applied there. Tenant screens with
`surface: manage` (product admin screens) are served only on `M_t`, inside the platform frame.

### 5.2 One reserved-route table

Generated once from the spec (platform screens with their surface) plus the BFF router, into Rust
(kernel, BFF) and JS (frontend kernel), and reused for `is_page_or_view` so the BFF and the kernel
cannot drift. On `S_t`:

| Prefix | Owner |
|---|---|
| `/api/**`, `/ws` | site contracts (`tenant-code.md` 4.2) |
| `/_strata/**` | sign-in redirect, session redeem, SDK, release manifest (`tenant-code.md` 4.3) |
| `/_t/**` | release assets, the CDN seam of owner decision 9 |
| `/files/**`, `/assets/**`, `/media/**`, `/.well-known/**` | file delivery and platform build assets (`routes.rs:3476-3497`) |
| `/login`, `/desk/**`, `/settings`, `/lab`, `/reports`, `/federation/**`, `/scim/**`, `/token`, `/introspect`, `/keys`, `/webhooks/**` | manage routes: 404 on `S_t`, `/login` redirects to `/_strata/sign-in` (`tenant-code.md` 4.3) |

The kernel refuses a `site` **view** or a `site` **screen** whose route falls under a reserved prefix
(`ui.route.reserved`). Views gain a `surface` like screens; the template's `/login`, `/desk/**`,
`/lab`, `/reports` and `/settings` views (`publication.json:284-340`) become `surface: manage`.

**Platform screens bind views by id, not by path (fixes D3).** On `M_t` the backend resolves a platform
screen's view by the fixed view id the spec names (`viewName`), never by `match_route`, and returns
only the sections the screen's contract declares as outputs (for sign-in, the `site` singleton,
`contracts.js:288`). A tenant cannot add sections to, or shadow, what a platform screen reads.

### 5.3 One path matcher

Three matchers disagree today: the Rust `match_route` drops empty segments and does not decode
parameters (`project.rs:26-52`); the JS `matchTenantRoute` decodes and refuses empty segments
(`tenant-ui.js:142-178`); the platform router strips trailing slashes (`update.js:159`); ties break by
view-id order in Rust and manifest order in JS. One normalisation, specified once and implemented in
`substrate::route` (canonical) and `web/src/kernel/route.js`:

1. The path is split on `/`; a single trailing `/` is dropped; an empty interior segment (`//`) matches
   nothing (404).
2. Literal segments compare byte for byte on the raw segment, case-sensitive.
3. A parameter is percent-decoded once, after matching; a malformed escape matches nothing.
4. Reserved prefixes are tested on the normalised path before any tenant route.
5. **Uniqueness is by pattern**, not string: two routes conflict when some path matches both with the
   same literal count (`/posts/:a` and `/posts/:b`; `/a/:x` and `/:y/b`). The kernel refuses the pair, so
   order never decides.

A conformance test runs one path corpus (`tests/routes/corpus.json`) through both implementations and
the BFF's reserved-prefix test.

### 5.4 Precedence on `S_t`

1. Reserved prefixes (platform, never tenant).
2. Tenant screens (by 5.3).
3. Yieldable platform public screens (front page, article, topics, ...) while the tenant has no screen
   there; deleted after migration (8.3).
4. The tenant's not-found screen, else the platform's.

Every page now needs the manifest (`wantsManifest` becomes "always"); the BFF inlines the viewer's
manifest, shell part and theme part into the bootstrap (8.1).

## 6. Theme as validated tokens

### 6.1 Shape

The `theme` element stores the **resolved token map** per scheme, plus the seeds it came from:

```jsonc
{ "theme": {
    "base": "fieldnotes",
    "seeds": { "accent": "#3f6b4a", "neutral": "warm", "schemes": ["light", "dark"], "density": "regular" },
    "tokens": { "light": { "surface": "#f4f1ea", "accent": "#3f6b4a", "radius-1": "0.125rem", ... },
                "dark":  { ... } } } }
```

`tokens` is tenant-supplied data, typically produced by substrate's derivation from `seeds` in the
author tool or the backend theme endpoint. The kernel checks `tokens`; `seeds` are kept only for
re-editing and are not a guarantee. There is no derivation hash: a later change to the derivation
recolours no tenant because the stored map is what is served.

Token types, against the catalogue's real types (35 colour, 28 length, 5 number, 4 family, 3 shadow,
2 duration, 1 easing):

| Type | Accepted | Note |
|---|---|---|
| colour | `#rrggbb`, stored lower-case | |
| length | a number with `rem` or `px` within the token's range | radius tokens are `length` (`ui-catalogue.jsonc:73-75`); the range cap is what refuses a pill (D-DS-31) |
| number, duration | a number in range | |
| family, shadow, easing | the base preset's value only, until the catalogue gains named scales | shadows are per-preset literal strings today (`:78-80` types, values in `themes`); family pairings are a design-system.md proposal, not catalogue data |

No free strings, no `url()`, `var()` or `calc()`, no fonts by URL. Ranges, and the named scales for
family, shadow and easing, are additions to the catalogue.

### 6.2 The kernel's check, in integers

In the kernel crate, from a generated table of the catalogue (token types and ranges, `contrastPairs`,
each preset's values and `acceptedShortfalls`):

1. Every token of every offered scheme is present and of its type and range.
2. Every pair of `contrastPairs` (text 4.5, non-text 3) meets its minimum in every offered scheme, in
   fixed point as `Contrast.lean` models it (luminance 0..10000, AA as `9*(lo+500) <= 2*(hi+500)`,
   `Contrast.lean:9-14,36`; the 3:1 test is the same form). Channel to linear luminance comes from two
   256-entry integer tables (rounded down and up); the lighter colour uses the low bound and the darker
   the high bound, so a pair the integer test accepts passes the real formula.
3. A pair listed in the base preset's `acceptedShortfalls` is held to its floor instead, **only if both
   tokens equal the base preset's values**. A tenant may keep fieldnotes as shipped (8 shortfalls,
   `ui-catalogue.jsonc:164-172`) but may not introduce a new shortfall.

Proved: `onColour_meets_aa`, `search_finds` and `checkTheme_iff` (`Contrast.lean:44-83`). Not proved:
the 3:1 minimum (the model is 4.5 only), the shortfall rule, and the tables. The tables are checked
exhaustively against the float formula, as `guarantees.md` 4.2 proposes. This moves the tenant contrast
check from substrate (where `guarantees.md` 3.3 places it) into the kernel, which is the only place
every write path passes.

### 6.3 From tokens to styles, with no CSS text

- Stylesheets stay platform files that read only custom properties. No CSS is generated from tenant
  values anywhere.
- The token map travels as JSON (theme part, bootstrap). The main thread checks each value against its
  type again and writes it with `documentElement.style.setProperty` (CSSOM, allowed under
  `style-src 'self'` with no `'unsafe-inline'`, `routes.rs:2610`).
- **Per scheme.** Inline custom properties override every `[data-scheme]` and `prefers-color-scheme`
  rule, so the main thread holds both maps and re-applies the active scheme's map on `system_theme`
  (`main.js:130`) and on the visitor's toggle (`shell.js:64`).
- **The Dom model must grow.** `Client/Dom.lean` proves no attribute named `style` is ever set
  (`script_output_sets_no_handler_style_or_url`, `:16-21`); a custom-property write is outside its
  vocabulary. Add an op `setToken(name, value)` with `name` from the catalogue token list and `value`
  from the typed grammar, and a theorem that no other style write exists (`guarantees.md`).
- First paint: the token map goes into the bootstrap JSON, never into a `<style>` element or attribute.
  The `data-accent`/`data-paper`/`data-theme` attributes (`routes.rs:2450-2453`) stay during migration.

**Authority changes.** Today accent and paper are fields of the publication record, so whoever the
publication object's policies allow to update it changes them (the desk settings form,
`update.js:418`). As a `ui-element` the theme is published like the rest of the definition (8.2):
owner, step-up. This is a product change to announce.

Rejected: a per-tenant stylesheet generated on the server (a serializer bug becomes CSS injection);
other colour syntaxes; per-component restyling (tier-2 CSS, `tenant-code.md`); constructable
stylesheets (`replaceSync` takes CSS text).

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
    { "label": "Essays", "target": { "screen": "publication_site__home" }, "current": ["/", "/posts/*"] },
    { "label": "Desk", "target": { "platform": "screen-desk" }, "audience": "session" },
    { "label": "Mastodon", "target": { "href": "https://example.social/@x" } } ] } }
```

- A target is a tenant screen id with params, a platform screen id (resolved to its `M_t` address), or an
  absolute `https:` or `mailto:` URL. That rule is a **new kernel check**: `safeUrl` also accepts
  `http:` (`web/src/components/dom.js:89-92`).
- Shell variants and nav entries are selected per class when parts are built (section 4); first match
  wins as `Visibility.lean` `select_sees`, `select_first` model it.
- **Platform chrome a shell cannot remove:** the live-connection status, toasts and announcements, the
  skip link, and the visitor's light/dark toggle. `account-tools` draws the platform's sign-in/out
  control (which goes to `/_strata/sign-in`); a tenant may place it, not replace it.
- The generated navigation (`screens.js:49`) becomes the default `nav` of the `publication_site`
  product. Platform entries (`Desk`, `Settings`) may be placed or hidden, not pointed elsewhere.

## 8. Live update, publishing, migration

### 8.1 Flow

Today a `ChangeSchema` commit emits `SchemaChanged`, which becomes `Notice::Schema { version }`
(`subscribe.rs:454`); the page refetches the manifest (`update.js:625`), keeps parts still listed, holds
a replaced part until its successor arrives (`tenant-ui.js` `acceptManifest`, `held`) and ignores an
older manifest (`manifestIsOlder`). Verified for the accent in a headless browser (shared brief; not
re-run here).

Extended:

- Every page holds its class's manifest; the BFF inlines `{ manifest, shell part, theme part }`.
- **Stale bootstrap.** A publish between the BFF building the HTML and the socket subscribing sends no
  notice, and the first `welcome` re-reads the view, not the manifest (`update.js:598-604`). The view
  reply already carries `schema_version` (`contracts.js:288`); the frontend kernel refetches the
  manifest whenever a view reply's `schema_version` is newer than the manifest's. Same on a build id
  change (section 4).
- A notice may change the viewer's class (membership, `update.js:629`): the manifest is refetched.
- Changed `shell` and `theme` parts apply without reload (theme by re-applying the active scheme's map,
  shell by redrawing the frame).

### 8.2 Draft, preview, publish, rollback

- **Draft.** One interface draft per tenant outside tenant state, compare-and-swap, as design-system.md
  specifies (`Loop.lean` `draft_steps_frame`, `no_stale_draft_write`). Not built: there is no interface
  draft store in `crates/backend` (only content drafts, `draft_save_flow`).
- **Preview.** The draft run through `definition_for` against the live schema plus the draft, under a
  preview token for the author only, data from the viewer-scoped snapshot (`Loop.lean`
  `snapshot_readable`, `preview_depends_on_readable_only`).
- **Publish.** One `ChangeSchema` with `expected_version`, by the owner with step-up. Per owner decision
  1, as for code: an audit entry, a notice to every owner, one-click rollback, and an optional per-tenant
  "require two owners" setting. Over 200 changes uses design-system.md's staged path.
- **Step-up is per endpoint in the backend shell, not a kernel check** (`products.rs:10-12`,
  `lab_apply.rs:13-14`). Every path that builds `Intent::ChangeSchema` (today `products.rs`,
  `lab_apply.rs`, `lab.rs`, `settings.rs`, `inbox.rs`, `ledger.rs`, `change_audit.rs`,
  `worker/commands.rs`) is listed in a test that asserts any path able to carry a `ui-element` change
  requires owner plus step-up, or is the platform migration job of 3.5.
- **Rollback.** Keep the last 20 published `ui` members (canonical encoding, by hash) in a definition
  history outside the schema. Rollback publishes an old one as a new `ChangeSchema`, checked against
  the current schema and catalogue (it may be refused, or orphan entries by 3.5).
- **Products vs tenant edits.** Product-owned screens change by upgrade; tenant edits to them are
  overlays, so an upgrade never silently drops a tenant change.

### 8.3 Migration of fieldnotes and tidewater

Both use `tenants/_templates/publication.json`; they differ in records and `accent`/`paper`
(`tidewater/tenant.json`: `ink`, `stone`).

1. Fix D1-D4. Ship the limits of section 2 and 3.3, the definition cache and the `/api/ui` rate.
2. Origin split (`tenant-code.md` 7), reserved table, view `surface`, platform screens binding views by
   id, one matcher.
3. Ship the catalogue, tree interpreter, `shell`/`nav`/`theme`, class serving; inactive while no tenant
   has them. Mark public platform screens yieldable.
4. Build `publication_site` whose screens reproduce today's pages (custom bodies, or `auto-screen` where
   the page is a product screen today). Prove parity with `scripts/shots.mjs` per tenant, including
   pages with empty and non-empty sections.
5. Install it into both tenants by the normal path. The theme's base preset comes from the record's
   `theme` field, else the `ui_theme` setting, else fieldnotes (the order `routes.rs:1517-1522` uses), so
   a neutral-preset tenant stays neutral; `tokens` equal that preset's values for the tenant's accent and
   paper variant, checked by a test against `tokens-<preset>.css`.
6. Keep reading `accent`/`paper` for one release, then drop the fields and constraints, the per-view
   `site` sections and the BFF's `site`-section theme path.
7. Delete the yieldable platform screens, builders, renderers and generated public navigation.

## 9. Security in the data tier

Attacker: a tenant owner, or an agent for one, who can write any definition the kernel accepts and any
records, and can lure visitors (its own, or people who also hold accounts at other tenants). Goals: run
script, read data they should not, exhaust shared capacity, harvest credentials, learn admin structure.

| # | Threat | Control | Evidence today / work needed |
|---|---|---|---|
| T1 | XSS through values, props, labels | No block takes HTML; text nodes only; allowed elements and attribute names; URL policy; constrained Markdown | `Client/Dom.lean` (three theorems); `markdown.rs:1-6`; CSP with Trusted Types (`routes.rs:2610`). Work: new blocks render through `dom.js` and join the Dom model's element list |
| T2 | CSS injection through tokens | Typed tokens checked in the kernel and again on the main thread; `setProperty` on custom properties only; no generated CSS | Today: names from fixed lists, test with `"><script>` and `url(//evil)` (`theme.rs:87-113,137-142`). Work: kernel type check (6.2), main-thread check, `setToken` in the Dom model |
| T3 | Hostile links and images | Targets are screen ids or `https:`/`mailto:`; images are file ids with addresses minted per read; markup files refused | `safeUrl` accepts `http:` too (`dom.js:89-92`); `sniff.rs:6`. Work: kernel target check, `assets` map |
| T4 | Exhaustion by huge definitions | `MAX_UI_BYTES`, `MAX_SCHEMA_BYTES`, element, view, screen, block, depth caps; class-part cache; part requests answered from cached hashes; `/api/ui` rated | Today none of these exist (D2). Work: all, in step 1 of 8.3 |
| T5 | Expensive pages | Blocks add no reads; existing per-view budget, shell counted; section and scan caps; publish preflight; bounded fallback | `query_budget.rs`, `ops.rs:944-946`; fallback unbounded today (D4) |
| T6 | Cross-tenant leak through bindings | Names resolve only in the tenant's schema; reads under `ctx.tenant`; part guard per viewer manifest; cache key includes tenant | `backend/src/ui.rs:5-7,67-73` (part lookup scoped to the site's current definition). Work: cache-key test |
| T7 | Phishing by imitating platform screens | Structural, not by detection (owner decision 3): no credential screen on `S_t`; sign-in only on `M_t`, which never draws tenant theme, shell or blocks; reserved prefixes refused for site views and screens; platform screens read views by id | Today sign-in is on the tenant's styled origin and fed by a path-matched tenant view (D3). Work: `tenant-code.md` 4.1-4.2, section 5. **Residual:** a tenant page can still show a lookalike form built from a `text` control. The kernel refuses the `password` control in tenant forms as a lint-level defence (`UiControl`, `types.rs:10785-10795`), which stops nothing on its own. What makes a lookalike useless (separate registrable domains, what the user is trained to check) is `isolation-aws.md`'s |
| T8 | Disclosure of restricted structure or schema | Parts built per class and narrowed per viewer; part guard; no audiences in served parts | Today every part goes to every visitor (D1). Work: section 4; perturbation test |
| T9 | Admin UI exposed by restructuring | Platform admin stays code on `M_t`; tenant admin screens are `surface: manage` and under a strict role audience (design-system.md admin check) | `admin_needs_role`, `admin_never_to_default_member` are model theorems; the implementation is not built and not checked against them |
| T10 | Unauthorised definition change | Owner plus step-up per endpoint; the `ChangeSchema` path test (8.2); audit, owner notice, optional two owners | `products.rs:10-12`. Owned by the backend shell, not the kernel |
| T11 | Replay of an old definition to a client | Manifest version ordering; content hashes; build id | `tenant-ui.js` `manifestIsOlder`, `acceptManifest` |
| T12 | Stale site after publish | `schema_version` comparison on every view reply | Window exists today (`update.js:598-604`) |

Owners: T1, T3 frontend kernel and main thread (Dom model); T2 kernel plus main thread; T4, T7 (route
and control refusals), T9 kernel; T5, T6 kernel `read` plus backend loading and budget; T8 substrate
`definition_for` plus the backend's part guard; T10 backend shell; T7's origin split BFF and deployment
(`tenant-code.md`, `isolation-aws.md`). Every Lean citation above is a model of the design; none is
linked to an implementation today (`guarantees.md` section 2).

## 10. Where the code lives

| Work | Crate / module | Kind |
|---|---|---|
| `shell`, `nav`, `theme`, `screen.body`, `surface` on screens and views; reserved table | `specifications/boundary.jsonc` (`ui-element` `:2866`, `ui-screen` `:2867`), generated into `model-core` | spec |
| Block catalogue, token ranges and scales | `specifications/ui-catalogue.jsonc`, generated Rust (kernel crate) and JS tables | spec |
| Structure, limits, reserved routes, pattern route uniqueness, theme type and integer contrast check, two-catalogue window | `crates/kernel/src/ui.rs`, `schema.rs`, `limits.rs` | kernel |
| Theme derivation, rich preset expansion, `definition_for`, narrowing, `ui::orphan`, canonical route matcher | `crates/substrate/src/ui.rs`, `theme.rs`, new `route.rs` | substrate |
| Class-part cache, part guard, view `shell` and `assets` members, fallback bound, publish preflight, draft store, history, migration job | `crates/backend` (`ui.rs`, `ops.rs`, `view_load.rs`, new `interface_drafts.rs`, `worker`) | backend shell |
| Bootstrap inlining, `/api/ui` rate, reserved table in `is_page_or_view`, theme from the element | `crates/bff/src/routes.rs` | BFF |
| Author-time checks, new codes | `crates/spec-compiler/src/bundle_ui.rs` | specc |
| Precedence, manifest always, `schema_version` refetch, tree interpreter, JS matcher | `web/src/kernel/update.js`, `tenant-ui.js`, `compose.js`, new `route.js` | frontend kernel |
| New renderers, shell renderer, per-scheme token application | `web/src/views/patterns/`, `shell.js`, `main.js` | main thread |
| `publication_site` product | location decided by `seeding.md` | data |

## 11. Alternatives rejected

- **Blocks that carry their own queries.** Every block becomes a read path to authorise and budget, and
  the covering load loses its one-snapshot property.
- **A separate site-definition store.** Duplicates versioning, ownership, notices and checks.
- **Screen bodies as content-addressed blobs outside the schema header.** Keeps the hot header small but
  adds a second store and breaks one-commit atomicity of a publish. `MAX_UI_BYTES` is the first answer;
  revisit if 1 MiB is too small for `seeding.md`'s full product.
- **Audience as a browser-side filter over one public definition.** Leaks admin structure and schema
  shapes; the class-part model is already designed and modelled.
- **Theme derivation inside the kernel check.** The kernel cannot call substrate and holds no floats;
  OKLCH in floats would make acceptance host-dependent.
- **Expanding presets into per-section blocks.** Region placement depends on the data (3.6).
- **Per-section budget admission.** See 3.3.
- **Only the kernel checks changed elements, forever.** Leaves stored elements invalid under the live
  catalogue indefinitely; the bounded two-catalogue window plus orphaning ends in a valid state.
- **Same-origin sign-in with a locked frame for data-tier tenants.** A tenant-styled origin can surround
  any frame with lookalike content, and the theme cascades through the document. The manage origin
  removes the case.
- **Free CSS-like style props on blocks.** A styling language in the data tier that bypasses the
  contrast check.

## 12. Open questions

1. `tenant-code.md` 4.1 keeps a transitional combined host for `code: none` tenants; owner decision 6
   splits every tenant now. This doc assumes the split everywhere; `tenant-code.md` should drop the
   transitional mode or say which data-tier tenants keep it.
2. Is 1 MiB `MAX_UI_BYTES` enough for `seeding.md`'s engagement product, or do bodies move to blobs?
3. A shared cache of anonymous view replies (keyed by tenant, view, params, interface hash) so public
   traffic does not spend the tenant's query budget: worth it, and how is it invalidated on record
   notices?
4. Should a tenant's not-found screen that fails its check or read fall back to the platform's
   (proposed: yes, always)?
5. Fonts beyond the vendored pairings: platform-reviewed additions only, or tenant font files (binary
   assets, arguably tier 2)?
6. Does `M_t` show the tenant's name and logo at all, or only text, given `isolation-aws.md`'s answer to
   what the user checks?
7. How many published definitions to keep for rollback (proposed 20), and can the event log already
   reconstruct a past `ui` member (not verified)?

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
