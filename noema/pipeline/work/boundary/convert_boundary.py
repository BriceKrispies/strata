#!/usr/bin/env python3
"""Strata spec boundary sections -> Noema language (.nl), WG-6883.

Input: strata-spec-full.json (all 58 sections). This module emits the two
boundary sections specc turns into named Rust types in the model crates -
`records` (crates/model/records) and `contracts` (crates/model/contracts) -
plus a census of every other specc-consumed boundary section.

Outputs (written next to this file):
  strata-records.nl    module strata.types, one ADT per record (+ key ADT)
  strata-contracts.nl  module strata.fn, Request/Response/Error types + defs
  census.txt           per-section emitted/refused counts with reasons

Conventions are convert.py's (imported, never copied): parse_ty/render_ty map
spec type texts to Noema types, references to spec types are
adt(strata.types.<Pascal(id)>, []), field names are snake(), type and
constructor names are pascal(), string literals go through nl_str(), and
hole() stubs use the same text shape as convert.py's refused-function stubs.
Nothing here edits convert.py; the coordinator merges this into its pipeline
(see the WG-6883 report for the exact integration edits).

Design decisions (each flagged where the coordinator may flip it):

1. RECORD NAMES. A record's Noema type is pascal(record id), e.g. rec-tenant
   -> $RecTenant. This is specc's generated Rust name (RecTenant in
   records.rs) and the same id->Pascal rule convert.py uses for spec types.
   pascal(record name) would give $Tenant, which collides with nothing but
   mirrors no generated shape (names are prose, e.g. 'Access log of the
   content delivery network', and are not identifiers).

2. KEY TYPES (EMIT_KEYS=True). specc generates <Record>Key structs from the
   record's key fields (records.rs, 228 of them). We mirror them:
   $RecTenantKey with the key fields in key order. Keys in the spec are
   never optional and always name declared fields (verified on this dump);
   anything else is a per-item refusal.

3. FIELD ORDER AND OPTIONALS. Fields keep spec order. A field with
   optional:true becomes option(<rendered type>) unless its type text
   already is option<...> (never doubly wrapped; no such field exists in
   this dump). Shared/boxed are transparent, via parse_ty, as in convert.py.

4. DERIVES. [eq]/[cmp] follow convert.py's logic applied to the record's
   (effective) field types: a field type is able via ty_able against
   EQ_ABLE/CMP_ABLE (convert.py's two fixpoint tables are identical, so a
   type gets both derives or neither - same outcome as emit_types).

5. ENTITY DECLS NOT EMITTED. Noema `entity w :: [of(Ty), in(Parent, [Path]),
   code(...)]` (docs/noema-lang.md) requires a parent container type with a
   collection field path and a refusal code. Records are a flat list with
   owner/scope metadata; specc generates standalone structs, no container.
   Inventing a container (one map field per record under some parent) and a
   code per record would author a shape specc never states, so records are
   types + doc notes only. If the coordinator wants entities, that needs a
   container design decision first (see report integration requests).

6. CONTRACT TYPES. specc generates <Name>Request (inputs), <Name>Response
   (outputs) and <Name>Error (one variant per declared error, payload field
   v of the declared type when present) for every contract, including empty
   Request/Response structs for zero inputs/outputs (44 / 48 here). We
   mirror that: Pascal(contract id) + Request/Response/Error, fields in spec
   order, snake() field names, optional -> option<...>. An empty struct is
   a zero-field constructor (Name()), following convert.py's rendering -
   `type $X :: .` would be the uninhabited type, a different thing.

7. EMPTY ERROR TYPES (EMIT_EMPTY_ERRORS=False). specc also generates an
   uninhabited enum for the 36 contracts declaring no errors. The WG-6883
   brief says "an error type if the contract declares errors", so those 36
   get no error type here; they are listed in census.txt and the flag
   emits `type $XError :: .` for them if the coordinator prefers the exact
   Rust mirror.

8. CONTRACT DEFS. One def per contract, $contract_<snake id>, taking the
   Request struct and returning the Response struct:
   arrow(Request, [], Response) := hole(Response, "contract-handler:<reason>")
   mirroring the Rust trait method signature (request -> result) with the
   error channel carried by the emitted Error type, not the signature (a
   hole reaches it either way; emission refuses holes). <reason> is
   derived-<kind>:<function> for pure derivations (read/command derivations
   name no single function - backend/derived.rs - so just the kind),
   by-<implementedBy>
   when a component implements it, else the realisation. References to the
   contract types are fully qualified (adt(strata.fn.X, [])), convert.py's
   dominant convention (its in-module refs are qualified too); the bare
   $Json-style self-reference alternative is noted in the report.

9. NOTES. convert.py writes one doc() note per function. Records get one
   note per record type carrying owner, key, schemaVersion, scope,
   retention, unique/indexes (the Rust consts, as text), erasure, and
   per-field refersTo/onDelete/constraints/description/personal text where
   present - the type def itself already carries names, order and types.
   Contract defs get one note carrying ref, name, auth (flattened),
   idempotent, implementedBy, realisation, exposure, derivation,
   pre/postconditions (full text), error names, and the scalar boundary
   facts when present. No gate/satisfies link notes: those need spec ids
   seeded in the spec store first (WG-6887 workstream; listed as an
   integration request in the report).

10. OTHER SECTIONS. Typed .nl only where specc generates named Rust types
    from the section. The quotas/validations/retentions/retries backends
    generate constants and methods over prelude types (hand-written runtime
    types specc does not generate from the spec); the access-model sections
    generate constant tables; screens/forms/actions/liveBindings/
    errorMessages generate UI bundle code; components generate traits and
    deployment manifests; relationships generate manifests; copies has no
    backend consumer; meters has no direct consumer at all. All of those
    are recorded in census.txt as data-only (seed as spec-store notes by
    WG-6887), with the consumer evidence per section. `presentations` is
    absent from the platform dump (a product-file section only).

Refusals: every item is atomic - types, derives, defs and notes for one
record/contract are built aside and appended only on success. Any Refuse
(unknown type leaf, duplicate field/variant/name, bad identifier, missing
key field, string control character, render failure) or unexpected error
is caught, recorded in census.txt by section and id, and never raised.
"""
import collections
import json
import pathlib
import re
import sys

