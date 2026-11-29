#!/usr/bin/env bash
# Calibrate on n = 2 and 4, then compare real and simulated runs at other n (held out).
# Writes RESULT lines to $R/*.jsonl and progress to $R/progress.log.
set -u
B=target/release/strata-contention-lab
R=${R:-crates/contention-lab/results/v2}
mkdir -p "$R"
log() { echo "$(date +%T) $*" >> "$R/progress.log"; }
run() { local out=$1; shift; timeout 900 "$B" "$@" 2>&1 >/dev/null | grep -E '^RESULT' >> "$R/$out.jsonl"; log "done $out: $*"; }
: > "$R/progress.log"
log "calibration"
timeout 900 "$B" profile --n 2,4 --trials 5 --out "$R/profile-burst.json" 2>&1 >/dev/null | grep '^RESULT' > "$R/profile-burst.jsonl"; log "profile burst"
timeout 900 "$B" profile --n 2,4 --loop 30 --trials 3 --out "$R/profile-loop.json" 2>&1 >/dev/null | grep '^RESULT' > "$R/profile-loop.jsonl"; log "profile loop"
python3 - "$R" <<'PY'
import json, sys
r = sys.argv[1]
a = json.load(open(f"{r}/profile-burst.json")); b = json.load(open(f"{r}/profile-loop.json"))
calls = {}
for e in a["calls"] + b["calls"]:
    calls.setdefault((e["call"], e["failed"]), []).extend(e["samples"])
gaps = {}
for g in (a["gaps"], b["gaps"]):
    for k, v in g.items(): gaps.setdefault(k, []).extend(v)
json.dump({"calls": [{"call": c, "failed": f, "samples": s} for (c, f), s in calls.items()], "gaps": gaps}, open(f"{r}/profile.json", "w"))
PY
log "profile merged"
log "real (held out)"
for n in 8 16 32 64 128 256; do run real real --n $n --trials 10; done
run real real --n 1000 --trials 3
for w in 16 32 64; do run real-loop real --n $w --loop $((640 / w)) --trials 5; done
log "simulated (predictions)"
for busy in 0 1 3; do
  for n in 8 16 32 64 128 256; do run sim-busy$busy sim --n $n --trials 10 --profile "$R/profile.json" --wake-busy $busy; done
  run sim-busy$busy sim --n 1000 --trials 3 --profile "$R/profile.json" --wake-busy $busy
  for w in 16 32 64; do run sim-loop-busy$busy sim --n $w --loop $((640 / w)) --trials 5 --profile "$R/profile.json" --wake-busy $busy; done
done
log "live-cost simulator, for comparison"
for n in 16 64 256; do run sim-live sim --n $n --trials 5 --live; done
log "all done"
