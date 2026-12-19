module strata.kernel.ledger_expiry.

def $DAY_MS :: arrow(unit, [], i64).
$DAY_MS(Unit) := lit(i64(86400000)).
note $DAY_MS :: doc("rust crates/kernel/src/ledger_expiry.rs:52-52 ledger_expiry::DAY_MS [rules: const-as-unit-arrow]").

def $EXPIRY_BATCH :: arrow(unit, [], u32).
$EXPIRY_BATCH(Unit) := lit(u32(100)).
note $EXPIRY_BATCH :: doc("rust crates/kernel/src/ledger_expiry.rs:43-43 ledger_expiry::EXPIRY_BATCH [rules: const-as-unit-arrow] -- The most accounts one expiry transaction handles (LDG-1547).").

def $EXPIRY_KEY_PREFIX :: arrow(unit, [], str).
$EXPIRY_KEY_PREFIX(Unit) := lit(str("expiry:")).
note $EXPIRY_KEY_PREFIX :: doc("rust crates/kernel/src/ledger_expiry.rs:49-49 ledger_expiry::EXPIRY_KEY_PREFIX [rules: const-as-unit-arrow] -- The prefix of the key of an expiry entry; the rest is the start of the bucket in milliseconds.").

def $EXPIRY_REASON :: arrow(unit, [], str).
$EXPIRY_REASON(Unit) := lit(str("expiry")).
note $EXPIRY_REASON :: doc("rust crates/kernel/src/ledger_expiry.rs:47-47 ledger_expiry::EXPIRY_REASON [rules: const-as-unit-arrow] -- The reason of an expiry entry.").

def $HOUR_MS :: arrow(unit, [], i64).
$HOUR_MS(Unit) := lit(i64(3600000)).
note $HOUR_MS :: doc("rust crates/kernel/src/ledger_expiry.rs:51-51 ledger_expiry::HOUR_MS [rules: const-as-unit-arrow]").

def $MAX_BUCKETS :: arrow(unit, [], int).
$MAX_BUCKETS(Unit) := lit(int(36)).
note $MAX_BUCKETS :: doc("rust crates/kernel/src/ledger_expiry.rs:45-45 ledger_expiry::MAX_BUCKETS [rules: const-as-unit-arrow, usize-as-int] -- The most buckets an account header keeps (D-6553).").

def $apply_entry :: arrow(array(adt(strata.types.LedgerBucket, [])), [], arrow(i64, [], arrow(i64, [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.LedgerExpiry, []), [], array(adt(strata.types.LedgerBucket, []))))))).
$apply_entry(Buckets, Before, Amount, Now, Expiry) := hole(array(adt(strata.types.LedgerBucket, [])), "crates/kernel/src/ledger_expiry.rs:105").
note $apply_entry :: doc("rust crates/kernel/src/ledger_expiry.rs:105-147 ledger_expiry::apply_entry [rules: loop-as-recursion] [loops: L136 for carries left: ?; exits exhausted, break] -- The buckets of an account after an entry of `amount` at `now` (`before` is the balance before it): a credit adds to the bucket of its period, a debit consumes the buckets oldest first. Buckets that reach zero are dropped; the buckets stay in order of their start.").

def $cutoff :: arrow(adt(strata.types.LedgerExpiry, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Timestamp, []))).
$cutoff(Expiry, At) := hole(adt(strata.types.Timestamp, []), "crates/kernel/src/ledger_expiry.rs:94").
note $cutoff :: doc("rust crates/kernel/src/ledger_expiry.rs:94-100 ledger_expiry::cutoff -- The start of the latest bucket whose life has ended at `at`: every bucket that starts at or before it is due. The life of the bucket that starts at the cutoff ends at the start of the period that contains `at`, and the life of the next bucket ends after `at`.").

def $decide :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]))))).
$decide(State, Unit, CutoffAt, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.ledger.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/ledger_expiry.rs:217").
note $decide :: doc("rust crates/kernel/src/ledger_expiry.rs:217-362 ledger_expiry::decide [rules: loop-as-recursion] [loops: L283 for carries events: ?, results: ?, ops: ?; exits exhausted | L292 for (nested 1) carries header: ?, events: ?, results: ?, ops: ?; exits exhausted] -- Decide the intent `ExpireLedger` (contract expire-ledger-credits, CT-812): one transaction that expires every bucket due at `cutoff` in at most [`EXPIRY_BATCH`] accounts of `unit`. Who may decide it: the system (the job of the tenant) or a holder of `ledger-configure`; the effect is the same for both, since the decision depends on the cutoff and the state only. Refusals, each changing nothing: a unit that declares no expiry or a cutoff of a bucket whose life has not ended at `ctx.now` is `InvalidIntent`; a principal that may not is `Unauthorized`. A snapshot that lacks the due accounts is `InsufficientState` naming them. The answer lists one posting result per entry written, in order; an empty list means nothing was due.").

def $due_accounts :: arrow(array(adt(strata.types.LedgerAccount, [])), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(int, [], array(adt(strata.types.LedgerAccount, [])))))).
$due_accounts(Accounts, Unit, Cutoff, Limit) := hole(array(adt(strata.types.LedgerAccount, [])), "crates/kernel/src/ledger_expiry.rs:165").
note $due_accounts :: doc("rust crates/kernel/src/ledger_expiry.rs:165-181 ledger_expiry::due_accounts [rules: iterator-as-array, usize-as-int] -- The accounts of `unit` whose oldest bucket starts at or before `cutoff`, in order of that start and then of the account id, at most `limit` of them: what the need `Expiring` names.").

