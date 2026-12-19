module strata.kernel.ledger_chain.

type $Break :: Break(account: adt(strata.types.LedgerAccountId, []), sequence: u64, code: str).
derive $Break :: [eq].
note $Break :: doc("rust crates/kernel/src/ledger_chain.rs:68 ledger_chain::Break -- Where a journal first fails its check.").
type $Refusal :: Refusal(code: str, message: str).
derive $Refusal :: [eq].
note $Refusal :: doc("rust crates/kernel/src/ledger_chain.rs:167 ledger_chain::Refusal -- A restore refused, with its code and why.").

def $BALANCE_DRIFT :: arrow(unit, [], str).
$BALANCE_DRIFT(Unit) := lit(str("balance-drift")).
note $BALANCE_DRIFT :: doc("rust crates/kernel/src/ledger_chain.rs:20-20 ledger_chain::BALANCE_DRIFT [rules: const-as-unit-arrow] -- The code of a journal whose stored balance is not the sum of its entries (LDG-020).").

def $CHAIN_BROKEN :: arrow(unit, [], str).
$CHAIN_BROKEN(Unit) := lit(str("chain-broken")).
note $CHAIN_BROKEN :: doc("rust crates/kernel/src/ledger_chain.rs:18-18 ledger_chain::CHAIN_BROKEN [rules: const-as-unit-arrow] -- The code of a journal whose chain does not hold (LDG-2922).").

def $HEAD_BEHIND_ANCHOR :: arrow(unit, [], str).
$HEAD_BEHIND_ANCHOR(Unit) := lit(str("head-behind-anchor")).
note $HEAD_BEHIND_ANCHOR :: doc("rust crates/kernel/src/ledger_chain.rs:24-24 ledger_chain::HEAD_BEHIND_ANCHOR [rules: const-as-unit-arrow] -- The code of a restore or an import whose head is older than the last anchor (LDG-2924).").

def $RESTORE_DROPS_ENTRIES :: arrow(unit, [], str).
$RESTORE_DROPS_ENTRIES(Unit) := lit(str("restore-drops-entries")).
note $RESTORE_DROPS_ENTRIES :: doc("rust crates/kernel/src/ledger_chain.rs:22-22 ledger_chain::RESTORE_DROPS_ENTRIES [rules: const-as-unit-arrow] -- The code of a restore that would drop an entry the journal holds (LDG-2911).").

def $anchor_refusal :: arrow(map(str, tuple(u64, str)), [], arrow(adt(strata.types.LedgerState, []), [], option(adt(strata.kernel.ledger_chain.Refusal, [])))).
$anchor_refusal(Anchors, Snapshot) := hole(option(adt(strata.kernel.ledger_chain.Refusal, [])), "crates/kernel/src/ledger_chain.rs:219").
note $anchor_refusal :: doc("rust crates/kernel/src/ledger_chain.rs:219-262 ledger_chain::anchor_refusal [rules: loop-as-recursion] [loops: L223 for carries nothing; exits exhausted, return] -- Whether the journal head of a restore or an import is older than the last anchor of the audit log (LDG-2924): an anchor is the number and hash of the last entry an account had at a commit. The snapshot must reach that number, and when it holds the entry it must hold the one that was anchored. `anchors` maps the text of an account id to its newest anchor.").

def $check_journal :: arrow(adt(strata.types.LedgerAccountId, []), [], arrow(option(adt(strata.types.LedgerAccount, [])), [], arrow(array(adt(strata.types.LedgerEntry, [])), [], option(adt(strata.kernel.ledger_chain.Break, []))))).
$check_journal(Account, Header, Entries) := hole(option(adt(strata.kernel.ledger_chain.Break, [])), "crates/kernel/src/ledger_chain.rs:81").
note $check_journal :: doc("rust crates/kernel/src/ledger_chain.rs:81-138 ledger_chain::check_journal [rules: loop-as-recursion] [loops: L96 for carries previous: ?, chained: bool, sum: i64; exits exhausted, return] -- Check the journal of one account (LDG-2921, LDG-2922): the numbers run from one without a gap, each chained entry names the hash of the one before it and hashes to its own, an entry made before the chain existed may precede the chained ones and none may follow them, the header names the last number and the head, and the balance is the sum of the entries. `entries` is the whole journal in order. The first failure is the answer.").

