module strata.storage_api.scope.

type $CommitScope :: CommitScope(since: adt(strata.storage_api.generation.Generation, []), reads: set(str)).
derive $CommitScope :: [eq].
note $CommitScope :: doc("rust crates/storage-api/src/scope.rs:58 scope::CommitScope -- What a scoped commit's decision read, and the view it read it in.").
type $RebaseBase :: RebaseBase(revision: adt(strata.types.StateRevision, []), next_record: u64, event_seq: u64, generation: adt(strata.storage_api.generation.Generation, [])).
derive $RebaseBase :: [eq].
note $RebaseBase :: doc("rust crates/storage-api/src/scope.rs:132 scope::RebaseBase -- The counters a store holds when it rebases a commit: what the decision is made again with.").
type $Verdict :: Apply() | Rebase() | Conflict().
derive $Verdict :: [eq].
note $Verdict :: doc("rust crates/storage-api/src/scope.rs:146 scope::Verdict -- What the store does with a scoped commit, from what it holds in its write transaction.").

def $CommitScope.keys :: arrow(adt(strata.storage_api.scope.CommitScope, []), [], set(str)).
$CommitScope.keys(Self) := case(Self, [[_, Reads] => (K1 is app(app(app(ref(std.set.insert, [str]), cmp(str)), Reads), app(ref(strata.storage_api.scope.HEADER), lit(unit))), app(app(app(ref(std.set.insert, [str]), cmp(str)), K1), app(ref(strata.storage_api.scope.EVERYTHING), lit(unit))))]).
note $CommitScope.keys :: doc("rust crates/storage-api/src/scope.rs:67-72 scope::CommitScope::keys -- Every key the store compares: the reads with the header and the whole-tenant key.").

def $EVERYTHING :: arrow(unit, [], str).
$EVERYTHING(Unit) := lit(str("")).
note $EVERYTHING :: doc("rust crates/storage-api/src/scope.rs:26-26 scope::EVERYTHING [rules: const-as-unit-arrow] -- The key raised when the whole tenant is replaced (a restore). Every decision reads it.").

def $HEADER :: arrow(unit, [], str).
$HEADER(Unit) := lit(str("#header")).
note $HEADER :: doc("rust crates/storage-api/src/scope.rs:23-23 scope::HEADER [rules: const-as-unit-arrow] -- The key of the tenant's header: schema, members, settings, ledger. Every decision reads it. Not a valid object type id, so it never names a type.").

def $IDEMPOTENCY_BUCKETS :: arrow(unit, [], u64).
$IDEMPOTENCY_BUCKETS(Unit) := lit(u64(256)).
note $IDEMPOTENCY_BUCKETS :: doc("rust crates/storage-api/src/scope.rs:35-35 scope::IDEMPOTENCY_BUCKETS [rules: const-as-unit-arrow] -- How many keys idempotency records are spread over: bounded, so marks stay a few rows.").

def $commit_written_keys :: arrow(adt(strata.storage_api.Commit, []), [], set(str)).
$commit_written_keys(Commit) := case(Commit, [[Delta, _, _, _, Idem, _, _, _, _] => (Keys is app(ref(strata.storage_api.scope.written_keys), Delta), case(Idem, [[] => Keys, [E] => case(E, [[Pr, Ky, _, _, _, _] => app(app(app(ref(std.set.insert, [str]), cmp(str)), Keys), app(app(ref(strata.storage_api.scope.idempotency_key), Pr), Ky))])]))]).
note $commit_written_keys :: doc("rust crates/storage-api/src/scope.rs:111-117 scope::commit_written_keys -- Every key a commit writes: its delta's ([`written_keys`]) and its idempotency record's.").

def $conflict :: arrow(adt(strata.storage_api.Commit, []), [], arrow(option(adt(strata.types.StateRevision, [])), [], arrow(option(adt(strata.storage_api.generation.Generation, [])), [], adt(strata.storage_api.StoreError, [])))).
$conflict(Commit, Found, Held) := case(Commit, [[Delta, _, _, _, _, _, _, _, _] => case(Delta, [[_, Base, _, _, _, _] => con(strata.storage_api.StoreError, [], 'Conflict', [Base, Found, Held])])]).
note $conflict :: doc("rust crates/storage-api/src/scope.rs:190-200 scope::conflict -- The conflict a refused scoped commit reports.").

def $conflicts :: arrow(set(str), [], arrow(set(str), [], bool)).
$conflicts(Earlier, LaterReads) := app(app(ref(std.array.any, [str]), fn(_, K, str, [], bool, prim(boolOr, [prim(boolOr, [prim(strEq, [K, app(ref(strata.storage_api.scope.HEADER), lit(unit))]), prim(strEq, [K, app(ref(strata.storage_api.scope.EVERYTHING), lit(unit))])]), app(app(app(ref(std.set.has, [str]), cmp(str)), LaterReads), K)]))), app(ref(std.set.elements, [str]), Earlier)).
note $conflicts :: doc("rust crates/storage-api/src/scope.rs:123-128 scope::conflicts -- Whether a commit that wrote `earlier` conflicts with a later one that read `later_reads`: only a key the later one read and the earlier one wrote. Writes against writes never conflict (the later commit's write wins, as in the serial order), and neither do two summary deltas.").