import pathlib as _pl; sys.path.insert(0, str(_pl.Path(__file__).resolve().parents[2]))  # pipeline root (strata_paths)
from strata_paths import FULL as FULL_DUMP, OUT_ROOT
import convert as C  # parse_ty, render_ty, pascal, snake, nl_str, TYPES, EQ_ABLE, CMP_ABLE, ty_able, Refuse, FNS

OUT = OUT_ROOT / "work" / "boundary"

EMIT_KEYS = True            # decision 2: mirror specc's <Record>Key structs
EMIT_EMPTY_ERRORS = True   # coordinator decision (WG-6882 identical-Rust goal): mirror specc's uninhabited enums

PSEUDO = {"timestamp", "duration", "uuid", "json"}
_IDENT = re.compile(r"^[A-Za-z_$][A-Za-z0-9_$]*$")


# ---------- shared helpers (convert.py conventions) ----------

def check_ident(name, what):
    """Refuse names Noema cannot write as $name / field names."""
    if not name or not _IDENT.match(name):
        raise C.Refuse(f"bad-ident-{what}-{name!r}")
    return name


def check_known(ty):
    """Every named leaf must be a spec type (or a pseudo-builtin) convert.py knows."""
    k = ty[0]
    if k == "named":
        if ty[1] not in C.TYPES and ty[1] not in PSEUDO:
            raise C.Refuse(f"unknown-type-{ty[1]}")
    elif k in ("list", "set", "option"):
        check_known(ty[1])
    elif k == "map":
        check_known(ty[1])
        check_known(ty[2])


def eff_ty(type_text, optional):
    """Parsed type with the spec optional flag applied (never doubly wrapped)."""
    ty = C.parse_ty(type_text)
    check_known(ty)
    if optional and ty[0] != "option":
        ty = ("option", ty)
    return ty


def able_of(tys):
    """([eq]?, [cmp]?) as convert.py emit_types derives: independent checks."""
    ders = []
    if all(C.ty_able(t, C.EQ_ABLE) for t in tys):
        ders.append("eq")
    if all(C.ty_able(t, C.CMP_ABLE) for t in tys):
        ders.append("cmp")
    return ders


def ctor_text(pasc, fields_nl):
    if fields_nl:
        inner = ", ".join(f"{n}: {t}" for n, t in fields_nl)
        return f"{pasc}({inner})"
    return f"{pasc}()"


def type_block(name, ctors, tys):
    """One type decl (+ derive) as convert.py emit_types writes it. ctors: [(pasc, fields_nl)]."""
    lines = [f"type ${name} :: {' | '.join(ctor_text(p, f) for p, f in ctors)}."]
    ders = able_of(tys)
    if ders:
        lines.append(f"derive ${name} :: [{', '.join(ders)}].")
    return lines


def flat(v):
    """Deterministic compact text for a JSON value, for doc notes."""
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return str(v)
    if isinstance(v, str):
        return v
    if isinstance(v, list):
        return "[" + ", ".join(flat(x) for x in v) + "]"
    if isinstance(v, dict):
        return "{" + ", ".join(f"{k}={flat(v[k])}" for k in sorted(v)) + "}"
    return str(v)


def doc_note(subject, text):
    return f"note ${subject} :: doc({C.nl_str(text)})."


def fields_of(items):
    """[(snake, orig, eff_ty, optional)] for record fields / contract io, spec order."""
    out = []
    seen = set()
    for it in items:
        sn = C.snake(it["name"])
        check_ident(sn, "field")
        if sn in seen:
            raise C.Refuse(f"dup-field-{sn}")
        seen.add(sn)
        out.append((sn, it["name"], eff_ty(it["type"], bool(it.get("optional"))),
                    bool(it.get("optional"))))
    return out


