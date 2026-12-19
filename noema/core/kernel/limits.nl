module strata.kernel.limits.

def $DEFAULT_PAGE_SIZE :: arrow(unit, [], u32).
$DEFAULT_PAGE_SIZE(Unit) := hole(u32, "crates/kernel/src/limits.rs:28").
note $DEFAULT_PAGE_SIZE :: doc("rust crates/kernel/src/limits.rs:28-28 limits::DEFAULT_PAGE_SIZE [rules: const-as-unit-arrow] -- The page size of a named query read that names none and whose query declares no limit.").

def $MAX_AGGREGATES_PER_QUERY :: arrow(unit, [], int).
$MAX_AGGREGATES_PER_QUERY(Unit) := hole(int, "crates/kernel/src/limits.rs:64").
note $MAX_AGGREGATES_PER_QUERY :: doc("rust crates/kernel/src/limits.rs:64-64 limits::MAX_AGGREGATES_PER_QUERY [rules: const-as-unit-arrow, usize-as-int] -- The most aggregates one named query may declare (D-7320, AGG-2320).").

def $MAX_AGGREGATE_GROUPS :: arrow(unit, [], int).
$MAX_AGGREGATE_GROUPS(Unit) := hole(int, "crates/kernel/src/limits.rs:68").
note $MAX_AGGREGATE_GROUPS :: doc("rust crates/kernel/src/limits.rs:68-68 limits::MAX_AGGREGATE_GROUPS [rules: const-as-unit-arrow, usize-as-int] -- The most groups an aggregate may answer with (D-7320, AGG-2323).").

def $MAX_ANCESTOR_HOPS :: arrow(unit, [], u32).
$MAX_ANCESTOR_HOPS(Unit) := hole(u32, "crates/kernel/src/limits.rs:35").
note $MAX_ANCESTOR_HOPS :: doc("rust crates/kernel/src/limits.rs:35-35 limits::MAX_ANCESTOR_HOPS [rules: const-as-unit-arrow] -- The most reference hops an `ancestor_of` walk may take (WG-5510). Past it the walk is an error, never a silent answer.").

def $MAX_AUTOMATION_STEPS :: arrow(unit, [], int).
$MAX_AUTOMATION_STEPS(Unit) := hole(int, "crates/kernel/src/limits.rs:45").
note $MAX_AUTOMATION_STEPS :: doc("rust crates/kernel/src/limits.rs:45-45 limits::MAX_AUTOMATION_STEPS [rules: const-as-unit-arrow, usize-as-int] -- The most steps one automation may declare (automation-def, CT-792).").

def $MAX_CAPABILITIES :: arrow(unit, [], int).
$MAX_CAPABILITIES(Unit) := hole(int, "crates/kernel/src/limits.rs:74").
note $MAX_CAPABILITIES :: doc("rust crates/kernel/src/limits.rs:74-74 limits::MAX_CAPABILITIES [rules: const-as-unit-arrow, usize-as-int] -- The most capabilities a schema may declare (D-6590).").

def $MAX_COMPUTED_FANOUT :: arrow(unit, [], int).
$MAX_COMPUTED_FANOUT(Unit) := hole(int, "crates/kernel/src/limits.rs:108").
note $MAX_COMPUTED_FANOUT :: doc("rust crates/kernel/src/limits.rs:108-108 limits::MAX_COMPUTED_FANOUT [rules: const-as-unit-arrow, usize-as-int] -- The most referring records one write may recompute through computed fields (D-8307). A write that would recompute more is refused with limit-exceeded.").

def $MAX_CONDITION_NODES :: arrow(unit, [], int).
$MAX_CONDITION_NODES(Unit) := hole(int, "crates/kernel/src/limits.rs:62").
note $MAX_CONDITION_NODES :: doc("rust crates/kernel/src/limits.rs:62-62 limits::MAX_CONDITION_NODES [rules: const-as-unit-arrow, usize-as-int] -- The most nodes one condition of a tenant operation may have (D-6548, OPR-1549).").

def $MAX_FAN_OUT_BATCH :: arrow(unit, [], u32).
$MAX_FAN_OUT_BATCH(Unit) := hole(u32, "crates/kernel/src/limits.rs:56").
note $MAX_FAN_OUT_BATCH :: doc("rust crates/kernel/src/limits.rs:56-56 limits::MAX_FAN_OUT_BATCH [rules: const-as-unit-arrow] -- The most members one batch of a fan-out step handles (D-6535, WFL-1538).").

