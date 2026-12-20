module strata.verification.lean.

type $Lcg :: Lcg(u64).
note $Lcg :: doc("rust crates/verification/src/lean.rs:136 lean::Lcg -- A linear congruential generator: enough to make varied scenarios, and trivially repeatable.").
type $ScenarioStream :: ScenarioStream(rng: adt(strata.verification.lean.Lcg, []), next: int, seed: u64, generator: adt(strata.verification.lean.Generator, [])).
note $ScenarioStream :: doc("rust crates/verification/src/lean.rs:234 lean::ScenarioStream -- The generator behind [`scenarios`], read a batch at a time. Each batch continues the random stream and numbers its scenarios on from the last, so the batches of one stream, concatenated, are exactly what [`scenarios`] writes for the same seed and total count.").
type $Generator :: Fixture() | Full().
derive $Generator :: [eq].
note $Generator :: doc("rust crates/verification/src/lean.rs:243 lean::Generator -- Which generator a [`ScenarioStream`] draws from.").
type $KernelRecords :: KernelRecords(world: adt(strata.kernel.world.World, [])).
note $KernelRecords :: doc("rust crates/verification/src/lean.rs:2696 lean::KernelRecords -- The kernel's world behind [`records_output`].").
type $SegmentOp :: Define(number: u64, name: str, subject: u64, principal_field: u64, refresh: option(u32), predicate: adt(strata.types.Expr, [])) | Remove(u64) | Rebuild(u64).
note $SegmentOp :: doc("rust crates/verification/src/lean.rs:3033 lean::SegmentOp -- A segment intent of a scenario (slice 16), as the model's `SegIntent`.").
type $Checked :: Checked(theorem: str, axioms: array(str), clean: bool).
derive $Checked :: [eq].
note $Checked :: doc("rust crates/verification/src/lean.rs:5061 lean::Checked -- One theorem as the audit found it.").
type $Correspondence :: Correspondence(scenarios: int, operations: int, agree: bool, first_difference: option(tuple(int, str, str))).
derive $Correspondence :: [eq].
note $Correspondence :: doc("rust crates/verification/src/lean.rs:5232 lean::Correspondence").
type $Report :: Report(checked_at: i64, lean_version: str, build_ok: bool, build_log_tail: str, theorems: array(adt(strata.verification.lean.Checked, [])), missing: array(str), correspondence: option(adt(strata.verification.lean.Correspondence, [])), obligations: array(adt(strata.verification.obligations.Obligation, [])), assumptions: array(str), all_checked: bool, problem: option(str)).
derive $Report :: [eq].
note $Report :: doc("rust crates/verification/src/lean.rs:5269 lean::Report -- The verification report: what Lean checked, with which axioms, and whether the model and the kernel agree on the fixtures.").

def $FIXTURE_COUNT :: arrow(unit, [], int).
$FIXTURE_COUNT(Unit) := lit(int(60)).
note $FIXTURE_COUNT :: doc("rust crates/verification/src/lean.rs:5296-5296 lean::FIXTURE_COUNT [rules: const-as-unit-arrow, usize-as-int]").

def $FIXTURE_SEED :: arrow(unit, [], u64).
$FIXTURE_SEED(Unit) := lit(u64(20261118)).
note $FIXTURE_SEED :: doc("rust crates/verification/src/lean.rs:5295-5295 lean::FIXTURE_SEED [rules: const-as-unit-arrow] -- The seed and size of the generated part of the committed fixture file `lean/fixtures/scenarios.txt`.").

def $KernelRecords.aggregate :: arrow(adt(strata.verification.lean.KernelRecords, []), [], arrow(adt(strata.types.AggregateRequest, []), [], arrow(adt(strata.types.Context, []), [], tuple(adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])]), adt(strata.verification.lean.KernelRecords, []))))).
$KernelRecords.aggregate(Self, Request, Ctx) := hole(tuple(adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])]), adt(strata.verification.lean.KernelRecords, [])), "crates/verification/src/lean.rs:2725").
note $KernelRecords.aggregate :: doc("rust crates/verification/src/lean.rs:2725-2731 lean::KernelRecords::aggregate [rules: extension-trait-as-functions, mut-threading]").

def $KernelRecords.default.default :: arrow(unit, [], adt(strata.verification.lean.KernelRecords, [])).
$KernelRecords.default.default(Unit) := hole(adt(strata.verification.lean.KernelRecords, []), "crates/verification/src/lean.rs:2709").
note $KernelRecords.default.default :: doc("rust crates/verification/src/lean.rs:2709-2711 lean::KernelRecords::default [rules: std-trait-as-functions]").

def $KernelRecords.new :: arrow(unit, [], adt(strata.verification.lean.KernelRecords, [])).
$KernelRecords.new(Unit) := hole(adt(strata.verification.lean.KernelRecords, []), "crates/verification/src/lean.rs:2701").
note $KernelRecords.new :: doc("rust crates/verification/src/lean.rs:2701-2705 lean::KernelRecords::new").

def $KernelRecords.read :: arrow(adt(strata.verification.lean.KernelRecords, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], tuple(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), adt(strata.verification.lean.KernelRecords, []))))).
$KernelRecords.read(Self, Request, Ctx) := hole(tuple(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), adt(strata.verification.lean.KernelRecords, [])), "crates/verification/src/lean.rs:2722").
note $KernelRecords.read :: doc("rust crates/verification/src/lean.rs:2722-2724 lean::KernelRecords::read [rules: extension-trait-as-functions, mut-threading]").

def $KernelRecords.reset :: arrow(adt(strata.verification.lean.KernelRecords, []), [], adt(strata.verification.lean.KernelRecords, [])).
$KernelRecords.reset(Self) := hole(adt(strata.verification.lean.KernelRecords, []), "crates/verification/src/lean.rs:2715").
note $KernelRecords.reset :: doc("rust crates/verification/src/lean.rs:2715-2717 lean::KernelRecords::reset [rules: extension-trait-as-functions, mut-threading]").

def $KernelRecords.step :: arrow(adt(strata.verification.lean.KernelRecords, []), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.ErrorKind, [])]), adt(strata.verification.lean.KernelRecords, []))))).
$KernelRecords.step(Self, Intent, Ctx) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.ErrorKind, [])]), adt(strata.verification.lean.KernelRecords, [])), "crates/verification/src/lean.rs:2718").
note $KernelRecords.step :: doc("rust crates/verification/src/lean.rs:2718-2721 lean::KernelRecords::step [rules: extension-trait-as-functions, mut-threading]").

def $KernelRecords.tenant :: arrow(adt(strata.verification.lean.KernelRecords, []), [], arrow(adt(strata.types.TenantId, []), [], tuple(option(adt(strata.types.TenantState, [])), adt(strata.verification.lean.KernelRecords, [])))).
$KernelRecords.tenant(Self, Tenant) := hole(tuple(option(adt(strata.types.TenantState, [])), adt(strata.verification.lean.KernelRecords, [])), "crates/verification/src/lean.rs:2732").
note $KernelRecords.tenant :: doc("rust crates/verification/src/lean.rs:2732-2734 lean::KernelRecords::tenant [rules: extension-trait-as-functions, mut-threading]").

def $Lcg.below :: arrow(adt(strata.verification.lean.Lcg, []), [], arrow(u64, [], tuple(u64, adt(strata.verification.lean.Lcg, [])))).
$Lcg.below(Self, Bound) := hole(tuple(u64, adt(strata.verification.lean.Lcg, [])), "crates/verification/src/lean.rs:139").
note $Lcg.below :: doc("rust crates/verification/src/lean.rs:139-145 lean::Lcg::below [rules: mut-threading]").

def $Lcg.pick(TT) :: arrow(adt(strata.verification.lean.Lcg, []), [], arrow(array(TT), [], tuple(TT, adt(strata.verification.lean.Lcg, [])))).
$Lcg.pick(Self, Items) := hole(tuple(TT, adt(strata.verification.lean.Lcg, [])), "crates/verification/src/lean.rs:147").
note $Lcg.pick :: doc("rust crates/verification/src/lean.rs:147-149 lean::Lcg::pick [rules: mut-threading]").

def $RESERVED_FROM :: arrow(unit, [], u64).
$RESERVED_FROM(Unit) := lit(u64(1000000)).
note $RESERVED_FROM :: doc("rust crates/verification/src/lean.rs:1380-1380 lean::RESERVED_FROM [rules: const-as-unit-arrow] -- The user numbers from this one up are the kernel's reserved principal ids (the model's `reservedFrom`): the harness writes such a user `team:p<n>`, which `refuse_reserved_principals` refuses as a caller and as a named user.").

def $SEGMENT_NUMBERS :: arrow(unit, [], u64).
$SEGMENT_NUMBERS(Unit) := lit(u64(100)).
note $SEGMENT_NUMBERS :: doc("rust crates/verification/src/lean.rs:2324-2324 lean::SEGMENT_NUMBERS [rules: const-as-unit-arrow] -- How many numbered segments the harness has ids for.").

def $STANDARD_AXIOMS :: arrow(unit, [], array(str)).
$STANDARD_AXIOMS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("propext"))]), lit(str("Classical.choice"))]), lit(str("Quot.sound"))]).
note $STANDARD_AXIOMS :: doc("rust crates/verification/src/lean.rs:5068-5068 lean::STANDARD_AXIOMS [rules: const-as-unit-arrow]").

def $ScenarioStream.batch :: arrow(adt(strata.verification.lean.ScenarioStream, []), [], arrow(int, [], tuple(str, adt(strata.verification.lean.ScenarioStream, [])))).
$ScenarioStream.batch(Self, Count) := hole(tuple(str, adt(strata.verification.lean.ScenarioStream, [])), "crates/verification/src/lean.rs:274").
note $ScenarioStream.batch :: doc("rust crates/verification/src/lean.rs:274-284 lean::ScenarioStream::batch [rules: loop-as-recursion, mut-threading, usize-as-int] [loops: L276 for carries nothing; exits exhausted] -- The next `count` scenarios, as a scenario file.").

def $ScenarioStream.full :: arrow(u64, [], adt(strata.verification.lean.ScenarioStream, [])).
$ScenarioStream.full(Seed) := hole(adt(strata.verification.lean.ScenarioStream, []), "crates/verification/src/lean.rs:260").
note $ScenarioStream.full :: doc("rust crates/verification/src/lean.rs:260-262 lean::ScenarioStream::full -- A stream of the full generator (see [`Generator::Full`]).").

def $ScenarioStream.new :: arrow(u64, [], adt(strata.verification.lean.ScenarioStream, [])).
$ScenarioStream.new(Seed) := hole(adt(strata.verification.lean.ScenarioStream, []), "crates/verification/src/lean.rs:255").
note $ScenarioStream.new :: doc("rust crates/verification/src/lean.rs:255-257 lean::ScenarioStream::new -- The stream [`scenarios`] draws from.").

def $ScenarioStream.with_generator :: arrow(u64, [], arrow(adt(strata.verification.lean.Generator, []), [], adt(strata.verification.lean.ScenarioStream, []))).
$ScenarioStream.with_generator(Seed, Generator) := hole(adt(strata.verification.lean.ScenarioStream, []), "crates/verification/src/lean.rs:264").
note $ScenarioStream.with_generator :: doc("rust crates/verification/src/lean.rs:264-271 lean::ScenarioStream::with_generator").

def $account_rank :: arrow(adt(strata.types.LedgerAccount, []), [], tuple(u8, u64, u64, str)).
$account_rank(Account) := hole(tuple(u8, u64, u64, str), "crates/verification/src/lean.rs:3814").
note $account_rank :: doc("rust crates/verification/src/lean.rs:3814-3826 lean::account_rank -- The order of ledger accounts as the model prints them: a person before a pool, then by number, unit and scope.").

