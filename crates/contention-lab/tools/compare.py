"""Aggregate contention-lab JSON lines and print real and simulated runs side by side.

    python3 tools/compare.py results/real.jsonl results/sim-random.jsonl [...]

For each file and each n: trials, the fraction of requests that failed (mean over trials, and the
worst trial), the mean number of retries of a commit, the largest retry count seen, and latency
percentiles (mean over trials of each trial's percentile).
"""
import json, sys, statistics
from collections import defaultdict


def load(path):
    by_n = defaultdict(list)
    for line in open(path):
        line = line.strip()
        if not line.startswith('RESULT '):
            continue
        rec = json.loads(line[len('RESULT '):])
        if rec.get('mode') not in ('real', 'sim'):
            continue
        key = (rec.get('workers', rec['summary']['n']), rec.get('loop', 1))
        by_n[key].append(rec)
    return by_n


def row(recs):
    s = [r['summary'] for r in recs]
    fails = [x['failed_fraction'] for x in s]
    retry_total = sum(int(k) * v for x in s for k, v in x['retries_of_commits'].items())
    commits = sum(v for x in s for v in x['retries_of_commits'].values())
    max_retry = max((int(k) for x in s for k in x['retries_of_commits']), default=0)
    lat = lambda p: statistics.mean(x['latency_ms'][p] for x in s)
    return {
        'trials': len(s),
        'fail_mean': statistics.mean(fails),
        'fail_worst': max(fails),
        'retries_mean': retry_total / commits if commits else float('nan'),
        'retries_max': max_retry,
        'p50': lat('p50'), 'p90': lat('p90'), 'p99': lat('p99'), 'max': lat('max'),
    }


def main(paths):
    data = {p: load(p) for p in paths}
    ns = sorted({n for d in data.values() for n in d})
    head = f"{'n×loop':>8} {'run':<28} {'trials':>6} {'fail%':>7} {'worst%':>7} {'retries':>8} {'maxret':>6} {'p50ms':>8} {'p90ms':>8} {'p99ms':>8} {'maxms':>8}"
    print(head)
    print('-' * len(head))
    for n in ns:
        for p in paths:
            if n not in data[p]:
                continue
            r = row(data[p][n])
            name = p.rsplit('/', 1)[-1].replace('.jsonl', '')
            label = f"{n[0]}x{n[1]}"
            print(f"{label:>8} {name:<28} {r['trials']:>6} {100*r['fail_mean']:>7.1f} {100*r['fail_worst']:>7.1f} "
                  f"{r['retries_mean']:>8.2f} {r['retries_max']:>6} {r['p50']:>8.2f} {r['p90']:>8.2f} {r['p99']:>8.2f} {r['max']:>8.2f}")
        print()


if __name__ == '__main__':
    main(sys.argv[1:])
