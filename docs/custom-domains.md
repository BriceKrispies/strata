# Custom domains: automatic onboarding, certificates, removal

Design note for WG-6329. The specification is the design; this note explains it and compares the
two edges the AWS deployment can use. The model is `domain-binding-flow` (behaviour.jsonc), the
rules are EDG-300..EDG-324 and THR-252, the decisions are D-9400 and D-9401, the open questions
are Q-5, Q-6 and Q-7.

What is specified, what is built, what is proved:

- Specified and simulated in Exegra: the binding lifecycle, its faults, and the claims below.
- Built: nothing of the pipeline. Today `crate::hosts::bind_origin` writes a host document for
  anyone who holds the service credential, and an AWS host means editing `STRATA_SITES`, pointing DNS
  by hand and adding the name to one certificate variable.
- Proved: the claims are checked on the abstract model only (`a-model-abstraction`). There is no
  implementation-level refinement yet; it is a task after the first adapter exists.

Statements about AWS products, quotas, prices and certificate-authority limits below come from
general knowledge, not from the current documentation. Each is marked **(check)**; they must be
checked against current AWS and issuer documentation before the edge is chosen (Q-7).

## 1. Principles

- Everything an end user or tenant sees is on a tenant domain. The only platform-owned names are
  the edge name tenants point at, the proof label, and, in one sign-in mode, the sign-in domain.
  None contains the product name (EDG-311).
- Binding is automatic and needs no human step unless the platform asks for one (EDG-303). A
  certificate per host, ordered and renewed by the control plane (EDG-304, EDG-305).
- Two ports are the cloud-agnostic seam: `DnsProof` (lookups) and `CertIssuer` (order, renew,
  revoke, status). AWS is one adapter pair. The edge is the third seam, an adapter of the
  deployment (section 6).
- The directory stays the authority. The gateway resolves tenants from it (TEN-1253), so removing a
  binding stops the host at the gateway first and at the edge second (EDG-308).

## 2. The lifecycle

States of `domain-binding-flow` (type `domain-binding-state`; one tick of the model is one day,
`a-domain-tick`):

| State | Meaning | Serves |
|---|---|---|
| free / removed | no binding | no |
| awaiting-approval | the platform requires an operator's approval (EDG-303) | no |
| proof-pending | token issued, 7 day window (EDG-301) | no |
| proof-failed | window passed; the owner may ask again | no |
| verified | proof found; CAA check next | no |
| caa-blocked | the CAA records name another issuer (EDG-304); operator alerted | no |
| issuing | order sent through `CertIssuer` | no |
| issue-backoff | the issuer refused (rate limit) or did not answer; retry later | no |
| activating | certificate held; edge not yet confirmed | no |
| active | certificate valid, edge confirmed, proof re-checked daily (EDG-307) | yes |
| renewing | 30 days left (one third of 90); still serves; order in progress | yes |
| expired | the certificate passed its last day; retries continue | no (unavailable) |
| removing | directory unbound; edge asked to drop the host until it confirms (EDG-308) | no |

Sequence for a new host:

1. The owner (session, fresh authentication, `domain-manage`) calls `bind-domain` with the host.
   The control plane checks the quota, the held-by-another-tenant rule and approval policy. The
   answer is the instruction: the proof label (`_<neutral-label>.<host>`), the token (shown once,
   its hash stored), the method (TXT, or CNAME to a name the platform controls), and what to point
   the host at (section 4).
2. The proof worker looks up the proof record through `DnsProof` on a schedule and on demand
   (`check-domain-binding`, rate limited). Found: verified.
3. The CAA records of the host and its parents are read. No issuer of the platform named: the
   binding sits in caa-blocked and an operator alert is raised. Permitted: an order goes to
   `CertIssuer`.
4. Issued: the certificate and key go to the issuer adapter's secret store (never a database,
   EDG-314); the edge is told to hold the host (`register-edge-domain`); on its confirmation the
   binding is active and the gateway directory lists it.
5. Daily: proof and target are looked up again. One failed lookup is a warning; three in a row
   remove the binding (EDG-252, EDG-307).
