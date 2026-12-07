# Storage cells, tenant moves, and per-tenant backup and restore

This note explains the storage design that WG-6331 put into the specification. The
specification is the authority. This note gives the reasoning and points to the entities. The
work it leads to is tracked in Workgraph as the WG-6331 implementation tasks; this note is not a
status record.

What the owner asked for (2026-12-06):

- Each tenant is a SQLite file by default (D-8300).
- PostgreSQL can be swapped in at will, and the swap can be tested locally so it is known to work.
- Deployment is AWS first but cloud-agnostic, with Kubernetes as a target too.

## What "swap at will" means

There are two operations. Both run while the system serves (D-8309).

1. **A whole deployment, or one cell, runs on either backend by configuration.** The backend is
   part of a cell's configuration. A new cell starts empty with the backend it names. A cell that
   holds tenants is never converted in place: its tenants are moved out first, and changing the
   backend of a non-empty cell is refused (DEP-014).
2. **One tenant changes backend by moving** to a cell of the other kind (D-8302).

Switching an existing deployment from SQLite to PostgreSQL therefore means:

1. Add PostgreSQL cells.
2. Move the tenants cell by cell, each move verified by hash.
3. Retire the empty SQLite cells.

Switching back is the same in reverse. A fresh deployment that wants PostgreSQL everywhere just
configures every cell as PostgreSQL.

"Known to work" means three things:

- The storage conformance suite and the tenant-export cases pass on both adapters in the routine
  gate. A gate run where either adapter's suite is ignored or skipped fails (STO-022). Today the
  PostgreSQL suite is `#[ignore]`d (`crates/storage-postgres/tests/postgres.rs`).
- The local harness (WG-6332) starts PostgreSQL for those runs.
- The harness includes a round trip of one tenant SQLite -> PostgreSQL -> SQLite, with equal
  canonical hashes at every step (STO-023).

## Cells and the tenant directory

A **cell** is a process with storage of its own that serves a subset of the tenants (component
`cell`, record `rec-cell`):

- A SQLite cell has a block volume holding one SQLite file per tenant.
- A PostgreSQL cell has a PostgreSQL server of its own. Each tenant is in a schema or database
  there.

The **control directory** is on PostgreSQL and shared by every cell (D-8301; this answers Q-1).
DynamoDB was rejected because it would be the one AWS-only dependency. The directory's
operations are plain SQL: a conditional change of a tenant's cell and generation, and the wake
index ordered by time.

The directory lists every cell (STO-021) with:

- its backend kind (`storage-backend`: `sqlite` or `postgresql`);
- its region and zone;
- its state (`cell-state`: open, draining, closed);
- its capacity in tenants and in bytes;
- the tenant it is dedicated to, if any (STO-016).

For each tenant the directory records a **placement** (`rec-placement`): the cell, the
`location` of the tenant's storage in that cell, and the writer `generation` the cell holds.

- The location is the file path relative to the volume, or the database and schema.
- It is recorded when the tenant is placed, and changes only by a move or a restore.
- No adapter computes a location from the tenant id (STO-024).

This replaces today's code:

- `Placement::place(&TenantId)` derives the location from the id.
- `tenant_directory` has no cell, location or generation column.

The gateway routes each request to the tenant's cell, whichever backend it uses (STO-007).

A tenant is placed in, or moved into, a cell only while that cell is open, in the tenant's
primary region, and has capacity for it (STO-021).

## Tenant export format

There is one backend-neutral format (D-8310, proposed; manifest record
`rec-tenant-export-manifest`). It is written and read only through the store contract, never as
a database dump, so it carries no feature of one backend (STO-012).

| Part | Holds |
|---|---|
| Manifest | format version, layout version of the source, kernel version, tenant, profile, source backend and cell, writer generation, `from-position` and `journal-position`, canonical state hash, hash over the content hashes of every part |
| State | schema, members, counters, records and schema history, as canonical JSON (the bytes the hash is computed over) |
| Journal | entries after `from-position` up to `journal-position`. A catch-up batch is an export of the tail |
| Events | the event log with per-tenant sequence and outbox positions, so the outbox order survives (STO-023) |
| Files | a manifest of the tenant's files by content hash. Bytes are copied only when the target store lacks them |
| Keys | the tenant data key and the subject keys, wrapped by the key service, never in clear |

