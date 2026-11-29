# strata-contention-lab

`n` requests update the same record of one tenant. How many commit, how many retries do they take,
how many give up after the last retry, and how long do they take? This crate answers that for the
real code, and asks a simulator of the same code to predict it.

- **real**: OS threads released together by a barrier, each calling `strata_backend::ops::run_intent`
  (the function every request handler calls once the caller is authenticated) over the store stack a
  deployed backend builds (`App::new`: `SealedStore` over `ResidentStore` over `SqliteStore`, on a
  database file on disk).
- **sim**: the same function over the same stack, under a virtual-time simulator (`src/sim.rs`).

Two shapes of load: a **burst** (`--n N`: N requests released at once, each worker making one), and
**sustained** load (`--n W --loop M`: W workers each making M requests back to back, so W are in
flight throughout, as under the backend's admission limit of 16 per tenant).

The workload is the owner setting a note's title with no expected version, so the only thing that
can make two requests conflict is the tenant's revision guard in `execute_guarded`
(`crates/storage-api/src/lib.rs`): load, decide, commit only if the tenant is still at the revision
and generation it loaded, otherwise pause 5 ms × the attempt number and decide again, at most 8
times.

```sh
cargo build --release -p strata-contention-lab
crates/contention-lab/tools/run_v2.sh         # calibrate, run real and simulated, write results/v2
python3 crates/contention-lab/tools/compare.py results/v2/real.jsonl results/v2/sim-busy0.jsonl ...
```

## The simulator

Each simulated request is a real thread running the real code; one runs at a time. A thread hands
control back where time passes or a shared resource is taken in a deployed process:

| Point | How it is reached | What it needs |
|---|---|---|
| a store call | `src/sim_store.rs` (`SimStore`), generated from the `Store` trait (all 138 methods), placed between the sealed store and the working set by `App::new_over_working_set` | a core, then the tenant (exclusive) |
| the code between two points | charged at the next point | a core |
| the pause of a lost race | `strata_storage_api::pause`, a hook the simulator installs on its threads | nothing; virtual time passes |
| the end of a request | `sim::end_of_request` | a core |

A thread must be on a core to take a lock and gives its core up while it sleeps waiting for one.
The tenant is one exclusive resource because in the deployed stack a store call holds the working
set's per-tenant lock (`crates/storage-api/src/resident.rs`, "Lock scope") and the adapter's
per-tenant connection for its whole duration, and releases both between calls. Calls on the
adapter's control connection (sessions, accounts, the tenant's plan) share one "control" resource.

**Lock grant.** `futex` (the default) behaves as `std::sync::Mutex` on Linux: a release frees the lock
and wakes the longest sleeper, which needs a wake-up delay and a core before it tries again; a thread
that is running takes a free lock first; a woken waiter that finds it taken sleeps again at the back.
`fifo` and `random` hand the lock over at once (kept to show that an instant handoff is wrong).

**Durations come from a profile recorded on real runs, not from the simulator's own clock.** The
`profile` command runs the real code concurrently and records each store call's CPU time and its I/O
time (measured beneath the working set's lock by `IoProbe`, so no lock waiting is recorded), by call
and by outcome (a commit that loses its race skips the write and the fsync), and the CPU time of the
code before each point. `run_v2.sh` records it at n = 2 and 4 only; every other n is a prediction.
Measuring durations inside the simulator (`--live`) charges every call right after a switch of OS
thread, with cold caches, and overstates them 1.4 to 1.75 times (found by adversarial review); it is
kept for comparison only.

**Wake-up delay.** Measured by `measure_wake_ns` on this machine at the start of each simulated trial,
with a stated number of other cores busy (`--wake-busy`). The delay depends strongly on that load (idle:
about 50 µs; 3 cores busy: about 9 µs; more runnable threads than cores: milliseconds), and the
high-n results depend strongly on the delay, so results are reported as a band over 0, 1 and 3 busy
cores, never as one number.

**Seams in production code.** Two, neither changing what a deployed process does: the retry pause
goes through `strata_storage_api::pause` (a thread-local hook; none is installed in a deployed
process), and `App::new_over_working_set` builds the same process with a layer of the caller's choosing
around the working set (`App::new` passes `ResidentStore`).

## What neither run includes

- The HTTP layer, sessions and the admission limit itself (sustained mode reproduces its effect, a
  fixed number in flight, but not its queue or its 429s).
- The outbox publisher and WebSocket fan-out.
- Other tenants and other kinds of request.
- A deployed disk: this VM's fsync takes about 0.2 ms, likely the host's page cache. A slower fsync
  lengthens every commit.

## Known limits of the simulator

- Operating-system effects beyond the lock model: preemption, time slicing, cache effects between
  threads, and the wake-up delay's dependence on the momentary load (approximated by the band).
- One simulated thread at a time: a workload in which code holds a process mutex across a store call
  (`crates/backend/src/quota.rs` does for long-window quotas) would deadlock the simulator, and is not
  supported.
- Costs are drawn from recorded samples by a seeded generator, but the wake-up delays are measured
  per trial, so two runs differ slightly.
