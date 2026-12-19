module strata.kernel.definitions.

type $ReferenceCheck :: Checked(option(str)) | NotChecked().
derive $ReferenceCheck :: [eq].
note $ReferenceCheck :: doc("rust crates/kernel/src/definitions.rs:44 definitions::ReferenceCheck -- The answer of the check of one reference a definition makes to something the kernel may not hold.").
type $StepCheck :: StepCheck(schema: adt(strata.types.TenantSchema, []), roles: set(adt(strata.types.RoleId, [])), fields: map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), at: str, inputs: set(str)).
note $StepCheck :: doc("rust crates/kernel/src/definitions.rs:1041 definitions::StepCheck -- What the steps of one tenant operation are checked against: the schema, the roles, the fields of the subject, the name of the operation for the messages, and its inputs.").

def $AUTOMATIONS_DEFINE :: arrow(unit, [], str).
$AUTOMATIONS_DEFINE(Unit) := lit(str("automations-define")).
note $AUTOMATIONS_DEFINE :: doc("rust crates/kernel/src/definitions.rs:36-36 definitions::AUTOMATIONS_DEFINE [rules: const-as-unit-arrow] -- The capability that defining or removing a trigger or an automation needs (WFL-1520).").

def $COMMON_PARAMS :: arrow(unit, [], array(str)).
$COMMON_PARAMS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("seq"))]), lit(str("at"))]), lit(str("hop"))]).
note $COMMON_PARAMS :: doc("rust crates/kernel/src/definitions.rs:159-159 definitions::COMMON_PARAMS [rules: const-as-unit-arrow] -- The parameters every event binds (D-6523).").

def $LEDGER_POST :: arrow(unit, [], str).
$LEDGER_POST(Unit) := lit(str("ledger-post")).
note $LEDGER_POST :: doc("rust crates/kernel/src/definitions.rs:39-39 definitions::LEDGER_POST [rules: const-as-unit-arrow] -- The capability that a posting step of a tenant operation needs of its definer (D-6547).").

def $action_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.AutomationStep, []), [], arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(array(str), [], array(str)))))).
$action_problems(Schema, At, CreateRecord(Object, Fields), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:547 CreateRecord").
$action_problems(Schema, At, UpdateRecord(Object, Record, Fields), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:554 UpdateRecord").
$action_problems(Schema, At, DeleteRecord(Object, Record), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:558 DeleteRecord").
$action_problems(Schema, At, PostLedger(Owner, Unit, Amount, Reason), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:567 PostLedger").
$action_problems(Schema, At, SendMail(Template, To, Address, Segment, Category), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:578 SendMail").
$action_problems(Schema, At, CreateNotice(Template, To, Segment, Record), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:604 CreateNotice").
$action_problems(Schema, At, SendDigest(Category, Template, Since, Until, Recipient, Reference, IdempotencyKey), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:596 SendDigest").
$action_problems(Schema, At, CallWebhook(Subscription, Body), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:622 CallWebhook").
$action_problems(Schema, At, WaitFor(Duration), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:627 WaitFor").
$action_problems(Schema, At, WaitUntil(At2), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:632 WaitUntil").
$action_problems(Schema, At, Branch(Condition, Object, Record, Then, Else), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:638 Branch").
$action_problems(Schema, At, FanOut(Segment, Batch, Each), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:665 FanOut").
$action_problems(Schema, At, RequestApproval(Policy, Timeout, Approved, Refused), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:671 RequestApproval").
$action_problems(Schema, At, End(), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:678 End").
$action_problems(Schema, At, InvokeOperation(Operation, Inputs), Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:677 InvokeOperation").
note $action_problems :: doc("rust crates/kernel/src/definitions.rs:539-680 definitions::action_problems [rules: loop-as-recursion, mut-threading] [loops: L586 for carries nothing; exits exhausted | L623 for carries nothing; exits exhausted] -- The problems of one step's action at `at`, its expressions checked against `env` (no record fields) and, for a branch that names an object type, that type's fields.").

def $all_steps :: arrow(array(adt(strata.types.TenantOperationStep, [])), [], array(adt(strata.types.TenantOperationStep, []))).
$all_steps(Steps) := prim(arrFold(adt(strata.types.TenantOperationStep, []), array(adt(strata.types.TenantOperationStep, []))), [Steps, prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), fn(_, Acc, array(adt(strata.types.TenantOperationStep, [])), [], arrow(adt(strata.types.TenantOperationStep, []), [], array(adt(strata.types.TenantOperationStep, []))), fn(_, St, adt(strata.types.TenantOperationStep, []), [], array(adt(strata.types.TenantOperationStep, [])), app(app(ref(std.array.concat, [adt(strata.types.TenantOperationStep, [])]), prim(arrPush(adt(strata.types.TenantOperationStep, [])), [Acc, St])), case(St, [[_, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), [_, _, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), [_, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), [_, _, _, _, _, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), [_, _, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), [_, _, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), [_, _, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), [_, _, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), []), [_, _, M, U] => app(app(ref(std.array.concat, [adt(strata.types.TenantOperationStep, [])]), app(ref($all_steps), M)), app(ref($all_steps), U)), [_, _, _, _] => prim(arrEmpty(adt(strata.types.TenantOperationStep, [])), [])]))))]).
note $all_steps :: doc("rust crates/kernel/src/definitions.rs:379-392 definitions::all_steps [rules: loop-as-recursion] [loops: L381 for carries out: array(adt(strata.types.TenantOperationStep, [])); exits exhausted] -- Every step of a list in order, each branch's steps after the branch that holds them, to any depth: what a check or a count of the steps of an operation walks.").

def $any_event_params :: arrow(unit, [], set(str)).
$any_event_params(Unit) := app(app(ref(std.set.of_array, [str]), cmp(str)), prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("seq"))]), lit(str("at"))]), lit(str("hop"))]), lit(str("transition"))]), lit(str("person"))]), lit(str("segment"))]), lit(str("reason"))]), lit(str("owner"))]), lit(str("unit"))]), lit(str("amount"))]), lit(str("balance"))]), lit(str("balance_before"))]), lit(str("entry_sequence"))]), lit(str("setting"))]), lit(str("level"))]), lit(str("subject"))]), lit(str("schedule"))]), lit(str("due_at"))]), lit(str("endpoint"))]), lit(str("event_id"))]), lit(str("body"))]), lit(str("kind"))])).
note $any_event_params :: doc("rust crates/kernel/src/definitions.rs:193-221 definitions::any_event_params -- Every parameter any event binds (D-6523): what an automation, which any trigger may start, can read of its starting event. A person who starts a run directly binds the same names.").

