# Release pipeline: from a commit to production

How a commit of Strata becomes a running production colour, and how it is undone. Cloud-agnostic,
with the AWS mapping beside each step. Task WG-6328; reviews WG-6316 (DevOps, B3, B4, B8) and WG-6315
(architecture, finding 3).

**Status.** This is a design. What is specified, what is modelled and what is built:

| Piece | Specification | Model (Exegra) | Built |
|---|---|---|---|
| Release pipeline, image registry, release controller, traffic switch, migration job | C-551, C-552, C-550, C-555 (existing) | `release-delivery-flow` (new), `release-promotion-flow`, `colour-switch-flow` | No. Images are built by hand with podman (`deploy/aws/README.md`) |
| Images by digest, the same digest in stage and production | REL-550, REL-551, D-550 | | No |
| Signature, bill of materials, vulnerability gate | THR-255, THR-256, THR-257 | `m-release-prod-image-signed-and-gated` | No |
| Gate before build, commit in the release record | REL-583, ASR-001 | `m-release-prod-image-traced` | Gate yes (`scripts/spec-gate.mjs`); in CI no |
| Previous image kept in the registry | REL-5850 (new) | `m-release-previous-image-kept`, `m-release-bad-deploy-switched-back` | No |
| Migration step in the release record, after verification; no switch after a failed step | REL-5851, REL-5855 (new) | `m-release-migration-after-verification`, `m-release-failed-migration-not-switched` | No: PostgreSQL tenants migrate in their first request |
| Deploy only from the environment's registry; a registry outage stops nothing | REL-5852, REL-5856 (new), DEP-009 | `m-release-unpublished-never-deployed`, `m-release-live-colour-serves-throughout` | No: ECS minimum healthy 0 |
| Reproducible, hermetic builds; no build-time download of trust material | REL-5853, REL-5857 (new) | | No: `deploy/Containerfile` downloads the RDS CA bundle |
| The gate in CI within its budget, two jobs | REL-5854 (new) | | `.github/workflows/gate.yml`, not enabled |
| Colour switch, canary, automatic switch back | REL-565..REL-577, OPS-327, D-554..D-556 | `colour-switch-flow`, `m-release-bad-deploy-switched-back` | No |
| The whole proposal as one decision | D-8650 (proposed, not accepted) | | |

The failure modes are `fm-registry-outage`, `fm-migration-step-fails` and `fm-health-check-fails` (new),
and `fm-bad-deploy`, which this model now exercises. All four are in `fault-model-operations`.

## The model in one paragraph

`release-delivery-flow` (specifications/behaviour.jsonc) follows one release. The release is built
from a commit (a build that names no commit is refused). The gate passes on that commit, and only
then are the images signed. They are published by digest and acknowledged by the registry of the
environment, and then promoted (the stage gate and the two approvals are `release-promotion-flow`).
The new colour starts beside the live one and is verified. Only then does the migration step run,
and the switch follows only once that step completes. A breached criterion switches traffic back,
from the image the previous release record names. Its defects are what the platform does today or
could easily do:

- a hotfix signed before its gate;
- a deployment that resolves a moved tag;
- stop-then-start, which is ECS minimum healthy 0;
- stopping the live colour before the new image can be pulled;
- starting a colour from an image the registry never acknowledged;
- the lazy migration;
- switching a failed colour;
- going ahead before the registry has acknowledged the keep mark on the previous image.

Each claim's negative seeds one of these defects, and the claim fails. The registry's retention rule
is modelled as the mechanism it is: it deletes any image without the keep mark. The previous image
survives because the release does not start its new colour until the keep mark is acknowledged.
The negative of `m-release-previous-image-kept` drops that acknowledgement (a registry fault) and
lets the release go ahead anyway, and the switch back then has nothing to return to.

All nine claims are `verified` by `exegra evaluate`, with the explorer covering every fault subset
of their scenarios. Validation reports 0 errors. Under `claims --no-explore` they show as
`inconclusive`, as every explored trace claim does there. No existing claim changed status.

## Stages

```
commit ──► gate ──► build ×2 ──► SBOM + scan ──► sign + attest ──► publish (stage registry)
  (PR, main)  (gate.json)  (digests equal)  (THR-256/257)   (THR-255)       (by digest)
                                                                           │
            ┌──────────────────────────────────────────────────────────────┘
            ▼
   stage: new colour ──► verify ──► migration step ──► switch ──► soak 24 h (hotfix 1 h)
            │
            ▼  two approvals (REL-560), freeze check (REL-563)
   promote: copy the same digest into the production registry, verify signature
            │
            ▼
   production: new colour beside the live one ──► verify against production dependencies
            ──► migration step (expand only) ──► canary ──► full switch ──► previous colour warm 24 h
            ──► criteria breached? switch back (OPS-327), deploys nothing (REL-568)
            ──► later, in a release of its own: the contracting phase (REL-574)
```

