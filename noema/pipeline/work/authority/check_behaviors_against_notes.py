#!/usr/bin/env python3
"""Every machine fact the 05 doc notes stated, compared with the typed behaviors (WG-7255).

The notes of ``05-machines.nl`` (at ``facts_common.BASE_REV``) were the input of
seven emitters. This script parses each note family with the note grammar of
``work/behaviors/convert_behaviors.py`` / ``work/machinesteps/convert_steps.py``
and compares every fact with ``emit/spec_facts.behavior_views`` (the typed
``SpecBehavior`` values of ``27-behaviors.nl`` and the facts specc derives from
them). Exit 1 and a list when any fact disagrees.

    python3 noema/pipeline/work/authority/check_behaviors_against_notes.py [--from-dir DIR]
"""

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import facts_common as fc  # noqa: E402

sys.path.insert(0, str(fc.PIPELINE))
from emit import spec_facts  # noqa: E402


def _list(text):
    return [x.strip() for x in text.split(",") if x.strip()] if text.strip() != "none" else []


def state_note(n):
    m = re.match(r"behavior (\S+) '(.*)' subject (\S+) class (\S+); initial: ([^;]+); states: ([^;]*)(.*)$", n, re.S)
    rest = m.group(7)
    tm = re.search(r"; terminal: ([^;]+)", rest)
    ignores = {}
    im = re.search(r"; ignores: (.*)$", rest)
    if im:
        for part in im.group(1).split("; "):
            mm = re.match(r"(\S+) ignores (.+)$", part.strip())
            ignores[mm.group(1)] = _list(mm.group(2))
    return {"id": m.group(1), "name": m.group(2), "subject": m.group(3), "class": m.group(4),
            "initial": m.group(5).strip(), "states": _list(m.group(6)),
            "terminal": _list(tm.group(1)) if tm else [], "ignores": ignores}


def vars_note(n):
    if "variables: none" in n:
        return []
    out = []
    body = re.search(r"variables: \[(.*)\]$", n, re.S).group(1)
    pos = 0
    entry = re.compile(r"(\S+) \(type (.*?), (?:repr (.*?)|no repr -> [^,]*?), initial ")
    while pos < len(body):
        em = entry.match(body, pos)
        initial, end = json.JSONDecoder().raw_decode(body, em.end())
        fm = re.compile(r"\) -> field (\S+?)(?:; |$)").match(body, end)
        out.append({"name": em.group(1), "type": em.group(2), "repr": em.group(3),
                    "initial": initial, "field": fm.group(1)})
        pos = fm.end()
    return out


def unit_note(n):
    m = re.match(r"machine unit struct for behavior (\S+) class (\S+) \(specc module (\S+?)::(\w+)\); "
                 r"NAME=([^;]+); storage: (.*); transaction: (.*); instances: (.*)$", n, re.S)
    load = lambda t: None if t == "none" else json.loads(t)  # noqa: E731
    return {"module_kind": m.group(3), "module": m.group(4), "storage": load(m.group(6)),
            "transaction": load(m.group(7)), "instances": load(m.group(8))}


def step_note(n):
    head, _, tail = n.partition("transitions:\n")
    m = re.match(r"behavior (\S+) '(.*)' subject (\S+) class (\S+); .*?initial: ([^;]+);", head, re.S)
    ts = []
    for line in tail.split("\n") if tail else []:
        tm = re.match(r"\[(\d+)\] (\S+): (\S+) -(\S+)->(\S+)(?: \[(.*?)\])?; effects: (.*)$", line)
        bracket = tm.group(6) or ""
        guard = None
        gm = re.match(r"guard: (.*?)(?:; faultOnly)?$", bracket)
        if gm:
            guard = gm.group(1)
        ts.append({"n": int(tm.group(1)), "id": tm.group(2), "from": tm.group(3), "on": tm.group(4),
                   "to": tm.group(5), "guard": guard, "otherwise": bracket == "otherwise",
                   "fault_only": bracket.endswith("faultOnly"), "effects_text": tm.group(7)})
    return {"id": m.group(1), "name": m.group(2), "class": m.group(4), "initial": m.group(5).strip(),
            "transitions": ts}


