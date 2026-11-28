# Tenant code: tenants shipping their own JavaScript and CSS

Status: proposal (ST-28), revised after adversarial review round 1 and the owner's decisions of
2026-11-28. Nothing here is built. Statements about today cite the code read at `d4b49524`;
everything under "The design" is proposed.

Companion documents: `site-as-data.md` owns the site's data model and the live-update path (notices,
manifests); `guarantees.md` owns the inventory of proofs and what each one covers; `seeding.md` owns
the seeding tooling; `bff-kernel.md` owns the proposed pure BFF kernel and its generated edge table;
**`isolation-aws.md`** (ST-32, being drafted) owns physical separation on AWS: registrable domains,
AWS accounts, CloudFront, the staff console's placement and passkey-only manage sign-in. This document
owns the boundary around code a tenant writes.

## 1. The requirement, and where it collides with today's decisions

The owner's requirement: a tenant may ship its own JavaScript and CSS and see it live on its site. The
platform does not care what that code does to the tenant's own site. It must not be able to affect
(a) the runtime processes, (b) the store, (c) other tenants, (d) the platform's own screens (sign-in,
account, desk/admin, settings, Lab, reports), (e) platform staff, or (f) the tenant owner's control of
the tenant.

Three recorded decisions already speak to tenant code, and the requirement goes past two of them:

- **NG-3 / D-506** (`specifications/intent.jsonc:1352`, `:1488`): no tenant code runs in a platform
  process. The design keeps this unchanged: tenant JS and CSS are bytes the server stores and serves,
  never parses as code, never executes.
