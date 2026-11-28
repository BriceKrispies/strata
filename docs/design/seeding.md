# Seeding: many sites, from a small blog to a full product

Status: design (ST-29), revised after review rounds 2 and 3 and consistency passes (rounds C, C2 and C3). Owner of:
the seed format, the seed tool, the install module it shares with the backend, and the worked
engagement-product target. It relies on `site-as-data.md` for what a site definition and a theme
are, on `tenant-code.md` for tenant-supplied code and host kinds, on `isolation-aws.md` for manage
credentials, and on `guarantees.md` for what the proofs say about seeded state.

The goal: one tool that produces any number of tenants, each a different site, from a two-page
blog to something with the shape of a large employee engagement product, deterministically,
through the backend's own command path, and that reports every part of a requested site the
platform cannot express.

## 1. Today

### 1.1 Whole-tenant bundles and the start-up seed

- A tenant is written down as one JSON document, the whole-tenant `Bundle`: id, name, owner,
  `created_at`, an optional design preset (`theme`), and the sections roles, objects, workflows,
  policies, queries, views, members, teams, records, automations, settings, triggers, operations
  (`crates/substrate/src/bundle.rs:23-65`). Records carry the principal they are created as and a
  time (`RecordSpec`, `bundle.rs:373-385`), with follow-up updates (`then`, used for publishing).
- `install` turns a bundle into ordinary kernel intents and hands each to a caller-supplied
  `execute` (`bundle.rs:810-813`); `install_into` steps a kernel `World` directly
  (`bundle.rs:991-1000`), with no store, quota, admission, file or segment store. "Later steps
  follow one millisecond apart" from `created_at` (`bundle.rs:27`), so the bundle carries its own
  clock.
- At start the backend runs `seed::seed` (`crates/backend/src/lib.rs:89`): it rolls back any
  install a crashed process left `provisioning`, then installs each bundle under the tenants
  directory whose tenant does not exist yet (`crates/backend/src/seed.rs:25-54`). One bundle that
  fails is logged and skipped. `install_bundle` tells the store `begin_provisioning` just before
  the creating commit, runs every intent through `run_intent_unaudited`, calls
  `finish_provisioning` only when every step succeeded, and `reset_tenant` on any failure
  (`seed.rs:56-98`). The module doc claims the same bundles into an empty store give the same state
  byte for byte (`seed.rs:3-5`); the test of it is
  `installing_the_same_bundles_into_an_empty_store_gives_the_same_state`
  (`crates/backend/tests/service.rs:1012`, memory store only). Section 2.5 narrows the claim.
- `reset_tenant` removes one tenant and reinstalls its bundle (`seed.rs:209-220`); the dev route
  `/internal/dev/reset` exposes it to the tenant owner with step-up and an audit entry
  (`crates/backend/src/dev.rs:24`, `60-75`).

### 1.2 The backend command path, and what routes do around it

`run_intent_unaudited` (`crates/backend/src/ops.rs:115-122`, body `run_intent_unaudited_by`
`:124-221`) is the per-intent production path, and does much more than the store's `execute`:

1. file-attach check (`:133`);
2. quota check on stored records and bytes (`:135`, `quota::check_write`,
   `crates/backend/src/quota.rs:657-680`);
3. notes the live sessions a role change ends (`:136-147`);
4. a work deadline and `execute_admitting` with `JobAdmitter` (`:148-164`), which places the jobs a
   commit creates against the per-minute and per-day allowance of the minute and day of `ctx.now`
   without refusing the change (`quota.rs:706-765`);
5. on success: statistics, `kernel.accepted`, the hub notice, `projections::committed`, ended
   sessions (`:165-188`); on refusal: the refused-view-write and separation-refusal audits
   (`:189-221`).

`strata_storage_api::execute` is "the whole of production command handling", with no domain logic
(`crates/storage-api/src/lib.rs:2174-2179`). Every time-dependent decision above reads `ctx.now`,
which the caller supplies.

HTTP routes do work outside that function:

| Route effect | Where | Notes |
|---|---|---|
| Change audit before and after | `run_intent_by`, `ops.rs:93-111` | skipped by the unaudited variant, by design |
| Ledger expiry chain | route `declare-unit` calls `start_expiry_chain` after the `ChangeSchema` (`crates/backend/src/ledger.rs:403-423`); the function creates the `ExpireLedgerCredits` job due at `app.now()` + 1 h (`:702-716`, `EXPIRY_INTERVAL_MS` `:74`); each later job is due one interval after the previous job's due time, "a chain that fell behind catches up one run at a time" (`next_expiry_job`, `:717-736`), while the run itself uses the worker's `now` (`:742`) | its only caller is `:419`. A unit with expiry declared any other way (a product install, a bundle) gets no chain, so its credits never expire. This is a gap today, not only for seeds |
| Product install sequencing | `products.rs:181-292`: `ProductTarget` with `now: app.now()` and `release: PLATFORM_RELEASE`; `product_segments::precheck` and `take` before `run_planned`; `put_back` on failure; `define_all` after; `undo_install` when a segment fails; `ensure` repairs an install that stopped between schema change and segments (`:271`) | the helpers take an `Identity` |
| Segment membership | defining a segment commits the definition and returns a batch count (`storage-api/src/segments.rs:261-283`); the members are decided by continuation batches that run as worker jobs (`backend/src/segments.rs:4-7`, `worker/segment_work.rs:5-10`), created in the defining commit (`segment_jobs.rs:134-158`); entry and exit events reach the triggers only through `segment_pump::pump`, which moves the tenant's log cursor (`segment_pump.rs:1-17`, `:67`). A time-dependent segment's refresh chain is due on multiples of its interval after the run's `now` (`segment_jobs.rs:128-132`, `segment_work.rs:263`), so it never builds a backlog | the worker starts after `seed::seed` returns (`lib.rs:111-128`), so a segment defined during an install has no members until after start; `product_segments` builds its `Context` with `identity.context(app)`, i.e. `app.now()` (`product_segments.rs:153`) |
| File scan | an upload creates a `ScanFile` job due at `ctx.now` (`files/upload.rs:352`); only the worker runs it (`worker/steps.rs:278`); a clean verdict creates one rendition job per declared rendition (`files/scan.rs:98-140`, `:225`), and a rendition job always fails because no image library is linked (`scan.rs:9-11`, `:233-245`) | no file reaches `clean` during an install today |
| Retention | the janitor runs every 600 s (`lib.rs:113`) and calls `retention::ensure_all` (`lib.rs:143`), which gives every listed tenant a retention chain due at `app.now()` (`crates/backend/src/retention.rs:47-75`, `:83-95`) | `Store::tenants()` lists only `active` tenants on SQLite (`crates/storage-sqlite/src/lib.rs:2033-2043`, `:3125`), so a `provisioning` tenant is not swept. A seeded personal record older than its retention period is deleted shortly after the tenant goes active |

### 1.3 Quota and plans

A tenant with no plan holds `standard` (`DEFAULT_PLAN`, `quota.rs:79`; `plan_of` `:515-520`):
1,000,000 stored records, 10 GB, 100 jobs a minute, 10,000 jobs a day; `business` allows 10M
records, 100 GB, 100,000 jobs a day; `enterprise` has no limit until one is recorded
(`plan_allowance`, `quota.rs:498-512`). `allowance` prefers a per-tenant allowance document over
the plan (`:523-532`). `check_write` refuses a write past the record or byte allowance
(`:662-669`, `:671-677`). `change_plan` refuses a plan the tenant already exceeds and audits
`plan.changed` (`:914-955`).

The plan is a column of the directory row, and both `tenant_plan` and `set_tenant_plan` match only
`state = 'active'` (`storage-sqlite/src/lib.rs:3136-3160`; `storage-postgres/src/lib.rs:2402-2425`).
Before the tenant exists `set_tenant_plan` is `NotFound` (trait doc,
`storage-api/src/lib.rs:902-905`); while the row is `provisioning`, `tenant_plan` answers `None`
and `plan_of` gives `standard`. So no plan other than `standard` can apply during an install today.

### 1.4 Development logins

- `accounts.dev.json` beside a bundle lists logins with published passwords (for example
  `tenants/fieldnotes/accounts.dev.json`). In development mode each start installs the ones not yet
  stored (`install_dev_accounts`, `seed.rs:126-155`) through `put_dev_account`, a plain
  `Store::put_account` with an Argon2id hash (`crates/backend/src/auth.rs:666-684`). The `Account`
  row has no field saying it was made this way (`storage-api/src/lib.rs:461-471`). `put_account` is
  an upsert on `login` (`storage-sqlite/src/lib.rs:5204-5223`), into the tenant's own database
  file; on Postgres into the tenant's schema, possibly on another server (`placement`,
  `storage-postgres/src/lib.rs:1628-1648`).
- Outside development mode each start runs `withdraw_dev_accounts` (`seed.rs:160-207`): for each
  login listed in the loaded tenant directory whose stored hash still matches the published
  password, remove the login, the principal if it has no other login, and its sessions. It visits
  only tenants under `tenants_dir` whose directory loads (`seed.rs:38-39`; a failed load skips
  withdrawal for that tenant) and only logins the files list.
- Development mode is `STRATA_DEV=1`, refused by a build without the `development` feature
  (`crates/backend/Cargo.toml:11-14`, `main.rs:91-93`). The dev routes are behind that feature
  (`lib.rs:13`), but `install_dev_accounts` and `put_dev_account` are compiled into every build and
  gated only by `app.cfg.dev` (`seed.rs:118`).
- `scripts/demo-scale.mjs` tells the user to "Sign in as admin / strata-dev-admin and open Desk"
  (`:9-10`). Under `isolation-aws.md` no manage path accepts a password (its C3) and a manage
  passkey is the only credential that opens a manage session (C2), so that flow ends there.

### 1.5 Provisioning is check-then-act

Both callers check that the tenant is absent, then install (`provision.rs:52-58`,
`seed.rs:104-111`). `begin_provisioning` claims nothing: the adapters insert the id into an
in-process `announced` set (`storage-sqlite/src/lib.rs:6259-6265`,
`storage-postgres/src/lib.rs:5505-5511`); the trait default does nothing
(`storage-api/src/lib.rs:1645-1647`). Three destruction paths follow:

1. Two concurrent installs of one id: the second `CreateTenant` is refused `TenantExists`
   (`crates/kernel/src/transition.rs:114-119`), the second call has set `begun`, and its failure
   branch calls `reset_tenant`, removing the first caller's tenant (`seed.rs:63-94`).
2. `rollback_provisioning` at start removes every `provisioning` row
   (`storage-sqlite/src/lib.rs:6271-6284`, `storage-postgres/src/lib.rs:5517-5525`), so two
   processes on one Postgres store roll back each other's in-flight installs.
3. `create_tenant_db` treats any `provisioning` row as an unfinished install and removes the tenant
   before creating it (`storage-sqlite/src/lib.rs:2236-2244`, `storage-postgres/src/lib.rs:1636-1642`).
   On Postgres `tenant_db` sees only `active` rows unless the tenant is cached in this process
   (`:1587-1602`), so process B's `CreateTenant` for an id process A is provisioning removes A's
   install.

Nothing fences the commits in between either. On Postgres a process keeps the scope it opened
(`cached(tenant)` first, `:1587-1602`), and the schema comes from `placement.place(tenant)`, a
function of the id (`:1643-1647`), so a stalled process whose tenant was removed and re-created by
another writes into the new install. On SQLite the open map caches the `Database` handle
(`storage-sqlite/src/lib.rs:2228-2230`). `finish_provisioning` is a plain state flip with no owner
check (`storage-postgres/src/lib.rs:5513-5515`, `storage-sqlite/src/lib.rs:6267-6269`).
`begin_provisioning` is implemented by five decorators (`storage-api/src/resident.rs:1577`,
`sealed.rs:1889`, `simulation/src/faults.rs:1132`, `projections/tests/common/hooked.rs:804`,
`ws-bench/src/delegate.rs:819`); the memory adapter uses the trait default.

### 1.6 `tenants/` layout, templates and hosts

- `crates/protocol/src/tenants.rs` loads a directory per tenant: `tenant.json`, an optional
  `"template"` that merges the structural sections (roles, objects, workflows, policies, queries,
  views) of another file, and `{ "$file": ... }` record fields replaced by a file's text
  (`tenants.rs:6-12`, `116-155`). A merge is per section, only for sections the tenant lacks
  (`:120-126`). `load_tenant` removes `"template"` before parsing (`:120`), and `LoadedTenant` keeps
  only the bundle and the dev accounts (`:35-38`), so nothing downstream knows the template. Paths
  are confined (`allowed` `:78-88`, `confined` `:96-113`); `_` directories are not tenants
  (`:174-179`).
- Three directories exist: `fieldnotes` (a publication, ~9 KB of bundle plus seven Markdown posts),
  `tidewater` (a second publication on the same template), and `_templates/publication.json`.
