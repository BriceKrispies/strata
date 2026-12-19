module strata.kernel.state.

def $Coverage.covers :: arrow(adt(strata.types.Coverage, []), [], arrow(adt(strata.types.StateNeed, []), [], bool)).
$Coverage.covers(Complete(), Need) := hole(bool, "crates/kernel/src/state.rs:71 Complete").
$Coverage.covers(Partial(Value), Need) := hole(bool, "crates/kernel/src/state.rs:72 Partial").
note $Coverage.covers :: doc("rust crates/kernel/src/state.rs:69-87 state::Coverage::covers [rules: extension-trait-as-functions]").

def $NULL :: arrow(unit, [], adt(strata.types.Value, [])).
$NULL(Unit) := hole(adt(strata.types.Value, []), "crates/kernel/src/state.rs:10").
note $NULL :: doc("rust crates/kernel/src/state.rs:10-10 state::NULL [rules: const-as-unit-arrow]").

def $Record.get :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.types.Value, []))).
$Record.get(Self, Field) := hole(adt(strata.types.Value, []), "crates/kernel/src/state.rs:27").
note $Record.get :: doc("rust crates/kernel/src/state.rs:27-29 state::Record::get [rules: extension-trait-as-functions]").

def $State.absent :: arrow(adt(strata.types.TenantId, []), [], adt(strata.types.State, [])).
$State.absent(TenantId) := hole(adt(strata.types.State, []), "crates/kernel/src/state.rs:108").
note $State.absent :: doc("rust crates/kernel/src/state.rs:108-114 state::State::absent [rules: extension-trait-as-functions]").

def $State.complete :: arrow(adt(strata.types.TenantState, []), [], adt(strata.types.State, [])).
$State.complete(Tenant) := hole(adt(strata.types.State, []), "crates/kernel/src/state.rs:100").
note $State.complete :: doc("rust crates/kernel/src/state.rs:100-106 state::State::complete [rules: extension-trait-as-functions]").

def $TenantState.record :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RecordId, []), [], option(adt(strata.types.Record, []))))).
$TenantState.record(Self, Object, Id) := hole(option(adt(strata.types.Record, [])), "crates/kernel/src/state.rs:43").
note $TenantState.record :: doc("rust crates/kernel/src/state.rs:43-47 state::TenantState::record [rules: extension-trait-as-functions]").

def $TenantState.record_count :: arrow(adt(strata.types.TenantState, []), [], int).
$TenantState.record_count(Self) := hole(int, "crates/kernel/src/state.rs:57").
note $TenantState.record_count :: doc("rust crates/kernel/src/state.rs:57-59 state::TenantState::record_count [rules: extension-trait-as-functions, usize-as-int]").