There are two profiles:

- **owner**: the archive a tenant owner downloads (D-701). It leaves out every credential,
  session, challenge and grant (D-6200, TEN-1200).
- **transfer**: what a move, a restore extraction and a logical backup use. It is complete, so a
  moved tenant keeps its passkeys, sessions and federated links.
  - It never leaves the platform.
  - It is encrypted under the tenant data key.
  - Only the control plane reads it.

The owner profile cannot be used for moves: an owner archive deliberately drops credentials, so
a tenant moved through one would have every user signed out and every passkey lost.

An import refuses:

- a format version or layout version it does not know (the hook for WG-6333's versioning
  design);
- a manifest whose part hashes do not match.

**What the local harness needs from this (WG-6332).** One API on both adapters:

- `export(tenant, profile, from_position) -> archive`
- `import(archive) -> state hash`

Both go through `Store` and not SQL. With that API the harness can run:

- SQLite -> PostgreSQL -> SQLite and compare `state-hash` at each hop;
- export from position N, then import that catch-up into a target holding N, and check the target
  ends at the source's hash;
- import the same catch-up twice and check that nothing changes.

## Tenant move

Models: behaviours `cell-move-directory`, `cell-move-source` and `cell-move-target`. Requirements
MIG-609, MIG-610, MIG-611, MIG-570, STO-011 and TEN-012. Decision D-8302.

```
admit target (open, region, capacity)          directory: source serves
source exports transfer image at position p     source keeps serving, writes go on
target imports it (refuses if full)
catch-up rounds: entries after p, by position   idempotent
cutover: directory grants a new generation      source fenced: commits nothing
         target applies the last entries        writes arriving now: retryable refusal
         compare canonical hashes
switch (one control-directory transaction)      commit point; target activated
```

- **Fencing reuses the writer generation.** Every commit already names the tenant's generation
  (`docs/storage.md`, TEN-4060). The cutover grants a new one, and the source's commits under the
  old one are refused. A write that was in flight to the source therefore fails loudly. It is
  never acknowledged and then lost. The target accepts writes only after the source is fenced, so
  at most one cell accepts writes at any instant (MIG-609).
- **Catch-up is applied by journal position.** A batch delivered twice is applied once, and every
  write the source acknowledged before the cutover reaches the target exactly once (MIG-610).
- **The read-only window is the cutover only** (D-576, MIG-568). Catch-up may run several rounds
  before the fence to shorten the last one.
- **Rollback.** Any failure before the switch rolls the move back (MIG-611): a coordinator crash,
  a damaged copy or hash mismatch, or a target that refuses the import because it is full. The
  rollback:
  - unfences the source under a new generation;
  - leaves the directory on the source;
  - discards the target copy.

  A restarted coordinator reads the move record and rolls back any move it finds before its
  switch.
- **After the switch** the source copy is kept for its retention (MIG-572). Undoing a move is a
  move back.
- **SQLite <-> PostgreSQL and SQLite <-> SQLite are the same protocol.** Only the adapters
  differ, and both go through the store contract.

## Backup and point-in-time restore

### SQLite cells: continuous WAL shipping

Model: behaviour `sqlite-tenant-restore-flow`. Requirements OPS-3121, OPS-3124, OPS-3129 and
OPS-3130. Decisions D-8300, D-8303 and D-8305.

- **Shipping.** Each tenant file's write-ahead log is shipped continuously to S3-compatible
  object storage, Litestream-style, in generations. Each generation is a snapshot plus contiguous
  log segments. The replication lag is the loss window (5 s at p99, OPS-3124).
- **Gaps.** A lost segment leaves a gap, and the shipper starts a new generation from a fresh
  snapshot.
- **Restorable points.** A tenant can be restored exactly to the positions its archive holds with
  no gap (OPS-3129).
- **How a restore runs:**
  1. Rebuild a side file from the generation snapshot and the log up to the point.
  2. Compare its hash with the hash the journal records at the point.
  3. Swap it in.

  A point in a gap, or one not yet shipped, rebuilds to an earlier position and fails the hash
  check. That restore is refused, naming the nearest restorable points. It is never answered
  with a silently earlier state.