1. **Gate.** `node scripts/spec-gate.mjs --require-all` on every pull request and every commit of
   `integration` and `main` (REL-5854). Only a commit that passed is ever built for release (REL-583).
   The gate's run identifier and the hash of `gate.json` go into the release record.
2. **Build.** Both targets of `deploy/Containerfile` (`runtime`, `gateway`), from the commit, in a
   pinned build environment (see "Reproducible images"). The release job builds twice, on two runners,
   and fails when the digests differ (REL-5853). A debug or `development` feature build is never a
   release build.
3. **Bill of materials and scan.** An SPDX bill of materials is generated from each image, and the
   image is scanned against it. A finding of a blocked severity fails the release (THR-256, THR-257),
   and so does an RUSTSEC advisory, already reported by `cargo audit` in the gate. Waivers are
   entries in a file in the repository, each with an expiry, never a flag.
4. **Sign and attest.** Each digest is signed (cosign), and the bill of materials and the build
   provenance (SLSA v1: commit, workflow, runner, gate run) are attached as signed attestations. See
   "Signing" for the key.
5. **Publish.** The images go to the stage registry, by digest, and a release record is created
   (`create-release`, CT-224; until the release controller exists, a JSON file kept as a build
   artifact of the release workflow, listing digests, commit, gate run and signatures).
6. **Stage.** The new colour runs the same steps as production: start beside the live colour,
   verify, migration step, switch, soak (REL-558, REL-559). The migration rehearsal runs on
   production-shaped synthetic data (REL-555).
7. **Promote.** Two people who did not write the change approve (REL-560). Promotion copies the
   **same digest** into the registry of the production account. It never rebuilds or retags a mutable
   name (REL-551, D-550), and it checks the signature before and after the copy.
8. **Production.** Same steps as stage, plus the canary (REL-565) and the automatic switch back on
   the criteria of the release record (OPS-327). The previous colour stays warm for 24 hours
   (REL-569) and its image stays in the registry for as long as it is the previous release
   (REL-5850).

**Hotfix path.** A hotfix branches from the commit of the live release. It takes the same pipeline and
the same gate, a stage soak of at least one hour, and the same two approvals (REL-564, D-562). Only a
freeze that names it lets it through (REL-563). Two things in this design keep a hotfix from being
blocked by something outside its change. The build reads no third-party download (the CA bundle
below). The registry of production already holds the previous image, so rolling back the hotfix
needs no build. The model's `rlp-hotfix-signed-before-gate` scenario is the hotfix that asks for its
signature before its delayed gate result: the signature is refused and asked for again.

## Reproducible images

REL-5853 requires two builds of one commit to give the same digests. REL-5857 forbids the build to
read anything the commit does not pin by hash.

- **Base images by digest.** `FROM rust:1.96.0-alpine3.23@sha256:...`, `node:24.15.0-alpine3.23@sha256:...`,
  `alpine:3.23.5@sha256:...`. A scheduled job proposes digest bumps as pull requests, which also
  covers REL-552 (rebuild within 7 days of a base fix).
- **Packages by version.** `apk add` with exact versions (`musl-dev=...`). `cargo install
  cargo-chef --locked --version` (already pinned). `cargo build --locked`, `npm ci` (already).
- **No timestamps or paths in outputs.** `SOURCE_DATE_EPOCH` set to the commit time, and the
  builder's timestamp rewrite (`buildah --timestamp` / BuildKit `rewrite-timestamp=true`).
  `RUSTFLAGS=--remap-path-prefix=/src=.`, and `CARGO_INCREMENTAL=0` (already).
- **No downloads in the build.** No `ADD <url>` and no `curl` in any stage. The only network reads
  are the package registries the lock files pin by hash (crates.io via Cargo.lock checksums, npm via
  package-lock integrity, apk by pinned version on a pinned base). A build in a network sandbox
  after a fetch step is the eventual check.
- **The check.** The release workflow builds on two runners and compares the digests, and a
  difference fails the release with both digests named. This is the evidence REL-5853 asks for.

## The CA bundle

**Problem.** `deploy/Containerfile` downloads
`https://truststore.pki.rds.amazonaws.com/global/global-bundle.pem` at build time with
`ADD --checksum`. When Amazon republishes the bundle, the checksum fails and every build fails,
hotfixes included. That is a build that depends on a third party's file staying byte-identical.

