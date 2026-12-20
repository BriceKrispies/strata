#!/usr/bin/env python3
"""The doc notes of 02/04/06/15, re-rendered from the typed sections (WG-7255).

Each structured note of ``02-records.nl``, ``04-events.nl``, ``06-contracts.nl``
``15-functions.nl`` and ``07-claims.nl`` (at ``facts_common.BASE_REV``) was written by a
converter from one item of a specification section. This script renders the
note again from the item the typed data now holds (``SpecRecord``,
``SpecEvent``, ``SpecContract`` of ``20-spec-sections.nl`` and ``SpecFunction``
of ``24-function-source.nl``, and each claim's own typed value in ``07-claims.nl``), with the converters' own note renderers
(``work/boundary/convert_boundary.record_note`` / ``contract_note``, the event
note of ``work/behaviors/convert_behaviors.emit_events``, the function note of
``convert.py``, ``work/claims/convert_claims.doc_text``), and compares the two texts byte for byte.

An equal text proves the note held nothing the typed item does not. A
different text is a disagreement between the note and the typed data (a spec
defect): it is listed, and the script exits 1.

    python3 noema/pipeline/work/authority/check_notes_against_sections.py [--from-dir DIR] [--show N]
"""

import argparse
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import facts_common as fc  # noqa: E402

sys.path.insert(0, str(fc.PIPELINE))
sys.path.insert(0, str(fc.PIPELINE / "work" / "boundary"))
sys.path.insert(0, str(fc.PIPELINE / "work" / "behaviors"))
sys.path.insert(0, str(fc.PIPELINE / "work" / "claims"))
from emit import spec_facts  # noqa: E402
import convert_boundary as CB  # noqa: E402
import convert_behaviors as CBh  # noqa: E402
import convert_claims as CC  # noqa: E402
from emit.web_e2e.nlparse import Con, Evaluator, parse_file  # noqa: E402


def event_note(ev):
    """The event note of convert_behaviors.emit_events, from one SpecEvent item."""
    inv = []
    for f in ev.get("payload") or []:
        finv = f"{f['name']}: {f['type']}"
        if f.get("optional"):
            finv += " (optional)"
        if f.get("sensitive"):
            finv += f" (sensitive={f['sensitive']})"
        inv.append(finv)
    desc = (ev.get("description") or "").strip()
    doc = (f"event {ev['id']} '{ev.get('name')}': {desc} "
           f"payload fields: [{'; '.join(inv)}]" if inv else
           f"event {ev['id']} '{ev.get('name')}': {desc} no payload fields declared "
           f"(empty payload struct, as generated)")
    doc += (f"; delivery: {ev.get('delivery') or 'none'}; elapsed: {bool(ev.get('elapsed'))}; "
            f"domain: {bool(ev.get('domain'))}")
    optnames = CBh._optpayload_names(ev.get("payload"))
    if optnames:
        doc += "; optpayload " + ",".join(optnames)
    if ev.get("logging") is not None:
        doc += f"; logging: {CBh._json_compact(ev.get('logging'))}"
    return doc


def function_note(f):
    """convert.py's function note (`Strata fn <id>: <description[:200]>`)."""
    return "Strata fn " + f["id"] + ": " + (f.get("description") or "")[:200]


def _sanitize(s):
    # doc_str/nl_str replace stray control characters before escaping.
    return "".join(ch if (ch in "\n\t" or ord(ch) >= 0x20) else " " for ch in str(s))


FAMILIES = [
    # fragment, section type, note name of an item, renderer
    ("02-records.nl", "SpecRecord", lambda x: spec_facts.pascal_id(x["id"]), CB.record_note),
    ("04-events.nl", "SpecEvent", lambda x: spec_facts.pascal_id(x["id"]) + "Payload", event_note),
    ("06-contracts.nl", "SpecContract", lambda x: "contract_" + CB.C.snake(x["id"]), CB.contract_note),
    ("15-functions.nl", "SpecFunction", lambda x: CB.C.snake(x["id"]), function_note),
]


def _camel(snake_name):
    return re.sub(r"_([a-z])", lambda m: m.group(1).upper(), snake_name)


def _kebab(ctor):
    return re.sub(r"(?<!^)([A-Z])", r"-\1", ctor).lower()


def claims(spec_dir):
    """{def name: claim dict} of 07-claims.nl, from the typed values (keys as
    the claims section writes them, enum constructors as their kebab ids)."""
    parsed = parse_file((Path(spec_dir) / "07-claims.nl").read_text(encoding="utf-8"))
    ev = Evaluator(parsed["bodies"], parsed["types"])
    out = {}
    for d in parsed["defs"]:
        if not d.startswith(("spec_requirement_", "spec_model_")):
            continue
        cl = {}
        for k, x in ev.fields_dict(ev.eval_def(d)).items():
            if x is None:
                continue
            cl[_camel(k)] = _kebab(x.ctor) if isinstance(x, Con) else x
        out[d] = cl
    return out


def compare(spec_dir, from_dir=None):
    """[(fragment, note name, note text, rendered text)] for every mismatch,
    plus {fragment: (notes compared, items without a note, notes without an item)}."""
    bad, stats = [], {}
    for fragment, typename, name_of, render in FAMILIES:
        notes = fc.notes(fc.read_fragment(fragment, from_dir=from_dir))
        items = spec_facts.section(spec_dir, typename)
        seen, missing = set(), 0
        for x in items:
            name = name_of(x)
            if name not in notes:
                missing += 1
                continue
            seen.add(name)
            want = _sanitize(render(x))
            if notes[name] != want:
                bad.append((fragment, name, notes[name], want))
        stats[fragment] = (len(seen), missing, len(set(notes) - seen))
    notes = fc.notes(fc.read_fragment("07-claims.nl", from_dir=from_dir))
    typed = claims(spec_dir)
    for name, cl in typed.items():
        if notes.get(name) != CC.doc_text(cl):
            bad.append(("07-claims.nl", name, notes.get(name), CC.doc_text(cl)))
    stats["07-claims.nl"] = (len(set(typed) & set(notes)), len(set(typed) - set(notes)),
                             len(set(notes) - set(typed)))
    return bad, stats


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--from-dir", help="read the notes from this spec dir instead of BASE_REV")
    ap.add_argument("--typed-dir", help="read the typed items from this spec dir instead of TYPED_REV "
                    "(the migration's own commit)")
    ap.add_argument("--show", type=int, default=0, help="print the first N mismatches in full")
    args = ap.parse_args(argv)
    typed_dir = args.typed_dir or fc.spec_at(fc.TYPED_REV)
    bad, stats = compare(typed_dir, args.from_dir)
    for fragment, (n, missing, extra) in stats.items():
        nbad = sum(1 for b in bad if b[0] == fragment)
        print(f"{fragment}: {n} notes re-rendered from typed items, {nbad} disagree; "
              f"{missing} items without a note, {extra} other notes")
    for fragment, name, note, want in bad[:args.show]:
        print(f"--- {fragment} ${name}\n  note : {note}\n  typed: {want}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
