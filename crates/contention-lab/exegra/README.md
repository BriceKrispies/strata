# Strata's write path in Exegra: before and after

Two performance models of one tenant's write path, simulated by Exegra and set beside the contention lab's
real runs (`../results/v2`): the commit path as built (optimistic commit with retries), and the proposed
one writer per tenant (D-PERF-1 to D-PERF-3), which `specifications/performance.jsonc` holds (in its
upper-bound variant, below). The write protocol of the proposal is modelled separately in
`specifications/behaviour.jsonc` (the `twr-` entities).

```sh
# Node 24 on the PATH; Exegra checked out beside this repository (or EXEGRA_HOME) with its Rust engine
# built (cd engine && cargo build --release); cargo build --release -p strata-contention-lab
../../../target/release/strata-contention-lab handoff --busy K --out results/wake-busyK.json   # K = 0, 1, 3
../../../target/release/append_bench <dir> > results/append.jsonl     # both on a quiet machine
./sweep_before.sh results/before-v2.jsonl    # the model as built, with each measured wake-up delay, five seeds
./sweep_after.sh results/after-v2.jsonl      # the proposal and its variants
python3 compare.py results/before-v2.jsonl   # beside the real runs
```

The runs use Exegra's Rust engine, which the differential check holds to the Lean semantics; 89 runs of
an earlier version of the before model made with the Lean executable (`EXEGRA_ENGINE=lean`) gave identical
results, and a burst of 256 gave byte-identical metrics. Every run reproduces bit for bit from its model
and seed.

Two adversarial reviews have been made of this comparison. Each found claims that did not hold, and this
text is what is left once they are withdrawn: in particular an earlier version said the before model's
failure rates agreed with the real runs at a wake-up delay "not fitted to these results". That delay
(25 us) had no recorded measurement and was chosen after the real results were known, and the agreement
also rested on an error in the model's call sequence. Both are corrected below.

## The model as built (`gen_before.py`)

It follows `execute_guarded` (`crates/storage-api/src/lib.rs`) and a recorded call trace of one request
(`CONTENTION_CALLS=1 strata-contention-lab profile --n 1`). Before the attempt loop: `load_at`, `doc_get`,
`tenant_plan`, `stored_bytes`. Each attempt: `load_at` four times (the last three compare their generation
with the first; a change starts the attempt again with no pause); `segment_catalog` (`decide_change`, which
returns at once with no segments); `load_at`, the seal of the commit (`SealedStore::seal_commit`,
`crates/storage-api/src/sealed.rs`), where a revision other than the attempt's is a conflict of the commit
and pauses 5 ms times the conflicts so far; `commit_with_segments`, which can still lose (and pauses
likewise). The ninth conflict fails the request. The profile agrees: 100 pauses against 11 failed commits.
Each call takes the tenant's lock for its duration (`tenant_plan` the control connection), both mutexes
with wake handoff. A call's CPU time runs on one of the 4 cores, its I/O beside them; the code between
calls is CPU time. Costs are the profile's samples (real runs at 2 and 4 writers), so every size below is
a prediction. Latency is over every request, failed ones included, as the real runs measure it.

The wake-up delay of a lock is drawn from samples measured on this machine (`results/wake-busyK.json`)
with 0, 1 or 3 other cores busy: medians 54, 59 and 8 us (p90 97, 100 and 11 us).

| Scenario | Real: failed, p50, p90 | Model (busy0): failed, p50, p90 | Model (busy1): failed, p50, p90 | Model (busy3): failed, p50, p90 |
|---|---|---|---|---|
| perf-burst-8 | 0.0%, 9.0, 23.8 | 0.0%, 7.6, 23.4 | 0.0%, 9.7, 21.2 | 0.0%, 8.7, 24.1 |
| perf-burst-16 | 0.0%, 16.6, 35.9 | 0.0%, 15.2, 31.3 | 0.0%, 17.7, 38.5 | 0.0%, 19.1, 39.2 |
| perf-burst-32 | 0.0%, 34.9, 65.1 | 0.0%, 32.5, 58.0 | 0.0%, 41.3, 71.0 | 1.9%, 41.7, 79.8 |
| perf-burst-64 | 3.1%, 78.8, 131.9 | 0.0%, 71.6, 121.0 | 0.0%, 84.0, 145.4 | 16.2%, 95.1, 141.1 |
| perf-burst-128 | 14.5%, 166.0, 241.5 | 0.0%, 139.1, 242.3 | 0.0%, 175.7, 308.0 | 35.3%, 188.0, 240.8 |
| perf-burst-256 | 24.4%, 352.8, 477.7 | 0.7%, 275.2, 480.5 | 0.2%, 377.3, 626.9 | 46.7%, 369.2, 432.5 |
| perf-sustained-16 | 5.0%, 7.4, 66.0 | 1.4%, 9.4, 73.4 | 0.4%, 2.5, 75.3 | 8.4%, 11.9, 77.6 |
| perf-sustained-32 | 17.8%, 30.0, 127.8 | 2.1%, 24.8, 143.9 | 0.9%, 3.1, 150.0 | 27.6%, 42.3, 122.5 |
| perf-sustained-64 | 28.8%, 80.6, 201.3 | 2.2%, 51.6, 269.9 | 0.7%, 11.9, 279.5 | 41.7%, 101.7, 190.8 |

