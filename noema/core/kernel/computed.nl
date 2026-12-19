module strata.kernel.computed.

type $Recomputed :: Recomputed(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), evidence: array(adt(strata.types.Check, []))).
note $Recomputed :: doc("rust crates/kernel/src/computed.rs:45 computed::Recomputed -- The result of a decision that writes records: the operations, the events and the checks.").
type $Refresh :: Refresh(recomputed: adt(strata.kernel.computed.Recomputed, []), output: adt(strata.types.Output, [])).
note $Refresh :: doc("rust crates/kernel/src/computed.rs:52 computed::Refresh -- The result of one refresh of time-dependent computed fields.").
type $Dependent :: Dependent(object: adt(strata.types.ObjectTypeId, []), reference: adt(strata.types.FieldId, []), names: set(str)).
note $Dependent :: doc("rust crates/kernel/src/computed.rs:330 computed::Dependent -- A reference field of one object type that computed fields of that type follow, with the fields of the referred record they read.").

def $decide_refresh :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(option(adt(strata.types.RecordId, [])), [], adt(strata.types.Result, [adt(strata.kernel.computed.Refresh, []), adt(strata.types.DomainError, [])])))))).
$decide_refresh(Lookup, Schema, Ctx, Object, After) := hole(adt(strata.types.Result, [adt(strata.kernel.computed.Refresh, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/computed.rs:467").
note $decide_refresh :: doc("rust crates/kernel/src/computed.rs:467-550 computed::decide_refresh [rules: loop-as-recursion] [loops: L514 for carries changed: u64, out: ?; exits exhausted, ?, continue] -- One refresh of the time-dependent computed fields of an object type, for one batch of its records from `after` (KRN-2926). Only the system refreshes them. A record is written only when one of its computed values changed, with its version advanced and its change time set to `now`. `more` says that the batch was full, and `next_after` is where the next batch starts.").

def $dependents :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], array(adt(strata.kernel.computed.Dependent, [])))).
$dependents(Schema, Target) := hole(array(adt(strata.kernel.computed.Dependent, [])), "crates/kernel/src/computed.rs:339").
note $dependents :: doc("rust crates/kernel/src/computed.rs:339-365 computed::dependents [rules: loop-as-recursion] [loops: L341 for carries out: array(adt(strata.kernel.computed.Dependent, [])); exits exhausted | L342 for (nested 1) carries out: array(adt(strata.kernel.computed.Dependent, [])); exits exhausted, continue | L350 for (nested 2) carries names: ?; exits exhausted] -- The reference fields, of any object type, that the computed fields of the type follow to `target`, with the fields of `target` they read. A record of `target` changed by a write changes the referring records computed from it, and those are the ones a write must find.").

def $fits :: arrow(adt(strata.types.Shape, []), [], arrow(adt(strata.types.FieldType, []), [], bool)).
$fits(Shape, Ty) := hole(bool, "crates/kernel/src/computed.rs:88").
note $fits :: doc("rust crates/kernel/src/computed.rs:88-98 computed::fits -- Whether a computed field holds a value of the shape its type takes.").

def $nodes :: arrow(adt(strata.types.Expr, []), [], array(adt(strata.types.Expr, []))).
$nodes(Expr) := hole(array(adt(strata.types.Expr, [])), "crates/kernel/src/computed.rs:58").
note $nodes :: doc("rust crates/kernel/src/computed.rs:58-64 computed::nodes [rules: loop-as-recursion] [loops: L60 for carries out: array(adt(strata.types.Expr, [])); exits exhausted] -- Every node of an expression, the expression itself first.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(array(str), [], array(str))))).
$problems(Schema, Object, Roles, Out) := hole(array(str), "crates/kernel/src/computed.rs:102").
note $problems :: doc("rust crates/kernel/src/computed.rs:102-198 computed::problems [rules: loop-as-recursion, mut-threading] [loops: L109 for carries out: array(str); exits exhausted, continue | L140 for (nested 1) carries out: array(str); exits exhausted] -- The problems of the computed fields of one object type, for the schema check. `roles` are the roles the schema defines, which the expression may name.").

def $reads_now :: arrow(adt(strata.types.Expr, []), [], bool).
$reads_now(Expr) := hole(bool, "crates/kernel/src/computed.rs:67").
note $reads_now :: doc("rust crates/kernel/src/computed.rs:67-71 computed::reads_now -- Whether an expression reads the clock.").

def $refer :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.kernel.computed.Recomputed, []), adt(strata.types.DomainError, [])]))))))))).
$refer(Schema, Lookup, Target, Before, After, Principal, Roles, Now) := hole(adt(strata.types.Result, [adt(strata.kernel.computed.Recomputed, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/computed.rs:380").
note $refer :: doc("rust crates/kernel/src/computed.rs:380-461 computed::refer [rules: loop-as-recursion] [loops: L399 for carries reached: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, []))); exits exhausted, ? | L400 for (nested 1) carries reached: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, []))); exits exhausted, continue | L435 for carries out: adt(strata.kernel.computed.Recomputed, []); exits exhausted, ?, continue] -- The records that refer to `after` through a computed field, recomputed in the commit of the write that changed `after` from `before`. Each is recomputed once, its version advanced, and validated as a write of its own; a record whose computed values do not change is left alone. A write that would reach more than [`limits::MAX_COMPUTED_FANOUT`] records is refused.").

def $store :: arrow(adt(strata.types.Record, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], adt(strata.types.Record, []))).
$store(Record, Values) := hole(adt(strata.types.Record, []), "crates/kernel/src/computed.rs:318").
note $store :: doc("rust crates/kernel/src/computed.rs:318-326 computed::store [rules: loop-as-recursion, mut-threading] [loops: L319 for carries record: adt(strata.types.Record, []); exits exhausted] -- Store computed values on a record: a null value is an absent field, as everywhere else.").

def $through_names :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.FieldId, []), [], set(str))).
$through_names(Expr, Reference) := hole(set(str), "crates/kernel/src/computed.rs:75").
note $through_names :: doc("rust crates/kernel/src/computed.rs:75-85 computed::through_names -- The fields of the object a reference field `reference` of the same record reads, through `Through(Record, reference, field)`.").