6. Renewal starts when one third of the lifetime remains. The alarm is raised at one sixth. At
   expiry the host stops being served; retries continue (EDG-305, EDG-306).

Removal (by the owner, by three failed lookups, or by an operator takedown) records the removal,
makes the gateway refuse the host, asks the edge to drop host, certificate and every copy stored
under the host, repeating the request until confirmed, then stops renewal and destroys the key.
A name that was removed needs fresh proof for any tenant, the same one included (EDG-253).

The ownership proof is checked by the control plane's worker, not by the caller. The gateway's
service credential cannot record a binding as verified or active (EDG-302); the existing route
`POST /internal/platform/hosts {bind}` is retired in the implementation tasks.

### Faults and claims simulated

Scenarios (all in `fault-model-operations`):

| Scenario | Fault | Shows |
|---|---|---|
| domain-onboarding | none | the happy path and renewal |
| domain-dns-not-propagated | scripted failed lookups | refused until the lookup finds the record |
| domain-dns-lookup-slow | proof-lookup-delayed (fm-dns-not-propagated) | a late answer delays, never skips |
| domain-proof-window-lapses | none | the window ends; the owner asks again |
| domain-proof-lost | none | three failed daily lookups remove the binding |
| domain-proof-blip | proof-record-deleted (fm-proof-record-removed) | one failed lookup does not |
| domain-renewal-rate-limited | none (issuer answers limited, failed) | backoff and renewal before the alarm |
| domain-issuer-answer-lost | issuer-first-answer-lost (fm-issuer-outage) | timeout and a second order |
| domain-certificate-expires | issuer-answers-lost (fm-certificate-expiry) | alarm at 14 days, unavailable at expiry |
| domain-edge-outage | edge-lost, edge-restored (fm-cdn-outage) | unavailable during the outage, resync after |
| domain-removal | edge-removal-lost (fm-purge-lost) | removal repeats until the edge confirms |
| domain-held-by-another-tenant | none | conflict; fresh proof after removal |
| domain-caa-forbids | none | no order against the CAA records |
| domain-needs-approval | none | nothing is accepted before approval |

Claims (state invariants unless stated; each has a negative that the model rejects):
`m-domain-no-serve-before-proof` (EDG-009), `m-domain-held-by-one-tenant` (EDG-009),
`m-domain-rebind-needs-proof` (EDG-253), `m-domain-no-order-against-caa` (EDG-254),
`m-domain-removal-stops-serving` (EDG-008), `m-domain-expired-certificate-not-served` (EDG-010),
`m-domain-certificate-renewed-or-alarm` (EDG-010), and the temporal claims
`m-domain-certificate-renews`, `m-domain-lost-proof-removes-binding`,
`m-domain-edge-resyncs-after-outage`.

Not modelled, and said so: the multi-instance behaviour of the proof worker (two workers looking
up one binding), the sign-in mode switch (a procedure, EDG-323, not a machine), the fall-through
of page renders to the origin in a CDN outage, and domain change (EDG-309), which is the
composition of two binding machines plus the primary flag. A tenant host has no second path to
the origin by design: if the edge is down, the host is unavailable.

## 3. Per-tenant limits and the operator gate

Quotas on contracts: `bind-domain` per tenant per day, `check-domain-binding` per tenant per hour,
`set-primary-domain` per tenant per day; hosts held per tenant by plan; orders per host per week;
and a platform-wide order budget below the issuer's limits (EDG-312).

Operator approval is a policy, off by default (Q-6). It is not needed by the proof (the proof shows
control of the name, not a legitimate use of it). It is worth turning on for trial and sandbox
tenants, where a look-alike name costs nothing. The machine puts the binding in awaiting-approval
before any proof or order, so an approved host is the only kind that reaches the issuer.

## 4. DNS the tenant publishes (EDG-310)

- Subdomain: `CNAME host -> <edge-name>`, the neutral edge name of the deployment.
- Apex: a CNAME is not allowed. The tenant uses ALIAS/ANAME at a DNS provider that has it, or
  A and AAAA records to the static addresses of the edge. The addresses are why the choice of edge
  matters (section 6). A registrar with neither cannot host an apex; the owner is told to use
  `www` and a redirect.