def $aggregate_error_line :: arrow(adt(strata.types.DomainError, []), [], str).
$aggregate_error_line(Error) := hole(str, "crates/verification/src/lean.rs:4482").
note $aggregate_error_line :: doc("rust crates/verification/src/lean.rs:4482-4491 lean::aggregate_error_line -- The error line of an aggregate: a limit names its rule (`scan-bound-exceeded`, `sum-overflow` or `group-bound-exceeded`), and an unknown field is named as such (not as the write's `invalid`).").

def $aggregate_lines :: arrow(adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])]), [], array(str)).
$aggregate_lines(Ok(Value)) := hole(array(str), "crates/verification/src/lean.rs:4512 Ok").
$aggregate_lines(Err(Error)) := hole(array(str), "crates/verification/src/lean.rs:4511 Err").
note $aggregate_lines :: doc("rust crates/verification/src/lean.rs:4509-4530 lean::aggregate_lines [rules: loop-as-recursion] [loops: L4515 for carries lines: ?; exits exhausted | L4521 for (nested 1) carries lines: ?; exits exhausted] -- The lines an aggregate prints (the model's `showAgg`): `err <kind>`, or `ok`, `scanned <n>`, and for each group `group <key|-> <value|->` followed by its `top <id> <value>` rows.").

def $aggregate_shapes :: arrow(array(str), [], array(str)).
$aggregate_shapes(Group) := hole(array(str), "crates/verification/src/lean.rs:5212").
note $aggregate_shapes :: doc("rust crates/verification/src/lean.rs:5212-5229 lean::aggregate_shapes [rules: asref-str-as-str] -- The shapes of an aggregate answer as the coverage counts them: its first line, and for an accepted one whether it is grouped (its groups have keys) and whether it lists top rows.").

def $automation_number :: arrow(adt(strata.types.WorkflowId, []), [], u64).
$automation_number(Automation) := hole(u64, "crates/verification/src/lean.rs:2119").
note $automation_number :: doc("rust crates/verification/src/lean.rs:2119-2123 lean::automation_number -- The number of an automation: the digits after the `w` of its id `w<number>`.").

def $cmp_text :: arrow(adt(strata.types.CmpOp, []), [], str).
$cmp_text(Op) := hole(str, "crates/verification/src/lean.rs:4257").
note $cmp_text :: doc("rust crates/verification/src/lean.rs:4257-4267 lean::cmp_text").

def $compare_outputs :: arrow(str, [], arrow(str, [], arrow(str, [], adt(strata.verification.lean.Correspondence, [])))).
$compare_outputs(Scenarios, Lean, Rust) := hole(adt(strata.verification.lean.Correspondence, []), "crates/verification/src/lean.rs:5241").
note $compare_outputs :: doc("rust crates/verification/src/lean.rs:5241-5264 lean::compare_outputs -- Compare two outputs line by line.").

def $current_field :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(u64, [], option(adt(strata.types.FieldDef, [])))))).
$current_field(World, Tenant, Object, N) := hole(option(adt(strata.types.FieldDef, [])), "crates/verification/src/lean.rs:4111").
note $current_field :: doc("rust crates/verification/src/lean.rs:4111-4125 lean::current_field -- The definition of field `n` as the tenant's schema holds it now. The kernel's `DefineField` replaces the whole definition, so a change to one attribute starts from this one.").

def $cursor_text :: arrow(option(adt(strata.types.PageCursor, [])), [], str).
$cursor_text(None()) := hole(str, "crates/verification/src/lean.rs:4158 None").
$cursor_text(Some(F1)) := hole(str, "crates/verification/src/lean.rs:4159 Some").
note $cursor_text :: doc("rust crates/verification/src/lean.rs:4156-4163 lean::cursor_text -- The text of a cursor (the model's `showCursor`).").

def $decide_segments :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.types.Context, []), [], arrow(array(adt(strata.kernel.segments.Target, [])), [], arrow(adt(strata.types.SegmentReason, []), [], adt(strata.kernel.segments.SegmentTables, [])))))).
$decide_segments(World, Tables, Ctx, Targets, Reason) := hole(adt(strata.kernel.segments.SegmentTables, []), "crates/verification/src/lean.rs:3148").
note $decide_segments :: doc("rust crates/verification/src/lean.rs:3148-3186 lean::decide_segments [rules: mut-threading] -- Decide `targets` on the world's state and write the result to the tables, as the kernel's commit does (slice 16): the rows of the pairs, `decide_write` with the reason, the hop of the context and the revision, the batch fields of the write stripped (the model has no batches), then `check` and `apply`. The events are in the tables' log.").

def $decline_text :: arrow(adt(strata.types.AutomationDecline, []), [], str).
$decline_text(Decline) := hole(str, "crates/verification/src/lean.rs:4578").
note $decline_text :: doc("rust crates/verification/src/lean.rs:4578-4587 lean::decline_text -- An automation decline as the model's `showEffect` prints it: the trigger, the automation, the event and its hop, and the reason in kebab case. The decline's detail text is not printed.").

def $dir_text :: arrow(bool, [], str).
$dir_text(Descending) := hole(str, "crates/verification/src/lean.rs:4269").
note $dir_text :: doc("rust crates/verification/src/lean.rs:4269-4275 lean::dir_text").

def $effect_text :: arrow(adt(strata.types.Effect, []), [], arrow(adt(strata.types.TenantId, []), [], option(str))).
$effect_text(Publish(Seq), Tenant) := hole(option(str), "crates/verification/src/lean.rs:4593 Publish").
$effect_text(RevokeSessions(Principal), Tenant) := hole(option(str), "crates/verification/src/lean.rs:4596 RevokeSessions").
$effect_text(StartAutomation(Value), Tenant) := hole(option(str), "crates/verification/src/lean.rs:4594 StartAutomation").
$effect_text(DeclineAutomation(Value), Tenant) := hole(option(str), "crates/verification/src/lean.rs:4595 DeclineAutomation").
note $effect_text :: doc("rust crates/verification/src/lean.rs:4591-4598 lean::effect_text -- The output line of a kernel effect that the model prints: `effect publish` for a publish, and the run or the decline of a trigger. The kernel's other effects are not in the model and print nothing.").

def $event_text :: arrow(adt(strata.types.DomainEvent, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], str)).
$event_text(Event, Changes) := hole(str, "crates/verification/src/lean.rs:4001").
note $event_text :: doc("rust crates/verification/src/lean.rs:4001-4090 lean::event_text -- One domain event as the model's `showEvent` prints it: the sequence number, the revision, the principal and the body. `changes` is the change list of the intent that emitted the event (empty for any other intent); a `schema-changed` line takes its summary from it.").

def $expand_fills :: arrow(str, [], str).
$expand_fills(Scenarios) := hole(str, "crates/verification/src/lean.rs:4218").
note $expand_fills :: doc("rust crates/verification/src/lean.rs:4218-4246 lean::expand_fills [rules: loop-as-recursion] [loops: L4220 for carries out: str; exits exhausted, continue | L4229 for (nested 1) carries out: str; exits exhausted] -- Each `fill <t> <p> [type <ty>] <n> <tokens..>` line as `n` quiet create lines (`~op ..`) and a `filled` line (the model's `expandFills`).").

def $fallback_field :: arrow(adt(strata.types.ObjectTypeId, []), [], arrow(u64, [], adt(strata.types.FieldDef, []))).
$fallback_field(Object, N) := hole(adt(strata.types.FieldDef, []), "crates/verification/src/lean.rs:1215").
note $fallback_field :: doc("rust crates/verification/src/lean.rs:1215-1228 lean::fallback_field -- The definition a `require` or `unique` line falls back to when the tenant does not have the field: an optional boolean field, which the line then makes required or unique. This is the model `plainField`, the definition `setRequired` and `setUnique` give a field their object type lacks.").

def $field_def :: arrow(u64, [], arrow(bool, [], adt(strata.types.FieldDef, []))).
$field_def(N, Required) := hole(adt(strata.types.FieldDef, []), "crates/verification/src/lean.rs:475").
note $field_def :: doc("rust crates/verification/src/lean.rs:475-489 lean::field_def").

def $field_id :: arrow(u64, [], adt(strata.types.FieldId, [])).
$field_id(N) := hole(adt(strata.types.FieldId, []), "crates/verification/src/lean.rs:377").
note $field_id :: doc("rust crates/verification/src/lean.rs:377-379 lean::field_id -- Field `n` of the fixture. The kernel checks a record's fields in the order of their ids, which are strings; the model checks them by number. Two-digit ids (`f04`, `f10`) make the two orders the same, so the fixture does not invent a check-order difference the kernel does not have.").

def $field_number :: arrow(adt(strata.types.FieldId, []), [], u64).
$field_number(Field) := hole(u64, "crates/verification/src/lean.rs:382").
note $field_number :: doc("rust crates/verification/src/lean.rs:382-386 lean::field_number -- The number of a fixture field (`f10` is 10).").

def $field_tokens :: arrow(adt(strata.verification.lean.Lcg, []), [], tuple(str, adt(strata.verification.lean.Lcg, []))).
$field_tokens(Rng) := hole(tuple(str, adt(strata.verification.lean.Lcg, [])), "crates/verification/src/lean.rs:169").
note $field_tokens :: doc("rust crates/verification/src/lean.rs:169-186 lean::field_tokens [rules: loop-as-recursion, mut-threading] [loops: L171 for carries tokens: ?; exits exhausted]").

def $field_type :: arrow(u64, [], adt(strata.types.FieldType, [])).
$field_type(N) := hole(adt(strata.types.FieldType, []), "crates/verification/src/lean.rs:388").
note $field_type :: doc("rust crates/verification/src/lean.rs:388-416 lean::field_type").

def $fill_token :: arrow(i64, [], arrow(str, [], str)).
$fill_token(I, Token) := hole(str, "crates/verification/src/lean.rs:4201").
note $fill_token :: doc("rust crates/verification/src/lean.rs:4201-4214 lean::fill_token -- A fill token for record `i`: `f=seq:<start>:<step>` is the integer `start + step * i` (the model's `fillToken`).").

def $fired_text :: arrow(option(map(adt(strata.types.WorkflowId, []), str)), [], str).
$fired_text(Fired) := hole(str, "crates/verification/src/lean.rs:3987").
note $fired_text :: doc("rust crates/verification/src/lean.rs:3987-3996 lean::fired_text -- The workflow transitions an update fired, sorted by workflow id, as `<workflow>:<transition>` entries joined by commas; `-` for none.").

def $fixture_automation :: arrow(u64, [], arrow(u64, [], arrow(array(u64), [], arrow(option(adt(strata.types.Expr, [])), [], arrow(option(adt(strata.types.AutomationState, [])), [], adt(strata.types.AutomationDef, [])))))).
$fixture_automation(N, Owner, Roles, RunKey, State) := hole(adt(strata.types.AutomationDef, []), "crates/verification/src/lean.rs:2134").
note $fixture_automation :: doc("rust crates/verification/src/lean.rs:2134-2165 lean::fixture_automation -- Automation `n` of the fixture (slice 15): the id `w<n>`, one step that ends, run as the roles given by number, defined by the owner, with the run key and the state given.").

def $fixture_automation_changes :: arrow(u64, [], array(adt(strata.types.SchemaChange, []))).
$fixture_automation_changes(Owner) := hole(array(adt(strata.types.SchemaChange, [])), "crates/verification/src/lean.rs:2191").
note $fixture_automation_changes :: doc("rust crates/verification/src/lean.rs:2191-2218 lean::fixture_automation_changes -- The automations of the fixture (slice 15), as the model's `fixtureAutomations` lists them: `1` runs as the writers, `2` as the editors with the run key `param.seq`, `3` as the editors with the run key `param.transition` (the kernel checks run keys against event parameters only, and refuses `public` as a run-as), and `4` as the writers in the draft state.").