# ---------- records ----------

def record_note(r):
    parts = [f"record {r['id']} ({r.get('name')})",
             f"owner {r.get('owner')}",
             f"key [{', '.join(r.get('key') or [])}]" if r.get('key') else "key []",
             f"schemaVersion {r.get('schemaVersion')}",
             f"scope {r.get('scope')}"]
    if r.get("description"):
        parts.append(f"description: {r['description']}")
    if r.get("retention"):
        parts.append(f"retention: {r['retention']}")
    if r.get("erasure") is not None:
        parts.append(f"erasure {flat(r['erasure'])}")
    if r.get("unique"):
        parts.append(f"unique {flat(r['unique'])}")
    if r.get("indexes"):
        ixs = "; ".join(f"{ix.get('name')}({', '.join(ix.get('fields') or [])})"
                        for ix in r["indexes"])
        parts.append(f"indexes: {ixs}")
    ann = []
    for f in r["fields"]:
        bits = []
        if f.get("refersTo") is not None:
            bits.append(f"refersTo {f['refersTo']}")
        if f.get("onDelete") is not None:
            bits.append(f"onDelete {f['onDelete']}")
        if f.get("constraints") is not None:
            bits.append(f"constraints {flat(f['constraints'])}")
        if f.get("description") is not None:
            bits.append(f"description: {f['description']}")
        if f.get("personal"):
            bits.append("personal")
        if f.get("classification") is not None:
            bits.append(f"classification {flat(f['classification'])}")
        if bits:
            ann.append(f"{f['name']}: " + "; ".join(bits))
    if ann:
        parts.append("fields: " + " | ".join(ann))
    return "; ".join(parts)


def record_block(r, taken):
    """Lines for one record (type [+ key type] + note), or Refuse."""
    pname = check_ident(C.pascal(r["id"]), "record-type")
    if pname in taken:
        raise C.Refuse(f"dup-name-{pname}")
    fields = fields_of(r["fields"])
    fnl = [(sn, C.render_ty(t)) for (sn, _o, t, _p) in fields]
    tys = [t for (_s, _o, t, _p) in fields]
    lines = type_block(pname, [(pname, fnl)], tys)
    taken.add(pname)
    if EMIT_KEYS:
        kname = pname + "Key"
        check_ident(kname, "record-key-type")
        if kname in taken:
            raise C.Refuse(f"dup-name-{kname}")
        by_orig = {o: (sn, t) for (sn, o, t, _p) in fields}
        kfnl, ktys = [], []
        for k in r.get("key") or []:
            if k not in by_orig:
                raise C.Refuse(f"key-field-missing-{k}")
            sn, t = by_orig[k]
            kfnl.append((sn, C.render_ty(t)))
            ktys.append(t)
        lines += type_block(kname, [(kname, kfnl)], ktys)
        taken.add(kname)
    lines.append(doc_note(pname, record_note(r)))
    return lines


def emit_records(d):
    """(text, stats) for strata-records.nl; per-item refusals recorded, never raised."""
    taken = {C.pascal(t) for t in C.TYPES} | {"Timestamp", "DurationMs", "Uuid", "Json"}
    blocks, refuses = [], {}
    for r in d.get("records") or []:
        rid = r.get("id", "<no-id>")
        try:
            blocks.append("\n".join(record_block(r, taken)))
        except C.Refuse as e:
            refuses[rid] = str(e)
        except Exception as e:  # never crash the run for one item
            refuses[rid] = f"unexpected-{type(e).__name__}: {e}"
    text = "module strata.types.\n\n" + "\n\n".join(blocks) + ("\n" if blocks else "")
    nfields = sum(len(r.get("fields") or []) for r in d.get("records") or [])
    stats = {"total": len(d.get("records") or []), "emitted": len(blocks),
             "refused": refuses, "fields": nfields,
             "keys": len(blocks) if EMIT_KEYS else 0}
    return text, stats


# ---------- contracts ----------

def hole_reason(c):
    der = c.get("derivation")
    if der:
        # pure derivations name their function; read/command ones name
        # needs/load/decide(/commit) instead (backend/derived.rs)
        fn = der.get("function")
        return f"derived-{der.get('kind')}:{fn}" if fn else f"derived-{der.get('kind')}"
    if c.get("implementedBy"):
        return f"by-{c['implementedBy']}"
    return c.get("realisation") or "unknown"


