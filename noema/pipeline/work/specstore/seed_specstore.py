"""Seed the Strata spec's non-typed sections into Noema spec-store notes (WG-6887).

Reads the manifest-resolved Strata spec dump (all 58 sections) and emits one
Tier 0 note object per entity for every section not already covered by another
workstream:

    object('strata.spec.<slug>', note('strata.spec.<slug>', "<compact JSON>")).

Object ids are ``strata.spec.`` + ``slugOf`` (``Noema.Lang.Elab.slugOf``:
lower-case, ``_`` -> ``-``, ``:`` -> ``.``) of the entity's own ``id``.  No
REQ-/AC- renaming is invented.  Singleton sections with no ``id`` of their own
(``exegra``, ``vocabulary``) take the section name as the slug; ``system``
carries id ``strata`` and therefore seeds as ``strata.spec.strata``.

Sections already covered elsewhere are excluded wholesale (see ``COVERED``):
``types``/``records``/``contracts`` (boundary typed conversion), ``functions``
(WG-6875) and ``behaviors``/``events`` (WG-6886).

The module is importable and has no side effects on import.  Running it writes
``seed-specstore.nl`` and ``census.txt`` next to this file (override with
``--out``/``--census``) and validates its own output structurally (balanced
quotes/parens per clause) plus by round-trip: every emitted note text is
unescaped and parsed back as JSON and compared to the source entity.

Python only: no lake/cargo/noema-lang invocation happens here.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from strata_paths import FULL as DEFAULT_DUMP, OUT_ROOT as _OUT_ROOT
HOME = "strata"
WORKSTREAM = "WG-6887 (parent WG-6882)"

# Sections excluded from seeding because another workstream owns them.
# Keys are dump section names (note the dump spells it "behaviors").
COVERED: dict[str, str] = {
    "types": "already covered: boundary typed conversion (types/records/contracts)",
    "records": "already covered: boundary typed conversion (types/records/contracts)",
    "contracts": "already covered: boundary typed conversion (types/records/contracts)",
    "functions": "already covered: WG-6875 (functions)",
    "behaviors": "already covered: WG-6886 (behaviours/events)",
    "events": "already covered: WG-6886 (behaviours/events)",
    # deploy.jsonc keys merged into the generated full dump (WG-6963): a
    # deployment profile, not spec entities; never seeded.
    "containerfile": "not a spec section: deploy.jsonc profile (WG-6963)",
    "context": "not a spec section: deploy.jsonc profile (WG-6963)",
    "rollout": "not a spec section: deploy.jsonc profile (WG-6963)",
    "units": "not a spec section: deploy.jsonc profile (WG-6963)",
}

# Singleton (non-list) sections in the dump.  A list element without a string
# "id" is refused by name; a singleton without one falls back to its section
# name ("exegra", "vocabulary").
SINGLETON_SECTIONS = ("exegra", "system", "vocabulary")


def slugOf(s: str) -> str:
    """`Noema.Lang.Elab.slugOf`: lower-case, '_' -> '-', ':' -> '.'."""
    out = []
    for c in s:
        if c == "_":
            out.append("-")
        elif c == ":":
            out.append(".")
        else:
            out.append(c.lower())
    return "".join(out)


class Unescapable(ValueError):
    """Raised when a text cannot be written in Tier 0 string/atom syntax."""


def escape_nl(text: str, quote: str = '"') -> str:
    """Escape `text` for a double-quoted Tier 0 string (quote='"') or a
    single-quoted atom body (quote="'"), matching `escapeInto` in
    Noema/Lang/Term.lean: the delimiter, backslash, \\n, \\r, \\t are escaped
    short; other C0 controls and DEL become \\xHH.  Lone surrogates cannot be
    UTF-8 encoded and are refused."""
    out: list[str] = []
    for c in text:
        o = ord(c)
        if c == quote:
            out.append("\\" + c)
        elif c == "\\":
            out.append("\\\\")
        elif c == "\n":
            out.append("\\n")
        elif c == "\r":
            out.append("\\r")
        elif c == "\t":
            out.append("\\t")
        elif o < 32 or o == 127:
            out.append("\\x%02x" % o)
        elif 0xD800 <= o <= 0xDFFF:
            raise Unescapable(f"lone surrogate U+{o:04X} cannot be UTF-8 encoded")
        else:
            out.append(c)
    result = "".join(out)
    try:
        result.encode("utf-8")
    except UnicodeEncodeError as exc:  # pragma: no cover - surrogates handled above
        raise Unescapable(str(exc)) from exc
    return result


_ESCAPES = {"n": "\n", "r": "\r", "t": "\t", "\\": "\\", '"': '"', "'": "'"}


def unescape_nl(text: str) -> str:
    """Inverse of `escape_nl`; raises ValueError on an unknown escape."""
    out: list[str] = []
    i = 0
    while i < len(text):
        c = text[i]
        if c != "\\":
            out.append(c)
            i += 1
            continue
        if i + 1 >= len(text):
            raise ValueError("unterminated escape at end of quoted text")
        e = text[i + 1]
        if e in _ESCAPES:
            out.append(_ESCAPES[e])
            i += 2
        elif e == "x":
            hexpart = text[i + 2 : i + 4]
            if len(hexpart) != 2 or any(h not in "0123456789abcdefABCDEF" for h in hexpart):
                raise ValueError(f"\\x escape needs two hex digits, found {hexpart!r}")
            value = int(hexpart, 16)
            if value >= 128:
                raise ValueError(f"\\xHH escape U+{value:02X} is not a control character")
            out.append(chr(value))
            i += 4
        else:
            raise ValueError(f"unknown escape '\\{e}'")
    return "".join(out)


def compact_json(entity: object) -> str:
    """The note text: compact JSON of the entity, field order preserved,
    no fields dropped.  `ensure_ascii=False` keeps non-ASCII characters as
    themselves (JSON still escapes C0 controls as \\uXXXX)."""
    return json.dumps(entity, ensure_ascii=False, separators=(",", ":"), allow_nan=False)


@dataclass
class Record:
    section: str
    index: int
    source_id: str
    base_slug: str
    final_slug: str
    object_id: str
    entity: object
    text: str  # compact JSON


@dataclass
class Refusal:
    section: str
    index: int
    source_id: str
    reason: str


@dataclass
class SectionCensus:
    section: str
    status: str  # "seeded" or the COVERED reason
    entities: int = 0
    emitted: int = 0
    refused: int = 0
    json_bytes: int = 0
    nl_bytes: int = 0


@dataclass
class BuildResult:
    records: list[Record] = field(default_factory=list)
    refusals: list[Refusal] = field(default_factory=list)
    collisions: list[dict] = field(default_factory=list)  # per disambiguated entity
    collision_groups: list[dict] = field(default_factory=list)
    census: dict[str, SectionCensus] = field(default_factory=dict)
    xhh_entities: int = 0  # seeded entities whose note text needed a \xHH escape
    # Slug census over the covered sections, for the cross-check in census.txt:
    covered_slug_entities: int = 0
    global_slug_collision_groups: list[str] = field(default_factory=list)


def _source_id(section: str, entity: object, is_list_element: bool) -> str | None:
    if isinstance(entity, dict):
        eid = entity.get("id")
        if isinstance(eid, str) and eid:
            return eid
    if not is_list_element:
        return section  # exegra / vocabulary: no id of their own
    return None


def _bad_id_chars(source_id: str) -> list[str]:
    return [c for c in source_id if ord(c) < 32 or ord(c) == 127 or 0xD800 <= ord(c) <= 0xDFFF]


def build(data: dict) -> BuildResult:
    """Collect candidate records from a parsed dump, refusing by name any
    entity with no string id, an id containing control characters, JSON that
    cannot be written, or note text that `escape_nl` refuses.  Slug collisions
    are resolved after collection (see module docstring / census)."""
    result = BuildResult()
    candidates: list[Record] = []
    covered_slugs: Counter[str] = Counter()

    for section, value in data.items():
        covered = section in COVERED
        sc = SectionCensus(section=section, status=COVERED[section] if covered else "seeded")
        result.census[section] = sc
        is_list = isinstance(value, list)
        items = list(enumerate(value)) if is_list else [(0, value)]
        sc.entities = len(items)
        for index, entity in items:
            try:
                text = compact_json(entity)
            except (TypeError, ValueError) as exc:
                if not covered:
                    result.refusals.append(Refusal(section, index, "<unserialisable>", f"compact JSON failed: {exc}"))
                    sc.refused += 1
                continue
            sc.json_bytes += len(text.encode("utf-8"))
            if covered:
                sid = _source_id(section, entity, is_list)
                if sid is not None and not _bad_id_chars(sid):
                    covered_slugs[slugOf(sid)] += 1
                    result.covered_slug_entities += 1
                continue
            source_id = _source_id(section, entity, is_list)
            if source_id is None:
                result.refusals.append(Refusal(section, index, "<no id>", "missing string 'id' in list element"))
                sc.refused += 1
                continue
            bad = _bad_id_chars(source_id)
            if bad:
                desc = ", ".join(f"U+{ord(c):04X}" for c in bad)
                result.refusals.append(Refusal(section, index, repr(source_id), f"id contains control character(s): {desc}"))
                sc.refused += 1
                continue
            try:
                escaped = escape_nl(text)
            except Unescapable as exc:
                result.refusals.append(Refusal(section, index, source_id, f"unescapable note text: {exc}"))
                sc.refused += 1
                continue
            slug = slugOf(source_id)
            if not slug:
                result.refusals.append(Refusal(section, index, source_id, "id slugs to the empty string"))
                sc.refused += 1
                continue
            if "\\x" in escaped:
                result.xhh_entities += 1
            candidates.append(
                Record(
                    section=section,
                    index=index,
                    source_id=source_id,
                    base_slug=slug,
                    final_slug=slug,
                    object_id="",
                    entity=entity,
                    text=text,
                )
            )

    _resolve_collisions(candidates, result)
    result.records = list(candidates)
    seeded_slugs = Counter(r.base_slug for r in candidates)
    result.global_slug_collision_groups = sorted(
        slug for slug in set(seeded_slugs) | set(covered_slugs) if seeded_slugs[slug] + covered_slugs[slug] > 1
    )

    for rec in candidates:
        rec.object_id = f"{HOME}.spec.{rec.final_slug}"
        sc = result.census[rec.section]
        sc.emitted += 1

    return result


def _resolve_collisions(candidates: list[Record], result: BuildResult) -> None:
    """Resolution, in order: (1) a slug used by exactly one seeded entity is
    the final slug; (2) every member of a colliding group is disambiguated
    with its section: `<slug>.<slugOf(section)>`; (3) any group still colliding
    (duplicate ids inside one section, or a section-disambiguated slug that
    another entity owns naturally) is numbered `-2`, `-3`, ... in dump order,
    skipping slugs already taken.  Every entity whose final slug differs from
    its base slug is recorded in `result.collisions`."""
    by_slug: dict[str, list[Record]] = defaultdict(list)
    for rec in candidates:
        by_slug[rec.base_slug].append(rec)

    for slug, group in by_slug.items():
        if len(group) == 1:
            continue
        result.collision_groups.append(
            {
                "slug": slug,
                "members": [(r.section, r.index, r.source_id) for r in group],
            }
        )
        for rec in group:
            rec.final_slug = f"{slug}.{slugOf(rec.section)}"

    taken = Counter(r.final_slug for r in candidates)
    # Final slugs claimed exactly once by a non-colliding group stay reserved.
    reserved = {s for s, n in taken.items() if n == 1}
    seen: set[str] = set()
    for rec in candidates:  # dump order
        if rec.final_slug not in seen and taken[rec.final_slug] == 1:
            seen.add(rec.final_slug)
            continue
        if rec.final_slug not in seen and rec.final_slug not in reserved:
            seen.add(rec.final_slug)
            continue
        base = rec.final_slug
        n = 2
        while f"{base}-{n}" in seen or f"{base}-{n}" in reserved:
            n += 1
        rec.final_slug = f"{base}-{n}"
        seen.add(rec.final_slug)

    # `seen` now holds every final slug except collision-group members that
    # kept a unique section-disambiguated slug; rebuild the taken set fully.
    final_counts = Counter(r.final_slug for r in candidates)
    assert all(n == 1 for n in final_counts.values()), "unresolved slug collision"

    for rec in candidates:
        if rec.final_slug != rec.base_slug:
            result.collisions.append(
                {
                    "base_slug": rec.base_slug,
                    "section": rec.section,
                    "index": rec.index,
                    "source_id": rec.source_id,
                    "final_id": f"{HOME}.spec.{rec.final_slug}",
                    "stage": "section-disambiguated"
                    if rec.final_slug == f"{rec.base_slug}.{slugOf(rec.section)}"
                    else "section-disambiguated + ordinal",
                }
            )


def render(records: list[Record]) -> str:
    """One Tier 0 clause per record, in object-id order (the canonical
    snapshot order of Noema.Lang.Store), ids always single-quoted."""
    lines = []
    for rec in sorted(records, key=lambda r: r.object_id):
        qid = escape_nl(rec.object_id, quote="'")
        qtext = escape_nl(rec.text)
        lines.append(f"object('{qid}', note('{qid}', \"{qtext}\")).")
    return "".join(line + "\n" for line in lines)


# --- structural validation -------------------------------------------------


def split_clauses(text: str) -> tuple[list[str], list[str]]:
    """Split Tier 0 clause text on the end mark ('.' at paren depth 0,
    outside any quoted string/atom).  Returns (clauses, errors)."""
    clauses: list[str] = []
    errors: list[str] = []
    depth = 0
    in_quote: str | None = None
    escaped = False
    start = 0
    for i, c in enumerate(text):
        if in_quote is not None:
            if escaped:
                escaped = False
            elif c == "\\":
                escaped = True
            elif c == in_quote:
                in_quote = None
            elif ord(c) < 32 or ord(c) == 127:
                errors.append(f"raw control character U+{ord(c):04X} inside quoted text at offset {i}")
            continue
        if c in ("'", '"'):
            in_quote = c
        elif c in "([":
            depth += 1
        elif c in ")]":
            depth -= 1
            if depth < 0:
                errors.append(f"unbalanced closing {c!r} at offset {i}")
                depth = 0
        elif c == "%":
            errors.append(f"'%' outside a string at offset {i} (comments are not Tier 0)")
        elif c == "." and depth == 0:
            nxt = text[i + 1] if i + 1 < len(text) else ""
            if nxt == "" or nxt in " \t\r\n":
                clauses.append(text[start : i + 1])
                start = i + 1
            else:
                errors.append(f"clause end '.' not followed by white space at offset {i}")
    if in_quote is not None:
        errors.append(f"unterminated quoted text starting with {in_quote!r}")
    if depth != 0:
        errors.append(f"unbalanced parentheses/brackets: final depth {depth}")
    return clauses, errors


_CLAUSE_RE = re.compile(
    r"^object\('((?:\\.|[^'\\])*)', note\('((?:\\.|[^'\\])*)', \"((?:\\.|[^\"\\])*)\"\)\)\.$",
    re.DOTALL,
)


def parse_seed_text(text: str) -> tuple[list[tuple[str, str]], list[str]]:
    """Parse emitted seed text into (object_id, note_text) pairs with a
    structural check per clause: exactly
    `object('<id>', note('<id>', "<text>")).`, both ids equal and under
    `strata.spec.`, escapes valid, no duplicate ids.  Returns (pairs, errors)."""
    clauses, errors = split_clauses(text)
    pairs: list[tuple[str, str]] = []
    seen: dict[str, int] = {}
    for n, clause in enumerate(clauses, start=1):
        stripped = clause.strip()
        if not stripped:
            continue
        m = _CLAUSE_RE.match(stripped)
        if not m:
            errors.append(f"clause {n}: does not match object('<id>', note('<id>', \"<text>\")). shape")
            continue
        try:
            oid = unescape_nl(m.group(1))
            nid = unescape_nl(m.group(2))
            note_text = unescape_nl(m.group(3))
        except ValueError as exc:
            errors.append(f"clause {n}: bad escape: {exc}")
            continue
        if oid != nid:
            errors.append(f"clause {n}: object id {oid!r} != note id {nid!r}")
            continue
        if not oid.startswith(f"{HOME}.spec.") or oid == f"{HOME}.spec.":
            errors.append(f"clause {n}: id {oid!r} is not under {HOME}.spec.")
            continue
        if oid in seen:
            errors.append(f"clause {n}: duplicate object id {oid!r} (first at clause {seen[oid]})")
            continue
        seen[oid] = n
        pairs.append((oid, note_text))
    return pairs, errors


def validate_records(result: BuildResult, rendered: str) -> list[str]:
    """Full check of `rendered` against the build: structural validity plus
    round-trip (unescaped note text parses as JSON equal to the entity)."""
    pairs, errors = parse_seed_text(rendered)
    by_id = {rec.object_id: rec for rec in result.records}
    if len(pairs) != len(result.records):
        errors.append(f"clause count {len(pairs)} != record count {len(result.records)}")
    for oid, note_text in pairs:
        rec = by_id.get(oid)
        if rec is None:
            errors.append(f"unexpected object id {oid!r} in rendered text")
            continue
        try:
            decoded = json.loads(note_text)
        except ValueError as exc:
            errors.append(f"{oid}: note text is not valid JSON: {exc}")
            continue
        if decoded != rec.entity:
            errors.append(f"{oid}: round-tripped JSON differs from source entity")
        if note_text != rec.text:
            errors.append(f"{oid}: round-tripped note text differs from compact JSON")
    return errors


# --- census ------------------------------------------------------------------


def existing_seed_ids(seed_path: Path) -> list[str] | None:
    """Object ids already used by a sibling seed file, if present (read-only
    cross-check; not part of the dump build)."""
    if not seed_path.exists():
        return None
    pairs, errors = parse_seed_text(seed_path.read_text(encoding="utf-8"))
    if errors:
        return [f"<unparsable seed file: {errors[0]}>"]
    return [oid for oid, _ in pairs]


def write_census(result: BuildResult, rendered: str, dump_path: Path, out_path: Path, census_path: Path) -> str:
    # nl_bytes per section, recomputed from the rendered lines by object id.
    line_by_id: dict[str, int] = {}
    for line in rendered.splitlines(keepends=True):
        pairs, errors = parse_seed_text(line)
        if not errors and pairs:
            line_by_id[pairs[0][0]] = len(line.encode("utf-8"))
    for rec in result.records:
        result.census[rec.section].nl_bytes += line_by_id.get(rec.object_id, 0)

    total_entities = sum(sc.entities for sc in result.census.values())
    seeded_entities = sum(sc.entities for sc in result.census.values() if sc.status == "seeded")
    covered_entities = total_entities - seeded_entities
    emitted = sum(sc.emitted for sc in result.census.values())
    refused = sum(sc.refused for sc in result.census.values())
    json_bytes = sum(sc.json_bytes for sc in result.census.values())
    nl_bytes = sum(sc.nl_bytes for sc in result.census.values())

    lines: list[str] = []
    lines.append(f"Strata spec-store seed census ({WORKSTREAM})")
    lines.append(f"dump:        {dump_path}")
    lines.append(f"seed file:   {out_path} ({len(rendered.encode('utf-8'))} bytes, {emitted} clauses)")
    lines.append(f"generator:   {Path(__file__).name} (this census is written by its __main__)")
    lines.append("")
    lines.append("Definitions")
    lines.append("  entities   = list elements, or 1 for a singleton section (exegra/system/vocabulary)")
    lines.append("  json_bytes = sum over entities of len(compact_json(entity) as UTF-8);")
    lines.append("               compact JSON = json.dumps(..., ensure_ascii=False, separators=(',', ':'))")
    lines.append("  nl_bytes   = bytes of the emitted Tier 0 clause lines for the section (0 if covered/refused)")
    lines.append("  clause     = object('<id>', note('<id>', \"<compact JSON>\")).  one per line, object-id order")
    lines.append("  slug       = slugOf(id) per Noema.Lang.Elab: lower-case, '_'->'-', ':'->'.'")
    lines.append("")
    lines.append("Totals (reconciliation)")
    lines.append(f"  dump sections:            {len(result.census)}")
    lines.append(f"  seeded sections:          {sum(1 for sc in result.census.values() if sc.status == 'seeded')}")
    lines.append(f"  already-covered sections: {sum(1 for sc in result.census.values() if sc.status != 'seeded')}")
    lines.append(f"  entities in dump:         {total_entities}")
    lines.append(f"  entities seeded-scope:    {seeded_entities} (emitted {emitted} + refused {refused})")
    lines.append(f"  entities already-covered: {covered_entities}")
    lines.append(f"  check emitted+refused+covered == dump entities: {emitted + refused + covered_entities == total_entities}")
    lines.append(f"  json_bytes (all sections, per-entity sum): {json_bytes}")
    lines.append(f"  nl_bytes (seeded sections, emitted lines): {nl_bytes}")
    lines.append(f"  seeded entities whose note text needed a \\xHH escape: {result.xhh_entities}")
    lines.append("")
    lines.append("Per section (dump order)")
    lines.append("  section         status                                                       entities  emitted  refused  json_bytes  nl_bytes")
    for sc in result.census.values():
        status = sc.status if sc.status == "seeded" else sc.status.replace("already covered: ", "covered: ")
        lines.append(
            f"  {sc.section:<16}{status:<61}{sc.entities:>8}{sc.emitted:>9}{sc.refused:>9}{sc.json_bytes:>12}{sc.nl_bytes:>10}"
        )
    lines.append(
        f"  {'TOTAL':<16}{'':<61}{total_entities:>8}{emitted:>9}{refused:>9}{json_bytes:>12}{nl_bytes:>10}"
    )
    lines.append("")
    lines.append("Slug collisions")
    if result.collision_groups:
        lines.append(f"  collision groups: {len(result.collision_groups)}")
        for g in result.collision_groups:
            members = "; ".join(f"{sec}[{idx}] id={src!r}" for sec, idx, src in g["members"])
            lines.append(f"    slug {g['slug']!r}: {members}")
    else:
        lines.append("  collision groups: 0 (every seeded slug is unique across all seeded sections).")
        lines.append(
            f"  covered-section slug check: {result.covered_slug_entities} entities in covered sections;"
            f" global (seeded+covered) collision groups: {len(result.global_slug_collision_groups)}"
        )
        if result.global_slug_collision_groups:
            lines.append(f"    global collision slugs: {', '.join(result.global_slug_collision_groups)}")
        lines.append("  The disambiguation path below is implemented but unused on this dump.")
    if result.collisions:
        lines.append(f"  disambiguated entities: {len(result.collisions)}")
        for c in result.collisions:
            lines.append(
                f"    {c['section']}[{c['index']}] id={c['source_id']!r} base_slug={c['base_slug']!r}"
                f" -> {c['final_id']} ({c['stage']})"
            )
    else:
        lines.append("  disambiguated entities: 0")
    lines.append("  resolution rule (implemented in _resolve_collisions): a colliding slug group is")
    lines.append("  disambiguated as <slug>.<slugOf(section)> for every member; any remainder is")
    lines.append("  numbered -2, -3, ... in dump order.  Singleton slugs: exegra -> strata.spec.exegra,")
    lines.append("  system (id 'strata') -> strata.spec.strata, vocabulary -> strata.spec.vocabulary.")
    lines.append("")
    lines.append("Refusals (by name)")
    if result.refusals:
        lines.append(f"  refused entities: {len(result.refusals)}")
        for r in result.refusals:
            lines.append(f"    {r.section}[{r.index}] id={r.source_id}: {r.reason}")
    else:
        lines.append("  refused entities: 0")
    lines.append("  Escape rule: \\n \\r \\t \\\" \\\\ short; other C0 controls and DEL as \\xHH (Term.lean);")
    lines.append("  lone surrogates and ids containing control characters are refused above.")
    lines.append("  (In the seeded scope no entity needed refusal: JSON encoding already escapes")
    lines.append("  C0 controls, and the one DEL-bearing entity in the dump sits in the covered")
    lines.append("  functions section.)")
    lines.append("")
    # Cross-check against the pre-existing slice seed, if it is present.
    sibling = next(
        (
            p / "seed-spec-strata.nl"
            for p in (out_path.parent, out_path.parent.parent, out_path.parent.parent.parent)
            if (p / "seed-spec-strata.nl").exists()
        ),
        out_path.parent / "seed-spec-strata.nl",
    )
    prior = existing_seed_ids(sibling)
    lines.append("Cross-check against pre-existing seed file")
    if prior is None:
        lines.append(f"  {sibling}: not present; no cross-check performed")
    else:
        ours = {rec.object_id for rec in result.records}
        hits = sorted(set(prior) & ours)
        lines.append(f"  {sibling}: {len(prior)} object ids; overlap with this seed: {len(hits)}")
        for h in hits:
            lines.append(f"    OVERLAP {h}")
    lines.append("")
    text = "\n".join(lines) + "\n"
    census_path.write_bytes(text.encode("utf-8"))
    return text


def main(argv: list[str] | None = None) -> int:
    here = Path(__file__).resolve().parent
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dump", type=Path, default=DEFAULT_DUMP)
    ap.add_argument("--out", type=Path, default=_OUT_ROOT / "work" / "specstore" / "seed-specstore.nl")
    ap.add_argument("--census", type=Path, default=_OUT_ROOT / "work" / "specstore" / "census.txt")
    args = ap.parse_args(argv)

    data = json.loads(args.dump.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        print(f"error: dump at {args.dump} is not a JSON object of sections", file=sys.stderr)
        return 2
    result = build(data)
    rendered = render(result.records)
    errors = validate_records(result, rendered)
    if errors:
        for e in errors[:20]:
            print(f"error: {e}", file=sys.stderr)
        print(f"error: {len(errors)} validation error(s); nothing written", file=sys.stderr)
        return 1
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.census.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(rendered.encode("utf-8"))
    write_census(result, rendered, args.dump, args.out, args.census)
    print(
        f"wrote {args.out} ({len(result.records)} clauses, {len(rendered.encode('utf-8'))} bytes); "
        f"refused {len(result.refusals)}; collisions {len(result.collision_groups)} group(s); "
        f"census {args.census}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
