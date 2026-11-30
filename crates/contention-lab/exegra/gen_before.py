"""The performance model of Strata's commit path as built (optimistic commit with retries), call by
call, from the contention lab's profile (crates/contention-lab/results/v2/profile.json: real runs at 2
and 4 concurrent writers; every other size is a prediction).

What it follows, from crates/storage-api/src/lib.rs (execute_guarded) and a recorded call trace of one
request (CONTENTION_CALLS=1 strata-contention-lab profile --n 1):

  before the attempt loop  load_at, doc_get, tenant_plan (control connection), stored_bytes
  each attempt             load_at (the attempt's generation), load_at x3 (each compares its generation
                           with the first: a change starts the attempt again, with no pause),
                           segment_catalog (decide_change, which returns at once with no segments), load_at
                           (SealedStore::seal_commit inside commit_with_segments, crates/storage-api/src/
                           sealed.rs: a revision other than the attempt's is a Conflict of the commit, which
                           pauses 5 ms x the conflicts so far), commit_with_segments (accepted only at the
                           attempt's generation; a lost commit pauses likewise), then the attempt again.
                           The profile agrees: 100 pauses against 11 failed commits.

  A request fails on its ninth conflict (MAX_CONFLICT_RETRIES = 8). Every call takes the tenant's lock
  (the working set's per-tenant lock and the adapter's connection) for its whole duration and releases
  it after; tenant_plan takes the control connection instead. Both are mutexes with wake handoff.

  A call's CPU time runs on one of the machine's 4 cores, its I/O time (wall minus CPU) does not; the
  code before each point is CPU time. CPU and I/O are drawn independently from their recorded samples
  (the pairing is lost; the means are kept). Cores are a FIFO queue, not time-sliced.

  The wake-up delay of a lock is drawn from samples measured on this machine with 0, 1 or 3 other cores busy
  (strata-contention-lab handoff --busy K --out results/wake-busyK.json): about 54, 59 and 8 us at the median.
  The delay depends on the load at that moment, which one distribution does not follow; results are a band.

Usage: gen_before.py <out.json> [--wake busy0|busy1|busy3]   (default busy0)
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
prof = json.load(open(os.path.join(HERE, '..', 'results', 'v2', 'profile.json')))
calls = {(e['call'], e['failed']): e['samples'] for e in prof['calls']}
gaps = prof['gaps']
args = sys.argv[1:]
out = args[0]
wake = args[args.index('--wake') + 1] if '--wake' in args else 'busy0'

SRC = {"kind": "measurement", "ref": "crates/contention-lab/results/v2/profile.json (strata repository): real runs at 2 and 4 concurrent writers"}
def sub(xs, k=48):
    xs = sorted(xs)
    return xs if len(xs) <= k else [xs[int(i * (len(xs) - 1) / (k - 1))] for i in range(k)]
def emp(ns_list):
    return {"empirical": {"samples": [f"{max(0, round(x / 1000))} us" for x in sub(ns_list)]}, "source": SRC}
def cpu(call, failed=False): return emp([c for (c, w) in calls[(call, failed)]])
def io(call, failed=False): return emp([max(0, w - c) for (c, w) in calls[(call, failed)]])
def gap(point): return emp(gaps[point])

WAKE = emp(json.load(open(os.path.join(HERE, 'results', f'wake-{wake}.json')))['wake_ns'])
WAKE["source"] = {"kind": "measurement", "ref": f"crates/contention-lab/exegra/results/wake-{wake}.json: the wake-up delay of a std::sync::Mutex waiter on this machine (strata-contention-lab handoff, {wake[4:]} other cores busy)"}

C, T = "perf-client", "perf-tenant"
TLOCK, CLOCK, CPU = "perf-tenant-lock", "perf-control-lock", "perf-cpu"
# The calls of one request, in order: (point, lock, after the I/O).
PREFIX = [("load_at", TLOCK, None), ("doc_get", TLOCK, None), ("tenant_plan", CLOCK, None), ("stored_bytes", TLOCK, None)]
ATTEMPT = [("load_at", TLOCK, "first"), ("load_at", TLOCK, "check"), ("load_at", TLOCK, "check"), ("load_at", TLOCK, "check"),
           ("segment_catalog", TLOCK, None), ("load_at", TLOCK, "seal"), ("commit_with_segments", TLOCK, "commit")]
CALLS = PREFIX + ATTEMPT
FIRST = len(PREFIX)  # the position of the attempt's first load
COMMIT = len(CALLS) - 1
MAX_RETRIES = 8

transitions = []
def tr(tid, frm, to, on, guard=None, effects=()):
    t = {"id": f"perf-t-{tid}", "from": frm, "to": to, "on": on, "effects": list(effects)}
    if guard: t["guard"] = guard
    transitions.append(t)
def at(p): return f"pos == {p}"
def to_call(p):  # run the code before call p (CPU), then take its lock
    return [{"set": "pos", "to": str(p)}, {"use": CPU, "demand": gap(CALLS[p][0]), "then": "perf-gap-done"}]
def finish(outcome):  # the code after the last call runs (CPU) before the request ends
    return [{"set": "res", "to": f"'{outcome}'"}, {"set": "n", "to": "n + 1"}, {"use": CPU, "demand": gap("end"), "then": "perf-ended"}]
def conflict(pause):
    """The ninth conflict fails the request; another starts the attempt again (after the pause of a lost commit)."""
    return ([{"set": "c", "to": "c + 1"}, {"use": CPU, "demand": gap("pause"), "then": "perf-pause-code"}] if pause
            else [{"set": "c", "to": "c + 1"}] + to_call(FIRST))

tr("config", "idle", "idle", "perf-config", effects=[{"set": "m", "to": "event.m"}])
tr("start", "idle", "ticket", "perf-start", effects=[{"set": "n", "to": "0"}, {"emit": "perf-ticket"}])
tr("ticketed", "ticket", "gap", "perf-ticket-issued", effects=[
    {"set": "req", "to": "event.request"}, {"set": "c", "to": "0"},
    {"emit": "perf-req", "payload": {"request": "event.request"}}] + to_call(0))
for p, (point, lock, after) in enumerate(CALLS):
    tr(f"lock-{p}", "gap", "wait-lock", "perf-gap-done", at(p), [{"acquire": lock, "then": "perf-locked"}])
    if after == "commit":
        # Accepted only while the tenant is at the attempt's generation: the winner's revision moves at once
        # (the lock is held until it ends); a lost commit skips the write and the fsync.
        for k in range(MAX_RETRIES + 1):
            tr(f"commit-ok-c{k}", "wait-lock", "cpu-in-call", "perf-locked", f"{at(p)} && {T}.revision == rev0 && c == {k}",
               [{"emit": "perf-commit"}, {"set": "won", "to": "true"}, {"use": CPU, "demand": cpu(point), "then": "perf-cpu-done"}])
        tr("commit-lost", "wait-lock", "cpu-in-call", "perf-locked", f"{at(p)} && {T}.revision != rev0",
           [{"set": "won", "to": "false"}, {"use": CPU, "demand": cpu(point, True), "then": "perf-cpu-done"}])
        tr("commit-io-ok", "cpu-in-call", "io-in-call", "perf-cpu-done", f"{at(p)} && won", [{"timer": "io", "after": io(point), "emit": "perf-io-done"}])
        tr("commit-io-lost", "cpu-in-call", "io-in-call", "perf-cpu-done", f"{at(p)} && !won", [{"timer": "io", "after": io(point, True), "emit": "perf-io-done"}])
        tr("committed", "io-in-call", "between", "perf-io-done", f"{at(p)} && won", [{"release": lock}] + finish("ok"))
        tr("commit-lost-retry", "io-in-call", "pausing", "perf-io-done", f"{at(p)} && !won && c < {MAX_RETRIES}", [{"release": lock}] + conflict(True))
        tr("commit-lost-fail", "io-in-call", "between", "perf-io-done", f"{at(p)} && !won && c >= {MAX_RETRIES}", [{"release": lock}] + finish("failed"))
        continue
    tr(f"cpu-{p}", "wait-lock", "cpu-in-call", "perf-locked", at(p), [{"use": CPU, "demand": cpu(point), "then": "perf-cpu-done"}])
    tr(f"io-{p}", "cpu-in-call", "io-in-call", "perf-cpu-done", at(p), [{"timer": "io", "after": io(point), "emit": "perf-io-done"}])
    rel = [{"release": lock}]
    nxt = to_call(p + 1)
    if after == "first":
        tr(f"done-{p}", "io-in-call", "gap", "perf-io-done", at(p), rel + [{"set": "rev0", "to": f"{T}.revision"}] + nxt)
    elif after == "seal":
        # The seal's load: a revision other than the attempt's is a Conflict of commit_with_segments, which pauses.
        tr(f"done-{p}", "io-in-call", "gap", "perf-io-done", f"{at(p)} && {T}.revision == rev0", rel + nxt)
        tr(f"seal-lost-retry", "io-in-call", "pausing", "perf-io-done", f"{at(p)} && {T}.revision != rev0 && c < {MAX_RETRIES}", rel + conflict(True))
        tr(f"seal-lost-fail", "io-in-call", "between", "perf-io-done", f"{at(p)} && {T}.revision != rev0 && c >= {MAX_RETRIES}", rel + finish("failed"))
    elif after == "check":
        tr(f"done-{p}", "io-in-call", "gap", "perf-io-done", f"{at(p)} && {T}.revision == rev0", rel + nxt)
        tr(f"moved-retry-{p}", "io-in-call", "gap", "perf-io-done", f"{at(p)} && {T}.revision != rev0 && c < {MAX_RETRIES}", rel + conflict(False))
        tr(f"moved-fail-{p}", "io-in-call", "between", "perf-io-done", f"{at(p)} && {T}.revision != rev0 && c >= {MAX_RETRIES}", rel + finish("failed"))
    else:
        tr(f"done-{p}", "io-in-call", "gap", "perf-io-done", at(p), rel + nxt)
# The pause of a lost commit: 5 ms times the conflicts so far (a computed delay), then the attempt again.
tr("pause", "pausing", "pausing", "perf-pause-code", None, [{"timer": "pause", "after": {"expr": "5 * c", "unit": "ms"}, "emit": "perf-paused"}])
tr("paused", "pausing", "gap", "perf-paused", None, to_call(FIRST))
for res in ["ok", "failed"]:
    tr(f"next-{res}", "between", "ticket", "perf-ended", f"n < m && res == '{res}'", [{"emit": f"perf-{res}", "payload": {"request": "req"}}, {"emit": "perf-ticket"}])
    tr(f"all-done-{res}", "between", "done", "perf-ended", f"n >= m && res == '{res}'", [{"emit": f"perf-{res}", "payload": {"request": "req"}}])

model = {
  "events": [{"id": "perf-config", "name": "perf-config", "payload": [{"name": "m", "type": "u32"}]},
             {"id": "perf-start", "name": "perf-start", "payload": [{"name": "client", "type": "string"}]},
             {"id": "perf-ticket", "name": "perf-ticket"},
             {"id": "perf-ticket-issued", "name": "perf-ticket-issued", "payload": [{"name": "request", "type": "u32"}]}]
            + [{"id": e, "name": e} for e in ["perf-gap-done", "perf-locked", "perf-cpu-done", "perf-io-done", "perf-commit",
                                              "perf-pause-code", "perf-paused", "perf-ended"]]
            + [{"id": e, "name": e, "payload": [{"name": "request", "type": "u32"}]} for e in ["perf-req", "perf-ok", "perf-failed"]],
  "resources": [
    {"id": TLOCK, "kind": "pool", "capacity": 1, "discipline": "fifo", "handoff": {"wake": WAKE},
     "source": {"kind": "measurement", "ref": "the tenant's lock: the working set's per-tenant lock and the adapter's per-tenant connection, held for one store call (crates/storage-api/src/resident.rs, Lock scope)"}},
    {"id": CLOCK, "kind": "pool", "capacity": 1, "discipline": "fifo", "handoff": {"wake": WAKE},
     "source": {"kind": "measurement", "ref": "the adapter's control connection (sessions, accounts, the tenant's plan)"}},
    {"id": CPU, "kind": "threads", "capacity": 4, "discipline": "fifo",
     "source": {"kind": "measurement", "ref": "the 4 cores of the machine the profile and the real runs were recorded on (nproc)"}}],
  "behaviors": [
    {"id": C, "name": "Commit path of one writer (optimistic, as built)", "subject": "runtime", "initial": "idle",
     "instances": {"key": "client", "max": 1000},
     "variables": [{"name": n, "type": t, "initial": v} for n, t, v in
                   [("c", "number", 0), ("rev0", "number", 0), ("pos", "number", 0), ("won", "boolean", False), ("res", "string", ""),
                    ("n", "number", 0), ("m", "number", 1), ("req", "number", 0)]],
     "states": [{"id": s, "name": s} for s in ["idle", "ticket", "gap", "wait-lock", "cpu-in-call", "io-in-call", "pausing", "between", "done"]],
     "transitions": transitions},
    {"id": T, "name": "Tenant revision", "subject": "runtime", "initial": "live",
     "variables": [{"name": "revision", "type": "number", "initial": 0}, {"name": "tickets", "type": "number", "initial": 0}],
     "states": [{"id": "live", "name": "live"}],
     "transitions": [{"id": "perf-admit", "from": "live", "to": "live", "on": "perf-req", "effects": []},
                     {"id": "perf-issue", "from": "live", "to": "live", "on": "perf-ticket",
                      "effects": [{"set": "tickets", "to": "tickets + 1"}, {"emit": "perf-ticket-issued", "target": "reply", "payload": {"request": "tickets + 1"}}]},
                     {"id": "perf-bump", "from": "live", "to": "live", "on": "perf-commit", "effects": [{"set": "revision", "to": "revision + 1"}]}]},
  ],
  # perf-write: the outcome of each request; perf-all: the latency of every request, failed ones included,
  # as the real runs measure it.
  "requestClasses": [{"id": "perf-write", "start": {"event": "perf-req"}, "key": "request",
                      "ends": [{"event": "perf-ok", "outcome": "ok"}, {"event": "perf-failed", "outcome": "error"}]},
                     {"id": "perf-all", "start": {"event": "perf-req"}, "key": "request",
                      "ends": [{"event": "perf-ok", "outcome": "ok"}, {"event": "perf-failed", "outcome": "ok"}]}],
}
SIZES = [8, 16, 32, 64, 128, 256]
SUSTAINED = {16: 40, 32: 20, 64: 10}  # as the real runs: W workers, M requests each
model["workloads"] = [{"id": f"perf-{w}", "kind": "population", "event": "perf-start", "count": w, "behavior": C,
                       "start": {"event": "perf-start", "at": "1 us"}} for w in SIZES]
def scenario(sid, workers, m):
    return {"id": sid, "name": sid, "behaviors": [C, T], "workloads": [f"perf-{workers}"], "seed": "4741",
            "timeUnit": "us", "horizon": "60 s", "maxSteps": 20000000, "output": "metrics",
            "steps": [{"at": 0, "event": "perf-config", "payload": {"m": m}}],
            "metrics": {"quantiles": ["0.5", "0.9", "0.99"]}}
model["scenarios"] = [scenario(f"perf-burst-{w}", w, 1) for w in SIZES] + [scenario(f"perf-sustained-{w}", w, m) for w, m in SUSTAINED.items()]
json.dump(model, open(out, 'w'), indent=1)
print('wrote', out, len(transitions), 'transitions, wake', wake)
