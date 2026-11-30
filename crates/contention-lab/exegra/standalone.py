"""Wrap a generated model as a standalone specification (for running it alone, outside Strata's)."""
import json, sys
m = json.load(open(sys.argv[1]))
spec = {"exegra": "0.1", "system": {"id": "strata-write-path", "name": "Strata write path"},
        "components": [{"id": "runtime", "name": "Runtime", "category": "computational"}], **m}
json.dump(spec, open(sys.argv[2], "w"), indent=1)
