module strata.kernel.ledger.

type $Limits :: Limits(floor: option(i64), cap: option(i64), period_cap: option(tuple(u64, adt(strata.types.LedgerPeriod, []))), period_additions_only: bool).
derive $Limits :: [eq].
note $Limits :: doc("rust crates/kernel/src/ledger.rs:236 ledger::Limits -- The limits that apply to one account: each of the account's own limits, and the limit of its unit for each one the account does not set (LDG-012). A cap per period and its period are one limit.").
type $Posted :: Posted(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), result: adt(strata.types.LedgerPostingResult, []), evidence: array(adt(strata.types.Check, []))).
derive $Posted :: [eq].
note $Posted :: doc("rust crates/kernel/src/ledger.rs:318 ledger::Posted -- What an accepted posting adds to the change that causes it: the delta operations (the new header, then the entry), the event, the result and the checks that passed. A posting that repeats a key with the same request adds no operation and no event and answers with the first entry (`result.replayed`, LDG-006).").
type $Decided :: Decided(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), evidence: array(adt(strata.types.Check, [])), output: adt(strata.types.Output, [])).
note $Decided :: doc("rust crates/kernel/src/ledger.rs:943 ledger::Decided -- What a `PostLedger` intent adds to its transition.").
type $Anonymised :: Anonymised(accounts: u64, entries: u64).
derive $Anonymised :: [eq].
note $Anonymised :: doc("rust crates/kernel/src/ledger.rs:1235 ledger::Anonymised -- What an erasure cleared: the accounts it took the owner from and the entries it took `caused_by` from.").
type $Reach :: Everything() | Policies().
derive $Reach :: [eq].
note $Reach :: doc("rust crates/kernel/src/ledger.rs:1880 ledger::Reach -- How a reader reaches the accounts it may read (D-6550, [`ledger_policy`]).").
type $Replay :: Replay(sum: i64, last: u64, gap: option(u64), overflow: bool).
derive $Replay :: [eq].
note $Replay :: doc("rust crates/kernel/src/ledger.rs:2372 ledger::Replay -- The replay of the journal of one account, fed page by page, so that an operator can compare a stored balance with the sum of its entries without holding the journal (CT-287, LDG-019, LDG-020).").

def $DAY_MS :: arrow(unit, [], i64).
$DAY_MS(Unit) := lit(i64(86400000)).
note $DAY_MS :: doc("rust crates/kernel/src/ledger.rs:71-71 ledger::DAY_MS [rules: const-as-unit-arrow]").

def $DEFAULT_ENTRY_PAGE :: arrow(unit, [], u32).
$DEFAULT_ENTRY_PAGE(Unit) := lit(u32(50)).
note $DEFAULT_ENTRY_PAGE :: doc("rust crates/kernel/src/ledger.rs:2016-2016 ledger::DEFAULT_ENTRY_PAGE [rules: const-as-unit-arrow] -- The page size of an entry listing that names none, and the largest it may name (CT-283).").

def $DEFAULT_RANK_PAGE :: arrow(unit, [], u32).
$DEFAULT_RANK_PAGE(Unit) := lit(u32(20)).
note $DEFAULT_RANK_PAGE :: doc("rust crates/kernel/src/ledger.rs:2019-2019 ledger::DEFAULT_RANK_PAGE [rules: const-as-unit-arrow] -- The page size of a ranked listing that names none, and the largest it may name (CT-809).").

def $HOUR_MS :: arrow(unit, [], i64).
$HOUR_MS(Unit) := lit(i64(3600000)).
note $HOUR_MS :: doc("rust crates/kernel/src/ledger.rs:70-70 ledger::HOUR_MS [rules: const-as-unit-arrow]").

def $LEDGER_CONFIGURE :: arrow(unit, [], str).
$LEDGER_CONFIGURE(Unit) := lit(str("ledger-configure")).
note $LEDGER_CONFIGURE :: doc("rust crates/kernel/src/ledger.rs:60-60 ledger::LEDGER_CONFIGURE [rules: const-as-unit-arrow] -- The capability of declaring units, pools and limits (CT-284 to CT-286, CT-811).").

def $LEDGER_POST :: arrow(unit, [], str).
$LEDGER_POST(Unit) := lit(str("ledger-post")).
note $LEDGER_POST :: doc("rust crates/kernel/src/ledger.rs:53-53 ledger::LEDGER_POST [rules: const-as-unit-arrow] -- The capability of a direct posting (CT-281).").

def $LEDGER_READ :: arrow(unit, [], str).
$LEDGER_READ(Unit) := lit(str("ledger-read")).
note $LEDGER_READ :: doc("rust crates/kernel/src/ledger.rs:55-55 ledger::LEDGER_READ [rules: const-as-unit-arrow] -- The capability of reading any account and the definitions (CT-282, CT-283, CT-809, CT-810).").

def $LEDGER_READ_OWN :: arrow(unit, [], str).
$LEDGER_READ_OWN(Unit) := lit(str("ledger-read-own")).
note $LEDGER_READ_OWN :: doc("rust crates/kernel/src/ledger.rs:58-58 ledger::LEDGER_READ_OWN [rules: const-as-unit-arrow] -- The capability of reading one's own accounts (CT-807, CT-808); every signed-in person holds it (D-6550).").

def $MAX_ENTRY_PAGE :: arrow(unit, [], u32).
$MAX_ENTRY_PAGE(Unit) := lit(u32(100)).
note $MAX_ENTRY_PAGE :: doc("rust crates/kernel/src/ledger.rs:2017-2017 ledger::MAX_ENTRY_PAGE [rules: const-as-unit-arrow]").

def $MAX_POOL_DEPTH :: arrow(unit, [], int).
$MAX_POOL_DEPTH(Unit) := lit(int(8)).
note $MAX_POOL_DEPTH :: doc("rust crates/kernel/src/ledger.rs:1460-1460 ledger::MAX_POOL_DEPTH [rules: const-as-unit-arrow, usize-as-int] -- The most pools in one chain of parents, the pool itself included (LDG-2909).").

def $MAX_RANK_PAGE :: arrow(unit, [], u32).
$MAX_RANK_PAGE(Unit) := lit(u32(100)).
note $MAX_RANK_PAGE :: doc("rust crates/kernel/src/ledger.rs:2020-2020 ledger::MAX_RANK_PAGE [rules: const-as-unit-arrow]").

def $PERIODS :: arrow(unit, [], array(adt(strata.types.LedgerPeriod, []))).
$PERIODS(Unit) := hole(array(adt(strata.types.LedgerPeriod, [])), "crates/kernel/src/ledger.rs:63").
note $PERIODS :: doc("rust crates/kernel/src/ledger.rs:63-68 ledger::PERIODS [rules: const-as-unit-arrow] -- The four calendar periods, in the order an account header keeps their credits.").

def $Replay.agrees :: arrow(adt(strata.kernel.ledger.Replay, []), [], arrow(i64, [], arrow(u64, [], bool))).
$Replay.agrees(Self, Stored, LastSequence) := hole(bool, "crates/kernel/src/ledger.rs:2409").
note $Replay.agrees :: doc("rust crates/kernel/src/ledger.rs:2409-2411 ledger::Replay::agrees -- Whether the journal replays to `stored` with no gap, and the last number is `last_sequence`.").

def $Replay.feed :: arrow(adt(strata.kernel.ledger.Replay, []), [], arrow(array(adt(strata.types.LedgerEntry, [])), [], adt(strata.kernel.ledger.Replay, []))).
$Replay.feed(Self, Entries) := hole(adt(strata.kernel.ledger.Replay, []), "crates/kernel/src/ledger.rs:2386").
note $Replay.feed :: doc("rust crates/kernel/src/ledger.rs:2386-2406 ledger::Replay::feed [rules: loop-as-recursion, mut-threading] [loops: L2387 for carries nothing; exits exhausted, return] -- Feed entries in the order of their numbers. After a gap the sum is no longer extended, so that a gap is reported and not summed over (LDG-019).").

def $account_id :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], adt(strata.types.LedgerAccountId, []))))).
$account_id(Tenant, Owner, Unit, Scope) := hole(adt(strata.types.LedgerAccountId, []), "crates/kernel/src/ledger.rs:79").
note $account_id :: doc("rust crates/kernel/src/ledger.rs:79-102 ledger::account_id -- The id of the account of `owner`, `unit` and `scope` in `tenant` (D-5001, D-6551): the first sixteen bytes of the SHA-256 of their canonical encoding, written as a UUID of version 8. The same four always give the same id, and nothing random is drawn (K-11).").

def $account_key :: arrow(adt(strata.types.LedgerAccountId, []), [], str).
$account_key(Account) := case(Account, [[U0] => case(U0, [[T1] => T1])]).
note $account_key :: doc("rust crates/kernel/src/ledger.rs:105-107 ledger::account_key -- The key of an account in [`LedgerState`]: the text of its id.").

def $account_limit :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], option(adt(strata.types.LedgerLimit, [])))))).
$account_limit(Tenant, Owner, Unit, Scope) := hole(option(adt(strata.types.LedgerLimit, [])), "crates/kernel/src/ledger.rs:258").
note $account_limit :: doc("rust crates/kernel/src/ledger.rs:258-273 ledger::account_limit -- The account limit of `owner`, `unit` and `scope` the snapshot holds, if there is one. Account limits live in the ledger's own storage and load by their own need ([`LedgerNeed::Limit`]), so that a decision loads the limit of its account and no other (D-6554, LDG-1550).").

def $accounts_of :: arrow(adt(strata.types.TenantState, []), [], array(adt(strata.types.LedgerAccount, []))).
$accounts_of(Tenant) := hole(array(adt(strata.types.LedgerAccount, [])), "crates/kernel/src/ledger.rs:1867").
note $accounts_of :: doc("rust crates/kernel/src/ledger.rs:1867-1873 ledger::accounts_of [rules: iterator-as-array]").