- **D-FE-14** (`specifications/frontend.jsonc:19`, described in `docs/frontend.md:661-686`): a tenant
  script is a WebAssembly module in a dedicated worker in a sandboxed iframe on its own origin under
  `default-src 'none'`, with no network, timers, DOM or storage; it returns a UI tree the kernel
  renders through the closed DOM vocabulary. Requirements fe-020..fe-026 (`frontend.jsonc:46-52`).
  This is a *widget* model: tenant logic inside platform pages. It does not let a tenant ship a site
  whose DOM and CSS it controls. Nothing of it is built (`docs/formal-verification.md:968`: "no
  `iframe` is created"). Note: fe-020..fe-023 are marked `"realisation":"checked"`
  (`frontend.jsonc:46-49`) with no code, test or Lean file behind them; only fe-024..fe-026 have a
  model (`lean/Strata/Client/Dom.lean:305-329`). That over-claim is passed to `guarantees.md`.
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
| The tenant comes from the request's host name only. Static map `STRATA_SITES` first, then a list learned from the backend's `/internal/platform/hosts`, refreshed when older than 60 s, believed for up to 600 s when the backend does not answer, misses rate limited to one call per 5 s | `crates/bff/src/lib.rs:107-116` (`site_of`); `crates/bff/src/hosts.rs:1-17, 150-167`; `crates/bff/src/main.rs:8-32` |
| A host binding holds only `origins`; no kind, no verification, no certificate state. The spec's `domain-binding` / `bind-domain` (owner, step-up 15 min) is not implemented. No default host naming exists: `create_tenant` binds whatever single origin the caller gives | `crates/backend/src/hosts.rs:50-54, 104`; `crates/backend/src/provision.rs:33-50, 75-76`; `specifications/boundary.jsonc:271-272, 2604, 3008` |
| One origin serves everything for a tenant: `/api/*` (about 100 routes: session, sign-in, factors, passkeys, members, settings, Lab, reports, files, webhooks, mail, ledger, identity, operations, dev), `/ws`, `/federation/oidc/callback`, `/federation/saml/acs`, `/token`, `/introspect`, `/keys`, `/.well-known/jwks.json`, `/webhooks/inbound/:endpoint`, `/scim/v2/*`, `/files/...`, `/assets`, `/media`, and every page by the `page` fallback | `crates/bff/src/routes.rs:3360-3500` (`router`) |
| **Site and manage share wire routes.** Settings saves are record writes: `save-site-settings` is `POST /api/records` with `{op: update, object: publication}`, the same route and backend call (`/internal/mutate`) as writing a post or a comment; the template's `editor` role may update `publication`. Desk, settings, Lab and reports views are all `GET /api/view`, differing only in the `path` parameter | `web/src/generated/contracts.js:549, 841`; `tenants/_templates/publication.json:28, 70`; `boundary.jsonc:506, 509` (`read-desk-view`, `read-settings-view`, `bffRoute: "GET /api/view"`); `crates/backend/src/ops.rs:302` (`mutate`), `:874` (`view`) |
| The desk capability is checked only in the BFF's `/api/view` handler by path match. The HTML `page` fallback calls `view_model` without it; the backend `/internal/view` relies on read policy | `routes.rs:1640-1661` (`view`, `desk_capability`); `routes.rs:2366-2389` (`page`); `crates/backend/src/ops.rs:874` |
| The backend gate runs two hand-written tables, both **fail open**: `precheck::admit` returns `Ok` for a path with no rule; `quota::admit` returns `Ok` for a path not in `ROUTES` (21 entries out of 103 registered `/internal` routes) and lets the call through when a counter cannot be reached | `crates/backend/src/http.rs:1184-1197` (`gate`), `:1209, 1482`; `crates/backend/src/precheck.rs:98-111`; `crates/backend/src/quota.rs:81-116, 320-330` |
| Session cookie `__Host-strata_sid`: `Secure; HttpOnly; SameSite=Strict; Path=/`, no `Domain`; the backend stores its SHA-256 | `crates/bff/src/lib.rs:41-43`; `routes.rs:113-118` (`host_cookie`), `339-345` |
| The request token is readable by page script: it is in `GET /api/session` (no guard) and in the page's bootstrap JSON. A token for a browser without a session is `HMAC(secret, tenant)`: bound to the tenant, not the host | `routes.rs:347-357, 572-589, 2439-2445`; `crates/bff/src/token.rs:1-12, 71-92` |
| Origin check: `Origin` must be a configured or learned origin **and** belong to the same tenant as the host; nothing knows a host's kind. Writes also need `x-csrf-token`; the socket takes it as `?csrf=`. The BFF has no CORS handling at all | `routes.rs:235-254` (`origin_site`, `origin_allowed`), `375-396`, `510-540`, `2261-2290` (`socket`); no `cors`/`access-control` in `crates/bff/src` |
| A `tenant` named in a query or JSON body that differs from the host's tenant is refused before the handler | `routes.rs:411-507` (`names_another_tenant`, `json_after_guards`) |
| Response headers on everything: CSP `default-src 'self'; script-src 'self'; ...; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types strata-worker` (+ `upgrade-insecure-requests` and HSTS `includeSubDomains` when any origin is https), `Permissions-Policy`, `nosniff`, `Referrer-Policy: same-origin`, `X-Frame-Options: DENY`. No COOP/COEP/CORP on pages | `routes.rs:2554-2660`, policy string at `:2610`, HSTS `:2611-2618`, XFO `:2633` (`docs/frontend.md:126` cites `:2530`, stale) |
| Browser architecture: the main thread issues no application requests; a module worker owns fetch and the one WebSocket | `web/src/main.js:1-19`; `web/src/worker/main.js:1-104`; `web/src/trusted-urls.js:1-71` |
| Live update: schema notices make the kernel re-read the manifest; other notices re-read the view | `web/src/kernel/update.js:606-632` |
| OIDC: start stores the PKCE verifier server-side and the hash of a binding nonce; the nonce goes only into a `__Host-`, `HttpOnly`, `Strict` cookie, and redemption checks it. The callback moves `state` and `code` into the **fragment** of `/login` for the page to post back | `crates/backend/src/signin/oidc/mod.rs:6-13, 177-196`; `routes.rs:924-1040` |
| SAML: the ACS moves `SAMLResponse` and `RelayState` into the fragment of `/login`; also bound by a `Strict` binding cookie, but the base64 assertion discloses identity attributes to any script on the page | `routes.rs:1062-1112` |
| Magic links, invitations and recovery mails are built from the caller's origin as `{origin}/login#...` and redeemed at that origin | `crates/backend/src/signin/link.rs:89-98`; `invite.rs:69-70`; `recover.rs:140-146` |
| Passkey relying party id is the host of the origin the person is at | `crates/backend/src/signin/passkey.rs:8-10, 57-84` |
| Step-up: role assignment, team members, invitations, passkeys, TOTP, recovery codes, erasure, subject export, products need an authentication within 15 minutes from the same network | `crates/backend/src/signin/stepup.rs:44-70`; `http.rs:553-572`; `app.rs:133` |
| Accounts are per tenant. No platform-staff identity or impersonation exists | `crates/storage-api/src/lib.rs:460-471`; no `staff`/`impersonat` in `crates/backend/src` |
| Files: content sniffed against an allow-list refusing HTML, SVG, XML; scanned by a `Scanner` trait (dev scanner: EICAR only); delivered with `default-src 'none'; sandbox`, `nosniff`, CORP `same-origin` | `crates/backend/src/files/storage.rs:1-14`; `sniff.rs:24-44`; `scan.rs:1-40`; `deliver.rs:1-12, 116-127`; `routes.rs:2618-2621` |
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
| **A1 Malicious tenant owner** | Publishes any JS/CSS/HTML; registers domains; signs up many tenants; controls DNS of its custom domain; lures visitors, other tenants' members and staff to its site; drives the browsers of its visitors |
| **A2 Tenant editor escalating against the owner** | Holds content/design capabilities but not ownership; wants owner powers (roles, domains, code publish, erasure, billing) |
| **A3 Compromised tenant** | Holds the owner's session or credentials, or is a supply-chain compromise inside the tenant's own JS (a declared third-party script) |
| **A4 Visitor** | Anonymous or signed-in member of one tenant; any HTTP client; may also be another tenant's owner |
| **A5 Member content author** | A member or commenter of the tenant whose content becomes script on `S_t` because tenant code (or `runtime: none`) renders it unsafely; then runs with the site rights of whoever views it, the owner included |

| # | Target | Threat | Control | Status |
|---|---|---|---|---|
| T1 | Runtime processes | Code execution via release files; parser bugs; exhaustion | Release files are opaque bytes: hashed, size-checked, UTF-8-checked, never parsed, bundled or rendered server-side. No server-side execution or rendering of tenant JS, ever in this design (section 6) | NG-3 holds today; the release path keeps it (4.6) |
| T2 | Store | Bulk reads/writes through the API | Per-tenant read budgets and quotas; site role ceiling caps what site sessions can write (4.2) | `query_budget.rs:1-14` holds; ceiling is work |
| T3 | Other tenants' data | Read/write another tenant's data from site code | Host-derived tenant, per-tenant origin check, `tenant` input refused if it differs, per-tenant accounts | Holds: `routes.rs:235-254, 411-507`; `storage-api/src/lib.rs:460` |
| T4 | Other tenants' members | A's code uses a B member's session | Origin plus request token on every write and socket, and no CORS so A cannot read B's responses (holds today). The PSL listing (B is another *site*) is defence in depth: with `Lax` site cookies, top-level navigations from A carry B's cookie anyway (4.2) | Holds today: `routes.rs:235-254, 2261-2290`; PSL is work |
| T5 | Platform screens | Site code reads passwords, assertions, tokens; drives admin routes | Platform screens and sign-in never served on a site origin; redirect hand-off whose code tenant script never observes (4.2) | Work |
| T6 | Owner's control | A2/A3/A5 code acts with owner rights when the owner browses the site | Site sessions: manage operations never admitted; capabilities capped by the site role ceiling (default: member); site session minted only after a user gesture on `M_t` | Work |
| T7 | Platform staff | Staff visiting a tenant site are attacked | Staff realm and console on its own registrable domain; placement owned by `isolation-aws.md` | Work; no staff identity today |
| T8 | Browser cache and privacy | Site code reads cached data and keys | No platform persistent cache or key material on a site-code origin (4.12) | Design change to `docs/frontend.md` |
| T9 | Shared capacity | Site code makes every visitor hold sockets or loop requests | Per-tenant fair share under contention, per-owner aggregate across tenants (4.8) | Work |
| T10 | Phishing of platform and manage credentials | A1 hosts a fake platform sign-in | **Structural, not detection:** owned by `isolation-aws.md` (physical separation, domains, AWS accounts, passkey-only manage sign-in). No detection, kill switch or liability clause is the control | Owned there |
| T11 | Cookie tossing / fixation | A site sets a `Domain=` cookie covering another host | All platform cookies `__Host-`; site hosts on PSL-listed or custom registrable domains, never same-site with manage or staff | `__Host-` holds today (`routes.rs:113-118`); domains are work |
| T12 | Framing | Site frames `M_t` | `frame-ancestors 'none'`, `X-Frame-Options: DENY`, plus COOP `same-origin` on `M_t` and `P` | CSP holds (`routes.rs:2610, 2633`); COOP is work |
| T13 | Sign-in hand-off | Tenant script observes or forges the site code | Code never reaches a document on `S_t`; attempts registered server-side; verifier never chosen by the browser (4.2) | Work |
| T14 | Targeted DoS of one tenant | A's visitors' browsers flood B to exhaust B's per-tenant budget | Fetch Metadata filter before charging; charge the initiating tenant; fair share, not hard ceiling (4.8) | Work |
| T15 | PSL gap | Browsers without the PSL entry treat all default site hosts as one site | Code on default hosts only once the entry is in current stable browsers; CORP/COOP; cookie size bound (4.1) | Work |

## 4. The design

### 4.1 Origins

| Origin | Example | Serves | Code allowed |
|---|---|---|---|
| **Site** `S_t` | today's host of the tenant (decision 6), `fieldnotes.strata-sites.example`, or a custom domain | Public and member pages, `/api` and `/ws` for the *site surface* only, `/_strata/*`, release assets until the CDN move (4.13) | Tenant code, plus the platform runtime if the tenant keeps it |
| **Manage** `M_t` | new host per tenant, e.g. `fieldnotes.<manage domain>` | Sign-in (all methods, OIDC callback, SAML ACS and metadata), account, factors, passkeys, sessions, desk, settings, Lab, reports, members, domains, releases, safe mode | Platform code only; tenant widgets only through the sandbox (4.5) |
| **Widget** `W` | `<random>.strata-widgets.example` | D-FE-14 sandbox documents | Tenant Wasm, opaque origin |
| **Assets** `C_t` | later: `a-<label>.strata-assets.example` (4.13) | Release files only | None runs in its own document (`sandbox` CSP) |
| **Staff** `P` | its own registrable domain, chosen in `isolation-aws.md` | Staff console | Platform code only |

The registrable domains (which ones, which AWS account serves each, whether the manage domain is
PSL-listed so each `M_t` is its own site) are `isolation-aws.md`'s. This document requires: no site
host is same-site with any manage or staff host; `P` is not same-site with any `M_t` (B-F7); default
site hosts and the asset domain are PSL-listed.

**Host binding** gains a kind and code state, versioned as one snapshot:

```json
{ "host": "fieldnotes.strata-sites.example", "tenant": "fieldnotes",
  "kind": "site", "origins": ["https://fieldnotes.strata-sites.example"],
  "verified": true, "certificate_state": "issued",
  "code": "enabled", "hold": null, "epoch": 41, "kind_since": 1764300000000 }
```

`kind` is `site | manage`. `epoch` increases on any change to a binding of the tenant; the BFF
serves tenant code on a host only when one snapshot says `kind: site`, `code: enabled`, `hold: null`.

**Kind-aware origin check (A-F3, B-F2).** `origin_allowed` today compares tenants only
(`routes.rs:245-254`), so `S_t` would be an accepted origin on `M_t`, for `/api` and for `/ws` (which
has no CORS protection at all). Proposed: an origin is accepted on a host only if it is bound to the
same tenant **and the same kind**. The anonymous request token becomes `HMAC(secret, tenant | origin)`
(`token.rs:71-92` gains the origin), so a token fetched on `S_t` is worthless on `M_t`. Invariants,
each an isolation-suite case: no CORS response header on `M_t` or `P`, ever; from `S_t`, `fetch` and
`new WebSocket` to `M_t` both refused by the server (not only by the browser).

**Host-kind routing.** Every BFF route is tagged with the kinds it answers on (in `bff-kernel.md`'s
edge table, one comparison in `route`); a route on the wrong kind answers 404. The BFF forwards the
**host** to the backend in `x-strata-host` (set in `envelope` after dropping any browser copy, as
`x-strata-source` is today, `routes.rs:2554-2561`). The backend resolves kind from its own bindings
and does not trust a kind computed from the BFF's cached directory (B-F4); a stale BFF can then
misroute a page, but cannot get a manage operation admitted from a site host.

**PSL and its gap (B-F8, A-F8).** A new PSL entry reaches visitors only as each browser ships it.
Until then, for those visitors, default site hosts are one site: cookie bombing of other tenants by
`Domain=` cookies, shared renderer processes, shared partitioned storage. Controls:
- tenant code is enabled on a default host only once the entry is in the current stable Chrome,
  Firefox and Safari; until then code needs a verified custom domain;
- `Cross-Origin-Resource-Policy: same-origin` on `/api`, `/_strata/*` and HTML on all hosts;
  `Cross-Origin-Opener-Policy: same-origin` on `M_t` and `P`, `same-origin-allow-popups` on `S_t`
  pages by default (a release may relax it for its own site);
- cookie bombing makes a request fail on header size before the BFF can drop foreign cookies, so
  the bound is enforced at the edge: a `Cookie` header over the bound is reduced to the platform's
  own `__Host-` cookies there (`isolation-aws.md` places the edge); the BFF reads only its own
  cookie names.

These are browser-enforced and stated as such in `guarantees.md`; none is a server guarantee.

### 4.2 Sessions, surfaces and sign-in

**Two session scopes.** A session row gets `scope: site | manage`, its origin and, for site sessions,
the parent manage session. Cookies: `__Host-strata_site` on `S_t`, `SameSite=Lax` (decision 4);
`__Host-strata_sid` on `M_t`, `SameSite=Strict`. Both host-only, `Secure`, `HttpOnly`. With `Lax`, A's
page can open B's pages signed in by top-level navigation (B-F11): every state change on `S_t` stays
non-GET except the code redemption (which is single use and bound, below), and the cross-site leak
residual (frame counting, timing) is accepted and mitigated by COOP on member pages.

**Where surface is decided (A-F1, A-F2).** A per-contract tag is not enough: one contract
(`/internal/mutate`, `/internal/view`) serves both surfaces today. Surface is decided on three keys,
in the backend:

| Key | Where declared | Default | Checked in |
|---|---|---|---|
| Operation (internal route) | `surface` on the contract in `boundary.jsonc` (decision 5); compiled to a route table | `manage` | New third layer of `gate` (`http.rs:1184-1197`), after `precheck`, before `quota` |
| Object type (for record writes and reads) | `surface` on the object in the tenant schema (product file); platform objects such as `publication` fixed to `manage` | `manage` | `ops::mutate` per intent (`ops.rs:302`), `ops::view` per row source |
| View (for `/internal/view`) | `surface` on the view / screen in the spec (`screen-desk` etc.) and in tenant UI manifests | `manage` | `ops::view` (`ops.rs:874`), so the `page` fallback is covered too (A-F7) |

The surface gate is its own check, **deny by default and fail closed**: every registered internal
route must have a row (`Fixed(surfaces)` or `PerObject` / `PerView`, which defer to the ops check);
an unmapped route is refused with `forbidden`, kind `wrong_surface`, audited; a session lookup that
fails refuses. It does not share the quota path, which stays fail-open for availability. A test
walks `router` (`http.rs:1209`) and fails on any route without a row; the table is generated once
contracts carry their backend path (`bff-kernel.md` §4.2 adds `backend`), hand-written with that test
until then. `ROUTES` and `precheck`'s table stay what they are; they are not the surface control.

Which surface a request is on comes from the host's binding kind resolved by the backend from
`x-strata-host`, and the session's scope; the request is on `site` if either says `site`.

**Classification (decision 5).** Contracts default to `manage`; a contract is `site` only by an
explicit entry. Site keeps a visitor's own actions:

| Family | Surface |
|---|---|
| `read-view` and search on site-tagged views; aggregates those views show; `subscribe`; `read-session`; sign-out; release manifest | site |
| Record writes on site-tagged object types within the ceiling (comments, own profile) | site |
| File upload/sign for member content within quota | site |
| Own subject-rights requests (export, erasure of oneself) | site and manage |
| Desk, settings, Lab, reports views; any write to platform objects; members, roles, invitations; schema, products; domains; releases; safe mode; webhooks; mail sending; ledger operations; automation; operations invoke; factors, passkeys, sessions list/revoke; recovery; step-up | manage |
| `/webhooks/inbound/:endpoint`, `/token`, `/introspect`, `/keys`, `/.well-known/jwks.json`, `/scim/v2/*` | service (machine callers): answered on the manage host only, never on `S_t` |
| `/api/dev/:action` | development only; manage |

A generated test fails if any contract with an admin `requires`, a `stepUp`, or a mail side effect
is tagged `site` (B-F13, B-F15). The tagging is reviewed, not proved.

**Site role ceiling (B-F3).** A site-scoped session exercises `capabilities(role) ∩ ceiling(tenant)`.
The ceiling is tenant-declared on `M_t`; default: the tenant's member role. In-place editing on the
site by editors or the owner is opt-in and confined to object types the owner lists. Bulk writes
(more than one record per intent), deletes, and reads of views holding member lists or personal data
are `manage` regardless. So code an editor slips in, a compromised third-party script, or an A5
stored XSS acts with at most the member-level site rights of whoever is browsing. The previous text
said an editor's path "through content" is kept inert by the renderer: false on a site with code,
where tenant code renders content; the ceiling is what bounds it.

**Redirect sign-in (redesigned after B-F1).** Passwords, passkeys, OIDC and SAML happen only on
`M_t`. The protection is that **tenant script never observes the code, and never chooses the
verifier**; the verifier is the second line.

1. **Begin at `S_t`.** A site link to `S_t/_strata/sign-in?next=/members`. The BFF draws a 256-bit
   verifier, calls `/internal/site-sign-in/begin {challenge: SHA-256(verifier), next}`; the backend
   stores an attempt `(id 128 bits, tenant, site origin, challenge, next, expires 300 s)` and returns
   `id`. The BFF sets `__Host-strata_pkce=<verifier>` (`HttpOnly; Secure; SameSite=Lax; Max-Age=300`,
   overwriting any value present) and answers a bodyless 303 to `M_t/sign-in?attempt=<id>`. A
   challenge never travels in a URL and `M_t` accepts only attempt ids, so a flow cannot be started
   in a browser with a verifier the attacker knows.
2. **Sign in on `M_t`, then consent.** The `Strict` manage cookie is absent on this cross-site
   arrival (B-F9), so the `M_t` page reads its session same-origin after load. Signed in or after
   signing in, the page shows "Continue to <site> as <name>" and issues the code only on that click
   (closes silent minting, B-F3). OIDC redirect URIs and SAML ACS are `M_t` addresses.
3. **Issue.** On the click, the backend binds the attempt to a site code (256 bits, 60 s, stored
   hashed with principal, auth time, factors) and `M_t` 303s to `S_t/_strata/session?code=<code>`.
4. **Redeem at `S_t`.** The BFF posts `{code, verifier}` to `/internal/site-sign-in/redeem`. The
   backend marks the code spent **before** checking anything else (first presentation burns it,
   whatever the outcome), then checks `SHA-256(verifier) = challenge`, the origin and expiry, creates
   the site session, and the BFF sets `__Host-strata_site` and clears the PKCE cookie.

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

**Residual: login CSRF on the tenant's own site.** Tenant script can set a `__Host-strata_pkce`
cookie it chose (script may set a non-`HttpOnly` `__Host-` cookie, or evict the `HttpOnly` one by
jar overflow) and present a code the attacker obtained in its own browser, signing the visitor into
the attacker's account on `S_t`. This needs no platform secret, reaches nothing outside the tenant's
own site, and gives tenant code nothing it lacks (it already controls the page). Accepted and stated.

Sign-out on `S_t` ends the site session only; revoking a manage session revokes the site sessions
minted from it.

Alternatives rejected: a shared `Domain=` session cookie (gives every site the session); silent
iframe or `postMessage` hand-off (needs `M_t` frameable, broken by cookie partitioning);
fragment-carried token (readable by tenant script before anything else runs). Today's `/login`
fragment pattern is safe for OIDC because of the `HttpOnly` binding cookie (`oidc/mod.rs:177-196`);
it moves to `M_t` because same-origin script reads typed passwords and SAML attributes.

### 4.3 What `S_t` serves

With `code: enabled` the BFF at a site host:

- serves `GET /` and page paths with an HTML shell from the current release: the release's `index`
  template (decision 2) or the platform shell with the release's styles and modules appended; the
  bootstrap JSON (`routes.rs:2439-2470`) carries a site-scoped session view and a site request token
  only. Every shell: `Cache-Control: private, no-store` (B-F19);
- serves release assets under `/_t/r/<release>/<path>` (4.13); `/_strata/sdk.<hash>.js`,
  `/_strata/sign-in`, `/_strata/session`, `/_strata/release`; `/api/*` and `/ws` for site rows;
- answers 404 for every manage and service route: `/login` (303 to `/_strata/sign-in`), `/desk*`,
  `/settings`, `/lab`, `/reports`, `/federation/*`, `/scim/*`, `/token`, `/introspect`, `/keys`,
  `/.well-known/jwks.json`, `/webhooks/*`, `/invite/accept`, `/recovery/*`;
- refuses cross-site non-navigation requests to `/api`, `/ws`, `/_strata/*` before any charge
  (`Sec-Fetch-Site: cross-site` with `Sec-Fetch-Mode` other than `navigate`), and requests with
  `Sec-Fetch-Dest: iframe` to pages whose release forbids framing. A filter, not a guarantee.

Invariant (B-F17): no response on `S_t` outside release JS and `/_strata/sdk.*.js` has a JavaScript
`Content-Type`; all carry `nosniff`. `script-src 'self'` is safe only under that invariant.

CSP on `S_t` with code is built by the platform from the release's declared needs and the deployment's
asset base:

```
default-src 'self'; script-src <asset base> <declared https origins>; style-src <asset base> 'unsafe-inline'?;
img-src 'self' <asset base> data: <declared>; connect-src 'self' <declared>; font-src <asset base> <declared>;
frame-src <declared>; worker-src <asset base>; object-src 'none'; base-uri 'self'; form-action 'self';
frame-ancestors <declared or 'none'>
```

Declared origins are owner-declared `https://` hosts, at most one wildcard label, never a platform
domain; each is shown in the release diff on `M_t`; subresource integrity is optional per origin
(decision 7). `report-uri`/`report-to` are never emitted. `require-trusted-types-for` is the tenant's
opt-in. `S_t` without code keeps today's CSP verbatim (`routes.rs:2610`).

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
`Allowed`, not what the person sees: tenant modules share the main thread, can wrap `Worker` and
`postMessage` and rewrite the DOM (`lean/Strata/Browser/Types.lean:14-15`, B-F12). Security on such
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
bytes are content-addressed under `<root>/tenant-<id>/release/<2>/<sha256>` (discipline of
`files/storage.rs:1-14`), not through the file delivery path (`deliver.rs` forces `sandbox`, right for
user files, wrong for scripts).

Publish checks (none interprets code): hashes match; types from a fixed list (`text/css`,
`text/javascript`, `application/json`, `font/woff2`, `image/png|jpeg|webp|avif`, `image/svg+xml` as
image only, `text/html` for `index` only); UTF-8 for text; sizes within quota; CSP declarations valid
and free of reporting directives. An `index` template is served as-is with exactly two literal
substitutions: `<!--strata:bootstrap-->` (as `page` does today, `routes.rs:2448-2475`) and the token
`%STRATA_ASSETS%`, replaced by the release's asset base. No template language.

Upload uses **separate `manage`-only contracts** (`start-release-upload`, chunks, finish) whose store
kind is fixed at start, never the file upload contracts (B-F18); then
`publish-release { manifest }` commits the manifest and moves the pointer in one intent.

### 4.7 Permission, audit, rollback, safe mode, platform hold

- **Capability `site-code-publish`**, owner role only, not grantable (spec constraint at bundle time).
  `publish-release`, `rollback-release`, `set-site-code` (`enabled | safe | none`) require it, a
  15-minute step-up (`boundary.jsonc:271`, `stepup.rs:44-70`) and the manage surface. No second
  approval by default; an optional per-tenant setting "require two owners" makes a publish pending
  until a second owner approves (decision 1).
- **Always on publish:** step-up, an audit entry via `change_audit` with old and new release hash
  (`change_audit.rs:1-12`) in the tamper-evident chain (`audit_log.rs:1-10`), a notice by mail and on
  `M_t` to every owner, and a one-click rollback link on `M_t` (never in the mail: mailed links carry
  no authority).
- **Rollback** moves the pointer to any retained, unblocked release. One intent, one `release`
  notice.
- **Safe mode** serves `S_t` with the platform shell and today's CSP and no tenant files. `M_t` never
  runs tenant code, so a broken site always has a working admin.
- **Platform hold** (operational tool, not a phishing control, decision 3): staff on `P` set
  `hold: {reason, by, at}` on the binding, which serves safe mode and which no owner contract clears
  (B-F6); staff may mark a release `blocked`, which rollback refuses and the asset origin answers 410.
  On hold the backend pushes an invalidation to every BFF (no waiting for the 60 s list refresh),
  purges the CDN prefix `/r/<release>/` once there is a CDN, and `S_t` sends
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
tenants of one owning account bounds A1's sybil tenants. Read cost stays per tenant
(`query_budget.rs`).

### 4.9 Live reload and release telemetry

`publish-release` emits a notice of kind `release` with the hash only (`site-as-data.md`). CSS: the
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
`includeSubDomains` whenever any origin is https (`routes.rs:2611-2618`), which becomes per host.

### 4.11 Platform staff

Staff never hold a session on any `S_t` or `M_t`: a staff realm separate from tenant accounts,
sessions only on `P`, staff actions through `service`-surface contracts naming the tenant, audited in
the tenant's chain. `P`'s registrable domain, AWS account and sign-in are `isolation-aws.md`'s; this
document requires only that `P` is same-site with no `S_t` and no `M_t`. Support impersonation, if
ever added, mints a manage session on `M_t` with a banner, owner consent and audit, never a site
session.

### 4.12 The browser cache and privacy

The proposed encrypted cache (`docs/frontend.md:174-221, 566-620`) does not protect against code in
the origin (`Privacy.lean:18-20`). **No platform persistent cache, device secret or key share exists on
a site-code origin.** The platform kernel on `S_t` runs memory-only. What tenant code stores in its
origin is the tenant's business.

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

The shell emits `crossorigin="anonymous"` on every asset tag and the optional `integrity` from the
manifest hash, valid same-origin today and cross-origin later.

**Cache key**: host plus path only. Query strings are stripped, cookies and request headers are not
part of the key (only `Accept-Encoding`, normalised). Requests to the asset base carry no
credentials and the origin ignores any. Assets are public by design; nothing member-only is a release
file.

**Origin and auth.** Today the BFF answers `/_t/r/<release>/<path>` by looking up the manifest and
streaming the hashed bytes. Later the CDN's origin is a platform asset service (or a bucket keyed by
hash plus a path-to-hash lookup) reached only by the CDN with an origin credential; distribution,
account and origin auth are `isolation-aws.md`'s (CloudFront). The origin answers 410 for a `blocked`
release and for one out of retention; a hold purges `/r/<release>/`.