# ---------- structured contract facts (WG-6922 enrichment) ----------
# Grammar of the segments appended to the contract doc note, IN THIS ORDER,
# after the legacy segments above (the legacy prefix is byte-unchanged; the
# decl/def lines are untouched). Segments are joined with "; ". A fact
# absent in the spec emits no bit/segment - absent never means a default.
# A token (bare value) contains none of: space, ';', ',', '=', '|', '"',
# newline, tab (refused per-item otherwise, convert.py `_note_refusesafe`
# discipline). A <json-string> is json.dumps(value) (exact round-trip via
# json.loads on the decoded note text).
#
#   authfacts <bit>...        from contracts[].auth, bits in fixed order,
#                               present-only: scheme=<tok>
#                               requires=<tok,>...  (spec order)
#                               roles=<tok,>...     (spec order)
#                               tenantPolicies=<true|false | tok,>...
#                               csrf=<true|false> origin=<true|false>
#                               stepUp=<json-string> secret=<tok>
#                             (auth.description/justification stay only in
#                             the legacy flattened `auth {...}` segment.)
#   optin <snake,>...         contracts[].inputs[] with optional=true,
#   optout <snake,>...        contracts[].outputs[] with optional=true, in
#                             spec order; segment only when nonempty. This
#                             list is the authoritative `optional` flag,
#                             independent of the option(...) wrapper the
#                             03 decl carries (required option<T> and
#                             optional T collapse there).
#   encodein <entry>...       contracts[].inputs[] with encode, spec order,
#                             entries joined " | ": <snake> <bit>... with
#                             bits in fixed order, present-only:
#                               trim=<true|false> split=<json-string>
#                               as=<tok> empty=<tok>
#   conform <bit>...          contracts[].conformance{Example,Probe,Setup},
#                             present-only, fixed order:
#                               example=<json-string> probe=<json-string>
#                               setup=<json-string>
#                             (value = spec string verbatim, itself JSON
#                             text, JSON-encoded once; json.loads twice
#                             recovers the object/list.)
#   contractx <bit>...        present-only, fixed order:
#                               readOnly=<true|false>   (readOnly)
#                               bindingPath=<tok> bindingCase=<tok>
#                                 (binding.{path,case}; 0 contracts in the
#                                 current spec state a binding - reserved)
#   errfacts <entry>...       contracts[].errors[], spec order, entries
#                             joined " | ", ALWAYS LAST (the condition is
#                             free text): <name-as-is> kind=<tok>
#                               [type=<tok>] [status=<int>]
#                               condition: <text to next " | " or end>
#                             status is carried only when the spec states
#                             it (no error does today); normally status is
#                             derived from kind via
#                             system.generation.errorKinds (08 fragment).

def _tok(seg, v):
    s = str(v)
    if any(ch in s for ch in ' ;,=|"') or "\n" in s or "\t" in s:
        raise C.Refuse(f"note-grammar-{seg}-{s!r}")
    return s


def _bool_tok(seg, v):
    if not isinstance(v, bool):
        raise C.Refuse(f"note-grammar-{seg}-notbool-{v!r}")
    return "true" if v else "false"


def _authfacts_bits(c):
    a = c.get("auth") or {}
    if not isinstance(a, dict):
        raise C.Refuse(f"auth-not-object-{c['id']}")
    bits = []
    if a.get("scheme") is not None:
        bits.append("scheme=" + _tok("scheme", a["scheme"]))
    for key in ("requires", "roles"):
        if a.get(key) is not None:
            if not isinstance(a[key], list):
                raise C.Refuse(f"auth-{key}-not-list-{c['id']}")
            bits.append(key + "=" + ",".join(_tok(key, x) for x in a[key]))
    if a.get("tenantPolicies") is not None:
        v = a["tenantPolicies"]
        if isinstance(v, bool):
            bits.append("tenantPolicies=" + _bool_tok("tenantPolicies", v))
        elif isinstance(v, list):
            bits.append("tenantPolicies=" + ",".join(_tok("tenantPolicies", x) for x in v))
        else:
            raise C.Refuse(f"auth-tenantPolicies-shape-{c['id']}")
    for key in ("csrf", "origin"):
        if a.get(key) is not None:
            bits.append(key + "=" + _bool_tok(key, a[key]))
    if a.get("stepUp") is not None:
        bits.append("stepUp=" + json.dumps(str(a["stepUp"])))
    if a.get("secret") is not None:
        bits.append("secret=" + _tok("secret", a["secret"]))
    return bits


def _encodein_entries(c):
    out = []
    for f in c.get("inputs") or []:
        enc = f.get("encode")
        if enc is None:
            continue
        if not isinstance(enc, dict):
            raise C.Refuse(f"encode-not-object-{c['id']}-{f.get('name')}")
        unknown = sorted(set(enc) - {"trim", "split", "as", "empty"})
        if unknown:
            raise C.Refuse(f"encode-unknown-{','.join(unknown)}-{c['id']}-{f.get('name')}")
        bits = []
        if enc.get("trim") is not None:
            bits.append("trim=" + _bool_tok("encode.trim", enc["trim"]))
        if enc.get("split") is not None:
            bits.append("split=" + json.dumps(str(enc["split"])))
        if enc.get("as") is not None:
            bits.append("as=" + _tok("encode.as", enc["as"]))
        if enc.get("empty") is not None:
            bits.append("empty=" + _tok("encode.empty", enc["empty"]))
        if not bits:
            raise C.Refuse(f"encode-empty-{c['id']}-{f.get('name')}")
        out.append(C.snake(f["name"]) + " " + " ".join(bits))
    return out