def $MAX_FIELDS_PER_OBJECT :: arrow(unit, [], int).
$MAX_FIELDS_PER_OBJECT(Unit) := hole(int, "crates/kernel/src/limits.rs:13").
note $MAX_FIELDS_PER_OBJECT :: doc("rust crates/kernel/src/limits.rs:13-13 limits::MAX_FIELDS_PER_OBJECT [rules: const-as-unit-arrow, usize-as-int] -- The most fields one object type may define.").

def $MAX_HOLD_RULES :: arrow(unit, [], int).
$MAX_HOLD_RULES(Unit) := hole(int, "crates/kernel/src/limits.rs:77").
note $MAX_HOLD_RULES :: doc("rust crates/kernel/src/limits.rs:77-77 limits::MAX_HOLD_RULES [rules: const-as-unit-arrow, usize-as-int] -- The most hold rules a tenant declares (D-8400).").

def $MAX_LEDGER_ACCOUNT_LIMITS :: arrow(unit, [], int).
$MAX_LEDGER_ACCOUNT_LIMITS(Unit) := hole(int, "crates/kernel/src/limits.rs:103").
note $MAX_LEDGER_ACCOUNT_LIMITS :: doc("rust crates/kernel/src/limits.rs:103-103 limits::MAX_LEDGER_ACCOUNT_LIMITS [rules: const-as-unit-arrow, usize-as-int] -- The most limits of single ledger accounts a tenant may declare (D-6554, LDG-1550).").

def $MAX_LEDGER_AMOUNT :: arrow(unit, [], i64).
$MAX_LEDGER_AMOUNT(Unit) := hole(i64, "crates/kernel/src/limits.rs:86").
note $MAX_LEDGER_AMOUNT :: doc("rust crates/kernel/src/limits.rs:86-86 limits::MAX_LEDGER_AMOUNT [rules: const-as-unit-arrow] -- The largest magnitude of a ledger amount and of a ledger balance, 2^53 - 1 (D-5004).").

def $MAX_LEDGER_KEY_BYTES :: arrow(unit, [], int).
$MAX_LEDGER_KEY_BYTES(Unit) := hole(int, "crates/kernel/src/limits.rs:88").
note $MAX_LEDGER_KEY_BYTES :: doc("rust crates/kernel/src/limits.rs:88-88 limits::MAX_LEDGER_KEY_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest idempotency key of a ledger entry, in bytes (rec-ledger-entry).").

def $MAX_LEDGER_POOLS :: arrow(unit, [], int).
$MAX_LEDGER_POOLS(Unit) := hole(int, "crates/kernel/src/limits.rs:101").
note $MAX_LEDGER_POOLS :: doc("rust crates/kernel/src/limits.rs:101-101 limits::MAX_LEDGER_POOLS [rules: const-as-unit-arrow, usize-as-int] -- The most ledger pools a tenant may declare (D-6554, LDG-1550).").

def $MAX_LEDGER_POSTINGS :: arrow(unit, [], int).
$MAX_LEDGER_POSTINGS(Unit) := hole(int, "crates/kernel/src/limits.rs:94").
note $MAX_LEDGER_POSTINGS :: doc("rust crates/kernel/src/limits.rs:94-94 limits::MAX_LEDGER_POSTINGS [rules: const-as-unit-arrow, usize-as-int] -- The most postings one `PostLedger` intent may make (as a tenant operation, D-6548).").

def $MAX_LEDGER_RANK_SCAN :: arrow(unit, [], u32).
$MAX_LEDGER_RANK_SCAN(Unit) := hole(u32, "crates/kernel/src/limits.rs:105").
note $MAX_LEDGER_RANK_SCAN :: doc("rust crates/kernel/src/limits.rs:105-105 limits::MAX_LEDGER_RANK_SCAN [rules: const-as-unit-arrow] -- The most accounts one ranked listing may examine (D-6552, LDG-1543).").

def $MAX_LEDGER_REASON_BYTES :: arrow(unit, [], int).
$MAX_LEDGER_REASON_BYTES(Unit) := hole(int, "crates/kernel/src/limits.rs:90").
note $MAX_LEDGER_REASON_BYTES :: doc("rust crates/kernel/src/limits.rs:90-90 limits::MAX_LEDGER_REASON_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest reason of a ledger entry, in bytes (rec-ledger-entry).").

def $MAX_LEDGER_SCOPE_BYTES :: arrow(unit, [], int).
$MAX_LEDGER_SCOPE_BYTES(Unit) := hole(int, "crates/kernel/src/limits.rs:92").
note $MAX_LEDGER_SCOPE_BYTES :: doc("rust crates/kernel/src/limits.rs:92-92 limits::MAX_LEDGER_SCOPE_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest scope of a ledger account, in bytes (D-6551).").