def $automation_params :: arrow(adt(strata.types.AutomationDef, []), [], set(str)).
$automation_params(Def) := case(Def, [[_, _, _, _, _, Steps, _, _, _, _] => prim(arrFold(adt(std.Tuple2, [adt(strata.types.StepName, []), adt(strata.types.AutomationStepDef, [])]), set(str)), [app(ref(std.map.entries, [adt(strata.types.StepName, []), adt(strata.types.AutomationStepDef, [])]), Steps), app(app(app(ref(std.set.insert, [str]), cmp(str)), app(app(app(ref(std.set.insert, [str]), cmp(str)), app(app(app(ref(std.set.insert, [str]), cmp(str)), app(app(app(ref(std.set.insert, [str]), cmp(str)), app(ref($any_event_params), lit(unit))), lit(str("member")))), lit(str("webhook_event")))), lit(str("webhook_endpoint")))), lit(str("webhook_body"))), fn(_, Acc, set(str), [], arrow(adt(std.Tuple2, [adt(strata.types.StepName, []), adt(strata.types.AutomationStepDef, [])]), [], set(str)), fn(_, Entry, adt(std.Tuple2, [adt(strata.types.StepName, []), adt(strata.types.AutomationStepDef, [])]), [], set(str), case(Entry, [[Name, Step] => case(Step, [[Act, _, _, _, _] => prim(arrFold(str, set(str)), [app(ref($step_outputs), Act), Acc, fn(_, Acc2, set(str), [], arrow(str, [], set(str)), fn(_, Out, str, [], set(str), app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc2), prim(strAppend, [prim(strAppend, [case(Name, [[V] => V]), lit(str("_"))]), Out]))))])])])))])]).
note $automation_params :: doc("rust crates/kernel/src/definitions.rs:247-259 definitions::automation_params [rules: loop-as-recursion] [loops: L250 for carries params: set(str); exits exhausted | L253 for carries params: set(str); exits exhausted | L254 for (nested 1) carries params: set(str); exits exhausted] -- The parameters the expressions of an automation may read: every parameter an event binds, `member` inside a fan-out, and `<step>_<output>` for each output of each of its steps (D-6523, D-6535), and the three an inbound webhook delivery hands a run it starts directly (receive-inbound-webhook, CT-172).").