def $fixture_fields :: arrow(adt(strata.types.ObjectTypeId, []), [], array(u64)).
$fixture_fields(Object) := hole(array(u64), "crates/verification/src/lean.rs:360").
note $fixture_fields :: doc("rust crates/verification/src/lean.rs:360-372 lean::fixture_fields -- The fields an `update` line names for an object type, as the model's `fieldsOf` lists them.").

def $fixture_ledger_decls :: arrow(unit, [], adt(strata.types.LedgerDeclarations, [])).
$fixture_ledger_decls(Unit) := hole(adt(strata.types.LedgerDeclarations, []), "crates/verification/src/lean.rs:1901").
note $fixture_ledger_decls :: doc("rust crates/verification/src/lean.rs:1901-1950 lean::fixture_ledger_decls -- The fixture's ledger declarations (slice 13; the model's `fixtureLedgerDecls`): units `1` and `2` without an expiry, unit `3` expiring monthly after two periods, pool `1`, a cap of 1000 on unit `1` and a floor of zero on unit `2`, and no account limit.").

def $fixture_operations :: arrow(unit, [], array(adt(strata.types.SchemaChange, []))).
$fixture_operations(Unit) := hole(array(adt(strata.types.SchemaChange, [])), "crates/verification/src/lean.rs:1988").
note $fixture_operations :: doc("rust crates/verification/src/lean.rs:1988-2105 lean::fixture_operations -- The fixture's operations (slice 14; the model's `fixtureOperations`): `note` creates an item from its text, `note_count` does so under a condition on an optional count, `retag` and `drop` update and delete the item they are about (an editor only, not every signed-in person), and `grant` and `note_grant` post to unit `1` for the invoker, the latter after creating an item. Defined in the fixture batch that defines the settings, so they raise neither the revision nor the event sequence.").

def $fixture_queries :: arrow(unit, [], array(adt(strata.types.SchemaChange, []))).
$fixture_queries(Unit) := hole(array(adt(strata.types.SchemaChange, [])), "crates/verification/src/lean.rs:572").
note $fixture_queries :: doc("rust crates/verification/src/lean.rs:572-852 lean::fixture_queries -- The named queries of the fixture (the model's `fixtureQueries`), declared in tenants `t1` and `t2`. Each is one the kernel plans as a scan: it orders, and either has no filter or orders by more than one key. `items_not_elm` declares a parameter `tag` that its filter does not read.").

def $fixture_query :: arrow(str, [], option(adt(strata.types.QueryDef, []))).
$fixture_query(Name) := hole(option(adt(strata.types.QueryDef, [])), "crates/verification/src/lean.rs:1259").
note $fixture_query :: doc("rust crates/verification/src/lean.rs:1259-1272 lean::fixture_query -- The fixture's definition of a named query (tenant 1's).").

def $fixture_settings :: arrow(unit, [], array(adt(strata.types.SchemaChange, []))).
$fixture_settings(Unit) := hole(array(adt(strata.types.SchemaChange, [])), "crates/verification/src/lean.rs:858").
note $fixture_settings :: doc("rust crates/verification/src/lean.rs:858-928 lean::fixture_settings -- The setting definitions of the fixture (slice 12, the model's `fixtureSettings`): `notify` (a flag, opened at the tenant and the person), `density` (a whole number from 0 to 9, opened at the tenant, the team and the person), `label` (text, opened at the team and the person), `banner` (text, opened at the tenant and the person, locked at the tenant) and `mode` (text from the closed set `plain` and `bold`, opened at the tenant and the team).").

def $fixture_trigger :: arrow(u64, [], arrow(adt(strata.types.TriggerEvent, []), [], arrow(option(adt(strata.types.Expr, [])), [], arrow(u64, [], arrow(option(bool), [], arrow(u64, [], adt(strata.types.TriggerDef, []))))))).
$fixture_trigger(N, On, Condition, Automation, Paused, Owner) := hole(adt(strata.types.TriggerDef, []), "crates/verification/src/lean.rs:2168").
note $fixture_trigger :: doc("rust crates/verification/src/lean.rs:2168-2185 lean::fixture_trigger -- Trigger `n` of the fixture (slice 15), starting automation `automation` and defined by the owner.").

def $fixture_trigger_changes :: arrow(u64, [], arrow(adt(strata.types.TenantId, []), [], array(adt(strata.types.SchemaChange, [])))).
$fixture_trigger_changes(Owner, Tenant) := hole(array(adt(strata.types.SchemaChange, [])), "crates/verification/src/lean.rs:2223").
note $fixture_trigger_changes :: doc("rust crates/verification/src/lean.rs:2223-2321 lean::fixture_trigger_changes -- The triggers of the fixture (slice 15), as the model's `fixtureTriggers` lists them. Triggers 9 and 10 (slice 16) fire on the entry and the exit of segment 1 of `tenant`; the kernel does not check the segment reference of a trigger, so the segment may be defined after the schema batch.").

def $fixture_world :: arrow(bool, [], tuple(adt(strata.kernel.world.World, []), array(tuple(adt(strata.types.Context, []), adt(strata.types.Intent, []))))).
$fixture_world(Extras) := hole(tuple(adt(strata.kernel.world.World, []), array(tuple(adt(strata.types.Context, []), adt(strata.types.Intent, [])))), "crates/verification/src/lean.rs:2393").
note $fixture_world :: doc("rust crates/verification/src/lean.rs:2393-2667 lean::fixture_world [rules: loop-as-recursion] [loops: L2397 for carries world: ?; exits exhausted | L2648 for (nested 1) carries world: ?; exits exhausted] -- The fixture world, and the intents that install it. Without `extras` it holds no settings, operations, automations, triggers or ledger, so that a store can install it from the intents alone (with extras the ledger is set on the schema directly, which no intent does).").

def $hand_written :: arrow(str, [], str).
$hand_written(File) := hole(str, "crates/verification/src/lean.rs:5287").
note $hand_written :: doc("rust crates/verification/src/lean.rs:5287-5292 lean::hand_written -- The hand-written scenarios of a committed fixture file: everything from its first scenario named `h-...`. The generator writes the scenarios before them.").

def $initial_membership :: arrow(unit, [], array(array(str))).
$initial_membership(Unit) := hole(array(array(str)), "crates/verification/src/lean.rs:3595").
note $initial_membership :: doc("rust crates/verification/src/lean.rs:3595-3604 lean::initial_membership -- The membership lines of the fixture's own tenants (`1` and `2`), which a tenant's state prints its membership against.").

def $initial_segments :: arrow(adt(strata.kernel.world.World, []), [], map(adt(strata.types.TenantId, []), adt(strata.kernel.segments.SegmentTables, []))).
$initial_segments(World) := hole(map(adt(strata.types.TenantId, []), adt(strata.kernel.segments.SegmentTables, [])), "crates/verification/src/lean.rs:2987").
note $initial_segments :: doc("rust crates/verification/src/lean.rs:2987-3030 lean::initial_segments [rules: loop-as-recursion] [loops: L2989 for carries tables: map(adt(strata.types.TenantId, []), adt(strata.kernel.segments.SegmentTables, [])); exits exhausted] -- The segment tables of the fixture tenants (slice 16): segment 1, `high scorers`, defined by the owner after the schema batches with the kernel's `define`, its write applied without the batches (the model has none). It adds no event, and the tenant's revision, event sequence and schema version stay the fixture's.").

def $initial_world :: arrow(unit, [], adt(strata.kernel.world.World, [])).
$initial_world(Unit) := hole(adt(strata.kernel.world.World, []), "crates/verification/src/lean.rs:2386").
note $initial_world :: doc("rust crates/verification/src/lean.rs:2386-2388 lean::initial_world -- The kernel world that corresponds to the model's `initialWorld`.").

def $item :: arrow(unit, [], adt(strata.types.ObjectTypeId, [])).
$item(Unit) := hole(adt(strata.types.ObjectTypeId, []), "crates/verification/src/lean.rs:309").
note $item :: doc("rust crates/verification/src/lean.rs:309-311 lean::item").

def $item_constraints :: arrow(unit, [], array(adt(strata.types.SchemaChange, []))).
$item_constraints(Unit) := hole(array(adt(strata.types.SchemaChange, [])), "crates/verification/src/lean.rs:430").
note $item_constraints :: doc("rust crates/verification/src/lean.rs:430-455 lean::item_constraints -- The constraints of the item type, in id order (the model's `itemConstraints`): field `2` is absent or not negative, and field `1` is not the name `forbidden`.").

def $item_default :: arrow(u64, [], option(adt(strata.types.Expr, []))).
$item_default(N) := hole(option(adt(strata.types.Expr, [])), "crates/verification/src/lean.rs:420").
note $item_default :: doc("rust crates/verification/src/lean.rs:420-426 lean::item_default -- The default of a field of an item, as the model's `Main.lean` gives it: field `6` the constant `7`, field `9` the principal (an expression).").

def $item_read :: arrow(u64, [], option(adt(strata.types.Expr, []))).
$item_read(N) := hole(option(adt(strata.types.Expr, [])), "crates/verification/src/lean.rs:536").
note $item_read :: doc("rust crates/verification/src/lean.rs:536-544 lean::item_read -- The read rule of field `n` of an item (the model's `fixtureReadRules`): field `10` is shown only when the boolean field `3` is `true`.").

def $kernel_output :: arrow(str, [], str).
$kernel_output(Scenarios) := hole(str, "crates/verification/src/lean.rs:4601").
note $kernel_output :: doc("rust crates/verification/src/lean.rs:4601-4967 lean::kernel_output [rules: loop-as-recursion] [loops: L4615 for carries filled: u64, out: ?, quiet_from: option(int), world: ?, tables: ?, last_next: option(adt(strata.types.PageCursor, [])), at: ?; exits exhausted, continue] -- Run a scenario file through the Rust kernel and print what the Lean program prints.").

def $ledger_lines :: arrow(u64, [], arrow(adt(strata.types.TenantState, []), [], array(str))).
$ledger_lines(N, Tenant) := hole(array(str), "crates/verification/src/lean.rs:3830").
note $ledger_lines :: doc("rust crates/verification/src/lean.rs:3830-3882 lean::ledger_lines [rules: loop-as-recursion] [loops: L3837 for carries out: array(str); exits exhausted | L3858 for (nested 1) carries out: array(str); exits exhausted] -- The ledger of a tenant (slice 13), printed only while it has an account: each account's header in `accountBefore` order, then the entries of each account in sequence order (the model's `ledgerLines`).").

def $ledger_owner_text :: arrow(adt(strata.types.LedgerOwner, []), [], str).
$ledger_owner_text(Principal(Principal)) := hole(str, "crates/verification/src/lean.rs:1685 Principal").
$ledger_owner_text(Pool(Pool)) := hole(str, "crates/verification/src/lean.rs:1686 Pool").
note $ledger_owner_text :: doc("rust crates/verification/src/lean.rs:1683-1688 lean::ledger_owner_text -- A ledger owner as the printed forms name it: a person's number, or `pool<n>` (the model's `showOwner`).").

def $ledger_pool :: arrow(u64, [], adt(strata.types.LedgerPoolName, [])).
$ledger_pool(N) := hole(adt(strata.types.LedgerPoolName, []), "crates/verification/src/lean.rs:1650").
note $ledger_pool :: doc("rust crates/verification/src/lean.rs:1650-1652 lean::ledger_pool -- The kernel's name of pool `n`: `pool<n>`, which starts with a letter (the `ledger-pool-name` pattern).").

def $ledger_read_lines :: arrow(adt(strata.types.Result, [adt(strata.types.LedgerBalance, []), adt(strata.types.DomainError, [])]), [], array(str)).
$ledger_read_lines(Ok(Value)) := hole(array(str), "crates/verification/src/lean.rs:1890 Ok").
$ledger_read_lines(Err(Error)) := hole(array(str), "crates/verification/src/lean.rs:1889 Err").
note $ledger_read_lines :: doc("rust crates/verification/src/lean.rs:1887-1896 lean::ledger_read_lines -- The lines a ledger balance read prints (the model's `showLedgerRead`): `err <kind>`, or `ok`, the balance and the sequence number.").

