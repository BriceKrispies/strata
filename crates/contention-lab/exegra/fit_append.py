"""Fit append_bench's output: an append of k entries takes base + per_entry x k (least squares on the median of
each batch size), and the spread of the samples about the fit is kept as residuals (shifted to start at the 1st
percentile, the base lowered by as much; one spread for every k). Also reports the CPU share of an append.
usage: fit_append.py <append.jsonl> <append-fit.json>"""
import json, sys, statistics
rows = [json.loads(l) for l in open(sys.argv[1]) if l.startswith('{')]
fit = {}
for size in sorted({r['entry_bytes'] for r in rows}):
    rs = [r for r in rows if r['entry_bytes'] == size]
    ks = [r['batch'] for r in rs]
    med = [statistics.median(w for c, w in r['samples_cpu_wall_ns']) for r in rs]
    mk, mm = statistics.fmean(ks), statistics.fmean(med)
    per = sum((k - mk) * (m - mm) for k, m in zip(ks, med)) / sum((k - mk) ** 2 for k in ks)
    base = mm - per * mk
    res = sorted((w - (base + per * r['batch'])) / 1000 for r in rs for c, w in r['samples_cpu_wall_ns'])
    lo = res[int(0.01 * (len(res) - 1))]
    shifted = [max(0.0, x - lo) for x in res]
    sub = [shifted[int(i * (len(shifted) - 1) / 47)] for i in range(48)]
    cpu_share = sum(c for r in rs for c, w in r['samples_cpu_wall_ns']) / sum(w for r in rs for c, w in r['samples_cpu_wall_ns'])
    fit[str(size)] = {"base_us": max(0, round(base / 1000 + lo)), "per_entry_ns": max(0, round(per)),
                      "residual_us": [round(x) for x in sub], "cpu_share": round(cpu_share, 3),
                      "median_us_by_batch": {str(k): round(m / 1000, 1) for k, m in zip(ks, med)},
                      "fit_us_by_batch": {str(k): round((base + per * k) / 1000, 1) for k in ks}}
json.dump(fit, open(sys.argv[2], 'w'), indent=1)
for s, f in fit.items(): print(s, 'bytes: base', f['base_us'], 'us, per entry', f['per_entry_ns'], 'ns, cpu share', f['cpu_share'], 'medians', f['median_us_by_batch'])
