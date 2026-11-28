# Isolation on AWS: making credential phishing by tenants structurally impossible

Status: proposal (ST-32), revised after adversarial review round 1 (review log at the end). Nothing
here is built. Statements about today cite code read at `d4b49524`; everything under "Proposed" is
design. No AWS resource was inspected or created to write this. AWS behaviour this design depends on
and that was not confirmed against current AWS documentation is marked **assumption to verify**;
section 9 collects them.

Companion documents: `tenant-code.md` owns the site/manage origin split, site codes and the redirect
sign-in (4.2), releases, the SDK and the asset URL scheme and CDN seam (4.13); `site-as-data.md` owns
the data tier; `guarantees.md` owns the proof inventory. This document owns (a) which credentials
exist and where, (b) why a tenant cannot obtain them, (c) the ceremonies that bind a person to a
manage credential, and (d) the AWS layout that makes the boundaries physical rather than a property
of one code path.

## 1. The requirement

The owner's words: tenants must "simply not be able to" phish platform or manage credentials; this
"can't be purely a code change, might have to be an actual physical separation", deployed on AWS.
Detection, abuse reports and a kill switch are explicitly not the answer (owner decision 3; the
platform hold in `tenant-code.md` 4.7 stays an operational tool). Also: nothing a tenant ships may
reach the runtime, other tenants, the platform or staff.

"Structurally impossible" is read here as: **for every credential that can open a manage session, a
staff session or AWS access, once that credential has been bound to its person, there is no sequence
of actions by a tenant (publishing any bytes on its site, registering any domain, sending any
message, luring any person) that yields that credential or a session made from it, under these
assumptions**:

- A1. The victim's browser and operating system are not compromised and implement the same-origin
  policy, cookie rules (`__Host-`, `SameSite`), the Public Suffix List, COOP and WebAuthn as
  specified, including the Bluetooth proximity check of WebAuthn hybrid (QR) transport: a tenant page
  can show a QR code for a ceremony the attacker started at the real `M_t`, and what stops the
  victim's phone from completing it is that the attacker's client is not near the phone.
- A2. The victim's authenticator is not compromised. Manage credentials are device-bound (3.3), so
  this is a statement about one physical device or security key.
- A3. The platform's AWS accounts and DNS are configured as in section 4 (checked continuously by
  AWS Config, not assumed once).
- A4. The human steps listed in section 3.5 (R1-R3) are where a person, not a mechanism, decides.
  Each is named, bounded and audited; none is a credential a tenant page can capture.
- A5. Only where a tenant uses IdP-bound enrolment (3.3): the tenant's IdP truthfully asserts
  phishing-resistant authentication.

The qualifier "once bound to its person" is not a loophole; it is the one thing no mechanism can
supply. Binding a person (known to the platform by an email address or a contract) to their first
credential is identity proofing, and every channel that carries it over a distance (email, a call, a
code read aloud) can be relayed by an attacker who sits between the parties. Section 3.3 removes that
step wherever it can (self-service tenant creation needs none), routes it through an IdP where one
exists, and bounds it where it remains (R1, R2).

## 2. Today

| Fact | Evidence |
|---|---|
| One host per tenant serves pages, `/api`, sign-in, OIDC callback, SAML ACS, desk, settings, Lab | `tenant-code.md` section 2, from `crates/bff/src/routes.rs:3360-3500` |
| The tenant is taken from the host name only | `crates/bff/src/lib.rs:105-116` (`site_of`) |
| Five first-factor methods, all producing the same session: password, passkey, email link, OIDC, SAML | `crates/backend/src/signin/mod.rs:75-81` (`METHODS`) |
| Second factors: TOTP, recovery code, passkey; a realm may require one | `signin/second.rs:1-20`; `totp.rs:1-20`; `recovery_codes.rs:1-15` |
| Step-up accepts the password from a person with no second factor; a session seen from another network context must authenticate again | `signin/stepup.rs:9-16` |
| Passkey relying party id is the host of the request's origin; only that origin verifies; a registration challenge is tied to the session that asked | `signin/passkey.rs:8-14, 57-75` |
| Email sign-in links point at `{origin}/login#c=..&t=..` of the requesting origin and are bound to the requesting browser by a `__Host-` nonce cookie | `signin/link.rs:12-14, 87-89` |
| OIDC `redirect_uri` and SAML ACS are built from the request's origin | `signin/oidc/mod.rs:50, 194`; `signin/saml/mod.rs:51, 251` |
| Owner first sign-in: an invitation link (256 bits, 7 days, not browser-bound, kind `invite` in `identity_docs`) that sets a **password** | `signin/invite.rs:1-28, 44-47, 105` |
| Recovery: 24 h delay, contacts told first, sets a new password, keeps the second factor | `signin/recover.rs:1-18` |
| Session cookie `__Host-strata_sid; Secure; HttpOnly; SameSite=Strict`, no `Domain` | `routes.rs:335-345` |
| Response headers: one fixed CSP with `frame-ancestors 'none'`, `X-Frame-Options: DENY`, HSTS `includeSubDomains` when any origin is https; no COOP or CORP on pages | `routes.rs:2600-2640` |
| The backend refuses to listen on anything but loopback; every call needs the service token | `crates/backend/src/main.rs:328-329`; `http.rs:1173-1195`; `auth.rs:114-115` |
| One static service token is also the default key for browser request tokens and the key of the network hash kept in sessions | `crates/bff/src/main.rs:81-86`; `crates/backend/src/auth.rs:386-393` |
| The BFF believes `X-Forwarded-For` only from listed proxy **addresses** (not CIDRs) | `crates/bff/src/main.rs:14, 42-50` |
| A separate operator credential (`STRATA_OPERATOR_TOKEN`), never held by the gateway, guards platform diagnostics | `crates/protocol/src/api.rs:15-17`; `backend/src/http.rs:636-672`; `backend/src/main.rs:7, 195-205` |
| One factor key seals TOTP secrets, signing keys and (through the in-process key service) every tenant key | `backend/src/main.rs:27`; `sealing.rs:1-7`; `subject_keys.rs:6-12` |
| Service accounts get tokens with a client secret; a scope is `action:object` or `action:*` "for every object of the site" | `backend/src/service/tokens.rs:1-21` |
| Credential tables per tenant schema: `sessions` (looked up by `token_hash`, no scope), `accounts` (`password_hash TEXT NOT NULL`), `passkeys` (`rp_id`, no scope), `totp_factors`, `recovery_codes`, `pending_sign_ins`, `recovery_requests`, `sign_in_links`, `oidc_flows`, `saml_requests`, `saml_assertions` | `crates/storage-postgres/src/migrations.rs:223-240, 269-277, 296, 311, 336-370, 379-395` |
| `session_directory` in the control schema maps every session's `token_hash` to its tenant | `migrations.rs:112-116` |
| `identity_docs` is one generic `(kind, key, value)` table per tenant holding both kinds a visitor's actions write (`file`, `file-upload`, `file-erasure`, `quota-*`, subject-export requests, subject keys) and kinds that grant power (`host`, `invite`, `client`, `signing-key`, `grant`) | `migrations.rs:402-408`; `files/mod.rs:83-89`; `quota.rs:62-71`; `hosts.rs:32`; `signin/invite.rs:44`; `service/clients.rs:21`; `service/keys.rs:30`; `service/tokens.rs:39` |
| Role membership is the `members` column of the per-tenant `tenant` row, which every commit also updates (`revision`, `event_seq`, `outbox_position`) | `migrations.rs:180-189`; `backend/src/lab.rs:670` |
| Storage target: PostgreSQL, `SchemaPerTenant` by default, a `Placement` rule can put tenants in other databases | `docs/storage.md:6-8, 72-82` |
| Deployment: `specc deploy` turns components into compose and Kubernetes; only `runtime` and `gateway` are implemented; the gateway shares the runtime's network namespace in compose | `crates/spec-compiler/src/deploy.rs:1-60`; `specifications/deploy.jsonc:8-38`; `deploy/compose.yaml:1-68` |
| The generated Kubernetes output puts `gateway` and `runtime` in separate pods in separate namespaces, which cannot work with a loopback-only backend | `deploy/kubernetes/edge/gateway.yaml:20-25`; `deploy/kubernetes/tenant/runtime.yaml:20-25, 41-70` |
| The spec models a CDN (C-17) and its control interface (C-557), an agent gateway (C-18, edge zone), a key service (C-21), cells, and an operator console "reachable only from the operations network" that "asks for a tenant grant before it reads tenant content"; none implemented | `specifications/boundary.jsonc:12, 23, 24, 25, 28, 46` |
| No staff identity and no impersonation exist | `tenant-code.md` section 2 (search of `crates/backend/src`) |

