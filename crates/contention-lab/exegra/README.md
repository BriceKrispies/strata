# Strata's write path in Exegra: before and after

`specifications/performance.jsonc` holds a performance model of one tenant's write path, and
Exegra simulates it. It was first written for the design as built (commit 15ff989: optimistic commit
with retries under the tenant lock, with wake handoff), with per-call costs measured by the contention
lab (`../results/v2/profile.json`). The specification was then changed to one writer per tenant
(D-PERF-1 to D-PERF-3, milestone 15), and the model with it. The same scenarios were run on both.

```sh
# from this directory; needs the Exegra checkout at ../../../../exegra (or edit EX in run.mjs) and Node 24
./sweep.sh ../../../specifications/spec.jsonc results/after.jsonl   # five seeds per scenario, one JSON line per run
```

`gen_model.py` and `gen_model_writer.py` generate the two models from the measured profile;
`write_part.py` writes one as `performance.jsonc`.

## Results (mean of 5 seeded runs; 3 for the burst of 1000)

| Scenario | Real: failed, p50 | Before (Exegra): failed, retries, p50, p99 | After (Exegra): failed, retries, p50, p99 |
|---|---|---|---|
| burst of 8 | 0%, 9.0 ms | 0%, 1.13, 8.5 ms, 25.0 ms | 0%, 0, 1.6 ms, 1.6 ms |
| burst of 16 | 0%, 16.6 ms | 0%, 1.54, 18.3 ms, 42.8 ms | 0%, 0, 1.6 ms, 1.6 ms |
| burst of 32 | 0%, 34.9 ms | 0%, 2.42, 41.9 ms, 91.2 ms | 0%, 0, 1.6 ms, 2.2 ms |
| burst of 64 | 3.1%, 78.8 ms | 0.9%, 3.04, 82.1 ms, ∞ | 0%, 0, 2.3 ms, 4.0 ms |
| burst of 128 | 14.5%, 166 ms | 4.5%, 3.51, 163 ms, ∞ | 0%, 0, 4.0 ms, 5.4 ms |
| burst of 256 | 24.4%, 353 ms | 12.4%, 3.81, 337 ms, ∞ | 0%, 0, 5.4 ms, 8.5 ms |
| burst of 1000 | 33.0%, 1369 ms | did not finish (20 minutes per run on the Lean engine) | 0%, 0, 16.2 ms, 31.0 ms |
| 16 in flight | 5.0%, 7.4 ms | 4.7%, 2.13, 11.7 ms, ∞ | 0%, 0, 1.5 ms, 4.6 ms |
| 32 in flight | 17.8%, 30.0 ms | 11.7%, 3.06, 34.9 ms, ∞ | 0%, 0, 1.5 ms, 3.4 ms |
| 64 in flight | 28.8%, 80.7 ms | 15.3%, 3.61, 84.6 ms, ∞ | 0%, 0, 1.9 ms, 4.3 ms |

p99 is ∞ where any request failed (Exegra counts a failed request's response time as infinite).

**How far to trust it.** Before: within a few points of the real runs up to 32 writers (and 4.7% against
5.0% at 16 in flight); at higher contention it predicts about half the measured failures, because the
costs were measured at 2 and 4 writers and per-call costs grow with contention. After: the decision
cost (kernel transition on a partial snapshot, 25-36 us) and the append (the measured commit, as one
group commit per batch) are measured; the writer is assumed to be one thread with no CPU contention,
and reads, leases and takeovers are not in the performance model. The safety of the protocol is shown
apart from it (below), not by the performance model.

## The write protocol (D-PERF-1), proved in Lean

| Claim | Scenarios | Result |
|---|---|---|
| m-twr-stale-writer-cannot-append (TWR-001) | twr-stale-writer, twr-writes-in-order | holds in every reachable configuration (41 and 13 states); its negative, the log accepting a superseded lease, violates it at t=13 |
| m-twr-no-reply-before-durable (TWR-003) | twr-writes-in-order, twr-durability-slow | holds over every complete run (13 and 28 states); negative: replying before the append is durable |
| m-twr-acknowledged-writes-survive (TWR-006) | twr-takeover-after-writes | holds in every reachable configuration (31 states); negative: a new writer starting from an empty log |

`exegra prove <scenario> --project strata` (every order of simultaneous events and every subset of the
scenario's faults, in the behaviour calculus, with one `native_decide` axiom per statement, which Exegra
reports); `exegra evaluate <claim> --project strata` runs the declared negatives.
