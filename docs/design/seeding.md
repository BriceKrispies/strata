# Seeding: many sites, from a small blog to a full product

Status: design (ST-29), revised after review round 1. Owner of: the seed format, the seed tool,
the install module it shares with the backend, and the worked engagement-product target. It relies
on `site-as-data.md` for what a site definition and a theme are, on `tenant-code.md` for
tenant-supplied code, and on `guarantees.md` for what the proofs say about seeded state.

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
  `execute` (`bundle.rs:810-813`); the same function builds simulation worlds (`install_into`,
  `bundle.rs:992-1000`). "Later steps follow one millisecond apart" from `created_at`
  (`bundle.rs:27`), so the bundle carries its own clock.
- At start the backend runs `seed::seed` (`crates/backend/src/lib.rs:89`): it rolls back any
  install a crashed process left `provisioning`, then installs each bundle under the tenants
  directory whose tenant does not exist yet (`crates/backend/src/seed.rs:25-54`). One bundle that
  fails is logged and skipped. `install_bundle` tells the store `begin_provisioning` just before
  the creating commit, runs every intent through `run_intent_unaudited`, and calls `reset_tenant`
  on any failure (`seed.rs:56-98`). The module doc states the determinism claim: the same bundles
  into an empty store give the same state byte for byte (`seed.rs:3-5`); section 2.5 narrows what
  that can mean.
- `reset_tenant` removes one tenant and reinstalls its bundle (`seed.rs:209-220`); the dev route
  `/internal/dev/reset` exposes it to the tenant owner with step-up and an audit entry
  (`crates/backend/src/dev.rs:24`, `60-75`).

### 1.2 The backend command path

`run_intent_unaudited` (`crates/backend/src/ops.rs:115-122`, body `run_intent_unaudited_by`
`:124-218`) is the production path for one intent, and does much more than the store's `execute`:

1. file-attach check: a file a record attaches must be one the caller may attach (`:132`);
2. quota check on stored records and stored bytes (`:134`, `quota::check_write`,
   `crates/backend/src/quota.rs:658-680`);
