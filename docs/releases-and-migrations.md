# Releases, migrations and stored formats without downtime

This note explains the release design that WG-6333 put into the specification. The
specification is the authority; this note gives the reasoning and points to the entities. The
work it leads to is tracked in Workgraph as the WG-6333 implementation tasks; this note is not a
status record.

What the owner decided (2026-12-06, D-6330):

- A release must not take the system down.
- Each tenant is a SQLite file by default, and PostgreSQL is swappable per cell (D-8300, D-8309,
  WG-6331).
- Keys rotate at runtime without stopping (WG-6326, D-RCF-2).
- Stored changes follow the standard expand -> migrate -> contract approach.

The mechanism is proposed in D-6331 to D-6335 and is not yet accepted.

## What is wrong today

From the reviews (WG-6315 architect, WG-6316 DevOps, WG-6319 jobs) and the code:

| Finding | Where | Consequence |
|---|---|---|
| Every deploy is a full outage | `deploy/aws`: one task, minimum healthy 0 | Stop-then-start; WG-6328 keeps it as a labelled stopgap |
| An older binary refuses any tenant a newer one migrated | `crates/storage-postgres/src/migrations.rs`, the `applied > known` check (around line 80); `crates/storage-sqlite/src/fleet.rs` likewise | No release can be rolled back once it has migrated anything |
| PostgreSQL tenants migrate inside their first request | `crates/storage-postgres/src/lib.rs` | A schema change runs under a client deadline, cannot be staged in waves, and cannot be stopped |
| Stored events and records carry no format version | ARC-115 specified, not built | A reader cannot tell what it is reading |
| serde drops unknown fields | every `Deserialize` of a stored value | An older binary erases the fields a newer one wrote when it writes the value back |
| One undecodable job row blocks the queue of its tenant | WG-6319 | One bad row stops every job of a tenant, for good |
| The journal stores intent, context and the hash of the change, not the change | D-PERF-1, `twr-log-flow` | D-580 (replay under each new kernel to the recorded hash) blocks every release whose kernel decides any recorded intent differently |
| A process takes a tenant lazily and unconditionally | D-PERF-1 | Two colours serving one tenant fence each other on every batch |
| The spec has a colour switch, expand/contract and two-version rules | REL-565..577, OPS-324, ARC-106, ARC-107 | None of them is built |

Gaps in the specification that this design closes:

- **The format rule forgets the rollback target.** ARC-106 as modelled by
  `arc-rolling-change-flow` allows the newer format once the older version has stopped. A switch
  back then starts the older version on data it cannot read. `m-sf-every-format-readable`, with
  the defect `defect-sf-raise-unchecked`, shows it.
- **K-550 forbids what WG-6328 needs.** K-550 says a stored layout change ships "in a release of
  its own, separate from any colour switch". WG-6328 puts the expanding migration step inside the
  release, before the switch (REL-5851). D-6335 proposes to amend K-550: an expanding change ships
  with the release that needs it, and only a contracting change ships alone, as REL-574 already
  says (Q-6335).
- **The canary is a share of requests.** REL-565 cannot work with one writer per tenant. REL-6336
  states it as a set of tenants, as WG-6372 proposes.

## A release, start to finish

```
release R (binary N+1), N live
  start N+1 beside N on every cell             both colours, same cells (REL-572, REL-6330)
  readiness of N+1 per cell                    real round trips: store, directory, key service,
                                               config snapshot, layouts it reads (REL-6331)
  migration step, expand only                  per cell, canary set first, then waves (MIG-6330/6331)
    for each tenant of the wave, one switch:   (D-6422, WG-6421)
      grant, hold, fence, drain N              directory generation (REL-6332)
      expand (one transaction per tenant)      readable-by N, so N can still serve it (MIG-6333)
      activate N+1, release the held writes    a failed step unfences N instead (MIG-6421)
    a wave failing beyond D-700 stops the step tenants switched so far may stay or switch back
  N stays warm for its window (REL-569)        switch back = switch each writer back, deploys nothing
release R+1 (after R's window)
  raise the write version of changed kinds     no binary that reads less can serve (ARC-6332)
  migrate phase: re-encode, backfill           migration runs with cursors (C-555)
release R+2
  contract                                     a release of its own (REL-574, MIG-6334)
```

