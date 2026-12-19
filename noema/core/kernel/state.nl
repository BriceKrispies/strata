module strata.kernel.state.

type $RecordExt :: RecordExt(get: arrow(adt(strata.types.FieldId, []), [], adt(strata.types.Value, []))).
note $RecordExt :: doc("rust crates/kernel/src/state.rs:21 state::RecordExt -- What the kernel asks of a [`Record`].").
type $CoverageExt :: CoverageExt(covers: arrow(adt(strata.types.StateNeed, []), [], bool)).
note $CoverageExt :: doc("rust crates/kernel/src/state.rs:63 state::CoverageExt -- What the kernel asks of a [`Coverage`].").

def $Coverage.covers :: arrow(adt(strata.types.Coverage, []), [], arrow(adt(strata.types.StateNeed, []), [], bool)).
$Coverage.covers(Complete(), Need) := lit(bool(true)).
$Coverage.covers(Partial(Value), Need) := ( app(app(app(ref(std.set.has, [adt(strata.types.StateNeed, [])]), cmp(adt(strata.types.StateNeed, []))), Value), Need) -> lit(bool(true)) ; case(Need, [[Object, _] => app(app(app(ref(std.set.has, [adt(strata.types.StateNeed, [])]), cmp(adt(strata.types.StateNeed, []))), Value), con(strata.types.StateNeed, [], 'AllOf', [Object])), [Object, _, _] => app(app(app(ref(std.set.has, [adt(strata.types.StateNeed, [])]), cmp(adt(strata.types.StateNeed, []))), Value), con(strata.types.StateNeed, [], 'AllOf', [Object])), [_] => lit(bool(false)), [Object, _, _] => app(app(app(ref(std.set.has, [adt(strata.types.StateNeed, [])]), cmp(adt(strata.types.StateNeed, []))), Value), con(strata.types.StateNeed, [], 'AllOf', [Object])), [Object, _] => app(app(app(ref(std.set.has, [adt(strata.types.StateNeed, [])]), cmp(adt(strata.types.StateNeed, []))), Value), con(strata.types.StateNeed, [], 'AllOf', [Object])), [_] => lit(bool(false)), [Object, _, _, _, _, _, _] => app(app(app(ref(std.set.has, [adt(strata.types.StateNeed, [])]), cmp(adt(strata.types.StateNeed, []))), Value), con(strata.types.StateNeed, [], 'AllOf', [Object])), [Object, _, _, _, _, _, _] => app(app(app(ref(std.set.has, [adt(strata.types.StateNeed, [])]), cmp(adt(strata.types.StateNeed, []))), Value), con(strata.types.StateNeed, [], 'AllOf', [Object])), [_] => lit(bool(false))]) ).
note $Coverage.covers :: doc("rust crates/kernel/src/state.rs:69-87 state::Coverage::covers [rules: dyn-trait-as-record]").

def $NULL :: arrow(unit, [], adt(strata.types.Value, [])).
$NULL(Unit) := con(strata.types.Value, [], 'Null', []).
note $NULL :: doc("rust crates/kernel/src/state.rs:10-10 state::NULL [rules: const-as-unit-arrow]").

def $Record.get :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.types.Value, []))).
$Record.get(Self, Field) := case(Self, [[_, _, _, _, _, _, Fs] => case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), cmp(adt(strata.types.FieldId, []))), Fs), Field), [[] => app(ref(strata.kernel.state.NULL), lit(unit)), [V] => V])]).
note $Record.get :: doc("rust crates/kernel/src/state.rs:27-29 state::Record::get [rules: dyn-trait-as-record]").

def $State.absent :: arrow(adt(strata.types.TenantId, []), [], adt(strata.types.State, [])).
$State.absent(TenantId) := con(strata.types.State, [], 'State', [TenantId, con(std.Option, [adt(strata.types.TenantState, [])], 'None', []), con(strata.types.Coverage, [], 'Complete', [])]).
note $State.absent :: doc("rust crates/kernel/src/state.rs:108-114 state::State::absent [rules: extension-trait-as-functions]").

def $State.complete :: arrow(adt(strata.types.TenantState, []), [], adt(strata.types.State, [])).
$State.complete(Tenant) := (TenantIdOf is case(Tenant, [[Id, _, _, _, _, _, _, _, _, _, _] => Id]), con(strata.types.State, [], 'State', [TenantIdOf, con(std.Option, [adt(strata.types.TenantState, [])], 'Some', [Tenant]), con(strata.types.Coverage, [], 'Complete', [])])).
note $State.complete :: doc("rust crates/kernel/src/state.rs:100-106 state::State::complete [rules: extension-trait-as-functions]").

def $TenantState.record :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RecordId, []), [], option(adt(strata.types.Record, []))))).
$TenantState.record(Self, Object, Id) := case(Self, [[_, _, _, _, _, _, _, Recs, _, _, _] => case(app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))]), cmp(adt(strata.types.ObjectTypeId, []))), Recs), Object), [[] => con(std.Option, [adt(strata.types.Record, [])], 'None', []), [Rs] => app(app(app(ref(std.map.get, [adt(strata.types.RecordId, []), adt(strata.types.Record, [])]), cmp(adt(strata.types.RecordId, []))), Rs), Id)])]).
note $TenantState.record :: doc("rust crates/kernel/src/state.rs:43-47 state::TenantState::record [rules: extension-trait-as-functions]").

def $TenantState.record_count :: arrow(adt(strata.types.TenantState, []), [], int).
$TenantState.record_count(Self) := case(Self, [[_, _, _, _, _, _, _, Recs, _, _, _] => prim(arrFold(map(adt(strata.types.RecordId, []), adt(strata.types.Record, [])), int), [app(ref(std.map.values, [adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))]), Recs), lit(int(0)), fn(_, Acc, int, [], arrow(map(adt(strata.types.RecordId, []), adt(strata.types.Record, [])), [], int), fn(_, M, map(adt(strata.types.RecordId, []), adt(strata.types.Record, [])), [], int, prim(intAdd, [Acc, app(ref(std.map.size, [adt(strata.types.RecordId, []), adt(strata.types.Record, [])]), M)])))])]).
note $TenantState.record_count :: doc("rust crates/kernel/src/state.rs:57-59 state::TenantState::record_count [rules: extension-trait-as-functions, usize-as-int]").

def $Record.as_record_ext :: arrow(adt(strata.types.Record, []), [], adt(strata.kernel.state.RecordExt, [])).
$Record.as_record_ext(S) := con(strata.kernel.state.RecordExt, [], 'RecordExt', [app(ref(strata.kernel.state.Record.get), S)]).
note $Record.as_record_ext :: doc("rule dyn-trait-as-record: the impl of strata.kernel.state.RecordExt for Record as the record of its methods").

def $Coverage.as_coverage_ext :: arrow(adt(strata.types.Coverage, []), [], adt(strata.kernel.state.CoverageExt, [])).
$Coverage.as_coverage_ext(S) := con(strata.kernel.state.CoverageExt, [], 'CoverageExt', [app(ref(strata.kernel.state.Coverage.covers), S)]).
note $Coverage.as_coverage_ext :: doc("rule dyn-trait-as-record: the impl of strata.kernel.state.CoverageExt for Coverage as the record of its methods").

