module strata.storage_api.writer.

type $Outcome :: Outcome(results: array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), fenced: bool, transactions: int).
note $Outcome :: doc("rust crates/storage-api/src/writer.rs:64 writer::Outcome -- What [`execute_batch`] did with the jobs it was given, in their order.").
type $Round :: Round(results: array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), fenced: bool, transactions: int).
note $Round :: doc("rust crates/storage-api/src/writer.rs:129 writer::Round -- The answers of one round: for a prefix of the jobs, at least one.").
type $Decided :: Member(adt(strata.types.TransitionResult, []), adt(strata.storage_api.Commit, [])) | Answered(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])).
note $Decided :: doc("rust crates/storage-api/src/writer.rs:146 writer::Decided -- What a job of a batch came to before the commit.").
type $Written :: Yes(array(adt(strata.storage_api.Receipt, []))) | No() | Unknown().
note $Written :: doc("rust crates/storage-api/src/writer.rs:583 writer::Written -- What a failed write transaction did, as the tenant's journal tells it.").

def $FENCED :: arrow(unit, [], str).
$FENCED(Unit) := lit(str("the tenant is now written by another writer; nothing was committed, send the request again")).
note $FENCED :: doc("rust crates/storage-api/src/writer.rs:77-78 writer::FENCED [rules: const-as-unit-arrow]").

def $MAX_ATTEMPTS :: arrow(unit, [], int).
$MAX_ATTEMPTS(Unit) := lit(int(8)).
note $MAX_ATTEMPTS :: doc("rust crates/storage-api/src/writer.rs:50-50 writer::MAX_ATTEMPTS [rules: const-as-unit-arrow, usize-as-int] -- How often a batch is decided again after a commit outside the writer replaced its generation.").

def $MAX_BATCH :: arrow(unit, [], int).
$MAX_BATCH(Unit) := lit(int(256)).
note $MAX_BATCH :: doc("rust crates/storage-api/src/writer.rs:48-48 writer::MAX_BATCH [rules: const-as-unit-arrow, usize-as-int] -- The most intents one batch decides.").

def $MAX_NEED_ROUNDS :: arrow(unit, [], int).
$MAX_NEED_ROUNDS(Unit) := lit(int(32)).
note $MAX_NEED_ROUNDS :: doc("rust crates/storage-api/src/writer.rs:52-52 writer::MAX_NEED_ROUNDS [rules: const-as-unit-arrow, usize-as-int] -- How many rounds of loading what a decision found missing one batch may take.").

def $Round.one :: arrow(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])]), [], arrow(int, [], adt(strata.storage_api.writer.Round, []))).
$Round.one(Result, Transactions) := con(strata.storage_api.writer.Round, [], 'Round', [prim(arrPush(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), [prim(arrEmpty(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), []), Result]), lit(bool(false)), Transactions]).
note $Round.one :: doc("rust crates/storage-api/src/writer.rs:136-142 writer::Round::one [rules: usize-as-int]").

def $expired :: arrow(unit, [], adt(strata.storage_api.ExecuteError, [])).
$expired(Unit) := con(strata.storage_api.ExecuteError, [], 'Store', [con(strata.storage_api.StoreError, [], 'Unavailable', [lit(str("the request's deadline passed before the change was committed; nothing was committed"))])]).
note $expired :: doc("rust crates/storage-api/src/writer.rs:160-165 writer::expired").

def $fenced_error :: arrow(unit, [], adt(strata.storage_api.ExecuteError, [])).
$fenced_error(Unit) := con(strata.storage_api.ExecuteError, [], 'Store', [con(strata.storage_api.StoreError, [], 'Unavailable', [app(ref(strata.storage_api.writer.FENCED), lit(unit))])]).
note $fenced_error :: doc("rust crates/storage-api/src/writer.rs:73-75 writer::fenced_error -- The refusal of an intent that was not committed because another writer now holds the tenant.").