def $MAX_LEDGER_TRANSACTION_LEGS :: arrow(unit, [], int).
$MAX_LEDGER_TRANSACTION_LEGS(Unit) := hole(int, "crates/kernel/src/limits.rs:97").
note $MAX_LEDGER_TRANSACTION_LEGS :: doc("rust crates/kernel/src/limits.rs:97-97 limits::MAX_LEDGER_TRANSACTION_LEGS [rules: const-as-unit-arrow, usize-as-int] -- The most entries one ledger transaction may name, whatever the tenant declares (LDG-2914): the tenant's own maximum is the setting `ledger_max_transaction_legs`, and this is its ceiling.").

def $MAX_LEDGER_UNITS :: arrow(unit, [], int).
$MAX_LEDGER_UNITS(Unit) := hole(int, "crates/kernel/src/limits.rs:99").
note $MAX_LEDGER_UNITS :: doc("rust crates/kernel/src/limits.rs:99-99 limits::MAX_LEDGER_UNITS [rules: const-as-unit-arrow, usize-as-int] -- The most ledger units a tenant may declare (D-6554, LDG-1550).").

def $MAX_LIST_LEN :: arrow(unit, [], int).
$MAX_LIST_LEN(Unit) := hole(int, "crates/kernel/src/limits.rs:9").
note $MAX_LIST_LEN :: doc("rust crates/kernel/src/limits.rs:9-9 limits::MAX_LIST_LEN [rules: const-as-unit-arrow, usize-as-int] -- The most items in one list value.").

def $MAX_OBJECTS :: arrow(unit, [], int).
$MAX_OBJECTS(Unit) := hole(int, "crates/kernel/src/limits.rs:15").
note $MAX_OBJECTS :: doc("rust crates/kernel/src/limits.rs:15-15 limits::MAX_OBJECTS [rules: const-as-unit-arrow, usize-as-int] -- The most object types a schema may define.").

def $MAX_OPERATION_POSTINGS :: arrow(unit, [], int).
$MAX_OPERATION_POSTINGS(Unit) := hole(int, "crates/kernel/src/limits.rs:60").
note $MAX_OPERATION_POSTINGS :: doc("rust crates/kernel/src/limits.rs:60-60 limits::MAX_OPERATION_POSTINGS [rules: const-as-unit-arrow, usize-as-int] -- The most posting steps one tenant operation may declare (D-6548, OPR-1549).").

def $MAX_OPERATION_STEPS :: arrow(unit, [], int).
$MAX_OPERATION_STEPS(Unit) := hole(int, "crates/kernel/src/limits.rs:58").
note $MAX_OPERATION_STEPS :: doc("rust crates/kernel/src/limits.rs:58-58 limits::MAX_OPERATION_STEPS [rules: const-as-unit-arrow, usize-as-int] -- The most steps one tenant operation may declare (D-6548, OPR-1549).").

def $MAX_PAGE_SIZE :: arrow(unit, [], u32).
$MAX_PAGE_SIZE(Unit) := hole(u32, "crates/kernel/src/limits.rs:31").
note $MAX_PAGE_SIZE :: doc("rust crates/kernel/src/limits.rs:31-31 limits::MAX_PAGE_SIZE [rules: const-as-unit-arrow] -- The largest page size a named query read may ask for, and the largest `limit` a named query may declare.").

def $MAX_POLICIES :: arrow(unit, [], int).
$MAX_POLICIES(Unit) := hole(int, "crates/kernel/src/limits.rs:17").
note $MAX_POLICIES :: doc("rust crates/kernel/src/limits.rs:17-17 limits::MAX_POLICIES [rules: const-as-unit-arrow, usize-as-int] -- The most policies a schema may define.").

def $MAX_QUERIES :: arrow(unit, [], int).
$MAX_QUERIES(Unit) := hole(int, "crates/kernel/src/limits.rs:19").
note $MAX_QUERIES :: doc("rust crates/kernel/src/limits.rs:19-19 limits::MAX_QUERIES [rules: const-as-unit-arrow, usize-as-int] -- The most named queries a schema may define.").

def $MAX_READ_IDS :: arrow(unit, [], int).
$MAX_READ_IDS(Unit) := hole(int, "crates/kernel/src/limits.rs:23").
note $MAX_READ_IDS :: doc("rust crates/kernel/src/limits.rs:23-23 limits::MAX_READ_IDS [rules: const-as-unit-arrow, usize-as-int] -- The most ids one `Records` read may name.").