- The theme today is chosen, not authored: `accent` and `paper` are checked against fixed token
  lists by constraints (`tenants/_templates/publication.json:71-72`; `crates/substrate/src/theme.rs:1-5`,
  `ACCENTS` `:14`). `site-as-data.md` section 6 replaces this with a `theme` element whose
  `tokens` the kernel checks.
- The image copies `tenants/` and points `STRATA_TENANTS` at it (`deploy/Containerfile:59`, `:63`).
- Hosts: start-time seeding binds no host. The shipped compose file maps hosts statically
  (`deploy/compose.yaml:49`, `:51`: `127.0.0.1=fieldnotes,localhost=fieldnotes,tidewater.localhost=tidewater`).
  `tenant-code.md` 4.1 makes static maps development-only and gives each tenant a `site` and a
  `manage` binding from the backend's directory.

### 1.7 Run-time provisioning

`POST /internal/platform/tenants` takes a bundle (without `template` or `$file`), the owner's
address and the site origin (`crates/backend/src/provision.rs:22-35`). It installs through
`install_bundle` (`:58`), then, after the bracket, gives the owner a login with an unknown password
(`:69`), an invitation link, and binds one origin (`:76`, `hosts::bind_origin`, which requires the
tenant to exist, `hosts.rs:104-112`), and audits `platform.tenant_created` (`:102`). The dev route
`/internal/dev/provision-tenant` drives it with `throwaway`-prefixed ids (`dev.rs:32`, `100-110`).

### 1.8 Products and `specc bundle`

- A product is a JSONC file layered on `specifications/spec.jsonc`. `specc bundle --spec <file>
  --product <file> --out <dir>` checks it and writes one deterministic `<product id>.bundle.json`
  (`crates/spec-compiler/src/bundle.rs:1-40`; `main.rs:133`). Anything unbindable is refused
  (`bundle.rs:35-39`).
- A `ProductBundle` carries mail and notice templates, holds, separations, capabilities, settings,
  ledger units, pools and limits, segments, event kinds and `ui` (`substrate/src/product.rs:177-221`).
  It installs as one `ChangeSchema` with the ownership record; segments go through the segment store
  (`product.rs:1-37`). Routes: `/internal/products/install|upgrade|remove` (`products.rs:344-411`).
  A schema change is capped at 200 changes (`crates/kernel/src/limits.rs:21`); an over-cap product
  installs in planner stages (`crates/corpus/tests/staged_install.rs:1-5`).
- The hot-reload family `service-desk-v1..v6` plus `knowledge-base-v1`
  (`crates/substrate/tests/hot_reload_fixtures.rs:1-9`) is the precedent for a sequence of
  definitions applied to one tenant.

### 1.9 Bulk jobs

`strata_kernel::bulk` decides a batch of at most `MAX_BATCH_CHANGES` = 1,000 record intents of one
kind on one object type (`crates/kernel/src/bulk.rs:1-22`). `BulkJob::run`
(`storage-api/src/bulk.rs:318`) commits a batch in one transaction through `Store::commit_batch`
under `bulk:<job>:<n>`, writes a progress document, resumes at the first unrecorded batch, and
withdraws then rebuilds maintained structures (`bulk.rs:1-23`; projections register their own,
`crates/projections/src/bulk.rs:1-15`). Two limits matter here:

- A job has one `ctx`: "the principal the changes are decided for, and the time they are made at"
  (`bulk.rs:268-278`); every batch is decided with a clone of it (`:490-493`). One job, one
  principal, one timestamp.
- `run` refuses an object type that is the subject of any segment, "whose memberships a bulk job
  does not move" (`bulk.rs:333-344`).

`commit_batch`'s trait default is not atomic; the adapters override it (`lib.rs:1834-1842`). The
backend does not call bulk anywhere today, so the checks of 1.2 have no bulk counterpart.

### 1.10 The enterprise corpus

- `tests/corpus/enterprise/` holds 14 product files declaring 1,071 entities. `crates/corpus`
  installs them into one tenant and fills it (`crates/corpus/src/lib.rs:1-17`;
  `load.rs:1-13`), through the store's `execute` directly (`load.rs:232-237`), with no HTTP layer,
  session, step-up or audit, so none of 1.2. Its bracket copies the backend's (`load.rs:241-330`),
  and `--replace` calls `reset_tenant` (`load.rs:250-255`).
- `populate.rs` generates records from the seed: references resolve, Zipf skew, one population of
  people, field meaning guessed from names (`populate.rs:1-30`, `345-360`). One commit per record;
  its doc says "the kernel has no multi-intent commit" (`:14-16`), stale per 1.9. Timestamps are
  fixed constants (`:47-53`).
- Determinism: SplitMix64 with per-label streams (`crates/corpus/src/rng.rs:1-4`, `derive` `:27`).
  `tenant_hash` hashes the kernel `TenantState` only (`load.rs:674-679`). `corpus_slow.rs` checks
  memory and SQLite, not Postgres (`crates/corpus/tests/corpus_slow.rs:1-3`).
- Scales: tiny 300, small 3k, medium 30k, large 130k, xlarge a little above 1M records
  (`crates/corpus/src/scale.rs:17-40`).
- Not done: ledger postings, segment membership, files, settings writes, theme variation, locales,
  hostile or RTL values, members other than the owner.

### 1.11 `scripts/demo-scale.mjs`

It loads the xlarge corpus into SQLite on top of `tenants/fieldnotes` with `--lenient` (records the
kernel refuses are counted and skipped, `:77`; `crates/corpus/src/catalogue.rs:62`), records a
marker, and starts the stack in development mode (`:1-18`, `65-83`), reloading only when scale,
seed or counts change (`:61-65`).

### 1.12 Start-up and serving

The listener is bound before `run_app` and not served until `seed::seed` returns: "a connection
made before that waits in the socket's backlog and gets no answer, health included"
(`lib.rs:84-92`). The janitor and the automation worker start only after seeding (`lib.rs:111-128`).
The gateway's health check gives about two minutes (`compose.yaml:53-58`: 5 s interval, 24
retries). A long start-time install therefore fails health checks and is restarted.

### 1.13 A hand-made gap inventory: `docs/plinth`

`docs/plinth/` keeps a table of 72 platform capabilities (`docs/plinth/PORTING.md`); some
rows have since landed (`AssignScopedRole` at `crates/model-core/src/types.rs:5999`,
`PostLedgerTransaction`, `ExpireLedger`, `RefreshComputed`, `FileHold`, `DecideHold`). Not
re-verified row by row. Section 3.2 makes this a property of seeds.

## 2. The seed format and tool (proposed)

### 2.1 What a seed is

A **seed** is a JSONC document (or a directory whose root is `seed.jsonc`) that describes one kind
of tenant, plus parameters. **Compiling** a seed with parameter values gives an **install plan**:
an ordered list of steps with absolute times. **Applying** a plan runs each step through the
install module (2.6). The plan is the reproducibility unit.

```jsonc
{
  "seed": {
    "id": "blog-small", "version": "1.0.0", "platform": { "min": "0.2" },
    "extends": ["_base/publication"],
    "requires_plan": "standard",               // checked before apply; set only by the operator (2.6)
    "params": { "scale": "tiny", "rng": 1, "locales": ["en"], "edge": [],
                "tenants": 1, "tenant_id": "blog-{n}", "epoch": "2026-01-05", "span_days": 365,
                "jobs": "drop" }
  },
  "tenant": { "name": "{{words 2 title}}", "owner": "user:admin",
              "template": "_templates/publication.json", "site_product": "publication_site" },
  "hosts": { "site": "{tenant}.localhost", "manage": "{tenant}.manage.localhost" },
  "products": [ { "file": "@fixtures/products/badges.jsonc" } ],
  "site": {                                    // site-as-data.md section 2
    "product": "_products/publication_site.jsonc",
    "layouts": { "$file": "layouts.jsonc" },   // `layout` overlays on product screens
    "own": { "$file": "own.jsonc" }            // tenant-owned screens/shell/nav no product owns
  },
  "theme": { "base": "fieldnotes", "seeds": { "accent": "#3f6b4a", "neutral": "warm" } },
  "settings": [ { "id": "comments_open", "level": "tenant", "value": { "Bool": true } } ],
  "people": { "count": { "tiny": 6, "small": 40, "large": 4000 },
              "roles": [ ["author", 0.2], ["editor", 0.05] ], "importer": "user:directory-sync" },
  "members": [ { "principal": "user:ines", "roles": ["editor"] } ],
  "records": [ { "key": "hello", "object": "post", "as": "user:ines", "fields": { "title": "Hello" } } ],
  "generate": [
    { "object": "post", "count": "scale.posts", "as": "people.role(author)",
      "fields": { "body": { "gen": "markdown", "paragraphs": [2, 12] },
                  "category": { "ref": "category", "skew": 1.1 } },
      "then": [ { "set": { "status": "'published'" }, "share": 0.8 } ] }
  ],
  "ledger": [ { "unit": "badges__points", "postings": { "per_person": [0, 40], "skew": 1.3 } } ],
  "files": [ { "blob": "sha256:9f2c...", "as": "user:ines", "attach": "@hello.cover" } ],
  "code": [ { "$file": "code/release.json" } ],
  "expect": { "refused": [], "gaps": [], "held": 0, "deleted_after_start": [] }
}
```

Development logins are not a section of the seed; they live in `accounts.dev.jsonc` and compile
into a separate plan file (2.7).

| Section | Lowers to | Exists today? |
|---|---|---|
| `tenant` | the whole-tenant `Bundle`; `site_product` is kept as a bundle field (5.2) | bundle yes; field new |
| `hosts` | `host` steps after the `finish` step, idempotent and reconciled at every start (2.6): one `site` and one `manage` binding through the backend host directory (`tenant-code.md` 4.1), patterns expanded per tenant | `bind_origin` binds one kindless origin (`hosts.rs:104`); kinds new there |
| `products` | `specc bundle`, then `install_product` (2.6), the function the product route also calls | route yes; extraction new |
| `site` | install of the site product through `install_product`; `layouts` become `layout` elements over its screens (`site-as-data.md` section 2); `own` becomes owner `ChangeSchema` defines of elements no product owns, staged past 200 with the `ui-replace` last (`site-as-data.md` 8.2). Every view and screen a seed or product defines states `surface`; an omitted one is `manage`, and a `manage` screen's route must be `/apps/<product id>/...` (`site-as-data.md` 2, 5.1-5.2), else the kernel refuses it | elements proposed there |
| `theme` | one `theme` element carrying `tokens`, derived from `seeds` by the substrate at plan time, checked by the kernel on the `ChangeSchema` (`site-as-data.md` 3.4, 6.1-6.2) | proposed there |
| `settings` | `WriteSetting` at tenant or team level; person level only `as` that person (`types.rs:6112-6123`); platform level refused (`kernel/src/settings.rs:25-27`) | yes |
| `people`, `members`, teams | `AssignRole`, `AssignScopedRole`, `DefineTeam` (team and label, `types.rs:6017-6022`), `AddTeamMember`; hierarchy is a record tree (4.2) | yes |
| `records` | `CreateRecord`, then `UpdateRecord` for back references and `then` | yes |
| `generate` | per-intent commits, or bulk jobs where a group of records shares one principal (2.6 Bulk) | kernel and store yes; backend wiring no |
| `ledger` | `PostLedger` / `PostLedgerTransaction`; expiry through the chain the commit hook starts (2.6) | intents yes; hook new |
| segments | product segments through `install_product`, deferred past bulk loads of their subject; members decided inline at the step's time (2.6 Inline jobs) | route yes; inline batches new |
| `files` | upload of a blob from the plan's `blobs/` by hash, scan run inline at the step's time, attach in a record write | upload path yes (`files/mod.rs:1-20`); inline scan new |
| `code` | a publish by the platform job principal (`PlatformJob`) while `provisioning`; code stays off on every host until an owner enables it (2.6, `tenant-code.md` 4.7) | no; stated in `tenant-code.md` 4.7 |

### 2.2 Install plan

```jsonc
// plan.jsonl: one line per step, then a trailer; blobs/<sha256> beside it
{"n":1,"tenant":"blog-1","as":"user:admin","at":1736035200000,"kind":"intent","intent":{"CreateTenant":{...}}}
{"n":2,"tenant":"blog-1","as":"user:admin","at":1736035200050,"kind":"product","bundle":"sha256:..."}
{"n":3,"tenant":"blog-1","as":"user:directory-sync","at":1736035200100,"kind":"bulk","object":"person","bulk":"load","intents":[...]}
{"n":4,"tenant":"blog-1","as":"user:ines","at":1736121600000,"kind":"file","blob":"sha256:9f2c...","key":"cover1"}
{"n":5,"tenant":"blog-1","as":"user:admin","at":1736121600100,"kind":"segment-ensure","product":"badges"}
{"n":6,"tenant":"blog-1","at":1736121600200,"kind":"release","manifest":"sha256:...","blobs":["sha256:..."]}
{"n":7,"tenant":"blog-1","at":1736121600300,"kind":"finish"}
{"n":8,"tenant":"blog-1","kind":"host","host":"blog-1.localhost","host_kind":"site"}
{"trailer":{"seed":"blog-small@1.0.0","params":{...},"epoch":1736035200000,"spec_hash":"...",
  "requires_plan":"standard","counts":{"records":412,"bytes_est":1843200,"jobs_peak_minute":12,
  "jobs_peak_day":380},"check_at":1736208000300,"jobs":"drop","steps":8,"plan_hash":"..."}}
```

