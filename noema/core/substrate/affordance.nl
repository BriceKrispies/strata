module strata.substrate.affordance.

type $RowAffordance :: Allowed() | Refused(code: str, detail: str) | Unknown(reason: str).
derive $RowAffordance :: [eq].
note $RowAffordance :: doc("rust crates/substrate/src/affordance.rs:35 affordance::RowAffordance -- The answer for one row action on one row, as the view reply carries it.").
type $RowAction :: RowAction(id: str, section: str, operation: adt(strata.types.TenantOperationId, []), arguments: map(str, str)).
derive $RowAction :: [eq].
note $RowAction :: doc("rust crates/substrate/src/affordance.rs:51 affordance::RowAction -- A row action of a view: its id, the section it sits in, its operation and its arguments.").

def $PREFLIGHT_KEY :: arrow(unit, [], str).
$PREFLIGHT_KEY(Unit) := lit(str("preflight")).
note $PREFLIGHT_KEY :: doc("rust crates/substrate/src/affordance.rs:26-26 affordance::PREFLIGHT_KEY [rules: const-as-unit-arrow] -- The key a preflight is asked under: an affordance is never stored, so the key is fixed. It is a valid invocation key, which preflight checks as the decision does.").

def $SESSION_BUDGET :: arrow(unit, [], u32).
$SESSION_BUDGET(Unit) := lit(u32(5000)).
note $SESSION_BUDGET :: doc("rust crates/substrate/src/affordance.rs:30-30 affordance::SESSION_BUDGET [rules: const-as-unit-arrow] -- The preflight answers one session may ask for before every answer is `unknown`: the budget a session that the backend has not seen starts with.").

def $reason_name :: arrow(adt(strata.kernel.operations.UnknownReason, []), [], str).
$reason_name(InputNotSupplied(F1)) := hole(str, "crates/substrate/src/affordance.rs:108 InputNotSupplied").
$reason_name(WithheldRead()) := hole(str, "crates/substrate/src/affordance.rs:109 WithheldRead").
$reason_name(NotLoaded()) := hole(str, "crates/substrate/src/affordance.rs:110 NotLoaded").
$reason_name(Budget()) := hole(str, "crates/substrate/src/affordance.rs:111 Budget").
note $reason_name :: doc("rust crates/substrate/src/affordance.rs:106-113 affordance::reason_name").

def $row_actions :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ViewId, []), [], array(adt(strata.substrate.affordance.RowAction, [])))).
$row_actions(Schema, View) := hole(array(adt(strata.substrate.affordance.RowAction, [])), "crates/substrate/src/affordance.rs:59").
note $row_actions :: doc("rust crates/substrate/src/affordance.rs:59-80 affordance::row_actions -- The row actions a view shows: the actions with a `row` on a screen of this view.").

def $row_affordances :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Coverage, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.ViewId, []), [], arrow(map(str, adt(strata.substrate.project.SectionData, [])), [], arrow(adt(strata.kernel.operations.PreflightBudget, []), [], tuple(map(str, map(str, map(str, adt(strata.substrate.affordance.RowAffordance, [])))), bool, adt(strata.kernel.operations.PreflightBudget, [])))))))).
$row_affordances(Tenant, Coverage, Ctx, View, Sections, Budget) := hole(tuple(map(str, map(str, map(str, adt(strata.substrate.affordance.RowAffordance, [])))), bool, adt(strata.kernel.operations.PreflightBudget, [])), "crates/substrate/src/affordance.rs:119").
note $row_affordances :: doc("rust crates/substrate/src/affordance.rs:119-170 affordance::row_affordances [rules: alias-expanded, loop-as-recursion] [loops: L129 for carries individual: bool, out: map(str, map(str, map(str, adt(strata.substrate.affordance.RowAffordance, [])))); exits exhausted, continue | L135 for (nested 1) carries individual: bool, out: map(str, map(str, map(str, adt(strata.substrate.affordance.RowAffordance, [])))); exits exhausted] -- The affordances of every row action of `view` on the rows of `sections`, asked of the kernel for `tenant` under `coverage` and `ctx`, and whether any of them reads the principal or the clock (so the reply is individual to the reader and never stored as a shared copy). The budget the session has left goes in, and the budget left after these answers comes out.").

def $row_inputs :: arrow(adt(strata.types.Record, []), [], arrow(map(str, str), [], map(str, adt(strata.types.Value, [])))).
$row_inputs(Record, Arguments) := hole(map(str, adt(strata.types.Value, [])), "crates/substrate/src/affordance.rs:85").
note $row_inputs :: doc("rust crates/substrate/src/affordance.rs:85-104 affordance::row_inputs -- The inputs a row supplies to an action: each argument `row.id` (the record's id) or `row.<field>` (the field's value, null when the record has none). Other sources are not the row's and are not supplied.").

