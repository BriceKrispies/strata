module strata.kernel.operations.

type $Preflight :: Allowed() | Refused(code: str, detail: str) | Unknown(adt(strata.kernel.operations.UnknownReason, [])).
derive $Preflight :: [eq].
note $Preflight :: doc("rust crates/kernel/src/operations.rs:217 operations::Preflight -- The answer of [`preflight`] for one invocation a row would make.").
type $UnknownReason :: InputNotSupplied(str) | WithheldRead() | NotLoaded() | Budget().
derive $UnknownReason :: [eq].
note $UnknownReason :: doc("rust crates/kernel/src/operations.rs:230 operations::UnknownReason -- Why [`preflight`] answers `unknown`.").
type $PreflightBudget :: PreflightBudget(remaining: u32).
derive $PreflightBudget :: [eq].
note $PreflightBudget :: doc("rust crates/kernel/src/operations.rs:244 operations::PreflightBudget -- The number of preflight answers one session may still give. The session owns it: an answer past the budget is `unknown` with [`UnknownReason::Budget`], never a guess.").
type $Invoker :: Invoker(user: adt(strata.types.PrincipalId, []), roles: set(adt(strata.types.RoleId, []))).
note $Invoker :: doc("rust crates/kernel/src/operations.rs:395 operations::Invoker -- The principal who invokes, and the roles it holds, once stage 1 has passed.").
type $Run :: Run(ctx: adt(strata.types.Context, []), op: adt(strata.types.TenantOperationDef, []), operation: adt(strata.types.TenantOperationId, []), invoker: adt(strata.types.PrincipalId, []), key: str, roles: set(adt(strata.types.RoleId, [])), subject: option(adt(strata.types.Record, [])), params: map(str, adt(strata.types.Value, [])), work: adt(strata.types.TenantState, []), coverage: adt(strata.types.Coverage, []), ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), evidence: array(adt(strata.types.Check, [])), created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, [])), entries: array(adt(strata.types.LedgerEntry, []))).
note $Run :: doc("rust crates/kernel/src/operations.rs:757 operations::Run -- One invocation in progress: the working copy of the state its steps change, and what they changed so far.").

def $MAX_KEY_BYTES :: arrow(unit, [], int).
$MAX_KEY_BYTES(Unit) := lit(int(128)).
note $MAX_KEY_BYTES :: doc("rust crates/kernel/src/operations.rs:70-70 operations::MAX_KEY_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest idempotency key of an invocation, in bytes (D-6595; `rec-tenant-operation-run` keeps it in at most 128).").

def $PreflightBudget.new :: arrow(u32, [], adt(strata.kernel.operations.PreflightBudget, [])).
$PreflightBudget.new(Remaining) := hole(adt(strata.kernel.operations.PreflightBudget, []), "crates/kernel/src/operations.rs:249").
note $PreflightBudget.new :: doc("rust crates/kernel/src/operations.rs:249-251 operations::PreflightBudget::new").

def $PreflightBudget.remaining :: arrow(adt(strata.kernel.operations.PreflightBudget, []), [], u32).
$PreflightBudget.remaining(Self) := hole(u32, "crates/kernel/src/operations.rs:253").
note $PreflightBudget.remaining :: doc("rust crates/kernel/src/operations.rs:253-255 operations::PreflightBudget::remaining").

def $PreflightBudget.take :: arrow(adt(strata.kernel.operations.PreflightBudget, []), [], tuple(bool, adt(strata.kernel.operations.PreflightBudget, []))).
$PreflightBudget.take(Self) := hole(tuple(bool, adt(strata.kernel.operations.PreflightBudget, [])), "crates/kernel/src/operations.rs:257").
note $PreflightBudget.take :: doc("rust crates/kernel/src/operations.rs:257-265 operations::PreflightBudget::take [rules: mut-threading]").

def $Run.absorb :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.kernel.ledger.Posted, []), [], adt(strata.kernel.operations.Run, []))).
$Run.absorb(Self, Posted) := hole(adt(strata.kernel.operations.Run, []), "crates/kernel/src/operations.rs:1837").
note $Run.absorb :: doc("rust crates/kernel/src/operations.rs:1837-1842 operations::Run::absorb [rules: mut-threading] -- What an accepted posting adds to the invocation: its operations, events, checks and entry.").

def $Run.absorb_transaction :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.kernel.ledger.Decided, []), [], adt(strata.kernel.operations.Run, []))).
$Run.absorb_transaction(Self, Decided) := hole(adt(strata.kernel.operations.Run, []), "crates/kernel/src/operations.rs:1804").
note $Run.absorb_transaction :: doc("rust crates/kernel/src/operations.rs:1804-1811 operations::Run::absorb_transaction [rules: mut-threading] -- What an accepted transaction adds to the invocation: its operations, events, checks and the entry of each leg.").

