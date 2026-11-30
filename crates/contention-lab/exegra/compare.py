"""The model's runs beside the real ones: per scenario, the real mean (contention-lab results/v2) and the model's
mean over five seeds at each wake-up delay of the band. usage: compare.py <model.jsonl>"""
import json, sys, collections, statistics, os
HERE = os.path.dirname(os.path.abspath(__file__))
def real(path, loop):
    d = collections.defaultdict(list)
    for l in open(os.path.join(HERE, '..', 'results', 'v2', path)):
        l = l.removeprefix('RESULT ').strip()
        if not l.startswith('{'): continue
        r = json.loads(l); s = r['summary']
        name = f"perf-sustained-{r['workers']}" if loop else f"perf-burst-{r['workers']}"
        d[name].append((100 * s['failed_fraction'], s['latency_ms']['p50'], s['latency_ms']['p90']))
    return d
R = {**real('real.jsonl', False), **real('real-loop.jsonl', True)}
M = collections.defaultdict(list)
for l in open(sys.argv[1]):
    r = json.loads(l); M[(r['scenario'], r.get('wake_us', r.get('wake', r.get('variant'))))].append((r['fail_pct'], r['latency_ms']['0.5'], r['latency_ms']['0.9']))
mean = lambda xs, i: statistics.fmean(x[i] for x in xs)
wakes = sorted({w for _, w in M}, key=lambda w: (w is None, str(w)))
order = [f"perf-burst-{n}" for n in (8, 16, 32, 64, 128, 256)] + [f"perf-sustained-{n}" for n in (16, 32, 64)]
print("| Scenario | Real: failed, p50, p90 | " + " | ".join((f"Model (wake {w} us): failed, p50, p90" if isinstance(w, int) else f"Model ({w}): failed, p50, p90") for w in wakes) + " |")
print("|---|---|" + "---|" * len(wakes))
for sc in order:
    if sc not in R: continue
    row = [sc, f"{mean(R[sc],0):.1f}%, {mean(R[sc],1):.1f}, {mean(R[sc],2):.1f}"]
    for w in wakes:
        xs = M.get((sc, w), [])
        row.append(f"{mean(xs,0):.1f}%, {mean(xs,1):.1f}, {mean(xs,2):.1f}" if xs else "-")
    print("| " + " | ".join(row) + " |")
