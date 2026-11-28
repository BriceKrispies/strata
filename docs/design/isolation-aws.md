# Isolation on AWS: making credential phishing by tenants structurally impossible

Status: proposal (ST-32), revised after adversarial review rounds 1, 2 and 3, the owner's second batch
of decisions (2026-11-28: manage credentials are option (a) of 3.3) and consistency passes across the
six design documents (rounds C2 and C3; review log at the end). Nothing here is
built. Statements about today cite code read at `d4b49524`; everything under "Proposed" is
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
- A2. The victim's authenticator is not compromised, and the attestation trust list is truthful:
  a credential that holds power was registered with an attestation chaining to a model on the
  platform's allow-list (3.3, 3.7), the FIDO Metadata Service entry for that model correctly says its
  keys are hardware-bound and not exportable, and the vendor's attestation key had not leaked when the
  credential was registered. The default certification floor is L2, so this rests on evaluated
  vendors, not on any vendor's own declaration; an L1 model admitted by a recorded reviewer decision
  (3.7) adds that vendor's self-declaration to A2. This is a
  statement about one physical device and its vendor, not about any account a person can recover by
  typing. Every credential that opens a manage session must qualify (owner decision 10, 3.3), so no
  manage session rests on a passkey provider's account recovery.
- A3. The platform's AWS accounts and DNS are configured as in section 4 (checked continuously by
  AWS Config, not assumed once). A3 is itself defended against phishing: the network SCP covers every
  account in the organisation, and DNS, certificate and image changes for the manage plane go
  through two-person pipelines (4.7); the management account, which no SCP governs, holds no
  permission-set assignment (R4).
- A4. The steps listed in section 3.5 (R1-R9) are the complete set of places where a person, or a
  third party's claim, rather than a mechanism decides. Each is named, bounded and audited; none is a
  credential a tenant page can capture.
- A5. Only where a tenant uses IdP-bound enrolment (3.3): the tenant's IdP truthfully asserts
  phishing-resistant authentication.

The qualifier "once bound to its person" is not a loophole; it is the one thing no mechanism can
supply. Binding a person (known to the platform by an email address or a contract) to their first
credential is identity proofing, and every channel that carries it over a distance (email, a call, a
code read aloud) can be relayed by an attacker who sits between the parties. Section 3.3 removes that
step wherever it can (self-service tenant creation needs none), routes it through an IdP where one
exists, removes it for power roles where the people can meet (In-person enrolment), and bounds it
where it remains (R1, R2, R3).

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
| Credential tables per tenant schema: `sessions` (looked up by `token_hash`, no scope), `accounts` (`password_hash TEXT NOT NULL`), `passkeys` (`rp_id`, no scope), `totp_factors`, `recovery_codes`, `pending_sign_ins`, `recovery_requests`, `manage_recovery_requests` (3.7), `sign_in_links`, `oidc_flows`, `saml_requests`, `saml_assertions` | `crates/storage-postgres/src/migrations.rs:223-240, 269-277, 296, 311, 336-370, 379-395` |
| `session_directory` in the control schema maps every session's `token_hash` to its tenant | `migrations.rs:112-116` |
| `identity_docs` is one generic `(kind, key, value)` table per tenant holding both kinds a visitor's actions write (`file`, `file-upload`, `file-erasure`, `quota-*`, subject-export requests, subject keys) and kinds that grant power (`host`, `invite`, `client`, `signing-key`, `grant`) | `migrations.rs:402-408`; `files/mod.rs:83-89`; `quota.rs:62-71`; `hosts.rs:32`; `signin/invite.rs:44`; `service/clients.rs:21`; `service/keys.rs:30`; `service/tokens.rs:39` |
| Role membership is the `members` column of the per-tenant `tenant` row. A commit always updates `revision`, `next_record`, `event_seq`, and `members` or `schema` only when an op changes them | `migrations.rs:180-189`; `storage-postgres/src/lib.rs:2128-2148` |
| A snapshot restore loads `data` from `snapshots` by id with no check of the row's `hash` column and writes `schema` and `members` from it | `storage-postgres/src/lib.rs:4868-4935`; `migrations.rs:241-247` |
| One `jobs` queue per tenant (`data JSONB`), filled in the commit transaction (mail, scans, automation starts), leased by a worker spawned in every backend process | `migrations.rs:469-475`; `dispatch/mod.rs:5-8`; `files/upload.rs:352`; `worker/commands.rs:44, 85-92`; `backend/src/lib.rs:128` |
| Self-erasure removes the person's membership (`PutMember` with no roles); only the last owner is protected | `kernel/src/erasure.rs:432-450` |
| Passkeys: registration asks for no attestation (`AttestationConveyancePreference::None`); sign-in uses discoverable authentication, which refuses a change of the backup-eligible flag; the stored `Passkey` exposes no BE accessor without the `danger-credential-internals` feature, which the workspace does not enable | `signin/passkey.rs:175, 322`; `webauthn-rs-0.6.2/src/lib.rs:567, 1329`; `webauthn-rs-core-0.6.2/src/core.rs:878-888`; `webauthn-rs-0.6.2/src/interface.rs:56-75`; `Cargo.toml:99` |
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
   typing or pasting**: a WebAuthn assertion from an authenticator whose key cannot leave it, which
   the browser binds to the origin and the relying party, and which the authenticator signs over that
   binding. "Cannot leave it" must be proved to the platform (attestation), not reported by the
   authenticator (3.3).
2. Every bearer secret that exists (cookies, tokens, codes) must live where no tenant page can read
   it, on a site the tenant cannot serve bytes on.
3. Anything a person can type (passwords, TOTP, recovery codes, links, SCIM tokens) may exist only
   where it can at most produce a **site** or **account** session of one person in one tenant
   (`tenant-code.md` 4.2), and for an account that holds any manage capability, nothing beyond site
   standing and the consent click (3.3, "Account scope of manage-capable accounts"), or an effect that
   a manage credential must still confirm. The one exception is identity proofing for a first credential
   (section 1), handled in 3.3 and listed in 3.5.
4. Every genuine-origin approval a person can be talked into (device codes, "confirm this device")
   must either not exist or be useless from where the attacker stands.

### 3.2 Credential classes

"Can a tenant obtain it?" means: by any page, script, domain or message the tenant controls.

| # | Credential | Today | Proposed | Can a tenant obtain it? | What makes it impossible (or the residual) |
|---|---|---|---|---|---|
| C1 | Manage and account session cookie | `__Host-strata_sid` on the tenant's one host | `__Host-strata_sid` on `M_t` only, `SameSite=Strict`, `HttpOnly`, for both `account` and `manage` scope (`tenant-code.md` 4.2); the row lives in `manage_sessions` with its `scope`, written only by the manage plane (4.5) | No | Browser: a page on another registrable domain cannot read, send (Strict) or set (`__Host-`, different site) it. Server: the site plane has no privilege on `manage_sessions` (4.5). AWS: no tenant file or code is served under the manage domain (4.4) |
| C2 | Manage passkey | rpId = request host (`passkey.rs:57-75`) | rpId = the `M_t` host, on a registrable domain that carries nothing but platform code; kept in `manage_passkeys` with its attestation result; the only credential that opens a manage session; **every manage credential is qualifying** (attested, hardware-bound, from an allow-listed model; owner decision 10, 3.3) | No | Browser: a page can request only an rpId that is its own host or a registrable suffix of it; `strata-manage.example` is neither for any tenant origin. Cryptography: the assertion signs `clientDataJSON` containing the page's origin; `webauthn-rs` refuses another origin (`passkey.rs:3-6`). Qualifying: the key cannot leave the authenticator, proved by attestation to an allow-listed model (A2); every manage assertion refuses a change of the backup-eligible flag |
| C3 | Password | Any account; sign-in and step-up | **No manage path accepts one.** Realm sign-in on `M_t` only, producing an **account** session (`tenant-code.md` 4.2) and, by the consent click, a site code | Yes, by imitation | Bounded: one person's account scope in one tenant; for a manage-capable account, site standing and the consent click only (3.3). `accounts.password_hash` is `NOT NULL` (`migrations.rs:239`), so manage refuses the method by policy, not by absence of a hash |
| C4 | TOTP code | Second factor, step-up | Account-scope second factor only | Yes, by real-time relay | Same bound as C3 |
| C5 | Recovery code | Second factor | Two kinds. A **site** recovery code restores account-scope factors. A **manage** recovery code, generated and shown only in a manage session, may only **open** a delayed sole-owner recovery request (3.3) on a platform page that draws no tenant-authored text | Yes, by imitation | Site kind: bound as C3. Manage kind: the request ends in a staff-confirmed enrolment (R2), not in a credential, and cannot be regenerated from an account session |
| C6 | Email sign-in link | First factor, browser-bound (`link.rs:12-14`) | Account-scope sign-in; links point at `M_t` | Yes: the tenant requests a link in its own browser (holding the binding cookie) and lures the victim to paste it | Bounded as C3 |
| C7 | Invitation link | Sets a password (`invite.rs:11-15`) | Opens a passkey enrolment at `M_t` that is **pending**; confirmation, probation and the IdP-bound variant in 3.3 | Yes: a pasted link lets the attacker enrol first | **Residual R1** (3.5): the confirmer may be persuaded; its true bound is detection by the invitee. Avoided by In-person enrolment (3.3) |
| C8 | IdP session (OIDC/SAML) | Sole factor; callback on the tenant host | `redirect_uri` and ACS fixed to `M_t` addresses; an IdP assertion never opens a manage session alone | The tenant can phish the IdP's own password (the IdP's problem); it never sees the code or `SAMLResponse` | The IdP result is a gate, not the credential; manage still needs C2. Used for enrolment only as in 3.3 (A5) |
| C9 | Site code (`tenant-code.md` 4.2), and the preview code (`site-as-data.md` 8.2) | none | 60 s, single use, burned on first presentation, bound to a sealed attempt whose verifier the BFF chose and holds in an `HttpOnly` cookie; stored hashed in `site_codes` (4.5) with `purpose` `sign-in` or `preview` (a preview row also names the draft revision) | **Never observed by tenant script on platform-terminated hosts; the verifier is the second line.** On a custom domain the tenant controls DNS and can receive the code (`tenant-code.md` 4.2 per-host table) | The site session it yields is site scope, which the tenant's code already exercises in the visitor's browser; a preview code yields a read-only site-scope session over the draft definition (`site-as-data.md` 8.2), whose extra content is the draft, which every owner reads on `M_t` anyway. Residual stated in `tenant-code.md` 4.2: login CSRF on the tenant's own site. Edge and ALB logs drop the query (4.8) |
| C10 | Request token | Readable by page script | Site request token on `S_t` (site scope), `HMAC(secret, tenant \| origin)`, also for a preview session (`site_sessions` with `purpose: preview`, `site-as-data.md` 8.2); manage token never sent to `S_t` | Site token yes, by design | Grants nothing beyond the visitor's site session; with a preview session, nothing beyond its read-only site reads, every write refused |
| C11 | Service-account secret, agent grant | Client secret shown to the owner (`tokens.rs:6-7`) | `private_key_jwt` (owner registers a public key); scopes intersected with `site` and `service` objects; `service` defined in 3.4 to exclude every power effect | Only by persuading an owner to hand over a private key they generated | Structural for manage: no token, of any scope, can produce an effect listed as manage-only in 3.4 |
| C12 | BFF to backend service token | One static secret, three uses (`bff/src/main.rs:81-86`, `auth.rs:386-393`) | Per-plane, per-container secrets (4.5); request-token key and network-hash key separated | No: never in a browser, never on a network | Reachable only by code execution in a platform task; NG-3 (`intent.jsonc:1352`) keeps tenant code out of every platform process |
| C13 | Staff/operator credentials | Static operator token (`http.rs:636-672`); no staff identity | External IdP federated into Identity Center, FIDO2 only with an attested allow-list of authenticator models (4.7); console only through Verified Access; staff never hold a session on any `S_t` or `M_t` | No | WebAuthn bound to the IdP's rpId; no public login page. Device-code approvals are made useless by the network SCP attached at the organisation root (4.7) |
| C14 | AWS credentials of operators | n/a | No IAM users, no access keys (SCP); Identity Center only; SSO roles usable only from the ops network in **every** account (root-attached SCP); no permission set in the management account; no standing assignments in production, `dns`, `shared-services`, `security` | No | SCP conditions; the attacker is not on the ops network. Management account: R4. **Residual R6**: an approved device code leaks the staff member's account and role list (reconnaissance only) |
| C17 | Source, CI and package publishing credentials (GitHub accounts of platform engineers) | Not covered | Org-enforced 2FA; protected deploy branches with a required review by a second person; CI deploys only from protected refs through GitHub OIDC roles pinned to a protected environment; image promotion as in 4.7 | Yes: GitHub's device flow (`gh auth login`) has the shape of the AWS device code, and is not network-bound | **Residual R7**: one phished engineer can push branches and approve others' pull requests, not merge or deploy alone. Code reaches the manage plane only if a second person approves it, so the bound is two people, one of whom reads the change |
| C15 | Factor key, signing keys, DB credentials | Env vars | KMS keys, Secrets Manager secrets injected per container; KMS use only by a key service the gateway has no credential for (4.5) | No | IAM, KMS key policy, container separation inside the task (residual R5) |
| C16 | SCIM bearer token | n/a (SCIM on the `service` surface in `tenant-code.md` 4.2) | Bearer token pasted into the IdP (most IdP SCIM clients support nothing else, assumption to verify); limited as in 3.4 | Yes, by imitation of an IdP setup page | Bounded: creates and deactivates accounts and sets attributes of accounts **without** manage capabilities; cannot grant a role with manage capabilities, change the contacts of a manage account, or enrol anything |
| C18 | Staff confirmation credential | n/a | Per-operator, per-session credential minted by the control plane from the Verified Access identity; admitted only on the `staff` surface (3.4) | No | Never in a browser on a tenant-reachable origin; only from `ops` over PrivateLink; two operations only (3.4) |

### 3.3 Ceremonies: binding a person to a manage credential

**Manage accounts are passkey-only.** A person acts on manage only after a WebAuthn assertion at
`M_t` from a credential in `manage_passkeys`. Step-up on manage is a passkey (the password branch of
`stepup.rs:9-11` is removed there).

**Which authenticators qualify (round 2 F2).** Round 1 proposed registering manage credentials only
when the backup-eligible (BE) flag is clear. That does not hold, for three verified reasons:

