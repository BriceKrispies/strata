# Strata's write path in Exegra: before and after

Two performance models of one tenant's write path, simulated by Exegra and set beside the contention lab's
real runs (`../results/v2`): the commit path as built (optimistic commit with retries), and the proposed
one writer per tenant (D-PERF-1 to D-PERF-3), which `specifications/performance.jsonc` holds. The write
protocol of the proposal is modelled separately in `specifications/behaviour.jsonc` (the `twr-` entities).

```sh
# Node 24 on the PATH; Exegra checked out beside this repository (or EXEGRA_HOME) with its Rust engine
# built (cd engine && cargo build --release); cargo build --release -p strata-contention-lab for append_bench
./sweep_before.sh results/before-v2.jsonl    # the model as built, at three wake-up delays, five seeds
../../../target/release/append_bench <dir> > results/append.jsonl   # on a quiet machine
./sweep_after.sh results/after-v2.jsonl      # the proposal and its variants, five seeds
python3 compare.py results/before-v2.jsonl   # beside the real runs
```

The runs use Exegra's Rust engine, which the differential check holds to the Lean semantics; the 89 runs
first made with the Lean executable (`EXEGRA_ENGINE=lean`) gave identical results. Every run reproduces bit
for bit from its model and seed.

## The model as built (`gen_before.py`)

It follows `execute_guarded` (`crates/storage-api/src/lib.rs`) and a recorded call trace of one request
(`CONTENTION_CALLS=1 strata-contention-lab profile --n 1`): `load_at`, `doc_get`, `tenant_plan`,
`stored_bytes` before the attempt loop; each attempt `load_at` four times (the last three compare their
generation with the first: a change starts the attempt again with no pause), `segment_catalog`, `load_at`,
`commit_with_segments` (a lost commit pauses 5 ms times the conflicts so far); the ninth conflict fails the
request. Each call takes the tenant's lock for its duration (`tenant_plan` the control connection), both
mutexes with wake handoff. A call's CPU time runs on one of the 4 cores, its I/O time beside them; the code
between calls is CPU time. Costs are the profile's samples (real runs at 2 and 4 writers), so every size
below is a prediction. Latency is over every request, failed ones included, as the real runs measure it.

| Scenario | Real: failed, p50, p90 | Model (wake 25 us): failed, p50, p90 | Model (wake 50 us): failed, p50, p90 | Model (wake 9 us): failed, p50, p90 |
|---|---|---|---|---|
| perf-burst-8 | 0.0%, 9.0, 23.8 | 0.0%, 8.4, 19.4 | 0.0%, 6.9, 18.1 | 0.0%, 10.0, 23.7 |
| perf-burst-16 | 0.0%, 16.6, 35.9 | 0.0%, 17.6, 35.7 | 0.0%, 16.1, 34.0 | 0.0%, 22.1, 41.3 |
| perf-burst-32 | 0.0%, 34.9, 65.1 | 0.0%, 43.3, 79.3 | 0.0%, 34.0, 62.8 | 1.9%, 52.1, 85.3 |
| perf-burst-64 | 3.1%, 78.8, 131.9 | 3.4%, 104.0, 154.4 | 0.0%, 76.8, 127.9 | 22.5%, 120.6, 158.8 |
| perf-burst-128 | 14.5%, 166.0, 241.5 | 12.5%, 221.4, 315.2 | 0.5%, 148.8, 257.7 | 51.4%, 231.2, 272.1 |
| perf-burst-256 | 24.4%, 352.8, 477.7 | 24.5%, 450.2, 611.0 | 0.6%, 296.3, 515.2 | 71.0%, 431.1, 482.9 |
| perf-sustained-16 | 5.0%, 7.4, 66.0 | 4.9%, 13.9, 87.6 | 1.4%, 14.4, 76.0 | 7.1%, 12.5, 84.9 |
| perf-sustained-32 | 17.8%, 30.0, 127.8 | 14.4%, 41.1, 165.8 | 3.2%, 31.7, 152.2 | 30.2%, 52.3, 139.8 |
| perf-sustained-64 | 28.8%, 80.6, 201.3 | 23.9%, 113.7, 288.1 | 3.9%, 69.2, 291.7 | 55.1%, 130.3, 208.4 |

What this shows, and does not:

- **The failure fraction rests on one parameter, the wake-up delay of the locks.** Over the band the lab
  measured (medians 9 to 50 us), failures for a burst of 256 go from 71% to 0.6%. At 25 us, the value
  taken from the lab's earlier measurement before this rebuild (not fitted to these results), the model's
  failures are within a few points of the real runs at every size (3.4% against 3.1% at 64, 24.5% against
  24.4% at 256, 4.9% against 5.0% with 16 in flight, 23.9% against 28.8% with 64). The real delay depends
  on the load (the lab measured milliseconds once runnable threads outnumber cores), which one
  distribution does not follow.
- **Latency is too high from 32 writers up**: at 25 us the p50 is 20 to 35% above the real runs.
- What is left out: cores are a FIFO queue, not time-sliced; a call's CPU and I/O are drawn independently
  (their pairing is lost); the HTTP layer, the admission limit and other tenants are not modelled.

## The proposal (`gen_after.py`)

The writer decides one intent at a time on the state in memory; the log appends every waiting entry in one
SQLite transaction (group commit), and a write is answered once its entry is durable. Costs:

- request handling: the CPU of today's code before each store point, on any core;
- decide: the CPU of the kernel transition and of building the commit in today's code (profile gaps), on the
  writer and a core;
- quota and idempotency checks: in memory in this design and not measured; free by default, charged what
  today's store calls for them cost in the `checks` variant (an upper bound);
- append: `append_bench` on this machine (`results/append.jsonl`, summarised in
  `results/append-summary.json`): k entries in one transaction, WAL, `synchronous = FULL`. An append of k
  entries draws from the samples of the measured batch size at or above k (rounded up, so pessimistic). The
  medians for 2 KB entries: 338 us for 1, 184 for 2, 768 for 32, 5.0 ms for 256; a batch of 1 is slower than 2
  or 4, and 8 KB entries jump to 14 ms at 256 (a checkpoint). About 40% of an append is CPU, which this
  model does not put on a core;
- the request's 30 s deadline, after which a write is a timeout.

Variants: `group-2048` (the default), `serial-2048` (one entry per append, no group commit), `checks-2048`,
`group-512` and `group-8192` (entry sizes).

| Scenario | Real: failed, p50, p90 | Model (checks-2048): failed, p50, p90 | Model (group-2048): failed, p50, p90 | Model (group-512): failed, p50, p90 | Model (group-8192): failed, p50, p90 | Model (serial-2048): failed, p50, p90 |
|---|---|---|---|---|---|---|
| perf-burst-8 | 0.0%, 9.0, 23.8 | 0.0%, 0.7, 1.3 | 0.0%, 0.7, 0.8 | 0.0%, 0.5, 0.8 | 0.0%, 0.9, 1.0 | 0.0%, 1.4, 2.9 |
| perf-burst-16 | 0.0%, 16.6, 35.9 | 0.0%, 1.2, 2.0 | 0.0%, 0.9, 1.2 | 0.0%, 0.7, 1.1 | 0.0%, 1.5, 1.8 | 0.0%, 2.9, 5.1 |
| perf-burst-32 | 0.0%, 34.9, 65.1 | 0.0%, 2.3, 4.9 | 0.0%, 1.4, 2.0 | 0.0%, 1.5, 2.0 | 0.0%, 2.5, 2.9 | 0.0%, 5.5, 9.7 |
| perf-burst-64 | 3.1%, 78.8, 131.9 | 0.0%, 5.4, 7.1 | 0.0%, 2.7, 3.8 | 0.0%, 2.3, 3.3 | 0.0%, 4.2, 5.1 | 0.0%, 11.1, 20.0 |
| perf-burst-128 | 14.5%, 166.0, 241.5 | 0.0%, 8.0, 12.4 | 0.0%, 4.6, 7.1 | 0.0%, 3.8, 6.2 | 0.0%, 6.3, 14.1 | 0.0%, 22.5, 40.2 |
| perf-burst-256 | 24.4%, 352.8, 477.7 | 0.0%, 16.9, 26.6 | 0.0%, 8.2, 18.1 | 0.0%, 8.0, 12.1 | 0.0%, 13.0, 17.8 | 0.0%, 45.1, 80.3 |
| perf-sustained-16 | 5.0%, 7.4, 66.0 | 0.0%, 1.4, 5.1 | 0.0%, 0.8, 2.9 | 0.0%, 0.7, 1.7 | 0.0%, 1.3, 3.7 | 0.0%, 5.4, 5.8 |
| perf-sustained-32 | 17.8%, 30.0, 127.8 | 0.0%, 2.9, 7.8 | 0.0%, 1.5, 2.5 | 0.0%, 1.3, 2.8 | 0.0%, 2.2, 4.8 | 0.0%, 10.8, 11.4 |
| perf-sustained-64 | 28.8%, 80.6, 201.3 | 0.0%, 6.1, 12.6 | 0.0%, 3.0, 5.8 | 0.0%, 2.7, 4.6 | 0.0%, 3.9, 14.5 | 0.0%, 21.4, 22.5 |

What this shows, and does not:

- **It is a model of a design that is not built.** Its numbers are what the measured costs give when
  composed as the design says; nothing has been run against an implementation.
- No write fails at these loads: the only failure path is the 30 s deadline, which none comes near. An
  append that fails (TWR-004), a crash of the writer and the lease handover are in the protocol model, not
  here.
- Group commit is what keeps latency low: appending one entry at a time puts the p50 of a burst of 256 at
  45 ms, against 8 ms batched.
- TWR-009 (5,000 writes per second with the commit confirmed within 50 ms at the 99th percentile) is not
  tested here: these scenarios are closed loads of at most 256 writers, not an open load at a rate.
- The entry size is a guess (512 B to 8 KB are run); the size of a real entry has not been measured.

## The write protocol (`specifications/behaviour.jsonc`)

Four machines (lease, log, two writers) in tick time, with three claims that `exegra prove` checks on every
reachable configuration of their scenarios (17 to 42 states): every entry the log accepts carries the
lease epoch in force at the log (TWR-001); no writer has sent more replies than it has had appends of its
own confirmed (TWR-003); once a new writer has folded the log, its state holds every write the previous
writer acknowledged (TWR-006). Intents go to the lease holder only (TWR-011). Each claim has a negative
(a defect that accepts a stale append, replies early, forgets the log, or skips the fold) that breaks it.
The model abstracts entries to counts and the fold to the number of entries; it says nothing about time.