def $automation_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(array(str), [], array(str)))).
$automation_problems(Schema, Roles, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:764").
note $automation_problems :: doc("rust crates/kernel/src/definitions.rs:764-860 definitions::automation_problems [rules: loop-as-recursion, mut-threading] [loops: L770 for carries problems: array(str); exits exhausted | L786 for (nested 1) carries problems: array(str); exits exhausted | L804 for (nested 1) carries problems: array(str); exits exhausted | L806 for (nested 2) carries problems: array(str); exits exhausted | L851 for (nested 1) carries problems: array(str); exits exhausted] -- The problems of the automations of a schema (D-6520 to D-6535, INT-1522, CT-792): the id is not a field workflow's; at most fifty steps; the start step and every step a step names exist; the run-as names roles of the schema other than public; the run key and every expression of a step check against the automation's parameters; a retry, a timeout, a wait and a fan-out batch are within their bounds; every step can be reached from the start step.").

def $capability_reference_problem :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(str))).
$capability_reference_problem(Schema, Capability) := hole(option(str), "crates/kernel/src/definitions.rs:119").
note $capability_reference_problem :: doc("rust crates/kernel/src/definitions.rs:119-123 definitions::capability_reference_problem -- The problem with a capability a definition needs, or `None` when it is a platform capability or one the schema declares (the capability a posting step needs of the definer of an operation).").

def $check_expr :: arrow(array(str), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(bool, [], array(str))))))).
$check_expr(Problems, At, What, Expr, Env, Truth) := hole(array(str), "crates/kernel/src/definitions.rs:404").
note $check_expr :: doc("rust crates/kernel/src/definitions.rs:404-420 definitions::check_expr [rules: mut-threading] -- Check one expression of a definition at `at`, naming it `what`; with `truth`, it must also be a truth value.").

def $event_params :: arrow(adt(strata.types.TriggerEvent, []), [], set(str)).
$event_params(RecordCreated(Object)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrEmpty(str), []))).
$event_params(RecordUpdated(Object, Transition)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("transition"))]))).
$event_params(RecordDeleted(Object)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrEmpty(str), []))).
$event_params(SegmentEntered(Segment)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("person"))]), lit(str("segment"))]), lit(str("reason"))]))).
$event_params(SegmentExited(Segment)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("person"))]), lit(str("segment"))]), lit(str("reason"))]))).
$event_params(LedgerPosted(Unit)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("owner"))]), lit(str("unit"))]), lit(str("amount"))]), lit(str("balance"))]), lit(str("balance_before"))]), lit(str("entry_sequence"))]), lit(str("reason"))]))).
$event_params(SettingChanged(Setting)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("setting"))]), lit(str("level"))]), lit(str("subject"))]))).
$event_params(ScheduleDue(Schedule)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("schedule"))]), lit(str("due_at"))]))).
$event_params(InboundWebhook(Endpoint)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("endpoint"))]), lit(str("event_id"))]), lit(str("body"))]))).
$event_params(DeclaredEvent(Kind)) := app(app(ref(std.set.of_array, [str]), cmp(str)), app(app(ref(std.array.concat, [str]), app(ref($COMMON_PARAMS), lit(unit))), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("kind"))]))).
note $event_params :: doc("rust crates/kernel/src/definitions.rs:163-189 definitions::event_params -- The parameters an event of this kind binds for a trigger condition (D-6523), beyond the record scopes a record event binds.").

