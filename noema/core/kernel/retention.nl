module strata.kernel.retention.

type $Expiry :: Expiry(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), evidence: array(adt(strata.types.Check, [])), output: adt(strata.types.Output, [])).
note $Expiry :: doc("rust crates/kernel/src/retention.rs:46 retention::Expiry -- The result of one decision.").
type $DuePage :: DuePage(due: array(adt(strata.types.Record, [])), last: option(adt(strata.types.IndexPosition, [])), full: bool).
note $DuePage :: doc("rust crates/kernel/src/retention.rs:115 retention::DuePage -- One batch of candidates.").

def $DAY_MS :: arrow(unit, [], i64).
$DAY_MS(Unit) := lit(i64(86400000)).
note $DAY_MS :: doc("rust crates/kernel/src/retention.rs:43-43 retention::DAY_MS [rules: const-as-unit-arrow] -- Milliseconds in a day.").

def $cutoff :: arrow(adt(strata.types.RetentionRule, []), [], arrow(adt(strata.types.Timestamp, []), [], i64)).
$cutoff(Rule, Now) := hole(i64, "crates/kernel/src/retention.rs:68").
note $cutoff :: doc("rust crates/kernel/src/retention.rs:68-71 retention::cutoff -- The latest start of a period that has ended at `now`: a record whose period starts at or before it is past its retention.").

def $decide :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(array(adt(strata.types.RecordId, [])), [], adt(strata.types.Result, [adt(strata.kernel.retention.Expiry, []), adt(strata.types.DomainError, [])]))))).
$decide(Lookup, Ctx, Object, Ids) := hole(adt(strata.types.Result, [adt(strata.kernel.retention.Expiry, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/retention.rs:234").
note $decide :: doc("rust crates/kernel/src/retention.rs:234-332 retention::decide [rules: loop-as-recursion] [loops: L274 for carries kept: ?, ops: ?, events: ?, deleted: ?; exits exhausted, ?, continue | L288 for (nested 1) carries referred_by: ?; exits exhausted, ?, break | L289 for (nested 2) carries referred_by: ?; exits exhausted, break] -- Delete the records of `ids` of `object` whose retention has ended and that nothing refers to. Only the system retention principal does it.").

def $due_need :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(option(adt(strata.types.IndexPosition, [])), [], option(adt(strata.types.StateNeed, []))))).
$due_need(Object, Now, After) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/retention.rs:84").
note $due_need :: doc("rust crates/kernel/src/retention.rs:84-112 retention::due_need -- The need that finds the next batch of candidates of a type with a retention rule, after the position of the previous batch. `None` for a type without a rule.").

def $due_page :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(option(adt(strata.types.IndexPosition, [])), [], adt(strata.types.Result, [adt(strata.kernel.retention.DuePage, []), adt(strata.types.DomainError, [])]))))).
$due_page(Lookup, Object, Now, After) := hole(adt(strata.types.Result, [adt(strata.kernel.retention.DuePage, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/retention.rs:125").
note $due_page :: doc("rust crates/kernel/src/retention.rs:125-186 retention::due_page -- The batch [`due_need`] asks for, from a snapshot that covers it.").

def $ended :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Timestamp, []), [], bool))).
$ended(Object, Record, Now) := hole(bool, "crates/kernel/src/retention.rs:75").
note $ended :: doc("rust crates/kernel/src/retention.rs:75-80 retention::ended -- Whether the retention of `record` has ended at `now`. A type without a rule never ends, and a record without a start (a timestamp field it does not hold) is kept.").

def $needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.Intent, []), [], array(adt(strata.types.StateNeed, [])))).
$needs(Schema, Intent) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/retention.rs:189").
note $needs :: doc("rust crates/kernel/src/retention.rs:189-208 retention::needs [rules: loop-as-recursion] [loops: L194 for carries out: ?; exits exhausted | L199 for (nested 1) carries out: ?; exits exhausted] -- The state one decision of `intent` needs: each record named, and each record that refers to it.").

def $refuse :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, [])))).
$refuse(Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/retention.rs:210").
note $refuse :: doc("rust crates/kernel/src/retention.rs:210-213 retention::refuse [rules: into-string-as-str]").

def $start_of :: arrow(adt(strata.types.RetentionRule, []), [], arrow(adt(strata.types.Record, []), [], option(i64))).
$start_of(Rule, Record) := hole(option(i64), "crates/kernel/src/retention.rs:55").
note $start_of :: doc("rust crates/kernel/src/retention.rs:55-64 retention::start_of -- The instant the retention period of `record` starts, in milliseconds, or `None` when it has none (a rule that counts from a field the record does not hold).").

def $without_personal :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], adt(strata.types.Record, []))).
$without_personal(Object, Record) := hole(adt(strata.types.Record, []), "crates/kernel/src/retention.rs:217").
note $without_personal :: doc("rust crates/kernel/src/retention.rs:217-230 retention::without_personal [rules: loop-as-recursion] [loops: L220 for carries stripped: ?, creator: bool; exits exhausted] -- The record as an event carries it after a retention: every personal field removed, and the link to the creator when a field is personal to the creator.").