**Path URLs, not hash URLs.** `isolation-aws.md` §4.4 currently sketches `/_t/<sha256>.<ext>`
served by a `cf-site` behaviour on the page's own host, and recommends against a separate CDN domain.
Its same-host placement is one value of the asset base above and needs nothing different here. Hash
URLs were rejected for the URL scheme: they break relative references inside CSS and modules unless
the tenant's tooling rewrites every reference to the platform's hash, and they need an absolute
prefix if the base ever changes. The cost of path URLs is that an unchanged file is fetched again
after each release; accepted. The owner's decision requires the separate PSL-listed domain to be
possible, which the base and the day-one CORS/CORP headers keep. The two documents must converge on
this scheme in round 2.

**The move.** Switch the tenant's asset base and widen `S_t`'s CSP (the platform builds it from the
base, 4.3). Pages already open keep loading `https://<S_t>/_t/...`, which keeps answering (or 308s to
the CDN) for the retention period. Releases, the SDK API and tenant code are unchanged. Once the
move is done no tenant bytes are served on `S_t`, which also retires the service-worker scope
argument in 4.2.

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

New properties (proof side in `guarantees.md`):

1. **Surface separation**: no request on the site surface is admitted to an operation, object type
   or view whose surface excludes `site`; any unmapped route is refused. Lean model over (scope, host
   kind, surface) is true by construction once the table is data; the security is in the tagging,
   which is reviewed, plus the generated tests of 4.2 and the router-completeness test.