def $anonymise :: arrow(adt(strata.types.LedgerState, []), [], arrow(adt(strata.types.PrincipalId, []), [], tuple(adt(strata.kernel.ledger.Anonymised, []), adt(strata.types.LedgerState, [])))).
$anonymise(Ledger, Principal) := case(Ledger, [[Accounts, Entries, Limits0] => (AccArr is app(ref(std.map.entries, [str, adt(strata.types.LedgerAccount, [])]), Accounts), EntArr is app(ref(std.map.entries, [str, array(adt(strata.types.LedgerEntry, []))]), Entries), NOwned is prim(u64OfInt, [prim(arrLen(adt(std.Tuple2, [str, adt(strata.types.LedgerAccount, [])])), [app(app(ref(std.array.filter, [adt(std.Tuple2, [str, adt(strata.types.LedgerAccount, [])])]), fn(F1, Pr, adt(std.Tuple2, [str, adt(strata.types.LedgerAccount, [])]), [], bool, case(Pr, [[K, A] => case(A, [[Id, Ow, Un, Sc, Ba, Se, Op, Pe, Bu, He] => case(Ow, [[] => lit(bool(false)), [O2] => case(O2, [[P3] => app(app(eq(adt(strata.types.PrincipalId, [])), P3), Principal), [_] => lit(bool(false))])])])]))), AccArr)])]), Total is prim(arrFold(adt(std.Tuple2, [str, array(adt(strata.types.LedgerEntry, []))]), int), [EntArr, lit(int(0)), fn(F4, Acc4, int, [], arrow(adt(std.Tuple2, [str, array(adt(strata.types.LedgerEntry, []))]), [], int), fn(G4, Pr4, adt(std.Tuple2, [str, array(adt(strata.types.LedgerEntry, []))]), [], int, prim(intAdd, [Acc4, prim(arrLen(adt(strata.types.LedgerEntry, [])), [app(app(ref(std.array.filter, [adt(strata.types.LedgerEntry, [])]), fn(F3, E3, adt(strata.types.LedgerEntry, []), [], bool, case(E3, [[_, _, _, _, _, Cb3, _, _, _, _, _] => case(Cb3, [[] => lit(bool(false)), [P7] => app(app(eq(adt(strata.types.PrincipalId, [])), P7), Principal)])]))), case(Pr4, [[_, Arr4] => Arr4]))])])))]), Accs is app(app(ref(std.map.of_entries, [str, adt(strata.types.LedgerAccount, [])]), cmp(str)), prim(arrMap(adt(std.Tuple2, [str, adt(strata.types.LedgerAccount, [])]), adt(std.Tuple2, [str, adt(strata.types.LedgerAccount, [])])), [AccArr, fn(F2, Pr2, adt(std.Tuple2, [str, adt(strata.types.LedgerAccount, [])]), [], adt(std.Tuple2, [str, adt(strata.types.LedgerAccount, [])]), case(Pr2, [[K2, A2] => case(A2, [[Id, Ow, Un, Sc, Ba, Se, Op, Pe, Bu, He] => con(std.Tuple2, [str, adt(strata.types.LedgerAccount, [])], 'Mk', [K2, con(strata.types.LedgerAccount, [], 'LedgerAccount', [Id, (case(Ow, [[] => lit(bool(false)), [O4] => case(O4, [[P5] => app(app(eq(adt(strata.types.PrincipalId, [])), P5), Principal), [_] => lit(bool(false))])]) -> con(std.Option, [adt(strata.types.LedgerOwner, [])], 'None', []) ; Ow), Un, Sc, Ba, Se, Op, Pe, Bu, He])])])]))])), Ents is app(app(ref(std.map.of_entries, [str, array(adt(strata.types.LedgerEntry, []))]), cmp(str)), prim(arrMap(adt(std.Tuple2, [str, array(adt(strata.types.LedgerEntry, []))]), adt(std.Tuple2, [str, array(adt(strata.types.LedgerEntry, []))])), [EntArr, fn(F5, Pr5, adt(std.Tuple2, [str, array(adt(strata.types.LedgerEntry, []))]), [], adt(std.Tuple2, [str, array(adt(strata.types.LedgerEntry, []))]), case(Pr5, [[K5, Arr5] => con(std.Tuple2, [str, array(adt(strata.types.LedgerEntry, []))], 'Mk', [K5, prim(arrMap(adt(strata.types.LedgerEntry, []), adt(strata.types.LedgerEntry, [])), [Arr5, fn(F6, E6, adt(strata.types.LedgerEntry, []), [], adt(strata.types.LedgerEntry, []), case(E6, [[Ac6, Sq6, Am6, Ik6, Rs6, Cb6, At6, Co6, Tr6, Ph6, Hs6] => con(strata.types.LedgerEntry, [], 'LedgerEntry', [Ac6, Sq6, Am6, Ik6, Rs6, (case(Cb6, [[] => lit(bool(false)), [P6] => app(app(eq(adt(strata.types.PrincipalId, [])), P6), Principal)]) -> con(std.Option, [adt(strata.types.PrincipalId, [])], 'None', []) ; Cb6), At6, Co6, Tr6, Ph6, Hs6])]))])])]))])), Lims is case(Limits0, [[] => con(std.Option, [array(adt(strata.types.LedgerLimit, []))], 'None', []), [Ls] => con(std.Option, [array(adt(strata.types.LedgerLimit, []))], 'Some', [app(app(ref(std.array.filter, [adt(strata.types.LedgerLimit, [])]), fn(F7, L7, adt(strata.types.LedgerLimit, []), [], bool, prim(boolNot, [case(L7, [[_, Ow7, _, _, _, _, _, _] => case(Ow7, [[] => lit(bool(false)), [O8] => case(O8, [[P9] => app(app(eq(adt(strata.types.PrincipalId, [])), P9), Principal), [_] => lit(bool(false))])])])]))), Ls)])]), con(std.Tuple2, [adt(strata.kernel.ledger.Anonymised, []), adt(strata.types.LedgerState, [])], 'Mk', [con(strata.kernel.ledger.Anonymised, [], 'Anonymised', [NOwned, prim(u64OfInt, [Total])]), con(strata.types.LedgerState, [], 'LedgerState', [Accs, Ents, Lims])]))]).
note $anonymise :: doc("rust crates/kernel/src/ledger.rs:1243-1265 ledger::anonymise [rules: loop-as-recursion, mut-threading] [loops: L1245 for carries done: tuple(adt(strata.kernel.ledger.Anonymised, []), adt(strata.types.LedgerState, [])); exits exhausted | L1252 for carries done: tuple(adt(strata.kernel.ledger.Anonymised, []), adt(strata.types.LedgerState, [])); exits exhausted] -- Clear `principal` from the accounts it owns and the entries it caused, keeping every amount, key, reason, number, time and balance (LDG-027, LDG-028, D-5012). Account ids stay as they were derived. The memory store calls it; the SQLite adapter does the same in SQL.").

def $apply :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.LedgerDelta, []), [], adt(strata.types.TenantState, []))).
$apply(Tenant, Op) := hole(adt(strata.types.TenantState, []), "crates/kernel/src/ledger.rs:1033").
note $apply :: doc("rust crates/kernel/src/ledger.rs:1033-1065 ledger::apply [rules: mut-threading] -- Apply one ledger change to a tenant state (`apply_delta`). A header replaces the stored one; an entry is added after the entries of its account. Nothing rewrites or removes an entry.").

def $apply_change :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply_change(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/ledger.rs:1315").
note $apply_change :: doc("rust crates/kernel/src/ledger.rs:1315-1403 ledger::apply_change [rules: mut-threading] -- Apply one ledger schema change to a working copy and describe it (`apply_change`). Declaring a unit, a pool or a limit again replaces it (CT-284 to CT-286); removing one that is not declared is refused. Whether an account still names a unit or a pool is checked by [`check_removals`], which can see the accounts.").

def $balance_needs :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], array(adt(strata.types.StateNeed, [])))))).
$balance_needs(Tenant, Owner, Unit, Scope) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/ledger.rs:1959").
note $balance_needs :: doc("rust crates/kernel/src/ledger.rs:1959-1968 ledger::balance_needs -- The needs of a read of one account's balance.").

def $balance_of :: arrow(adt(strata.types.LedgerAccount, []), [], adt(strata.types.LedgerBalance, [])).
$balance_of(Account) := case(Account, [[Id, _, Un, Sc, Ba, Se, _, _, _, _] => con(strata.types.LedgerBalance, [], 'LedgerBalance', [Id, Un, Ba, Se, case(Sc, [[V10] => (prim(strEq, [V10, lit(str(""))]) -> con(std.Option, [adt(strata.types.LedgerScope, [])], 'None', []) ; con(std.Option, [adt(strata.types.LedgerScope, [])], 'Some', [Sc]))])])]).
note $balance_of :: doc("rust crates/kernel/src/ledger.rs:914-922 ledger::balance_of -- The balance answer of a header.").

def $check_limits :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, [])))))).
$check_limits(Lookup, Changes, Evidence) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/ledger.rs:1782").
note $check_limits :: doc("rust crates/kernel/src/ledger.rs:1782-1859 ledger::check_limits [rules: loop-as-recursion, mut-threading] [loops: L1788 for carries held: option(array(adt(strata.types.LedgerLimit, []))), evidence: array(adt(strata.types.Check, [])); exits exhausted, continue, return] -- The checks of the limits of single accounts among `changes`, which live in the ledger's storage and not in the schema (WG-5172): setting one past the ceiling of [`limits::MAX_LEDGER_ACCOUNT_LIMITS`] is refused with `LimitExceeded` (LDG-1550, \"too-many\"), and removing one that is not set is refused with `InvalidSchema`. The count includes the limits the changes before it in the same request set or remove.").

