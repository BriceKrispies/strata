# Tenant code: tenants shipping their own JavaScript and CSS

Status: proposal (ST-28), revised after adversarial review rounds 1, 2 and 3, the owner's decisions
of 2026-11-28 (both batches) and consistency passes across the six design documents (rounds C, C2
and C3). Round 3 also fixed the surface model for public reads (`site-as-data.md` round 3 F1), which
`site-as-data.md` adopts. Nothing here is built. Statements about today cite the code read at `d4b49524`; everything under "The design" is
proposed.

Companion documents: `site-as-data.md` owns the site's data model, the single route table and its
grammar, budgets and the anonymous reply cache, and the live-update path (notices, manifests);
`guarantees.md` owns the inventory of proofs and what each one covers; `seeding.md` owns the seeding
tooling and dev accounts; `bff-kernel.md` owns the proposed pure BFF kernel, its generated edge table,
the headers it sends the backend and the per-plane builds; **`isolation-aws.md`** (ST-32) owns
credentials and passkey qualification, the sign-in ceremonies, registrable domains, AWS accounts,
CloudFront, database roles and table classification, the staff plane and residuals R1-R8. This
document owns the boundary around code a tenant writes: tenant JS and CSS, releases, the CDN seam,
surfaces, the sign-in hand-off, cookies, host kinds and the cutover.

## 1. The requirement, and where it collides with today's decisions

The owner's requirement: a tenant may ship its own JavaScript and CSS and see it live on its site. The
platform does not care what that code does to the tenant's own site. It must not be able to affect
(a) the runtime processes, (b) the store, (c) other tenants, (d) the platform's own screens (sign-in,
account, desk/admin, settings, Lab, reports), (e) platform staff, or (f) the tenant owner's control of
the tenant.

Three recorded decisions already speak to tenant code, and the requirement goes past two of them:

- **NG-3 / D-506** (`specifications/intent.jsonc:1352`, `:1488`): no tenant code runs in a platform
  process. The design keeps that rule: tenant JS and CSS are bytes the server stores and serves,
  never parses as code, never executes. NG-3's last sentence, "The browser sandbox is the one place
  tenant code runs (D-FE-14)", does not survive: site code runs outside the sandbox, so the sentence
  is reworded in step 1 (section 7).
