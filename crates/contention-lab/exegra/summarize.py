"""One JSON line per run from run.mjs's output: outcomes, latency over every request (failed ones included,
as the real runs measure it), and the retries of the commits (by the commit transition's conflict count)."""
import sys, json, re
d = json.loads(sys.stdin.read()); m = d['metrics']
w = m['requests']['perf-write']; o = w['outcomes']; n = sum(o.values())
allr = m['requests'].get('perf-all', w)
q = {k: (None if v['value'] is None else round(v['value'] / 1000, 2)) for k, v in allr['responseTime']['quantiles'].items()}
t = {k.split('.')[-1]: v for k, v in m['transitions'].items()}
retries = {}
for k, v in t.items():
    g = re.fullmatch(r'perf-t-commit-ok-c(\d+)', k)
    if g and v: retries[g.group(1)] = v
extra = json.loads(sys.argv[1]) if len(sys.argv) > 1 else {}
print(json.dumps({**extra, "scenario": d['scenario'], "seed": d['seed'], "outcome": d['outcome'], "steps": d['stepsTaken'],
                  "requests": n, "ok": o['ok'], "failed": o['error'] + o['timeout'] + o['refused'], "censored": o['censored'],
                  "fail_pct": round(100 * (o['error'] + o['timeout'] + o['refused']) / max(1, n), 2),
                  "latency_ms": q, "retries_of_commits": retries}))
