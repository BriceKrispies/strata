"""The performance model of the proposed design (one writer per tenant, D-PERF-1 to D-PERF-3): the
tenant's writer decides intents one at a time in arrival order on the state in memory, and the log
appends decided entries in batches, one transaction and one fsync each (group commit); a write is
answered once its entry is durable (TWR-003).

What each step costs, and where it comes from:

  request handling     the CPU of the code before each point of today's request outside the store
                       (profile gaps: load_at, doc_get, tenant_plan, stored_bytes, end), on any core
  quota, idempotency   in memory in this design: not measured. Default: no cost. --checks-cost
                       charges them what today's store calls for them cost (the CPU of doc_get,
                       tenant_plan and stored_bytes), an upper bound
  decide               on the writer (one at a time) and a core: the CPU of the kernel transition and
                       of building the commit in today's code (profile gaps before segment_catalog and
                       before commit_with_segments)
  append               a batch of k entries in one SQLite transaction (WAL, synchronous = FULL), measured
                       by append_bench on this machine: wall time base + per-entry x k, fitted, plus a
                       residual drawn from the measured spread. The append is not split into CPU and
                       I/O: its CPU share is measured and reported, and it holds no core here
  deadline             the request's 30 s deadline (STRATA_REQUEST_TIMEOUT_SECS): a write not answered
                       by then is a timeout

  --serial appends one entry at a time (no group commit), to show what the batching contributes.

Usage: gen_after.py <out.json> [--serial] [--checks-cost] [--entry-bytes 512|2048|8192]
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
prof = json.load(open(os.path.join(HERE, '..', 'results', 'v2', 'profile.json')))
calls = {(e['call'], e['failed']): e['samples'] for e in prof['calls']}
gaps = prof['gaps']
fit = json.load(open(os.path.join(HERE, 'results', 'append-fit.json')))
args = sys.argv[1:]
out = args[0]
serial = '--serial' in args
checks_cost = '--checks-cost' in args
entry_bytes = args[args.index('--entry-bytes') + 1] if '--entry-bytes' in args else '2048'
af = fit[entry_bytes]

SRC = {"kind": "measurement", "ref": "crates/contention-lab/results/v2/profile.json (strata repository): real runs at 2 and 4 concurrent writers"}
ASRC = {"kind": "measurement", "ref": f"crates/contention-lab/exegra/results/append-fit.json: append_bench on this machine, {entry_bytes}-byte entries"}
def sub(xs, k=48):
    xs = sorted(xs)
    return xs if len(xs) <= k else [xs[int(i * (len(xs) - 1) / (k - 1))] for i in range(k)]
def emp(ns_list, src=SRC):
    return {"empirical": {"samples": [f"{max(0, round(x / 1000))} us" for x in sub(ns_list)]}, "source": src}
def gap(point): return emp(gaps[point])
def cpu_of(*names):  # the sum of independent draws is not expressible; pair by rank (comonotone), an upper spread
    lists = [sorted(c for (c, w) in calls[(n, False)]) for n in names]
    k = min(len(l) for l in lists)
    return emp([sum(l[int(i * (len(l) - 1) / max(1, k - 1))] for l in lists) for i in range(k)])
def ranked_sum(*point_lists):
    lists = [sorted(p) for p in point_lists]
    k = min(len(l) for l in lists)
    return [sum(l[int(i * (len(l) - 1) / max(1, k - 1))] for l in lists) for i in range(k)]

C, T, W, LOG, CPU = "perf-client", "perf-tenant", "perf-writer", "perf-log", "perf-cpu"
HANDLING = emp(ranked_sum(gaps['load_at'], gaps['doc_get'], gaps['tenant_plan'], gaps['stored_bytes']))
DECIDE = emp(ranked_sum(gaps['segment_catalog'], gaps['commit_with_segments']))
CHECKS = cpu_of('doc_get', 'tenant_plan', 'stored_bytes')
# the spread of the measured appends about the fit, shifted to start at 0 (the fit's base is lowered by as much)
RESIDUAL = {"empirical": {"samples": [f"{round(x)} us" for x in af['residual_us']]}, "source": ASRC}

transitions = []
def tr(tid, frm, to, on, guard=None, effects=()):
    t = {"id": f"perf-t-{tid}", "from": frm, "to": to, "on": on, "effects": list(effects)}
    if guard: t["guard"] = guard
    transitions.append(t)

tr("config", "idle", "idle", "perf-config", effects=[{"set": "m", "to": "event.m"}])
tr("start", "idle", "ticket", "perf-start", effects=[{"set": "n", "to": "0"}, {"emit": "perf-ticket"}])
# the request is handled on its own thread (a core), then goes to the tenant's writer
tr("ticketed", "ticket", "handling", "perf-ticket-issued", effects=[
    {"set": "req", "to": "event.request"}, {"emit": "perf-req", "payload": {"request": "event.request"}},
    {"timer": "deadline", "after": "30 s", "emit": "perf-deadline"},
    {"use": CPU, "demand": HANDLING, "then": "perf-handled"}])
tr("handled", "handling", "queued", "perf-handled", effects=[{"acquire": W, "then": "perf-writer-free"}])
# the writer decides it (and checks quota and idempotency, in memory), on a core
if checks_cost:
    tr("checks", "queued", "checking", "perf-writer-free", effects=[{"use": CPU, "demand": CHECKS, "then": "perf-checked"}])
    tr("decide", "checking", "deciding", "perf-checked", effects=[{"use": CPU, "demand": DECIDE, "then": "perf-decided"}])
else:
    tr("decide", "queued", "deciding", "perf-writer-free", effects=[{"use": CPU, "demand": DECIDE, "then": "perf-decided"}])
# decided: the writer moves to the next intent; the entry goes to the log, which numbers it
tr("decided", "deciding", "joining", "perf-decided", effects=[{"release": W}, {"emit": "perf-append"}])
tr("numbered", "joining", "awaiting", "perf-seq", effects=[{"set": "seq", "to": "event.seq"}])
# answered once its entry is durable; a write not answered by its deadline is a timeout
tr("durable", "awaiting", "between", "perf-flushed", "event.upto >= seq",
   [{"cancel": "deadline"}, {"emit": "perf-ok", "payload": {"request": "req"}}, {"set": "n", "to": "n + 1"},
    {"use": CPU, "demand": gap("end"), "then": "perf-ended"}])
for s in ["handling", "queued", "checking", "deciding", "joining", "awaiting"]:
    if s == "checking" and not checks_cost: continue
    tr(f"deadline-{s}", s, "between", "perf-deadline", None,
       [{"emit": "perf-timeout", "payload": {"request": "req"}}, {"set": "n", "to": "n + 1"}, {"use": CPU, "demand": gap("end"), "then": "perf-ended"}])
tr("next", "between", "ticket", "perf-ended", "n < m", [{"emit": "perf-ticket"}])
tr("all-done", "between", "done", "perf-ended", "n >= m", [])

# The log: entries are numbered as they arrive; an idle log starts an append of every waiting entry (at most
# maxBatch), and each append's time follows its size: base + perEntry x k, plus a drawn residual.
# Whole microseconds: the per-entry cost is in nanoseconds, rounded down (the language has no integer division).
per = f"k * {af['per_entry_ns']}"
append_delay = {"expr": f"{af['base_us']} + ({per} - ({per}) % 1000) / 1000 + jitter", "unit": "us"}
NEXT_K = "1" if serial else "decided - upto"
log = [
  {"id": "perf-log-number-idle", "from": "log-idle", "to": "log-flushing", "on": "perf-append",
   "effects": [{"set": "decided", "to": "decided + 1"}, {"emit": "perf-seq", "target": "reply", "payload": {"seq": "decided"}},
               {"set": "k", "to": "1"}, {"set": "upto", "to": "durable + 1"}, {"set": "jitter", "to": {"sample": RESIDUAL}},
               {"timer": "flush", "after": append_delay, "emit": "perf-log-flushed"}]},
  {"id": "perf-log-number-busy", "from": "log-flushing", "to": "log-flushing", "on": "perf-append",
   "effects": [{"set": "decided", "to": "decided + 1"}, {"emit": "perf-seq", "target": "reply", "payload": {"seq": "decided"}}]},
  {"id": "perf-log-done-more", "from": "log-flushing", "to": "log-flushing", "on": "perf-log-flushed", "guard": "decided > upto",
   "effects": [{"set": "durable", "to": "upto"}, {"emit": "perf-flushed", "payload": {"upto": "upto"}},
               {"set": "k", "to": NEXT_K}, {"set": "upto", "to": "upto + k"},
               {"set": "jitter", "to": {"sample": RESIDUAL}}, {"set": "appends", "to": "appends + 1"},
               {"timer": "flush", "after": append_delay, "emit": "perf-log-flushed"}]},
  {"id": "perf-log-done-idle", "from": "log-flushing", "to": "log-idle", "on": "perf-log-flushed", "guard": "decided <= upto",
   "effects": [{"set": "durable", "to": "upto"}, {"set": "appends", "to": "appends + 1"}, {"emit": "perf-flushed", "payload": {"upto": "upto"}}]},
]

model = {
  "events": [{"id": "perf-config", "name": "perf-config", "payload": [{"name": "m", "type": "u32"}]},
             {"id": "perf-start", "name": "perf-start", "payload": [{"name": "client", "type": "string"}]},
             {"id": "perf-ticket", "name": "perf-ticket"},
             {"id": "perf-ticket-issued", "name": "perf-ticket-issued", "payload": [{"name": "request", "type": "u32"}]},
             {"id": "perf-seq", "name": "perf-seq", "payload": [{"name": "seq", "type": "u32"}]},
             {"id": "perf-flushed", "name": "perf-flushed", "payload": [{"name": "upto", "type": "u32"}]}]
            + [{"id": e, "name": e} for e in ["perf-handled", "perf-writer-free", "perf-checked", "perf-decided", "perf-append",
                                              "perf-log-flushed", "perf-deadline", "perf-ended"]]
            + [{"id": e, "name": e, "payload": [{"name": "request", "type": "u32"}]} for e in ["perf-req", "perf-ok", "perf-timeout"]],
  "resources": [
    {"id": W, "kind": "pool", "capacity": 1, "discipline": "fifo",
     "source": {"kind": "assumed", "ref": "the proposed design (D-PERF-1): one writer per tenant decides its intents one at a time, in arrival order; handed over at once (a queue, not a contended mutex)"}},
    {"id": CPU, "kind": "threads", "capacity": 4, "discipline": "fifo",
     "source": {"kind": "measurement", "ref": "the 4 cores of the machine the profile and the append benchmark were recorded on (nproc)"}}],
  "behaviors": [
    {"id": C, "name": "Writes of one client (one writer per tenant, proposed)", "subject": "runtime", "initial": "idle",
     "instances": {"key": "client", "max": 1000},
     "variables": [{"name": n, "type": "number", "initial": 0} for n in ["n", "req", "seq"]] + [{"name": "m", "type": "number", "initial": 1}],
     "states": [{"id": s, "name": s} for s in ["idle", "ticket", "handling", "queued", "checking", "deciding", "joining", "awaiting", "between", "done"]],
     "transitions": transitions},
    {"id": T, "name": "Request numbers", "subject": "runtime", "initial": "live",
     "variables": [{"name": "tickets", "type": "number", "initial": 0}],
     "states": [{"id": "live", "name": "live"}],
     "transitions": [{"id": "perf-admit", "from": "live", "to": "live", "on": "perf-req", "effects": []},
                     {"id": "perf-issue", "from": "live", "to": "live", "on": "perf-ticket",
                      "effects": [{"set": "tickets", "to": "tickets + 1"}, {"emit": "perf-ticket-issued", "target": "reply", "payload": {"request": "tickets + 1"}}]}]},
    {"id": LOG, "name": "The tenant's log (group commit)" if not serial else "The tenant's log (one entry per append)", "subject": "runtime", "initial": "log-idle",
     "variables": [{"name": n, "type": "number", "initial": 0} for n in ["decided", "durable", "upto", "k", "jitter", "appends"]],
     "states": [{"id": "log-idle", "name": "idle"}, {"id": "log-flushing", "name": "appending"}],
     "transitions": log},
  ],
  "requestClasses": [{"id": "perf-write", "start": {"event": "perf-req"}, "key": "request",
                      "ends": [{"event": "perf-ok", "outcome": "ok"}, {"event": "perf-timeout", "outcome": "timeout"}]},
                     {"id": "perf-all", "start": {"event": "perf-req"}, "key": "request",
                      "ends": [{"event": "perf-ok", "outcome": "ok"}, {"event": "perf-timeout", "outcome": "ok"}]}],
}
SIZES = [8, 16, 32, 64, 128, 256]
SUSTAINED = {16: 40, 32: 20, 64: 10}
model["workloads"] = [{"id": f"perf-{w}", "kind": "population", "event": "perf-start", "count": w, "behavior": C,
                       "start": {"event": "perf-start", "at": "1 us"}} for w in SIZES]
def scenario(sid, workers, m):
    return {"id": sid, "name": sid, "behaviors": [C, T, LOG], "workloads": [f"perf-{workers}"], "seed": "4741",
            "timeUnit": "us", "horizon": "60 s", "maxSteps": 20000000, "output": "metrics",
            "steps": [{"at": 0, "event": "perf-config", "payload": {"m": m}}], "metrics": {"quantiles": ["0.5", "0.9", "0.99"]}}
model["scenarios"] = [scenario(f"perf-burst-{w}", w, 1) for w in SIZES] + [scenario(f"perf-sustained-{w}", w, m) for w, m in SUSTAINED.items()]
json.dump(model, open(out, 'w'), indent=1)
print('wrote', out, len(transitions), 'client transitions', 'serial' if serial else 'group commit', 'checks cost' if checks_cost else '', entry_bytes, 'bytes')