def $check_state :: arrow(adt(strata.types.LedgerState, []), [], adt(strata.types.Result, [u64, adt(strata.kernel.ledger_chain.Break, [])])).
$check_state(Ledger) := hole(adt(strata.types.Result, [u64, adt(strata.kernel.ledger_chain.Break, [])]), "crates/kernel/src/ledger_chain.rs:142").
note $check_state :: doc("rust crates/kernel/src/ledger_chain.rs:142-163 ledger_chain::check_state [rules: loop-as-recursion] [loops: L144 for carries read: u64; exits exhausted, return | L151 for carries nothing; exits exhausted, return] -- Check every account of a complete ledger state, in the order of the account ids; the first failure is the answer. Returns the number of entries read when none fails.").

def $entry_hash :: arrow(adt(strata.types.LedgerEntry, []), [], arrow(str, [], str)).
$entry_hash(Entry, Previous) := hole(str, "crates/kernel/src/ledger_chain.rs:37").
note $entry_hash :: doc("rust crates/kernel/src/ledger_chain.rs:37-50 ledger_chain::entry_hash -- The hash of an entry that follows the entry hashed `previous`: SHA-256 over the canonical form of the account, number, amount, key, reason, time, correction and transaction of the entry and `previous`. `caused_by` is not in it, because an erasure clears it and the chain must verify before and after (LDG-027).").

def $genesis :: arrow(adt(strata.types.LedgerAccountId, []), [], str).
$genesis(Account) := hole(str, "crates/kernel/src/ledger_chain.rs:29").
note $genesis :: doc("rust crates/kernel/src/ledger_chain.rs:29-31 ledger_chain::genesis -- The genesis value of the journal of an account: the hash the first entry names as its predecessor. The account id derives from the tenant, so the value is the tenant's and the account's alone.").

def $heads :: arrow(option(adt(strata.types.LedgerState, [])), [], map(str, tuple(u64, option(str)))).
$heads(Ledger) := hole(map(str, tuple(u64, option(str))), "crates/kernel/src/ledger_chain.rs:205").
note $heads :: doc("rust crates/kernel/src/ledger_chain.rs:205-213 ledger_chain::heads -- The heads of the journals a state holds: the number of the last entry and the head hash of each account, by the text of its id.").

def $previous_of :: arrow(option(adt(strata.types.LedgerAccount, [])), [], arrow(adt(strata.types.LedgerAccountId, []), [], str)).
$previous_of(Header, Account) := hole(str, "crates/kernel/src/ledger_chain.rs:53").
note $previous_of :: doc("rust crates/kernel/src/ledger_chain.rs:53-57 ledger_chain::previous_of -- The hash an entry written after `header` names as its predecessor.").

def $restore_refusal :: arrow(map(str, tuple(u64, option(str))), [], arrow(adt(strata.types.LedgerState, []), [], option(adt(strata.kernel.ledger_chain.Refusal, [])))).
$restore_refusal(Current, Snapshot) := hole(option(adt(strata.kernel.ledger_chain.Refusal, [])), "crates/kernel/src/ledger_chain.rs:176").
note $restore_refusal :: doc("rust crates/kernel/src/ledger_chain.rs:176-201 ledger_chain::restore_refusal [rules: loop-as-recursion] [loops: L180 for carries nothing; exits exhausted, return] -- Whether restoring `snapshot` over `current` would drop or change an entry (LDG-2911): the snapshot must hold every account of the journal with at least its last number, and an account with the same last number must have the same head. A snapshot of a journal that is a prefix of the journal it replaces would silently drop rows, so it is refused.").

def $seal :: arrow(adt(strata.types.LedgerEntry, []), [], arrow(str, [], adt(strata.types.LedgerEntry, []))).
$seal(Entry, Previous) := hole(adt(strata.types.LedgerEntry, []), "crates/kernel/src/ledger_chain.rs:60").
note $seal :: doc("rust crates/kernel/src/ledger_chain.rs:60-64 ledger_chain::seal -- The entry with its chain fields set: it follows the journal whose head is `previous`.").