What this shows, and does not:

- **It brackets the real failure rates; it does not predict them.** With the delays measured on an idle
  machine (0 or 1 busy cores) the model fails almost nothing (at most 2.2%); with those measured with 3
  busy cores it fails more than the real runs (16% at 64, 47% at 256, against 3.1% and 24.4%). The real
  runs lie between. The real delay depends on the load at each moment, which one distribution does not
  follow: a model that predicts failures needs the wake-up to follow the number of runnable threads.
- **Latency.** For bursts of 16 writers and more, the runs with 0 and with 1 busy core bracket the real p50
  at every size (at 256: 275 and 377 ms against a real 353), each within 22% of it. For sustained load the band
  is wide: the p50 with 16 in flight is 2.5 to 11.9 ms against a real 7.4, and the p90 with 32 and 64 in flight
  runs from 5% below to 39% above the real one.
- Left out: cores are a FIFO queue, not time-sliced, and a lock holder queues for a core after taking the
  lock (Exegra cannot yet keep a core through a wait); a call's CPU and I/O are drawn independently (the
  pairing is lost); the profile was recorded with the lab's probe layers in the store stack, the real runs
  without them; the HTTP layer, the admission limit and other tenants are not modelled.

## The proposal (`gen_after.py`)

The writer decides one intent at a time on the state in memory; the log appends every waiting entry in one
SQLite transaction (group commit), and a write is answered once its entry is durable. It is a model of a
design that is not built: its numbers compose measured costs as the design says.

- request handling: the CPU of today's code before each store point, on any core;
- decide: the CPU of the kernel transition in today's code (about 38 us), on the writer and a core;
- **commit work: unknown, and it decides the result.** Today's commit spends about 350 us of CPU per write
  on building the commit, applying the delta, sealing, the journal, events and outbox rows, and writing the
  rows that the log append replaces. How much of it the writer would still do serially is not known, so it
  is a band: none, 0.4 times and 1 times that CPU per intent, on the writer;
- quota and idempotency checks: in memory in this design and not measured; charged what today's store
  calls for them cost in the `1 x, and checks` variant (an upper bound);
- append: `append_bench` on this machine: k entries in one transaction (WAL, `synchronous = FULL`) on a
  table of 20,000 entries, batch sizes measured in shuffled rounds (`results/append.jsonl`, summarised in
  `results/append-summary.json`). Medians for 2 KB entries: 259 us for 1, 433 us for 8, 833 us for 32, 4.7 ms
  for 256; 8 KB entries reach 16 ms at 256 (checkpoints). An append of k entries draws from the measured
  batch size at or above k (taking, of the sizes up to it, the one with the largest median), so its cost is
  at least what any smaller batch measured. About 41% of an append is CPU, run on a core;
- the request's 30 s deadline, after which a write is answered as a timeout (the work is not cancelled).