The release record classifies R as rollback-safe, computed from the readable-by of its steps
(REL-6337). It does not rely on a person's judgement.

## 1. Two versions live, and readiness that means it

Both colours run against the same cells (REL-572, REL-6330):

- **SQLite cell.** Both runtime processes run on the cell host and open the same tenant files.
  On EC2 these are two containers on the instance. On Kubernetes the new pod must be scheduled
  on the node that holds the ReadWriteOnce volume (pod affinity). ReadWriteOncePod would forbid
  this. The host needs headroom for two processes during a release (Q-6331).
- **PostgreSQL cell.** Both processes connect to the server of the cell.

A colour takes a tenant only when the control directory grants it the writer generation of that
tenant (D-6331). The generation is the one WG-6331 already put on `rec-placement` for moves. The
lazy, unconditional takeover of D-PERF-1 becomes the directory's act.

Readiness (REL-6331, refining OBS-004) is per cell. A colour reports ready only after these
succeed:

- a round trip to the store of the cell (a read of a probe row of a probe tenant);
- a round trip to the control directory;
- a round trip to the key service;
- a valid configuration snapshot (WG-6326 RCF-001);
- every tenant it would serve has a layout it reads (MIG-6333).

A readiness that only says "the process runs" is the defect `defect-rts-readiness-liveness`. In
`rts-readiness-shallow` that defect activates a colour whose store does not answer.

## 2. Switching one tenant writer between colours

Model: `rts-directory`, `rts-blue`, `rts-green` and `rts-gateway`. Requirements REL-6330 to
REL-6335. Decision D-6331.

```
controller: N+1 ready for the cell?            no: switch refused, N keeps writing
directory: grant generation g+1                rec-writer-switch: fenced
gateway: hold the tenant's requests            nothing refused, nothing routed
N: fenced                                      commits nothing under g; finishes or hands back
                                               every write it holds; reports drained
directory: activate N+1 under g+1              rec-writer-switch: activated
gateway: release the held requests to N+1
```

- **The fence is the move's fence.** It is the generation check every commit already makes
  (TEN-4060). Nothing is copied, because both colours read the same storage. The hold therefore
  lasts as long as it takes one batch to drain, bounded by REL-6334 (5 s at p99, proposed,
  Q-6332).
- **Drain hands writes back.** A write that reaches N after the fence goes back to the gateway,
  which holds it or routes it to the new writer. It is never refused (REL-6333). Today the fenced
  writer of D-PERF-1 answers such writes as not committed after its retakes. That is
  `defect-rts-blue-refuses-late`.
- **A controller that stops mid-switch** resumes from `rec-writer-switch` (REL-6335):
  1. It fences again. The fence is idempotent, and N reports drained again.
  2. If N+1 is still ready, it completes the switch.
  3. Otherwise it abandons the switch: N is unfenced under a new generation and gets the held
     requests.
- **Switch back** is the same protocol from N+1 to N. It is possible for as long as N is warm
  and nothing N+1 wrote is unreadable to N (sections 4 and 5).
- **Why not switch the whole traffic at the load balancer?** Two colours that both serve one
  tenant fence each other on every batch (D-PERF-1). The traffic switch of D-556 still exists,
  but it routes by tenant: the gateway of each colour forwards a tenant's writes to the colour the
  directory names.

## 3. The migration step: explicit, per cell, in waves

Model: `mw-controller` and `mw-runner`. Requirements MIG-6330, MIG-6331, REL-6336 and OPS-323.
Decision D-6335.

No request ever migrates a tenant (MIG-6330). A tenant whose layout is behind what the binary
needs is refused as not ready, with an alarm. The migration step runs after the new colour is
verified and before any tenant is switched (REL-5851, WG-6328). It is the command
`migrate-fleet --phase expand --release <id>` of the new image.

| | SQLite cell | PostgreSQL cell |
|---|---|---|
| Runner | on the cell host, against its tenant files | a migration job (C-555) against the server of the cell |
| Unit of atomicity | one transaction per tenant file | one transaction per tenant schema; a statement PostgreSQL cannot run in a transaction (CREATE INDEX CONCURRENTLY) is a step of its own, idempotent and resumable |
| Snapshot before a roll-forward-only step | per-tenant WAL-shipping generation (OPS-3129) | per-tenant logical export (OPS-3133); the instance PITR stays |
| Failure | the transaction rolls back; the tenant stays on its layout and on N (MIG-555, MIG-565) | same |