def $ledger_scope :: arrow(str, [], option(adt(strata.types.LedgerScope, []))).
$ledger_scope(Text) := hole(option(adt(strata.types.LedgerScope, [])), "crates/verification/src/lean.rs:1700").
note $ledger_scope :: doc("rust crates/verification/src/lean.rs:1700-1702 lean::ledger_scope -- The scope a request names: none when the scenario names none (the kernel's `scope_text` reads it as empty).").

def $ledger_text :: arrow(str, [], str).
$ledger_text(Text) := hole(str, "crates/verification/src/lean.rs:1691").
note $ledger_text :: doc("rust crates/verification/src/lean.rs:1691-1697 lean::ledger_text -- A scope or a reason as the printed forms name it: `-` when it is empty.").

def $ledger_unit :: arrow(u64, [], adt(strata.types.LedgerUnit, [])).
$ledger_unit(N) := hole(adt(strata.types.LedgerUnit, []), "crates/verification/src/lean.rs:1645").
note $ledger_unit :: doc("rust crates/verification/src/lean.rs:1645-1647 lean::ledger_unit -- The kernel's name of ledger unit `n`. A unit name starts with a letter (the `ledger-unit` pattern), so the scenario's number is written after a `u`; the names are internal, and every printed line uses the number.").

def $member_text :: arrow(adt(strata.types.PrincipalId, []), [], str).
$member_text(Principal) := hole(str, "crates/verification/src/lean.rs:3933").
note $member_text :: doc("rust crates/verification/src/lean.rs:3933-3938 lean::member_text -- The member of a `member-changed` event: a user's number, or `team:<team number>` for the change of a team's own roles (the kernel names a team's principal `team:<team id>`, and its id is `team<n>`).").

def $membership_lines :: arrow(u64, [], arrow(adt(strata.types.TenantState, []), [], array(str))).
$membership_lines(N, Tenant) := hole(array(str), "crates/verification/src/lean.rs:3514").
note $membership_lines :: doc("rust crates/verification/src/lean.rs:3514-3591 lean::membership_lines -- The membership of a tenant, one line each: its roles, its members, its teams and its invitations, sorted by number, lists sorted (the model's `membershipLines`).").

def $nat_token :: arrow(str, [], option(u64)).
$nat_token(Token) := hole(option(u64), "crates/verification/src/lean.rs:4192").
note $nat_token :: doc("rust crates/verification/src/lean.rs:4192-4197 lean::nat_token -- A count as the model's `String.toNat?` reads it: digits only.").

def $numbered_segment_ids :: arrow(adt(strata.types.TenantId, []), [], array(adt(strata.types.SegmentId, []))).
$numbered_segment_ids(Tenant) := hole(array(adt(strata.types.SegmentId, [])), "crates/verification/src/lean.rs:2335").
note $numbered_segment_ids :: doc("rust crates/verification/src/lean.rs:2335-2349 lean::numbered_segment_ids -- The ids of segments `1..=SEGMENT_NUMBERS` of a tenant. Number `n` takes the first of the keys `harness-seg-<n>-<k>` (`k` from zero) whose derived id lies in the `n`th slice of the id space, so the ids rise with the numbers, and the kernel's order of the segments by id is the model's by number.").

def $object_number :: arrow(adt(strata.types.ObjectTypeId, []), [], u64).
$object_number(Object) := hole(u64, "crates/verification/src/lean.rs:3886").
note $object_number :: doc("rust crates/verification/src/lean.rs:3886-3897 lean::object_number -- The object type as the scenario format numbers it: `item` is `1`, `part` is `2`, `ticket` is `4`, and `type<n>` is `n`.").

def $object_of :: arrow(u64, [], adt(strata.types.ObjectTypeId, [])).
$object_of(Ty) := hole(adt(strata.types.ObjectTypeId, []), "crates/verification/src/lean.rs:321").
note $object_of :: doc("rust crates/verification/src/lean.rs:321-329 lean::object_of -- The object type an intent names: `1` is `item`, `2` is `part`, and any other number is a type the tenant does not have.").

def $op_outcomes :: arrow(array(str), [], array(array(str))).
$op_outcomes(Output) := hole(array(array(str)), "crates/verification/src/lean.rs:5107").
note $op_outcomes :: doc("rust crates/verification/src/lean.rs:5107-5149 lean::op_outcomes [rules: asref-str-as-str, loop-as-recursion] [loops: L5133 for carries groups: ?, start: option(int); exits exhausted, continue] -- The lines of each operation in one scenario's output (from its `scenario` line, as `chunks` and `outputs_by_scenario` cut it). An operation prints a first line, `ok`, `err <kind>` or `unparsed ..`, and an accepted one may go on with `revision`, `event`, `effect`, `next` and `row` lines. A group is a first line with the lines that follow it up to the next first line; the state lines at the end are not an operation's. The `k`th group is the outcome of the `k`th operation.").

def $operand_text :: arrow(adt(strata.kernel.query_plan.Operand, []), [], str).
$operand_text(Operand) := hole(str, "crates/verification/src/lean.rs:4248").
note $operand_text :: doc("rust crates/verification/src/lean.rs:4248-4255 lean::operand_text").

def $operation_def :: arrow(str, [], arrow(array(adt(strata.types.TenantOperationInput, [])), [], arrow(adt(strata.types.TenantOperationInvokers, []), [], arrow(option(adt(strata.types.TenantOperationSubject, [])), [], arrow(array(adt(strata.types.TenantOperationCondition, [])), [], arrow(array(adt(strata.types.TenantOperationStep, [])), [], adt(strata.types.SchemaChange, []))))))).
$operation_def(Name, Inputs, Invokers, Subject, Conditions, Steps) := hole(adt(strata.types.SchemaChange, []), "crates/verification/src/lean.rs:1963").
note $operation_def :: doc("rust crates/verification/src/lean.rs:1963-1981 lean::operation_def -- A fixture operation: its id and label are `name`, with no agent policy.").

def $operation_input :: arrow(str, [], arrow(adt(strata.types.FieldType, []), [], arrow(bool, [], adt(strata.types.TenantOperationInput, [])))).
$operation_input(Name, Ty, Required) := hole(adt(strata.types.TenantOperationInput, []), "crates/verification/src/lean.rs:1953").
note $operation_input :: doc("rust crates/verification/src/lean.rs:1953-1960 lean::operation_input -- One input of a fixture operation, with no label.").

def $outcome_lines :: arrow(str, [], str).
$outcome_lines(Output) := hole(str, "crates/verification/src/lean.rs:4094").
note $outcome_lines :: doc("rust crates/verification/src/lean.rs:4094-4107 lean::outcome_lines -- The lines of an output that are not the revision, event and effect lines of an accepted step. The committed `expected.txt` holds only these outcome lines.").

def $parse_aggregate :: arrow(array(str), [], option(adt(strata.types.AggregateRequest, []))).
$parse_aggregate(Tokens) := hole(option(adt(strata.types.AggregateRequest, [])), "crates/verification/src/lean.rs:4407").
note $parse_aggregate :: doc("rust crates/verification/src/lean.rs:4407-4430 lean::parse_aggregate [rules: loop-as-recursion] [loops: L4413 for carries filter: ?, params: ?; exits exhausted, ?] -- The request an aggregate line asks, after its tenant and principal: `<query> <aggregate> [filter.<n>=<v> ..] [<param>=<v> ..]` (the model's `parseAggregate`). `filter.<n>` filters on field `n`; any other `k=v` is a parameter.").

def $parse_audit :: arrow(str, [], array(adt(strata.verification.lean.Checked, []))).
$parse_audit(Output) := hole(array(adt(strata.verification.lean.Checked, [])), "crates/verification/src/lean.rs:5072").
note $parse_audit :: doc("rust crates/verification/src/lean.rs:5072-5100 lean::parse_audit -- Parse the output of `lake env lean Audit.lean`: its `AXIOMS {\"name\", \"axioms\"}` line for every theorem of a Strata module.").

def $parse_cursor :: arrow(str, [], option(adt(strata.types.PageCursor, []))).
$parse_cursor(Token) := hole(option(adt(strata.types.PageCursor, [])), "crates/verification/src/lean.rs:4140").
note $parse_cursor :: doc("rust crates/verification/src/lean.rs:4140-4153 lean::parse_cursor -- A cursor token: `o<n>` is an offset, `a<id>` a position after a record, `p<id>@<value>` a position in an index order (the model's `parseCursor`).").

def $parse_elem :: arrow(str, [], adt(strata.types.Value, [])).
$parse_elem(Token) := hole(adt(strata.types.Value, []), "crates/verification/src/lean.rs:3395").
note $parse_elem :: doc("rust crates/verification/src/lean.rs:3395-3408 lean::parse_elem -- A scalar, reference or `n`: the element of a list, or a whole value. Garbage reads as `null`, which the generator never writes.").

def $parse_field_type :: arrow(str, [], option(adt(strata.types.FieldType, []))).
$parse_field_type(Token) := hole(option(adt(strata.types.FieldType, [])), "crates/verification/src/lean.rs:1232").
note $parse_field_type :: doc("rust crates/verification/src/lean.rs:1232-1256 lean::parse_field_type -- A field type token of a `schema` line: `int`, `str`, `bool`, `ref:<type>:r` (a reference that restricts the delete of its target), `ref:<type>:s` (one cleared when its target is deleted) and `list:<type>` (the model `parseTy`).").

def $parse_fields :: arrow(array(str), [], map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))).
$parse_fields(Tokens) := hole(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), "crates/verification/src/lean.rs:3429").
note $parse_fields :: doc("rust crates/verification/src/lean.rs:3429-3440 lean::parse_fields").

def $parse_ids :: arrow(str, [], option(array(adt(strata.types.RecordId, [])))).
$parse_ids(Token) := hole(option(array(adt(strata.types.RecordId, []))), "crates/verification/src/lean.rs:4128").
note $parse_ids :: doc("rust crates/verification/src/lean.rs:4128-4136 lean::parse_ids -- A token of record ids: `n`, or `a-b` for every id from `a` to `b` (the model's `parseIds`).").

def $parse_invoke_op :: arrow(array(str), [], option(tuple(i64, adt(strata.types.Intent, [])))).
$parse_invoke_op(Tokens) := hole(option(tuple(i64, adt(strata.types.Intent, []))), "crates/verification/src/lean.rs:1832").
note $parse_invoke_op :: doc("rust crates/verification/src/lean.rs:1832-1861 lean::parse_invoke_op [rules: loop-as-recursion] [loops: L1840 for carries inputs: map(str, adt(strata.types.Value, [])); exits exhausted, continue, return] -- An invocation of an operation and its time: `invoke @<now> <operation> [key=<k>] [<input>=<value> ..]` (slice 14; the model's `parseInvoke`). The time becomes the context's `now`; `key=<k>` is the idempotency key of the intent (the first one written, empty when there is none), and every other token is an input, read as a field value. A token that is not `<name>=<value>` does not parse.").

def $parse_ledger_now :: arrow(str, [], option(i64)).
$parse_ledger_now(Token) := hole(option(i64), "crates/verification/src/lean.rs:1751").
note $parse_ledger_now :: doc("rust crates/verification/src/lean.rs:1751-1753 lean::parse_ledger_now -- The time of a ledger intent, `@<now>` (the model's `parseNowInt`).").

def $parse_ledger_op :: arrow(array(str), [], option(tuple(i64, adt(strata.types.Intent, [])))).
$parse_ledger_op(Tokens) := hole(option(tuple(i64, adt(strata.types.Intent, []))), "crates/verification/src/lean.rs:1778").
note $parse_ledger_op :: doc("rust crates/verification/src/lean.rs:1778-1826 lean::parse_ledger_op -- A ledger intent and its time: `ledger post @<now> <posting> [; <posting>]*`, `ledger expire @<now> <unit> <cutoff>` or `ledger tx @<now> op=<operation> key=<key> [reason=<reason>] <leg> [; <leg>]*` (slice 13; the model's `parseLedgerOp`). The time becomes the context's `now`.").

