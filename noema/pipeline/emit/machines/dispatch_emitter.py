#!/usr/bin/env python3
"""WG-6904 (G3) dispatch emitter: the `dispatch` module of specc-shaped Rust
machine files (routing table + members + router), derived from the native
Noema spec fragments.

Facts used (native only):
  * event declaration order and `elapsed` flags from `04-events.nl`
    (payload type order; the note on each payload type carries
    `elapsed: True/False` and its payload field wire names);
  * which generated machines receive an event, and whether only fault-only
    transitions receive it, from the transition lists in the step-def notes
    of `05-machines.nl` (parsed by machines_emitter.py and passed in);
  * scenario routes `by: key` from `11-scenario-instances.nl`: the
    `SpecScenarioRoute(event, behavior, by, field)` constructions in
    `strata.fn.spec_scenario_*` bodies (10-scenario-types.nl gives the
    shape; all 253 corpus routes are `by = 'key'`).

Derivation mirrors specc `backend/machines.rs` `routing_rows` /
`dispatch_module` (machines.rs:347-502), cited in REPORT.md:
  * one row per non-elapsed event (in declaration order) that at least one
    in-scope machine reacts to with a non-fault-only transition;
  * receivers in machine declaration order;
  * a receiver is `Routing::by_key(machine, field)` when a scenario route
    keys the event to that machine (first field wins; a conflicting field,
    a non-key route or an unknown field is a named refusal and the route
    is dropped), else `Routing::every(machine)`;
  * elapsed events have no row: they are fired only by a timer the machine
    set, and the hosts refuse them from outside (`is_elapsed` in each
    machine module is the host-side check) -- see REPORT.md.

This module is importable by machines_emitter.py; it does no I/O.

WG-6937 (EMIT-HDR-1): this module emits no file and writes no header; the
`dispatch` module text it returns is embedded by machines_emitter.py inside
machines.rs/target_machines.rs, whose first line is the specc contract header
(contract_header(spec_hash) there). No functional change here.
"""

import json
import re

# SpecScenarioRoute constructions in 11-scenario-instances.nl. All four
# fields are plain string literals in this dump (event/behaviour ids and
# field names from [a-z0-9-_]), so a targeted extraction is exact; the
# census cross-checks the extracted set against the spec dump.
_ROUTE_RE = re.compile(
    r"con\(strata\.types\.SpecScenarioRoute, \[\], 'SpecScenarioRoute', "
    r"\[lit\(str\(\"([^\"]*)\"\)\), lit\(str\(\"([^\"]*)\"\)\), "
    r"lit\(str\(\"([^\"]*)\"\)\), lit\(str\(\"([^\"]*)\"\)\)\]\)"
)


def extract_routes_11(text):
    """All SpecScenarioRoute(e, b, by, field) tuples from 11-...nl text."""
    return [
        {"event": e, "behavior": b, "by": by, "field": f}
        for e, b, by, f in _ROUTE_RE.findall(text)
    ]


def routing_rows(behaviours, events, routes, scope_ids):
    """(rows, refusals): rows = [(event_id, [(behavior_id, field|None)])].

    behaviours: generated behaviours in declaration order, each with
      'id' and 'transitions' = [(tid, from_id, on_event, fault_only)].
    events: 04-events payload infos in declaration order, each with
      'id', 'elapsed', 'wire_fields'.
    routes: extract_routes_11 output.
    scope_ids: behaviour ids in scope, in declaration order (assumed a
      subsequence of behaviours).
    """
    by_id = {b["id"]: b for b in behaviours}
    refusals = []
    rows = []
    for event in events:
        if event["elapsed"]:
            continue
        receivers = []
        for bid in scope_ids:
            b = by_id[bid]
            if not any(
                on == event["id"] and not fault_only
                for (_tid, _frm, on, fault_only) in b["transitions"]
            ):
                continue
            field = None
            for r in routes:
                if r["event"] != event["id"] or r["behavior"] != bid:
                    continue
                if r["by"] != "key":
                    refusals.append(
                        f"ROUTE_UNSUPPORTED {bid} {event['id']} by={r['by']}"
                    )
                    continue
                f = r["field"]
                if f not in event["wire_fields"]:
                    refusals.append(
                        f"ROUTE_KEY {bid} {event['id']} field={f} not a payload field"
                    )
                    continue
                if field is not None and field != f:
                    refusals.append(
                        f"ROUTE_KEY {bid} {event['id']} field={f} conflicts {field}"
                    )
                    continue
                field = f
            receivers.append((bid, field))
        if receivers:
            rows.append((event["id"], receivers))
    return rows, refusals


def _rust_str(s):
    return json.dumps(s, ensure_ascii=False)


def dispatch_module(member_paths, rows):
    """Rust text of `pub mod dispatch` (top-level, 4-space body indent
    like the oracle files). member_paths = [(behavior_id, module_snake,
    type_pascal, path_prefix)] in declaration order; path_prefix is
    'super' or 'crate::machines'."""
    lines = []
    lines.append("/// How events travel between the machines, as Exegra delivers them: for every event,")
    lines.append("/// each machine with a transition on it and how the event finds its instance there")
    lines.append("/// (Exegra's route `by: key`, from the scenarios' `routes`, or every instance). An")
    lines.append("/// emit's `to` names its receiver outside the machines and does not route it.")
    lines.append("pub mod dispatch {")
    lines.append("    /// For each event id, the machines that receive it.")
    lines.append("    pub const ROUTES: strata_runtime::RouteTable = &[")
    for event_id, receivers in rows:
        routings = ", ".join(
            (
                f'strata_runtime::Routing::by_key({_rust_str(bid)}, {_rust_str(field)})'
                if field is not None
                else f"strata_runtime::Routing::every({_rust_str(bid)})"
            )
            for bid, field in receivers
        )
        lines.append(f"        ({_rust_str(event_id)}, &[{routings}]),")
    lines.append("    ];")
    lines.append("")
    lines.append("    /// Every machine, in declaration order.")
    lines.append("    pub fn members() -> Vec<strata_runtime::Member> {")
    lines.append("        vec![")
    for _bid, module, ty, prefix in member_paths:
        lines.append(f"            strata_runtime::Member::of::<{prefix}::{module}::{ty}>(),")
    lines.append("        ]")
    lines.append("    }")
    lines.append("")
    lines.append("    /// The router of the system host: every machine and the routing table.")
    lines.append("    pub fn router() -> strata_runtime::Router {")
    lines.append("        strata_runtime::Router::new(members(), ROUTES)")
    lines.append("    }")
    lines.append("}")
    return "\n".join(lines)