3. notes the live sessions a role change ends (`:137-147`);
4. a work deadline, and `execute_admitting` with `JobAdmitter`, which holds the jobs a commit
   creates to the tenant's per-minute and per-day job allowance without refusing the change
   (`:151-164`; admitter `quota.rs:706-765`, which reads usage counters keyed by the minute and
   day of the commit's `now`);
5. on success: statistics, the `kernel.accepted` log, the hub notice, `projections::committed`,
   and the announcement of ended sessions (`:167-191`); on refusal: the refused-view-write audit and
   the separation-refusal audit (`:192-218`).

`strata_storage_api::execute` itself is "the whole of production command handling", with no domain
logic (`crates/storage-api/src/lib.rs:2174-2179`); everything in the list above is backend.

### 1.3 Quota

A tenant with no plan row holds `standard` (`DEFAULT_PLAN`, `quota.rs:79`; `plan_of` `:515-520`):
1,000,000 stored records, 10 GB, 100 jobs a minute, 10,000 jobs a day; `business` allows 10M
records and 100 GB; `enterprise` has no limit until one is recorded (`plan_allowance`,
`quota.rs:498-512`). `check_write` refuses a `CreateRecord` once the tenant holds its record
allowance (`:666-673`). The plan is changed by `change_plan`, which refuses a plan the tenant
already exceeds and audits `plan.changed` (`quota.rs:914-955`). It is a control-plane write, not a
kernel intent.

### 1.4 Development logins

- `accounts.dev.json` beside a bundle lists logins with published passwords. In development mode
  each start installs the ones not yet stored (`install_dev_accounts`, `seed.rs:126-155`) through
  `put_dev_account`, which is a plain `Store::put_account` with an Argon2id hash
  (`crates/backend/src/auth.rs:666-684`). The `Account` row has no field saying it was made this
  way (`crates/storage-api/src/lib.rs:461-471`).
- Outside development mode each start runs `withdraw_dev_accounts` (`seed.rs:160-207`): for each
  login *listed in the loaded tenant directory* whose stored hash still matches the *published
  password*, remove the login, the principal if it has no other login, and revoke its live
  sessions. It visits only tenants under `tenants_dir` (`seed.rs:38`) and only logins the files
  list. So withdrawal depends entirely on reading the same seed files the dev start read.
- Development mode is `STRATA_DEV=1`, refused by a backend built without the `development` cargo
  feature (`crates/backend/Cargo.toml:11-14`, `crates/backend/src/main.rs:91-93`). The dev routes
  are behind that feature (`crates/backend/src/lib.rs:13`), but `install_dev_accounts` and
  `put_dev_account` are compiled into every build and gated only by `app.cfg.dev` (`seed.rs:118`).
- The corpus loader never calls `put_dev_account`; `--base` only reads the bundle
  (`crates/corpus/src/main.rs:188-196`). `demo-scale` then starts the stack in development mode,
  and `install_one` installs dev logins even for a tenant that already exists (`seed.rs:100-123`),
  so in practice they appear there too.

### 1.5 Provisioning is check-then-act

Both callers check that the tenant is absent, then install (`provision.rs:52-58`,
`seed.rs:104-111`). `begin_provisioning` claims nothing: the SQLite and Postgres adapters insert the
id into an in-process set (`crates/storage-sqlite/src/lib.rs:6259-6265`,
`crates/storage-postgres/src/lib.rs:5505-5511`), and the trait default does nothing
(`storage-api/src/lib.rs:1645-1647`). With two concurrent installs of one id, the second
`CreateTenant` is refused `TenantExists` (`crates/kernel/src/transition.rs:114-119`), the second
call has already set `begun`, and its failure branch calls `reset_tenant`, removing the first
caller's tenant (`seed.rs:63-94`; the comment at `:70-72` assumes "both callers check").
`rollback_provisioning` at start removes every `provisioning` row in the store
(`storage-sqlite/src/lib.rs:6271-6284`, `storage-postgres/src/lib.rs:5517-5525`), so two processes
on one Postgres store would roll back each other's in-flight installs.

### 1.6 `tenants/` layout and templates

- `crates/protocol/src/tenants.rs` loads a directory per tenant: `tenant.json`, an optional
  `"template"` that merges the structural sections (roles, objects, workflows, policies, queries,
  views) of another file, and `{ "$file": ... }` record fields replaced by a file's text
  (`tenants.rs:6-12`, `116-155`). A merge is per section, and only for sections the tenant lacks
  (`tenants.rs:120-126`). Paths are confined to the tenant directory, and for a template to a
  `_`-prefixed sibling (`tenants.rs:76-92`); `_` directories are not tenants (`tenants.rs:185-196`).
- Three directories exist: `fieldnotes` (a publication, ~9 KB of bundle plus seven Markdown posts),
  `tidewater` (a second publication on the same template, ~2 KB), and `_templates/publication.json`
  (roles, objects, constraints; 16 KB).
- The theme today is chosen, not authored: the publication's `accent` and `paper` fields are
  checked against fixed token lists by constraints (`tenants/_templates/publication.json:71-72`),
  and the theme schema states that a tenant only selects names (`crates/substrate/src/theme.rs:1-5`,
  `ACCENTS` at `:14`). `site-as-data.md` section 5 replaces this with a validated `theme` element.
- The containers image copies `tenants/` and points `STRATA_TENANTS` at it
  (`deploy/Containerfile:59`, `:63`).

### 1.7 Run-time provisioning

`POST /internal/platform/tenants` takes a bundle (without `template` or `$file`), the owner's
address and the site origin (`crates/backend/src/provision.rs:22-35`). It installs through the same
`install_bundle` (`provision.rs:58`), gives the owner a login with an unknown password and an
invitation link, and binds the origin (`provision.rs:60-83`). The dev route
`/internal/dev/provision-tenant` drives it for browser journeys with `throwaway`-prefixed ids
(`dev.rs:32`, `100-110`).

### 1.8 Products and `specc bundle`

- A product is its own JSONC file layered on `specifications/spec.jsonc`. `specc bundle --spec
  <file> --product <file> --out <dir>` checks it (layer rules, then bundle rules) and writes one
  deterministic `<product id>.bundle.json`, sections and keys sorted
  (`crates/spec-compiler/src/bundle.rs:1-40`; usage at `crates/spec-compiler/src/main.rs:133`).
  Screens, forms, actions, live bindings and error messages become `ui` elements bound to the
  product's views and operations; anything unbindable is refused (`bundle.rs:35-39`).
- A `ProductBundle` carries mail and notice templates, holds, separations, capabilities, settings,
  ledger units, pools and limits, segments, event kinds and `ui`
  (`crates/substrate/src/product.rs:177-221`). It installs into an existing tenant as one
  `ChangeSchema` intent with the ownership record in the same commit; segments go through the
  segment store (`product.rs:1-37`). Routes: `/internal/products/install|upgrade|remove`
  (`crates/backend/src/products.rs:344-411`). A schema change is capped at 200 changes
  (`crates/kernel/src/limits.rs:21`); an over-cap product installs in planner stages
  (`crates/corpus/tests/staged_install.rs:1-5`).
- The hot-reload family `service-desk-v1..v6` plus `knowledge-base-v1` installs and upgrades one
  tenant and compares the interface definition with golden files under `STRATA_BLESS=1`
  (`crates/substrate/tests/hot_reload_fixtures.rs:1-9`). It is the precedent for a *sequence* of
  definitions applied to one tenant.

### 1.9 Bulk jobs

The store already has a multi-intent commit. `strata_kernel::bulk` decides a batch of at most
`MAX_BATCH_CHANGES` = 1,000 record intents of one kind (load, update, delete) on one object type,
each against the state the ones before it leave (`crates/kernel/src/bulk.rs:1-22`).
`strata_storage_api::bulk::BulkJob::run` (`crates/storage-api/src/bulk.rs:318`) applies a batch in
one transaction through `Store::commit_batch` under the idempotency key `bulk:<job>:<n>`, writes a
progress document, resumes after a crash at the first unrecorded batch, and withdraws then rebuilds
maintained structures (record indexes, summaries; projections register their own,
`crates/projections/src/bulk.rs:1-15`) (`storage-api/src/bulk.rs:1-23`, `BulkJob` `:268-278`).
`commit_batch`'s trait default is not atomic; the adapters override it
(`storage-api/src/lib.rs:1834-1842`). The backend does not call it anywhere today (no `bulk` use in
`crates/backend/src` outside mail classes), so the attach, quota and admission checks of 1.2 have no
bulk counterpart yet.

### 1.10 The enterprise corpus

- `tests/corpus/enterprise/` holds 14 product files declaring 1,071 entities, each passing `specc
  bundle` (`tests/corpus/enterprise/README.md`). `crates/corpus` installs them into one tenant and
  fills it (`crates/corpus/src/lib.rs:1-17`): the tenant by the whole-tenant `install`, each product
  by `plan_install` and `run_planned_staged` (`crates/corpus/src/load.rs:1-13`), all through the
  store's `execute` directly (`load.rs:232-236`), with no HTTP layer, session, step-up or audit
  (`load.rs:12-13`), and so none of 1.2. Its provisioning bracket copies the backend's
  (`load.rs:241-330` against `seed.rs:61-98`), and `--replace` calls `reset_tenant`
  (`load.rs:250-254`).
- `populate.rs` generates records for every object type from the seed: required references always
  resolve, Zipf skew on targets, one shared population of people, skewed text sizes up to the field
  and record limits, field meaning guessed from names (`populate.rs:1-30`, `345-360`). Each record is
  one commit; its module doc says "the kernel has no multi-intent commit" (`populate.rs:14-16`),
  which 1.9 shows is stale. Timestamps are fixed constants (`populate.rs:47-53`).
- Determinism: SplitMix64 with per-label streams (`crates/corpus/src/rng.rs:1-4`, `derive` `:27`).
  `tenant_hash` hashes `load_complete(tenant).tenant`, the kernel `TenantState` only
  (`load.rs:674-679`); pool and account limits "live in the ledger's own storage" (`load.rs:654`).
  `corpus_slow.rs` checks a byte-identical tenant on memory and SQLite, not Postgres
  (`crates/corpus/tests/corpus_slow.rs:1-3`).
- Scales: tiny 300, small 3k, medium 30k, large 130k, xlarge 1M records, with per-type shares and a
  floor per type, so xlarge is "a little above" 1M (`crates/corpus/src/scale.rs:17-40`).
- What the corpus does not do: ledger postings, segment membership, files, settings writes, theme
  variation, locales beyond one string, hostile or RTL values, members other than the owner.

### 1.11 `scripts/demo-scale.mjs`

It builds the corpus loader, loads the xlarge corpus into SQLite on top of `tenants/fieldnotes`,
recounts, records what it loaded in a marker file, and starts the stack in development mode on that
database (`scripts/demo-scale.mjs:1-18`, `65-83`), reloading only when scale, seed or counts change
(`:61-65`). Under 1.3, the same load through the backend command path would hit the standard plan's
1M-record allowance before it finishes.

### 1.12 A hand-made gap inventory: `docs/plinth`

`docs/plinth/` ports a large product module by module, with a generated `fundamentals.md` table of
72 platform capabilities and the items that need each (`docs/plinth/PORTING.md`). Some rows have
since landed (`AssignScopedRole` at `crates/model-core/src/types.rs:5999`, and
`PostLedgerTransaction`, `ExpireLedger`, `RefreshComputed`, `FileHold`, `DecideHold` in the same
enum); the table was not re-verified row by row. Section 3.2 makes this a property of seeds.

## 2. The seed format and tool (proposed)

### 2.1 What a seed is

A **seed** is a JSONC document (or a directory whose root is `seed.jsonc`) that describes one
*kind* of tenant, plus parameters. **Compiling** a seed with parameter values gives an **install
plan**: an ordered list of steps. **Applying** a plan runs each step through the backend's command
path (2.6). The plan is the reproducibility unit: same seed, same parameters, same spec, same plan
bytes.

```jsonc
{
  "seed": {
    "id": "blog-small", "version": "1.0.0", "platform": { "min": "0.2" },
    "extends": ["_base/publication"],           // seed-root relative (2.8)
    "requires_plan": "standard",               // checked before apply, never set by the seed (2.7)
    "params": { "scale": "tiny", "rng": 1, "locales": ["en"], "edge": [],
                "tenants": 1, "tenant_id": "blog-{n}", "epoch": "rebase" }
  },
  "tenant": { "name": "{{words 2 title}}", "owner": "user:admin",
              "template": "_templates/publication.json" },
  "products": [ { "file": "@fixtures/products/badges.jsonc" } ],   // @ = declared root alias
  "site": {                                    // site-as-data.md section 2
    "product": "_products/publication_site.jsonc",
    "overlay": { "$file": "site.jsonc" }        // ui-element defines, applied as the owner
  },
  "theme": { "base": "fieldnotes", "seeds": { "accent": "#3f6b4a", "neutral": "warm" } },
  "settings": [ { "id": "comments_open", "level": "tenant", "value": { "Bool": true } } ],
  "people": { "count": { "tiny": 6, "small": 40, "large": 4000 },
              "roles": [ ["author", 0.2], ["editor", 0.05] ],
              "teams": { "count": "people / 25" } },
  "members": [ { "principal": "user:ines", "roles": ["editor"] } ],
  "records": [ { "key": "hello", "object": "post", "as": "user:ines", "fields": { "title": "Hello" } } ],
  "generate": [
    { "object": "post", "count": "scale.posts", "as": "people.role(author)",
      "fields": { "body": { "gen": "markdown", "paragraphs": [2, 12] },
                  "category": { "ref": "category", "skew": 1.1 } },
      "then": [ { "set": { "status": "'published'" }, "share": 0.8 } ] }
  ],
  "ledger": [ { "unit": "badges__points", "postings": { "per_person": [0, 40], "skew": 1.3 } } ],
  "files": [ { "path": "assets/cover-1.jpg", "as": "user:ines", "attach": "@hello.cover" } ],
  "code": [ { "$file": "code/package.json" } ],
  "expect": { "refused": [], "gaps": [] }
}
```

Development logins are not a section of the seed. They live in a sibling file `accounts.dev.jsonc`
that compiles into a separate plan file (2.7).

| Section | Lowers to | Exists today? |
|---|---|---|
| `tenant` | the whole-tenant `Bundle` (`CreateTenant`, `ChangeSchema`, members, records) | yes, `bundle.rs` |
| `products` | `specc bundle` then `plan_install` / staged run, one `ChangeSchema` per stage | yes, corpus `load.rs` |
| `site` | install of a site product (`publication_site` by default), then `ChangeSchema` by the owner carrying `ui-element` defines (screens, `shell`, `nav`), staged past 200 changes | elements: proposed in `site-as-data.md` 2; staging yes |
| `theme` | a define of the one `theme` `ui-element` (`site-as-data.md` 5.1), checked by the substrate theme validator | proposed there; today `accent`/`paper` record fields |
| `settings` | `WriteSetting` at tenant or team level; person level only with `as` that person, because `WriteSetting` has no person field (`types.rs:6112-6123`); platform level not seedable, refused by the kernel (`crates/kernel/src/settings.rs:25-27`) | yes |
| `people`, `members`, teams | `AssignRole`, `AssignScopedRole`, `DefineTeam` (team and label only, `types.rs:6017-6022`), `AddTeamMember`; any hierarchy is a record tree (4.2) | yes |
| `records` | `CreateRecord`, then `UpdateRecord` for back references and `then` | yes |
| `generate` | bulk jobs: one `BatchSpec` job per (object, phase), load then update (2.6) | kernel and store yes; backend wiring no |
| `ledger` | `PostLedger` / `PostLedgerTransaction`, `ExpireLedger` | intents yes; generator no |
| segments | the segment store, as the product route does, with `quota::check_new_segment` | yes |
| `files` | the file store upload path, then an attach in a record write (2.5 on scan) | upload path yes (`crates/backend/src/files/mod.rs:1-20`) |
| `code` | the install path of `tenant-code.md` | no; owned there |

Record `at` times are optional; the compiler assigns them from `epoch` plus a fixed step per plan
position, as `bundle.rs:27` and `populate.rs:47-53` do. Section 2.5 fixes the epoch policy.

### 2.2 Install plan

```jsonc
// plan.jsonl: one line per step, then a trailer
{"n":1,"tenant":"blog-1","as":"user:admin","at":1767312000000,"kind":"intent","intent":{"CreateTenant":{...}}}
{"n":2,"tenant":"blog-1","as":"user:admin","at":1767312000050,"kind":"intent","intent":{"ChangeSchema":{...}}}
{"n":3,"tenant":"blog-1","as":"user:admin","at":1767312000100,"kind":"bulk","object":"post","bulk":"load","bound":1000,"intents":[...]}
{"n":4,"tenant":"blog-1","as":"user:ines","at":1767312000150,"kind":"file","path":"assets/cover-1.jpg","sha256":"..."}
{"trailer":{"seed":"blog-small@1.0.0","params":{...},"spec_hash":"...","requires_plan":"standard","steps":4,"plan_hash":"..."}}
```

Step kinds: `intent`, `bulk`, `file`, `segment`. There is no `dev-account` kind in `plan.jsonl`.
Intents are in the kernel's own serialised form, checked against the generated types at load.
Records refer to earlier records by plan-local keys (`@hello`), resolved from step outputs at apply
time, as `RecordSpec.key` does within a bundle (`bundle.rs:375-376`); a bulk batch that needs a key
created in the same batch is split. A plan never contains a record id it invented.

Why a plan and not "run the generator against the store": the plan can be diffed, hashed, cached
(`demo-scale.mjs:61-65` caches by parameters), shipped into an image, and replayed. The generator
never sees the store, so it cannot depend on what is there.

### 2.3 Composition: base plus overlays

`extends` lists seeds applied in order before this one. Merging is per entry, keyed by id, not per
section as `template` is today (`tenants.rs:120-126`):

- `roles`, `objects`, `settings`, `products`, `generate` entries merge by id (`object` for
  generators, file id for products). A later seed's entry replaces the fields it names;
  `{"$remove": true}` deletes an entry; a list field is replaced unless written `{"$append": [...]}`.
- `site.overlay` elements merge by element id; `theme.seeds` and `theme.overrides` by token name.
- `records` and `members` concatenate in order; two seeds giving the same record `key` is an error.
- `params` merge by name; the command line wins.
- Two overlays that set the same field of the same entry, neither extending the other, is an error
  naming both, so a matrix of overlays is not order-dependent.

Typical stack: `_base/publication` → `blog-small` → overlay `_edge/rtl` → overlay `_scale/large`.
The corpus becomes `_base/empty` → `enterprise` (14 products, generators from its share table).

### 2.4 Parameters and variation

- **RNG**: the corpus generator, `Rng::derive(seed, label)` with labels `<tenant n>/<object>/<field>`
  so adding a field or type does not move another (`rng.rs:27`). No clock, environment, address or
  hash-map order is read.
- **Scale**: the corpus ladder (`scale.rs:20-40`), with per-seed counts or expressions over `scale`.
- **Tenants**: `tenants: N` with `tenant_id: "blog-{n}"` yields N plans differing in tenant id and
  RNG stream (`rng ^ n`), or with `vary_per_tenant: false` N identical sites.
- **Matrix**: `--vary locale=en,ar,ja --vary edge=none,hostile` gives one plan per combination with
  a tenant id suffix; two combinations yielding one id is a compile error.
- **Locales**: per-locale word lists; a `dir: rtl` locale sets the record language field where the
  object declares one (`language_field`, `translation_group`, `bundle.rs:124-127`).
- **Edge profiles**, overlays under `seeds/_edge/`:

| Profile | What it produces | What it tests |
|---|---|---|
| `long` | strings at `MAX_STRING_BYTES`, records at `MAX_RECORD_BYTES` (`populate.rs:39`), unbroken tokens, 500-item lists | truncation, overflow, limit refusals |
| `rtl` | Arabic and Hebrew, mixed-direction titles, numbers inside RTL | direction handling (a gap, 4.4) |
| `unicode` | combining marks, ZWJ emoji, astral plane, NFC/NFD pairs that must collide on unique fields | normalisation (`bundle.rs:178`) |
| `empty` | every type at zero, owner only, no settings, no `theme` element | empty states; theme fallback |
| `hostile` | `<script>`, `javascript:` links, raw HTML in Markdown, U+202E, `../` in slugs, 10k-deep JSON; theme values `"red; background:url(x)"`, `var(--x)`, `calc(1px)`, `#fff` on `#fff` | the renderer keeps text inert; the theme validator refuses naming the token or the contrast pair (`site-as-data.md` 5.2 steps 1 and 3) |
| `sparse` | optional references unset, optional fields absent | null paths in views |

A `hostile` overlay declares what it expects: `expect.refused` (step n refused with an error kind
or refusal code) or rendered-inert assertions consumed by the browser suite. A hostile value that
installs and no assertion covers is a test failure. Until `site-as-data.md` 7.3 step 4 drops them,
the old `accent_token`/`paper_token` constraints are a second refusal target for publication seeds.

### 2.5 Determinism, epoch and what is proved

**Two hashes.** `tenant_hash` (today, `load.rs:674-679`) covers kernel `TenantState`. Seeds also
write accounts, file metadata, segments, ledger storage and usage counters, which it does not see.
The tool adds `seed_hash` = `tenant_hash` plus a canonical digest of the non-kernel documents the
plan writes: file metadata without upload ids and upload times (`files/upload.rs:411` and
`files/storage.rs:99` draw random ids), segment catalogue and membership, ledger limits, and the
account rows other than password hashes (salted per hash, `auth.rs:690-696`). Jobs, idempotency
entries, job usage counters and bulk progress documents are excluded by rule.

**Guaranteed, checked in the gate:** `plan(seed, params, spec)` is byte-identical across runs and
machines; `apply(plan)` into an empty store gives the same `seed_hash` on memory and SQLite, and on
Postgres once `corpus_slow.rs` gains it (new work). Both targets apply through the same backend code
(2.6), so job admission, which depends on the commit's `now` and usage counters
(`quota.rs:706-765`), places jobs the same way. The tenant id is part of both hashes.

**Not guaranteed:** identical bytes across spec versions (`spec_hash` differs, so it is another
plan); applying into a store that holds the tenant (refused, 2.6).

**Files.** An upload is `scanning` until the scanner job decides `clean` or `rejected`
(`files/mod.rs:15-17`). Apply uploads, then waits for the verdict of every file before the first
step that attaches it, with a timeout; a `rejected` file fails the plan, which rolls back. Test
targets may use a scanner stub that answers `clean` synchronously; the verdict is in the hashed
metadata, so a stubbed run and a scanned run agree when both are clean.

**Epoch.** A fixed past epoch meets clock-driven work on the first sweep: ledger expiry
(`crates/kernel/src/ledger_expiry.rs:192-237`), computed fields that read `now`
(`crates/kernel/src/computed.rs:10-11`), the 24-hour purge of unreferenced files
(`files/mod.rs:22-24`) and retention (suspected; not run). So: `epoch: "rebase"` (the default)
sets the epoch at apply to `now - span`, where `span` is the plan's last offset, and the plan
stores offsets, not absolute times; `seed_hash` is then computed with times relative to the epoch.
A fixed epoch is allowed only on the in-process target, for reproducible test worlds. No step may
carry a time after the apply time. A seed that seeds expiring ledger entries or retained personal
data declares the rules it relies on in `expect`, and the gate runs one sweep after apply.

**Proved:** seeding adds no proof obligation and gets no proof. Seeded kernel state is reached only
through kernel transitions, so it has the same coverage as runtime state: L1 for the intent kinds in
`crates/verification/src/lean_diff.rs:33-56` (which include `schema`, `setting`, `ledger`, `team`,
`assign`), tests and differential runs for the rest, including product `ChangeSchema` with
ownership, `AssignScopedRole`, `PostLedgerTransaction`, `ExpireLedger` and bulk batches
(`guarantees.md` labels the kernel core L1 only for that list). Accounts, files, segments and the
provisioning row are not covered by any Lean statement. Generator determinism is tested, not proved.

### 2.6 Installing: one implementation, shared with the backend

**One path.** There is no seed-specific executor. A new module `crates/backend/src/install.rs`
holds the provisioning bracket, the per-step dispatch and the bulk wrapper, and is the only code
that `seed.rs`, `provision.rs` and the seed tool use to install. Every target builds a backend `App`
over its `Store` (`App::new(cfg, store)`, `crates/backend/src/app.rs:332`; the simulation crate
already drives the backend this way through `strata_backend::simulated`, `lib.rs:50`) with mail
and clock stubbed for tests and a scanner per 2.5. Intent steps call `run_intent_unaudited`; nothing
else reaches `execute`. The corpus stops calling `execute` directly. One test applies one plan
through the in-process target and through a started backend and compares `seed_hash`.

**Bulk.** `generate` lowers to bulk jobs, not to a new commit form. The install module adds
`run_bulk_unaudited(app, ctx, spec, batches)`, the bulk counterpart of 1.2, around `BulkJob::run`:

- before each batch: the attach check for every intent in it; the record quota as
  `held + creates_in_batch <= allowance` and the bytes quota as `held + sum(intent sizes)`, with the
  same `quota::check_write` arithmetic; a failure stops the job as `Refused` at that batch;
- job admission through the same `JobAdmitter` for the jobs the batch's commits create (needs a
  `commit_batch` path that takes an admitter; the store work is part of step 1);
