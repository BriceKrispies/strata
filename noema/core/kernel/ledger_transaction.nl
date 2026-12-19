module strata.kernel.ledger_transaction.

def $MAX_LEGS_SETTING :: arrow(unit, [], str).
$MAX_LEGS_SETTING(Unit) := lit(str("ledger_max_transaction_legs")).
note $MAX_LEGS_SETTING :: doc("rust crates/kernel/src/ledger_transaction.rs:43-43 ledger_transaction::MAX_LEGS_SETTING [rules: const-as-unit-arrow] -- The setting in which a tenant declares the most entries of one transaction (LDG-2914), a whole number up to [`limits::MAX_LEDGER_TRANSACTION_LEGS`].").

def $MAX_OPERATION_BYTES :: arrow(unit, [], int).
$MAX_OPERATION_BYTES(Unit) := lit(int(128)).
note $MAX_OPERATION_BYTES :: doc("rust crates/kernel/src/ledger_transaction.rs:45-45 ledger_transaction::MAX_OPERATION_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest operation name a header records.").

def $TRANSFER_REASON :: arrow(unit, [], str).
$TRANSFER_REASON(Unit) := lit(str("transfer")).
note $TRANSFER_REASON :: doc("rust crates/kernel/src/ledger_transaction.rs:39-39 ledger_transaction::TRANSFER_REASON [rules: const-as-unit-arrow] -- The reason of a transfer (LDG-2916, LDG-2917): a transaction of two entries, a debit of the sender and a credit of the recipient, whose amount the programme's declaration of the unit bounds.").

def $approval_refusal :: arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(option(adt(strata.types.PrincipalId, [])), [], option(adt(strata.types.DomainError, []))))).
$approval_refusal(Approver, Actor, ActedFor) := hole(option(adt(strata.types.DomainError, [])), "crates/kernel/src/ledger_transaction.rs:308").
note $approval_refusal :: doc("rust crates/kernel/src/ledger_transaction.rs:308-323 ledger_transaction::approval_refusal -- The refusal of an approval of a held transaction by the person who made it, or by the person it was made for (LDG-2907): `ledger:self-approval`. The header of the held transaction names the actor and the principal acted for, so that no operation can skip the rule. `None` when the approver is neither.").

def $decide :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerTransaction, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])])))).
$decide(State, Tx, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger_transaction.rs:113").
note $decide :: doc("rust crates/kernel/src/ledger_transaction.rs:113-141 ledger_transaction::decide -- Decide the intent `PostLedgerTransaction`: the principal holds `ledger-post`, then [`post`].").

def $leg_key :: arrow(str, [], arrow(int, [], str)).
$leg_key(Key, N) := prim(strAppend, [Key, prim(strAppend, [lit(str(":")), prim(strOfInt, [N])])]).
note $leg_key :: doc("rust crates/kernel/src/ledger_transaction.rs:74-76 ledger_transaction::leg_key [rules: usize-as-int] -- The idempotency key of the entry of leg `n` of the transaction keyed `key`.").

def $leg_request :: arrow(adt(strata.types.LedgerTransaction, []), [], arrow(int, [], adt(strata.types.LedgerPostingRequest, []))).
$leg_request(Tx, N) := case(Tx, [[_, Key, Reason, _, Legs] => (Len is prim(arrLen(adt(strata.types.LedgerLeg, [])), [Legs]), ( prim(intLe, [Len, N]) -> fail(adt(strata.types.LedgerPostingRequest, []), "index out of bounds") ; (Leg is prim(arrGet(adt(strata.types.LedgerLeg, [])), [Legs, N]), case(Leg, [[Lo, Lu, Am, Ls] => con(strata.types.LedgerPostingRequest, [], 'LedgerPostingRequest', [Lo, Lu, Am, app(app(ref(strata.kernel.ledger_transaction.leg_key), Key), N), Reason, con(std.Option, [u64], 'None', []), Ls])])) ))]).
note $leg_request :: doc("rust crates/kernel/src/ledger_transaction.rs:60-71 ledger_transaction::leg_request [rules: usize-as-int] -- The posting that leg `n` of a transaction asks for.").

def $max_legs :: arrow(adt(strata.types.TenantState, []), [], int).
$max_legs(Tenant) := (Ceiling is app(ref(strata.kernel.limits.MAX_LEDGER_TRANSACTION_LEGS), lit(unit)), Id is con(strata.types.SettingId, [], 'SettingId', [app(ref(strata.kernel.ledger_transaction.MAX_LEGS_SETTING), lit(unit))]), Found is app(app(app(ref(strata.kernel.settings.resolve), Tenant), con(strata.types.Principal, [], 'System', [])), Id), case(Found, [[F] => case(F, [[_, V, _, _, _, _] => case(V, [[] => Ceiling, [_] => Ceiling, [N] => ( prim(iCmp(le, i64), [lit(i64(2)), N]) -> app(app(ref(std.int.min, []), prim(iToInt(i64), [N])), Ceiling) ; Ceiling ), [_] => Ceiling, [_] => Ceiling, [_] => Ceiling, [_] => Ceiling])]), [_] => Ceiling])).
note $max_legs :: doc("rust crates/kernel/src/ledger_transaction.rs:89-101 ledger_transaction::max_legs [rules: usize-as-int] -- The most entries a transaction of the tenant may name: its declared maximum, never above the platform's (LDG-2914).").

def $needs :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.LedgerTransaction, []), [], array(adt(strata.types.StateNeed, [])))).
$needs(Tenant, Tx) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/ledger_transaction.rs:79").
note $needs :: doc("rust crates/kernel/src/ledger_transaction.rs:79-85 ledger_transaction::needs [rules: loop-as-recursion] [loops: L81 for carries out: ?; exits exhausted] -- The needs of a transaction: those of each of its legs.").