def $parse_ledger_owner :: arrow(str, [], option(adt(strata.types.LedgerOwner, []))).
$parse_ledger_owner(Token) := hole(option(adt(strata.types.LedgerOwner, [])), "crates/verification/src/lean.rs:1671").
note $parse_ledger_owner :: doc("rust crates/verification/src/lean.rs:1671-1680 lean::parse_ledger_owner -- A ledger owner as the scenario names it: a person's number, or `pool<n>` (the model's `parseOwner`).").

def $parse_ledger_read :: arrow(array(str), [], option(tuple(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerOwner, []), str, bool))).
$parse_ledger_read(Tokens) := hole(option(tuple(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerOwner, []), str, bool)), "crates/verification/src/lean.rs:1865").
note $parse_ledger_read :: doc("rust crates/verification/src/lean.rs:1865-1883 lean::parse_ledger_read [rules: loop-as-recursion] [loops: L1873 for carries scope: str, own: bool; exits exhausted, return] -- A ledger balance read after `read <t> <p>`: `ledger <unit> <owner> [scope=<s>] [own]` (slice 13; the model's `parseLedgerRead`). Returns the unit, the owner, the scope and whether the read is one's own.").

def $parse_leg :: arrow(array(str), [], option(adt(strata.types.LedgerLeg, []))).
$parse_leg(Tokens) := hole(option(adt(strata.types.LedgerLeg, [])), "crates/verification/src/lean.rs:1756").
note $parse_leg :: doc("rust crates/verification/src/lean.rs:1756-1773 lean::parse_leg [rules: loop-as-recursion] [loops: L1764 for carries scope: str; exits exhausted, ?] -- One leg of a `tx` line: `<unit> <owner> <amount> [scope=<s>]` (slice 13; the model's `parseLeg`).").

def $parse_member_op :: arrow(array(str), [], arrow(adt(strata.types.Context, []), [], tuple(option(adt(strata.types.Intent, [])), adt(strata.types.Context, [])))).
$parse_member_op(Rest, Ctx) := hole(tuple(option(adt(strata.types.Intent, [])), adt(strata.types.Context, [])), "crates/verification/src/lean.rs:1475").
note $parse_member_op :: doc("rust crates/verification/src/lean.rs:1475-1536 lean::parse_member_op [rules: mut-threading] -- A membership or creation line of the scenario format (slice 7), or `None` for a line it cannot read. The two that carry the time and the verified address of the request set them in `ctx`.").

def $parse_now :: arrow(str, [], option(adt(strata.types.Timestamp, []))).
$parse_now(Token) := hole(option(adt(strata.types.Timestamp, [])), "crates/verification/src/lean.rs:1466").
note $parse_now :: doc("rust crates/verification/src/lean.rs:1466-1471 lean::parse_now -- The time of a request: `@<milliseconds>`.").

def $parse_posting :: arrow(array(str), [], option(adt(strata.types.LedgerPostingRequest, []))).
$parse_posting(Tokens) := hole(option(adt(strata.types.LedgerPostingRequest, [])), "crates/verification/src/lean.rs:1706").
note $parse_posting :: doc("rust crates/verification/src/lean.rs:1706-1739 lean::parse_posting [rules: loop-as-recursion] [loops: L1717 for carries key: option(str), reason: str, corrects: option(u64), scope: str; exits exhausted, return] -- A posting's tokens: `<unit> <owner> <amount> key=<k> [reason=<r>] [corrects=<n>] [scope=<s>]` (slice 13; the model's `parsePosting`). A `corrects=` that is not a number leaves the posting uncorrected, as the model does.").

def $parse_postings :: arrow(array(str), [], option(array(adt(strata.types.LedgerPostingRequest, [])))).
$parse_postings(Tokens) := hole(option(array(adt(strata.types.LedgerPostingRequest, []))), "crates/verification/src/lean.rs:1743").
note $parse_postings :: doc("rust crates/verification/src/lean.rs:1743-1748 lean::parse_postings -- The postings of a `post` line, split on the `;` token (the model's `splitPostings`): an empty group is a refusal to parse, as the model's is.").

def $parse_principal :: arrow(str, [], adt(strata.types.Principal, [])).
$parse_principal(Token) := hole(adt(strata.types.Principal, []), "crates/verification/src/lean.rs:1635").
note $parse_principal :: doc("rust crates/verification/src/lean.rs:1635-1641 lean::parse_principal").

def $parse_read :: arrow(array(str), [], option(adt(strata.types.ReadRequest, []))).
$parse_read(Tokens) := hole(option(adt(strata.types.ReadRequest, [])), "crates/verification/src/lean.rs:4326").
note $parse_read :: doc("rust crates/verification/src/lean.rs:4326-4361 lean::parse_read [rules: loop-as-recursion] [loops: L4330 for carries all: ?; exits exhausted, ? | L4342 for carries page_size: ?, cursor: ?, params: ?; exits exhausted, ?] -- The request a read line asks, after its tenant and principal: `records <type> <ids..>` or `query <name> [k=v ..] [page=<n>] [cursor=<c>]` (the model's `parseRead`).").

def $parse_roles :: arrow(str, [], option(set(adt(strata.types.RoleId, [])))).
$parse_roles(Token) := hole(option(set(adt(strata.types.RoleId, []))), "crates/verification/src/lean.rs:1455").
note $parse_roles :: doc("rust crates/verification/src/lean.rs:1455-1463 lean::parse_roles -- The roles of an invitation as the scenario format writes them: numbers separated by commas, or `-` for none.").

def $parse_schema_change :: arrow(array(str), [], option(adt(strata.types.SchemaChange, []))).
$parse_schema_change(Tokens) := hole(option(adt(strata.types.SchemaChange, [])), "crates/verification/src/lean.rs:1292").
note $parse_schema_change :: doc("rust crates/verification/src/lean.rs:1292-1352 lean::parse_schema_change [rules: loop-as-recursion] [loops: L1308 for carries def: ?; exits exhausted, ?] -- One change of a `schema` line, as the model `parseChange` reads it: `define-field <type> <field> <ty> [required] [unique] [default=<v>]`, `remove-field <type> <field>`, `define-type <type>`, `remove-type <type> [delete]`. Store differential only: `remove-query <name>`, and `define-query <name>` of a fixture query or `q_mine_agg`.").

def $parse_schema_op :: arrow(array(str), [], option(adt(strata.types.Intent, []))).
$parse_schema_op(Tokens) := hole(option(adt(strata.types.Intent, [])), "crates/verification/src/lean.rs:1356").
note $parse_schema_op :: doc("rust crates/verification/src/lean.rs:1356-1375 lean::parse_schema_op -- A `schema` line, as the model `parseSchemaOp` reads it: `schema [v=<n>] [strict|lax] <change> ; <change> ..` (strict unless it says `lax`), the changes separated by `;`.").

def $parse_search :: arrow(array(str), [], option(adt(strata.kernel.search.SearchRequest, []))).
$parse_search(Tokens) := hole(option(adt(strata.kernel.search.SearchRequest, [])), "crates/verification/src/lean.rs:4383").
note $parse_search :: doc("rust crates/verification/src/lean.rs:4383-4402 lean::parse_search -- The request a search line asks, after its tenant and principal: `<type|*> <words..> [page=<n>]` (the model's `parseSearch`). The words are the tokens before a last `page=` token, joined by spaces.").

def $parse_segment_expr :: arrow(array(str), [], option(tuple(adt(strata.types.Expr, []), array(str)))).
$parse_segment_expr(Tokens) := hole(option(tuple(adt(strata.types.Expr, []), array(str))), "crates/verification/src/lean.rs:3067").
note $parse_segment_expr :: doc("rust crates/verification/src/lean.rs:3067-3113 lean::parse_segment_expr -- A segment expression in prefix form and the tokens after it (the model's `parseSegExpr`): `f<n>` reads field `n` of the record, `o<n>` and `w<n>` of the old and the new record, `c` is the creator, `prin` the principal, `p:<name>` a parameter, a literal is a value token; `eq ne lt le gt ge and or` take two operands, `not isnull` one.").

def $parse_segment_op :: arrow(array(str), [], option(adt(strata.verification.lean.SegmentOp, []))).
$parse_segment_op(Tokens) := hole(option(adt(strata.verification.lean.SegmentOp, [])), "crates/verification/src/lean.rs:3118").
note $parse_segment_op :: doc("rust crates/verification/src/lean.rs:3118-3143 lean::parse_segment_op -- A segment intent, as the model's `parseSegOp` reads what follows `op <t> <p> [hop=<n>]`: `segment define <n> <name> <type> <principal field> <refresh|-> <expression>` (a name's spaces are `_`), `segment remove <n>` or `segment rebuild <n>`.").

def $parse_setting_level :: arrow(str, [], option(adt(strata.types.SettingLevel, []))).
$parse_setting_level(Token) := hole(option(adt(strata.types.SettingLevel, [])), "crates/verification/src/lean.rs:1541").
note $parse_setting_level :: doc("rust crates/verification/src/lean.rs:1541-1549 lean::parse_setting_level -- A principal token of the scenario format: a number is that user, `system` the system and `anon` an anonymous caller. A settings level token (slice 12).").

def $parse_setting_op :: arrow(array(str), [], option(adt(strata.types.Intent, []))).
$parse_setting_op(Tokens) := hole(option(adt(strata.types.Intent, [])), "crates/verification/src/lean.rs:1602").
note $parse_setting_op :: doc("rust crates/verification/src/lean.rs:1602-1633 lean::parse_setting_op -- A setting write (slice 12): `setting <name> <level> [team=<n>] [v=<rev>] <value|remove>`, from the token `setting` on. The team is `team<n>`, the expected revision is zero when no `v=` token is given, and `remove` removes the override (the model's `parseSettingOp`).").

def $parse_setting_value :: arrow(str, [], option(adt(strata.types.Value, []))).
$parse_setting_value(Token) := hole(option(adt(strata.types.Value, [])), "crates/verification/src/lean.rs:1583").
note $parse_setting_value :: doc("rust crates/verification/src/lean.rs:1583-1597 lean::parse_setting_value -- A setting value token, as the model's `parseVal` reads it: a scalar or reference (`setting_elem`), a list `l:` of such elements separated by commas (`l:` alone is the empty list), or `l*<count>:<element>` (the element repeated).").

def $parse_text :: arrow(str, [], option(str)).
$parse_text(Token) := hole(option(str), "crates/verification/src/lean.rs:1430").
note $parse_text :: doc("rust crates/verification/src/lean.rs:1430-1432 lean::parse_text -- A text token of the scenario format: `s:<text>`, `_` for a space.").

def $parse_value :: arrow(str, [], adt(strata.types.Value, [])).
$parse_value(Token) := hole(adt(strata.types.Value, []), "crates/verification/src/lean.rs:3412").
note $parse_value :: doc("rust crates/verification/src/lean.rs:3412-3427 lean::parse_value -- A value: an element, or a list: `l:` and elements separated by commas (`l:` is the empty list), or `l*<count>:<element>`.").

def $part :: arrow(unit, [], adt(strata.types.ObjectTypeId, [])).
$part(Unit) := hole(adt(strata.types.ObjectTypeId, []), "crates/verification/src/lean.rs:315").
note $part :: doc("rust crates/verification/src/lean.rs:315-317 lean::part -- The second object type of the fixture (the model's type `2`). Its references point into items and back.").

