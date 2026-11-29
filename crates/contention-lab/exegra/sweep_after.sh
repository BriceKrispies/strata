#!/usr/bin/env bash
# The model of the proposed design and its variants; five seeds a scenario.
# usage: sweep_after.sh <out.jsonl>   (Node 24 on the PATH; Exegra beside this repository or EXEGRA_HOME)
set -e
here=$(cd "$(dirname "$0")" && pwd); out=$1; : > "$out"
tmp=$(mktemp -d)
declare -A V=([group-2048]="" [commit40-2048]="--commit-cpu 0.4" [commit100-2048]="--commit-cpu 1" [commit100-checks-2048]="--commit-cpu 1 --checks-cost" [serial-2048]="--serial" [serial-commit100-2048]="--serial --commit-cpu 1" [group-512]="--entry-bytes 512" [group-8192]="--entry-bytes 8192")
for v in "${!V[@]}"; do
  python3 "$here/gen_after.py" "$tmp/m-$v.json" ${V[$v]} > /dev/null
  python3 "$here/standalone.py" "$tmp/m-$v.json" "$tmp/s-$v.json"
done
{ for v in "${!V[@]}"; do for sc in perf-burst-8 perf-burst-16 perf-burst-32 perf-burst-64 perf-burst-128 perf-burst-256 perf-sustained-16 perf-sustained-32 perf-sustained-64; do for s in 1 2 3 4 5; do
  echo "$v $sc $s"; done; done; done
# the open loads (TWR-009), slower to run: four variants, three seeds
for v in group-2048 commit100-2048 commit100-checks-2048 serial-commit100-2048; do for sc in perf-rate-2500 perf-rate-5000 perf-rate-10000; do for s in 1 2 3; do
  echo "$v $sc $s"; done; done; done; } |
  xargs -P 4 -L 1 sh -c 'node "'"$here"'/run.mjs" "'"$tmp"'/s-$0.json" $1 $2 | python3 "'"$here"'/summarize.py" "{\"variant\": \"$0\"}" > "'"$tmp"'/out-$0-$1-$2.jsonl"'
cat "$tmp"/out-*.jsonl | sort > "$out"   # one file a run: parallel appends to one file can interleave
rm -rf "$tmp"
