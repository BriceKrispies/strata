# Runtime configuration and rotation without stopping the system

Design for WG-6326. The specification is the design. This note explains it, maps it to code
changes, and maps it to AWS and Kubernetes. Specified in `specifications/` (decisions D-RCF-1,
D-RCF-2 and D-RCF-3; requirements RCF-001 to RCF-016; open questions Q-RCF-1 to Q-RCF-5; component
`configuration-source` (C-560); fault model `fault-model-rotation`; behaviours `rcf-*-flow`; model
claims `m-rcf-*`). The decisions are proposed for owner review. Nothing here is built yet.

## Where we are

From the reviews WG-6315, WG-6316 and WG-6317, and from reading the code:

- Every setting is an environment variable read once at start (RUN-1387,
  `crates/backend/src/main.rs`). On AWS, Secrets Manager values are injected as environment
  variables when the ECS task starts (`deploy/aws/ecs.tf`, `runtime_secrets`). Changing a secret
  means replacing the task. With `desired_count = 1` that is an outage for every tenant.
- Identity providers come from the file named by `STRATA_OIDC_CONFIG` (and `STRATA_SAML_CONFIG`),
  read once by `Federation::from_file` (`crates/backend/src/signin/oidc/config.rs`). Each client
  secret is an environment variable that the entry names in `client_secret_env`. The file uses
  `deny_unknown_fields` and has no `kind`, so the provider kinds of D-8218 (FED-2645 to FED-2676)
  stop the process at start. Adding Okta for a tenant needs a new file, a new environment variable
  and a restart. On AWS there is no route other than baking the file into the image.
- Keys and metadata are cached per tenant and provider id. Pending sign-ins are kept in the store
  and record only the provider id (`signin/oidc/mod.rs`). If an operator repoints a provider id to
  another issuer, an in-flight callback is redeemed at the new issuer's token endpoint and fails
  with a generic refusal.
- Identity links are keyed by tenant, provider id and `sub` (`signin/federated.rs`, `tie`). The
  issuer is not part of the key, although FED-2649 says it should be.
- Token signing keys are per tenant, sealed in the tenant's documents (`service/keys.rs`).
  `rotate` makes the new key active at once, and the retired key keeps verifying for
  `TOKEN_TTL_MS` plus one second (TOK-008). A relying party that cached the key set before the
  rotation refuses the first tokens of the new key until it refetches.
- Sealed values carry a key id. `STRATA_FACTOR_KEY_PREVIOUS` lets earlier factor keys keep opening
  what they sealed (`sealing.rs`). Nothing re-wraps old values, nothing tracks when a key is no
  longer used, and Terraform has no variable for the previous key. The key service is in-process
  (`KeyService`, `subject_keys.rs`). Tenant data key rotation (SEC-251) is not built (WG-5249).
- The PostgreSQL pool (`crates/storage-postgres/src/pool.rs`) holds one URL, password included,
  for the life of the process. There is no database password rotation.

## The design

### 1. Reloadable configuration (D-RCF-1)

**Two kinds of setting.**

| Kind | Settings | Source | Changed by |
|---|---|---|---|
| Start-only | listen address, storage adapter, `STRATA_DEV`, data directories, the location of the configuration source | environment (RUN-1387) | a new release or a restart |
| Reloadable | database credentials, the sealing key ring, service and operator tokens, SMTP credential, identity provider entries of every tenant and their client secrets, session and sign-in lifetimes for new sessions, limits, second-factor realms | the configuration source | writing a new revision to the source |

**The configuration source** is one port (`ConfigSource`) with three adapters:

- **Mounted directory.** A directory of files: one configuration document plus one file per
  secret. This is how Kubernetes mounts Secrets and ConfigMaps, how the Secrets Store CSI driver
  presents AWS Secrets Manager on EKS, how compose bind-mounts files locally, and how an ECS
  sidecar can write them. The adapter needs no cloud library (RCF-015).
- **AWS Secrets Manager.** Reads secrets by name and version stage, and polls `VersionId`.
- **AWS SSM Parameter Store.** Reads non-secret settings by path, and polls parameter versions.

Whether the backend ever carries the AWS adapters is Q-RCF-4. Mounted files keep the backend free
of cloud SDKs (today there are zero `aws-*` crates).

**References, not variables.** A configuration document names secrets by reference, for example
`{"secret": "idp/acme/okta-client-secret"}`, optionally with a version. `client_secret_env` is
replaced by `client_secret` holding a reference. RUN-1387 keeps its list for start-only settings.

**Detecting a change.** The mounted-directory adapter watches the directory. Kubernetes swaps a
`..data` symlink atomically, so a whole revision appears in one step. The store adapters poll
version ids on an interval (a reloadable setting itself), and an operator can request a reload.
A process never reads the source on a request path.