def $check_removals :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, [])))))).
$check_removals(Lookup, Changes, Evidence) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/ledger.rs:1737").
note $check_removals :: doc("rust crates/kernel/src/ledger.rs:1737-1775 ledger::check_removals [rules: loop-as-recursion, mut-threading] [loops: L1743 for carries evidence: array(adt(strata.types.Check, [])); exits exhausted, continue, return] -- LDG-1549: a unit or a pool that an account names is not removed. Refused with `StillReferenced`, after the checks in `evidence`. Also the checks of the limits of single accounts among the changes ([`check_limits`]).").

def $civil_month :: arrow(i64, [], tuple(i64, i64)).
$civil_month(Days) := (Z is prim(iBin(add, i64), [Days, lit(i64(719468))]), Era is prim(iOfInt(i64), [app(app(ref(std.int.div_euclid, []), prim(iToInt(i64), [Z])), lit(int(146097)))]), Doe is prim(iBin(sub, i64), [Z, prim(iBin(mul, i64), [Era, lit(i64(146097))])]), Yoe is prim(iBin(div, i64), [prim(iBin(sub, i64), [prim(iBin(add, i64), [prim(iBin(sub, i64), [Doe, prim(iBin(div, i64), [Doe, lit(i64(1460))])]), prim(iBin(div, i64), [Doe, lit(i64(36524))])]), prim(iBin(div, i64), [Doe, lit(i64(146096))])]), lit(i64(365))]), Doy is prim(iBin(sub, i64), [Doe, prim(iBin(sub, i64), [prim(iBin(add, i64), [prim(iBin(mul, i64), [lit(i64(365)), Yoe]), prim(iBin(div, i64), [Yoe, lit(i64(4))])]), prim(iBin(div, i64), [Yoe, lit(i64(100))])])]), Mp is prim(iBin(div, i64), [prim(iBin(add, i64), [prim(iBin(mul, i64), [lit(i64(5)), Doy]), lit(i64(2))]), lit(i64(153))]), MonthV is ( prim(iCmp(lt, i64), [Mp, lit(i64(10))]) -> prim(iBin(add, i64), [Mp, lit(i64(3))]) ; prim(iBin(sub, i64), [Mp, lit(i64(9))]) ), YearV is prim(iBin(add, i64), [prim(iBin(add, i64), [Yoe, prim(iBin(mul, i64), [Era, lit(i64(400))])]), ( prim(iCmp(le, i64), [MonthV, lit(i64(2))]) -> lit(i64(1)) ; lit(i64(0)) )]), con(std.Tuple2, [i64, i64], 'Mk', [YearV, MonthV])).
note $civil_month :: doc("rust crates/kernel/src/ledger.rs:187-197 ledger::civil_month -- The civil year and month of a count of days since 1970-01-01.").

def $credits_in :: arrow(adt(strata.types.LedgerAccount, []), [], arrow(adt(strata.types.LedgerPeriod, []), [], arrow(adt(strata.types.Timestamp, []), [], u64))).
$credits_in(Account, Period, At) := case(Account, [[_, _, _, _, _, _, _, Periods, _, _] => (Start is app(app(ref(strata.kernel.ledger.period_start), Period), At), Found is prim(arrFold(adt(strata.types.LedgerPeriodTotal, []), option(adt(strata.types.LedgerPeriodTotal, []))), [Periods, con(std.Option, [adt(strata.types.LedgerPeriodTotal, [])], 'None', []), fn(_, Acc, option(adt(strata.types.LedgerPeriodTotal, [])), [], arrow(adt(strata.types.LedgerPeriodTotal, []), [], option(adt(strata.types.LedgerPeriodTotal, []))), fn(_, Tot, adt(strata.types.LedgerPeriodTotal, []), [], option(adt(strata.types.LedgerPeriodTotal, [])), case(Acc, [[] => case(Tot, [[TP, TS2, _] => ( prim(boolAnd, [app(app(eq(adt(strata.types.LedgerPeriod, [])), TP), Period), app(app(eq(adt(strata.types.Timestamp, [])), TS2), Start)]) -> con(std.Option, [adt(strata.types.LedgerPeriodTotal, [])], 'Some', [Tot]) ; con(std.Option, [adt(strata.types.LedgerPeriodTotal, [])], 'None', []) )]), [_] => Acc])))]), case(Found, [[] => lit(u64(0)), [Tot2] => case(Tot2, [[_, _, C] => C])]))]).
note $credits_in :: doc("rust crates/kernel/src/ledger.rs:220-227 ledger::credits_in -- The credits an account has posted in the calendar `period` that contains `at`.").

def $days_from_civil :: arrow(i64, [], arrow(i64, [], arrow(i64, [], i64))).
$days_from_civil(Year, Month, Day) := (Yv is ( prim(iCmp(le, i64), [Month, lit(i64(2))]) -> prim(iBin(sub, i64), [Year, lit(i64(1))]) ; Year ), Era is prim(iOfInt(i64), [app(app(ref(std.int.div_euclid, []), prim(iToInt(i64), [Yv])), lit(int(400)))]), Yoe is prim(iBin(sub, i64), [Yv, prim(iBin(mul, i64), [Era, lit(i64(400))])]), Mp is prim(iBin(rem, i64), [prim(iBin(add, i64), [Month, lit(i64(9))]), lit(i64(12))]), Doy is prim(iBin(sub, i64), [prim(iBin(add, i64), [prim(iBin(div, i64), [prim(iBin(add, i64), [prim(iBin(mul, i64), [lit(i64(153)), Mp]), lit(i64(2))]), lit(i64(5))]), Day]), lit(i64(1))]), Doe is prim(iBin(add, i64), [prim(iBin(sub, i64), [prim(iBin(add, i64), [prim(iBin(mul, i64), [Yoe, lit(i64(365))]), prim(iBin(div, i64), [Yoe, lit(i64(4))])]), prim(iBin(div, i64), [Yoe, lit(i64(100))])]), Doy]), prim(iBin(sub, i64), [prim(iBin(add, i64), [prim(iBin(mul, i64), [Era, lit(i64(146097))]), Doe]), lit(i64(719468))])).
note $days_from_civil :: doc("rust crates/kernel/src/ledger.rs:176-184 ledger::days_from_civil -- Days since 1970-01-01 of a civil date (proleptic Gregorian), after H. Hinnant.").

def $decide_intent :: arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.LedgerPostingRequest, [])), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])])))).
$decide_intent(State, Postings, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:953").
note $decide_intent :: doc("rust crates/kernel/src/ledger.rs:953-1010 ledger::decide_intent [rules: loop-as-recursion] [loops: L992 for carries evidence: ?, ops: ?, events: ?, results: ?; exits exhausted, ?] -- Decide the intent `PostLedger` (CT-281): the principal holds `ledger-post`, the intent names one to [`limits::MAX_LEDGER_POSTINGS`] postings, and each is decided by [`post_after`] on the state the postings before it leave; one refused posting refuses them all (D-5013, LDG-009).").

def $declaration_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$declaration_problems(Schema, Problems) := hole(array(str), "crates/kernel/src/ledger.rs:1409").
note $declaration_problems :: doc("rust crates/kernel/src/ledger.rs:1409-1457 ledger::declaration_problems [rules: loop-as-recursion, mut-threading] [loops: L1434 for carries problems: array(str); exits exhausted | L1448 for carries problems: array(str); exits exhausted | L1454 for carries nothing; exits exhausted] -- The problems of a schema's ledger declarations, in a fixed order: the ceilings of LDG-1550, a limit whose unit or pool is not declared or whose principal is not a valid owner, a limit of a unit that names a scope, a floor above the cap, a cap per period without its period (or the reverse), and a limit that sets nothing (CT-286).").

def $declarations :: arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.LedgerDeclarations, [])).
$declarations(Schema) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ledg, _, _, _, _, _, _, _, _, _] => case(Ledg, [[] => con(strata.types.LedgerDeclarations, [], 'LedgerDeclarations', [ref(std.map.empty, [adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])]), ref(std.map.empty, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), prim(arrEmpty(adt(strata.types.LedgerLimit, [])), [])]), [D] => D])]).
note $declarations :: doc("rust crates/kernel/src/ledger.rs:150-156 ledger::declarations -- The declarations of a schema; an empty set when it declares nothing.").

def $declarations_mut :: arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.LedgerDeclarations, [])).
$declarations_mut(Schema) := hole(adt(strata.types.LedgerDeclarations, []), "crates/kernel/src/ledger.rs:1283").
note $declarations_mut :: doc("rust crates/kernel/src/ledger.rs:1283-1289 ledger::declarations_mut [rules: mut-ref-as-value, mut-return-as-lens] -- The table of declarations, to change it. A table left empty is no table at all, so a schema that declares nothing hashes as one that never did.").

def $declarations_mut.put :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.LedgerDeclarations, []), [], adt(strata.types.TenantSchema, []))).
$declarations_mut.put(Schema, Part) := hole(adt(strata.types.TenantSchema, []), "crates/kernel/src/ledger.rs:1283").
note $declarations_mut.put :: doc("rust crates/kernel/src/ledger.rs:1283-1289 ledger::declarations_mut (write-back) [rules: mut-return-as-lens] -- Writes the part `declarations_mut` reads back into parameter 1 (the whole); a caller's assignment through the returned `&mut` is this call.").

def $empty_state :: arrow(unit, [], adt(strata.types.LedgerState, [])).
$empty_state(Unit) := con(strata.types.LedgerState, [], 'LedgerState', [ref(std.map.empty, [str, adt(strata.types.LedgerAccount, [])]), ref(std.map.empty, [str, array(adt(strata.types.LedgerEntry, []))]), con(std.Option, [array(adt(strata.types.LedgerLimit, []))], 'None', [])]).
note $empty_state :: doc("rust crates/kernel/src/ledger.rs:1068-1074 ledger::empty_state -- A ledger state that holds nothing.").

