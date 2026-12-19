module strata.kernel.triggers.

type $LostAuthority :: LostAuthority(automation: adt(strata.types.WorkflowId, []), definer: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), detail: str).
derive $LostAuthority :: [eq].
note $LostAuthority :: doc("rust crates/kernel/src/triggers.rs:100 triggers::LostAuthority -- An automation whose definer may no longer confer a role of its run-as.").
type $Scopes :: Scopes(record: option(adt(strata.types.Record, [])), old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, []))).
note $Scopes :: doc("rust crates/kernel/src/triggers.rs:236 triggers::Scopes -- The record scopes an event binds (D-6523): record-created binds `record` and `new`, record-updated `old` and `new`, record-deleted `old`.").
type $Reads :: Field(adt(strata.types.Scope, []), str) | Through(adt(strata.types.Scope, []), str, str).
note $Reads :: doc("rust crates/kernel/src/triggers.rs:295 triggers::Reads -- A field an expression reads: of a scope's record, or of the record a reference field of the scope's record points at.").

def $HOP_LIMIT :: arrow(unit, [], u32).
$HOP_LIMIT(Unit) := lit(u32(8)).
note $HOP_LIMIT :: doc("rust crates/kernel/src/triggers.rs:59-59 triggers::HOP_LIMIT [rules: const-as-unit-arrow] -- The hop limit of D-700: a trigger starts a run for an event whose hop count is at most eight, and declines with `hop-limit` past it (SCH-300, SCH-1532, D-7202).").

def $MAX_DETAIL :: arrow(unit, [], int).
$MAX_DETAIL(Unit) := lit(int(256)).
note $MAX_DETAIL :: doc("rust crates/kernel/src/triggers.rs:66-66 triggers::MAX_DETAIL [rules: const-as-unit-arrow, usize-as-int] -- The longest detail a declined exception carries (rec-automation-exception.detail).").

def $after_decision :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.TransitionResult, []), [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])])))).
$after_decision(Lookup, Ctx, Result) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/triggers.rs:657").
note $after_decision :: doc("rust crates/kernel/src/triggers.rs:657-712 triggers::after_decision [rules: loop-as-recursion] [loops: L697 for carries effects: ?; exits exhausted, ?, continue | L701 for (nested 1) carries effects: ?; exits exhausted, ?, continue] -- What the kernel adds to an accepted transition once its events are final (D-7200, D-7204): the suspensions of automations whose definer lost authority, then the effect of each trigger that matches an event of the transition. `lookup` is the snapshot the transition was decided on; conditions are decided on the state after the transition, with the snapshot's coverage.").

def $append_events :: arrow(adt(strata.types.TransitionResult, []), [], arrow(adt(strata.types.Context, []), [], arrow(array(adt(strata.types.EventBody, [])), [], adt(strata.types.TransitionResult, [])))).
$append_events(Result, Ctx, Bodies) := hole(adt(strata.types.TransitionResult, []), "crates/kernel/src/triggers.rs:595").
note $append_events :: doc("rust crates/kernel/src/triggers.rs:595-615 triggers::append_events [rules: loop-as-recursion, mut-threading] [loops: L596 for carries result: adt(strata.types.TransitionResult, []); exits exhausted] -- Append events to an accepted transition, numbered after its last event, each with a `Publish` effect placed after the `Publish` effects already there, as `Draft::finish` orders them.").