Consequence today: a tenant's script (if it existed) would run on the origin where passwords, TOTP
codes, OIDC codes and SAML responses are entered, which is why `tenant-code.md` moves them off. That
split is necessary; it is not sufficient, because a tenant can still **imitate** the manage page on
its own origin, and a person can still **type** a password or code into the imitation. The rest of
this document removes everything a person can type that opens manage, and then removes the server
paths by which a compromised site plane could open it anyway.

## 3. Threat model by credential

Attacker: a malicious tenant (`tenant-code.md` A1) with full control of the bytes on its site and of
any custom domain's DNS, able to register lookalike domains, send email from its own domains, call
AWS public APIs with its own account, and lure anyone (other tenants' owners, its own members,
platform staff) to its pages. It also controls any third-party script it includes. Section 4.5 adds a
second attacker: one who has achieved code execution in a site-plane process.

### 3.1 The principle

A phishing page can obtain only what the victim's browser or the victim **hands to that page**. A
browser hands a page nothing belonging to another site (same-origin policy, cookies). A person hands
a page anything they can **type or paste**, and anything they can be talked into doing at a genuine
page (approving a device code, confirming a stranger's device). Therefore:

1. Every credential that opens manage, staff or AWS access must be one a person **cannot transfer by
   typing or pasting**: a WebAuthn assertion from a device-bound authenticator, which the browser
   binds to the origin and the relying party, and which the authenticator signs over that binding.
2. Every bearer secret that exists (cookies, tokens, codes) must live where no tenant page can read
   it, on a site the tenant cannot serve bytes on.
3. Anything a person can type (passwords, TOTP, recovery codes, links, SCIM tokens) may exist only
   where it can at most produce a **site-scope** session of one tenant, or an effect that a manage
   credential must still confirm. The one exception is identity proofing for a first credential
   (section 1), handled in 3.3 and listed in 3.5.
4. Every genuine-origin approval a person can be talked into (device codes, "confirm this device")
   must either not exist or be useless from where the attacker stands.

### 3.2 Credential classes

"Can a tenant obtain it?" means: by any page, script, domain or message the tenant controls.

| # | Credential | Today | Proposed | Can a tenant obtain it? | What makes it impossible (or the residual) |
|---|---|---|---|---|---|
| C1 | Manage session cookie | `__Host-strata_sid` on the tenant's one host | `__Host-strata_sid` on `M_t` only, `SameSite=Strict`, `HttpOnly`; the row lives in `manage_sessions`, written only by the manage plane (4.5) | No | Browser: a page on another registrable domain cannot read, send (Strict) or set (`__Host-`, different site) it. Server: the site plane has no privilege on `manage_sessions` (4.5). AWS: no tenant byte is served under the manage domain (4.4) |
| C2 | Manage passkey | rpId = request host (`passkey.rs:57-75`) | rpId = the `M_t` host, on a registrable domain that carries nothing but platform code; **device-bound only** (BE flag clear); kept in `manage_passkeys`; the only credential that opens a manage session | No | Browser: a page can request only an rpId that is its own host or a registrable suffix of it; `strata-manage.example` is neither for any tenant origin. Cryptography: the assertion signs `clientDataJSON` containing the page's origin; `webauthn-rs` refuses another origin (`passkey.rs:3-6`). Device-bound: no provider account whose recovery can be phished holds a copy (3.3) |
| C3 | Password | Any account; sign-in and step-up | **No manage path accepts one.** Site-member sign-in only, where the realm allows it, entered on `M_t`, producing a site code only | Yes, by imitation, for site-member passwords | Bounded: one tenant's site-scope session. `accounts.password_hash` is `NOT NULL` (`migrations.rs:239`), so manage refuses the method by policy, not by absence of a hash |
| C4 | TOTP code | Second factor, step-up | Site-member second factor only | Yes, by real-time relay, site scope only | Same bound as C3 |
| C5 | Recovery code | Second factor | Never a manage sign-in; may only **open** a delayed recovery request (3.3) entered on a platform page that draws no tenant-authored text | Yes, by imitation | The recovery ends in a staff-confirmed enrolment (R2), not in a credential |
| C6 | Email sign-in link | First factor, browser-bound (`link.rs:12-14`) | Site members only; links point at `M_t` | Yes: the tenant requests a link in its own browser (holding the binding cookie) and lures the victim to paste it | Bounded as C3 |
| C7 | Invitation link | Sets a password (`invite.rs:11-15`) | Opens a passkey enrolment at `M_t` that is **pending**; confirmation, probation and the IdP-bound variant in 3.3 | Yes: a pasted link lets the attacker enrol first | **Residual R1** (3.5): the confirmer may be persuaded. Not a mechanism-level guarantee |
| C8 | IdP session (OIDC/SAML) | Sole factor; callback on the tenant host | `redirect_uri` and ACS fixed to `M_t` addresses; an IdP assertion never opens a manage session alone | The tenant can phish the IdP's own password (the IdP's problem); it never sees the code or `SAMLResponse` | The IdP result is a gate, not the credential; manage still needs C2. Used for enrolment only as in 3.3 (A5) |
| C9 | Site code (`tenant-code.md` 4.2) | none | 60 s, single use, burned on first presentation, bound to an attempt whose verifier the BFF chose and holds in an `HttpOnly` cookie | **No**: tenant script never observes it. Every outcome of `/_strata/session` is a bodyless 303, no document whose URL holds the code commits on `S_t`, no reporting, no service worker over `/_strata/` (`tenant-code.md` 4.2) | The verifier is the second line. Residual stated in `tenant-code.md` 4.2: login CSRF on the tenant's own site, which gives tenant code nothing it lacks. Edge and ALB logs drop the query (4.8) |
| C10 | Request token | Readable by page script | Site request token on `S_t` (site scope), `HMAC(secret, tenant \| origin)`; manage token never sent to `S_t` | Site token yes, by design | Grants nothing beyond the visitor's site session |
| C11 | Service-account secret, agent grant | Client secret shown to the owner (`tokens.rs:6-7`) | `private_key_jwt` (owner registers a public key); scopes intersected with `site` and `service` objects; `service` defined in 3.4 to exclude every power effect | Only by persuading an owner to hand over a private key they generated | Structural for manage: no token, of any scope, can produce an effect listed as manage-only in 3.4 |
| C12 | BFF to backend service token | One static secret, three uses (`bff/src/main.rs:81-86`, `auth.rs:386-393`) | Per-plane, per-container secrets (4.5); request-token key and network-hash key separated | No: never in a browser, never on a network | Reachable only by code execution in a platform task; NG-3 (`intent.jsonc:1352`) keeps tenant code out of every platform process |
| C13 | Staff/operator credentials | Static operator token (`http.rs:636-672`); no staff identity | Identity Center (or external IdP) with FIDO2-only authentication, console only through Verified Access; staff never hold a session on any `S_t` or `M_t` | No | WebAuthn bound to the IdP's rpId; no public login page. Directory password, if any, is insufficient alone. Device-code approvals are made useless by network-bound SCPs (4.7) |
| C14 | AWS credentials of operators | n/a | No IAM users, no access keys (SCP); Identity Center only; reserved SSO roles usable only from the ops network (4.7); no standing production assignments | No | SCP conditions; the attacker is not on the ops network. **Residual R6**: an approved device code leaks the staff member's account and role list (reconnaissance only) |
| C15 | Factor key, signing keys, DB credentials | Env vars | KMS keys, Secrets Manager secrets injected per container; KMS use only by a key service the gateway has no credential for (4.5) | No | IAM, KMS key policy, container separation inside the task (residual R5) |
| C16 | SCIM bearer token | n/a (SCIM on the `service` surface in `tenant-code.md` 4.2) | Bearer token pasted into the IdP (most IdP SCIM clients support nothing else, assumption to verify); limited as in 3.4 | Yes, by imitation of an IdP setup page | Bounded: creates and deactivates accounts and sets attributes of accounts **without** manage capabilities; cannot grant a role with manage capabilities, change the contacts of a manage account, or enrol anything |

### 3.3 Ceremonies: binding a person to a manage credential

