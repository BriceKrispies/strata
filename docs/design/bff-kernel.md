# A kernel for the gateway (the BFF)

Workgraph ST-31. Status: design, revised after adversarial review round 1 (log at the end). Nothing
here is built unless it carries a citation.

"Gateway" and "BFF" name the same process: the specification calls `crates/bff` the gateway
(`specifications/boundary.jsonc:18`, implementation notes `crates/bff`; D-27 in
`specifications/intent.jsonc:1456`). "Backend kernel" is `crates/kernel`, "frontend kernel" is
`web/src/kernel`. Where this doc needs something another design owns, it names the doc:
`site-as-data.md` (the site definition and its bootstrap), `tenant-code.md` (origins, surfaces,
releases), `isolation-aws.md` (planes, CloudFront, accounts), `seeding.md`, `guarantees.md` (proof
levels L0/L1/L2 and what is proved today).

## 0. Summary

- No decision record, doc, spec entry or commit says the BFF should stay without a kernel (section 1).
- Almost every BFF decision is a pure function of the request head, configuration, the learned host
  list, the clock, random bytes and a few backend answers. Today those decisions are spread through
  about 100 async handlers that interleave them with I/O (section 2). Two present-day defects come out
  of the inventory: request bodies of up to 8 MiB are buffered before the origin and token checks, and
  the BFF's tenant can disagree with the backend's (section 2.9).
- Proposal: a pure crate `crates/gateway-kernel` (separate from substrate, which keeps page content;
  recommended, owner to confirm). Each request is a small **state machine** `edge_step(Req, Event) ->
  (Req, Vec<Action>)`, like the WebSocket one: the kernel decides every backend call, its order, and
  what each failure leads to; a generic shell driver performs the actions (section 3).
- **Authority stays in the backend.** The gateway enforces only browser-facing checks (host, plane,
  origin, request token, cookies, body limits, rates, headers). Capability, role, step-up, surface and
  the final tenant binding are decided by the backend on the operation call itself, from a table
  generated from the same contracts. `/internal/admit` and the BFF's hand-copied `Admission` literals
  go away (section 4.2).
- The generated edge table is keyed by **backend operation** `(plane, method, path pattern)`, not by
  contract: `GET /api/view` carries 19 contracts and `POST /api/records` two, and only the backend can
  tell them apart. "404 by construction" holds for the table's key space; for page paths the backend's
  route match decides (section 4).
- The site plane is **built without manage rows** (a cargo feature) per `isolation-aws.md` 4.5, and any
  host whose binding kind is not the plane's is refused (section 4.5).
- Lean: tenant headers from host only, origin and token before any body byte, routing matches the
  table, plane refusal, socket bounds, host list freshness, and every request run ends in one reply
  within a fixed number of steps. Gateway theorems are defence in depth; the authorization and surface
  theorems belong to the backend's generated access table (section 7).
- About 18-26 weeks of focused work in twelve steps; the first six (about 7-8 weeks) pay off without the
  rest (section 8).

## 1. Was the BFF kept kernel-free on purpose?

Searched: `docs/decisions.md` (D1-D22), `docs/architecture.md`, `docs/formal-verification.md`, the
specification files, `git log` of `crates/bff` (156 commits) and `docs/decisions.md`, and the
workgraph export `docs/workgraph/tasks.json`. **Nothing rules it out.**

| Source | What it says | Reads as |
|---|---|---|
| `docs/decisions.md` D10, D15, D16, D17 | A shared `protocol` crate; tenant from the host in the BFF's own configuration; CSRF by origin plus request token; first page bootstrapped, not server-rendered | Constraints on behaviour, not on structure |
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
(`routes.rs:554-570` and uses in `routes.rs`, `files.rs`) plus the path table `desk_capability`
(`routes.rs:1468-1479`). The drift mechanism remains.

## 2. Inventory of the decisions the BFF makes

"Pure" means a function of values the shell can hand over. Line numbers are `crates/bff/src/routes.rs`
unless another file is named.

### 2.1 Edge and envelope (every request)

| # | Decision | Where | Kind |
|---|---|---|---|
| E1 | Source address: TCP peer, or rightmost `X-Forwarded-For` hop that is not a trusted proxy, over **every** XFF line joined; browser `x-strata-source` dropped | `limits.rs:101-125`; `source_of` 2485-2502; 2556-2561 | Pure; peer is input |
| E2 | `X-Forwarded-For` with no trusted proxy: 400 outside development, warn once in development | 2564-2569, 2524-2552 | Pure decision; once-only flag is a log effect |
| E3 | Host list: believe a learned list only while younger than 10 x max age; fetch when aged or on a miss, one fetch at a time (tokio mutex plus re-check of `due`); drop malformed hosts; duplicate hosts last-wins | `hosts.rs:106-110, 126-152, 156-167, 181-192` | Policy pure; fetch is I/O; one-at-a-time depends on the lock |
| E4 | Per-source rate for pages, `/api/view`, `/api/search`: 600/min, 429; **no other `/api/*` route is rate limited per source** | `is_page_or_view` 2504-2522; 2574-2591 | Pure arithmetic over shell counters |
| E5 | `/assets/*.map` 404 | 2598 | Pure |
| E6 | Security headers: fixed CSP with Trusted Types, HSTS `includeSubDomains` when any origin is https, none of CSP on `/files/*`, Permissions-Policy, nosniff, Referrer-Policy, X-Frame-Options | 2608-2633 | Pure of (config, path) |
| E7 | Cache-Control by path and status | 2634-2648 | Pure |
| E8 | One log line per API or non-GET request | 2649-2656 | Effect |

### 2.2 The visit