def $Run.branch :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.BranchTest, []), [], arrow(array(adt(strata.types.TenantOperationStep, [])), [], arrow(array(adt(strata.types.TenantOperationStep, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, []))))))).
$Run.branch(Self, Step, Test, Matched, Unmatched) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1073").
note $Run.branch :: doc("rust crates/kernel/src/operations.rs:1073-1111 operations::Run::branch [rules: loop-as-recursion, mut-threading] [loops: L1104 for carries nothing; exits exhausted, return] -- A branch step: its test is read on the state the steps before it leave, and the steps of the side it takes run in order. A binding that side makes is not read after the branch.").

def $Run.create :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])))))).
$Run.create(Self, Step, Object, Fields) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1149").
note $Run.create :: doc("rust crates/kernel/src/operations.rs:1149-1255 operations::Run::create [rules: loop-as-recursion, mut-threading] [loops: L1166 for carries values: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])); exits exhausted, ? | L1186 for carries defaulted: ?; exits exhausted, ?, continue | L1205 for carries values: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])); exits exhausted | L1222 for carries nothing; exits exhausted, return]").

def $Run.delete :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Expr, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])))))).
$Run.delete(Self, Step, Object, Record) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1379").
note $Run.delete :: doc("rust crates/kernel/src/operations.rs:1379-1498 operations::Run::delete [rules: loop-as-recursion, mut-threading] [loops: L1408 for carries cleared: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), tuple(adt(strata.types.Record, []), adt(strata.types.Record, []))); exits exhausted, ?, continue, return | L1418 for (nested 1) carries cleared: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), tuple(adt(strata.types.Record, []), adt(strata.types.Record, []))); exits exhausted, continue, return | L1452 for carries nothing; exits exhausted, ?, return | L1472 for carries nothing; exits exhausted]").

def $Run.eval :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.DomainError, [])])))).
$Run.eval(Self, What, E) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/operations.rs:823").
note $Run.eval :: doc("rust crates/kernel/src/operations.rs:823-844 operations::Run::eval -- Evaluate an expression of a step: the inputs and earlier create steps as parameters, the subject as the record, the invoker as the principal.").

def $Run.fail :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))))).
$Run.fail(Self, Kind, Rule, Detail) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/operations.rs:787").
note $Run.fail :: doc("rust crates/kernel/src/operations.rs:787-789 operations::Run::fail").

def $Run.find :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Expr, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, []))))))).
$Run.find(Self, Step, Object, Predicate, Error) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1000").
note $Run.find :: doc("rust crates/kernel/src/operations.rs:1000-1069 operations::Run::find [rules: loop-as-recursion, mut-threading] [loops: L1019 for carries found: array(adt(strata.types.RecordId, [])); exits exhausted, ?, continue] -- A find-record step: the records of the object the invoker may read whose predicate holds, the predicate's `record` being each candidate in turn. None binds `param.<step>` to null, one to its id, and more than one refuses with the step's error code. A record the invoker may not read is not a candidate, so the outcome does not reveal that it exists.").

def $Run.finish :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.types.TenantState, []), [], adt(strata.types.TransitionResult, []))).
$Run.finish(Self, Base) := hole(adt(strata.types.TransitionResult, []), "crates/kernel/src/operations.rs:1846").
note $Run.finish :: doc("rust crates/kernel/src/operations.rs:1846-1899 operations::Run::finish -- The accepted invocation: one delta with every change, the events of every change in step order, a publication of each, and the result.").

def $Run.holds :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])])))).
$Run.holds(Self, What, E) := hole(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), "crates/kernel/src/operations.rs:973").
note $Run.holds :: doc("rust crates/kernel/src/operations.rs:973-994 operations::Run::holds -- Whether an expression of a step holds, evaluated as [`Run::eval`] evaluates one.").

def $Run.ledger_state :: arrow(adt(strata.kernel.operations.Run, []), [], adt(strata.types.State, [])).
$Run.ledger_state(Self) := hole(adt(strata.types.State, []), "crates/kernel/src/operations.rs:1828").
note $Run.ledger_state :: doc("rust crates/kernel/src/operations.rs:1828-1834 operations::Run::ledger_state -- The snapshot the ledger decides on: the working copy of the tenant and the coverage.").

def $Run.lookup :: arrow(adt(strata.kernel.operations.Run, []), [], adt(strata.kernel.rules.Lookup, [])).
$Run.lookup(Self) := hole(adt(strata.kernel.rules.Lookup, []), "crates/kernel/src/operations.rs:780").
note $Run.lookup :: doc("rust crates/kernel/src/operations.rs:780-785 operations::Run::lookup").

def $Run.mark_changed :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.kernel.operations.Run, []))).
$Run.mark_changed(Self, Id) := hole(adt(strata.kernel.operations.Run, []), "crates/kernel/src/operations.rs:896").
note $Run.mark_changed :: doc("rust crates/kernel/src/operations.rs:896-900 operations::Run::mark_changed [rules: mut-threading]").

