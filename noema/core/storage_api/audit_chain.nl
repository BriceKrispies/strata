module strata.storage_api.audit_chain.

type $ChainedAuditEntry :: ChainedAuditEntry(seq: u64, entry: adt(strata.storage_api.AuditEntry, []), chain: option(str)).
derive $ChainedAuditEntry :: [eq].
note $ChainedAuditEntry :: doc("rust crates/storage-api/src/audit_chain.rs:26 audit_chain::ChainedAuditEntry -- One line of the audit trail as stored, with what places it in the chain.").
type $AuditAnchor :: AuditAnchor(seq: u64, chain: str, at: i64).
derive $AuditAnchor :: [eq].
note $AuditAnchor :: doc("rust crates/storage-api/src/audit_chain.rs:44 audit_chain::AuditAnchor -- The head of a tenant's chain as it was at an anchor: held outside the tenant database, and only ever moved forward.").
type $AuditChainReport :: AuditChainReport(entries: u64, unchained: u64, verified: u64, first_break: option(tuple(u64, str)), code: option(str), ok: bool).
derive $AuditChainReport :: [eq].
note $AuditChainReport :: doc("rust crates/storage-api/src/audit_chain.rs:67 audit_chain::AuditChainReport -- What a check of the chain found.").

def $ANCHOR_INTERVAL_MS :: arrow(unit, [], i64).
$ANCHOR_INTERVAL_MS(Unit) := lit(i64(900000)).
note $ANCHOR_INTERVAL_MS :: doc("rust crates/storage-api/src/audit_chain.rs:35-35 audit_chain::ANCHOR_INTERVAL_MS [rules: const-as-unit-arrow] -- How often the head of a tenant's chain is anchored, in milliseconds: fifteen minutes (D-6208).").

def $ANCHOR_MISMATCH :: arrow(unit, [], str).
$ANCHOR_MISMATCH(Unit) := lit(str("AnchorMismatch")).
note $ANCHOR_MISMATCH :: doc("rust crates/storage-api/src/audit_chain.rs:39-39 audit_chain::ANCHOR_MISMATCH [rules: const-as-unit-arrow] -- The code of a chain that stops short of its anchor, or whose anchored line is not the one anchored (OBS-3129).").

def $anchor_break :: arrow(array(adt(strata.storage_api.audit_chain.ChainedAuditEntry, [])), [], arrow(adt(strata.storage_api.audit_chain.AuditAnchor, []), [], option(tuple(u64, str)))).
$anchor_break(Lines, Anchor) := hole(option(tuple(u64, str)), "crates/storage-api/src/audit_chain.rs:147").
note $anchor_break :: doc("rust crates/storage-api/src/audit_chain.rs:147-175 audit_chain::anchor_break -- How `lines`, a chain that is whole, fails to reach `anchor`.").

def $audit_link :: arrow(str, [], arrow(adt(strata.storage_api.AuditEntry, []), [], str)).
$audit_link(Previous, Entry) := hole(str, "crates/storage-api/src/audit_chain.rs:55").
note $audit_link :: doc("rust crates/storage-api/src/audit_chain.rs:55-63 audit_chain::audit_link -- The chain value of `entry` written after a line whose chain value is `previous` (the empty string for the first chained line of a tenant).").

def $verify_audit_chain :: arrow(array(adt(strata.storage_api.audit_chain.ChainedAuditEntry, [])), [], arrow(option(adt(strata.storage_api.audit_chain.AuditAnchor, [])), [], adt(strata.storage_api.audit_chain.AuditChainReport, []))).
$verify_audit_chain(Lines, Anchor) := hole(adt(strata.storage_api.audit_chain.AuditChainReport, []), "crates/storage-api/src/audit_chain.rs:88").
note $verify_audit_chain :: doc("rust crates/storage-api/src/audit_chain.rs:88-144 audit_chain::verify_audit_chain [rules: loop-as-recursion] [loops: L97 for carries report: adt(strata.storage_api.audit_chain.AuditChainReport, []), previous: option(tuple(u64, str)); exits exhausted, break] -- Check a tenant's trail, read in sequence order from its first line (`Store::audit_chain` from 0): every chained line must follow the one before it by one sequence number and carry the chain value computed from it. With the last anchor of the tenant (`anchor`), the chain must also reach it: its newest line is the anchored one or later, and the line at the anchored number is the anchored line.").