The waves:

- **The canary set** expands and switches first. It soaks for the soak of the release record.
  Who is in it is Q-6333.
- **Then waves of tenants.** Each tenant switches as soon as its own expansion has committed
  (ARC-107 per tenant).
- **A failing wave stops the step.** When a wave's failures exceed the limit of D-700, no later
  wave starts. Tenants already switched stay on N+1, or switch back if the operator decides to
  (their layout is readable by N).

The release pipeline is the same for both backends. Only the runner and the snapshot differ.

**The step runs inside the tenant's writer switch (D-6422, WG-6421; amends D-6335).** Exploring
the step against Exegra's SQLite library broke this design as first written
(`m-stb-sq-expand-refuses-no-write`):

- A runner that expands a tenant file beside the serving writer holds the file's one write lock.
- A write that waits past its busy timeout gets SQLITE_BUSY and is refused.

So the expand now happens between the drain of N and the activation of N+1, while the gateway
holds the tenant's writes. On a SQLite cell reads go on from their WAL snapshots. A failed step
abandons the switch and unfences N.

On PostgreSQL the same protocol applies, but reads do not go on (corrected in WG-6439). ALTER
TABLE takes ACCESS EXCLUSIVE, which blocks every read of the table while the statement waits for
the lock and while it holds it. So (MIG-6422):

- Every statement of the step runs with a `lock_timeout`. An ALTER TABLE that waits for a long
  reader would otherwise queue every later request of the tenant behind it
  (`m-stb-pg-expand-never-stalls-reads`, negative `cellpg__lock-timer-lost`). A step whose wait
  times out fails for that tenant.
- The step changes the catalogue only: no table rewrite under the lock.
- The `lock_timeout` plus the step's hold fit the hold bound of REL-6334, which on a PostgreSQL
  cell bounds the tenant's reads as well as its writes. `m-stb-pg-expand-read-stall-bounded`
  checks that a queued read waits at most the bound and is never refused. Its negatives are a step
  that rewrites the table (`defect-stb-pg-expand-rewrites`) and a `lock_timeout` longer than the
  bound (`stb-pg-lock-timeout-too-long`).

The hold now lasts as long as the step, so a step must fit the hold bound of REL-6334. Steps that
do not fit are Q-6421.

## 4. Expand, migrate, contract

Models: `sf-control` and `sf-tenant`. Requirements MIG-6332 to MIG-6335 and REL-6337. Decision
D-6335.

Each layout step records its phase and its **readable-by** in the tenant's ledger
(`rec-layout-step`). Readable-by is the oldest release that can still serve the tenant after the
step (MIG-6332):

- **expand** adds columns, tables and indexes, and never removes or reinterprets anything. It is
  readable by the previous release.
- **migrate** moves data: backfills and re-encodes in the write version (section 5). It runs as
  migration runs with cursors, under the new colour.
- **contract** removes the old representation. It is readable only by its own release, and it
  ships in a release of its own (REL-574). It runs only when every record it touches is in the
  write version and no live binary and no rollback target reads what it removes (MIG-6334).

A binary serves a tenant whose ledger holds steps it does not know when every one of those steps
is readable by it. Otherwise it refuses, naming the first step that is not (MIG-6333). This
replaces the blanket refusal in `migrations.rs`, which today makes every release irreversible.

While an expanded layout coexists with its old form, the newer binary writes both
representations (dual write) and reads the old one, until the write version is raised
(MIG-6335). The older binary keeps writing the old form, so the old form is the truth for both.
After a switch back, N reads the latest value.

| Release | Writes | Reads | Can switch back to |
|---|---|---|---|
| R (expand) | N: old. N+1: old and new | old | N |
| R+1 (write version raised, migrate) | N+1: new | by the record's format | N+1 only (N retired) |
| R+2 (contract) | new | new | R+1 |

## 5. Format versions and keeping what you do not know

Requirements ARC-6330 to ARC-6333. Decision D-6332. Record `rec-format-write-version`, and the
`format-version` field on `rec-event`, `rec-job` and `rec-outbox-entry`.