def $entries_needs :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(option(u64), [], arrow(option(u32), [], adt(strata.types.Result, [array(adt(strata.types.StateNeed, [])), adt(strata.types.DomainError, [])]))))))).
$entries_needs(Tenant, Owner, Unit, Scope, After, Limit) := hole(adt(strata.types.Result, [array(adt(strata.types.StateNeed, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2040").
note $entries_needs :: doc("rust crates/kernel/src/ledger.rs:2040-2058 ledger::entries_needs -- The needs of a page of the entries of one account: its header, and one entry more than the page, to know whether another page follows.").

def $entries_of :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerAccountId, []), [], array(adt(strata.types.LedgerEntry, [])))).
$entries_of(State, Account) := hole(array(adt(strata.types.LedgerEntry, [])), "crates/kernel/src/ledger.rs:2440").
note $entries_of :: doc("rust crates/kernel/src/ledger.rs:2440-2446 ledger::entries_of -- The entries of `account` a snapshot holds, in order.").

def $entry_by_key :: arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.DeltaOp, [])), [], arrow(adt(strata.types.LedgerAccountId, []), [], arrow(str, [], adt(strata.types.Result, [option(adt(strata.types.LedgerEntry, [])), adt(strata.types.DomainError, [])]))))).
$entry_by_key(State, Earlier, Account, Key) := hole(adt(strata.types.Result, [option(adt(strata.types.LedgerEntry, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:360").
note $entry_by_key :: doc("rust crates/kernel/src/ledger.rs:360-389 ledger::entry_by_key -- The entry of `account` under `key`, written by an operation of `earlier` or held by the snapshot, and `None` when the account has none. A snapshot that does not cover the entry is `InsufficientState` naming it.").

def $header :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.LedgerAccountId, []), [], option(adt(strata.types.LedgerAccount, [])))).
$header(Tenant, Account) := hole(option(adt(strata.types.LedgerAccount, [])), "crates/kernel/src/ledger.rs:120").
note $header :: doc("rust crates/kernel/src/ledger.rs:120-128 ledger::header -- The header of an account, if the snapshot holds it.").

def $header_of :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerAccountId, []), [], option(adt(strata.types.LedgerAccount, [])))).
$header_of(State, Account) := hole(option(adt(strata.types.LedgerAccount, [])), "crates/kernel/src/ledger.rs:2432").
note $header_of :: doc("rust crates/kernel/src/ledger.rs:2432-2437 ledger::header_of -- The header of `account` in a snapshot that holds it (the need `Account`).").

def $holds :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(str, [], bool))).
$holds(Tenant, Principal, Name) := hole(bool, "crates/kernel/src/ledger.rs:1013").
note $holds :: doc("rust crates/kernel/src/ledger.rs:1013-1019 ledger::holds -- Whether the principal holds a capability; the owner holds every one.").

def $intent_needs :: arrow(adt(strata.types.TenantId, []), [], arrow(array(adt(strata.types.LedgerPostingRequest, [])), [], array(adt(strata.types.StateNeed, [])))).
$intent_needs(Tenant, Postings) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/ledger.rs:349").
note $intent_needs :: doc("rust crates/kernel/src/ledger.rs:349-355 ledger::intent_needs [rules: loop-as-recursion] [loops: L351 for carries out: ?; exits exhausted] -- The needs of the postings of a `PostLedger` intent, each once.").

def $is_account_limit :: arrow(adt(strata.types.LedgerLimit, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], bool)))).
$is_account_limit(Limit, Owner, Unit, Scope) := case(Limit, [[Lu, Lo, _, _, _, _, Ls, _] => prim(boolAnd, [app(app(eq(adt(strata.types.LedgerUnit, [])), Lu), Unit), prim(boolAnd, [case(Lo, [[] => lit(bool(false)), [O] => app(app(eq(adt(strata.types.LedgerOwner, [])), O), Owner)]), prim(strEq, [app(ref(strata.kernel.ledger.scope_text), Ls), Scope])])])]).
note $is_account_limit :: doc("rust crates/kernel/src/ledger.rs:246-253 ledger::is_account_limit").