def _conform_bits(c):
    bits = []
    for spec_key, bit in (("conformanceExample", "example"),
                          ("conformanceProbe", "probe"),
                          ("conformanceSetup", "setup")):
        v = c.get(spec_key)
        if v is not None:
            if not isinstance(v, str):
                raise C.Refuse(f"conform-{bit}-not-string-{c['id']}")
            bits.append(bit + "=" + json.dumps(v))
    return bits


def _contractx_bits(c):
    bits = []
    if c.get("readOnly") is not None:
        bits.append("readOnly=" + _bool_tok("readOnly", c["readOnly"]))
    b = c.get("binding")
    if b is not None:
        if not isinstance(b, dict) or sorted(b) not in ([], ["case"], ["path"], ["case", "path"]):
            raise C.Refuse(f"binding-shape-{c['id']}")
        if b.get("path") is not None:
            bits.append("bindingPath=" + _tok("binding.path", b["path"]))
        if b.get("case") is not None:
            bits.append("bindingCase=" + _tok("binding.case", b["case"]))
    return bits


def _errfacts_entries(c):
    out = []
    for e in c.get("errors") or []:
        if e.get("name") is None or e.get("kind") is None or e.get("condition") is None:
            raise C.Refuse(f"error-fact-missing-{c['id']}-{e.get('name')}")
        cond = str(e["condition"])
        if " | " in cond or "\n" in cond or cond != cond.strip():
            raise C.Refuse(f"note-grammar-condition-{c['id']}-{e['name']}")
        bits = [f"{_tok('error-name', e['name'])} kind={_tok('error-kind', e['kind'])}"]
        if e.get("type") is not None:
            bits.append("type=" + _tok("error-type", e["type"]))
        if e.get("status") is not None:
            bits.append("status=" + _tok("error-status", e["status"]))
        bits.append("condition: " + cond)
        out.append(" ".join(bits))
    return out


def contract_note(c):
    parts = [f"contract {c['id']} ({c.get('name')})",
             f"ref {c.get('ref')}",
             f"auth {flat(c.get('auth'))}",
             f"idempotent {flat(c.get('idempotent'))}"]
    if c.get("implementedBy") is not None:
        parts.append(f"implementedBy {c['implementedBy']}")
    parts.append(f"realisation {c.get('realisation')}")
    if c.get("exposure") is not None:
        parts.append(f"exposure {c['exposure']}")
    if c.get("derivation") is not None:
        parts.append(f"derivation {flat(c['derivation'])}")
    if c.get("description"):
        parts.append(f"description: {c['description']}")
    if c.get("preconditions"):
        parts.append("preconditions: " + " | ".join(str(x) for x in c["preconditions"]))
    if c.get("postconditions"):
        parts.append("postconditions: " + " | ".join(str(x) for x in c["postconditions"]))
    errs = [e.get("name") for e in c.get("errors") or []]
    parts.append(f"errors [{', '.join(errs)}]" if errs else "errors []")
    for k in ("deployment", "tenantScope", "bffRoute", "readOnly",
              "timeoutMs", "timeoutSource", "offline", "milestone"):
        if c.get(k) is not None:
            parts.append(f"{k} {flat(c[k])}")
    # Structured facts (WG-6922): appended segments only; the legacy note
    # prefix above is byte-unchanged. `errfacts` is always last.
    bits = _authfacts_bits(c)
    if bits:
        parts.append("authfacts " + " ".join(bits))
    for grp, hdr in (("inputs", "optin"), ("outputs", "optout")):
        names = [_tok(hdr, C.snake(f["name"])) for f in c.get(grp) or []
                 if f.get("optional")]
        if names:
            parts.append(hdr + " " + ",".join(names))
    enc = _encodein_entries(c)
    if enc:
        parts.append("encodein " + " | ".join(enc))
    bits = _conform_bits(c)
    if bits:
        parts.append("conform " + " ".join(bits))
    bits = _contractx_bits(c)
    if bits:
        parts.append("contractx " + " ".join(bits))
    errs = _errfacts_entries(c)
    if errs:
        parts.append("errfacts " + " | ".join(errs))
    return "; ".join(parts)


def struct_block(name, items):
    """Request/Response struct lines for one contract side."""
    fields = fields_of(items)
    fnl = [(sn, C.render_ty(t)) for (sn, _o, t, _p) in fields]
    return type_block(name, [(name, fnl)], [t for (_s, _o, t, _p) in fields])