**Manage accounts are passkey-only and device-bound.** A person acts on manage only after a WebAuthn
assertion at `M_t` from a credential in `manage_passkeys`. Step-up on manage is a passkey (the
password branch of `stepup.rs:9-11` is removed there). A manage credential is registered only if
the authenticator data has the backup-eligible (BE) flag clear; the flag is fixed for a credential's
life, so a credential stored with BE clear cannot later appear synced (`webauthn-rs` exposes BE and BS
on the registered credential: assumption to verify against the version in `Cargo.lock`). Reason: a
synced passkey can be restored to a new device by the provider's account recovery, which takes typed
secrets (the provider password, an old device's screen-lock PIN, a recovery key, varying by
provider); a tenant page imitating the provider collects them, and the restored passkey is valid at
`M_t`. That is phishing of a manage credential, not "provider compromise", so the only way to keep
"impossible" is to refuse synced credentials. Device-bound credentials in practice: security keys,
and platform authenticators that do not sync (which ones do not is per OS and version: assumption to
verify; Apple and Google platform passkeys sync).

A tenant may opt in, per role, to accept synced passkeys for roles holding **no power capability**
(power capabilities: owner, `site-code-publish`, domains, members and roles, invitations, sign-in
settings, service clients and SCIM tokens). For those roles the guarantee becomes "rests on A2': the
provider's account recovery is not phished", shown on `M_t` where the setting is made. The default is
off.

**Passkey scope is a table, not a flag.** Site members also sign in on `M_t` (`tenant-code.md` 4.2),
so their passkeys share the `M_t` rpId. They live in `site_passkeys`; manage sign-in reads only
`manage_passkeys`; nothing ever moves a row from one to the other. A site-scope session can register
a site passkey, never a manage one. The site plane has no privilege on either table (4.5).

**Ceremonies.** Each ends in a row in `manage_passkeys`, written by the manage plane only.

| Ceremony | When | Steps | Residual |
|---|---|---|---|
| **Creation** | A person creates a tenant | On the platform's own creation page (the bare `strata-manage.example` host, platform code only), the creator enrols a device-bound passkey in the same ceremony that creates the tenant and its owner account. No link, no code, no confirmation | None: nothing exists before the ceremony for an attacker to take; whoever creates the tenant owns it by definition |
| **Invitation** | An owner invites a new person, or grants a manage-capable role to an account without a manage passkey (an "inert grant" becomes this ceremony) | (1) The mail carries a link to `M_t/invite`; the page, which draws no tenant-authored text, enrols a device-bound passkey into a **pending** row. (2) The page shows a four-word phrase derived from the pending credential, and the invitee's mail address gets a notice "a device was enrolled for you at <time>; if not you, tell your administrator". (3) A confirmer (any owner, or two if the tenant requires two owners, decision 1) sees device type, time, coarse network and the phrase, and confirms only after the invitee has read the phrase on a live call; confirming takes the confirmer's own passkey. (4) The new credential starts in **probation** for 72 h: it can sign in and use the role's non-power capabilities, but cannot invite, change members or roles, bind domains, publish or roll back releases, change sign-in settings, create service clients or SCIM tokens, or export member data in bulk; every owner is notified and any owner can revoke | **R1.** An attacker who obtained the link first holds the pending device and its phrase, and can show the invitee that phrase on a tenant page ("read this to your administrator"). Only the confirmer's judgement of the call stops that. Bounded by probation and by inviting power roles as members first (below) |
| **IdP-bound invitation** | The tenant has an IdP that asserts phishing-resistant authentication (`amr` containing `hwk`/`phr`, or a SAML authentication context the tenant maps) | Step (3) is replaced by an IdP sign-in at `M_t` in the enrolling browser, whose subject must equal the invited identity and whose assertion must claim phishing-resistant authentication; probation still applies | Rests on A5. The attacker would need the invitee's IdP credential, which the IdP binds to its own origin |
| **Elevation** | An account that already holds a confirmed manage passkey is given a power role | A manage-session action by an owner; no new credential | None at the credential level: nothing is enrolled |
| **Recovery, with another owner** | A person lost every manage passkey | Another owner re-invites (Invitation, R1) | R1 |
| **Recovery, sole owner** | The only owner lost every passkey | A recovery code or the account's contact opens a 24 h request (today's delay, `recover.rs:10-11`); every owner contact is notified; the new pending passkey is confirmed by platform staff on `P` after an out-of-band identity check against the contract record | **R2**: staff judgement |
| **Claim** | A tenant created by an operator (seeding, a sales-led setup) for a named person | Avoided by default: the customer creates the tenant through Creation and the operator attaches the plan afterwards. Where an operator must create it, the first owner enrols through Invitation with platform staff as the confirmer | R2 |
| **Migration** (owner decision 6) | Today's hosts become site hosts; existing passkeys have the site rpId and stop working for manage | There are no production users, only development tenants. They are re-created by seeding (`crates/backend/src/seed.rs`) and their owners enrol through Creation, or claimed through R2. The rule: no production tenant exists before phase 1 ships | **R3**, one-off, and empty if phase 1 lands before the first production tenant |

Invitations of power roles go out as the member role by default, and the owner elevates after
probation. An attacker who won the race then holds a probationary member credential that every owner
was told about, for 72 h, before anyone could give it power.

**Site members keep the realm's methods.** A commenter may still use a password, a link or social
OIDC; those produce site codes only. One person can be both: their password opens their site session;
only their device-bound passkey opens manage.

**The site sign-in screen is on `M_t`**, as in `tenant-code.md` 4.2. Amendment to 4.2 step 2: a manage
session is created only if the authentication used a credential from `manage_passkeys`; any other
method on `M_t` yields a site code and nothing else.

**WebAuthn related origins.** `M_t` answers 404 to `/.well-known/webauthn`; the platform never lists any
origin as related to a manage rpId.

### 3.4 The `service` surface, defined

`tenant-code.md` 4.2 puts `/token`, `/introspect`, `/keys`, `/.well-known/jwks.json`, inbound webhooks
and `/scim/v2/*` on a `service` surface answered on `M_t` hosts. Proposed definition, enforced by the
backend gate as a fourth surface value with its own deny-by-default table:

- **Never** on `service`, whatever the token's scopes: role or membership changes, invitations and
  enrolments, domains and host bindings, releases and site-code state, sign-in settings, factors and
  passkeys, service clients, signing keys and SCIM tokens, recovery, contact changes of an account
  holding a manage capability, mail sending other than the platform's own notices.
- A token's scopes are intersected with object types whose surface is `site` or `service`;
  `action:*` (`tokens.rs:13`) never covers a platform object such as `publication` or a type tagged
  `manage`.
- **SCIM** may create, update and deactivate accounts and set attributes on accounts that hold no
  manage capability. A SCIM group may map only to roles without manage capabilities, unless an owner
  confirms the mapping on `M_t` with a passkey; a SCIM-created account in such a mapped role is still
  inert until the Invitation ceremony. A SCIM request that would change the mail address of an account
  with manage capabilities is refused (that address is a recovery contact, 3.3).
- Agents (the agent gateway C-18, `boundary.jsonc:25`) are `service` callers: they act through grants
  and tokens, are answered on the manage plane's hosts only, and inherit the same exclusions.

### 3.5 Residuals where a person decides

| # | Step | Who decides | Bound | Evidence that it is the only path |
|---|---|---|---|---|
| R1 | Confirming an invited person's pending device | An owner of the tenant | Live-call phrase check, invitee notice, 72 h probation, power roles invited as members, any owner may revoke | Every other route to a `manage_passkeys` row is Creation (no prior identity), Elevation (no new credential) or R2 |
| R2 | Confirming a sole owner's recovery, or an operator-created tenant's first owner | Platform staff on `P` | Out-of-band identity check against the contract record; 24 h delay; every contact notified; audited in tenant and platform chains | Creation is the default for new tenants; staff have no other enrolment power |
| R3 | Migration of development tenants | Platform staff | One-off; empty if no production tenant predates phase 1 | Decision 6 |

Removed as residuals by design: **support impersonation** (`tenant-code.md` 4.11 allows it as "a
manage session on `M_t`"; this document requires instead that staff act only through `service`
contracts on `P` naming the tenant, so no staff action yields a manage session for a person: a
conflict with `tenant-code.md` 4.11 to resolve there); **first owners of new tenants** (Creation).

### 3.6 Other threats to the boundary, and the control