Step kinds: `intent`, `product`, `bulk`, `file`, `segment-ensure`, `release`, `finish`, `host`.
There is no `dev-account` or `dev-credential` kind in `plan.jsonl`. Exactly one `finish` step, after
every step that writes tenant state and before every `host` step; `release` steps come before it;
`host` steps carry no `at` (they write no tenant state). Intents are the kernel's serialised form,
checked against the generated types at load. Records refer to earlier records by plan-local keys
(`@hello`), resolved from step outputs at apply time, as `RecordSpec.key` does
(`bundle.rs:375-376`); a bulk step returns the created id of each item (2.6 Bulk), and a bulk batch
that needs a key created in the same batch is split. A plan never contains a record id it invented.
`counts` is what `requires_plan` is checked against; `check_at` is the clock the gate's after-apply
checks run at (2.5). `at` is absolute and non-decreasing. A file step names a
blob by hash only; the runtime opens `blobs/<sha256>` inside the plan directory, checks the hash,
and never resolves a seed path.

A plan can be diffed, hashed, cached, shipped into an image, and replayed; the generator never sees
the store.

### 2.3 Composition: base plus overlays

`extends` lists seeds applied in order before this one. Merging is per entry, keyed by id, not per
section as `template` is today (`tenants.rs:120-126`):

- `roles`, `objects`, `settings`, `products`, `generate` merge by id; a later entry replaces the
  fields it names; `{"$remove": true}` deletes; a list is replaced unless `{"$append": [...]}`.
- `site.layouts` and `site.own` merge by element id; `theme.seeds` and `theme.overrides` by token.
- `records` and `members` concatenate; two seeds giving one record `key` is an error.
- `params` merge by name; the command line wins.
- Two overlays that set the same field of the same entry, neither extending the other, is an error
  naming both.

Typical stack: `_base/publication` → `blog-small` → `_edge/rtl` → `_scale/large`. The corpus
becomes `_base/empty` → `enterprise`.

### 2.4 Parameters and variation

- **RNG**: `Rng::derive(seed, label)` with labels `<tenant n>/<object>/<field>` (`rng.rs:27`). No
  clock, environment, address or hash-map order is read at compile time, except the date for
  `epoch: "recent"` (2.5), which is recorded in the trailer.
- **Scale**: the corpus ladder (`scale.rs:17-40`), with per-seed counts or expressions.
- **Tenants**: `tenants: N` with `tenant_id: "blog-{n}"` yields N plans differing in id and RNG
  stream, or N identical sites with `vary_per_tenant: false`.
- **Matrix**: `--vary locale=en,ar,ja --vary edge=none,hostile` gives one plan per combination;
  two combinations yielding one id is a compile error.
- **Locales**: per-locale word lists; a `dir: rtl` locale sets the record language field where the
  object declares one (`language_field`, `translation_group`, `bundle.rs:124-127`).
- **Edge profiles**, overlays under `seeds/_edge/`:

| Profile | What it produces | What it tests |
|---|---|---|
| `long` | strings at `MAX_STRING_BYTES`, records at `MAX_RECORD_BYTES` (`kernel/src/limits.rs:7`, `:11`), unbroken tokens, 500-item lists | truncation, overflow, limit refusals |
| `rtl` | Arabic and Hebrew, mixed direction, numbers inside RTL | direction handling (a gap, 4.4) |
| `unicode` | combining marks, ZWJ emoji, astral plane, NFC/NFD pairs that must collide on unique fields | normalisation (`bundle.rs:178`) |
| `empty` | every type at zero, owner only, no settings, no `theme` element | empty states; theme fallback |
| `hostile` | `<script>`, `javascript:` links, raw HTML in Markdown, U+202E, `../` in slugs, 10k-deep JSON; hostile `tokens` (`"red; background:url(x)"`, `var(--x)`, `calc(1px)`, an out-of-range radius, `#fff` on `#fff`) | text stays inert; the **kernel** refuses each token by type, range or contrast pair (`site-as-data.md` 6.2 steps 1-2) |
| `sparse` | optional references unset, optional fields absent | null paths in views |

The `hostile` profile puts its bad theme values in `tokens`, bypassing the substrate derivation,
because the kernel check on `tokens` is the control; `expect.refused` names the kernel refusal code
for each. A hostile value in `seeds` is a separate case: `seeds` are advisory under
`site-as-data.md` 6.1 and the kernel does not check them, so the compiler refuses one at plan time
(`seed.theme-seed-invalid`) and the gate asserts that, which tests the author tool and nothing more.
A hostile value that installs and no assertion covers is a test failure. Until `site-as-data.md`
8.3 step 6 drops them, the `accent_token`/`paper_token` constraints are a second refusal target.

### 2.5 Determinism, time and what is proved

**Time is in the plan.** Job admission places jobs by the UTC day and minute of the commit's `now`
(`storage-api/src/admission.rs:10`, `:58`, `:78`), held jobs write exception records (`:74-76`),
and ledger caps count credits per UTC hour, day, Monday week and month, with the period's absolute
start stored in the account (`kernel/src/ledger.rs:3`, `:199-226`). A relative time cannot make
those outcomes relative. So:

- Every step carries an absolute `at`. Apply sets `ctx.now = at` for the step, and every route
  effect the install module runs takes the step's time instead of `app.now()` (`ProductTarget.now`,
  the expiry chain's first due time; 2.6). Apply reads the wall clock for one thing: it refuses a
  plan whose last `at` is after now (no future records).
- The epoch is fixed at **compile** time. `epoch: "<date>"` is literal. `epoch: "recent"` resolves
  to 00:00 UTC on the Monday on or before `compile date - span_days`, recorded in the trailer and
  part of `plan_hash`. Snapping to a Monday keeps minute, hour, day and week phases equal between
  two `recent` compiles in different weeks; month phases differ.

**Guaranteed, checked in the gate:** `plan(seed, params, spec)` is byte-identical across runs and
machines for a literal epoch. `apply(plan)` into an empty store gives the same `seed_hash` on every
target (memory, SQLite, a started backend, and Postgres once `corpus_slow.rs` gains it) and at any
apply time, because nothing in apply reads the clock. The tenant id is part of both hashes. Gate
seeds use literal epochs.

**Weaker, stated:** two `recent` compiles in different weeks are different plans. They give the
same record set, the same job placements and the same hour/day/week cap outcomes; a seed with a
monthly ledger cap may accept different postings, so such seeds are compared by record set only.

**Not guaranteed:** identical bytes across spec versions; applying into a store that holds the
tenant (refused).

**Two hashes.** `tenant_hash` (`load.rs:674-679`) covers kernel `TenantState`. `seed_hash` adds a
canonical digest of the non-kernel state the plan writes: file metadata without upload ids and
times (stored ids are random, `files/upload.rs:411`) but with the scan verdict and `scanned_at`,
segment catalogue, membership and the segment log cursor (all decided inline, 2.6), ledger
limits, host bindings, release manifests by hash, held exception records, and account rows
without password hashes (Argon2id with a fresh salt per hash, `auth.rs:332`). Jobs, idempotency
entries, job usage counters and bulk progress documents are excluded. `seed_hash` is taken after
the last `host` step, so it covers the bindings it lists.

**After apply.** Clock-driven work acts on seeded data once the tenant is active: retention
deletes seeded personal records older than their period (1.2); the expiry chain (2.6) expires
credits whose expiry has passed; computed fields that read `now`
(`crates/kernel/src/computed.rs:10-11`); the 24-hour purge of unreferenced files
(`files/mod.rs:22-24`). These are outside `seed_hash`. A seed with retained personal data either
generates ages inside the retention period or lists the expected deletions in
`expect.deleted_after_start`. The gate checks the list at a fixed clock, never at the calendar
date: it builds a fresh `App` over the seeded store, sets its clock to the trailer's `check_at`
(`App::set_clock`, `app.rs:548-550`, a once-only clock meant for deterministic runs), then runs one
janitor pass and one worker drain. `check_at` defaults to the last `at` plus one day. So the list is
a function of the plan alone, and an expectation written today holds next year. In a served
deployment the same work runs at wall time; that is the intended behaviour, not a gate input.

**Files.** An upload is `scanning` until the scanner decides (`files/mod.rs:15-17`). The install
module scans inline at the step's `at` (2.6 Inline jobs); `rejected` fails the plan. The scanner is
the `App`'s (`app.files.scanner()`, `scan.rs:182`), so a served start uses the deployment's real
scanner, and an unreachable scanner fails the plan after the scan job's retry policy. A stub
answering `clean` without reading the bytes exists only in test builds and development builds
(feature `development`), stated as development-only; the shipped `DevScanner` (`scan.rs:39-77`,
rejects the EICAR string) is the default there. The verdict is in the hash.

**Proved:** seeding adds no proof obligation and gets no proof. Seeded kernel state is reached only
through kernel transitions, so it has the same coverage as runtime state: L1 for the intent kinds
in `crates/verification/src/lean_diff.rs:32-56` (`GENERATED_INTENTS`, which include `schema`,
`setting`, `ledger`, `team`, `assign`), in the fixture's world of two tenants plus one created
(`guarantees.md`, kernel core row); tests and differential runs for the rest, including product
`ChangeSchema` with ownership, `AssignScopedRole`, `PostLedgerTransaction`, `ExpireLedger` and bulk
batches. Segments have L0 statements: `lean/Strata/Segments.lean` (slice 16, imported by
`Strata.lean:2-3`) models `segDefine`, the record pass and the rebuild, but no L1 (`segment` is not
in `GENERATED_INTENTS`), and its abstraction 4 leaves out batches and continuations, which is the
path seeds use (2.6 Inline jobs). Accounts, credentials, files, hosts and the provisioning row are
covered by no Lean statement. Generator determinism is tested, not proved.

### 2.6 Installing: one implementation, shared with the backend

**The same per-intent path plus the same route effects.** A new module
`crates/backend/src/install.rs` holds the provisioning bracket, the per-step dispatch, the bulk
wrapper and the inline job runner, and is the only install code `seed.rs`, `provision.rs` and the
seed tool use. Every target builds a backend `App` over its `Store` (`App::new`,
`crates/backend/src/app.rs:332`; the simulation crate already does, `lib.rs:50`) with mail stubbed
for tests and a scanner per 2.5. Intent steps call `run_intent_unaudited` with `ctx.now = at`.

**Schema commits go through `commit_schema`.** `site-as-data.md` 8.2 makes
`commit_schema(app, intent, authority)` the only function that passes an `Intent::ChangeSchema` to
`execute`, with a test asserting it. The install module routes every `ChangeSchema` through it:
the whole-tenant bundle's schema intents, `site.own`, the `theme` element, product installs
(inside `install_product`, both its `run_planned` stages and the ownership record) and the staged
stages past 200 changes. The `Authority` it passes is the platform job one.

**The platform job principal.** One named principal, `Principal::PlatformJob`, is the identity of
seeding, provisioning and the `site-as-data.md` 3.5 job; `site-as-data.md` 8.2 calls it "the
platform job principal" and this document uses the same name (earlier drafts said "platform
actor"). It is distinct from `Principal::System`, the identity jobs and automations act as
(`backend/src/ledger.rs:775-786`, `segment_pump.rs` `Context { principal: Principal::System }`).
Its value and the matching `Authority` are constructible only through a sealed constructor visible
to `install.rs` and the 3.5 job module; no contract, route, job kind or automation step can name it
(proposed: the kernel refuses `PlatformJob` wherever a schema names a principal).
Test: a grep-style unit test that the constructor has exactly those callers, and a kernel test that
a trigger or automation naming it is refused. Intent steps of a seed still run `as` the principal
the plan names (owner, importer, a person); `PlatformJob` is the identity only for schema commits,
the bracket and `release` steps.

The route effects of 1.2 are shared, not copied:

| Effect | Change |
|---|---|
| Ledger expiry chain | moves out of the `declare-unit` route into a post-commit hook in `run_intent_unaudited_by`'s success branch: a committed `ChangeSchema` that declares a unit with an expiry starts the chain under the existing once-only key, due at the first multiple of `EXPIRY_INTERVAL_MS` after `ctx.now`. The route, product installs, bundles and seeds all get it. Product installs that declare expiring units start expiring credits: a behaviour change that fixes today's gap |
| Expiry chain catch-up | `next_expiry_job` (`ledger.rs:717-736`) changes from "previous due plus one interval" to the first multiple of the interval after `max(previous due, now of the run)`, the rule segment refresh chains already follow (`segment_jobs.rs:128-132`). A seed whose epoch is a year back leaves one historic job, not ~8,760: its first run expires everything due at the run's `now`, and the next job is due in the next hour. Idempotence holds: two attempts of one job in one interval create the same key; attempts in different intervals create two jobs that both land on the grid and merge on the next key, and every expiry entry is keyed `expiry:<bucket start>` (`:737-741`), so nothing posts twice. Test: a chain whose first job is 30 days late runs once and leaves exactly one waiting job |
| Product install | the body of the route (`products.rs:181-292`) becomes `install_product(app, actor, bundle, now, segments)` with `actor` a `Context` plus its capabilities instead of an `Identity`; `product_segments::{precheck, take, put_back, define_all, ensure}` and `define_changes` take that `Context` too, so a definition carries the step's `at` and not `app.now()` (`product_segments.rs:153`). The route calls it with the request's identity and `app.now()`; the install module with the platform job `Authority`, the owner as the recorded installer, and the step time. It keeps the platform range check and `undo_install` |
| Deferred segments | `install_product(..., segments: Deferred)` commits the schema change and ownership record and defines no segment; a later `segment-ensure` step calls `ensure` (today's repair path, `products.rs:271`) to define the missing segments, then the inline job runner decides their members (below). Only the install module may defer, only while the tenant is `provisioning`, and a failed ensure fails the plan |
| Change audit | skipped, as today's seed; one `platform.tenant_seeded` entry per tenant |
| Retention | unchanged; 2.5 After apply |

**Inline jobs.** Some worker jobs produce state the seeded tenant is defined by; the worker does not
run during an install (1.12), so the install module runs those inline. One rule decides which:

| Job kind | During apply | Why |
|---|---|---|
| Segment batch (`SegmentWork::Batch`) | run inline: after each `define`, loop `segments::run_batch` with `ctx.now = at` until `next` is `None` | membership is seeded state and in `seed_hash` |
| Segment events (`SegmentWork::Events`) | run inline: after every step that wrote segment events (a batch, or a record commit that moved a membership, which `execute_by` decides with the change), call `segment_pump::pump(store, tenant, at, false)` until it hands on nothing | the cursor must reach the end of the log before `finish`; a cancelled events job leaves the cursor behind, and the next real event would then hand the whole seeded history to the triggers |
| File scan (`ScanFile`) | run inline: `scan::run_scan_job(app, tenant, file, false, at)` right after the upload, before any step that attaches the file | the verdict is seeded state; no worker exists to run it |
| Rendition | cancelled while the job kind can only fail (`scan.rs:233-245`); run inline at `at` once it produces output | a rendition is file state like the verdict |
| Platform chains: ledger expiry, retention, segment refresh | kept, due on their grid (above) | they must exist after start; the grid rule bounds each to one catch-up run |
| Everything else: automation runs started by triggers or the pump, fan-out batches, mail, digests, webhooks, exports | governed by `jobs` | these are effects on the world, not tenant state |

The batch jobs created by a `define` are left behind once their rows are run: a job whose row has
moved on or is gone runs nothing (`segment_jobs.rs:4-10`). The module cancels them anyway so no
stale row reaches the worker. The inline runner runs jobs as the worker would (same functions, same
`Principal::System` for pump and batches) with the step's time; only the trigger lies outside it.

**The `jobs` policy** governs only the last row:

- `drop` (default): before `finish`, the install module cancels every waiting job of that row with
  `Store::job_cancel` (`storage-api/src/lib.rs:1506`). The pump has already moved the cursor past the
  seeded events, so a historic audience entering a segment starts nothing after start and a later
  real event hands on only itself. Historic recognitions send no mail.
- `keep`: those jobs stay, due at their placed (historic) times, and run on the first worker pass:
  seeded audiences fire their automations and mail goes out. Allowed on in-process targets and
  development starts; the image build refuses a `seeds.lock` entry with `jobs: keep`, because a
  served start would send historic mail to whatever addresses the plan holds.

Either way the compiler spaces `at` times so that an upper bound of jobs per minute and per day
(triggers on the object type times intents, plus segment events) stays within the target plan's
admission allowance, so no job is held; `counts.jobs_peak_*` records the bound. Any held exception
record that still occurs is in `seed_hash` and must match `expect.held`.

**Bulk.** A bulk job fixes its principal and its time (1.9) and varies only the intents. So:

- The compiler groups a generator's records by `as` principal. A group of at least 100 records
  becomes bulk jobs of one (object, phase, principal), with the job's time the `at` of its first
  record; every record of the job gets that timestamp. Smaller groups, and generators whose `as`
  varies per record (Zipf-skewed givers, authors drawn from a role), keep per-intent commits, each
  with its own `at`. In practice bulk carries importer-shaped loads (the people directory, a
  catalogue, history imported by a service client), which is how such data arrives in a real
  tenant; the corpus today commits per record (`populate.rs:14-16`) and stays within reach.
- A type that is the subject of a segment cannot be bulk-loaded (`bulk.rs:333-344`). The compiler
  orders every bulk load of a subject type before the `segment-ensure` step that defines segments
  over it, and installs those products with deferred segments. A seed that needs a segment defined
  before a bulk load of its subject is a compile error (`seed.bulk-segment-subject`).
- `run_bulk_unaudited(app, ctx, spec, batches) -> Vec<BulkItem>` wraps `BulkJob::run`: before each
  batch the attach check of every intent, the record quota as `held + creates <= allowance` and bytes
  as `held + sum(sizes)` with `check_write`'s arithmetic; job admission through `JobAdmitter` (needs a
  `commit_batch` path that takes an admitter, step 1); after each batch statistics and logs; after the
  job one hub notice and the rebuild of the `Maintained` list.
- **Created ids.** `BulkJob::run` returns `Progress`, counts only (`storage-api/src/bulk.rs:196-210`),
  and ids are allocated in decision order from `next_record` (`kernel/src/operations.rs:1210`), which
  automations also advance, so the module cannot predict them. `run` changes to return, per item in
  input order, `BulkItem { index, id: Option<RecordId> }` taken from the batch's transitions; the
  progress document stores each committed batch's ids (at most 1,000), written in the batch's own
  transaction, so a batch found committed on a replay inside one apply (`Progress.skipped`) returns
  the same ids from there. The install module binds the plan-local keys of the step from that list.
- **Lenient bulk.** A batch is decided whole, and one domain refusal refuses it
  (`BulkError::Refused`, `storage-api/src/bulk.rs:330-331`). Under `--lenient`, a refused batch is
  committed again as per-intent commits with the job's `ctx`, the refused intents are counted and
  skipped, and their keys stay unbound (a later step that needs one fails the plan). Without
  `--lenient`, a refused batch fails the plan.
- Job ids are `seed-<plan_hash prefix>-<n>`, so a batch committed twice within one apply is
  recognised. They do not make a crashed apply resumable (below).

**Atomic claim with fencing (fixes 1.5).**

```rust
pub struct Claim {
    pub token: ClaimToken,     // process instance id + 128 random bits
    pub generation: u64,       // per tenant id, strictly increasing across claims
    pub lease_until: Timestamp,
    pub plan: PlanName,        // billing plan, from the operator (below)
}
// Store trait, no default bodies:
fn begin_provisioning(&self, tenant: &TenantId, claim: &Claim) -> StoreResult<bool>;
fn renew_claim(&self, tenant: &TenantId, token: &ClaimToken, until: Timestamp) -> StoreResult<bool>;
fn finish_provisioning(&self, tenant: &TenantId, token: &ClaimToken) -> StoreResult<bool>;
fn release_claim(&self, tenant: &TenantId, token: &ClaimToken) -> StoreResult<bool>;
```

- `begin_provisioning` inserts the directory row as `provisioning` with the claim, and returns
  `false`, changing nothing, if any row for the id exists. `generation` is one more than the
  highest generation the control database has recorded for the id (kept after removal).
- **Every transition of a claimed row is a compare-and-set on the token**: renew, finish (the flip
  to `active`) and release (compare-and-remove). A `false` answer means the claim is lost and the
  install fails without removing anything.
- **Commits are fenced by the generation.** The tenant's schema name (Postgres) or file name
  (SQLite) carries the generation: `placement.place(tenant)` plus `_g<generation>`, and
  `tenant_file_name(tenant)` plus `.g<generation>`, recorded in the directory row as both adapters
  already record the schema and file (`directory_schema`, `directory_file`). A stale process's
  cached scope or handle points at the old generation's schema or file, which removal dropped, so
  its commits fail instead of landing in the new install. After activation the generation is only
  part of the stored name; existing tenants keep their names (generation 0, no suffix).
- `create_tenant_db`, on finding a `provisioning` row: if its token equals the token this process
  registered for the id (the `announced` set becomes a map of id to claim), it creates the schema or
  file under that row; otherwise it refuses `TenantExists` and removes nothing. Removal of an expired
  foreign claim happens only in `rollback_provisioning` and the start-up wait (below), never inside a
  commit. This closes path 3 of 1.5.
- **Lease and renewal.** The lease is 30 s. A renewal thread owned by the install module, independent
  of step duration, renews every 10 s; if a renewal answers `false` or fails for longer than the
  lease, it sets an abort flag the dispatcher checks before every step and every bulk batch. A long
  batch that outlives the lease is still fenced by the generation.
- **Start-up after a crash.** The restarted process has a new token. For a `provisioning` row with
  an unexpired foreign lease, start-time seeding waits until the lease expires (at most 30 s, inside
  the health budget of 1.12 with the 60 s install cap), then `rollback_provisioning` removes it by
  compare-and-remove on the token it read, and the install runs. A row whose lease is renewed while
  waiting belongs to a live process; the tenant is skipped, logged and retried on the next start.
- `rollback_provisioning` removes only rows whose lease has expired.
- **Decorators and memory.** The trait methods have no default body, so every decorator of 1.5
  (`resident.rs`, `sealed.rs`, `faults.rs`, `hooked.rs`, `ws-bench/src/delegate.rs`) must forward
  them, and a missed one fails to compile instead of silently turning the claim off. The memory
  adapter implements the same contract in a map.