def $decide :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.Context, []), [], arrow(u32, [], arrow(adt(strata.types.DomainEvent, []), [], arrow(adt(strata.types.TriggerDef, []), [], adt(strata.types.Result, [option(adt(strata.types.Effect, [])), adt(strata.types.DomainError, [])]))))))).
$decide(Lookup, Schema, Ctx, Hop, Event, Trigger) := hole(adt(strata.types.Result, [option(adt(strata.types.Effect, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/triggers.rs:456").
note $decide :: doc("rust crates/kernel/src/triggers.rs:456-591 triggers::decide -- Decide one trigger whose event matches `event`, in the state after the transition (`lookup`, `schema`): the effect it appends, or `None` (D-7200). In order: a paused trigger appends nothing; a missing automation declines with `automation-removed` and a suspended one with `run-as-suspended`, and a draft with `automation-inactive`, whatever the condition; an event about a record the automation principal may not read appends nothing; a condition that reads what the principal may not read, or that cannot be evaluated, declines with `condition-failed`, and a false one appends nothing; past the hop limit the trigger declines with `hop-limit`; a run key that is null or cannot be evaluated declines with `condition-failed`; otherwise the run starts. A condition or run key that needs a record the snapshot does not hold is `InsufficientState` naming it (SCH-2203).").

def $detail :: arrow(str, [], str).
$detail(Text) := ( prim(intLe, [prim(strLen, [Text]), app(ref(strata.kernel.triggers.MAX_DETAIL), lit(unit))]) -> Text ; app(app(ref(std.str.prefix_chars), Text), app(ref(strata.kernel.triggers.MAX_DETAIL), lit(unit))) ).
note $detail :: doc("rust crates/kernel/src/triggers.rs:439-445 triggers::detail -- A detail of at most [`MAX_DETAIL`] characters.").

def $event_params :: arrow(adt(strata.types.DomainEvent, []), [], arrow(u32, [], arrow(adt(strata.types.TriggerEvent, []), [], map(str, adt(strata.types.Value, []))))).
$event_params(Event, Hop, On) := hole(map(str, adt(strata.types.Value, [])), "crates/kernel/src/triggers.rs:177").
note $event_params :: doc("rust crates/kernel/src/triggers.rs:177-232 triggers::event_params -- The parameters an event binds for a trigger (D-6523): `seq`, `at` and `hop`, and for record-updated `transition`: the transition the trigger names, else the first the update fired in workflow id order, else null.").

def $fired :: arrow(option(map(adt(strata.types.WorkflowId, []), str)), [], array(str)).
$fired(Transitions) := hole(array(str), "crates/kernel/src/triggers.rs:139").
note $fired :: doc("rust crates/kernel/src/triggers.rs:139-141 triggers::fired [rules: iterator-as-array] -- The workflow transitions a record-updated event says it fired, in workflow id order.").

def $hidden :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.Record, []), [], arrow(str, [], adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]))))))).
$hidden(Lookup, Principal, Roles, Now, Record, Field) := hole(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), "crates/kernel/src/triggers.rs:348").
note $hidden :: doc("rust crates/kernel/src/triggers.rs:348-364 triggers::hidden -- Whether the read rule of `field` hides it from the principal on `record` (D-6586): the record holds the field and the record as the principal receives it does not.").

def $lost_authority :: arrow(adt(strata.types.TenantState, []), [], array(adt(strata.kernel.triggers.LostAuthority, []))).
$lost_authority(Tenant) := hole(array(adt(strata.kernel.triggers.LostAuthority, [])), "crates/kernel/src/triggers.rs:112").
note $lost_authority :: doc("rust crates/kernel/src/triggers.rs:112-136 triggers::lost_authority [rules: loop-as-recursion] [loops: L114 for carries out: array(adt(strata.kernel.triggers.LostAuthority, [])); exits exhausted, continue | L122 for (nested 1) carries out: array(adt(strata.kernel.triggers.LostAuthority, [])); exits exhausted, break] -- The automations of `tenant` (a state after a change) whose definer may no longer confer a role of their run-as under ADM-152, in id order (WFL-1529, CT-798). An automation that is already suspended, or that has no definer, is not checked.").

def $matches :: arrow(adt(strata.types.TriggerEvent, []), [], arrow(adt(strata.types.EventBody, []), [], bool)).
$matches(On, Body) := hole(bool, "crates/kernel/src/triggers.rs:147").
note $matches :: doc("rust crates/kernel/src/triggers.rs:147-172 triggers::matches -- Whether a trigger's event matches a domain event (D-6522, D-7200): the kind and the object type and, for record-updated naming a transition, a transition the update fired (D-7203). The other trigger events come from engines outside the kernel and match no kernel event; a ledger-posted trigger matches the entry posted to a ledger unit it names (D-6523).").