- **D-FE-14** (`specifications/frontend.jsonc:19`, described in `docs/frontend.md:661-686`): a tenant
  script is a WebAssembly module in a dedicated worker in a sandboxed iframe on its own origin under
  `default-src 'none'`, with no network, timers, DOM or storage; it returns a UI tree the kernel
  renders through the closed DOM vocabulary. Requirements fe-020..fe-026 (`frontend.jsonc:46-52`).
  This is a *widget* model: tenant logic inside platform pages. It does not let a tenant ship a site
  whose DOM and CSS it controls. Nothing of it is built (`docs/formal-verification.md:968`: "no
  `iframe` is created"). Note: fe-020..fe-023 are marked `"realisation":"checked"`
  (`frontend.jsonc:46-49`) with no code, test or Lean file behind them; only fe-024..fe-026 have a
  model (`lean/Strata/Client/Dom.lean:305-329`). That over-claim is passed to `guarantees.md`. Its
  title, "Tenant scripts run in the browser, in a sandbox the browser kernel owns" (`:19`), is
  exclusive as worded and is retitled in step 1.
- **K-12** (`intent.jsonc:2036`): "Tenant-authored content cannot inject script, markup or style into
  a page." Taken literally this forbids the requirement.

Proposal: two tiers, and a narrowing of K-12.

| Tier | Where it runs | What it may do | Decision |
|---|---|---|---|
| **Site code** | The tenant's site origin only, as ordinary page scripts and stylesheets | Anything a web page can do on that origin, with the API and WebSocket as a visitor or member of that tenant, capped by the site role ceiling (4.2) | New decision (call it D-FE-15) |
| **Widgets** | Platform pages (desk, account, Lab), inside the D-FE-14 sandbox | Read redacted view data, return a UI tree, propose an intent | D-FE-14 as written |

K-12 becomes: "Tenant-authored content cannot inject script, markup or style into a **platform**
page, or into a tenant page on an origin that serves platform screens." The platform screens of
section 4.1 never run on an origin that runs site code.

## 2. Today's facts

| Fact | Evidence |
|---|---|
| The tenant comes from the request's host name only. Static map `STRATA_SITES` first, then a list learned from the backend's `/internal/platform/hosts`, refreshed when older than 60 s, believed for up to 600 s when the backend does not answer, misses rate limited to one call per 5 s. A statically named host "is never moved to another tenant by what the backend says"; static entries carry a tenant id only. `STRATA_SITES` is required unless `STRATA_DEV=1`, and the shipped compose file names `fieldnotes` and `tidewater` statically; `origins()` merges static `STRATA_ORIGINS` with learned origins | `crates/bff/src/lib.rs:107-123` (`site_of`, `origins`); `crates/bff/src/hosts.rs:1-17, 150-167`; `crates/bff/src/main.rs:8-32`; `deploy/compose.yaml:49-51` |
| A host binding holds only `origins`; no kind, no verification, no certificate state. The spec's `domain-binding` / `bind-domain` (owner, step-up 15 min) is not implemented. No default host naming exists: `create_tenant` binds whatever single origin the caller gives | `crates/backend/src/hosts.rs:50-54, 104`; `crates/backend/src/provision.rs:33-50, 75-76`; `specifications/boundary.jsonc:271-272, 2604, 3008` |
| One origin serves everything for a tenant: `/api/*` (about 100 routes: session, sign-in, factors, passkeys, members, settings, Lab, reports, files, webhooks, mail, ledger, identity, operations, dev), `/ws`, `/federation/oidc/callback`, `/federation/saml/acs`, `/token`, `/introspect`, `/keys`, `/.well-known/jwks.json`, `/webhooks/inbound/:endpoint`, `/scim/v2/*`, `/files/...`, `/assets`, `/media`, and every page by the `page` fallback | `crates/bff/src/routes.rs:3360-3500` (`router`) |
| **Site and manage share wire routes.** Settings saves are record writes: `save-site-settings` is `POST /api/records` with `{op: update, object: publication}`, the same route and backend call (`/internal/mutate`) as writing a post or a comment; the template's `editor` role may update `publication`. Desk, settings, Lab and reports views are all `GET /api/view`, differing only in the `path` parameter | `web/src/generated/contracts.js:549, 841`; `tenants/_templates/publication.json:28, 70`; `boundary.jsonc:506, 509` (`read-desk-view`, `read-settings-view`, `bffRoute: "GET /api/view"`); `crates/backend/src/ops.rs:302` (`mutate`), `:874` (`view`) |
| The desk capability is checked only in the BFF's `/api/view` handler by path match. The HTML `page` fallback calls `view_model` without it; the backend `/internal/view` relies on read policy | `routes.rs:1640-1661` (`view`, `desk_capability`); `routes.rs:2366-2389` (`page`); `crates/backend/src/ops.rs:874` |
| Search and aggregates do not go through `ops::view`: `/internal/search` runs `search::run` ("what the caller may read, whatever the audience"), not scoped to a view; `/internal/aggregate` runs `aggregates::run` over a named query. Subscriptions are admitted per selector in the socket (`ws.rs:288`, substrate `admit`). Fields can carry a `personal` declaration | `crates/backend/src/http.rs:515-540, 1261-1262`; `crates/backend/src/ws.rs:25, 288-350`; `crates/model-core/src/types.rs:4994-4996` |
| Roles are resolved from `(tenant, principal)` at each decision point by `roles_of`, never carried with the request: policies, `has_role` in field read rules and checks (evaluated against `env.roles`), subscription admission and owner tests all call it again. The built-in `owner` role short-circuits every permission check. `Principal` is `system | anonymous | user(id)` | `crates/kernel/src/rules.rs:181-195, 206-221, 249-261, 422`; `crates/kernel/src/expr.rs:331-339`; `crates/backend/src/ws.rs:351`; `subject_rights.rs:340-342`; `crates/kernel/src/audience.rs:20-48`; `crates/model-core/src/types.rs:5422-5429` |
| A subscription `Selector` is `{objects, kinds, segments, units, transitions}`, every member optional, "an absent member matches everything"; it names no view | `crates/model-core/src/types.rs:3850-3870` |
| Host bindings are one small document per host under its tenant; no tenant-level host document exists. The BFF does not believe a host list older than `max_stale_ms`, which is `max_age_ms * 10` and so follows `STRATA_HOSTS_MAX_AGE_SECS` (default 60 s, so 600 s) | `crates/backend/src/hosts.rs:1-9, 31`; `crates/bff/src/hosts.rs:9-11, 42-60`; `crates/bff/src/main.rs:21` |
| Subject export and every subject-rights request require a fresh step-up | `crates/backend/src/subject_export.rs:119-126`; `subject_rights.rs:475, 520, 557, 619` |
| The platform runtime is JavaScript under `/assets/` (Vite build of `web/index.html`'s `/src/main.js`), and the kernel's module worker is an `/assets/` script started with `new Worker(..., {type: 'module'})` | `crates/bff/src/routes.rs:3495`; `web/src/main.js:13-19` |
| The page shell substitution escapes only `<` in the bootstrap JSON and replaces every occurrence of `<!--strata:bootstrap-->` | `crates/bff/src/routes.rs:2439-2475` |
| The publication template defines roles `author`, `editor`, `moderator`; there is no "member" role | `tenants/_templates/publication.json:2-57` |
| The backend gate runs two hand-written tables, both **fail open**: `precheck::admit` returns `Ok` for a path with no rule; `quota::admit` returns `Ok` for a path not in `ROUTES` (21 entries out of 131 registered `/internal` paths) and lets the call through when a counter cannot be reached | `crates/backend/src/http.rs:1184-1197` (`gate`), `:1209, 1482`; `crates/backend/src/precheck.rs:98-111`; `crates/backend/src/quota.rs:81-116, 320-330` |
| Session cookie `__Host-strata_sid`: `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain`; the backend stores its SHA-256 | `crates/bff/src/lib.rs:41-43`; `routes.rs:113-118` (`host_cookie`), `339-345` |
| The request token is readable by page script: it is in `GET /api/session` (no guard) and in the page's bootstrap JSON. A token for a browser without a session is `expiry.nonce.HMAC(secret, "request-token|" + site + "|" + expiry.nonce)`, good for 12 h: bound to the tenant, not the host | `routes.rs:347-357, 572-589, 2439-2445`; `crates/bff/src/token.rs:16, 62-75` |
| Origin check: `Origin` must be a configured or learned origin **and** belong to the same tenant as the host; nothing knows a host's kind. Writes also need `x-csrf-token`; the socket takes it as `?csrf=`. The BFF has no CORS handling at all | `routes.rs:235-254` (`origin_site`, `origin_allowed`), `375-396`, `510-540`, `2261-2290` (`socket`); no `cors`/`access-control` in `crates/bff/src` |
| A `tenant` named in a query or JSON body that differs from the host's tenant is refused before the handler | `routes.rs:411-507` (`names_another_tenant`, `json_after_guards`) |
| Response headers on everything: CSP `default-src 'self'; script-src 'self'; ...; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types strata-worker` (+ `upgrade-insecure-requests` and HSTS `includeSubDomains` when any origin is https), `Permissions-Policy`, `nosniff`, `Referrer-Policy: same-origin`, `X-Frame-Options: DENY`. No COOP/COEP/CORP on pages | `routes.rs:2554-2660`, policy string at `:2610`, HSTS `:2611-2619`, XFO `:2633` (`docs/frontend.md:126` cites `:2530`, stale) |
| Browser architecture: the main thread issues no application requests; a module worker owns fetch and the one WebSocket | `web/src/main.js:1-19`; `web/src/worker/main.js:1-104`; `web/src/trusted-urls.js:1-71` |
| Live update: schema notices make the kernel re-read the manifest; other notices re-read the view | `web/src/kernel/update.js:606-632` |
| OIDC: start stores the PKCE verifier server-side and the hash of a binding nonce; the nonce goes only into a `__Host-`, `HttpOnly`, `Strict` cookie, and redemption checks it. The callback moves `state` and `code` into the **fragment** of `/login` for the page to post back | `crates/backend/src/signin/oidc/mod.rs:6-13, 177-196`; `routes.rs:924-1040` |
| SAML: the ACS moves `SAMLResponse` and `RelayState` into the fragment of `/login`; also bound by a `Strict` binding cookie, but the base64 assertion discloses identity attributes to any script on the page | `routes.rs:1062-1112` |
| Magic links, invitations and recovery mails are built from the caller's origin as `{origin}/login#...` and redeemed at that origin | `crates/backend/src/signin/link.rs:89-98`; `invite.rs:69-70`; `recover.rs:140-146` |
| Passkey relying party id is the host of the origin the person is at | `crates/backend/src/signin/passkey.rs:8-10, 57-84` |
| Step-up: role assignment, team members, invitations, passkeys, TOTP, recovery codes, erasure, subject export, products need an authentication within 15 minutes from the same network | `crates/backend/src/signin/stepup.rs:44-70`; `http.rs:553-572`; `app.rs:133` |
| Accounts are per tenant. No platform-staff identity or impersonation exists | `crates/storage-api/src/lib.rs:460-471`; no `staff`/`impersonat` in `crates/backend/src` |
| Files: content sniffed against an allow-list refusing HTML, SVG, XML; scanned by a `Scanner` trait (dev scanner: EICAR only); delivered with `default-src 'none'; sandbox`, `nosniff`, CORP `same-origin` | `crates/backend/src/files/storage.rs:1-14`; `sniff.rs:24-44`; `scan.rs:1-40`; `deliver.rs:1-12, 116-127`; `routes.rs:2620-2622` |
| Limits: BFF caps sockets per session (8), per source (32), page/view requests per source (600/min). Connection caps `STRATA_MAX_CONNECTIONS` 2048 and 512 per source are in the shared server. Backend per-tenant read budgets and per-contract quotas | `crates/bff/src/limits.rs:11-31`; `crates/runtime/src/server.rs:222-273`; `crates/backend/src/query_budget.rs:1-40`; `quota.rs:1-25` |
| `diag` frames from browsers are logged only when `cfg.dev` is set; otherwise dropped. No aggregation, no attribution | `crates/backend/src/ws.rs:462-483`; `crates/backend/src/limits.rs:25-28` |
| Browser privacy design (IndexedDB, device keys) is proposed, not built; it states it does not protect against code in the origin | `docs/frontend.md:49-51, 566-570`; `lean/Strata/Client/Privacy.lean:14-22` |

The consequence, stated exactly: **any script running on a tenant's host acts as whoever is
browsing, with that person's capabilities.** It reads the request token and calls every `/api` route
with the visitor's cookie (same origin, so `Origin` passes). When the visitor is the owner, that is
every admin route; step-up-gated routes too once the script captures a typed password and calls
`/api/session/step-up`, or acts inside the 15-minute window after a real authentication. It reads
passwords as they are typed and SAML assertion attributes from `/login`'s fragment. (An OIDC code it
reads from the fragment cannot be redeemed in another browser, because of the `HttpOnly` binding
cookie; completing the sign-in in the visitor's own browser gains it nothing.) Site code therefore
cannot run on any origin that serves platform screens or admin routes.

## 3. Threat model

| Attacker | Capability |
|---|---|
| **A1 Malicious tenant owner** | Publishes any JS/CSS/HTML; registers domains; signs up many tenants; controls DNS and TLS of its custom domain (and can answer the platform's verifier differently from visitors); lures visitors, other tenants' members and staff to its site; drives the browsers of its visitors |
| **A2 Tenant editor escalating against the owner** | Holds content/design capabilities but not ownership; wants owner powers (roles, domains, code publish, erasure, billing) |
| **A3 Compromised tenant** | Holds the owner's session or credentials, or is a supply-chain compromise inside the tenant's own JS (a declared third-party script) |
| **A4 Visitor** | Anonymous or signed-in member of one tenant; any HTTP client; may also be another tenant's owner |
| **A5 Member content author** | A member or commenter of the tenant whose content becomes script on `S_t` because tenant code (or `runtime: none`) renders it unsafely; then runs with the site rights of whoever views it, the owner included |
| **A6 Domain hijacker** | Takes over a lapsed or dangling custom domain of a tenant (expired registration, deleted DNS record), with DNS and a certificate for it, but no platform credential |

| # | Target | Threat | Control | Status |
|---|---|---|---|---|
| T1 | Runtime processes | Code execution via release files; parser bugs; exhaustion | Release files are opaque bytes: hashed, size-checked, UTF-8-checked, never parsed, bundled or rendered server-side. No server-side execution or rendering of tenant JS, ever in this design (section 6) | NG-3 holds today; the release path keeps it (4.6) |
| T2 | Store | Bulk reads/writes through the API | Per-tenant read budgets and quotas; site role ceiling caps what site sessions can write (4.2) | `query_budget.rs:1-14` holds; ceiling is work |
| T3 | Other tenants' data | Read/write another tenant's data from site code | Host-derived tenant, per-tenant origin check, `tenant` input refused if it differs, per-tenant accounts | Holds: `routes.rs:235-254, 411-507`; `storage-api/src/lib.rs:460` |
| T4 | Other tenants' members | A's code uses a B member's session | Origin plus request token on every write and socket, and no CORS so A cannot read B's responses (holds today). The PSL listing (B is another *site*) is defence in depth: with `Lax` site cookies, top-level navigations from A carry B's cookie anyway (4.2) | Holds today: `routes.rs:235-254, 2261-2290`; PSL is work |
| T5 | Platform screens | Site code reads passwords, assertions, tokens; drives admin routes | Platform screens and sign-in never served on a site origin; redirect hand-off whose code tenant script never observes (4.2) | Work |
| T6 | Owner's control | A2/A3/A5 code acts with owner rights when the owner browses the site | Site surface: manage operations never admitted; every principal on the site surface is `site(id)` or anonymous, and `roles_of` caps `site(id)` to the ceiling, never `owner`, so the owner short-circuit, `has_role(owner)` and owner tests all fail there (4.2); a manage or account session is never accepted on a site host; site session minted only after a deliberate interaction on `M_t` | Work |
| T7 | Platform staff | Staff visiting a tenant site are attacked | Staff realm and console on its own registrable domain; placement owned by `isolation-aws.md` | Work; no staff identity today |
| T8 | Browser cache and privacy | Site code reads cached data and keys | No platform persistent cache or key material on a site-code origin (4.12) | Design change to `docs/frontend.md` |
| T9 | Shared capacity | Site code makes every visitor hold sockets or loop requests | Per-tenant fair share under contention, per-owner aggregate across tenants (4.8) | Work |
| T10 | Phishing of platform and manage credentials | A1 hosts a fake platform sign-in | **Structural, not detection:** owned by `isolation-aws.md` (physical separation, domains, AWS accounts, passkey-only manage sign-in). No detection, kill switch or liability clause is the control | Owned there |
| T11 | Cookie tossing / fixation | A site sets a `Domain=` cookie covering another host | All platform cookies `__Host-`; site hosts on PSL-listed or custom registrable domains, never same-site with manage or staff | `__Host-` holds today (`routes.rs:113-118`); domains are work |
| T12 | Framing | Site frames `M_t` | `frame-ancestors 'none'`, `X-Frame-Options: DENY`, plus COOP `same-origin` on `M_t` and `P` | CSP holds (`routes.rs:2610, 2633`); COOP is work |
| T13 | Sign-in hand-off | Tenant script observes or forges the site code | On hosts the platform alone serves: code never reaches a document on `S_t`; attempts sealed by the backend; verifier never chosen by the browser (4.2). On custom domains the DNS controller receives the code: no guarantee against A1; A6 bounded by continuous re-verification (4.10) | Work |
| T14 | Targeted DoS of one tenant | A's visitors' browsers flood or frame B to exhaust B's budgets | Fetch Metadata filter before charging, frame and prefetch refusal on every site page, cross-site navigations served without a backend read, the budget pools and anonymous reply cache of `site-as-data.md` 3.7 (4.8) | Work |
| T15 | PSL gap | Browsers without the PSL entry treat all default site hosts as one site | Code on default hosts only once the entry is in current stable browsers; CORP/COOP (4.1). Cookie bombing for browsers that never get the entry is an accepted availability residual, not enforced at the edge (`isolation-aws.md` 3.6) | Work |
| T16 | Hijacked custom domain | A6 serves its own `/_strata/*` and collects codes and sessions of the tenant's members | Continuous re-verification; on failure the host's sign-in and code are off; consent screen names the domain; site sessions listed and revocable from the account scope (4.2, 4.10) | Work |

## 4. The design

### 4.1 Origins

| Origin | Example | Serves | Code allowed |
|---|---|---|---|
| **Site** `S_t` | today's host of the tenant (decision 6), `fieldnotes.strata-sites.example`, or a custom domain | Public and member pages, `/api` and `/ws` for the *site surface* only, `/_strata/*`, release assets until the CDN move (4.13) | Tenant code, plus the platform runtime if the tenant keeps it |
| **Manage** `M_t` | new host per tenant, `m-<16 hex of SHA-256(tenant id)>.strata-manage.example` (opaque label, `isolation-aws.md` 3.6, 4.2) | Sign-in (all methods, OIDC callback, SAML ACS and metadata), the consent click, account self-service (own credentials, sessions, subject rights), desk, settings, Lab, reports, members, domains, releases, safe mode | Platform code only; tenant widgets only through the sandbox (4.5) |
| **Widget** `W` | `<random>.strata-widgets.example` | D-FE-14 sandbox documents | Tenant Wasm, opaque origin |
| **Assets** `C_t` | later: `a-<label>.strata-assets.example` (4.13) | Release files only | None runs in its own document (`sandbox` CSP) |
| **Staff** `P` | `console.<env>.strata-ops.example`, behind Verified Access (`isolation-aws.md` 4.2, 4.7) | Staff console | Platform code only |

The registrable domains and which AWS account serves each are `isolation-aws.md`'s (4.2): the manage
domain is PSL-listed, so each `M_t` is its own site; `strata-ops.example` is not listed and is
cross-site from every `M_t` by being another registrable domain. This document requires: no site
host is same-site with any manage or staff host; `P` is not same-site with any `M_t` (B-F7); default
site hosts and the asset domain are PSL-listed.

**Host binding** gains a kind and code state, versioned as one snapshot:

```json
{ "host": "fieldnotes.strata-sites.example", "tenant": "fieldnotes",
  "kind": "site", "origins": ["https://fieldnotes.strata-sites.example"],
  "verified": true, "verified_at": 1764300300000, "certificate_state": "issued",
  "signin": "on", "code": "enabled", "hold": null, "epoch": 41, "kind_since": 1764300000000 }
```

`kind` is `site | manage`. `epoch` increases on any change to a binding of the tenant; the BFF
serves tenant code on a host only when one snapshot says `kind: site`, `code: enabled`, `hold: null`.
`hold` is a copy of the tenant's hold (4.7), not a per-binding setting.

**Static host map (B2-F2).** Today `STRATA_SITES`/`STRATA_ORIGINS` are consulted first, never stale
and kindless (`lib.rs:107-123`, `hosts.rs:4-6`), and are required outside development
(`main.rs:8, 24-31`); the compose file binds exactly the hosts decision 6 converts
(`compose.yaml:49-51`). Proposed:
- outside development the BFF takes hosts only from the backend's directory; `STRATA_SITES` and
  `STRATA_ORIGINS` become development-only (`main.rs` stops requiring them; `isolation-aws.md`'s
  task definitions set neither);
- in development a static entry is `host=tenant:kind` (kind defaults to `manage`), its origins
  inherit that kind for the origin check, and it is always `code: none`: the BFF never serves tenant
  code on a statically named host;
- each BFF reports its static host set with its epoch (the same report the cutover waits on, 7 step
  4); `publish-release` and `set-site-code enabled` refuse while any BFF names the host statically.

This reverses specified behaviour, not only `main.rs`: D15 ("the tenant comes from the host name in
the BFF's own configuration"), `gwy-1400`, `gwy-1401`, `gwy-3064`, the gateway component's "Resolve
tenant by host", `deploy.jsonc:33` and the compose file. The superseding decision (D24) and the spec
edits are listed and costed in `bff-kernel.md` section 8, step 7.

**Kind-aware origin check (A-F3, B-F2).** `origin_allowed` today compares tenants only
(`routes.rs:245-254`), so `S_t` would be an accepted origin on `M_t`, for `/api` and for `/ws` (which
has no CORS protection at all). Proposed: an origin is accepted on a host only if it is bound to the
same tenant **and the same kind**. The anonymous request token keeps its expiry and nonce and its MAC
becomes `HMAC(secret, "request-token|" + tenant + "|" + origin + "|" + expiry.nonce)` (`token.rs:62-75`
gains the origin), so a token fetched on `S_t` is worthless on `M_t`. Invariants,
each an isolation-suite case: no CORS response header on `M_t` or `P`, ever; from `S_t`, `fetch` and
`new WebSocket` to `M_t` both refused by the server (not only by the browser).

**Host-kind routing.** Every gateway route carries the surfaces it answers on in `bff-kernel.md`'s
edge table (4.3), which places each row on the site plane, the manage plane or both (4.5). Within a
plane a row absent for the host's kind answers 404 (in a development build, which links both tables,
the lookup is keyed by the host's binding kind); a host whose kind the plane does not admit answers
421 (`bff-kernel.md` 4.5 rule 1). The gateway forwards the canonical **host** to the backend in
`x-strata-host`, in a header set built from scratch so no browser copy passes (`bff-kernel.md` 3.2,
3.4 rule 5). The backend resolves kind from its own bindings and does not trust a kind computed from
the BFF's cached directory (B-F4); a stale BFF can then misroute a page, but cannot get a manage
operation admitted from a site host.

**PSL and its gap (B-F8, A-F8).** A new PSL entry reaches visitors only as each browser ships it.
Until then, for those visitors, default site hosts are one site: cookie bombing of other tenants by
`Domain=` cookies, shared renderer processes, shared partitioned storage. Controls:
- tenant code is enabled on a default host only once the entry is in the current stable Chrome,
  Firefox and Safari; until then code needs a verified custom domain;
- `Cross-Origin-Resource-Policy: same-origin` on `/api`, `/_strata/*` and HTML on all hosts;
  `Cross-Origin-Opener-Policy: same-origin` on `M_t` and `P`, `same-origin-allow-popups` on `S_t`
  pages by default (a release may relax it for its own site);
- cookie bombing makes a request fail on header size before the BFF can drop foreign cookies, and
  CloudFront and the ALB refuse an oversize request before any Function or origin code runs, so no
  edge component can trim the `Cookie` header. This is an **accepted availability residual**, owned
  by `isolation-aws.md` 3.6: only visitors with a stale PSL, only B's default host, never a
  credential; B's pages on `M_t` and on a custom domain are unaffected. The BFF reads only its own
  cookie names, per host kind (4.2).

**The gap is permanent for some visitors (B2-F19).** "Current stable" is a release, not the
population: Safari's list ships with the OS, so devices that never update never get the entry, and
for them default site hosts stay one site. Tenants whose code relies on cookies or storage being
private to their site, or that need robustness against cookie bombing, are told to use a custom
domain.

These are browser-enforced and stated as such in `guarantees.md`; none is a server guarantee.

### 4.2 Sessions, surfaces and sign-in

**Three session scopes (B2-F4).** A session row gets `scope: site | account | manage`, its origin,
and for site sessions the parent session (account or manage) it was minted from.

| Scope | Host | Produced by | May do |
|---|---|---|---|
| `site` | `S_t` | redeeming a site code (below) | site-surface operations, capped by the ceiling |
| `account` | `M_t` | any method the tenant's realm allows: password, link, TOTP, OIDC, SAML, a passkey | issue site codes for its own tenant (the consent click); manage the person's **own** credentials and sessions; own subject-rights requests. Never a tenant-admin contract |
| `manage` | `M_t` | a manage passkey only (`isolation-aws.md` 3.3) | everything `account` may, plus the manage surface the role allows |

`account` exists because under `isolation-aws.md` 3.3 a password member never gets a manage session,
yet must hold a principal between authentication and the consent click, change their password, list
and revoke their sessions, add a second factor and request their own export or erasure. Putting
that self-service on `S_t` instead was rejected: tenant script would see the current and new password
as they are typed, and could add or remove factors and revoke sessions with the visitor's rights. On
`M_t` no tenant byte runs, so the account scope's risk is only what a phished realm credential gives,
the bound of `isolation-aws.md` C3-C6 and 3.3: one person's account scope in one tenant, which for a
manage-capable account can do nothing a manage passkey has not confirmed (below).

**Manage-capable accounts (`isolation-aws.md` 3.3, G18).** For an account that holds any manage
capability or any manage passkey, an account session may only issue site codes for its tenant (the
consent click), list its own sessions and revoke its own site and account sessions, and change its
own password and site factors (TOTP, `class: site` passkeys, site recovery codes). Manage recovery
codes, contact addresses, revoking manage sessions, removing manage passkeys, and the person's own
subject export and erasure are manage-session actions with passkey step-up. Otherwise a phished site
password of an owner could regenerate recovery codes, redirect recovery notices or erase the owner.

Account-scope rules, each a generated test: account contracts are tagged `account` (a surface value
admitted for `account` and `manage` sessions, never on a site host); step-up inside the account scope
is by the same method class as the sign-in (current password, a fresh link, TOTP, the IdP); **a
passkey enrolled from an account session is marked `class: site` and never opens a manage session**
(otherwise a phished password could enrol a passkey that then reaches manage); manage passkeys are
enrolled only by a ceremony of `isolation-aws.md` 3.3.

`scope` and `class` are logical fields. They are stored as `isolation-aws.md` 3.3 and 4.5 lay out:
`account` and `manage` sessions in `manage_sessions` with a `scope` column, `site` sessions in
`site_sessions`, `class: manage` passkeys in `manage_passkeys`, `class: site` passkeys in
`site_passkeys`, and site codes (below) in `site_codes`. Nothing moves a row between tables.

Cookies: `__Host-strata_site` on `S_t`, `SameSite=Lax` (decision 4); `__Host-strata_sid` on `M_t` for
both `account` and `manage` (the scope is in the row), `SameSite=Strict`. All host-only, `Secure`,
`HttpOnly`. **A session is accepted only on a host whose kind matches its scope**: the backend treats
a `manage` or `account` session presented with a site host, or a `site` session with a manage host,
as no session (anonymous), and audits it. On a site host the BFF reads only `__Host-strata_site` and
`__Host-strata_pkce_*` and never forwards `__Host-strata_sid`; on a manage host it reads only
`__Host-strata_sid` and the OIDC/SAML binding cookies (B2-F3). With `Lax`, A's page can open B's pages
signed in by top-level navigation (B-F11): every state change on `S_t` stays non-GET except the code
redemption (which is single use and bound, below), and the cross-site leak residual (frame counting,
timing) is accepted and mitigated by COOP on member pages.

**Surfaces.** The backend gate knows five: `site`, `account` and `manage`, defined here, and
`service` and `staff`, defined in `isolation-aws.md` 3.4. The site plane admits `site`; the manage
plane admits `account`, `manage` and `service`; the control plane admits `staff`
(`isolation-aws.md` 4.5). A contract's `surface` is a set: a contract both hosts need, such as
`read-session` or sign-out, lists each surface it serves.

**Where surface is decided (A-F1, A-F2).** A per-contract tag is not enough: one contract
(`/internal/mutate`, `/internal/view`) serves both surfaces today. Surface is decided on three keys,
in the backend:

| Key | Where declared | Default | Checked in |
|---|---|---|---|
| Operation (internal route) | `surface` on the contract in `boundary.jsonc` (decision 5); compiled to a route table | `manage` | New layer of `gate` (`http.rs:1184-1197`), after the access check (today `precheck`, later the generated access table of `bff-kernel.md` 4.2), before `quota` |
| Object type, **per operation** (round 3) | `surface: {read, write}` on the object in the tenant schema (product file), each a set; a plain string sets both | `{read: [manage], write: [manage]}` | `read`: `ops::view` per row source, inside `search::run` and `aggregates::run` before the query is planned (B2-F6), subscription admission. `write`: `ops::mutate` per intent (`ops.rs:302`), covering create, update, delete and transitions |
| View and screen (for `/internal/view`, `/internal/ui`) | `surface` on the view and on the screen, in the spec (`screen-desk` etc.) and in tenant UI manifests | none: explicit by the rule set 1 migration, then required; tools write `manage` (`site-as-data.md` section 2, B2-F9) | `ops::view` (`ops.rs:874`), so the `page` fallback is covered too (A-F7). Bundle time: a `site` view whose row sources include an object type without `site` in its `read` set is refused (`bundle.surface-mismatch`), so a public page cannot be silently empty |
| Subscription selector (round 3 F2) | none: derived from the selector's members | n/a | subscription admission (`ws.rs:288-351`), below |
| Field (personal data) | the existing `personal` declaration on a field (`types.rs:4994-4996`; it names `kind`, `subject`, `searchable`, `:11560-11567`) | n/a | on the site surface, a projection, search hit or aggregate that would include a `personal` field whose subject is not the caller and whose read rule does not admit the public audience (a published byline does), or that reads the membership store, is refused (`wrong_surface`) |

**Search, aggregates and subscriptions (B2-F6).** Today none passes through `ops::view` (section 2).
`/internal/search` and `/internal/aggregate` are `PerObject` rows and subscribe is a `PerSelector`
row. On the site surface `search::run` drops object types whose `read` set excludes `site`, and
personal fields of other principals, from the plan before it runs; `aggregates::run` refuses a named
query that reads such a type or field. A `Selector` names no view and an absent member matches
everything (section 2), so "subscribe only to site views" cannot be built; the rule is per member
instead. On the site surface:

| Selector member | Site rule |
|---|---|
| `objects` | required and non-empty; every type must have `site` in its `read` set. An absent or empty `objects` is refused, so the empty selector ("everything") never reaches a site socket |
| `kinds` | absent, or only record event kinds; any other kind refused |
| `segments`, `units`, `transitions` | must be absent; any value refused (no site tag admits them in this design) |

Admission then runs today's audience check (`admit`, `ws.rs:351`) with the capped principal below, so
the roles it sees are the site's. A site page that wants "this view changed" subscribes to the view's
row-source object types (the SDK derives them from the manifest); notices carry no data, so the page
re-reads the view, which `ops::view` gates again. The router-completeness test expects these three
rows to be `PerObject` / `PerSelector`, never `Fixed(site)`.

**Public reads (round 3; `site-as-data.md` round 3 F1).** Earlier text fixed `publication` to `manage`
and defaulted every object to `manage` for reads as well as writes, so every public page, which reads
`publication`, `post`, `author` and `category` (`tenants/_templates/publication.json:208` and every
view's `"site": {"query": "publication", "single": true}`), read nothing on `S_t`. The rule now:

1. Object surface is per operation: `read` and `write` are separate sets. A site-surface read of an
   object type is admitted only if `site` is in its `read` set; a site-surface write only if `site`
   is in its `write` set. Which rows and fields a reader then sees is decided by the ordinary read
   policies and field read rules, evaluated with the capped roles below, so a site session of an
   editor sees what the public role and the ceiling admit (published posts), not drafts.
2. Platform objects: `publication` is fixed to `{read: [site, manage], write: [manage]}`; the
   membership store (`$members`, `publication.json:156`) and every other `$`-prefixed platform store
   are fixed to `manage` both ways. A tenant schema may not change either (refused at bundle time).
3. Absent `surface` on an object stamped rule set 1 or later means `{read: [manage], write:
   [manage]}` (decision 5). The rule set 1 migration writes `surface` explicitly on every existing
   object type, so the default never decides a stored public page:

| Object types (at rule set 0) | `surface` written by the rule set 1 migration |
|---|---|
| Publication template: `publication` | `{read: [site, manage], write: [manage]}` (fixed, item 2) |
| Publication template: `post`, `author`, `category` | `{read: [site, manage], write: [manage]}` |
| `$members` and other `$` stores | `manage` (fixed) |
| Every object type of the 14 corpus products (`tests/corpus/enterprise`) and any other installed product; `tenants/fieldnotes` and `tenants/tidewater` use the template and define no objects of their own (`tenant.json` names `template`, no `objects`) | `manage` |

The template has no comment object (`publication.json` objects: `publication`, `author`, `category`,
`post`), so no type gets `site` in its `write` set by migration; a tenant that adds comments declares
`{read: [site, manage], write: [site, manage]}` on that type, and the policies decide whose
writes pass. `site-as-data.md` 5.2 adopts this table beside its view and screen rows.

**Screens are never `site` by default (B2-F9).** A screen carries no data, but an untagged product
admin screen that defaulted to `site` would be listed and drawn on `S_t`, relying on audience alone.
`site-as-data.md` section 2 owns the rule for views and screens: stored ones (rule set 0) get
`surface` written explicitly by the rule set 1 migration, whose table (`site-as-data.md` 5.2) tags
the public template views `site` and admin and product views `manage`; from rule set 1 `surface` is
required, and tools write `manage` unless told otherwise.

The surface gate is its own check, **deny by default and fail closed**: every registered internal
route must have a row (`Fixed(surfaces)`, or `PerObject` / `PerView` / `PerSelector`, which defer to
the ops and admission checks);
an unmapped route is refused with `forbidden`, kind `wrong_surface`, audited; a session lookup that
fails refuses. It does not share the quota path, which stays fail-open for availability. A test
walks `router` (`http.rs:1209`) and fails on any route without a row; the table is generated once
contracts carry their backend path (`bff-kernel.md` 4.3 row `backend`, 4.6 item 2), hand-written
with that test until then. Neither `ROUTES` nor `precheck`'s table (which `bff-kernel.md` 4.2
replaces with the generated access table) is the surface control.

Which surface a request is on comes from the host's binding kind, resolved by the backend from
`x-strata-host`; since a session is accepted only on a host of its own kind, the session scope can
never widen it.

**Classification (decision 5).** Contracts default to `manage`; a contract is `site` only by an
explicit entry. Site keeps a visitor's own actions:

| Family | Surface |
|---|---|
| `read-view` on site views; search and aggregates over object types readable on site; `subscribe` with a selector that passes the site rules above; `read-session`; sign-out; release manifest; `/internal/site-sign-in/begin` and `redeem` | site |
| Record writes on object types with `site` in their `write` set, within the ceiling (comments, own profile) | site |
| File upload/sign for member content within quota | site |
| Own inbox: `/internal/inbox/list`, `count`, `read`, `remove`, own only; messages from a template whose surface is `manage` (the default) are left out of site replies | site |
| Own person-level settings: `/internal/settings/set-person` and `/internal/settings/resolve`, for definitions marked `surface: site` only (the template's `reading_width`, `publication.json:191-200`); other definitions are refused on site | site |
| Own credentials (password change, TOTP, `class: site` passkeys, site recovery codes), own site and account sessions list/revoke; for an account that is not manage-capable also own subject-rights requests (export, erasure of oneself; step-up by the sign-in's method class); `/internal/inbox/preferences`; `/internal/segments/mine`; `/internal/site-sign-in/issue` (the consent click); `/internal/mail/subscription` (signed unsubscribe links, no sign-in, CT-827; mailed links are built from the manage binding, 7 step 4.2) | account (on `M_t`; also open to manage sessions). The site links to `M_t/account` (B2-F5) |
| For a manage-capable account: manage recovery codes, contact addresses, manage-session revocation, manage-passkey removal, own subject export and erasure (passkey step-up) | manage (`isolation-aws.md` 3.3) |
| `/internal/feed/status` (needs the setting-read permission, `projections.rs:225-234`; not a visitor's own route); `/internal/inbox/send`, `templates`; the other `settings/*`, `segments/*`, `mail/*` routes | manage |
| Desk, settings, Lab, reports views; any write to platform objects; members, roles, invitations; schema, products; domains; releases; safe mode; webhooks; mail sending; ledger operations; automation; operations invoke; manage passkeys; recovery of manage credentials; manage step-up | manage |
| `/webhooks/inbound/:endpoint`, `/token`, `/introspect`, `/keys`, `/.well-known/jwks.json`, `/scim/v2/*` | service (machine callers, defined in `isolation-aws.md` 3.4): answered on the manage host only, never on `S_t` |
| Staff confirmations, platform hold, reads under a tenant grant | staff (`isolation-aws.md` 3.4): control plane only |
| `/api/dev/:action` | development only; manage |

A generated test fails if any contract with an admin `requires`, a `stepUp`, or a mail side effect
is tagged `site` (B-F13, B-F15); subject-rights requests call `require_fresh` (section 2), so they
could never be `site` (B2-F5). The tagging is reviewed, not proved.

**Site role ceiling: capped roles, resolved in one place (B-F3, B2-F3, B2-F15, round 3 F1).**
Authorization is not a capability list a request carries: roles are recomputed from `(tenant,
principal)` by `roles_of` at every decision point, and the built-in owner short-circuits every
permission check (section 2). Intersecting capabilities at the gate would leave `has_role(owner)` in
read rules, the owner short-circuit in `holds_any` / `holds_policy_power`, `ws::admit`, `is_owner`
and the audience class keys untouched, so an owner browsing `S_t` would keep owner powers on every
site-readable or site-writable type. The ceiling is therefore a cap on **roles**, applied where roles
are resolved:

- `Principal` (`types.rs:5422-5429`, generated from the spec, mirrored by Lean's `Principal` and the
  FFI codec, `lean-kernel-ffi/src/codec.rs:146-153`) gains a variant `site(id)`. The backend builds
  `Principal::Site(id)` for every request carrying a site session, and `Anonymous` for one carrying
  none; a site host accepts no other session (above), so no other principal reaches the site
  surface.
- `roles_of(tenant, Site(id))` is `{public} ∪ (assigned_roles(id) ∩ ceiling.roles(tenant))`, and
  never contains `owner`: the bundle check refuses `owner` in a ceiling, and the function removes it
  regardless. Lean's `rolesOf` gets the same clause and a theorem, `owner ∉ rolesOf t (site p)`.
- Identity is unchanged: the `principal` value in expressions (`expr.rs:331-336`), `$created_by`
  stamping and `DataSubject::creator` comparisons treat `site(id)` as `id`, so own comments and own
  profile work. Adding the variant makes every exhaustive `match` on `Principal` fail to compile
  until it handles `site`; a test lists every wildcard arm on `Principal` in `crates/` and fails on
  any arm not reviewed for `site` (a wildcard that grants would fail open).
- Because every check calls `roles_of`, the cap reaches policies, field read rules, `has_role`, the
  owner short-circuit, `ws::admit` (`ws.rs:351`), `is_owner` (`subject_rights.rs:340-342`), the
  owner tests in `dev.rs`, `erasure.rs`, `files/upload.rs`, `service`, `worker` and `precheck`, and
  audience class keys (`audience.rs:20-48`): a capped principal is in a different audience class
  from the same person on `M_t`, so no cached reply crosses surfaces.

The ceiling is part of the tenant schema, so both kernels see it and a change rides the schema
notice. It is set on `M_t` by a manage contract `set-site-ceiling` (owner, 15-minute step-up):

```json
"site_ceiling": {
  "roles": [],                                    // roles a site principal keeps; never "owner"
  "edit": [ { "role": "editor", "object": "post" } ],
  "writes_per_minute": 30                         // per site session, all edit pairs together
}
```

Default (absent, and what the rule set 1 migration writes): `{"roles": [], "edit": [],
"writes_per_minute": 30}`: a signed-in principal holds only `public` plus what policies grant to any
signed-in principal (the template has no "member" role, section 2). An `edit` pair keeps that role in
`roles_of` and makes `ops::mutate` admit that role's writes on the site surface only on the listed
object type, which must have `site` in its `write` set; the role's reads come along (an editor
editing in place sees drafts on `S_t`, which is tenant content). An owner who wants in-place editing
must hold the listed role as well; ownership itself never crosses. The rate is per site session,
because a per-intent bound is defeated by a loop of single intents. Bulk writes (more than one record
per intent), deletes, and reads that hit the personal-data rule above are `manage` regardless. So
code an editor slips in, a compromised third-party script, or an A5 stored XSS acts with at most the
public-plus-signed-in rights of whoever is browsing, or the opted-in editing rights at the rate
limit. The renderer does not keep content inert on a site with code (tenant code renders content);
the capped roles are what bound it.

Generated tests: on a site host, an owner's site session fails every owner-only check in the
contract list, every `has_role(owner)` read rule, subscription admission for an owner-only selector
and `is_owner`; an editor's site session sees no draft post through `read-view`, search, aggregate or
subscribe unless an `edit` pair names `editor`.

**Redirect sign-in (redesigned after B-F1).** Passwords, passkeys, OIDC and SAML happen only on
`M_t`. The protection is that **tenant script never observes the code, and never chooses the
verifier**; the verifier is the second line. That protection holds only on a host whose TLS the
platform alone terminates; see "What is guaranteed per host type" below.

1. **Begin at `S_t`.** A site link to `S_t/_strata/sign-in?next=/members`. The BFF draws a 256-bit
   verifier, calls `/internal/site-sign-in/begin {challenge: SHA-256(verifier), next}`; the backend
   refuses if the host's binding is not `verified` or has `signin: off` (4.10), and otherwise returns
   a **sealed attempt** `AEAD(k_attempt, {tenant, site origin, challenge, next, exp: now+300 s})`. No
   row is stored, so an unauthenticated GET creates no server state (B2-F13); single use is enforced on
   the code, not the attempt. The BFF sets `__Host-strata_pkce_<c>=<verifier>`, where `<c>` is the
   first 8 hex digits of the challenge (`HttpOnly; Secure; SameSite=Lax; Max-Age=300`), so two tabs
   signing in at once keep separate verifiers (round 3 F14); it keeps at most 4 such cookies, expiring
   the oldest, and answers a bodyless 303 to
   `M_t/sign-in?attempt=<sealed>`. The challenge never travels in clear, and `M_t` accepts only
   sealed attempts it can open, so a flow cannot be started in a browser with a verifier the attacker
   knows. `k_attempt` is shared by the site-plane and manage-plane backends for this purpose only
   (`isolation-aws.md` 4.5 owns where it lives).
2. **Sign in on `M_t`, then consent.** The `Strict` cookie is absent on this cross-site arrival
   (B-F9), so the `M_t` page reads its session (account or manage scope) same-origin after load; if
   there is none, the person signs in with any realm method and gets an **account** session (manage
   only with a manage passkey). Manage sign-in on `M_t` is identifier-first with uniform decoy
   credential ids (`isolation-aws.md` 3.7); discoverable sign-in remains for `class: site` passkeys.
   The page then shows "Continue to <site host> as <name>", and for a
   custom domain adds "a site run by <tenant name>; it can act as you on that site". The button
   enables only after the `M_t` document has been visible for 500 ms and has received a fresh
   `pointerdown`/`pointerup` pair (or key press) inside it, and the code is issued only on that
   activation. This makes minting require a deliberate interaction on `M_t`; it does not make it
   immune to every trick (B2-F12: a double-click that opens `M_t` under the cursor between the clicks
   is defeated by the delay). OIDC redirect URIs and SAML ACS are `M_t` addresses.
3. **Issue.** On the click, `M_t` calls `/internal/site-sign-in/issue {attempt}`. The backend opens
   the sealed attempt and refuses it unless `attempt.tenant` is `M_t`'s tenant (one `k_attempt`
   serves every tenant, `isolation-aws.md` 4.5), it has not expired, and its origin is one of the
   tenant's current site bindings. It then mints a site code (256 bits, 60 s) and stores one
   `site_codes` row (below), and `M_t` 303s to `S_t/_strata/session?code=<code>`, where the `S_t`
   origin comes from the attempt, never from a URL parameter.
4. **Redeem at `S_t`.** The BFF cannot tell which attempt a code belongs to, so it posts `{code,
   verifiers}`, the verifiers of every `__Host-strata_pkce_*` cookie (at most 4), to
   `/internal/site-sign-in/redeem`. The backend marks
   the code spent **before** checking anything else (first presentation burns it, whatever the
   outcome), then checks that `code.tenant` is the host's tenant, that one verifier hashes to the
   challenge, the origin, expiry, and that the host is still `verified` with sign-in on, creates the
   site session, and the BFF sets `__Host-strata_site`, clears the matching PKCE cookie and 303s to
   the row's `next`.

The site code row, one field list for this document and `isolation-aws.md` 4.5's `site_codes`:

| Field | Value |
|---|---|
| `code_hash` | SHA-256 of the code; primary key |
| `tenant` | from the attempt; checked equal to the host's tenant at redeem |
| `origin` | site origin from the attempt |
| `challenge` | from the attempt |
| `next` | from the attempt, already checked by `safe_path` at begin |
| `principal`, `parent_session` | the consenting person and the account or manage session that issued it |
| `auth_time`, `factors` | of the parent session, copied to the site session |
| `expires` | issue time + 60 s |
| `spent` | set at first presentation, before any other check |

Contracts (all new; quotas are starting values):

| Contract | Surface | Input | Reply | Errors | Quota |
|---|---|---|---|---|---|
| `site-sign-in-begin` (`/internal/site-sign-in/begin`) | site, anonymous | `{challenge: base64url 32 bytes, next: path ≤ 2,048 bytes}`; host from `x-strata-host` | `{attempt}` | `invalid` (challenge or `next` malformed, `next` fails `safe_path`); `unavailable`, kind `signin_off` (unverified or `signin: off`) | 20/min per source, 1,200/min per tenant |
| `site-sign-in-issue` (`/internal/site-sign-in/issue`) | account | `{attempt}`, with an account or manage session | `{redirect}` (the `S_t/_strata/session?code=` URL) | `invalid`, kind `attempt_rejected` (cannot open, expired, other tenant, origin not bound); `forbidden` (no session) | 30/min per session |
| `site-sign-in-redeem` (`/internal/site-sign-in/redeem`) | site, anonymous | `{code, verifiers: [≤ 4]}` | `{session, next, expires_at, matched}` (the BFF turns `session` into the cookie; `matched` is the 8-hex suffix of the cookie to clear) | `invalid`, kind `code_rejected`, one kind for spent, expired, unknown, wrong tenant, wrong origin and bad verifier, so the reply is no oracle; `unavailable`, kind `signin_off` | 20/min per source |

**What is guaranteed per host type (B2-F1).** The code travels in the URL of a 303 to the site
host. Whoever answers that host receives it.

| Host type | Who terminates TLS | Non-observability of the code | What a site session there is worth to an attacker |
|---|---|---|---|
| `M_t` | platform only | n/a (the code is issued here) | n/a |
| Default site host `<t>.strata-sites.example` | platform only (platform DNS, platform certificate, PSL-listed domain) | **Holds**, against tenant script, given the requirements below | Site surface, capped by the ceiling |
| Custom domain, against A1 (the tenant controls its DNS) | whoever DNS points at, which A1 decides, possibly per resolver | **None.** A1 can serve its own `/_strata/*`, send visitors to the real `M_t` with an attempt it began itself, receive the code and redeem it with its own verifier, and hold the site session server-side for its lifetime | The same site-surface capped session tenant code already exercises in the visitor's browser, but held after the page closes. Own-tenant only; no account or manage power (subject rights are on `M_t`, B2-F5) |
| Custom domain, against A6 (a hijacker of a lapsed or dangling domain) | the hijacker, once DNS moves | None while DNS points at the hijacker | Bounded in time by continuous re-verification (4.10): on failure begin and redeem are refused for that host |

Rejected: redeeming the code on a platform-terminated host for custom domains (a `/_strata/` host
under `strata-sites.example`). The session must end up as a cookie on the custom domain, and any
token that carries it there passes through whoever answers the custom domain, so the move only adds a
hop. Also rejected for now: binding the site session to the TLS endpoint or a device key; Device
Bound Session Credentials would bound the server-side replay but are not in every browser.
Mitigations that do hold: the consent screen names the custom domain and its tenant; members see and
revoke every site session from `M_t/account`; the platform states to members (in the realm's sign-in
copy) that a custom-domain site is run by the tenant.

Non-observability requirements, each an isolation-suite case with a hostile release:
- every outcome of `/_strata/session` (success, expired, spent, bad verifier, malformed, backend
  down) is a bodyless 303: to `next` (checked with `safe_path`, `routes.rs:149-157`) or to
  `/_strata/sign-in-failed` without the code; no document whose URL holds the code ever commits on
  `S_t`; `Cache-Control: no-store` on every `/_strata/*` response;
- no tenant reporting: the release `csp` block rejects `report-uri`, `report-to`; the platform never
  sends `NEL`, `Report-To` or `Reporting-Endpoints` on `S_t`; edge access logs drop the query of
  `/_strata/session` (`isolation-aws.md`);
- no service worker over `/_strata/`: tenant bytes are only under `/_t/` (a worker's maximum scope is
  its script's directory), `Service-Worker-Allowed` is never sent, and the BFF refuses any request
  carrying `Service-Worker: script` outside `/_t/`; after the CDN move tenant bytes are not on `S_t`
  at all;
- the suite drives `M_t/sign-in` with a forged attempt, then tries to read the code through error
  pages, `history`, the Navigation API, `performance.getEntriesByType('navigation')`, CSP reports and a
  service worker registration.

**Residual: login CSRF on the tenant's own site.** Tenant script can set a `__Host-strata_pkce_*`
cookie it chose (script may set a non-`HttpOnly` `__Host-` cookie, or evict the `HttpOnly` one by
jar overflow) and present a code the attacker obtained in its own browser, signing the visitor into
the attacker's account on `S_t`. This needs no platform secret, reaches nothing outside the tenant's
own site, and gives tenant code nothing it lacks (it already controls the page). Accepted and stated.

Sign-out on `S_t` ends the site session only; revoking an account or manage session revokes the site
sessions minted from it; `M_t/account` lists and revokes each.

Alternatives rejected: a shared `Domain=` session cookie (gives every site the session); silent
iframe or `postMessage` hand-off (needs `M_t` frameable, broken by cookie partitioning);
fragment-carried token (readable by tenant script before anything else runs). Today's `/login`
fragment pattern is safe for OIDC because of the `HttpOnly` binding cookie (`oidc/mod.rs:177-196`);
it moves to `M_t` because same-origin script reads typed passwords and SAML attributes.

### 4.3 What `S_t` serves

With `code: enabled` the BFF at a site host:

- serves `GET /` and page paths with an HTML shell from the current release: the release's `index`
  template (decision 2) or the platform shell with the release's styles and modules appended; the
  bootstrap JSON (`routes.rs:2439-2475`) carries a site-scoped session view and a site request token
  only. Every shell: `Cache-Control: private, no-store` (B-F19);
- serves release assets under `/_t/r/<release>/<path>` (4.13); `/_strata/sdk.<hash>.js`,
  `/_strata/sign-in`, `/_strata/session`, `/_strata/release`, `/_strata/preview` (the definition
  preview hand-off, `site-as-data.md` 8.2); `/api/*` and `/ws` for site rows; `/assets/*` (the
  platform runtime) when `runtime: platform`; `/media/*`;
- serves `/files/...` (member uploads, a site-surface feature) with today's `default-src 'none';
  sandbox` CSP, `nosniff` and CORP `same-origin` (`routes.rs:2620-2622`) until `isolation-aws.md`
  moves user files to their own domain (B2-F18);
- answers 404 for every manage, account and service route, except `/login`, which 303s to
  `/_strata/sign-in`. The list is not restated here: it is the reserved-on-`S_t` projection of the
  route table that `site-as-data.md` 5.2 owns (generated from `bff-kernel.md`'s edge table), which
  includes `/account` (the account scope, 4.2);
- refuses cross-site non-navigation requests to `/api`, `/ws`, `/_strata/*` before any charge
  (`Sec-Fetch-Site: cross-site` with `Sec-Fetch-Mode` other than `navigate`); refuses, on **every**
  page of every site host (code-free ones included), a cross-site request with `Sec-Fetch-Dest`
  `iframe`, `frame`, `embed` or `object` when the release declares no `frame_ancestors` (the
  default, and always on code-free hosts). A frame navigation carries no `Origin` and `Referer` may
  be stripped, so the BFF cannot tell a declared ancestor from any other site (round 3 F7): when
  `frame_ancestors` is non-empty it serves such a request the shell without the view model (no
  backend read) and leaves the decision to CSP `frame-ancestors`. It answers cross-site
  `Sec-Purpose: prefetch` with the static shell; and serves any other
  cross-site navigation the shell without the embedded view model (4.8). Filters, not guarantees.

**Invariant (B-F17, B2-F7).** No response on `S_t` has a JavaScript `Content-Type` except
`/assets/*.js` (platform build, no tenant or member bytes), `/_strata/sdk.*.js` and release JS under
`/_t/r/`; every response carries `nosniff`; no platform route on `S_t` answers with a redirect to an
arbitrary same-origin path, nor with attacker-influenced text under a script type. This invariant is
the real control: CSP paths are ignored after a redirect, so the CSP below narrows sources but the
type invariant is what keeps `'self'` from admitting member bytes as script. It is an isolation-suite
case over every route.

CSP on `S_t` with code is built by the platform from the release's declared needs, the runtime mode
and the deployment's asset base (trailing slashes matter: a source without one matches only that
exact path):

```
default-src 'self'; script-src 'self' <asset base>/ <declared https origins>;
style-src 'self' <asset base>/ 'unsafe-inline'?; img-src 'self' <asset base>/ data: <declared>;
connect-src 'self' <declared>; font-src <asset base>/ <declared>; frame-src <declared>;
worker-src https://<S_t>/assets/ blob: (platform) | blob: (none); object-src 'none'; base-uri 'self';
form-action 'self'; frame-ancestors <declared or 'none'>
```

`'self'` in `script-src` admits `/assets/` (the runtime) and `/_strata/sdk.*.js`. With
`runtime: none`, `/assets/` is not served at all, so `'self'` then covers only the SDK and release
files while the base is same-origin. `worker-src` names only the runtime's path and `blob:`, never
the asset base, because workers must be same-origin and tenant workers start from `blob:` URLs
(4.13).

Declared origins are owner-declared `https://` hosts, at most one wildcard label, never a platform
domain; each is shown in the release diff on `M_t`; subresource integrity is optional per origin
(decision 7). `report-uri`/`report-to` are never emitted. `require-trusted-types-for` is the tenant's
opt-in; when on, the runtime's `strata-worker` policy (`trusted-urls.js`) is always listed. `S_t` without code keeps today's CSP verbatim (`routes.rs:2610`).

**CSP on `M_t` (round 3 F12).** Today's policy (`routes.rs:2610`), unchanged, until widgets ship
(step 11); then the same policy plus `frame-src https://*.strata-widgets.example` (4.5). Without it
`frame-src` falls back to `default-src 'self'` and every widget iframe is blocked. `isolation-aws.md`'s
`cf-manage` response headers policy must carry the same addition at step 11 (owed item, section 9).

### 4.4 The client SDK and runtime modes

Tenant code reaches data through the same API and WebSocket as the platform kernel. The SDK is a
platform-built, hash-named ES module generated from the specification:

```js
import { strata } from '/_strata/sdk.3f9c....js';
const s = await strata.connect();                 // bootstrap or GET /api/session
const posts = await s.view('front-page', { page: 1 });
s.on('notice', (n) => ...);
await s.write('create-comment', { post, body });  // x-csrf-token, idempotency-key
s.asset('logo.woff2');                            // URL from the manifest and asset base (4.13)
s.on('release', ({ release }) => ...);
```

It adds no authority. Modes (decision 8): `runtime: "platform"` (default) keeps the platform kernel
and renderer drawing the data-driven site, tenant code adding through the SDK; `runtime: "none"` for
fully custom sites. On a page with any tenant code, platform DOM-safety claims (fe-024..fe-026, the
XSS fuzz) do not hold, and with `platform` the browser-kernel theorems describe the relation
`Allowed`, not what the person sees. The model itself says the relation is not trusted to match the
JavaScript (`lean/Strata/Browser/Types.lean:14-15`, B-F12); beyond that, tenant modules run on the
same main thread as the platform runtime, so they can wrap `Worker` and `postMessage` before the
runtime calls them and rewrite the DOM after it renders, which no browser-kernel theorem models. Security on such
pages rests on the server and the origin boundary only.

### 4.5 Widgets on platform pages

A tenant widget on `M_t` gets the D-FE-14 sandbox: `<iframe sandbox="allow-scripts">` (opaque
origin) whose document comes from `W` with
`default-src 'none'; script-src 'sha256-<runner>' 'wasm-unsafe-eval'; worker-src blob:`. The runner
creates the dedicated worker from a `blob:` URL (an opaque origin cannot start an http(s) worker),
runs the module with fuel and memory caps and exposes no timer imports (timers are absent because the
Wasm module is not given them; CSP cannot remove them). The kernel identifies each widget by its
transferred `MessagePort`, not by `event.origin`, which is `"null"` for every sandboxed frame
(B-F10). Output is a UI tree rendered through the renderer `Dom.lean` models, so fe-024..fe-026 keep
holding on `M_t`. A site's JS is never loaded on `M_t`.

### 4.6 Releases as manifests

```json
{
  "release": "sha256:9b1e...",            // hash of the canonical form minus this field
  "parent": "sha256:41d0...",
  "runtime": "platform",
  "index": "index.html",                  // optional; a path in files
  "styles": ["site.css"], "modules": ["app.js"],
  "files": {
    "site.css":   { "sha256": "aa01...", "type": "text/css", "bytes": 18234 },
    "app.js":     { "sha256": "bb02...", "type": "text/javascript", "bytes": 90412 },
    "logo.woff2": { "sha256": "cc03...", "type": "font/woff2", "bytes": 30110 },
    "index.html": { "sha256": "dd04...", "type": "text/html", "bytes": 2100 }
  },
  "csp": { "script": [ { "origin": "https://cdn.example", "sri": ["sha384-..."] } ],
           "connect": ["https://plausible.io"], "img": [], "font": [], "frame": [], "frame_ancestors": [] },
  "reload": { "css": "live", "js": "prompt" },
  "published_by": "p-17", "published_at": 1764300000000, "note": "spring redesign"
}
```

Files are addressed by **release-relative path plus hash**, never by URL (4.13). Storage: release
bytes are content-addressed, on one host under `<root>/tenant-<id>/release/<2>/<sha256>` (discipline
of `files/storage.rs:1-14`), on AWS under `releases/cas/<label>/<2>/<sha256>` in the content account
(`isolation-aws.md` 4.4, 4.5); never through the file delivery path (`deliver.rs` forces `sandbox`,
right for user files, wrong for scripts).

Publish checks (none interprets code): hashes match; types from a fixed list (`text/css`,
`text/javascript`, `application/json`, `font/woff2`, `image/png|jpeg|webp|avif`, `image/svg+xml` as
image only, `text/html` for `index` only); UTF-8 for text; sizes within quota; CSP declarations valid
and free of reporting directives. An `index` template is served as-is with exactly two literal
substitutions: `<!--strata:bootstrap-->` (as `page` does today, `routes.rs:2439-2475`) and the token
`%STRATA_ASSETS%`, replaced by the release's asset base. No template language. Today's substitution
escapes only `<` and replaces every occurrence (section 2), safe in the platform's own `index.html`
where the marker sits in body context, but a tenant template could put it inside an attribute, where
the JSON's `"` ends the attribute and member strings become attributes such as `onfocus=` (B2-F14).
So at publish an HTML tokenizer (not code execution) requires the marker exactly once, as a comment
in head or body element context, and `%STRATA_ASSETS%` only inside `src`/`href` attribute values;
and the JSON is escaped for `<`, `>`, `&`, `"` and `'` as `\u00xx`, for the platform shell too.

Upload (B-F18, B2-F17): `start-release-upload` (manage only) returns one upload target per file,
fixed to the release store: a presigned S3 PUT with `x-amz-checksum-sha256` on AWS
(`isolation-aws.md` 4.5, so tenant bytes never pass through platform memory), a BFF-streamed PUT to
the same content-addressed store in a single-host deployment. The store kind is fixed by the target,
never by the file upload contracts. Then `publish-release { manifest }` checks each object's size,
checksum and type (`HeadObject` on AWS) and commits the manifest and moves the pointer in one intent.
Publish writes each file's path object for the CDN seam (4.13).

Shapes (round 3 F15). `start-release-upload { files: [{path, sha256, type, bytes}] }` replies:

```json
{ "upload": "up-7f3a...", "expires_at": 1764300900000,
  "targets": [ { "path": "app.js", "sha256": "bb02...", "method": "PUT",
                 "url": "https://<release bucket presigned URL>",
                 "headers": { "x-amz-checksum-sha256": "<base64>", "content-type": "text/javascript" } } ] }
```

On a single host `url` is `https://<M_t>/api/releases/uploads/<upload>/<sha256>`, a manage-surface
BFF route that streams the body (capped at the file's declared `bytes` and the per-file limit, 4.8)
to `/internal/releases/put`, which writes the content-addressed path and checks the hash; the
target never names another store. Files already in the store are returned with no `url`.

A release is stored as a tenant document of kind `release`, keyed by its hash, holding the manifest
and `{state: pending | ready | blocked, approvals: [principal], published_by, published_at}`; the
tenant's single document of kind `site-code` holds `{current, previous, code: enabled | safe | none,
two_owner: bool}`. `publish-release` writes the `release` document and moves `site-code.current` in
one intent (`pending` instead when two owners are required, 4.7). Both are small documents in the
tenant's store, beside the host documents (`backend/src/hosts.rs:6-7`); they are not kernel
records, so no product schema sees them.

### 4.7 Permission, audit, rollback, safe mode, platform hold

- **Capability `site-code-publish`**, owner role only, not grantable (spec constraint at bundle time).
  `publish-release`, `rollback-release`, `set-site-code` (`enabled | safe | none`) require it, a
  15-minute step-up (`boundary.jsonc:271`, `stepup.rs:44-70`) and the manage surface. No second
  approval by default; an optional per-tenant setting "require two owners" makes a publish pending
  until a second owner approves (decision 1). Turning that setting off is itself a two-owner action,
  and every owner is notified when it is requested, so a compromised owner session (A3) cannot
  disable it and publish alone (B2-F16).
- **Publish by the platform job principal (seeding only).** The seed pipeline (`seeding.md` 2.6),
  not a person, may publish a release as `Principal::PlatformJob` (the name `seeding.md` 2.6 and
  `site-as-data.md` 8.2 use; distinct from `Principal::System`, constructible only by the install
  module and the `site-as-data.md` 3.5 job) for a tenant whose directory row is still
  `provisioning`: no owner has signed in, no host is bound and no visitor can be served. It is not an
  owner publish, so decision 1 (step-up, the two-owner setting) does not apply to it; it has no
  session, and it is refused once the tenant is `active`. That reading of decision 1 is for the owner
  to confirm (`seeding.md` open question 11). It still writes the audit entry and sends the owner
  notice below. It only records the release and moves the pointer: the seed's `host` steps bind hosts
  after `finish_provisioning` with `code: none`, and code goes live on a host only through an owner's
  `set-site-code enabled`, with step-up and every enablement precondition below. No contract
  reachable from a browser can act as that principal.
- **Owner acknowledgement of a seeded release (decision 7).** The first `set-site-code enabled` on a
  release published by `PlatformJob` shows its whole manifest (declared third-party origins, `index`
  templates, file list) as a diff from an empty release and requires the owner to acknowledge it
  under the same step-up; the acknowledgement is recorded in the audit entry. No seeded release runs
  on a host before an owner has seen what decision 7 says a release diff shows.
- **Enablement preconditions**, checked by both `publish-release` and `set-site-code enabled` (B2-F3):
  the host is `kind: site`, `verified`, not held; `now - kind_since` exceeds the largest `max_stale_ms`
  any BFF instance has reported in the last 24 hours (round 3 F6); every BFF instance has reported
  the current epoch and none names the host in a static map (4.1); and no live session, outstanding
  link, invitation or passkey is bound to the host's origin with a manage or account scope.

  Why the wait is the reported value and not a constant: `max_stale_ms` is `max_age_ms * 10` and
  `STRATA_HOSTS_MAX_AGE_SECS` sets `max_age_ms` (section 2), so a BFF configured at 120 s believes an
  old binding for 1,200 s. A BFF partitioned from the backend never reports, so the epoch report
  cannot tell it from a dead one; but a BFF does not believe a list older than its `max_stale_ms`
  (`bff/src/hosts.rs:9-11`), so once that much time has passed after the flip, every instance either
  has the new binding or serves the host from no list at all. Outside development a BFF refuses to
  start with `max_stale_ms` above 600 s, so the wait is at most 600 s there; development may shorten
  it (4.14).

  The BFF report (`/internal/platform/bff-report`, service surface, sent with every host refresh):
  `{instance, started_at, epochs: {tenant: epoch}, static_hosts: [host], max_stale_ms, at}`. The
  backend keeps the last report per instance; an instance silent for longer than its own
  `max_stale_ms` drops out of "every instance" (it can no longer be serving from its old list), and
  its last `max_stale_ms` still counts towards the 24-hour maximum.

  Epoch storage: bindings stay one document per host (section 2). A new tenant-level document of
  kind `host-epoch` holds `{epoch, hold}`; every binding change writes the host documents with the
  new epoch and then the `host-epoch` document, and the directory the BFF fetches returns each
  binding with the tenant's `host-epoch`. Whether `doc_put` can write several documents atomically is
  not verified; with writes in that order and the directory reading `host-epoch` before the host
  documents, a directory that reports the new epoch also holds every changed host document, given
  that each `doc_put` is visible before the next starts (not verified).
- **Always on publish:** step-up, an audit entry via `change_audit` with old and new release hash
  (`change_audit.rs:1-12`) in the tamper-evident chain (`audit_log.rs:1-10`), a notice by mail and on
  `M_t` to every owner, and a one-click rollback link on `M_t` (never in the mail: mailed links carry
  no authority).
- **Rollback** moves the pointer to any retained, unblocked release. One intent, one `release`
  notice.
- **Safe mode** serves `S_t` with the platform shell and today's CSP and no tenant files. `M_t` never
  runs tenant code, so a broken site always has a working admin.
- **Platform hold** (operational tool, not a phishing control, decision 3): staff on `P`, through the
  `staff` surface of the control plane (`isolation-aws.md` 3.4), set `hold: {reason, by, at}` **on
  the tenant**, copied into every binding the BFF sees, which serves
  safe mode on every site host and which no owner contract clears (B-F6). While held, `bind-domain`,
  `set-site-code enabled` and `publish-release` are refused, so binding a fresh custom domain does not
  escape it (B2-F11). Staff may mark a release `blocked`, which rollback refuses and the asset origin
  answers 410. On hold the backend pushes an invalidation to every BFF (no waiting for the 60 s list
  refresh), purges the CDN paths `/_t/r/<release>/*` once there is a CDN, and `S_t` sends
  `Clear-Site-Data: "cache", "storage"` on its next responses. Audited in the tenant's and the
  platform's chains, reason shown on `M_t`.

### 4.8 Quotas and capacity

| Allowance | Starting value |
|---|---|
| Bytes per release / files / single file | 10 MiB / 500 / 2 MiB JS, 5 MiB fonts and images |
| Retained releases | 50; 200 MiB per tenant, and an aggregate per owning account across its tenants, tied to plan (B-F20) |
| Publishes | 30 per hour per tenant |
| Sockets and requests | see below |

Per-tenant caps keyed on the *target* tenant would let A1 aim its visitors at B (B-F5). Instead:
cross-site non-navigation requests are dropped before charging (4.3); a request whose `Origin` names
another tenant is charged to that initiating tenant; the per-tenant number is a **fair-share floor
under contention** (when the global connection pool, `server.rs:222-273`, is near full, tenants over
their share are refused first), not a ceiling applied when there is room; and an aggregate across all
tenants of one owning account bounds A1's sybil tenants.

**Reads (B2-F8).** The read budget is the remaining lever: every page runs the `page` fallback, which
reads a view model (`routes.rs:2366-2389`) charged to the host tenant's per-minute quota, refused
`throttled` past it (`query_budget.rs:1-14`), and navigations pass the Fetch Metadata filter and carry
no `Origin`, so they cannot be charged to an initiator. Controls:
- **Navigations that cost nothing.** Cross-site framing of any site page is refused when the release
  declares no `frame_ancestors` and gets the shell without the view model otherwise (4.3),
  cross-site prefetches get the static shell, and every
  other cross-site navigation (`Sec-Fetch-Site: cross-site`, `Sec-Fetch-Mode: navigate`) gets the
  shell without the embedded view model; the page then reads its data same-origin after load. A
  hidden frame or prefetch farm on A's site then costs B no backend read. Popups still load fully,
  but each needs a user activation on A's page.
- **Budget pools and the anonymous reply cache are `site-as-data.md` 3.7's.** The tenant's budget is
  split into a manage reserve, a site signed-in pool and a site anonymous pool with a per-source
  share, and an anonymous read that hits the reply cache charges nothing. So an attack on B's site
  never throttles B's desk, and same-origin reads that A's popups cause on B's ordinary pages are
  cache hits. The residual (many sources draining B's anonymous pool) and its control (edge rate
  rules) are stated there.
- The per-source page rate (600/min) stays, but its classifier changes (round 3 F9):
  `is_page_or_view` counts every GET outside nine prefixes (`routes.rs:2503-2520`), so each
  `/_t/r/...` asset and `/_strata/sdk.*.js` would count as a page and a 500-file release behind a
  shared NAT would exhaust it. `/_t/` and `/_strata/sdk.` (static, immutable) join the exempt
  prefixes; `/_strata/sign-in`, `/_strata/session`, `/_strata/release` and `/_strata/preview` stay
  rated.
  The `rated` column of `site-as-data.md` 5.2 carries this.

### 4.9 Live reload and release telemetry

`publish-release` emits a notice of kind `release` with the hash only. This document owns that notice
kind (`site-as-data.md` 8.1 lists it, as `Notice::Release { hash }`, beside the schema and interface
notices it owns); it rides the same `Notice` path
(`substrate/src/subscribe.rs`) to site sockets of the tenant (B2-F17). CSS: the
SDK or kernel fetches `/_strata/release`, inserts the new stylesheet, waits for `load`, removes the
old. JS: `reload.js` is `prompt` (default), `next-navigation` or `immediate`.

Per-release error rates on `M_t` are **new work** (A-F6, B-F16): today `diag` is development only
(`ws.rs:462-483`). Proposed: a production intake on site sockets, rate limited per source and per
tenant, size capped, attributed to the release hash, shown on `M_t` as inert text labelled
"client-reported, forgeable". It informs a rollback; it never triggers one.

### 4.10 Custom domains

Custom domains bind as `kind: site` only; `M_t` is always on the platform's domain. Binding follows
`bind-domain` (owner, step-up) plus a TXT ownership token and certificate issuance
(`rec-domain-binding`, `boundary.jsonc:3008`). HSTS on a custom domain omits `includeSubDomains` and
`preload` unless the owner asks (THR-252, `requirements.jsonc:525`); today's BFF sends
`includeSubDomains` whenever any origin is https (`routes.rs:2611-2619`), which becomes per host.

**Continuous re-verification (B2-F1).** Every 5 minutes the control plane re-checks each custom
domain: the TXT ownership token, that the name resolves (CNAME or alias) to the platform's site
target, and the certificate state. On any failure the binding gets `verified: false`, which sets
`code: none` and `signin: off`: `/_strata/sign-in` begin and redeem are refused for that host (4.2),
and its live site sessions are suspended until the domain re-verifies. Suspension changes no
session row: the session lookup reads the binding of the session's origin and treats the session as
none (anonymous, audited) while that binding is `verified: false`, so re-verification resumes the
sessions with no write and revocation from `M_t/account` still works meanwhile. This bounds A6 to one check
interval plus the 60 s code lifetime. It proves nothing against A1, who can answer the platform's
resolvers differently from its visitors' (4.2, per host type). Members learn a custom domain is run
by its tenant from the consent screen.

### 4.11 Platform staff

Staff never hold a session on any `S_t` or `M_t`: a staff realm separate from tenant accounts,
sessions only on `P`, staff actions only through the `staff` surface of the control plane
(`isolation-aws.md` 3.4), audited in the tenant's and the platform's chains. `P`'s registrable
domain, AWS account and sign-in are `isolation-aws.md`'s; this document requires only that `P` is
same-site with no `S_t` and no `M_t`. There is no impersonation: no staff action yields a session for
a person (`isolation-aws.md` 3.4).

### 4.12 The browser cache and privacy

The proposed encrypted cache (`docs/frontend.md:174-221, 566-620`) does not protect against code in
the origin (`Privacy.lean:18-20`). **No platform persistent cache, device secret or key share exists on
a site-code origin.** The platform kernel on `S_t` runs memory-only. What tenant code stores in its
origin is the tenant's business.

**Cost: no tenant service worker controls the tenant's pages (B2-F18).** Tenant bytes live only
under `/_t/` (or off `S_t` after the move), and `Service-Worker-Allowed` is never sent, so a tenant
worker's scope can never cover `/` or `/_strata/`. No offline site and no installable PWA, on either
base. This is a deliberate exception to "anything a web page can do on that origin", paid for the
non-observability of the sign-in code.

### 4.13 Asset delivery and the CDN seam (decision 9)

Today: releases are served by each `S_t`. The seam makes the later move of `/_t/*` to a CDN on its own
PSL-listed registrable domain change neither releases nor clients.

**One URL scheme.** An asset's URL is `<asset base>/r/<release-hash>/<path>`, where `<path>` is the
manifest path. The asset base is a deployment value per tenant: today `https://<S_t>/_t`, later
`https://a-<label>.strata-assets.example` with `<label>` = 16 hex of `SHA-256(tenant id)` (stable
across renames, one site per tenant once PSL-listed). Release-relative paths mean a stylesheet's
`url(logo.woff2)` and a module's `import './util.js'` resolve inside the same release under either
base. Releases never contain the base: the manifest names paths, the `index` template uses
`%STRATA_ASSETS%`, the shell and `/_strata/release` (`{release, base, files}`) supply it, the SDK's
`asset()` resolves it. Deduplication is in the content-addressed store, not in URLs.

**Headers, identical on both bases from day one**, so the move changes no browser behaviour:

| Header | Value | Why |
|---|---|---|
| `Cache-Control` | `public, max-age=31536000, immutable` | The release hash fixes the bytes |
| `Content-Type` | from the manifest; `X-Content-Type-Options: nosniff` | No sniffing into script |
| `Access-Control-Allow-Origin` | `*`, no credentials | Module scripts and fonts are CORS fetches; cross-origin later |
| `Cross-Origin-Resource-Policy` | `cross-origin` | Embeddable from `S_t` when the base is cross-site |
| `Content-Security-Policy` | `default-src 'none'; sandbox` | An asset opened as a document (an SVG) runs nothing, in an opaque origin |
| none | no `Set-Cookie`, no `Service-Worker-Allowed`, no reporting headers | |

CORP is `cross-origin` from day one, not `same-site`: `same-site` works while the base is `S_t` but
blocks every asset once the base is on its own registrable domain, which is the move decision 9
requires to be possible (B2-F10).

**Integrity.** The shell emits `crossorigin="anonymous"` on every asset tag and **mandatory**
`integrity` (the manifest's SHA-256, base64) on every entry module and stylesheet it inserts, valid
same-origin today and cross-origin later; import maps with `integrity` extend this to module imports
where browsers support it. SRI stays optional only for owner-declared third-party origins (decision
7). The release hash in the path is the first control against the dangerous mistake
`isolation-aws.md` names, mapping host B to tenant A's prefix: a mis-mapped prefix does not hold B's
release, so every asset 404s; SRI is the second.

**Cache key**: host plus path only. Query strings are stripped, cookies and request headers are not
part of the key (only `Accept-Encoding`, normalised). While the base is `S_t`, `crossorigin="anonymous"`
still sends same-origin cookies (`__Host-strata_site` included): the asset handler reads no cookie and
the cache key excludes them, so they have no effect; after the move a cross-site anonymous request
sends none. Assets are public by design; nothing member-only is a release file.

**Origin layout.** Publish writes one object per manifest path beside the content-addressed bytes:
on AWS `serve/<label>/r/<release-hash>/<path>`, a server-side `CopyObject` from
`cas/<label>/<2>/<sha256>` with `Content-Type` from the manifest, so no tenant byte passes through
platform memory (`isolation-aws.md` 4.4 item 1 owns the bucket layout); on one host a hard link or
copy. `<label>` is the asset label above. While the base is `S_t` the BFF maps host to tenant as it
does today; after the move a CloudFront Function derives the `serve/<label>/` prefix from the
`a-<label>` host by string operations, with no mapping table (`isolation-aws.md` 4.4 item 2). No
per-release path index is needed at the edge, and moving remains a copy of the same keys. The cost is
one object per path per release (storage counted against the retention quota, 4.8). The origin answers 410 for a `blocked` release (its path objects deleted, its
paths invalidated on every host of the tenant) and for one out of retention. A tenant-wide takedown
is the hold (4.7).

**Workers (B2-F10).** Dedicated, shared and service workers must be same-origin scripts, so
`new Worker('<base>/r/.../w.js')` works while the base is `S_t` and breaks after the move. From day
one tenant workers are created from `blob:` URLs: the SDK's `s.worker(path, options)` fetches the
script from the asset base (a CORS fetch) and starts it from a `blob:` URL; worker scripts must be
self-contained bundles or import by absolute URL from `s.asset()`. The CSP enforces it before the
move: `worker-src https://<S_t>/assets/ blob:` with `runtime: platform` (the runtime's own module
worker), `worker-src blob:` with `runtime: none`, so a same-origin `/_t/` worker fails today exactly
as it would after the move.

**Path URLs, not hash URLs.** Hash URLs (`/_t/<sha256>.<ext>`) were rejected for the URL scheme:
they break relative references inside CSS and modules unless the tenant's tooling rewrites every
reference to the platform's hash, they need an absolute prefix if the base ever changes, and they
lose the release-in-path check above. The cost of path URLs is that an unchanged file is fetched
again after each release; accepted. `isolation-aws.md` 4.4 adopts this scheme and these headers, and
gives the reason the base stays on `S_t` until there is a reason to move (browsers partition the HTTP
cache by top-level site, so a shared asset domain buys isolation, not performance).

**The move.** Switch the tenant's asset base and widen `S_t`'s CSP (the platform builds it from the
base, 4.3). Pages already open keep loading `https://<S_t>/_t/...`, which keeps answering (or 308s to
the CDN) for the retention period. Releases, the SDK API, tenant code and worker creation are
unchanged. Once the move is done no tenant bytes are served on `S_t`, which also retires the
service-worker scope argument in 4.2.

### 4.14 Development and test topology (round 3 F13)

Today's compose file names `127.0.0.1`, `localhost` and `tidewater.localhost` statically
(`deploy/compose.yaml:49-51`). Those cannot express "no site host is same-site with a manage host",
static hosts are always `code: none` (4.1), and the enablement wait is up to 600 s (4.7). Proposed, as
a compose overlay for development and CI:

- **Domains.** `strata-sites.test`, `strata-manage.test`, `strata-widgets.test` and
  `strata-assets.test`, each its own registrable domain (`.test` is reserved; no PSL entry exists for
  these names, so `a.strata-sites.test` and `b.strata-sites.test` are one site), resolved to the
  loopback by a resolver container in the overlay. Two extra site hosts on separate registrable
  domains, `fieldnotes-site.test` and `tidewater-site.test`, stand in for custom domains.
- **TLS.** A local CA generated per checkout by a script, trusted only by the Playwright browser
  profile; TLS terminates at the BFF (or a proxy in front of it). `__Host-` cookies and HSTS behave as
  in production.
- **Hosts.** Bound in the backend directory by the seed's `host` steps with their kinds
  (`seeding.md`), never statically, so code can be enabled on them.
- **Wait.** `STRATA_DEV=1` permits a short `STRATA_HOSTS_MAX_AGE_SECS` (for example 1 s, so
  `max_stale` is 10 s); the 600 s cap of 4.7 applies only outside development.

| Test kind | Needs |
|---|---|
| Surface gate router-completeness, generated tagging tests, capped-role tests, token binding, cutover order, `index` tokenizer, Fetch Metadata filter | none: backend and BFF unit and integration tests |
| `tenant-isolation` cases on one tenant (manage contracts from `S_t`, code observation, service worker, `/ws` to `M_t`, framing `M_t`) | the overlay: separate site and manage domains, local CA |
| Cross-tenant cases (cookie tossing, `/ws` to another tenant, flooding and framing another tenant) | two site hosts on separate registrable domains (`fieldnotes-site.test`, `tidewater-site.test`); default hosts under one domain are same-site locally because the PSL entry cannot exist |
| PSL-gap behaviour (4.1) | not testable locally; stated as browser-enforced |

## 5. Guarantees that stop holding on a site with code, and what replaces them

| Guarantee today | Evidence | On `S_t` with code | Replacement |
|---|---|---|---|
| Rendering emits no script, handler, style or srcdoc (fe-024..026) | `Dom.lean:15-26, 305-329` | Does not hold | Holds on `M_t`, code-free sites and widget output |
| No HTML/script sink in platform code | `web/test/no-sinks.test.js`; `formal-verification.md:946-951` | Holds for `web/src` only | Isolation suite covers tenant code |
| XSS fuzz | `tests/e2e/xss-fuzz.spec.js:1-49` | Meaningless | Kept for code-free sites and `M_t`; new `tenant-isolation` project (below) |
| Trusted Types | `trusted-urls.js:1-10`; `routes.rs:2610` | Dropped by default | Tenant opt-in |
| Client privacy at rest | `Privacy.lean:23-40` | Assumption fails | No persistent cache on `S_t` (4.12) |
| Browser-kernel theorems | `lean/Strata/Browser/*`, `Types.lean:14-15` | Describe `Allowed`; say nothing about what the person sees on a page with tenant code | Stated as such in `guarantees.md` |
| K-12, D-204 | `intent.jsonc:2036, 1470` | Contradicted | Narrowed (section 1) |
| NG-3's last sentence, D-FE-14's title | `intent.jsonc:1352`; `frontend.jsonc:19` | Contradicted (site code runs outside the sandbox) | Reworded (step 1) |
| gwy-250: script only by declared hash or nonce | `requirements.jsonc:492` | Not met by the `S_t` CSP, which allows by path and origin. Today's CSP (`script-src 'self'`, `routes.rs:2610`) does not meet it either | Scoped (step 1); the shortfall on platform pages is passed to `guarantees.md` |
| gwy-251: framing by other origins forbidden | `requirements.jsonc:493` | A release may declare `frame_ancestors` | Scoped (step 1) |
| gwy-253: Trusted Types required | `requirements.jsonc:495` | Tenant opt-in | Scoped (step 1) |
| gwy-257: sign-in and sign-out carry a gateway request token | `requirements.jsonc:499` | `/_strata/sign-in` and `/_strata/session` are tokenless GETs, safe because the attempt is sealed and the verifier is in an `HttpOnly` cookie (4.2) | Carve-out with that rationale (step 1) |

New properties (proof side in `guarantees.md`):

1. **Surface separation**: no request on the site surface is admitted to an operation, object type
   or view whose surface excludes `site`; any unmapped route is refused. Lean model over (scope, host
   kind, surface) is true by construction once the table is data; the security is in the tagging,
   which is reviewed, plus the generated tests of 4.2 and the router-completeness test.
2. **Host-kind routing**: no manage or service route answers on a site host, page fallback included.
3. **Code redemption**: a site code is spent on first presentation, redeemable only with the verifier
   of a backend-sealed attempt, only for its origin, only while the host is verified, within 60 s.
   The model covers single use and binding; **non-observability is a browser fact on hosts the
   platform alone serves**, covered only by the isolation suite, and does not exist on custom domains
   against their DNS controller (4.2).
4. **No platform secrets on site origins**: no manage or account cookie, manage request token or
   device secret in any `S_t` response.
5. **Kind-aware origins**: an `S_t` origin and token are refused on `M_t` for `/api` and `/ws`.
6. **Scope matches host**: a session is accepted only on a host whose kind matches its scope, and
   every principal on the site surface is `site(id)` or `anonymous`.
7. **Capped roles**: `owner ∉ rolesOf t (site p)` and `rolesOf t (site p) ⊆ {public} ∪ ceiling.roles
   t` (Lean, over the `rolesOf` clause of 4.2); every authorization decision reads roles only through
   `rolesOf`, which is a code property held by the wildcard-arm test and the owner-on-site generated
   tests, not proved.

The `tenant-isolation` Playwright project, a gate for step 7: a hostile release that reads
`__Host-strata_sid`, calls every manage contract and every manage view through `/api/records` and
`/api/view`, opens `/ws` on `M_t` and on another tenant, frames `M_t`, tosses `Domain=` cookies,
forges a sign-in attempt and tries every code-observation channel of 4.2, registers a service worker,
floods and frames another tenant, presents a leftover `__Host-strata_sid` on `S_t`, searches and
aggregates over manage object types and personal fields, subscribes with an empty selector, a
manage object type, a segment and a ledger unit, acts in the owner's site session against owner-only
checks, loads a worker from `/_t/`, and reaches `P`. Every attempt must fail. It also checks that an
anonymous visitor and a signed-in member both read the front page, a post, the topics and authors
pages with data on `S_t` (the public-read rule of 4.2). Its topology is 4.14's.

## 6. Server-side tenant code: deferred

Tenant functions as metered Wasm in a separate process pool with kernel-only imports are deferred:
NG-3 and D-506 rule them out (`intent.jsonc:1352, 1488`); an engine escape reaches store credentials
unless process isolation is perfect; kernel decisions are replayable (`lab.rs:408-460`) and tenant code
in that path would need deterministic execution; there is no scheduler or billing for it. **This
design never needs server-side rendering of tenant code**: `runtime: none` sites render in the browser
from the bootstrap and SDK; `site-as-data.md` agrees (B-F14). If
revisited, the boundary is the widget's: kernel-only imports, a named principal's permissions,
fuel/memory/time caps, kernel-validated output, its own process.

## 7. Migration and build order

Each step ships behind the per-tenant `code` setting.

Each step names the tests that gate it; the `tenant-isolation` project (section 5) gates step 7 and
runs on 4.14's topology.

1. **Spec.** New and changed records:
   - D-FE-15 (site code, section 1); K-12 and D-204 narrowed as in section 1.
   - **NG-3** (`intent.jsonc:1352`): last sentence becomes "Tenant code runs only in browsers: in the
     D-FE-14 sandbox on platform pages, and as site code on a host of kind `site` (D-FE-15)."
   - **D-FE-14 title** (`frontend.jsonc:19`): "Tenant widgets on platform pages run in the browser,
     in a sandbox the browser kernel owns, and never on the server".
   - **gwy-250** (`requirements.jsonc:492`): add "except a page on a host of kind `site` with `code:
     enabled`, whose script sources are the release's declared paths and origins (D-FE-15)". Record
     that today's platform pages do not meet gwy-250 (`script-src 'self'`, `routes.rs:2610`).
   - **gwy-251** (`:493`): add "except a page on a host of kind `site` with `code: enabled`, which
     forbids framing unless its release declares `frame_ancestors`".
   - **gwy-253** (`:495`): add "except a page on a host of kind `site` with `code: enabled`, where
     Trusted Types are the tenant's opt-in".
   - **gwy-257** (`:499`): add "The site sign-in hand-off (`/_strata/sign-in`, `/_strata/session`)
     carries no request token: its attempt is sealed by the backend and its verifier is held in an
     `HttpOnly` cookie, which together stop login CSRF from another site (tenant-code 4.2)".
   - `surface` on contracts (a set, default `[manage]`), on objects (`{read, write}`, 4.2), on views
     and screens (`site-as-data.md` section 2); the `account` surface beside `isolation-aws.md` 3.4's
     `service` and `staff`; the `site(id)` principal variant and `site_ceiling` (4.2); the three
     site sign-in contracts and the site code record (4.2); capability `site-code-publish`;
     `release`, `site-code` and `host-epoch` documents and the `release` notice (4.6, 4.7); binding
     `kind`/`code`/`signin`/`verified_at`/`epoch`; tenant `hold`; session `scope` and passkey
     `class` (stored in `isolation-aws.md`'s tables, 4.2); the BFF report contract (4.7).
   - D24 superseding D15 and the gateway requirement edits (`bff-kernel.md` step 7). Correct
     fe-020..023's `checked`.
   Tests: spec validation and `specc` regeneration; the requirement checks for the reworded records.

1b. **Backend host resolution (`bff-kernel.md` step 7, its backend half).** Today the backend takes the
   tenant from `x-strata-site`, set by the BFF, and knows no host (`protocol/src/api.rs:3-18`,
   `backend/src/auth.rs:126-135`). This step makes the BFF send `x-strata-host`, the backend resolve
   tenant and kind from its own bindings (`x-strata-site` kept as a cross-check), stores binding
   `kind` and `epoch` and the `host-epoch` document, and moves the about 18 backend test files from
   `x-strata-site` to `x-strata-host` (`bff-kernel.md` 8, step 7, 2-3 weeks). It needs only one header
   added in today's BFF, not the gateway kernel of `bff-kernel.md` steps 2-6 (whether that doc orders
   it so is its own). **Steps 2 and 4 are blocked on it**: without it the surface gate has no kind to
   key on and step 4.3's "a stale BFF cannot get a manage operation admitted" does not hold. Tests:
   backend resolution from `x-strata-host`, mismatch with `x-strata-site` refused and audited,
   unknown host refused.
2. **Surface gate** in the backend, deny by default: the route table, per-object `{read, write}`
   checks in `ops::mutate`/`ops::view`/`search::run`/`aggregates::run`, the per-member selector rules
   in subscription admission, the `site(id)` principal and capped `roles_of` (and Lean `rolesOf`), the
   rule set 1 migration writing object surfaces (4.2 table) and `site_ceiling`. All existing sessions
   `manage`. Tests: router-completeness; generated tagging tests (no admin `requires`, `stepUp` or
   mail side effect tagged `site`); owner-on-site and editor-on-site tests (4.2); the wildcard-arm
   test on `Principal`; bundle refusal of a `site` view over a manage-read object; public pages read
   their data as anonymous and as a member on a site-kind host; `lake build` with the `rolesOf`
   theorem.
3. **Kind-aware origin check and host-bound request token**. Tests: token issued on `S_t` refused on
   `M_t` and the reverse; `fetch` and `new WebSocket` from an `S_t` origin to `M_t` refused by the
   server; no CORS header on `M_t`.
4. **Cutover (decision 6): the current host becomes the site host.** No production users exist, so
   breaking credentials is acceptable; the cutover makes the break total rather than partial. Per
   tenant, in order:
   1. Provision `M_t` (`provision.rs` binds both, `hosts.rs:104`); point OIDC redirect URIs and SAML
      ACS at `M_t` (`oidc/mod.rs:194`).
   2. Mailed links are built from the tenant's manage binding, never the caller's origin
      (`link.rs:98`, `invite.rs:69-70`, `recover.rs:145`), an invariant with a test (B-F15).
   3. **Flip first** (B2-F3): change the old host's binding to `kind: site` with a new `epoch`,
      `code: none`. From that moment the backend resolves the host as site (4.1), so sign-in,
      invitation acceptance, recovery and passkey registration on the old host are refused (they
      are account or manage contracts), and a leftover `__Host-strata_sid` presented there is treated
      as no session (4.2). A BFF holding a stale list can misroute a page but never get a manage
      operation admitted. The gateway keeps forwarding the validated origin as `x-strata-origin`,
      which the backend uses as the passkey relying party and for link and invitation binding
      (`bff-kernel.md` 2.4, 4.2); after the flip that origin is a site origin, so those ceremonies
      are refused on the old host.
   4. **Then revoke** everything bound to the old origin: every session, outstanding sign-in link,
      invitation and recovery record of the tenant, and every passkey whose rpId is the old host.
      Nothing can be added between 3 and 4, because the flip already refuses it. `M_t` refuses any
      assertion whose rpId or origin is a site host. Re-enrolment follows `isolation-aws.md` 3.3
      (Migration): development tenants are re-created by seeding with development manage passkeys
      (`seeding.md` 2.7); any other tenant's first owner re-enrols through Claim (residual R3).
   5. Code may be enabled on that host only when the enablement preconditions of 4.7 hold (the
      reported `max_stale` after `kind_since`, at most 600 s outside development; every BFF reported
      the epoch and names the host in no static map; nothing manage- or account-scoped bound to the
      host); `publish-release` and `set-site-code` both check them.
   6. The static `STRATA_SITES` entries for these hosts are removed outside development (4.1).
   With these, none of B-F4's risks remains, and the decision stands. **Accepted gap:** between this
   step and step 5 no site sign-in exists, so members cannot sign in on the site host; public pages
   still work (anonymous reads, 4.2). Only development tenants exist (decision 6), so the gap is
   accepted. Tests: cutover order (after the flip, sign-in, invitation acceptance, recovery and
   passkey registration on the old host are refused before the revoke runs); leftover
   `__Host-strata_sid` on the old host treated as anonymous; mailed links built from the manage
   binding; enablement refused before the wait, with a static entry, or with a manage-scoped row
   bound to the host.
5. **Redirect sign-in** (4.2), `/_strata/*`, host-kind route tags, COOP/CORP headers, Fetch Metadata
   filter, fair-share caps. Tests: begin, issue and redeem contracts (every error kind, single use,
   tenant and origin checks, two concurrent attempts in one browser); every `/_strata/session` outcome
   a bodyless 303; Fetch Metadata filter cases; frame refusal with and without `frame_ancestors`.
6. **PSL listing** of the default site domain and the asset domain; code on default hosts only once
   current stable browsers carry it.
7. **Releases, CSS only**, then **JS and the SDK**, behind the `tenant-isolation` gate. Assets served
   from `S_t` under the 4.13 scheme and headers from day one. Tests: `index` tokenizer (marker once,
   in comment context; `%STRATA_ASSETS%` only in `src`/`href`; attribute-context markers refused);
   JSON escaping of the bootstrap; publish checks (hash, type, size, CSP reporting directives);
   upload targets fixed to the release store; page-rate exemption of `/_t/`; the `tenant-isolation`
   project.
8. **Custom domains** with per-host HSTS and continuous re-verification (4.10).
9. **Staff realm on `P`**, platform hold (with `isolation-aws.md`).
10. **CDN move** of the asset base (4.13), with `isolation-aws.md`.
11. **Widgets** on `M_t`, independent of 6-10.

## 8. Owner decisions (2026-11-28)

1. *Second approval for `publish-release`?* **Decided:** none by default; optional per-tenant "require
   two owners". Always: step-up, audit entry, notice to every owner, one-click rollback (4.7).
2. *`index` HTML templates?* **Decided:** allowed, behind the same publish permission, with fixed
   literal substitutions only (4.6).
3. *Phishing on tenant sites?* **Decided:** not handled by detection, kill switch or liability. The
   architecture must make phishing platform or manage credentials structurally impossible; owned by
   `isolation-aws.md`. The platform hold stays as an operational tool only (4.7).
4. *Site cookie?* **Decided:** site `Lax`, manage `Strict` (4.2).
5. *Which contracts are site?* **Decided:** "Contracts default to `manage`; a contract moves to
   `site` only by an explicit entry. Site keeps a visitor's own actions (comments, own profile,
   uploads within quota, own subject-rights requests)." Implemented on operations, object types (per
   operation, read and write) and views (4.2). **Deviation, owner to confirm:** own subject-rights
   requests are reached from the site (it links to `M_t/account`) but performed on `M_t`, in the
   account scope (manage scope for a manage-capable account), not on the site surface. Reason: every
   subject-rights path calls `require_fresh` (`subject_rights.rs:475, 520, 557, 619`;
   `subject_export.rs:126`), the site surface has no step-up, and putting step-up on `S_t` would let
   tenant script read the password typed for it (B2-F5). The other three items stay on site as
   decided.
6. *Which surface gets the current host?* **Decided:** the current host becomes the site host; manage
   gets a new host. Cutover in step 4.
7. *Third-party script origins?* **Decided:** allowed, owner-declared, shown in the release diff, SRI
   optional (4.3, 4.6). A release published by the seed pipeline is shown whole, as a diff from
   empty, at its first enablement (4.7).
8. *Platform runtime on `S_t`?* **Decided:** both modes; `platform` default, `none` for fully custom
   sites; platform DOM-safety claims explicitly do not hold on pages with tenant code (4.4).
9. *CDN?* **Decided:** serve from `S_t` now, with a designed seam (4.13), CloudFront per
   `isolation-aws.md`.

The second batch (10-13, same date) is recorded where it is owned: manage credentials are attested
device-bound keys for every manage role (`isolation-aws.md` 3.3; this document's manage passkeys,
4.2, are those); the gateway-kernel split (`bff-kernel.md` 3.6); budget pools and the rule-set
window (`site-as-data.md` 3.7, 3.5).

## 9. Open questions

1. Is the default site role ceiling a signed-in principal with no role, or no signed-in writes at
   all until the owner opts in?
2. Closed (round C): the manage domain is PSL-listed, `strata-ops.example` (`P`) is not, and `P` is
   cross-site from every `M_t` by being another registrable domain (`isolation-aws.md` 4.2).
3. Which browser versions define "current stable" for enabling code on default hosts before the PSL
   entry has spread, and is a custom-domain-only start acceptable commercially?
4. Is per-tenant fair share enough under contention, or does a paid plan need a reserved floor?
5. Custom domains give no code non-observability against the tenant itself (4.2). Is that acceptable,
   or should custom-domain site sessions get a shorter lifetime, or wait for Device Bound Session
   Credentials?
6. Is a 5-minute re-verification interval for custom domains acceptable for DNS and CA query cost?
7. Owner: confirm the decision 5 deviation (own subject-rights requests performed on `M_t`, section 8).
8. Owner: confirm that a `PlatformJob` publish for a `provisioning` tenant is outside decision 1's
   "always step-up" (4.7; asked as `seeding.md` open question 11). If not, seeds carry no releases.

### Items owned by companion documents (to change there)

Round 2's three items are done in the companions: `isolation-aws.md` points to the account scope,
carries the C9 qualifier, adopts the 4.13 seam, the widget CSP, `k_attempt` and check (c) on
`x-strata-host`; `site-as-data.md` section 2 no longer defaults screens to `site`; `bff-kernel.md`
uses `x-strata-host`, the full `Binding` and development-only static entries. Round C's two items are
done too (round C2): `site-as-data.md` 5.2 reserves `/account` on `S_t`, and `isolation-aws.md`'s
back-references cite this document's text and mark its section 9 list done.

Owed after round 3, all **done** in round C3 (kept as the record):

1. **`site-as-data.md`** (its round 3 F1), **done** (its 5.2, 8.3 step 2, 3.2, section 2): adopt the per-operation object surface of 4.2 ("Public
   reads"): add the object rows of 4.2's migration table to its 5.2 table and 8.3 step 2, state that
   its site view reads `publication` under `{read: [site, manage], write: [manage]}`, and the bundle
   refusal `bundle.surface-mismatch`. Its 5.2 `rated` column exempts `/_t/` and `/_strata/sdk.`
   (4.8).
2. **`isolation-aws.md`** 4.5, **done** (its 4.5 table and `k_attempt` paragraph, 4.4 `cf-manage`): the `site_codes` columns become 4.2's field list (adds `tenant`,
   `next`, `auth_time`, `factors`, `expires`); `k_attempt` opens attempts for every tenant, so the
   issue-time tenant check of 4.2 step 3 is the control. Its `cf-manage` response headers policy adds
   `frame-src https://*.strata-widgets.example` when widgets ship (4.3, step 11).
3. **`guarantees.md`**, **done** (its 3.3 capped-roles row, 4.4 scoped-statements bullet, 7 item 1): the new property 7 (capped roles, a Lean theorem over `rolesOf`); the spec
   rows added to section 5's table (NG-3, D-FE-14 title, gwy-250, gwy-251, gwy-253, gwy-257),
   including that today's platform pages do not meet gwy-250.
4. **`bff-kernel.md`**, **done** (its section 8 step 7): step 7's backend half is a dependency of this document's steps 2 and 4
   (step 1b); the BFF report of 4.7 and the `max_stale` cap outside development are gateway-shell
   behaviour.

## Review log

| Round | Finding | Severity | Resolution |
|---|---|---|---|
| 1 | A-F1 quota gate covers 21 routes, fails open | blocker | Fixed: 4.2 separate surface gate, deny by default, fail closed, router-completeness test; section 2 row |
| 1 | A-F2 site and manage share routes | blocker | Fixed: 4.2 surface on operation, object type and view, checked in `ops::mutate`/`ops::view` |
| 1 | A-F3 origin check per tenant, token per tenant, WS | major | Fixed: 4.1 kind-aware origin, token bound to origin, no-CORS invariant, WS case; 5 item 5 |
| 1 | A-F4 OIDC code overstated | major | Fixed: section 2 consequence and facts; 4.2 alternatives |
| 1 | A-F5 "script is the owner" overstated | major | Fixed: section 2 consequence |
| 1 | A-F6 `diag` is dev-only | major | Fixed: 4.9 new work, forgeable label |
| 1 | A-F7 page fallback skips desk gate | minor | Fixed: view surface checked in `ops::view`; 5 item 2 |
| 1 | A-F8 T4 control mis-ranked; no default hosts | minor | Fixed: T4; section 2 binding row |
| 1 | A-F9 fe-020..023 marked checked | minor | Fixed: section 1 note, step 1, passed to `guarantees.md` |
| 1 | A-F10 stale citations, unclassified routes | minor | Fixed: token and connection-cap cites; route classification in 4.2 and 4.3 |
| 1 | B-F1 attacker-chosen challenge; observability | blocker | Fixed: 4.2 server-registered attempts, non-observability requirements, burn on first presentation, consent click; login-CSRF residual stated |
| 1 | B-F2 S_t allowed on M_t | blocker | Fixed: as A-F3 |
| 1 | B-F3 owner powers on site; A5; silent minting | major | Fixed: A5, site role ceiling, consent gesture (4.2) |
| 1 | B-F4 risks of turning current host into site | major | Fixed (decision 6 kept): cutover step 4, backend-resolved kind, epoch wait |
| 1 | B-F5 per-tenant caps as DoS lever | major | Fixed: 4.8 Fetch Metadata, initiator charging, fair share, per-owner aggregate |
| 1 | B-F6 kill switch undoable, caches | major | Fixed: 4.7 platform hold, `blocked` releases, push invalidation, purge, Clear-Site-Data; operational only |
| 1 | B-F7 staff same-site with manage | major | Fixed: 4.1, 4.11 require separate registrable domain; placement in `isolation-aws.md` |
| 1 | B-F8 PSL gap | major | Fixed: 4.1 PSL gap controls; T15 |
| 1 | B-F9 Strict cookie on cross-site arrival | minor | Fixed: 4.2 step 2 same-origin session read |
| 1 | B-F10 widget sandbox cannot run | minor | Fixed: 4.5 CSP, blob worker, port identification |
| 1 | B-F11 T4 vs Lax | minor | Fixed: T4, 4.2 Lax paragraph |
| 1 | B-F12 browser-kernel proofs overstated | minor | Fixed: 4.4, section 5 row |
| 1 | B-F13 Lean surface is a lookup | minor | Fixed: 5 item 1, generated tagging tests in 4.2 |
| 1 | B-F14 SSR inconsistency | minor | Fixed here (section 6); `site-as-data.md` OQ1 to be aligned by its author |
| 1 | B-F15 mailed links from caller origin | minor | Fixed: step 4.2 of section 7 invariant |
| 1 | B-F16 `diag` attacker-controlled | minor | Fixed: 4.9 |
| 1 | B-F17 `script-src 'self'` relies on nosniff | minor | Fixed: 4.3 invariant |
| 1 | B-F18 shared upload mechanics | minor | Fixed: 4.6 separate contracts, store kind fixed at start |
| 1 | B-F19 shells shared-cached | minor | Fixed: 4.3 `private, no-store`; 4.13 cache key |
| 1 | B-F20 retention unbounded across tenants | minor | Fixed: 4.8 per-owner aggregate |
| 2 | B2-F1 custom-domain DNS controller receives the code | major | Fixed: 4.2 per-host-type guarantee table (holds only where the platform alone terminates TLS; none against A1 on custom domains); A6 added; 4.10 continuous re-verification with `signin: off`; consent names the domain; T13, T16; platform-host redeem rebutted (adds a hop, gains nothing); OQ 5-6 |
| 2 | B2-F2 static `STRATA_SITES`/`STRATA_ORIGINS` kindless and never stale | major | Fixed: 4.1 static map development-only, `host=tenant:kind` there, never code; BFFs report static hosts; enablement refuses; section 2 row; cutover step 6 |
| 2 | B2-F3 cutover order, ceiling on scope, old cookie on `S_t` | major | Fixed: cutover flips before revoking; scope must match host kind (else anonymous); BFF reads only its kind's cookies; ceiling keyed on request surface; enablement preconditions on `publish-release` and `set-site-code` (4.7) |
| 2 | B2-F4 password sign-ins have no `M_t` session | major | Fixed: 4.2 `account` scope (any realm method; own credentials, sessions, subject rights, site-code consent; never admin); `class: site` passkeys never open manage; self-service on `S_t` rejected. `isolation-aws.md` 3.3 to point here |
| 2 | B2-F5 subject rights on site need step-up | major | Fixed: moved to the account scope on `M_t`; site links there; section 2 row |
| 2 | B2-F6 search, aggregates, subscriptions bypass surface checks | major | Fixed: 4.2 `PerObject`/`PerView` rows, filter inside `search::run`/`aggregates::run`, subscription admission by view surface, personal-data rule via the `personal` declaration |
| 2 | B2-F7 site CSP blocks runtime and SDK | major | Fixed: 4.3 `script-src 'self' <base>/`, trailing slashes, invariant lists `/assets/*.js`, no open redirects, invariant stated as the real control |
| 2 | B2-F8 read budget hard cap reachable by navigations | major | Fixed: 4.3/4.8 frame refusal on every site page, prefetch shell, cross-site navigations without view model, read pools split by surface and refused only under contention |
| 2 | B2-F9 screen default contradicts `site-as-data.md` | major | Fixed here: screens and views default `manage` (decision 5); migration tags public screens `site`. `site-as-data.md` section 2 to change |
| 2 | B2-F10 CDN seam divergences, workers | major | Fixed: 4.13 path objects at publish (edge needs only host-to-tenant), mandatory SRI on entry assets, release-in-path as first control, CORP `cross-origin`, per-release takedown, blob workers enforced by CSP from day one, credentials statement corrected; convergence and C9 passed to `isolation-aws.md` |
| 2 | B2-F11 hold escaped by new binding | minor | Fixed: 4.7 hold on the tenant; `bind-domain`, enablement and publish refused while held |
| 2 | B2-F12 double-clickjacking the consent | minor | Fixed: 4.2 visibility delay and fresh pointer pair; claim reworded |
| 2 | B2-F13 attempt rows from any GET | minor | Fixed: 4.2 stateless sealed attempt |
| 2 | B2-F14 `index` substitution in attribute context | minor | Fixed: 4.6 tokenizer check at publish, wider JSON escaping |
| 2 | B2-F15 nonexistent member role; loop defeats bulk bound | minor | Fixed: 4.2 ceiling = signed-in with no role; per-site-session write rate for in-place editing; OQ 1 |
| 2 | B2-F16 two-owner setting disabled by one owner | minor | Fixed: 4.7 disabling is a two-owner action, all owners notified |
| 2 | B2-F17 stale cross-references | minor | Fixed here: `release` notice owned here (4.9), upload by presigned PUT on AWS (4.6); remaining items listed for `bff-kernel.md`, `isolation-aws.md`, `site-as-data.md` in section 9 |
| 2 | B2-F18 `/files` and service workers unspecified | minor | Fixed: 4.3 `/files` with sandbox CSP until moved; 4.12 no tenant service worker over the site stated as a cost |
| 2 | B2-F19 permanent PSL residual; edge reduction | minor | Fixed: 4.1 permanent residual, custom-domain advice, reduction protects platform session only; T15 |
| C | `isolation-aws.md` 9.1: account scope of manage-capable accounts unrestricted | consistency | Applied: 4.2 restriction paragraph, bound sentence, classification split into account and manage rows |
| C | `isolation-aws.md` 9.2: storage of `scope`, `class`, site codes | consistency | Applied: 4.2 paragraph naming the tables; 7 step 1 |
| C | `isolation-aws.md` 9.3: manage passkey enrolment path | consistency | Applied: 4.2 "only by a ceremony of `isolation-aws.md` 3.3" |
| C | `isolation-aws.md` 9.4: five surfaces and which plane admits each | consistency | Applied: 4.2 "Surfaces" paragraph, `staff` row in the classification, contract surface is a set (follows `isolation-aws.md` 4.5's table; see report on its 9.4 wording) |
| C | `isolation-aws.md` 9.5: impersonation | consistency | Applied: 4.11 no impersonation, staff only through the `staff` surface; 4.7 hold set through it |
| C | `isolation-aws.md` 9.6: `M_t` example | consistency | Applied: 4.1 opaque `m-<label>.strata-manage.example`; `P` example from 4.2 |
| C | `isolation-aws.md` 9.7: cookie bombing enforced at the edge | consistency | Applied: 4.1 and T15 state the accepted availability residual of `isolation-aws.md` 3.6 |
| C | `isolation-aws.md` 9.8: path objects keyed by tenant, KeyValueStore mapping | consistency | Applied: 4.13 `serve/<label>/r/<release-hash>/<path>`, prefix derived from the host label; 4.6 AWS `cas/` layout; stale convergence paragraph replaced by the rationale |
| C | `isolation-aws.md` 9.9: re-enrolment at cutover | consistency | Applied: 7 step 4.4 names re-seeding and Claim (R3) |
| C | `isolation-aws.md` 9.10: PSL of manage and staff domains | consistency | Applied: open question 2 closed; 4.1 paragraph |
| C | `bff-kernel.md` 11 (tenant-code 1): static map cites only `main.rs` | consistency | Applied: 4.1 cites D15, `gwy-1400/1401/3064`, gateway responsibility, `deploy.jsonc`, compose, and `bff-kernel.md` step 7; 7 step 1 |
| C | `bff-kernel.md` 11 (tenant-code 2): 404 versus 421 | consistency | Applied: 4.1 host-kind routing; header set built from scratch referenced instead of restated |
| C | `bff-kernel.md` 11 (tenant-code 4): `x-strata-origin` at cutover | consistency | Applied: 7 step 4.3 |
| C | `bff-kernel.md` 4.2: generated access table replaces `precheck` | consistency | Applied: 4.2 gate placement and the "not the surface control" sentence; backend path cited to 4.3, 4.6 |
| C | `seeding.md` items 1: platform-actor publish | consistency | Applied: 4.7 bullet (no session, no step-up, no two-owner; audit and owner notice kept) |
| C | `site-as-data.md` section 2 owns view and screen surface defaults | consistency | Applied: 4.2 "Screens are never `site` by default" and the table's default cell reference it; stale "must change" removed |
| C | `site-as-data.md` 3.7 owns budget pools | consistency | Applied: 4.8 reads defer to its pools and anonymous reply cache; "refused only under contention" dropped; T14 |
| C | `site-as-data.md` 5.2 owns the route table | consistency | Applied: 4.3 404 list replaced by a reference; `/account` owed there |
| C | `site-as-data.md` 8.1, 8.2 | consistency | Applied: 4.9 notes 8.1 lists `Notice::Release`; 4.3 serves `/_strata/preview`; section 6 SSR note says the docs agree |
| C | Companion items list | consistency | Rewritten: round 2 items done; remaining `site-as-data.md` and `isolation-aws.md` items listed |
| C2 | Platform-actor publish versus owner decision 1 (publishing always needs step-up) | consistency | Resolved in 4.7: only the seed pipeline, only for a tenant still `provisioning` (no owner signed in, no host, no visitor), refused once `active`; not an owner publish, so decision 1 does not apply; it records the release and moves the pointer only; hosts are bound afterwards with `code: none` and code goes live only by an owner's `set-site-code enabled` with step-up and every enablement precondition. Matches `seeding.md` 2.6 |
| C2 | Owner decisions 10-13 | consistency | Section 8 notes the second batch and where each is owned; no option (c) wording existed here |
| C2 | Items owned by companions; 4.3 "must include `/account`" | consistency | `site-as-data.md` 5.2 now reserves `/account`, `isolation-aws.md` back-references and section 9 list updated; 4.3 and the companion list say so. Section 6 had no remaining request of `site-as-data.md` |
| 3 | F1 ceiling as capability intersection leaves owner powers on `S_t` | major | Accepted, verified (`rules.rs:181-261, 422`, `expr.rs:337`, `ws.rs:351`, `subject_rights.rs:340`). 4.2 ceiling redefined as capped roles: `Principal::Site(id)`, `roles_of` caps it to `{public} ∪ (assigned ∩ ceiling.roles)`, never `owner`; identity unchanged; wildcard-arm test; owner-on-site generated tests; Lean `owner ∉ rolesOf t (site p)`; 5 item 7; T6 |
| 3 | F2 selectors name no view; empty selector matches everything | major | Accepted, verified (`types.rs:3850-3870`). 4.2 per-member site rules: `objects` required and site-readable, `kinds` record events only, `segments`/`units`/`transitions` refused; subscribe is `PerSelector`; isolation case renamed |
| 3 | F3 step 1 misses NG-3, D-FE-14 title, gwy-250/251/253/257 | major | Accepted, verified. Step 1 lists each with new wording scoped to a `site` host with `code: enabled`; gwy-250 shortfall of today's CSP recorded; section 5 rows; section 1 notes |
| 3 | F4 decision 5 restated without own subject-rights requests | major | Accepted. Section 8 quotes the decision and records the deviation (performed on `M_t` because of `require_fresh`) as owner to confirm; OQ 7 |
| 3 | F5 build order never orders `bff-kernel.md` step 7 | major | Accepted, verified (`api.rs:3-18`, `auth.rs:126-135`). New step 1b (backend half); steps 2 and 4 blocked on it |
| 3 | `site-as-data.md` r3 F1 (owned here): `publication` fixed `manage` and object default `manage` empty every public page | blocker | Accepted, verified (`publication.json:208` and every view). Object surface is per operation `{read, write}`; `publication` fixed `{read: [site, manage], write: [manage]}`; rule set 1 migration writes `post`, `author`, `category` the same, `$` stores and all product objects `manage`; bundle refuses a site view over a manage-read object; isolation suite checks public pages read data. Owed to `site-as-data.md` 5.2 |
| 3 | F6 600 s wait fixed while `max_stale` configurable; partitioned BFF | minor | Accepted, verified (`bff/src/hosts.rs:42-60`). Wait is the largest reported `max_stale`; BFF refuses > 600 s outside development; a BFF never believes a list older than its `max_stale`, which covers the partitioned case; BFF report contract (4.7) |
| 3 | F7 frame filter cannot identify the framer | minor | Accepted. Refuse every cross-site frame when `frame_ancestors` is empty; otherwise shell without view model and CSP decides (4.3, 4.8) |
| 3 | F8 site code fields, tenant checks, disagreement with `isolation-aws.md` | minor | Accepted. One field list in 4.2; issue checks attempt tenant = `M_t` tenant, redeem checks code tenant = host tenant; contracts table; owed item 2 |
| 3 | F9 release assets count against the page rate | minor | Accepted, verified (`routes.rs:2503-2520`). `/_t/` and `/_strata/sdk.` exempt; sign-in, session, release, preview stay rated |
| 3 | F10 visitor-own routes unclassified | minor | Accepted in part, verified. Inbox list/count/read/remove and person-level settings (site-marked definitions) site; inbox preferences, `segments/mine`, `mail/subscription` account. Rebutted for `feed/status`: it needs the setting-read permission (`projections.rs:225-234`), an admin read, so manage |
| 3 | F11 citation errors | minor | Accepted, verified: 131 `/internal` paths; token shape with expiry and nonce (`token.rs:16, 62-75`); shell 2439-2475 everywhere; `/files` 2620-2622, HSTS 2611-2619; `Types.lean` cite kept for its own claim, main-thread point argued in prose |
| 3 | F12 `M_t` CSP unstated, widgets need `frame-src` | minor | Accepted. 4.3 states `M_t` CSP (today's, plus `frame-src https://*.strata-widgets.example` at step 11); owed to `isolation-aws.md` `cf-manage` |
| 3 | F13 no dev or test topology | minor | Accepted. New 4.14: `.test` registrable domains, local CA, directory-bound hosts, dev-only short `max_stale`, test-kind table |
| 3 | F14 second sign-in overwrites the verifier | minor | Accepted. Per-attempt cookie `__Host-strata_pkce_<8 hex of challenge>`, at most 4, all sent at redeem, matched one cleared |
| 3 | F15 readiness: shapes and tests | minor | Accepted. Shapes: `site_ceiling` (4.2), object/contract `surface` (4.2, step 1), sign-in contracts (4.2), release and `site-code` documents and upload reply (4.6), `host-epoch` document and BFF report (4.7), suspension at lookup (4.10), gap window accepted (step 4). Tests named per step (section 7) |
| C3 | `seeding.md` items: `Principal::PlatformJob` and owner acknowledgement of a seeded release | consistency | Applied: 4.7 bullet renamed "Publish by the platform job principal" with the principal's name and confinement; new 4.7 bullet: the first `set-site-code enabled` on a `PlatformJob` release shows the whole manifest as a diff from empty and needs the owner's acknowledgement under the same step-up, audited; section 8 item 7 notes it |
| C3 | `isolation-aws.md` 9 round 3 item: identifier-first manage sign-in | consistency | Applied: 4.2 step 2 (decoy credential ids, `isolation-aws.md` 3.7; discoverable sign-in only for `class: site` passkeys) |
| C3 | Decision 1 reading for seeded releases left only in `seeding.md` | consistency | Open question 8 added (owner), pointing at `seeding.md` open question 11 |
| C3 | Items owed by companions after round 3 | consistency | All four marked done with where each landed (`site-as-data.md` 5.2/8.3/3.2; `isolation-aws.md` 4.5 and 4.4; `guarantees.md` 3.3, 4.4, 7 item 1; `bff-kernel.md` 8 step 7) |