- **The swap is a fenced cutover, like a move.** Writes go on while the side file is built. At
  cutover the tenant is fenced, the live file is kept as the **pre-restore copy** for the restore
  window, and the side file takes its place. No acknowledged write is lost without a copy, and a
  restore can itself be undone (OPS-3130).
- **New generation.** A swap starts a new archive generation at the restored position.
- **Neighbours.** Restoring one tenant file changes no other tenant (OPS-3121). An EBS snapshot
  restore would rewind every file on the volume, so it is never used for a single tenant.

### PostgreSQL cells: side restore and extract, plus logical exports

Model: behaviour `postgres-tenant-restore-flow`. Requirements OPS-3131, OPS-3132, OPS-3133,
TEN-015 and ARC-1600. Decision D-8303.

- **Backups.** The server's own continuous archiving (instance PITR, the managed service's on
  RDS), plus a daily logical export of each tenant in the transfer profile, encrypted under the
  tenant key (OPS-3133).
- **Restore to a point:**
  1. Recover the instance backup into a **side instance** that serves no traffic.
  2. Extract the one tenant through the export format.
  3. Check its hash against the journal at the point.
  4. Swap it in through the same fenced cutover, keeping a pre-restore copy.
- **When recovery misses the point.** Recovery targets a time, so it can stop at another journal
  position than the one asked for. Nothing is extracted then: the restore is refused.
- **Side-instance cleanup.** The side instance is destroyed when the restore ends, whatever the
  outcome. A recovery that never reports in is abandoned at a deadline (the 4-hour recovery time
  of OPS-335), and its side instance is destroyed too (OPS-3132).
- **Neighbours.** Recovering the live instance in place would rewind every tenant on it, so it is
  never done (OPS-3131).
- **Restoring to a logical export** needs no side instance.

## Erasure in backups

Model: behaviour `backup-erasure-flow`. Requirements PRV-3123, PRV-3124, PRV-3125 and PRV-3161.

- **SQLite.** Every copy (file, volume snapshots, shipped log, transfer images) is under the
  tenant data key (D-8305). Destroying the key erases them all at once.
- **PostgreSQL.** Logical exports and transfer images are under the key and erased with it.
  Instance-level backups and side instances are not under the key:
  - The receipt waits until the last of them that holds the tenant has expired or been
    destroyed, and it names that date.
  - Each cell configures its instance-backup retention between the 14-day restore window
    (OPS-320) and 35 days (D-706). This replaces the fixed 35 days of the earlier D-8303.
  - A side instance alive at erasure time counts as such a copy (PRV-3161).

## Deployment shape

D-8311 (proposed), DEP-012, DEP-013, DEP-014, STO-014 and STO-015.

| | AWS | Kubernetes |
|---|---|---|
| SQLite cell | one EC2 instance in an Auto Scaling group of one, pinned to the zone of its EBS gp3 volume (provisioned IOPS and throughput). Runtime as a container on the instance (ECS on EC2 or systemd). A replacement instance reattaches the volume | a StatefulSet of one replica with a `volumeClaimTemplate` of a ReadWriteOnce block storage class (EBS CSI on EKS, any block CSI elsewhere), a PodDisruptionBudget, and the cell id and backend in its config |
| PostgreSQL cell | the same runtime without a tenant volume, pointed at an RDS for PostgreSQL instance of its own | the same, pointed at a PostgreSQL server of its own (an operator such as CloudNativePG, or a managed one) |
| Control directory | RDS for PostgreSQL | a PostgreSQL server |
| WAL shipping, exports, transfer images, tenant files | S3 | any S3-compatible store (MinIO locally) |
| Stateless components | ECS services | Deployments |

Never used for tenant files: EFS, NFS or any network file system, Fargate or pod ephemeral
storage, or Lambda. SQLite needs a local block device for its locks and its durability.

The descriptors for both platforms are generated from one list of cells in the configuration
(DEP-014). Each entry names the cell id, backend, zone, volume and capacity.

Tenant files move from EFS to object storage, addressed by tenant and content hash. A move
between cells of one region then copies no file bytes.

The current `deploy/aws` (Fargate, one RDS instance holding every tenant as a schema, EFS) does
not conform (DEP-012) and is replaced. `docs/design/isolation-aws.md` 4.6/4.9 and `README.md`
describe the old shape and are corrected with it.

## What was simulated

`exegra simulate` was run on every scenario, and `exegra evaluate` on every claim, including
their negatives. Each claim below is verified, and each of its negatives violates it.