1. BE is written by the authenticator into authenticator data. Strata registers with
   `AttestationConveyancePreference::None` (`webauthn-rs-0.6.2/src/lib.rs:567`, through
   `start_passkey_registration`, `signin/passkey.rs:322`), so nothing proves the flag. A software
   authenticator whose key sits in a vault restorable from a typed master password can report BE
   clear while working as designed (the repo's own test authenticator produces any flags,
   `crates/backend/Cargo.toml:57`). Round 1's attack (phish the recovery, restore the key) is
   unchanged.
2. BE is not fixed for life in the library: `webauthn-rs-core` documents a false-to-true transition
   "common on passkeys during some upgrades" (`webauthn-rs-core-0.6.2/src/interface.rs:756-762`),
   `Passkey::update_credential` stores it (`webauthn-rs-0.6.2/src/interface.rs:100-103`), and
   `start_passkey_authentication` allows it (`lib.rs:684`). What refuses it today is that strata
   happens to use `start_discoverable_authentication`, whose builder disables the upgrade
   (`lib.rs:1329`, enforced at `webauthn-rs-core-0.6.2/src/core.rs:878-888`).
3. BE is not readable on the `Passkey` type strata stores without the `danger-credential-internals`
   feature (`interface.rs:56-75`), which the workspace does not enable (`Cargo.toml:99`).

So a structural answer needs **attestation**: the authenticator proves, with a certificate chain to
its vendor, which model it is, and the platform keeps a list of models whose keys cannot leave the
device. The pinned library supports this: `start_attested_passkey_registration` requires an
`AttestationCaList`, requests direct attestation, rejects synchronised authenticators and requires
user verification (`lib.rs:1142-1185`); `AttestedPasskey::attestation()` exposes the result; the
matching authentication refuses any BE change (`lib.rs:1264`). `webauthn-attestation-ca` is already
in `Cargo.lock`. The options, with the owner's choice first:

| Option | What it requires | Cost to users | What G2 then rests on |
|---|---|---|---|
| **(a) Attested hardware-bound, every manage credential (decided, owner decision 10)** | Registration through `start_attested_passkey_registration` with a CA list built from the platform's reviewed allow-list (3.7: models whose FIDO MDS entry says the key is hardware-protected and not exportable, certified L2 or higher unless a reviewer records why not, with no compromise status); every manage assertion through the attested API (BE change refused) | Every manage user (owners, editors with desk access, admins) needs a qualifying authenticator. Apple and Google synced passkeys never qualify; most platform authenticators do not attest. In practice: security keys (two per person, about $25-60 each, NFC for phones). TPM-attested Windows Hello stays off the allow-list until open question 11 settles virtual TPMs. Lost keys mean the recovery ceremonies. A model downgraded in MDS gets a replacement window or a cut by status class (3.7) | A1, A2 (vendor and MDS truthful). No account anywhere whose typed recovery restores the key |
| (rejected) (b) Accept any passkey, synced included | Today's API; no attestation | None beyond a passkey on the phone or laptop | The passkey provider's account recovery (Apple ID, Google account, password-manager master password) is not phished. A tenant page can imitate those recoveries, so manage is phishable through them: this is not "structurally impossible" |
| (rejected) (c) Attested hardware-bound for power capabilities only | (a) for owner, `site-code-publish`, domains, members and roles, invitations, sign-in settings, service clients and SCIM tokens; (b) for manage roles without power (editors, moderators, report readers) | Security keys for the few power holders per tenant; everyone else uses a phone passkey | Non-power manage access would rest on the provider's account recovery not being phished, which a tenant page can imitate. Rejected by owner decision 10: it leaves manage phishable for every non-power role |
| (rejected) BE clear, unattested | Today's API plus a `danger-` feature to read BE | None | Every authenticator reporting BE truthfully: an assumption about third-party software, not a structure |
| (rejected as the default) enterprise attestation | Per-device serial attestation, configured by the customer's device management for listed rpIds | Only for managed fleets; a tenant may turn it on as a stricter variant of (a) | As (a), with device identity |

**Decided: (a)** (owner decision 10, 2026-11-28). Every credential that opens a manage session is an
attested, device-bound key from an allow-listed model, for every manage role. Synced passkeys never
open manage. Option (c) was offered as the cost-reduced alternative and rejected, because owner
decision 3 asks for manage credentials to be structurally unphishable and (c) delivers that only for
power roles.

**Qualification is stored as facts and evaluated per request (round 2 F8, round 3 F1, F2).** Each
`manage_passkeys` row stores what registration proved: AAGUID, the attestation root's key id, the
attestation format, the registration time and the model's MDS status at that time (schema in 3.7).
It stores no `qualifying` flag, and a manage session stores only the id of the credential that made
it. On every manage request the backend gate computes `standing(row, allow-list, now)` as `full`,
`replace-only` or `none` from those facts and the allow-list loaded in the process (3.7), so a
change to the allow-list or to the row takes effect on live sessions at their next request without
rewriting any session. Manage registration refuses a model the allow-list does not admit, so a row
falls below `full` only when the platform downgrades its model (the MDS status table of 3.7, which
gives most downgrades a replacement window instead of a cut), when the row's signature counter
regresses (3.7), or for an `origin: dev` row outside development builds (below).

**Passkey scope is a table.** `tenant-code.md` 4.2 gives passkeys a `class` and sessions a `scope`.
Storage, which this document owns: `class: manage` rows are `manage_passkeys`, `class: site` rows
(enrolled from an account session, never opening manage) are `site_passkeys`; `scope: account` and
`scope: manage` rows are `manage_sessions` with a `scope` column, `scope: site` rows are
`site_sessions`. Nothing moves a row between tables. Manage sign-in reads only `manage_passkeys`.
The site plane has no privilege on any of them (4.5).

**Account scope of manage-capable accounts (round 2 F6).** `tenant-code.md` 4.2 lets any realm
method open an `account` session that manages the person's own credentials, sessions and subject
rights. For an owner who also holds a site password, a phished password would then regenerate
recovery codes, revoke the owner's manage sessions, redirect recovery notices, or erase the owner
(self-erasure removes membership, `kernel/src/erasure.rs:432-450`). Rule: for an account that holds
any manage capability or any `manage_passkeys` row ("manage-capable"), an account-scope session may
only

- issue site codes for its tenant (the consent click),
- list its own sessions and revoke its own site and account sessions,
- change its own password and site factors (TOTP, `class: site` passkeys, **site** recovery codes),
  which open nothing beyond account scope.

Everything else that touches the person is a manage-session action with passkey step-up: manage
recovery codes, contact addresses (they receive recovery notices), revoking manage sessions,
removing manage passkeys, own subject export and erasure. Bound for C3-C6, stated: **one person's
account scope in one tenant, which for a manage-capable account can do nothing a manage passkey has
not confirmed.** Availability residual: such an attacker can sign the person out of the site.
`tenant-code.md` 4.2 states this restriction (its "Manage-capable accounts" paragraph and the split
account and manage rows of its classification table).

**Ceremonies.** Each ends in a row in `manage_passkeys`, written by the manage plane only. "Enrol"
below always means a qualifying credential (decision 10).