def $is_ledger_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_ledger_change(DefineObject(Id, Label)) := lit(bool(false)).
$is_ledger_change(DefineField(Object, Field)) := lit(bool(false)).
$is_ledger_change(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_ledger_change(RemoveField(Object, Field)) := lit(bool(false)).
$is_ledger_change(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_ledger_change(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_ledger_change(DefineRole(Value)) := lit(bool(false)).
$is_ledger_change(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_ledger_change(DefinePolicy(Value)) := lit(bool(false)).
$is_ledger_change(RemovePolicy(Value)) := lit(bool(false)).
$is_ledger_change(DefineWorkflow(Value)) := lit(bool(false)).
$is_ledger_change(RemoveWorkflow(Value)) := lit(bool(false)).
$is_ledger_change(DefineQuery(Value)) := lit(bool(false)).
$is_ledger_change(RemoveQuery(Value)) := lit(bool(false)).
$is_ledger_change(DefineView(Value)) := lit(bool(false)).
$is_ledger_change(RemoveView(Value)) := lit(bool(false)).
$is_ledger_change(DefineTrigger(Value)) := lit(bool(false)).
$is_ledger_change(RemoveTrigger(Value)) := lit(bool(false)).
$is_ledger_change(DefineAutomation(Value)) := lit(bool(false)).
$is_ledger_change(RemoveAutomation(Value)) := lit(bool(false)).
$is_ledger_change(DefineOperation(Value)) := lit(bool(false)).
$is_ledger_change(RemoveOperation(Value)) := lit(bool(false)).
$is_ledger_change(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_ledger_change(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_ledger_change(DefineSetting(Value)) := lit(bool(false)).
$is_ledger_change(RemoveSetting(Value)) := lit(bool(false)).
$is_ledger_change(DefineCapability(Value)) := lit(bool(false)).
$is_ledger_change(RemoveCapability(Value)) := lit(bool(false)).
$is_ledger_change(DeclareLedgerUnit(Value)) := lit(bool(true)).
$is_ledger_change(DeclareLedgerPool(Value)) := lit(bool(true)).
$is_ledger_change(SetLedgerLimit(Value)) := lit(bool(true)).
$is_ledger_change(RemoveLedgerDefinition(Value)) := lit(bool(true)).
$is_ledger_change(SetRetention(Object, Retention)) := lit(bool(false)).
$is_ledger_change(ClearRetention(Object)) := lit(bool(false)).
$is_ledger_change(SetPublication(Object, Publication)) := lit(bool(false)).
$is_ledger_change(ClearPublication(Object)) := lit(bool(false)).
$is_ledger_change(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_ledger_change(ClearLanguageField(Object)) := lit(bool(false)).
$is_ledger_change(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_ledger_change(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_ledger_change(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_ledger_change(RemoveRole(Value)) := lit(bool(false)).
$is_ledger_change(DefineMailTemplate(Value)) := lit(bool(false)).
$is_ledger_change(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_ledger_change(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_ledger_change(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_ledger_change(DefineToken(Value)) := lit(bool(false)).
$is_ledger_change(RemoveToken(Value)) := lit(bool(false)).
$is_ledger_change(RecordProduct(Value)) := lit(bool(false)).
$is_ledger_change(RemoveProduct(Value)) := lit(bool(false)).
$is_ledger_change(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_ledger_change(ClearSearchable(Object)) := lit(bool(false)).
$is_ledger_change(SetAppendOnly(Object)) := lit(bool(false)).
$is_ledger_change(RenameField(Object, From, To)) := lit(bool(false)).
$is_ledger_change(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_ledger_change(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_ledger_change(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_ledger_change(RemoveUiElement(Value)) := lit(bool(false)).
$is_ledger_change(DefineHoldRule(Value)) := lit(bool(false)).
$is_ledger_change(RemoveHoldRule(Value)) := lit(bool(false)).
$is_ledger_change(DefineSeparation(Value)) := lit(bool(false)).
$is_ledger_change(RemoveSeparation(Value)) := lit(bool(false)).
note $is_ledger_change :: doc("rust crates/kernel/src/ledger.rs:1271-1279 ledger::is_ledger_change -- Whether a schema change is one of the ledger's.").

def $limit_ops :: arrow(array(adt(strata.types.SchemaChange, [])), [], array(adt(strata.types.DeltaOp, []))).
$limit_ops(Changes) := prim(arrFold(adt(strata.types.SchemaChange, []), array(adt(strata.types.DeltaOp, []))), [Changes, prim(arrEmpty(adt(strata.types.DeltaOp, [])), []), fn(_, Acc, array(adt(strata.types.DeltaOp, [])), [], arrow(adt(strata.types.SchemaChange, []), [], array(adt(strata.types.DeltaOp, []))), fn(_, C, adt(strata.types.SchemaChange, []), [], array(adt(strata.types.DeltaOp, [])), case(C, [[_, _] => Acc, [_, _] => Acc, [_, _, _, _, _, _] => Acc, [_, _] => Acc, [_, _] => Acc, [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_, _] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [L] => case(L, [[_, Lo, _, _, _, _, _, _] => case(Lo, [[] => Acc, [_] => prim(arrPush(adt(strata.types.DeltaOp, [])), [Acc, con(strata.types.DeltaOp, [], 'Ledger', [con(strata.types.LedgerDelta, [], 'PutLimit', [L])])])])]), [LD] => case(LD, [[_] => Acc, [_] => Acc, [Lu, Lo, Ls] => case(Lo, [[] => Acc, [O] => prim(arrPush(adt(strata.types.DeltaOp, [])), [Acc, con(strata.types.DeltaOp, [], 'Ledger', [con(strata.types.LedgerDelta, [], 'RemoveLimit', [O, Lu, app(ref(strata.kernel.ledger.scope_value), app(ref(strata.kernel.ledger.scope_text), Ls))])])])])]), [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_, _, _] => Acc, [_, _, _, _] => Acc, [_, _, _, _, _, _] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc])))]).
note $limit_ops :: doc("rust crates/kernel/src/ledger.rs:1679-1698 ledger::limit_ops -- The delta operations of the account limits among `changes`, in order: the limit of one account is written to, or removed from, the ledger's own storage in the commit of the schema change (WG-5172). The limits of a unit stay in the schema.").

def $limit_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.LedgerLimit, []), [], arrow(array(str), [], array(str)))).
$limit_problems(Schema, Limit, Problems) := hole(array(str), "crates/kernel/src/ledger.rs:1618").
note $limit_problems :: doc("rust crates/kernel/src/ledger.rs:1618-1674 ledger::limit_problems [rules: loop-as-recursion, mut-threading] [loops: L1653 for carries problems: array(str); exits exhausted] -- The problems of one limit against the declarations of `schema`: a unit or a pool that is not declared, a limit of a unit that names a scope, a floor above the cap, an amount out of range, a cap per period without its period (or the reverse), and a limit that sets nothing (CT-286).").

def $limits_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(option(adt(strata.types.LedgerLimit, [])), [], arrow(adt(strata.types.LedgerUnit, []), [], adt(strata.kernel.ledger.Limits, [])))).
$limits_of(Schema, OfAccount, Unit) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ledg, _, _, _, _, _, _, _, _, _] => case(Ledg, [[] => con(strata.kernel.ledger.Limits, [], 'Limits', [con(std.Option, [i64], 'None', []), con(std.Option, [i64], 'None', []), con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'None', []), lit(bool(false))]), [D] => case(D, [[_, _, Lims] => (UnitS is case(Unit, [[S0] => S0]), OfUnit is prim(arrFold(adt(strata.types.LedgerLimit, []), option(adt(strata.types.LedgerLimit, []))), [Lims, con(std.Option, [adt(strata.types.LedgerLimit, [])], 'None', []), fn(F16, Acc15, option(adt(strata.types.LedgerLimit, [])), [], arrow(adt(strata.types.LedgerLimit, []), [], option(adt(strata.types.LedgerLimit, []))), fn(G17, L18, adt(strata.types.LedgerLimit, []), [], option(adt(strata.types.LedgerLimit, [])), case(Acc15, [[] => (case(L18, [[Un13, Ow12, _, _, _, _, _, _] => prim(boolAnd, [case(Un13, [[UV14] => prim(strEq, [UV14, UnitS])]), case(Ow12, [[] => lit(bool(true)), [_] => lit(bool(false))])])]) -> con(std.Option, [adt(strata.types.LedgerLimit, [])], 'Some', [L18]) ; con(std.Option, [adt(strata.types.LedgerLimit, [])], 'None', [])), [_] => Acc15])))]), FA is case(OfAccount, [[] => con(std.Option, [i64], 'None', []), [L25] => case(L25, [[_, _, Fl22, _, _, _, _, _] => case(Fl22, [[] => con(std.Option, [i64], 'None', []), [A23] => case(A23, [[Vv24] => con(std.Option, [i64], 'Some', [Vv24])])])])]), FU is case(OfUnit, [[] => con(std.Option, [i64], 'None', []), [L29] => case(L29, [[_, _, Fl26, _, _, _, _, _] => case(Fl26, [[] => con(std.Option, [i64], 'None', []), [A27] => case(A27, [[Vv28] => con(std.Option, [i64], 'Some', [Vv28])])])])]), Floor is case(FA, [[] => FU, [_] => FA]), CA is case(OfAccount, [[] => con(std.Option, [i64], 'None', []), [L33] => case(L33, [[_, _, _, Fl30, _, _, _, _] => case(Fl30, [[] => con(std.Option, [i64], 'None', []), [A31] => case(A31, [[Vv32] => con(std.Option, [i64], 'Some', [Vv32])])])])]), CU is case(OfUnit, [[] => con(std.Option, [i64], 'None', []), [L37] => case(L37, [[_, _, _, Fl34, _, _, _, _] => case(Fl34, [[] => con(std.Option, [i64], 'None', []), [A35] => case(A35, [[Vv36] => con(std.Option, [i64], 'Some', [Vv36])])])])]), Cap is case(CA, [[] => CU, [_] => CA]), PA is case(OfAccount, [[] => con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'None', []), [L42] => case(L42, [[_, _, _, _, Pc38, Pe39, _, _] => case(Pc38, [[] => con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'None', []), [C40] => case(Pe39, [[] => con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'None', []), [P41] => con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'Some', [con(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])], 'Mk', [C40, P41])])])])])]), PU is case(OfUnit, [[] => con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'None', []), [L47] => case(L47, [[_, _, _, _, Pc43, Pe44, _, _] => case(Pc43, [[] => con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'None', []), [C45] => case(Pe44, [[] => con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'None', []), [P46] => con(std.Option, [adt(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])])], 'Some', [con(std.Tuple2, [u64, adt(strata.types.LedgerPeriod, [])], 'Mk', [C45, P46])])])])])]), PerCap is case(PA, [[] => PU, [_] => PA]), PSrc is case(PA, [[] => OfUnit, [_] => OfAccount]), AddOnly is case(PSrc, [[] => lit(bool(false)), [L19] => case(L19, [[_, _, _, _, _, _, _, Ad20] => case(Ad20, [[] => lit(bool(false)), [B21] => B21])])]), con(strata.kernel.ledger.Limits, [], 'Limits', [Floor, Cap, PerCap, AddOnly]))])])]).
note $limits_of :: doc("rust crates/kernel/src/ledger.rs:277-308 ledger::limits_of -- The limits that apply to an account of `unit` under `schema`, given the limit of the account itself: each of its own limits, and the limit of the unit for each one it does not set.").

def $loaded_entries :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.LedgerAccountId, []), [], array(adt(strata.types.LedgerEntry, [])))).
$loaded_entries(Tenant, Account) := hole(array(adt(strata.types.LedgerEntry, [])), "crates/kernel/src/ledger.rs:131").
note $loaded_entries :: doc("rust crates/kernel/src/ledger.rs:131-137 ledger::loaded_entries -- The entries of an account the snapshot holds, in order.").

def $may_hear :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], bool)))))).
$may_hear(Tenant, Principal, Now, Owner, Unit, Scope) := hole(bool, "crates/kernel/src/ledger.rs:2454").
note $may_hear :: doc("rust crates/kernel/src/ledger.rs:2454-2469 ledger::may_hear -- Whether the principal is told of a posting to the account of `owner`, `unit` and `scope`: the decision of a socket notice, made by the kernel with the rules of a read (D-6550). The notice itself carries the account, the unit, the scope and the number of the entry, and never the owner. An owner hears of the postings to its own accounts; a holder of `ledger-read` hears of every posting unless a ledger policy bounds it; anyone else hears of what its policies permit of the account, judged without the fields of an entry.").

def $may_read :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(option(adt(strata.types.LedgerOwner, [])), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Reach, []), adt(strata.types.DomainError, [])])))).
$may_read(Tenant, Principal, Owner) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Reach, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:1894").
note $may_read :: doc("rust crates/kernel/src/ledger.rs:1894-1922 ledger::may_read -- Who may read the account of `owner`: a holder of `ledger-read` (the owner of the tenant holds it) any account, unless a policy over the ledger bounds its roles, in which case the policies decide; a principal with such a policy and no `ledger-read` reads what they permit; and a signed-in person, under `ledger-read-own`, an account the person owns (LDG-026, LDG-1540, LDG-1541). With `owner` unset the read is one over many accounts, which only a holder of the capability or of a policy makes.").

def $may_read_account :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.LedgerOwner, []), [], bool))).
$may_read_account(Tenant, Principal, Owner) := hole(bool, "crates/kernel/src/ledger.rs:1024").
note $may_read_account :: doc("rust crates/kernel/src/ledger.rs:1024-1026 ledger::may_read_account -- Whether `principal` may read the account of `owner`: the decision of every ledger read ([`may_read`]) as a yes or no, for a subscription that tells a person of a posting only when they could read the account it was made in.").

def $no_account :: arrow(unit, [], adt(strata.types.DomainError, [])).
$no_account(Unit) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/ledger.rs:1949").
note $no_account :: doc("rust crates/kernel/src/ledger.rs:1949-1956 ledger::no_account").

def $no_such_limit :: arrow(adt(strata.types.LedgerUnit, []), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.DomainError, []), array(adt(strata.types.Check, []))))).
$no_such_limit(Unit, Evidence) := hole(tuple(adt(strata.types.DomainError, []), array(adt(strata.types.Check, []))), "crates/kernel/src/ledger.rs:1861").
note $no_such_limit :: doc("rust crates/kernel/src/ledger.rs:1861-1865 ledger::no_such_limit [rules: mut-threading]").