The fsync of this machine takes about 0.2 ms (likely the host's page cache): on a deployed disk every
append is slower, and nothing here carries over to one.

Closed loads, as the real runs (all writes succeed; latency in ms):

| Scenario | no commit work: p50, p90 (ms) | 0.4 x commit CPU: p50, p90 (ms) | 1 x commit CPU: p50, p90 (ms) | 1 x, and checks: p50, p90 (ms) |
|---|---|---|---|---|
| perf-burst-8 | 0.9, 1.0 | 1.4, 2.2 | 2.1, 4.0 | 2.3, 4.3 |
| perf-burst-16 | 1.1, 1.5 | 2.2, 4.1 | 4.0, 6.8 | 4.3, 7.5 |
| perf-burst-32 | 1.9, 2.4 | 4.5, 7.5 | 7.3, 13.3 | 8.0, 14.8 |
| perf-burst-64 | 3.2, 4.0 | 8.4, 14.1 | 15.0, 26.5 | 16.7, 29.9 |
| perf-burst-128 | 4.6, 7.7 | 15.2, 25.6 | 29.7, 52.1 | 33.6, 58.8 |
| perf-burst-256 | 10.3, 14.8 | 28.4, 48.1 | 57.2, 100.6 | 64.6, 113.9 |
| perf-sustained-16 | 1.1, 3.8 | 3.1, 5.3 | 6.6, 7.9 | 7.5, 8.8 |
| perf-sustained-32 | 1.7, 4.3 | 6.2, 9.0 | 13.4, 14.9 | 15.2, 16.9 |
| perf-sustained-64 | 3.3, 6.7 | 12.4, 15.0 | 26.6, 29.1 | 30.4, 32.6 |

| Scenario | serial append: p50, p90 (ms) | serial, 1 x commit CPU: p50, p90 (ms) | 512 B entries: p50, p90 (ms) | 8 KB entries: p50, p90 (ms) |
|---|---|---|---|---|
| perf-burst-8 | 1.3, 2.6 | 2.1, 4.0 | 0.5, 0.6 | 1.1, 1.3 |
| perf-burst-16 | 2.6, 4.6 | 4.0, 6.8 | 0.7, 1.1 | 1.6, 1.9 |
| perf-burst-32 | 5.0, 9.4 | 7.3, 13.4 | 1.3, 2.2 | 2.3, 2.8 |
| perf-burst-64 | 10.5, 19.9 | 15.0, 27.1 | 2.5, 4.4 | 3.3, 4.6 |
| perf-burst-128 | 22.4, 39.6 | 30.0, 52.0 | 5.1, 7.2 | 5.5, 8.1 |
| perf-burst-256 | 44.8, 79.0 | 57.8, 100.9 | 8.3, 13.4 | 9.5, 15.4 |
| perf-sustained-16 | 5.2, 6.7 | 6.7, 8.0 | 0.7, 2.2 | 1.4, 4.2 |
| perf-sustained-32 | 10.6, 12.3 | 13.5, 15.0 | 1.4, 4.2 | 2.1, 3.9 |
| perf-sustained-64 | 21.2, 23.9 | 26.8, 29.1 | 2.9, 6.3 | 3.5, 7.1 |

Open loads, the test TWR-009 asks for (5,000 writes per second, the commit confirmed within 50 ms at the
99th percentile): writers start at uniform times over 200 ms (500, 1,000 and 2,000 writers; one second of
writers costs the engine far more, Exegra task "engine cost grows superlinearly with keyed instances").

| Scenario | no commit work: p50, p99 (ms) | 1 x commit CPU: p50, p99 (ms) | 1 x, and checks: p50, p99 (ms) | serial, 1 x commit CPU: p50, p99 (ms) |
|---|---|---|---|---|
| perf-rate-2500 | 0.5, 7.1 | 10.0, 16.4 | 23.5, 39.9 | 10.2, 16.0 |
| perf-rate-5000 | 0.7, 8.4 | 111.7, 222.0 | 139.9, 275.5 | 112.1, 222.0 |
| perf-rate-10000 | 1.3, 15.0 | 323.8, 640.8 | 378.0, 744.7 | 323.9, 641.3 |

What this shows, and does not:

- **TWR-009 holds only if the writer's own work per write stays well under 200 us.** At 5,000 writes per
  second the writer has 200 us per write. Without commit work (38 us of decide) the p99 is 8 ms; with today's
  commit CPU on the writer it saturates below 3,000 writes per second and the p99 at 5,000 is 222 ms, four
  times the requirement. What the writer does per write, not the log, is what the design has to bound.
- **Group commit matters when the log is the bottleneck.** With little commit work, appending one entry at a
  time raises the p50 of a burst of 256 from 10 to 45 ms; once the writer is saturated, batching changes
  nothing (the serial and group-commit rows at 1 x commit CPU are the same).
- No write fails at these loads: the only failure path is the deadline. An append that fails (TWR-004) and a
  crash of the writer are modelled nowhere: not here and not in the protocol model.
- The entry size is a guess (512 B to 8 KB are run); the size of a real entry has not been measured.
- Compared with the before model, the gain is large in every variant, but how large depends on the commit
  work: a burst of 256 has a p50 of 10 to 65 ms against 353 ms in the real runs.

## The write protocol (`specifications/behaviour.jsonc`)

Four machines in tick time: the lease authority, the log, two writers. A takeover fences the log first (the
log learns the new epoch and acknowledges it) and only then grants the new writer, which folds the log before
deciding; intents go to the lease holder, and an intent that arrives while its writer is busy waits; an
entry becomes durable at the log one tick after the log accepts it, and the log counts durable entries per
writer. Three claims, which `exegra prove` checks on every configuration reachable under each scenario's
fixed inputs and timings (every order of simultaneous events and every subset of its faults: 21 to 110
states):

- once the new writer has folded the log, every entry the log accepts carries its epoch: no append of the
  superseded writer lands after the fold (TWR-001). Its negatives: a log that accepts a stale append, and a
  handover that grants the new writer before the log is fenced (with a log that learns of the lease late);
- no writer has sent more replies than the log has made entries of its own durable (TWR-003);
- once the new writer has folded the log, the entries it counts are at least the writes the previous writer
  acknowledged (TWR-006). Its negatives: a log that forgets its entries, and a writer that skips the fold.

What the proofs do not cover: they are about a few scenarios with fixed timings, not about every execution;
entries are counts and the fold is the number of entries, so the third claim does not check which writes
survive, only how many; there is one entry per append (the batching of the performance model is not
checked); there is no append failure (TWR-004), no crash, and no claim for TWR-011 (at most one lease holder
is true by construction here: the authority holds one variable).