def $event_reference_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TriggerEvent, []), [], arrow(str, [], arrow(array(str), [], array(str))))).
$event_reference_problems(Schema, RecordCreated(Object), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:151 RecordCreated").
$event_reference_problems(Schema, RecordUpdated(Object, Transition), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:151 RecordUpdated").
$event_reference_problems(Schema, RecordDeleted(Object), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:151 RecordDeleted").
$event_reference_problems(Schema, SegmentEntered(Segment), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:139 SegmentEntered").
$event_reference_problems(Schema, SegmentExited(Segment), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:139 SegmentExited").
$event_reference_problems(Schema, LedgerPosted(Unit), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:142 LedgerPosted").
$event_reference_problems(Schema, SettingChanged(Setting), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:134 SettingChanged").
$event_reference_problems(Schema, ScheduleDue(Schedule), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:145 ScheduleDue").
$event_reference_problems(Schema, InboundWebhook(Endpoint), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:151 InboundWebhook").
$event_reference_problems(Schema, DeclaredEvent(Kind), At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:154 DeclaredEvent").
note $event_reference_problems :: doc("rust crates/kernel/src/definitions.rs:127-156 definitions::event_reference_problems [rules: mut-threading] -- The references a trigger's event makes to the settings of the schema and to what the kernel does not hold yet.").

def $expr_nodes :: arrow(adt(strata.types.Expr, []), [], int).
$expr_nodes(Lit(_)) := lit(int(1)).
$expr_nodes(Var(_, _)) := lit(int(1)).
$expr_nodes(Through(_, _, _)) := lit(int(1)).
$expr_nodes(Param(_)) := lit(int(1)).
$expr_nodes(Now()) := lit(int(1)).
$expr_nodes(Principal()) := lit(int(1)).
$expr_nodes(HasRole(_)) := lit(int(1)).
$expr_nodes(Not(A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
$expr_nodes(And(Items)) := prim(intAdd, [lit(int(1)), prim(arrFold(adt(strata.types.Expr, []), int), [Items, lit(int(0)), fn(F, Acc, int, [], arrow(adt(strata.types.Expr, []), [], int), fn(G, X, adt(strata.types.Expr, []), [], int, prim(intAdd, [Acc, app(ref(strata.kernel.definitions.expr_nodes), X)])))])]).
$expr_nodes(Or(Items)) := prim(intAdd, [lit(int(1)), prim(arrFold(adt(strata.types.Expr, []), int), [Items, lit(int(0)), fn(F, Acc, int, [], arrow(adt(strata.types.Expr, []), [], int), fn(G, X, adt(strata.types.Expr, []), [], int, prim(intAdd, [Acc, app(ref(strata.kernel.definitions.expr_nodes), X)])))])]).
$expr_nodes(Cmp(_, A, B)) := prim(intAdd, [lit(int(1)), prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)])]).
$expr_nodes(In(A, B)) := prim(intAdd, [lit(int(1)), prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)])]).
$expr_nodes(IsNull(A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
$expr_nodes(Len(A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
$expr_nodes(Lower(A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
$expr_nodes(Contains(A, B)) := prim(intAdd, [lit(int(1)), prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)])]).
$expr_nodes(StartsWith(A, B)) := prim(intAdd, [lit(int(1)), prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)])]).
$expr_nodes(IsSlug(A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
$expr_nodes(Graphemes(A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
$expr_nodes(IsEmoji(A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
$expr_nodes(AncestorOf(A, B, C, D)) := prim(intAdd, [lit(int(1)), prim(intAdd, [prim(intAdd, [prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)]), app(ref(strata.kernel.definitions.expr_nodes), C)]), app(ref(strata.kernel.definitions.expr_nodes), D)])]).
$expr_nodes(If(A, B, C)) := prim(intAdd, [lit(int(1)), prim(intAdd, [prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)]), app(ref(strata.kernel.definitions.expr_nodes), C)])]).
$expr_nodes(Arith(_, A, B)) := prim(intAdd, [lit(int(1)), prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)])]).
$expr_nodes(MsBetween(A, B)) := prim(intAdd, [lit(int(1)), prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)])]).
$expr_nodes(Duration(_, A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
$expr_nodes(Concat(A, B)) := prim(intAdd, [lit(int(1)), prim(intAdd, [app(ref(strata.kernel.definitions.expr_nodes), A), app(ref(strata.kernel.definitions.expr_nodes), B)])]).
$expr_nodes(Text(A)) := prim(intAdd, [lit(int(1)), app(ref(strata.kernel.definitions.expr_nodes), A)]).
note $expr_nodes :: doc("rust crates/kernel/src/definitions.rs:294-325 definitions::expr_nodes [rules: usize-as-int] -- The number of nodes of an expression, each operator and each operand one node.").

def $find_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Expr, []), [], arrow(str, [], arrow(set(str), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(array(str), [], array(str))))))))).
$find_problems(Schema, At, Object, Predicate, Error, Params, Roles, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:1261").
note $find_problems :: doc("rust crates/kernel/src/definitions.rs:1261-1292 definitions::find_problems [rules: mut-threading] -- The problems of a find-record step: an object type that exists, an error code for more than one match, and a predicate that checks as a truth value over the candidate's fields (`record`).").

def $invoke_operation_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.AutomationDef, []), [], arrow(str, [], arrow(adt(strata.types.AutomationStep, []), [], arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(array(str), [], array(str))))))).
$invoke_operation_problems(Schema, Automation, At, Action, Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:688").
note $invoke_operation_problems :: doc("rust crates/kernel/src/definitions.rs:688-735 definitions::invoke_operation_problems [rules: loop-as-recursion, mut-threading] [loops: L713 for carries problems: array(str); exits exhausted, continue | L727 for carries problems: array(str); exits exhausted] -- The problems of an invoke-operation step at `at` (WFL-2685, D-7682): the operation exists, the run-as roles of the automation may invoke it (its invokers name a role of the run-as or every signed-in person), every input it gives is one the operation declares and its expression checks and has the shape of the input's type, and every required input is given. The operation's own definition bounds what the step can do: the kernel decides the invocation as the automation principal, whose powers are its run-as roles and never more than the operation's steps use.").

def $is_param_name :: arrow(str, [], bool).
$is_param_name(Name) := ( prim(intLt, [app(ref(std.str.char_len), Name), lit(int(1))]) -> lit(bool(false)) ; ( app(ref(std.char.is_ascii_lower), app(app(ref(std.str.char_at), Name), lit(int(0)))) -> app(app(ref(std.str.all_chars), Name), fn(_, Ch, char, [], bool, ( app(ref(std.char.is_ascii_lower), Ch) -> lit(bool(true)) ; ( app(ref(std.char.is_ascii_digit), Ch) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), Ch), lit(int(95))]) ) ))) ; lit(bool(false)) ) ).
note $is_param_name :: doc("rust crates/kernel/src/definitions.rs:396-400 definitions::is_param_name -- Whether a name is one an input or a step id may take: `[a-z][a-z0-9_]*`, so that it can be read as `param.<name>`.").

