"""Generate the performance model of Strata's current commit path (optimistic commit with retries)
as specification entities, costs taken from the contention lab's profile (real runs at n = 2, 4)."""
import json, random, sys
import os
PROFILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'results', 'v2', 'profile.json')
prof = json.load(open(PROFILE))
calls = {(e['call'], e['failed']): e['samples'] for e in prof['calls']}
gaps = prof['gaps']
rng = random.Random(4741)
def sub(xs, k=40):
    xs = sorted(xs); 
    if len(xs) <= k: return xs
    return [xs[int(i * (len(xs) - 1) / (k - 1))] for i in range(k)]
def us(ns): return max(1, round(ns / 1000))
def emp(ns_list, src):
    return {"empirical": {"samples": [f"{us(x)} us" for x in sub(ns_list)]}, "source": src}
SRC = {"kind": "measurement", "ref": "crates/contention-lab/results/v2/profile.json (strata repository): real runs at 2 and 4 concurrent writers"}
wall = lambda k: [w for (c, w) in calls[k]]
# combined calls: sum of independent draws, paired by index after sorting (approximation of a sum of medians spread)
def combine(*ks):
    lists = [sorted(wall(k)) for k in ks]
    n = min(len(l) for l in lists)
    return [sum(l[int(i * (len(l) - 1) / max(1, n - 1))] for l in lists) for i in range(n)]
cost = {
  "prefix": emp(combine(('load_at', False), ('doc_get', False), ('stored_bytes', False)), SRC),
  "load": emp(wall(('load_at', False)), SRC),
  "final": emp(combine(('segment_catalog', False), ('load_at', False)), SRC),
  "commit-ok": emp(wall(('commit_with_segments', False)), SRC),
  "commit-failed": emp(wall(('commit_with_segments', True)), SRC),
}
gap = {
  "prefix": emp(gaps['load_at'], SRC),
  "load": emp(gaps['load_at'], SRC),
  "final": emp(gaps['segment_catalog'], SRC),
  "commit": emp(gaps['commit_with_segments'], SRC),
  "end": emp(gaps['end'], SRC),
}
WAKE = {"lognormal": {"median": "25 us", "p99": "115 us"},
        "source": {"kind": "measurement", "ref": "wake-up delay of the tenant lock measured in real contended runs, barge-corrected (median 23-26 us, p90 about 58 us); adversarial review round 2 of the contention lab"}}
C = "perf-client"; T = "perf-tenant"
def tr(i, frm, to, on, guard=None, effects=()):
    t = {"id": f"perf-t-{i}", "from": frm, "to": to, "on": on, "effects": list(effects)}
    if guard: t["guard"] = guard
    return t
def timer(name, after, ev): return {"timer": name, "after": after, "emit": ev}
req = "req"
begin = [{"emit": "perf-ticket"}]  # a request number from the tenant, then the request starts
start_request = [  # reset, announce, then the prefix call after its gap
  {"set": "req", "to": "event.request"}, {"set": "c", "to": "0"}, {"set": "loads", "to": "0"}, {"set": "call", "to": "'prefix'"},
  {"emit": "perf-req", "payload": {"request": "event.request"}},
  timer("step", gap["prefix"], "perf-gap-done")]
def finish(outcome):  # end a request, then the next one or done
  return [{"emit": f"perf-{outcome}", "payload": {"request": req}}, {"set": "n", "to": "n + 1"}]
