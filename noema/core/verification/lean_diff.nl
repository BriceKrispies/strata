module strata.verification.lean_diff.

type $ByDesign :: ByDesign(name: str, reason: str, explains: arrow(array(adt(strata.verification.lean_diff.Op, [])), [], arrow(str, [], arrow(str, [], bool)))).
note $ByDesign :: doc("rust crates/verification/src/lean_diff.rs:64 lean_diff::ByDesign -- One accepted difference.").
type $Caller :: User(u64) | System() | Anonymous().
derive $Caller :: [eq].
note $Caller :: doc("rust crates/verification/src/lean_diff.rs:74 lean_diff::Caller -- Who makes a generated operation: a user by its number, the system (which holds no role), or an anonymous caller (which holds `public` only).").
type $Op :: Op(tenant: u64, principal: adt(strata.verification.lean_diff.Caller, []), object: u64, kind: adt(strata.verification.lean_diff.OpKind, []), hop: option(u64)).
derive $Op :: [eq].
note $Op :: doc("rust crates/verification/src/lean_diff.rs:93 lean_diff::Op -- One generated operation.").
type $OpKind :: Create(array(tuple(u64, str))) | Update(u64, option(u64), array(tuple(u64, str))) | Patch(u64, option(u64), array(tuple(u64, str))) | Delete(u64, option(u64)) | Require(u64, bool) | Unique(u64, bool) | Composite(array(u64)) | CreateTenant(u64, str) | Assign(u64, u64) | Revoke(u64, u64) | Team(u64, str) | TeamAssign(u64, u64) | TeamRevoke(u64, u64) | TeamAdd(u64, u64) | TeamRemove(u64, u64) | Invite(u64, str, array(u64), u64) | InviteRevoke(u64) | Redeem(u64, u64, option(str)) | Schema(option(u64), bool, array(str)) | ReadRecords(array(str)) | ReadQuery(str, array(str)) | ReadSearch(str, array(str), array(str)) | ReadAggregate(str, str, array(str)) | SettingWrite(str, str, option(u64), u64, option(str)) | SettingRead(str) | LedgerPost(i64, array(str)) | LedgerExpire(i64, u64, i64) | LedgerTx(i64, str, array(str)) | LedgerRead(u64, str, str, bool) | Invoke(i64, str, option(str), array(tuple(str, str))) | Segment(str) | Plan(str) | Fill(u64, array(str)).
derive $OpKind :: [eq].
note $OpKind :: doc("rust crates/verification/src/lean_diff.rs:108 lean_diff::OpKind -- The intents, with fields as `(field number, value token)` (`s:oak`, `i:3`, `b:1`, `n`, `l:r:1,r:2`, `s*65537:x`, ...) and expected versions as `v=<n>` when present.").
type $Lcg :: Lcg(u64).
note $Lcg :: doc("rust crates/verification/src/lean_diff.rs:397 lean_diff::Lcg").
type $Straddle :: Straddle(fields: array(tuple(u64, str)), big: bool).
note $Straddle :: doc("rust crates/verification/src/lean_diff.rs:658 lean_diff::Straddle -- How the generator built a bound-straddling field set.").
type $Members :: Members(created3: bool, teams: array(u64), invites: array(array(tuple(str, u64)))).
note $Members :: doc("rust crates/verification/src/lean_diff.rs:782 lean_diff::Members -- What a sequence has probably done to the membership of the tenants, so that aimed operations name teams and invitations that exist (an approximation, as for records: a refused operation still counts).").
type $SettingGuess :: SettingGuess(held: map(str, u64), writes: map(str, u64)).
note $SettingGuess :: doc("rust crates/verification/src/lean_diff.rs:2783 lean_diff::SettingGuess -- What the settings generator expects of the overrides it has made so far (slice 12), as if every write it makes were accepted: the revision of each override held (by tenant, setting and subject) and the writes made to each setting of each tenant (the setting's revision counts them). A guess: an expected revision is the guessed one most of the time and another one sometimes, so accepted and refused writes both occur.").
type $Difference :: Difference(scenario: int, line: tuple(int, str, str), lean: array(str), rust: array(str)).
note $Difference :: doc("rust crates/verification/src/lean_diff.rs:4070 lean_diff::Difference -- A difference that no `BY_DESIGN` entry explains.").

def $ADDED_FIELDS :: arrow(unit, [], array(u64)).
$ADDED_FIELDS(Unit) := prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrEmpty(u64), []), lit(u64(13))]), lit(u64(14))]), lit(u64(15))]), lit(u64(16))]).
note $ADDED_FIELDS :: doc("rust crates/verification/src/lean_diff.rs:1453-1453 lean_diff::ADDED_FIELDS [rules: const-as-unit-arrow] -- Fields a schema change adds to a type (the fixture declares none of them), and may later redefine or remove.").

def $BY_DESIGN :: arrow(unit, [], array(adt(strata.verification.lean_diff.ByDesign, []))).
$BY_DESIGN(Unit) := prim(arrEmpty(adt(strata.verification.lean_diff.ByDesign, [])), []).
note $BY_DESIGN :: doc("rust crates/verification/src/lean_diff.rs:61-61 lean_diff::BY_DESIGN [rules: const-as-unit-arrow] -- Known differences between the model and the kernel that are intended, each with its reason. A differing pair of lines is accepted only if an entry explains it. Empty means the two agree everywhere the generator reaches.").

def $COVERAGE_FROM_CASES :: arrow(unit, [], int).
$COVERAGE_FROM_CASES(Unit) := lit(int(1000)).
note $COVERAGE_FROM_CASES :: doc("rust crates/verification/src/lean_diff.rs:4383-4383 lean_diff::COVERAGE_FROM_CASES [rules: const-as-unit-arrow, usize-as-int] -- Runs of at least this many cases must exercise every outcome kind (see [`check_coverage`]).").

def $CURSOR_RECORD :: arrow(unit, [], u64).
$CURSOR_RECORD(Unit) := hole(u64, "crates/verification/src/lean_diff.rs:190").
note $CURSOR_RECORD :: doc("rust crates/verification/src/lean_diff.rs:190-190 lean_diff::CURSOR_RECORD [rules: const-as-unit-arrow] -- The id of a patch or delete that names the record the last read's cursor is on, written `@` (the store differential only: the model does not read it).").

def $Caller.token :: arrow(adt(strata.verification.lean_diff.Caller, []), [], str).
$Caller.token(User(F1)) := hole(str, "crates/verification/src/lean_diff.rs:84 User").
$Caller.token(System()) := hole(str, "crates/verification/src/lean_diff.rs:85 System").
$Caller.token(Anonymous()) := hole(str, "crates/verification/src/lean_diff.rs:86 Anonymous").
note $Caller.token :: doc("rust crates/verification/src/lean_diff.rs:82-88 lean_diff::Caller::token -- The principal as an `op` line names it.").

def $FORTNIGHT_MS :: arrow(unit, [], u64).
$FORTNIGHT_MS(Unit) := lit(u64(1209600000)).
note $FORTNIGHT_MS :: doc("rust crates/verification/src/lean_diff.rs:768-768 lean_diff::FORTNIGHT_MS [rules: const-as-unit-arrow] -- Fourteen days in milliseconds: how long an invitation lasts (ADM-1082).").

def $FREE_ITEM_FIELDS :: arrow(unit, [], array(u64)).
$FREE_ITEM_FIELDS(Unit) := prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrEmpty(u64), []), lit(u64(0))]), lit(u64(4))]), lit(u64(5))]), lit(u64(6))]), lit(u64(8))]), lit(u64(11))]), lit(u64(12))]).
note $FREE_ITEM_FIELDS :: doc("rust crates/verification/src/lean_diff.rs:1447-1447 lean_diff::FREE_ITEM_FIELDS [rules: const-as-unit-arrow] -- The fields the fixture's item declares that no constraint, workflow, policy, query, field read rule or search reads. The kernel refuses a change that removes or retypes a field one of these dependents reads (`dependencies::impact`, and the schema check), and the model holds the dependents that live in the tenant (constraints, workflows, composite unique constraints, policies) but not the queries, read rules and search declarations of the fixture, which the model keeps beside the tenant (`ReadSpec`). A generated change removes or redefines with another type only fields no such dependent reads, so that the two agree on every change the generator makes. Reachable again when the model holds the read declarations (see the slice 11 review note).").

def $FREE_PART_FIELD :: arrow(unit, [], u64).
$FREE_PART_FIELD(Unit) := lit(u64(3)).
note $FREE_PART_FIELD :: doc("rust crates/verification/src/lean_diff.rs:1450-1450 lean_diff::FREE_PART_FIELD [rules: const-as-unit-arrow] -- The part's field that no dependent reads (the part's constraint reads fields 1, 2, 4 and 5, its query field 4).").

def $GENERATED_INTENTS :: arrow(unit, [], array(str)).
$GENERATED_INTENTS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("create"))]), lit(str("update"))]), lit(str("patch"))]), lit(str("delete"))]), lit(str("require"))]), lit(str("unique"))]), lit(str("composite"))]), lit(str("create-tenant"))]), lit(str("assign"))]), lit(str("revoke"))]), lit(str("team"))]), lit(str("team-assign"))]), lit(str("team-revoke"))]), lit(str("team-add"))]), lit(str("team-remove"))]), lit(str("invite"))]), lit(str("invite-revoke"))]), lit(str("redeem"))]), lit(str("schema"))]), lit(str("setting"))]), lit(str("ledger"))]), lit(str("invoke"))]).
note $GENERATED_INTENTS :: doc("rust crates/verification/src/lean_diff.rs:33-56 lean_diff::GENERATED_INTENTS [rules: const-as-unit-arrow] -- The intent kinds the generator produces; each is the word after the principal in an `op` line.").

def $INVOKE_KINDS :: arrow(unit, [], array(str)).
$INVOKE_KINDS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("invoke ok"))]), lit(str("invoke err unauthorized"))]), lit(str("invoke err invalid_intent"))]), lit(str("invoke err invalid"))]), lit(str("invoke err limit_exceeded"))]), lit(str("invoke err not_found"))]), lit(str("invoke err constraint_violated"))]), lit(str("invoke err still_referenced"))]), lit(str("invoke err version_conflict"))]).
note $INVOKE_KINDS :: doc("rust crates/verification/src/lean_diff.rs:3480-3490 lean_diff::INVOKE_KINDS [rules: const-as-unit-arrow] -- The invocation outcomes a run must reach (slice 14): an accepted invocation and each refusal the checks of an invocation can give (the invoker, the key, the inputs, a bound, the subject, a condition, a delete of a record that is still referred to, and a posting replayed under a key with other content). Counted by intent, as the other `REQUIRED_PER_INTENT` entries are.").