**Validating.** A candidate revision is read as one consistent set and validated whole:

- the schema, with unknown fields refused;
- ranges and lengths, using the same rules as today's start-up refusals;
- every secret reference resolves;
- key ring rules: the active key is held and not retired, and no key that is in use is removed;
- no start-only setting changed.

**Applying.** A valid candidate replaces the applied snapshot with one atomic pointer swap
(`Arc<Snapshot>` behind an `ArcSwap` or a `RwLock<Arc<_>>`). A request takes the snapshot at its
start and uses it to the end (RCF-001, `m-rcf-request-one-snapshot`), so one request never pairs a
new key id with an old key.

**A bad reload.** An invalid candidate is refused whole and the last good snapshot stays in force
(RCF-002, `m-rcf-bad-reload-keeps-last-good`). The process raises the alarm
`config.reload.refused` with the revision, the source and the reason, never a secret value
(RCF-003, `m-rcf-bad-reload-alarms`). It tries again only when the source changes, so there is no
retry loop. A configuration that names a secret not yet written counts as invalid, so rotation
jobs write the secret first and the configuration second, and remove in the opposite order.
Start-up with an invalid configuration still refuses to start, because there is no last good
configuration to keep.

**Convergence.** Each process reports the revision it has applied and when it applied it (on the
health endpoint and as a metric). The platform reports whether every process has applied a given
revision (RCF-014). Every rotation step that retires something waits for this.

### 2. Rotation: introduce, switch, retire (D-RCF-2)

Every routine rotation has three phases. **Introduce:** the new item is accepted everywhere it is
checked. **Switch:** new work uses it. **Retire:** the old item is removed only when nothing it
produced is still in use and every process has converged. Inside that window no request is
refused because of the rotation (RCF-004, `m-rcf-no-refusal-in-overlap`, one claim over every
kind). A compromised key is the exception: it is cut at once (TOK-251).

| Kind | Introduce | Switch | Retire when | Model |
|---|---|---|---|---|
| Token signing key (per tenant) | publish in the key set, verify only | sign with it, no sooner than the longest key-set cache lifetime after publishing (RCF-007) | the longest token lifetime plus clock skew has passed since it last signed (TOK-008) | `rcf-signing-flow` |
| Database credential | set a new password on the database user that is not in use (users `a` and `b` alternate) and make it current in the secret | processes reload; pools open new connections with it; open connections drain at their idle time or lifetime | at the next rotation, which starts only when every process uses the current credential (RCF-008) | `rcf-db-flow` |
| Sealing key: process key ring, tenant data keys | add to the ring; it opens | it seals, once every process holds it; a background job re-wraps old values and counts what is left under each key id | that count is zero and every process seals under a later key (RCF-005, RCF-006); a replaced data key version stays available for opening backups until they expire (RCF-016) | `rcf-keyring-flow` |
| Identity provider client secret | create the new secret at the provider while the old one stays valid | write it to the source; processes reload and redeem codes with it | every process uses the new one; then revoke the old one at the provider (RCF-013) | `rcf-idp-flow` |
| Inbound webhook secret | as INT-3265: both secrets verify | the sender switches; outbound deliveries carry both signatures (INT-3292) | after 24 hours | `rcf-webhook-flow` |
| Service token, operator token | the backend accepts `{current, previous}` | the gateway presents the new one | every gateway has converged | (covered by D-RCF-2; not separately modelled) |

The data key's active key id is read inside the write transaction from the tenant's own data, so
every writer of a tenant switches at the same commit. The process key ring lives in the
configuration source, so for that ring convergence is what makes activation and retirement safe.

Okta keeps two client secrets of an application active at once. Keycloak keeps a rotated secret
valid for a set time under its client secret rotation policy. Both are general knowledge and need
checking against the real Okta org and Keycloak version. A provider that can hold only one secret
leaves a window in which its sign-ins fail (Q-RCF-3).

### 3. Identity providers at runtime (D-RCF-3)

External identity providers (Okta in production, Keycloak locally) are separate services. Their
entries are per-tenant reloadable configuration, and their client secrets are references into the
source. Adding, changing or removing an entry needs no restart and no image build (RCF-010).

- **Caches** of discovery documents and key sets are keyed by tenant, provider id *and issuer*,
  so a changed issuer never uses the old issuer's cache.
- **Sign-ins in progress.** A pending sign-in records the provider id, issuer and client id it
  started under. At the callback the current entry is used:
  - if the entry was removed, or its issuer or client id changed, the code is not redeemed and the
    person is asked to start again (RCF-009, `m-rcf-idp-signin-against-current-entry`);
  - any other change (client secret, scopes, domains, label) does not disturb the sign-in;
  - applying entries never loses the pending sign-ins of other providers
    (`m-rcf-idp-change-keeps-signins`).