- **Every stored kind names its format version** (ARC-6330): records, events, outbox entries,
  journal entries, jobs, schedules, workflow runs, export manifests and transfer images.
  - Values written before versioning have no version and read as version 1.
  - The tenant export manifest already has `format-version` and `layout-version` (WG-6331). An
    import accepts every format up to the newest it knows, and refuses a layout version that is
    not readable by it.
- **Additive change needs no new version.** Every reader keeps the fields it does not know and
  writes them back unchanged (ARC-6331). In Rust that means a flattened map of unknown fields on
  every stored struct, or decoding to a value and patching. A closed struct is not enough.
- **Any other change is a new version.** The control directory holds a write version per kind:
  - Every binary writes that version.
  - Every binary reads every version from the oldest still stored up to the newest it knows
    (ARC-6333).
  - A newer version is unreadable to it, named, and never decoded by guess.
- **The write version is raised only when every binary that can still serve reads it**
  (ARC-6332). That means after the warm window of the previous release (REL-569). A non-additive
  format change therefore takes two releases: one that reads it, one that writes it (Q-6334).

**The first release that keeps unknown fields.** Simulation found this. Today's binaries drop
unknown fields, so while one of them is the rollback target, an additive field written by the
newer release would be erased by a switch back. Keeping unknown fields is itself a capability of a
release. Until every binary that can serve has it, no additive field is written either
(`sf-first-release-keeping-unknown-fields`, `defect-sf-additive-before-preserved`). The first
release built under D-6332 adds preservation and writes nothing new. Additive fields start in the
release after it.

## 6. Jobs: tolerant decoding and quarantine

Model: `jq-worker`. Requirements SCH-6330 to SCH-6332. Decision D-6333. Record
`rec-quarantined-job`.

The worker decodes each due row on its own:

- **A row that no version it reads can decode** is moved to the tenant's quarantine, in one
  transaction. The quarantine keeps the raw bytes, the claimed format version and the error. An
  alarm is raised, and the worker goes on (SCH-6330).
- **A row in a newer format than it reads** is not leased and not quarantined. It stays due for a
  worker that reads it, with an alarm (SCH-6331). It is not damaged: after a switch back, or
  during a mis-ordered release, the newer worker runs it.
- **A quarantined row** goes back to the queue only when an operator releases it, after a release
  that decodes it, or it is discarded with an entry in the platform audit store (SCH-6332). It is
  never deleted silently.

## 7. The journal and D-580

D-580 and MIG-566 serve a tenant under a newer kernel only after its journal, replayed under that
kernel, reaches the hash it records. The journal holds the intent, its context and the hash of
the change, so "replay" means re-deciding every intent. A kernel that decides any recorded intent
differently, whether it fixes a bug or changes a behaviour on purpose, can then never serve that
tenant. The upgrade is blocked for good (`defect-ju-replay-intents` in `ju-decision-changed`).

| Option | What it checks | Cost | Blocks upgrades? |
|---|---|---|---|
| Keep D-580 as decided | that the new kernel decides history the same way | none | yes, at every changed decision |
| **Store the change, apply it (recommended, D-6334)** | that the new release reads every stored format and the journal is intact | journal size: the change of each entry is stored (the writer already computes it, so no extra work at commit) | no |
| Re-decide only from the last checkpoint | the same as D-580, over a shorter tail | checkpoints | yes, less often |
| Keep every old kernel and replay each entry under the one that recorded it | that history is history | every kernel kept and loaded | no, but proves little |

**Recommendation: D-6334.**

- Each journal entry records the change it made, in a versioned format (MIG-6336).
- A newer release must apply the recorded changes with its own storage code and reach the
  recorded hash (MIG-6337). That keeps the integrity check: `ju-journal-damaged` with
  `defect-ju-serve-unchecked`.
- Re-deciding the intents becomes a differential check off the serving path. It reports every
  divergence and is never a gate (`m-ju-divergence-reported`). A divergence is either a deliberate
  kernel change or a bug, and a person decides which.
- Restore (TEN-015) and the drill (OPS-321) apply changes too, which is also faster.

What it gives up: re-decision catches a kernel that disagrees with itself across versions. It
never caught a bug that both versions share. This changes a decided decision, so it is Q-6330 for
the owner.

## How this fits WG-6328, WG-6326 and WG-6331