Conformance tests in step 1, on memory, SQLite and Postgres: two threads, one id, exactly one tenant
and the loser removes nothing; two processes on one Postgres, A mid-install while B runs
`CreateTenant` on the same id, A intact; **A paused past its lease** (a fault-injecting decorator
blocks A's next commit), B rolls back and installs, A resumes: A's commits and its
`finish_provisioning` fail, B's tenant is byte-identical to a run without A; a restart that finds a
live foreign lease waits and then installs once.

**Plan during the install (fixes the `standard`-only gap of 1.3).** The plan travels in the claim.
`tenant_plan` reads the plan of the row in either `provisioning` or `active` state;
`set_tenant_plan` stays `active`-only, so `change_plan` is unchanged. The plan value comes only
from the operator: `--plan <name>` on the in-process target; at start `STRATA_SEED_PLANS`, a
comma-separated list of `<tenant id>=<plan name>` (for example `eng-1=business,eng-2=business`),
any tenant not listed taking `standard`; on run-time provisioning (1.7) an optional `plan` field of
the operator-authenticated request, default `standard`. The seed only states `requires_plan`;
apply refuses when the claim's plan allows less than the trailer's `counts`. The plan is in the
`platform.tenant_seeded` audit entry. Rejected: a per-tenant allowance document written after
`CreateTenant` (`allowance` prefers it, `quota.rs:528`): it overrides the plan for the tenant's
whole life and would outlive the seed. Test: seed `engagement@xlarge` with `--plan business` into a
new SQLite file and assert no `quota:stored-records` refusal; the same with no `--plan` is refused
before the first step; a run-time provisioning request with `plan: business` installs a bundle
larger than `standard` allows.

**A crashed apply is rolled back and re-applied from nothing.** The tenant stays `provisioning`
until `finish`; on restart, once the lease has expired, `rollback_provisioning` removes it with its
bulk progress and idempotency entries, and start-time seeding installs it again. Resume was
rejected: plan-local keys resolve from step outputs held in memory, so re-entering at a step needs
those outputs persisted with the claim, and a claim that survives its process is the lease problem
again. The cost is bounded by the start-time cap below; in-process targets just run again.

**Lenient.** `--lenient` (kept for the corpus) skips records the kernel refuses with a domain error
and counts them, per intent and per bulk batch as above. A quota refusal (`quota:*`), an attach
refusal or a store error always fails the plan.

**Audit.** Unaudited per step, one `platform.tenant_seeded` entry per tenant (seed id, plan hash,
plan, step count, `seed_hash`), written after the host steps, as `provision.rs:102` does for
`platform.tenant_created`.

**Targets.**

- **In-process** (tests, `demo-scale`, the corpus): only `memory`, or a SQLite file the tool
  creates (refused if the path exists). No Postgres URL, no `--replace` on a store the tool did not
  create. Any size.
- **At start**: the backend reads compiled plans from `STRATA_SEEDS` (a list of plan directories)
  and installs each tenant it lacks, before serving (1.12). A start-time plan is capped: at most
  20,000 steps and an estimated 60 s on the reference machine, so start stays inside the health-check
  budget. The image build refuses a `seeds.lock` that lists a plan over the cap or with
  `jobs: keep`. Larger tenants are built in-process into a SQLite file and mounted (what
  `demo-scale` does today). Plans are listed by hash in `seeds.lock`; a plan whose hash is not
  listed is refused.
- **Run-time provisioning** (`provision.rs`): installs a bundle, not a seed plan, through the same
  module and claim, with the plan from the request as above; the inline job runner applies to it.
- **No run-time seed route in v1.** A later route needs: a background job, the claim, caps on steps
  and tenants per call, one seed job per process, readable progress, plans named by hash, no dev
  steps, no `--replace`, and a worker and janitor that skip `provisioning` tenants (SQLite's
  `tenants()` already does, 1.2; the worker's wake index is not verified).

Seeding after serving begins was considered for large start-time plans (tenant hidden while
`provisioning`, health reporting "seeding") and rejected for v1: the janitor and worker would then
run during installs, and the worker's handling of `provisioning` tenants is not verified.

**Hosts.** The `finish` step flips the row to `active` (compare-and-set on the token). The `host`
steps then bind the `site` and `manage` hosts through the backend host directory, as
`provision.rs:76` binds one origin after the bracket today. Host steps are idempotent (binding a
host already bound to this tenant with the same kind is a no-op) and reconciled: at every start,
for each tenant a listed plan installed, the backend re-runs the plan's `host` steps that are not
bound. A crash between `finish` and the bindings therefore leaves a tenant without a host only
until the next start; a binding that fails is logged and retried at the next start, and no longer
removes the tenant, because removal after `finish` is outside the claim. Outside development these
bindings are the only way a host reaches a seeded tenant (`tenant-code.md` 4.1). The development
default patterns are `{tenant}.localhost` (site) and `{tenant}.manage.localhost`; a seed may override
the site pattern in development only. The `fieldnotes` seed does, keeping `localhost` and
`127.0.0.1` (`deploy/compose.yaml:51`), so decision 6 (the existing host becomes the site host)
holds and journeys and scripts that use `localhost` keep working; `tidewater` keeps
`tidewater.localhost` under the default. Non-dev seeds take the patterns from operator
configuration, never from the seed, and the manage label follows `isolation-aws.md` 3.6
(`m-<16 hex>`).

**Code.** A `release` step publishes a release as the **platform job principal**, performed by this
pipeline, not by a person, and only while the tenant is `provisioning`: the compiler orders
`release` steps before `finish`, and the backend refuses a `PlatformJob` publish for an `active`
tenant. At that point no owner has signed in, no host is bound and no visitor can be served, so this
document and `tenant-code.md` 4.7 treat it as not an owner publish, to which owner decision 1's
step-up and two-owner setting do not apply. That is a reading of a decision written with "always",
and is listed for the owner to confirm (open question 11). It still writes the `change_audit` entry
and the owner notice of `tenant-code.md` 4.7, and records the release and moves the pointer only;
it skips none of the conditions for running code on a host. The `host` steps bind hosts afterwards
with `code: none`, and code goes live on a host only through an owner's `set-site-code enabled`,
with step-up and every enablement precondition of `tenant-code.md` 4.7 (host `kind: site`,
verified, not held, past the reported staleness bound, every BFF on the epoch, nothing manage- or
account-scoped bound to it).

**Owner review of a seeded release (decision 7).** Decision 7 says declared third-party origins are
"shown in the release diff"; a seeded release was never shown to any owner. So the first
`set-site-code enabled` on a release published by `PlatformJob` shows its whole manifest (declared
script origins, `index` templates, file list) as a diff from an empty release and requires the
owner to acknowledge it in the same step-up; the acknowledgement is in the audit entry. After that
the release has been reviewed by an owner before any of it runs. This is owed by `tenant-code.md`
4.7 (Items for companion documents). A seeded tenant therefore starts with its release published,
unreviewed and off. Release manifests are in `seed_hash`; release bytes are content-addressed
blobs of the plan.

### 2.7 Development credentials under seeds

Today's withdrawal reads the seed files (1.4); under plans, stripped non-dev plans, many tenants
and generated people it would silently stop working. And under `isolation-aws.md` a dev owner with
a password cannot open manage at all. The design:

1. **Only dev builds can create them.** `put_dev_account`, `install_dev_accounts`, the dev-plan
   loader and the dev credential writer move behind `#[cfg(feature = "development")]`. A release
   build's plan loader has no dev step kinds, so a dev plan does not parse.
2. **Separate plan file.** `accounts.dev.jsonc` compiles into `plan.dev.jsonl`, beside `plan.jsonl`.
   The image build copies only `plan.jsonl`, `blobs/` and `seeds.lock`; the gate checks that no
   `plan.dev.jsonl` or `accounts.dev*` file is in a release image.
3. **What dev credentials are.** Site-member logins stay passwords (`isolation-aws.md` C3 allows
   them for site members). Manage access uses **dev manage passkeys**: a fixed key pair per dev
   principal, published in `seeds/_dev/authenticators/`, whose public half the dev step writes into
   `manage_passkeys` with rpId the dev manage host (`{tenant}.manage.localhost`) and BE clear,
   skipping the Creation and Invitation ceremonies. Browser journeys load the private half into a
   CDP virtual authenticator; `npm run dev:browser` starts a browser with them loaded for people.
   This is development-only and stated as such: the rpId is a `localhost` name, so a row that
   escaped to a real store still cannot answer an assertion at a real `M_t`. **Qualification**: the
   published keys carry no attestation, so under option (a) of `isolation-aws.md` 3.3 (owner
   decision 10: every manage credential attested) they could never qualify by the attested path. The
   backend gate treats an `origin: dev` row (item 4) as qualifying only in a build with the
   `development` feature, so dev journeys can open manage at all; every other build treats it as
   non-qualifying, besides sweeping it (item 6) (`isolation-aws.md` 3.3, "Development exception").
   **Stored type**: every `manage_passkeys` row holds an `AttestedPasskey`, which attested sign-in
   needs. The dev writer emits that type's serde JSON with empty attestation data and a null AAGUID
   and root key id, not through `From<Credential>` (which needs the `danger-credential-internals`
   feature, kept off); outside development builds the null AAGUID gives `standing: none` under the
   per-request standing computation of `isolation-aws.md` 3.7. Manage sign-in is identifier-first
   (attested credentials are non-discoverable, `isolation-aws.md` 3.7), so dev journeys type the dev
   login and the virtual authenticator answers for the credential id in `allowCredentials`. Tests
   of the attested path itself use the soft token and test-only allow-list that `isolation-aws.md`
   3.3 names, not the published dev keys. Rejected: a dev-mode password branch on
   manage sign-in, which would put a password path into the manage code and make every dev journey
   test a path production does not have.
4. **Marker in the same transaction as the credential.** `accounts`, `manage_passkeys` and
   `site_passkeys` gain `origin: dev | normal` (default `normal`), in the tenant's own database or
   schema, written `dev` only by the dev writers, in the row's own insert. An upsert keeps `dev`
   (`ON CONFLICT ... SET origin = CASE WHEN accounts.origin = 'dev' THEN 'dev' ELSE excluded.origin
   END`): a normal write never launders a dev row. There is no cross-tenant index.
5. **Flag first.** The control database holds `dev_credentials_seen`, written by the dev writer
   **before** the first dev credential of a run. A crash between the two leaves the flag without a
   credential, which only costs a scan.
6. **Plan-independent sweep.** Every start of a non-dev process, in every build, before serving,
   runs `withdraw_marked_credentials` when the flag is set or the store predates step 2: for every
   tenant in the directory, `active` and `provisioning` rows both, in one tenant transaction delete
   every `origin = 'dev'` row of the three tables, remove principals left with no credential
   (`remove_principal` also removes passkeys, TOTP, recovery codes, links and federated identities,
   `storage-sqlite/src/lib.rs:5357-5366`), revoke their sessions, log
   `seed.dev_credential_withdrawn`. The flag is cleared only after every tenant succeeded. If the
   sweep fails the process does not start. A marked account is removed even if its password was
   changed (a deliberate change from today, which needs the published password to decide).
7. **Existing dev stores.** Every account in today's stores is unmarked. Step 2 ships a one-time
   migration over every tenant that marks `dev` any account whose hash verifies against one of the
   passwords published in the repository at that commit (a fixed list compiled into the migration;
   they are public already), and keeps today's file-reading withdrawal alongside the sweep for one
   release. `isolation-aws.md` 3.3 (R3) re-creates development tenants by seeding before phase 1
   anyway, which empties this case if it lands first.

Gate test: start dev on a store with two seeded tenants, generated people and dev manage passkeys,
crash once between flag and first credential and once mid-install; start non-dev on the same store
with plans that have no dev steps, and once with no plans; assert no marked row, no live session of
a withdrawn principal, every published password refused, and an assertion from each published dev
key refused.

### 2.8 Paths

A seed tree has a declared root (`seeds/`) and a fixed alias table in `seeds/seeds.jsonc`
(`@fixtures` = `crates/spec-compiler/tests/fixtures`, `@corpus` = `tests/corpus`). `extends`,
`products.file`, `site.*`, `$file` and `code` resolve against the seed's directory, the root, or an
alias; the compiler canonicalises each path and refuses one that escapes, as `tenants.rs:96-113`
does. Files enter the plan as blobs by hash (2.2). Compilation happens on an operator machine or in
CI; the runtime takes compiled plans named by hash and blobs named by hash, and opens no other path.

### 2.9 Interface and crates

```text
strata-seed plan   <seed> [--param k=v]... [--vary k=a,b]... [--tenants N] --out <dir>
strata-seed apply  <plan dir> --store memory|sqlite:<new file> [--plan <name>] [--dev]
strata-seed check  <seed>...  [--spec <file>]       # compile, no store: refusals and gaps
strata-seed hash   --store <store> --tenant <id>
strata-seed run    <seed> [...]                     # plan + apply + hash, local use
strata-seed gaps   <seed>...                         # 3.2
```

`--dev` exists only in a binary built with the `development` feature. `npm run seed -- <seed>`
wraps `run` into a new `var/` database; `demo-scale.mjs` becomes `strata-seed run seeds/enterprise
--param scale=xlarge --plan business`, and its sign-in hint names the dev browser of 2.7.

- `crates/seed` (library): format types, composition, generators (moved from the corpus),
  compilation to plans, theme derivation through `strata-substrate`. Depends on
  `strata-spec-compiler`, `strata-substrate` and the kernel types, **not** on `strata-storage-api`
  or `strata-backend`; the gate checks the dependency list.
- `crates/seed-cli` (binary): builds a store and an `App`, calls `strata_backend::install`.
- `crates/corpus` becomes a wrapper that compiles `seeds/enterprise` and keeps its report.

### 2.10 Data shapes for the spec

`seed-def` is a spec type in `specifications/` (5.1, 5.3), so `model-core` generates its Rust
types and `specc lint` checks seed files. Sketch, in the spec's JSONC style:

```jsonc
"seed-def": {
  "seed":     { "id": "slug", "version": "semver", "platform": { "min": "semver" },
                "extends": ["seed-path"], "requires_plan": "plan-name?",
                "params": { "<name>": "json" } },
  "tenant":   { "name": "template-string", "owner": "principal", "template": "path?",
                "site_product": "product-id?" },
  "hosts":    { "site": "host-pattern?", "manage": "host-pattern?" },   // dev only, 2.6
  "products": [ { "file": "seed-path", "segments": "now | deferred?" } ],
  "site":     { "product": "seed-path", "layouts": "file-ref?", "own": "file-ref?" },
  "theme":    { "base": "preset", "seeds": { "<token>": "string" }, "tokens": { "<token>": "json" } },
  "settings": [ { "id": "setting-id", "level": "tenant | team | person", "scope": "key?", "value": "SettingValue" } ],
  "people":   { "count": "scale-map | expr", "roles": [["role-id", "share"]], "importer": "principal" },
  "members":  [ { "principal": "principal", "roles": ["role-id"] } ],
  "records":  [ { "key": "key", "object": "object-id", "as": "principal | expr", "at": "offset?",
                  "fields": { "<field>": "json | gen | ref | expr" } } ],
  "generate": [ { "object": "object-id", "count": "expr", "as": "expr",
                  "fields": { "<field>": "gen | ref | expr" },
                  "then": [ { "set": { "<field>": "expr" }, "share": "0..1" } ] } ],
  "ledger":   [ { "unit": "unit-id", "postings": { "per_person": ["int", "int"], "skew": "number" } } ],
  "files":    [ { "blob": "sha256", "as": "principal", "attach": "@key.field" } ],
  "code":     [ "file-ref" ],
  "expect":   { "refused": ["code"], "gaps": [ { "code": "code", "capability": "string" } ],
                "held": "int", "deleted_after_start": ["@key"] }
}
```

**Expressions** (`count`, `as`, `set`, field values). A closed grammar evaluated by the compiler
with no access to the clock, environment or files:

```text
expr    := literal | path | call | expr "*" int
literal := "'" text "'" | int | decimal | "true" | "false"
path    := "scale." name | "params." name | "@" key ("." field)?
call    := "people." ( "role(" role-id ")" | "any()" | "in_unit(" "@" key ")" )
         | "pick(" expr ("," expr)* ")"
```

`scale.posts` reads the per-scale count table; `people.role(author)` draws a principal holding the
role, by the generator's RNG stream and skew; `'published'` is a string literal; `@hello.title`
reads a field of a keyed record known at compile time. A name outside the grammar is
`seed.expr-unknown` at compile time. Generators (`gen`) are a fixed list: `words`, `markdown`,
`name`, `email` (always under a reserved test domain), `date_within`, `int`, `choice`.

## 3. Uses

### 3.1 Where seeds are consumed

| Use | Today | With seeds |
|---|---|---|
| Local demo | `tenants/` at first start; `demo-scale.mjs` | `npm run dev -- --seed blog-small --seed engagement@small`; each tenant bound at `{tenant}.localhost` (site) and `{tenant}.manage.localhost` (manage); manage through the dev browser (2.7) |
| Containers | image copies `tenants/` (`Containerfile:59`) | compiled plans under the start-time cap, `blobs/`, `seeds.lock`; `STRATA_SEEDS` selects; hosts from operator patterns |
| Differential tests | `crates/system-differential` (`src/lib.rs:1-13`) | `install_into` worlds from plans of `intent` steps only: the kernel-only path, outside the claims of 2.6; plans with `bulk`, `file`, `product` or `segment-ensure` steps build their starting worlds from a store hydrated by the install module |
| Scale | corpus scales | any seed at any scale in-process; per-tenant fan-out |
| Browser | fieldnotes and throwaway tenants (`dev.rs:100-110`) | each journey names its seed and edge profile |
| Spec gate | corpus `check`, hot-reload goldens | `strata-seed check seeds/*` in `npm run spec` |
| Performance | demo 1; ws-bench | named (seed, params) pairs with recorded timings |
| Hot reload | service-desk v1..v6 | a seed with `steps: [v1, v2, ...]`, a sequence of plans on one tenant |

### 3.2 The forcing function

A seed may describe something the platform cannot express; the gap is recorded, not worked around.

- `expect.gaps` lists, per unexpressible element, the diagnostic that refuses it
  (`bundle.ui-unsupported`, `layer.cross-product-reference`, `bundle.section-no-place`, or the
  seed-level `seed.unsupported-section`) and a short name of the missing capability.
- `strata-seed check` fails if the refusals differ from `expect.gaps` in either direction.
- `strata-seed gaps seeds/*` prints a table like `docs/plinth/fundamentals.md`, generated from seeds.

## 4. Worked target: an employee engagement product

Described only by capabilities any vendor in the field ships, mapped to strata.

### 4.1 The shape

- **Organisations and structure**: a tenant per customer; a tree of organisational units;
  programs; configuration resolved through several tiers.
- **People**: a directory with identifiers, hierarchy and groups; profile content and reactions;
  field visibility rules; milestones.
- **Recognition**: giver, recipient, message, optional points; giving rules and limits; company
  values; a feed and search; nominations and approvals.
- **Badges**: definitions, one award per person and badge, certificates.
- **Points**: a points ledger (issue, transfer, reverse, expire, balance, history); budgets with
  ceilings; exports.
- **Rules and campaigns**: eligibility rules; event-driven awards; campaigns with audiences and
  dates.
- **Site**: pages, menus, layouts and themes with drafts, versions and rollback; feature switches;
  a media library.
- **Communications and analytics**: event emails; webhooks; reports and statistics.
- **Generated content**: generated summaries.
- **Identity**: several sign-in methods, SSO, directory provisioning, API keys, service clients,
  roles with unit-scoped assignment.

### 4.2 Mapping

The seed is `seeds/engagement/`: one product file per domain, written against
`specifications/spec.jsonc` like the enterprise corpus, plus site layouts, a theme, generators and
the `expect.gaps` list.

| Capability | strata expression | Status |
|---|---|---|
| Tenant per customer | a tenant; one database file per tenant on SQLite (`README.md`, "Run it") | expressible |
| Organisational units | a `unit` object with a self reference; teams are flat | expressible as records |
| Unit-scoped roles | `AssignScopedRole` (`types.rs:5999`); scope predicates type-checked (`kernel/src/scoped.rs:57-62`); `ancestor_of` up to `MAX_ANCESTOR_HOPS` = 32 with cycle refusal (`kernel/src/limits.rs:35`, `expr.rs:119-142`); at most `MAX_SCOPED_ROLES` = 10,000 per tenant (`scoped.rs:29`) | likely expressible; not run end to end |
| Programs | `program` object with a workflow and a ledger pool | expressible |
| Tiered configuration | settings at tenant, team, person (`types.rs:8824-8837`) | partial: no unit or program tier |
| People, profile content | `person` object with `personal` fields and retention | expressible; retention acts on seeded ages (2.5) |
| Field visibility | field `read` expressions (`bundle.rs:163`) | partial: an admin-chosen audience is data, a `read` expression is schema |
| Reactions | objects; one per person by a unique constraint | expressible |
| Milestones | append-only objects (`bundle.rs:134`) | expressible |
| Recognition and feed | object, operation, feed query; feed layout as site blocks | expressible once `site-as-data.md` blocks exist |
| Giving rules | constraints, ledger limits | partial: per-period counts need windowed aggregates |
| Nominations, approvals | workflow, holds, separations (`product.rs:197-202`) | expressible |
| Badges, one award per person | unique (badge, person); `badges.jsonc` fixture | expressible |
| Certificates | none for signing; a certificate unlocked by others is not a computed field (`computed.rs:1-22`) | partial; signing a gap |
| Points ledger | units, pools, limits; `PostLedger`, `PostLedgerTransaction`, `ExpireLedger`; expiry needs the chain hook (2.6) | partial: no reservation; a hold is a transfer (`kernel/src/ledger_transaction.rs:1-20`) |
| Budgets and ceilings | a pool per budget, ledger limits | ceilings expressible |
| Eligibility rules | admin-authored rules evaluated by the kernel | gap: expressions live in schema |
| Event-driven awards | triggers and automations (`bundle.rs:51-61`) | single events yes; thresholds a gap |
| Campaigns and audiences | object; segments (`product.rs:32-37`) | partial: membership not usable in rules |
| Pages, menus, layouts, themes | `site-as-data.md` screens, `shell`, `nav`, `theme`, `layout` | proposed there; today four layouts and eight controls (`web/src/kernel/tenant-ui.js:15-19`) |
| Feature switches | product install and remove; boolean settings | expressible |
| Media library | file store (`files/mod.rs:1-20`) | expressible |
| Event emails | mail templates (`product.rs:191`) and triggers | expressible |
| Reports | maintained summaries (`crates/corpus/src/reports.rs:1-4`) | partial: windowed aggregates |
| Generated content | none; seeds carry pre-generated records marked as such | gap for generation |
| SSO, directory provisioning | OIDC, SAML (`README.md`); SCIM (`backend/src/service/scim.rs:1-18`) | expressible |
| API keys, service clients | `backend/src/service/mod.rs:1-9`, `clients.rs:1-8` | expressible |
| Multi-language, RTL | `language_field`, `translation_group` | gap: request language and direction |

### 4.3 Shape of the seed at scale

`engagement@large`: one tenant, ~12 product files, ~5,000 people in ~200 units (bulk, by the
directory importer), ~150k recognitions with Zipf-skewed givers (per-intent commits, each giver its
own principal), ~40 badges and ~60k awards, ledger postings for every valued recognition, ~30
campaigns with segment audiences defined after the people load (membership decided inline, ~50
batches per segment over 5,000 people at 100 a batch, `storage-api/src/segments.rs:273-276`), a site
of ~25 screens. Under the standard plan's 1M records, but
far over the 20,000-step start-time cap: in-process only. `engagement@xlarge` declares
`requires_plan: "business"` and needs `--plan business`. `tenants: 50` with `vary_per_tenant: true`
gives fifty differently themed and sized organisations for isolation and noisy-neighbour work.

### 4.4 Gaps the seed records

1. Cross-product references (`layer.cross-product-reference`), as the enterprise corpus hit.
2. Blocks that need aggregates beyond what `site-as-data.md` binds (`bundle.ui-unsupported`).
3. Unit and program as settings tiers.
4. Run-time-authored rules evaluated by the kernel.
5. Windowed counts, threshold triggers, segment membership in expressions.
6. Bounded fan-out over a computed set.
7. Credential signing and anonymous single-record pages.
8. Request language and direction.
9. Ledger reservations as a lifecycle.

## 5. Implementation plan

### 5.1 Rejected alternatives

- **A `specc seed` subcommand.** specc has no store or kernel dependency. specc does gain a static
  check: the seed format is a spec type (`seed-def`), and `specc lint` validates seed files.
- **A seed executor of `execute` plus extracted pre-checks.** A third path without admission,
  deadlines, session ending, projections, audits and route effects (1.2).
- **Copying the route effects into the install module.** Two copies drift; the expiry gap of 1.2 is
  what a missed copy looks like. They are factored out and shared (2.6).
- **A new multi-intent commit.** The bulk path exists (1.9).
- **Extend the corpus in place.** One tenant, one share table.
- **Generate at apply time against the live store.** Loses reproducibility.
- **Relative times rebased at apply.** Admission and ledger caps depend on absolute UTC periods
  (2.5).
- **Resuming a crashed apply.** 2.6.
- **Seeding after serving.** 2.6.
- **A run-time seed route now.** 2.6, T6.
- **Keep withdrawal reading seed files.** Breaks under stripped plans and generated people; kept
  one release only as a migration aid (2.7).
- **A cross-tenant dev-account index.** Cannot be written atomically with the account (2.7).
- **A dev password path on manage.** 2.7.
- **Starting the worker before seeding so it runs the seeded jobs.** It runs every job kind at wall
  time, automations and mail included, and segment membership would still be decided at wall time,
  outside `seed_hash`. The inline job runner runs only the kinds that define tenant state, at the
  step's time (2.6).
- **Exempting segment batch jobs from `drop`.** Membership would then be decided after start at the
  worker's clock, and the entry events would fire historic automations on the first pass (2.6).
- **Checking the claim token inside every commit.** It puts a control-database read on every tenant
  commit during installs. The generation in the schema or file name fences stale writers with no
  per-commit cost (2.6).
- **A scan stub in every build.** A `clean` answer without reading the bytes is development- and
  test-only; served starts use the deployment's scanner (2.5).

### 5.2 Where `publication_site` lives

`site-as-data.md` section 10 leaves the location to this doc. The product file lives at
`seeds/_products/publication_site.jsonc`, compiled by `specc bundle` at plan time. Not
`tests/corpus` and not `tenants/_products` (`tenants/` is retired by step 3). Which tenants get it
is explicit: the bundle gains a `site_product` field (the template id is dropped by the loader,
1.6, so it cannot be inferred), and `LoadedTenant` carries it. Until the seed tool lands, the image
build compiles the product into `seeds/_products/publication_site.bundle.json` and the install
module installs it through `install_product` right after the whole-tenant bundle for every tenant
that names it, at start and on run-time provisioning (`site-as-data.md` 8.3 steps 4-5). The
run-time route gains that step and audits it in its `platform.tenant_created` entry
(`provision.rs:102`), with the product id and version.

### 5.3 Staying in sync with the spec

- The seed format is a spec type; a change regenerates `model-core` and fails the gate until the
  seeds follow.
- Product files are compiled at plan time, never committed as bundles.
- Committed plan hashes for gate seeds are refreshed with `STRATA_BLESS=1`.
- `strata-seed check seeds/*` runs in `npm run spec`.

### 5.4 Steps

| Step | Depends on (outside this doc) |
|---|---|
| 1 | `site-as-data.md` 8.2 `commit_schema` and `Authority` (built first, or in this step if that one has not landed) |
| 2 | `isolation-aws.md` phase 1: the `manage_passkeys` and `site_passkeys` tables, the `AttestedPasskey` row type and the per-request standing check (3.3, 3.7) |
| 3 | `tenant-code.md` 4.1 binding kinds for `host_kind`; before they land, a `host` step binds one kindless origin with `bind_origin` and the manage host is skipped |
| 7 | `site-as-data.md` 8.3 steps 1-3; `tenant-code.md` 7 step 7 and the owner-review diff of 2.6 |

1. **Install module.** `install.rs` with the bracket and the per-step dispatch; the `Claim` type with
   token, generation, lease and plan; compare-and-set renew, finish and release; the generation in
   the schema or file name on both adapters; the `create_tenant_db` change; `tenant_plan` over
   `provisioning` rows; the renewal thread and the start-up wait (2.6). The `begin_provisioning`
   trait default is removed and the five decorators of 1.5 forward the new methods.
   `Principal::PlatformJob` and the platform job `Authority`; every `ChangeSchema` through
   `commit_schema`. `install_product` and the expiry-chain hook factored out of the routes, with
   `product_segments` taking a `Context`; `next_expiry_job` on the interval grid. The inline job
   runner for segment batches, the segment pump and file scans. The corpus builds an `App` and goes
   through it. Behaviour changes: the corpus gains attach, quota and admission, so `demo-scale`
   xlarge needs `--plan business`; concurrent installs of one id leave exactly one tenant; product
   installs with expiring units start expiry chains; a late expiry chain catches up in one run.
2. **Dev credentials.** Feature gate on dev writers, `origin` columns, the flag, the sweep, the
   migration and the one-release legacy withdrawal, dev manage passkeys as `AttestedPasskey` JSON and
   the dev browser (2.7).
3. **Seed format v1** (tenant, hosts with the `finish` step and start-time reconciliation, products,
   members, records, generators as per-intent commits, params, absolute-time plans, the trailer with
   `counts` and `check_at`, apply, hash, paths, the start-time cap, `STRATA_SEED_PLANS`). Express
   `fieldnotes` (site host override `localhost`) and `tidewater` as seeds with the same `seed_hash`
   as the bundle path; switch to `STRATA_SEEDS` and `seeds.lock`.
4. **Bulk.** `run_bulk_unaudited` returning created ids, ids in the progress document, lenient
   fallback to per-intent commits, grouping by principal, deferred segments with `segment-ensure`,
   the `jobs` policy; `seeds/enterprise` reproduces today's corpus at small scale (same record set;
   `tenant_hash` may differ where job placement differs).
5. Composition, matrix, locales, edge profiles; browser journeys parameterised by seed.
6. Ledger postings, segments with inline membership, settings, files with inline scan,
   `expect.deleted_after_start` at `check_at`.
7. `site` and `theme` and `code` (the `PlatformJob` release step and the owner-review diff).
8. `seeds/engagement` with its gap list; `strata-seed gaps` replaces hand inventories.

### 5.5 Tests the steps add

| Test | Step | Asserts |
|---|---|---|
| Claim conformance (memory, SQLite, Postgres) | 1 | two threads one id: one tenant, loser removes nothing; A mid-install, B `CreateTenant`: A intact |
| Stalled holder | 1 | A blocked past its lease, B rolls back and installs, A resumes: A's commits and `finish_provisioning` fail; B's `seed_hash` equals a run without A |
| Restart with a live foreign lease | 1 | start waits up to the lease, then installs exactly once |
| Decorator forwarding | 1 | compile-time (no default body); plus a test per decorator that a second `begin_provisioning` answers `false` |
| `commit_schema` only | 1 | `site-as-data.md` 8.2's test passes with seeding, provisioning and products routed through it |
| `PlatformJob` confinement | 1 | its constructor has only the install module and the 3.5 job as callers; a trigger or automation naming it is refused |
| Expiry catch-up | 1 | a chain 30 days late runs once and leaves one waiting job; two attempts in different hours converge on one key; no entry posted twice |
| Inline segment membership | 4, 6 | a segment over a bulk-loaded subject: membership and log cursor in `seed_hash` before `finish`; under `drop` no automation job exists after start; under `keep` the expected runs exist; same `seed_hash` on memory and SQLite |
| Start-time file | 6 | a start-time plan with one file step installs within the cap, verdict `clean`, attach succeeds; an EICAR blob fails the plan |
| Bulk ids | 4 | records referenced by key after a bulk load resolve; a replayed batch returns the same ids |
| Lenient bulk | 4 | one refused intent in a batch: the other 999 commit, one counted refusal |
| Fixed-clock after-apply | 6 | `expect.deleted_after_start` checked at `check_at` gives the same result with the system clock moved a year |
| Host reconciliation | 3 | crash after `finish`: next start binds the missing hosts; `seed_hash` after hosts equals an uninterrupted run |
| Run-time provisioning plan | 1 | a request with `plan: business` installs past `standard`'s allowance; without it, refused |
| xlarge plan | 1 | `engagement@xlarge --plan business` installs; without `--plan` refused before the first step |
| Dev credentials | 2 | 2.7 gate test |

### 5.6 Threat model

| # | Attacker | Capability | Control | Evidence or work |
|---|---|---|---|---|
| T1 | Seed author with repo write | writes records as any principal, at chosen times | seeds compiled in CI; image provenance (the image build is the control); `seeds.lock` is a consistency check between the plans in one image, not an integrity control; no run-time route | lock check new; provenance per `isolation-aws.md` |
| T2 | Anyone with the image, a backup, or a promoted dev store | signs in with a published dev password or a published dev key | dev writers only in `development` builds; dev plans excluded from images; marker in the credential's own row; flag before first write; every non-dev start sweeps every tenant (`active` and `provisioning`) and refuses to start on failure; dev passkeys bound to a `localhost` rpId and qualifying only in `development` builds; migration marks today's unmarked dev accounts | today: withdrawal only for logins in loadable tenant directories (`seed.rs:38-39`, `160-207`), and dev writes compiled into release builds (`seed.rs:118`). All of 2.7 is new (step 2) |
| T3 | Seeded hostile content | script or style injection | renderer inertness asserted by `hostile`; theme `tokens` checked by the kernel (no free strings, no `url()`/`var()`/`calc()`) | check proposed in `site-as-data.md` 6.2; browser assertions new |
| T4 | Large seed | fills disk or record count | every write through the quota check, per intent and per batch; the plan only from the operator, carried in the claim; `requires_plan` refused up front | per-intent exists (`ops.rs:135`); per-batch and claim plan new |
| T5 | Two installs of one id, a second process, or a stalled one | one install deletes or writes into another's tenant, or activates it half-built | claim with token, generation and a 30 s lease renewed by its own thread; renew, finish and release compare-and-set on the token; the generation in the schema or file name fences stale handles; `create_tenant_db` honours the claim; rollback only of expired leases; colliding matrix ids refused at compile | today three paths plus unfenced commits (1.5); fix in step 1 |
| T6 | Seed as denial of service | hours of commits; a stack that never becomes healthy | no run-time route; start-time plans capped and refused at image build when over; large plans in-process only | start-time install blocks serving today (`lib.rs:84-92`); cap new |
| T7 | In-process target against a shared store | writes with no token, audit or step-up; `--replace` of another tenant | only `memory` or a new SQLite file; no Postgres URL; no foreign `--replace` | the corpus does this today (`load.rs:239-262`); restriction new |
| T8 | Path tricks in a seed | reads files outside the seed tree into records | declared root and aliases; canonicalised paths; files as blobs by hash; runtime opens no seed path | `tenants.rs:96-113` precedent |
| T9 | Seed writes beyond its tenant | platform settings, steps naming another tenant | platform level refused (`settings.rs:25-27`); the install module refuses a step whose tenant is not the plan's; host patterns from operator configuration | per-step check new |
| T10 | Bypassing the kernel | direct store writes | `crates/seed` has no `Store` in scope; only `seed-cli` builds stores | dependency check new |
| T11 | Seeded release or deferred segment | content published without owner sign-off; a product half-installed | release by `PlatformJob` only while `provisioning`, with audit entry and owner notice; code off on every host until an owner's `set-site-code enabled` with step-up and the enablement preconditions, the first enablement showing the whole manifest for acknowledgement; deferral only while `provisioning` and only by the install module; failed `ensure` fails the plan | design; publish rule stated in `tenant-code.md` 4.7, acknowledgement owed there |
| T12 | Seeded history | historic audiences and records fire automations and mail after start | inline pump moves the segment cursor before `finish`; `drop` cancels automation jobs; `keep` refused in images | design (2.6) |
| T13 | A job or automation acting as the seed's identity | publishes a release or commits schema as the platform | `Principal::PlatformJob` distinct from `System`, constructible only by the install module and the 3.5 job; kernel refuses it in schema; publish refused for `active` tenants | design (2.6); test in 5.5 |

A tenant-applied "starter" seed is not part of this design. If `site-as-data.md` adopts site
templates, a template is an operator-published plan picked by id, restricted to `site` and `theme`,
run as the requesting owner with step-up, with times from the clock; every other section refused.

## Open questions

1. Should the whole-tenant `Bundle` and the `ProductBundle` converge, so a seed's `tenant` section
   is a product with no owner? `product.rs:180-181` already allows a bundle without a product.
2. Are unit and program settings tiers new `SettingLevel`s, or scoped settings keyed by a record?
3. For cross-product references: platform-level person and organisation objects, or declared
   inter-product imports with versions?
4. Do starter templates belong here or in `site-as-data.md`?
5. Should plan hashes for large scales be committed, or only tiny and small?
6. How are pre-generated content records marked so a demo never presents them as model output?
7. Should `seed_hash` replace `tenant_hash` in `corpus_slow.rs`, or sit beside it?
8. Is 20,000 steps / 60 s the right start-time cap, and should it be per image or per plan?
9. Does the worker's wake index (`jobs_due`) list `provisioning` tenants? Needed only for a later
   run-time route.
10. Is bulk grouping at 100 records per principal the right threshold, or should importer-shaped
    loads be declared explicitly in the seed?
11. **For the owner** (decision 1): may the seed pipeline publish a release for a `provisioning`
    tenant without step-up, as this document and `tenant-code.md` 4.7 read it, given that decision 1
    says "always"? The alternative is that seeds never carry releases and an owner publishes the
    first one after sign-in.
12. Is a 30 s lease with 10 s renewal right for Postgres deployments with long failovers, or should
    the lease be configurable per store?

### Items for companion documents (to change there)

Owed after round 3, both **done** in round C3 (`tenant-code.md` 4.7 bullets "Publish by the
platform job principal" and "Owner acknowledgement of a seeded release", and its 8 item 7;
`site-as-data.md` 8.2 "Every schema commit goes through one function", and 3.5 item 8, where
`frozen` is now accepted only from `PlatformJob`):

- `tenant-code.md` 4.7: rename "platform actor" to "platform job principal" (`Principal::PlatformJob`,
  the name `site-as-data.md` 8.2 uses); add that the first `set-site-code enabled` on a release
  published by it shows the whole manifest (declared origins, `index` templates, files) as a diff from
  empty and requires the owner's acknowledgement under the same step-up, recorded in the audit entry
  (2.6, owner decision 7).
- `site-as-data.md` 8.2: name the principal `Principal::PlatformJob` and state that it is distinct
  from `Principal::System` and constructible only by the install module and the 3.5 job (2.6).

Done in round 3: `isolation-aws.md` section 9's item for 2.7 (dev rows as `AttestedPasskey` serde
JSON with empty attestation data and null AAGUID and root key id) is in 2.7 item 3, with
identifier-first manage sign-in for dev journeys.