2. **Host-kind routing**: no manage or service route answers on a site host, page fallback included.
3. **Code redemption**: a site code is spent on first presentation, redeemable only with the verifier
   of a server-registered attempt, only for its origin, within 60 s. The model covers single use and
   binding; **non-observability is a browser fact**, covered only by the isolation suite.
4. **No platform secrets on site origins**: no manage cookie, manage request token or device secret in
   any `S_t` response.
5. **Kind-aware origins**: an `S_t` origin and token are refused on `M_t` for `/api` and `/ws`.

The `tenant-isolation` Playwright project, a gate for step 7: a hostile release that reads
`__Host-strata_sid`, calls every manage contract and every manage view through `/api/records` and
`/api/view`, opens `/ws` on `M_t` and on another tenant, frames `M_t`, tosses `Domain=` cookies,
forges a sign-in attempt and tries every code-observation channel of 4.2, registers a service worker,
floods another tenant, and reaches `P`. Every attempt must fail.

## 6. Server-side tenant code: deferred

Tenant functions as metered Wasm in a separate process pool with kernel-only imports are deferred:
NG-3 and D-506 rule them out (`intent.jsonc:1352, 1488`); an engine escape reaches store credentials
unless process isolation is perfect; kernel decisions are replayable (`lab.rs:408-460`) and tenant code
in that path would need deterministic execution; there is no scheduler or billing for it. **This
design never needs server-side rendering of tenant code**: `runtime: none` sites render in the browser
from the bootstrap and SDK. `site-as-data.md` open question 1 should read accordingly (B-F14). If
revisited, the boundary is the widget's: kernel-only imports, a named principal's permissions,
fuel/memory/time caps, kernel-validated output, its own process.

