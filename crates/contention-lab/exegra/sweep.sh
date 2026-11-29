#!/usr/bin/env bash
# usage: sweep.sh <spec> <out.jsonl>
spec=$1; out=$2; : > $out
for sc in perf-burst-8 perf-burst-16 perf-burst-32 perf-burst-64 perf-burst-128 perf-burst-256 perf-sustained-16 perf-sustained-32 perf-sustained-64 perf-burst-1000; do
  seeds="1 2 3 4 5"; [ $sc = perf-burst-1000 ] && seeds="1 2 3"
  for s in $seeds; do PATH=/opt/node24/bin:$PATH timeout 1200 node "$(dirname "$0")/run.mjs" $spec $sc $s | python3 "$(dirname "$0")/summarize.py" >> $out; done
  echo "$(date +%T) done $sc" >> $out.progress
done
echo "SWEEP DONE" >> $out.progress