- after each batch: statistics and logs; after the job: one hub notice and the projection rebuild,
  which the job's `Maintained` list already does (`crates/projections/src/bulk.rs:1-15`).

Bulk job ids are `seed-<plan_hash prefix>-<n>`, so a crashed apply resumes from the first
unrecorded batch instead of rolling the tenant back (`storage-api/src/bulk.rs:11-14`). Intent steps
outside bulk are few (schema, roles, settings, one-off records) and keep per-intent commits.

**Atomic claim (fixes 1.5).** `begin_provisioning(tenant, claim)` becomes a claim: it inserts the
directory row as `provisioning` with a claim token (process instance id plus a random value) and a
lease time, and returns `false`, changing nothing, if a row for the id exists. The bracket then
issues `CreateTenant`. The failure branch removes the tenant only if the row still carries its
token (`release_claim(tenant, claim)`, compare-and-remove). The process renews its leases while
installing; `rollback_provisioning` at start removes only rows whose lease has expired, so two
processes on one Postgres store do not roll back each other. The memory adapter keeps the same
contract in a map. This lands in step 1 with a conformance test (two threads, one id: exactly one
tenant, and the loser removes nothing).

**Quota room.** Apply reads the target tenant's plan before the first step and refuses when
`requires_plan` allows less than the plan's trailer counts (records, bytes estimated from the
plan). The seed never sets a plan. On the in-process target, which creates its own store (below),
the tool may call `change_plan` (`quota.rs:914`) before apply when given `--plan <name>` on the
command line; at start, the backend applies `STRATA_SEED_PLANS` (an operator setting, tenant id to
plan) through `change_plan` before seeding. `demo-scale` at xlarge passes `--plan business`.
Neither a seed file nor a tenant can reach either.