def effect_text(e):
    """An effect as the step note wrote it (convert_steps.py effect rendering)."""
    k = spec_facts.effect_kind(e)
    if k == "set":
        return f"set {e['set']} := {json.dumps(e.get('to'))}"
    if k == "cancel":
        return f"cancel {e['cancel']}"
    return None  # emit/timer attributes: compared by event name only


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--from-dir")
    ap.add_argument("--spec-dir", default=None,
                    help="the typed behaviors' spec dir (default: the spec at TYPED_REV, the migration's commit)")
    a = ap.parse_args(argv)
    notes = fc.notes(fc.read_fragment("05-machines.nl", from_dir=a.from_dir))
    views = spec_facts.behavior_views(a.spec_dir or str(fc.spec_at(fc.TYPED_REV)))
    problems = []

    def same(bid, what, got, want):
        if got != want:
            problems.append(f"{bid} {what}: note {json.dumps(got)[:200]} != typed {json.dumps(want)[:200]}")

    for bid, v in views.items():
        P = v["pascal"]
        s = state_note(notes[P + "State"])
        for k in ("id", "name", "subject", "class", "initial", "states", "terminal", "ignores"):
            same(bid, k, s[k], v[k])
        vs = vars_note(notes[P + "Vars"])
        same(bid, "variables", vs, [{k: x[k] for k in ("name", "type", "repr", "initial", "field")}
                                    for x in v["variables"]])
        for suffix, key in (("Event", "received"), ("Emitted", "emitted")):
            lm = re.search(r"\(in events-section order\): (.*)$", notes[P + suffix])
            same(bid, key, _list(lm.group(1)), v[key])
        if P in notes and notes[P].startswith("machine unit struct"):
            same(bid, "unit", unit_note(notes[P]), v["unit"])
        else:
            same(bid, "unit", None, v["unit"])
        st = step_note(notes["strata.fn.machine_" + spec_facts.snake(bid)])
        same(bid, "step class", st["class"], v["class"])
        same(bid, "step initial", st["initial"], v["initial"])
        same(bid, "transition count", len(st["transitions"]), len(v["transitions"]))
        for nt, t in zip(st["transitions"], v["transitions"]):
            for k in ("n", "id", "from", "on", "to", "guard", "fault_only"):
                same(bid, f"transition {t['id']} {k}", nt[k], t[k])
            if nt["otherwise"]:
                same(bid, f"transition {t['id']} otherwise", True, t["otherwise"])
            parts = [] if nt["effects_text"] == "none" else nt["effects_text"].split("; ")
            kinds = ["other" if p.startswith("{") else p.split(" ", 1)[0] for p in parts]
            want = [spec_facts.effect_kind(e) for e in t["effects"]]
            if [k for k in kinds] != want:
                # a set expression may itself contain "; ": compare the rendered texts
                rendered = "; ".join(effect_text(e) or "" for e in t["effects"])
                if not all(effect_text(e) is None or effect_text(e) in nt["effects_text"] for e in t["effects"]):
                    same(bid, f"transition {t['id']} effects", nt["effects_text"], rendered)
                elif len([k for k in kinds if k in ("set", "emit", "timer", "cancel")]) < len(want):
                    same(bid, f"transition {t['id']} effect kinds", kinds, want)
            for e in t["effects"]:
                txt = effect_text(e)
                if txt is not None and txt not in nt["effects_text"]:
                    same(bid, f"transition {t['id']} effect", nt["effects_text"], txt)
                if spec_facts.effect_kind(e) in ("emit", "timer") and f"emit {e.get('emit')}" not in nt["effects_text"]:
                    same(bid, f"transition {t['id']} emit", nt["effects_text"], e.get("emit"))
    for p in problems:
        print(p)
    print(f"{len(views)} behaviors compared with the 05 notes: {len(problems)} disagreements")
    return 1 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main())