def $Run.post :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.TenantOperationPostingOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(option(adt(strata.types.Expr, [])), [], arrow(adt(strata.types.Expr, []), [], arrow(str, [], arrow(option(adt(strata.types.Expr, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])))))))))).
$Run.post(Self, Step, Owner, Unit, Scope, Amount, Reason, Reference) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1501").
note $Run.post :: doc("rust crates/kernel/src/operations.rs:1501-1541 operations::Run::post [rules: mut-threading]").

def $Run.post_to_ledger :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.types.LedgerPostingRequest, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])))).
$Run.post_to_ledger(Self, Request) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1820").
note $Run.post_to_ledger :: doc("rust crates/kernel/src/operations.rs:1820-1825 operations::Run::post_to_ledger [rules: mut-threading] -- The one call into the ledger engine (contract decide-ledger-posting CT-280): the posting is decided against the working copy after the operations of the steps before it ([`crate::ledger::post_after`]), so it sees the headers and entries an earlier posting step of this invocation wrote (D-6548). On acceptance its delta operations and events join the invocation's and its entry the result; a refusal (an undeclared unit or owner, a floor, a cap, a key used with another request) refuses the invocation, and a snapshot that lacks the account's header or the entry of the key is `InsufficientState` naming it.").

def $Run.post_transaction :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(array(adt(strata.types.TenantOperationLeg, [])), [], arrow(str, [], arrow(option(adt(strata.types.Expr, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, []))))))).
$Run.post_transaction(Self, Step, Legs, Reason, Reference) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1689").
note $Run.post_transaction :: doc("rust crates/kernel/src/operations.rs:1689-1737 operations::Run::post_transaction [rules: loop-as-recursion, mut-threading] [loops: L1698 for carries made: ?; exits exhausted, ?, return] -- A post-ledger-transaction step (D-8430): the legs as one balanced transaction, decided by [`crate::ledger_transaction::post`] on the working copy after the steps before it, so a leg sees the legs before it and a refused leg refuses the step. Its key is derived as that of a post-ledger step is, from the reference when the step has one.").

def $Run.posting_owner :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.TenantOperationPostingOwner, []), [], adt(strata.types.Result, [adt(strata.types.LedgerOwner, []), adt(strata.types.DomainError, [])])))).
$Run.posting_owner(Self, Step, Owner) := hole(adt(strata.types.Result, [adt(strata.types.LedgerOwner, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/operations.rs:1544").
note $Run.posting_owner :: doc("rust crates/kernel/src/operations.rs:1544-1582 operations::Run::posting_owner -- The owner of a posting step, as the posting names it.").

def $Run.posting_scope :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(option(adt(strata.types.Expr, [])), [], adt(strata.types.Result, [option(adt(strata.types.LedgerScope, [])), adt(strata.types.DomainError, [])])))).
$Run.posting_scope(Self, Step, Scope) := hole(adt(strata.types.Result, [option(adt(strata.types.LedgerScope, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/operations.rs:1585").
note $Run.posting_scope :: doc("rust crates/kernel/src/operations.rs:1585-1614 operations::Run::posting_scope -- The scope of a posting step, as the posting names it.").

def $Run.power :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.types.Action, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, []))))).
$Run.power(Self, Action, Object) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:848").
note $Run.power :: doc("rust crates/kernel/src/operations.rs:848-864 operations::Run::power [rules: mut-threading] -- D-6547: a step acts with a power of the operation, one its definer had to hold, without a condition, when it defined the operation; never with the invoker's own.").

def $Run.put :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.types.Record, []), [], adt(strata.kernel.operations.Run, []))).
$Run.put(Self, Record) := hole(adt(strata.kernel.operations.Run, []), "crates/kernel/src/operations.rs:882").
note $Run.put :: doc("rust crates/kernel/src/operations.rs:882-894 operations::Run::put [rules: mut-threading] -- Put a record into the working copy, where the steps after this one see it.").

def $Run.reference_text :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [str, adt(strata.types.DomainError, [])])))).
$Run.reference_text(Self, Step, Reference) := hole(adt(strata.types.Result, [str, adt(strata.types.DomainError, [])]), "crates/kernel/src/operations.rs:1617").
note $Run.reference_text :: doc("rust crates/kernel/src/operations.rs:1617-1630 operations::Run::reference_text -- The text of a reference of a posting step: the id of the record it is for, or text.").

def $Run.refused :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.DomainError, []), [], adt(strata.types.DomainError, [])))).
$Run.refused(Self, Step, Error) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/operations.rs:794").
note $Run.refused :: doc("rust crates/kernel/src/operations.rs:794-819 operations::Run::refused -- The refusal of the whole invocation for a refused step: the step's own kind, its message prefixed with the step, and a failed check naming the step. A snapshot that fell short is passed on as it is, so the shell loads what is missing and decides again.").

def $Run.reverse :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.Expr, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, []))))))).
$Run.reverse(Self, Step, Posting, Reference, Reason) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1635").
note $Run.reverse :: doc("rust crates/kernel/src/operations.rs:1635-1683 operations::Run::reverse [rules: mut-threading] -- A reverse-ledger step (WG-5598): the reversal of the posting step `posting` of this operation, made under the reference. The posting's owner, unit and scope are the ones it names; the reversal is refused when that posting was never made or was already reversed.").