| Claim | Models | Scenarios | Negative (defect that breaks it) |
|---|---|---|---|
| `m-cell-move-one-cell-serves` | MIG-609 | all nine `cm-*` | target activated before the fence |
| `m-cell-move-no-write-lost-or-doubled` | MIG-610 | `cm-sqlite-to-postgres`, `cm-postgres-to-sqlite`, `cm-sqlite-to-sqlite-catch-up-redelivered`, `cm-write-during-cutover`, `cm-late-write-after-switch` | source ignores the fence (late write); catch-up applied additively (redelivery) |
| `m-cell-move-failure-keeps-source` | MIG-611 | `cm-crash-mid-copy`, `cm-crash-during-cutover`, `cm-hash-mismatch`, `cm-target-full` | rollback leaves the source fenced |
| `m-cell-move-only-verified-copy-serves` | MIG-570 | `cm-sqlite-to-postgres`, `cm-hash-mismatch` | switch without the hash check |
| `m-cell-move-crash-ends-served` | MIG-611 | `cm-crash-mid-copy`, `cm-crash-during-cutover` | restarted coordinator does not roll back |
| `m-cell-move-completes` | TEN-012 | four completing moves | switch disabled |
| `m-sqlite-restore-holds-the-point` | OPS-3129 | `tsr-restore-to-archived-point`, `tsr-restore-across-gap`, `tsr-restore-ahead-of-archive` | swap without the hash check |
| `m-sqlite-restore-leaves-neighbours` | OPS-3121 | `tsr-restore-to-archived-point` | whole-volume restore |
| `m-sqlite-restore-loses-no-acknowledged-write` | OPS-3130 | `tsr-write-during-restore`, `tsr-restore-to-archived-point` | write accepted during the swap |
| `m-postgres-restore-holds-the-point` | TEN-015 | `pgr-restore-from-side-instance`, `pgr-side-recovery-overshoots` | extract without checking the point |
| `m-postgres-restore-leaves-neighbours` | OPS-3131 | `pgr-restore-from-side-instance` | in-place instance recovery |
| `m-postgres-side-instance-destroyed` | OPS-3132 | `pgr-restore-from-side-instance`, `pgr-side-recovery-overshoots` | destroy disabled |
| `m-postgres-restore-loses-no-acknowledged-write` | OPS-3130 | `pgr-write-during-restore`, `pgr-restore-from-side-instance` | write accepted during the swap |
| `m-erasure-receipt-only-when-unreadable` | PRV-3161 | the three `bke-*` | receipt on key destruction alone |
| `m-erasure-receipt-issued` | PRV-3123 | the three `bke-*` | last expiry does not complete |

Simulating found three design flaws, and each was fixed in the design before the claims held:

- **A stuck side instance.** A side recovery that never reported in left its side instance alive
  forever. The fix is the recovery deadline of OPS-3132.
- **Positions reused after a restore.** After a restore, archive positions past the restored point
  belonged to the abandoned history, and a later restore could have used them. The fix is that a
  swap starts a new archive generation.
- **An untested hash check.** A first version of the SQLite restore refused bad points up front
  only, so its hash check was never exercised. Now the side file is rebuilt honestly from the
  archive, and the hash check is what refuses.

What the models do not cover:

- A state hash is modelled as a journal position.
- The models have no real files or keys.
- Several catch-up rounds, the tenant's files, and the region check are described but not
  modelled.

## Open questions for the owner

- **D-8310 and D-8311 are proposed, not decided.** These are the export format with its two
  profiles, and the cell deployment shape including tenant files on S3-compatible storage
  instead of EFS.
- **Q-3 is still open.** Does Litestream ship a SQLCipher-encrypted file correctly? If not, the
  options are SQLCipher's plaintext header or a WAL shipper built into the cell. A built-in
  shipper would also give exact journal positions for the gap rule.
- **The layout inside a PostgreSQL cell.** The options are a schema per tenant, as the code does
  today, or a database per tenant (better `pg_dump` and drop isolation, more connections). The
  directory records either one.
- **Customer-facing promises.** PostgreSQL cells keep a weaker erasure promise (up to the
  configured instance-backup retention). That needs to be in customer terms wherever PostgreSQL
  cells serve tenants.