def error_block(name, errors):
    """Error enum lines: one variant per declared error, payload field v when typed."""
    ctors, tys, seen = [], [], set()
    for e in errors:
        vp = check_ident(C.pascal(e["name"]), "error-variant")
        if vp in seen:
            raise C.Refuse(f"dup-variant-{vp}")
        seen.add(vp)
        if e.get("type") is not None:
            t = eff_ty(e["type"], False)
            ctors.append((vp, [("v", C.render_ty(t))]))
            tys.append(t)
        else:
            ctors.append((vp, []))
    if not ctors:  # only via EMIT_EMPTY_ERRORS: specc's uninhabited enum
        return [f"type ${name} :: ."]
    return type_block(name, ctors, tys)


def contract_block(c, taken_types, taken_defs):
    """Lines for one contract (Request/Response[/Error] types + hole def + note), or Refuse."""
    cid = c["id"]
    base = check_ident(C.pascal(cid), "contract-type")
    req, resp, err = base + "Request", base + "Response", base + "Error"
    for n in (req, resp, err):
        check_ident(n, "contract-type")
        if n in taken_types:
            raise C.Refuse(f"dup-name-{n}")
    defname = check_ident("contract_" + C.snake(cid), "contract-def")
    if defname in taken_defs:
        raise C.Refuse(f"dup-name-{defname}")
    type_lines = struct_block(req, c.get("inputs") or [])
    type_lines += struct_block(resp, c.get("outputs") or [])
    errors = c.get("errors") or []
    if errors or EMIT_EMPTY_ERRORS:
        type_lines += error_block(err, errors)
    req_ref = f"adt(strata.types.{req}, [])"
    resp_ref = f"adt(strata.types.{resp}, [])"
    hole = C.nl_str("contract-handler:" + hole_reason(c))
    def_lines = [f"def ${defname} :: arrow({req_ref}, [], {resp_ref}).",
                 f"${defname}(Request1) := hole({resp_ref}, {hole}).",
                 doc_note(defname, contract_note(c))]
    taken_types.update((req, resp, err))
    taken_defs.add(defname)
    return type_lines, def_lines


def emit_contracts(d):
    """(text, stats) for strata-contracts.nl; per-item refusals recorded, never raised."""
    taken_types = {C.pascal(t) for t in C.TYPES} | {"Timestamp", "DurationMs", "Uuid", "Json"}
    taken_defs = {C.snake(f) for f in C.FNS} | {"contract_" + C.snake(c["id"]) for c in []}
    type_blocks, def_blocks, refuses = [], [], {}
    nerr_types = nempty_err = 0
    for c in d.get("contracts") or []:
        cid = c.get("id", "<no-id>")
        try:
            tl, dl = contract_block(c, taken_types, taken_defs)
            type_blocks.append("\n".join(tl))
            def_blocks.append("\n".join(dl))
            if c.get("errors"):
                nerr_types += 1
            else:
                nempty_err += 1
        except C.Refuse as e:
            refuses[cid] = str(e)
        except Exception as e:  # never crash the run for one item
            refuses[cid] = f"unexpected-{type(e).__name__}: {e}"
    types_text = "module strata.types.\n\n" + "\n\n".join(type_blocks) + ("\n" if type_blocks else "")
    defs_text = "module strata.fn.\n\n" + "\n\n".join(def_blocks) + ("\n" if def_blocks else "")
    stats = {"total": len(d.get("contracts") or []), "emitted": len(def_blocks),
             "refused": refuses, "error_types": nerr_types,
             "empty_error_contracts": nempty_err}
    return types_text, defs_text, stats


# ---------- census of the remaining boundary sections ----------