def $own_owner :: arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.LedgerOwner, []), adt(strata.types.DomainError, [])])).
$own_owner(Ctx) := hole(adt(strata.types.Result, [adt(strata.types.LedgerOwner, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:1925").
note $own_owner :: doc("rust crates/kernel/src/ledger.rs:1925-1939 ledger::own_owner -- The owner a read of one's own account names: the signed-in caller (CT-807, CT-808).").

def $page :: arrow(option(u32), [], arrow(u32, [], arrow(u32, [], adt(strata.types.Result, [u32, adt(strata.types.DomainError, [])])))).
$page(Limit, Default, Max) := hole(adt(strata.types.Result, [u32, adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2022").
note $page :: doc("rust crates/kernel/src/ledger.rs:2022-2036 ledger::page").

def $partial :: arrow(adt(strata.types.LedgerState, []), [], arrow(adt(strata.types.LedgerNeed, []), [], arrow(adt(strata.types.LedgerState, []), [], adt(strata.types.LedgerState, [])))).
$partial(From, Need, Into) := hole(adt(strata.types.LedgerState, []), "crates/kernel/src/ledger.rs:1113").
note $partial :: doc("rust crates/kernel/src/ledger.rs:1113-1227 ledger::partial [rules: loop-as-recursion, mut-threading] [loops: L1152 for carries nothing; exits exhausted | L1176 for carries nothing; exits exhausted | L1208 for carries nothing; exits exhausted | L1217 for carries nothing; exits exhausted] -- Copy from a complete ledger `from` into `into` what `need` names. The memory store and tests build partial snapshots with it; the SQLite adapter answers the same needs with SQL.").

def $period_start :: arrow(adt(strata.types.LedgerPeriod, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Timestamp, []))).
$period_start(Hour(), At) := case(At, [[T] => con(strata.types.Timestamp, [], 'Timestamp', [(Q is prim(iOfInt(i64), [app(app(ref(std.int.div_euclid, []), prim(iToInt(i64), [T])), prim(iToInt(i64), [app(ref(strata.kernel.ledger.HOUR_MS), lit(unit))]))]), prim(iBin(mul, i64), [Q, app(ref(strata.kernel.ledger.HOUR_MS), lit(unit))]))])]).
$period_start(Day(), At) := case(At, [[T] => con(strata.types.Timestamp, [], 'Timestamp', [(Days is prim(iOfInt(i64), [app(app(ref(std.int.div_euclid, []), prim(iToInt(i64), [T])), prim(iToInt(i64), [app(ref(strata.kernel.ledger.DAY_MS), lit(unit))]))]), prim(iBin(mul, i64), [Days, app(ref(strata.kernel.ledger.DAY_MS), lit(unit))]))])]).
$period_start(Week(), At) := case(At, [[T] => con(strata.types.Timestamp, [], 'Timestamp', [(Days is prim(iOfInt(i64), [app(app(ref(std.int.div_euclid, []), prim(iToInt(i64), [T])), prim(iToInt(i64), [app(ref(strata.kernel.ledger.DAY_MS), lit(unit))]))]), SinceMonday is prim(iOfInt(i64), [app(app(ref(std.int.rem_euclid, []), prim(iToInt(i64), [prim(iBin(add, i64), [Days, lit(i64(3))])])), lit(int(7)))]), prim(iBin(mul, i64), [prim(iBin(sub, i64), [Days, SinceMonday]), app(ref(strata.kernel.ledger.DAY_MS), lit(unit))]))])]).
$period_start(Month(), At) := case(At, [[T] => con(strata.types.Timestamp, [], 'Timestamp', [(Days is prim(iOfInt(i64), [app(app(ref(std.int.div_euclid, []), prim(iToInt(i64), [T])), prim(iToInt(i64), [app(ref(strata.kernel.ledger.DAY_MS), lit(unit))]))]), YM is app(ref(strata.kernel.ledger.civil_month), Days), case(YM, [[Y, M] => prim(iBin(mul, i64), [app(app(app(ref(strata.kernel.ledger.days_from_civil), Y), M), lit(i64(1))), app(ref(strata.kernel.ledger.DAY_MS), lit(unit))])]))])]).
note $period_start :: doc("rust crates/kernel/src/ledger.rs:201-217 ledger::period_start -- The start of the calendar `period` in UTC that contains `at`: the hour, the day, the week starting on Monday, or the month (D-5005, LDG-015).").

def $pool_declared :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.LedgerPoolName, []), [], bool)).
$pool_declared(Schema, Pool) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ledg, _, _, _, _, _, _, _, _, _] => case(Ledg, [[] => lit(bool(false)), [D] => case(D, [[_, Ps48, _] => app(app(app(ref(std.map.has, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), cmp(adt(strata.types.LedgerPoolName, []))), Ps48), Pool)])])]).
note $pool_declared :: doc("rust crates/kernel/src/ledger.rs:165-170 ledger::pool_declared").

def $pool_parent_problems :: arrow(adt(strata.types.LedgerDeclarations, []), [], arrow(adt(strata.types.LedgerPoolName, []), [], arrow(adt(strata.types.LedgerPoolDecl, []), [], arrow(array(str), [], array(str))))).
$pool_parent_problems(Ledger, Pool, Decl, Problems) := hole(array(str), "crates/kernel/src/ledger.rs:1465").
note $pool_parent_problems :: doc("rust crates/kernel/src/ledger.rs:1465-1505 ledger::pool_parent_problems [rules: loop-as-recursion, mut-threading] [loops: L1482 loop carries problems: array(str), chain: ?, at: ?; exits break, return] -- The problems of the parent a pool declares (LDG-2909): a parent that is not a declared pool, a parent that makes the pool its own ancestor (`account-cycle`), and a chain of parents deeper than [`MAX_POOL_DEPTH`] (`account-depth`).").

def $pool_tree :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.LedgerPoolName, []), [], array(adt(strata.types.LedgerPoolName, [])))).
$pool_tree(Schema, Pool) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ledg, _, _, _, _, _, _, _, _, _] => case(Ledg, [[] => prim(arrPush(adt(strata.types.LedgerPoolName, [])), [prim(arrEmpty(adt(strata.types.LedgerPoolName, [])), []), Pool]), [D] => case(D, [[_, Ps49, _] => (Steps is app(app(ref(std.array.range, []), lit(int(0))), prim(intAdd, [lit(int(1)), app(ref(std.map.size, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), Ps49)])), prim(arrFold(int, array(adt(strata.types.LedgerPoolName, []))), [Steps, prim(arrPush(adt(strata.types.LedgerPoolName, [])), [prim(arrEmpty(adt(strata.types.LedgerPoolName, [])), []), Pool]), fn(F, Acc, array(adt(strata.types.LedgerPoolName, [])), [], arrow(int, [], array(adt(strata.types.LedgerPoolName, []))), fn(G, I, int, [], array(adt(strata.types.LedgerPoolName, [])), ( prim(intLt, [I, prim(arrLen(adt(strata.types.LedgerPoolName, [])), [Acc])]) -> (At is prim(arrGet(adt(strata.types.LedgerPoolName, [])), [Acc, I]), prim(arrFold(adt(std.Tuple2, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), array(adt(strata.types.LedgerPoolName, []))), [app(ref(std.map.entries, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), Ps49), Acc, fn(F2, A2, array(adt(strata.types.LedgerPoolName, [])), [], arrow(adt(std.Tuple2, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), [], array(adt(strata.types.LedgerPoolName, []))), fn(G2, E2, adt(std.Tuple2, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), [], array(adt(strata.types.LedgerPoolName, [])), case(E2, [[Name, Decl] => (prim(boolAnd, [case(Decl, [[_, _, Par] => case(Par, [[] => lit(bool(false)), [Pp] => app(app(eq(adt(strata.types.LedgerPoolName, [])), Pp), At)])]), prim(boolNot, [app(app(ref(std.array.any, [adt(strata.types.LedgerPoolName, [])]), fn(F3, X, adt(strata.types.LedgerPoolName, []), [], bool, app(app(eq(adt(strata.types.LedgerPoolName, [])), X), Name))), A2)])]) -> prim(arrPush(adt(strata.types.LedgerPoolName, [])), [A2, Name]) ; A2)])))])) ; Acc )))]))])])]).
note $pool_tree :: doc("rust crates/kernel/src/ledger.rs:1509-1528 ledger::pool_tree [rules: loop-as-recursion] [loops: L1518 while carries out: array(adt(strata.types.LedgerPoolName, [])), next: ?; exits condition | L1520 for (nested 1) carries out: array(adt(strata.types.LedgerPoolName, [])); exits exhausted] -- The pool and the pools below it in the hierarchy (LDG-2910), the pool first, then each level in the order of the names; a pool is named once.").

def $post :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerPostingRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Posted, []), adt(strata.types.DomainError, [])])))).
$post(State, Request, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Posted, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:475").
note $post :: doc("rust crates/kernel/src/ledger.rs:475-481 ledger::post -- Decide one posting against a snapshot (contract `decide-ledger-posting`, CT-280). Implements: CT-280 Pure: the result depends on the snapshot, the request and the context only; the time of the entry is `ctx.now` (LDG-008, D-5010) and the principal of the context is recorded as `caused_by`. No capability is checked here (see the module documentation). Refusals, each changing nothing: an undeclared unit (LDG-002) or owner (LDG-004) is `UnknownRecord`; a zero amount, an amount or a balance out of the range ±(2^53 − 1), an empty or too long key, a too long reason or scope (LDG-003, D-5004) and a correction of an entry the account does not hold (LDG-023) are `InvalidIntent`; a key recorded with another amount, reason or correction is `VersionConflict` (LDG-007); a posting past the floor, the cap or the cap per period is `ConstraintViolated` (LDG-013, LDG-014). A snapshot that lacks the header or the entry of the key is `InsufficientState` naming it.").

def $post_after :: arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.DeltaOp, [])), [], arrow(adt(strata.types.LedgerPostingRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Posted, []), adt(strata.types.DomainError, [])]))))).
$post_after(State, Earlier, Request, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Posted, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:486").
note $post_after :: doc("rust crates/kernel/src/ledger.rs:486-493 ledger::post_after -- [`post`] after the operations `earlier` of the same change, so that a posting sees the headers and entries that earlier postings of its change wrote (D-6548: each step on the state the steps before it leave).").

def $post_in :: arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.DeltaOp, [])), [], arrow(adt(strata.types.LedgerPostingRequest, []), [], arrow(option(str), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Posted, []), adt(strata.types.DomainError, [])])))))).
$post_in(State, Earlier, Request, Transaction, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Posted, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:496").
note $post_in :: doc("rust crates/kernel/src/ledger.rs:496-911 ledger::post_in -- [`post_after`] for one leg of the transaction `transaction`: the entry names it (LDG-2903).").

def $posting_needs :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.LedgerPostingRequest, []), [], array(adt(strata.types.StateNeed, [])))).
$posting_needs(Tenant, Request) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/ledger.rs:326").
note $posting_needs :: doc("rust crates/kernel/src/ledger.rs:326-346 ledger::posting_needs -- The needs of one posting: the account's header and the entry of its idempotency key.").