**Fix (two parts).**

1. **Vendor the bundle.** Store it in the repository as `deploy/trust/aws-rds-global-bundle.pem`,
   with a `deploy/trust/README.md` stating its source URL, its fetch date and its SHA-256. The
   Containerfile then does `COPY deploy/trust/aws-rds-global-bundle.pem /opt/strata/rds-ca.pem`. The
   build is hermetic again, and the trust anchor changes only by a reviewed commit, which is right
   for trust material.
2. **An update job.** `.github/workflows/trust-bundle.yml` runs weekly. It fetches the bundle and,
   when it differs, opens a pull request that changes the file and lists the certificates added and
   removed (subject, expiry). It never pushes to a protected branch. Amazon publishes a new CA well
   before its servers use it, so a weekly job with review leaves the window open.

**Runtime override.** `STRATA_PG_CA_FILE` already names the file. A deployment can mount a different
bundle (from the secret store or a config map) at that path without a rebuild: the break-glass route
when a CA changes faster than a release. On Kubernetes or another provider the same variable points at
that provider's bundle, and `deploy/trust/` holds one file per provider that is used.

## Registry and tag policy

- **One registry per environment account** (D-553): stage and production are separate accounts, so
  each has its own registry. CI pushes only to stage. Production's registry receives images only by
  promotion.
- **Digests are the identity.** Every release record and deployment descriptor names
  `repository@sha256:...` (REL-550). Tags are labels for people and are never deployed.
- **Immutable tags.** The registry refuses to overwrite or move a tag (ECR `IMMUTABLE`; Harbor,
  Artifact Registry and GHCR offer the same or enforce it through policy). The tags are
  `git-<commit>` and `release-<release id>`. There is no `latest` and no environment tag such as
  `prod`, because that would be a moving pointer and therefore mutable.
- **Retention never selects a protected image** (REL-5850). The registry's rule expires only untagged
  manifests and `git-*` candidates older than 30 days. The release controller adds `release-<id>` at
  promotion and removes that tag only from a release that is neither live nor previous, which makes
  it eligible for expiry. No rule counts images or measures age on a `release-*` image.
- **Pull path.** Tasks pull from the registry of their own account through private endpoints (ECR VPC
  endpoints), not through the internet. A registry outage then only blocks *starting* a task. Running
  tasks do not depend on the registry. With the live colour never stopped before the new one is
  verified (REL-5856, DEP-009), the outage delays the release and takes nothing down
  (`rlp-registry-outage`, `m-release-live-colour-serves-throughout`).
- **An image that the pipeline did not publish** is reported, never deployed. Push rights in
  production belong to the promotion role only. In stage, a person who pushes still cannot get the
  image deployed, because deployments name the digests of the record and verify signatures
  (`rlp-foreign-image`).

## Signing

- **Tool.** cosign (Sigstore). It works with every OCI registry, so the choice is not tied to a cloud.
- **Key.** Two options; the owner chooses (open question 2):
  - *Keyless* (Fulcio certificate bound to the CI workflow identity, entry in the Rekor transparency
    log). No key to guard. But the public Rekor log records the repository name and every image
    digest, which a private repository may not want.
  - *A key in the cloud key service* (`cosign sign --key awskms://...`; `gcpkms://`, `azurekms://` and
    `hashivault://` are the same command with a different key). Private. The pipeline's identity may
    sign, and only the deploy step may read the public key.
- **Verification at deployment** (THR-255). Kubernetes: an admission policy (Sigstore
  policy-controller or Kyverno) that admits only images signed by the pipeline identity, with a
  provenance attestation naming this repository. ECS has no admission hook, so verification is a step
  of the deploy job, run with the only role allowed to register a task definition in production:
  `cosign verify` and `cosign verify-attestation` on each digest before the task definition is
  registered. ECR's own signing features can be added later. They are not needed for the guarantee.

## Environments and promotion

The specification has **two cloud environments**, stage and production, and the local stack (D-551,
D-552, REL-584: no environment per branch). The "dev" of the task is the local stack and the CI job,
which runs the whole gate, conformance suites included, on an ephemeral runner. A persistent cloud
"dev" environment would reverse D-552 (open question 1).

| From → to | What moves | Gate | Who |
|---|---|---|---|
| commit → candidate | nothing is deployed | gate passes (REL-583, REL-5854) | CI |
| candidate → stage | signed digests, release record | build ×2 equal, scan clean, signed | CI with the stage-publish role |
| stage → production | the same digests, copied | stage gates recorded (REL-557, REL-558), soak (REL-559 / REL-564), two approvals (REL-560), no freeze (REL-563) | the `production` CI environment, with required reviewers |