def $post :: arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.DeltaOp, [])), [], arrow(adt(strata.types.LedgerTransaction, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]))))).
$post(State, Earlier, Tx, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger_transaction.rs:150").
note $post :: doc("rust crates/kernel/src/ledger_transaction.rs:150-157 ledger_transaction::post -- Decide a transaction after the operations `earlier` of the same change, checking no capability. Refusals, each changing nothing: a header that lacks the actor, the operation, the key or the correlation is `ledger:header-incomplete` (LDG-2906); more entries than the tenant allows is `ledger:too-many-legs` (LDG-2914); fewer than two entries, or amounts that do not sum to zero for a unit, is `ledger:unbalanced-transaction` (LDG-2903); a leg that a posting would refuse is refused with the rule of the posting.").

def $post_with :: arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.DeltaOp, [])), [], arrow(adt(strata.types.LedgerTransaction, []), [], arrow(array(option(u64)), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])])))))).
$post_with(State, Earlier, Tx, Corrects, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger_transaction.rs:161").
note $post_with :: doc("rust crates/kernel/src/ledger_transaction.rs:161-302 ledger_transaction::post_with [rules: loop-as-recursion] [loops: L238 for carries sums: map(adt(strata.types.LedgerUnit, []), i128); exits exhausted | L266 for carries evidence: ?, ops: array(adt(strata.types.DeltaOp, [])), events: ?, results: array(adt(strata.types.LedgerPostingResult, [])); exits exhausted, ?] -- [`post`] where leg `n` names the entry `corrects[n]` of its account, when it has one: a reversal (D-8437). A shorter list leaves the later legs correcting nothing.").

def $refuse_with :: arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))))).
$refuse_with(Evidence, Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/ledger_transaction.rs:103").
note $refuse_with :: doc("rust crates/kernel/src/ledger_transaction.rs:103-110 ledger_transaction::refuse_with [rules: into-string-as-str]").

def $reverse_after :: arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.DeltaOp, [])), [], arrow(adt(strata.types.LedgerTransaction, []), [], arrow(str, [], arrow(str, [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]))))))).
$reverse_after(State, Earlier, Original, ReversalKey, Reason, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger_transaction.rs:424").
note $reverse_after :: doc("rust crates/kernel/src/ledger_transaction.rs:424-550 ledger_transaction::reverse_after [rules: loop-as-recursion] [loops: L441 for carries found: ?; exits exhausted, ?, return] -- The reversal of a whole transaction (D-8437, LDG-2969 to LDG-2972): one new transaction of the negated amount of each entry of `original`, each leg naming the entry it corrects, keyed `reversal_key` and posted with the reason `reason`. `original` names the transaction by its key and by the account of each leg (owner, unit and scope; the amounts it carries are not read): the entries are found under the key of each leg, in the change before it or in the snapshot. `reversal_key` is a function of the reference of the reversed transaction alone, never of the request that asks for the reversal, so that a transaction has one reversal whichever request makes it. A reversal asked again with the same reason in a later change replays the first and writes nothing (LDG-2965, LDG-2966). Refusals, each changing nothing: a transaction that holds no entry of one of its legs is `ledger:transaction-not-found`; one whose reversal is already recorded under `reversal_key` with another reason is `ledger:already-reversed`; a reversal that would take a balance below its floor is `ledger:overdraft`; and every refusal of a transaction, the self-adjustment of a leg's own account included, applies to a reversal as to a posting.").

def $transaction_id :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.LedgerTransaction, []), [], str)).
$transaction_id(Tenant, Tx) := hole(str, "crates/kernel/src/ledger_transaction.rs:49").
note $transaction_id :: doc("rust crates/kernel/src/ledger_transaction.rs:49-57 ledger_transaction::transaction_id -- The id of a transaction: a hash of the tenant, the key and the request, so that the same request under the same key is the same transaction.").

def $transfer_check :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.LedgerTransaction, []), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, [])))))).
$transfer_check(Tenant, Tx, Evidence) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/ledger_transaction.rs:329").
note $transfer_check :: doc("rust crates/kernel/src/ledger_transaction.rs:329-407 ledger_transaction::transfer_check [rules: mut-threading] -- The refusal of a transfer the programme does not permit (LDG-2916): `ledger:transfer-not-permitted` when it is not one debit and one credit, when its recipient is its sender or is not an active principal of the tenant, or when its amount is below the minimum or above the maximum that the declaration of its unit sets. The amount of a transfer is that of its credit.").