- Proof: `TXT _<proof-label>.host = <token>` or, where the tenant prefers one record type,
  `CNAME _<proof-label>.host -> <token>.<neutral-proof-zone>`. Both are looked up through
  `DnsProof`.
- The check that the host points at the platform accepts the edge name or the static addresses.

Because the tenant publishes names that belong to the platform, those names are neutral
(EDG-311), and the deployment refuses to start with a configured name that contains the product
name.

## 5. HSTS (THR-252)

`crates/bff/src/routes.rs:2727` sends `max-age=31536000; includeSubDomains` on every https host.
THR-252 now reads: every tenant host sends `max-age` only, no `includeSubDomains`, no `preload`,
unless the owner asks in writing; and the header is on every response. The platform makes no
difference between a name the tenant owns and a name the platform gave it. A tenant who owns
`example.com` and hosts the site at `www.example.com` must not have `includeSubDomains` applied to
`mail.example.com` by a platform it never told. The implementation task changes the header and adds
a test for the header on a tenant host, on a redirect and on an error page.

## 6. Edges compared

### 6.1 Option A: CloudFront multi-tenant distributions with ACM

One multi-tenant distribution (a template) with one distribution tenant per tenant host; ACM
issues and renews a certificate per tenant by DNS validation or by the tenant's pointing at the
distribution **(check: the product, its API and its limits are recent; confirm names, the quota on
tenants per distribution and per account, and whether DNS validation is automatic for hosts the
platform does not control)**. Origin: the gateway behind the load balancer.

- Quotas. Ordinary CloudFront distributions have an account quota of distributions and a quota of
  alternate domain names per distribution, and certificates must live in `us-east-1` (check).
  ACM has an account quota on certificates and on names per certificate (check). A design with one
  distribution per tenant, or many names on a few distributions, runs into these long before
  white-label scale; the multi-tenant product exists to remove them, and its own quotas are the
  unknown to check.
- Apex. CloudFront gives no static addresses to put in an A record (check whether a static-IP
  option now exists). An apex needs ALIAS/ANAME at the tenant's DNS provider. Route 53 alias works only
  for zones in Route 53. Tenants at a registrar with neither are left with `www` and a redirect.
- Cost drivers. Requests and data transfer out (the main cost), per-tenant or per-domain charges
  where the product has them (check), WAF if used, and the logs. ACM public certificates cost
  nothing when used with CloudFront.
- Portability. Low: the distribution API, ACM validation and the tenant model are AWS-only. The
  `CertIssuer` and edge registration become one AWS adapter; another cloud needs another edge
  adapter and another issuer adapter. Cache behaviour (EDG-001..007) would use CloudFront's surrogate
  keys and invalidation, which differ per CDN.
- Operations. Least: no fleet to patch, no ACME client, certificates renew without the platform's
  code. The control plane watches state through the API and raises the alarms of EDG-306.
- Strength: gives the CDN the specification already describes (edge copies, purge by key).

### 6.2 Option B: an ACME edge fleet behind a network load balancer or Global Accelerator

Caddy (or another proxy with ACME and an on-demand mode, such as Traefik or HAProxy with an ACME
controller; Envoy needs an outside controller) on a small autoscaled fleet in two or three zones.
An NLB with static elastic addresses per zone, or Global Accelerator for two anycast addresses,
gives the A and AAAA records tenants can use at an apex (check). Certificates are obtained on demand
only for hosts the control plane says are bound (Caddy's `ask` hook calls
`GET /internal/edge/ask?host=` which answers 200 only for verified, non-removing bindings), and kept
in shared storage (S3, DynamoDB or Redis) so every instance has them. The proxy sends requests on to
the gateway with the Host header unchanged.

The ACME adapter of `CertIssuer` is then the fleet's own: the control plane orders by writing the
host to the allow list and reads the state from the storage, or runs the ACME client itself and
distributes the certificate to the fleet.

- Quotas. None per domain in AWS. The limits are the issuer's: public authorities limit orders per
  account and per registered domain per week, failed validations per host per hour, and new
  accounts per address **(check Let's Encrypt, ZeroSSL and Google Trust Services limits and the
  option of more than one authority)**. Hosts under different registered domains seldom meet the
  per-domain limit; a platform-wide order budget protects the account limit (EDG-312). HTTP-01 or
  TLS-ALPN-01 validation works with no access to the tenant's DNS. Wildcards are not needed.