def $rank_order :: arrow(adt(strata.types.LedgerOrder, []), [], arrow(adt(strata.types.LedgerAccount, []), [], arrow(adt(strata.types.LedgerAccount, []), [], ordering))).
$rank_order(Order) := hole(arrow(adt(strata.types.LedgerAccount, []), [], arrow(adt(strata.types.LedgerAccount, []), [], ordering)), "crates/kernel/src/ledger.rs:1097").
note $rank_order :: doc("rust crates/kernel/src/ledger.rs:1097-1109 ledger::rank_order [rules: fn-trait-as-arrow] -- The order of a ranked listing: balance as asked, then the owner ascending (an erased owner first), then the account id (LDG-1543).").

def $rank_row :: arrow(adt(strata.types.LedgerAccount, []), [], option(adt(strata.types.LedgerAccountRank, []))).
$rank_row(Account) := case(Account, [[_, Ow, _, Sc, Ba, Se, _, _, _, _] => case(Ow, [[] => con(std.Option, [adt(strata.types.LedgerAccountRank, [])], 'None', []), [O50] => con(std.Option, [adt(strata.types.LedgerAccountRank, [])], 'Some', [con(strata.types.LedgerAccountRank, [], 'LedgerAccountRank', [O50, Sc, Ba, Se])])])]).
note $rank_row :: doc("rust crates/kernel/src/ledger.rs:2216-2223 ledger::rank_row -- The row of a ranked listing for an account; none when its owner was erased.").

def $ranked_needs :: arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(adt(strata.types.LedgerOrder, []), [], arrow(u32, [], arrow(option(u32), [], adt(strata.types.Result, [array(adt(strata.types.StateNeed, [])), adt(strata.types.DomainError, [])])))))).
$ranked_needs(Unit, Scope, Order, Offset, Limit) := hole(adt(strata.types.Result, [array(adt(strata.types.StateNeed, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2133").
note $ranked_needs :: doc("rust crates/kernel/src/ledger.rs:2133-2159 ledger::ranked_needs -- The needs of a ranked listing (CT-809): the first `offset + limit + 1` accounts of the unit and scope in the order asked. Refused before anything is read when the walk would examine more than [`limits::MAX_LEDGER_RANK_SCAN`] accounts (LDG-1543).").

def $read_balance :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(bool, [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.LedgerBalance, []), adt(strata.types.DomainError, [])]))))))).
$read_balance(State, Owner, Unit, Scope, Own, Ctx) := hole(adt(strata.types.Result, [adt(strata.types.LedgerBalance, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:1973").
note $read_balance :: doc("rust crates/kernel/src/ledger.rs:1973-2013 ledger::read_balance -- The balance of the account of `owner`, `unit` and `scope` (CT-282). With `own`, the read is one of one's own account (CT-807): the owner must be the caller, and an account that does not exist reads as 0 at sequence 0; otherwise it is not found.").

def $read_definitions :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.LedgerDefinitions, []), adt(strata.types.DomainError, [])]))).
$read_definitions(State, Ctx) := hole(adt(strata.types.Result, [adt(strata.types.LedgerDefinitions, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2299").
note $read_definitions :: doc("rust crates/kernel/src/ledger.rs:2299-2328 ledger::read_definitions -- Every unit, pool and limit the tenant has declared (CT-810, LDG-1548), to a holder of `ledger-read`: the limits of units from the schema and those of single accounts from the ledger's storage (need [`LedgerNeed::Limits`]), in one sorted list.").

def $read_entries :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(option(u64), [], arrow(option(u32), [], arrow(bool, [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [tuple(array(adt(strata.types.LedgerEntry, [])), option(u64)), adt(strata.types.DomainError, [])]))))))))).
$read_entries(State, Owner, Unit, Scope, After, Limit, Own, Ctx) := hole(adt(strata.types.Result, [tuple(array(adt(strata.types.LedgerEntry, [])), option(u64)), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2063").
note $read_entries :: doc("rust crates/kernel/src/ledger.rs:2063-2128 ledger::read_entries -- A page of the entries of one account, in the order of their numbers, and the number to pass as `after` for the next page, if there is one (CT-283; with `own`, CT-808: an account that does not exist has no entries).").

def $read_ranked :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(adt(strata.types.LedgerOrder, []), [], arrow(u32, [], arrow(option(u32), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [tuple(array(adt(strata.types.LedgerAccountRank, [])), option(u32)), adt(strata.types.DomainError, [])])))))))).
$read_ranked(State, Unit, Scope, Order, Offset, Limit, Ctx) := hole(adt(strata.types.Result, [tuple(array(adt(strata.types.LedgerAccountRank, [])), option(u32)), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2174").
note $read_ranked :: doc("rust crates/kernel/src/ledger.rs:2174-2213 ledger::read_ranked -- A page of the accounts of a unit and scope in order of balance (CT-809, LDG-1543), and the offset of the next page, if there is one. An account whose owner was erased has no owner to show and is left out. A reader that holds `ledger-read` and no ledger policy reads every entry of every account (LDG-1544 holds trivially). A reader that a ledger policy bounds is shown only the accounts of which the policies permit every entry ([`ledger_policy`]), and the ranking is *filtered*: the offset and the page count the accounts the reader may read, so the position of an account the reader may not read, and its existence, are not disclosed. The scan bound ([`limits::MAX_LEDGER_RANK_SCAN`]) applies to the accounts examined, readable or not: the walk starts with the accounts it needs and doubles the window while the page is not full, and is refused with `scan-bound-exceeded` when it has examined the bound and the page is still short of accounts that may follow.").

def $read_ranked_filtered :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(adt(strata.types.LedgerOrder, []), [], arrow(u32, [], arrow(u32, [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [tuple(array(adt(strata.types.LedgerAccountRank, [])), option(u32)), adt(strata.types.DomainError, [])]))))))))).
$read_ranked_filtered(State, Tenant, Unit, Scope, Order, Offset, Limit, Ctx) := hole(adt(strata.types.Result, [tuple(array(adt(strata.types.LedgerAccountRank, [])), option(u32)), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2229").
note $read_ranked_filtered :: doc("rust crates/kernel/src/ledger.rs:2229-2294 ledger::read_ranked_filtered [rules: loop-as-recursion] [loops: L2242 loop carries window: ?; exits ?, return] -- [`read_ranked`] for a reader that ledger policies bound: the walk of the accounts in rank order, each judged by the policies, until the page and one account more are found, the accounts are exhausted or the scan bound is reached.").

def $read_tree_balance :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerPoolName, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.LedgerBalance, []), adt(strata.types.DomainError, [])])))))).
$read_tree_balance(State, Pool, Unit, Scope, Ctx) := hole(adt(strata.types.Result, [adt(strata.types.LedgerBalance, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:1553").
note $read_tree_balance :: doc("rust crates/kernel/src/ledger.rs:1553-1613 ledger::read_tree_balance [rules: loop-as-recursion] [loops: L1571 for carries any: bool, total: i64, own: ?; exits exhausted, ?, return] -- The balance of the account of a pool as a parent (LDG-2910): the sum of its own entries and of the balances of its children, each the same sum in turn. The children of a pool are the pools that declare it as their parent, and the account of each is the one of the same unit and scope. Each account of the tree is read as [`read_balance`] reads it, so an account the reader may not read counts as one that does not exist; the answer is `ledger:unknown-account` only when no account of the tree exists. `last_sequence` is that of the pool's own account.").

def $refuse :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, [])))).
$refuse(Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/ledger.rs:925").
note $refuse :: doc("rust crates/kernel/src/ledger.rs:925-928 ledger::refuse [rules: into-string-as-str] -- A refusal made before anything was checked.").

def $refused :: arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))))).
$refused(Evidence, Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/ledger.rs:931").
note $refused :: doc("rust crates/kernel/src/ledger.rs:931-940 ledger::refused [rules: into-string-as-str] -- A refusal after the checks in `evidence`, naming the rule that failed.").

def $replayed_balance :: arrow(array(adt(strata.types.LedgerEntry, [])), [], adt(strata.types.Result, [i64, u64])).
$replayed_balance(Entries) := case(prim(arrFold(adt(strata.types.LedgerEntry, []), adt(std.Tuple2, [adt(strata.types.Result, [i64, u64]), int])), [Entries, con(std.Tuple2, [adt(strata.types.Result, [i64, u64]), int], 'Mk', [con(strata.types.Result, [i64, u64], 'Ok', [lit(i64(0))]), lit(int(0))]), fn(F, Acc, adt(std.Tuple2, [adt(strata.types.Result, [i64, u64]), int]), [], arrow(adt(strata.types.LedgerEntry, []), [], adt(std.Tuple2, [adt(strata.types.Result, [i64, u64]), int])), fn(G, E, adt(strata.types.LedgerEntry, []), [], adt(std.Tuple2, [adt(strata.types.Result, [i64, u64]), int]), case(Acc, [[Rz, Nx] => case(Rz, [[Sv] => case(E, [[_, Sq, Am, _, _, _, _, _, _, _, _] => (Mis is prim(u64Eq, [Sq, prim(u64OfInt, [prim(intAdd, [Nx, lit(int(1))])])]), Amv is case(Am, [[X1] => X1]), SumI is prim(intAdd, [prim(iToInt(i64), [Sv]), prim(iToInt(i64), [Amv])]), con(std.Tuple2, [adt(strata.types.Result, [i64, u64]), int], 'Mk', [( prim(boolNot, [Mis]) -> con(strata.types.Result, [i64, u64], 'Err', [prim(u64OfInt, [prim(intAdd, [Nx, lit(int(1))])])]) ; ( prim(boolOr, [prim(intLt, [lit(int(9223372036854775807)), SumI]), prim(intLt, [SumI, prim(intNeg, [lit(int(9223372036854775808))])])]) -> con(strata.types.Result, [i64, u64], 'Err', [prim(u64OfInt, [prim(intAdd, [Nx, lit(int(1))])])]) ; con(strata.types.Result, [i64, u64], 'Ok', [prim(iOfInt(i64), [SumI])]) ) ), prim(intAdd, [Nx, lit(int(1))])]))]), [Er] => Acc])])))]), [[Rz, _] => Rz]).
note $replayed_balance :: doc("rust crates/kernel/src/ledger.rs:2353-2363 ledger::replayed_balance [rules: loop-as-recursion] [loops: L2355 for carries sum: i64; exits exhausted, ?, return] -- The sum of the amounts of entries numbered 1, 2, 3 without a gap (CT-287, LDG-019, LDG-020): `Ok(sum)`, or `Err(n)` naming the first number that is missing or repeated.").

def $require :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerNeed, []), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]))).
$require(State, Need) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:140").
note $require :: doc("rust crates/kernel/src/ledger.rs:140-147 ledger::require -- Whether the snapshot answers a ledger need; when it does not, the refusal that asks for it.").