| # | Decision | Where | Kind |
|---|---|---|---|
| V1 | Correlation id: browser's if well formed, else `f-<random>` | 189-192, 168-176 | Pure given entropy |
| V2 | Tenant from static `STRATA_SITES` first, then the learned list; unknown host 404 | `visit` 193-199; `lib.rs:109-116` | Pure. The backend takes the tenant from the `x-strata-site` header (`backend/src/auth.rs:131-135`) **and** turns any session whose tenant differs into an anonymous caller with an audit entry (`auth.rs:258-270`). The header alone is decisive only for calls without a session |
| V3 | Origin accepted only if listed (configured or learned) and its host resolves to the same tenant | 235-255; learned list discards provenance (`hosts.rs:140-145`) | Pure |
| V4 | Idempotency key format refused, not dropped | 203-218 | Pure |
| V5 | Session cookie `__Host-strata_sid`, 64 hex, else absent | 159-166 | Pure |

### 2.3 Guards and admission

| # | Decision | Where | Kind |
|---|---|---|---|
| G1 | `guard_request`: origin, then the session's token if a session is live, else a visitor token (HMAC of site and expiry, 12 h) | 362-396; `token.rs:69-90` | Pure given the session answer; one `/internal/session` call |
| G2 | `guard_write`: origin, then a live session's token; no session is `unauthenticated` | 510-538 | Pure given the session answer |
| G3 | A `tenant` input naming another tenant is refused | `json_after_guards` 455-507; 435-440 | Pure |
| G4 | JSON bodies capped at 2 MiB; a non-JSON body refused only after the guards. **The JSON body is read before the guards run** (455-482), and upload bodies are read by the `Bytes` extractor before `guard_write` (`files.rs:129-136`; limits `routes.rs:3462, 3467`) | Pure decision; reading order is the defect of 2.9 |
| G5 | Capabilities, roles, step-up hand-copied from contracts and asked of `/internal/admit` | `Admission` 554-570; `view` 1650-1661 via `desk_capability`; `files.rs:137-145` and others | Data hand-written; a second copy of part of it is `backend/src/precheck.rs:42-87` (`RULES`), applied by the backend's `gate` (`http.rs:1184-1197`) |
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
W2 relay (`relay.rs:25, 64-158`); F1 upload limits (`files.rs:29-32`), F2 delivery header allow-list
with `Range`, 206/416 (`files.rs:35-47, 248-306`), F3 inbound webhook (`webhooks.rs:174-220`), F4
`/token`, `/introspect`, `/keys`, `/scim/v2/*rest` with `any` method (2677-2800, 3490).

Two details matter below. `page` makes its session call and treats a failure as presentation only:
site name "Strata", no preset (2389-2393, 2421-2427). And it maps a view error other than not-found and
unavailable to status 200 with no view (2388-2394).

### 2.8 Hand-copied tables (the full drift surface)

| Table | Copied from |
|---|---|
| ten `Admission` literals, `desk_capability` | contract `auth` |
| `precheck::RULES` (25 operations) | contract `auth.requires` |
| `LEDGER_OPERATIONS` (2009, 11 entries), `SUBJECT_RIGHTS_OPERATIONS` (1285, 8) | `backend::ledger::OPERATIONS` and the subject-rights contracts |
| `quota.rs:83-109` `ROUTES` | internal path to contract id |
| G7's seven path tables, `upload_query`, per-route body picks | contract `inputs` |
| `ECHOED_PARAMETERS` | read-search-page outputs |
| `is_page_or_view` prefixes | the router |

### 2.9 Present-day defects (independent of this design)

1. **Bodies before guards.** An unauthenticated client makes the BFF buffer up to 8 MiB per chunk
   request (`files.rs:129-136`, `CHUNK_LIMIT` `files.rs:32`) or 2 MiB per JSON request
   (`routes.rs:474-482`) before origin or token are looked at, and `/api/*` outside view and search
   has no per-source rate (E4). Fix now, before any kernel: take `Request` instead of `Bytes`, run the
   guards on the head, then read the body; add a per-source concurrency cap on body-carrying routes.
2. **Split tenant authority.** `STRATA_SITES` wins over the learned list (`lib.rs:109-116`), so a
   static entry can send `x-strata-site: A` for a host the backend has bound to B. Fix: static entries
   only in development (section 4.2).
3. **Duplicate hosts in a listing** resolve last-wins (`hosts.rs:126-152`). Fix: refuse the listing,
   keep the previous one.
4. **The view-level capability check exists on one of two routes.** `/api/view` refuses a desk view
   without `content-draft-read` (1650-1661); the page fallback reads the same view with no such check
   (2387-2388). Data is still filtered by the kernel's read policy (`ops::view`, `ops.rs:874-950`, has no
   view-level capability); whether every desk section is read-policy-protected was not verified.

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
pub struct Head {
    method: Method, target: String, peer: IpAddr,
    authority: Option<String>,                  // HTTP/2 :authority, when present
    headers: BTreeMap<String, Vec<String>>,     // every header, lower-cased, every line kept
}
pub struct Moment { now_ms: i64, entropy: [u8; 32] }
pub struct Config {
    plane: Plane,                               // Site | Manage | Dev (both); section 4.5
    sites: BTreeMap<Host, Tenant>,              // honoured only when plane = Dev
    origins: Vec<String>, trusted_proxies: Vec<IpAddr>, limits: Limits,
    token_key: [u8; 32], refresh: Refresh, spec_hash: &'static str,
}
pub struct Binding { tenant: Tenant, kind: HostKind, origins: Vec<String>, code: CodeMode, epoch: u64 }