def $ledger_unit_reference :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.LedgerUnit, []), [], adt(strata.kernel.definitions.ReferenceCheck, []))).
$ledger_unit_reference(Schema, Unit) := hole(adt(strata.kernel.definitions.ReferenceCheck, []), "crates/kernel/src/definitions.rs:73").
note $ledger_unit_reference :: doc("rust crates/kernel/src/definitions.rs:73-81 definitions::ledger_unit_reference -- The check of a ledger unit a definition names (a trigger on a posting, a posting step of an automation or an operation): the unit is declared in the ledger declarations of the schema (`crate::ledger`, D-5000).").

def $object_fields :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), [], tuple(map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), bool)))).
$object_fields(Schema, Object, None) := hole(tuple(map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), bool), "crates/kernel/src/definitions.rs:424").
note $object_fields :: doc("rust crates/kernel/src/definitions.rs:424-433 definitions::object_fields -- The record fields of an object type a step or condition reads through `record`, `old` and `new`, and whether the object type exists.").

def $operation_powers :: arrow(adt(strata.types.TenantOperationDef, []), [], tuple(array(tuple(adt(strata.types.Action, []), adt(strata.types.Resource, []))), set(str))).
$operation_powers(Op) := case(Op, [[_, _, _, _, _, _, Steps, _] => prim(arrFold(adt(strata.types.TenantOperationStep, []), adt(std.Tuple2, [array(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), set(str)])), [app(ref($all_steps), Steps), con(std.Tuple2, [array(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), set(str)], 'Mk', [prim(arrEmpty(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), []), ref(std.set.empty, [str])]), fn(_, Acc, adt(std.Tuple2, [array(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), set(str)]), [], arrow(adt(strata.types.TenantOperationStep, []), [], adt(std.Tuple2, [array(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), set(str)])), fn(_, St, adt(strata.types.TenantOperationStep, []), [], adt(std.Tuple2, [array(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), set(str)]), case(Acc, [[Acts, Caps] => (W is case(St, [[_, Object, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'Some', [con(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])], 'Mk', [con(strata.types.Action, [], 'Create', []), con(strata.types.Resource, [], 'Object', [Object])])]), [_, Object, _, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'Some', [con(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])], 'Mk', [con(strata.types.Action, [], 'Update', []), con(strata.types.Resource, [], 'Object', [Object])])]), [_, Object, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'Some', [con(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])], 'Mk', [con(strata.types.Action, [], 'Delete', []), con(strata.types.Resource, [], 'Object', [Object])])]), [_, _, _, _, _, _, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'None', []), [_, _, _, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'None', []), [_, _, _, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'None', []), [_, _, _, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'None', []), [_, _, _, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'None', []), [_, _, _, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'None', []), [_, _, _, _] => con(std.Option, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])], 'None', [])]), Post is case(St, [[_, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(false)), [_, _, _] => lit(bool(false)), [_, _, _, _, _, _, _] => lit(bool(true)), [_, _, _, _] => lit(bool(true)), [_, _, _, _] => lit(bool(true)), [_, _, _, _] => lit(bool(true)), [_, _, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(false))]), Acts2 is case(W, [[] => Acts, [Wd] => (app(app(ref(std.array.any, [adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])]), fn(_, E, adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])]), [], bool, app(app(eq(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), E), Wd))), Acts) -> Acts ; prim(arrPush(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), [Acts, Wd]))]), Caps2 is (Post -> app(app(app(ref(std.set.insert, [str]), cmp(str)), Caps), app(ref($LEDGER_POST), lit(unit))) ; Caps), con(std.Tuple2, [array(adt(std.Tuple2, [adt(strata.types.Action, []), adt(strata.types.Resource, [])])), set(str)], 'Mk', [Acts2, Caps2]))])))])]).
note $operation_powers :: doc("rust crates/kernel/src/definitions.rs:341-375 definitions::operation_powers [rules: loop-as-recursion] [loops: L344 for carries capabilities: ?, actions: array(tuple(adt(strata.types.Action, []), adt(strata.types.Resource, []))); exits exhausted] -- What the definer of a tenant operation must hold (D-6547, OPR-1547): an action on an object type for each record step, and a capability for each posting step, each once, in step order.").