**Audit.** A seed run is unaudited per step, like today's seed, and writes one audit entry per
tenant (`platform.tenant_seeded`: seed id, plan hash, step count, `seed_hash`), as
`provision.rs:101-105` does.

**Targets.**

- **In-process** (tests, `demo-scale`, the corpus): only `memory`, or a SQLite file the tool
  creates (refused if the path exists). No Postgres URL, no `--replace` on a store the tool did not
  create. A shared store is seeded only by its own backend at start.
- **At start**: the backend reads compiled plans from `STRATA_SEEDS` (replacing `STRATA_TENANTS`
  once fieldnotes and tidewater are seeds) and installs each tenant it lacks, with the claim above.
  Plans are files baked into the image and listed by plan hash in `seeds.lock`; a plan whose hash is
  not listed is refused.
- **No run-time seed route in v1.** `POST /internal/platform/seed` is not built. Run-time
  provisioning stays the single-bundle route (1.7). A later route needs, at least: a background job,
  bulk batches so it resumes, caps on steps per plan and tenants per call, one seed job per process,
  progress readable by the operator, plans named by hash from `seeds.lock` (never a path), and no
  dev steps and no `--replace`. Threat T6 records why.

### 2.7 Development logins under seeds

Today's withdrawal (1.4) depends on reading the seed files; under plans, stripped non-dev plans,
many tenants and generated people, it would silently stop working. The design makes the guarantee
a property of the store and the binary instead:

