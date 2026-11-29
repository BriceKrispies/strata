"""Performance model of the proposed design: one writer per tenant decides intents in order and the log
appends each batch with one fsync (group commit). Same clients, workloads and request class as the
current-design model, so the two are compared on the same scenarios."""
import json, sys
sys.argv_out = sys.argv[1]
import os
_here = os.path.dirname(os.path.abspath(__file__))
exec(open(os.path.join(_here, 'gen_model.py')).read().split("C = \"perf-client\"")[0].replace("sys.argv[1]", "'/dev/null'"))
C = "perf-client"; W = "perf-writer"; LOG = "perf-log"
DECIDE = {"empirical": {"samples": ["25 us", "27 us", "28 us", "29 us", "30 us", "31 us", "33 us", "36 us"]},
          "source": {"kind": "measurement", "ref": "kernel transition on a partial snapshot, 8-34 us, flat from 1k to 50k records (kbench, this session); apply with persistent maps assumed to add little"}}
APPEND = cost["commit-ok"]  # one append of a batch: the measured commit (rows written and fsync), per batch, not per intent
def tr(i, frm, to, on, guard=None, effects=()):
    t = {"id": f"perf-t-{i}", "from": frm, "to": to, "on": on, "effects": list(effects)}
    if guard: t["guard"] = guard
    return t
