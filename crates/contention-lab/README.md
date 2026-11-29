# strata-contention-lab

`n` requests update the same record at the same moment. How many commit, how many retries do they
take, how many give up after the last retry, and how long do they take? This crate answers that
twice, for the same code, and compares the answers:

- **real**: `n` OS threads released together by a barrier, each calling
  `strata_backend::ops::run_intent` over the store stack a deployed backend builds (`App::new`:
  `SealedStore` over `ResidentStore` over `SqliteStore`, on a database file on disk).
- **sim**: the same function over the same stack, under a virtual-time simulator (`src/sim.rs`).

```sh
cargo build --release -p strata-contention-lab
B=target/release/strata-contention-lab
$B real 16 10                 # 16 contending writers, 10 trials, one JSON line per trial
$B sim 16 10 random 4         # the same under the simulator: lock grant policy, cores
python3 crates/contention-lab/tools/compare.py real.jsonl sim-random.jsonl sim-fifo.jsonl
```

The workload is the owner setting a note's title with no expected version, so the only thing that
can make two of them conflict is the tenant's revision guard in `execute_guarded`
(`crates/storage-api/src/lib.rs`): load, decide, commit only if the tenant is still at the
revision and generation it loaded, otherwise pause 5 ms × the attempt number and decide again, at
most 8 times.

## The simulator

Each simulated request is a real thread running the real code; one runs at a time. A thread hands
control back at the points where time passes or a shared resource is taken in a deployed process:

| Point | How it is reached | What it needs |
|---|---|---|
| a store call | `src/sim_store.rs`, generated from the `Store` trait (all 138 methods), placed between the sealed store and the working set by `App::new_over_working_set` | the tenant (exclusive) and a core |
| the code between two points | measured at the next point | a core |
| the pause of a lost race | `strata_storage_api::pause`, a hook the simulator installs on its threads | nothing; virtual time passes |

**Durations are measured, not chosen.** The code between two points is charged the CPU time the
thread used (`CLOCK_THREAD_CPUTIME_ID`) while it ran alone. A store call holds its core for the CPU
time it used and its tenant for its wall time (the rest is I/O: the fsync of a commit). Nothing in
the simulator was fitted to the real runs. Its choices are the number of cores (4, this machine's)
and the order in which a released tenant goes to its waiters: `fifo`, or `random` (a lock that does
not queue fairly; `std::sync::Mutex` makes no fairness promise).

**Why the tenant is one exclusive resource.** In the deployed stack a store call holds the working
set's per-tenant lock (`crates/storage-api/src/resident.rs`, "Lock scope") and the adapter's
per-tenant connection mutex (`crates/runtime/src/sqlite.rs`) for its whole duration. Calls that
name no tenant (sessions, accounts) share one resource.

**Seams in production code.** Two, neither changing what a deployed process does: the retry pause
goes through `strata_storage_api::pause` (a thread-local hook; none is installed in a deployed
process), and `App::new_over_working_set` builds the same process with a layer of the caller's
choosing around the working set (`App::new` passes `ResidentStore`).

## What neither run includes

- The HTTP layer: the service token, prechecks, quotas, sessions, and **the per-tenant admission
  limit** (`blocking_per_tenant: 16`, `blocking_queue: 256`, `crates/backend/src/limits.rs`). A
  deployed backend never lets more than 16 requests of a tenant run at once and refuses past 272
  with 429. These runs measure what happens beneath that limit, and what would happen without it.
- The outbox publisher and WebSocket fan-out (no outbox is installed, so `hub.committed()` does
  nothing).
- Other tenants and other kinds of request.

## What the simulator does not model (known)

- Operating-system effects of many runnable threads: preemption, time slicing, futex wake-up
  latency, cache effects. Each piece of code is charged what it cost alone on a core.
- Costs are measured live, so two simulated runs with the same seed differ slightly.
