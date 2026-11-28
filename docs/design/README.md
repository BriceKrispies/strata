# Design documents: site as data and tenant code

Six proposals for letting tenants shape their whole site, first as data and then with their own code,
without letting a tenant reach platform or manage credentials. Each one went through three
adversarial review rounds and consistency passes C, C2 and C3. C3 applied every change the documents
still owed each other. Nothing in them is built.

## The documents

- **[site-as-data.md](site-as-data.md)** (ST-27): site definition, composition, theme and contrast,
  the route table and grammar, budgets and the reply cache, rule sets, preview and publish.
- **[tenant-code.md](tenant-code.md)** (ST-28): tenant JS and CSS, releases, the CDN seam, surfaces,
  sign-in hand-off, cookies, host kinds, cutover.
- **[isolation-aws.md](isolation-aws.md)** (ST-32): why tenants cannot phish manage credentials.
  Covers credentials, attested passkeys and their ceremonies, AWS accounts, domains, CloudFront,
  database roles, the staff plane, residuals R1-R8.
- **[bff-kernel.md](bff-kernel.md)** (ST-31): the pure gateway kernel, generated edge table, backend
  headers, per-plane builds.
- **[seeding.md](seeding.md)** (ST-29): seed format and tool, the shared install module, dev accounts,
  provisioning claims.
- **[guarantees.md](guarantees.md)** (ST-30): what is proved, tested or only reviewable, link levels,
  disclosure channels, the contrast theorem.

## Owner decisions (2026-11-28)

The owner decided 13 points in two batches; `tenant-code.md` section 8 lists them all.

- **Publishing (1, 2, 7)**: step-up, audit, owner notice and rollback on every publish, with an
  optional two-owner rule; `index` templates allowed; third-party origins declared in the release
  diff.
- **Phishing (3, 10)**: handled by architecture, not detection; every manage credential is an
  attested, device-bound key.
- **Sessions and hosts (4-6)**: site cookie `Lax`, manage `Strict`; contracts default to `manage`;
  today's host becomes the site host.
- **Runtime and assets (8, 9)**: two runtime modes; releases served from `S_t`, with a CDN seam.
- **Engineering (11-13)**: edge security in `crates/gateway-kernel`; a 40% manage budget reserve plus
  a reply cache; a 90-day rule-set window.

## Pending owner decisions

- Accept D-8703, the D2 site-reply changes, and `version`/`updated_at` as a permanent channel
  (`guarantees.md` Q2).
- The decision 5 deviation: own subject-rights requests happen on `M_t` (`tenant-code.md` Q7).
- Seeds publishing without step-up while `provisioning` (`seeding.md` Q11, `tenant-code.md` Q8).
- D24 superseding D15 (`bff-kernel.md` Q5).
- "Proven (model)" as a public label, and whether D2 covers budget refusals (`guarantees.md` Q4,
  Q10).

## Defects in today's code

- **ST-33**: every visitor gets the whole interface definition (`site-as-data.md` 1.2 D1).
- **ST-34**: the BFF reads request bodies before its guards (`bff-kernel.md` 2.9 item 1).
- Other `site-as-data.md` D-items (1.2) and `bff-kernel.md` 2.9 items 2-7, including checks enforced
  only by the BFF and rate limits bypassed by rotating IPv6.
- Fail-open backend gates (`tenant-code.md` section 2).
- Provisioning checks and then acts (`seeding.md` 1.5).
- Non-interference of reads is false of the kernel today, and a URL check accepts protocol-relative
  URLs (`guarantees.md`).

## Suggested build order

1. Present-day fixes: `site-as-data.md` 8.3 step 1, `bff-kernel.md` step 1, `seeding.md` step 1.
2. `bff-kernel.md` steps 0-6.
3. Backend host resolution: `bff-kernel.md` step 7 (= `tenant-code.md` step 1b), then
   `tenant-code.md` step 1.
4. Surfaces: `tenant-code.md` steps 2-3, then `site-as-data.md` 8.3 step 2.
5. The manage split: `isolation-aws.md` phase 1 together with `tenant-code.md` steps 4-5 and
   `seeding.md` step 2.
6. `site-as-data.md` 8.3 steps 3-7, and `seeding.md` steps 3-8.
7. `bff-kernel.md` steps 8-10, then `isolation-aws.md` phases 2-4.
8. `tenant-code.md` steps 6-11, then `isolation-aws.md` phase 5.

The proofs (`guarantees.md` section 7) run alongside these steps.