def $operation_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(array(str), [], array(str)))).
$operation_problems(Schema, Roles, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:870").
note $operation_problems :: doc("rust crates/kernel/src/definitions.rs:870-1036 definitions::operation_problems [rules: loop-as-recursion, mut-threading] [loops: L876 for carries problems: array(str); exits exhausted | L896 for (nested 1) carries problems: array(str); exits exhausted | L930 for (nested 1) carries problems: array(str); exits exhausted | L935 for (nested 1) carries problems: array(str); exits exhausted | L948 for (nested 1) carries problems: array(str); exits exhausted | L994 for (nested 1) carries problems: array(str); exits exhausted | L1014 for (nested 1) carries problems: array(str); exits exhausted | L1027 for (nested 1) carries problems: array(str); exits exhausted | L1030 for (nested 1) carries problems: array(str); exits exhausted] -- The problems of the tenant operations of a schema (D-6546 to D-6549, OPR-1549): at most sixteen steps and eight postings; someone may invoke it, through roles of the schema; inputs have distinct names that `param` can read and refer to object types of the schema; the subject is an object type of the schema named by a reference input to it; conditions have distinct ids, an error code, at most two hundred nodes, and check as truth values against the inputs and the subject's fields; steps have distinct ids that are not input names, name object types and fields of the schema, and their expressions check against the inputs, the ids of the create steps before them and the subject's fields.").

def $posts_ledger_transaction :: arrow(adt(strata.types.TenantOperationDef, []), [], bool).
$posts_ledger_transaction(Op) := case(Op, [[_, _, _, _, _, _, Steps, _] => app(app(ref(std.array.any, [adt(strata.types.TenantOperationStep, [])]), fn(_, St, adt(strata.types.TenantOperationStep, []), [], bool, case(St, [[_, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(false)), [_, _, _] => lit(bool(false)), [_, _, _, _, _, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(true)), [_, _, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(false)), [_, _, _, _] => lit(bool(false))]))), app(ref($all_steps), Steps))]).
note $posts_ledger_transaction :: doc("rust crates/kernel/src/definitions.rs:333-337 definitions::posts_ledger_transaction -- Whether a tenant operation posts a ledger transaction, in any step.").

def $reachable :: arrow(adt(strata.types.AutomationDef, []), [], set(adt(strata.types.StepName, []))).
$reachable(Def) := hole(set(adt(strata.types.StepName, [])), "crates/kernel/src/definitions.rs:279").
note $reachable :: doc("rust crates/kernel/src/definitions.rs:279-291 definitions::reachable [rules: loop-as-recursion] [loops: L282 while carries frontier: ?, seen: set(adt(strata.types.StepName, [])); exits condition, continue] -- The steps reachable from the start step of an automation, following every step a step names.").

def $repeated :: arrow(array(str), [], array(str)).
$repeated(Names) := hole(array(str), "crates/kernel/src/definitions.rs:1311").
note $repeated :: doc("rust crates/kernel/src/definitions.rs:1311-1320 definitions::repeated [rules: iterator-as-array, loop-as-recursion] [loops: L1314 for carries out: array(str); exits exhausted] -- The names that occur more than once, each once, in the order of their first occurrence.").

def $report :: arrow(adt(strata.kernel.definitions.ReferenceCheck, []), [], arrow(str, [], arrow(array(str), [], array(str)))).
$report(Check, At, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:53").
note $report :: doc("rust crates/kernel/src/definitions.rs:53-57 definitions::report [rules: mut-threading] -- Add the problem of a checked reference to `problems`, at `at`. A reference that is not checked adds nothing.").

def $schedule_reference(TT) :: arrow(adt(strata.types.TenantSchema, []), [], arrow(TT, [], adt(strata.kernel.definitions.ReferenceCheck, []))).
$schedule_reference(Schema, Schedule) := hole(adt(strata.kernel.definitions.ReferenceCheck, []), "crates/kernel/src/definitions.rs:102").
note $schedule_reference :: doc("rust crates/kernel/src/definitions.rs:102-107 definitions::schedule_reference -- The check of a schedule a definition names (a trigger on a schedule falling due). Not checked: schedules are not held by the kernel yet.").

def $segment_reference(TT) :: arrow(adt(strata.types.TenantSchema, []), [], arrow(TT, [], adt(strata.kernel.definitions.ReferenceCheck, []))).
$segment_reference(Schema, Segment) := hole(adt(strata.kernel.definitions.ReferenceCheck, []), "crates/kernel/src/definitions.rs:63").
note $segment_reference :: doc("rust crates/kernel/src/definitions.rs:63-68 definitions::segment_reference -- The check of a segment a definition names (a trigger on entering or leaving a segment, a fan-out step). Not checked: segments live in the segment store beside the tenant state (`crate::segments`, D-5030), not in the schema, so a check of the schema alone cannot see them; the segment engine refuses a reference to a segment it does not hold when it runs.").

def $setting_reference_problem :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SettingId, []), [], option(str))).
$setting_reference_problem(Schema, Setting) := hole(option(str), "crates/kernel/src/definitions.rs:111").
note $setting_reference_problem :: doc("rust crates/kernel/src/definitions.rs:111-115 definitions::setting_reference_problem -- The problem with a setting a definition names, or `None` when the schema defines it or the platform does (a trigger on a setting changing).").