1. **Only dev builds can create them.** `put_dev_account`, `install_dev_accounts` and the dev-plan
   loader move behind `#[cfg(feature = "development")]`. A release build has no code that writes a
   published password. The plan loader of a release build has no `dev-account` step kind, so a dev
   plan does not parse.
2. **Separate plan file.** `accounts.dev.jsonc` compiles into `plan.dev.jsonl`, beside `plan.jsonl`
   and never inside it. The image build copies only `plan.jsonl` and `seeds.lock` (the gate checks
   that no `plan.dev.jsonl` and no `accounts.dev*` file is in the release image).
3. **Store-level marker.** `Account` gains `origin: "dev" | "normal"` (default `normal`), written
   `dev` only by `put_dev_account`. The store keeps an index of `dev` accounts across tenants
   (`Store::dev_accounts() -> Vec<(TenantId, login)>`), and a control-plane flag
   `dev_credentials_seen`, set by the first dev write.
4. **Plan-independent sweep.** Every start of a non-dev process, in every build, before it binds a
   port, runs `withdraw_marked_accounts`: for each marked account in every tenant of the store,
   remove it, remove the principal if it has no other login, revoke its sessions, log
   `seed.dev_account_withdrawn`. It reads no seed file and no plan. If the sweep fails, the process
   does not start. A marked account is removed even if its password was changed; to keep a person,
   give them a normal account (a deliberate change from today's "changed password is left alone",
   which needs the published password to decide).