# (section, specc consumer evidence, decision, reason). Decision codes:
#   DATA-ONLY-SEED-NOTES - no named Rust type is generated from the section;
#     seed the items as spec-store notes (WG-6887 workstream) instead.
#   ABSENT-SECTION - the section does not occur in the platform dump.
OTHER_SECTIONS = [
    ("copies",
     "layers.rs only (product-file section-name validation); no backend consumes it",
     "DATA-ONLY-SEED-NOTES",
     "copies describe stored copies (erasure/freshness/heldBy) as data; specc "
     "generates no Rust type from them"),
    ("capabilities",
     "backend/access_model.rs constant tables in the routes module; catalogue.rs",
     "DATA-ONLY-SEED-NOTES",
     "capabilities become constant-table entries the generated authorizer "
     "checks by id; no per-item named type is generated"),
    ("quotas",
     "backend/quotas.rs (Quota/MeteredQuota constants + Quota::check) over prelude types",
     "DATA-ONLY-SEED-NOTES",
     "each quota is a data constant of the hand-written prelude Quota type, "
     "not a generated named type; the pure check() needs prelude types first"),
    ("plans",
     "backend/access_model.rs plan-entitlement constant tables",
     "DATA-ONLY-SEED-NOTES",
     "plans are entitlement data (allowances/meter limits) read by id; "
     "no per-plan generated type"),
    ("grants",
     "backend/access_model.rs constant tables",
     "DATA-ONLY-SEED-NOTES",
     "the platform grant template is access-model data; no generated type"),
    ("delegations",
     "backend/access_model.rs constant tables",
     "DATA-ONLY-SEED-NOTES",
     "delegation templates are access-model data; no generated type"),
    ("tokenScopes",
     "backend/access_model.rs (spec.token_scopes) constant tables; load.rs IR",
     "DATA-ONLY-SEED-NOTES",
     "token scopes are capability lists consumed as tables; no generated type"),
    ("featureFlags",
     "backend/routes.rs + backend/access_model.rs flag-rollout tables",
     "DATA-ONLY-SEED-NOTES",
     "flags gate capabilities as data in the generated authorizer; "
     "no per-flag generated type"),
    ("validations",
     "backend/validations.rs validate() impls on contract request and record types",
     "DATA-ONLY-SEED-NOTES",
     "validations attach rules to existing types (behaviour, no new named "
     "type); seed as notes on the contract/record they constrain"),
    ("languages",
     "language.rs + function/* (the expression-language definition)",
     "DATA-ONLY-SEED-NOTES",
     "the single language item defines the function-body language convert.py "
     "already translates; it generates no Rust type of its own"),
    ("components",
     "backend/contracts.rs trait per implementedBy component; backend/routes.rs "
     "per-component routes/client; deploy.rs manifests",
     "DATA-ONLY-SEED-NOTES",
     "components generate traits (from contracts, already covered by the "
     "contract defs' implementedBy notes) and deployment manifests, not a "
     "per-component record shape"),
    ("relationships",
     "deploy.rs deployment manifests only",
     "DATA-ONLY-SEED-NOTES",
     "relationships describe deployment wiring; no generated Rust type"),
    ("screens",
     "bundle_ui.rs / web_screens.rs / web_kernel.rs UI bundle code",
     "DATA-ONLY-SEED-NOTES",
     "screens generate UI bundle code, not model-crate Rust types"),
    ("forms",
     "bundle_ui.rs / web_kernel.rs UI bundle code",
     "DATA-ONLY-SEED-NOTES",
     "forms generate UI bundle code over contract inputs; no generated type"),
    ("actions",
     "bundle_ui.rs / web_kernel.rs UI bundle code",
     "DATA-ONLY-SEED-NOTES",
     "UI actions (distinct from the spec type Action) generate bundle code; "
     "no generated type"),
    ("liveBindings",
     "bundle_ui.rs / web_kernel.rs UI bundle code",
     "DATA-ONLY-SEED-NOTES",
     "live bindings generate bundle refresh wiring; no generated type"),
    ("errorMessages",
     "bundle_ui.rs UI bundle code",
     "DATA-ONLY-SEED-NOTES",
     "error messages are bundle text keyed by field/kind; no generated type"),
    ("presentations",
     "bundle.rs / bundle_ui.rs / layers.rs product-file handling only; "
     "absent from the platform dump",
     "ABSENT-SECTION",
     "not a platform section in this dump (0 items); product files may "
     "declare it as views (layers.rs PRODUCT_SECTIONS)"),
    ("retentions",
     "backend/retentions.rs RETENTIONS table + anonymise() methods on record types",
     "DATA-ONLY-SEED-NOTES",
     "retentions are a data table plus methods on the already-emitted record "
     "types; seed as notes on the record each retention governs"),
    ("retries",
     "backend/retries.rs RetryPolicy constants + wait_after()",
     "DATA-ONLY-SEED-NOTES",
     "each retry is a data constant of the prelude RetryPolicy type; "
     "wait_after() needs prelude types first"),
    ("meters",
     "no direct specc consumer (grep: no \"meters\" section read in "
     "spec-compiler/src); referenced by id from quotas and plan allowances",
     "DATA-ONLY-SEED-NOTES",
     "meters are a catalogue of ids other sections reference; specc "
     "generates nothing from the section itself"),
    ("roles",
     "backend/access_model.rs + backend/routes.rs auth tables; bundle.rs",
     "DATA-ONLY-SEED-NOTES",
     "roles become auth constant tables (capability lists by role id); "
     "no per-role generated type"),
]

CENSUS_ORDER = ["records", "contracts"] + [s for (s, _c, _d, _r) in OTHER_SECTIONS]


