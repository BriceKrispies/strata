# A kernel for the gateway (the BFF)

Workgraph ST-31. Status: design, revised after adversarial review rounds 1, 2 and 3, a consistency
pass across the six design documents (round C) and the owner's decision on crate ownership of
2026-11-28 (round C2), then a final consistency pass (round C3; log at the end).
Nothing here is built unless it carries a citation.

"Gateway" and "BFF" name the same process: the specification calls `crates/bff` the gateway
(`specifications/boundary.jsonc:18`, implementation notes `crates/bff`; D-27 in
`specifications/intent.jsonc:1456`). "Backend kernel" is `crates/kernel`, "frontend kernel" is
`web/src/kernel`. Where this doc needs something another design owns, it names the doc:
`site-as-data.md` (the site definition, its bootstrap, the route grammar), `tenant-code.md` (origins,
surfaces, releases, host bindings), `isolation-aws.md` (planes, CloudFront, accounts), `seeding.md`,
`guarantees.md` (proof levels L0/L1/L2 and what is proved today). What those docs had to change to agree
with this one is listed in section 11 (all done after round C3).

## 0. Summary

- No decision record, doc, spec entry or commit says the BFF should stay without a kernel (section 1).
- Almost every BFF decision is a pure function of the request head, configuration, the learned host
  list, the clock, random bytes and a few backend answers. Today those decisions are spread through
  about 100 async handlers that interleave them with I/O (section 2). The inventory found present-day
  defects (2.9): request bodies of up to 8 MiB are buffered before the origin and token checks, in the
  BFF and again in the backend; upload capability is refused before the body only by the BFF's
  `/internal/admit` call, and two capability requirements (`diagnostics-run`, `content-draft-read`) are
  enforced by the BFF alone; the BFF's rate keys do not aggregate IPv6.
- Proposal: a pure crate `crates/gateway-kernel` for edge security; page content (including the
  bootstrap, `shape_page`) moves to substrate, which `site-as-data.md` 1.3 also assumes (decided,
  owner decision 11, 2026-11-28). Each request is a small **state machine** `edge_step(Req, Event) -> (Req,
  Vec<Action>)`: the kernel decides every backend call, its order, and what each failure leads to; a
  generic shell driver performs the actions (section 3).
- **Authority moves to the backend.** The gateway enforces only browser-facing checks (host, plane,
  origin, request token, cookies, body limits, rates, headers). Capability, role, step-up, surface and
  the tenant binding are decided by the backend from one table generated from the contracts, in two
  phases: before the body for rows with one fixed contract, after parsing for rows where the backend
  picks the contract from the body (`/api/records` carries five contracts). `/internal/admit` and the
  hand-copied `Admission` literals are retired **row by row**, each only once a test proves the backend
  refuses at the same point (section 4.2).
- Making the backend the tenant resolver reverses specified behaviour: D15, `gwy-1400`, `gwy-1401`,
  `gwy-3064` and the gateway component's "Resolve tenant by host". The decision and spec edits are
  listed and costed (step 7); the choice itself comes from `tenant-code.md` 4.1.
- The generated edge table is keyed by **backend operation** `(plane, method, path pattern)` and uses
  `site-as-data.md` 5.2's columns and 5.3's grammar and precedence, with one extension for platform
  wildcards (4.3).
- The site gateway is **built in its own cargo invocation** with the site edge crate only, and a test
  scans the built binary; feature flags inside one workspace build would not keep manage rows out
  (4.5).
- Spec machines that already exist for the gateway (`gateway-session-flow-impl`,
  `gateway-outage-flow-impl`) are reused as generated steps after a bounded refactor that moves the
  `Machine` trait into a pure crate (3.6); host list and socket steps, which have no spec machine, are
  hand-written and tied to Lean.
- About 24-35 weeks of focused work in thirteen steps, plus 1-2 weeks for the machine refactor; the
  first seven steps (about 8-11.5 weeks) pay off without the rest (section 8).

## 1. Was the BFF kept kernel-free on purpose?

Searched: `docs/decisions.md` (D1-D22), `docs/architecture.md`, `docs/formal-verification.md`, the
specification files, `git log` of `crates/bff` (156 commits) and `docs/decisions.md`, and the
workgraph export `docs/workgraph/tasks.json`. **Nothing rules it out.**

| Source | What it says | Reads as |
|---|---|---|
| `docs/decisions.md` D10, D16, D17 | A shared `protocol` crate; CSRF by origin plus request token; first page bootstrapped, not server-rendered | Constraints on behaviour, not on structure |
| `docs/decisions.md:84-86` D15 | "The tenant comes from the host name in the BFF's own configuration" | A decision about **who holds tenant authority**; this design supersedes it (4.2, step 7) |
| `docs/architecture.md:39-40` | `backend`: "Imperative shell"; `bff`: "Browser-facing shell. Talks only to the backend's internal API" | A description of the prototype |
| `crates/bff/src/lib.rs:3-4` | "turns a browser request into a request to the backend's internal API, and decides nothing about the domain itself" | The nearest thing to a rationale. A gateway kernel keeps it: it decides edge policy, not domain rules |
| First commit `28c37bfb` (2026-11-18) | "Add the BFF: cookies, CSRF, origin checks, site resolution, projection, WebSocket relay", WG-4805 | No rationale |
| D-560 (`intent.jsonc:1532`) | "The gateway and the identity service are stateless ... the gateway holds only copies with a bound (K-5)" | A kernel with bounded soft state fits it |
| `behaviour.jsonc:14801`, `:15384` | Machines `gateway-session-flow` and `gateway-outage-flow`, `subject: gateway`, with `-impl` refinements, generated as target machines (`crates/model/src/lib.rs:70, 83`) | The specification already expects decision state machines in the gateway |

WG-5183 ("Serve the request edge from the generated authorizer, contracts and validations") is
cancelled as superseded by **WG-5425** ("Request edge and generated routes agree with the backend",
`ready`), whose first criterion is "Every shipped contract's route is authorized by the generated
authorizer; removing a hand-written check still refuses". WG-5262 is cancelled as resolved: its drift
example (the socket upgrading a visitor) was settled by changing the contract (`subscribe-events` is
`scheme: anonymous` under D-8260, `boundary.jsonc:325`, `intent.jsonc:1799`). Commit `ba40db97`
settled WG-5261/5262 by copying capabilities, roles and step-up into ten `Admission { ... }` literals
(six in `routes.rs`, four in `files.rs`; struct at `routes.rs:547-552`, its `admit` at `:554-570`) plus the path table
`desk_capability` (`routes.rs:1468-1479`). The drift mechanism remains.

## 2. Inventory of the decisions the BFF makes

"Pure" means a function of values the shell can hand over. Line numbers are `crates/bff/src/routes.rs`
unless another file is named.

### 2.1 Edge and envelope (every request)

| # | Decision | Where | Kind |
|---|---|---|---|
| E1 | Source address: TCP peer, or rightmost `X-Forwarded-For` hop that is not a trusted proxy, over **every** XFF line joined; browser `x-strata-source` dropped | `limits.rs:101-125`; `source_of` 2485-2502; 2556-2561 | Pure; peer is input |
| E2 | `X-Forwarded-For` with no trusted proxy: 400 outside development, warn once in development | 2564-2569, 2524-2552 | Pure decision; once-only flag is a log effect |
| E3 | Host list: believe a learned list only while younger than 10 x max age; fetch when aged or on a miss, one fetch at a time (tokio mutex plus re-check of `due`); drop malformed hosts; duplicate hosts last-wins | `hosts.rs:106-110, 126-152, 156-167, 181-192` | Policy pure; fetch is I/O; one-at-a-time depends on the lock |
| E4 | Per-source rate for pages, `/api/view`, `/api/search`: 600/min, 429; **no other route is rate limited per source**, including `/api/session` (which mints visitor tokens) and the body-carrying routes outside `/api` (`/token`, `/introspect`, `/webhooks/inbound/:endpoint`, `/federation/saml/acs`, `/scim/v2/*rest`, which read bodies with no guard by design, e.g. `saml_acs` takes `Bytes`, 1062-1066). The rate and the socket per-source cap key on the **raw** source string, so IPv6 is not aggregated (`limits.rs:55-56, 74-79`); the /64 `source_key` of `runtime/limits.rs:15-27` is used only by the backend (`backend/src/limits.rs:156, 188`) | `is_page_or_view` 2504-2522; 2574-2591 | Pure arithmetic over shell counters |
| E5 | `/assets/*.map` 404 | 2598 | Pure |
| E6 | Security headers: fixed CSP with Trusted Types, HSTS `includeSubDomains` when any origin is https, none of CSP on `/files/*`, Permissions-Policy, nosniff, Referrer-Policy, X-Frame-Options | 2608-2633 | Pure of (config, path) |
| E7 | Cache-Control by path and status | 2634-2648 | Pure |
| E8 | One log line per API or non-GET request | 2649-2656 | Effect |

### 2.2 The visit

| # | Decision | Where | Kind |
|---|---|---|---|
| V1 | Correlation id: browser's if well formed, else `f-<random>` | 189-192, 168-176 | Pure given entropy |
| V2 | Tenant from static `STRATA_SITES` first, then the learned list; unknown host 404. Host name keeps a trailing dot (`host_name`, 178-184); `site_of` lower-cases (`lib.rs:110`). This is **specified**: D15; `gwy-3064` "SHALL remain a static override that is consulted first and that no learned entry replaces"; `gwy-1401` refuses a non-development start without `STRATA_SITES` (`requirements.jsonc:957, 958, 1363`; `main.rs:8, 24-31`); the compose file and deploy spec set it (`deploy/compose.yaml:51`, `deploy.jsonc:33`). The backend takes the tenant from `x-strata-site` (`backend/src/auth.rs:131-135`) **and** turns any session whose tenant differs into an anonymous caller with an audit entry (`auth.rs:258-270`) | `visit` 193-199; `lib.rs:109-116` | Pure |
| V3 | Origin accepted only if listed (configured or learned) and its host resolves to the same tenant; the accepted origin is forwarded as `x-strata-origin` (311-313) | 235-255; learned list discards provenance (`hosts.rs:140-145`) | Pure |
| V4 | Idempotency key format refused, not dropped (over 128 refused) | 203-218 | Pure |
| V5 | Session cookie `__Host-strata_sid`, 64 hex, else absent | 159-166 | Pure |

### 2.3 Guards and admission

| # | Decision | Where | Kind |
|---|---|---|---|
| G1 | `guard_request`: origin, then the session's token if a session is live, else a visitor token (HMAC of site and expiry, 12 h) | 362-396; `token.rs:69-90` | Pure given the session answer; one `/internal/session` call |
| G2 | `guard_write`: origin, then a live session's token; no session is `unauthenticated` | 510-538 | Pure given the session answer |
| G3 | A `tenant` input naming another tenant is refused 403 after `guard_request` (a visitor token suffices), before any session-liveness check | `json_after_guards` 455-507; `another_tenant` 410-431 | Pure |
| G4 | JSON bodies capped at 2 MiB. A JSON content type with an unparsable body is refused after the guards; a non-JSON content type passes to the handler (470-473), where axum's `Json` extractor answers 415 before any guard. **Bodies are read before the guards everywhere**: `json_after_guards` reads at 474-478, and every handler's `Bytes` or `Json` extractor runs before its guard (uploads: `files.rs:129-136`, limits `routes.rs:3462, 3467`) | Pure decision; reading order is the defect of 2.9 |
| G5 | Capabilities, roles, step-up hand-copied from contracts and asked of `/internal/admit` | `Admission` 547-552, `admit` 554-570; `view` 1650-1661 via `desk_capability`; `files.rs:137-145` and others | Data hand-written. A second copy of part of it is `backend/src/precheck.rs:42-86` (`RULES`, 27 operations, all-of only, `holds_all` 114-136), applied by the backend's `gate` (`http.rs:1184-1197`), which passes any path not in the table (`precheck.rs:98-101`). No upload path is in `RULES` |
| G6 | Development actions only when `cfg.dev`, owner only except `age-authentication` | `dev` 2216-2259 | Pure on the session answer |
| G7 | Body fields forwarded per route | `signin.rs` `credentials`; `second_factor` 670-676; invite, recovery 788-825; `webhooks.rs:52-73`; identity 2800-2831; `SEGMENT_ROUTES` 3067-3075; `INBOX_ROUTES` 3210; `PRODUCT_WRITES` 3243; `JOB_WRITES` 2974; `upload_query` (`files.rs:111-120`) | Pure; hand tables |
| G8 | View request limits (path, `fields`, `limit`, `cursor`, other parameters) | 1646-1682 | Pure |

### 2.4 Sessions and sign-in; 2.5 views and pages; 2.6 WebSocket; 2.7 files and services

These rows are unchanged from round 1 and were checked by review: S1 cookie attributes (339-345,
652-661), S2 session reply and visitor token (572-589, 349-358), S3 second factor (633-637), S4 logout
(1406-1456), S5 provider start (924-997, `safe_path` 151-157), S6 OIDC callback and SAML ACS to a 303
with the fragment (999-1112), S7 SAML metadata origin (1399-1404); P1 view model (1481-1539, with
`tenant_title` 3299), P2 `individual` is `no-store` (1691-1698), P3 page (2366-2482), P4 UI part hash
(3279-3296), P5 Markdown preview (2059-2085); W1 upgrade checks and caps (2261-2325, `limits.rs:61-88`),
W2 relay (`relay.rs:25, 64-158`, upstream headers 74-81); F1 upload limits (`files.rs:29-32`), F2
delivery header allow-list with `Range`, 206/416, body buffered (`files.rs:35-47, 248-306`, 296-299),
F3 inbound webhook (`webhooks.rs:174-220`), F4 `/token`, `/introspect`, `/keys`, `/scim/v2/*rest` with
`any` method (2677-2800, 3490).

Details that matter below. `page` calls `/internal/session`, then the view, **in sequence**
(2387-2388), treats a session failure as presentation only (site name "Strata", no preset,
2389-2393, 2421-2427), maps a view error other than not-found and unavailable to 200 with no view
(2388-2394), and answers 503 when `index.html` is missing (2371-2374). The router's fallback is
`get(page)` (3497), so an unmatched non-GET outside `/api` is answered 405.