def $Run.reverse_transaction :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.Expr, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, []))))))).
$Run.reverse_transaction(Self, Step, Transaction, Reference, Reason) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1744").
note $Run.reverse_transaction :: doc("rust crates/kernel/src/operations.rs:1744-1800 operations::Run::reverse_transaction [rules: loop-as-recursion, mut-threading] [loops: L1773 for carries made: ?; exits exhausted, ?] -- A reverse-ledger-transaction step (D-8437): the reversal of the whole transaction of the post-ledger-transaction step `transaction` of this operation, made under the reference. The accounts are the ones its legs name; the reversal is one new transaction keyed by the reference of the reversed one, refused when that transaction was never posted or was already reversed.").

def $Run.step :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(adt(strata.types.TenantOperationStep, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])))).
$Run.step(Self, CreateRecord(Id, Object, Fields)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:904 CreateRecord").
$Run.step(Self, UpdateRecord(Id, Object, Record, Fields)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:912 UpdateRecord").
$Run.step(Self, DeleteRecord(Id, Object, Record)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:913 DeleteRecord").
$Run.step(Self, PostLedger(Id, Owner, Unit, Scope, Amount, Reason, Reference)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:924 PostLedger").
$Run.step(Self, ReverseLedger(Id, Posting, Reference, Reason)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:938 ReverseLedger").
$Run.step(Self, PostLedgerTransaction(Id, Legs, Reason, Reference)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:944 PostLedgerTransaction").
$Run.step(Self, ReverseLedgerTransaction(Id, Transaction, Reference, Reason)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:950 ReverseLedgerTransaction").
$Run.step(Self, FindRecord(Id, Object, Predicate, Error)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:956 FindRecord").
$Run.step(Self, Branch(Id, Test, Matched, Unmatched)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:962 Branch").
$Run.step(Self, WriteSetting(Id, Setting, Level, Value)) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:968 WriteSetting").
note $Run.step :: doc("rust crates/kernel/src/operations.rs:902-970 operations::Run::step [rules: mut-threading]").

def $Run.target :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [adt(strata.types.RecordId, []), adt(strata.types.DomainError, [])])))).
$Run.target(Self, Step, Record) := hole(adt(strata.types.Result, [adt(strata.types.RecordId, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/operations.rs:867").
note $Run.target :: doc("rust crates/kernel/src/operations.rs:867-879 operations::Run::target -- The record id the `record` expression of an update or delete step names.").

def $Run.update :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Expr, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, []))))))).
$Run.update(Self, Step, Object, Record, Fields) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1257").
note $Run.update :: doc("rust crates/kernel/src/operations.rs:1257-1377 operations::Run::update [rules: loop-as-recursion, mut-threading] [loops: L1284 for carries candidate: ?; exits exhausted, ? | L1299 for carries candidate: ?; exits exhausted, ?, continue, return | L1327 for (nested 1) carries assigned: ?; exits exhausted, ? | L1340 for (nested 1) carries candidate: ?; exits exhausted]").

def $Run.write_setting :: arrow(adt(strata.kernel.operations.Run, []), [], arrow(str, [], arrow(adt(strata.types.SettingId, []), [], arrow(adt(strata.types.OperationSettingLevel, []), [], arrow(adt(strata.types.Expr, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, []))))))).
$Run.write_setting(Self, Step, Setting, Level, Value) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.operations.Run, [])), "crates/kernel/src/operations.rs:1118").
note $Run.write_setting :: doc("rust crates/kernel/src/operations.rs:1118-1147 operations::Run::write_setting [rules: loop-as-recursion, mut-threading] [loops: L1140 for carries nothing; exits exhausted] -- A write-setting step (WG-5606): the value its expression gives is written at its level by the settings route's own rule (`settings::write_setting`): the invoker's own value at the person level, the tenant's value with setting-write-tenant at the tenant level, the definition's type and allowed values, the revision the state holds now, and one setting-changed event. The write joins the invocation's changes, so it commits with the steps around it or not at all.").

def $answer_refusal :: arrow(adt(strata.types.TenantOperationDef, []), [], arrow(adt(strata.types.DomainError, []), [], adt(strata.kernel.operations.Preflight, []))).
$answer_refusal(Op, Error) := hole(adt(strata.kernel.operations.Preflight, []), "crates/kernel/src/operations.rs:370").
note $answer_refusal :: doc("rust crates/kernel/src/operations.rs:370-392 operations::answer_refusal -- The preflight answer of a refusal by one of the stages: a snapshot that falls short is `unknown`, every other refusal is `refused` with its code.").