`tenant-code.md` 4.7 states the publish itself (round C), limited to `provisioning` tenants with code
enabled only by an owner (round C2), as in 2.6.

Resolved in the consistency pass (round C): `site-as-data.md` 6.1 now says no reader trusts `seeds`;
`isolation-aws.md` 3.3 carries the development exception for dev manage passkeys, which 2.7 item 3
follows (qualifying only in `development` builds).

## Review log

| Round | Finding | Severity | Resolution |
|---|---|---|---|
| 1 | F1 product name and internal sources | blocker | Fixed: section 4 is a generic employee engagement product described by capabilities; name, sources and counts removed; product vocabulary replaced (blocks, event-driven award rules) |
| 1 | F2 dev passwords survive promotion | blocker | Redesigned: 2.7 (feature-gated dev writes, separate dev plan, `Account.origin` marker, plan-independent sweep that fails closed, gate test); T2 corrected to state today's limits |
| 1 | F3 quota refuses xlarge; seeds must not set allowance | major | Fixed: 1.3, `requires_plan` checked up front, plan set only by operator (`--plan` in-process, `STRATA_SEED_PLANS` at start); step 1 lists the behaviour change |
| 1 | F4 test executor is a third path | major | Fixed: every target builds a backend `App` and calls `run_intent_unaudited` (2.6); cross-target hash test |
| 1 | F5 bulk jobs exist | major | Fixed: 1.9; `generate` lowers to `BulkJob`s via `run_bulk_unaudited` with per-batch checks; stale claim and old OQ6 removed |
| 1 | F6 provisioning race | major | Fixed: 1.5 states it; atomic claim with token, lease, compare-and-remove in step 1 (2.6, T5) |
| 1 | F7 in-process target on shared stores | major | Fixed: only memory or a new SQLite file; no Postgres URL; no `--replace` on foreign stores (T7) |
| 1 | F8 hash covers kernel state only | major | Fixed: `seed_hash` defined; scan wait for files; Postgres marked as new work (2.5) |
| 1 | F9 Lean over-claim | major | Fixed: reworded per `lean_diff.rs` list; non-kernel writes not covered (2.5) |
| 1 | F10 site/theme location vs site-as-data.md | major | Fixed: `site` = site product plus owner `ui-element` defines, staged; `theme` = the `theme` element; hostile targets the theme validator; `publication_site` location decided (5.2) |
| 1 | F11 path confinement | major | Fixed: declared root and aliases (2.8); runtime takes plans by hash only; tenant template restrictions listed |
| 1 | F12 unbounded run-time route | major | Fixed: no run-time route in v1; bounds listed for any later one (2.6, T6) |
| 1 | F13 settings levels | minor | Fixed in 2.1 table |
| 1 | F14 team parents | minor | Fixed: `parent` removed; hierarchy is a `unit` record tree |
| 1 | F15 not-verified items | minor | Folded into 1.4 and 4.2 (SCIM, service clients, ledger reservation gap, scoped roles, computed fields, `types.rs:5999`) |
| 1 | F16 epoch vs clock-driven work | minor | Fixed: epoch rebase default, no future times, one sweep in the gate (2.5) |
| 1 | F17 crate dependencies | minor | Fixed: `crates/seed` without storage-api or backend; `seed-cli` builds stores (2.9, T10) |
| 2 | F1 plan only settable on `active` tenants | major | Verified (`storage-sqlite:3136-3160`, Postgres `:2402-2425`). Redesigned: the claim carries the plan; `tenant_plan` reads `provisioning` rows; allowance-document alternative rejected; xlarge test (1.3, 2.6) |
| 2 | F2 rebase breaks determinism | major | Verified (`admission.rs:10,58,78`; `ledger.rs:199-226`). Redesigned: absolute times in the plan, epoch fixed at compile (`recent` snaps to Monday), `ctx.now = at`, no clock read in apply; byte-identical `seed_hash` for one plan on every target; weaker guarantee across `recent` compiles stated (2.5) |
| 2 | F3 route effects outside `run_intent_unaudited` | major | Verified. Expiry chain moved to a post-commit hook (fixes products too); `install_product` factored out of the route with deferred segments via `ensure`; "one path" reworded; retention confirmed and handled by `expect.deleted_after_start` (1.2, 2.5, 2.6) |
| 2 | F4 `create_tenant_db` clears the claim | major | Verified (`storage-sqlite:2236-2244`, Postgres `:1587-1602`, `:1636-1642`). Fixed: adapters honour the claim token or an expired lease, else `TenantExists`; two-process Postgres test (1.5, 2.6) |
| 2 | F5 resume vs lease rollback | major | Verified. Chose rollback and re-apply; resume claim dropped, bounded by the start-time cap (2.6) |
| 2 | F6 bulk: one principal and time; segment subjects refused | major | Verified (`bulk.rs:268-278`, `:333-344`, `:490-493`). Fixed: grouping by principal, per-intent for varying principals, segments deferred past bulk loads (2.6, 4.3) |
| 2 | F7 port bound but not served | major | Verified (`lib.rs:84-92`). Fixed: statements corrected (1.12, T6); start-time cap refused at image build; large plans in-process; seeding after serving rejected for v1 |
| 2 | F8 dev passwords vs passkey-only manage; no host bindings | major | Verified against `isolation-aws.md` C2/C3 and `tenant-code.md` 4.1. Added `hosts` section and `host` steps; dev manage passkeys with published keys, `localhost` rpId, dev-only; dev password branch rejected (2.6, 2.7) |
| 2 | F9 stale `site-as-data.md` references; theme check location | major | Verified. References fixed (sections 6, 8.3, 10); `theme` carries `tokens`, kernel-checked; hostile targets `tokens`; seeds refused at compile only as an author-tool test; overlays as `layout` elements; companion item for `seeds` (2.1, 2.4) |
| 2 | F10 dev index atomicity; old dev stores | major | Verified (`put_account` upsert, per-tenant placement). Index dropped; `origin` in the credential row, upsert keeps `dev`; flag written first; sweep includes `provisioning`; migration by published-password match plus one-release legacy withdrawal (2.7) |
| 2 | F11 template unknown to the backend | minor | Verified (`tenants.rs:35-38,120`). Fixed: explicit `site_product` field; run-time route audits the install (5.2) |
| 2 | F12 held jobs and exception records | minor | Fixed: `jobs: drop|keep` with `job_cancel`; compiler spaces times within admission; exception records in `seed_hash` and `expect.held` (2.6) |
| 2 | F13 `install_into` is another path | minor | Fixed: restricted to intent-only plans and stated as outside the claim (1.1, 3.1) |
| 2 | F14 `code` vs publish rules; path-addressed files; `seeds.lock` | minor | Fixed: platform-actor publish with audit and notice, companion item; files as blobs by hash; `seeds.lock` described as a consistency check, provenance as the control (2.2, 2.6, T1) |
| 2 | F15 4.1 fingerprints one product | minor | Fixed: 4.1 and 4.2 reduced to generic capabilities |
| 2 | F16 citation errors | minor | Fixed every row: `scoped.rs:29`, `ops.rs` lines, `quota.rs:662-669`, `auth.rs:332`, `upload.rs:411` only, `limits.rs:7,11`, `lean_diff.rs:32-56` with the fixture-world caveat, `tenants.rs:78-88,96-113,174-179`, `seed.rs:38-39`, `--lenient`, `service.rs:1012` |
| C | Dev manage passkeys vs passkey qualification (`isolation-aws.md` 3.3, owed item) | major | Fixed: 2.7 item 3, an `origin: dev` passkey qualifies only in `development` builds and never by attestation; T2 control updated |
| C | Generated screens vs `site-as-data.md` surface default and `/apps/` rule | minor | Fixed: 2.1 `site` row states explicit `surface`, `manage` as the default, `/apps/<product id>/` for manage screens, `ui-replace` last in staged installs |
| C | Companion items resolved by `site-as-data.md` 6.1 and `isolation-aws.md` 3.3 | minor | Fixed: the list keeps only the `tenant-code.md` 4.7 platform-actor publish, still unstated there |
| C2 | Platform-actor publish versus owner decision 1 (publishing always needs step-up) | consistency | Resolved in 2.6: only this pipeline, only while `provisioning` (`release` steps before `finish_provisioning`, refused for `active` tenants); not an owner publish, so decision 1 does not apply; records the release and pointer only; hosts bound afterwards with `code: none`, code enabled only by an owner's `set-site-code enabled` with step-up and every `tenant-code.md` 4.7 precondition. 2.1 `code` row, T11 and the companion list updated |
| C2 | Owner decision 10 (option (a)) | consistency | 2.7 item 3 names option (a) instead of "either owner option"; dev rows qualify only in `development` builds, which is what lets dev journeys open manage at all |
| 3 | F1 segment membership decided by worker jobs after start, at wall time | major | Verified (`storage-api/src/segments.rs:261-283`, `backend/src/segments.rs:4-7`, `segment_work.rs:5-10`, `product_segments.rs:153`, `lib.rs:111-128`). Inline job runner: after each `define`, `run_batch` at the step's `at` until done, then `segment_pump::pump` at `at` until empty, so the cursor is at the end before `finish`; membership and cursor in `seed_hash`; `product_segments` takes a `Context`; automation jobs the pump starts follow `jobs` (`drop` cancels, `keep` refused in images); test in 5.5 (2.6, 1.2) |
| 3 | F2 file scan is a worker job; renditions cancelled | major | Verified (`upload.rs:352`, `scan.rs:98-140,157-231,233-245`, `steps.rs:278`). Scan run inline with the `App`'s scanner at `at`; a `clean`-without-reading stub only in test and development builds; rendition jobs cancelled while they can only fail, inline once they produce output; start-time file test (2.5, 2.6) |
| 3 | F3 no fencing; stalled holder; crash restart; lease unstated | major | Verified (`storage-postgres:1587-1602,1643-1647,5513-5515`; `storage-sqlite:2228-2230,6267-6269`). `Claim` with generation; renew, finish, release compare-and-set on the token; generation in schema and file name fences stale handles; 30 s lease, 10 s renewal thread with abort flag; start-up waits out a foreign lease then rolls back; stalled-holder and restart tests (1.5, 2.6, T5) |
| 3 | F4 `commit_schema` and `Authority` of `site-as-data.md` 8.2 | major | Verified (`site-as-data.md` 8.2). Every `ChangeSchema` of an install, including inside `install_product` and staged stages, goes through `commit_schema` with the platform job `Authority`; one name, `Principal::PlatformJob`; step 1 depends on 8.2; companion item for `site-as-data.md` (2.6, 5.4) |
| 3 | F5 expiry chain queues one job per elapsed hour | major | Verified (`ledger.rs:702-746`). `next_expiry_job` moves to the interval grid after `max(previous due, run now)`, as segment refresh does (`segment_jobs.rs:128-132`); first job on the grid after `ctx.now`; idempotence argued from grid keys and `expiry:<bucket start>` entry keys; code change in step 1; test (2.6) |
| 3 | F6 after-apply expectations drift with the calendar | major | Verified (`lib.rs:139-145`, `retention.rs:83-95`, `ledger.rs:742`, `app.rs:548-550`). Trailer `check_at` (default last `at` plus one day); the gate checks on a fresh `App` with `set_clock(check_at)`; test with the system clock moved a year (2.2, 2.5) |
| 3 | F7 `seed_hash` before host steps; hostless tenant after a crash | minor | Fixed: explicit `finish` step; `seed_hash` after host steps; host steps idempotent and reconciled at every start; a failed binding no longer removes the tenant (2.2, 2.5, 2.6) |
| 3 | F8 bulk returns no ids | minor | Verified (`storage-api/src/bulk.rs:196-210`, `operations.rs:1210`). `run` returns `BulkItem { index, id }` per item; ids per batch kept in the progress document so a replayed batch returns them (2.6) |
| 3 | F9 lenient bulk undefined | minor | Fixed: a refused batch is re-committed per intent with the job's `ctx`, refusals counted, their keys unbound (2.6) |
| 3 | F10 segments under-claimed in Lean | minor | Verified (`lean/Strata/Segments.lean` header, `Strata.lean:2-3`). Reworded: L0 statements, no L1, batches outside the model (2.5) |
| 3 | F11 decisions 1 and 7 settled by argument | minor | Decision 1 reading put to the owner (open question 11); decision 7: the first enablement of a `PlatformJob` release shows the whole manifest for acknowledgement; owed by `tenant-code.md` 4.7 (2.6) |
| 3 | F12 platform actor identity unspecified | minor | `Principal::PlatformJob`, distinct from `System`, sealed constructor for the install module and the 3.5 job, kernel refuses it in schema; T13 and a test (2.6) |
| 3 | F13 fieldnotes dev host moves | minor | Verified (`compose.yaml:51`). The `fieldnotes` seed overrides the site pattern to `localhost` and `127.0.0.1` (development only); `tidewater` keeps its host (1.6, 2.6) |
| 3 | F14 claim signature must reach every decorator | minor | Verified (five decorators, trait default at `storage-api/src/lib.rs:1645`). Defaults removed; decorators listed; compile-time and per-decorator tests (1.5, 2.6, 5.5) |
| 3 | Readiness: data shapes, order, tests, inline-job rule | | `Claim`, trailer `counts` and `check_at`, `segment-ensure`, `release` and `finish` lines, `STRATA_SEED_PLANS` format (2.2, 2.6); `seed-def` sketch and expression grammar (2.10); dependency table on `site-as-data.md` 8.2, `isolation-aws.md` phase 1, `tenant-code.md` 4.1 (5.4); test table (5.5); one inline-job rule (2.6) |
| 3 | `isolation-aws.md` 9 item for 2.7 | consistency | Applied: dev rows are `AttestedPasskey` serde JSON with empty attestation, null AAGUID and root key id; identifier-first manage sign-in for dev journeys (2.7 item 3) |
| 3 | 4.1 reads as one product category as a set | minor | Dropped the rewards catalogue with orders and promotions, incentive claims with evidence, bulk issue from a file, and "budgeted"; matching 4.2 rows, 4.3 counts and gap 6 adjusted |
| C3 | Items for companion documents after round 3 | consistency | Both done: `tenant-code.md` 4.7 (principal name, first-enablement acknowledgement of the whole manifest) and `site-as-data.md` 8.2 (principal named, distinct from `System`); `site-as-data.md` 3.5 now also accepts `frozen` only from `PlatformJob`. Open question 11 stays with the owner, now mirrored as `tenant-code.md` open question 8 |