def $MAX_RECORD_BYTES :: arrow(unit, [], int).
$MAX_RECORD_BYTES(Unit) := hole(int, "crates/kernel/src/limits.rs:11").
note $MAX_RECORD_BYTES :: doc("rust crates/kernel/src/limits.rs:11-11 limits::MAX_RECORD_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The largest record, in bytes of its JSON encoding.").

def $MAX_SCAN_RECORDS :: arrow(unit, [], u32).
$MAX_SCAN_RECORDS(Unit) := hole(u32, "crates/kernel/src/limits.rs:33").
note $MAX_SCAN_RECORDS :: doc("rust crates/kernel/src/limits.rs:33-33 limits::MAX_SCAN_RECORDS [rules: const-as-unit-arrow] -- The most records a named query that is not bounded by its order may examine.").

def $MAX_SCHEMA_CHANGES :: arrow(unit, [], int).
$MAX_SCHEMA_CHANGES(Unit) := hole(int, "crates/kernel/src/limits.rs:21").
note $MAX_SCHEMA_CHANGES :: doc("rust crates/kernel/src/limits.rs:21-21 limits::MAX_SCHEMA_CHANGES [rules: const-as-unit-arrow, usize-as-int] -- The most changes one `ChangeSchema` intent may carry.").

def $MAX_SETTINGS :: arrow(unit, [], int).
$MAX_SETTINGS(Unit) := hole(int, "crates/kernel/src/limits.rs:72").
note $MAX_SETTINGS :: doc("rust crates/kernel/src/limits.rs:72-72 limits::MAX_SETTINGS [rules: const-as-unit-arrow, usize-as-int] -- The most setting definitions a schema may hold (D-5046).").

def $MAX_SETTING_OVERRIDES :: arrow(unit, [], int).
$MAX_SETTING_OVERRIDES(Unit) := hole(int, "crates/kernel/src/limits.rs:80").
note $MAX_SETTING_OVERRIDES :: doc("rust crates/kernel/src/limits.rs:80-80 limits::MAX_SETTING_OVERRIDES [rules: const-as-unit-arrow, usize-as-int] -- The most setting overrides a tenant may hold at every level together. The overrides travel with the tenant's state, so the number is bounded.").

def $MAX_STEP_ATTEMPTS :: arrow(unit, [], u32).
$MAX_STEP_ATTEMPTS(Unit) := hole(u32, "crates/kernel/src/limits.rs:47").
note $MAX_STEP_ATTEMPTS :: doc("rust crates/kernel/src/limits.rs:47-47 limits::MAX_STEP_ATTEMPTS [rules: const-as-unit-arrow] -- The most attempts the retry policy of one automation step may name (D-6529).").

def $MAX_STEP_DELAY_MS :: arrow(unit, [], u64).
$MAX_STEP_DELAY_MS(Unit) := hole(u64, "crates/kernel/src/limits.rs:49").
note $MAX_STEP_DELAY_MS :: doc("rust crates/kernel/src/limits.rs:49-49 limits::MAX_STEP_DELAY_MS [rules: const-as-unit-arrow] -- The longest delay between two attempts of an automation step, in milliseconds: one day (D-6529).").

def $MAX_STEP_TIMEOUT_MS :: arrow(unit, [], u64).
$MAX_STEP_TIMEOUT_MS(Unit) := hole(u64, "crates/kernel/src/limits.rs:52").
note $MAX_STEP_TIMEOUT_MS :: doc("rust crates/kernel/src/limits.rs:52-52 limits::MAX_STEP_TIMEOUT_MS [rules: const-as-unit-arrow] -- The longest time one attempt of an automation step may take, in milliseconds: fifteen minutes (D-6529).").

def $MAX_STRING_BYTES :: arrow(unit, [], int).
$MAX_STRING_BYTES(Unit) := hole(int, "crates/kernel/src/limits.rs:7").
note $MAX_STRING_BYTES :: doc("rust crates/kernel/src/limits.rs:7-7 limits::MAX_STRING_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest string value, in bytes.").

def $MAX_SUMMARY_FAN_OUT :: arrow(unit, [], u32).
$MAX_SUMMARY_FAN_OUT(Unit) := hole(u32, "crates/kernel/src/limits.rs:70").
note $MAX_SUMMARY_FAN_OUT :: doc("rust crates/kernel/src/limits.rs:70-70 limits::MAX_SUMMARY_FAN_OUT [rules: const-as-unit-arrow] -- The most parents one record of a maintained roll-up may count toward (D-8707, SCL-027).").

def $MAX_TOP_LEN :: arrow(unit, [], u32).
$MAX_TOP_LEN(Unit) := hole(u32, "crates/kernel/src/limits.rs:66").
note $MAX_TOP_LEN :: doc("rust crates/kernel/src/limits.rs:66-66 limits::MAX_TOP_LEN [rules: const-as-unit-arrow] -- The most records a top aggregate may list (D-5060, AGG-2322).").