def $setting_write_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.SettingId, []), [], arrow(adt(strata.types.OperationSettingLevel, []), [], arrow(array(str), [], array(str)))))).
$setting_write_problems(Schema, Sat, Setting, Level, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:1235").
note $setting_write_problems :: doc("rust crates/kernel/src/definitions.rs:1235-1256 definitions::setting_write_problems [rules: mut-threading] -- The problems of a write-setting step (WG-5606): the setting is one the tenant defines, and the level the step writes at is one its definition allows, as the settings route reads the definition.").

def $shape_fits :: arrow(adt(strata.types.Shape, []), [], arrow(adt(strata.types.FieldType, []), [], bool)).
$shape_fits(Shape, Ty) := hole(bool, "crates/kernel/src/definitions.rs:740").
note $shape_fits :: doc("rust crates/kernel/src/definitions.rs:740-757 definitions::shape_fits -- Whether an expression of this shape can give a value of `ty`: a shape the check cannot pin down fits any type, a whole number fits a time and a reference (as a record id does), and a file or a language is text.").

def $step_id :: arrow(adt(strata.types.TenantOperationStep, []), [], str).
$step_id(CreateRecord(Id, Object, Fields)) := hole(str, "crates/kernel/src/definitions.rs:1306 CreateRecord").
$step_id(UpdateRecord(Id, Object, Record, Fields)) := hole(str, "crates/kernel/src/definitions.rs:1306 UpdateRecord").
$step_id(DeleteRecord(Id, Object, Record)) := hole(str, "crates/kernel/src/definitions.rs:1306 DeleteRecord").
$step_id(PostLedger(Id, Owner, Unit, Scope, Amount, Reason, Reference)) := hole(str, "crates/kernel/src/definitions.rs:1306 PostLedger").
$step_id(ReverseLedger(Id, Posting, Reference, Reason)) := hole(str, "crates/kernel/src/definitions.rs:1306 ReverseLedger").
$step_id(PostLedgerTransaction(Id, Legs, Reason, Reference)) := hole(str, "crates/kernel/src/definitions.rs:1306 PostLedgerTransaction").
$step_id(ReverseLedgerTransaction(Id, Transaction, Reference, Reason)) := hole(str, "crates/kernel/src/definitions.rs:1306 ReverseLedgerTransaction").
$step_id(FindRecord(Id, Object, Predicate, Error)) := hole(str, "crates/kernel/src/definitions.rs:1306 FindRecord").
$step_id(Branch(Id, Test, Matched, Unmatched)) := hole(str, "crates/kernel/src/definitions.rs:1306 Branch").
$step_id(WriteSetting(Id, Setting, Level, Value)) := hole(str, "crates/kernel/src/definitions.rs:1306 WriteSetting").
note $step_id :: doc("rust crates/kernel/src/definitions.rs:1295-1308 definitions::step_id -- The id of a step of a tenant operation.").

def $step_outputs :: arrow(adt(strata.types.AutomationStep, []), [], array(str)).
$step_outputs(CreateRecord(Object, Fields)) := prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("record"))]), lit(str("version"))]).
$step_outputs(UpdateRecord(Object, Record, Fields)) := prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("version"))]).
$step_outputs(DeleteRecord(Object, Record)) := prim(arrEmpty(str), []).
$step_outputs(PostLedger(Owner, Unit, Amount, Reason)) := prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("entry_sequence"))]), lit(str("balance"))]).
$step_outputs(SendMail(Template, To, Address, Segment, Category)) := prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("message"))]).
$step_outputs(CreateNotice(Template, To, Segment, Record)) := prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("item"))]).
$step_outputs(SendDigest(Category, Template, Since, Until, Recipient, Reference, IdempotencyKey)) := prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("messages"))]).
$step_outputs(CallWebhook(Subscription, Body)) := prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("delivery"))]), lit(str("status"))]).
$step_outputs(WaitFor(Duration)) := prim(arrEmpty(str), []).
$step_outputs(WaitUntil(At)) := prim(arrEmpty(str), []).
$step_outputs(Branch(Condition, Object, Record, Then, Else)) := prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("taken"))]).
$step_outputs(FanOut(Segment, Batch, Each)) := prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("members"))]), lit(str("batches"))]).
$step_outputs(RequestApproval(Policy, Timeout, Approved, Refused)) := prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("approved"))]), lit(str("by"))]).
$step_outputs(End()) := prim(arrEmpty(str), []).
$step_outputs(InvokeOperation(Operation, Inputs)) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("created"))]), lit(str("changed"))]), lit(str("deleted"))]).
note $step_outputs :: doc("rust crates/kernel/src/definitions.rs:224-241 definitions::step_outputs -- The output fields of a completed step of this kind (automation-step-result, WFL-1523).").

