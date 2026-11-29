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
                       by append_bench on this machine (results/append.jsonl): an append of k entries
                       takes a draw from the samples of the measured batch size at or above k (1, 2, 4,
                       ... 256: rounded up, so pessimistic); beyond 256 the slope between the medians
                       at 128 and 256 is added per entry. The append is not split into CPU and I/O: its
                       CPU share (about 40%) is reported, and it holds no core here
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
bench = [json.loads(l) for l in open(os.path.join(HERE, 'results', 'append.jsonl')) if l.startswith('{')]
args = sys.argv[1:]
out = args[0]
serial = '--serial' in args
checks_cost = '--checks-cost' in args
entry_bytes = args[args.index('--entry-bytes') + 1] if '--entry-bytes' in args else '2048'
runs = {r['batch']: [w for c, w in r['samples_cpu_wall_ns']] for r in bench if r['entry_bytes'] == int(entry_bytes)}
BUCKETS = sorted(runs)
med = lambda k: sorted(runs[k])[len(runs[k]) // 2]
SLOPE_NS = round((med(BUCKETS[-1]) - med(BUCKETS[-2])) / (BUCKETS[-1] - BUCKETS[-2]))

SRC = {"kind": "measurement", "ref": "crates/contention-lab/results/v2/profile.json (strata repository): real runs at 2 and 4 concurrent writers"}
ASRC = {"kind": "measurement", "ref": f"crates/contention-lab/exegra/results/append.jsonl: append_bench on this machine, {entry_bytes}-byte entries"}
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
def append_dist(k): return emp(runs[k], ASRC)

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

# The log: entries are numbered as they arrive; an idle log starts an append of every waiting entry (one at a time
# with --serial). Its time is drawn from the measured appends of the batch size at or above it.
def appending(kexpr, guard_extra, ident, to, extra_effects):
    """One transition per measured batch size: the append of k = kexpr entries."""
    out, lo = [], 1
    for idx, b in enumerate(BUCKETS):
        last = idx == len(BUCKETS) - 1
        cond = f"{kexpr} >= {lo}" + ("" if last else f" && {kexpr} <= {b}")
        if last:
            per = f"(({kexpr}) - {b}) * {SLOPE_NS}"
            delay = [{"set": "jitter", "to": {"sample": append_dist(b)}},
                     {"timer": "flush", "after": {"expr": f"jitter + ({per} - ({per}) % 1000) / 1000", "unit": "us"}, "emit": "perf-log-flushed"}]
        else:
            delay = [{"timer": "flush", "after": append_dist(b), "emit": "perf-log-flushed"}]
        g = " && ".join(x for x in [guard_extra, cond] if x)
        out.append({"id": f"{ident}-{b}", "from": ident_from[ident], "to": to, "on": ident_on[ident], "guard": g,
                    "effects": extra_effects + [{"set": "k", "to": kexpr}, {"set": "upto", "to": f"upto + k" if ident != "perf-log-start" else "durable + 1"}] + delay})
        lo = b + 1
        if kexpr == "1": break
    return out
NEXT_K = "1" if serial else "decided - upto"
ident_from = {"perf-log-start": "log-idle", "perf-log-next": "log-flushing"}
ident_on = {"perf-log-start": "perf-append", "perf-log-next": "perf-log-flushed"}
log = (appending("1", None, "perf-log-start", "log-flushing",
                 [{"set": "decided", "to": "decided + 1"}, {"emit": "perf-seq", "target": "reply", "payload": {"seq": "decided"}}])
  + [{"id": "perf-log-number-busy", "from": "log-flushing", "to": "log-flushing", "on": "perf-append",
      "effects": [{"set": "decided", "to": "decided + 1"}, {"emit": "perf-seq", "target": "reply", "payload": {"seq": "decided"}}]}]
  + appending(NEXT_K, "decided > upto", "perf-log-next", "log-flushing",
              [{"set": "durable", "to": "upto"}, {"set": "appends", "to": "appends + 1"}, {"emit": "perf-flushed", "payload": {"upto": "upto"}}])
  + [{"id": "perf-log-done-idle", "from": "log-flushing", "to": "log-idle", "on": "perf-log-flushed", "guard": "decided <= upto",
      "effects": [{"set": "durable", "to": "upto"}, {"set": "appends", "to": "appends + 1"}, {"emit": "perf-flushed", "payload": {"upto": "upto"}}]}])
for x in log:
    if x.get("guard") is None: x.pop("guard", None)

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
     "states": [{"id": s, "name": s} for s in ["idle", "ticket", "handling", "queued"] + (["checking"] if checks_cost else []) + ["deciding", "joining", "awaiting", "between", "done"]],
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
print('wrote', out, len(transitions), 'client transitions,', len(log), 'log transitions,', 'serial' if serial else 'group commit', 'checks cost' if checks_cost else '', entry_bytes, 'bytes')