**Backend errors today.** `backend()` maps every non-success answer the same way: the body is parsed
as `ErrorReply`, its `correlation` replaced with the visit's, and the browser status is
`ErrorCode::status()` of the reply's `code`, not the backend's HTTP status; a transport error or an
unparsable body is 503 `unavailable` (`routes.rs:317-333`, `Failure` 43-62,
`protocol/src/api.rs` `ErrorCode::status`). The service relays (`oauth_token` and the rest) use the
same builder (2694-2708).

**Backend headers today.** Every backend call carries `x-strata-service` (the service credential),
`x-strata-site`, `x-correlation-id`, and when present `x-strata-session` (the cookie's token),
`x-strata-source`, `x-strata-origin` (only an origin that passed V3) and `idempotency-key`
(`routes.rs:298-315`; `files.rs:49-69`; names in `protocol/src/api.rs:14-32`). The socket relay sets
the same set minus origin and idempotency (`relay.rs:74-81`). The backend reads the origin
(`auth.rs:163-165`) and uses it as policy: the passkey relying party (`signin/passkey.rs:62`), the
address and binding of link sign-in (`signin/link.rs:98, 237`) and invitation origin matching
(`signin/invite.rs:166`).

### 2.8 Hand-copied tables (the full drift surface)

| Table | Copied from |
|---|---|
| ten `Admission` literals, `desk_capability` | contract `auth` |
| `precheck::RULES` (27 operations) | contract `auth.requires` |
| `LEDGER_OPERATIONS` (2009, 11 entries), `SUBJECT_RIGHTS_OPERATIONS` (1285, 8) | `backend::ledger::OPERATIONS` and the subject-rights contracts |
| `quota.rs:83-109` `ROUTES` | internal path to contract id |
| G7's seven path tables, `upload_query`, per-route body picks | contract `inputs` |
| `ECHOED_PARAMETERS` | read-search-page outputs |
| `is_page_or_view` prefixes | the router |

Dead code found on the way: `products_write` accepts idempotency keys of 1-255 characters
(3340-3353), but `visit` already refused anything over 128 (203-218).

### 2.9 Present-day defects (independent of this design)

1. **Bodies before guards.** An unauthenticated client makes the BFF buffer up to 8 MiB per chunk
   request (`files.rs:129-136`, `CHUNK_LIMIT` `files.rs:32`) or 2 MiB per JSON request (474-478)
   before origin or token are looked at, and the same holds for every handler whose `Bytes` or `Json`
   extractor runs before its guard. `/api/*` outside view and search has no per-source rate, nor do the
   unguarded body routes outside `/api` (E4). Fix now: every body-taking handler takes `Request`, runs
   the guards on the head, then reads; a per-source concurrency cap covers every body-carrying route,
   naming the five outside `/api`.
2. **Upload capability is refused before the body only by the BFF.** The backend's upload and chunk
   handlers read the whole body (1 MiB, or 8 MiB for a chunk) with `body: Bytes` before `as_caller`
   and the capability check (`backend/src/files/routes.rs:57-67, 93-108`; `may_upload`,
   `files/upload.rs:181-203`), and no upload path is in `precheck::RULES`. The pre-body refusal that
   D-6591's comment promises (`files.rs:137-138`) exists only because the BFF calls `/internal/admit`,
   and even the BFF has buffered the body by then. `RULES` is all-of only; uploads need any-of
   (`content-write`, or `self-file-upload` for a named field, D-6591). Fix now: the backend upload
   handlers check the capability on the head before reading the body.
3. **Two requirements are enforced by the BFF alone.** `diagnostics-run`: the BFF admits it
   (2202-2203); the backend's `/internal/diagnostics` checks only `may_manage_schema`
   (`backend/src/http.rs:607-633`); the contract `read-diagnostics` requires `diagnostics-run`
   (`boundary.jsonc:1096`). `content-draft-read` (`desk_capability`): no file under
   `crates/backend/src` or `crates/kernel/src` mentions it. Deleting either BFF literal without a
   backend replacement widens access. Fix now: the backend checks both (by hand until the generated
   table of step 8).
4. **The view-level capability check exists on one of two routes.** `/api/view` refuses a desk view
   without `content-draft-read` (1650-1661); the page fallback reads the same view with no such check
   (2387-2388). Impact today: for the shipped template the desk views' sections read `publication`,
   `author` and `category`, which are public-read, and `post`, which is policy-filtered to `status ==
   'published'` for the public (`tenants/_templates/publication.json:159-162, 289-321`), so the page
   fallback leaks no more than public data for fieldnotes and tidewater. For an arbitrary tenant bundle
   it is bounded by no view-level check. Fix: item 3's backend check, then per-view requires in
   `ops::view` (step 8).
5. **IPv6 rotation bypasses the BFF's limits.** The page rate and the socket per-source cap key on the
   raw source (E4). Fix now: key on `runtime::limits::source_key`.
6. **Duplicate hosts in a listing** resolve last-wins (`hosts.rs:126-152`). Fix: refuse the listing,
   keep the previous one.
7. **One secret, two uses.** The request-token secret defaults to the service token outside
   development (`main.rs:80-87`); the MAC is domain-separated (`token.rs:62-67`), so this is hygiene,
   not a break. Fix: require a distinct `STRATA_BFF_TOKEN_SECRET` outside development (a `gwy-1400`
   edit); the site-plane gateway gets its own key, as `isolation-aws.md` C12 and 4.5 assume.

Not a defect but **specified and wrong for the target design**: the static `STRATA_SITES` override
(V2). A static entry can send `x-strata-site: A` for a host the backend has bound to B. Changing it
needs the decision and spec edits of step 7, and follows `tenant-code.md` 4.1's static host map.

## 3. The kernel's contract

### 3.1 Why not one pipeline

Round 1 proposed `route -> needs -> admit -> shape -> seal` with one list of needs and one call. The
BFF's backend I/O is not a read of one snapshot, as the backend kernel's `needs` is; it is a sequence
of calls, some with effects, where the next depends on the previous answer. `logout` makes three
dependent calls, one a write, each with its own failure branch (1406-1456); `view_model` asks for the
tenant title only when the view has no generated screen (1534-1537); `page` renders with fallbacks when
the session call fails. A single needs list leaves that sequencing in the shell, which is a decision.
The redesign makes the sequence the kernel's.

### 3.2 Shape

```rust
// crates/gateway-kernel/src/lib.rs (proposed)
pub fn start(cfg: &Config, hosts: &Hosts, head: &Head, at: &Moment) -> (Req, Vec<Action>);
pub fn edge_step(req: &Req, event: Event) -> (Req, Vec<Action>);

pub fn ws_step(conn: &Conn, event: WsEvent) -> (Conn, Vec<WsAction>);
pub fn hosts_step(meta: &HostsMeta, policy: &Refresh, event: HostEvent) -> (HostsMeta, Vec<HostAction>);
pub fn window_step(w: &Window, key: &RateKey, at: Ms) -> (Window, bool);
pub fn cap_step(c: &Caps, key: &CapKey, event: CapEvent) -> (Caps, bool);
```

```rust
use core::net::IpAddr;                          // not std::net: purity.rs:12 forbids it

pub enum Method { Get, Head, Post, Put, Patch, Delete, Options, Other }  // kernel-owned, no `http`
pub struct Head {
    method: Method,
    target: Vec<u8>,                            // raw request-target; 3.4 rule 1 accepts origin-form only
    peer: IpAddr,
    headers: BTreeMap<String, Vec<Vec<u8>>>,    // name lower-cased; values as bytes, every line kept
}
pub struct Moment { now_ms: i64, entropy: [u8; 32] }
pub struct Prefix { addr: IpAddr, len: u8 }      // hand-rolled CIDR (3.6 allowance)
pub struct Config {
    plane: Plane,                               // Site | Manage | Dev (both); section 4.5
    sites: BTreeMap<Host, (Tenant, HostKind)>,  // development only, after step 7 (tenant-code.md 4.1)
    origins: Vec<String>, limits: Limits,
    trusted: Vec<Prefix>,                       // peers whose forwarding headers are believed (E1)
    viewer_header: Option<String>,              // "cloudfront-viewer-address" on AWS (isolation-aws.md 4.3)
    token_key: [u8; 32], service_token: Secret, refresh: Refresh, spec_hash: &'static str,
}
// tenant-code.md 4.1's binding snapshot, field for field (the listing schema is 3.2.1)
pub struct Binding {
    tenant: Tenant, kind: HostKind, origins: Vec<String>,
    verified: bool, verified_at: Option<Ms>, certificate_state: CertState,
    signin: OnOff, code: CodeMode, hold: Option<Hold>, epoch: u64, kind_since: Ms,
}
pub enum HostKind { Site, Manage, Legacy }       // Legacy: a kindless binding before step 7 (8)

pub enum Event {
    Charged(bool),                              // answer to Action::Charge
    Fetched(Need, Result<Answer, Fault>),       // answer to Action::Fetch
    Body(Result<Vec<u8>, BodyFault>),           // answer to Action::ReadBody
    Called(CallId, Result<BackendReply, Fault>),// answer to Action::Call
    HostsRefreshed(Hosts),                      // answer to RefreshHosts { wait: true }: the current snapshot
}
pub enum Action {
    Charge(RateKey),                            // shell runs window_step under its lock
    Fetch { need: Need, call: Call },           // a read the kernel built; gating or content per plan (3.4 rule 3)
    ReadBody { kind: BodyKind, limit: usize },  // only reachable after the guard phase (3.4)
    Call(Call),                                 // the operation; never retried by the shell
    Reply(Reply),                               // the last action of every run
    RefreshHosts { miss: bool, wait: bool },    // shell runs hosts_step under its lock (3.2.1)
    Upgrade(UpgradeGrant), Log(LogLine), Hold(CapKey),
}
pub enum Need {
    Session, SessionAnonymous, Release, TenantTitle(ViewId),
    Admit(AdmitRow),                            // transitional, gating; retired per row (4.2)
}
pub struct Call {
    method: Method, backend: &'static str,
    headers: Vec<(Header, String)>,             // 3.4 rule 5: exactly the set below
    body: Body,
}
pub enum Body { Empty, Json(Value), Bytes(Vec<u8>), Stream { limit: usize } }
pub struct Reply { status: u16, headers: Vec<(String, String)>, body: ReplyBody }
pub enum ReplyBody { Empty, Json(Value), Html(String), Relay { allow: &'static [&'static str] } }
```

Every request the gateway sends to the backend is a `Call` the kernel built, wherever it appears:
`Action::Call`, the `call` of `Action::Fetch`, `HostAction::Fetch` (3.2.1) and the upstream request of
`UpgradeGrant`. Each `Need` maps to one backend request:

| Need | Backend request (all `POST` with JSON today, `routes.rs:298-303`) | Body | Header set |
|---|---|---|---|
| `Session` | `/internal/session` (363, 524, 574, 2387) | `{}` | visitor set |
| `SessionAnonymous` | `/internal/session` (1440, after logout) | `{}` | visitor set without `x-strata-session` |
| `Release` | the release read of `tenant-code.md` 4.6 (not built; path fixed there) | `{}` | visitor set without session and idempotency |
| `TenantTitle(view)` | `/internal/ui`, then the screen of `view` (`tenant_title` 3299-3314) | `{}` | visitor set |
| `Admit(row)` | `/internal/admit` (`Admission::admit` 554-570) | the row's `Admission` | visitor set |

The **visitor set**, used by every `Call`, `Fetch` and the upgrade unless the table says otherwise, is
exactly: `x-strata-service` (from `Config`), `x-strata-host` (canonical host, 3.4 rule 1),
`x-strata-site` (cross-check, 4.2), `x-strata-source` (E1), `x-strata-origin` (only if it equals an
`Origin` that passed the kind-aware check), `x-strata-session` (only a cookie value that passed V5),
`x-strata-spec`, `x-correlation-id`, `idempotency-key` (only a value that passed V4). The socket
relay's upstream set is the visitor set minus origin and idempotency. The **hostless set**, used only
by `HostAction::Fetch` and the shell's health probe, is `x-strata-service`, `x-strata-spec`,
`x-correlation-id`: these requests act for no visitor and carry no host (4.2, step 7).

#### 3.2.1 The host list and the miss round trip

The listing the gateway consumes is the answer of `POST /internal/platform/hosts` with body `{}`
(today `{hosts: [{host, tenant, origins}]}`, `bff/src/hosts.rs:63-75, 199-213`). Step 7 widens it,
in the backend, to:

```json
{ "listed_at": 1764300400000,
  "hosts": [ { "host": "fieldnotes.strata-sites.example", "tenant": "fieldnotes", "kind": "site",
               "origins": ["https://fieldnotes.strata-sites.example"], "verified": true,
               "verified_at": 1764300300000, "certificate_state": "issued", "signin": "on",
               "code": "enabled", "hold": null, "epoch": 41, "kind_since": 1764300000000 } ] }
```

Each entry is `tenant-code.md` 4.1's binding snapshot. On **every** plane the listing holds every
binding of both kinds, so a site gateway can tell a manage host (421) from an unknown one (404);
bindings are public in DNS, so this discloses nothing new. A listing with a duplicate host, an
unknown `kind` or a malformed host is refused whole and the previous one kept (2.9 item 6). Before
step 7 entries have no `kind` and parse as `HostKind::Legacy` (section 8, step 4).

The round trip, with no decision in the shell:

1. `start` resolves the canonical host in its `Hosts` snapshot. If it is unknown, or the snapshot is
   older than `refresh.max_age`, `start` emits `RefreshHosts { miss: !known, wait: true }` and stops
   in state `AwaitHosts`; nothing else of the head phase has run.
2. The shell runs `hosts_step(meta, policy, Wanted { miss, now })` under the host lock. The step
   returns `HostAction::Fetch(call)` only if due (miss interval passed, and a miss or an aged list),
   which the shell performs and feeds back as `HostEvent::Listed(result)`. Either way the shell then
   feeds `Event::HostsRefreshed(current snapshot)`.
3. In `AwaitHosts` the kernel re-runs the head phase on the new snapshot exactly once. A host still
   unknown is 404; the run never emits a second `RefreshHosts { wait: true }` (T8).

This is today's behaviour (`envelope` awaits `refresh_if_due(&bff, !known)` before routing,
`routes.rs:2571-2573`; one fetch at a time, `hosts.rs:178-192`), so it is not on the allow-list.
`RefreshHosts { wait: false }` is fire-and-forget: the shell runs the same `hosts_step` on its own
task and feeds nothing back; it is emitted before the `Reply` of a cross-check refusal (4.5 rule 4).