def $LEDGER_KINDS :: arrow(unit, [], array(str)).
$LEDGER_KINDS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("ledger-post ok"))]), lit(str("ledger-post ok replay"))]), lit(str("ledger-post ok correction"))]), lit(str("ledger-post ok multi"))]), lit(str("ledger-post err unauthorized"))]), lit(str("ledger-post err not_found"))]), lit(str("ledger-post err invalid_intent"))]), lit(str("ledger-post err self_action"))]), lit(str("ledger-post err version_conflict"))]), lit(str("ledger-post err constraint_violated"))]), lit(str("ledger-tx ok"))]), lit(str("ledger-tx ok replay"))]), lit(str("ledger-tx err unauthorized"))]), lit(str("ledger-tx err invalid_intent"))]), lit(str("ledger-tx err constraint_violated"))]), lit(str("ledger-tx err version_conflict"))]), lit(str("ledger-expire ok entries>0"))]), lit(str("ledger-expire err unauthorized"))]), lit(str("ledger-expire err invalid_intent"))]), lit(str("read-ledger ok ledger-read"))]), lit(str("read-ledger ok owner"))]), lit(str("read-ledger err unauthorized"))]), lit(str("read-ledger err not_found"))]).
note $LEDGER_KINDS :: doc("rust crates/verification/src/lean_diff.rs:3495-3519 lean_diff::LEDGER_KINDS [rules: const-as-unit-arrow] -- The ledger outcomes a run must reach (slice 13): each refusal the ledger intents can give, an accepted posting, a replay, a correction, several postings, an expiry that debits, and each reach of a balance read, with the refusals a read can give. Counted by intent, as the other `REQUIRED_PER_INTENT` entries are.").

def $LEDGER_MONTHS :: arrow(unit, [], array(i64)).
$LEDGER_MONTHS(Unit) := prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrPush(i64), [prim(arrEmpty(i64), []), lit(i64(1767225600000))]), lit(i64(1769904000000))]), lit(i64(1772323200000))]), lit(i64(1775001600000))]), lit(i64(1777593600000))]), lit(i64(1780272000000))]), lit(i64(1782864000000))]), lit(i64(1785542400000))]), lit(i64(1788220800000))]), lit(i64(1790812800000))]), lit(i64(1793491200000))]), lit(i64(1796083200000))]), lit(i64(1798761600000))]), lit(i64(1801440000000))]), lit(i64(1803859200000))]), lit(i64(1806537600000))]).
note $LEDGER_MONTHS :: doc("rust crates/verification/src/lean_diff.rs:2919-2936 lean_diff::LEDGER_MONTHS [rules: const-as-unit-arrow] -- The first instant of each calendar month from January 2026 to April 2027, in milliseconds (UTC). The ledger's periods are computed by the model and the kernel; these are the times the generator aims at, so that a posting, an expiry and its cutoff fall in months that the expiry rule relates.").

def $LIST_LIMIT :: arrow(unit, [], u64).
$LIST_LIMIT(Unit) := lit(u64(1000)).
note $LIST_LIMIT :: doc("rust crates/verification/src/lean_diff.rs:417-417 lean_diff::LIST_LIMIT [rules: const-as-unit-arrow] -- The kernel's list bound (`limits::MAX_LIST_LEN`): a list of this many items is accepted, one more is refused.").

def $LONG_NAMES :: arrow(unit, [], array(str)).
$LONG_NAMES(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("s*220:k"))]), lit(str("s*229:k"))]), lit(str("s*230:k"))]), lit(str("s*231:k"))]).
note $LONG_NAMES :: doc("rust crates/verification/src/lean_diff.rs:2209-2209 lean_diff::LONG_NAMES [rules: const-as-unit-arrow] -- Names whose key (`{\"Str\":\"k…\"}`, ten bytes more than the name) is 230, 239, 240 and 241 bytes long: under, at and one past the index key limit.").

def $Lcg.below :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(u64, adt(strata.verification.lean_diff.Lcg, [])))).
$Lcg.below(Self, Bound) := hole(tuple(u64, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:400").
note $Lcg.below :: doc("rust crates/verification/src/lean_diff.rs:400-406 lean_diff::Lcg::below [rules: mut-threading]").

def $Lcg.pick(TT) :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(array(TT), [], tuple(TT, adt(strata.verification.lean_diff.Lcg, [])))).
$Lcg.pick(Self, Items) := hole(tuple(TT, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:407").
note $Lcg.pick :: doc("rust crates/verification/src/lean_diff.rs:407-409 lean_diff::Lcg::pick [rules: mut-threading]").

def $MIN_OUTCOME_COUNT :: arrow(unit, [], int).
$MIN_OUTCOME_COUNT(Unit) := lit(int(20)).
note $MIN_OUTCOME_COUNT :: doc("rust crates/verification/src/lean_diff.rs:4386-4386 lean_diff::MIN_OUTCOME_COUNT [rules: const-as-unit-arrow, usize-as-int] -- The fewest times each outcome kind must occur in such a run.").

def $NEW_TYPES :: arrow(unit, [], array(u64)).
$NEW_TYPES(Unit) := prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrPush(u64), [prim(arrEmpty(u64), []), lit(u64(5))]), lit(u64(6))]), lit(u64(7))]), lit(u64(8))]).
note $NEW_TYPES :: doc("rust crates/verification/src/lean_diff.rs:1438-1438 lean_diff::NEW_TYPES [rules: const-as-unit-arrow] -- The object types a schema change defines and removes. They are single digits so that the kernel's order of the types (by name, `type5` to `type8`, after `item`, `part` and `ticket`) is the model's (by number). The fixture's own types are never removed: a policy, a role permission and the fixture's queries name them.").

def $Op.render :: arrow(adt(strata.verification.lean_diff.Op, []), [], str).
$Op.render(Self) := hole(str, "crates/verification/src/lean_diff.rs:205").
note $Op.render :: doc("rust crates/verification/src/lean_diff.rs:205-380 lean_diff::Op::render").

def $PAIR_QUERIES :: arrow(unit, [], array(str)).
$PAIR_QUERIES(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("q_pair"))]), lit(str("q_in_pair"))]), lit(str("q_in_pair_desc"))]).
note $PAIR_QUERIES :: doc("rust crates/verification/src/lean_diff.rs:2244-2244 lean_diff::PAIR_QUERIES [rules: const-as-unit-arrow] -- The queries the pair index serves, which share the pair (field 1, field 2): dropping all of them drops the pair's rows, and defining one again builds them in that commit.").

def $PLAN_QUERIES :: arrow(unit, [], array(tuple(str, array(str)))).
$PLAN_QUERIES(Unit) := prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrPush(tuple(str, array(str))), [prim(arrEmpty(tuple(str, array(str))), []), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_all")), prim(arrEmpty(str), [])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_all3")), prim(arrEmpty(str), [])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_range")), prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("lo"))]), lit(str("hi"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_name")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("name"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_elm")), prim(arrEmpty(str), [])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_pair")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("name"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_high")), prim(arrEmpty(str), [])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_mine")), prim(arrEmpty(str), [])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_hidden")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("name"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_flag")), prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("lo"))]), lit(str("name"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_flip")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("lo"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_not")), prim(arrEmpty(str), [])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_text")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("name"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_two")), prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("lo"))]), lit(str("hi"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_in")), prim(arrEmpty(str), [])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_inp")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("names"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_in_rank")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("ranks"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_in_pair")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("names"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_in_none")), prim(arrEmpty(str), [])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_in_eq")), prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("ranks"))]), lit(str("name"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_tagged")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("name"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_in_hidden")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("names"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_in_pair_desc")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("names"))])])]), con(std.Tuple2, [str, array(str)], 'Mk', [lit(str("q_in_rank_on")), prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("ranks"))])])]).
note $PLAN_QUERIES :: doc("rust crates/verification/src/lean_diff.rs:1945-1970 lean_diff::PLAN_QUERIES [rules: const-as-unit-arrow] -- The fixture's queries the kernel plans as a window or an index, with the parameters each declares.").

def $REQUIRED_PER_INTENT :: arrow(unit, [], array(str)).
$REQUIRED_PER_INTENT(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("create ok"))]), lit(str("update ok"))]), lit(str("delete ok"))]), lit(str("require-strict ok"))]), lit(str("require-lax ok"))]), lit(str("create err invalid"))]), lit(str("update err invalid"))]), lit(str("create err dangling_reference"))]), lit(str("update err dangling_reference"))]), lit(str("patch ok"))]), lit(str("patch err invalid"))]), lit(str("patch err dangling_reference"))]), lit(str("patch err not_found"))]), lit(str("patch err version_conflict"))]), lit(str("update err version_conflict"))]), lit(str("delete err version_conflict"))]), lit(str("create err limit_exceeded"))]), lit(str("update err limit_exceeded"))]), lit(str("patch err limit_exceeded"))]), lit(str("delete err still_referenced"))]), lit(str("delete err not_found"))]), lit(str("update err not_found"))]), lit(str("require-strict err migration_rejected"))]), lit(str("require-strict err unauthorized"))]), lit(str("schema ok"))]), lit(str("schema err unauthorized"))]), lit(str("schema err schema_conflict"))]), lit(str("schema err invalid_intent"))]), lit(str("schema err limit_exceeded"))]), lit(str("schema err invalid_schema"))]), lit(str("schema err migration_rejected"))]), lit(str("schema err no_tenant"))]), lit(str("delete err unauthorized"))]), lit(str("create-tenant ok"))]), lit(str("create-tenant err unauthorized"))]), lit(str("create-tenant err invalid_intent"))]), lit(str("create-tenant err tenant_exists"))]), lit(str("assign ok"))]), lit(str("assign err unauthorized"))]), lit(str("assign err unknown_role"))]), lit(str("assign err invalid_intent"))]), lit(str("revoke ok"))]), lit(str("revoke err unauthorized"))]), lit(str("revoke err last_owner"))]), lit(str("team ok"))]), lit(str("team err invalid_intent"))]), lit(str("team-assign ok"))]), lit(str("team-assign err invalid_intent"))]), lit(str("team-assign err unknown_role"))]), lit(str("team-revoke ok"))]), lit(str("team-add ok"))]), lit(str("team-add err invalid_intent"))]), lit(str("team-remove ok"))]), lit(str("invite ok"))]), lit(str("invite err unauthorized"))]), lit(str("invite err invalid_intent"))]), lit(str("invite err unknown_role"))]), lit(str("invite-revoke ok"))]), lit(str("invite-revoke err invalid_intent"))]), lit(str("redeem ok"))]), lit(str("redeem err unauthorized"))]), lit(str("redeem err invalid_intent"))]), lit(str("read-records ok"))]), lit(str("read-records ok rows>0"))]), lit(str("read-records ok rows=0"))]), lit(str("read-records err limit_exceeded"))]), lit(str("read-records err unknown_object"))]), lit(str("read-query ok"))]), lit(str("read-query ok rows>0"))]), lit(str("read-query ok rows=0"))]), lit(str("read-query ok next"))]), lit(str("read-query ok cursor"))]), lit(str("read-query err unknown_query"))]), lit(str("read-query err invalid_intent"))]), lit(str("read-query err limit_exceeded"))]), lit(str("setting ok"))]), lit(str("setting-remove ok"))]), lit(str("setting err unauthorized"))]), lit(str("setting err invalid_intent"))]), lit(str("setting err unknown_object"))]), lit(str("setting err invalid"))]), lit(str("setting err limit_exceeded"))]), lit(str("setting err version_conflict"))]), lit(str("setting-remove err invalid_intent"))]), lit(str("read-setting err unknown_object"))]), lit(str("read-setting err no_tenant"))]), lit(str("read-setting ok source person"))]), lit(str("read-setting ok source team"))]), lit(str("read-setting ok source tenant"))]), lit(str("read-setting ok source default"))]).
note $REQUIRED_PER_INTENT :: doc("rust crates/verification/src/lean_diff.rs:4411-4504 lean_diff::REQUIRED_PER_INTENT [rules: const-as-unit-arrow] -- Outcomes that must also be reached through a particular intent, because reaching the error some other way would not exercise that intent's own rule.").