def $children :: arrow(adt(strata.types.Expr, []), [], array(adt(strata.types.Expr, []))).
$children(Lit(Value)) := prim(arrEmpty(adt(strata.types.Expr, [])), []).
$children(Var(Scope, Field)) := prim(arrEmpty(adt(strata.types.Expr, [])), []).
$children(Through(Scope, Reference, Field)) := prim(arrEmpty(adt(strata.types.Expr, [])), []).
$children(Param(Value)) := prim(arrEmpty(adt(strata.types.Expr, [])), []).
$children(Now()) := prim(arrEmpty(adt(strata.types.Expr, [])), []).
$children(Principal()) := prim(arrEmpty(adt(strata.types.Expr, [])), []).
$children(HasRole(Value)) := prim(arrEmpty(adt(strata.types.Expr, [])), []).
$children(Not(Value)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Value]).
$children(And(Value)) := Value.
$children(Or(Value)) := Value.
$children(Cmp(Op, Left, Right)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Left]), Right]).
$children(In(Item, List)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Item]), List]).
$children(IsNull(Value)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Value]).
$children(Len(Value)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Value]).
$children(Lower(Value)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Value]).
$children(Contains(Haystack, Needle)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Haystack]), Needle]).
$children(StartsWith(Text, Prefix)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Text]), Prefix]).
$children(IsSlug(Value)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Value]).
$children(Graphemes(Value)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Value]).
$children(IsEmoji(Value)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Value]).
$children(AncestorOf(X, Y, Object, Via)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), X]), Y]), Object]), Via]).
$children(If(Condition, Then, Else)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Condition]), Then]), Else]).
$children(Arith(Op, Left, Right)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Left]), Right]).
$children(MsBetween(From, To)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), From]), To]).
$children(Duration(Unit, Amount)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Amount]).
$children(Concat(Left, Right)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Left]), Right]).
$children(Text(Value)) := prim(arrPush(adt(strata.types.Expr, [])), [prim(arrEmpty(adt(strata.types.Expr, [])), []), Value]).
note $children :: doc("rust crates/kernel/src/operations.rs:637-666 operations::children -- The direct sub-expressions of an expression.").

def $field_withheld :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.types.Record, []), [], arrow(str, [], bool)))).
$field_withheld(Lookup, Env, Record, Name) := hole(bool, "crates/kernel/src/operations.rs:679").
note $field_withheld :: doc("rust crates/kernel/src/operations.rs:679-704 operations::field_withheld -- Whether a field of `record` has a read rule the principal of `env` does not satisfy (or that cannot be evaluated for them).").

def $invoke :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Coverage, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.TenantOperationId, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]))))))).
$invoke(Tenant, Coverage, Ctx, Operation, Inputs, IdempotencyKey) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/operations.rs:155").
note $invoke :: doc("rust crates/kernel/src/operations.rs:155-213 operations::invoke [rules: loop-as-recursion] [loops: L207 for carries nothing; exits exhausted, return] -- Decide an invocation of `operation` against a snapshot of `tenant` that covers `coverage`. The tenant and the context have already been matched by `transition`. The four stages below are shared with [`preflight`], which runs the same functions on the inputs a row supplies: a stage's answer is the same whichever of the two asks it.").