`Head` has no `:authority` field: the server is HTTP/1 only (workspace `hyper` features `["http1",
"server"]`, `hyper-util` `http1`, `Cargo.toml:86-87`; no `h2` crate in `Cargo.lock`), and behind an ALB
the target protocol is HTTP/1.1. If HTTP/2 is ever enabled, `:authority` joins `Head` and the head
phase refuses a `Host` that differs from it.

`Body::Stream` and `ReplyBody::Relay` are handles: the shell pipes bytes between the browser and the
backend (uploads, chunk puts, file delivery with `Range`, 206/416) and never inspects them; the kernel
chose the limit and the header allow-list. Streaming through `reqwest` needs its `stream` feature
(`Body::wrap_stream`, `bytes_stream`); the workspace builds `reqwest` with `default-features = false,
features = ["json"]` (`Cargo.toml:80`), and the crates the feature pulls (`tokio-util`, `futures-util`,
`http-body-util`) are already in `Cargo.lock`. Delivery buffers today (`files.rs:296-299`). SCIM rows
state their method set explicitly.

The **shell driver** is one loop: perform the actions in order (a `Fetch` list may run concurrently),
sending each `Call` exactly as built, feed each answer back as an event, stop at `Reply`, apply
`seal` (part of the kernel; it is the last transition of every run). A shell scan test (3.6) fails if
the driver branches on anything but the `Action` variant, or adds a header to a `Call`.

### 3.3 Plans

`Req` is `{ head facts, plan: Plan, state }`. `Plan` is a closed enum, one variant per request shape
that exists today; each has its own small state set. Every plan begins with the head phase of 3.4
rule 1 (including the host round trip of 3.2.1), which is not repeated in the tables. `Fetch(N)`
abbreviates `Fetch { need: N, call }` with the call of 3.2's table; `Reply(mapped)` is 3.3.1's
mapping. Rows marked **(change)** differ from today on purpose and are on the shadow allow-list (3.8).

**Guarded write** (`POST /api/records`, members, settings, ... ; `guard_write` today):

| State | Event | Next actions |
|---|---|---|
| Start | (head phase passed) | `Fetch(Session)` |
| AwaitSession | `Fetched(Session, Ok(s))`, `s` live, token header equals `s.csrf_token` | `Fetch(Admit(row))` while the row has a literal (4.2), else `ReadBody(Json, 2 MiB)` |
| AwaitSession | live, token wrong | `Reply(403)` |
| AwaitSession | not live | `Reply(401 unauthenticated)` **(change: today a foreign `tenant` input is refused 403 before session liveness, G3)** |
| AwaitSession | `Fault` | `Reply(503)` (fail closed) |
| AwaitAdmit | `Ok(admitted)` / `Ok(refused)` / `Fault` | `ReadBody(Json, 2 MiB)` / `Reply(403 or step-up)` / `Reply(503)` |
| AwaitBody | `Body(Ok)`, valid JSON, no foreign `tenant` | `Call(op, Json(picked fields))` |
| AwaitBody | not JSON content type / unparsable / foreign tenant / too large | `Reply(415 / 400 / 403 / 413)` **(change: today a non-JSON content type is refused 415 by the extractor before any guard)** |
| AwaitCall | `Called(Ok or Err)` | `Reply(mapped)` |