def $reads :: arrow(adt(strata.types.Expr, []), [], arrow(array(adt(strata.kernel.triggers.Reads, [])), [], array(adt(strata.kernel.triggers.Reads, [])))).
$reads(Lit(Value), Out) := Out.
$reads(Var(Scope, Field), Out) := prim(arrPush(adt(strata.kernel.triggers.Reads, [])), [Out, con(strata.kernel.triggers.Reads, [], 'Field', [Scope, Field])]).
$reads(Through(Scope, Reference, Field), Out) := prim(arrPush(adt(strata.kernel.triggers.Reads, [])), [Out, con(strata.kernel.triggers.Reads, [], 'Through', [Scope, Reference, Field])]).
$reads(Param(Value), Out) := Out.
$reads(Now(), Out) := Out.
$reads(Principal(), Out) := Out.
$reads(HasRole(Value), Out) := Out.
$reads(Not(Value), Out) := app(app(ref(strata.kernel.triggers.reads), Value), Out).
$reads(And(Value), Out) := prim(arrFold(adt(strata.types.Expr, []), array(adt(strata.kernel.triggers.Reads, []))), [Value, Out, fn(_, Acc, array(adt(strata.kernel.triggers.Reads, [])), [], arrow(adt(strata.types.Expr, []), [], array(adt(strata.kernel.triggers.Reads, []))), fn(_, Item, adt(strata.types.Expr, []), [], array(adt(strata.kernel.triggers.Reads, [])), app(app(ref(strata.kernel.triggers.reads), Item), Acc)))]).
$reads(Or(Value), Out) := prim(arrFold(adt(strata.types.Expr, []), array(adt(strata.kernel.triggers.Reads, []))), [Value, Out, fn(_, Acc, array(adt(strata.kernel.triggers.Reads, [])), [], arrow(adt(strata.types.Expr, []), [], array(adt(strata.kernel.triggers.Reads, []))), fn(_, Item, adt(strata.types.Expr, []), [], array(adt(strata.kernel.triggers.Reads, [])), app(app(ref(strata.kernel.triggers.reads), Item), Acc)))]).
$reads(Cmp(Op, Left, Right), Out) := app(app(ref(strata.kernel.triggers.reads), Right), app(app(ref(strata.kernel.triggers.reads), Left), Out)).
$reads(In(Item, List), Out) := app(app(ref(strata.kernel.triggers.reads), List), app(app(ref(strata.kernel.triggers.reads), Item), Out)).
$reads(IsNull(Value), Out) := app(app(ref(strata.kernel.triggers.reads), Value), Out).
$reads(Len(Value), Out) := app(app(ref(strata.kernel.triggers.reads), Value), Out).
$reads(Lower(Value), Out) := app(app(ref(strata.kernel.triggers.reads), Value), Out).
$reads(Contains(Haystack, Needle), Out) := app(app(ref(strata.kernel.triggers.reads), Needle), app(app(ref(strata.kernel.triggers.reads), Haystack), Out)).
$reads(StartsWith(Text, Prefix), Out) := app(app(ref(strata.kernel.triggers.reads), Prefix), app(app(ref(strata.kernel.triggers.reads), Text), Out)).
$reads(IsSlug(Value), Out) := app(app(ref(strata.kernel.triggers.reads), Value), Out).
$reads(Graphemes(Value), Out) := app(app(ref(strata.kernel.triggers.reads), Value), Out).
$reads(IsEmoji(Value), Out) := app(app(ref(strata.kernel.triggers.reads), Value), Out).
$reads(AncestorOf(X, Y, Object, Via), Out) := app(app(ref(strata.kernel.triggers.reads), Via), app(app(ref(strata.kernel.triggers.reads), Object), app(app(ref(strata.kernel.triggers.reads), Y), app(app(ref(strata.kernel.triggers.reads), X), Out)))).
$reads(If(Condition, Then, Else), Out) := app(app(ref(strata.kernel.triggers.reads), Else), app(app(ref(strata.kernel.triggers.reads), Then), app(app(ref(strata.kernel.triggers.reads), Condition), Out))).
$reads(Arith(Op, Left, Right), Out) := app(app(ref(strata.kernel.triggers.reads), Right), app(app(ref(strata.kernel.triggers.reads), Left), Out)).
$reads(MsBetween(From, To), Out) := app(app(ref(strata.kernel.triggers.reads), To), app(app(ref(strata.kernel.triggers.reads), From), Out)).
$reads(Duration(Unit, Amount), Out) := app(app(ref(strata.kernel.triggers.reads), Amount), Out).
$reads(Concat(Left, Right), Out) := app(app(ref(strata.kernel.triggers.reads), Right), app(app(ref(strata.kernel.triggers.reads), Left), Out)).
$reads(Text(Value), Out) := app(app(ref(strata.kernel.triggers.reads), Value), Out).
note $reads :: doc("rust crates/kernel/src/triggers.rs:301-344 triggers::reads [rules: loop-as-recursion, mut-threading] [loops: L318 for carries nothing; exits exhausted] -- Every field an expression reads, in the order it is written.").