5. **Promotion check.** A non-dev start on a store with `dev_credentials_seen` logs a warning with
   the count withdrawn, so promoting a dev store is visible.

Gate test: start dev on a store with two seeded tenants and generated people; start non-dev on the
same store with plans that have no dev steps (and once with no plans at all); assert no marked
account, no live session of a withdrawn principal, and a sign-in with each published password
refused.

### 2.8 Paths

A seed tree has a declared root (`seeds/`) and a fixed alias table in `seeds/seeds.jsonc`
(`@fixtures` = `crates/spec-compiler/tests/fixtures`, `@corpus` = `tests/corpus`). `extends`,
`products.file`, `site.product`, `$file` and `code` resolve against the seed's directory, the root,
or an alias; the compiler canonicalises each path and refuses one that escapes them, as
`tenants.rs:76-92` does for tenant directories. Compilation happens only on an operator machine or
in CI. The runtime never resolves a seed path: it takes compiled plans named by hash (2.6).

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
--param scale=xlarge --plan business` plus the report overlay.

- `crates/seed` (library): format types, composition, generators (moved from the corpus: `rng.rs`,
  `text.rs`, the field-name heuristics, reference and skew logic), compilation to plans. Depends on
  `strata-spec-compiler`, `strata-substrate` and the kernel types. It does **not** depend on
  `strata-storage-api` or `strata-backend`, so no `Store` mutator is in scope; the gate checks the
  dependency list.
- `crates/seed-cli` (binary): parses arguments, builds a store and an `App`, calls
  `strata_backend::install`. Only it depends on the backend.
- `crates/corpus` becomes a wrapper that compiles `seeds/enterprise` and keeps its report and
  recount.

## 3. Uses

### 3.1 Where seeds are consumed

| Use | Today | With seeds |
|---|---|---|
| Local demo | `tenants/` at first start; `demo-scale.mjs` for scale | `npm run dev -- --seed blog-small --seed engagement@small`; each site on its own `*.localhost` host |
| Containers | image copies `tenants/` (`Containerfile:59`) | image carries compiled plans and `seeds.lock`; `STRATA_SEEDS` selects; `e2e:containers` starts on a fresh set |
| Differential tests | `crates/system-differential` per scenario (`crates/system-differential/src/lib.rs:1-13`) | seeded tenants as starting worlds via `install_into` of a plan |
| Scale | corpus scales | any seed at any scale; per-tenant fan-out |
| Browser | fieldnotes and throwaway tenants (`dev.rs:100-110`) | each journey names its seed and edge profile |
| Spec gate | corpus `check`, hot-reload goldens | `strata-seed check seeds/*` in `npm run spec` |
| Performance | demo 1 report; ws-bench | named (seed, params) pairs with recorded timings |
| Hot reload | service-desk v1..v6 | a seed with `steps: [v1, v2, ...]`, a sequence of plans on one tenant |

### 3.2 The forcing function

A seed may describe something the platform cannot express; the gap is recorded in the seed, not
worked around.

- `expect.gaps` lists, per unexpressible element, the diagnostic code that refuses it
  (`bundle.ui-unsupported`, `layer.cross-product-reference`, `bundle.section-no-place`, or the
  seed-level `seed.unsupported-section`) and a short name of the missing capability.
- `strata-seed check` fails if the set of refusals differs from `expect.gaps` in either direction:
  a new refusal is an unrecorded gap, a missing one is a gap that closed.
- `strata-seed gaps seeds/*` prints a table like `docs/plinth/fundamentals.md`, generated from
  seeds, so it cannot go stale silently. It replaces the enterprise README's prose list.

## 4. Worked target: an employee engagement product

This section describes a typical employee engagement product only by capabilities and domain
objects anyone in the field would name, and maps each to strata.

### 4.1 The shape

- **Organisations and structure**: an organisation per customer with isolated storage; a tree of
  organisational units; programs (budgeted initiatives with an optional eligibility rule);
  configuration resolved through organisation, unit, program and person tiers.
- **People**: a directory of participants with identifiers, hierarchy and groups; profile content
  (bio, pronouns, interests, profile prompts and answers with reactions, avatar); per-organisation
  visibility of profile fields; honours (service milestones, achievements).
- **Recognition**: giver, recipient, message, optional points; rules (limits, no self-recognition,
  giving on behalf of someone, pending awards); company values; a feed and search; nominations with
  approvers; general approvals.
- **Badges and certificates**: badge definitions and families, one award per person and badge,
  completions reported by outside systems, signed shareable certificates with a public page,
  certificates unlocked by a set of others, award emails.
- **Points and rewards**: a double-entry points ledger (issue, hold, release, redeem, reverse,
  expire, balance, history); budgets with allocation and ceilings; bulk issue from a file; a rewards
  catalogue with cart, order and fulfilment; promotions and codes; liability exports.
- **Incentives**: eligibility rules with versions; event-driven award rules; campaigns with
  audiences, dates and outcomes; claims with evidence and review.
- **Site**: pages, menus, layouts and themes composed of placed, configured blocks, with drafts,
  versions and rollback; per-tenant feature switches; a media library; blocks embeddable in a host
  page.
- **Communications and analytics**: event emails with templates; webhooks; interaction tracking;
  reports and tenant statistics.
- **Generated content**: summaries of a person's year, inferred strengths, assistants.
- **Identity**: several sign-in methods, SSO, directory provisioning (SCIM), API keys, service
  clients, roles with unit-scoped assignment.

### 4.2 Mapping

The seed is `seeds/engagement/`: one product file per domain under `products/`, written against
`specifications/spec.jsonc` like the enterprise corpus, plus a site overlay, a theme, generators and
the `expect.gaps` list.

| Capability | strata expression | Status |
|---|---|---|
| Organisation per customer | a tenant; one database file per tenant on SQLite (`README.md`, "Run it") | expressible |
| Organisational units | a `unit` object with a self reference; teams (`DefineTeam`) are flat | expressible as records |
| Unit-scoped roles | `AssignScopedRole` (`types.rs:5999`); scope predicates are type-checked expressions (`crates/kernel/src/scoped.rs:57-62`) and `ancestor_of` walks a reference chain up to `MAX_ANCESTOR_HOPS` = 32 with cycle refusal (`crates/kernel/src/expr.rs:76-78`, `:112-142`); at most `MAX_SCOPED_ROLES` = 10,000 per tenant (`limits.rs:35`) | likely expressible; not run end to end |
| Programs | `program` object with a workflow and a ledger pool per program | expressible |
| Tiered configuration | settings at tenant, team, person (`types.rs:8824-8837`) | partial: no unit or program tier |
| Participants, profile content | `person` object with `personal` fields and retention | expressible |
| Profile field visibility per audience | field `read` expressions (`bundle.rs:163`) | partial: an admin-chosen audience is data, a `read` expression is schema |
| Prompts, answers, reactions | objects; one reaction per person by a unique constraint | expressible |
| Honours | append-only objects (`bundle.rs:134`) | expressible |
| Recognition and feed | `recognition` object, `give` operation, a feed query; feed layout as site blocks | expressible once `site-as-data.md` blocks exist |
| Recognition rules | constraints (`new.giver != new.recipient`), ledger limits for value caps | partial: per-period counts need windowed aggregates |
| Nominations, approvals | workflow plus holds and separations (`product.rs:197-202`) | expressible |
| Badges, one award per person | `badge`, `award`, unique (badge, person); `badges.jsonc` fixture | expressible |
| Certificate unlocked by others | not a computed field: one reads its record and one referenced record, no aggregates (`computed.rs:1-22`); a maintained summary or a trigger | partial |
| Signed certificate, public page | none | gap: credential signing; an anonymous single-record page is `site-as-data.md`'s question |
| Completions from outside | a service client with a token calling an operation that writes `completion` records (`crates/backend/src/service/clients.rs:1-8`) | expressible |
| Points ledger | units, pools, limits; `PostLedger`, `PostLedgerTransaction`, `ExpireLedger` | partial: no reservation; a hold is a transfer to a holding account (`crates/kernel/src/ledger_transaction.rs:1-20`) |
| Budgets and ceilings | a pool per budget and ledger limits | ceilings expressible; allocation trees not verified |
| Bulk issue from a file | an operation over an uploaded file | gap: bounded fan-out over a file's rows |
| Catalogue, cart, order | objects and workflows as the corpus `commerce` product; redeem posts to the ledger | expressible; fulfilment is outbound |
| Promotions and codes | `promotions.jsonc` fixture; unique codes | expressible |
| Eligibility rules with versions | admin-authored rules evaluated by the kernel | gap: rules as tenant records; expressions live in schema |
| Event-driven award rules | triggers and automations (`bundle.rs:51-61`) | single events yes; threshold triggers a gap |
| Campaigns and audiences | `campaign` object; segments (`product.rs:32-37`) | partial: segment membership not usable in rules |
| Claims with evidence | object with a file field and a review workflow | expressible |
| Pages, menus, layouts, themes, versions | `site-as-data.md` screens, `shell`, `nav`, `theme` | proposed there; today four layouts and eight controls (`web/src/kernel/tenant-ui.js:15-19`) |
| Blocks (profile card, leaderboard, feed card, catalogue grid, budget status) | `site-as-data.md` block catalogue | partly a gap: blocks needing aggregates wait on those |
| Feature switches | product install and remove; boolean settings | expressible |
| Media library | file store (`files/mod.rs:1-20`) | expressible; seeding files is 2.6 |
| Blocks embedded in a host page | none | gap; out of scope |
| Event emails | mail templates (`product.rs:191`) and triggers | expressible |
| Tracking, reports, statistics | maintained summaries and reports (`crates/corpus/src/reports.rs:1-4`) | partial: windowed aggregates, cross-type reads |
| Generated content | none for generation; seeds carry pre-generated records marked as such | gap for generation |
| SSO | OIDC and SAML (`README.md`) | expressible |
| SCIM | per tenant, provisioning token kept as a hash, group-to-role mapping (`crates/backend/src/service/scim.rs:1-18`) | expressible |
| API keys, service clients | per-tenant clients, tokens, signing keys, grants (`crates/backend/src/service/mod.rs:1-9`) | expressible |
| Multi-language, RTL | `language_field`, `translation_group` | gap: request language and direction |

### 4.3 Shape of the seed at scale

`engagement@large`: one tenant, ~12 product files, ~5,000 people in ~200 units, ~150k
recognitions with Zipf-skewed givers and recipients, ~40 badges and ~60k awards, ledger postings for
every valued recognition and every redemption, ~500 catalogue items and ~20k orders, ~30 campaigns
with segment audiences, a site of ~25 screens (staged when its element changes pass 200). That is
under the standard plan's 1M records; `engagement@xlarge` declares `requires_plan: "business"`.
`tenants: 50` with `vary_per_tenant: true` gives fifty differently themed and sized organisations
for isolation and noisy-neighbour work.

### 4.4 Gaps the seed records

Each a line of `expect.gaps`, with the diagnostic code that refuses it:

1. Cross-product references (`layer.cross-product-reference`): recognition, award and order name
   the person, who lives in the people product; the enterprise corpus hit the same wall.
2. Blocks that need aggregates beyond what `site-as-data.md` binds (`bundle.ui-unsupported`).
3. Unit and program as settings tiers.
4. Run-time-authored rules evaluated by the kernel (eligibility, visibility audiences).
5. Windowed counts, threshold triggers, segment membership in expressions.
6. Bounded fan-out over a file or a computed set.
7. Credential signing and anonymous single-record pages.
8. Request language and direction.
9. Ledger reservations as a lifecycle (modelled as holding-account transfers meanwhile).

## 5. Implementation plan

### 5.1 Rejected alternatives

- **A `specc seed` subcommand.** specc has no store or kernel dependency; an executor would put the
  command path inside the compiler. specc does gain a static check: the seed format's types are
  declared in `specifications/spec.jsonc` (a `seed-def`, beside `tenant-bundle`), generated into
  `model-core`, and `specc lint` validates seed files.
- **A seed executor of `execute` plus extracted pre-checks.** That is a third path: it drops job
  admission, deadlines, session ending, projections and audits (1.2), and job admission changes the
  state a commit leaves. One backend implementation, called by every target, instead.
- **A new multi-intent commit for speed.** The bulk job path exists and resumes (1.9); seeds use it.
- **Extend the corpus in place.** It is one tenant and one fixed share table; folding it into seeds
  is cheaper.
- **Generate at apply time against the live store.** Loses reproducibility and lets a generator
  depend on store contents.
- **A run-time seed route now.** One request could monopolise a backend for hours, and the dev
  credential and path questions get harder; start-time and in-process cover the uses in 3.1.
- **Keep withdrawal reading seed files.** Breaks under stripped plans and generated people (2.7).

### 5.2 Where `publication_site` lives

`site-as-data.md` 4 hands this here. The product file lives at
`seeds/_products/publication_site.jsonc`, written against `specifications/spec.jsonc` and compiled
by `specc bundle` at plan time like any product. Not `tests/corpus` (a test corpus, not a runtime
default) and not `tenants/_products` (`tenants/` is retired by step 2). Until the seed tool lands,
the image build compiles it into `seeds/_products/publication_site.bundle.json` and the shared
install module installs it right after the whole-tenant bundle for any tenant on the publication
template, at start and on run-time provisioning (`site-as-data.md` 7.3 step 3).

### 5.3 Staying in sync with the spec

- The seed format is a spec type; a change regenerates `model-core` and fails the gate until the
  seeds follow.
- Product files are compiled at plan time, never committed as bundles (the hot-reload fixtures
  become generated by `strata-seed plan` into their current paths).
- Committed plan hashes for gate seeds are refreshed with `STRATA_BLESS=1`.
- `strata-seed check seeds/*` runs in `npm run spec`.

### 5.4 Steps

1. **Install module.** Move the bracket into `crates/backend/src/install.rs`; make
   `begin_provisioning` an atomic claim with lease and compare-and-remove (1.5, 2.6); have the
   corpus build an `App` and go through it. Behaviour changes: the corpus gains attach, quota and
   admission, so `demo-scale` xlarge needs `--plan business`; concurrent installs of one id leave
   exactly one tenant.
2. **Dev logins.** `Account.origin`, the marked-account index, the feature gate on dev writes, and
   the plan-independent sweep with its gate test (2.7), before any seed can create a dev login.
3. **Seed format v1** (tenant, products, members, records, generators as single intents, params,
   plan, apply, hash, paths). Express `fieldnotes` and `tidewater` as seeds with the same
   `seed_hash` as the bundle path; switch to `STRATA_SEEDS` and `seeds.lock`.
4. **Bulk.** `run_bulk_unaudited` with per-batch checks and admission; `generate` lowers to jobs;
   move the corpus generator; `seeds/enterprise` reproduces today's corpus at small scale (same
   record set; `tenant_hash` may differ where job placement differs, which is the point of step 1).
5. Composition, matrix, locales, edge profiles; browser journeys parameterised by seed.
6. Ledger postings, segments, settings, files with scan wait; epoch rebase.
7. `site` and `theme` (after `site-as-data.md` 7.3 steps 1-3) and `code` (after `tenant-code.md`).
8. `seeds/engagement` with its gap list; `strata-seed gaps` replaces hand inventories.

### 5.5 Threat model

| # | Attacker | Capability | Control | Evidence or work |
|---|---|---|---|---|
| T1 | Seed author with repo write | writes records as any principal, at chosen times | seeds are operator tooling compiled in CI; plans enter a runtime only by hash from `seeds.lock` in the image; no run-time route | `seeds.lock` check new |
| T2 | Anyone with the image, a backup, or a promoted dev store | signs in with a published dev password | dev writes exist only in `development` builds; dev logins live in `plan.dev.jsonl`, excluded from images; every non-dev start withdraws every `origin: dev` account in the store, reading no seed file, and refuses to start if that fails | today: withdrawal works only for logins in the loaded tenant directory (`seed.rs:160-207`), and dev writes are compiled into release builds (`seed.rs:118`). All of 2.7 is new (step 2) |
| T3 | Seeded hostile content | script or style injection | renderer inertness asserted by the `hostile` profile; theme values only through the `site-as-data.md` validator (no free strings, no `url()`/`var()`/`calc()`) | validator proposed there; browser assertions new |
| T4 | Large seed | fills disk or record count | every write through the backend quota check, per intent and per bulk batch; a seed cannot set a plan; `requires_plan` refused up front | per-intent exists (`ops.rs:134`); per-batch new |
| T5 | Two concurrent installs, or a colliding matrix id | one install deletes the other's tenant; a second process rolls back a first's install | atomic claim with token and lease; compare-and-remove on failure; rollback only of expired leases; compile-time refusal of colliding ids | today the race is real (1.5); fix in step 1 |
| T6 | Seed as denial of service on a shared backend | hours of commits starving other tenants | no run-time route; start-time seeding happens before the port is bound; any later route has the bounds of 2.6 | design |
| T7 | In-process target against a shared store | writes with no service token, audit or step-up; `--replace` of another tenant | target accepts only `memory` or a SQLite file it creates; no Postgres URL; no `--replace` on a store it did not create | the corpus does this today (`load.rs:239-262`); restriction new |
| T8 | Path tricks in a seed | reads files outside the seed tree into tenant-readable records | declared root and alias table; canonicalised paths; runtime never resolves seed paths | `tenants.rs:76-92` precedent; seed check new |
| T9 | Seed writes beyond its tenant | settings at platform level, steps naming another tenant | platform level refused by the kernel (`settings.rs:25-27`); the install module refuses a step whose tenant is not the plan's | kernel exists; per-step check new |
| T10 | Bypassing the kernel | direct store writes | `crates/seed` has no `Store` in scope; only `seed-cli` builds stores and calls `strata_backend::install` | gate dependency check new |

A tenant-applied "starter" seed is not part of this design. If `site-as-data.md` adopts site
templates, a template is an operator-published plan picked by id, restricted to `site` and `theme`
sections, run as the requesting owner with step-up, with times from the clock; every other section
(`tenant`, `products`, `people`, `members`, `records` as other principals, `generate`, `ledger`,
`settings`, `files`, `code`, dev logins, `--replace`, any path) refused.

## Open questions

1. Should the whole-tenant `Bundle` and the `ProductBundle` converge, so a seed's `tenant` section
   is a product with no owner? `product.rs:180-181` already allows a bundle without a product.
2. Are unit and program settings tiers new `SettingLevel`s, or scoped settings keyed by a record?
3. For cross-product references: platform-level person and organisation objects every product may
   name, or declared inter-product imports with versions?
4. Do starter templates belong here or in `site-as-data.md` (the restrictions above apply either
   way)?
5. Should plan hashes for large scales be committed, or only tiny and small, with large checked
   nightly?
6. How are pre-generated content records (summaries, inferred strengths) marked so a demo never
   presents them as real model output?
7. Should `seed_hash` replace `tenant_hash` in `corpus_slow.rs`, or sit beside it?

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