- **WG-6328.**
  - The migration step stays where REL-5851 and REL-5855 put it: after verification, before the
    switch.
  - REL-6336 is the tenant-share canary that WG-6372 proposes.
  - The stopgap single-task deploy of WG-6328 stays until the writer switch is built (it violates
    REL-6333 by design).
  - REL-6337 makes the rollback class of REL-575 computed.
- **WG-6326.**
  - Readiness includes a valid configuration snapshot.
  - Key rotation follows introduce, switch, retire across both colours. The convergence report
    (RCF-014) counts both colours' processes, so a key is retired only when both have converged.
  - The data key's active key id is read inside the write transaction (WG-6326), so it is
    unaffected by which colour writes.
- **WG-6331.**
  - The writer generation on `rec-placement` is the one the colour switch grants.
  - The move protocol and the switch share the fence.
  - `format-version` and `layout-version` in the export manifest follow D-6332 and MIG-6333.
  - Moves and restores between cells of different releases use the same readable-by rule.

## What was simulated

`exegra simulate` was run on every scenario and `exegra evaluate` on every claim, with
exploration of fault subsets and orders of simultaneous deliveries. All 24 claims are verified,
and every negative violates its claim. Validation reports 0 errors. No existing claim changed
status: the data-model claims and `m-old-format-while-old-runs` were evaluated again.

| Claim | Models | Scenarios | Negative (defect or fault that breaks it) |
|---|---|---|---|
| `m-rts-one-writer` | REL-6330 | the four `rts-*` | new colour takes the tenant on its own (D-PERF-1 today); old colour ignores the fence |
| `m-rts-no-request-refused` | REL-6333 | the four `rts-*` | gateway refuses during the switch; fenced colour refuses a late write |
| `m-rts-every-request-committed` | REL-6332 | the four `rts-*` | fenced colour drops a late write; restarted controller does nothing |
| `m-rts-activate-only-ready` | REL-6331 | `rts-readiness-shallow`, `rts-switch-with-traffic`, `rts-crash-mid-switch-green-lost` | readiness checks the process only; self-activation |
| `m-rts-interrupted-switch-ends-served` | REL-6335 | `rts-crash-mid-switch`, `rts-crash-mid-switch-green-lost` | restarted controller does nothing |
| `m-mw-switch-after-expand` | MIG-6331 | `mw-waves-complete`, `mw-failed-wave`, `mw-canary-fails` | writers switched when the wave starts |
| `m-mw-failed-tenant-stays` | MIG-6331 | same | failed step left outside the tenant's transaction |
| `m-mw-failed-wave-stops` | OPS-323 | same | next wave starts after a failed one |
| `m-mw-canary-first` | REL-6336 | same | every tenant expanded at once |
| `m-mw-step-completes` | MIG-6330 | `mw-waves-complete` | canary never completes |
| `m-sf-every-format-readable` | ARC-6332 | the four `sf-*` | new format written at once; write version raised while N is a rollback target |
| `m-sf-reads-latest` | MIG-6335 | the four `sf-*` | no dual write (then switch back); contract in the expanding release |
| `m-sf-unknown-field-kept` | ARC-6331 | the four `sf-*` | additive field written while the rollback target drops unknown fields |
| `m-sf-rollback-after-expand-served` | MIG-6333 | `sf-rollback-after-expand`, `sf-n-reads-n1-data`, `sf-first-release-keeping-unknown-fields` | older binary refuses any newer layout step (`migrations.rs` today) |
| `m-sf-contract-completes` | MIG-6334 | `sf-expand-migrate-contract` | write version never raised |
| `m-jq-undecodable-does-not-block` | SCH-6330 | `jq-undecodable-row`, `jq-newer-format-job` | the row is retried on every poll (the queue today) |
| `m-jq-undecodable-kept` | SCH-6330 | the four `jq-*` | the row is deleted without audit |
| `m-jq-newer-format-not-run` | SCH-6331 | `jq-newer-format-job` | run by ignoring unknown fields; quarantined as damaged |
| `m-jq-quarantined-job-runs-after-fix` | SCH-6332 | `jq-released-after-fix` | the row is deleted |
| `m-ju-decision-change-does-not-block` | MIG-6337 | `ju-decision-changed` | D-580 as decided (intents re-decided) |
| `m-ju-damaged-journal-refused` | MIG-6337 | `ju-journal-damaged`, `ju-decision-changed` | served without applying the journal |
| `m-ju-divergence-reported` | MIG-6337 | `ju-decision-changed` | differential check disabled |