def $steps_problems :: arrow(adt(strata.kernel.definitions.StepCheck, []), [], arrow(array(adt(strata.types.TenantOperationStep, [])), [], arrow(set(str), [], arrow(set(str), [], arrow(array(str), [], tuple(set(str), set(str), array(str))))))).
$steps_problems(Check, Steps, Params, Finds, Problems) := hole(tuple(set(str), set(str), array(str)), "crates/kernel/src/definitions.rs:1052").
note $steps_problems :: doc("rust crates/kernel/src/definitions.rs:1052-1231 definitions::steps_problems [rules: loop-as-recursion, mut-threading] [loops: L1066 for carries problems: array(str), params: set(str), finds: set(str); exits exhausted | L1149 for (nested 1) carries nothing; exits exhausted | L1192 for (nested 1) carries problems: array(str); exits exhausted | L1203 for (nested 1) carries nothing; exits exhausted] -- The problems of the steps of a list, in order. Each step reads the inputs and the steps before it. The steps a branch holds read what the list read before the branch; a binding made inside a branch is not read after it. `finds` holds the find-record steps read so far.").

def $successors :: arrow(adt(strata.types.AutomationStepDef, []), [], array(adt(strata.types.StepName, []))).
$successors(Step) := hole(array(adt(strata.types.StepName, [])), "crates/kernel/src/definitions.rs:264").
note $successors :: doc("rust crates/kernel/src/definitions.rs:264-276 definitions::successors -- The steps one step names, in a fixed order: those its action names (then and else of a branch, each of a fan-out, approved and refused of an approval), then its next step, then its compensation.").

def $template_reference :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TemplateId, []), [], adt(strata.kernel.definitions.ReferenceCheck, []))).
$template_reference(Schema, Template) := hole(adt(strata.kernel.definitions.ReferenceCheck, []), "crates/kernel/src/definitions.rs:86").
note $template_reference :: doc("rust crates/kernel/src/definitions.rs:86-98 definitions::template_reference -- The check of a mail or notice template a definition names (a send-mail or create-notice step): the schema holds a template of that id (`crate::templates`, D-7341). Which table it is in is checked by `templates::problems`, which names a template of the wrong kind.").

def $trigger_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(array(str), [], array(str)))).
$trigger_problems(Schema, Roles, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:469").
note $trigger_problems :: doc("rust crates/kernel/src/definitions.rs:469-535 definitions::trigger_problems [rules: loop-as-recursion, mut-threading] [loops: L483 for carries problems: array(str); exits exhausted] -- The problems of the triggers of a schema (WFL-1520, INT-1522, D-6523, CT-790): at most one hundred; each names an automation of the schema; a record event names an object type of the schema and, with a transition, a transition of a workflow of that type; the condition checks against the parameters its event binds and the fields of its record, and is a truth value.").

def $unique_problems :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(array(str), [], array(str))).
$unique_problems(Object, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:437").
note $unique_problems :: doc("rust crates/kernel/src/definitions.rs:437-463 definitions::unique_problems [rules: loop-as-recursion, mut-threading] [loops: L438 for carries problems: array(str); exits exhausted | L446 for (nested 1) carries problems: array(str); exits exhausted] -- The problems of the composite unique constraints of one object type (D-6558, CMS-1556): two to four fields, each declared, not a list and named once.").

def $uniques :: arrow(adt(strata.types.ObjectTypeDef, []), [], array(adt(strata.types.UniqueDef, []))).
$uniques(Object) := hole(array(adt(strata.types.UniqueDef, [])), "crates/kernel/src/definitions.rs:328").
note $uniques :: doc("rust crates/kernel/src/definitions.rs:328-330 definitions::uniques [rules: iterator-as-array] -- The composite unique constraints of an object type, in id order.").

def $written_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), [], arrow(adt(strata.kernel.expr.TypeEnv, []), [], arrow(array(str), [], array(str))))))).
$written_problems(Schema, At, Object, Fields, Env, Problems) := hole(array(str), "crates/kernel/src/definitions.rs:1324").
note $written_problems :: doc("rust crates/kernel/src/definitions.rs:1324-1343 definitions::written_problems [rules: loop-as-recursion, mut-threading] [loops: L1335 for carries problems: array(str); exits exhausted] -- The problems of the fields a record step writes (of an automation or a tenant operation): the object type exists, and each field is one of its fields whose expression checks.").