def $known :: arrow(adt(strata.types.Expr, []), [], arrow(option(adt(strata.types.Record, [])), [], arrow(map(str, adt(strata.types.Value, [])), [], option(adt(strata.types.Value, []))))).
$known(Lit(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1938 Lit").
$known(Var(Scope, Field), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1940 Var").
$known(Through(Scope, Reference, Field), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Through").
$known(Param(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1939 Param").
$known(Now(), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Now").
$known(Principal(), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Principal").
$known(HasRole(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 HasRole").
$known(Not(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Not").
$known(And(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 And").
$known(Or(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Or").
$known(Cmp(Op, Left, Right), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Cmp").
$known(In(Item, List), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 In").
$known(IsNull(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 IsNull").
$known(Len(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Len").
$known(Lower(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Lower").
$known(Contains(Haystack, Needle), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Contains").
$known(StartsWith(Text, Prefix), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 StartsWith").
$known(IsSlug(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 IsSlug").
$known(Graphemes(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Graphemes").
$known(IsEmoji(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 IsEmoji").
$known(AncestorOf(X, Y, Object, Via), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 AncestorOf").
$known(If(Condition, Then, Else), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 If").
$known(Arith(Op, Left, Right), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Arith").
$known(MsBetween(From, To), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 MsBetween").
$known(Duration(Unit, Amount), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Duration").
$known(Concat(Left, Right), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Concat").
$known(Text(Value), Subject, Inputs) := hole(option(adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1941 Text").
note $known :: doc("rust crates/kernel/src/operations.rs:1936-1943 operations::known -- The value of a step expression when it can be known before the invocation runs: a literal, an input, or a field of the subject when the snapshot holds it.").

def $known_fields :: arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), [], arrow(option(adt(strata.types.Record, [])), [], arrow(map(str, adt(strata.types.Value, [])), [], map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))))).
$known_fields(Fields, Subject, Inputs) := hole(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), "crates/kernel/src/operations.rs:1945").
note $known_fields :: doc("rust crates/kernel/src/operations.rs:1945-1954 operations::known_fields").

def $needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TenantOperationId, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(set(adt(strata.types.StateNeed, [])), [], set(adt(strata.types.StateNeed, [])))))).
$needs(Schema, Operation, Inputs, Out) := hole(set(adt(strata.types.StateNeed, [])), "crates/kernel/src/operations.rs:1910").
note $needs :: doc("rust crates/kernel/src/operations.rs:1910-1917 operations::needs [rules: mut-threading] -- What an invocation is expected to read, before anything is loaded: the subject, the records the update and delete steps name through an input or a literal, the referrers of a deleted record, and the unique values and references of the fields a step writes from an input or a literal. Added to `out`.").

def $operation_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TenantOperationId, []), [], option(adt(strata.types.TenantOperationDef, [])))).
$operation_of(Schema, Id) := hole(option(adt(strata.types.TenantOperationDef, [])), "crates/kernel/src/operations.rs:73").
note $operation_of :: doc("rust crates/kernel/src/operations.rs:73-78 operations::operation_of -- The operation of a schema with this id.").

def $plan :: arrow(adt(strata.types.TenantSchema, []), [], arrow(option(adt(strata.types.TenantState, [])), [], arrow(adt(strata.types.TenantOperationId, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(set(adt(strata.types.StateNeed, [])), [], set(adt(strata.types.StateNeed, []))))))).
$plan(Schema, Loaded, Operation, Inputs, Out) := hole(set(adt(strata.types.StateNeed, [])), "crates/kernel/src/operations.rs:2008").
note $plan :: doc("rust crates/kernel/src/operations.rs:2008-2137 operations::plan [rules: loop-as-recursion, mut-threading] [loops: L2029 for carries out: set(adt(strata.types.StateNeed, [])); exits exhausted | L2052 for (nested 1) carries merged: ?; exits exhausted | L2070 for (nested 1) carries out: set(adt(strata.types.StateNeed, [])); exits exhausted | L2100 for (nested 1) carries nothing; exits exhausted | L2123 for (nested 1) carries nothing; exits exhausted]").

def $posting_key :: arrow(adt(strata.types.TenantOperationId, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(str, [], arrow(str, [], str)))).
$posting_key(Operation, Invoker, Key, Step) := prim(strAppend, [lit(str("op:")), prim(strAppend, [case(Operation, [[V] => V]), prim(strAppend, [lit(str(":")), prim(strAppend, [case(Invoker, [[V] => V]), prim(strAppend, [lit(str(":")), prim(strAppend, [Key, prim(strAppend, [lit(str(":")), Step])])])])])])]).
note $posting_key :: doc("rust crates/kernel/src/operations.rs:88-95 operations::posting_key -- The idempotency key of the posting a step makes: `op:<operation>:<invoker>:<key>:<step>`, so a repeat cannot post twice even after the run record is gone (D-6548, OPR-1545, LDG-006).").

def $posting_needs_of :: arrow(option(adt(strata.types.TenantState, [])), [], arrow(adt(strata.types.TenantOperationPostingOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(option(adt(strata.types.Expr, [])), [], arrow(option(adt(strata.types.Record, [])), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(set(adt(strata.types.StateNeed, [])), [], set(adt(strata.types.StateNeed, []))))))))).
$posting_needs_of(Loaded, Owner, Unit, Scope, Subject, Inputs, Out) := hole(set(adt(strata.types.StateNeed, [])), "crates/kernel/src/operations.rs:1958").
note $posting_needs_of :: doc("rust crates/kernel/src/operations.rs:1958-2006 operations::posting_needs_of [rules: mut-threading] -- The needs of a posting step: the account's header and the limit of the account, when its owner and scope are known before the run (WG-5598: a reversal asks for the same).").

def $preflight :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Coverage, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.TenantOperationId, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(str, [], arrow(adt(strata.kernel.operations.PreflightBudget, []), [], tuple(adt(strata.kernel.operations.Preflight, []), adt(strata.kernel.operations.PreflightBudget, []))))))))).
$preflight(Tenant, Coverage, Ctx, Operation, Row, IdempotencyKey, Budget) := hole(tuple(adt(strata.kernel.operations.Preflight, []), adt(strata.kernel.operations.PreflightBudget, [])), "crates/kernel/src/operations.rs:290").
note $preflight :: doc("rust crates/kernel/src/operations.rs:290-366 operations::preflight [rules: loop-as-recursion, mut-threading] [loops: L317 for carries nothing; exits exhausted, return] -- Whether an invocation that `row` supplies inputs for would be allowed, by stages 1 to 4 run on the snapshot. Pure, and advisory: the invocation itself decides, and a refusal at the click refreshes the answer. `allowed` is never given from a check the invocation does not run, and any stage that would refuse is `refused`. `unknown` when the row does not supply an input the operation needs (its required inputs and its subject input), when a condition reads a record or field the viewer may not read (under the viewer's read rights), when the snapshot does not hold what a stage reads, and past the session's budget.").

def $reads_individual :: arrow(adt(strata.types.TenantOperationDef, []), [], bool).
$reads_individual(Op) := hole(bool, "crates/kernel/src/operations.rs:270").
note $reads_individual :: doc("rust crates/kernel/src/operations.rs:270-274 operations::reads_individual -- Whether the operation's conditions read the clock or the principal. A row affordance computed from such a condition is individual to the viewer and is never stored as a shared copy.").

def $reads_individual_expr :: arrow(adt(strata.types.Expr, []), [], bool).
$reads_individual_expr(E) := hole(bool, "crates/kernel/src/operations.rs:276").
note $reads_individual_expr :: doc("rust crates/kernel/src/operations.rs:276-279 operations::reads_individual_expr").

def $reads_withheld :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Context, []), [], bool)))).
$reads_withheld(E, Env, Lookup, Ctx) := hole(bool, "crates/kernel/src/operations.rs:734").
note $reads_withheld :: doc("rust crates/kernel/src/operations.rs:734-753 operations::reads_withheld -- Whether an expression reads a record or a field the viewer may not read: a field of the subject with a read rule the viewer fails, or a followed reference whose record is not visible to the viewer, or whose attribute has a read rule the viewer fails.").

def $reference_key :: arrow(adt(strata.types.TenantOperationId, []), [], arrow(str, [], arrow(str, [], str))).
$reference_key(Operation, Reference, Step) := prim(strAppend, [lit(str("ref:")), prim(strAppend, [case(Operation, [[V] => V]), prim(strAppend, [lit(str(":")), prim(strAppend, [Reference, prim(strAppend, [lit(str(":")), Step])])])])]).
note $reference_key :: doc("rust crates/kernel/src/operations.rs:99-101 operations::reference_key -- The idempotency key of a posting that names the record it is for (WG-5598): the operation, the reference and the posting step, so that a reversal in a later invocation finds the posting again.").

def $refine_needs :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.TenantOperationId, []), [], arrow(map(str, adt(strata.types.Value, [])), [], array(adt(strata.types.StateNeed, []))))).
$refine_needs(Tenant, Operation, Inputs) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/operations.rs:1924").
note $refine_needs :: doc("rust crates/kernel/src/operations.rs:1924-1932 operations::refine_needs -- [`needs`] once the snapshot holds the subject and the records the steps name: the fields read from the subject are known, and an update is validated over the stored record's fields as well as the written ones. A decision then asks for what remains (a reference a condition follows, a value a step computes) one need at a time, which the operation's limit of sixteen steps bounds.").

def $refusal :: arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))))).
$refusal(Evidence, Kind, Rule, Detail) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/operations.rs:139").
note $refusal :: doc("rust crates/kernel/src/operations.rs:139-143 operations::refusal -- A refusal of `kind` whose failed check is `rule`, after the checks made so far.").

def $result_of :: arrow(adt(strata.types.Output, []), [], arrow(adt(strata.types.StateRevision, []), [], arrow(bool, [], option(adt(strata.types.TenantOperationResult, []))))).
$result_of(Tenant(), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Tenant").
$result_of(Schema(Version), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Schema").
$result_of(Member(), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Member").
$result_of(Record(Object, Id, Version), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Record").
$result_of(Deleted(Object, Id), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Deleted").
$result_of(Erased(Changed, MemberRemoved, Teams, Invitations, NotErased, More, NextObject, NextAfter), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Erased").
$result_of(Refreshed(Changed, More, NextAfter), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Refreshed").
$result_of(Setting(Setting, Revision2), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Setting").
$result_of(Operation(Operation, Created, Changed, Deleted, Entries), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:125 Operation").
$result_of(LedgerPosted(Results), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 LedgerPosted").
$result_of(Expired(Object, Deleted, Kept), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Expired").
$result_of(Held(Hold, Approver, ExpiresAt), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 Held").
$result_of(HoldDecided(Hold, State, Revision2), Revision, Replayed) := hole(option(adt(strata.types.TenantOperationResult, [])), "crates/kernel/src/operations.rs:134 HoldDecided").
note $result_of :: doc("rust crates/kernel/src/operations.rs:113-136 operations::result_of -- The result of an accepted invocation as contract invoke-tenant-operation answers it, from the transition's output, the revision it was committed at and whether it is a repeat's recorded result. `None` for the output of any other intent.").

def $reversal_key :: arrow(adt(strata.types.TenantOperationId, []), [], arrow(str, [], arrow(str, [], str))).
$reversal_key(Operation, Reference, Posting) := prim(strAppend, [lit(str("rev:")), prim(strAppend, [case(Operation, [[V] => V]), prim(strAppend, [lit(str(":")), prim(strAppend, [Reference, prim(strAppend, [lit(str(":")), Posting])])])])]).
note $reversal_key :: doc("rust crates/kernel/src/operations.rs:106-108 operations::reversal_key -- The idempotency key of the reversal of a posting made under a reference (WG-5598). It names the posting step, not the reversal step, so that a second reversal of the posting is found whichever step makes it.").

def $scope_record :: arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.types.Scope, []), [], option(adt(strata.types.Record, [])))).
$scope_record(Env, Record()) := hole(option(adt(strata.types.Record, [])), "crates/kernel/src/operations.rs:671 Record").
$scope_record(Env, Old()) := hole(option(adt(strata.types.Record, [])), "crates/kernel/src/operations.rs:672 Old").
$scope_record(Env, New()) := hole(option(adt(strata.types.Record, [])), "crates/kernel/src/operations.rs:673 New").
note $scope_record :: doc("rust crates/kernel/src/operations.rs:669-675 operations::scope_record -- The record a scope names in an environment.").

def $stage_conditions :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.TenantOperationId, []), [], arrow(adt(strata.types.TenantOperationDef, []), [], arrow(set(adt(strata.types.RoleId, [])), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(option(adt(strata.types.Record, [])), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))))))))))).
$stage_conditions(Lookup, Ctx, Operation, Op, Roles, Params, Subject, Evidence) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/operations.rs:587").
note $stage_conditions :: doc("rust crates/kernel/src/operations.rs:587-634 operations::stage_conditions [rules: loop-as-recursion, mut-threading] [loops: L608 for carries evidence: array(adt(strata.types.Check, [])); exits exhausted, return] -- Stage 4: every condition holds on the state before any step; false or null refuses the invocation with the condition's code (OPR-1542, OPR-1543).").

def $stage_inputs :: arrow(adt(strata.types.TenantOperationId, []), [], arrow(adt(strata.types.TenantOperationDef, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [map(str, adt(strata.types.Value, [])), adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))))))).
$stage_inputs(Operation, Op, Inputs, Evidence) := hole(tuple(adt(strata.types.Result, [map(str, adt(strata.types.Value, [])), adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/operations.rs:464").
note $stage_inputs :: doc("rust crates/kernel/src/operations.rs:464-516 operations::stage_inputs [rules: loop-as-recursion, mut-threading] [loops: L470 for carries nothing; exits exhausted, return | L481 for carries params: map(str, adt(strata.types.Value, [])), evidence: array(adt(strata.types.Check, [])); exits exhausted, continue, return] -- Stage 2: the inputs are declared, present when required, and of their field type (OPR-1540). They are read as `param.<name>`.").

def $stage_invoker :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.TenantOperationId, []), [], arrow(adt(strata.types.TenantOperationDef, []), [], arrow(str, [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [adt(strata.kernel.operations.Invoker, []), adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))))))))).
$stage_invoker(Tenant, Ctx, Operation, Op, IdempotencyKey, Evidence) := hole(tuple(adt(strata.types.Result, [adt(strata.kernel.operations.Invoker, []), adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/operations.rs:403").
note $stage_invoker :: doc("rust crates/kernel/src/operations.rs:403-460 operations::stage_invoker [rules: mut-threading] -- Stage 1: the caller is a signed-in person whom the invokers of the operation name, and the idempotency key is acceptable (D-6547, OPR-1546, D-6595). The operation's existence is checked by the caller.").

def $stage_subject :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.TenantOperationId, []), [], arrow(adt(strata.types.TenantOperationDef, []), [], arrow(map(str, adt(strata.types.Value, [])), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))))))))).
$stage_subject(Lookup, Ctx, Operation, Op, Params, Evidence) := hole(tuple(adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/operations.rs:521").
note $stage_subject :: doc("rust crates/kernel/src/operations.rs:521-582 operations::stage_subject [rules: mut-threading] -- Stage 3: the subject, when the operation has one, is a record the invoker may read. One that does not exist, or that the invoker may not read, is refused as a record that does not exist, so the invoker cannot tell the two apart.").

def $step_id :: arrow(adt(strata.types.TenantOperationStep, []), [], str).
$step_id(Step) := hole(str, "crates/kernel/src/operations.rs:146").
note $step_id :: doc("rust crates/kernel/src/operations.rs:146-148 operations::step_id -- The id of a step.").

def $through_target :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.types.Scope, []), [], arrow(str, [], option(adt(strata.types.Record, [])))))).
$through_target(Lookup, Env, Scope, Field) := hole(option(adt(strata.types.Record, [])), "crates/kernel/src/operations.rs:707").
note $through_target :: doc("rust crates/kernel/src/operations.rs:707-729 operations::through_target -- The record a reference field of the scope's record points at, when the snapshot holds it.").

def $valid_key :: arrow(str, [], bool).
$valid_key(Key) := hole(bool, "crates/kernel/src/operations.rs:82").
note $valid_key :: doc("rust crates/kernel/src/operations.rs:82-84 operations::valid_key -- Whether `key` is acceptable as the idempotency key of an invocation: 1 to [`MAX_KEY_BYTES`] visible ASCII characters.").