| Ceremony | When | Steps | Residual |
|---|---|---|---|
| **Creation** | A person creates a tenant | The bare `strata-manage.example` host (platform code only) draws a fresh random tenant id `t` in the server and answers a 303 to `m-<label(t)>.strata-manage.example/create?t=<t>`. That page checks `label = 16 hex of SHA-256(t)` and that no binding for `t` exists, sets a `__Host-` verifier cookie on that host, and runs one ceremony there: enrol a passkey with the `M_t` rpId, then create tenant, owner account, `manage_passkeys` row and `manage` binding in one transaction that fails if `t` exists. `t` is not a secret. Creation is **not complete** until the owner has enrolled a second qualifying key or generated manage recovery codes and typed one back (both recommended); until then manage shows a blocking banner and refuses `bind-domain` and publishing code (round 3 F4) | None: nothing exists before the ceremony. If someone else completes `t` first, they own an empty tenant and the person's ceremony fails with "already created"; no credential or data of the person is involved. (Round 1 ran the ceremony on the bare host, whose only possible rpId cannot be used at `M_t`, review F7) |
| **In-person enrolment** | An owner adds a power holder they can meet | In the owner's manage session with step-up, the invitee's security key is enrolled on the owner's device (or the owner enrols a new key and hands it over); the row is confirmed by the same session. Contract `enrol_in_person` in 3.7 | None: no remote binding step exists to phish. Recommended for power roles |
| **Invitation** | An owner invites a new person remotely, or grants a manage role to an account with no manage credential | (1) The mail carries a link to `M_t/invite`; the page, which draws no tenant-authored text, enrols a passkey into a **pending** row. (2) The page shows a four-word phrase derived from the pending credential, and the invitee's address gets a notice "a device was enrolled for you at <time>; if not you, tell your administrator". (3) A confirmer (any owner, or two if the tenant requires two owners, decision 1) sees device model (from attestation), time, coarse network and the phrase, and confirms only after the invitee has read the phrase on a live call; confirming takes the confirmer's own qualifying passkey. (4) The credential starts in **probation** for 72 h: it can sign in and use the role's non-power capabilities, but cannot invite, change members or roles, bind domains, publish or roll back releases, change sign-in settings, create service clients or SCIM tokens, or export member data in bulk; every owner is notified and any owner can revoke | **R1** |
| **IdP-bound invitation** | The tenant has an IdP that asserts phishing-resistant authentication (`amr` containing `hwk`/`phr`, or a mapped SAML context) | Step (3) is replaced by an IdP sign-in at `M_t` in the enrolling browser, whose subject must equal the invited identity and whose assertion must claim phishing-resistant authentication; probation still applies | **R8**: rests on A5 |
| **Elevation** | An account that already holds a qualifying manage credential is given a power role | A manage-session action by an owner; no new credential | None at the credential level. An account with no manage credential gets one through In-person enrolment or Invitation |
| **Replacement** | The person's model was downgraded with a replacement window (3.7) | The old credential signs in with standing `replace-only`; the session may only enrol a new qualifying key for the same principal (step-up by the old key) and sign out. The new row is `active` at once, the old row becomes `disqualified`, every owner is notified | None: the old key is already bound to the person; no remote binding step |
| **Recovery, with another owner** | A person lost every manage passkey | Another owner runs In-person enrolment or Invitation | None or R1 |
| **Recovery, sole owner** | The only owner lost every passkey | A **manage** recovery code (C5) opens a 24 h request (today's delay, `recover.rs:10-11`). The account's contact address opens one only if the account never had manage recovery codes. Notices go to every owner contact; any manage sign-in by the account cancels the request, and any other owner sees and can cancel it. After the delay, platform staff on the `staff` surface (3.4) run the check of 3.7 and confirm the pending passkey, which then starts in probation. State machine and what staff check: 3.7 | **R2** |
| **Claim** | A tenant created by an operator for a named person | Avoided by default: the customer creates the tenant through Creation and the operator attaches the plan afterwards. Where an operator must create it, the first owner enrols through Invitation with platform staff as the confirmer, on the `staff` surface | R2 |
| **Migration** (owner decision 6) | Existing tenants, all development tenants | Development tenants are re-created by seeding with development manage passkeys (`seeding.md` 2.7, development builds only). A non-development tenant existing at the cutover of `tenant-code.md` 7 step 4 has, after the flip and revoke, no manage passkey to confirm with; its first owner re-enrols through Claim | **R3**: empty if no non-development tenant exists before phase 1 |

**Development exception (`seeding.md` 2.7).** Development builds write manage passkeys with
published key pairs and `localhost` rpIds directly, skipping the ceremonies, marked `origin: dev` and
treated as qualifying only in builds with the `development` feature. A row that escaped to a real
store cannot answer an assertion at a real `M_t` (rpId) and does not qualify (feature). Every
`manage_passkeys` row stores an `AttestedPasskey`, which `start_attested_passkey_authentication`
needs (`webauthn-rs-0.6.2/src/lib.rs:1251-1254`). A development row is written as that type's serde
JSON with empty attestation data (`AttestedPasskey` derives `Deserialize`, `interface.rs:179-181`),
not through `From<Credential>`, which needs `danger-credential-internals` (`interface.rs:308-310`) and
stays off; its AAGUID and root key id are null, so outside development builds `standing` is `none`.
Tests of the attested path use the soft token already in the dev dependencies
(`webauthn-authenticator-rs` feature `softpasskey` enables `softtoken`,
`crates/backend/Cargo.toml:57`), which makes packed attestations under its own generated CA
(`softtoken.rs:213-243`), admitted by a test-only allow-list.

**Site members keep the realm's methods.** A commenter may still use a password, a link or social
OIDC; those produce account sessions and site codes only. One person can be both: their password
opens their account scope (restricted as above if they are manage-capable); only their manage passkey
opens manage.

**The sign-in screen is on `M_t`**, as in `tenant-code.md` 4.2: a manage session is created only if
the authentication used a credential from `manage_passkeys`; any other method yields an account
session. Manage sign-in is **identifier-first** with uniform decoy answers, because attested
credentials are not discoverable (3.7, round 3 F5).

**WebAuthn related origins.** `M_t` answers 404 to `/.well-known/webauthn`; the platform never lists any
origin as related to a manage rpId.

### 3.4 The `service` and `staff` surfaces, defined

Surfaces in the backend gate: `site`, `account` and `manage` (`tenant-code.md` 4.2), plus `service`
and `staff` defined here, each with its own deny-by-default table.

**`service`.** `tenant-code.md` 4.2 puts `/token`, `/introspect`, `/keys`, `/.well-known/jwks.json`,
inbound webhooks and `/scim/v2/*` on a `service` surface answered on `M_t` hosts.

- **Never** on `service`, whatever the token's scopes: role or membership changes, invitations and
  enrolments, domains and host bindings, releases and site-code state, sign-in settings, factors and
  passkeys, service clients, signing keys and SCIM tokens, recovery, contact changes of a
  manage-capable account, snapshot restore, mail sending other than the platform's own notices.
- A token's scopes are intersected with object types whose surface is `site` or `service`;
  `action:*` (`tokens.rs:13`) never covers a platform object such as `publication` or a type tagged
  `manage`.
- **SCIM** may create, update and deactivate accounts and set attributes on accounts that are not
  manage-capable. A SCIM group may map only to roles without manage capabilities, unless an owner
  confirms the mapping on `M_t` with a passkey; a SCIM-created account in such a mapped role is still
  inert until a ceremony of 3.3. A SCIM request that would change the address of a manage-capable
  account is refused (that address is a recovery contact).
- Agents (the agent gateway C-18, `boundary.jsonc:25`) are `service` callers: they act through grants
  and tokens, are answered on the manage plane's hosts only, and inherit the same exclusions.

**`staff` (round 2 F9).** Staff act on a tenant only through the `control` service (4.5), which
admits a `staff` request only from `ops` over PrivateLink, with a per-operator credential (C18)
naming the operator. The `staff` table has exactly: confirm a pending sole-owner recovery
enrolment; confirm a Claim enrolment; set and lift the platform hold (`tenant-code.md` 4.7, an
operational tool); and read operations under a tenant grant (`boundary.jsonc:46`). Nothing else: no
session for a person, no role change, no other enrolment. Both confirmations are audited in the
tenant's and the platform's chains and notify every owner contact. No `service` caller can reach a
`staff` row and no staff action yields a manage session for a person, so there is **no
impersonation** (`tenant-code.md` 4.11 states the same).

### 3.5 Residuals: where a person or a third party decides

| # | Step | Who or what decides | True bound | Evidence that it is the only path |
|---|---|---|---|---|
| R1 | Confirming an invited person's pending device | An owner of the tenant | The live-call phrase check is all that stops an attacker who took the link first and shows the invitee the phrase on a tenant page. Probation bounds only power for 72 h; the attacker's credential reads what the role's non-power capabilities allow, and after probation is an ordinary credential. What finally exposes it is the invitee noticing their own enrolment failed: detection, not a mechanism | Every other route to a `manage_passkeys` row is Creation, In-person enrolment, Elevation, IdP-bound (R8) or R2. R1 is avoidable for power roles by In-person enrolment |
| R2 | Confirming a sole owner's recovery, or an operator-created tenant's first owner | Platform staff on the `staff` surface | By tenant record (3.7): a contract tenant, a call-back to the signatory at the contract's number; a paying tenant without a contract, a match with the billing record held by the payment processor; a free self-created tenant, **no identity check exists**, and the bound is possession of a manage recovery code, the 24 h delay with no cancel from a manage sign-in, notices, probation and audit. For a sole owner every notice goes to the same mailbox, so notices protect only an owner whose mailbox is not the attacker's. The request opens only from a manage recovery code, or from the contact address of an account that never had codes; an account session can change neither (3.3) | `staff` has no other enrolment power (3.4) |
| R3 | Migration of tenants that predate phase 1 | Platform staff (Claim) | Empty if no non-development tenant exists before phase 1 | Decision 6 |
| R4 | The management account, which no SCP governs | Two named holders of its root credential | No permission-set assignment and no IAM role usable by people in it; root sign-in needs the root password and a FIDO2 key registered to the root user, whose assertion is bound to AWS's sign-in origin, so a lookalike page gets nothing usable; root sign-in alarms to `security`. Phishing would need the password and the physical key | Organizations behaviour (SCPs do not apply to the management account); Identity Center's instance lives there (assumption to verify that delegated administration from `security` needs no assignment in it) |
| R5 | Containers in one Fargate task share a microVM | Isolation of the Fargate runtime | Gateway code execution plus an escape into the runtime container yields the runtime's secrets | 4.5 |
| R6 | An approved AWS device code | The SCP condition logic | Reconnaissance: the account and permission-set list. Credentials are refused outside the ops network in every account (root SCP) | 4.7; condition logic an assumption to verify |
| R7 | Code that reaches the manage plane | A second engineer's review | One phished engineer's GitHub session can push and approve, not merge or deploy alone (C17) | 4.7, image promotion |
| R8 | Third-party claims the design accepts | The attestation trust list (A2) and the tenant's IdP (A5). No passkey provider's account recovery: option (c) of 3.3, which would have added one, is rejected | As stated in A2, A5, 3.3 | 3.3 |
| R9 | Adding a model to the manage authenticator allow-list | Two engineers: the author of the change and a second reviewer (3.7) | One wrong addition (a software or syncable model) reopens typed-recovery phishing for every tenant, so it is as powerful as a manage-plane image and gets the same two-person path; automatic MDS processing can only downgrade | 3.7, 4.7 table |

Also accepted, owned by `tenant-code.md` 4.2: on a custom domain the tenant can receive the site code
(site scope only). Removed as residuals by design: support impersonation (3.4); first owners of new
tenants (Creation).

### 3.6 Other threats to the boundary, and the control

| Threat | Control |
|---|---|
| Tenant opens real `M_t` in a popup or frame and drives it | `frame-ancestors 'none'` and XFO `DENY` (hold, `routes.rs:2610, 2633`); `Cross-Origin-Opener-Policy: same-origin` on `M_t`, so the opener loses its handle once the window exists. (The previous draft also leaned on WebAuthn needing a user gesture; Chromium does not require transient activation for `navigator.credentials.get`, so nothing rests on it) |
| Clickjacking without frames ("double-click": a tenant page opens `M_t` so the second click lands on a button) | On `M_t`, buttons that confirm enrolments, consent ("Continue to <site>"), publish, roll back or change roles ignore activation within 500 ms of the document becoming visible or focused. Confirmation pages answer only same-origin navigations (`Sec-Fetch-Site: same-origin`); a cross-site arrival lands on the account home. Enrolment confirmation also needs the phrase typed and a passkey assertion; publish needs step-up |
| A trustworthy-looking platform host drawing tenant-chosen names | `M_t` labels are opaque: `m-<16 hex of SHA-256(tenant id)>.strata-manage.example` (as the asset label of `tenant-code.md` 4.13), so `aws-login` or `strata-security` cannot become a platform host name. Pages where a typable secret is entered (recovery request, invitation landing) draw no tenant-authored text, not even the name; the consent page names the site by its verified host, not its name. Tenant manage screens are reachable only after manage sign-in, and the `password` control is a kernel refusal on `surface: manage` (`site-as-data.md` 5.1 rule 3). Wording (G4): no tenant file or tenant code is served under the manage domain; tenant data, including tenant UI definitions under `/apps/` shown only to manage sessions (`site-as-data.md` 5.1), is drawn there only by the platform interpreter |
| Login CSRF into the attacker's manage account | Strict cookie, origin check (`routes.rs:235-254`), user verification; a site code returns only to the tenant's registered site origins |
| Subdomain takeover, a stray record, or a certificate for a manage host | Manage zones live in `dns` and change only through the two-person DNS pipeline (4.7); no wildcard records except to `cf-manage`. A certificate needs either a DNS change (ACM DNS validation; CAA admits only Amazon's CAs) or a mailbox: the manage domain publishes a null MX (`MX 0 .`) and registrar contacts on a platform-controlled address outside it, so ACM email validation has nowhere to go (assumption to verify against ACM's list of validation addresses). ACM's CAA does not bind to one AWS account (assumption to verify), so CAA alone does not stop another AWS customer; the DNS pipeline is what does. Certificate Transparency monitoring of the manage domain alarms to `security` (detection, not the control). Config check of every record against the distributions |
| Platform mail imitated | Security mail only from the manage domain (DMARC `p=reject`); its SES identity usable only by the manage plane's AWS broker (4.5), and only for jobs in `manage_jobs`, which the site plane cannot write (4.5). Mail caused by site actions (comment notices) is sent from the tenant-mail domain with a site template from a fixed list, to principals, never to free addresses |
| A tenant's bytes served under a manage or staff host | No `cf-manage` behaviour has an S3 or tenant origin; user files and release assets on their own domains or `S_t` (4.4) |
| Custom domain under a platform domain | `bind-domain` refuses any name under a platform registrable domain; a Config check asserts `cf-site` aliases contain none |
| Cross-tenant cookies and storage on default site hosts | `strata-sites.example` on the PSL; tenant code off on default hosts until the entry ships in current stable browsers (`tenant-code.md` 4.1) |
| Cross-tenant cookie bombing for visitors whose browser never gets the PSL entry (`tenant-code.md` 4.1, "the gap is permanent") | **Accepted residual, availability only.** CloudFront and the ALB refuse an oversize request before any Function or origin code runs (assumption to verify), so no edge component can trim the `Cookie` header, and the round 1 claim that no trimming is needed was wrong once code is on for default hosts. Bounds: only visitors with a stale PSL, only B's default host, never a credential; B's pages on `M_t` and on a custom domain are unaffected; the BFF reads only its own cookie names. Tenants that need robustness use a custom domain. `tenant-code.md` 4.1 and T15 state this residual |
| Manage route reachable on a site host by a routing bug | Site plane image built without manage routes, backend fixed to `STRATA_SURFACE=site` and resolving the host's kind itself from `x-strata-host` (`tenant-code.md` 4.1), both failing closed (4.5); BFF route tags as a second layer |

### 3.7 Manage credentials in operation (round 3)

Everything here is proposed. Library facts are from `webauthn-rs` 0.6.2 in the cargo registry.

**What the library does and does not do.** `register_credential` with a CA list checks the chain
at the current time and then the per-CA AAGUID set, refusing an AAGUID the CA does not list
(`AttestationUntrustedAaguid`) and a format without an AAGUID (`AttestationFormatMissingAaguid`),
unless the CA is `blanket_allow` (`webauthn-rs-core-0.6.2/src/core.rs:689-713`). That is the only
AAGUID check. `AttestedPasskey::verify_attestation(&ca_list)`, documented as the way "to re-assert
your credentials match an updated or changed ca_list" (`webauthn-rs-0.6.2/src/interface.rs:233-251`),
re-runs only the chain, at `SystemTime::now()` (`webauthn-rs-core-0.6.2/src/interface.rs:355-366`).
Used for re-qualification it would keep every row of a removed model whose vendor root still serves
other allowed models (one root covers a vendor's whole range), and would drop good rows whose
attestation certificates have since expired. **Re-qualification never calls it.** It is called once,
at registration (where "now" is the registration time), only to learn which CA matched, whose
`get_kid()` (`webauthn-attestation-ca-0.6.2/src/lib.rs:121`) is stored. The registration builder's
`attestation_formats` (Packed, Tpm) and `hints` are sent to the browser, not enforced
(`lib.rs:1187-1199`); what refuses other formats is the AAGUID set, so no CA may be `blanket_allow`
(loader rules below).

**`manage_passkeys`** (manage plane writes; site plane no privilege, 4.5):

| Column | Type | Meaning |
|---|---|---|
| `credential_id` | `BYTEA` primary key | |
| `principal` | `TEXT` | owner of the credential |
| `credential` | `JSONB` | `AttestedPasskey` serde JSON; its counter is updated after each assertion |
| `aaguid` | `UUID` null | from the attestation metadata (`Packed` or `Tpm`); null only for `origin: dev` |
| `root_kid` | `BYTEA` null | SHA-256 key id of the matched attestation root |
| `format` | `TEXT` | `packed` or `tpm` |
| `registered_at` | `TIMESTAMPTZ` | server time of the registration |
| `mds_status_at_registration` | `TEXT` | the model's status in the loaded allow-list then |
| `allow_list_version` | `INT` | version of the allow-list that admitted it |
| `origin` | `TEXT` | `creation`, `in-person`, `invitation`, `idp-invitation`, `replacement`, `recovery`, `claim`, `dev` |
| `state` | `TEXT` | `pending`, `probation`, `active`, `disqualified` |
| `probation_until` | `TIMESTAMPTZ` null | end of the 72 h probation |
| `enrolled_by` | `TEXT` | session id that ran the ceremony |
| `confirmed_by` | `TEXT` null | confirming owner's credential id, or `staff:<operator>` |
| `disqualified_reason` | `TEXT` null | `counter-regression`, `replaced`, `revoked-by-owner`, `model-cut` |

`standing(row, list, now)`: `none` unless `state` is `probation` or `active` and the list has an
entry for (`aaguid`, `root_kid`); otherwise the entry's status class decides (table below).
`probation` limits capabilities as in 3.3 Invitation. A `manage_sessions` row stores
`credential_id`; the gate reads the row (one primary-key lookup beside the session lookup it already
does) and computes standing per request. `full` admits the role's capabilities; `replace-only`
admits exactly list own passkeys, `enrol_replacement`, sign out; `none` admits nothing and is
answered as signed out.

**MDS status to action (round 3 F1).** A downgrade never moves a whole population into a remote
ceremony when the key itself is still the person's. FIDO MDS3 status names below are as recalled,
not re-read from the specification (assumption to verify).

| Status of the model | New registrations | Existing rows | Why |
|---|---|---|---|
| `USER_VERIFICATION_BYPASS`, `USER_KEY_REMOTE_COMPROMISE`, `REVOKED` | refused | `none` at once; owners notified; the person uses another key, or Recovery | The key can be used without the person, or the vendor withdrew it |
| `ATTESTATION_KEY_COMPROMISE` with effective date `d` | refused | `none` for rows with `registered_at >= d`; unchanged before `d` | Forged attestations are possible only after the leak; earlier registrations proved a real device |
| `USER_KEY_PHYSICAL_COMPROMISE` | refused | `replace-only` for 30 days from the downgrade, then `none` | The attacker needs the device itself (for example a side channel on one firmware line) |
| Platform removal for end of life or a certification downgrade below the floor | refused | `replace-only` for 90 days, then `none` | No known attack; only retirement |
| Any other status (`UPDATE_AVAILABLE`, certification changes above the floor) | unchanged | unchanged | Informational |

Status reports may name a firmware version, but most attestations do not carry one, so actions apply
to the whole AAGUID (assumption to verify). The replacement window is safer than forcing R1 or R2:
the old key is already bound to the person, while those ceremonies re-bind over a distance. When
every owner of a tenant holds the same model, the window lets each replace their own key with no
confirmer and no staff; only the cut classes can send a tenant to Recovery, and only when nobody
holds a second key of another model, which is one reason Creation asks for a second key.

**Signature counter (round 3 F10).** The core refuses an assertion whose counter did not increase
(`require_valid_counter_value: true`, `core.rs:215`; `CredentialPossibleCompromise`,
`core.rs:1196-1203`; skipped when both counters are 0, `:1186`). On a manage row that is the one
signal of a cloned hardware key: the row becomes `disqualified` (`counter-regression`), every manage
session made by it is revoked, and every owner is notified. It is not a failed sign-in to retry.

**The allow-list artifact and who changes it (round 3 F3, F7, F9).** One JSON file in the strata
repository, `policy/manage-authenticators.json`:

```json
{ "version": 18,
  "floor": "L2",
  "entries": [
    { "aaguid": "<uuid>", "description": "<vendor model>",
      "roots": ["<base64 DER of the attestation root>"],
      "formats": ["packed"],
      "certification": "L2",
      "key_protection": ["hardware", "secure_element"],
      "class": "admitted",
      "since": "2027-01-10",
      "review": { "author": "<login>", "reviewer": "<login>", "below_floor_reason": null } } ] }
```

`class` is `admitted`, or a downgrade carrying its date (`physical-compromise` with `since`,
`attestation-key-compromise` with `effective`, `retired` with `since`, `cut`). Loader rules, in a
small pure crate shared by the manage plane and the CI tool: refuse the file if any entry has no
root, no AAGUID, an empty root list, a `key_protection` containing `software`, a certification
below `floor` without `below_floor_reason`, or a version lower than the highest the process has
loaded. The registration `AttestationCaList` is built from `admitted` entries only, with
`AttestationCaListBuilder::insert_device_der` per (root, AAGUID) (`webauthn-attestation-ca-0.6.2/src/lib.rs:350`), which never sets
`blanket_allow` (`:134`); the loader never deserialises a `SerialisableAttestationCaList`, whose
`blanket_allow` field could be true (`:56-60, 92-104`). A unit test refuses a `blanket_allow` CA and
an empty AAGUID set.

Who changes it:

- **Additions and loosening** only by a pull request to that file, through the two-person path of
  4.7 (R7, R9): the author generates the entry from the model's MDS entry with a CI tool; the second
  person checks `keyProtection`, certification level and attestation roots against the MDS entry.
  The file is compiled into the manage image, so it reaches production only through `promote`. In
  phase 1 (before the AWS pipeline exists) the same file ships through the protected-branch review;
  phase 2 adds the signed `promoted/*` path. A separate signed artifact is rejected: it would be a
  second path into the manage plane with the same power as an image.
- **Downgrades from MDS, automatically and only stricter.** A CI job (not the manage plane, which has
  no internet egress, 4.3) fetches the MDS blob daily and stores it unchanged as one object in
  `platform-<env>`, readable by the manage AWS broker (4.5) through the S3 gateway endpoint. The
  manage plane verifies it itself: a JWS whose `x5c` chain must end at the FIDO MDS
  root compiled into the image, with a serial (`no`) not lower than the highest it has accepted. From
  a verified blob it applies only the downgrade classes of the table, only to AAGUIDs already in the
  compiled list, and never adds or loosens. Whoever can write the stored blob can at most withhold
  updates (refused replays of older serials; a stale blob alarms after 7 days); forging a downgrade
  needs FIDO's signing key. The job also opens a pull request mirroring each downgrade into the file
  so the compiled list catches up.
- **Build work.** The workspace has no MDS parser (`Cargo.lock` holds `webauthn-attestation-ca` but
  nothing named `fido` or `device-catalog`). Phase 1 adds JWS verification (ES256 and RS256 with an
  `x5c` chain) and parsing of the metadata fields used here (`aaguid`, `statusReports`,
  `attestationRootCertificates`, `keyProtection`, certification level), either from an existing
  crate or written in the policy crate; which is decided in phase 1 after checking what exists.

**Browser consent (round 3 F6).** With `attestation: direct` a browser may ask the person whether
the site may see the key's make and model; a refusal returns no attestation and registration with a
CA list fails. The registration page says so before the ceremony and maps that error to "allow the
browser to share your key's model, then try again". Behaviour per browser, and Safari and iOS with
security keys over NFC, is suspected from memory, not tested (open question 11).

**Manage sign-in contract (round 3 F5).** Attested registration sets `require_resident_key(false)`
(`lib.rs:1182`), which the core sends as `residentKey: discouraged` (`core.rs:298-302`), and
`start_attested_passkey_authentication` takes the account's credentials (`lib.rs:1251-1254`). Today's
discoverable flow (`start_discoverable_authentication`, `passkey.rs:175`) sends no credential list
and cannot find such credentials. So manage sign-in on `M_t` gives up the property of
`passkey.rs:14-15` ("there is no login whose existence a challenge could give away") and must restore
it by uniform answers:

1. `POST /manage/sign-in/start { login }`. Throttled like sign-in today (per source, per login, per
   tenant, `login_throttle`), counted whatever the answer.
2. The server looks up the account and its rows with standing `full` or `replace-only`. It answers
   `allowCredentials` with exactly `max(4, n)` ids: the real ones, padded with decoys
   `HMAC(k_decoy, tenant | login | i)`, truncated to the common credential id lengths of admitted
   models. A login that is unknown or not manage-capable gets four decoys only. Decoys are stable per
   login, so repeating the request shows nothing; the challenge row is written either way. Unknown
   ids are ignored by authenticators, so padding costs nothing.
3. `POST /manage/sign-in/finish` verifies with the stored `AttestedPasskeyAuthentication`; a decoy
   login fails with the same error and timing class as a wrong key.

Residual: an account with more than four manage keys answers with more than four ids. `k_decoy` is a
manage-plane secret (4.5). Rejected: the attested resident-key API, which exists only behind
`resident-key-support` with a doc comment of `/// TODO` (`lib.rs:1448-1450`), and resident slots on
security keys are few. `tenant-code.md` 4.2's sign-in flow and G2's evidence take this shape.

**`enrol_in_person` contract (round 3 F11).** Today a registration takes the user handle and login
from the asking session's principal and ties the challenge to that session (`passkey.rs:314-326`).
In-person enrolment is a distinct operation: `enrol_in_person { principal }` on the `manage` surface,
capability `members-manage` (owner), passkey step-up in the same request. The challenge row records
both the asking session and the target principal; the registration uses the target's user handle and
login; finishing requires the same asking session. The row is written `active` with `origin:
in-person`, `confirmed_by` the asking credential, and every owner and the target are notified.
Granting the target a manage role, if it lacks one, is a separate Elevation in the same session.

**Sole-owner recovery (round 3 F4; closes open question 3).** `manage_recovery_requests`, one row
per request, manage plane only:

| State | Entered by | Leaves to |
|---|---|---|
| `opened` | A manage recovery code typed at `M_t/recover` (a page with no tenant-authored text), or, only for an account that never had manage recovery codes, the contact address; the requesting browser enrols a `pending` passkey (`origin: recovery`) bound to the request by a `__Host-` cookie; notices to every owner contact with a cancel link; `eligible_at = opened_at + 24 h` | `cancelled`, `eligible`, `expired` |
| `eligible` | Time passes `eligible_at` with no cancel | `confirmed`, `refused`, `cancelled`, `expired` (7 days) |
| `cancelled` | The mailed cancel link (as today, `recover.rs:303-317`); **any manage sign-in by the account** (automatic, with a notice: holding a key shows the request is not needed); one click by any other owner in a manage session | terminal |
| `confirmed` | Staff on the `staff` surface, after the check below; audited in both chains | `completed` |
| `refused` | Staff, check failed | terminal |
| `completed` | The pending row becomes `probation` (72 h, as Invitation); the code used is spent and the account's other manage recovery codes are revoked; every manage session of the account ends; owners notified | terminal |

Every manage sign-in shows the tenant's open requests to every owner. What staff check, by the
tenant's record: a **contract** tenant, a call-back to the contract signatory at the number in the
contract; a **paying** tenant without a contract, a match of name and payment instrument with the
payment processor's record, by call-back; a **free self-created** tenant, nothing, because the
platform holds no identity for it. Staff then confirm only that the code path, the delay and the
notices ran. Stated weaknesses: for a sole owner every notice goes to the one contact mailbox, so if
the attacker controls that mailbox the notices and the mailed cancel link tell only the attacker;
what remains is the code (which only a manage session could have shown) and the cancel by a manage
sign-in. The contact-address path opens a request only for an account that never had manage
recovery codes, and staff confirm such a request only for a contract or paying tenant. So a free
tenant whose sole owner has lost every key and has no code has no recovery path: manage is lost,
which Creation says when the owner picks the second-key option over codes. Data export then has no
route either, because export is a manage action; accepted, since any staff route would be a
mailbox-only takeover.

## 4. Proposed AWS layout

### 4.1 Organisation and accounts

```
Organisation root (management account: billing, Organizations, Identity Center instance; no permission-set
                   assignment, no human role; root credential held by two people, R4)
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
- **`dns`, `shared-services` and `security` are production-equivalent** whatever environment they
  serve: no standing human assignment, just-in-time access approved by a second person, read-only
  permission sets by default. Owning one of them is owning manage (a record, an image, a permission
  set), so they get the strictest treatment, not the laxest.
- **site and manage planes share `platform-<env>`**: both need the same tenant databases. The
  separation between them is process, network, IAM and database role (4.5); a manage account would
  need cross-account database access. Phase 5 option.
- **Per-tenant accounts are rejected** (section 6).

SCPs, **attached at the organisation root** so they govern every member account (`security`,
`log-archive`, `dns`, `shared-services`, `ops-*`, workloads, content); the management account is
never governed by SCPs, which is R4: deny `iam:CreateUser`, `iam:CreateAccessKey`,
`iam:CreateLoginProfile`; deny leaving the organisation; deny disabling CloudTrail, GuardDuty, Config,
S3 account-level Block Public Access, EBS default encryption; deny unused regions; deny
`route53:ChangeResourceRecordSets` outside `dns`; the network condition on Identity Center roles
(4.7). Additional SCPs on `dns` and `shared-services` restrict the effects that own manage to
pipeline roles (4.7, "Changes that own manage"). Member-account root credentials are removed with
Organizations' centralised root access (assumption to verify). Resource control policies on content buckets deny principals outside the organisation except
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
marketing, no SaaS CNAMEs, no status page. `tenant-code.md` 4.1 uses the opaque `m-` label (3.6) in
its host table.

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
| `cf-site` (multi-tenant, distribution tenants for custom domains; assumption to verify) | `*.strata-sites.example`, custom domains | Everything to `alb-site` (VPC origin), including `/_t/*` while the asset base is `S_t` | `CachingDisabled` on every behaviour except `/api/ui/parts/*` (below); origin request policy forwards `Host`, `Origin`, `Cookie`, `Sec-Fetch-*`, viewer address | From the origin: per-tenant CSP from the release (`tenant-code.md` 4.3), shells `private, no-store`; CloudFront adds `nosniff`, HSTS without `includeSubDomains` for custom domains |
| `cf-manage` | `strata-manage.example`, `*.strata-manage.example` | One origin: `alb-manage`. **No S3 origin, no other behaviour** | `CachingDisabled` | Response headers policy: today's CSP (`routes.rs:2610`), plus `frame-src https://*.strata-widgets.example` once widgets ship (`tenant-code.md` 4.3, 4.5, step 11), COOP `same-origin`, CORP `same-origin`, XFO `DENY`, HSTS `includeSubDomains; preload` |
| `cf-assets` (after the move) | `a-*.strata-assets.example` | S3 `releases` in content (OAC); a CloudFront Function turns host label into key prefix | Host and path only; query stripped; no cookies or headers except normalised `Accept-Encoding` | Response headers policy with `tenant-code.md` 4.13's table: `public, max-age=31536000, immutable`, `nosniff`, ACAO `*`, CORP `cross-origin`, CSP `default-src 'none'; sandbox`; no `Set-Cookie` |
| `cf-files` | `*.strata-files.example` | S3 `usercontent` in content (OAC), signed URLs | Host and path | `default-src 'none'; sandbox`, `nosniff`, `Content-Disposition: attachment` except allow-listed image types |
| `cf-widgets` | `*.strata-widgets.example` | S3 runner documents | Host and path | `default-src 'none'; script-src 'sha256-<runner>' 'wasm-unsafe-eval'; worker-src blob:` |

**Caching of dynamic behaviours.** A cache policy with a minimum TTL above zero makes CloudFront
cache responses even when the origin says `no-store` or `private` (assumption to verify; believed
documented). Shells on `S_t` carry a site session view and request token in bootstrap JSON
(`routes.rs:2439-2470`), so one such policy on a default behaviour would serve one visitor's shell to
the next. Every ALB behaviour on `cf-site` and `cf-manage` therefore uses the managed
`CachingDisabled` policy, with one exception that `site-as-data.md` section 4 asks for: on `cf-site`,
`/api/ui/parts/*` uses a policy with minimum TTL 0 and maximum 300 s, keyed on host and path only,
cookies forwarded to the origin but not in the key. Parts are named by the hash of their bytes, the
origin marks anonymous parts `public, max-age=300` and signed-in parts `private, no-store`, and with
minimum TTL 0 CloudFront honours the latter (assumption to verify). A Config rule asserts exactly
this shape (one cacheable behaviour, minimum TTL 0, no cookie in its key); the isolation suite fetches
a shell and a signed-in part twice with two sessions through the real distribution.

WAF web ACLs on each distribution: managed rule groups, rate rules per host (complementing
`tenant-code.md` 4.8), and on `cf-manage` a rule allowing only the manage route table's paths plus
`/apps/*`, the prefix of tenant manage screens (`site-as-data.md` 5.1). WAF host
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
   is the strongest argument for the end state of decision 9. This layout is the one both documents
   use (`tenant-code.md` 4.13 path objects `serve/<label>/r/<release-hash>/<path>`, prefix derived
   from the host label; 4.6 for the `cas/` store). On
   the interim `S_t` base the BFF maps host to tenant as it does today (`lib.rs:105-116`); a wrong
   mapping there 404s every asset (the release hash is in the path) and mandatory `integrity` on entry
   modules and stylesheets (`tenant-code.md` 4.13) is the second line. Non-entry imports, fonts and
   images have no integrity where import maps lack it; what protects them is that no plane but the
   release writer can write `serve/*` (4.5, brokers).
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
| site | `site` | gateway built **without** manage, account or service routes (its own cargo invocation with `--no-default-features --features plane-site`, `bff-kernel.md` 4.5), plus runtime; no worker | `STRATA_SURFACE=site` | `alb-site` |
| site commit | `site-commit` | runtime only; no worker | `site`, commit API only | `site` tasks' security group |
| manage | `manage` | gateway with manage, account and service routes, plus runtime | `manage` (admits `account`, `manage`, `service`) | `alb-manage` |
| worker | `worker` | runtime with the worker only, no listener | `manage` | none (leases from the database) |
| brokers | `key-broker-<plane>-<cell>`, `aws-broker-<plane>` | small platform services | n/a | the owning plane's security group |
| control | `control` | control plane (C-7, not built) | `staff` (3.4) | `ops` over PrivateLink |

Task definitions of every plane set neither `STRATA_SITES` nor `STRATA_ORIGINS`: hosts come only from
the backend's directory (`tenant-code.md` 4.1, which owns making `main.rs:8, 24-31` stop requiring
them outside development).

**Fail closed.** `STRATA_SURFACE` is required: the backend refuses to start without it, and refuses
any request whose `x-strata-host` is bound to a kind its `STRATA_SURFACE` does not admit
(`bff-kernel.md` 4.2, T7). The manage BFF refuses hosts whose binding kind is not `manage`, the site
BFF refuses `manage` hosts (421, `bff-kernel.md` 4.5), so a CloudFront or ALB misroute fails in both
directions and in both processes.

**One task role per task (round 1 F5).** ECS gives a task one IAM role, and every container in the
task can obtain its credentials. The gateway parses every internet request, so it must not share a
role that can decrypt factor secrets, sign S3 URLs or mint RDS tokens. Today the code keeps such
material off the gateway on purpose (`protocol/src/api.rs:15-17`, `backend/src/main.rs:27, 195-205`).
Proposed:

- Plane tasks (`site`, `manage`, `site-commit`, `worker`) have **no task role**. Secrets reach
  containers only as per-container `secrets` in the task definition, fetched by the execution role,
  whose credentials are not exposed to containers (assumption to verify). The gateway container gets
  its own service token and request-token key; the runtime container gets its database password, its
  broker secret and `k_attempt`. RDS password authentication, not IAM authentication, for the same
  reason.
- AWS API calls the runtime needs at run time go to a **broker** with its own task role, scoped per
  plane (below). A broker accepts only callers presenting that plane's runtime secret, which exists
  only in the runtime container's environment. The gateway shares the task's network interface and
  can reach the broker, but holds no secret for it.
- **`k_attempt`** (`tenant-code.md` 4.2): a Secrets Manager secret injected into the runtime
  containers of `site` (seals attempts at begin) and `manage` (opens them), and nothing else. A
  compromised site runtime can seal attempts with a challenge it chose; that gains it nothing, since
  it can already mint site sessions directly (hop table below), and an attempt only ever returns a
  code to a registered site origin of its tenant. One `k_attempt` opens attempts for every tenant, so
  the key does not separate tenants: the control is the issue-time check of `tenant-code.md` 4.2 step
  3 (`attempt.tenant` equals the `M_t` tenant and the origin is one of its current site bindings) and
  the redeem-time check that `code.tenant` is the host's tenant.
- **Residual R5**: containers in one Fargate task share a microVM. Stated, not removed.

**Broker scopes (round 2 F10).** A presigned URL carries its signer's authority, so each broker's
role is the bound, not its code:

| Broker | IAM permissions | Checks in code |
|---|---|---|
| `aws-broker-site` | `s3:PutObject` on `usercontent/<any>/uploads/*` only; `GetObject` signing for `cf-files` (CloudFront key) | Requested tenant is in the caller's cell (from `tenant_directory`) |
| `aws-broker-manage` | `s3:PutObject` on `releases/cas/*` with `x-amz-checksum-sha256` required, key equal to the checksum; `s3:CopyObject` into `releases/serve/*` (the release writer); `ses:SendEmail` from the manage-domain identity | Tenant from the manage session's binding |
| `key-broker-site-<cell>`, `key-broker-manage-<cell>` | `kms:Decrypt`/`GenerateDataKey` on `platform-data` with encryption context `{tenant}`; manage alone on `platform-factor` | Tenant in the broker's cell |

The `releases` bucket policy denies `PutObject` on `serve/*` and `cas/*` to every principal but the
manage broker's role, so the site plane cannot overwrite any tenant's served assets, before or after
the CDN move. **Residual, stated:** the site broker serves every tenant of its cell, so a compromised
site runtime can write uploads into, and sign download URLs for, any tenant of its cell; with one
CloudFront signing key per distribution (4.6) a signed URL is limited to a cell only by the broker's
code. This is the same "whole cell" confidentiality residual as the site runtime's reads.

**Database roles (round 1 F2, round 2 F3-F5, F11, F14, F16).** The rule: a table either belongs to
one plane, or the site-plane role's write on it is confined by a mechanism the database enforces
(column grant, row policy, trigger, or an execute-only function). Every table in a tenant schema is
listed; a test enumerates `pg_tables` of a freshly migrated tenant schema and of the control schema
and fails on any table absent from this classification, and connects as each role to try one
forbidden write per row.

| Data | Site runtime role | `site-commit` role | Manage role (`manage`, `worker`) |
|---|---|---|---|
| Credentials and manage-side sessions: `manage_sessions` (scopes `account`, `manage`), `manage_session_directory`, `manage_passkeys`, `site_passkeys`, `passkey_challenges`, `totp_factors`, `recovery_codes`, `pending_sign_ins`, `recovery_requests`, `manage_recovery_requests` (3.7), `sign_in_links`, `oidc_flows`, `saml_requests`, `saml_assertions`, `federated_identities`, `login_throttle` | none | none | all |
| `accounts` | select on `login`, `principal`, `display_name` (column grant; not `password_hash`) | same | all |
| `site_sessions` (with `purpose`: `sign-in` or `preview`, `site-as-data.md` 8.2), `site_session_directory` | all | select (`token_hash`, `principal`, `tenant`, `purpose`, `expires_at`; a `preview` session is refused by `site-commit`) | select, update, delete (revoke from `M_t`) |
| `site_codes`, columns as `tenant-code.md` 4.2's field list (`code_hash`, `tenant`, `origin`, `challenge`, `next`, `principal`, `parent_session`, `auth_time`, `factors`, `expires`, `spent`) plus `purpose` and, for `preview`, the draft revision | select; update of `spent` only (column grant) | none | insert, select |
| `tenant` | select | update of `revision`, `next_record`, `event_seq` only (column grant; never `members`, `schema`) | all |
| `snapshots`, `schema_history` | select | **none** | all |
| `records`, `object_revisions` | select | insert, update, delete under a row policy `object IN (SELECT object FROM site_object_types)` for both `USING` and `WITH CHECK` | all |
| `site_object_types` (object types tagged `site` in the schema, written from the schema by manage; platform types such as `publication` and `release` never listed) | select | select | all |
| `events`, `journal` | select | insert; a `BEFORE INSERT` trigger owned by the manage role sets `writer := current_user` | all |
| Derived indexes the commit writes: `record_index`, `record_index_rebuild`, `search_entries`, `search_entries_rebuild`, `record_pairs`, `record_pair_index`, `stat_fields`, `stat_values`, `stat_rebuild`, `summaries`, `summary_groups`, `index_withdrawn`, `archived_records`, `generation`, `idempotency`, `segment_events` (outbox) | select | insert, update, delete | all |
| `setting_overrides`, `setting_revisions` | select | write under a row policy `level = 'person'` | all |
| `site_jobs` | none | insert under a row policy `kind IN ('scan', 'rendition', 'site-notice')` | select, update, delete (leases) |
| `manage_jobs` (today's `jobs`), `automation_runs`, `automation_steps`, `automation_exceptions`, `automation_run_keys`, `schedules`, `segments`, `segment_memberships`, `segment_wakes`, `segment_batches`, `segment_erased`, `ledger_accounts`, `ledger_entries`, `ledger_limits` | none | none | all |
| `site_docs` (kinds `file`, `file-upload`) | all | all | all |
| `key_docs` (`tenant-key`, `subject-key`, `subject-key-of`) | select | select; insert of `subject-key` and `subject-key-of` only (row policy on `kind`); no update or delete | all (deletion of a subject key only through the erasure path) |
| Quota counters (`quota-counter`, `quota-usage`) | execute `quota_add(kind, key, delta)` with `delta > 0` (`SECURITY DEFINER`, owned by manage); the function prefixes `key` with the calling role's plane (`site` or `manage`, from `current_user`), so the site runtime can charge only site pools and never spend the manage reserve (`site-as-data.md` 3.7); no table privilege | same (`site` prefix) | all |
| `manage_docs`: every other kind, listed from the constants: `invite`, `client`, `signing-key`, `grant`, `quota-allowance`, `feature-switch`, `feature-release`, `subject-export-request`, `subject-export-part`, `subject-export`, `restriction`, `legal-hold`, `erasure-receipt`, `file-erasure`, `webhook-subscription`, `webhook-delivery`, `webhook-endpoint`, `webhook-seen`, `mail-message`, `mail-suppression`, `mail-allowance`, `mail-category`, `message-category`, `mail-report-seen`, `mail-breaker`, `mail-housekeeping`, `notice-digest`, `inbox-recipient`, `notice-preference`, inbox items; and any kind not listed elsewhere | none | none | all |
| `host_bindings` (moved out of `identity_docs`) | select | select | control plane writes |
| `audit_log` | execute `append_audit(kind, event, data)` (`SECURITY DEFINER`: computes the chain value, stamps `writer := current_user`); no table privilege | same | insert, select |
| Control schema: `tenant_directory`, `platform_settings` | select | select | select (control writes) |
| Control schema: `site_session_directory` / `manage_session_directory` | as the per-tenant session rows | | |
| Control schema: `job_wake`, `audit_anchors` | none (site jobs wake by `NOTIFY` from the insert trigger) | none | all |

Kind constants read: `hosts.rs:32`, `signin/invite.rs:44`, `service/clients.rs:21`,
`service/keys.rs:30`, `service/tokens.rs:39`, `files/mod.rs:83-89`, `quota.rs:62-71`,
`subject_keys.rs:42-47`, `subject_export.rs:66-70`, `subject_rights.rs:51-53`, `erasure.rs:60`,
`inbox.rs:384`, `inbox/digest.rs:55-58`, `outbound/deliveries.rs:44-46`, `outbound/inbound.rs:41-43`,
`dispatch/store.rs:35-51`. The store maps a kind to its table by this fixed list; a test fails on a
kind constant absent from it; an unlisted kind goes to `manage_docs` (decision 5's default). Tables
were chosen over row-level security on one `identity_docs` because a grant is coarser and easier to
audit; row policies are used only where a table mixes site and manage rows and cannot be split
without changing the kernel's storage model (`records`, `site_jobs`, `setting_overrides`, `key_docs`).

Choices the table encodes, each a fix of a round 2 finding:

- **Snapshots (F3).** No site-plane role writes `snapshots` or `schema_history`; no site operation
  needs to. Restore (a manage action with step-up) recomputes SHA-256 over `data`, refuses a mismatch
  with the row's `hash` (`migrations.rs:245`), and shows the member and schema difference before it
  applies. Today `load_snapshot` checks nothing (`lib.rs:4868-4877`).
- **Jobs (F4).** The queue is split. Site actions enqueue only into `site_jobs`, only the three kinds
  in the row policy, each with a fixed payload schema: `scan` (a `site_docs` file id), `rendition`,
  `site-notice` (a site template from a fixed list, recipient principals, never an address). The only
  consumer is the `worker` service, which runs on the manage role and validates each payload against
  its kind's schema before acting; site and `site-commit` run no worker. `StartRun`, digests, ledger
  expiry and every other job kind exist only in `manage_jobs`. Owner security notices (enrolment,
  publish, recovery) are `manage_jobs` and ignore personal notice preferences and quiet hours, so a
  person-level setting written by `site-commit` cannot mute them.
- **Document kinds (F5).** Subject keys can be created on first use but deleted only by erasure on
  the manage plane (deleting one is crypto-erasure). `tenant-key` is readable by the site runtime,
  which unwraps it only through its key broker. Inbox, notices, mail store, subject-rights requests
  (account scope on `M_t`, `tenant-code.md` 4.2), restrictions, legal holds, feature switches and
  allowances are manage. Consequence: a site member's inbox is read on `M_t/account`, not on `S_t`
  (open question 10).
- **`site-commit` writes (F11).** It resolves the intent's session itself from `site_sessions` (the
  runtime passes the token hash), so rate limits key on real session rows; a compromised site runtime
  can still mint a site session row for any principal, so this binds intents to auditable rows, not
  to a person. Its record writes are confined to site-tagged object types by the row policy: it can
  never write a `publication`, a theme, or a `release` record (whose manifest carries the `index`
  template, CSP and third-party origins).
- **Journal provenance.** `events` and `journal` are opaque JSON (`migrations.rs:211-222`), so no
  grant confines what `site-commit` writes into them. The `writer` column, set by a trigger the
  site-commit role cannot bypass (it owns neither the table nor the trigger), lets every consumer
  that applies journal entries (replay, if any exists: not verified) refuse member, schema and
  platform-object ops from rows whose writer is `site-commit`.
- **Audit (F16).** Site roles append through `append_audit`, which computes the chain, so they cannot
  write a malformed chain value; rows carry `writer`, so a forged "owner confirmed enrolment" from the
  site plane is visibly site-written. Reviewers of R1 and R2 read only manage-written rows.

**Site writes commit in `site-commit`.** The site runtime holds no write on kernel state; it forwards
site-surface intents to `site-commit`, which runs the same backend with the full gate, admits only
site-surface operations from the site plane's identity, holds no credential table, no factor key and
no manage secret. The commit path already writes `members` and `schema` only when an op changes them
(`storage-postgres/src/lib.rs:2128-2148`), so the column grant on `tenant` needs no commit change; the
commit path's writes to segment and automation tables for site-tagged types (`lib.rs:2150-2245`) move
to the `worker` reading `segment_events` (work; which of them run synchronously today is not
verified).

What a compromised site plane can then do, by hop:

| Compromised | Can | Cannot |
|---|---|---|
| Site gateway | Call the site runtime as any visitor of any tenant in the cell, within the site gate | Reach the database or brokers with credentials (per-container secrets) |
| Site runtime | Mint **site** sessions for any principal of a tenant in its cell; read records of the cell; mark site codes spent; submit site-surface intents through `site-commit`; upload into and sign downloads for any tenant of the cell; append writer-stamped audit rows | Create an account or manage session, read or write a credential table, change roles, schema, host bindings, invitations or snapshots, write `serve/*`, enqueue anything but the three site job kinds, decrypt a factor secret |
| `site-commit` (third hop) | Write site-tagged records of any tenant in the cell, person-level settings and derived indexes (rebuildable from the journal), writer-stamped journal and event rows; enqueue site jobs | Write platform objects (`publication`, `release`, theme), `tenant.members`, `schema`, snapshots, credentials, manage documents, manage jobs; mute owner security notices |

The read row is a confidentiality residual: the site runtime can read every record of its cell.
Confining it with a row policy to site-tagged types is possible only if the runtime can serve site
views from that subset (not verified; the resident store may need the whole tenant). Derived indexes
written by `site-commit` can mislead manage views (a forged search entry) until rebuilt; they confer
no power. Phishing does not depend on this table at all: it rests on G1-G3; G6 is about server
compromise.

**Rollout between images (round 1 F15).** Surface tables are compiled. When a release moves a
contract toward `manage`, an old site image would still admit it during blue/green. Each backend
carries the `surface_epoch` it was built with; a migration that narrows `site` raises the required
epoch in the control database, and a site backend whose epoch is lower refuses every request until
replaced. Contracts move toward `site` only by explicit entries (decision 5) and need no such gate.

Release files are uploaded by presigned S3 PUT (signed by the manage AWS broker) with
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
  that serves every tenant can pass any tenant's context. Key brokers run **per cell**
  (`key-broker-<plane>-<cell>`) and refuse tenants outside their cell. Within a cell the site runtime
  legitimately serves every tenant, so separation of data keys against a compromised site runtime is
  per cell, not per tenant; it rests on IAM (which broker a cell's tasks can reach) and on the
  broker's cell check, not on KMS.
- **Signed file URLs**: CloudFront trusted key groups allow few keys per distribution (assumption to
  verify: on the order of 4 groups, 5 keys each), so one platform signing key signs for every tenant;
  per-tenant isolation of files rests on the signer's code (the site AWS broker, 4.5) and a
  CloudFront Function binding host label to key prefix, as for assets. Against a compromised site
  runtime this is per cell at best (4.5, broker residual).
- **Backups**: AWS Backup to a vault in a separate account with vault lock (`behaviour.jsonc:49`).

### 4.7 Staff and operators

- **Identity**: IAM Identity Center fed by an external IdP configured for passwordless FIDO2 with
  attestation enforced against an allow-list of authenticator models (AAGUIDs), the staff analogue of
  option (a) in 3.3. Identity Center's own directory is not used for staff: its MFA settings choose
  authenticator types, not attested models (assumption to verify), so it cannot refuse a synced or
  software authenticator. Whether a given IdP enforces AAGUID allow-lists with attestation is an
  assumption to verify per IdP.
- **Console** (`P`): the operator console (C-250) in `ops-<env>`, published only through Verified
  Access with the Identity Center trust provider and a device trust provider; no public login page.
  It verifies the signed identity header, acts through the `staff` surface of the control plane
  (3.4) over PrivateLink naming the operator, and, as the spec says (`boundary.jsonc:46`), requests a
  tenant grant before it reads tenant content and shows only what the grant allows.
  `STRATA_OPERATOR_TOKEN` becomes the short-lived per-operator credential C18. No impersonation
  (3.4).
- **AWS access and the device code (F4).** The Identity Center device-authorisation flow needs no
  lookalike: a tenant calls `sso-oidc` `RegisterClient` and `StartDeviceAuthorization` against the
  organisation's start URL and lures a staff member to approve a code at the genuine AWS page with
  their real security key; origin binding does not help. Whether the flow can be disabled
  organisation-wide is an assumption to verify; the design does not rely on it. Instead, an SCP
  **attached at the organisation root**, so that it governs every member account including
  `security`, `log-archive`, `dns`, `shared-services` and `ops-*` (round 2 F1: the round 1 draft
  covered only workload, content and ops accounts, which left exactly the accounts that own DNS,
  images and permission sets), denies all actions by Identity Center roles unless the request comes
  from the ops network:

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
  Production, `dns`, `shared-services` and `security` have no standing human assignments: elevation
  is just-in-time, approved by a second person, time-boxed. The management account has no
  permission-set assignment at all; SCPs never govern it, so its only human access is the root user
  of R4 (password plus a FIDO2 key registered to root, whose assertion is bound to AWS's sign-in
  origin and so is not usable from a lookalike page; the device-code flow does not issue root
  credentials).
- **Changes that own manage, defended a second time (round 2 F1).** The root SCP is the control
  against a phished device code. Because its condition logic is an assumption to verify, the four
  effects that would hand a tenant the manage plane are also each confined to a pipeline that one
  person cannot drive:

  | Effect | Who can do it | Mechanism |
  |---|---|---|
  | Change a record in a manage or site zone, the zones' DNSSEC, or the domain registration | Only the `dns-apply` role, assumed by CI from a protected ref of the infrastructure repository after a review by a second person; break-glass otherwise | SCP on `dns`: deny `route53:ChangeResourceRecordSets`, `route53:*DNSSEC*`, `route53:*KeySigningKey*` and `route53domains:*` to every principal but `dns-apply` and break-glass; registrar transfer lock; human permission sets in `dns` read-only; Route 53 change events alarm to `security` |
  | Obtain a certificate for a manage host | Only through a DNS change (above) | CAA to Amazon only; null MX on the manage domain so ACM email validation has no mailbox (3.6); CT monitoring as detection |
  | Put code into the manage plane | Only the `promote` role, assumed by CI from a protected ref after a second person's review (R7) | ECR repositories `promoted/*` in `shared-services` with tag immutability; repository policy allows `ecr:PutImage` only to `promote`; image signed in the pipeline (AWS Signer or Notation, key usable only by `promote`) and verified before `UpdateService`; task definitions pin digests from `promoted/*`; execution roles of platform tasks may pull only from `promoted/*`; human permission sets in `shared-services` have no ECR write, no `iam:PassRole`, no trust-policy edits |

  | Admit a model to the manage authenticator allow-list, or loosen an entry | Only through a reviewed change to `policy/manage-authenticators.json`, compiled into the manage image and promoted as above (3.7, R9) | No runtime path adds or loosens: the MDS job's blob can only downgrade AAGUIDs already listed, and the manage plane accepts it only with a valid FIDO signature and a non-decreasing serial |

  A phished device code on any member account then yields nothing usable (root SCP), and if the SCP
  logic were wrong, still no DNS change, certificate, image or allow-list entry in the manage plane
  without a second person.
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
| `gateway` (C-11) + `runtime` (C-10) | One ECS task definition, two containers on `localhost`, no task role; deployed as `site` and `manage` with different env and features (the site gateway from its own cargo invocation, `bff-kernel.md` 4.5); runtime alone as `site-commit`, and with only the worker as `worker` |
| `key-service` (C-21) | KMS behind the key brokers |
| `agent-gateway` (C-18) | Manage plane, `service` surface (3.4); never on `S_t` |
| `traffic-switch` (C-553) | Internal ALB listener, weighted target groups |
| `delivery-network` (C-17), `delivery-network-control` (C-557) | CloudFront; control interface is the CloudFront API called by the control plane |
| `cell`, `tenant-database`, `postgres-adapter` | RDS PostgreSQL per cell |
| `control-plane`, `control-database` | ECS service `control` (the `staff` surface, 3.4); separate RDS database |
| `file-store`, `tenant-replication` | S3 `usercontent` in `content-<env>` |
| `operator-console` (C-250) | ECS in `ops-<env>` behind Verified Access |
| `mail-dispatcher`, `mail-service` | SES through the AWS broker |
| `audit-log`, `platform-audit-store`, `telemetry-pipeline`, `backup-archive` | RDS + export to `log-archive`; OTel collector; AWS Backup vault |
| `image-registry`, `release-pipeline`, `release-controller` | ECR and CI roles in `shared-services` |

Work in `specc deploy` (`crates/spec-compiler/src/deploy.rs`): (1) the Kubernetes emitter must honour
`shareNetworkWith` as a sidecar in one pod (today separate pods, `deploy/kubernetes/edge/gateway.yaml`,
`tenant/runtime.yaml`); (2) instances, one unit deployed more than once with different env and
features: `"planes": { "site": { "units": ["runtime","gateway"], "env": { "STRATA_SURFACE": "site" },
"features": ["site-only"] }, "site-commit": { "units": ["runtime"], ... }, "worker": { ... }, "manage": { ... } }`,
where a plane's `features` apply to the gateway unit only, built in its own invocation because cargo
unifies features across one build (`bff-kernel.md` 4.5; `deploy/Containerfile`'s single build splits);
(3) emit security-group rules from the connection graph as JSON for Terraform. Organisation, domains,
SCPs and CloudFront stay hand-written Terraform, reviewed line by line.

## 5. Guarantees, evidence and work

"Rests on" names what must fail for the guarantee to fail.

| # | Guarantee | Rests on | Evidence today | Work |
|---|---|---|---|---|
| G1 | A tenant page cannot read, send or set a manage or account cookie | Browser SOP, `__Host-`, `SameSite=Strict`, distinct registrable domain | Cookie attributes hold (`routes.rs:335-345`) | `M_t` on `strata-manage.example`; two cookies (`tenant-code.md` 4.2) |
| G2 | No WebAuthn assertion for a manage credential can be produced, relayed or restored by a tenant; every manage credential is qualifying, and every manage request is served only in a session made by a credential that still qualifies | Browser rpId/origin rules; signature over `clientDataJSON`; attestation to an allow-listed hardware-bound model (A2); BE change refused on every manage assertion; per-request qualification check; hybrid proximity (A1); A3 for DNS. Every manage role requires qualification (owner decision 10, 3.3); no passkey provider's recovery is in the chain | rpId follows the origin host and origin is verified (`passkey.rs:8-10, 57-75`); registration unattested (`passkey.rs:322`, `webauthn-rs lib.rs:567`); today's discoverable sign-in refuses BE change (`lib.rs:1329`) but cannot find attested credentials, which are registered non-discoverable (`lib.rs:1182`, 3.7) | Attested registration and authentication APIs; identifier-first manage sign-in with decoys (3.7); `manage_passkeys` schema and per-request `standing` from stored AAGUID and root key id against the loaded allow-list (never `verify_attestation`); allow-list file, loader rules, MDS blob verification and status table (3.7); counter-regression disqualification; 404 on `/.well-known/webauthn` |
| G3 | No typed secret opens a manage session or passes manage step-up | Method policy per surface; manage sign-in reads only `manage_passkeys` | Not held: every method makes the same session (`signin/mod.rs:75-81`); step-up takes passwords (`stepup.rs:9-11`) | `SignInMethod::surfaces()`; only passkey lists `manage`; `second.rs` never upgrades |
| G4 | No tenant file or tenant code is served under the manage or staff domains; tenant data (records, and tenant UI definitions under `/apps/` for manage sessions, `site-as-data.md` 5.1) is drawn there only by the platform interpreter | `cf-manage` one origin; zone in `dns`; DNS pipeline; Config | Not held: files on the tenant host (`deliver.rs`) | `strata-files.example`; Config rule over `cf-manage` origins |
| G5 | OIDC codes and SAML responses reach only `M_t` | IdP exact redirect match; route absent from the site image | Not held (`oidc/mod.rs:194`, `saml/mod.rs:251`) | Derive from the manage binding |
| G6 | A compromised site plane cannot create an account or manage session, read a credential, change roles, schema, bindings, invitations or snapshots, write platform objects or served assets, enqueue manage jobs, mute owner notices, or decrypt a factor secret | Per-plane tables, column grants, row policies, writer triggers, execute-only functions, no task role, prefix-scoped brokers, `site-commit`, manage-only worker; residual R5; reads and uploads of its cell are a stated residual | Not held: one process, one key (`main.rs:27`), one `sessions` table, one `jobs` queue, unchecked restore (`lib.rs:4868-4935`) | 4.5; phase 3 (tables, grants, secrets, brokers, worker), `site-commit` in phase 4 |
| G7 | Staff have no credential a public page can capture or a device code can make usable in any member account | Attested FIDO2 at the IdP, Verified Access, root-attached network SCP; residuals R4, R6 | No staff realm (`boundary.jsonc:46` intent) | 4.7 |
| G8 | No long-lived AWS credential exists | SCPs, Identity Center, centralised root access | n/a | 4.1 |
| G9 | Service tokens and secrets never leave the container that needs them | Loopback, per-container secrets | Loopback holds (`backend/src/main.rs:328`); compose holds; Kubernetes output does not | Sidecar emission; split the three uses |
| G10 | Tenant code is never executed by the platform | NG-3; presigned upload; no parser | NG-3 recorded (`intent.jsonc:1352`) | Keep the release path bytes-only |
| G11 | Default site hosts are cross-site from each other, for browsers that carry the PSL entry | PSL | Not held outside development | PSL submission; stale browsers are the cookie-bombing residual (3.6) |
| G12 | Manage pages lose any opener, refuse framing, and ignore activation just after focus | COOP, `frame-ancestors`, activation delay | `frame-ancestors`, XFO hold (`routes.rs:2610, 2633`) | COOP/CORP on `M_t`; delay on confirmation buttons |
| G13 | Surface separation in the backend gate (`site`, `account`, `manage`, `service`, `staff`) | strata code | Not built | As `tenant-code.md` 4.2 and 3.4 here; defence in depth under G6 |
| G14 | No `service` caller (token, SCIM, agent) can produce a manage-only effect | Gate table for `service`; scope intersection | Not held: scopes are `action:*` over every object (`tokens.rs:13`) | 3.4 |
| G15 | Every manage credential was bound by Creation, In-person enrolment, Elevation of a qualifying credential, Replacement by a credential with standing `replace-only`, or a named step (R1-R3, R8) | Ceremony code; `manage_passkeys` written only by the manage plane | Not held: invitation sets a password (`invite.rs:11-15`) | 3.3 |
| G16 | No CloudFront behaviour in front of the ALBs caches a response the origin marks private, and only `/api/ui/parts/*` caches at all | `CachingDisabled`; one minimum-TTL-0 behaviour; Config rule | n/a | 4.4 |
| G17 | `staff` admits exactly the operations of 3.4, only from the control plane with a per-operator credential; no staff action yields a session for a person | Gate table for `staff`; network path from `ops` only | Not built | 3.4, 4.7 |
| G18 | A typed secret of a manage-capable account can do nothing a manage passkey has not confirmed | Account-scope restriction (3.3) in the gate | Not built; specified in `tenant-code.md` 4.2 ("Manage-capable accounts") | 3.3, `tenant-code.md` 4.2 |
| G19 | No DNS change, certificate, manage-plane image or allow-list addition without a second person, even with a staff role compromised | `dns` and `shared-services` SCPs, protected refs, signed promoted images | n/a | 4.7 |

Checks: the `tenant-isolation` Playwright project of `tenant-code.md` section 5, extended with (a) a
hostile release rendering a pixel-identical manage sign-in, asserting no passkey is offered and no
password field exists on a real `M_t` sign-in for a manage-capable account; (b) at manage
registration, an unattested authenticator, a synced passkey and one attesting a model off the
allow-list are refused; an assertion whose BE flips to set after registration is refused; for each
status class of the 3.7 table, with two owners of one tenant on the same model: a live session is
refused on its next manage request when the class cuts, each owner completes Replacement alone when
the class gives a window, no tenant reaches Recovery under a window class, and an attestation-key
compromise keeps rows registered before its date; an AAGUID removed while its root stays listed loses
standing; a row whose attestation certificate has expired keeps standing; a counter regression
disqualifies the row, revokes its sessions and notifies the owners; the allow-list loader refuses a
`blanket_allow` CA, an empty AAGUID set, a `software` key protection, a below-floor entry with no
reason and a lower version; an MDS blob with a bad signature or a lower serial is refused, and a
valid one never adds a model; all of it with the soft token under a test-only list (3.3 development
exception); (c) a forged `x-strata-host`
naming a manage host against the site plane; (d) a unit test that only the passkey method lists
`manage`; (e) a database test per role per row of the 4.5 table (for example: the site role fails to
insert into `manage_sessions` or `manage_jobs`; `site-commit` fails to update `snapshots`, to write a
`publication` record, to set `tenant.members`, to insert a `site_jobs` row of kind `mail`); the
`pg_tables` classification test; the kind-constant test; (f) two sessions fetching one shell and one
signed-in part through the real distribution; (g) an account session of a manage-capable account
refused on manage recovery codes, contacts, manage-session revocation and self-erasure; (h) a
restore of a snapshot whose `data` was altered in the database is refused; (i) manage sign-in start
for an unknown login, a site-only login and a manage login with one key returns the same shape
(four ids, stable across repeats, same status), and the finish step fails alike for a decoy and a
wrong key; (j) sole-owner recovery: a manage sign-in by the account cancels an open request, another
owner's manage session lists it and cancels it in one click, the contact-address path is refused when
the account has manage recovery codes, staff confirmation is refused before `eligible_at`, and the
completed credential is in probation; Creation without a second key or acknowledged codes refuses
`bind-domain` and publishing; (k) `enrol_in_person` registers a key under the target principal's
user handle, needs step-up, and its challenge refuses to finish from another session. AWS: Config rules for G4,
G8, G16, the content RCP, the root SCP's attachment, the `dns` and `shared-services` SCPs and ECR
repository policies; Access Analyzer for external access. Lean: the surface relation of
`tenant-code.md` section 5 gains the method dimension (`method x surface -> allowed`) and the
qualification dimension (`surface x qualifying -> allowed`: `manage` only when qualifying) in
`guarantees.md`.

## 6. Alternatives rejected

- **Detection, scanning, abuse reports, kill switch as the control.** Owner decision 3; any such
  control is "unlikely", not "impossible".
- **Keep passwords on manage, add TOTP.** TOTP is relayed in real time.
- **The BE flag as proof of device binding.** Self-reported, not fixed for life in the library, not
  exposed on the stored type (3.3).
- **Synced passkeys for every manage role** (option (b) of 3.3). Provider account recovery is typable.
- **Attested keys for power roles only, synced passkeys for the rest** (option (c) of 3.3). Rejected by
  owner decision 10: non-power manage access (desk edits, the member reads a role allows) would rest
  on the passkey provider's account recovery, which a tenant page can imitate.
- **Calling the invitation confirmation "impossible".** The confirmer is expecting an enrolment and
  cannot tell whose device it is; any relayed phrase or code can be relayed further. Stated as R1,
  avoidable by In-person enrolment.
- **Creation on the bare manage host.** Its only rpId cannot be used at `M_t`; a hand-off would need a
  bearer value in a URL (3.3).
- **Staff confirmations through `service`.** Would put enrolment power on the surface every token
  reaches; `staff` is separate (3.4).
- **An SCP only on workload accounts.** Leaves `dns`, `shared-services` and `security`, the accounts
  that own manage (4.7).
- **Edge trimming of oversize cookies.** Not possible once the edge rejects the request first;
  accepted as a residual (3.6).
- **Manage under the brand domain.** Same-site with marketing and SaaS subdomains.
- **One shared manage host with the tenant in the path.** Breaks per-tenant origin checks and
  host-only cookies; one rpId for every tenant.
- **Tenant slugs as manage labels.** A platform host named after a tenant's chosen word is a better
  phishing page than a lookalike (3.6).
- **mTLS client certificates for manage.** Enrolment and device management worse than passkeys.
- **Per-tenant AWS accounts.** Tenant bytes are inert; nothing for phishing, much cost.
- **Separate accounts for site and manage now.** Cross-account database access; phase 5.
- **Row-level security on one `identity_docs` and one `sessions` table.** Harder to audit than
  separate tables; row policies are kept for the four mixed tables only (4.5).
- **Gateway and runtime as separate ECS services** (separate task roles). Drops the loopback-only
  backend, putting the service token on the network; brokers give the same role separation.
- **Hash URLs for release assets.** Break relative references (`tenant-code.md` 4.13).
- **Client VPN for staff.** No per-request identity; Verified Access has it.
- **Rendering the shell at the edge.** Platform code at the edge with tenant data, no isolation gain.
- **Re-qualifying with `verify_attestation`.** Ignores the AAGUID set and checks expired chains at
  the current time (3.7).
- **One immediate cut for every MDS downgrade.** Sends every holder of a model, often every owner of
  a tenant, to staff recovery at once (3.7 status table).
- **Attested discoverable credentials (`resident-key-support`).** Unfinished upstream, few resident
  slots on keys (3.7).
- **A runtime-loaded signed allow-list artifact.** A second path into the manage plane as powerful as
  an image; the compiled file plus a downgrade-only MDS blob covers both speed and review (3.7).
- **A staff identity check for free self-created tenants** (email or phone verification). Ends at
  the mailbox the attacker may hold; no check is stated instead (3.7).

## 7. Cost and operations

Order-of-magnitude list prices as known at writing, not checked, per environment before traffic:

| Item | dev | stage/prod-shaped |
|---|---|---|
| ECS Fargate (site, site-commit, manage, worker, brokers per cell, control) | $100-160 | $330-600 |
| RDS PostgreSQL per cell | $50-80 | $350-700 |
| NAT gateways and interface endpoints | $80 | $230-300 |
| Internal ALBs (2) | $40 | $50-80 |
| CloudFront, WAF (5 web ACLs) | $30-60 | $70-170 + requests |
| Verified Access, admin workstations | $0-250 | $250-400 |
| GuardDuty, Security Hub, Config, CloudTrail data events | $30-80 | $100-300 |
| KMS, Secrets Manager, Route 53, domains, Signer | $15 | $30 |
| **Total** | **about $350-750 / month** | **about $1,400-2,600 / month** |

Plus eight registrable domains per set, PSL submissions, and legal review of PSL ownership.

Operational cost that matters more: Terraform for 4 shared accounts plus 2 per environment; three
images and six services per environment rolled out with the surface epoch; custom-domain
certificates at CloudFront scale; **qualifying authenticators**: two security keys for every manage
user, power or not (decision 10; about $50-120 per person, and support for
lost keys through the recovery ceremonies); the allow-list's two-person review for each added model, the daily MDS job, and replacement windows when a model is downgraded (3.7);
staff working from admin workstations rather than laptops for AWS; DNS changes and image promotion
only through two-person pipelines (slower incident response; break-glass is the escape, audited);
PSL listings are effectively permanent.

## 8. Phased plan

1. **Domains and the manage split.** Register domains (including `strata-assets.example`); submit PSL
   entries; `M_t` on `m-<label>.strata-manage.example` (decision 6: today's hosts become site hosts);
   manage passkey-only with attestation for every manage credential (decision 10), `manage_passkeys` schema and per-request standing, identifier-first sign-in with decoys, the allow-list file compiled into the manage image (reviewed through the protected branch until phase 2 adds `promote`) with its loader, the MDS parser and blob verification and the status table, Replacement, `enrol_in_person`, the sole-owner recovery state machine and Creation's second-key-or-codes requirement (3.7),
   `manage_passkeys`/`site_passkeys`, ceremonies of 3.3, account-scope restriction for manage-capable
   accounts, `service` and `staff` definitions of 3.4, OIDC/SAML to `M_t`, COOP and activation delay on
   `M_t`. Delivers G1-G3, G5, G12, G14, G15, G18 on any hosting. Development tenants re-created (R3).
2. **AWS organisation skeleton.** Accounts, SCPs attached at the root including the SSO-role network
   condition, `dns` and `shared-services` pipeline SCPs, IdP with attested FIDO2, admin workstations,
   member root credentials removed, management account without assignments, org CloudTrail, `dns`
   with DNSSEC, CAA, null MX and registrar lock, `promoted/*` ECR and signing, which from then on also carries the allow-list inside the manage image (G7 partly, G8, G19).
3. **Runtime on ECS.** VPC, internal ALBs, VPC origins, `cf-site` and `cf-manage` with the cache
   policies of 4.4 and WAF, `site`, `manage` and `worker` services with fail-closed `STRATA_SURFACE`,
   no task roles, per-container secrets, prefix-scoped brokers per cell, RDS per cell with the 4.5
   tables, grants, row policies, triggers and functions, split job queues, checked restore (G4 for
   manage, G6 except `site-commit`, G9, G16). `specc deploy` instances and sidecars.
4. **Content and `site-commit`.** `content-<env>`, presigned uploads, `cas/` and `serve/` layout,
   `strata-files.example`, malware protection; `site-commit` and the removal of kernel writes from the
   site role (G4 complete, G6 complete, G10).
5. **Staff plane and hardening.** Console behind Verified Access and the `staff` surface (G7
   complete, G17); just-in-time access; Config rules for every claim; `cf-assets` and the asset base
   move when decided; optionally a manage account; Device Bound Session Credentials for the manage
   cookie where supported.

## 9. Open questions

1. Closed (owner decision 10, 2026-11-28): option (a) of 3.3, attested device-bound keys from an
   allow-listed model for every manage credential; option (c) rejected.
2. Site-member sign-in: keep passwords and links for site members (proposed), or default site members
   to passkeys or OIDC too? Passwords stay phishable by any site on the internet, bounded to account
   scope.
3. Closed (round 3): R2's check is by tenant record (contract call-back, payment-processor match, or none for free self-created tenants, whose bound is the manage recovery code and the delay), 3.7.
4. Device trust provider for Verified Access (which MDM/EDR).
5. When should the asset base move to `strata-assets.example`: with phase 5, or when the first tenant
   enables code? The design needs no change either way.
6. Can the site runtime serve site views from records confined by a row policy to site-tagged types
   (4.5)? If not, the site runtime's read residual is the whole cell.
7. Final domain names and the non-production scheme.
8. Does anything other than TOTP and signing keys need the factor key on the site plane (blind-hash
   keys derived from tenant keys, `subject_keys.rs:10-12`)? Determines the key brokers' split.
9. Does any code path replay `journal` rows into `tenant.members` or `schema` (4.5, journal
   provenance)? Not verified; if one exists it must honour `writer`.
10. Is reading the inbox on `M_t/account` only acceptable for site members, or does the site need a
    read-only inbox view projected by the manage plane?
11. **Assumptions to verify** before the phase that needs them: CloudFront multi-tenant distributions
    with VPC origins, Functions and KeyValueStore on one distribution, and their quotas; minimum-TTL
    behaviour with `no-store` and `private`; per-distribution log field selection; oversize-header
    rejection before Functions; SNI/`Host` routing within one account; trusted key group limits;
    KeyValueStore size; RCP and VPC BPA coverage; GuardDuty Malware Protection for S3; ECS
    execution-role credentials not visible to containers; whether the Identity Center device flow can
    be disabled; the SSO-role SCP's condition logic and console `aws:SourceIp`; that Identity Center
    delegated administration needs no assignment in the management account; centralised root access
    for member accounts; ACM's validation mailboxes and CAA account binding; IdP enforcement of
    attested AAGUID allow-lists; which platform authenticators attest and appear in MDS as
    hardware-bound (TPM Windows Hello), and whether Windows Hello in virtual machines (Hyper-V or
    cloud vTPM) gets AIK certificates under the same root and AAGUID, whose keys a snapshot clones; if
    so, restrict TPM attestations by the AIK certificate's TPM manufacturer, or keep Windows Hello off
    the allow-list (its current state); browsers' consent prompt under `attestation: direct` and
    Safari and iOS with security keys over NFC; FIDO MDS3 status names and whether status reports can
    be applied per firmware version; which common security-key models are certified L2 or higher (if
    few are, the floor needs recorded L1 exceptions, 3.7); IdP SCIM clients' authentication
    options.

### Changes owed by companion documents

Items from rounds 1, 2 and C are done; the list is kept as the record of what each companion
changed. Round 3's three items are **done** (round C3): `guarantees.md` 3.3 surface row (and 4.3,
7 item 1), `tenant-code.md` 4.2 step 2, `seeding.md` 2.7 item 3.

- `guarantees.md` 3.3 surface row (line 266 at writing): "`qualifying` is recorded on the session from
  the credential that made it" becomes "standing is computed per request from the stored AAGUID and
  root key id of the session's credential against the loaded allow-list (`isolation-aws.md` 3.7)";
  the qualification dimension gains the `replace-only` value (`surface x standing -> allowed`, where
  `replace-only` admits only listing own passkeys, `enrol_replacement` and sign-out).
- `tenant-code.md` 4.2 sign-in flow: manage sign-in on `M_t` is identifier-first with decoy
  credential ids (`isolation-aws.md` 3.7); discoverable sign-in remains for `class: site` passkeys.
- `seeding.md` 2.7: the dev writer emits `AttestedPasskey` serde JSON with empty attestation data and
  null AAGUID and root key id (3.3 development exception).


`tenant-code.md` (contradictions 1-16 of review round 2; items this document owns are resolved here).
**Done** in round C: items 1-10 are applied in `tenant-code.md` 4.1, 4.2, 4.11, 4.13, T15, 7 step
4.4 and open question 2 (its review log, rows "C `isolation-aws.md` 9.1" to "9.10"); item 11 needed
no change.

1. 4.2 account scope: add the restriction for manage-capable accounts (3.3): only the consent click,
   own session list and revocation of site and account sessions, password and site factors; manage
   recovery codes, contacts, manage-session revocation, manage-passkey removal, own export and
   erasure need a manage session with step-up. The classification row "Own credentials ... own
   sessions list/revoke (every scope), own subject-rights requests" changes accordingly. Its sentence
   "the bound `isolation-aws.md` C3-C6 already accept" now refers to the restricted bound.
2. 4.2 and 7 step 1: `scope` and `class` stay logical fields; say they are stored as this document's
   tables (`manage_sessions` with `scope` for account and manage, `site_sessions`; `manage_passkeys`,
   `site_passkeys`), and that sign-in codes live in `site_codes`.
3. 4.2: "manage passkeys are enrolled only from a manage session or the confirmed invitation path of
   `isolation-aws.md` C7" becomes "only by a ceremony of `isolation-aws.md` 3.3".
4. 4.2: surfaces are `site`, `account`, `manage`, `service`, `staff`; the site plane admits `site`,
   the manage plane admits `account`, `manage` and `service` (as the 4.5 table), the control plane
   admits `staff`.
5. 4.11: "Support impersonation, if ever added, mints a manage session" becomes "no impersonation;
   staff act only through the `staff` surface of `isolation-aws.md` 3.4".
6. 4.1: the `M_t` example `fieldnotes.<manage domain>` becomes `m-<16 hex of SHA-256(tenant
   id)>.strata-manage.example`.
7. 4.1 and T15: cookie bombing for browsers without the PSL entry is an accepted availability
   residual, not enforced at the edge (3.6).
8. 4.13: path objects are `serve/<label>/r/<release>/<path>` and the edge derives the prefix from the
   host label, no KeyValueStore mapping (4.4).
9. 7 step 4.4: "people re-enrol on `M_t`" names the ceremony: development tenants are re-seeded
   (`seeding.md` 2.7); any other tenant's first owner re-enrols through Claim.
10. 9 open question 2 is closed: the manage domain is PSL-listed, `strata-ops.example` (`P`) is not,
    and `P` is cross-site from every `M_t` by being a different registrable domain.
11. 4.2 non-observability list already says edge logs drop the query; no change. C9 here now carries
    the custom-domain qualifier it asked for.

`seeding.md`: 2.7 dev manage passkeys are accepted (3.3, development exception); they are qualifying
only in `development` builds, since option (a) needs an attestation the published dev keys do not
carry. **Done** (`seeding.md` 2.7 item 3).

`site-as-data.md`: the reading of "platform code only" and "no tenant byte" it asked for is in G4 and
3.6; `/apps/*` is on the `cf-manage` allowlist (4.4); the `/api/ui/parts/*` cache behaviour is in 4.4.
Nothing further owed.

`bff-kernel.md`: `x-strata-host` (as `tenant-code.md` 4.1); the site gateway image is also built
without `account` routes (4.5). **Done** (`bff-kernel.md` 4.2, 4.3, 4.5, review log round C). Its own
section 11 items for this document (the site gateway's separate cargo invocation, the backend's
`x-strata-host` kind refusal) are applied in 4.5 and 4.9 (round C2).

`guarantees.md`: the qualification dimension and G17-G19. **Done** (`guarantees.md` 3.2, 3.3, 4.3,
review log round C; restated for option (a) in round C2).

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

Round 2, angle B (`isolation-aws-r2.md`). Library and code claims re-checked against `webauthn-rs`
0.6.2 in the cargo registry and the worktree before each resolution.

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Network SCP misses `dns`, `shared-services`, `security`, `log-archive`; management account ungoverned | blocker | Accepted. SCP attached at the root (4.1, 4.7); management account holds no assignment, root with FIDO2 only (R4); `dns`, `shared-services`, `security` production-equivalent; DNS, certificate and image effects confined to two-person pipelines with SCPs, registrar lock, null MX, CAA, `promoted/*` signed images (4.7 table, 3.6, G19). ACM CAA not bound to an account is stated; the DNS pipeline is the control |
| F2 | "Device-bound" self-asserted; BE not fixed for life; not exposed | blocker | Verified (`lib.rs:567, 684, 1142-1185, 1329`; `core.rs:878-888`; `interface.rs:56-75, 100-103`; core `interface.rs:756-762`). Options (a) attested every manage credential, (b) any passkey, (c) attested for power only, laid out with costs; recommend (a), (c) as the cheaper alternative; **owner decision** (3.3, OQ 1). G2 rewritten on attestation and per-session qualification; A2 restated |
| F3 | `site-commit` writes `snapshots`; restore unchecked | blocker | Verified (`lib.rs:4868-4935`). No site-plane write on `snapshots`/`schema_history`; restore recomputes the hash and shows the member/schema diff under step-up (4.5); check (h) |
| F4 | Shared opaque `jobs` queue | major | Verified. `site_jobs` with three kinds by row policy and fixed payload schemas; `manage_jobs` for everything else; one `worker` service on the manage role; site planes run no worker; owner security notices ignore preferences (4.5); mail sender identity tied to `manage_jobs` (3.6) |
| F5 | Document-kind list incomplete | major | Verified against the constants. Full list in 4.5 with citations and a kind-constant test; `key_docs` (subject keys insert-only, tenant key readable), increment-only quota function, subject-rights and notices manage |
| F6 | Account scope lets a phished password reach manage-adjacent effects | major | Accepted (`erasure.rs:432-450` verified). Account scope of manage-capable accounts limited (3.3); manage recovery codes separate (C5); G18; change owed by `tenant-code.md` 4.2 (section 9 list, item 1) |
| F7 | Creation on the bare host cannot yield an `M_t` credential | major | Accepted. Bare host draws a random tenant id and redirects; the ceremony runs on `M_t` itself with no secret in the URL; first completion wins an empty tenant (3.3) |
| F8 | Elevation gives power to non-qualifying credentials | major | Accepted. Qualification stored per credential and per session, checked per request; elevation without a qualifying credential becomes enrolment (3.3) |
| F9 | Staff confirmations forbidden by `service`; impersonation open | major | Accepted. `staff` surface on the control plane with exactly four operation groups (3.4, G17); impersonation removed, `tenant-code.md` 4.11 change owed |
| F10 | Broker S3 scope unspecified | major | Accepted. Per-plane broker IAM scopes, bucket policy on `serve/*` and `cas/*` (4.5); cell-wide upload/download residual stated |
| F11 | `site-commit` trusts asserted identity; can write platform objects | major | Accepted. Select on `site_sessions` to resolve sessions (bound stated); row policy on `records` to site-tagged types; journal `writer` trigger; hop table restated (4.5) |
| F12 | Residual accounting | major | Accepted. One table R1-R8 (3.5): R1's true bound (detection by the invitee) and In-person enrolment that avoids it; R4 management account; R7 source review; R8 third-party claims; A4 refers to all |
| F13 | Cookie bombing for stale-PSL browsers | minor | Accepted as an availability residual (3.6); `tenant-code.md` 4.1/T15 change owed |
| F14 | Evidence errors; grant table incomplete | minor | `lab.rs:670` replaced by `lib.rs:2128-2148`; every tenant and control table classified with a `pg_tables` test; `site_codes` replaces attempts; `k_attempt` placed; check (c) uses `x-strata-host`; OQ on BE removed |
| F15 | Key broker tenant check empty | minor | Brokers per cell; separation stated as per cell (4.6) |
| F16 | Site roles insert audit rows | minor | `append_audit` execute-only function computing the chain and stamping `writer` (4.5) |
| F17 | Source and CI credentials missing | minor | C17 row; R7; protected refs and promoted images (4.7) |
| Contradictions 1-16 with `tenant-code.md` | | | Owned here and resolved: 4 (C9 qualifier), 5 (`site_codes`, `k_attempt` placed), 6 (subject rights manage), 11 (task definitions set no static hosts), 12 (table-free layout chosen), 13 (stale SRI ask removed), 14 (check (c)), 15 (PSL decided). Decided here, text owed by `tenant-code.md` (section 9 list item in brackets): 1 [1], 2 [2], 3 [4], 7 [5], 8 [6], 9 [9], 10 [7], 12 [8], 15 [10], 16 [3] |

Round C2 (consistency pass after the owner's second batch of decisions, 2026-11-28).

| # | Finding | Severity | Resolution |
|---|---|---|---|
| C2-1 | Owner decision 10: manage credentials are option (a) | consistency | Applied: status line; A2 no longer names A2'; C2 row; 3.3 options table marks (a) decided and (b), (c) rejected with the reason; recommendation replaced by the decision; qualification paragraph restated (registration refuses non-qualifying authenticators, `qualifying: false` only after an allow-list removal or for dev rows outside development builds, per-request check); Invitation and Elevation rows; R8; G2; check (b); section 6 gains (c) as a rejected alternative; section 7 cost; phase 1; open question 1 closed. Residuals table re-read: R1-R7 unchanged, R8 loses the provider claim |
| C2-2 | 9.4 wording disagreed with the 4.5 table | consistency | Fixed: "the manage plane admits `account`, `manage` and `service`", site plane `site`, control plane `staff` |
| C2-3 | 3.6 cited a bundle refusal in `tenant-ui.js` for the `password` control | consistency | Fixed: a kernel refusal on `surface: manage` (`site-as-data.md` 5.1 rule 3) |
| C2-4 | Back-references to `tenant-code.md` changes that are now made | consistency | Fixed: 3.3 account scope, G18 evidence and work, 3.4 impersonation, 3.6 cookie bombing, 4.2 `m-` label, 4.4 item 2 layout now cite where `tenant-code.md` states them; section 9 lists for `tenant-code.md`, `bff-kernel.md`, `seeding.md` and `guarantees.md` marked done |
| C2-5 | `bff-kernel.md` 11 items for this document | consistency | Applied: 4.5 site row and 4.9 build the site gateway in its own cargo invocation (`plane-site`), plane features apply to the gateway unit only; 4.5 "Fail closed" adds the backend's refusal of an `x-strata-host` whose kind `STRATA_SURFACE` does not admit |

Round 3, angles A and B (`isolation-aws-r3.md`). Library citations re-opened in the cargo registry
(`webauthn-rs`, `-core`, `webauthn-attestation-ca`, `webauthn-authenticator-rs` 0.6.2) and the
worktree before each resolution.

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Allow-list removal is a cliff into staff recovery; no graded response; session flag undefined | major | Accepted. MDS status-to-action table (3.7): cut for remote compromise, UV bypass, revoked; attestation-key compromise disqualifies only rows registered after its date; physical compromise 30-day and retirement 90-day replacement windows with standing `replace-only`; Replacement ceremony (3.3). Standing computed per request from row facts; sessions store only the credential id. Check (b) covers two owners on one model under each class |
| F2 | `verify_attestation` ignores AAGUIDs and checks chains at now | major | Verified (`interface.rs:233-251`; core `interface.rs:355-366`; `core.rs:689-713`). Registration stores AAGUID, root key id (`get_kid`), format, time, MDS status; standing is a lookup of (AAGUID, root kid) in the loaded list; `verify_attestation` used only at registration to learn the matched CA. Tests: AAGUID removed under a kept root; expired certificate keeps standing |
| F3 | Nothing confines who changes the allow-list; no MDS parser | major | Verified (`Cargo.lock`: no `fido` or device-catalog crate). File `policy/manage-authenticators.json` compiled into the manage image, additions only by two-person review and `promote` (4.7 fourth row, R9, G19); MDS blob fetched by CI, verified by the manage plane against the compiled FIDO root, downgrade-only, serial non-decreasing; MDS parser and JWS verification as phase 1 work; phase 1 uses the protected-branch review until phase 2's pipeline |
| F4 | Sole-owner recovery has nothing to check; cannot be cancelled from manage; no second key | major | Verified (`recover.rs:7-11, 126-146, 303-317`). Creation incomplete until a second key or acknowledged codes (blocking banner, no domain binding or code publishing); contact path closed once codes exist; manage sign-in by the account cancels, other owners see and cancel; `manage_recovery_requests` state machine; staff check by record (contract, payment processor, or none); mailbox-only weakness and the no-recovery case for free tenants stated (3.7, R2). Open question 3 closed |
| F5 | Attested credentials are non-discoverable; sign-in must be identifier-first | major | Verified (`lib.rs:1182, 1251-1254, 1448-1450`; `core.rs:298-302`; `passkey.rs:14-15, 175`). Manage sign-in contract with `max(4, n)` ids padded by HMAC decoys, stable per login, same throttles and failure (3.7); `resident-key-support` rejected; G2 evidence updated; `tenant-code.md` 4.2 change listed as owed; check (i) |
| F6 | Browser attestation consent, Safari/NFC | minor | Registration page explains and maps the error (3.7); open question 11 |
| F7 | Formats and hints not enforced; `blanket_allow` from a file | minor | Verified (`lib.rs:1187-1199`; `webauthn-attestation-ca` `lib.rs:56-60, 92-104, 134`). Loader builds with `insert_device_der`, never deserialises a CA list, refuses `blanket_allow` and empty AAGUID sets; unit test in check (b) |
| F8 | Virtual TPMs may share Windows Hello's root and AAGUID | minor | Windows Hello kept off the allow-list until settled (3.3 option (a) row); open question 11 |
| F9 | MDS `keyProtection` is vendor-declared at L1 | minor | L2 floor in the loader; an L1 entry needs a recorded reason, and A2 then names that vendor's declaration |
| F10 | Counter regression unhandled | minor | Verified (`core.rs:215, 1186-1203`). Disqualifies the row, revokes its sessions, notifies owners (3.7); check (b) |
| F11 | In-person enrolment for another principal undefined | minor | Verified (`passkey.rs:314-326`). `enrol_in_person { principal }` contract (3.7); check (k) |
| F12 | Development rows' stored type | minor | Verified (`interface.rs:179-181, 308-310`; `softtoken.rs:213-243`). Serde `AttestedPasskey` with empty attestation, null AAGUID; soft-token tests under a test-only list (3.3); `seeding.md` 2.7 change listed as owed |
| Readiness | `manage_passkeys` schema, allow-list format, sign-in and in-person contracts, recovery state machine, phase ordering, tests | | Schema, artifact, loader, status table, contracts and state machine in 3.7; phase 1 ships the compiled list through protected-branch review, phase 2 adds `promote`; tests (b), (i), (j), (k) in section 5. Owed by companions: `guarantees.md` 3.3, `tenant-code.md` 4.2, `seeding.md` 2.7 (section 9 list) |

Round C3 (final consistency pass across the six documents, 2026-11-28).

| # | Finding | Severity | Resolution |
|---|---|---|---|
| C3-1 | `site-as-data.md` (a): `quota_add` counters not keyed by plane | consistency | Applied: 4.5 "Quota counters" row: the function prefixes the key with the calling role's plane, so the site runtime cannot spend the manage reserve |
| C3-2 | `site-as-data.md` (b), (c): preview code and preview session | consistency | Applied: C9 covers the preview code (`purpose: preview`, draft revision), C10 the preview session's site token; `site_codes` and `site_sessions` gain `purpose`; `site-commit` refuses a preview session |
| C3-3 | `tenant-code.md` 9 item 2: `site_codes` columns, `k_attempt`, `cf-manage` frame-src | consistency | Applied: 4.5 `site_codes` row uses `tenant-code.md` 4.2's field list; `k_attempt` paragraph states one key for every tenant, the issue- and redeem-time tenant checks being the control; `cf-manage` CSP adds `frame-src https://*.strata-widgets.example` once widgets ship |
| C3-4 | Round 3 items owed by companions | consistency | All three done (`guarantees.md` 3.3, `tenant-code.md` 4.2 step 2, `seeding.md` 2.7); list marked. G13 reference clarified ("3.4 here") |