def $part_constraints :: arrow(unit, [], array(adt(strata.types.SchemaChange, []))).
$part_constraints(Unit) := hole(array(adt(strata.types.SchemaChange, [])), "crates/verification/src/lean.rs:461").
note $part_constraints :: doc("rust crates/verification/src/lean.rs:461-473 lean::part_constraints -- The constraint of the part type (the model's `partConstraints`, WG-5664): a part names an item (field `1`, or field `2`, a set-null reference, which a delete clears), has a number (field `4`), or was made by `p100` (field `5`, whose default is whether the caller is `p100`). A delete that clears the only reference of a part that has none of the others is refused.").

def $part_default :: arrow(u64, [], option(adt(strata.types.Expr, []))).
$part_default(N) := hole(option(adt(strata.types.Expr, [])), "crates/verification/src/lean.rs:509").
note $part_default :: doc("rust crates/verification/src/lean.rs:509-517 lean::part_default -- The default of a part's field: field `5` is whether the caller is `p100` (the model's `partSchema`).").

def $part_field_def :: arrow(u64, [], adt(strata.types.FieldDef, [])).
$part_field_def(N) := hole(adt(strata.types.FieldDef, []), "crates/verification/src/lean.rs:519").
note $part_field_def :: doc("rust crates/verification/src/lean.rs:519-532 lean::part_field_def").

def $part_field_type :: arrow(u64, [], adt(strata.types.FieldType, [])).
$part_field_type(N) := hole(adt(strata.types.FieldType, []), "crates/verification/src/lean.rs:493").
note $part_field_type :: doc("rust crates/verification/src/lean.rs:493-505 lean::part_field_type -- Field `n` of a part: `1` an item reference that restricts the delete, `2` an item reference that clears (set-null), `3` a list of item references that clear, `4` an integer.").

def $part_read :: arrow(u64, [], option(adt(strata.types.Expr, []))).
$part_read(N) := hole(option(adt(strata.types.Expr, [])), "crates/verification/src/lean.rs:547").
note $part_read :: doc("rust crates/verification/src/lean.rs:547-555 lean::part_read -- The read rule of field `n` of a part: field `4` is shown only to `p100`.").

def $plan_line :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.TenantId, []), [], arrow(str, [], str))).
$plan_line(World, Tenant, Query) := hole(str, "crates/verification/src/lean.rs:4278").
note $plan_line :: doc("rust crates/verification/src/lean.rs:4278-4280 lean::plan_line -- The line `plan <t> <query>` prints: the kernel's plan of the query (the model's `showPlan`).").

def $plan_text :: arrow(option(adt(strata.types.TenantState, [])), [], arrow(str, [], str)).
$plan_text(State, Query) := hole(str, "crates/verification/src/lean.rs:4283").
note $plan_text :: doc("rust crates/verification/src/lean.rs:4283-4322 lean::plan_text -- [`plan_line`] on a tenant's state, `None` when the tenant does not exist.").

def $pool_number :: arrow(adt(strata.types.LedgerPoolName, []), [], u64).
$pool_number(Pool) := hole(u64, "crates/verification/src/lean.rs:1663").
note $pool_number :: doc("rust crates/verification/src/lean.rs:1663-1668 lean::pool_number -- The number of a pool: the inverse of [`ledger_pool`].").

def $principal :: arrow(u64, [], adt(strata.types.Principal, [])).
$principal(N) := hole(adt(strata.types.Principal, []), "crates/verification/src/lean.rs:1391").
note $principal :: doc("rust crates/verification/src/lean.rs:1391-1393 lean::principal").

def $principal_id :: arrow(u64, [], adt(strata.types.PrincipalId, [])).
$principal_id(N) := hole(adt(strata.types.PrincipalId, []), "crates/verification/src/lean.rs:1383").
note $principal_id :: doc("rust crates/verification/src/lean.rs:1383-1389 lean::principal_id -- The principal id of user `n`.").

def $principal_text :: arrow(adt(strata.types.Principal, []), [], str).
$principal_text(System()) := hole(str, "crates/verification/src/lean.rs:3926 System").
$principal_text(Anonymous()) := hole(str, "crates/verification/src/lean.rs:3927 Anonymous").
$principal_text(User(Value)) := hole(str, "crates/verification/src/lean.rs:3925 User").
note $principal_text :: doc("rust crates/verification/src/lean.rs:3923-3929 lean::principal_text -- A principal as the event lines print it: a user's number, `system` or `anon`.").

def $profile :: arrow(unit, [], adt(strata.types.ObjectTypeId, [])).
$profile(Unit) := hole(adt(strata.types.ObjectTypeId, []), "crates/verification/src/lean.rs:334").
note $profile :: doc("rust crates/verification/src/lean.rs:334-336 lean::profile -- The object type of the profiles, the model's type `20` (slice 16): the people a segment groups. The generator never writes a schema change that touches it or its fields, since the model does not check SEG-006 on a schema change (the kernel refuses a change that removes or retypes a field a segment names).").

def $profile_field_def :: arrow(u64, [], adt(strata.types.FieldDef, [])).
$profile_field_def(N) := hole(adt(strata.types.FieldDef, []), "crates/verification/src/lean.rs:340").
note $profile_field_def :: doc("rust crates/verification/src/lean.rs:340-357 lean::profile_field_def -- Field `n` of a profile: `1` a required unique string (the principal field, `p<n>`), `2` an optional integer (the score).").

def $quiet_op :: arrow(str, [], option(str)).
$quiet_op(Line) := hole(option(str), "crates/verification/src/lean.rs:4181").
note $quiet_op :: doc("rust crates/verification/src/lean.rs:4181-4189 lean::quiet_op -- A line whose first token is `~op`: the op line it stands for (the model's quiet path).").

def $read_lines :: arrow(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), [], array(str)).
$read_lines(Ok(Value)) := hole(array(str), "crates/verification/src/lean.rs:4368 Ok").
$read_lines(Err(Error)) := hole(array(str), "crates/verification/src/lean.rs:4367 Err").
note $read_lines :: doc("rust crates/verification/src/lean.rs:4365-4379 lean::read_lines -- The lines a read prints (the model's `showRead`): `err <kind>`, or `ok`, `next <cursor>` (`-` for none) and one `row <id> <record>` line per row.").

def $read_shapes :: arrow(str, [], arrow(array(str), [], array(str))).
$read_shapes(Rendered, Group) := hole(array(str), "crates/verification/src/lean.rs:5155").
note $read_shapes :: doc("rust crates/verification/src/lean.rs:5155-5187 lean::read_shapes [rules: asref-str-as-str] -- The kind of an operation's outcome as the coverage counts it: its first line, and for a read the shape of an answer as well. `rendered` is the operation's own line, `group` its outcome lines. A read is `read-records` or `read-query` (by its fourth word); an answer is counted with rows or without, with a next cursor, and with a cursor asked for.").

def $record_fixture :: arrow(unit, [], array(tuple(adt(strata.types.Context, []), adt(strata.types.Intent, [])))).
$record_fixture(Unit) := hole(array(tuple(adt(strata.types.Context, []), adt(strata.types.Intent, []))), "crates/verification/src/lean.rs:2691").
note $record_fixture :: doc("rust crates/verification/src/lean.rs:2691-2693 lean::record_fixture -- The intents that install the fixture of the record runner: the fixture world without its settings, operations, automations, triggers and ledger.").

def $record_text :: arrow(adt(strata.types.Record, []), [], str).
$record_text(Record) := hole(str, "crates/verification/src/lean.rs:3901").
note $record_text :: doc("rust crates/verification/src/lean.rs:3901-3920 lean::record_text -- A record as the model's `recordBody` prints it: its creator (a user number, or `-`), its version and its fields by number, with the values of `show_value`. Used by the state lines and by the events.").

def $role_id :: arrow(u64, [], adt(strata.types.RoleId, [])).
$role_id(N) := hole(adt(strata.types.RoleId, []), "crates/verification/src/lean.rs:1397").
note $role_id :: doc("rust crates/verification/src/lean.rs:1397-1405 lean::role_id -- The role numbered `n` in the scenario format: `0` owner, `1` public, `2` editor, `3` writer, and any other number a role the tenant does not define.").

def $role_number :: arrow(adt(strata.types.RoleId, []), [], u64).
$role_number(Role) := hole(u64, "crates/verification/src/lean.rs:1408").
note $role_number :: doc("rust crates/verification/src/lean.rs:1408-1418 lean::role_number -- The number of a role: the inverse of [`role_id`].").

def $run_segment_op :: arrow(adt(strata.kernel.world.World, []), [], arrow(map(adt(strata.types.TenantId, []), adt(strata.kernel.segments.SegmentTables, [])), [], arrow(adt(strata.types.Context, []), [], arrow(str, [], arrow(adt(strata.verification.lean.SegmentOp, []), [], tuple(option(array(str)), map(adt(strata.types.TenantId, []), adt(strata.kernel.segments.SegmentTables, [])))))))).
$run_segment_op(World, Tables, Ctx, Tenant, Op) := hole(tuple(option(array(str)), map(adt(strata.types.TenantId, []), adt(strata.kernel.segments.SegmentTables, []))), "crates/verification/src/lean.rs:3332").
note $run_segment_op :: doc("rust crates/verification/src/lean.rs:3332-3391 lean::run_segment_op [rules: mut-threading] -- The lines of a segment intent (slice 16): `err <kind>`, or `ok`, the tenant's revision, the segment events it appended and the effects of the triggers on them. `None` for a segment number the harness has no id for.").

def $scenarios :: arrow(u64, [], arrow(int, [], str)).
$scenarios(Seed, Count) := hole(str, "crates/verification/src/lean.rs:298").
note $scenarios :: doc("rust crates/verification/src/lean.rs:298-300 lean::scenarios [rules: usize-as-int] -- The scenario file both sides run. Deterministic in `seed`.").

def $schema_summary :: arrow(array(adt(strata.types.SchemaChange, [])), [], str).
$schema_summary(Changes) := hole(str, "crates/verification/src/lean.rs:3943").
note $schema_summary :: doc("rust crates/verification/src/lean.rs:3943-3983 lean::schema_summary -- The summary of a `schema-changed` line, from the change list of the intent: each field definition as `field:<object>.<field>` and each composite unique as `unique:<object>:<fields>`, in list order; `-` for none. Other kinds of change are not in the model and are left out.").

def $search_lines :: arrow(adt(strata.types.Result, [adt(strata.kernel.search.SearchResult, []), adt(strata.types.DomainError, [])]), [], array(str)).
$search_lines(Ok(Value)) := hole(array(str), "crates/verification/src/lean.rs:4451 Ok").
$search_lines(Err(Error)) := hole(array(str), "crates/verification/src/lean.rs:4450 Err").
note $search_lines :: doc("rust crates/verification/src/lean.rs:4448-4478 lean::search_lines [rules: loop-as-recursion] [loops: L4461 for carries lines: ?; exits exhausted] -- The lines a search prints (the model's `showSearch`): `err <kind>`, or `ok`, `examined <n>`, `next <type> <id>` (`-` for none) and one `hit <type> <id> matched=<fields> <record>` line per hit, in order.").

def $search_shapes :: arrow(array(str), [], array(str)).
$search_shapes(Group) := hole(array(str), "crates/verification/src/lean.rs:5191").
note $search_shapes :: doc("rust crates/verification/src/lean.rs:5191-5208 lean::search_shapes [rules: asref-str-as-str] -- The shapes of a search answer as the coverage counts them: its first line, and for an accepted search whether it holds hits and whether it names a next cursor.").

def $segment_event_line :: arrow(str, [], arrow(int, [], arrow(adt(strata.kernel.segments.SegmentEvent, []), [], str))).
$segment_event_line(Tenant, Position, Logged) := hole(str, "crates/verification/src/lean.rs:3251").
note $segment_event_line :: doc("rust crates/verification/src/lean.rs:3251-3265 lean::segment_event_line [rules: usize-as-int] -- One entry or exit event of the segment log as the model's `showSegEvent` prints it: the tenant, the position in the log, the segment's number, the person, the direction, the reason, the version, the revision, the hop and the principal.").

