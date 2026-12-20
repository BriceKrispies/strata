//! The audit line of a ledger commit and the anchors it carries (LDG-2923, LDG-2925, LDG-2926,
//! D-8431).
//!
//! [`Commit::of`](crate::Commit::of) derives one audit line for each transaction a decision
//! posts to, and one for each entry that is not part of a transaction. The line names the
//! transaction, its header (the actor, the principal acted for, the operation, the idempotency
//! key, the correlation, the reason and the time), the entries and the head hash each account
//! had at the end of the transaction. A store writes the lines in the transaction of the commit,
//! so a commit that cannot append its audit line changes nothing (LDG-2926).
//!
//! The head of each account is an anchor: [`anchors`] reads the newest one of each account from
//! the audit log, which a restore or an import is compared with (LDG-2924).

use crate::AuditEntry;
use serde_json::Value;
use std::collections::BTreeMap;
use strata_kernel::{Context, Intent, StateDelta};

/// The audit `kind` of a ledger line.
pub const KIND: &str = "audit";
/// The `event` of a posting.
pub const POSTING: &str = "ledger.posting";
/// The `event` of a reversal.
pub const REVERSAL: &str = "ledger.reversal";
/// The `event` of the expiry of credit.
pub const EXPIRY: &str = "ledger.expiry";
/// The `event` of a verification of a journal (LDG-2928).
pub const VERIFICATION: &str = "ledger.verification";

/// The audit lines of the ledger entries a delta appends, in the order of their first entry.
pub fn lines(intent: &Intent, ctx: &Context, delta: &StateDelta) -> Vec<AuditEntry> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nma_app::nm_export_ledger_audit__lines(
            crate::nm_bridge::to(intent),
            crate::nm_bridge::to(ctx),
            crate::nm_bridge::to(delta),
        )
    }))
}

/// The newest anchor of each account the lines name: the number and hash of its last entry at the
/// newest commit that changed it. `lines` are in the order they were written.
pub fn anchors<'a>(
    lines: impl IntoIterator<Item = &'a AuditEntry>,
) -> BTreeMap<String, (u64, String)> {
    let mut found: BTreeMap<String, (u64, String)> = BTreeMap::new();
    for line in lines {
        if line.kind != KIND || !line.event.starts_with("ledger.") {
            continue;
        }
        let Ok(Value::Object(data)) = serde_json::from_str::<Value>(&line.data) else {
            continue;
        };
        let Some(Value::Array(list)) = data.get("anchors") else {
            continue;
        };
        for anchor in list {
            let (Some(account), Some(sequence), Some(hash)) = (
                anchor.get("account").and_then(Value::as_str),
                anchor.get("sequence").and_then(Value::as_u64),
                anchor.get("hash").and_then(Value::as_str),
            ) else {
                continue;
            };
            let newer = found.get(account).is_none_or(|(held, _)| sequence >= *held);
            if newer {
                found.insert(account.to_string(), (sequence, hash.to_string()));
            }
        }
    }
    found
}

/// The line that records a verification of a journal and its result (LDG-2928).
pub fn verification_line(
    ctx: &Context,
    scope: &str,
    accounts: u64,
    entries: u64,
    first_break: Option<(&str, u64, &str)>,
) -> AuditEntry {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nma_app::nm_export_ledger_audit__verification_line(
            crate::nm_bridge::to(ctx),
            crate::nm_bridge::to(scope),
            crate::nm_bridge::to(&accounts),
            crate::nm_bridge::to(&entries),
            crate::nm_bridge::to(&first_break),
        )
    }))
}

/// Whether a snapshot may be restored over the journal a tenant holds (LDG-2911, LDG-2924).
///
/// `heads` are the heads of the journals now held ([`strata_kernel::ledger_chain::heads`]) and
/// `audit` the lines of the audit log, which a restore never rolls back. The snapshot is refused
/// with `restore-drops-entries` when it lacks an entry the journal holds, and with
/// `head-behind-anchor` when its head is older than the last anchor. Each refusal is
/// [`StoreError::Invalid`] whose message begins with the code and changes nothing.
pub fn check_restore<'a>(
    heads: &BTreeMap<String, (u64, Option<String>)>,
    audit: impl IntoIterator<Item = &'a AuditEntry>,
    snapshot: Option<&strata_kernel::LedgerState>,
) -> crate::StoreResult<()> {
    let empty = strata_kernel::ledger::empty_state();
    let snapshot = snapshot.unwrap_or(&empty);
    let refusal = strata_kernel::ledger_chain::restore_refusal(heads, snapshot)
        .or_else(|| strata_kernel::ledger_chain::anchor_refusal(&anchors(audit), snapshot));
    match refusal {
        Some(refusal) => Err(crate::StoreError::Invalid(format!(
            "{}: {}",
            refusal.code, refusal.message
        ))),
        None => Ok(()),
    }
}