- **Removing a provider** takes it off the sign-in page and leaves the sessions it established to
  expire as usual. Every session records the provider and issuer it came through, and an operator
  can end every session of one provider at once (RCF-012). Whether removal should end sessions
  automatically is Q-RCF-2.
- **The identity key includes the issuer.** A link is found by tenant, issuer and subject, never by
  the local provider id (RCF-011, FED-2649, `m-rcf-identity-keyed-by-issuer`). The provider id
  becomes a label. Without this, repointing provider id `corp` from Keycloak to Okta lets an Okta
  subject that happens to equal a Keycloak subject reach the Keycloak user's principal: the model
  shows this with the defect `defect-rcf-idp-link-by-label-a`. Existing links get the issuer of
  their provider when the change is deployed. Moving people from Keycloak to Okta is an explicit
  relink: by verified email (FED-257) or by an operator import of old-to-new subject pairs, with
  `create_on_first_sign_in` off during the move.
- Who may edit a tenant's entries (the operator only, or also the tenant owner through
  `configure-realm` writing to the control directory as a second source) is Q-RCF-1. The port
  admits both.

## What the models show

Every claim was evaluated with exploration of the other runs of its scenarios. All nine are
verified and non-vacuous, and each seeded defect violates its claim. Scenario outcomes:

| Scenario | Fault injected | Outcome |
|---|---|---|
| `rcf-bad-reload` | an invalid revision arrives while a request is in flight | refused with an alarm, revision 1 kept, the request is served under 1, revision 3 then applies |
| `rcf-dangling-reference` | the configuration names a secret before the secret exists | refused with an alarm, the next revision applies |
| `rcf-reload-mid-request` | a valid revision lands mid-request | the request finishes under the revision it started with |
| `rcf-sk-rotation` | a token of the old key arrives after the switch | accepted. The expired token is refused (correctly). Defects "sign on publish" and "drop previous at activation" each refuse a valid token |
| `rcf-db-rotation` | a process that has not reloaded opens a connection | connects as the old user. Defect "change the password in place" refuses it |
| `rcf-db-double-rotation` | a second rotation is asked for before reload | deferred until the process converges. Defect "rotate unconverged" refuses the late process |
| `rcf-key-rotation` | a process that has not reloaded opens a value | activation is deferred until both processes hold the key, the value opens, the backlog of 4 is re-wrapped, key 1 retires. Defect "activate early" makes the value unreadable |
| `rcf-key-retire-late-process` | a late process seals under the old key | retirement is deferred, then the value is re-wrapped and the key retires. Defect "retire unchecked" seals under a retired key |
| `rcf-idp-added-during-signin` | Okta entry added while a Keycloak sign-in is in progress | both sign-ins complete. Defect "reload drops pending" fails the Keycloak one |
| `rcf-idp-secret-rotation` | revocation of the old client secret asked for early | deferred, the callback is redeemed with the old secret, then the new one is used. Defect "revoke early" fails the callback |
| `rcf-idp-repointed` | provider id repointed Keycloak to Okta mid sign-in | the old callback asks to start again. The new Okta subject `u1` gets a new principal, not the Keycloak `u1`'s. Defects "stale entry" and "key by label" violate their claims |
| `rcf-idp-removed` | provider removed mid sign-in | the callback asks to start again |
| `rcf-wh-rotation` | a delivery under the old secret after rotation | accepted during the 24 hours, refused after. Defect "drop previous" refuses it |