def census_text(d, rec_stats, con_stats):
    full_types = {t["id"] for t in d.get("types") or []}
    only_full = sorted(full_types - set(C.TYPES))
    only_small = sorted(set(C.TYPES) - full_types)
    L = []
    L.append("Strata boundary census (WG-6883)")
    L.append(f"source: {FULL_DUMP}")
    L.append(f"convert.py TYPES (small dump): {len(C.TYPES)}; full dump types: {len(full_types)}; "
             f"only-in-full: {len(only_full)}{only_full[:10]}; only-in-small: {len(only_small)}{only_small[:10]}")
    L.append(f"flags: EMIT_KEYS={EMIT_KEYS} EMIT_EMPTY_ERRORS={EMIT_EMPTY_ERRORS}")
    L.append("")
    L.append("== records (strata-records.nl, module strata.types) ==")
    L.append(f"items: {rec_stats['total']}; emitted: {rec_stats['emitted']} record types"
             + (f" + {rec_stats['keys']} key types" if EMIT_KEYS else " (no key types)")
             + f"; fields: {rec_stats['fields']}; refused: {len(rec_stats['refused'])}")
    for rid, reason in sorted(rec_stats["refused"].items()):
        L.append(f"  REFUSED {rid}\t{reason}")
    L.append(f"decision: emit typed .nl (specc backend/records.rs generates "
             f"Rec* structs + Rec*Key structs in crates/model/records)")
    L.append("  entity decls: NOT emitted - Noema entity needs a parent container "
             "type + collection path + code; records are flat (owner/scope "
             "metadata), specc generates no container. Types + doc notes only.")
    L.append("")
    L.append("== contracts (strata-contracts.nl, module strata.fn) ==")
    L.append(f"items: {con_stats['total']}; emitted: {con_stats['emitted']} contracts "
             f"({con_stats['emitted']} Request + {con_stats['emitted']} Response types, "
             f"{con_stats['error_types']} Error types, {con_stats['emitted']} hole defs); "
             f"refused: {len(con_stats['refused'])}")
    L.append(f"  contracts declaring no errors (no Error type emitted): "
             f"{con_stats['empty_error_contracts']}")
    if EMIT_EMPTY_ERRORS:
        L.append("  EMIT_EMPTY_ERRORS on: uninhabited Error types emitted for those")
    for cid, reason in sorted(con_stats["refused"].items()):
        L.append(f"  REFUSED {cid}\t{reason}")
    L.append("decision: emit typed .nl (specc backend/contracts.rs generates "
             "<Name>Request/<Name>Response/<Name>Error in crates/model/contracts; "
             "defs are hole stubs - handlers are the implementing components' work)")
    L.append("")
    L.append("== other boundary sections (no typed .nl; see decision per section) ==")
    for (sec, consumer, decision, reason) in OTHER_SECTIONS:
        v = d.get(sec)
        n = len(v) if isinstance(v, list) else 0
        present = f"present, {n} items" if isinstance(v, list) else (
            "ABSENT from dump" if v is None else f"present ({type(v).__name__})")
        L.append(f"-- {sec}: {present}; emitted 0; refused {n} [{decision}]")
        L.append(f"   consumer: {consumer}")
        L.append(f"   reason: {reason}")
    L.append("")
    taxonomy = collections.Counter()
    for stats in (rec_stats, con_stats):
        for reason in stats["refused"].values():
            taxonomy[reason.split("-")[0] + ("-" + reason.split("-")[1] if "-" in reason else "")] += 1
    L.append("== refusal taxonomy (records + contracts) ==")
    if taxonomy:
        for k, n in taxonomy.most_common():
            L.append(f"  {n:4d}  {k}")
    else:
        L.append("  (no per-item refusals)")
    L.append("section decisions: emitted=records,contracts; "
             "DATA-ONLY-SEED-NOTES=" + str(sum(1 for _s, _c, dec, _r in OTHER_SECTIONS if dec == "DATA-ONLY-SEED-NOTES"))
             + "; ABSENT-SECTION=" + str(sum(1 for _s, _c, dec, _r in OTHER_SECTIONS if dec == "ABSENT-SECTION")))
    return "\n".join(L) + "\n"


def main():
    d = json.load(open(FULL_DUMP, encoding="utf-8"))
    OUT.mkdir(parents=True, exist_ok=True)
    rec_text, rec_stats = emit_records(d)
    con_types_text, con_defs_text, con_stats = emit_contracts(d)
    (OUT / "strata-records.nl").write_text(rec_text, encoding="utf-8")
    (OUT / "strata-contract-types.nl").write_text(con_types_text, encoding="utf-8")
    (OUT / "strata-contracts.nl").write_text(con_defs_text, encoding="utf-8")
    (OUT / "census.txt").write_text(census_text(d, rec_stats, con_stats), encoding="utf-8")
    print(f"records: emitted {rec_stats['emitted']}/{rec_stats['total']} "
          f"(+{rec_stats['keys']} keys), refused {len(rec_stats['refused'])}")
    print(f"contracts: emitted {con_stats['emitted']}/{con_stats['total']} "
          f"({con_stats['error_types']} error types), refused {len(con_stats['refused'])}")
    for rid, reason in sorted({**rec_stats['refused'], **con_stats['refused']}.items()):
        print(f"  REFUSED {rid}\t{reason}")
    print(f"wrote {OUT / 'strata-records.nl'}, {OUT / 'strata-contracts.nl'}, {OUT / 'census.txt'}")


if __name__ == "__main__":
    main()