| Threat | Control |
|---|---|
| Tenant opens real `M_t` in a popup or frame and drives it | `frame-ancestors 'none'` and XFO `DENY` (hold, `routes.rs:2610, 2633`); `Cross-Origin-Opener-Policy: same-origin` on `M_t`, so the opener loses its handle once the window exists. (The previous draft also leaned on WebAuthn needing a user gesture; Chromium does not require transient activation for `navigator.credentials.get`, so nothing rests on it) |
| Clickjacking without frames ("double-click": a tenant page opens `M_t` so the second click lands on a button) | On `M_t`, buttons that confirm enrolments, consent ("Continue to <site>"), publish, roll back or change roles ignore activation within 500 ms of the document becoming visible or focused. Confirmation pages answer only same-origin navigations (`Sec-Fetch-Site: same-origin`); a cross-site arrival lands on the account home. Enrolment confirmation also needs the phrase typed and a passkey assertion; publish needs step-up |
| A trustworthy-looking platform host drawing tenant-chosen names | `M_t` labels are opaque: `m-<16 hex of SHA-256(tenant id)>.strata-manage.example` (as the asset label of `tenant-code.md` 4.13), so `aws-login` or `strata-security` cannot become a platform host name. Pages where a typable secret is entered (recovery request, invitation landing) draw no tenant-authored text, not even the name; the consent page names the site by its verified host, not its name. Tenant manage screens are reachable only after manage sign-in, and the `password` control is a hard bundle refusal on `surface: manage` (`tenant-ui.js:15-18`). Wording: no tenant code and no tenant-authored document is served under the manage domain; tenant data is drawn there only by the fixed interpreter |
| Login CSRF into the attacker's manage account | Strict cookie, origin check (`routes.rs:235-254`), user verification; a site code returns only to the tenant's registered site origins |
| Subdomain takeover or a stray record under the manage domain | Manage zones live in `dns`; no wildcard records except to `cf-manage`; CAA restricted to Amazon; Config check of every record against the distributions |
| Platform mail imitated | Security mail only from the manage domain (DMARC `p=reject`); its SES identity usable only by the manage plane's mail broker (4.5); tenant mail from tenant domains or a tenant-mail domain |
| A tenant's bytes served under a manage or staff host | No `cf-manage` behaviour has an S3 or tenant origin; user files and release assets on their own domains or `S_t` (4.4) |
| Custom domain under a platform domain | `bind-domain` refuses any name under a platform registrable domain; a Config check asserts `cf-site` aliases contain none |
| Cross-tenant cookies and storage on default site hosts | `strata-sites.example` on the PSL; tenant code off on default hosts until the entry ships in stable browsers (`tenant-code.md` 4.1). This also removes cross-tenant cookie bombing: without tenant code, only platform bytes can set cookies there, so no edge cookie trimming is needed (CloudFront rejects oversize headers before a Function could trim them: assumption to verify) |
| Manage route reachable on a site host by a routing bug | Site plane image built without manage routes, backend fixed to `surface=site`, and both fail closed (4.5); BFF route tags of `tenant-code.md` 4.1 as a second layer |

## 4. Proposed AWS layout

### 4.1 Organisation and accounts

```
Organisation root (management account: billing, Organizations, nothing else)
├── Security OU
│   ├── security        delegated admin: GuardDuty, Security Hub, Config, IAM Access Analyzer, Identity Center
│   └── log-archive     org CloudTrail, Config history, ALB/CloudFront/WAF/VPC flow logs; S3 Object Lock
├── Infrastructure OU
│   ├── dns             registered domains, public hosted zones, DNSSEC, CAA (all environments)
│   └── shared-services ECR images, CI deploy roles (GitHub OIDC), release pipeline (C-553 release-controller)
├── Ops OU
│   └── ops-<env>       operator console (C-250) behind Verified Access; admin workstations; break-glass
└── Workloads OU, one sub-OU per environment: dev, uat, stage, prod
    ├── platform-<env>  VPC, ECS (site, site-commit, manage, brokers, control), internal ALBs,
    │                   CloudFront distributions + WAF, RDS, KMS, Secrets Manager, SES
    └── content-<env>   tenant release bucket, usercontent bucket, their KMS key. No compute
```

- **content** is the one place tenant-chosen bytes rest. Its SCP denies every compute and identity
  service (EC2, Lambda, ECS, IAM role creation outside break-glass); no role in it is trusted by any
  platform account. Trust runs one way: the platform's release-writer role and CloudFront's service
  principal are granted into the buckets.
- **ops** is separate because staff tooling is the highest-value target.
- **dns** is separate so that no workload role can create a record under the manage domain.
- **site and manage planes share `platform-<env>`**: both need the same tenant databases. The
  separation between them is process, network, IAM and database role (4.5); a manage account would
  need cross-account database access. Phase 5 option.
- **Per-tenant accounts are rejected** (section 6).

SCPs (all workload and content accounts): deny `iam:CreateUser`, `iam:CreateAccessKey`,
`iam:CreateLoginProfile`; deny leaving the organisation; deny disabling CloudTrail, GuardDuty, Config,
S3 account-level Block Public Access, EBS default encryption; deny unused regions; deny
`route53:ChangeResourceRecordSets` outside `dns`; the network condition on Identity Center roles
(4.7). Resource control policies on content buckets deny principals outside the organisation except
`cloudfront.amazonaws.com` with `aws:SourceArn` of the distributions that read them. VPC Block Public
Access on platform VPCs, NAT egress subnets excluded. (RCP and VPC BPA availability: assumption to
verify per service and region.)

### 4.2 Registrable domains

Names are placeholders, each its own registrable domain in `dns`. Non-production uses a parallel set
(`-np` domains with PSL entries at the `<env>.` level).

| Domain | Hosts | Serves | PSL |
|---|---|---|---|
| `strata.example` | `www` | Marketing, docs, status (third-party SaaS allowed) | no |
| `strata-manage.example` | bare host (tenant creation, 3.3); `m-<label>.strata-manage.example` | `M_t`: platform code only; rpId of manage and site passkeys | yes |
| `strata-sites.example` | `<tenant>.strata-sites.example` | `S_t` default hosts; tenant code | yes (required) |
| custom domains | `www.fieldnotes.org` | `S_t` only, never manage (`tenant-code.md` 4.10) | n/a |
| `strata-assets.example` | `a-<label>.strata-assets.example` | Release assets after the CDN move (`tenant-code.md` 4.13); registered and PSL-submitted in phase 1 so the move is not gated on a listing | yes |
| `strata-files.example` | `<tenant>.strata-files.example` | User uploads, signed addresses, `sandbox` CSP | yes |
| `strata-widgets.example` | `<random>.strata-widgets.example` | Widget sandbox documents (`tenant-code.md` 4.5) | yes |
| `strata-ops.example` | `console.<env>.strata-ops.example` | Verified Access endpoint only (`P`) | no |

Certificates: ACM wildcards in us-east-1 for CloudFront; custom domains via CloudFront multi-tenant
distributions (assumption to verify: quotas). `strata-manage.example` hosts nothing else, ever: no
marketing, no SaaS CNAMEs, no status page. The opaque `m-` label (3.6) is a change to the example in
`tenant-code.md` 4.1 (`fieldnotes.<manage domain>`).

PSL submissions take weeks; start them in phase 1. Until a domain is listed its hosts are same-site
with each other, and `tenant-code.md` 4.1's publish gate keeps code off.

### 4.3 Network

Per `platform-<env>` VPC, three AZs:

| Subnet tier | Contents | Ingress | Egress |
|---|---|---|---|
| private-app | ECS tasks of every plane and broker | From the internal ALBs' security groups; brokers and `site-commit` only from the security groups named in 4.5 | VPC endpoints (Secrets Manager, KMS, ECR, Logs, S3 gateway, SES); NAT only for outbound-gate |
| private-alb | Internal ALBs `alb-site`, `alb-manage` | Only from CloudFront VPC origins | tasks |
| private-data | RDS per cell, control database | Only from task security groups that need them | none |
| egress | NAT, outbound-gate, connector-runner (`boundary.jsonc` egress zone) | none | internet through the outbound gate's allow-list |

No workload has a public IP and no ALB is internet-facing: CloudFront VPC origins reach internal
ALBs, so the runtime is reachable only through a distribution and its WAF. Inside a task the backend
listens on loopback only (`backend/src/main.rs:328`).