pub enum Event {
    Charged(bool),                              // answer to Action::Charge
    Fetched(Need, Result<Answer, Fault>),       // answer to Action::Fetch
    Body(Result<Bytes, BodyFault>),             // answer to Action::ReadBody
    Called(CallId, Result<BackendReply, Fault>),// answer to Action::Call
}
pub enum Action {
    Charge(RateKey),                            // shell runs window_step under its lock
    Fetch(Need),                                // a read: session, release manifest, tenant title
    ReadBody { kind: BodyKind, limit: usize },  // only reachable after the guard phase (3.4)
    Call(Call),                                 // the operation; never retried by the shell
    Reply(Reply),                               // the last action of every run
    Upgrade(UpgradeGrant), Log(LogLine), RefreshHosts { miss: bool }, Hold(CapKey),
}
pub enum Need { Session, SessionAnonymous, Release, TenantTitle(ViewId) }
pub struct Call {
    method: Method, backend: &'static str,
    headers: Vec<(Header, String)>,             // x-strata-site, x-strata-host, x-strata-source,
                                                // x-strata-spec, correlation, idempotency, token
    body: Body,
}
pub enum Body { Empty, Json(Value), Bytes(Vec<u8>), Stream { limit: usize } }
pub struct Reply { status: u16, headers: Vec<(String, String)>, body: ReplyBody }
pub enum ReplyBody { Empty, Json(Value), Html(String), Relay { allow: &'static [&'static str] } }
```

`Body::Stream` and `ReplyBody::Relay` are handles: the shell pipes bytes between the browser and the
backend (uploads, chunk puts, file delivery with `Range`, 206/416) and never inspects them; the kernel
chose the limit and the header allow-list. SCIM rows state their method set explicitly.

The **shell driver** is one loop: perform the actions in order (a `Fetch` list may run concurrently),
feed each answer back as an event, stop at `Reply`, apply `seal` (part of the kernel; it is the last
transition of every run). A shell scan test (3.6) fails if the driver branches on anything but the
`Action` variant.

### 3.3 Plans

`Req` is `{ head facts, plan: Plan, state }`. `Plan` is a closed enum, one variant per request shape
that exists today; each has its own small state set. Four of them in full:

**Guarded write** (`POST /api/records`, members, settings, ... ; `guard_write` today):

| State | Event | Next actions |
|---|---|---|
| Start | (head phase passed) | `Fetch(Session)` |
| AwaitSession | `Fetched(Session, Ok(s))`, `s` live, token header equals `s.csrf_token` | `ReadBody(Json, 2 MiB)` |
| AwaitSession | live, token wrong | `Reply(403)` |
| AwaitSession | not live | `Reply(401 unauthenticated)` |
| AwaitSession | `Fault` | `Reply(503)` (fail closed) |
| AwaitBody | `Body(Ok)`, valid JSON, no foreign `tenant` | `Call(op, Json(picked fields))` |
| AwaitBody | not JSON / foreign tenant / too large | `Reply(400 / 403 / 413)` |
| AwaitCall | `Called(Ok or Err)` | `Reply(shaped)` |

**Sign-out** (S4, today's three calls):

| State | Event | Next actions |
|---|---|---|
| Start | | `Fetch(Session)` |
| AwaitSession | token wrong (session or visitor) | `Reply(403)` |
| AwaitSession | not live | `Reply(401, clear cookie)` |
| AwaitSession | live | `Call(/internal/session/logout)` |
| AwaitLogout | `Called(Err)` | `Reply(err, clear cookie)` |
| AwaitLogout | `Called(Ok)` | `Fetch(SessionAnonymous)` |
| AwaitAnon | `Fault` | `Reply(err, clear cookie)` |
| AwaitAnon | `Ok(s)` | `Reply(200 session view + visitor token, clear cookie)` |

**Page** (P3, the fallback route):

| State | Event | Next actions |
|---|---|---|
| Start | | `Charge(source)`; on true: `Fetch(Session)`, `Call(/internal/view)` together |
| AwaitBoth | session `Fault` | record "presentation fallback" (site name "Strata", no preset); keep waiting |
| AwaitBoth | view `NotFound` / `Unavailable` / other `Err` | status 404 / 503 / 200 with no view (today's rule; open question 9) |
| AwaitBoth | view `Ok`, no generated screen | `Fetch(TenantTitle)` (removed once the view reply carries its stated title from the same snapshot, `guarantees.md` 3.2) |
| AwaitTitle | any | `Reply(shape_page(...))` |
| AwaitBoth | both answered, screen known | `Reply(shape_page(...))` |

The page's session read is presentation only. Authority over the view is the backend's on the view
call, which carries the cookie's token; so a failed session read can degrade the page but cannot widen
what the view returns.

**Upload** (CT-203, chunk put): Start, `Fetch(Session)`, token check as in the guarded write, then
`Call(op, Stream { limit })`. The backend's `gate` runs its access check on the headers before reading
the body (`http.rs:1184-1197`; `precheck.rs:1-13` "decided before the request's body is read"), so a
refused upload costs neither process the body, and no gateway-side admission call is needed.

Other plans: guarded request (sign-in, invite accept, recovery, provider start: token may be the
visitor's), view (G8 limits, then `Call(/internal/view)`, then possibly `TenantTitle`), session read,
provider start and callbacks (S5-S6, no backend call for callbacks), UI part, static, preview,
delivery, webhook inbound, service relays (token, introspect, keys, SCIM), development, upgrade (hands
over to `ws_step`), and in step 12 the `tenant-code.md` redirect sign-in (begin, redeem).

### 3.4 Rules every plan obeys

1. **Head phase first, in this order, with no backend call:** host and authority agree (duplicate
   `Host` or `Origin`, or `Host` differing from `:authority`, is 400); binding exists; binding kind is
   this plane's (4.5); E2; E5; Fetch Metadata filter on site hosts (`tenant-code.md` 4.3); origin check
   for rows that need it; rate `Charge`. Origin-first is kept from today, so cross-site requests never
   cost a session lookup (the generated authorizer checks session first, `model/routes/src/routes.rs:189-275`;
   the gateway's staged order differs on purpose).
2. **No body byte before the guards.** On a row whose guard needs origin or a token, `ReadBody` and
   `Call` with a body are reachable only from a state in which origin and token have passed. This is a
   T2 corollary (section 7) and fixes 2.9 item 1 structurally.
3. **Gating answers fail closed; content answers may fall back.** Each `Need` in each plan is marked
   gating or content. A `Fault` on a gating need leads to a refusal; only content needs (page session,
   tenant title, release manifest for a code-free fallback) have declared fallbacks.
4. **Bounded runs.** Every plan reaches exactly one `Reply` within a fixed number of events (at most
   three backend calls today), and no action follows `Reply`.
5. **Headers to the backend are the kernel's only.** `Call.headers` is built from scratch; nothing the
   browser sent in the `x-strata-*` namespace is copied.

### 3.5 Other state, and what the shell must guarantee

| State | Step | Replaces | Shell assumption (stated in the theorem) |
|---|---|---|---|
| `HostsMeta` | `hosts_step` | `hosts.rs:86-192` | The shell runs it read-modify-write under **one** lock; today's "one fetch at a time" depends on the mutex plus re-check (`hosts.rs:181-192`) |
| `Window`, `Caps` | `window_step`, `cap_step` | `runtime/limits.rs:37-121` arithmetic | Same lock discipline. Keys: verified session id (from the session answer), visitor-token nonce (verified by MAC), source address with IPv6 aggregated to /64; not the raw cookie string (`limits.rs:61-88` keys on it today) |
| `Conn` | `ws_step` | `relay.rs:123-154` | The shell reports `WriterDrained` and holds the channel capacity equal to the model's 128; `ws_step` re-checks every frame length itself rather than relying on `max_message_size` (2318) |
| `SessionCopy` (later) | hand-written step following `gateway-session-flow-impl` | none: every guarded request asks the backend (362-373) | Bounded by `m-revocation-bounded` (`behaviour.jsonc:14`) |

`Conn`: states `Open { queued, upstream }`, `Closing(code, reason)`, `Closed`; events browser text,
binary, ping, close, upstream text, upstream closed, writer drained, stop; actions forward up, send
down, close. Rules are W2's.

### 3.6 Crate, ownership, purity, and why the machines are hand-written

**Ownership (recommended, owner to confirm; `guarantees.md` 3.2 agrees):** `crates/gateway-kernel`
owns edge security decisions; substrate keeps every page-content decision (`derive_outputs`,
`echo_request`, the screen title and theme precedence move there). Reasons: substrate is linked by the
backend and five other crates and interprets kernel data; none of the edge decisions does; a separate
crate lets a test forbid `backend` from depending on browser policy. `substrate::gateway` with the same
tests is the fallback.

Dependencies: `strata-kernel` (identifiers), `strata-substrate`, `strata-model-core` (the generated edge
table and screens module), `strata-protocol` once pure (its `log.rs` and `tenants.rs` move out first;
`protocol/src/log.rs:10-13, 40-44`, `tenants.rs:1-17`), `serde`, `serde_json`, `sha2`.

Purity: add `gateway-kernel` and `protocol` to `crates/verification/tests/purity.rs` (same `FORBIDDEN`
list, `purity.rs:10-54`, and an allowance test). Shell scans in `crates/bff/tests`: no `/internal/`
string literal, no security or cache header literal, no `Admission`, and the driver matches only on
`Action`.

**The state machines are hand-written pure functions.** Generated machines live in
`strata-model-machines`, which depends on `strata-runtime` (`crates/model/machines/Cargo.toml`), which
uses `tokio`, `axum` and `reqwest`, all forbidden by `purity.rs:10-54`. Generating them would need specc
to emit a pure `step` per machine with the runtime host as a wrapper, a generator change for every
machine; worth doing for the system, not gateway-first. So `ws_step`, `hosts_step` and the session copy
are written by hand and tied to Lean by the kernel's correspondence method (7.2), not to Exegra. The
specification's `gateway-*-flow-impl` machines stay as specifications; whether their Exegra traces can
be replayed against the hand-written steps is open question 6. This replaces round 1's "generated, L2"
claim, which `guarantees.md` 3.2 repeats and should drop.

The screens table enters the BFF today by `include!` (`routes.rs:38-40`), which `purity.rs:46` forbids.
specc emits it as a module of `model-core` instead. The moved `title_text` is renamed `screen_title`;
substrate already has a different `title_text` (`substrate/src/ui.rs:386`).

### 3.7 What moves

| From | What | To |
|---|---|---|
| `bff/routes.rs` | `visit`, origin, host name, cookies, `safe_path`, percent coding, `escape_html`, guards, `json_after_guards`'s decisions, sign-in and logout decisions, provider start, callbacks, `primary_origin`, the page template, `envelope`'s rules, `is_page_or_view` | `gateway-kernel` plans and head phase |
| `bff/routes.rs` | `desk_capability`, `Admission` literals, `LEDGER_OPERATIONS`, `SUBJECT_RIGHTS_OPERATIONS` | deleted; the backend's generated access table (4.2) |
| `bff/routes.rs` | `derive_outputs`, `echo_request`, `title_text`, theme precedence | `substrate` |
| `bff/hosts.rs`, `limits.rs`, `token.rs`, `signin.rs`, `relay.rs` | policy, `client_address`, token issue/check with nonce input, `credentials`, the select-loop decisions | `gateway-kernel` |
| `backend/precheck.rs` | `RULES`, `/internal/admit` | generated access table in the backend gate; `/internal/admit` removed |

The shell keeps: one catch-all route plus static services, the driver, body piping, the backend client,
the host fetch, relay tasks, drain, locks, `index.html`, logging, configuration from the environment.
Target about 1,500-2,000 lines.

## 4. The generated layer and who decides what

### 4.1 Today

`crates/model` is 91,269 generated lines. No code outside `crates/model` uses `SpecAuthorizer`,
`OPERATIONS` or `GATEWAY_ROUTES`; the BFF does not depend on `strata-model` (`crates/bff/Cargo.toml:11-25`).
`bffRoute` is free text, `"<METHOD> <path> [comment]"`, in 165 contracts, checked against a router parsed
out of Rust source (`scripts/gate-bff-routes.mjs:1-6`). The generated conformance suite drives every
contract with a `bffRoute` through the real BFF and backend (`crates/bff/tests/contract_conformance.rs`,
137 tests per WG-5630): drift is detected after the fact.

Counting `bffRoute` keys by method and path: `GET /api/view` 19 contracts (11 `anonymous`, e.g.
`read-front-page`, `read-article-page`, `read-sign-in-view`; 8 `session`, e.g. `read-desk-view`,
`read-settings-view`, `read-lab-view`); `POST /api/records` 2 contracts (`mutate-record`,
`delete-article`) plus three other mentions; `POST /api/invite/accept` 2 (`accept-site-invitation`,
`accept-owner-invitation`). The BFF cannot tell these apart and does not try: `records` forwards to
`/internal/mutate` (1819-1831), `invite_accept` to one `/internal/sign-in/invite/accept`
(788-806), and which contract applies is decided by the backend from the intent and from stored data
(the invitation; for tenant views, `match_route` over the tenant schema, `ops.rs:877`).

### 4.2 Who decides what

| Decision | Authority | Gateway's part | Why |
|---|---|---|---|
| Which tenant | **Backend**, from `x-strata-host` against its own bindings; `x-strata-site` becomes a cross-check (mismatch refused, audited); session tenant must equal it (`auth.rs:258-270`, kept) | Resolves the host for routing, static files, CSP, rate keys; 404 for unknown hosts | One resolver of record. Removes 2.9 item 2. Mirrors `tenant-code.md` 4.1, where the backend resolves kind from `x-strata-host` and does not trust the BFF's cached directory |
| Which surface (site/manage) | **Backend** surface gate over operation, object type and view (`tenant-code.md` 4.2), with `STRATA_SURFACE` fixed per plane (`isolation-aws.md` 4.5); physical plane split (G6 there) | Plane refusal (4.5), defence in depth | Rows are multiplexed (one row carries site and manage contracts); only the backend sees the object type and view |
| Capability, role, step-up | **Backend** gate, from a table generated from contract `auth` for `scheme != anonymous`, on the operation call itself; the handler and kernel checks stay final | None | Applied to the call it guards (no extra round trip, no window between an admit call and the operation call); one generated copy instead of three hand copies |
| View-level capability (today `desk_capability`) | **Backend** `ops::view`, per view, from the screen's contract (platform views, bound by `viewName` per `site-as-data.md` 5.2) and the tenant manifest (tenant views) | None | Covers `/api/view` and the page fallback alike (2.9 item 4) |
| Origin, request token, cookie attributes, body limits, rates, headers, plane | **Gateway** | All | Browser-specific; the backend never sees cookies or origins as policy (D17) |

**Anonymous contracts and `requires`.** All 11 anonymous view contracts list `content-read`, sign-in
contracts `identity-sign-in`, `subscribe-events` two capabilities. For `scheme: anonymous`, `requires`
names the read policy the kernel applies to whoever asks, not an admission: the backend's
`/internal/admit` refuses every anonymous caller (`precheck.rs:166-171`), so deriving admission from
these would refuse every public page. Proposed: the generated access table admits only
`scheme: session` contracts by `requires` (with `match: all | any`, which the format lacks today,
`runtime/routes.rs:145`); for anonymous contracts `requires` is documentation of the policy and is
checked by a generated test against the template's public grants, not at run time. The access row also
carries `tenant_policies`, `secret` and `exposure` from `strata_runtime::Access`
(`runtime/routes.rs:138-170`).

**What the gateway tells the backend.** `x-strata-host`, `x-strata-site` (cross-check), `x-strata-source`,
`x-strata-spec` (the spec semantic hash, below), correlation, idempotency key, session token. The
backend refuses a request whose `x-strata-spec` differs from its own with 503 (gateway and runtime are
one task and deploy together, `isolation-aws.md` 4.5; a mismatch is a misdeploy).

### 4.3 The edge table: one row per backend operation

specc emits into `strata-model-core` (pure, `model-core/src/lib.rs:1-4`) one row per gateway route:

```json
{ "key": { "method": "POST", "path": "/api/records" },
  "planes": ["site", "manage"],
  "plan": "guarded-write",
  "guard": { "origin": true, "token": "session", "fetchMetadata": "same-origin" },
  "backend": { "method": "POST", "path": "/internal/mutate" },
  "body": { "kind": "json", "limitBytes": 2097152, "fields": "mutation" },
  "rate": "write",
  "contracts": ["mutate-record", "delete-article"],
  "selection": "backend:intent-kind" }