def $reverse_after :: arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.DeltaOp, [])), [], arrow(adt(strata.types.LedgerPostingRequest, []), [], arrow(str, [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Posted, []), adt(strata.types.DomainError, [])])))))).
$reverse_after(State, Earlier, Request, PostingKey, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Posted, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:398").
note $reverse_after :: doc("rust crates/kernel/src/ledger.rs:398-458 ledger::reverse_after -- The reversal of a posting (WG-5598): a posting of the negated amount that names the entry it corrects (LDG-023). The posting to reverse is the entry of the account under `posting_key`, found in `earlier` or in the snapshot; `request` names the account, the unit, the scope, the reason and the key of the reversal, and its amount is ignored. A posting that was never made is refused as `ledger:no-such-posting` and a posting already reversed as `ledger:already-reversed`; both change nothing. A key of the reversal recorded with the same request is not a repeat here: the reversal is refused, because the posting was reversed once.").

def $same_limit :: arrow(adt(strata.types.LedgerLimit, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(option(adt(strata.types.LedgerOwner, [])), [], arrow(str, [], bool)))).
$same_limit(A, Unit, Owner, Scope) := case(A, [[Au, Alo, _, _, _, _, As, _] => prim(boolAnd, [app(app(eq(adt(strata.types.LedgerUnit, [])), Au), Unit), prim(boolAnd, [app(app(eq(option(adt(strata.types.LedgerOwner, []))), Alo), Owner), prim(boolOr, [case(Owner, [[] => lit(bool(true)), [_] => lit(bool(false))]), prim(strEq, [app(ref(strata.kernel.ledger.scope_text), As), Scope])])])])]).
note $same_limit :: doc("rust crates/kernel/src/ledger.rs:1302-1309 ledger::same_limit -- Whether two limits are of the same unit, or of the same account.").

def $schema_change_needs :: arrow(array(adt(strata.types.SchemaChange, [])), [], array(adt(strata.types.StateNeed, []))).
$schema_change_needs(Changes) := prim(arrFold(adt(strata.types.SchemaChange, []), array(adt(strata.types.StateNeed, []))), [Changes, prim(arrEmpty(adt(strata.types.StateNeed, [])), []), fn(_, Acc, array(adt(strata.types.StateNeed, [])), [], arrow(adt(strata.types.SchemaChange, []), [], array(adt(strata.types.StateNeed, []))), fn(_, C, adt(strata.types.SchemaChange, []), [], array(adt(strata.types.StateNeed, [])), case(C, [[_, _] => Acc, [_, _] => Acc, [_, _, _, _, _, _] => Acc, [_, _] => Acc, [_, _] => Acc, [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_, _] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [L] => case(L, [[_, Lo, _, _, _, _, _, _] => case(Lo, [[] => Acc, [_] => prim(arrPush(adt(strata.types.StateNeed, [])), [Acc, con(strata.types.StateNeed, [], 'Ledger', [con(strata.types.LedgerNeed, [], 'Limits', [])])])])]), [LD] => case(LD, [[Uu] => prim(arrPush(adt(strata.types.StateNeed, [])), [Acc, con(strata.types.StateNeed, [], 'Ledger', [con(strata.types.LedgerNeed, [], 'UnitUsed', [Uu])])]), [Pp] => prim(arrPush(adt(strata.types.StateNeed, [])), [Acc, con(strata.types.StateNeed, [], 'Ledger', [con(strata.types.LedgerNeed, [], 'PoolUsed', [Pp])])]), [Lu, Lo, Ls] => case(Lo, [[] => Acc, [O] => prim(arrPush(adt(strata.types.StateNeed, [])), [Acc, con(strata.types.StateNeed, [], 'Ledger', [con(strata.types.LedgerNeed, [], 'Limit', [O, Lu, app(ref(strata.kernel.ledger.scope_value), app(ref(strata.kernel.ledger.scope_text), Ls))])])])])]), [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_, _, _] => Acc, [_, _, _, _] => Acc, [_, _, _, _, _, _] => Acc, [_, _] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc, [_] => Acc])))]).
note $schema_change_needs :: doc("rust crates/kernel/src/ledger.rs:1702-1732 ledger::schema_change_needs -- The needs of the ledger changes of a schema change: whether an account names a unit or a pool being removed (LDG-1549).").

def $scope_text :: arrow(option(adt(strata.types.LedgerScope, [])), [], str).
$scope_text(Scope) := case(Scope, [[] => lit(str("")), [Ls] => case(Ls, [[V] => V])]).
note $scope_text :: doc("rust crates/kernel/src/ledger.rs:110-112 ledger::scope_text -- The scope of a request: empty when it names none (D-6551).").

def $scope_value :: arrow(str, [], adt(strata.types.LedgerScope, [])).
$scope_value(Scope) := con(strata.types.LedgerScope, [], 'LedgerScope', [Scope]).
note $scope_value :: doc("rust crates/kernel/src/ledger.rs:115-117 ledger::scope_value -- A scope as its type, for the answers that carry one.").

def $tenant_of :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.TenantState, []), adt(strata.types.DomainError, [])]))).
$tenant_of(State, Ctx) := hole(adt(strata.types.Result, [adt(strata.types.TenantState, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2330").
note $tenant_of :: doc("rust crates/kernel/src/ledger.rs:2330-2349 ledger::tenant_of").

def $tidy :: arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.TenantSchema, [])).
$tidy(Schema) := case(Schema, [[F0, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, Ledg, F16, F17, F18, F19, F20, F21, F22, F23, F24] => con(strata.types.TenantSchema, [], 'TenantSchema', [F0, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, (case(Ledg, [[] => lit(bool(false)), [D] => case(D, [[Us, Ps, Lims] => prim(boolAnd, [prim(intEq, [app(ref(std.map.size, [adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])]), Us), lit(int(0))]), prim(boolAnd, [prim(intEq, [app(ref(std.map.size, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), Ps), lit(int(0))]), prim(intEq, [prim(arrLen(adt(strata.types.LedgerLimit, [])), [Lims]), lit(int(0))])])])])]) -> con(std.Option, [adt(strata.types.LedgerDeclarations, [])], 'None', []) ; Ledg), F16, F17, F18, F19, F20, F21, F22, F23, F24])]).
note $tidy :: doc("rust crates/kernel/src/ledger.rs:1291-1299 ledger::tidy [rules: mut-threading]").

def $tidy_state :: arrow(option(adt(strata.types.LedgerState, [])), [], option(adt(strata.types.LedgerState, []))).
$tidy_state(Ledger) := hole(option(adt(strata.types.LedgerState, [])), "crates/kernel/src/ledger.rs:1078").
note $tidy_state :: doc("rust crates/kernel/src/ledger.rs:1078-1090 ledger::tidy_state [rules: mut-threading] -- A ledger state that holds nothing is none at all, so a snapshot without accounts reads and hashes as one of a tenant that never posted.").

def $tree_needs :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.LedgerPoolName, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], array(adt(strata.types.StateNeed, [])))))).
$tree_needs(Tenant, Pool, Unit, Scope) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/ledger.rs:1531").
note $tree_needs :: doc("rust crates/kernel/src/ledger.rs:1531-1545 ledger::tree_needs -- The needs of [`read_tree_balance`]: the header of the account of each pool of the tree.").

def $unit_declared :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.LedgerUnit, []), [], bool)).
$unit_declared(Schema, Unit) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ledg, _, _, _, _, _, _, _, _, _] => case(Ledg, [[] => lit(bool(false)), [D] => case(D, [[Us51, _, _] => app(app(app(ref(std.map.has, [adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])]), cmp(adt(strata.types.LedgerUnit, []))), Us51), Unit)])])]).
note $unit_declared :: doc("rust crates/kernel/src/ledger.rs:158-163 ledger::unit_declared").

def $unknown_unit :: arrow(adt(strata.types.LedgerUnit, []), [], adt(strata.types.DomainError, [])).
$unknown_unit(Unit) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/ledger.rs:1941").
note $unknown_unit :: doc("rust crates/kernel/src/ledger.rs:1941-1947 ledger::unknown_unit").

def $verify_access :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]))).
$verify_access(State, Ctx) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger.rs:2416").
note $verify_access :: doc("rust crates/kernel/src/ledger.rs:2416-2429 ledger::verify_access -- Who may verify a balance against its journal (CT-287): a holder of `ledger-read` that no ledger policy bounds, since the replay reads every entry of the account.").