def $expiry_key :: arrow(adt(strata.types.Timestamp, []), [], str).
$expiry_key(Start) := hole(str, "crates/kernel/src/ledger_expiry.rs:55").
note $expiry_key :: doc("rust crates/kernel/src/ledger_expiry.rs:55-57 ledger_expiry::expiry_key -- The key of the expiry entry of the bucket that starts at `start`.").

def $expiry_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.LedgerUnit, []), [], option(adt(strata.types.LedgerExpiry, [])))).
$expiry_of(Schema, Unit) := hole(option(adt(strata.types.LedgerExpiry, [])), "crates/kernel/src/ledger_expiry.rs:60").
note $expiry_of :: doc("rust crates/kernel/src/ledger_expiry.rs:60-66 ledger_expiry::expiry_of -- The expiry a schema declares for a unit, if it declares one.").

def $header_buckets :: arrow(array(adt(strata.types.LedgerBucket, [])), [], option(array(adt(strata.types.LedgerBucket, [])))).
$header_buckets(Buckets) := hole(option(array(adt(strata.types.LedgerBucket, []))), "crates/kernel/src/ledger_expiry.rs:150").
note $header_buckets :: doc("rust crates/kernel/src/ledger_expiry.rs:150-152 ledger_expiry::header_buckets -- `buckets` as the header keeps them: none at all when there is no credit to expire.").

def $life_end :: arrow(adt(strata.types.LedgerExpiry, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Timestamp, []))).
$life_end(Expiry, Start) := hole(adt(strata.types.Timestamp, []), "crates/kernel/src/ledger_expiry.rs:87").
note $life_end :: doc("rust crates/kernel/src/ledger_expiry.rs:87-89 ledger_expiry::life_end -- The instant the life of the bucket that starts at `start` ends: the start of the period that lies `periods` periods after it.").

def $may_expire :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], bool)).
$may_expire(Tenant, Principal) := hole(bool, "crates/kernel/src/ledger_expiry.rs:193").
note $may_expire :: doc("rust crates/kernel/src/ledger_expiry.rs:193-200 ledger_expiry::may_expire -- Who may decide the expiry of credits: the system, or a holder of `ledger-configure`.").

def $needs :: arrow(adt(strata.types.LedgerUnit, []), [], arrow(adt(strata.types.Timestamp, []), [], array(adt(strata.types.StateNeed, [])))).
$needs(Unit, Cutoff) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/ledger_expiry.rs:184").
note $needs :: doc("rust crates/kernel/src/ledger_expiry.rs:184-190 ledger_expiry::needs -- The needs of an `ExpireLedger` intent: the due accounts, at most one batch.").

def $oldest_bucket :: arrow(adt(strata.types.LedgerAccount, []), [], option(adt(strata.types.Timestamp, []))).
$oldest_bucket(Account) := hole(option(adt(strata.types.Timestamp, [])), "crates/kernel/src/ledger_expiry.rs:155").
note $oldest_bucket :: doc("rust crates/kernel/src/ledger_expiry.rs:155-161 ledger_expiry::oldest_bucket -- The start of the oldest bucket of a header: what the index of due accounts orders by.").

def $refuse_with :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, [])))).
$refuse_with(Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/ledger_expiry.rs:202").
note $refuse_with :: doc("rust crates/kernel/src/ledger_expiry.rs:202-205 ledger_expiry::refuse_with [rules: into-string-as-str]").

def $shift_periods :: arrow(adt(strata.types.LedgerPeriod, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(i64, [], adt(strata.types.Timestamp, [])))).
$shift_periods(Hour(), Start, N) := hole(adt(strata.types.Timestamp, []), "crates/kernel/src/ledger_expiry.rs:72 Hour").
$shift_periods(Day(), Start, N) := hole(adt(strata.types.Timestamp, []), "crates/kernel/src/ledger_expiry.rs:73 Day").
$shift_periods(Week(), Start, N) := hole(adt(strata.types.Timestamp, []), "crates/kernel/src/ledger_expiry.rs:74 Week").
$shift_periods(Month(), Start, N) := hole(adt(strata.types.Timestamp, []), "crates/kernel/src/ledger_expiry.rs:75 Month").
note $shift_periods :: doc("rust crates/kernel/src/ledger_expiry.rs:70-83 ledger_expiry::shift_periods -- The start of the period that lies `n` periods from the period that starts at `start`; `n` may be negative. Weeks start on Monday and months are calendar months, in UTC.").