```

- **Key** `(method, path pattern)` per plane, with the pattern vocabulary `:name` and a trailing
  `*rest` (`/scim/v2/*rest`, `/api/identity/*action`) and the page fallback as `GET /*page`. A
  generated check refuses two rows whose patterns overlap on the same plane (the same pattern rule
  as `site-as-data.md` 5.3).
- **Guard** is derived as the meet of the row's contracts: a non-GET row whose contracts would need
  different guards (say one `session`, one visitor-token) fails generation and must be split into two
  browser routes. Today no such row exists: `/api/records` is session-only, `/api/invite/accept`
  anonymous-only, `GET /api/view` needs no guard beyond the head phase.
- **`selection`** says who picks the contract: `fixed` (one contract), or `backend:<how>` (intent
  kind, view, stored invitation, tenant route). For `backend:*` rows the contract list exists for
  documentation, conformance tests and the surface table, never as a gateway decision.
- **`planes`** comes from the contracts' `surface` (default `manage`, `tenant-code.md` 4.2): a row
  is on `site` if any of its contracts is; the backend's surface gate then refuses the manage contracts
  that arrive on it.

### 4.4 What "404 by construction" and T3 can honestly claim

- A request whose `(method, path)` matches no row of this plane's table gets 404 with no backend call.
  That is total for non-GET requests and for every reserved prefix (`/api/**`, `/ws`, `/_strata/**`,
  `/federation/**`, ...); it is the router-completeness property, now a theorem over the table.
- `GET /*page` matches every other GET path, so for pages the 404 is the backend's: `match_route` over
  the tenant schema and the reserved-route table of `site-as-data.md` 5.2. The kernel guarantees only
  that such a request reaches the view operation and nothing else.
- T3 is "the gateway's call is the backend operation of the unique matching row, with that row's guard
  satisfied". It is not an authorization theorem. Authorization is a property of the backend's
  generated access table and the kernel (7.1, T7).

### 4.5 Planes

`Config.plane` is `Site`, `Manage` or `Dev`. specc emits the table as two modules, `edge::site` and
`edge::manage`, behind cargo features `plane-site` and `plane-manage`; the site image is built with
`plane-site` only (the `site-only` feature of `isolation-aws.md` 4.9), so manage rows, their backend
paths and their plans are absent from the binary rather than filtered at run time. `Dev` enables both.

Rules:

1. The head phase refuses any host whose binding kind is not the plane's (an ALB or DNS misroute) with
   **421 Misdirected Request**, empty body, `no-store`: neither a page nor a 404 that reveals the other
   plane's table.
2. Tests: the site build's table has zero rows whose `planes` excludes `site`; the site build does not
   compile `edge::manage` (a dependency test on the feature graph).
3. Header authority. On the manage plane, `cf-manage`'s response headers policy (`isolation-aws.md` 4.4)
   is authoritative for CSP, COOP, CORP, XFO and HSTS; `seal` emits the same values so development and
   non-CloudFront deployments are covered, and a CI check compares the two. On the site plane `seal` is
   authoritative (the per-tenant CSP is built from the release).

### 4.6 Generated-layer work

1. `bffRoute` structured: `{method, path}` with the wildcard vocabulary, comment to `description`.
2. A backend binding per row (`backendRoute`, or the generated `/<component>/<contract-id>` path);
   `quota.rs` `ROUTES` generated from it.
3. The backend access table generated from contract `auth` (`match`, `roles`, `stepUpMs`, `scheme`),
   replacing `precheck::RULES`; per-view requires for `ops::view`.
4. A pure authorizer core: `authorize_access` is async and calls deployment holes
   (`model/routes/src/routes.rs:163-416`). Split into a pure staged `decide` (head facts, then
   session facts) and the lookups. The backend uses it; the gateway does not need it.
5. `surface` on every contract (default `manage`) and on views and object types (`tenant-code.md` 4.2).
6. Per-plane emission and the overlap check (4.3, 4.5); the screens module (3.6).
7. The edge table must not depend on `strata-runtime` (`crates/model/routes/Cargo.toml` does).
8. `realisation: "generated"` on gateway contracts whose code is hand-written (`boundary.jsonc:325`)
   should read `manual` until the table is in the path.

## 5. What the kernel enables for the other designs

**Origins and surfaces (`tenant-code.md` 4.1-4.3, 5; `isolation-aws.md` 4.5).** The gateway gives
host-kind routing a pure, table-driven form: plane refusal, per-plane tables, the cookie chosen by host
kind (`__Host-strata_site` Lax on site, `__Host-strata_sid` Strict on manage, owner decision 4), the
kind-aware origin check and the `HMAC(secret, tenant | origin)` visitor token, `x-strata-host` on every
call, Fetch Metadata filtering, COOP/CORP in `seal`, the CSP by host kind with `Need::Release` for the
release-derived CSP, and the redirect sign-in as two plans (begin: verifier from `Moment.entropy`, PKCE
cookie, 303; redeem: call, site cookie, clear PKCE). These are **defence in depth**: the surface control
is the backend gate and the plane, as `tenant-code.md` 4.2 and `isolation-aws.md` 4.5 say. Per-tenant
caps (`tenant-code.md` 4.8) are keys in `window_step` and `cap_step`.

**Bootstrap (`site-as-data.md` 8.1).** `shape_page` is a pure function of (index, session answer, view
answer, manifest head, parts): "no `<` in the bootstrap, no inline script, same bytes for same inputs"
become unit and property tests. Order: step 5 (section 8) captures golden bootstraps of today's page and
ports it unchanged; `site-as-data.md`'s inlining then lands as a change to `shape_page` with new goldens,
so no golden file is rebaselined mid-port.

**Seeding (`seeding.md`).** A generated seed with many sites can check offline, with `start` over a
synthetic `Hosts`, that every host resolves to one tenant and plane and every origin to its own site.

**Live updates.** Unchanged; `ws_step` makes "nothing is forwarded before the upgrade's checks passed"
structural.

## 6. Threat model

| # | Attacker | Capability | Control | Evidence today | Work |
|---|---|---|---|---|---|
| A1 | Any client | Arbitrary `Host`, `:authority`, `Origin`, XFF, `x-strata-*`, `tenant` inputs, cookies, duplicate headers | Head phase: duplicates refused, `x-strata-*` never copied; tenant from host; backend re-resolves from `x-strata-host` and checks session tenant | `edge.rs` `the_site_comes_from_the_host_and_nothing_the_client_says` (`gwy-001`); `auth.rs:258-270` | T1; backend host resolution |
| A2 | Another site in the victim's browser | Cross-site requests with cookies | Origin bound to tenant and kind, token, SameSite | `gwy-002`, `gwy-004`, `gwy-256`, `gwy-257` | T2 |
| A3 | Tenant A's owner | Points a host or origin at B; mints visitor tokens on A | Host unique per tenant (D-6680); origin's binding same tenant and kind; MAC over tenant and origin | Code; no cross-tenant origin test found (not verified) | T1, T2 |
| A4 | Signed-in person lacking a capability | Calls a contract they may not | Backend gate from the generated access table, then handler and kernel | `precheck.rs` for 25 operations; handler checks; conformance suite | T7 (backend) |
| A5 | Tenant code on `S_t` | Script calls `/api`, `/ws` on the site and on `M_t` | Site plane has no manage rows; backend surface gate; kind-aware origin | Not built | T4 (defence in depth); `tenant-code.md` 5 |
| A6 | Socket flooder | Many sockets, rotating cookies, huge frames, slow reads | Caps keyed on verified ids and /64; frame re-check; bounded queue | `limits.rs:185`; `ws-bench` | T5 |
| A7 | Host scanner | Made-up host names | One fetch per miss interval under one lock | `hosts.rs:232-270`; `gwy-3065`, `gwy-3067` | T6 |
| A8 | Reflected value | Text into title, header, redirect | `escape_html`, `<` escaped, `safe_path`, config-only absolute addresses | Code (P3, S5-S6) | Property tests on `shape_page` and redirects |
| A9 | Unauthenticated body flooder | Large bodies to `/api/*` without origin or token | No body before guards (3.4 rule 2); per-source concurrency cap on body rows | **Not held today** (2.9 item 1) | Fix now (step 1); T2 corollary |
| A10 | Owner of the site gateway process | Sends any request to its backend | Not the gateway's: `STRATA_SURFACE=site`, database roles, KMS policy (`isolation-aws.md` 4.5, G6) | Not built | None here |

Not covered: HTTP framing and smuggling (`gwy-261`), axum and hyper parsing (how `:authority` is exposed
was not verified), TLS, DNS, browsers honouring headers.

## 7. Proofs and tests

### 7.1 What Lean could state

`lean/Strata/Gateway/Edge.lean` models `start`, `edge_step` and `seal` over abstract heads (header
multimaps), quantified over every edge table and host list, so the theorems hold for whatever specc
generates. All gateway theorems are defence in depth relative to the backend's checks.

| Id | Statement | Notes |
|---|---|---|
| T1 | **Tenant headers from host only.** For every head `h` (arbitrary header multimap, including browser `x-strata-*`, query and body `tenant`), every `Call` in every run carries `x-strata-site = resolve(cfg, hosts, hostName h)` and `x-strata-host = hostName h`, and no header value taken from `h` in the `x-strata-*` namespace | Says something because the head carries every attacker input and the claim is about emitted headers |
| T2 | **Origin and token before effect.** On a row whose guard needs origin, every `Call` and every `ReadBody` is preceded in the run by an `Origin` whose binding has the host's tenant and kind; with a token guard, by the session's token or a visitor token whose MAC is over `(tenant, origin)` and unexpired; a `Fault` on a gating need yields a refusal | HMAC uninterpreted with one unforgeability axiom; rule 2 and 3 of 3.4 |
| T3 | **Routing matches the table.** Every `Call` is the backend operation of the unique row matching `(plane, method, path)`; a request matching no row yields 404 and no `Call` | Not authorization (4.4) |
| T4 | **Plane.** A host whose binding kind is not the plane's yields 421 and no `Call`. The site build containing no manage row is a build test, not a theorem | Conditioned on a fresh directory |
| T5 | **Socket.** In every reachable `Conn`: no forward before open or after closing; every forwarded frame parses and is at most 16 KiB; `queued <= 128`, the exceeding event closes. With `cap_step`: open sockets per verified session id at most 8 | Assumes the shell reports drains and holds capacity 128 |
| T6 | **Host list.** A list older than `max_stale` is never used; between two fetches at least `miss_interval` passes; a listing with duplicate hosts is refused | Assumes one-lock read-modify-write |
| T8 | **Bounded runs.** Every run reaches exactly one `Reply` within `k` events, with at most `n_plan` calls; no action after `Reply` | Per plan |
| T7 | **Backend authorization** (owned with the backend, listed for completeness): an operation call is executed only if the generated `decide` over its access row and resolved facts admits it, and the surface gate admits its operation, object type and view | The pure core of 4.6 item 4; L1-style differential as for the kernel |

**System refinement.** In `lean/Strata/System/Protocol.lean` the BFF forwards a request with its
token and has no host (`:128-131`); the commit's tenant comes from the session (`begin`, `:137-141`,
`C.sessions tok = some (t, p)`). Add the host to `req`; make `bffForward` allowed only when the gateway
relation admits it, carrying the host into `fwd`; make `begin` resolve the tenant from the host with the
backend's own bindings and require `t` (the session's tenant) to equal it, as `auth.rs:258-270` does.
Then `protocol_refines` also says "every commit is for the tenant of the request's host". Without the
equality step it does not follow. `bffForward` appears in proof cases at `:1056, 1400, 1668` of a
1,678-line file, so this is a real proof change (8).

### 7.2 Tying Lean to Rust

The kernel's method (`crates/verification/tests/correspondence.rs:1-6`, D20): generated scenarios, the
Lean executable and `gateway-kernel` emit JSON decisions, compared line by line; evidence, not proof.
The generator draws heads from the edge table and a synthetic host list (known, unknown, ported,
upper-case, other-plane hosts; own, foreign-tenant, other-kind, unlisted origins; duplicate `Host` and
`Origin`; multi-line XFF; well formed, short, foreign cookies; session, visitor-own, visitor-other,
expired tokens; off-table paths), and answer sequences including faults at each `Need`. The same
method covers `ws_step`, `hosts_step` and the session copy (3.6). Golden tests for `shape_page` as in
section 5.

**Shadow mode** (step 9) compares decisions only: for each request in CI the old handler runs against a
recording mock backend, and the kernel's action sequence is compared with the recorded call sequence.
Effectful calls are never made twice against a real backend.

### 7.3 Stays test-only

CSP effect in browsers, cookie handling, framing, relay timing under backpressure, disclosure end to
end, the conformance suite, the `tenant-isolation` project of `tenant-code.md` 5.

## 8. Migration and cost

Each step ships alone and keeps every test green.

| Step | Change | Guarded by | Size |
|---|---|---|---|
| 0 | D23 ("the gateway decides in a pure kernel; the shell performs I/O"); empty crate in the purity scan; `backend` must not depend on it | `purity.rs` | 1 day |
| 1 | **Present-day fixes** (2.9): bodies after guards, per-source concurrency cap on body routes, static sites dev-only, duplicate-host listings refused | New `edge.rs` tests; conformance | 3-5 days |
| 2 | `protocol` pure | Build, purity | 1-2 days |
| 3 | Move pure helpers verbatim (V1-V5, cookies, tokens with nonce input, `client_address`, `hosts_step`, window and cap arithmetic with the new keys) | Moved unit tests, `edge.rs` (23 tests) | 1 week |
| 4 | Head phase and `seal` (E1-E7, duplicate headers, `:authority`) | Header table tests; Playwright | 3-4 days |
| 5 | `edge_step` and the driver; port session, sign-in, sign-out, page, view, upload and the guarded plans; `shape_page` goldens; content moves to substrate | Goldens; conformance; `signin.rs` tests; driver scan | 2.5-3.5 weeks |
| 6 | `ws_step` | Correspondence; `ws-bench`; Playwright live update | 1-1.5 weeks |
| 7 | Backend resolves tenant and kind from `x-strata-host`; `x-strata-site` cross-check; `x-strata-spec` | Backend tests; conformance | 1-1.5 weeks |
| 8 | specc: structured `bffRoute` with wildcards, operation rows per plane, overlap check, backend access table (replaces `RULES`, `Admission`, `/internal/admit`), per-view requires, screens module, `match` | Generated tests; conformance (137) | 3-4 weeks |
| 9 | Edge table in the path; handlers and hand tables deleted; shadow comparison first | Shadow; conformance; generated route gate | 3-4 weeks (the edge part of WG-5425) |
| 10 | Plane features: per-plane builds, 421 rule, header parity check with `cf-manage` | Feature-graph test; zero-manage-row test | 1 week |
| 11 | Lean: `Edge.lean` T1-T4, T8 with differential (3-4 weeks); protocol refinement (2-3 weeks); T5-T6 (1-2 weeks) | `lake build`; correspondence | 6-9 weeks |
| 12 | `tenant-code.md` features as plans and inputs | Its section 7 | per `tenant-code.md` |

**Cost.** Steps 0-6: about 7-8 weeks, each useful alone. Steps 7-10: 8-10.5 weeks, most of it specc
and settling, contract by contract, whether code or contract is right. Step 11: 6-9 weeks. Total about
18-26 weeks before `tenant-code.md`'s items, up from round 1's 10-15: the per-request machines, the
backend access table and host resolution, per-plane builds and a realistic protocol refinement were
missing. WG-5425 covers only part of steps 8-9; its other criteria (SQLite table comparison, digest
recipients, webhook parameter names, PUT/PATCH/DELETE) are separate work. Kernel about 3,000 lines
plus tests; shell from 5,409 lines (`wc -l crates/bff/src/*.rs`) to 1,500-2,000. Estimates from the
inventory, not measurements.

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
4. **Gateway admission via `/internal/admit`** (round 1's open question 4). Rejected: a second round
   trip per guarded request, a window between the admit call and the operation call, and a third copy
   of capability data. Streaming bodies (3.3) remove the one reason to admit before forwarding.
5. **Gateway as the tenant authority** (round 1). Rejected: the backend already binds sessions to the
   site header and `tenant-code.md` already has it resolve kind from the host; one resolver of record
   is simpler to prove and removes the static-override split.
6. **Fold the decisions into the backend kernel.** Rejected: the backend kernel decides for one
   tenant's `State`; cookies, origins and CSP should not enter its dependency allowance (D22,
   `purity.rs:262-287`).
7. **Reuse the frontend kernel.** Rejected: in the browser it is on the wrong side of the trust
   boundary; embedded it brings a JavaScript engine into the edge.
8. **Generated handlers** (WG-5183's wording). Rejected: a hundred generated handlers are a hundred
   places for a template bug; one interpreter over data matches `site-as-data.md` 3.6.
9. **Generated machines for the gateway.** Rejected for now (3.6): impure crate today; revisit when
   specc can emit pure steps for all machines.

## 10. Open questions

1. Owner: confirm `crates/gateway-kernel` for edge security, substrate for page content (`guarantees.md`
   3.2 recommends the same).
2. Session copy (`gateway-session-flow-impl`): build with the kernel, removing the session call per
   guarded request, or wait for the identity service of D-4?
3. Backend binding: `backendRoute` on contracts, or serve every contract at `/<component>/<contract-id>`?
4. Backend host resolution (4.2): does the backend keep the bindings in memory per process (as the BFF
   does) or read them per request from the control database? Freshness bound to state either way.
5. Is a CI gate that fails on any shadow disagreement acceptable, knowing it fails until each
   disagreement is settled?
6. Can Exegra traces of `gateway-*-flow-impl` be exported and replayed against the hand-written steps,
   giving them a link to the specification beside the Lean differential? Not verified.
7. HSTS `includeSubDomains` whenever any origin is https (2611-2618): per host under the kernel; wanted
   before custom domains?
8. Validate upstream (backend to browser) frames in `ws_step`? Today passed through (`relay.rs:144-149`).
9. Should `page` keep answering 200 with no view when the view call is refused for a reason other than
   not-found or unavailable (2388-2394), or map refusals to their status?
10. Streaming bodies through `reqwest` from an axum body is assumed feasible; not verified in this repo.
    If not, uploads need a pre-forward check and alternative 4 returns for those rows only.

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