**Sign-out** (S4, today's three calls):

| State | Event | Next actions |
|---|---|---|
| Start | | `Fetch(Session)` |
| AwaitSession | `Fault` | `Reply(503)`, cookie not cleared (today, 362-363, 1410) |
| AwaitSession | token wrong (session or visitor) | `Reply(403)` |
| AwaitSession | not live | `Reply(401, clear cookie)` |
| AwaitSession | live | `Call(/internal/session/logout)` |
| AwaitLogout | `Called(Err)` | `Reply(err, clear cookie)` |
| AwaitLogout | `Called(Ok)` | `Fetch(SessionAnonymous)` |
| AwaitAnon | `Fault` | `Reply(err, clear cookie)` |
| AwaitAnon | `Ok(s)` | `Reply(200 session view + visitor token, clear cookie)` |

**Page** (P3, the fallback route; `index.html` is a shell input):

| State | Event | Next actions |
|---|---|---|
| Start | `index.html` absent | `Reply(503)` |
| Start | | `Charge(source)`; on true: `Fetch(Session)` |
| AwaitSession | `Ok` or `Fault` (record "presentation fallback": site name "Strata", no preset) | `Call(/internal/view)` |
| AwaitView | view `NotFound` / `Unavailable` / other `Err` | status 404 / 503 / 200 with no view (today's rule; open question 7) |
| AwaitView | view `Ok`, no generated screen | `Fetch(TenantTitle)` (removed once the view reply carries its stated title from the same snapshot, `guarantees.md` 3.2) |
| AwaitTitle | any | `Reply(substrate::shape_page(...))` |
| AwaitView | `Ok`, screen known | `Reply(substrate::shape_page(...))` |

Session and view stay sequential as today; running them together is a later change with its own
allow-list entry. The page's session read is presentation only. Authority over the view is the
backend's on the view call, which carries the cookie's token; a failed session read can degrade the
page but cannot widen what the view returns.

**Upload** (CT-203 single upload, CT-839 chunk put, `files.rs:124, 183`): Start, `Fetch(Session)`,
token check as in the guarded write, `Fetch(Admit(row))` while the row keeps its literal, then
`Call(op, Stream { limit })`. The literal is retired (step 9) only after two things hold: the backend
upload handlers check the capability, any-of per D-6591, on the head before reading the body (step 1,
2.9 item 2), and a test proves a refused upload is refused before the backend reads a body byte. Until
then a gateway that skipped admission would make the backend buffer the full body.

The remaining plans, by state set. Each row is `state: event -> actions`; every `Fault` on a gating
need is a refusal (3.4 rule 3), every `Called` ends in `Reply(mapped)` unless stated.

| Plan (today's handler) | States and transitions |
|---|---|
| **Guarded request** (sign-in, invite accept, recovery, second factor; `guard_request` 362-396) | Start: `Fetch(Session)`. AwaitSession: live and token equals its token, or not live and a visitor token valid for `(tenant, origin)` -> `ReadBody(Json, 2 MiB)`; token wrong -> 403; `Fault` -> 503. AwaitBody: as the guarded write (415/400/403/413) -> `Call(op, picked fields)`. AwaitCall -> `Reply(mapped)`, plus the session cookie when the reply carries a new session (S1) |
| **Session read** (`GET /api/session`, 572-589) | Start: `Charge(source)` (now rated, 3.8 item 6); true -> `Fetch(Session)`. AwaitSession: `Ok` -> 200 session view plus a fresh visitor token from `Moment`; `Fault` -> 503 |
| **View** (`/api/view`, 1481-1539, 1646-1682) | Start: G8 limits (else 400), `Charge(source)`. Charged: `Call(/internal/view)`. AwaitView: `Ok` with screen -> 200 (P2 cache rule); `Ok` without -> `Fetch(TenantTitle)`, then 200 with or without title (content need); `Err` -> `Reply(mapped)` |
| **Provider start** (S5, 924-997) | Start: `safe_path` on the return address -> `Call(provider start)` -> 303 to the provider with binding cookies (S1) or `Reply(mapped)` |
| **Provider callback** (S6, 999-1112) | Start: binding cookie present and equal (else 303 to sign-in with an error fragment) -> `Call(finish)` -> 303 with the fragment and the session cookie, or 303 with the error fragment; never a body |
| **UI part** (P4, 3279-3296) | Start: hash format (else 404), `Charge` -> `Call(/internal/ui/parts)` -> 200 `immutable` or `Reply(mapped)` |
| **Static and asset** (`/assets`, `/media`, `/_t/r/*`, `/_strata/sdk.*.js`) | Start: E5 (`.map` 404) -> `Reply(Relay)` of the shell's file service with the row's header profile (4.3); no backend call. `/_t/r/*` before release serving exists: 404 |
| **Release** (`/_strata/release`) | Start: `Fetch(Release)`; `Ok` -> 200 `{release, base, files}` `no-store`; `Fault` -> 503 (gating: the shell needs it to load code) |
| **Preview** (P5 Markdown, 2059-2085) | As the guarded write with a 2 MiB JSON body; the reply is `substrate`'s Markdown rendering, no backend call after the guards. The `/_strata/preview` hand-off of `site-as-data.md` 8.2 is a redeem of the redirect sign-in plan below |
| **Delivery** (F2, `files.rs:248-306`) | Start: `Range` syntax (else 416) -> `Call(/internal/files/deliver)` (`files.rs:263`) -> 200/206/416 with the F2 allow-list (`Relay`); `Err` -> `Reply(mapped)` with the `/files` header profile |
| **Webhook inbound** (F3, `webhooks.rs:174-220`) | Start: `body_cap` slot (`Hold`), `ReadBody(Bytes, limit)` (no origin or token by design) -> `Call(inbound, Bytes)` -> `Reply(mapped)` |
| **Service relays** (`/token`, `/introspect`, `/keys`, `/scim/v2/*rest`; 2677-2800, 3490) | Start: method in the row's explicit set (else 405), `Hold(body_cap)`, `ReadBody(Bytes or Json, limit)` -> `Call` with `x-strata-session` dropped for `/token` (2699) -> `uncached` `Reply(mapped)` |
| **Development** (G6, 2216-2259) | Present only when `Config.plane` is `Dev`. Start: `Fetch(Session)`; owner (or any caller for `age-authentication`) -> `Call(/internal/dev/<action>)`; else 403 |
| **Upgrade** (W1, 2261-2325) | Start: origin and token as the guarded request, `Hold(socket cap)`; false -> 429. Then `Upgrade(grant)` with the upstream visitor set (minus origin and idempotency), and the run ends; the connection belongs to `ws_step` (3.5) |
| **Redirect sign-in** (step 12, `tenant-code.md` 4.2) | Begin: verifier from `Moment.entropy` -> `Call(/internal/site-sign-in/begin)` -> 303 with the PKCE cookie. Redeem (`/_strata/session`, and `/_strata/preview` with its preview code): `Call(/internal/site-sign-in/redeem)` -> 303 with the site cookie and the PKCE cookie cleared on every outcome |

These state sets restate today's handlers at the cited lines; where a backend path is named by role
("provider start", "inbound") it was not traced to a string. Step 5 captures each plan's current
behaviour as goldens before porting, so a transition this table gets wrong shows as a shadow
difference not on the 3.8 allow-list.

#### 3.3.1 Backend answer to browser status

One mapping for every plan, matching today (2.4 "Backend errors today"), with the overrides listed:

| Backend answer | Browser reply |
|---|---|
| 2xx, body parses as the plan expects | the plan's success reply |
| non-2xx, body is an `ErrorReply` | status `ErrorCode::status(code)` (401, 403, 404, 409, 422, 429, 503, 500), the `ErrorReply` with `correlation` set to the visit's |
| non-2xx with an unparsable body, transport error, timeout | 503 `unavailable` |
| `ErrorReply` with `kind: "host-mismatch"` (the `x-strata-site` cross-check, step 7) | 503 `unavailable`, `Retry-After: 5`, preceded by `RefreshHosts { miss: true, wait: false }` **(change)** |
| `ErrorReply` with `kind: "spec-mismatch"` (4.2) | 503 `unavailable`, logged at error |

Overrides: the page plan maps view `NotFound` to 404, `Unavailable` and `host-mismatch` to 503 with
the shell, any other refusal to 200 with no view (today's rule, open question 7); sign-out adds the
cookie clearing of its table; content needs never reach this table (their failure is the declared
fallback); `Relay` replies pass 200/206/416 from the backend unchanged.

### 3.4 Rules every plan obeys

1. **Head phase first, in this order, with no backend call other than the host refresh of 3.2.1:**
   the request-target is origin-form (`/path?query`), else 400: absolute-form (`POST http://x/...`,
   whose authority RFC 9112 3.2.2 says replaces `Host`), authority-form and asterisk-form are all
   refused, since no row has `OPTIONS *` (whether hyper's
   http1 server passes absolute-form through is suspected, not exercised); exactly one `Host` and at
   most one `Origin` (else 400); a header the kernel reads (`host`, `origin`, `cookie`, the token
   header, `idempotency-key`, `x-correlation-id`, `sec-fetch-*`, forwarding headers) whose value is not
   visible ASCII is refused 400, any other non-UTF-8 header is dropped; canonical host = lower-case,
   port removed, one trailing dot removed; client address (E1 as revised below); binding exists, after
   at most one refresh (3.2.1; else 404); binding kind admitted by this plane (else 421, 4.5); E2; E5; Fetch Metadata
   filter on site hosts (`tenant-code.md` 4.3); origin check for rows that need it; rate `Charge`.
   Origin-first is kept from today, so cross-site requests never cost a session lookup (the generated
   authorizer checks session first, `model/routes/src/routes.rs:189-275`; the gateway's staged order
   differs on purpose).

   **Client address (adopts `isolation-aws.md` 4.3).** A peer is trusted when it falls in one of
   `Config.trusted` (CIDR prefixes, so the ALB subnets can be named; today addresses only,
   `bff/src/main.rs:42-50`). From a trusted peer, `Config.viewer_header` (on AWS
   `CloudFront-Viewer-Address`, `ip:port` or `[v6]:port`, exactly one line, else 400) wins; without
   it, the rightmost XFF hop over every line that is not in `trusted` (today's E1 rule); with neither,
   the peer. From an untrusted peer both headers are ignored and stripped. E2 applies to both: either
   header arriving while `trusted` is empty is 400 outside development. The address is then keyed
   with IPv6 aggregated to /64 (3.5).
2. **No body byte before the guards.** On a row whose guard needs origin or a token, `ReadBody` and
   `Call` with a body are reachable only from a state in which origin and token have passed (and, while
   the row has one, its `Admit`). A T2 corollary (section 7); fixes 2.9 item 1 structurally.
3. **Gating answers fail closed; content answers may fall back.** Each `Need` in each plan is marked
   gating or content. `Session` on a guarded row and `Admit` are gating: a `Fault` leads to a refusal.
   Only content needs (page session, tenant title, release manifest for a code-free fallback) have
   declared fallbacks.
4. **Bounded runs.** Every plan reaches exactly one `Reply` within a fixed number of events (at most
   three backend calls today, four while an `Admit` remains), plus at most one `RefreshHosts { wait:
   true }`, and no action follows `Reply`.
5. **Headers to the backend are the kernel's only.** Every backend-bound request (`Call`, the `call`
   of `Fetch`, `HostAction::Fetch`, the upstream request of `Upgrade`) is built from scratch with the
   visitor set or the hostless set of 3.2; nothing the browser sent in the `x-strata-*` namespace is
   copied, and `x-strata-origin` and `x-strata-session` carry only values that passed their checks.

### 3.5 Other state, and what the shell must guarantee

| State | Step | Replaces | Shell assumption (stated in the theorem) |
|---|---|---|---|
| `HostsMeta` | `hosts_step` (hand-written) | `hosts.rs:86-192` | The shell runs it read-modify-write under **one** lock; today's "one fetch at a time" depends on the mutex plus re-check (`hosts.rs:181-192`) |
| `Window`, `Caps` | `window_step`, `cap_step` (hand-written) | `runtime/limits.rs:37-121` arithmetic | Same lock discipline. Keys: the verified session id (from the session answer) for signed-in callers; for everyone else **only** the source with IPv6 aggregated to /64. Not the visitor-token nonce: anyone can mint tokens without limit from `GET /api/session` (572-589), and each key would take a slot in a 20,000-key table. The two tables behave differently when full: `Cap::acquire` refuses every new key (`runtime/limits.rs:13, 52-57`), so nonce keys would lock honest callers out of the socket caps; `Rate::allow` forgets the key heard from longest ago (`:97-121`, the `latest` set), so nonce keys would evict honest keys' history and reset their rate. Either way the nonce is not a key. `/api/session` joins the rated set |
| `Conn` | `ws_step` (hand-written) | `relay.rs:123-154` | The shell reports `WriterDrained` and holds the channel capacity equal to the model's 128; `ws_step` re-checks every frame length itself rather than relying on `max_message_size` (2318) |
| `SessionCopy`, `Outage` (later) | generated `step` of `gateway-session-flow-impl`, `gateway-outage-flow-impl` (3.6) | none: every guarded request asks the backend (362-373) | Bounded by `m-revocation-bounded` (`behaviour.jsonc:14`) |

`Conn`: states `Open { queued, upstream }`, `Closing(code, reason)`, `Closed`; events browser text,
binary, ping, close, upstream text, upstream closed, writer drained, stop; actions forward up, send
down, close. Rules are W2's.

### 3.6 Crate, ownership, purity, and the generated machines

**Ownership (decided, owner decision 11, 2026-11-28).** `crates/gateway-kernel` owns edge security decisions
and `seal` (headers, CSP, cookies). Substrate owns every page-content decision: `derive_outputs`,
`echo_request`, the screen title, theme precedence and **`shape_page`** (the bootstrap document), as
`site-as-data.md` 1.3(a) requires; the gateway calls `shape_page` and seals the result. Reasons for a
separate edge crate: substrate is linked by the backend and five other crates and interprets kernel
data; none of the edge decisions does; a separate crate lets a test forbid `backend` from depending
on browser policy. `substrate::gateway` with the same tests was the fallback and is not taken.

Dependencies: `strata-kernel` (identifiers), `strata-substrate`, `strata-model-core` (screens module),
the plane edge crates (4.5), `strata-protocol` once pure (its `log.rs` and `tenants.rs` move out first;
`protocol/src/log.rs:10-13, 40-44`, `tenants.rs:1-17`), `serde`, `serde_json`, `sha2`; later
`strata-machine-core` and the gateway's generated machines. Nothing else: addresses are
`core::net::IpAddr` (`purity.rs:12` forbids `std::net`), the method is the kernel's own enum, bodies
and header values are `Vec<u8>`, so neither `http` nor `bytes` enters, and CIDR prefixes are the
hand-rolled `Prefix` of 3.2 (`ipnet` is in `Cargo.lock` transitively, but adding it would be a
dependency decision under D22, `docs/decisions.md:121`, for about 30 lines). D23 (step 0) lists this
allowance exactly, and the allowance test enforces it.

Purity: add `gateway-kernel` and `protocol` to `crates/verification/tests/purity.rs` (same `FORBIDDEN`
list, `purity.rs:10-54`, and an allowance test). Shell scans in `crates/bff/tests`: no `/internal/`
string literal, no security or cache header literal, no `Admission` once step 9 ends, and the driver
matches only on `Action`.

The screens table enters the BFF today by `include!` (`routes.rs:38-40`), which `purity.rs:46` forbids,
and `derive_outputs`, `title_text` and `echo_request` need its `screens::ViewInfo` (1545-1609). specc
emits it as a module of `model-core` instead, **in step 3**, so the content move of step 5 can happen.
The moved `title_text` is renamed `screen_title`; substrate already has a different `title_text`
(`substrate/src/ui.rs:386`).

**Generated machines: a bounded refactor, then reuse.** Round 2 showed round 1's "a generator change
for every machine" overstated. The generated `step` is already a synchronous function of (state,
vars, event, `now: Time`) with no I/O (`target_machines.rs:700-795`; `runtime/src/machine.rs:1-13`
"Everything here is pure"). The impurity is the crate edge: `strata-model-target-machines`, `-machines`
and `-records` depend on `strata-runtime` (their `Cargo.toml`), which pulls `tokio`, `axum` and
`reqwest`. What the generated code takes from it, counted over the three crates: `Machine`, `Outcome`,
`Delivery`, `Isolation`, `RecordError`, `StepError`, `Time` (one import line per machine module), the
event routing types `Routing`, `Member`, `Router`, `RouteTable`, and `telemetry` in
`records/src/telemetry.rs`. The trait itself needs only serde and `std::time::Duration`
(`machine.rs:9-13, 409-440`).

The refactor: a new pure crate `strata-machine-core` holding those types, re-exported by
`strata-runtime` so no host code changes; one generator template change pointing the imports there;
the records crate's telemetry use moved behind the host. Remaining unknowns, which the first day of
the work settles: whether the generated sources pass the purity scan's token list (grouped `std::{`
imports, hash seeds) and whether `regex` and `uuid` are acceptable in the allowance; and size, since
`target_machines.rs` is one 28,030-line file with every target machine, so the generator should emit a
per-subject module (`subject: gateway`) the gateway can depend on alone. Estimate 1-2 weeks.

Used for: the session copy and the outage behaviour, which have spec machines and an Exegra link, so
the gateway keeps the specification link (L2 by `guarantees.md`'s scale) instead of a hand copy. Not
used for `hosts_step`, `ws_step` and the per-request plans: no spec machine exists for them. Writing
spec machines for the host list and the socket is possible later (open question 6); until then they
are hand-written and tied to Lean by the kernel's correspondence method (7.2).

### 3.7 What moves

| From | What | To |
|---|---|---|
| `bff/routes.rs` | `visit`, origin, host name, cookies, `safe_path`, percent coding, `escape_html`, guards, `json_after_guards`'s decisions, sign-in and logout decisions, provider start, callbacks, `primary_origin`, `envelope`'s rules, `is_page_or_view` | `gateway-kernel` plans, head phase and `seal` |
| `bff/routes.rs` | `derive_outputs`, `echo_request`, `title_text`, theme precedence, the page template (`shape_page`) | `substrate` |
| `bff/routes.rs` | `desk_capability`, `Admission` literals, `LEDGER_OPERATIONS`, `SUBJECT_RIGHTS_OPERATIONS` | deleted per row in step 9; the backend's generated access table (4.2) |
| `bff/hosts.rs`, `limits.rs`, `token.rs`, `signin.rs`, `relay.rs` | policy, `client_address`, token issue/check, `credentials`, the select-loop decisions, upstream headers | `gateway-kernel` |
| `backend/precheck.rs` | `RULES`, `/internal/admit` | the generated access table (pre-body part in `gate`); `/internal/admit` removed when no row uses it |

The shell keeps: one catch-all route plus static services, the driver, body piping, the backend client,
the host fetch, relay tasks, drain, locks, `index.html`, logging, configuration from the environment.
Target about 1,500-2,000 lines.

### 3.8 Intended behaviour changes (the shadow allow-list)

Shadow mode (7.2) compares the kernel's actions with today's handlers; these differences are intended
and are listed so the gate does not fail on them:

1. Guarded write: a foreign `tenant` input after a valid visitor token is answered 401 when no session
   is live, not 403 (G3).
2. Guarded write: a non-JSON content type is refused 415 after the guards, not before (G4).
3. Unmatched non-GET outside `/api`: 404 from the table, not 405 from the `get(page)` fallback (3497).
4. Unknown `products/:action`: 404 before the guards (the table has no row), not after `guard_write`
   (3329-3339).
5. Every body: read after the guards (2.9 item 1).
6. Rate keys: /64 and verified ids (3.5); `/api/session` rated.
7. Duplicate `Host` or `Origin` lines: 400; a host with a trailing dot resolves as without it.
8. A non-origin-form request-target, or a non-visible-ASCII value in a header the kernel reads: 400
   (3.4 rule 1).
9. Client address from `CloudFront-Viewer-Address` from a trusted CIDR peer (3.4 rule 1); both
   forwarding headers stripped from untrusted peers.
10. A backend `host-mismatch` refusal: 503 with `Retry-After` and a background host refresh (3.3.1),
    not the mapped status or, on the page, a 200 with no view.

## 4. The generated layer and who decides what

### 4.1 Today

`crates/model` is 119,494 generated lines of Rust. No code outside `crates/model` uses
`SpecAuthorizer`, `OPERATIONS` or `GATEWAY_ROUTES`; the BFF does not depend on `strata-model`
(`crates/bff/Cargo.toml:11-25`). `bffRoute` is free text, `"<METHOD> <path> [comment]"`, in 165
contracts, checked against a router parsed out of Rust source (`scripts/gate-bff-routes.mjs:1-6`). The
generated conformance suite drives every contract with a `bffRoute` through the real BFF and backend
(`crates/bff/tests/conformance/generated/contracts.rs`, 142 tests): drift is detected after the fact.

Counting `bffRoute` keys by method and path:

- `GET /api/view`: 19 contracts. 12 `anonymous` (e.g. `read-front-page`, `read-article-page`,
  `deliver-view`, `read-view`); 7 `session`, exactly the seven addresses of `desk_capability`.
- `POST /api/records`: 5 contracts, all `scheme: session`: `create-article` (`content-write`),
  `update-article` (`content-write`), `delete-article` (`content-delete`), `save-site-settings`
  (`site-configure`), `mutate-record` (`content-write` or `self-record-write`, evidently any-of while
  `requires` means "every one", `runtime/routes.rs:145-148`) (`boundary.jsonc:520-526, 682-688, 857,
  860-866, 968`).
- `POST /api/invite/accept`: 2 (`accept-site-invitation`, `accept-owner-invitation`).

The BFF cannot tell these apart and does not try: `records` forwards to `/internal/mutate`
(1819-1831), `invite_accept` to one `/internal/sign-in/invite/accept` (788-806), the view to
`/internal/view` with the `path` parameter. Which contract applies is decided by the backend from the
intent's op and object, from the view path, and from stored data (the invitation; for tenant views,
`match_route` over the tenant schema, `ops.rs:877`); for members, step-up depends on the operation
(`routes.rs:1859-1874`, `backend/src/http.rs:562-571`).

### 4.2 Who decides what

| Decision | Authority | Gateway's part | Why |
|---|---|---|---|
| Which tenant | **Backend**, from `x-strata-host` against its own bindings; `x-strata-site` becomes a cross-check (mismatch refused, audited); session tenant must equal it (`auth.rs:258-270`, kept) | Resolves the host for routing, static files, CSP, rate keys; 404 for unknown hosts | One resolver of record. Supersedes D15 and needs the spec edits of step 7. Follows `tenant-code.md` 4.1, where the backend resolves kind from `x-strata-host` and static entries become development-only; this doc depends on that choice |
| Which surface (`site`, `account`, `manage`, `service`; `staff` only on the control plane) | **Backend** surface gate over operation, object type and view (`tenant-code.md` 4.2; `service` and `staff` defined in `isolation-aws.md` 3.4), with `STRATA_SURFACE` fixed per plane: `site` on the site plane, `manage` (admitting `account`, `manage`, `service`) on the manage plane (`isolation-aws.md` 4.5). The backend **refuses any `x-strata-host` whose bound kind `STRATA_SURFACE` does not admit**, so a compromised or stale gateway cannot reach the other plane's operations | Plane refusal (4.5), defence in depth | Rows are multiplexed; only the backend sees the object type and view |
| Capability, role, step-up, `fixed` rows | **Backend** `gate`, before the body, from the generated access table (`scheme: session` contracts, `match: all \| any`, roles, step-up) | `Fetch(Admit)` until the row is retired (3.3) | Applied to the call it guards; one generated copy instead of three hand copies |
| Capability, role, step-up, `backend:*` rows | **Backend handler**, after parsing, through the same generated `decide`, keyed by the row's discriminator (intent op and object for `/internal/mutate`; view id for `/internal/view`; operation for members) | None | Which contract applies is in the body, so nothing can decide before parsing; this is where the checks run today |
| View-level capability (today `desk_capability`) | **Backend** `ops::view`, per view, from the screen's contract (platform views, bound by `viewName` per `site-as-data.md` 5.2) and the tenant manifest (tenant views) | None | Covers `/api/view` and the page fallback alike (2.9 item 4) |
| Origin, request token, cookie attributes, body limits, rates, headers, plane | **Gateway** | All | Browser-specific. The backend never sees cookies; it does use the **validated origin** as policy for the WebAuthn relying party and link and invitation binding (2.4), so the gateway's duty is that `x-strata-origin` is only ever an origin that passed the kind-aware check. That matters for owner decision 6's host change: after it, the forwarded origin on a site host is a site origin, and `tenant-code.md` 7 refuses manage ceremonies there |

**Admission literals are retired per row, never before their replacement.** Step 5 ports each plan
with its `Admission` literal as a gating `Fetch(Admit)`. Step 9 removes it from a row only when (a) the
generated access row covers it, with `match: any` where the requirement is any-of (`mutate-record`,
`fetch-subject-export`, the uploads), and (b) a test shows the backend refuses that row at the same
point: before the body for `fixed` rows, before any effect for `backend:*` rows. Two requirements have
no backend enforcement today and must be in the table first: `diagnostics-run` and
`content-draft-read` (2.9 item 3); step 1 adds hand checks so the gap closes even earlier.

**Anonymous contracts and `requires`.** All 12 anonymous view contracts list `content-read`, sign-in
contracts `identity-sign-in`, `subscribe-events` two capabilities. For `scheme: anonymous`, `requires`
names the read policy the kernel applies to whoever asks, not an admission: `/internal/admit` refuses
every anonymous caller (`precheck.rs:166-171`), so deriving admission from these would refuse every
public page. Proposed: the access table admits only `scheme: session` contracts by `requires`; for
anonymous contracts `requires` is documentation of the policy, checked by a generated test against the
template's public grants, not at run time. The access row also carries `tenant_policies`, `secret` and
`exposure` from `strata_runtime::Access` (`runtime/routes.rs:138-170`).

**Hostless backend routes.** After step 7 the backend requires `x-strata-host` on every internal
route except a named, generated list of hostless routes, which act for no visitor and take only the
hostless header set (3.2): `/internal/health` (open today, `backend/src/http.rs:1184, 1211`) and
`/internal/platform/hosts` (service credential only, no site header today, `bff/src/hosts.rs:199-213`;
`http.rs:1212`). Each answers the same on both planes; the host listing holds every binding of both
kinds (3.2.1). Operator and staff calls do not pass through a gateway; they are the control plane's
(`isolation-aws.md` 3.4, 4.7). Today `auth::caller` refuses a request without `x-strata-site`
("missing site", `backend/src/auth.rs:131-135`); step 7 replaces that with the host rule and keeps the
site header only as the cross-check.

**`x-strata-spec`.** The backend refuses a request whose `x-strata-spec` differs from its own with 503
(gateway and runtime are one task and deploy together, `isolation-aws.md` 4.5; a mismatch is a
misdeploy).

### 4.3 The edge table: one row per backend operation

specc emits one row per `(plane, method, path)`, with `site-as-data.md` 5.2's columns and the
non-contract rows. Every key is `snake_case` (5.2's `reserved_site`, `reserved_manage`, `rated` are
already; earlier drafts' `bodyCap`, `limitBytes`, `fetchMetadata` become `body_cap`, `limit_bytes`,
`fetch_metadata`). A path served on both planes is **two rows**, each listing only the contracts of
its plane's surfaces, so the site table never names a manage contract:

```json
[ { "plane": "site", "key": { "method": "POST", "path": "/api/records" },
    "surface": ["site"], "reserved_site": "/api", "rated": null, "body_cap": true,
    "plan": "guarded-write", "headers": "api",
    "guard": { "origin": true, "token": "session", "fetch_metadata": "same-origin" },
    "backend": { "method": "POST", "path": "/internal/mutate" },
    "body": { "kind": "json", "limit_bytes": 2097152, "fields": "mutation" },
    "access": { "phase": "post-parse", "discriminator": "intent.op+intent.object" },
    "contracts": ["mutate-record"], "selection": "backend:intent" },
  { "plane": "manage", "key": { "method": "POST", "path": "/api/records" },
    "surface": ["manage"], "reserved_manage": "/api", "rated": null, "body_cap": true,
    "plan": "guarded-write", "headers": "api",
    "guard": { "origin": true, "token": "session", "fetch_metadata": "same-origin" },
    "backend": { "method": "POST", "path": "/internal/mutate" },
    "body": { "kind": "json", "limit_bytes": 2097152, "fields": "mutation" },
    "access": { "phase": "post-parse", "discriminator": "intent.op+intent.object" },
    "contracts": ["create-article", "update-article", "delete-article", "save-site-settings",
                  "mutate-record"], "selection": "backend:intent" } ]
```

The site row's contract list assumes the `surface` tags of `tenant-code.md` 4.2 (`mutate-record`
tagged `site` and `manage`, the article and settings contracts `manage` by default); the tags are not
in `boundary.jsonc` yet. **What the site row may forward** is still any intent body: the gateway
cannot tell `save-site-settings` (`{op: update, object: publication}`, `tenant-code.md` 2) from a
comment write, because the object's surface is tenant schema data. So the contract list is not a
filter; it fixes what the site build contains and what the conformance subset expects. The control is
the backend, in three layers, all on the site plane's own runtime: the operation gate
(`/internal/mutate` is a `PerObject` row), the per-intent object-type surface check in `ops::mutate`
(`publication` is fixed to `{read: [site, manage], write: [manage]}`, so public pages read it on the
site but only `manage` writes it, `tenant-code.md` 4.2 "Public reads"), and the `site-commit` database role,
whose write on `records` is confined by a row policy to `site_object_types`, which never lists
`publication` (`isolation-aws.md` 4.5). The last is structural: even a site runtime whose surface gate
had a bug cannot write a manage object.

The multiplexed paths with a row on each plane, today: `POST /api/records` (`/internal/mutate`,
discriminator intent op and object), `GET /api/view` (`/internal/view`, view id; 12 anonymous plus
the site-tagged session views on site, the 7 desk views on manage), `/api/search` and the aggregate
row (`PerObject`), `GET /ws` (subscriptions, `PerView`, `tenant-code.md` 4.2). `POST
/api/invite/accept` carries two account contracts and is on the manage plane only.

**Header profiles.** The `headers` column names one of a closed set that `seal` reads; `seal` never
picks headers by path prefix (today's E6 and E7 do, `routes.rs:2608-2648`).

| Profile | Rows | Headers |
|---|---|---|
| `page` | page fallback, `/_strata/sign-in-failed` | the host kind's CSP (`tenant-code.md` 4.3, or today's for code-free hosts), COOP, CORP `same-origin`, XFO, HSTS, nosniff, Referrer-Policy, Permissions-Policy; `private, no-store` |
| `api` | `/api/*`, `/_strata/release` | nosniff, CORP `same-origin`, HSTS; cache per row (`no-store` default, `individual` per P2) |
| `file` | `/files/*` | `default-src 'none'; sandbox`, nosniff, CORP `same-origin` (`routes.rs:2618-2621`), F2 allow-list |
| `release-asset` | `/_t/r/*` | exactly `tenant-code.md` 4.13: `public, max-age=31536000, immutable`; `Content-Type` from the manifest and nosniff; `Access-Control-Allow-Origin: *` without credentials; CORP `cross-origin`; `default-src 'none'; sandbox`; no `Set-Cookie`, no `Service-Worker-Allowed`, no reporting headers; HSTS only |
| `platform-asset` | `/assets/*`, `/media/*`, `/_strata/sdk.*.js` | `immutable` for hashed names, nosniff, CORP `same-origin` (`cross-origin` for the SDK once the base moves, `tenant-code.md` 4.13) |
| `redirect` | `/login` on `S_t`, provider callbacks, `/_strata/sign-in`, `/_strata/session`, `/_strata/preview` | no body, `no-store`, `Location` from config or `safe_path` only |
| `misroute` | 421, off-table 404 | empty body, `no-store` |

A header table test asserts the `release-asset` profile byte for byte against `tenant-code.md` 4.13's
table on both the BFF and (once it exists) the CDN response headers policy.

Non-contract rows on the site plane, besides `/assets`, `/media` and `/login`: `GET /_t/r/*path`
(plan static, profile `release-asset`), `GET /_strata/sdk.*` (static, `platform-asset`), `GET
/_strata/sign-in` (redirect sign-in begin), `GET /_strata/session` (redeem), `GET /_strata/release`
(release), `GET /_strata/preview` (the preview code redeemed like the site code, `site-as-data.md` 8.2), `GET /_strata/sign-in-failed` (page). They are added to the
generator's input with step 12 for the redirect sign-in and with `tenant-code.md` 7 step 7 for
releases; until then they are absent and 404 under the reserved `/_strata` and `/_t` prefixes.

- **Path grammar and precedence: `site-as-data.md` 5.3**, with one extension that only platform rows
  may use: a trailing wildcard segment `*name` (`/scim/v2/*rest`, `/api/identity/*action`, and the page
  fallback `GET /*page`). Tenant routes never get it. Order: more literal segments wins; at equal
  literal count a pattern without a wildcard beats one with; `GET /*page` (no literal) ranks last.
  Two rows on the same plane that overlap and tie under that order fail generation. Reserved prefixes
  are 5.2's "under" relation, tested before tenant routes as 5.3 rule 4 says. Round 2 correctly noted
  that the previous "refuse any overlap" rule rejects `GET /*page` against every GET row.
- **`surface`** is a set, because a row can carry contracts of several surfaces of its plane
  (`account`, `manage`, `service` on the manage plane) and a contract itself may list several
  (default `manage`, `tenant-code.md` 4.2). A path gets a site row if any of its contracts is
  `site` and a manage row if any is `account`, `manage` or `service` (`isolation-aws.md` 4.5);
  each row lists only its plane's contracts. `staff` rows are the control plane's and never in a
  gateway table. On a multiplexed site row the backend is the sole control over which contract runs
  (above).
- **`rated`** is 5.2's column (page, view, search, UI parts, now also `/api/session`); **`body_cap`**
  marks the rows under the per-source concurrency cap.
- **Guard** is the meet of the row's contracts: a non-GET row whose contracts would need different
  guards (one `session`, one visitor-token) fails generation and must be split. Today none does.
- **`selection`** says who picks the contract: `fixed`, or `backend:<how>` (intent, view, stored
  invitation, tenant route). **`access.phase`** is `pre-body` for `fixed` rows and `post-parse` for
  `backend:*` rows; the auth meet is computable only for `fixed` rows. For `backend:*` rows the
  contract list is for documentation, conformance tests and the surface table, never a gateway
  decision.

### 4.4 What "404 by construction" and T3 can honestly claim

- A request whose `(method, path)` matches no row of this plane's table gets 404 with no backend call.
  That is total for non-GET requests and for every reserved prefix (`/api/**`, `/ws`, `/_strata/**`,
  `/federation/**`, ...); it is the router-completeness property, now a theorem over the table.
- `GET /*page` matches every GET path no other row matches, so for pages the 404 is the backend's:
  `match_route` over the tenant schema and the reserved-route table of `site-as-data.md` 5.2. The kernel
  guarantees only that such a request reaches the view operation and nothing else.
- T3 is "the gateway's call is the backend operation of the highest-ranked matching row, with that
  row's guard satisfied". It is not an authorization theorem; that is T7, on the backend.

### 4.5 Planes

`Config.plane` is `Site`, `Manage` or `Dev`.

**Build.** Cargo resolver 2 unifies features across every package built in one invocation
(`Cargo.toml:2`), and today's image builds `strata-backend` and `strata-bff` together with one
`CARGO_FEATURES` (`deploy/Containerfile:28-37`); `strata-model-core` is a dependency of the kernel,
substrate and backend (`purity.rs:262-282`). So a feature on `model-core` would be switched on for the
site gateway by whichever crate needs manage rows. Instead:

1. specc emits the edge rows into two crates, `strata-edge-site` (rows on the site plane) and
   `strata-edge-manage` (rows on the manage plane: `account`, `manage` and `service` contracts),
   that only `gateway-kernel` depends on (optional dependencies behind its `plane-site` and
   `plane-manage` features). The backend access table and `site-as-data.md`'s reserved-prefix
   projection stay in `model-core`; the projection names manage prefixes, which are public, but holds
   no manage row, backend path or plan.
2. The site gateway is built in its **own** invocation, `cargo build -p strata-bff
   --no-default-features --features plane-site`, separate from the runtime's build. `isolation-aws.md`
   4.9's plane `"features": ["site-only"]` applies to the gateway unit only (section 11).
3. A test inspects the built site binary: no string equal to a backend path or route of a row that is
   only on the manage plane (taken from the manage table), so no manage, account or service route. The conformance suite's site-surface subset runs against the site
   build, not only the `Dev` build.

**Rules.**

1. The head phase refuses a host whose binding kind the plane does not admit (an ALB or DNS misroute)
   with **421 Misdirected Request**, empty body, `no-store`. 421 for a known other-kind host versus 404
   for an unknown one tells a scanner the host's kind; bindings are public in DNS, so this is accepted
   and stated.
2. In `Dev` both tables are linked, and the row lookup is keyed by the **host's binding kind**, not by
   `Config.plane`, so a site host never answers a manage row; a row absent for that kind is 404
   (`tenant-code.md` 4.1, host-kind routing).
3. Header authority. On the manage plane, `cf-manage`'s response headers policy (`isolation-aws.md` 4.4)
   is authoritative for CSP, COOP, CORP, XFO and HSTS; `seal` emits the same values so development and
   non-CloudFront deployments are covered, and a CI check compares the two. On the site plane `seal` is
   authoritative (the per-tenant CSP is built from the release).
4. A host rebinding (tenant or kind) is refused through the backend's `x-strata-site` cross-check
   until the gateway's list catches up. A cross-check refusal answers 503 with `Retry-After` and
   emits `RefreshHosts { miss: true, wait: false }` (3.3.1), so the refresh is asked for at once
   rather than at the next aged refresh. Bound while the listing works: `max_age + miss_interval`
   (the refresh may be inside the miss interval, `hosts.rs:156-167`). When the listing fails the old
   list is believed until `max_stale` (10 x `max_age`, 600 s at today's 60 s, `hosts.rs:106-110`),
   so the refusal lasts up to that; after it the host is unknown (404). The page plan must not turn the
   refusal into a blank 200 (today's rule at 2389-2394 would).

### 4.6 Generated-layer work

1. `bffRoute` structured: `{method, path}` in 5.3's grammar plus the platform wildcard, comment to
   `description`.
2. A backend binding per row (`backendRoute`, or the generated `/<component>/<contract-id>` path);
   `quota.rs` `ROUTES` generated from it.
3. The backend access table generated from contract `auth` (`match`, `roles`, `stepUpMs`, `scheme`) in
   two parts: pre-body (`fixed` rows, in `gate`, replacing `precheck::RULES`) and post-parse
   (`backend:*` rows, with the discriminator); per-view requires for `ops::view`; `match` added to the
   contract format (`runtime/routes.rs:145`).
4. A pure authorizer core: `authorize_access` is async and calls deployment holes
   (`model/routes/src/routes.rs:163-416`). Split into a pure staged `decide` (head facts, then session
   facts) and the lookups. The backend uses it in both phases.
5. `surface` on every contract (default `manage`) and on views and object types (`tenant-code.md` 4.2).
6. The edge crates per plane, the precedence check (4.3, 4.5); the screens module (3.6, step 3).
7. The edge crates must not depend on `strata-runtime` (`crates/model/routes/Cargo.toml` does).
8. `realisation: "generated"` on gateway contracts whose code is hand-written (`boundary.jsonc:325`)
   should read `manual` until the table is in the path.

## 5. What the kernel enables for the other designs

**Origins and surfaces (`tenant-code.md` 4.1-4.3, 5; `isolation-aws.md` 4.5).** The gateway gives
host-kind routing a pure, table-driven form: plane refusal, per-plane tables, the cookie chosen by host
kind (`__Host-strata_site` Lax on site, `__Host-strata_sid` Strict on manage, owner decision 4), the
kind-aware origin check and the `HMAC(secret, tenant | origin)` visitor token, `x-strata-host` on every
call, Fetch Metadata filtering, COOP/CORP in `seal` by the row's header profile (4.3), the CSP by host kind with `Need::Release` for the
release-derived CSP, and the redirect sign-in as two plans (begin: verifier from `Moment.entropy`,
`Call(/internal/site-sign-in/begin)` for the backend-sealed attempt, PKCE cookie, bodyless 303;
redeem: `Call(/internal/site-sign-in/redeem)`, site cookie, clear PKCE, bodyless 303 on every
outcome; `tenant-code.md` 4.2 owns the protocol). These are **defence in depth**: the surface control
is the backend gate and the plane, as `tenant-code.md` 4.2 and `isolation-aws.md` 4.5 say. Per-tenant
caps (`tenant-code.md` 4.8) are keys in `window_step` and `cap_step`.

**Bootstrap (`site-as-data.md` 8.1).** `substrate::shape_page` is a pure function of (index, session
answer, view answer, manifest head, parts); the gateway seals it. "No `<` in the bootstrap, no inline
script, same bytes for same inputs" become unit and property tests in substrate. Order: step 5 captures
golden bootstraps of today's page and ports it unchanged; `site-as-data.md`'s inlining then lands as a
change to `shape_page` with new goldens, so no golden file is rebaselined mid-port.

**Seeding (`seeding.md`).** A generated seed with many sites can check offline, with `start` over a
synthetic `Hosts`, that every host resolves to one tenant and plane and every origin to its own site.

**Live updates.** Unchanged; `ws_step` makes "nothing is forwarded before the upgrade's checks passed"
structural.

## 6. Threat model

| # | Attacker | Capability | Control | Evidence today | Work |
|---|---|---|---|---|---|
| A1 | Any client | Arbitrary `Host`, `Origin`, XFF, `CloudFront-Viewer-Address`, `x-strata-*`, `tenant` inputs, cookies, duplicate headers, absolute-form targets, non-UTF-8 values | Head phase: origin-form only, duplicates refused, canonical host, forwarding headers believed only from trusted CIDRs, `x-strata-*` never copied; tenant from host; backend re-resolves from `x-strata-host` and checks session tenant | `edge.rs` `the_site_comes_from_the_host_and_nothing_the_client_says` (`gwy-001`); `auth.rs:258-270` | T1; backend host resolution (step 7) |
| A2 | Another site in the victim's browser | Cross-site requests with cookies | Origin bound to tenant and kind, token, SameSite | `gwy-002`, `gwy-004`, `gwy-256`, `gwy-257` | T2 |
| A3 | Tenant A's owner | Points a host or origin at B; mints visitor tokens on A | Host unique per tenant (D-6680); origin's binding same tenant and kind; MAC over tenant and origin | Code; no cross-tenant origin test found (not verified) | T1, T2 |
| A4 | Signed-in person lacking a capability | Calls a contract they may not | Backend access table (pre-body or post-parse), then handler and kernel | `precheck.rs` for 27 operations; handler checks; BFF-only for `diagnostics-run`, `content-draft-read` (2.9 item 3) | Step 1 hand checks; T7 |
| A5 | Tenant code on `S_t`, running with the visitor's site cookie (including an owner signed in on the site host) | Script calls `/api`, `/ws` on the site, posts any intent body (a `save-site-settings` intent included), calls `M_t` | **No manage-only row** on the site plane (binary scan). On the multiplexed site rows (`/api/records`, `/api/view`, `/api/search`, aggregates, `/ws`; 4.3) the gateway forwards any body and is **not** a control: the backend is the sole control, by the operation gate, the object-type and view surface checks, and the `site-commit` row policy that confines record writes to `site_object_types` (`isolation-aws.md` 4.5). `M_t` refuses `S_t` origins (kind-aware origin) and the site cookie never reaches it (host-only cookies) | Not built | T4 (manage-only rows); T7; per multiplexed site row, a step-9 test that every non-`site` contract and every manage object or view arriving on the site plane is refused before any effect, plus `isolation-aws.md`'s forbidden-write test as the `site-commit` role; `tenant-code.md` 5 |
| A6 | Socket or request flooder | Many sockets, rotating cookies or IPv6 addresses, minted visitor tokens, huge frames, slow reads | Caps keyed on verified session ids and /64 only; frame re-check; bounded queue; `/api/session` rated | `limits.rs:185`; `ws-bench`; **IPv6 not aggregated today** (2.9 item 5) | Step 1; T5 |
| A7 | Host scanner | Made-up host names | One fetch per miss interval under one lock | `hosts.rs:232-270`; `gwy-3065`, `gwy-3067` | T6 |
| A8 | Reflected value | Text into title, header, redirect | `escape_html`, `<` escaped, `safe_path`, config-only absolute addresses | Code (P3, S5-S6) | Property tests on `shape_page` and redirects |
| A9 | Unauthenticated body flooder | Large bodies to any body route without origin or token, at the BFF or (with any foothold on the private network) at the backend | No body before guards (3.4 rule 2); backend capability check before the upload body; per-source concurrency cap on every body row | **Not held today** (2.9 items 1-2) | Step 1; T2 corollary |
| A10 | Owner of the site gateway process | Sends any request to its backend, with any `x-strata-host` | `STRATA_SURFACE=site` and the backend's host-kind refusal; database roles, KMS policy (`isolation-aws.md` 4.5, G6) | Not built | T7 |

Not covered: HTTP framing and smuggling (`gwy-261`), axum and hyper parsing, TLS, DNS, browsers
honouring headers.

## 7. Proofs and tests

### 7.1 What Lean could state

`lean/Strata/Gateway/Edge.lean` models `start`, `edge_step` and `seal` over abstract heads (header
multimaps), quantified over every edge table and host list, so the theorems hold for whatever specc
generates. All gateway theorems are defence in depth relative to the backend's checks.

| Id | Statement | Notes |
|---|---|---|
| T1 | **Backend headers from validated inputs only.** For every head `h` (arbitrary header multimap, including browser `x-strata-*`, query and body `tenant`), every backend-bound request the kernel emits (`Call`, the `call` of every `Fetch` including the session lookup, the upgrade's upstream request) carries `x-strata-site = resolve(cfg, hosts, host h)` and `x-strata-host = canon(host h)`; `x-strata-origin`, if present, equals an `Origin` of `h` that passed the kind-aware check; `x-strata-session`, if present, equals a cookie value that passed V5; no other value from `h` in the `x-strata-*` namespace is emitted; every `HostAction::Fetch` carries exactly the hostless set | Holds by construction once rule 5 is the model's definition of `Call.headers`. Its weight comes from the differential and the shell scan (no header built outside the kernel), not from the theorem |
| T2 | **Origin and token before effect.** On a row whose guard needs origin, every `Call` and every `ReadBody` is preceded in the run by an `Origin` whose binding has the host's tenant and kind; with a token guard, by the session's token or a visitor token whose MAC is over `(tenant, origin)` and unexpired; with an `Admit` still on the row, by an admitted answer; a `Fault` on a gating need yields a refusal | No `axiom`: the repo forbids one in `lean/Strata` (`crates/verification/tests/correspondence.rs:278-309`; theorems must use standard axioms only, `:141-160`). The MAC is symbolic: `mac : Key -> Msg -> Tag` is a parameter of the model, the attacker's heads are drawn from a knowledge set closed under the attacker's operations that never contains `cfg.token_key`, and unforgeability ("a tag in attacker knowledge equal to `mac key m` implies `m` was issued by `start`") is a **hypothesis of T2**, a field of the model's `Mac` structure. T2 is conditional on it, which is what HMAC-SHA-256 is assumed to give; rules 2 and 3 of 3.4 |
| T3 | **Routing matches the table.** Every `Call` is the backend operation of the highest-ranked row matching `(kind, method, path)` under 4.3's order, where `kind` is the plane, or in `Dev` the host's binding kind; a request matching no row yields 404 and no `Call` | Not authorization (4.4) |
| T4 | **Plane.** A host whose binding kind the plane does not admit yields 421 and no `Call`. The site build containing no manage-plane-only row (manage, account, service) is a build test (4.5), not a theorem | Conditioned on a fresh directory |
| T5 | **Socket.** In every reachable `Conn`: no forward before open or after closing; every forwarded frame parses and is at most 16 KiB; `queued <= 128`, the exceeding event closes. With `cap_step`: open sockets per verified session id at most 8, per /64 at most the source cap | Assumes the shell reports drains and holds capacity 128 |
| T6 | **Host list.** A list older than `max_stale` is never used; between two fetches at least `miss_interval` passes; a listing with duplicate hosts or an unknown kind is refused; a request run emits at most one `RefreshHosts { wait: true }` and decides on the snapshot it is handed after it | Assumes one-lock read-modify-write |
| T7 | **Backend authorization** (owned with the backend): an operation call is executed only if the backend's host resolution gives a binding whose kind `STRATA_SURFACE` admits, the generated `decide` over its access row (pre-body or post-parse, by the row's discriminator) and resolved facts admits it, and the surface gate admits its operation, object type and view | The pure core of 4.6 item 4; L1-style differential as for the kernel |
| T8 | **Bounded runs.** Every run reaches exactly one `Reply` within `k` events, with at most `n_plan` calls and at most one host refresh wait; no action after `Reply` | Per plan |

**System refinement.** In `lean/Strata/System/Protocol.lean` the BFF forwards a request with its
token and has no host (`:128-131`); the commit's tenant comes from the session (`begin`, `:137-141`,
`C.sessions tok = some (t, p)`). Add the host to `req`; make `bffForward` allowed only when the gateway
relation admits it, carrying the host into `fwd`; make `begin` resolve the tenant from the host with the
backend's own bindings and require `t` (the session's tenant) to equal it, as `auth.rs:258-270` does.
Then `protocol_refines` also says "every commit is for the tenant of the request's host". Without the
equality step it does not follow. `bffForward` appears in proof cases at `:1056, 1400` and in the
non-vacuity example near `:1668` of a 1,678-line file, so this is a real proof change.

### 7.2 Tying Lean to Rust

The kernel's method (`crates/verification/tests/correspondence.rs:1-6`, D20) compares the Lean
executable and the Rust code on **committed scenario files**, line by line; evidence, not proof. The
gateway needs more coverage than hand-written scenarios give, so step 9 adds a generator (new work,
costed there) that draws heads from the edge table and a synthetic host list (known, unknown, ported,
upper-case, trailing-dot, other-plane, newly bound hosts with the refresh answering or failing; own,
foreign-tenant, other-kind, unlisted origins; duplicate `Host` and `Origin`; origin-, absolute-,
authority- and asterisk-form targets; non-UTF-8 values in read and unread headers; multi-line XFF and
`CloudFront-Viewer-Address` (v4, `[v6]:port`, malformed, two lines) from trusted and untrusted peers; well formed, short, foreign cookies; session,
visitor-own, visitor-other, expired tokens; off-table paths), and answer sequences including faults at
each `Need`, and commits its output as scenario files. The same method covers `ws_step` and
`hosts_step`; the generated session and outage steps are tied to the specification through Exegra
instead (3.6). Golden tests for `shape_page` as in section 5.

**Shadow mode** (step 9) compares decisions only: for each request in CI the old handler runs against a
recording mock backend, and the kernel's action sequence is compared with the recorded call sequence,
minus the allow-list of 3.8. Effectful calls are never made twice against a real backend.

### 7.3 Stays test-only

CSP effect in browsers, cookie handling, framing, relay timing under backpressure, disclosure end to
end, the conformance suite, the `tenant-isolation` project of `tenant-code.md` 5.

## 8. Migration and cost

Each step ships alone and keeps every test green.

| Step | Change | Guarded by | Weeks |
|---|---|---|---|
| 0 | D23 ("the gateway decides in a pure kernel; the shell performs I/O", with the exact dependency allowance of 3.6); empty crate in the purity scan; `backend` must not depend on it | `purity.rs` | 0.4 |
| 1 | **Present-day fixes** (2.9 items 1-7, none needing the tenant decision): every body-taking BFF handler reads after its guards; per-source concurrency cap on every body route; /64 keys; `/api/session` rated; duplicate-host listings refused; distinct token secret (`gwy-1400` edit); backend upload and chunk handlers check capability (any-of) before the body; backend checks `diagnostics-run` and, on desk views, `content-draft-read`; dead idempotency branch removed | New `edge.rs` and backend tests (refusal before body read); conformance | 1.5-2.5 |
| 2 | `protocol` pure | Build, purity | 0.2-0.4 |
| 3 | Move pure helpers verbatim (V1-V5, cookies, tokens, `client_address`, `hosts_step`, window and cap arithmetic with the new keys); specc emits the screens module into `model-core`, removing `include!` | Moved unit tests, `edge.rs` (23 tests); generated screens equal today's | 1.5-2 |
| 4 | Head phase and `seal` (E1-E7, duplicate headers, canonical host, origin-form target, header byte rules); **client address**: `STRATA_TRUSTED_PROXIES` takes CIDRs, `STRATA_VIEWER_HEADER` names the viewer-address header, E1 and E2 as 3.4 rule 1 (needed before any AWS deployment, `isolation-aws.md` 4.3); **header profiles**: `seal` keyed by a per-route profile (4.3), hand-assigned until step 8 generates the column, `release-asset` checked against `tenant-code.md` 4.13. Bindings carry `HostKind::Legacy` until step 7: `Dev` admits it and routes it to every row (today's behaviour), `Site` and `Manage` refuse it with 421, and the plane builds (step 10) come after step 7, so no plane gateway meets one | Header table tests; client-address unit and scenario tests; Playwright | 0.8-1.1 |
| 5 | `edge_step` and the driver, with `Fetch { need, call }`, `RefreshHosts` and `HostsRefreshed` (3.2, 3.2.1) and the answer mapping of 3.3.1; port session, sign-in, sign-out, page, view, upload and the guarded plans, **each keeping its `Admission` as `Fetch(Admit)`**; `shape_page` goldens; content and `shape_page` move to substrate | Goldens; conformance; `signin.rs` tests; driver scan | 2.5-3.5 |
| 6 | `ws_step` | Correspondence; `ws-bench`; Playwright live update | 1-1.5 |
| 7 | Backend resolves tenant and kind from `x-strata-host`; `x-strata-site` cross-check; host-kind refusal against `STRATA_SURFACE`; `x-strata-spec`. **Decision and spec**: D24 superseding D15; rewrites of `gwy-1400`, `gwy-1401`, `gwy-3064` and the gateway component's "Resolve tenant by host"; `main.rs` no longer requires `STRATA_SITES`, static entries development-only per `tenant-code.md` 4.1; compose and `deploy.jsonc` bind hosts in the backend directory. About 18 backend test files set `x-strata-site` directly and move to `x-strata-host` (`crates/backend/tests/*.rs`, grep `HEADER_SITE`); relay upstream headers. **Hostless routes** named and generated (`/internal/health`, `/internal/platform/hosts`; 4.2); **host listing** widened to 3.2.1's schema with `kind` on every binding, both kinds on every plane; the `host-mismatch` and `spec-mismatch` error kinds. The backend half of this step is `tenant-code.md` step 1b, on which its steps 2 and 4 wait; the BFF report and the refusal to start with `max_stale` above 600 s outside development (`tenant-code.md` 4.7) are gateway-shell behaviour added here | Backend tests; conformance; requirement checks | 2-3 |
| 8 | specc: structured `bffRoute` with the platform wildcard and 4.3's precedence check, edge crates per plane, access table in two parts with `match` and discriminators, per-view requires | Generated tests; conformance (142) | 3.5-4.5 |
| 9 | Edge table in the path; hand tables deleted; `Admission` literals retired row by row (4.2); scenario generator; shadow comparison with the 3.8 allow-list first; per multiplexed site row, the refusal test of A5 | Shadow; per-row refusal tests; conformance; generated route gate | 4-5 (the edge part of WG-5425) |
| 10 | Plane builds: separate cargo invocation for the site gateway, binary scan, site-surface conformance subset, 421 rule, header parity with `cf-manage` | Binary scan; zero-manage-row test | 1-1.5 |
| 11 | Lean: `Edge.lean` T1-T4, T8 with differential (3-4 weeks); protocol refinement (2-3); T5-T6 (1-2) | `lake build`; correspondence | 6-9 |
| M | `strata-machine-core` refactor and per-subject emission (3.6); needed before the session copy (open question 2), independent of 0-11 | Purity; generated machine tests; Exegra traces | 1-2 |
| 12 | `tenant-code.md` features as plans and inputs | Its section 7 | per `tenant-code.md` |

**Cost, added up.** Steps 0-6: 0.4 + 1.5 + 0.2 + 1.5 + 0.8 + 2.5 + 1 = 7.9 weeks low, 0.4 + 2.5 + 0.4 +
2 + 1.1 + 3.5 + 1.5 = 11.4 high. Steps 7-10: 10.5-14. Step 11: 6-9. **Total 24-35 weeks** (24.4-34.4)
before step M
(1-2) and `tenant-code.md`'s items. Round 1 said 10-15 and round 2's draft 18-26; its own table summed
to about 21-28, and the work it left out (the spec and decision changes, the backend test files, the
relay, per-row admission retirement, the two-part access table, the wider step 1 and the scenario
generator) adds the rest. WG-5425 covers only part of steps 8-9; its other criteria (SQLite table
comparison, digest recipients, webhook parameter names, PUT/PATCH/DELETE) are separate work. Kernel
about 3,000 lines plus tests; shell from 5,409 lines (`wc -l crates/bff/src/*.rs`) to 1,500-2,000.
Estimates from the inventory, not measurements.

Steps 0-6 pay off alone: step 1 closes the present-day defects, and after step 3 moves the screens
module the content move of step 5 has no dependency on step 8. Nothing in 0-6 deletes an admission.

## 9. Alternatives

1. **Keep a shell, with substrate for page content only.** Cheapest. Rejected as the whole answer:
   tenant, origin, CSRF, plane and header decisions stay in async handlers testable only through a
   running stack.
2. **One-shot pipeline (`route -> needs -> admit -> shape -> seal`).** Round 1's design; rejected
   (3.1): it cannot express dependent effectful calls or per-answer fallbacks.
3. **Contract-keyed table with gateway discriminators** (query `path` against `viewName`, body intent
   kind). Rejected: for `/api/records`, `/api/invite/accept` and tenant views the discriminator is
   domain data only the backend holds; the gateway would duplicate the backend's dispatch and still be
   wrong for tenant routes.
4. **Gateway admission via `/internal/admit` as the end state.** Rejected as the end state: a second
   round trip per guarded request, a window between the admit call and the operation call, a third copy
   of capability data. Kept **transitionally**, per row, until the backend refuses at the same point
   (4.2); streaming bodies remove the reason to admit before forwarding only once that holds.
5. **Gateway as the tenant authority** (D15 and the current spec). Rejected: the backend already binds
   sessions to the site header, `tenant-code.md` already has it resolve kind from the host, and one
   resolver of record is simpler to prove and removes the static-override split. The cost is the spec
   and decision change of step 7.
6. **Fold the decisions into the backend kernel.** Rejected: the backend kernel decides for one
   tenant's `State`; cookies, origins and CSP should not enter its dependency allowance (D22,
   `purity.rs:262-287`).
7. **Reuse the frontend kernel.** Rejected: in the browser it is on the wrong side of the trust
   boundary; embedded it brings a JavaScript engine into the edge.
8. **Generated handlers** (WG-5183's wording). Rejected: a hundred generated handlers are a hundred
   places for a template bug; one interpreter over data matches `site-as-data.md` 3.6.
9. **Hand-write every gateway machine.** Rejected for the session copy and the outage behaviour: they
   have spec machines with an Exegra link, and the refactor of 3.6 is bounded. Kept for the host list,
   the socket and the per-request plans, which have no spec machine.
10. **Plane tables behind features of `model-core` in one build.** Rejected (4.5): feature unification
    puts manage rows into the site gateway whenever any co-built crate needs them.

## 10. Open questions

1. Closed (owner decision 11, 2026-11-28): `crates/gateway-kernel` for edge security, substrate for
   page content including `shape_page` (3.6).
2. Session copy (`gateway-session-flow-impl`): build with the kernel (after step M), removing the
   session call per guarded request, or wait for the identity service of D-4?
3. Backend binding: `backendRoute` on contracts, or serve every contract at `/<component>/<contract-id>`?
4. Backend host resolution (4.2): does the backend keep the bindings in memory per process (as the BFF
   does) or read them per request from the control database? Freshness bound to state either way.
5. Owner: D24 superseding D15 and the `gwy-1400`/`1401`/`3064` rewrites (step 7). This doc and
   `tenant-code.md` 4.1 both depend on it.
6. Step M's first-day check: do the generated machine sources pass the purity scan with `regex` and
   `uuid` allowed, and can specc emit the `subject: gateway` machines as their own module? Separately:
   write spec machines for the host list and the socket so they get the same link?
7. `page` answers 200 with no view when the view call is refused for a reason other than not-found or
   unavailable (2388-2394). 3.3.1 keeps that and maps only the cross-check refusal to 503 with
   `Retry-After` (4.5 rule 4). Should the page also map 401 and 403 to their status?
8. HSTS `includeSubDomains` whenever any origin is https (2611-2618): per host under the kernel; wanted
   before custom domains?
9. Validate upstream (backend to browser) frames in `ws_step`? Today passed through (`relay.rs:144-149`).

Settled in round 3: the host miss is a kernel round trip (3.2.1); the client address follows
`isolation-aws.md` 4.3 (3.4 rule 1); T2 needs no axiom (7.1).

Settled in round 2: streaming through `reqwest` is feasible with its `stream` feature (3.2); the server
is HTTP/1 only, so there is no `:authority` to reconcile (3.2); a shadow gate that fails on any
disagreement is acceptable with the allow-list of 3.8.

## 11. Changes owed by companion docs

Each item is what the named doc had to change to agree with this one. Every item is done (the round 3
items in round C3) and kept as the record.

**`guarantees.md`**: **done** in round C (its 3.1, 3.2, 3.3 and review log rows "C Authority split"
and "C Generated machines").
1. 3.1 table, gateway row: "states T1-T6" becomes T1-T8 (T7 owned with the backend); "would be scanned
   (`bff-kernel.md` 3.4)" becomes 3.6.
2. 3.2 item 2: host to tenant, surface admission and sign-in method per surface are backend
   authority (`bff-kernel.md` 4.2); the gateway kernel holds host routing, plane refusal, the
   kind-aware origin check, cookies, the sign-in plans and socket limits, as defence in depth.
3. 3.2: `bff-kernel.md:256-257` and "`bff-kernel.md` 3.5 agrees" become 3.6; "`bff-kernel.md` 7.1
   states T1-T6" becomes T1-T8; consequences item 2's "T1-T6" likewise.
4. 3.2 last paragraph: only the session copy and the outage behaviour are generated with L2, after
   step M; the host list and socket steps are hand-written with a Lean differential (L1-style) unless
   spec machines are added (`bff-kernel.md` open question 6).
5. 3.3, row "Host to tenant, origin kind": owner is the backend (resolution) with the gateway (T1);
   "no platform or manage host maps to tenant-supplied assets" is not this doc's T4 (T4 is the plane
   refusal) and needs its own owner, `tenant-code.md` or `isolation-aws.md`. Row "Surface admission":
   owner backend gate (T7), gateway defence in depth.

**`site-as-data.md`**: **done** in round C (its 5.2, 5.3, section 10 and review log row "C Edge
table alignment").
1. 5.2: "its 4.2" becomes 4.3; `surface` is a set for rows that carry both surfaces; the table also
   has `bodyCap`, `access` and `selection`; `rated` adds `/api/session`.
2. 5.3: the edge table uses this grammar plus a trailing wildcard segment for platform rows only, and
   the precedence of `bff-kernel.md` 4.3 (wildcard ranks below non-wildcard at equal literal count,
   `GET /*page` last); the path corpus should include edge rows.
3. Section 10: "per `bff-kernel.md` 4.2" becomes 4.3; "Bootstrap inlining ... `crates/bff` (or the
   gateway kernel)" becomes `substrate::shape_page`, sealed by the gateway.
4. 1.3(a) already agrees (substrate builds the bootstrap); no change.

**`site-as-data.md`**: round 3 items, **done** (its 5.2, review log row "3 Owed by ...").
5. 5.2 (`site-as-data.md:497`): the surface set is `site`, `account`, `manage`, `service` (`staff`
   never in a gateway table), and a path on both planes is two rows, one per plane, each listing only
   its plane's contracts (4.3).
6. 5.2: the column is `body_cap`, not `bodyCap`; every edge-table key is `snake_case`; the table
   also has `plane` and `headers` (the header profile, 4.3).

**`guarantees.md`**: round 3 item, **done** (its 3.3 T2 row, 4.3, 5.3; review log row "3 F5").
6. The T2 row (gateway, origin and CSRF): T2 is conditional on a MAC unforgeability hypothesis, stated
   as a premise of the theorem, not an `axiom` (`bff-kernel.md` 7.1).

**`tenant-code.md`**: nothing owed; round 3 adopts its 4.13 asset headers as the `release-asset`
profile (4.3) and its 4.2 surfaces as the per-plane contract lists. Round 2's four items (spec edits cited in 4.1's static host map,
404 within a plane versus 421, `x-strata-host` and the full `Binding`, `x-strata-origin` named in
the cutover) were applied there in round C. In the other direction, `tenant-code.md` 9 item 4 (its
step 1b is the backend half of step 7; the BFF report and the `max_stale` cap are gateway shell) is
applied in section 8, step 7 (round C3), and 4.3 now reads `publication` as `{read: [site, manage],
write: [manage]}` (`site-as-data.md` cross-document items).