def $RESERVED_USER :: arrow(unit, [], u64).
$RESERVED_USER(Unit) := lit(u64(1000000)).
note $RESERVED_USER :: doc("rust crates/verification/src/lean_diff.rs:765-765 lean_diff::RESERVED_USER [rules: const-as-unit-arrow] -- The user numbers from this one up are the kernel's reserved principal ids (`lean::RESERVED_FROM`, the model's `reservedFrom`).").

def $SEGMENT_KINDS :: arrow(unit, [], array(str)).
$SEGMENT_KINDS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("segment-define ok"))]), lit(str("segment-define err unauthorized"))]), lit(str("segment-define err invalid_intent"))]), lit(str("segment-define err limit_exceeded"))]), lit(str("segment-remove ok"))]), lit(str("segment-remove err unauthorized"))]), lit(str("segment-remove err not_found"))]), lit(str("segment-rebuild ok"))]), lit(str("segment-event entered change"))]), lit(str("segment-event exited change"))]), lit(str("segment-event entered predicate-change"))]), lit(str("segment-event exited predicate-change"))]), lit(str("segment-event entered member-change"))]), lit(str("segment-event exited member-change"))]), lit(str("segment start-automation"))]), lit(str("segment decline-automation hop-limit"))]).
note $SEGMENT_KINDS :: doc("rust crates/verification/src/lean_diff.rs:3919-3936 lean_diff::SEGMENT_KINDS [rules: const-as-unit-arrow] -- The segment outcomes a run must reach (slice 16), counted by intent (`segment-define`, `segment-remove`, `segment-rebuild`) as the other `REQUIRED_PER_INTENT` entries are, and by `segment_shapes`: an entry and an exit for each reason, a start of an automation by a segment trigger, and a hop-limit decline of one.").

def $SEGMENT_PREDICATE_PAIRS :: arrow(unit, [], array(tuple(str, str))).
$SEGMENT_PREDICATE_PAIRS(Unit) := prim(arrPush(tuple(str, str)), [prim(arrPush(tuple(str, str)), [prim(arrPush(tuple(str, str)), [prim(arrPush(tuple(str, str)), [prim(arrPush(tuple(str, str)), [prim(arrPush(tuple(str, str)), [prim(arrEmpty(tuple(str, str)), []), con(std.Tuple2, [str, str], 'Mk', [lit(str("ge f2 i:5")), lit(str("lt f2 i:5"))])]), con(std.Tuple2, [str, str], 'Mk', [lit(str("lt f2 i:8")), lit(str("ge f2 i:8"))])]), con(std.Tuple2, [str, str], 'Mk', [lit(str("not isnull f2")), lit(str("isnull f2"))])]), con(std.Tuple2, [str, str], 'Mk', [lit(str("eq f1 prin")), lit(str("ne f1 prin"))])]), con(std.Tuple2, [str, str], 'Mk', [lit(str("and ge f2 i:3 lt f2 i:9")), lit(str("or lt f2 i:3 ge f2 i:9"))])]), con(std.Tuple2, [str, str], 'Mk', [lit(str("eq f2 i:7")), lit(str("ne f2 i:7"))])]).
note $SEGMENT_PREDICATE_PAIRS :: doc("rust crates/verification/src/lean_diff.rs:3679-3686 lean_diff::SEGMENT_PREDICATE_PAIRS [rules: const-as-unit-arrow] -- Pairs of predicates over a profile (`f1` the person, `f2` the score): a segment defined with the first and then with the second changes who is a member, so the rebuild after the second one exits and enters persons.").

def $SEGMENT_REFUSALS :: arrow(unit, [], array(tuple(u64, str))).
$SEGMENT_REFUSALS(Unit) := prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrPush(tuple(u64, str)), [prim(arrEmpty(tuple(u64, str)), []), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(2)), lit(str("define 2 low_scorers 20 1 - lt f2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(1)), lit(str("define 2 low_scorers 20 1 - lt f2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(3)), lit(str("define 3 low_scorers 20 1 - lt f2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 _ 20 1 - lt f2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 high_scorers 20 1 - lt f2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 low_scorers 20 2 - lt f2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 low_scorers 20 1 - lt f9 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 low_scorers 20 1 - lt o2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 low_scorers 20 1 - eq p:x i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 low_scorers 20 1 - f2"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 low_scorers 20 1 60 lt f2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 low_scorers 99 1 - lt f2 i:5"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 2 low_scorers 20 1 - eq f2 s:x"))])]), con(std.Tuple2, [u64, str], 'Mk', [lit(u64(0)), lit(str("define 1 high_scorers 20 2 - ge f2 i:10"))])]).
note $SEGMENT_REFUSALS :: doc("rust crates/verification/src/lean_diff.rs:3691-3706 lean_diff::SEGMENT_REFUSALS [rules: const-as-unit-arrow] -- Definitions the segment capability, the name, the principal field, the predicate and the refresh interval refuse, each with the offset from the owner of the caller: `0` the owner, `1` the editor (holds the capability, may not read profiles), `2` a writer (holds no capability).").

def $STRING_LIMIT :: arrow(unit, [], u64).
$STRING_LIMIT(Unit) := lit(u64(65536)).
note $STRING_LIMIT :: doc("rust crates/verification/src/lean_diff.rs:414-414 lean_diff::STRING_LIMIT [rules: const-as-unit-arrow] -- The kernel's string bound, in bytes (`limits::MAX_STRING_BYTES`): a string of this length is accepted, one byte more is refused.").

def $TRIGGER_KINDS :: arrow(unit, [], array(str)).
$TRIGGER_KINDS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("start-automation run-key"))]), lit(str("start-automation no-run-key"))]), lit(str("decline-automation hop-limit"))]), lit(str("decline-automation run-as-suspended"))]), lit(str("decline-automation condition-failed"))]), lit(str("decline-automation automation-inactive"))]), lit(str("event automation-suspended"))]).
note $TRIGGER_KINDS :: doc("rust crates/verification/src/lean_diff.rs:3658-3666 lean_diff::TRIGGER_KINDS [rules: const-as-unit-arrow] -- The trigger outcomes a run must reach (slice 15), as `trigger_shapes` counts them: an automation started with a run key and without one, each decline the kernel gives a trigger (a hop past the limit, a run-as that is suspended, a condition that fails, a draft automation), and the suspension of an automation whose definer may no longer confer its run-as. The kinds only are checked, not the parameters of a start. `automation-removed` is left out on purpose: the kernel refuses to remove an automation that a trigger names, so no run reaches that decline.").

def $UNDECLARED_FIELD :: arrow(unit, [], u64).
$UNDECLARED_FIELD(Unit) := lit(u64(13)).
note $UNDECLARED_FIELD :: doc("rust crates/verification/src/lean_diff.rs:553-553 lean_diff::UNDECLARED_FIELD [rules: const-as-unit-arrow] -- A field no fixture type declares.").

def $aggregate_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$aggregate_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2657").
note $aggregate_op :: doc("rust crates/verification/src/lean_diff.rs:2657-2693 lean_diff::aggregate_op [rules: mut-threading] -- An aggregate (slice 10, second half): a declared aggregate of one of the fixture's queries, or an undeclared one or query, with a filter or a parameter the query declares or does not.").

def $aimed_refs :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(array(tuple(u64, str)), [], arrow(u64, [], arrow(array(u64), [], tuple(adt(strata.verification.lean_diff.Lcg, []), array(tuple(u64, str)), array(u64)))))).
$aimed_refs(Rng, Fields, Created, Referred) := hole(tuple(adt(strata.verification.lean_diff.Lcg, []), array(tuple(u64, str)), array(u64)), "crates/verification/src/lean_diff.rs:627").
note $aimed_refs :: doc("rust crates/verification/src/lean_diff.rs:627-655 lean_diff::aimed_refs [rules: loop-as-recursion, mut-threading] [loops: L634 for carries referred: array(u64), fields: array(tuple(u64, str)); exits exhausted, continue | L642 for carries referred: array(u64), fields: array(tuple(u64, str)); exits exhausted, continue | L647 for (nested 1) carries referred: array(u64), items: ?; exits exhausted] -- Set reference fields (4, 5 and the lists 0 and 8) on `fields` to records the sequence made (so far), now and then to one it has not made yet or an id never issued, and remember what is referred to.").