def $hazards :: arrow(set(adt(strata.types.StateNeed, [])), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], set(str)))).
$hazards(Needs, Intent, Ctx) := (Keys0 is prim(arrFold(adt(strata.types.StateNeed, []), set(str)), [app(ref(std.set.elements, [adt(strata.types.StateNeed, [])]), Needs), app(app(app(ref(std.set.insert, [str]), cmp(str)), app(app(app(ref(std.set.insert, [str]), cmp(str)), ref(std.set.empty, [str])), app(ref(strata.storage_api.scope.HEADER), lit(unit)))), app(ref(strata.storage_api.scope.EVERYTHING), lit(unit))), fn(_, Acc, set(str), [], arrow(adt(strata.types.StateNeed, []), [], set(str)), fn(_, Nd, adt(strata.types.StateNeed, []), [], set(str), case(Nd, [[_, _] => Acc, [_, _, _] => Acc, [_] => Acc, [Obj, _, _] => app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc), app(ref(strata.storage_api.scope.type_key), Obj)), [_, _] => Acc, [_] => app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc), app(ref(strata.storage_api.scope.HEADER), lit(unit))), [Obj, _, _, _, _, _, _] => app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc), app(ref(strata.storage_api.scope.type_key), Obj)), [Obj, _, _, _, _, _, _] => app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc), app(ref(strata.storage_api.scope.type_key), Obj)), [Nm] => app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc), app(ref(strata.storage_api.scope.summary_key), Nm))])))]), case(Ctx, [[_, _, _, _, _, _, IdemK, _, _, _] => case(IdemK, [[] => Keys0, [K] => app(app(app(ref(std.set.insert, [str]), cmp(str)), Keys0), app(app(ref(strata.storage_api.scope.idempotency_key), app(app(ref(strata.storage_api.idempotency_scope_for), Intent), Ctx)), K))])])).
note $hazards :: doc("rust crates/storage-api/src/writer.rs:169-196 writer::hazards [rules: loop-as-recursion] [loops: L173 for carries keys: set(str); exits exhausted] -- The keys a decision reads that the overlay of earlier deltas cannot stand in for: an earlier write to one of them closes the batch.").

def $invalid_key :: arrow(unit, [], adt(strata.storage_api.ExecuteError, [])).
$invalid_key(Unit) := con(strata.storage_api.ExecuteError, [], 'Domain', [app(app(ref(strata.kernel.intent.DomainError.new), con(strata.types.ErrorKind, [], 'InvalidIntent', [])), prim(strAppend, [lit(str("an idempotency key is 1 to ")), prim(strAppend, [prim(strOfInt, [app(ref(strata.storage_api.MAX_IDEMPOTENCY_KEY_LEN), lit(unit))]), lit(str(" visible ASCII characters"))])]))]).
note $invalid_key :: doc("rust crates/storage-api/src/writer.rs:153-158 writer::invalid_key").

def $is_fenced :: arrow(adt(strata.storage_api.ExecuteError, []), [], bool).
$is_fenced(Error) := case(Error, [[_] => lit(bool(false)), [S] => case(S, [[_, _, _] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [M] => prim(strEq, [M, app(ref(strata.storage_api.writer.FENCED), lit(unit))]), [_] => lit(bool(false))])]).
note $is_fenced :: doc("rust crates/storage-api/src/writer.rs:82-84 writer::is_fenced -- Whether `error` is [`fenced_error`]: the intent was certainly not committed, so a writer that takes the tenant back may decide it again.").

def $outcome_unknown :: arrow(unit, [], adt(strata.storage_api.ExecuteError, [])).
$outcome_unknown(Unit) := con(strata.storage_api.ExecuteError, [], 'Store', [con(strata.storage_api.StoreError, [], 'Corrupt', [lit(str("the store failed while writing this change and could not be read back; it may or may not have been committed (send it again with the same idempotency key)"))])]).
note $outcome_unknown :: doc("rust crates/storage-api/src/writer.rs:595-599 writer::outcome_unknown -- The answer to an intent whose commit may or may not have been made: the store failed while writing it and could not then be read. A retry with the same idempotency key is answered with the first result if there was one.").

def $up_to_first_member :: arrow(array(adt(strata.storage_api.writer.Decided, [])), [], arrow(adt(strata.storage_api.ExecuteError, []), [], array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])))).
$up_to_first_member(Decided, Failed) := (Folded is prim(arrFold(adt(strata.storage_api.writer.Decided, []), adt(std.Tuple2, [array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), bool])), [Decided, con(std.Tuple2, [array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), bool], 'Mk', [prim(arrEmpty(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), []), lit(bool(false))]), fn(_, Acc, adt(std.Tuple2, [array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), bool]), [], arrow(adt(strata.storage_api.writer.Decided, []), [], adt(std.Tuple2, [array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), bool])), fn(_, Dd, adt(strata.storage_api.writer.Decided, []), [], adt(std.Tuple2, [array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), bool]), case(Acc, [[Rs, Stop] => (Stop -> Acc ; case(Dd, [[_, _] => con(std.Tuple2, [array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), bool], 'Mk', [prim(arrPush(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), [Rs, con(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])], 'Err', [Failed])]), lit(bool(true))]), [A] => con(std.Tuple2, [array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), bool], 'Mk', [prim(arrPush(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])), [Rs, A]), lit(bool(false))])]))])))]), case(Folded, [[Rs, _] => Rs])).
note $up_to_first_member :: doc("rust crates/storage-api/src/writer.rs:565-580 writer::up_to_first_member [rules: loop-as-recursion] [loops: L570 for carries results: array(adt(strata.types.Result, [adt(strata.storage_api.Executed, []), adt(strata.storage_api.ExecuteError, [])])); exits exhausted, break] -- The answers of a round whose commit was not made: those decided before the first member (on committed state, so they stand), and `failed` for the first member. What came after it was decided on that member's uncommitted change, so it is left to the next round.").

