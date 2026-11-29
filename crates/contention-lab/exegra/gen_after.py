"""The performance model of the proposed design (one writer per tenant, D-PERF-1 to D-PERF-3): the
tenant's writer decides intents one at a time in arrival order on the state in memory, and the log
appends decided entries in batches, one transaction and one fsync each (group commit); a write is
answered once its entry is durable (TWR-003). The design is not built: this composes measured costs.

What each step costs, and where it comes from:

  request handling     the CPU of the code before each point of today's request outside the store
                       (profile gaps: load_at, doc_get, tenant_plan, stored_bytes, end), on any core
  quota, idempotency   in memory in this design: not measured. Default: no cost. --checks-cost
                       charges them what today's store calls for them cost (the CPU of doc_get,
                       tenant_plan and stored_bytes), an upper bound
  decide               on the writer (one at a time) and a core: the CPU of the kernel transition in
                       today's code (profile gap before segment_catalog, and the 2 us before the commit)
  commit work          building the entry, applying the delta to the state the writer and readers
                       hold, sealing, the journal, events and outbox rows: today's commit spends its CPU
                       (commit_with_segments, about 350 us) on these and on writing rows the log append
                       replaces. How much of it remains is not known: --commit-cpu F charges F times
                       that CPU on the writer for each intent (the sweep runs 0, 0.4 and 1)
  append               a batch of k entries in one SQLite transaction (WAL, synchronous = FULL), measured
                       by append_bench on this machine (results/append.jsonl, shuffled rounds on a
                       table of 20,000 entries): an append of k entries draws from the measured batch
                       size at or above k whose median is the largest among the sizes up to it (so at
                       least the cost measured for any smaller batch: rounded up); beyond 256 the slope
                       between the medians at 128 and 256 is added per entry. Its CPU runs on a core,
                       its I/O beside them (drawn independently)
  deadline             the request's 30 s deadline (STRATA_REQUEST_TIMEOUT_SECS): a write not answered
                       by then is answered as a timeout; as in the runtime, the work is not cancelled

  --serial appends one entry at a time (no group commit), to show what the batching contributes.

Usage: gen_after.py <out.json> [--serial] [--checks-cost] [--commit-cpu F] [--entry-bytes 512|2048|8192]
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
commit_cpu = float(args[args.index('--commit-cpu') + 1]) if '--commit-cpu' in args else 0.0
entry_bytes = args[args.index('--entry-bytes') + 1] if '--entry-bytes' in args else '2048'
runs = {r['batch']: r['samples_cpu_wall_ns'] for r in bench if r['entry_bytes'] == int(entry_bytes)}
BUCKETS = sorted(runs)
med = lambda k: sorted(w for c, w in runs[k])[len(runs[k]) // 2]
# rounded up: each batch size takes the samples of the size, up to it, with the largest median
ENVELOPE = {}
for b in BUCKETS:
    ENVELOPE[b] = max((x for x in BUCKETS if x <= b), key=med)
SLOPE_NS = max(0, round((med(BUCKETS[-1]) - med(BUCKETS[-2])) / (BUCKETS[-1] - BUCKETS[-2])))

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
COMMIT_WORK = emp([commit_cpu * c for (c, w) in calls[('commit_with_segments', False)]],
                  {"kind": "assumed", "ref": f"{commit_cpu} x the CPU of today's commit_with_segments (crates/contention-lab/results/v2/profile.json): how much of today's commit work remains in the design is not known"})
def append_cpu(b): return emp([c for c, w in runs[ENVELOPE[b]]], ASRC)
def append_io(b): return emp([max(0, w - c) for c, w in runs[ENVELOPE[b]]], ASRC)

transitions = []
def tr(tid, frm, to, on, guard=None, effects=()):
    t = {"id": f"perf-t-{tid}", "from": frm, "to": to, "on": on, "effects": list(effects)}
    if guard: t["guard"] = guard
    transitions.append(t)

tr("config", "idle", "idle", "perf-config", effects=[{"set": "m", "to": "event.m"}])
tr("start", "idle", "ticket", "perf-start", effects=[{"set": "n", "to": "0"}, {"emit": "perf-ticket"}])
# the request is handled on its own thread (a core), then goes to the tenant's writer
tr("ticketed", "ticket", "handling", "perf-ticket-issued", effects=[
    {"set": "req", "to": "event.request"}, {"set": "late", "to": "false"}, {"emit": "perf-req", "payload": {"request": "event.request"}},
    {"timer": "deadline", "after": "30 s", "emit": "perf-deadline"},
    {"use": CPU, "demand": HANDLING, "then": "perf-handled"}])
tr("handled", "handling", "queued", "perf-handled", effects=[{"acquire": W, "then": "perf-writer-free"}])
# the writer checks quota and idempotency (in memory), decides, and does the commit work, on a core
steps = (["checking"] if checks_cost else []) + ["deciding"] + (["committing"] if commit_cpu > 0 else [])
demand = {"checking": CHECKS, "deciding": DECIDE, "committing": COMMIT_WORK}
prev, on = "queued", "perf-writer-free"
for s in steps:
    tr(f"to-{s}", prev, s, on, effects=[{"use": CPU, "demand": demand[s], "then": "perf-step-done"}])
    prev, on = s, "perf-step-done"
# done: the writer moves to the next intent; the entry goes to the log, which numbers it
tr("decided", prev, "joining", on, effects=[{"release": W}, {"emit": "perf-append"}])
tr("numbered", "joining", "awaiting", "perf-seq", effects=[{"set": "seq", "to": "event.seq"}])
# durable: the code after the last step runs (CPU), then the reply (none if the deadline answered it)
tr("durable", "awaiting", "ending", "perf-flushed", "event.upto >= seq",
   [{"cancel": "deadline"}, {"set": "n", "to": "n + 1"}, {"use": CPU, "demand": gap("end"), "then": "perf-ended"}])
# the deadline answers the request as a timeout and cancels nothing: the write goes on
for s in ["handling", "queued"] + steps + ["joining", "awaiting"]:
    tr(f"deadline-{s}", s, s, "perf-deadline", None, [{"set": "late", "to": "true"}, {"emit": "perf-timeout", "payload": {"request": "req"}}])
for nxt, g in [("ticket", "n < m"), ("done", "n >= m")]:
    tr(f"reply-{nxt}", "ending", nxt, "perf-ended", f"{g} && !late",
       [{"emit": "perf-ok", "payload": {"request": "req"}}] + ([{"emit": "perf-ticket"}] if nxt == "ticket" else []))
    tr(f"late-{nxt}", "ending", nxt, "perf-ended", f"{g} && late", [{"emit": "perf-ticket"}] if nxt == "ticket" else [])
CLIENT_STATES = ["idle", "ticket", "handling", "queued"] + steps + ["joining", "awaiting", "ending", "done"]

# The log: entries are numbered as they arrive; an idle log starts an append of every waiting entry (one at a time
# with --serial). The append's CPU runs on a core, then its I/O; both drawn for the batch size, rounded up.
NEXT_K = "1" if serial else "decided - upto"
log = []
def start_append(ident, frm, on, kexpr, guard_extra, pre, upto):
    lo = 1
    for idx, b in enumerate(BUCKETS):
        last = idx == len(BUCKETS) - 1
        cond = f"{kexpr} >= {lo}" + ("" if last else f" && {kexpr} <= {b}")
        g = " && ".join(x for x in [guard_extra, cond] if x)
        log.append({"id": f"{ident}-{b}", "from": frm, "to": "log-cpu", "on": on, "guard": g,
                    "effects": pre + [{"set": "k", "to": kexpr}, {"set": "upto", "to": upto}, {"set": "bucket", "to": str(b)},
                                      {"use": CPU, "demand": append_cpu(b), "then": "perf-log-cpu-done"}]})
        lo = b + 1
        if kexpr == "1": break
number = [{"set": "decided", "to": "decided + 1"}, {"emit": "perf-seq", "target": "reply", "payload": {"seq": "decided"}}]
start_append("perf-log-start", "log-idle", "perf-append", "1", None, number, "durable + 1")
log.append({"id": "perf-log-number-busy-cpu", "from": "log-cpu", "to": "log-cpu", "on": "perf-append", "effects": number})
log.append({"id": "perf-log-number-busy-io", "from": "log-io", "to": "log-io", "on": "perf-append", "effects": number})
for idx, b in enumerate(BUCKETS):
    if idx == len(BUCKETS) - 1:
        per = f"(k - {b}) * {SLOPE_NS}"
        io = [{"set": "jitter", "to": {"sample": append_io(b)}},
              {"timer": "flush", "after": {"expr": f"jitter + ({per} - ({per}) % 1000) / 1000", "unit": "us"}, "emit": "perf-log-flushed"}]
    else:
        io = [{"timer": "flush", "after": append_io(b), "emit": "perf-log-flushed"}]
    log.append({"id": f"perf-log-io-{b}", "from": "log-cpu", "to": "log-io", "on": "perf-log-cpu-done", "guard": f"bucket == {b}", "effects": io})
flushed = [{"set": "durable", "to": "upto"}, {"set": "appends", "to": "appends + 1"}, {"emit": "perf-flushed", "payload": {"upto": "upto"}}]
start_append("perf-log-next", "log-io", "perf-log-flushed", NEXT_K, "decided > upto", flushed, "upto + k")
log.append({"id": "perf-log-done-idle", "from": "log-io", "to": "log-idle", "on": "perf-log-flushed", "guard": "decided <= upto", "effects": flushed})
for x in log:
    if x.get("guard") is None: x.pop("guard", None)

model = {
  "events": [{"id": "perf-config", "name": "perf-config", "payload": [{"name": "m", "type": "u32"}]},
             {"id": "perf-start", "name": "perf-start", "payload": [{"name": "client", "type": "string"}]},
             {"id": "perf-ticket", "name": "perf-ticket"},
             {"id": "perf-ticket-issued", "name": "perf-ticket-issued", "payload": [{"name": "request", "type": "u32"}]},
             {"id": "perf-seq", "name": "perf-seq", "payload": [{"name": "seq", "type": "u32"}]},
             {"id": "perf-flushed", "name": "perf-flushed", "payload": [{"name": "upto", "type": "u32"}]}]
            + [{"id": e, "name": e} for e in ["perf-handled", "perf-writer-free", "perf-step-done", "perf-append",
                                              "perf-log-cpu-done", "perf-log-flushed", "perf-deadline", "perf-ended"]]
            + [{"id": e, "name": e, "payload": [{"name": "request", "type": "u32"}]} for e in ["perf-req", "perf-ok", "perf-timeout"]],
  "resources": [
    {"id": W, "kind": "pool", "capacity": 1, "discipline": "fifo",
     "source": {"kind": "assumed", "ref": "the proposed design (D-PERF-1): one writer per tenant decides its intents one at a time, in arrival order; handed over at once (a queue, not a contended mutex)"}},
    {"id": CPU, "kind": "threads", "capacity": 4, "discipline": "fifo",
     "source": {"kind": "measurement", "ref": "the 4 cores of the machine the profile and the append benchmark were recorded on (nproc)"}}],
  "behaviors": [
    {"id": C, "name": "Writes of one client (one writer per tenant, proposed)", "subject": "runtime", "initial": "idle",
     "instances": {"key": "client", "max": 10000},
     "variables": [{"name": n, "type": "number", "initial": 0} for n in ["n", "req", "seq"]] + [{"name": "m", "type": "number", "initial": 1}, {"name": "late", "type": "boolean", "initial": False}],
     "states": [{"id": s, "name": s} for s in CLIENT_STATES],
     "transitions": transitions},
    {"id": T, "name": "Request numbers", "subject": "runtime", "initial": "live",
     "variables": [{"name": "tickets", "type": "number", "initial": 0}],
     "states": [{"id": "live", "name": "live"}],
     "transitions": [{"id": "perf-admit", "from": "live", "to": "live", "on": "perf-req", "effects": []},
                     {"id": "perf-issue", "from": "live", "to": "live", "on": "perf-ticket",
                      "effects": [{"set": "tickets", "to": "tickets + 1"}, {"emit": "perf-ticket-issued", "target": "reply", "payload": {"request": "tickets + 1"}}]}]},
    {"id": LOG, "name": "The tenant's log (group commit)" if not serial else "The tenant's log (one entry per append)", "subject": "runtime", "initial": "log-idle",
     "variables": [{"name": n, "type": "number", "initial": 0} for n in ["decided", "durable", "upto", "k", "jitter", "appends", "bucket"]],
     "states": [{"id": "log-idle", "name": "idle"}, {"id": "log-cpu", "name": "appending (CPU)"}, {"id": "log-io", "name": "appending (I/O)"}],
     "transitions": log},
  ],
  "requestClasses": [{"id": "perf-write", "start": {"event": "perf-req"}, "key": "request",
                      "ends": [{"event": "perf-ok", "outcome": "ok"}, {"event": "perf-timeout", "outcome": "timeout"}]},
                     {"id": "perf-all", "start": {"event": "perf-req"}, "key": "request",
                      "ends": [{"event": "perf-ok", "outcome": "ok"}, {"event": "perf-timeout", "outcome": "ok"}]}],
}
SIZES = [8, 16, 32, 64, 128, 256]
SUSTAINED = {16: 40, 32: 20, 64: 10}
# TWR-009 asks for 5,000 writes per second. An open load at a rate: each writer starts at a uniform time in a window
# of 200 ms (rate x 0.2 writers), long enough to show a queue building; one second of writers costs the engine much
# more, since every append's durable notice is broadcast to every client instance.
RATES = [2500, 5000, 10000]
WINDOW_MS = 200
model["workloads"] = ([{"id": f"perf-{w}", "kind": "population", "event": "perf-start", "count": w, "behavior": C,
                        "start": {"event": "perf-start", "at": "1 us"}} for w in SIZES]
                      + [{"id": f"perf-arrivals-{r}", "kind": "population", "event": "perf-start", "count": r * WINDOW_MS // 1000, "behavior": C,
                          "start": {"event": "perf-start", "at": {"uniform": {"lo": "0 us", "hi": f"{WINDOW_MS} ms"}}}} for r in RATES])
def scenario(sid, workers, m):
    return {"id": sid, "name": sid, "behaviors": [C, T, LOG], "workloads": [f"perf-{workers}"], "seed": "4741",
            "timeUnit": "us", "horizon": "60 s", "maxSteps": 20000000, "output": "metrics",
            "steps": [{"at": 0, "event": "perf-config", "payload": {"m": m}}], "metrics": {"quantiles": ["0.5", "0.9", "0.99"]}}
def rate_scenario(r):
    s = scenario(f"perf-rate-{r}", 0, 1); s["workloads"] = [f"perf-arrivals-{r}"]; return s
model["scenarios"] = ([scenario(f"perf-burst-{w}", w, 1) for w in SIZES] + [scenario(f"perf-sustained-{w}", w, m) for w, m in SUSTAINED.items()]
                      + [rate_scenario(r) for r in RATES])
json.dump(model, open(out, 'w'), indent=1)
print('wrote', out, len(transitions), 'client transitions,', len(log), 'log transitions,', 'serial' if serial else 'group commit', 'checks cost' if checks_cost else '', 'commit cpu', commit_cpu, entry_bytes, 'bytes')