def $segment_id :: arrow(adt(strata.types.TenantId, []), [], arrow(u64, [], option(adt(strata.types.SegmentId, [])))).
$segment_id(Tenant, N) := hole(option(adt(strata.types.SegmentId, [])), "crates/verification/src/lean.rs:2372").
note $segment_id :: doc("rust crates/verification/src/lean.rs:2372-2375 lean::segment_id -- The id of segment number `n` of a tenant.").

def $segment_ids :: arrow(adt(strata.types.TenantId, []), [], array(adt(strata.types.SegmentId, []))).
$segment_ids(Tenant) := hole(array(adt(strata.types.SegmentId, [])), "crates/verification/src/lean.rs:2352").
note $segment_ids :: doc("rust crates/verification/src/lean.rs:2352-2369 lean::segment_ids -- The segment ids of tenant `t1`, `t2` or `t3`, by number minus one (empty for another tenant).").

def $segment_literal :: arrow(str, [], option(adt(strata.types.Value, []))).
$segment_literal(Token) := hole(option(adt(strata.types.Value, [])), "crates/verification/src/lean.rs:3047").
note $segment_literal :: doc("rust crates/verification/src/lean.rs:3047-3062 lean::segment_literal -- A literal token of a segment expression: `n`, `i:<int>`, `s:<text>`, `b:1`, `b:0` or `r:<id>` (nothing else).").

def $segment_number :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.SegmentId, []), [], option(u64))).
$segment_number(Tenant, Segment) := hole(option(u64), "crates/verification/src/lean.rs:2378").
note $segment_number :: doc("rust crates/verification/src/lean.rs:2378-2383 lean::segment_number -- The number of a segment id of a tenant: the inverse of [`segment_id`].").

def $segment_rebuild_pass :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.SegmentId, []), [], adt(strata.kernel.segments.SegmentTables, []))))).
$segment_rebuild_pass(World, Tables, Ctx, Segment) := hole(adt(strata.kernel.segments.SegmentTables, []), "crates/verification/src/lean.rs:3219").
note $segment_rebuild_pass :: doc("rust crates/verification/src/lean.rs:3219-3246 lean::segment_rebuild_pass [rules: loop-as-recursion, mut-threading] [loops: L3233 for carries seen: ?, targets: ?; exits exhausted, continue] -- The rebuild of a segment (slice 16, the model's `segRebuildPass`): every subject record of the segment's subject type in record id order, as its person (the first of two records of one person only), decided with the reason `predicate-change`. A segment the tenant does not hold rebuilds nothing.").

def $segment_record_pass :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.types.Context, []), [], arrow(array(adt(strata.types.DomainEvent, [])), [], adt(strata.kernel.segments.SegmentTables, []))))).
$segment_record_pass(World, Tables, Ctx, Events) := hole(adt(strata.kernel.segments.SegmentTables, []), "crates/verification/src/lean.rs:3190").
note $segment_record_pass :: doc("rust crates/verification/src/lean.rs:3190-3214 lean::segment_record_pass [rules: mut-threading] -- The segment decisions after an accepted step (slice 16, the model's `segAfterRecords`): the change plan of its events, the targets (no referenced records, the model has no reference hop), and their decision.").

def $segment_report :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.types.Context, []), [], arrow(str, [], arrow(int, [], tuple(array(str), array(str))))))).
$segment_report(World, Tables, Ctx, Tenant, First) := hole(tuple(array(str), array(str)), "crates/verification/src/lean.rs:3270").
note $segment_report :: doc("rust crates/verification/src/lean.rs:3270-3328 lean::segment_report [rules: loop-as-recursion, usize-as-int] [loops: L3301 for carries effects: ?; exits exhausted, continue | L3306 for (nested 1) carries effects: ?; exits exhausted, continue] -- The lines of the segment events a step appended to the log (from index `first`), and the effect lines of the triggers on them, in the order of the pump (`segment_pump::decide_all`): each event in position order, and for each the triggers that match it in trigger id order.").

def $segment_slot :: arrow(adt(strata.types.SegmentId, []), [], u64).
$segment_slot(Segment) := hole(u64, "crates/verification/src/lean.rs:2327").
note $segment_slot :: doc("rust crates/verification/src/lean.rs:2327-2330 lean::segment_slot -- The slice of the id space a segment number owns: the id's top 64 bits scaled to `0..SEGMENT_NUMBERS`.").

def $set_fixture_ledger :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.TenantId, []), [], adt(strata.kernel.world.World, []))).
$set_fixture_ledger(World, Tenant) := hole(adt(strata.kernel.world.World, []), "crates/verification/src/lean.rs:2109").
note $set_fixture_ledger :: doc("rust crates/verification/src/lean.rs:2109-2116 lean::set_fixture_ledger [rules: mut-threading] -- Declares the fixture ledger on a fixture tenant's schema, directly: no schema event is emitted, so the revision and the event sequence stay the fixture's (slice 13).").

def $setting_elem :: arrow(str, [], option(adt(strata.types.Value, []))).
$setting_elem(Token) := hole(option(adt(strata.types.Value, [])), "crates/verification/src/lean.rs:1554").
note $setting_elem :: doc("rust crates/verification/src/lean.rs:1554-1578 lean::setting_elem -- A scalar or reference token, as the model's `parseElem` reads it: `n`, `i:<int>`, `s:<text>`, `s*<count>:<text>` (the text repeated), `b:1`, `b:0`, `r:<id>`. Anything else is not a value, and the write is then not parsed (an `unparsed` line, as the model prints it).").

def $setting_lines :: arrow(u64, [], arrow(adt(strata.types.TenantState, []), [], array(str))).
$setting_lines(N, Tenant) := hole(array(str), "crates/verification/src/lean.rs:3620").
note $setting_lines :: doc("rust crates/verification/src/lean.rs:3620-3666 lean::setting_lines -- The settings of a tenant that hold an override or a revision (slice 12, the model's `settingLines`): one line per override in key order, then one per setting whose revision is above one, by name (a defined setting has revision one, so a revision line shows a setting that has been written). An override's key is its setting, its level and its subject, where the tenant's subject is the tenant's number `n`. Nothing when there are none, so a tenant without a setting write prints as before.").

def $setting_read_lines :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.Context, []), [], arrow(str, [], array(str)))).
$setting_read_lines(World, Ctx, Name) := hole(array(str), "crates/verification/src/lean.rs:3682").
note $setting_read_lines :: doc("rust crates/verification/src/lean.rs:3682-3709 lean::setting_read_lines -- The lines of a setting read (slice 12, the model's `showSettingRead`): `err <kind>`, or `ok`, the source, the team's number (`-` for none), the value and the setting's revision at the tenant. A tenant that does not exist is `no_tenant`, and a name the kernel does not define is `unknown_object`, as the kernel refuses it.").

def $show_error :: arrow(adt(strata.types.ErrorKind, []), [], str).
$show_error(TenantMismatch()) := hole(str, "crates/verification/src/lean.rs:3508 TenantMismatch").
$show_error(TenantExists()) := hole(str, "crates/verification/src/lean.rs:3503 TenantExists").
$show_error(TenantNotFound()) := hole(str, "crates/verification/src/lean.rs:3486 TenantNotFound").
$show_error(Unauthorized()) := hole(str, "crates/verification/src/lean.rs:3487 Unauthorized").
$show_error(UnknownObject()) := hole(str, "crates/verification/src/lean.rs:3497 UnknownObject").
$show_error(UnknownField()) := hole(str, "crates/verification/src/lean.rs:3489 UnknownField").
$show_error(UnknownRecord()) := hole(str, "crates/verification/src/lean.rs:3488 UnknownRecord").
$show_error(UnknownRole()) := hole(str, "crates/verification/src/lean.rs:3501 UnknownRole").
$show_error(UnknownQuery()) := hole(str, "crates/verification/src/lean.rs:3506 UnknownQuery").
$show_error(TypeMismatch()) := hole(str, "crates/verification/src/lean.rs:3489 TypeMismatch").
$show_error(MissingRequired()) := hole(str, "crates/verification/src/lean.rs:3489 MissingRequired").
$show_error(ConstraintViolated()) := hole(str, "crates/verification/src/lean.rs:3498 ConstraintViolated").
$show_error(UniqueViolated()) := hole(str, "crates/verification/src/lean.rs:3495 UniqueViolated").
$show_error(DanglingReference()) := hole(str, "crates/verification/src/lean.rs:3491 DanglingReference").
$show_error(StillReferenced()) := hole(str, "crates/verification/src/lean.rs:3492 StillReferenced").
$show_error(WorkflowViolation()) := hole(str, "crates/verification/src/lean.rs:3504 WorkflowViolation").
$show_error(VersionConflict()) := hole(str, "crates/verification/src/lean.rs:3493 VersionConflict").
$show_error(SchemaConflict()) := hole(str, "crates/verification/src/lean.rs:3505 SchemaConflict").
$show_error(InvalidSchema()) := hole(str, "crates/verification/src/lean.rs:3496 InvalidSchema").
$show_error(MigrationRejected()) := hole(str, "crates/verification/src/lean.rs:3490 MigrationRejected").
$show_error(InsufficientState()) := hole(str, "crates/verification/src/lean.rs:3508 InsufficientState").
$show_error(Evaluation()) := hole(str, "crates/verification/src/lean.rs:3499 Evaluation").
$show_error(InvalidIntent()) := hole(str, "crates/verification/src/lean.rs:3500 InvalidIntent").
$show_error(LimitExceeded()) := hole(str, "crates/verification/src/lean.rs:3494 LimitExceeded").
$show_error(IdempotencyMismatch()) := hole(str, "crates/verification/src/lean.rs:3508 IdempotencyMismatch").
$show_error(SelfAction()) := hole(str, "crates/verification/src/lean.rs:3507 SelfAction").
$show_error(LastOwner()) := hole(str, "crates/verification/src/lean.rs:3502 LastOwner").
$show_error(ConflictingRoles()) := hole(str, "crates/verification/src/lean.rs:3508 ConflictingRoles").
$show_error(ScopeUnknownField()) := hole(str, "crates/verification/src/lean.rs:3508 ScopeUnknownField").
$show_error(ViewReadOnly()) := hole(str, "crates/verification/src/lean.rs:3508 ViewReadOnly").
$show_error(AudienceNotPermitted()) := hole(str, "crates/verification/src/lean.rs:3508 AudienceNotPermitted").
$show_error(ApproverPermission()) := hole(str, "crates/verification/src/lean.rs:3508 ApproverPermission").
$show_error(HoldExpired()) := hole(str, "crates/verification/src/lean.rs:3508 HoldExpired").
$show_error(StaleHold()) := hole(str, "crates/verification/src/lean.rs:3508 StaleHold").
$show_error(AgentCeilingDenies()) := hole(str, "crates/verification/src/lean.rs:3508 AgentCeilingDenies").
$show_error(AgentDenied()) := hole(str, "crates/verification/src/lean.rs:3508 AgentDenied").
$show_error(AgentAdminPower()) := hole(str, "crates/verification/src/lean.rs:3508 AgentAdminPower").
$show_error(AppendOnly()) := hole(str, "crates/verification/src/lean.rs:3508 AppendOnly").
note $show_error :: doc("rust crates/verification/src/lean.rs:3484-3510 lean::show_error").

def $show_numbers :: arrow(array(u64), [], str).
$show_numbers(Numbers) := hole(str, "crates/verification/src/lean.rs:1440").
note $show_numbers :: doc("rust crates/verification/src/lean.rs:1440-1451 lean::show_numbers -- A set of numbers, sorted, separated by commas; `-` for none.").

def $show_str :: arrow(str, [], str).
$show_str(S) := hole(str, "crates/verification/src/lean.rs:3454").
note $show_str :: doc("rust crates/verification/src/lean.rs:3454-3462 lean::show_str -- A string of at least 100 characters that repeats one character prints as `s*<count>:<c>`.").

