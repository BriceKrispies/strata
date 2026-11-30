#!/usr/bin/env bash
# The model as built, with the wake-up delays measured at 0, 1 and 3 busy cores; five seeds a scenario.
# usage: sweep_before.sh <out.jsonl>   (Node 24 on the PATH; Exegra beside this repository or EXEGRA_HOME)
set -e
here=$(cd "$(dirname "$0")" && pwd); out=$1; : > "$out"
tmp=$(mktemp -d)
for wake in busy0 busy1 busy3; do
  python3 "$here/gen_before.py" "$tmp/m$wake.json" --wake $wake > /dev/null
  python3 "$here/standalone.py" "$tmp/m$wake.json" "$tmp/s$wake.json"
done
run() { xargs -P "$1" -L 1 sh -c 'node "'"$here"'/run.mjs" "'"$tmp"'/s$0.json" $1 $2 | python3 "'"$here"'/summarize.py" "{\"wake\": \"$0\"}" > "'"$tmp"'/out-$0-$1-$2.jsonl"'; }
for wake in busy0 busy1 busy3; do for sc in perf-burst-8 perf-burst-16 perf-burst-32 perf-burst-64 perf-burst-128; do for s in 1 2 3 4 5; do
  echo "$wake $sc $s"; done; done; done | run 4
for wake in busy0 busy1 busy3; do for sc in perf-burst-256 perf-sustained-16 perf-sustained-32 perf-sustained-64; do for s in 1 2 3 4 5; do
  echo "$wake $sc $s"; done; done; done | run 4
cat "$tmp"/out-*.jsonl | sort > "$out"   # one file a run: parallel appends to one file can interleave
rm -rf "$tmp"