def $idempotency_key :: arrow(str, [], arrow(str, [], str)).
$idempotency_key(Scope, Key) := (Hash is prim(arrFold(u8, u64), [app(app(ref(std.array.concat, [u8]), app(app(ref(std.array.concat, [u8]), app(ref(std.str.bytes), Scope)), prim(arrPush(u8), [prim(arrEmpty(u8), []), lit(u8(0))]))), app(ref(std.str.bytes), Key)), lit(u64(14695981039346656037)), fn(_, H, u64, [], arrow(u8, [], u64), fn(_, B, u8, [], u64, prim(iBin(mul, u64), [prim(iBin(xor, u64), [H, prim(iConv(u8, u64), [B])]), lit(u64(1099511628211))])))]), prim(strAppend, [lit(str("#idempotency:")), prim(strOfInt, [prim(u64ToInt, [prim(iBin(rem, u64), [Hash, app(ref(strata.storage_api.scope.IDEMPOTENCY_BUCKETS), lit(unit))])])])])).
note $idempotency_key :: doc("rust crates/storage-api/src/scope.rs:41-49 scope::idempotency_key [rules: loop-as-recursion] [loops: L44 for carries hash: u64; exits exhausted] -- The key of an idempotency record (its scope and key, hashed into one of [`IDEMPOTENCY_BUCKETS`]). A request with a key reads it, since it looked the key up before deciding; a commit that records the key writes it. So two concurrent requests with one key conflict, and the loser looks the key up again and replays the winner's result.").

def $read_keys :: arrow(array(adt(strata.types.StateNeed, [])), [], set(str)).
$read_keys(Needs) := prim(arrFold(adt(strata.types.StateNeed, []), set(str)), [Needs, ref(std.set.empty, [str]), fn(_, Acc, set(str), [], arrow(adt(strata.types.StateNeed, []), [], set(str)), fn(_, Nd, adt(strata.types.StateNeed, []), [], set(str), app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc), case(Nd, [[Obj, _] => app(ref(strata.storage_api.scope.type_key), Obj), [Obj, _, _] => app(ref(strata.storage_api.scope.type_key), Obj), [Obj] => app(ref(strata.storage_api.scope.type_key), Obj), [Obj, _, _] => app(ref(strata.storage_api.scope.type_key), Obj), [Obj, _] => app(ref(strata.storage_api.scope.type_key), Obj), [_] => app(ref(strata.storage_api.scope.HEADER), lit(unit)), [Obj, _, _, _, _, _, _] => app(ref(strata.storage_api.scope.type_key), Obj), [Obj, _, _, _, _, _, _] => app(ref(strata.storage_api.scope.type_key), Obj), [Nm] => app(ref(strata.storage_api.scope.summary_key), Nm)]))))]).
note $read_keys :: doc("rust crates/storage-api/src/scope.rs:77-92 scope::read_keys [rules: iterator-as-array] -- The keys a decision that loaded `needs` read: the object type of every need (a record need too, so the granularity is the type), and the header for the ledger.").

def $summary_key :: arrow(str, [], str).
$summary_key(Name) := prim(strAppend, [lit(str("#summary:")), Name]).
note $summary_key :: doc("rust crates/storage-api/src/scope.rs:30-32 scope::summary_key -- The key of a maintained summary. A commit that applies a delta to it writes it; a decision that reads its value must list it among its reads.").

def $type_key :: arrow(adt(strata.types.ObjectTypeId, []), [], str).
$type_key(Object) := case(Object, [[S] => S]).
note $type_key :: doc("rust crates/storage-api/src/scope.rs:52-54 scope::type_key -- The key of an object type.").

def $written_keys :: arrow(adt(strata.types.StateDelta, []), [], set(str)).
$written_keys(Delta) := prim(arrFold(adt(strata.types.DeltaOp, []), set(str)), [case(Delta, [[_, _, _, _, _, Ops] => Ops]), ref(std.set.empty, [str]), fn(_, Acc, set(str), [], arrow(adt(strata.types.DeltaOp, []), [], set(str)), fn(_, Op, adt(strata.types.DeltaOp, []), [], set(str), app(app(app(ref(std.set.insert, [str]), cmp(str)), Acc), case(Op, [[_] => app(ref(strata.storage_api.scope.HEADER), lit(unit)), [_] => app(ref(strata.storage_api.scope.HEADER), lit(unit)), [_, _] => app(ref(strata.storage_api.scope.HEADER), lit(unit)), [V] => app(ref(strata.storage_api.scope.type_key), case(V, [[_, Obj, _, _, _, _, _] => Obj])), [Obj, _] => app(ref(strata.storage_api.scope.type_key), Obj), [_] => app(ref(strata.storage_api.scope.HEADER), lit(unit)), [_, _, _] => app(ref(strata.storage_api.scope.HEADER), lit(unit)), [_, _] => app(ref(strata.storage_api.scope.HEADER), lit(unit)), [_] => app(ref(strata.storage_api.scope.HEADER), lit(unit)), [V] => app(ref(strata.storage_api.scope.summary_key), case(V, [[S, _, _] => S]))]))))]).
note $written_keys :: doc("rust crates/storage-api/src/scope.rs:97-108 scope::written_keys -- The keys a delta writes: the object type of every record it puts or deletes, its [`summary_key`] for a summary delta (never the header, so that deltas commute), and the header for anything else. A store marks each with the generation the commit produces.").