**`isolation-aws.md`**: **done** in round C2 (its 4.5 site row and "Fail closed", 4.9). Round 3 adopts
its 4.3 client address (CIDR-trusted peers, `CloudFront-Viewer-Address`); nothing new owed.
1. 4.5 and 4.9: "gateway built without manage, account or service routes (a cargo feature)" needs
   the gateway built in its own cargo invocation with `--no-default-features --features plane-site`;
   the plane's `"features": ["site-only"]` applies to the gateway unit only, and
   `deploy/Containerfile`'s single `cargo build -p strata-backend -p strata-bff` splits.
2. 4.5 "Fail closed": add the backend rule that refuses any `x-strata-host` whose bound kind
   `STRATA_SURFACE` does not admit.

**`seeding.md`**: nothing owed.

## Review log

| Round | Finding | Severity | Disposition | Where |
|---|---|---|---|---|
| 1-B | F1 one-shot pipeline cannot express dependent effectful calls | blocker | Accepted; redesigned as per-request machines with explicit failure transitions and the gating/content rule | 3.1-3.4, T8 |
| 1-B | F2 route-keyed table: 19 contracts on `/api/view`, two on `/api/records` and invite accept, page fallback | blocker | Accepted, verified by count; rows keyed by backend operation with `selection`; "404 by construction" and T3 restated; `desk_capability` replaced by backend per-view requires | 4.1, 4.3, 4.4 |
| 1-B | F3 `Need::Admit` from `requires` breaks anonymous contracts; duplicates `precheck::RULES`; T3 not authorization | major | Accepted; backend generated access table for `scheme: session`, `/internal/admit` removed, T3 renamed, T7 on the backend | 4.2, 7.1 |
| 1-B | F4 gateway surface contradicts `tenant-code.md` 4.2 | major | Accepted; backend authoritative, gateway defence in depth, `x-strata-host` added | 4.2, 5, T4 |
| 1-B | F5 no deployment mode for planes | major | Accepted; `Config.plane`, per-plane modules behind features, 421 rule, header authority with `cf-manage` | 4.5 |
| 1-B | F6 tenant decision not the gateway's alone; T1 trivial | major | Accepted; V2 corrected, backend resolves from host (adopted), T1 over emitted headers, `session.tenant` step in the refinement | 2.2, 4.2, 7.1 |
| 1-B | F7 generated machines are impure | major | Accepted; hand-written pure steps, Lean differential; `guarantees.md` 3.2's "L2" claim should follow | 3.6 |
| 1-B | F8 non-JSON bodies; bodies read before guards | major | Accepted; `Body`/`ReplyBody` variants, rule 2, present-day defect stated with a step-1 fix | 2.9, 3.2, 3.4 |
| 1-B | F9 header map loses multi-valued headers | minor | Accepted; multimap, duplicate refusal, `:authority` | 3.2, 3.4 |
| 1-B | F10 caps per cookie string; shell-held bounds | minor | Accepted; verified keys, /64, frame re-check, T5 assumptions | 3.5, T5 |
| 1-B | F11 T6 depends on the lock; static sites; duplicates | minor | Accepted | 3.5, 2.9, T6 |
| 1-B | F12 T2 and sign-in stale against `tenant-code.md` | minor | Accepted; tenant-and-origin MAC, kind-aware origin, two cookies, `Need::Release`, Fetch Metadata and COOP/CORP | 5, T2 |
| 1-B | F13 drift inventory incomplete; origin-first order | minor | Accepted; full list, staged order kept | 2.8, 3.4 |
| 1-B | F14 `include!` ban; `title_text` collision | minor | Accepted; screens module in `model-core`, rename | 3.6 |
| 1-B | F15 rate owner; shell picks headers; shadow mode | minor | Accepted; `Charge` action with `window_step`, all headers, decisions-only shadow | 3.2, 7.2 |
| 1-B | F16 estimate and ordering optimistic | minor | Accepted; re-estimated 18-26 weeks, WG-5425 scope, bootstrap order, spec-hash invariant | 5, 8 |
| 2 | F1 uploads not in `RULES`; backend reads 1-8 MiB before the capability check; `diagnostics-run`, `content-draft-read` BFF-only; step 5 would drop admission early | major | Accepted, verified (`precheck.rs:42-86`, `files/routes.rs:57-67, 93-108`, `upload.rs:181-203`, `http.rs:607-633`, grep). Present-day defects 2.9 items 2-3 with step-1 backend fixes; step 5 keeps every literal as `Fetch(Admit)`; per-row retirement in step 9 with a refusal-point test | 2.9, 3.3, 4.2, 8 |
| 2 | F2 path-keyed gate cannot admit multiplexed rows pre-body; `/api/records` has five contracts | major | Accepted, verified (`boundary.jsonc`). Access table in two phases (pre-body `fixed`, post-parse `backend:*` with discriminator); count corrected; `match: any` named for `mutate-record`, `fetch-subject-export`, uploads | 4.1, 4.2, 4.3, 4.6 |
| 2 | F3 static sites dev-only contradicts `gwy-1400/1401/3064`, D15, gateway responsibility | major | Accepted, verified. Reclassified as specified and wrong for the target; D24 and spec, compose, deploy edits in step 7 (moved from step 1, which no longer depends on them); dependency on `tenant-code.md` 4.1 stated | 1, 2.2, 2.9, 4.2, 8, 10 q5 |
| 2 | F4 `x-strata-origin` and service token missing from kernel headers; D17 misused | major | Accepted, verified (`routes.rs:298-315`, `passkey.rs:62`, `link.rs:98, 237`, `invite.rs:166`). Full header set in 3.2, T1 covers origin and session, 4.2 row corrected, D17 citation dropped | 2.4, 3.2, 3.4, 4.2, T1 |
| 2 | F5 cargo feature unification across one image build | major | Accepted, verified (`Containerfile:28-37`, resolver 2). Edge crates per plane, separate site-gateway invocation, binary scan, site conformance subset; `isolation-aws.md` change listed | 4.5, 9 alt 10, 11 |
| 2 | F6 generated-machine rejection overstated | major | Accepted, verified (`machine.rs:9-13, 409-440`, imports). Refactor costed (1-2 weeks, step M) with its unknowns; generated steps for session copy and outage; hand-written only where no spec machine exists | 3.5, 3.6, 9 alt 9, 10 q6 |
| 2 | F7 sibling-doc conflicts beyond the one named | major | Accepted. Section 11 lists each change owed; `shape_page` in substrate; 5.3 grammar and precedence adopted with a platform-wildcard extension; 5.2 columns and non-contract rows; full `Binding` | 3.2, 3.6, 4.3, 5, 11 |
| 2 | F8 hidden step dependency; estimate does not add up | major | Accepted. Screens module moved to step 3; omitted work added; table re-summed to 24-34 weeks plus step M | 3.6, 8 |
| 2 | F9 tables diverge from handlers | minor | Accepted; sign-out `Fault` row, page sequential and 503 row, CT-839; the rest are intended changes in the 3.8 allow-list | 3.3, 3.8 |
| 2 | F10 counts | minor | Accepted; 27 rules, 12/7 view contracts, five on records, 119,494 lines, 142 tests, `:1668` is non-vacuity | 2.3, 2.8, 4.1, 7.1 |
| 2 | F11 present-day facts missed | minor | Accepted; IPv6, unrated body routes, every extractor, dead branch, token secret added | 2.1, 2.3, 2.8, 2.9 |
| 2 | F12 caps keyed on visitor nonce | minor | Accepted; visitors keyed on /64 only, `/api/session` rated | 3.5, A6 |
| 2 | F13 `:authority` and streaming can be settled | minor | Accepted, verified (`Cargo.toml:80, 86-87`, no `h2` in `Cargo.lock`, `tokio-util` present). Field dropped, streaming settled, both open questions closed | 3.2, 10 |
| 2 | F14 host-kind and plane gaps | minor | Accepted; backend host-kind refusal (4.2, T7), canonical host, `Dev` keyed by binding kind, 421 oracle stated, rebinding not a blank 200 | 3.4, 4.2, 4.5, T3, T7 |
| 2 | F15 2.9 item 4 partly settled | minor | Accepted; impact stated for the shipped template and for arbitrary bundles | 2.9 |
| 2 | F16 T1, T3, scenario generator | minor | Accepted; T1's weight attributed to the differential and scan, T3 with precedence and `Dev` key, generator costed as new work in step 9 | 7.1, 7.2, 8 |
| C | `isolation-aws.md` 9 (`bff-kernel.md` item): site gateway also built without `account` routes; surfaces now five | consistency | Applied: surface row names `site`, `account`, `manage`, `service` (`staff` on the control plane) and what each plane's `STRATA_SURFACE` admits; rows go to the manage plane when any contract is `account`, `manage` or `service`; `strata-edge-manage`, binary scan, T4 and A5 cover account and service rows | 4.2, 4.3, 4.5, 6, 7.1 |
| C | Redirect sign-in plans omitted the backend calls | consistency | Applied: begin calls `/internal/site-sign-in/begin` for the sealed attempt, redeem calls `/redeem`, bodyless 303s, protocol owned by `tenant-code.md` 4.2 | 5 |
| C | Section 11 `tenant-code.md` items | consistency | Applied in `tenant-code.md` this round; list replaced by "nothing owed"; `isolation-aws.md` item 1 quotes its current wording; 4.5 rule 2 cites `tenant-code.md` 4.1 by topic | 4.5, 11 |
| C2 | Owner decision 11: the gateway-kernel split is decided | consistency | Applied: summary and 3.6 say "decided, owner decision 11, 2026-11-28"; `substrate::gateway` fallback not taken; open question 1 closed | 0, 3.6, 10 |
| C2 | Section 11 items still listed as owed | consistency | Marked done: `guarantees.md` and `site-as-data.md` (round C), `isolation-aws.md` (4.5, 4.9 in round C2) | 11 |
| 3 | F1 T2's unforgeability axiom cannot be written (`correspondence.rs:278-309` forbids `axiom `) | major | Accepted, verified. Symbolic MAC as a model parameter; attacker knowledge excludes the key; unforgeability a hypothesis of T2; `guarantees.md` item owed | 7.1, 11 |
| 3 | F2 `Fetch(Need)` is a backend call outside T1, rule 5 and the scan | major | Accepted, verified (`routes.rs:298-315`, `/internal/session` at 363, 524, 574, 2387). `Fetch { need, call }` with a Need-to-request table; visitor and hostless header sets; T1, rule 5 and the driver scan cover `Call`, `Fetch`, `HostAction::Fetch`, the upgrade | 3.2, 3.4, 7.1 |
| 3 | F3 host miss has no event | major | Accepted, verified (`routes.rs:2571-2573`, `hosts.rs:178-192`). `RefreshHosts { miss, wait }` and `Event::HostsRefreshed`; one re-run of the head phase; today's behaviour, so not on the allow-list; T6, T8 bounded | 3.2.1, 3.4, 7.1 |
| 3 | F4 client address contradicts `isolation-aws.md` 4.3 | major | Accepted, verified (`main.rs:42-50` addresses only). Adopted: `trusted: Vec<Prefix>` (CIDR), `viewer_header`, viewer header wins from trusted peers, both stripped otherwise, E2 over both; step 4; generator cases | 3.2, 3.4, 3.8, 8, 7.2 |
| 3 | F5 A5 overclaims: site plane carries manage contracts on multiplexed rows | major | Accepted, verified (`tenant-code.md` 2 row on `save-site-settings`). Rows split per plane, each listing its plane's contracts; stated that the site row forwards any intent body and the backend is the sole control (operation gate, object surface, `site-commit` row policy of `isolation-aws.md` 4.5, which is structural); multiplexed rows listed; per-row refusal test in step 9 | 4.3, 6, 8 |
| 3 | F6 `/_t/*`, `/_strata/*` rows and header profiles missing | major | Accepted. `headers` column with seven profiles; `release-asset` is `tenant-code.md` 4.13 verbatim with a byte-for-byte test; `/_t/r/*`, `/_strata/sdk`, sign-in, session, release, preview, sign-in-failed rows and their plans | 3.3, 4.3, 8 |
| 3 | F7 rate table eviction misdescribed | minor | Accepted, verified (`runtime/limits.rs:52, 97-121`): caps refuse, rates evict; conclusion unchanged | 3.5 |
| 3 | F8 kernel types fail purity or the allowance | minor | Accepted, verified (`purity.rs:12`, D22 at `decisions.md:121`). `core::net::IpAddr`, own `Method`, `Vec<u8>`, hand-rolled `Prefix`; exact allowance in D23 | 3.2, 3.6, 8 |
| 3 | F9 rebinding window understated; no refresh on refusal | minor | Accepted, verified (`hosts.rs:106-110, 156-167`). Refusal emits a background refresh; bound `max_age + miss_interval`, `max_stale` when listing fails | 4.5, 3.3.1 |
| 3 | F10 hostless calls and the listing per plane unspecified | minor | Accepted, verified (`auth.rs:131-135`, `hosts.rs:199-213`, `http.rs:1184, 1211-1212`). Hostless routes named; listing holds both kinds on every plane; step 7 | 3.2.1, 4.2, 8 |
| 3 | F11 request-target and header bytes undefined | minor | Accepted. Origin-form only, header values as bytes, read headers must be visible ASCII; hyper's acceptance of absolute-form left as suspected | 3.2, 3.4, 3.8, 7.2 |
| 3 | F12 `site-as-data.md` 5.2 omits `account` | minor | Accepted, verified (`site-as-data.md:497`). Reopened as owed with the casing and per-plane rows | 11 |
| 3 | F13 citation drift | minor | Accepted: `Admission` 547-552 (`admit` 554-570), fallback 3497 | 1, 2.3, 2.4, 3.8 |
| 3 | Readiness 1-7 | readiness | Applied: state sets for every plan (3.3); Need mapping and host round trip (3.2, 3.2.1); answer mapping (3.3.1); listing schema and the step that changes it (3.2.1, step 7); `snake_case` keys (4.3); `HostKind::Legacy` until step 7 (step 4); client address and header profiles in step 4 (+0.2-0.3 weeks) | 3, 4.3, 8 |
| C3 | 4.3 said "`publication` is fixed to `manage`" (owed per `site-as-data.md`) | consistency | Applied: `{read: [site, manage], write: [manage]}` per `tenant-code.md` 4.2 "Public reads"; the site-commit row policy still keeps writes off | 4.3 |
| C3 | `tenant-code.md` 9 item 4: step 7 ordering and shell behaviour | consistency | Applied: step 7 names `tenant-code.md` step 1b as its backend half (its steps 2 and 4 wait on it); the BFF report and the 600 s `max_stale` refusal are gateway-shell work in step 7 | 8 |
| C3 | Section 11 round 3 items | consistency | `site-as-data.md` 5-6 and `guarantees.md` 6 verified applied and marked done; header line updated | 11, header |