def $show_text :: arrow(str, [], str).
$show_text(Text) := hole(str, "crates/verification/src/lean.rs:1435").
note $show_text :: doc("rust crates/verification/src/lean.rs:1435-1437 lean::show_text -- A text as the state lines print it.").

def $show_value :: arrow(adt(strata.types.Value, []), [], str).
$show_value(Null()) := hole(str, "crates/verification/src/lean.rs:3480 Null").
$show_value(Bool(Value2)) := hole(str, "crates/verification/src/lean.rs:3468 Bool").
$show_value(Int(Value2)) := hole(str, "crates/verification/src/lean.rs:3466 Int").
$show_value(Str(Value2)) := hole(str, "crates/verification/src/lean.rs:3467 Str").
$show_value(Time(Value2)) := hole(str, "crates/verification/src/lean.rs:3480 Time").
$show_value(Ref(Value2)) := hole(str, "crates/verification/src/lean.rs:3469 Ref").
$show_value(List(Value2)) := hole(str, "crates/verification/src/lean.rs:3471 List").
note $show_value :: doc("rust crates/verification/src/lean.rs:3464-3482 lean::show_value").

def $show_world :: arrow(adt(strata.kernel.world.World, []), [], arrow(map(adt(strata.types.TenantId, []), adt(strata.kernel.segments.SegmentTables, [])), [], array(str))).
$show_world(World, Segments) := hole(array(str), "crates/verification/src/lean.rs:3711").
note $show_world :: doc("rust crates/verification/src/lean.rs:3711-3811 lean::show_world [rules: loop-as-recursion] [loops: L3714 for carries out: array(str); exits exhausted, continue | L3744 for (nested 1) carries out: array(str); exits exhausted, continue | L3755 for (nested 2) carries out: array(str); exits exhausted | L3777 for (nested 1) carries out: array(str); exits exhausted | L3779 for (nested 2) carries out: array(str); exits exhausted | L3799 for (nested 1) carries out: array(str); exits exhausted]").

def $source_text :: arrow(adt(strata.types.SettingSource, []), [], str).
$source_text(Default()) := hole(str, "crates/verification/src/lean.rs:3675 Default").
$source_text(Platform()) := hole(str, "crates/verification/src/lean.rs:3674 Platform").
$source_text(Tenant()) := hole(str, "crates/verification/src/lean.rs:3673 Tenant").
$source_text(Team()) := hole(str, "crates/verification/src/lean.rs:3672 Team").
$source_text(Person()) := hole(str, "crates/verification/src/lean.rs:3671 Person").
note $source_text :: doc("rust crates/verification/src/lean.rs:3669-3677 lean::source_text -- The source of a resolved setting as the printed forms name it (slice 12).").

def $split_expected_version :: arrow(array(str), [], tuple(option(u64), array(str))).
$split_expected_version(Tokens) := hole(tuple(option(u64), array(str)), "crates/verification/src/lean.rs:3443").
note $split_expected_version :: doc("rust crates/verification/src/lean.rs:3443-3451 lean::split_expected_version -- The optional `v=<n>` at the head of the tokens after a record id, and the tokens after it.").

def $start_text :: arrow(adt(strata.types.AutomationStart, []), [], arrow(adt(strata.types.TenantId, []), [], str)).
$start_text(Start, Tenant) := hole(str, "crates/verification/src/lean.rs:4536").
note $start_text :: doc("rust crates/verification/src/lean.rs:4536-4574 lean::start_text -- An automation start as the model's `showEffect` prints it: the trigger, the automation, the event and its hop, the automation as the caused-by principal, the definer (`p<n>`, or `-`), the definition version, the run key (or `-`) and the parameters by name (or `-`). The parameter `at` is not bound by the model, so it is left out.").

def $store_query :: arrow(str, [], option(adt(strata.types.QueryDef, []))).
$store_query(Name) := hole(option(adt(strata.types.QueryDef, [])), "crates/verification/src/lean.rs:1277").
note $store_query :: doc("rust crates/verification/src/lean.rs:1277-1287 lean::store_query -- Store differential only: `q_mine_agg` is the fixture's `q_mine` (field 9 is the reader) with the aggregates of `items_by_rank`, so an aggregate's first Needs cannot name the reader's records and the kernel asks for them.").

def $subject_text :: arrow(adt(strata.types.SettingLevel, []), [], arrow(str, [], str)).
$subject_text(Platform(), Subject) := hole(str, "crates/verification/src/lean.rs:3611 Platform").
$subject_text(Tenant(), Subject) := hole(str, "crates/verification/src/lean.rs:3610 Tenant").
$subject_text(Team(), Subject) := hole(str, "crates/verification/src/lean.rs:3611 Team").
$subject_text(Person(), Subject) := hole(str, "crates/verification/src/lean.rs:3611 Person").
note $subject_text :: doc("rust crates/verification/src/lean.rs:3608-3613 lean::subject_text -- A setting's subject as the printed forms name it (slice 12): the tenant, or the subject's own name, which is `team<n>` for a team and `p<n>` for a person in the kernel too.").

def $ticket :: arrow(unit, [], adt(strata.types.ObjectTypeId, [])).
$ticket(Unit) := hole(adt(strata.types.ObjectTypeId, []), "crates/verification/src/lean.rs:1124").
note $ticket :: doc("rust crates/verification/src/lean.rs:1124-1126 lean::ticket -- The object type of the tickets, the model's type `4` (slice 8): a state (`1`), a vote count (`2`) and a note (`3`), with the workflow of `ticket_workflow`.").

def $ticket_default :: arrow(u64, [], option(adt(strata.types.Expr, []))).
$ticket_default(N) := hole(option(adt(strata.types.Expr, [])), "crates/verification/src/lean.rs:1138").
note $ticket_default :: doc("rust crates/verification/src/lean.rs:1138-1140 lean::ticket_default -- The default of a ticket's field: a new ticket starts `open` (field `1`).").

def $ticket_field_def :: arrow(u64, [], adt(strata.types.FieldDef, [])).
$ticket_field_def(N) := hole(adt(strata.types.FieldDef, []), "crates/verification/src/lean.rs:1142").
note $ticket_field_def :: doc("rust crates/verification/src/lean.rs:1142-1155 lean::ticket_field_def").

def $ticket_field_type :: arrow(u64, [], adt(strata.types.FieldType, [])).
$ticket_field_type(N) := hole(adt(strata.types.FieldType, []), "crates/verification/src/lean.rs:1129").
note $ticket_field_type :: doc("rust crates/verification/src/lean.rs:1129-1135 lean::ticket_field_type -- The type of a ticket's field: the vote count is an integer, the state and the note are strings.").

def $ticket_read :: arrow(u64, [], option(adt(strata.types.Expr, []))).
$ticket_read(N) := hole(option(adt(strata.types.Expr, [])), "crates/verification/src/lean.rs:559").
note $ticket_read :: doc("rust crates/verification/src/lean.rs:559-567 lean::ticket_read -- The read rule of field `n` of a ticket: the note (field `3`) is shown only once the ticket has a vote (field `2` at least one).").

def $ticket_workflow :: arrow(unit, [], adt(strata.types.WorkflowDef, [])).
$ticket_workflow(Unit) := hole(adt(strata.types.WorkflowDef, []), "crates/verification/src/lean.rs:1161").
note $ticket_workflow :: doc("rust crates/verification/src/lean.rs:1161-1210 lean::ticket_workflow -- The workflow of the tickets (the model's `ticketWorkflow`, slice 8), over the state field `1`: a ticket with a vote ships (`closed`, note `shipped`); a closed one reopens; an open one without votes is archived with its votes set to `0`; a closed one is archived with its note set; an open one is escalated to nine votes.").

def $top_row_text :: arrow(adt(strata.types.ValueMap, []), [], option(tuple(u64, str))).
$top_row_text(Row) := hole(option(tuple(u64, str)), "crates/verification/src/lean.rs:4494").
note $top_row_text :: doc("rust crates/verification/src/lean.rs:4494-4505 lean::top_row_text -- A top row's id and value, as the model prints them: the value as `show_value` writes a value.").

def $trigger_number :: arrow(adt(strata.types.TriggerId, []), [], u64).
$trigger_number(Trigger) := hole(u64, "crates/verification/src/lean.rs:2126").
note $trigger_number :: doc("rust crates/verification/src/lean.rs:2126-2130 lean::trigger_number -- The number of a trigger: the digits after the `t` of its id `t<number>`.").

def $type_number :: arrow(adt(strata.types.ObjectTypeId, []), [], u64).
$type_number(Object) := hole(u64, "crates/verification/src/lean.rs:4433").
note $type_number :: doc("rust crates/verification/src/lean.rs:4433-4444 lean::type_number -- The number the model gives an object type of the fixture (`item` is `1`, `part` `2`, `ticket` `4`).").

def $unit_number :: arrow(adt(strata.types.LedgerUnit, []), [], u64).
$unit_number(Unit) := hole(u64, "crates/verification/src/lean.rs:1655").
note $unit_number :: doc("rust crates/verification/src/lean.rs:1655-1660 lean::unit_number -- The number of a unit: the inverse of [`ledger_unit`].").

def $user_number :: arrow(adt(strata.types.PrincipalId, []), [], u64).
$user_number(User) := hole(u64, "crates/verification/src/lean.rs:1421").
note $user_number :: doc("rust crates/verification/src/lean.rs:1421-1427 lean::user_number -- The number of a user: the digits after the `p`.").

def $value_token :: arrow(adt(strata.verification.lean.Lcg, []), [], arrow(u64, [], tuple(str, adt(strata.verification.lean.Lcg, [])))).
$value_token(Rng, Field) := hole(tuple(str, adt(strata.verification.lean.Lcg, [])), "crates/verification/src/lean.rs:152").
note $value_token :: doc("rust crates/verification/src/lean.rs:152-167 lean::value_token [rules: mut-threading]").

def $with_aggregates :: arrow(adt(strata.types.SchemaChange, []), [], adt(strata.types.SchemaChange, [])).
$with_aggregates(Change) := hole(adt(strata.types.SchemaChange, []), "crates/verification/src/lean.rs:933").
note $with_aggregates :: doc("rust crates/verification/src/lean.rs:933-1120 lean::with_aggregates -- The aggregates and the declared fields of a fixture query (the model's `fixtureQueries`, slice 10, second half): what a request may filter or aggregate on, and the aggregates it declares by name. The queries with none are left as they are.").

def $with_next :: arrow(option(adt(strata.types.PageCursor, [])), [], arrow(array(str), [], array(str))).
$with_next(Last, Tokens) := hole(array(str), "crates/verification/src/lean.rs:4167").
note $with_next :: doc("rust crates/verification/src/lean.rs:4167-4178 lean::with_next -- The tokens with `cursor=next` replaced by the last query read's next cursor, or left out when there was none (the model's `withNext`).").

def $write_full_scenario :: arrow(u64, [], arrow(int, [], arrow(str, [], str))).
$write_full_scenario(Seed, N, Out) := hole(str, "crates/verification/src/lean.rs:288").
note $write_full_scenario :: doc("rust crates/verification/src/lean.rs:288-295 lean::write_full_scenario [rules: loop-as-recursion, mut-threading, usize-as-int] [loops: L290 for carries out: str; exits exhausted] -- One scenario of the full generator, named `f<n>`.").

def $write_scenario :: arrow(adt(strata.verification.lean.Lcg, []), [], arrow(int, [], arrow(str, [], tuple(adt(strata.verification.lean.Lcg, []), str)))).
$write_scenario(Rng, N, Out) := hole(tuple(adt(strata.verification.lean.Lcg, []), str), "crates/verification/src/lean.rs:189").
note $write_scenario :: doc("rust crates/verification/src/lean.rs:189-229 lean::write_scenario [rules: loop-as-recursion, mut-threading, usize-as-int] [loops: L191 for carries out: str; exits exhausted] -- One scenario, named `s<n>`, written from the generator's random stream.").

