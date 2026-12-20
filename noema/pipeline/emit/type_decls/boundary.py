"""Which declared types are read from outside the process, and so derive
`Deserialize` (port of spec-compiler boundary.rs `Boundary::of`, WG-5371),
computed from the native spec fragments alone.

What is read, as specc states it:

- the request, response and error types of every contract a declared
  component serves (`Contract::served_by`: not a target contract, not a
  facade, implemented by a declared component);
- every record's fields (read back from storage), every event's payload
  and every machine's variables (`02-records.nl`, `04-events.nl`,
  `05-machines.nl` `*Vars`);
- the contract an audit is written for (`$spec_audit_*`; none today) and
  the error body of `system.errorWire` (absent from the native system
  value; none today).

Every declared type those roots reach through fields, variants, lists,
sets, maps and options is in the boundary. The result is the set of
`01-types.nl` declaration names (Rust/native names).
"""

import re
from pathlib import Path

from .types_emitter import parse_native, parse_native_type, split_top, _nl_unescape


def _adts(tree, out):
    k = tree[0]
    if k == "adt":
        out.append(tree[1])
        for a in tree[2]:
            _adts(a, out)
    elif k in ("array", "set", "option"):
        _adts(tree[1], out)
    elif k == "map":
        _adts(tree[1], out)
        _adts(tree[2], out)


def _field_adts(decl):
    out = []
    for v in decl:
        for f in v["fields"]:
            _adts(f["type"], out)
    return out


_NOTE = re.compile(r'^note \$([A-Za-z0-9_]+) :: doc\("((?:[^"\\]|\\.)*)"\)\.$')
_SIG = re.compile(r"^def \$(contract_[a-z0-9_]+) :: arrow\((.*), \[\], (.*)\)\.$")


def _contract_notes(text):
    notes, sigs = {}, {}
    for line in text.splitlines():
        m = _NOTE.match(line)
        if m:
            notes[m.group(1)] = _nl_unescape(m.group(2))
            continue
        m = _SIG.match(line)
        if m:
            sigs[m.group(1)] = (parse_native_type(m.group(2)), parse_native_type(m.group(3)))
    return notes, sigs


def _segment(note, key):
    m = re.search(r"(?:^|; )" + re.escape(key) + r" ([^;]+)", note)
    return m.group(1).strip() if m else None


def _components(text):
    """{component id: implementation status constructor} from the
    `$spec_component_*` values of 12-boundarydata.nl."""
    out = {}
    for line in text.splitlines():
        if not line.startswith("$spec_component_"):
            continue
        m = re.search(r"'SpecComponent', \[lit\(str\(\"([^\"]+)\"\)\)", line)
        s = re.search(r"con\(strata\.types\.SpecComponentImplementationStatus, \[\], '(\w+)'", line)
        if m:
            out[m.group(1)] = s.group(1) if s else None
    return out


def boundary_types(spec_dir):
    spec_dir = Path(spec_dir)
    read = lambda n: (spec_dir / n).read_text(encoding="utf-8")
    _o1, decls01 = parse_native(read("01-types.nl"))
    from ..spec_facts import type_facts
    notes01 = type_facts(spec_dir)
    id_of = {name: (n.get("id") if n else None) for name, n in notes01.items()}
    spec_id_to_name = {i: n for n, i in id_of.items() if i}
    all_decls = dict(decls01)
    roots = []
    for frag, pick in (("02-records.nl", lambda n: True),
                       ("03-contract-types.nl", lambda n: False),
                       ("04-events.nl", lambda n: n.endswith("Payload")),
                       ("05-machines.nl", lambda n: n.endswith("Vars"))):
        _o, decls = parse_native(read(frag))
        for name, d in decls.items():
            all_decls.setdefault(name, d)
            if pick(name):
                roots += _field_adts(d)
    components = _components(read("12-boundarydata.nl"))
    notes06, sigs06 = _contract_notes(read("06-contracts.nl"))
    for defname, (req, resp) in sigs06.items():
        note = notes06.get(defname, "")
        impl = _segment(note, "implementedBy")
        deployment = _segment(note, "deployment")
        realisation = _segment(note, "realisation")
        if deployment is not None:
            target = deployment == "target"
        else:
            target = components.get(impl) == "NotImplemented"
        if target or realisation == "facade" or impl not in components:
            continue
        roots += [req[1], resp[1]]
        m = re.search(r"; errfacts (.*)$", note)
        if m:
            for t in re.findall(r"\btype=([a-z0-9-]+)", m.group(1)):
                if t in spec_id_to_name:
                    roots.append(spec_id_to_name[t])
    reached = set()
    stack = list(roots)
    while stack:
        n = stack.pop()
        if n in reached or n not in all_decls:
            continue
        reached.add(n)
        stack += _field_adts(all_decls[n])
    return {n for n in reached if n in decls01}