- Apex. Supported with the static addresses. This is the decisive difference: the owner of a bare
  `example.com` can bind it at any DNS provider.
- Cost drivers. Instances, the NLB hours and load-balancer capacity units, data transfer out
  (the same order as option A's), Global Accelerator's fixed and data transfer premium fees if used,
  a shared store. No per-certificate fee. The staff cost of running a fleet is not in the list but is real.
- Portability. High: Caddy, ACME, S3-compatible storage and a layer-4 balancer with fixed
  addresses exist on every cloud and on metal. The cloud-specific part is only the balancer and
  the storage adapter.
- Operations. Most: the fleet is the platform's to patch, scale and watch; certificate state lives
  in the platform's code, so the alarms of EDG-306 need the expiry date read from the store.
- No CDN: edge copies (EDG-001..007) are not provided by the fleet. A cache can be added in the
  proxy, or a CDN can sit between the fleet and the gateway, or later option A can be added
  as the second adapter for tenants that want a CDN.

### 6.3 Comparison

| | A: CloudFront multi-tenant + ACM | B: ACME fleet behind NLB/GA |
|---|---|---|
| Per-domain quotas | product's own, to check | none from AWS; issuer limits |
| Apex for a tenant at any DNS provider | no (ALIAS/ANAME needed) | yes (static addresses) |
| Cost driver | requests, transfer, per-tenant fees (check) | instances, balancer, transfer |
| Operations burden | low | high |
| Portability | AWS only | any cloud |
| CDN and purge (EDG-001..007) | included | not included |
| Certificate renewal | by AWS | by the platform; we alarm (EDG-306) |
| Failure surface | AWS regional/global CDN | our fleet and the issuer |

### 6.4 Recommendation

Make **option B the default adapter**, with option A as the second adapter behind the same
`CertIssuer` and edge-registration seams.

Reasons: a white-label product must accept an apex at any DNS provider, which only static
addresses give; it has no per-domain quota to hit; it is the same on another cloud, which the owner
requires; and the control plane that owns proof, CAA, ordering, alarms and removal is the same in
both. Costs we accept: a fleet to run, certificates whose renewal the platform now owns (this is why
the alarm and the expiry metric are rules), and no CDN until one is added.

If the first customers are subdomain-only and the owner values a managed CDN over portability,
option A first is reasonable; nothing in the specification changes except the adapter. The choice is
Q-7. Before it is made, check: CloudFront multi-tenant quotas, API and pricing; static addresses on
CloudFront; ACM quotas; the issuer limits; Global Accelerator and NLB fixed-address pricing; and the
lifetime of public certificates (the industry is moving to shorter lifetimes, so every constant
in the model, 90 / 60 / 76, is a parameter of the issuer, not a law).

## 7. Sign-in domain: two supported modes (D-9401)

The owner wants both options, chosen by configuration (EDG-320). They differ in the one place that
cannot change later without cost: the name the browser binds credentials to.

Configuration: `signin.mode` (`tenant-host` or `platform-domain`) and `signin.domain` per
deployment; a tenant setting `signin-mode` (type `signin-mode`) that applies when the deployment
allows a tenant to choose; the effective mode is a lookup per request on the tenant's setting with
the deployment default as fallback.

| | `tenant-host` | `platform-domain` |
|---|---|---|
| Passkey RP ID | the host the person is on (or its registrable parent, if chosen at first registration) | the neutral sign-in domain, one for every tenant |
| Passkey after a host change | lost unless the old host is kept or the browser supports related origins **(check)** | kept |
| Sign-in page address bar | the tenant's host | the neutral sign-in domain |
| `__Host-` cookies | session and flow cookies on the tenant host | flow cookies on the sign-in domain; the session cookie is still issued on the tenant host |
| IdP redirect URI | `https://<host>/federation/oidc/callback` per host the tenant signs in on | one fixed `https://<signin-domain>/federation/oidc/callback` for every tenant |
| SAML entity id and ACS | per host | one per tenant, on the sign-in domain, independent of host |
| What the tenant registers at its IdP | a URI per host (the control plane shows each, EDG-321) | one URI, once |
| Host change | new host: new cookies, passkeys, redirect URIs | host change is invisible to sign-in |
| White-label | complete | the neutral domain shows during sign-in |
| Phishing resistance | RP ID = site | RP ID shared across tenants: the credential picker lists credentials of several tenants' accounts, so the account label names the tenant |

How the platform-domain handoff works (EDG-322): the sign-in domain serves the sign-in pages and
the callbacks. The tenant is identified by a signed `tenant` value in the path or state, never by
an input. After sign-in it redirects the browser to the tenant host with a code used once, bound to
the browser that began the sign-in (a cookie on the sign-in domain), valid one minute. The tenant
host exchanges the code, sets its own `__Host-` cookie, and the sign-in domain keeps no session.
Everything else (API, `/ws`, assets, CSP, CORS) stays same-origin on the tenant host. The sign-in
domain serves no tenant content (EDG-322).

Switching an existing tenant (EDG-323), either direction:

1. Transition: both modes are accepted. The owner sees the exact values for the target mode: the
   passkey RP ID, and the callback URL to register at the IdP (tenant-host to platform-domain: one
   new URI; platform-domain to tenant-host: one per host).
2. The owner registers the new callback at the IdP. People sign in on the new mode and the platform
   prompts them to register a passkey for the new RP ID. Existing passkeys remain and keep working
   in the old mode.
3. The owner ends the transition. The old mode is refused; sessions end once; no credential and no
   IdP registration is deleted (they are the owner's, and unusable credentials are listed so people
   can remove them).

Passkeys and IdP registrations are bound to the domain and cannot be moved. The platform only
makes the move safe and visible. Mail links, redirect URIs and the SAML entity id derive from the
mode and the primary host in one place (EDG-324).

What changes in code: `signin/passkey.rs` takes the RP ID from the effective mode; `signin/oidc`
and SAML build callbacks from it; the gateway serves the sign-in domain as a second kind of host
(not in the tenant directory); `routes.rs` gets the code exchange route.

## 8. Implementation tasks

In Workgraph, tag `domains`, in dependency order:

1. WG-6354 retire the open host-bind route; binding records, states, registry (blocks everything below).
2. WG-6355 HSTS max-age only on tenant hosts (no dependency; can land first).
3. WG-6356 refuse to start with a product name in an edge, proof or sign-in name (no dependency).
4. WG-6357 DnsProof port and proof worker (after 1).
5. WG-6358 bind, check, set-primary, remove contracts, approval policy, quotas (after 1, 4).
6. WG-6359 CertIssuer port, ACME adapter, key custody (after 1, 4).
7. WG-6360 expiry monitoring, metrics, alarms (after 6).
8. WG-6361 ACME edge fleet on AWS, ask endpoint, activation and removal confirmation (after 3, 5, 6).
9. WG-6362 domain change, primary redirects, derived addresses (after 5, 8).
10. WG-6363 sign-in modes and switching procedure (after 1, 3).
11. WG-6364 CloudFront multi-tenant adapter (after 8; blocked on Q-7 and the AWS check).

How the simulation was run: scenarios that leave a host active run on until its certificate
expires because the model has no scripted renewal after the last step; the retry of an order is
bounded at 10 attempts so every scenario ends quiescent. The claims hold on every scripted trace,
and every negative (a seeded defect) violates its claim. Exegra reports them as inconclusive
under `--no-explore` because the other interleavings are not explored; run `evaluate` with the
explorer before treating a claim as verified.

## 9. Findings for the owner

- The existing bind route is open to anyone with the service credential and is to be retired.
- `fm-certificate-expiry` and `fm-cdn-outage` were `not-modelled`; both are now `exercised`
  (the fall-through of renders to the origin is still not modelled).
- The decisions D-9400 (binding, ports) and D-9401 (both sign-in modes) are recorded as decided
  on 2026-12-06 on the owner's instruction; Q-5 (default mode), Q-6 (approval policy) and
  Q-7 (edge) are open.