lock = [{"acquire": "perf-tenant-lock", "then": "perf-locked"}]
rel = [{"release": "perf-tenant-lock"}]
transitions = [
  tr("config", "idle", "idle", "perf-config", effects=[{"set": "m", "to": "event.m"}]),
  tr("start", "idle", "ticket", "perf-start", effects=[{"set": "n", "to": "0"}] + begin),
  tr("ticketed", "ticket", "gap", "perf-ticket-issued", effects=start_request),
  tr("want-lock", "gap", "wait-lock", "perf-gap-done", effects=lock),
  # the call runs for its measured time while the lock is held
  tr("call-prefix", "wait-lock", "in-call", "perf-locked", "call == 'prefix'", [timer("step", cost["prefix"], "perf-call-done")]),
  tr("call-load", "wait-lock", "in-call", "perf-locked", "call == 'load'", [timer("step", cost["load"], "perf-call-done")]),
  tr("call-final", "wait-lock", "in-call", "perf-locked", "call == 'final'", [timer("step", cost["final"], "perf-call-done")]),
  tr("call-commit-ok", "wait-lock", "in-call", "perf-locked", f"call == 'commit' && {T}.revision == rev0", [timer("step", cost["commit-ok"], "perf-call-done")]),
  tr("call-commit-lost", "wait-lock", "in-call", "perf-locked", f"call == 'commit' && {T}.revision != rev0", [timer("step", cost["commit-failed"], "perf-call-done")]),
  # after the prefix: the first load of an attempt
  tr("prefix-done", "in-call", "gap", "perf-call-done", "call == 'prefix'", rel + [{"set": "call", "to": "'load'"}, {"set": "loads", "to": "0"}, timer("step", gap["load"], "perf-gap-done")]),
  # the first load reads the revision the attempt decides on
  tr("load-first", "in-call", "gap", "perf-call-done", "call == 'load' && loads == 0", rel + [{"set": "rev0", "to": f"{T}.revision"}, {"set": "loads", "to": "1"}, timer("step", gap["load"], "perf-gap-done")]),
  # a later load that finds the tenant changed: the attempt starts again with no pause (one conflict)
  tr("load-moved-retry", "in-call", "gap", "perf-call-done", f"call == 'load' && loads > 0 && {T}.revision != rev0 && c < 8", rel + [{"set": "c", "to": "c + 1"}, {"set": "loads", "to": "0"}, timer("step", gap["load"], "perf-gap-done")]),
  tr("load-moved-fail", "in-call", "between", "perf-call-done", f"call == 'load' && loads > 0 && {T}.revision != rev0 && c >= 8", rel + finish("failed") + [timer("step", gap["end"], "perf-next")]),
  tr("load-more", "in-call", "gap", "perf-call-done", f"call == 'load' && loads > 0 && loads < 3 && {T}.revision == rev0", rel + [{"set": "loads", "to": "loads + 1"}, timer("step", gap["load"], "perf-gap-done")]),
  tr("load-last", "in-call", "gap", "perf-call-done", f"call == 'load' && loads >= 3 && {T}.revision == rev0", rel + [{"set": "call", "to": "'final'"}, timer("step", gap["final"], "perf-gap-done")]),
  # the decision's segments and the load before the commit: a conflict here pauses
  tr("final-ok", "in-call", "gap", "perf-call-done", f"call == 'final' && {T}.revision == rev0", rel + [{"set": "call", "to": "'commit'"}, timer("step", gap["commit"], "perf-gap-done")]),
  tr("final-lost-retry-0", "in-call", "pausing", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c == 0", rel + [{"set": "c", "to": "c + 1"}, timer("step", "5 ms", "perf-paused")]),
  tr("final-lost-retry-1", "in-call", "pausing", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c == 1", rel + [{"set": "c", "to": "c + 1"}, timer("step", "10 ms", "perf-paused")]),
  tr("final-lost-retry-2", "in-call", "pausing", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c == 2", rel + [{"set": "c", "to": "c + 1"}, timer("step", "15 ms", "perf-paused")]),
  tr("final-lost-retry-3", "in-call", "pausing", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c == 3", rel + [{"set": "c", "to": "c + 1"}, timer("step", "20 ms", "perf-paused")]),
  tr("final-lost-retry-4", "in-call", "pausing", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c == 4", rel + [{"set": "c", "to": "c + 1"}, timer("step", "25 ms", "perf-paused")]),
  tr("final-lost-retry-5", "in-call", "pausing", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c == 5", rel + [{"set": "c", "to": "c + 1"}, timer("step", "30 ms", "perf-paused")]),
  tr("final-lost-retry-6", "in-call", "pausing", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c == 6", rel + [{"set": "c", "to": "c + 1"}, timer("step", "35 ms", "perf-paused")]),
  tr("final-lost-retry-7", "in-call", "pausing", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c == 7", rel + [{"set": "c", "to": "c + 1"}, timer("step", "40 ms", "perf-paused")]),
  tr("final-lost-fail", "in-call", "between", "perf-call-done", f"call == 'final' && {T}.revision != rev0 && c >= 8", rel + finish("failed") + [timer("step", gap["end"], "perf-next")]),
  # the commit: applied by the tenant while the lock is held, or lost
  tr("commit-apply", "in-call", "committing", "perf-call-done", f"call == 'commit' && {T}.revision == rev0", [{"emit": "perf-commit"}]),
  tr("commit-lost-retry-0", "in-call", "pausing", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c == 0", rel + [{"set": "c", "to": "c + 1"}, timer("step", "5 ms", "perf-paused")]),
  tr("commit-lost-retry-1", "in-call", "pausing", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c == 1", rel + [{"set": "c", "to": "c + 1"}, timer("step", "10 ms", "perf-paused")]),
  tr("commit-lost-retry-2", "in-call", "pausing", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c == 2", rel + [{"set": "c", "to": "c + 1"}, timer("step", "15 ms", "perf-paused")]),
  tr("commit-lost-retry-3", "in-call", "pausing", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c == 3", rel + [{"set": "c", "to": "c + 1"}, timer("step", "20 ms", "perf-paused")]),
  tr("commit-lost-retry-4", "in-call", "pausing", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c == 4", rel + [{"set": "c", "to": "c + 1"}, timer("step", "25 ms", "perf-paused")]),
  tr("commit-lost-retry-5", "in-call", "pausing", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c == 5", rel + [{"set": "c", "to": "c + 1"}, timer("step", "30 ms", "perf-paused")]),
  tr("commit-lost-retry-6", "in-call", "pausing", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c == 6", rel + [{"set": "c", "to": "c + 1"}, timer("step", "35 ms", "perf-paused")]),
  tr("commit-lost-retry-7", "in-call", "pausing", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c == 7", rel + [{"set": "c", "to": "c + 1"}, timer("step", "40 ms", "perf-paused")]),
  tr("commit-lost-fail", "in-call", "between", "perf-call-done", f"call == 'commit' && {T}.revision != rev0 && c >= 8", rel + finish("failed") + [timer("step", gap["end"], "perf-next")]),
  tr("committed", "committing", "between", "perf-committed", None, rel + finish("ok") + [timer("step", gap["end"], "perf-next")]),
  tr("paused", "pausing", "gap", "perf-paused", None, [{"set": "call", "to": "'load'"}, {"set": "loads", "to": "0"}, timer("step", gap["load"], "perf-gap-done")]),
  tr("next", "between", "ticket", "perf-next", "n < m", begin),
  tr("all-done", "between", "done", "perf-next", "n >= m", []),
]
model = {
  "events": [{"id": "perf-config", "name": "perf-config", "payload": [{"name": "m", "type": "u32"}]},
             {"id": "perf-start", "name": "perf-start", "payload": [{"name": "client", "type": "string"}]},
             {"id": "perf-ticket", "name": "perf-ticket"},
             {"id": "perf-ticket-issued", "name": "perf-ticket-issued", "payload": [{"name": "request", "type": "u32"}]}]
            + [{"id": e, "name": e} for e in [ "perf-gap-done", "perf-locked", "perf-call-done", "perf-commit", "perf-committed", "perf-paused", "perf-next"]]
            + [{"id": "perf-config", "name": "perf-config"}][:0]
            + [{"id": e, "name": e, "payload": [{"name": "request", "type": "u32"}]} for e in ["perf-req", "perf-ok", "perf-failed"]],
  "resources": [{"id": "perf-tenant-lock", "kind": "pool", "capacity": 1, "discipline": "fifo",
                 "handoff": {"wake": WAKE},
                 "source": {"kind": "measurement", "ref": "one exclusive resource per tenant: the working set's per-tenant lock and the adapter's per-tenant connection (crates/storage-api/src/resident.rs, Lock scope)"}}],
  "behaviors": [
    {"id": C, "name": "Commit path of one writer (optimistic, current design)", "subject": "runtime", "initial": "idle",
     "instances": {"key": "client", "max": 1000},
     "variables": [{"name": n, "type": ("string" if isinstance(v, str) else "number"), "initial": v} for n, v in [("c", 0), ("rev0", 0), ("loads", 0), ("call", "prefix"), ("n", 0), ("m", 1), ("req", 0)]],
     "states": [{"id": s, "name": s} for s in ["idle", "ticket", "gap", "wait-lock", "in-call", "committing", "pausing", "between", "done"]],
     "transitions": transitions},
    {"id": T, "name": "Tenant revision", "subject": "runtime", "initial": "live",
     "variables": [{"name": "revision", "type": "number", "initial": 0}, {"name": "tickets", "type": "number", "initial": 0}],
     "states": [{"id": "live", "name": "live"}],
     "transitions": [{"id": "perf-admit", "from": "live", "to": "live", "on": "perf-req", "effects": []},
                     {"id": "perf-issue", "from": "live", "to": "live", "on": "perf-ticket",
                      "effects": [{"set": "tickets", "to": "tickets + 1"}, {"emit": "perf-ticket-issued", "target": "reply", "payload": {"request": "tickets + 1"}}]},{"id": "perf-bump", "from": "live", "to": "live", "on": "perf-commit",
                      "effects": [{"set": "revision", "to": "revision + 1"}, {"emit": "perf-committed", "target": "reply"}]}]},
  ],
  "requestClasses": [{"id": "perf-write", "start": {"event": "perf-req"}, "key": "request",
                      "ends": [{"event": "perf-ok", "outcome": "ok"}, {"event": "perf-failed", "outcome": "error"}]}],
}
def scenario(sid, workers, m):
    return {"id": sid, "name": sid, "behaviors": [C, T], "workloads": [f"perf-{workers}"], "seed": "4741",
            "timeUnit": "us", "horizon": "60 s", "maxSteps": 20000000, "output": "metrics",
            "steps": [{"at": 0, "event": "perf-config", "payload": {"m": m}}],
            "metrics": {"quantiles": ["0.5", "0.9", "0.99"]}}
sizes = [8, 16, 32, 64, 128, 256, 1000]
model["workloads"] = [{"id": f"perf-{w}", "kind": "population", "event": "perf-start", "count": w, "behavior": C,
                       "start": {"event": "perf-start", "at": "1 us"}} for w in sizes]
model["scenarios"] = [scenario(f"perf-burst-{w}", w, 1) for w in sizes] + [scenario(f"perf-sustained-{w}", w, 640 // w) for w in [16, 32, 64]]
json.dump(model, open(sys.argv[1], 'w'), indent=1)
print('wrote', sys.argv[1], len(transitions), 'transitions')