def $aimed_target :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(u64, adt(strata.verification.lean_diff.Lcg, [])))).
$aimed_target(Rng, Created) := hole(tuple(u64, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:616").
note $aimed_target :: doc("rust crates/verification/src/lean_diff.rs:616-622 lean_diff::aimed_target [rules: mut-threading] -- A reference to a record the sequence made (so far), now and then to one it has not made yet or an id never issued.").

def $between_pages :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], arrow(str, [], arrow(i64, [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])))))).
$between_pages(Rng, Tenant, FilledName, Start) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2214").
note $between_pages :: doc("rust crates/verification/src/lean_diff.rs:2214-2240 lean_diff::between_pages [rules: mut-threading] -- A commit between two pages of a read: a create in the run's name, now and then at an extreme integer or with a name around the index key limit, a patch that may move a record across the cursor, or a delete.").

def $case_seed :: arrow(u64, [], arrow(int, [], u64)).
$case_seed(Base, Index) := hole(u64, "crates/verification/src/lean_diff.rs:4009").
note $case_seed :: doc("rust crates/verification/src/lean_diff.rs:4009-4011 lean_diff::case_seed [rules: usize-as-int] -- The seed of case `index` in a run with base seed `base`.").

def $change_list :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(array(str), adt(strata.verification.lean_diff.Lcg, []))).
$change_list(Rng) := hole(tuple(array(str), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1524").
note $change_list :: doc("rust crates/verification/src/lean_diff.rs:1524-1564 lean_diff::change_list [rules: loop-as-recursion, mut-threading] [loops: L1528 for carries removed: array(u64), mentioned: array(u64), changes: array(str); exits exhausted, continue] -- A list of changes for one `schema` line, one to three of them. A type the list removes is the only type it names in that change and no other change of the list names it: the kernel rewrites and deletes the records of a type the tenant has when it is removed, and defined again or changed in the same list the two disagree on the events (the model holds that a type removed and defined again is refused only when a field of a type names it).").

def $change_target :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(tuple(u64, u64), adt(strata.verification.lean_diff.Lcg, []))).
$change_target(Rng) := hole(tuple(tuple(u64, u64), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1509").
note $change_target :: doc("rust crates/verification/src/lean_diff.rs:1509-1518 lean_diff::change_target [rules: mut-threading] -- A type and a field a generated change may define or remove: a field the change adds, a free field of the fixture (see [`FREE_ITEM_FIELDS`]), or a field of a type a change defines.").

def $check_coverage :: arrow(map(str, int), [], arrow(str, [], adt(strata.types.Result, [unit, str]))).
$check_coverage(Outcomes, MainSource) := hole(adt(strata.types.Result, [unit, str]), "crates/verification/src/lean_diff.rs:4509").
note $check_coverage :: doc("rust crates/verification/src/lean_diff.rs:4509-4539 lean_diff::check_coverage [rules: alias-expanded, usize-as-int] -- Fail when the batch did not reach every outcome kind often enough: `ok`, every error the model can print, and each of [`REQUIRED_PER_INTENT`] occur at least [`MIN_OUTCOME_COUNT`] times, and nothing was unparsed. A generator that stops reaching a rule must fail here, not pass quietly.").

def $chunks :: arrow(str, [], array(array(str))).
$chunks(Output) := hole(array(array(str)), "crates/verification/src/lean_diff.rs:4055").
note $chunks :: doc("rust crates/verification/src/lean_diff.rs:4055-4066 lean_diff::chunks [rules: loop-as-recursion] [loops: L4057 for carries out: array(array(str)); exits exhausted] -- One scenario's output per entry, from its `scenario` line to its `end` line.").

def $composite_fields :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(array(u64), adt(strata.verification.lean_diff.Lcg, []))).
$composite_fields(Rng) := hole(tuple(array(u64), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:590").
note $composite_fields :: doc("rust crates/verification/src/lean_diff.rs:590-601 lean_diff::composite_fields [rules: mut-threading] -- The fields of a composite constraint: usually two or three declared scalars, sometimes a list, a repeated field, an undeclared one, or too few.").

def $count_outcomes :: arrow(array(array(adt(strata.verification.lean_diff.Op, []))), [], arrow(array(array(str)), [], map(str, int))).
$count_outcomes(Scenarios, Lean) := hole(map(str, int), "crates/verification/src/lean_diff.rs:4152").
note $count_outcomes :: doc("rust crates/verification/src/lean_diff.rs:4152-4176 lean_diff::count_outcomes [rules: alias-expanded, loop-as-recursion, usize-as-int] [loops: L4154 for carries counts: map(str, int); exits exhausted | L4156 for (nested 1) carries counts: map(str, int); exits exhausted | L4168 for (nested 2) carries counts: map(str, int); exits exhausted]").

def $default_token :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(str, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$default_token(Rng, Ty) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1475").
note $default_token :: doc("rust crates/verification/src/lean_diff.rs:1475-1490 lean_diff::default_token [rules: mut-threading] -- A default of a field of type `ty` as a value token: usually one of its type, sometimes of another.").

def $expected_text :: arrow(option(u64), [], str).
$expected_text(Expected) := hole(str, "crates/verification/src/lean_diff.rs:200").
note $expected_text :: doc("rust crates/verification/src/lean_diff.rs:200-202 lean_diff::expected_text").

def $expected_version :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(option(u64), adt(strata.verification.lean_diff.Lcg, [])))).
$expected_version(Rng, Guess) := hole(tuple(option(u64), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:749").
note $expected_version :: doc("rust crates/verification/src/lean_diff.rs:749-757 lean_diff::expected_version [rules: mut-threading] -- The version the sequence guesses a record is at, as an expected version: usually the right one, otherwise one off or far off.").

def $field_list :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(array(tuple(u64, str)), adt(strata.verification.lean_diff.Lcg, []))).
$field_list(Rng) := hole(tuple(array(tuple(u64, str)), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:520").
note $field_list :: doc("rust crates/verification/src/lean_diff.rs:520-550 lean_diff::field_list [rules: loop-as-recursion, mut-threading] [loops: L522 for carries out: tuple(array(tuple(u64, str)), adt(strata.verification.lean_diff.Lcg, [])); exits exhausted | L533 for carries out: tuple(array(tuple(u64, str)), adt(strata.verification.lean_diff.Lcg, [])); exits exhausted]").

def $field_options :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(str, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$field_options(Rng, Ty) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1493").
note $field_options :: doc("rust crates/verification/src/lean_diff.rs:1493-1505 lean_diff::field_options [rules: mut-threading] -- The options after a field's type: `required`, `unique`, `default=<v>`, each now and then.").

def $fields_mut :: arrow(adt(strata.verification.lean_diff.OpKind, []), [], option(array(tuple(u64, str)))).
$fields_mut(Create(F1)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4269 Create").
$fields_mut(Update(F1, F2, F3)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4269 Update").
$fields_mut(Patch(F1, F2, F3)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4269 Patch").
$fields_mut(Delete(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Delete").
$fields_mut(Require(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Require").
$fields_mut(Unique(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Unique").
$fields_mut(Composite(F1)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Composite").
$fields_mut(CreateTenant(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 CreateTenant").
$fields_mut(Assign(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Assign").
$fields_mut(Revoke(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Revoke").
$fields_mut(Team(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Team").
$fields_mut(TeamAssign(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 TeamAssign").
$fields_mut(TeamRevoke(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 TeamRevoke").
$fields_mut(TeamAdd(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 TeamAdd").
$fields_mut(TeamRemove(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 TeamRemove").
$fields_mut(Invite(F1, F2, F3, F4)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Invite").
$fields_mut(InviteRevoke(F1)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 InviteRevoke").
$fields_mut(Redeem(F1, F2, F3)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Redeem").
$fields_mut(Schema(F1, F2, F3)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Schema").
$fields_mut(ReadRecords(F1)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 ReadRecords").
$fields_mut(ReadQuery(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 ReadQuery").
$fields_mut(ReadSearch(F1, F2, F3)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 ReadSearch").
$fields_mut(ReadAggregate(F1, F2, F3)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 ReadAggregate").
$fields_mut(SettingWrite(F1, F2, F3, F4, F5)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 SettingWrite").
$fields_mut(SettingRead(F1)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 SettingRead").
$fields_mut(LedgerPost(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 LedgerPost").
$fields_mut(LedgerExpire(F1, F2, F3)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 LedgerExpire").
$fields_mut(LedgerTx(F1, F2, F3)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 LedgerTx").
$fields_mut(LedgerRead(F1, F2, F3, F4)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 LedgerRead").
$fields_mut(Invoke(F1, F2, F3, F4)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Invoke").
$fields_mut(Segment(F1)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Segment").
$fields_mut(Plan(F1)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Plan").
$fields_mut(Fill(F1, F2)) := hole(option(array(tuple(u64, str))), "crates/verification/src/lean_diff.rs:4299 Fill").
note $fields_mut :: doc("rust crates/verification/src/lean_diff.rs:4267-4301 lean_diff::fields_mut [rules: mut-ref-as-value, mut-return-as-lens] -- The named fields of an operation, when it has any.").

def $fields_mut.put :: arrow(adt(strata.verification.lean_diff.OpKind, []), [], arrow(array(tuple(u64, str)), [], adt(strata.verification.lean_diff.OpKind, []))).
$fields_mut.put(Kind, Part) := hole(adt(strata.verification.lean_diff.OpKind, []), "crates/verification/src/lean_diff.rs:4267").
note $fields_mut.put :: doc("rust crates/verification/src/lean_diff.rs:4267-4301 lean_diff::fields_mut (write-back) [rules: mut-return-as-lens] -- Writes the part `fields_mut` reads back into parameter 1 (the whole); a caller's assignment through the returned `&mut` is this call.").

def $fields_text :: arrow(array(tuple(u64, str)), [], str).
$fields_text(Fields) := hole(str, "crates/verification/src/lean_diff.rs:181").
note $fields_text :: doc("rust crates/verification/src/lean_diff.rs:181-186 lean_diff::fields_text").

def $fill_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$fill_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2075").
note $fill_op :: doc("rust crates/verification/src/lean_diff.rs:2075-2100 lean_diff::fill_op [rules: mut-threading] -- A fill of items: mostly a few, now and then enough to cross the window (200) or the candidate bound (1600). Field `2` counts up or down, field `6` the other way, field `1` is one word.").

def $generate :: arrow(u64, [], array(adt(strata.verification.lean_diff.Op, []))).
$generate(Seed) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:1175").
note $generate :: doc("rust crates/verification/src/lean_diff.rs:1175-1429 lean_diff::generate [rules: alias-expanded, loop-as-recursion] [loops: L1178 for carries nothing; exits exhausted | L1192 for carries ops: ?, created: ?, versions: array(array(u64)), referred: array(array(u64)), big: ?; exits exhausted, continue]").

def $generate_reads :: arrow(u64, [], array(adt(strata.verification.lean_diff.Op, []))).
$generate_reads(Seed) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:3992").
note $generate_reads :: doc("rust crates/verification/src/lean_diff.rs:3992-4006 lean_diff::generate_reads [rules: alias-expanded] -- The scenario of case `seed` with its searches, aggregates, settings and ledger operations placed in (see `with_queries`, `with_settings` and `with_ledger`). `generate` alone is what the fixture scenarios are made of, so the fixture does not change.").

def $generate_store_reads :: arrow(u64, [], array(adt(strata.verification.lean_diff.Op, []))).
$generate_store_reads(Seed) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:2486").
note $generate_store_reads :: doc("rust crates/verification/src/lean_diff.rs:2486-2491 lean_diff::generate_store_reads [rules: alias-expanded] -- [`generate_reads`] with the store-only lines: [`with_query_changes`], [`with_cursor_moves`] and [`with_mine_aggregates`]. The scenarios of the store differential.").

def $home_of :: arrow(u64, [], u64).
$home_of(Tenant) := hole(u64, "crates/verification/src/lean_diff.rs:771").
note $home_of :: doc("rust crates/verification/src/lean_diff.rs:771-777 lean_diff::home_of -- The owner of a tenant: the fixture's for `1` and `2`, and the owner the generator gives tenant `3`.").

def $hop_token :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(option(u64), adt(strata.verification.lean_diff.Lcg, []))).
$hop_token(Rng) := hole(tuple(option(u64), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3527").
note $hop_token :: doc("rust crates/verification/src/lean_diff.rs:3527-3534 lean_diff::hop_token [rules: mut-threading] -- The hop of a generated operation (slice 15): most operations name none (hop zero), some name a hop within the limit, and one in twenty names one past it (9 or 10), which declines the triggers that fire on the operation.").

def $id_text :: arrow(u64, [], str).
$id_text(Id) := hole(str, "crates/verification/src/lean_diff.rs:192").
note $id_text :: doc("rust crates/verification/src/lean_diff.rs:192-198 lean_diff::id_text").

def $in_merge :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], tuple(adt(strata.verification.lean_diff.Lcg, []), array(adt(strata.verification.lean_diff.Op, []))))).
$in_merge(Rng, Ops) := hole(tuple(adt(strata.verification.lean_diff.Lcg, []), array(adt(strata.verification.lean_diff.Op, []))), "crates/verification/src/lean_diff.rs:2498").
note $in_merge :: doc("rust crates/verification/src/lean_diff.rs:2498-2594 lean_diff::in_merge [rules: alias-expanded, loop-as-recursion, mut-threading] [loops: L2522 for carries added: ?; exits exhausted | L2577 for carries added: ?; exits exhausted] -- Fills of several words whose ranks repeat across whole fills, then a run of reads of an `in` query listing them, so several streams yield candidates and merge: mostly a few records a fill, sometimes more than the window (200) a stream, sometimes more than the candidate bound (1600) in all. Past the bound every fill but perhaps the last is marked `false`, which `q_in_pair_desc` and `q_in_rank_on` examine without returning, so readers who see them reach the bound too.").

def $intent_name :: arrow(adt(strata.verification.lean_diff.Op, []), [], str).
$intent_name(Op) := hole(str, "crates/verification/src/lean_diff.rs:4103").
note $intent_name :: doc("rust crates/verification/src/lean_diff.rs:4103-4150 lean_diff::intent_name").

def $invite_address :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(str, adt(strata.verification.lean_diff.Lcg, []))).
$invite_address(Rng) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:853").
note $invite_address :: doc("rust crates/verification/src/lean_diff.rs:853-863 lean_diff::invite_address [rules: mut-threading] -- The address an invitation names: with capitals or spaces to be normalised, or with no `@`.").

def $invite_roles :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(array(u64), adt(strata.verification.lean_diff.Lcg, []))).
$invite_roles(Rng) := hole(tuple(array(u64), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:877").
note $invite_roles :: doc("rust crates/verification/src/lean_diff.rs:877-888 lean_diff::invite_roles [rules: mut-threading] -- The roles an invitation offers.").

def $invoke_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$invoke_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3335").
note $invoke_op :: doc("rust crates/verification/src/lean_diff.rs:3335-3386 lean_diff::invoke_op [rules: mut-threading] -- An invocation (slice 14), by one of the callers a fixture operation distinguishes: the owner, an editor, a writer, the system, an anonymous caller, a user that is no member. The operation is one of the six the fixture defines, or now and then one it does not; its inputs are drawn as for a valid call, then one is now and then left out and one the operation does not declare is now and then added; the key is mostly one of a few names (so that a posting is replayed under it), and now and then empty, malformed or absent.").

def $invoke_value :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(str, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$invoke_value(Rng, Kind) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3298").
note $invoke_value :: doc("rust crates/verification/src/lean_diff.rs:3298-3328 lean_diff::invoke_value [rules: mut-threading] -- One input value of an invocation (slice 14): mostly well formed for `kind` (`text`, `item`, `count` or `amt`), and now and then missing a value (`n`), of the wrong type, or past a bound (a string one byte over the string limit, an amount over the unit's cap, a record that does not exist).").

def $lean_error_names :: arrow(str, [], adt(strata.types.Result, [array(str), str])).
$lean_error_names(MainSource) := hole(adt(strata.types.Result, [array(str), str]), "crates/verification/src/lean_diff.rs:4390").
note $lean_error_names :: doc("rust crates/verification/src/lean_diff.rs:4390-4407 lean_diff::lean_error_names -- The errors the model can print, from the `showErr` function of `Main.lean`: the name after each `=>`.").

def $lean_intents :: arrow(str, [], adt(strata.types.Result, [array(str), str])).
$lean_intents(MainSource) := hole(adt(strata.types.Result, [array(str), str]), "crates/verification/src/lean_diff.rs:4016").
note $lean_intents :: doc("rust crates/verification/src/lean_diff.rs:4016-4052 lean_diff::lean_intents [rules: loop-as-recursion] [loops: L4025 for carries kinds: array(str); exits exhausted, ?, break, continue] -- The intent kinds `Main.lean`'s `parseOp` dispatches: the first word of each arm of the `match rest with` that follows the `op <tenant> <principal>` prefix. Errors when an arm cannot be read, so a new arm in an unfamiliar form cannot slip past unexercised.").

def $ledger_expire_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$ledger_expire_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3174").
note $ledger_expire_op :: doc("rust crates/verification/src/lean_diff.rs:3174-3200 lean_diff::ledger_expire_op [rules: mut-threading] -- A ledger expiry operation (slice 13): by the system, the owner or another caller; of unit `3` most often, so that buckets of the expiring unit fall due, and of a unit without an expiry or that no tenant declares now and then.").

def $ledger_leg :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], arrow(u64, [], arrow(i64, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))))).
$ledger_leg(Rng, Home, Unit, Amount) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3044").
note $ledger_leg :: doc("rust crates/verification/src/lean_diff.rs:3044-3056 lean_diff::ledger_leg [rules: mut-threading] -- One leg's tokens (slice 13): a unit, an owner (unit `3` only the unscoped account of person `100`, as for a posting), the amount, and now and then the scope `s1`.").

def $ledger_owner_token :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$ledger_owner_token(Rng, Home) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2945").
note $ledger_owner_token :: doc("rust crates/verification/src/lean_diff.rs:2945-2955 lean_diff::ledger_owner_token [rules: mut-threading] -- The owner token of a ledger posting or read: the owner's own account most often, a member's, a pool (declared or not) or a number that is no member.").

def $ledger_post_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$ledger_post_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3010").
note $ledger_post_op :: doc("rust crates/verification/src/lean_diff.rs:3010-3040 lean_diff::ledger_post_op [rules: mut-threading] -- A ledger posting operation (slice 13): one, two or three postings at one time, by a caller of the tenant or one that is not (the system, an anonymous caller, a member without the ledger capability, a number that is no member).").

def $ledger_posting :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$ledger_posting(Rng, Home) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2963").
note $ledger_posting :: doc("rust crates/verification/src/lean_diff.rs:2963-3006 lean_diff::ledger_posting [rules: mut-threading] -- One posting's tokens (slice 13). Unit `3` (the one that expires) is posted only to the unscoped account of person `100`, so that an expiry never has two due accounts in one tenant: the kernel takes the due accounts of one bucket start in the order of their account id, a SHA-256 hash of the tenant, owner, unit and scope that the model does not compute, so the generator keeps one account in that unit (owner and scope both). Amounts are within `±1000` for unit `1`, the one with a cap, and within `±100000` otherwise, so that the cap and the floor are both reached and not every posting crosses them. Keys come from a few names, so that replays, version conflicts and corrections occur.").

def $ledger_read_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$ledger_read_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3204").
note $ledger_read_op :: doc("rust crates/verification/src/lean_diff.rs:3204-3236 lean_diff::ledger_read_op [rules: mut-threading] -- A ledger balance read (slice 13): by the owner of the tenant (who holds `ledger-read`), by the editor or the writer (who reads only their own account), or by a caller that may read nothing.").

def $ledger_repeat :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(adt(strata.verification.lean_diff.Op, []), [], arrow(i64, [], arrow(array(str), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])))))).
$ledger_repeat(Rng, Op, Now, Postings) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3241").
note $ledger_repeat :: doc("rust crates/verification/src/lean_diff.rs:3241-3263 lean_diff::ledger_repeat [rules: mut-threading] -- The posting operation that follows `op` and names the same keys: half the time with the same postings (a replay when the first was accepted, which writes nothing), half the time with each amount moved by one (a key recorded with another amount, `version_conflict`). It is made at a later time and changes no caller.").

def $ledger_shapes :: arrow(str, [], arrow(array(str), [], array(str))).
$ledger_shapes(Rendered, Group) := hole(array(str), "crates/verification/src/lean_diff.rs:3423").
note $ledger_shapes :: doc("rust crates/verification/src/lean_diff.rs:3423-3474 lean_diff::ledger_shapes [rules: asref-str-as-str] -- The shapes of a ledger operation's accepted answer as the coverage counts them (slice 13). A posting that emitted no event changed nothing (`replay`); a correction, and several postings, are counted when they emitted events. An expiry is `entries>0` when it debited an entry. A read is counted by the reach it was made with: the owner of the tenant holds `ledger-read` (`ledger-read`), the owner of the account reads its own (`owner`), and any other reader is `other`. A refusal is counted by its outcome alone, as every intent is.").

def $ledger_time :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(i64, adt(strata.verification.lean_diff.Lcg, [])))).
$ledger_time(Rng, Month) := hole(tuple(i64, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2939").
note $ledger_time :: doc("rust crates/verification/src/lean_diff.rs:2939-2941 lean_diff::ledger_time [rules: mut-threading] -- A time in calendar month `month` of [`LEDGER_MONTHS`], at a whole number of hours after its start (up to 27 days).").

def $ledger_tx_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$ledger_tx_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3061").
note $ledger_tx_op :: doc("rust crates/verification/src/lean_diff.rs:3061-3142 lean_diff::ledger_tx_op [rules: loop-as-recursion, mut-threading] [loops: L3123 for carries legs: ?; exits exhausted] -- A ledger transaction operation (slice 13): usually balanced legs in one unit, now and then one leg, legs that do not net to zero, legs in two units, a transfer between two people, a header that lacks its key or its operation, and a reason that names a correction. Keys come from a few names, so that retries occur.").

def $ledger_tx_repeat :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(adt(strata.verification.lean_diff.Op, []), [], arrow(i64, [], arrow(str, [], arrow(array(str), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))))))).
$ledger_tx_repeat(Rng, Op, Now, Header, Legs) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3147").
note $ledger_tx_repeat :: doc("rust crates/verification/src/lean_diff.rs:3147-3170 lean_diff::ledger_tx_repeat [rules: mut-threading] -- The transaction operation that follows `op` and names the same key: half the time with the same legs (a replay when the first was accepted, which writes nothing), half the time with the amounts of the first two legs moved by one each way (the same key recorded with another request, `version_conflict`).").

def $list_param :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(bool, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$list_param(Rng, Words) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1994").
note $list_param :: doc("rust crates/verification/src/lean_diff.rs:1994-2027 lean_diff::list_param [rules: mut-threading] -- A list parameter of an `in` query: mostly a few words or integers, with duplicates and `null`, sometimes empty, past the 16 streams, of mixed kinds, holding an unkeyable string, or not a list at all.").

def $list_token(TElemSt) :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], arrow(arrow(TElemSt, [], arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), TElemSt))), [], arrow(TElemSt, [], tuple(str, adt(strata.verification.lean_diff.Lcg, []), TElemSt))))).
$list_token(Rng, Field, Elem, ElemState) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, []), TElemSt), "crates/verification/src/lean_diff.rs:471").
note $list_token :: doc("rust crates/verification/src/lean_diff.rs:471-488 lean_diff::list_token [rules: fnmut-as-state, mut-threading] -- A list value for `field` (0 and 8 hold references, 7 strings): mostly well formed and short, now and then empty, with a repeated element, or with an element of the wrong type.").

def $loose_ref :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(str, adt(strata.verification.lean_diff.Lcg, []))).
$loose_ref(Rng) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:451").
note $loose_ref :: doc("rust crates/verification/src/lean_diff.rs:451-457 lean_diff::loose_ref [rules: mut-threading] -- A reference to one of the first few records (which exist, or were deleted, so chains form and both delete behaviours fire), sometimes to an id never issued.").

def $member_caller :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(adt(strata.verification.lean_diff.Caller, []), adt(strata.verification.lean_diff.Lcg, [])))).
$member_caller(Rng, Home) := hole(tuple(adt(strata.verification.lean_diff.Caller, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:839").
note $member_caller :: doc("rust crates/verification/src/lean_diff.rs:839-850 lean_diff::member_caller [rules: mut-threading] -- The caller of a membership operation: mostly the tenant's owner or editor, who may manage members, otherwise a writer, a stranger, the system, an anonymous caller, another tenant's owner or a reserved id.").

def $member_ops :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(adt(strata.verification.lean_diff.Members, []), [], tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, []), adt(strata.verification.lean_diff.Members, [])))).
$member_ops(Rng, Ms) := hole(tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, []), adt(strata.verification.lean_diff.Members, [])), "crates/verification/src/lean_diff.rs:904").
note $member_ops :: doc("rust crates/verification/src/lean_diff.rs:904-1098 lean_diff::member_ops [rules: mut-threading] -- One iteration of the generator that is about membership: a creation of tenant 3, a scripted sequence that builds a lifecycle (an invitation made, redeemed, revoked, expired; an owner team; the last owner), or one random operation.").

def $member_role :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(u64, adt(strata.verification.lean_diff.Lcg, []))).
$member_role(Rng) := hole(tuple(u64, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:826").
note $member_role :: doc("rust crates/verification/src/lean_diff.rs:826-834 lean_diff::member_role [rules: mut-threading] -- A role number: owner, editor and writer mostly, now and then `public` or one the tenant does not define.").

def $member_user :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(u64, adt(strata.verification.lean_diff.Lcg, [])))).
$member_user(Rng, Home) := hole(tuple(u64, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:812").
note $member_user :: doc("rust crates/verification/src/lean_diff.rs:812-823 lean_diff::member_user [rules: mut-threading] -- A user an assignment or a team names: the tenant's own users, strangers, now and then a reserved id.").

def $patch_fields :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(array(tuple(u64, str)), adt(strata.verification.lean_diff.Lcg, []))).
$patch_fields(Rng) := hole(tuple(array(tuple(u64, str)), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:556").
note $patch_fields :: doc("rust crates/verification/src/lean_diff.rs:556-575 lean_diff::patch_fields [rules: loop-as-recursion, mut-threading] [loops: L558 for carries out: array(tuple(u64, str)); exits exhausted, continue] -- A patch: one to three fields, each often removed (`n`).").

def $plan_param :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(str, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$plan_param(Rng, Name) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1974").
note $plan_param :: doc("rust crates/verification/src/lean_diff.rs:1974-1990 lean_diff::plan_param [rules: mut-threading] -- A parameter of a plan query: mostly a value of the kind its filter compares, sometimes another kind, `null`, an extreme integer, or a string past the index key limit.").

def $plan_read :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], arrow(adt(strata.verification.lean_diff.Caller, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))))).
$plan_read(Rng, Tenant, Principal) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2031").
note $plan_read :: doc("rust crates/verification/src/lean_diff.rs:2031-2071 lean_diff::plan_read [rules: loop-as-recursion, mut-threading] [loops: L2043 for carries args: array(str); exits exhausted] -- A read of a plan query (or its plan): its parameters, a page size, and a cursor, often the next cursor of the read before it.").

def $random_schema_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])))).
$random_schema_op(Rng, Before) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1610").
note $random_schema_op :: doc("rust crates/verification/src/lean_diff.rs:1610-1637 lean_diff::random_schema_op [rules: mut-threading] -- One random schema change of slice 11: mostly the owner's, in one of the tenants, with an expected version now and then, strict or lax, and a short list of changes.").

def $read_caller :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(adt(strata.verification.lean_diff.Caller, []), adt(strata.verification.lean_diff.Lcg, [])))).
$read_caller(Rng, Home) := hole(tuple(adt(strata.verification.lean_diff.Caller, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2598").
note $read_caller :: doc("rust crates/verification/src/lean_diff.rs:2598-2609 lean_diff::read_caller [rules: mut-threading] -- The principal of a read of a tenant whose home is `home`: the system, an anonymous caller, a user the tenant lacks, or one of its members.").

def $read_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$read_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1868").
note $read_op :: doc("rust crates/verification/src/lean_diff.rs:1868-1942 lean_diff::read_op [rules: mut-threading] -- A read of slice 10, drawn from the stream `rng`. The reads of a scenario come from a stream of their own, so the operations the rest of the generator draws are the same with or without them. Mostly the tenants and principals of the fixture, sometimes tenant `3` (which may not exist yet), the system and an anonymous caller. A records read names a few ids (missing, invisible and visible ones occur together: the ids of other types and of records a principal may not read are among them), now and then 200 ids (the bound) or 201 (over it), and now and then a type the tenant lacks. A query read names one of the fixture's queries, or one it lacks, with a parameter it declares or one it does not, a page size (none, 1 to 3, 0, 201) and a cursor (none, an offset, a position after a record).").

def $redeem_time :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(u64, adt(strata.verification.lean_diff.Lcg, [])))).
$redeem_time(Rng, At) := hole(tuple(u64, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:891").
note $redeem_time :: doc("rust crates/verification/src/lean_diff.rs:891-899 lean_diff::redeem_time [rules: mut-threading] -- The time of a redemption, around the expiry of an invitation issued at `at`.").

def $reductions :: arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(array(adt(strata.verification.lean_diff.Op, [])))).
$reductions(Ops) := hole(array(array(adt(strata.verification.lean_diff.Op, []))), "crates/verification/src/lean_diff.rs:4305").
note $reductions :: doc("rust crates/verification/src/lean_diff.rs:4305-4362 lean_diff::reductions [rules: alias-expanded, loop-as-recursion] [loops: L4307 for carries out: array(array(adt(strata.verification.lean_diff.Op, []))); exits exhausted | L4312 for carries out: array(array(adt(strata.verification.lean_diff.Op, []))); exits exhausted | L4315 for (nested 1) carries out: array(array(adt(strata.verification.lean_diff.Op, []))); exits exhausted | L4323 for (nested 1) carries out: array(array(adt(strata.verification.lean_diff.Op, []))); exits exhausted | L4333 for (nested 1) carries out: array(array(adt(strata.verification.lean_diff.Op, []))); exits exhausted] -- Every sequence one step smaller than `ops`: one operation removed, one field removed, or one expected version dropped.").

def $render :: arrow(str, [], arrow(array(array(adt(strata.verification.lean_diff.Op, []))), [], str)).
$render(Prefix, Scenarios) := hole(str, "crates/verification/src/lean_diff.rs:384").
note $render :: doc("rust crates/verification/src/lean_diff.rs:384-395 lean_diff::render [rules: alias-expanded, loop-as-recursion] [loops: L386 for carries out: str; exits exhausted | L388 for (nested 1) carries out: str; exits exhausted] -- Render scenarios named `<prefix>0`, `<prefix>1`, ... into one scenario file.").

def $require_field :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(u64, adt(strata.verification.lean_diff.Lcg, []))).
$require_field(Rng) := hole(tuple(u64, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:605").
note $require_field :: doc("rust crates/verification/src/lean_diff.rs:605-612 lean_diff::require_field [rules: mut-threading] -- The field of a `require`: half the time one of the reference fields, sometimes a list, sometimes a field the type does not declare (the change then defines it, as the kernel does).").

def $role_order :: arrow(u64, [], str).
$role_order(Role) := hole(str, "crates/verification/src/lean_diff.rs:795").
note $role_order :: doc("rust crates/verification/src/lean_diff.rs:795-803 lean_diff::role_order -- The kernel orders a set of roles by the role id's text: `editor` (2), `owner` (0), `public` (1), `role<n>`, `writer` (3). The model takes a role list in the order given, so the generator writes the roles of an invitation in the kernel's order, and a refusal for two bad roles is the same on both sides.").

def $schema_guess :: arrow(array(adt(strata.verification.lean_diff.Op, [])), [], arrow(u64, [], u64)).
$schema_guess(Before, Tenant) := hole(u64, "crates/verification/src/lean_diff.rs:1585").
note $schema_guess :: doc("rust crates/verification/src/lean_diff.rs:1585-1606 lean_diff::schema_guess -- How many schema-changing operations the owner of `tenant` made in `before`, so that a guess of the schema version is often right (a refused operation still counts, so it is only a guess).").

def $schema_op :: arrow(u64, [], arrow(adt(strata.verification.lean_diff.Caller, []), [], arrow(option(u64), [], arrow(bool, [], arrow(array(str), [], adt(strata.verification.lean_diff.Op, [])))))).
$schema_op(Tenant, Principal, Expected, Strict, Changes) := hole(adt(strata.verification.lean_diff.Op, []), "crates/verification/src/lean_diff.rs:1567").
note $schema_op :: doc("rust crates/verification/src/lean_diff.rs:1567-1581 lean_diff::schema_op -- A schema change op of `tenant`.").

def $schema_script :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, []))).
$schema_script(Rng) := hole(tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1643").
note $schema_script :: doc("rust crates/verification/src/lean_diff.rs:1643-1829 lean_diff::schema_script [rules: loop-as-recursion, mut-threading] [loops: L1675 for carries ops: ?; exits exhausted] -- A short scripted sequence by the owner of a tenant that reaches the decisions a single random change seldom does: the records of a type a change removes or rewrites, a required or unique field defined over records, a field retyped under a composite constraint, the expected version, a reference to a type a change removes, the refusals of a list that is empty, over the limit, not the owner's or not valid.").

def $search_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$search_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2613").
note $search_op :: doc("rust crates/verification/src/lean_diff.rs:2613-2653 lean_diff::search_op [rules: mut-threading] -- A search (slice 10, second half): an object type or all of them, a query of known words, none, too many or too long, a page size (none, 0, 201, or 1 to 3).").

def $segment_script :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], arrow(u64, [], tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, []))))).
$segment_script(Rng, Tenant, First) := hole(tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3712").
note $segment_script :: doc("rust crates/verification/src/lean_diff.rs:3712-3888 lean_diff::segment_script [rules: mut-threading] -- A short sequence on tenant `tenant` (1 or 2) over the profiles and the segments. `first` is the id of the first record the sequence creates, as far as the generator can tell (exact when the sequence opens the scenario). The principals are the tenant's owner (`home`), editor (`home + 1`) and writers (`home + 2`, `home + 3`). A person is `p<n>`, a number the principal field of a profile holds; no other text names a person in the model.").

def $segment_shapes :: arrow(array(str), [], array(str)).
$segment_shapes(Group) := hole(array(str), "crates/verification/src/lean_diff.rs:3942").
note $segment_shapes :: doc("rust crates/verification/src/lean_diff.rs:3942-3987 lean_diff::segment_shapes [rules: asref-str-as-str, loop-as-recursion] [loops: L3974 for carries shapes: array(str); exits exhausted] -- The segment outcomes of an operation as the coverage counts them (slice 16): each entry or exit event by direction and reason, each automation started by a segment trigger, and each decline of triggers 9 and 10 (the fixture's triggers on segment 1) by its reason. These are the `segment-event` lines and the effect lines of the operation's group, which `op_outcomes` attributes to the operation that caused them.").

def $setting_level :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(str, adt(strata.verification.lean_diff.Lcg, []))).
$setting_level(Rng) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2730").
note $setting_level :: doc("rust crates/verification/src/lean_diff.rs:2730-2737 lean_diff::setting_level [rules: mut-threading] -- The level a setting write names (slice 12): the platform (always refused for a user), the tenant, a team or the person.").

def $setting_name :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(str, adt(strata.verification.lean_diff.Lcg, []))).
$setting_name(Rng) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2716").
note $setting_name :: doc("rust crates/verification/src/lean_diff.rs:2716-2726 lean_diff::setting_name [rules: mut-threading] -- The setting name a setting operation picks (slice 12): one of the fixture's five, the platform's `member_names`, or a name no tenant defines (`unknown_object`).").

def $setting_read_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$setting_read_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2847").
note $setting_read_op :: doc("rust crates/verification/src/lean_diff.rs:2847-2861 lean_diff::setting_read_op [rules: mut-threading] -- A setting read (slice 12): a tenant, a caller (as for a record read) and a setting name.").

def $setting_shapes :: arrow(str, [], arrow(array(str), [], array(str))).
$setting_shapes(Rendered, Group) := hole(array(str), "crates/verification/src/lean_diff.rs:4181").
note $setting_shapes :: doc("rust crates/verification/src/lean_diff.rs:4181-4194 lean_diff::setting_shapes [rules: asref-str-as-str] -- The shapes of a setting read's answer as the coverage counts them (slice 12): for an accepted read, the source its value came from (`read-setting ok source <source>`). Its refusals are counted by their own outcome, as for every intent.").

def $setting_subject :: arrow(str, [], arrow(option(u64), [], arrow(adt(strata.verification.lean_diff.Caller, []), [], str))).
$setting_subject(Level, Team, Principal) := hole(str, "crates/verification/src/lean_diff.rs:2769").
note $setting_subject :: doc("rust crates/verification/src/lean_diff.rs:2769-2776 lean_diff::setting_subject -- The subject an override of a setting names, as a key of the guess (slice 12).").

def $setting_team_setup :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, []))).
$setting_team_setup(Rng) := hole(tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2865").
note $setting_team_setup :: doc("rust crates/verification/src/lean_diff.rs:2865-2886 lean_diff::setting_team_setup [rules: mut-threading] -- A team defined by its owner and given a member, so that a team's override can resolve for that member (slice 12). Teams 1 and 2 only, in tenant 1 or, now and then, tenant 2.").

def $setting_value :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(str, [], tuple(option(str), adt(strata.verification.lean_diff.Lcg, [])))).
$setting_value(Rng, Name) := hole(tuple(option(str), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:2741").
note $setting_value :: doc("rust crates/verification/src/lean_diff.rs:2741-2766 lean_diff::setting_value [rules: mut-threading] -- The value token a setting write carries, or `None` for a removal (slice 12). Mostly a value of the setting's type and within its allowed set or range, sometimes out of them, of the wrong type, or null.").

def $setting_write_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(adt(strata.verification.lean_diff.SettingGuess, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []), adt(strata.verification.lean_diff.SettingGuess, [])))).
$setting_write_op(Rng, Guess) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []), adt(strata.verification.lean_diff.SettingGuess, [])), "crates/verification/src/lean_diff.rs:2792").
note $setting_write_op :: doc("rust crates/verification/src/lean_diff.rs:2792-2844 lean_diff::setting_write_op [rules: mut-threading] -- A setting write (slice 12): a tenant, a caller (mostly the owner and the editor, with the system, an anonymous caller and a user of another tenant as well), a setting name, a level, a team (named at the team level, sometimes missing, and now and then at another level), an expected revision (usually the guessed one) and a value or a removal.").

def $sorted_roles :: arrow(array(u64), [], array(u64)).
$sorted_roles(Roles) := hole(array(u64), "crates/verification/src/lean_diff.rs:805").
note $sorted_roles :: doc("rust crates/verification/src/lean_diff.rs:805-809 lean_diff::sorted_roles").

def $straddle :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], arrow(array(u64), [], arrow(bool, [], tuple(adt(strata.verification.lean_diff.Straddle, []), adt(strata.verification.lean_diff.Lcg, []), array(u64)))))).
$straddle(Rng, Created, Referred, WholeRecord) := hole(tuple(adt(strata.verification.lean_diff.Straddle, []), adt(strata.verification.lean_diff.Lcg, []), array(u64)), "crates/verification/src/lean_diff.rs:670").
note $straddle :: doc("rust crates/verification/src/lean_diff.rs:670-745 lean_diff::straddle [rules: mut-threading] -- Fields that sit on a size bound: a string, a list or a record one below, at, or one above what the kernel accepts (the string and list bounds are exact on both sides), or a record whose size is far enough from the record bound on either side that the model's lower bound and the kernel's encoding agree. `whole_record` allows the record-size sets, which are only sound when the fields named are the whole record (a create, or an update, which replaces).").

def $ticket_op :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, []))).
$ticket_op(Rng) := hole(tuple(adt(strata.verification.lean_diff.Op, []), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1105").
note $ticket_op :: doc("rust crates/verification/src/lean_diff.rs:1105-1173 lean_diff::ticket_op [rules: mut-threading] -- One sequence, deterministic in `seed`. One ticket operation (slice 8, the model's type `4`): a create, a patch of the state or the votes, a replacement, or a delete, by an owner, an editor or a writer of tenant 1 or 2. The states are the workflow's (`open`, `closed`, `archived`, `escalated`), with a state no transition names, a state spelt in capitals, and `null`; the votes are small numbers, `0`, `null` and absent.").

def $trigger_script :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], arrow(u64, [], tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, []))))).
$trigger_script(Rng, Tenant, First) := hole(tuple(array(adt(strata.verification.lean_diff.Op, [])), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:3539").
note $trigger_script :: doc("rust crates/verification/src/lean_diff.rs:3539-3622 lean_diff::trigger_script [rules: mut-threading] -- A short sequence on tenant `tenant` (1 or 2) that fires a trigger on purpose. `first` is the number of the item the sequence creates, as far as the generator can tell (an approximation, as `generate` keeps). The principals are the tenant's owner (`home`), editor (`home + 1`) and writer (`home + 2`).").

def $trigger_shapes :: arrow(array(str), [], array(str)).
$trigger_shapes(Group) := hole(array(str), "crates/verification/src/lean_diff.rs:4201").
note $trigger_shapes :: doc("rust crates/verification/src/lean_diff.rs:4201-4224 lean_diff::trigger_shapes [rules: asref-str-as-str] -- The trigger outcomes of an operation as the coverage counts them (slice 15): each automation start, by whether it carries a run key (`run-key=-` for none), each decline by its reason, and each automation suspended by a lost role. These are the effect lines (`effect start-automation`, `effect decline-automation`) and the event line (`event .. automation-suspended`) of the operation's group, which `op_outcomes` attributes to the operation that caused them. The parameters are not counted.").

def $type_token :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(bool, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$type_token(Rng, ScalarOnly) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:1457").
note $type_token :: doc("rust crates/verification/src/lean_diff.rs:1457-1472 lean_diff::type_token [rules: mut-threading] -- A field type token of a `schema` line (the model's `parseTy`): mostly a scalar, a reference to an item, a part or one of the types a change defines, or a list of one.").

def $unexplained :: arrow(array(adt(strata.verification.lean_diff.Op, [])), [], arrow(array(str), [], arrow(array(str), [], option(tuple(int, str, str))))).
$unexplained(Ops, Lean, Rust) := hole(option(tuple(int, str, str)), "crates/verification/src/lean_diff.rs:4079").
note $unexplained :: doc("rust crates/verification/src/lean_diff.rs:4079-4090 lean_diff::unexplained [rules: loop-as-recursion, usize-as-int] [loops: L4080 for carries nothing; exits exhausted, return]").

def $unique_field :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(u64, adt(strata.verification.lean_diff.Lcg, []))).
$unique_field(Rng) := hole(tuple(u64, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:579").
note $unique_field :: doc("rust crates/verification/src/lean_diff.rs:579-586 lean_diff::unique_field [rules: mut-threading] -- The field of a `unique`: a scalar, sometimes a list (refused), sometimes a field whose default makes every record without a value agree.").

def $value_token :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(u64, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$value_token(Rng, Field) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:490").
note $value_token :: doc("rust crates/verification/src/lean_diff.rs:490-518 lean_diff::value_token [rules: mut-threading]").

def $verified_address :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(str, [], tuple(option(str), adt(strata.verification.lean_diff.Lcg, [])))).
$verified_address(Rng, Named) := hole(tuple(option(str), adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:866").
note $verified_address :: doc("rust crates/verification/src/lean_diff.rs:866-874 lean_diff::verified_address [rules: mut-threading] -- An address that is the same once normalised (trimmed and lowercased), written differently, or another.").

def $with_cursor_moves :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_cursor_moves(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:2325").
note $with_cursor_moves :: doc("rust crates/verification/src/lean_diff.rs:2325-2422 lean_diff::with_cursor_moves [rules: alias-expanded, loop-as-recursion] [loops: L2394 for carries added: ?; exits exhausted] -- Store differential only: a fill, then a run of reads of a range or pair query over it a page at a time, with a commit between most two pages on the record the cursor is on (`@`): its order field moved across the cursor or to an `i64` end or `null`, its pair field changed, or the record deleted. A resume that reads the cursor's record instead of the position the cursor holds goes astray.").

def $with_invokes :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_invokes(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:3391").
note $with_invokes :: doc("rust crates/verification/src/lean_diff.rs:3391-3416 lean_diff::with_invokes [rules: alias-expanded, loop-as-recursion] [loops: L3393 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted] -- The invocations placed among the operations of a scenario (slice 14), from a stream of their own, after the first third of the scenario so that the records they name may exist. An invocation is now and then followed by the same one an hour later, so that a key is used twice.").

def $with_ledger :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_ledger(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:3267").
note $with_ledger :: doc("rust crates/verification/src/lean_diff.rs:3267-3293 lean_diff::with_ledger [rules: alias-expanded, loop-as-recursion] [loops: L3269 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted] -- The ledger operations placed among the operations of a scenario (slice 13): postings, expiries and balance reads, from a stream of their own, after the first third of the scenario so that the accounts they name may exist.").

def $with_mine_aggregates :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_mine_aggregates(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:2427").
note $with_mine_aggregates :: doc("rust crates/verification/src/lean_diff.rs:2427-2482 lean_diff::with_mine_aggregates [rules: alias-expanded, loop-as-recursion] [loops: L2444 for carries added: ?; exits exhausted] -- Store differential only: `q_mine_agg` (the reader's own items, with aggregates) defined, then its aggregates by several readers. Its filter names the reader, so the aggregate's first Needs cannot name the records and the kernel asks for them: the follow-up round of the store's aggregate loop.").

def $with_queries :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_queries(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:2696").
note $with_queries :: doc("rust crates/verification/src/lean_diff.rs:2696-2712 lean_diff::with_queries [rules: alias-expanded, loop-as-recursion] [loops: L2698 for carries nothing; exits exhausted | L2701 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted] -- The searches and aggregates placed among the operations of a scenario, from a stream of their own.").

def $with_query_changes :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_query_changes(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:2248").
note $with_query_changes :: doc("rust crates/verification/src/lean_diff.rs:2248-2319 lean_diff::with_query_changes [rules: alias-expanded, loop-as-recursion] [loops: L2278 for carries added: ?; exits exhausted | L2308 for carries added: ?; exits exhausted] -- Store differential only (the model's queries are fixed): the pair queries dropped and defined again around writes, then read a page at a time.").

def $with_reads :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_reads(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:2104").
note $with_reads :: doc("rust crates/verification/src/lean_diff.rs:2104-2205 lean_diff::with_reads [rules: alias-expanded, loop-as-recursion] [loops: L2106 for carries nothing; exits exhausted | L2109 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted | L2179 for carries ops: array(adt(strata.verification.lean_diff.Op, [])), at: ?; exits exhausted] -- The operations with a few reads placed among them, mostly in the later part of the sequence where there are records to read, and now and then a fill of items before them.").

def $with_schema :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_schema(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:1834").
note $with_schema :: doc("rust crates/verification/src/lean_diff.rs:1834-1858 lean_diff::with_schema [rules: alias-expanded, loop-as-recursion] [loops: L1836 for carries nothing; exits exhausted | L1845 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted | L1853 for (nested 1) carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted] -- The scenario with schema changes of slice 11 placed among its operations: a random one now and then, and the scripted sequences of [`schema_script`], from a stream of their own so the operations the rest of the generator draws are the same with or without them.").

def $with_segments :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_segments(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:3893").
note $with_segments :: doc("rust crates/verification/src/lean_diff.rs:3893-3914 lean_diff::with_segments [rules: alias-expanded, loop-as-recursion] [loops: L3895 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted | L3906 for (nested 1) carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted] -- Segment sequences over a scenario (slice 16): one to three `segment_script`s, each on tenant 1 or 2. Half of them open the scenario, where the first record they create has the id 1; the others go at a random point, with the records the scenario has probably made before counted for the first id (an approximation, as `generate` keeps).").

def $with_settings :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_settings(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:2891").
note $with_settings :: doc("rust crates/verification/src/lean_diff.rs:2891-2914 lean_diff::with_settings [rules: alias-expanded, loop-as-recursion] [loops: L2893 for carries nothing; exits exhausted | L2898 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted | L2903 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted] -- The settings operations placed among the operations of a scenario, from a stream of their own (slice 12): writes and reads of the settings, and a team set up now and then. The team comes early, so that the writes and reads after it can see its member.").

def $with_triggers :: arrow(u64, [], arrow(array(adt(strata.verification.lean_diff.Op, [])), [], array(adt(strata.verification.lean_diff.Op, [])))).
$with_triggers(Seed, Ops) := hole(array(adt(strata.verification.lean_diff.Op, [])), "crates/verification/src/lean_diff.rs:3626").
note $with_triggers :: doc("rust crates/verification/src/lean_diff.rs:3626-3651 lean_diff::with_triggers [rules: alias-expanded, loop-as-recursion] [loops: L3628 for carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted | L3638 for (nested 1) carries ops: array(adt(strata.verification.lean_diff.Op, [])); exits exhausted | L3645 for carries nothing; exits exhausted] -- Trigger sequences and hop tokens over a scenario (slice 15): a few `trigger_script`s at random points, each on tenant 1 or 2, and a hop token on each operation that names none yet.").

def $word :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], tuple(str, adt(strata.verification.lean_diff.Lcg, []))).
$word(Rng) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:429").
note $word :: doc("rust crates/verification/src/lean_diff.rs:429-447 lean_diff::word [rules: mut-threading] -- A word for a short string; some carry the case-fold edge cases (sharp s and its capital, dotted capital I, long s, final sigma), whose order the model and the kernel must agree on.").

def $wrong_elem :: arrow(adt(strata.verification.lean_diff.Lcg, []), [], arrow(bool, [], tuple(str, adt(strata.verification.lean_diff.Lcg, [])))).
$wrong_elem(Rng, WantString) := hole(tuple(str, adt(strata.verification.lean_diff.Lcg, [])), "crates/verification/src/lean_diff.rs:460").
note $wrong_elem :: doc("rust crates/verification/src/lean_diff.rs:460-467 lean_diff::wrong_elem [rules: mut-threading] -- An element that is not a reference: of a type no list field of the fixture holds, or `n`.").

