module strata.kernel.read.

def $audience_needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.Record, []), [], array(adt(strata.types.StateNeed, [])))).
$audience_needs(Schema, Record) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/read.rs:256").
note $audience_needs :: doc("rust crates/kernel/src/read.rs:256-303 read::audience_needs [rules: loop-as-recursion] [loops: L261 for carries nothing; exits exhausted | L278 for carries nothing; exits exhausted | L288 for carries needs: array(adt(strata.types.StateNeed, [])); exits exhausted, continue] -- The records a decision of who may read `record` can follow references into: for each reference field that a Read policy of the record's object type follows (`through`), the record the field refers to. A live delivery path loads these before it asks [`visible_in`] for every subscriber (D-8402), so that an audience stated through a reference, such as \"the author of the content this engagement is about\", is decided on the record it reaches and never for lack of it.").

def $read :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])])))).
$read(State, Request, Ctx) := hole(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/read.rs:157").
note $read :: doc("rust crates/kernel/src/read.rs:157-163 read::read -- Answer a read request against a snapshot.").

def $read_needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ReadRequest, []), [], array(adt(strata.types.StateNeed, [])))).
$read_needs(Schema, Request) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/read.rs:123").
note $read_needs :: doc("rust crates/kernel/src/read.rs:123-125 read::read_needs -- The state a read is expected to need. A named query needs a bounded window of its object type, never the whole of it (KRN-1286); a request the kernel will refuse needs nothing.").

def $read_needs_with_stats :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], array(adt(strata.types.StateNeed, []))))).
$read_needs_with_stats(Schema, Request, Stats) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/read.rs:128").
note $read_needs_with_stats :: doc("rust crates/kernel/src/read.rs:128-154 read::read_needs_with_stats -- [`read_needs`] for a read planned with the store's statistics of the query's object type.").

def $read_with_stats :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]))))).
$read_with_stats(State, Request, Ctx, Stats) := hole(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/read.rs:167").
note $read_with_stats :: doc("rust crates/kernel/src/read.rs:167-249 read::read_with_stats [rules: loop-as-recursion] [loops: L210 for carries rows: ?; exits exhausted, ?] -- [`read`] with a named query served by the plan the store's statistics of its object type choose among the sound plans ([`crate::query_plan::chosen_plan`]): the same rows (SCL-018).").

def $redact :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.Record, []), [], adt(strata.types.Result, [adt(strata.types.Record, []), adt(strata.types.DomainError, [])])))))).
$redact(Lookup, Principal, Roles, Now, Record) := hole(adt(strata.types.Result, [adt(strata.types.Record, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/read.rs:21").
note $redact :: doc("rust crates/kernel/src/read.rs:21-71 read::redact [rules: loop-as-recursion] [loops: L46 for carries hidden: ?; exits exhausted, continue, return | L67 for carries shown: ?; exits exhausted] -- What a reader receives of a record: the record without the fields whose `read` condition does not hold for them. A condition that cannot be evaluated hides the field, unless it failed because the snapshot lacks a record it follows: that is `InsufficientState`, so the shell loads the record and asks again. The system reads everything. Policy conditions, query filters and constraints see the whole record, because they run inside the kernel; only what leaves it is trimmed.").

def $visible :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Timestamp, []), [], bool)))).
$visible(Tenant, Principal, Record, Now) := hole(bool, "crates/kernel/src/read.rs:75").
note $visible :: doc("rust crates/kernel/src/read.rs:75-92 read::visible -- Whether a principal may read a record. The same decision `read` makes per row; the shell uses it to decide who receives an event about the record.").

def $visible_in :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]))))).
$visible_in(Lookup, Principal, Record, Now) := hole(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), "crates/kernel/src/read.rs:97").
note $visible_in :: doc("rust crates/kernel/src/read.rs:97-119 read::visible_in -- [`visible`] with the snapshot's lookup, so a Read policy that follows a reference is decided on the record it reaches. A policy that needs a record the snapshot does not hold is `InsufficientState` naming it, not a denial.").