## Deployment: circuit breaker now, colour switch next

**The constraint that shapes it.** D-PERF-1: a process takes a tenant by rotating its generation nonce
on its first batch, lazily and unconditionally. Two processes serving writes for one tenant fence
each other on every batch. That is safe, since each commit is refused rather than lost, but it
amounts to an outage for that tenant, and the `WriterFenced` alarm fires. Two consequences for the
release design:

- A green colour must not serve writes before the switch, so "verify against production dependencies"
  has to mean health, configuration and read-only checks plus synthetic tenants, not live tenant
  writes.
- The canary of REL-565 ("at most 5 percent of public requests") cannot be a share of requests. A
  tenant whose requests reach both colours thrashes. The canary has to be **a share of tenants**,
  each tenant routed wholly to one colour. That needs the traffic switch to route by host (the
  tenant comes from the host, D15), and the lease handoff and cell directory (RM-16) for a clean
  takeover. This is a proposed change to REL-565 (open question 3).

**Now (stopgap, labelled as such).** One task, as `deploy/aws` has it, and therefore stop-then-start:
`m-release-live-colour-serves-throughout` is violated by design here, the same way its negative
`defect-stop-before-start` violates it. The order of steps still follows the model:

1. *Verify before anything changes.* Run the new task definition (new digests) as a one-off ECS task
   in production's network with production configuration, in a check mode that validates every
   setting and dependency (WG-6325's "report every configuration problem at once") and exits. It
   serves no traffic and takes no tenant. Its success is the verification the migration step waits
   for (REL-5851).
2. *Migration step.* A one-off task of the **new** image runs the expanding migration over every
   tenant, in waves (OPS-323), and reports each tenant's outcome. It runs only for an expand-only
   change that the previous image can read (WG-6315 finding 3: a per-step "readable by" marker).
   Otherwise the release record says roll-forward-only (REL-575) and a snapshot is taken first.
3. *Service update* to the new digests. The ECS circuit breaker with rollback (WG-6325) returns to the
   previous task definition, still in the registry by REL-5850, when the new task does not become
   healthy.
4. *Remove the lazy migration.* A tenant whose layout is behind the binary is refused with an alarm,
   never migrated inside a request. The migration step is the only migrator.

**Next (the design).** Two colours with a traffic switch (D-556).

- *AWS:* two target groups behind the ALB listener and weighted forwarding; ECS blue/green
  deployment (the native strategy or CodeDeploy), with the release controller as the one caller.
- *Kubernetes:* two Deployments with a Gateway API `HTTPRoute` whose backends are weighted, or a
  Service selector flip.

Automatic switch back is driven by the criteria in the release record: ALB 5xx share, p99 latency,
synthetic probes. On AWS those are CloudWatch alarms that the release controller watches (and that
ECS deployment alarms can also watch); elsewhere they are Prometheus rules. The switch back only
moves weights and deploys nothing (REL-568).

## Migrations as an explicit step

The step is the same whatever the storage decision (D-8300 SQLite file per tenant, or the deployed
PostgreSQL schema per tenant): a command of the **new** image, `strata-backend migrate-fleet
--phase expand --release <id>`. It runs as a migration job after verification and before the switch.
It works in waves with the failure limit of D-700, records each tenant's outcome, and is resumable.
The contracting phase is a later release of its own (REL-574, OPS-324).

**Where the storage decision matters.**

| | PostgreSQL schema per tenant (deployed) | SQLite file per tenant (D-8300) |
|---|---|---|
| Runner | a one-off task with the database URL; migrate-fleet must be ported to PostgreSQL (today SQLite only) | runs on each cell host against its local files, one job per cell |
| Snapshot before a roll-forward-only step | whole RDS instance snapshot | per-tenant Litestream generation |
| Undo of a failed step | expand-only steps leave the previous image readable; otherwise restore | same, per tenant |
| Lazy migration today | yes, in the first request (storage-postgres/src/lib.rs) | migrate-fleet exists; also migrates at open |

The pipeline itself (its stages, the release record and the step's position) does not change with
the decision.

## Secrets

- **CI holds no long-lived cloud key.** GitHub's OIDC token is exchanged for a role in each account,
  scoped by repository, branch and CI environment:
  - `stage-publish`: push to stage's registry, sign with the stage key;
  - `prod-promote`: copy into production's registry, register task definitions, update the service.
    Only the `production` CI environment can assume it, and that environment has required reviewers.
  The same pattern exists on GCP (Workload Identity Federation) and Azure (federated credentials).
- **Runtime secrets** come from the environment's secret store at task start, through the
  component's own identity (Secrets Manager plus the execution role today; External Secrets or the
  CSI driver on Kubernetes; Vault anywhere). They never appear in an image, a release record
  (REL-553) or the CI logs. The release record names the secret, never its value.
- **Terraform state** goes in an encrypted, locked remote backend (WG-6316 B10). It holds generated
  secrets today.
- **Rotation** of the factor key uses `STRATA_FACTOR_KEY_PREVIOUS`, which the application already
  supports. The database password moves to IAM authentication or a rotation that the next colour
  picks up (WG-6316 B10).

## CI

`.github/workflows/gate.yml` runs the gate. **It is not enabled.** Every job checks the repository
variable `STRATA_CI_ENABLED`, so the file does nothing until the owner sets it.

- **What runs:** exactly `node scripts/spec-gate.mjs --require-all`, the same gate the Workgraph stack
  runs, with `CARGO_BUILD_JOBS=2` and `RUST_TEST_THREADS=2`.
- **Budget:** the gate enforces its own 300 s wall-time budget (`fullBudgetSeconds`) and the 90 s cap
  per binary. CI does not relax either.
  - "Warm" means the build products exist. Caches restore `target/gate`, the cargo registry and
    `lean/.lake`. On a cache miss, a "Warm the build" step compiles the test binaries, specc and the
    Lean library *before* the timed gate, and prints its own time.
  - The budget was measured on the owner's machine. A hosted runner with fewer or slower cores can
    fail it, and that failure is the gate telling the truth about the runner. Choose a larger hosted
    runner or a self-hosted one (`STRATA_GATE_RUNNER`), rather than raising the budget (open
    question 4).
- **Exegra:** the gate needs Exegra beside the checkout (`EXEGRA_HOME=../exegra`). The workflow
  checks out `BriceKrispies/exegra` at a pinned ref (`STRATA_EXEGRA_REF`). It builds Exegra's two
  generated WebAssembly modules once per pin, in its own cached job, and registers this checkout's
  specification as project `strata`. Where the pin lives, and whether Exegra publishes a built
  artifact instead, is open question 5.
- **Release, promote, trust bundle:** `release.yml` (build ×2, compare, SBOM, scan, sign, publish to
  stage), `promote.yml` (manual, `production` environment, copy and verify), and `trust-bundle.yml`
  (weekly CA bundle check). All are guarded the same way. They depend on the implementation tasks
  (vendored bundle, pinned bases, registries, roles), and their headers say which.

## AWS mapping and what is portable

| Concern | Portable form | AWS |
|---|---|---|
| CI | any runner that runs `spec-gate.mjs` | GitHub Actions (or CodeBuild) |
| Registry | OCI registry with immutable tags | ECR per account, `IMMUTABLE`, lifecycle on untagged and `git-*` only, VPC endpoints |
| Signing | cosign | cosign with `awskms://` (or keyless) |
| Verification at deploy | admission policy | a verify step owned by the deploy role |
| Promotion | copy by digest (`crane copy`, `oras cp`) | the same, or ECR cross-account replication filtered to `release-*` |
| Traffic switch | weighted routes | ALB listener with two target groups; ECS blue/green |
| Switch-back criteria | Prometheus rules | CloudWatch alarms |
| Secrets | secret store and workload identity | Secrets Manager, execution role, OIDC roles |
| Migration job | one-off container of the new image | ECS `run-task` of the new task definition |

## Open questions for the owner

1. "dev → staging → prod": the specification has stage and production only (D-552, REL-584). Keep
   that, with CI and the local stack as "dev"? Or reverse D-552 for a persistent dev account?
2. Signing key: keyless, which puts the repository name and digests in the public Rekor log, or a KMS
   key?
3. The canary of REL-565 as a share of tenants rather than of requests, because of D-PERF-1? This
   changes a requirement.
4. CI runner for the gate: larger hosted runner or self-hosted, so that the 300 s warm budget holds
   off the owner's machine?
5. Exegra in CI: pin a commit of the private `main` (needs a read token) or of the public snapshot
   branch? Or have Exegra publish a built CLI artifact per version?
6. Merge target for CI triggers: `integration` and `main` both, or `integration` only?
7. The storage decision (D-8300 vs PostgreSQL) changes only the migration runner and the snapshot
   mechanism. Which one should the first migration-step implementation target?
