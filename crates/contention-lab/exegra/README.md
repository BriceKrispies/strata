# Strata's write path in Exegra: before and after

`specifications/performance.jsonc` holds a performance model of one tenant's write path, and
Exegra simulates it. It was first written for the design as built (commit 15ff989: optimistic commit
with retries under the tenant lock, with wake handoff), with per-call costs measured by the contention
lab (`../results/v2/profile.json`). The specification was then changed to one writer per tenant
(D-PERF-1 to D-PERF-3, milestone 15), and the model with it. The same scenarios were run on both.

```sh
# Node 24 on the PATH; the Exegra checkout beside this repository (or EXEGRA_HOME), with its native
# engine built (cd formal && lake build gives formal/.lake/build/bin/exegra-lean)
./sweep.sh ../../../specifications/spec.jsonc results/after.jsonl     # five seeds per scenario, one JSON line per run
# the before runs need the specification as it was at 15ff989:
git worktree add /tmp/strata-15ff989 15ff989 && ./sweep.sh /tmp/strata-15ff989/specifications/spec.jsonc results/before.jsonl
```

`gen_model.py` and `gen_model_writer.py` generate the two models from the measured profile;
`write_part.py` writes one as `performance.jsonc`.

## Results, and how far they can be trusted

An adversarial review of this comparison found that it shows less than it first claimed. What
stands, and what does not:

**The runs are reproducible.** Every run in `results/` reproduces bit for bit from the
specification at its commit (before: 15ff989; after: a6db364).

**Before (the optimistic design) is not validated.** At up to 32 writers both the model and the
real runs fail no request, which is agreement on 0%, not a validation. Elsewhere the result rests
on one parameter, the wake-up delay of the tenant lock (lognormal, median 25 us, p99 115 us), for
which no recorded measurement exists in the repository. Swept over the range the contention lab
measured, failures at 16 kept in flight go from about 1% to 9%, and for a burst of 64 from 0% to 22%;
the real runs give 5.0% and 3.1%. The model also merges consecutive lock acquisitions into one,
pauses on a conflict found before the commit where the code does not, and has no CPU contention.

**After (one writer per tenant) is not a prediction.** It cannot fail: it has no failure path. It
charges one batch append the cost of one measured single-entry commit, whatever the batch holds, an
assumption that decides the result (if the commit's CPU time is per entry, the writer tops out near
2,800 writes per second). It leaves out the idempotency lookup, the quota check and the segment
decisions. Its numbers are kept below only as the output of that model.

**The metrics are not alike.** Exegra counts a failed request's response time as infinite; the real
runs counted it as measured. The retries per request of the model include failed requests; the real
runs counted the commits only.

| Scenario | Real: failed, p50 | Before (model): failed, p50 | After (model): failed, p50 |
|---|---|---|---|
| burst of 16 | 0%, 16.6 ms | 0%, 18.3 ms | 0%, 1.6 ms |
| burst of 64 | 3.1%, 78.8 ms | 0.9%, 82.1 ms | 0%, 2.3 ms |
| burst of 256 | 24.4%, 353 ms | 12.4%, 337 ms | 0%, 5.4 ms |
| 16 in flight | 5.0%, 7.4 ms | 4.7%, 11.7 ms | 0%, 1.5 ms |
| 64 in flight | 28.8%, 80.7 ms | 15.3%, 84.6 ms | 0%, 1.9 ms |

**The protocol claims prove less than "exhaustively".** `exegra prove` explored every reachable
configuration of the listed scenarios, but: `m-twr-stale-writer-cannot-append` holds by construction
(Exegra's own evaluation says so: the flag it reads is set only by the defect transition), so it
shows that the defect is disabled, not that fencing works; `m-twr-acknowledged-writes-survive` is
close to an accounting identity (recovery from the log is not modelled); `m-twr-no-reply-before-durable`
uses `precedes`, which an early reply to a second write passes once the first is durable. The model
also lets both writers decide the same intent after a takeover, which TWR-011 forbids.

What is being done about each of these is in the Strata and Exegra work that follows this commit.