def $MAX_TREE_CHILDREN :: arrow(unit, [], u32).
$MAX_TREE_CHILDREN(Unit) := hole(u32, "crates/kernel/src/limits.rs:41").
note $MAX_TREE_CHILDREN :: doc("rust crates/kernel/src/limits.rs:41-41 limits::MAX_TREE_CHILDREN [rules: const-as-unit-arrow] -- The most children one record may have below it in a descendants read (the largest page, MAX_PAGE_SIZE).").

def $MAX_TREE_DEPTH :: arrow(unit, [], u32).
$MAX_TREE_DEPTH(Unit) := hole(u32, "crates/kernel/src/limits.rs:37").
note $MAX_TREE_DEPTH :: doc("rust crates/kernel/src/limits.rs:37-37 limits::MAX_TREE_DEPTH [rules: const-as-unit-arrow] -- The most levels below its root a descendants query may read (WG-5510, `TreeDef::max_depth`).").

def $MAX_TREE_NODES :: arrow(unit, [], int).
$MAX_TREE_NODES(Unit) := hole(int, "crates/kernel/src/limits.rs:39").
note $MAX_TREE_NODES :: doc("rust crates/kernel/src/limits.rs:39-39 limits::MAX_TREE_NODES [rules: const-as-unit-arrow, usize-as-int] -- The most records a descendants read may reach in all, the scan window of a named query (KRN-1288).").

def $MAX_TRIGGERS :: arrow(unit, [], int).
$MAX_TRIGGERS(Unit) := hole(int, "crates/kernel/src/limits.rs:43").
note $MAX_TRIGGERS :: doc("rust crates/kernel/src/limits.rs:43-43 limits::MAX_TRIGGERS [rules: const-as-unit-arrow, usize-as-int] -- The most triggers a schema may define (CT-790).").

def $MAX_UNIQUE_BYTES :: arrow(unit, [], int).
$MAX_UNIQUE_BYTES(Unit) := hole(int, "crates/kernel/src/limits.rs:26").
note $MAX_UNIQUE_BYTES :: doc("rust crates/kernel/src/limits.rs:26-26 limits::MAX_UNIQUE_BYTES [rules: const-as-unit-arrow, usize-as-int] -- The longest JSON encoding of a value in a unique field, in bytes. It is below the storage index's own cut-off, so a unique lookup is always an index lookup.").

def $MAX_UNIQUE_FIELDS :: arrow(unit, [], int).
$MAX_UNIQUE_FIELDS(Unit) := hole(int, "crates/kernel/src/limits.rs:84").
note $MAX_UNIQUE_FIELDS :: doc("rust crates/kernel/src/limits.rs:84-84 limits::MAX_UNIQUE_FIELDS [rules: const-as-unit-arrow, usize-as-int] -- The most fields of one composite unique constraint (D-6558, CMS-1556).").

def $MAX_WAIT_MS :: arrow(unit, [], u64).
$MAX_WAIT_MS(Unit) := hole(u64, "crates/kernel/src/limits.rs:54").
note $MAX_WAIT_MS :: doc("rust crates/kernel/src/limits.rs:54-54 limits::MAX_WAIT_MS [rules: const-as-unit-arrow] -- The longest wait of an automation step, in milliseconds: 366 days (D-6535, WFL-1537).").

def $MIN_UNIQUE_FIELDS :: arrow(unit, [], int).
$MIN_UNIQUE_FIELDS(Unit) := hole(int, "crates/kernel/src/limits.rs:82").
note $MIN_UNIQUE_FIELDS :: doc("rust crates/kernel/src/limits.rs:82-82 limits::MIN_UNIQUE_FIELDS [rules: const-as-unit-arrow, usize-as-int] -- The fewest fields of one composite unique constraint (D-6558, CMS-1556).").

def $encoded_len :: arrow(adt(strata.types.Value, []), [], int).
$encoded_len(Value) := hole(int, "crates/kernel/src/limits.rs:127").
note $encoded_len :: doc("rust crates/kernel/src/limits.rs:127-129 limits::encoded_len [rules: usize-as-int] -- The JSON encoding of a value, as the storage index keys it.").

def $value_problem :: arrow(adt(strata.types.Value, []), [], option(str)).
$value_problem(Value) := hole(option(str), "crates/kernel/src/limits.rs:111").
note $value_problem :: doc("rust crates/kernel/src/limits.rs:111-124 limits::value_problem -- The first limit a value breaks, as a description, or `None`.").