What the models do not cover: real time (key-set cache lifetime and token lifetime are steps in
order, not durations); more than one process for the reload and signing models; a process that
crashes during a re-wrap; SAML (its signing certificate rotation follows the same rule as a
provider's key set, FED-004); the service and operator token sets.

## Mapping to code changes

Ordered by dependency. Each line is a Workgraph task (see WG-6326).

1. **Configuration source port and snapshot.** A new crate (or a module of `backend`), with
   `ConfigSource`, `Snapshot`, a validator that collects every start-up refusal of `main.rs` into
   one function, the atomic swap, the request pin, the alarm and the revision report. Adapter:
   mounted directory. `main.rs` reads start-only settings from the environment as today and
   everything else through the snapshot. The gateway (`crates/bff/src/main.rs`) uses the same port
   for its service token and limits.
2. **Federation from the snapshot.** `Federation` is built from snapshot entries, with
   `client_secret` as a reference. The provider file accepts `kind` (default `oidc`),
   `subject_claim`, `email_verification` and `token_endpoint_auth_method` (WG-5337, WG-5428), and
   still refuses unknown fields, now as a refused reload. Caches are keyed by issuer. The pending
   sign-in records issuer and client id. The callback asks the person to start again when they
   changed.
3. **Identity key with issuer.** A store migration adds the issuer to `federated_identities`, back-filled from
   the provider entries at deploy. Lookup by (tenant, issuer, subject). New federated principals
   get opaque ids instead of a digest of the provider label. Operator relink import.
4. **Sessions record provider and issuer**, plus an operator contract to end the sessions of one
   provider.
5. **Signing key publish-ahead.** `service/keys.rs` gains a `Published` state. `rotate` publishes
   and schedules activation after the key-set cache lifetime. A job retires the old key when its
   tokens have expired.
6. **Database credential rotation.** The pool takes its credential from the snapshot, keeps a
   generation, and closes old-generation connections as they come back. Two users and the
   rotation job (Terraform: Secrets Manager rotation with the alternating-users strategy;
   Kubernetes: a CronJob or External Secrets with a generator). The convergence gate is checked
   before rotating.
7. **Sealing key ring and re-wrap.** The factor key becomes a key ring in the source
   (`{active, keys}`), replacing `STRATA_FACTOR_KEY` and `STRATA_FACTOR_KEY_PREVIOUS`. A re-wrap job per
   tenant moves values to the active key id and records the count left per key id. Retirement is
   gated on count zero and convergence. Tenant data key rotation (SEC-251, WG-5249) uses the same
   job.
8. **IdP client secret rotation runbook and job.** Create at the provider, write to the source,
   wait for convergence, revoke at the provider.
9. **Deploy: AWS.** See below.
10. **Deploy: Kubernetes.** See below.

Generated code was not regenerated in this design change, so the specification's semantic hash in
the generated files is stale until `scripts/regenerate.mjs` runs. That belongs to the first
implementation task.

## AWS mapping (first deployment)

- **Configuration document and IdP entries.** SSM Parameter Store (one parameter per tenant's
  entries, or one document), or a Secrets Manager secret when the entries are sensitive.
- **Secrets.** Secrets Manager, one secret per item: `db/app` (a JSON value with `user` and
  `password`), `keys/factor-ring`, `idp/<tenant>/<provider>`, `tokens/service`, `tokens/operator`,
  `smtp`.
- **Delivery to the process: mounted files (preferred, Q-RCF-4).** On ECS Fargate there is no
  native secret volume, so a small sidecar in the task (AWS's Secrets Manager agent, or a few
  lines that poll and write files atomically) writes them to a shared in-memory volume, and the
  backend uses the mounted-directory adapter. On EKS the Secrets Store CSI driver with the AWS
  provider mounts them, with rotation reconciliation on. The alternative is the Secrets Manager
  and SSM adapters in the backend, which adds the AWS SDK.
- **IAM.** The task role (not the execution role) gets `secretsmanager:GetSecretValue` and
  `ssm:GetParameter*` on the `strata/<environment>/*` prefix, so a new IdP secret needs no
  Terraform change to the policy. The execution role keeps only the start-only secrets, if any.
- **Database rotation.** RDS with two users and Secrets Manager rotation using the
  alternating-users Lambda. Do not use RDS-managed master passwords for the application user. The
  rotation schedule must be longer than the convergence bound (poll interval plus pool connection
  lifetime).
- **Alarms.** A metric filter on `config.reload.refused` and on revision divergence between tasks,
  with an SNS action (WG-6316 B7 notes that no alarm has an action today).
- **What is AWS-specific:** only the adapters, the sidecar and Terraform. The backend reads
  files.

## Kubernetes mapping

- The configuration document is a ConfigMap and the secrets are Secrets, both mounted as volumes
  (not as environment variables, which do not update). External Secrets Operator or the Secrets
  Store CSI driver can fill them from AWS, Vault or GCP. The kubelet refreshes mounted volumes
  with an atomic symlink swap. The refresh delay (kubelet sync period plus cache TTL) is part of
  the convergence bound.
- `subPath` mounts do not update. The manifests must mount whole directories.
- Database rotation: a CronJob running the alternating-users rotation, or the External Secrets
  password generator plus a job that sets the password on the inactive user.
- The generated manifests in `deploy/kubernetes` are not deployable today (WG-6316). The runtime
  pod needs the config volume and the secrets volume added.

## Locally

Compose bind-mounts `deploy/config/` into the container as the mounted directory. Keycloak stays
a separate service (`deploy/compose.local-idp.yaml`), and its entry is a file in that directory.
Editing the file changes the provider without restarting the backend.

## Open questions for the owner

Q-RCF-1 who owns IdP entries, Q-RCF-2 whether removing a provider ends its sessions, Q-RCF-3
providers that cannot hold two client secrets, Q-RCF-4 files or SDK on AWS, Q-RCF-5 how long a
replaced data key version is kept.
