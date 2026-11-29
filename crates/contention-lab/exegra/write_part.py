import json, sys
model = json.load(open(sys.argv[1])); out = sys.argv[2]; title = sys.argv[3]
order = ["events", "resources", "behaviors", "requestClasses", "workloads", "scenarios"]
lines = [f"// performance.jsonc: {title}",
         "// An area part (items whose id starts perf- or d-perf-) of the Strata specification; spec.jsonc lists the parts.",
         "// Run by Exegra (format 2). Costs come from the contention lab's measurements (crates/contention-lab). See specifications/README.md.",
         "{"]
secs = [k for k in order if k in model]
for si, k in enumerate(secs):
    lines.append(f'  "{k}": [')
    items = model[k]
    for ii, it in enumerate(items):
        lines.append("    " + json.dumps(it, separators=(",", ":"), ensure_ascii=False) + ("," if ii < len(items) - 1 else ""))
    lines.append("  ]" + ("," if si < len(secs) - 1 else ""))
lines.append("}")
open(out, "w").write("\n".join(lines) + "\n")
print("wrote", out)