def $triggered :: arrow(adt(strata.kernel.computed.Dependent, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Record, []), [], bool))).
$triggered(Dependent, Before, After) := hole(bool, "crates/kernel/src/computed.rs:369").
note $triggered :: doc("rust crates/kernel/src/computed.rs:369-374 computed::triggered -- Whether a write that turned `before` into `after` changes a field a dependent reads. A system attribute always changes with a write.").

def $values :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), adt(strata.types.DomainError, [])]))))))).
$values(Lookup, Object, Record, Principal, Roles, Now) := hole(adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/computed.rs:276").
note $values :: doc("rust crates/kernel/src/computed.rs:276-315 computed::values [rules: loop-as-recursion] [loops: L296 for carries out: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])); exits exhausted, ?, continue] -- The values of the computed fields of `object`, as `record` stands, at `now`. A reference that the snapshot does not cover is `InsufficientState`, naming the record, as for any expression.").

def $writer_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$writer_problems(Schema, Out) := hole(array(str), "crates/kernel/src/computed.rs:201").
note $writer_problems :: doc("rust crates/kernel/src/computed.rs:201-254 computed::writer_problems [rules: loop-as-recursion, mut-threading] [loops: L209 for carries out: array(str); exits exhausted | L210 for (nested 1) carries out: array(str); exits exhausted, continue | L218 for (nested 2) carries out: array(str); exits exhausted | L226 for carries out: array(str); exits exhausted | L227 for (nested 1) carries out: array(str); exits exhausted | L228 for (nested 2) carries out: array(str); exits exhausted | L240 for carries out: array(str); exits exhausted | L241 for (nested 1) carries out: array(str); exits exhausted, continue | L247 for (nested 2) carries out: array(str); exits exhausted] -- The problems of a schema whose operations, workflows or automations write a computed field.").

def $written :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], option(str))).
$written(Object, Fields) := case(Object, [[Id, _, Fds, _, _, _, _, _, _, _, _] => prim(arrFold(adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), option(str)), [app(ref(std.map.entries, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), Fields), con(std.Option, [str], 'None', []), fn(_, Acc, option(str), [], arrow(adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), [], option(str)), fn(_, E, adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), [], option(str), case(Acc, [[] => case(E, [[K, _] => (case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fds), K), [[] => lit(bool(false)), [Def] => case(Def, [[_, _, _, _, _, _, _, _, _, C] => case(C, [[] => lit(bool(false)), [_] => lit(bool(true))])])]) -> con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [prim(strAppend, [case(Id, [[V] => V]), lit(str("."))]), case(K, [[F] => F])]), lit(str(" is computed by the kernel and cannot be written (D-8307)"))])]) ; con(std.Option, [str], 'None', []))]), [_] => Acc])))])]).
note $written :: doc("rust crates/kernel/src/computed.rs:257-272 computed::written -- The refusal of a create or update intent that names a computed field: the kernel computes it.").