**Client address.** Behind CloudFront and an internal ALB the BFF's peer is an ALB node. The origin
request policy forwards `CloudFront-Viewer-Address`; the BFF believes it only from peers in the ALB
subnets (needs CIDR support in `STRATA_TRUSTED_PROXIES`, today addresses only, `bff/src/main.rs:42-50`).
That the ALB is reachable only from CloudFront is what makes the header trustworthy. Per-source
throttles and the step-up network binding (`stepup.rs:14-16`) depend on it.

### 4.4 Edge: CloudFront distributions and origins

| Distribution | Hosts | Behaviours and origins | Cache | Response headers |
|---|---|---|---|---|
| `cf-site` (multi-tenant, distribution tenants for custom domains; assumption to verify) | `*.strata-sites.example`, custom domains | Everything to `alb-site` (VPC origin), including `/_t/*` while the asset base is `S_t` | `CachingDisabled` on every behaviour; origin request policy forwards `Host`, `Origin`, `Cookie`, `Sec-Fetch-*`, viewer address | From the origin: per-tenant CSP from the release (`tenant-code.md` 4.3), shells `private, no-store`; CloudFront adds `nosniff`, HSTS without `includeSubDomains` for custom domains |
| `cf-manage` | `strata-manage.example`, `*.strata-manage.example` | One origin: `alb-manage`. **No S3 origin, no other behaviour** | `CachingDisabled` | Response headers policy: today's CSP (`routes.rs:2610`), COOP `same-origin`, CORP `same-origin`, XFO `DENY`, HSTS `includeSubDomains; preload` |
| `cf-assets` (after the move) | `a-*.strata-assets.example` | S3 `releases` in content (OAC); a CloudFront Function turns host label into key prefix | Host and path only; query stripped; no cookies or headers except normalised `Accept-Encoding` | Response headers policy with `tenant-code.md` 4.13's table: `public, max-age=31536000, immutable`, `nosniff`, ACAO `*`, CORP `cross-origin`, CSP `default-src 'none'; sandbox`; no `Set-Cookie` |
| `cf-files` | `*.strata-files.example` | S3 `usercontent` in content (OAC), signed URLs | Host and path | `default-src 'none'; sandbox`, `nosniff`, `Content-Disposition: attachment` except allow-listed image types |
| `cf-widgets` | `*.strata-widgets.example` | S3 runner documents | Host and path | `default-src 'none'; script-src 'sha256-<runner>' 'wasm-unsafe-eval'; worker-src blob:` |

**Caching of dynamic behaviours.** A cache policy with a minimum TTL above zero makes CloudFront
cache responses even when the origin says `no-store` or `private` (assumption to verify; believed
documented). Shells on `S_t` carry a site session view and request token in bootstrap JSON
(`routes.rs:2439-2470`), so one such policy on a default behaviour would serve one visitor's shell to
the next. Every ALB behaviour on `cf-site` and `cf-manage` therefore uses the managed
`CachingDisabled` policy; a Config rule asserts it; the isolation suite fetches a shell twice with
two sessions through the real distribution.

WAF web ACLs on each distribution: managed rule groups, rate rules per host (complementing
`tenant-code.md` 4.8), and on `cf-manage` a rule allowing only the manage route table's paths. WAF host
rules and the Function key on `Host`: `cf-site` and `cf-manage` share an account, and a client may send
one distribution's SNI with the other's `Host` (assumption to verify how CloudFront routes that; it
gives a browser nothing, because cookies and origins follow the URL, but rules must not trust SNI).

**Release assets: one design, `tenant-code.md` 4.13.** URLs are `<asset base>/r/<release-hash>/<path>`,
with the asset base a per-tenant deployment value: today `https://<S_t>/_t`, served by the site BFF
through `cf-site`'s default behaviour (owner decision 9: "serve releases from each `S_t` for now"); later
`https://a-<label>.strata-assets.example` on `cf-assets`. Headers are identical on both bases from day
one, so the move changes no browser behaviour. This document no longer proposes hash URLs or CORP
`same-site` (review F8). What it adds for the CloudFront side:

1. **Origin layout.** Path URLs cannot be answered by S3 from the content-addressed store alone. At
   publish, the release writer copies each manifest file server-side (`CopyObject`) from
   `cas/<label>/<2>/<sha256>` to `serve/<label>/r/<release-hash>/<path>`, with `Content-Type` from the
   manifest as object metadata. The content-addressed store stays the source of truth and the quota
   unit; the `serve/` keys are a projection, rebuilt at will. Rejected: a path-to-hash lookup in
   CloudFront KeyValueStore (size limits, assumption to verify) and an asset service at the origin
   (compute on the asset path for no gain).
2. **Tenant from host, without a table.** The asset label is `SHA-256(tenant id)` truncated, so the
   Function derives the key prefix from the host by string operations: `a-<label>` reads only
   `serve/<label>/`. No mapping can send host B to tenant A's prefix short of a Function bug, which
   is the strongest argument for the end state of decision 9. On the interim `S_t` base the BFF maps
   host to tenant as it does today (`lib.rs:105-116`), so a wrong mapping there is the BFF's
   directory being wrong; subresource integrity on shell-inserted tags covers it, and this document
   asks `tenant-code.md` 4.13 to make `integrity` always present on tags the shell inserts (it is
   optional there), staying optional only for third-party origins (decision 7).
3. **Blocked and expired releases.** The `serve/` projection is deleted and the release path
   invalidated; the Function answers 410 for releases listed in a small KeyValueStore set of blocked
   hashes, to match `tenant-code.md` 4.13.
4. **Origin auth.** OAC with the bucket policy and RCP naming `cf-assets` by `aws:SourceArn`.

Why the default stays on `S_t` until there is a reason to move: browsers partition the HTTP cache by
top-level site (Chrome, Firefox, Safari), so a shared asset domain shares no cached bytes across
tenant sites, and the move buys isolation (no tenant bytes on `S_t`, which retires the service-worker
scope argument of `tenant-code.md` 4.2, and the table-free host mapping above), not performance. It
costs one origin in each tenant's CSP, which the platform builds from the base. Open question 5 asks
when.

### 4.5 Compute: planes, containers, database roles

| Plane | ECS service | Image | Backend surface | Reached from |
|---|---|---|---|---|
| site | `site` | gateway built **without** manage or service routes (a cargo feature), plus runtime | `STRATA_SURFACE=site` | `alb-site` |
| site commit | `site-commit` | runtime only | `site`, commit API only | `site` tasks' security group |
| manage | `manage` | gateway with manage and service routes, plus runtime | `manage` (admits `manage` and `service`) | `alb-manage` |
| brokers | `key-broker-<plane>`, `aws-broker-<plane>` | small platform services | n/a | the owning plane's security group |
| control | `control` | control plane (C-7, not built) | `service` | `ops` over PrivateLink |

**Fail closed.** `STRATA_SURFACE` is required: the backend refuses to start without it. The manage BFF
refuses hosts whose binding kind is not `manage`, the site BFF refuses `manage` hosts, so a CloudFront
or ALB misroute fails in both directions.

**One task role per task (F5).** ECS gives a task one IAM role, and every container in the task can
obtain its credentials. The gateway parses every internet request, so it must not share a role that
can decrypt factor secrets, sign S3 URLs or mint RDS tokens. Today the code keeps such material off
the gateway on purpose (`protocol/src/api.rs:15-17`, `backend/src/main.rs:27, 195-205`). Proposed:

- Plane tasks (`site`, `manage`, `site-commit`) have **no task role**. Secrets reach containers only
  as per-container `secrets` in the task definition, fetched by the execution role, whose credentials
  are not exposed to containers (assumption to verify). The gateway container gets its own service
  token and request-token key; the runtime container gets its database password and its broker
  secret. RDS password authentication, not IAM authentication, for the same reason.
- AWS API calls the runtime needs at run time go to a **broker** with its own task role: the key
  broker (`kms:Decrypt`/`GenerateDataKey`, C-21) and the AWS broker (presigned S3 PUTs for release
  upload, SES send for platform mail). A broker accepts only callers presenting that plane's runtime
  secret, which exists only in the runtime container's environment. The gateway shares the task's
  network interface and can reach the broker, but holds no secret for it.
- **Residual R5**: containers in one Fargate task share a microVM; gateway code execution plus an
  escape into the runtime container yields the runtime's secrets. Stated, not removed.

**Database roles (F2).** The previous draft gave the site role `INSERT` on `sessions`; since sessions
are found by `token_hash` (`migrations.rs:223-233`, `112-116`), that lets a compromised site plane
insert a manage session for any principal and present the token to `M_t`. The split is by table:

| Data | Site runtime role | `site-commit` role | Manage role |
|---|---|---|---|
| `manage_sessions`, `manage_session_directory` | none | none | all |
| `site_sessions`, `site_session_directory` | all | none | select, update, delete (revoke from manage) |
| `manage_passkeys`, `site_passkeys`, `totp_factors`, `recovery_codes`, `recovery_requests`, `sign_in_links`, `pending_sign_ins`, `oidc_flows`, `saml_*`, `passkey_challenges` | none | none | all |
| `accounts` | select on `login`, `principal`, `display_name` (column grant; not `password_hash`) | same | all |
| `site_sign_in_attempts` (begin, consume) | insert, consume | none | select, issue |
| `host_bindings` (moved out of `identity_docs`) | select | select | control plane writes |
| `manage_docs` (`invite`, `client`, `signing-key`, `grant`, and any kind not listed as site) | none | none | all |
| `site_docs` (`file*`, `quota-*`, subject export requests, subject keys) | all | all | all |
| `records`, `record_index`, `events`, `journal`, `tenant`, `snapshots` | select | insert/update, except `tenant.members` and `tenant.schema` (column grants) | all |
| `audit_log` | insert | insert | insert, select |

The store maps a document kind to `site_docs` or `manage_docs` by a fixed list; an unlisted kind goes
to `manage_docs` (decision 5's default). Separate tables were chosen over row-level security on
`identity_docs` because a grant is coarser and easier to audit than a policy, and a mistake in one is
visible in `\dp`.

**Site writes commit in `site-commit`.** `events` and `journal` rows are opaque JSON
(`migrations.rs:211-222`), so no grant can confine what a role holding `INSERT` on them writes. The
site runtime therefore holds no write on kernel state: it forwards site-surface intents to
`site-commit`, which runs the same backend with the full gate, admits only site-surface operations
from the site plane's identity, holds no credential table, no factor key and no manage secret, and
cannot change role membership or the schema (column grants above; the commit path must write only
changed columns, which is work).

What a compromised site plane can then do, by hop:

| Compromised | Can | Cannot |
|---|---|---|
| Site gateway | Call the site runtime as any visitor of any tenant in the cell, within the site gate | Reach the database or brokers with credentials (per-container secrets) |
| Site runtime | Mint **site** sessions for any principal of a tenant in its cell (insert into `site_sessions`); read records of the cell; submit site-surface intents through `site-commit` | Create a manage session, read or write a credential table, change roles, schema, host bindings or invitations, decrypt a factor secret |
| `site-commit` (third hop) | Write any record of the cell outside `tenant.members` and `schema` | The same "cannot" as above |

The read row is a confidentiality residual: the site runtime can read every record of its cell.
Confining it with row-level security on `records.object` to site-tagged types is possible only if
the runtime can serve site views from that subset (not verified; the resident store may need the
whole tenant). Phishing does not depend on this table at all: it rests on G1-G3; G6 is about server
compromise.

A test walks every store call reachable from the site plane's surface table and fails if one needs a
grant the site role lacks.

**Rollout between images (F15).** Surface tables are compiled. When a release moves a contract
toward `manage`, an old site image would still admit it during blue/green. Each backend carries the
`surface_epoch` it was built with; a migration that narrows `site` raises the required epoch in the
control database, and a site backend whose epoch is lower refuses every request until replaced.
Contracts move toward `site` only by explicit entries (decision 5) and need no such gate.

Release files are uploaded by presigned S3 PUT (signed by the AWS broker) with
`x-amz-checksum-sha256` straight into `content`, so tenant bytes never pass through platform memory;
the publish contract checks size, checksum and type by `HeadObject`. The `Scanner` signal becomes
GuardDuty Malware Protection for S3 (assumption to verify), which runs no platform code on tenant
bytes. Tenant code never runs server-side (NG-3, `intent.jsonc:1352`).

### 4.6 Data and keys

- **RDS PostgreSQL per cell**, `SchemaPerTenant` inside (`docs/storage.md:72-82`), a dedicated cell
  its own instance (`boundary.jsonc:12`). Per-plane roles per 4.5, passwords rotated by Secrets
  Manager. Multi-AZ in stage/prod.
- **Control database** separate, reachable only from the control plane (`behaviour.jsonc:35`).
- **KMS keys**: `platform-data` (tenant data keys, both key brokers), `platform-factor` (manage key
  broker only), `platform-rds`, `content-buckets`, `log-archive`. Encryption context `{tenant}` on
  `platform-data` binds a ciphertext to its tenant (integrity), but it is not authorisation: a broker
  that serves every tenant can pass any tenant's context. Per-tenant separation of data keys rests on
  the broker's code checking the caller's tenant, not on KMS.
- **Signed file URLs**: CloudFront trusted key groups allow few keys per distribution (assumption to
  verify: on the order of 4 groups, 5 keys each), so one platform signing key signs for every tenant;
  per-tenant isolation of files rests on the signer's code and a CloudFront Function binding host
  label to key prefix, as for assets.
- **Backups**: AWS Backup to a vault in a separate account with vault lock (`behaviour.jsonc:49`).

### 4.7 Staff and operators

- **Identity**: IAM Identity Center fed by an external IdP configured for passwordless FIDO2, or
  Identity Center's directory with MFA restricted to security keys and built-in authenticators on
  every sign-in, device-bound as in 3.3.
- **Console** (`P`): the operator console (C-250) in `ops-<env>`, published only through Verified
  Access with the Identity Center trust provider and a device trust provider; no public login page.
  It verifies the signed identity header, acts through `service` contracts on the control plane over
  PrivateLink naming the operator, and, as the spec says (`boundary.jsonc:46`), requests a tenant
  grant before it reads tenant content and shows only what the grant allows. `STRATA_OPERATOR_TOKEN`
  becomes a short-lived credential per operator session. No impersonation (3.5).
- **AWS access and the device code (F4).** The Identity Center device-authorisation flow needs no
  lookalike: a tenant calls `sso-oidc` `RegisterClient` and `StartDeviceAuthorization` against the
  organisation's start URL and lures a staff member to approve a code at the genuine AWS page with
  their real security key; origin binding does not help. Whether the flow can be disabled
  organisation-wide is an assumption to verify; the design does not rely on it. Instead, every
  workload, content and ops account carries an SCP that denies all actions by Identity Center roles
  unless the request comes from the ops network:

  ```json
  { "Effect": "Deny", "Action": "*", "Resource": "*",
    "Condition": {
      "ArnLike":              { "aws:PrincipalArn": "arn:aws:iam::*:role/aws-reserved/sso.amazonaws.com/*" },
      "StringNotEqualsIfExists": { "aws:SourceVpce": ["<ops endpoints>"] },
      "NotIpAddressIfExists": { "aws:SourceIp": ["<ops egress>"] },
      "BoolIfExists":         { "aws:ViaAWSService": "false" } } }
  ```

  Staff reach AWS only from admin workstations in `ops-<env>` (reached through Verified Access),
  whose API calls go through VPC endpoints and whose console traffic leaves by the ops egress. The
  exact condition logic (how `IfExists` operators combine, console requests' `aws:SourceIp`) is an
  assumption to verify with real calls before production. A device code an attacker gets approved
  then yields credentials that work only from a network the attacker is not on. **Residual R6**: the
  approved token still lists the staff member's accounts and permission sets (reconnaissance).
  Production has no standing human assignments: elevation is just-in-time, approved by a second
  person, time-boxed. The owner's own rule (profiles `dev`, `uat`, `stage`; never prod) is a
  permission-set assignment, not a convention.
- **Tenant content seen by staff**: never rendered on `P`; releases shown as text (`text/plain`,
  `sandbox`); "see the site as a visitor" opens `S_t` anonymously, in a browser profile with no staff
  session.

### 4.8 Logging

Organisation CloudTrail (management events, S3 data events on content buckets, KMS) to `log-archive`
with Object Lock; CloudFront, WAF and VPC flow logs to the same; GuardDuty and Security Hub delegated
to `security`; AWS Config rules encoding the structural claims of section 5. The platform's audit
chain is exported to the archive.

Site codes in logs: CloudFront log fields are chosen per distribution, not per path (assumption to
verify for standard logging v2), so `cf-site` logs omit `cs-uri-query` entirely; ALB access logs record
the full request line with no field selection, so `alb-site` access logs are off and the BFF's own
request log records paths without queries for `/_strata/session`. A logged code would already be
spent (the BFF redeems it before answering, `tenant-code.md` 4.2); this removes even that.

### 4.9 How `deploy/` maps

| Spec component | AWS |
|---|---|
| `gateway` (C-11) + `runtime` (C-10) | One ECS task definition, two containers on `localhost`, no task role; deployed as `site` and `manage` with different env; runtime alone as `site-commit` |
| `key-service` (C-21) | KMS behind the key brokers |
| `agent-gateway` (C-18) | Manage plane, `service` surface (3.4); never on `S_t` |
| `traffic-switch` (C-553) | Internal ALB listener, weighted target groups |
| `delivery-network` (C-17), `delivery-network-control` (C-557) | CloudFront; control interface is the CloudFront API called by the control plane |
| `cell`, `tenant-database`, `postgres-adapter` | RDS PostgreSQL per cell |
| `control-plane`, `control-database` | ECS service `control`; separate RDS database |
| `file-store`, `tenant-replication` | S3 `usercontent` in `content-<env>` |
| `operator-console` (C-250) | ECS in `ops-<env>` behind Verified Access |
| `mail-dispatcher`, `mail-service` | SES through the AWS broker |
| `audit-log`, `platform-audit-store`, `telemetry-pipeline`, `backup-archive` | RDS + export to `log-archive`; OTel collector; AWS Backup vault |
| `image-registry`, `release-pipeline`, `release-controller` | ECR and CI roles in `shared-services` |

Work in `specc deploy` (`crates/spec-compiler/src/deploy.rs`): (1) the Kubernetes emitter must honour
`shareNetworkWith` as a sidecar in one pod (today separate pods, `deploy/kubernetes/edge/gateway.yaml`,
`tenant/runtime.yaml`); (2) instances, one unit deployed more than once with different env and
features: `"planes": { "site": { "units": ["runtime","gateway"], "env": { "STRATA_SURFACE": "site" },
"features": ["site-only"] }, "site-commit": { "units": ["runtime"], ... }, "manage": { ... } }`;
(3) emit security-group rules from the connection graph as JSON for Terraform. Organisation, domains,
SCPs and CloudFront stay hand-written Terraform, reviewed line by line.

## 5. Guarantees, evidence and work

"Rests on" names what must fail for the guarantee to fail.

| # | Guarantee | Rests on | Evidence today | Work |
|---|---|---|---|---|
| G1 | A tenant page cannot read, send or set a manage cookie | Browser SOP, `__Host-`, `SameSite=Strict`, distinct registrable domain | Cookie attributes hold (`routes.rs:335-345`) | `M_t` on `strata-manage.example`; two cookies (`tenant-code.md` 4.2) |
| G2 | No WebAuthn assertion for a manage credential can be produced, relayed or restored by a tenant | Browser rpId/origin rules; signature over `clientDataJSON`; BE flag clear at registration; A1 hybrid proximity | rpId follows the origin host and origin is verified (`passkey.rs:8-10, 57-75`); BE not checked | Manage hosts; `manage_passkeys`; refuse BE at manage registration; 404 on `/.well-known/webauthn` |
| G3 | No typed secret opens a manage session or passes manage step-up | Method policy per surface; manage sign-in reads only `manage_passkeys` | Not held: every method makes the same session (`signin/mod.rs:75-81`); step-up takes passwords (`stepup.rs:9-11`) | `SignInMethod::surfaces()`; only passkey lists `manage`; `second.rs` never upgrades |
| G4 | No tenant byte or tenant-authored document is served under the manage or staff domains | `cf-manage` one origin; zone in `dns`; SCP on Route 53; Config | Not held: files on the tenant host (`deliver.rs`) | `strata-files.example`; Config rule over `cf-manage` origins |
| G5 | OIDC codes and SAML responses reach only `M_t` | IdP exact redirect match; route absent from the site image | Not held (`oidc/mod.rs:194`, `saml/mod.rs:251`) | Derive from the manage binding |
| G6 | A compromised site plane cannot create a manage session, read a credential, change roles, schema, bindings or invitations, or decrypt a factor secret | Per-plane tables and grants, no task role, brokers, `site-commit`; residual R5 | Not held: one process, one key (`main.rs:27`), one `sessions` table | 4.5; phase 3 (tables, grants, secrets), `site-commit` in phase 4 |
| G7 | Staff have no credential a public page can capture or a device code can make usable | FIDO2-only, Verified Access, network SCP on SSO roles; residual R6 | No staff realm (`boundary.jsonc:46` intent) | 4.7 |
| G8 | No long-lived AWS credential exists | SCPs, Identity Center | n/a | 4.1 |
| G9 | Service tokens and secrets never leave the container that needs them | Loopback, per-container secrets | Loopback holds (`backend/src/main.rs:328`); compose holds; Kubernetes output does not | Sidecar emission; split the three uses |
| G10 | Tenant code is never executed by the platform | NG-3; presigned upload; no parser | NG-3 recorded (`intent.jsonc:1352`) | Keep the release path bytes-only |
| G11 | Default site hosts are cross-site from each other | PSL | Not held outside development | PSL submission |
| G12 | Manage pages lose any opener, refuse framing, and ignore activation just after focus | COOP, `frame-ancestors`, activation delay | `frame-ancestors`, XFO hold (`routes.rs:2610, 2633`) | COOP/CORP on `M_t`; delay on confirmation buttons |
| G13 | Surface separation in the backend gate | strata code | Not built | As `tenant-code.md`; defence in depth under G6 |
| G14 | No `service` caller (token, SCIM, agent) can produce a manage-only effect | Gate table for `service`; scope intersection | Not held: scopes are `action:*` over every object (`tokens.rs:13`) | 3.4 |
| G15 | Every manage credential was bound by Creation, IdP-bound invitation, or a named human step (R1-R3) | Ceremony code; `manage_passkeys` written only by the manage plane | Not held: invitation sets a password (`invite.rs:11-15`) | 3.3 |
| G16 | No CloudFront behaviour in front of the ALBs caches | `CachingDisabled`; Config rule | n/a | 4.4 |

Checks: the `tenant-isolation` Playwright project of `tenant-code.md` section 5, extended with (a) a
hostile release rendering a pixel-identical manage sign-in, asserting no passkey is offered and no
password field exists on a real `M_t` sign-in for a manage-capable account; (b) a BE-flagged virtual
authenticator refused at manage registration and accepted for a site passkey; (c) a forged
`x-strata-surface: manage` against the site plane; (d) a unit test that only the passkey method lists
`manage`; (e) a database test that connects as the site role and fails to insert into
`manage_sessions`, update `tenant.members` or read `manage_docs`; (f) two sessions fetching one shell
through the real distribution. AWS: Config rules for G4, G8, G16, the content RCP and the SSO-role
SCP; Access Analyzer for external access. Lean: the surface relation of `tenant-code.md` section 5
gains the method dimension (`method x surface -> allowed`) in `guarantees.md`.

## 6. Alternatives rejected

- **Detection, scanning, abuse reports, kill switch as the control.** Owner decision 3; any such
  control is "unlikely", not "impossible".
- **Keep passwords on manage, add TOTP.** TOTP is relayed in real time.
- **Synced passkeys for every manage role by default.** Provider account recovery is typable (3.3);
  allowed only as a tenant opt-in for roles without power, with the assumption shown.
- **Calling the invitation confirmation "impossible".** The confirmer is expecting an enrolment and
  cannot tell whose device it is; any relayed phrase or code can be relayed further. Stated as R1.
- **Manage under the brand domain.** Same-site with marketing and SaaS subdomains.
- **One shared manage host with the tenant in the path.** Breaks per-tenant origin checks and
  host-only cookies; one rpId for every tenant.
- **Tenant slugs as manage labels.** A platform host named after a tenant's chosen word is a better
  phishing page than a lookalike (3.6).
- **mTLS client certificates for manage.** Enrolment and device management worse than passkeys.
- **Per-tenant AWS accounts.** Tenant bytes are inert; nothing for phishing, much cost.
- **Separate accounts for site and manage now.** Cross-account database access; phase 5.
- **Row-level security on one `identity_docs` and one `sessions` table.** Works, but harder to audit
  than separate tables and grants.
- **Gateway and runtime as separate ECS services** (separate task roles). Drops the loopback-only
  backend, putting the service token on the network; brokers give the same role separation.
- **Hash URLs for release assets.** Break relative references (`tenant-code.md` 4.13).
- **Client VPN for staff.** No per-request identity; Verified Access has it.
- **Rendering the shell at the edge.** Platform code at the edge with tenant data, no isolation gain.

## 7. Cost and operations

Order-of-magnitude list prices as known at writing, not checked, per environment before traffic:

| Item | dev | stage/prod-shaped |
|---|---|---|
| ECS Fargate (site, site-commit, manage, 2-4 brokers, control) | $90-140 | $300-550 |
| RDS PostgreSQL per cell | $50-80 | $350-700 |
| NAT gateways and interface endpoints | $80 | $230-300 |
| Internal ALBs (2) | $40 | $50-80 |
| CloudFront, WAF (5 web ACLs) | $30-60 | $70-170 + requests |
| Verified Access, admin workstations | $0-250 | $250-400 |
| GuardDuty, Security Hub, Config, CloudTrail data events | $30-80 | $100-300 |
| KMS, Secrets Manager, Route 53, domains | $15 | $25 |
| **Total** | **about $350-750 / month** | **about $1,400-2,500 / month** |

Plus eight registrable domains per set, PSL submissions, and legal review of PSL ownership.

Operational cost that matters more: Terraform for 4 shared accounts plus 2 per environment; three
images and five services per environment rolled out with the surface epoch; custom-domain
certificates at CloudFront scale; **device-bound passkey support** (hardware keys for owners, two keys
each strongly prompted, sole-owner recovery through staff); staff working from admin workstations
rather than laptops for AWS; PSL listings are effectively permanent.

## 8. Phased plan

1. **Domains and the manage split.** Register domains (including `strata-assets.example`); submit PSL
   entries; `M_t` on `m-<label>.strata-manage.example` (decision 6: today's hosts become site hosts);
   manage passkey-only and device-bound, `manage_passkeys`/`site_passkeys`, ceremonies of 3.3, `service`
   definition of 3.4, OIDC/SAML to `M_t`, COOP and activation delay on `M_t`. Delivers G1-G3, G5, G12,
   G14, G15 on any hosting. Development tenants re-created (R3).
2. **AWS organisation skeleton.** Accounts, SCPs including the SSO-role network condition, Identity
   Center FIDO2-only, admin workstations, root credentials removed, org CloudTrail, `dns` with DNSSEC
   and CAA (G7 partly, G8).
3. **Runtime on ECS.** VPC, internal ALBs, VPC origins, `cf-site` and `cf-manage` with
   `CachingDisabled` and WAF, `site` and `manage` services with fail-closed `STRATA_SURFACE`, no task
   roles, per-container secrets, brokers, RDS per cell with per-plane tables and grants (G4 for manage,
   G6 except `site-commit`, G9, G16). `specc deploy` instances and sidecars.
4. **Content and `site-commit`.** `content-<env>`, presigned uploads, `cas/` and `serve/` layout,
   `strata-files.example`, malware protection; `site-commit` and the removal of kernel writes from the
   site role (G4 complete, G6 complete, G10).
5. **Staff plane and hardening.** Console behind Verified Access (G7 complete); just-in-time
   production access; Config rules for every claim; `cf-assets` and the asset base move when decided;
   optionally a manage account; Device Bound Session Credentials for the manage cookie where supported.

## 9. Open questions

1. Site-member sign-in: keep passwords and links for site members (proposed), or default site members
   to passkeys or OIDC too? Passwords stay phishable by any site on the internet, bounded to site.
2. R2's out-of-band identity check: against what record (contract signatory, verified phone)?
3. Should a tenant be allowed to accept synced passkeys for non-power manage roles (3.3), or should the
   platform refuse them outright?
4. Device trust provider for Verified Access (which MDM/EDR).
5. When should the asset base move to `strata-assets.example`: with phase 5, or when the first tenant
   enables code? The design needs no change either way.
6. Can the site runtime serve site views from records confined by row-level security to site-tagged
   types (4.5)? If not, the site runtime's read residual is the whole cell.
7. Final domain names and the non-production scheme.
8. Does anything other than TOTP and signing keys need the factor key on the site plane (blind-hash
   keys derived from tenant keys, `subject_keys.rs:10-12`)? Determines the key brokers' split.
9. **Assumptions to verify** before the phase that needs them: CloudFront multi-tenant distributions
   with VPC origins, Functions and KeyValueStore on one distribution, and their quotas; minimum-TTL
   behaviour with `no-store`; per-distribution log field selection; oversize-header rejection before
   Functions; SNI/`Host` routing within one account; trusted key group limits; KeyValueStore size;
   RCP and VPC BPA coverage; GuardDuty Malware Protection for S3; ECS execution-role credentials not
   visible to containers; whether the Identity Center device flow can be disabled; the SSO-role SCP's
   condition logic and console `aws:SourceIp`; `webauthn-rs` exposure of BE/BS; which platform
   authenticators are device-bound; IdP SCIM clients' authentication options; Identity Center MFA
   restriction to security keys and built-in authenticators.

## Review log

Round 1, angle B (`isolation-aws-r1-B.md`).

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | First manage passkey bound by a phishable link; confirmer cannot judge | blocker | Accepted. Section 1 now scopes "impossible" to credentials after binding and says why binding cannot be mechanised. 3.3 ceremonies: Creation (no residual), Invitation with phrase, notice and 72 h probation (R1), IdP-bound (A5), Elevation, recovery (R1/R2), Claim (R2), Migration (R3, empty before production). Inert grants become the Invitation ceremony; site and manage passkeys in separate tables, never promoted. 3.5 lists every human step |
| F2 | Site-plane grants can mint manage sessions and write power documents | blocker | Accepted (`migrations.rs:112-116, 223-233, 402-408` verified). Separate session, passkey, document and binding tables; column grants on `accounts` and `tenant`; site writes committed by `site-commit` because `events`/`journal` are opaque; hop table of what a compromised plane can do; G6 moved to phases 3-4 |
| F3 | Synced passkeys restorable by phishing provider recovery | blocker | Accepted, option (a): manage credentials device-bound (BE clear); tenant opt-in for non-power roles with A2' shown; check (b) in section 5 |
| F4 | Identity Center device-code flow phishable | blocker | Accepted. SCP denying SSO roles outside the ops network, admin workstations, JIT production; residual R6 (reconnaissance); SCP logic marked assumption to verify |
| F5 | One task role exposes KMS/secrets to the gateway | major | Accepted. No task role on plane tasks, per-container secrets, key and AWS brokers; residual R5 (escape inside the task) |
| F6 | Tenant names and labels on `M_t` | major | Accepted. Opaque `m-<label>` hosts; no tenant text on pages taking typable secrets; consent names the verified host; `password` hard refusal on `surface: manage`; G4 reworded |
| F7 | Human residuals undercounted; frameless clickjacking | major | Accepted. 3.5 table; impersonation removed (conflict with `tenant-code.md` 4.11 flagged); activation delay and same-origin-only confirmation pages; WebAuthn gesture claim dropped |
| F8 | CDN seam contradicts `tenant-code.md` 4.13 | major | Accepted. 4.4 adopts 4.13's URL scheme and headers; adds S3 `serve/` projection, table-free host-to-prefix mapping, blocked set; cache analysis kept as rationale for the `S_t` default, which is decision 9's "for now" |
| F9 | CloudFront caching of dynamic behaviours | major | Accepted. `CachingDisabled` on every ALB behaviour, Config rule, two-session check, G16 |
| F10 | SCIM and token scopes are manage power | major | Accepted. 3.4 defines `service`; C16 SCIM token; G14 |
| F11 | Evidence errors; open question 7 settled | minor | Fixed citations to `migrations.rs`; added `identity_docs`, `session_directory`, `tenant.members`; `password_hash NOT NULL` used in C3; question removed |
| F12 | KMS context and signed URLs not per-tenant | minor | Accepted, stated in 4.6 |
| F13 | Hybrid relay rests on BLE proximity | minor | Added to A1 |
| F14 | Missing operational pieces | minor | Cookie trimming argued unnecessary given the PSL gate (3.6); log query handling (4.8); client address via `CloudFront-Viewer-Address` and CIDRs (4.3); agent gateway placed (3.4, 4.9); fail-closed surface (4.5); custom-domain refusal (3.6); console tenant grant restored (4.7) |
| F15 | Rollout between two images | minor | Surface epoch in 4.5 |
| F16 | AWS features to verify | minor | Collected in open question 9 |
