"""append_bench's output in brief: the median wall time of an append by batch size and entry size, and the CPU
share of an append. (A straight line does not fit it: a batch of 1 is slower than one of 2 or 4, and 8 KB entries
jump at 256 when a batch passes SQLite's checkpoint size, so the model draws from the samples instead.)
usage: summarize_append.py <append.jsonl> <append-summary.json>"""
import json, sys, statistics
rows = [json.loads(l) for l in open(sys.argv[1]) if l.startswith('{')]
out = {}
for size in sorted({r['entry_bytes'] for r in rows}):
    rs = [r for r in rows if r['entry_bytes'] == size]
    cpu = sum(c for r in rs for c, w in r['samples_cpu_wall_ns']); wall = sum(w for r in rs for c, w in r['samples_cpu_wall_ns'])
    out[str(size)] = {"median_us_by_batch": {str(r['batch']): round(statistics.median(w for c, w in r['samples_cpu_wall_ns']) / 1000, 1) for r in rs},
                      "p90_us_by_batch": {str(r['batch']): round(sorted(w for c, w in r['samples_cpu_wall_ns'])[int(0.9 * (len(r['samples_cpu_wall_ns']) - 1))] / 1000, 1) for r in rs},
                      "cpu_share": round(cpu / wall, 3)}
json.dump(out, open(sys.argv[2], 'w'), indent=1)
for s, v in out.items(): print(s, 'bytes:', v['median_us_by_batch'], 'cpu share', v['cpu_share'])