## 7. Migration and build order

Each step ships behind the per-tenant `code` setting.

1. **Spec**: D-FE-15, narrowed K-12 and D-204, `surface` on contracts (default manage), on objects and
   views, capability `site-code-publish`, `release` record and notice, binding `kind`/`code`/`hold`/
   `epoch`, session `scope`, site role ceiling. Correct fe-020..023's `checked`.
2. **Surface gate** in the backend, deny by default, with the router-completeness test, per-object and
   per-view checks in `ops::mutate`/`ops::view`. All existing sessions `manage`.
3. **Kind-aware origin check and host-bound request token**; isolation cases for `/api` and `/ws`.
4. **Cutover (decision 6): the current host becomes the site host.** No production users exist, so
   breaking credentials is acceptable; the cutover makes the break total rather than partial. Per
   tenant, in order:
   1. Provision `M_t` (`provision.rs` binds both, `hosts.rs:104`); point OIDC redirect URIs and SAML
      ACS at `M_t` (`oidc/mod.rs:194`).
   2. Mailed links are built from the tenant's manage binding, never the caller's origin
      (`link.rs:98`, `invite.rs:69-70`, `recover.rs:145`), an invariant with a test (B-F15).
   3. Revoke every session, outstanding sign-in link, invitation and recovery record of the tenant,
      and every passkey whose rpId is the old host. `M_t` refuses any assertion whose rpId or origin
      is a site host. People re-enrol on `M_t`.
   4. Change the old host's binding to `kind: site` with a new `epoch`, `code: none`. The backend
      resolves kind itself (4.1), so a BFF holding a stale list can misroute a page but never get a
      manage operation admitted.
   5. Code may be enabled on that host only after `kind_since + max_stale` (600 s) has passed and
      every BFF instance has reported the epoch; the publish contract checks both.
   With these, none of B-F4's risks remains, and the decision stands.