def timer(name, after, ev): return {"timer": name, "after": after, "emit": ev}
client = [
  tr("config", "idle", "idle", "perf-config", effects=[{"set": "m", "to": "event.m"}]),
  tr("start", "idle", "ticket", "perf-start", effects=[{"set": "n", "to": "0"}, {"emit": "perf-ticket"}]),
  # the request goes to the tenant's writer, which decides in arrival order (one at a time)
  tr("ticketed", "ticket", "deciding", "perf-ticket-issued", effects=[{"set": "req", "to": "event.request"},
      {"emit": "perf-req", "payload": {"request": "event.request"}},
      {"use": W, "demand": DECIDE, "then": "perf-decided"}]),
  # decided: its delta joins the log's open batch; the reply waits for that batch to be durable
  tr("decided", "deciding", "joining", "perf-decided", effects=[{"emit": "perf-append"}]),
  tr("joined", "joining", "awaiting", "perf-batch", effects=[{"set": "mybatch", "to": "event.batch"}]),
  tr("durable", "awaiting", "between", "perf-flushed", "event.batch >= mybatch",
     [{"emit": "perf-ok", "payload": {"request": "req"}}, {"set": "n", "to": "n + 1"}, timer("step", gap["end"], "perf-next")]),
  tr("next", "between", "ticket", "perf-next", "n < m", [{"emit": "perf-ticket"}]),
  tr("all-done", "between", "done", "perf-next", "n >= m", []),
]
log = [
  # an entry joins the open batch; an idle log starts appending it at once
  {"id": "perf-log-join-idle", "from": "log-idle", "to": "log-flushing", "on": "perf-append",
   "effects": [{"set": "flushing", "to": "batch"}, {"emit": "perf-batch", "target": "reply", "payload": {"batch": "batch"}},
               {"set": "batch", "to": "batch + 1"}, {"set": "pending", "to": "0"}, timer("flush", APPEND, "perf-log-flushed")]},
  {"id": "perf-log-join-busy", "from": "log-flushing", "to": "log-flushing", "on": "perf-append",
   "effects": [{"set": "pending", "to": "pending + 1"}, {"emit": "perf-batch", "target": "reply", "payload": {"batch": "batch"}}]},
  # a batch is durable: every client waiting on it (or an earlier one) is answered; a waiting batch starts
  {"id": "perf-log-done-more", "from": "log-flushing", "to": "log-flushing", "on": "perf-log-flushed", "guard": "pending > 0",
   "effects": [{"emit": "perf-flushed", "payload": {"batch": "flushing"}}, {"set": "flushing", "to": "batch"},
               {"set": "batch", "to": "batch + 1"}, {"set": "pending", "to": "0"}, timer("flush", APPEND, "perf-log-flushed")]},
  {"id": "perf-log-done-idle", "from": "log-flushing", "to": "log-idle", "on": "perf-log-flushed", "guard": "pending == 0",
   "effects": [{"emit": "perf-flushed", "payload": {"batch": "flushing"}}]},
]
model = {
  "events": [{"id": "perf-config", "name": "perf-config", "payload": [{"name": "m", "type": "u32"}]},
             {"id": "perf-start", "name": "perf-start", "payload": [{"name": "client", "type": "string"}]},
             {"id": "perf-ticket", "name": "perf-ticket"},
             {"id": "perf-ticket-issued", "name": "perf-ticket-issued", "payload": [{"name": "request", "type": "u32"}]},
             {"id": "perf-decided", "name": "perf-decided"}, {"id": "perf-append", "name": "perf-append"},
             {"id": "perf-batch", "name": "perf-batch", "payload": [{"name": "batch", "type": "u32"}]},
             {"id": "perf-log-flushed", "name": "perf-log-flushed"},
             {"id": "perf-flushed", "name": "perf-flushed", "payload": [{"name": "batch", "type": "u32"}]},
             {"id": "perf-next", "name": "perf-next"}]
            + [{"id": e, "name": e, "payload": [{"name": "request", "type": "u32"}]} for e in ["perf-req", "perf-ok"]],
  "resources": [{"id": W, "kind": "threads", "capacity": 1, "discipline": "fifo",
                 "source": {"kind": "assumed", "ref": "the proposed design: one writer per tenant decides its intents one at a time, in arrival order"}}],
  "behaviors": [
    {"id": C, "name": "Writes of one client (single writer per tenant, proposed design)", "subject": "runtime", "initial": "idle",
     "instances": {"key": "client", "max": 1000},
     "variables": [{"name": n, "type": ("string" if isinstance(v, str) else "number"), "initial": v} for n, v in [("n", 0), ("m", 1), ("req", 0), ("mybatch", 0)]],
     "states": [{"id": s, "name": s} for s in ["idle", "ticket", "deciding", "joining", "awaiting", "between", "done"]],
     "transitions": client},
    {"id": "perf-tenant", "name": "Request numbers", "subject": "runtime", "initial": "live",
     "variables": [{"name": "tickets", "type": "number", "initial": 0}],
     "states": [{"id": "live", "name": "live"}],
     "transitions": [{"id": "perf-admit", "from": "live", "to": "live", "on": "perf-req", "effects": []},
                     {"id": "perf-issue", "from": "live", "to": "live", "on": "perf-ticket",
                      "effects": [{"set": "tickets", "to": "tickets + 1"}, {"emit": "perf-ticket-issued", "target": "reply", "payload": {"request": "tickets + 1"}}]}]},
    {"id": LOG, "name": "The tenant's log: group commit", "subject": "runtime", "initial": "log-idle",
     "variables": [{"name": "batch", "type": "number", "initial": 1}, {"name": "pending", "type": "number", "initial": 0}, {"name": "flushing", "type": "number", "initial": 0}],
     "states": [{"id": "log-idle", "name": "idle"}, {"id": "log-flushing", "name": "flushing"}],
     "transitions": log},
  ],
  "requestClasses": [{"id": "perf-write", "start": {"event": "perf-req"}, "key": "request",
                      "ends": [{"event": "perf-ok", "outcome": "ok"}]}],
}
sizes = [8, 16, 32, 64, 128, 256, 1000]
model["workloads"] = [{"id": f"perf-{w}", "kind": "population", "event": "perf-start", "count": w, "behavior": C,
                       "start": {"event": "perf-start", "at": "1 us"}} for w in sizes]
def scenario(sid, workers, m):
    return {"id": sid, "name": sid, "behaviors": [C, "perf-tenant", LOG], "workloads": [f"perf-{workers}"], "seed": "4741",
            "timeUnit": "us", "horizon": "60 s", "maxSteps": 20000000, "output": "metrics",
            "steps": [{"at": 0, "event": "perf-config", "payload": {"m": m}}], "metrics": {"quantiles": ["0.5", "0.9", "0.99"]}}
model["scenarios"] = [scenario(f"perf-burst-{w}", w, 1) for w in sizes] + [scenario(f"perf-sustained-{w}", w, 640 // w) for w in [16, 32, 64]]
json.dump(model, open(sys.argv_out, 'w'), indent=1)
print('wrote', sys.argv_out)