The scenarios the task named:

| Scenario | Fault | Outcome |
|---|---|---|
| `rts-crash-mid-switch` | controller stops right after the fence | requests held; the restarted controller fences again and activates N+1; 4 sent, 4 committed, none refused |
| `rts-crash-mid-switch-green-lost` | controller stops, and N+1 loses its store meanwhile | the switch is abandoned; N is unfenced under generation 3 and gets the held requests |
| `rts-switch-with-traffic` | a write in flight to N arrives after the fence | handed back, held, committed by N+1 |
| `mw-failed-wave` | the step fails for tenant b (PostgreSQL) | b keeps layout 1 and colour N; a is switched; d (wave 2) is untouched; the step stops |
| `mw-canary-fails` | the step fails for the canary (SQLite) | nothing else is touched |
| `sf-rollback-after-expand` | an early request to raise the write version | refused; after the switch back, N reads the latest value and writes again |
| `sf-n-reads-n1-data` | none | N reads what N+1 wrote, writes it back keeping x, and N+1 reads it |
| `jq-undecodable-row` | j1 undecodable | j1 quarantined at the first poll; j2 and j3 run |

Evaluating the claims changed the design and the claims in three places:

- **Additive fields before preservation.** Exegra reported the first unknown-field claim as weak:
  only a hand-written defect could break it. Modelling the real mechanism, a previous release
  that decodes into closed structures, exposed the hazard in section 5. The rule that the first
  release keeping unknown fields writes no new ones came out of that.
- **Weak and vacuous claims elsewhere.** "No request refused", "every format readable", "reads
  return the latest value" and "rollback served" were first stated over counters that never moved
  in a correct run. Exegra reported them as vacuous. They are now stated as conservation between
  counters that do move: accepted equals sent, decoded equals decodes, fresh reads equal reads, and
  switches back served equal those asked for. Each is still broken by its negatives. Likewise,
  "an undecodable job is never deleted" became "it leaves quarantine only by a release or an
  audited discard", which models the operator's discard (SCH-6332).
- **A negative that depended on delivery order.** The "next wave after a failed wave" defect
  broke the claim only when the failing tenant's result arrived last. The negative now enables
  the defect for both orders.

Two choices were made in the design before simulating, so that exploring delivery orders would
not break the claims:

- The gateway delivers held requests one tick after it releases them, so they always reach an
  activated or unfenced writer.
- The readiness claim is stated at activation, because a dependency outage after the switch is
  outside what the switch guarantees.

What the models do not cover:

- one tenant per switch model;
- one record and one stored kind in the format model;
- real time, so the hold bound REL-6334 is not modelled;
- the batch a fenced writer is deciding when the fence lands: its commit is refused by the
  generation check, and its intents are handed back like any late write;
- the readiness probes themselves, which are one event;
- the switch abstracted to one assignment in the wave model;
- a hash modelled as a number in the journal model.

## Open questions for the owner

- **Q-6330.** Accept D-6334, which changes the decided D-580 and MIG-566?
- **Q-6331.** SQLite cells run two runtime processes on the cell host during a release. Is that
  headroom acceptable, or should a cell hand its tenants to a replacement cell by move instead?
- **Q-6332.** The hold bound (5 s at p99, proposed), and what a request held past it receives.
- **Q-6333.** Who is in the canary set.
- **Q-6334.** Non-additive format changes and contractions take at least two releases. Is that
  acceptable, or may a release give up its rollback target early by a recorded decision?
- **Q-6335.** Amend K-550 so that expanding changes ship with the release that needs them?
- **Q-6421.** Expanding steps longer than the hold bound, now that the step runs inside the switch
  (D-6422). On a PostgreSQL cell the bound also limits how long the step stalls the tenant's
  reads (MIG-6422), so a step that must rewrite a table needs another form (a new table filled in
  the background, or a release that gives up the bound by a recorded decision).
- **D-6331 to D-6335 are proposed**, not decided.

The generated files were not regenerated in this design change, so the semantic hash in them is
stale until `scripts/regenerate.mjs` runs. That belongs to the first implementation task.