5. **Redirect sign-in** (4.2), `/_strata/*`, host-kind route tags, COOP/CORP headers, Fetch Metadata
   filter, fair-share caps.
6. **PSL listing** of the default site domain and the asset domain; code on default hosts only once
   current stable browsers carry it.
7. **Releases, CSS only**, then **JS and the SDK**, behind the `tenant-isolation` gate. Assets served
   from `S_t` under the 4.13 scheme and headers from day one.
8. **Custom domains** with per-host HSTS.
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
5. *Which contracts are site?* **Decided:** contracts default to manage; site only by explicit entry;
   site keeps a visitor's own actions. Implemented on operations, object types and views (4.2).
6. *Which surface gets the current host?* **Decided:** the current host becomes the site host; manage
   gets a new host. Cutover in step 4.
7. *Third-party script origins?* **Decided:** allowed, owner-declared, shown in the release diff, SRI
   optional (4.3, 4.6).
8. *Platform runtime on `S_t`?* **Decided:** both modes; `platform` default, `none` for fully custom
   sites; platform DOM-safety claims explicitly do not hold on pages with tenant code (4.4).
9. *CDN?* **Decided:** serve from `S_t` now, with a designed seam (4.13), CloudFront per
   `isolation-aws.md`.

## 9. Open questions

1. Is the default site role ceiling the member role, or no signed-in writes at all until the owner
   opts in?
2. Should `P` and the manage domain be PSL-listed so each `M_t` is its own site (`isolation-aws.md`)?
3. Which browser versions define "current stable" for enabling code on default hosts before the PSL
   entry has spread, and is a custom-domain-only start acceptable commercially?
4. Is per-tenant fair share enough under contention, or does a paid plan need a reserved floor?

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