def $scopes :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.EventBody, []), [], adt(strata.types.Result, [option(adt(strata.kernel.triggers.Scopes, [])), adt(strata.types.DomainError, [])]))))).
$scopes(Lookup, Principal, Now, Body) := hole(adt(strata.types.Result, [option(adt(strata.kernel.triggers.Scopes, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/triggers.rs:246").
note $scopes :: doc("rust crates/kernel/src/triggers.rs:246-291 triggers::scopes -- The scopes of an event as the automation principal may observe them: `None` when it may not read the record the event leaves (the record created, the record after an update, the record deleted), so the trigger does not observe the event; the scope `old` of an update only when it may read the record as it was (D-7201).").

def $stamp_definitions :: arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(adt(strata.types.Context, []), [], array(adt(strata.types.SchemaChange, [])))).
$stamp_definitions(Changes, Ctx) := case(Ctx, [[_, Principal, _, Now, _, _, _, _, _, _] => (Definer is case(Principal, [[] => con(std.Option, [adt(strata.types.PrincipalId, [])], 'None', []), [] => con(std.Option, [adt(strata.types.PrincipalId, [])], 'None', []), [Id] => con(std.Option, [adt(strata.types.PrincipalId, [])], 'Some', [Id])]), prim(arrMap(adt(strata.types.SchemaChange, []), adt(strata.types.SchemaChange, [])), [Changes, fn(_, C, adt(strata.types.SchemaChange, []), [], adt(strata.types.SchemaChange, []), case(C, [[_, _] => C, [_, _] => C, [_, _, _, _, _, _] => C, [_, _] => C, [_, _] => C, [_, _] => C, [_] => C, [_, _] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [Td] => case(Td, [[T1, T2, T3, T4, T5, _, _] => con(strata.types.SchemaChange, [], 'DefineTrigger', [con(strata.types.TriggerDef, [], 'TriggerDef', [T1, T2, T3, T4, T5, Definer, con(std.Option, [adt(strata.types.Timestamp, [])], 'Some', [Now])])])]), [_] => C, [Ad] => case(Ad, [[A1, A2, A3, A4, A5, A6, _, _, _, A10] => con(strata.types.SchemaChange, [], 'DefineAutomation', [con(strata.types.AutomationDef, [], 'AutomationDef', [A1, A2, A3, A4, A5, A6, Definer, con(std.Option, [adt(strata.types.Timestamp, [])], 'Some', [Now]), con(std.Option, [adt(strata.types.RoleId, [])], 'None', []), A10])])]), [_] => C, [_] => C, [_] => C, [_, _] => C, [_, _] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_, _] => C, [_] => C, [_, _] => C, [_] => C, [_, _] => C, [_] => C, [_, _] => C, [_] => C, [_, _] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_, _] => C, [_] => C, [_] => C, [_, _, _] => C, [_, _, _, _] => C, [_, _, _, _, _, _] => C, [_, _] => C, [_] => C, [_] => C, [_] => C, [_] => C, [_] => C]))]))]).
note $stamp_definitions :: doc("rust crates/kernel/src/triggers.rs:74-96 triggers::stamp_definitions -- The changes of a schema change with every definition of a trigger or an automation stamped with who defined it and when, from the context and never from the input (D-7204, WFL-2201): `defined-by` is the acting person (none for the system or an anonymous caller), `defined-at` the time of the context. An automation defined again is no longer suspended: the change that defines it checks that its definer may confer every run-as role before it is accepted (WFL-1528), which is what lifts a suspension (D-6526).").

def $suspend_lost :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.TransitionResult, []), [], tuple(adt(strata.types.TenantState, []), adt(strata.types.TransitionResult, []))))).
$suspend_lost(After, Ctx, Result) := hole(tuple(adt(strata.types.TenantState, []), adt(strata.types.TransitionResult, [])), "crates/kernel/src/triggers.rs:619").
note $suspend_lost :: doc("rust crates/kernel/src/triggers.rs:619-651 triggers::suspend_lost [rules: loop-as-recursion, mut-threading] [loops: L626 for carries result: adt(strata.types.TransitionResult, []), bodies: ?; exits exhausted] -- Suspend, in `after` and in the transition, every automation whose definer lost the authority to confer a role of its run-as (D-7204, WFL-1529).").

def $unreadable :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.triggers.Scopes, []), [], adt(strata.types.Result, [option(str), adt(strata.types.DomainError, [])]))))))).
$unreadable(Lookup, Principal, Roles, Now, Expr, Scopes) := hole(adt(strata.types.Result, [option(str), adt(strata.types.DomainError, [])]), "crates/kernel/src/triggers.rs:370").
note $unreadable :: doc("rust crates/kernel/src/triggers.rs:370-436 triggers::unreadable [rules: loop-as-recursion] [loops: L385 for carries nothing; exits exhausted, ?, continue, return] -- The first field an expression reads that the automation principal may not read, described by ids only (D-7201): a field of a scope's record its read rule hides, a record a reference leads to that the principal may not read, or a field of it that its read rule hides. `None` when every field is readable. A record the snapshot does not cover is `InsufficientState`.").

