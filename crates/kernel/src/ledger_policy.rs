//! Policies over the ledger (D-6550, LDG-1540, LDG-1544, WG-5168).
//!
//! A tenant policy may name the ledger, or the ledger of one unit, as its resource
//! (`Resource::Ledger { unit }`) and permit `read`. Its condition reads the account as its
//! record: `owner` (the owning principal as text, null for a pool or an erased owner), `pool`,
//! `unit` and `scope`; and, for an entry, also `amount`, `reason`, `caused_by` and `at`. "The
//! owner reads their own" is the policy with the condition `record.owner == principal`.
//!
//! How a policy and a capability combine, decided here because D-6550 leaves it open:
//!
//! - A principal that holds `ledger-read` (the owner of the tenant does) and has no ledger policy
//!   among its roles reads every account, as before.
//! - A principal that has a ledger policy among its roles, whether or not it holds `ledger-read`,
//!   reads exactly what the policies of its roles permit: the policies are a grant (the first that
//!   holds permits, default deny), and they also bound a holder of `ledger-read`.
//! - Whoever owns an account reads it and every entry of it under `ledger-read-own`, with or
//!   without a policy (D-6550).
//! - A policy of a unit applies to the accounts of that unit and one without a unit to every
//!   account; a policy never widens what a reader of another role may read.
//!
//! A balance and a ranked listing answer for a whole account, so they are permitted only when the
//! policies permit the account with the fields of an entry absent: a condition that reads an
//! entry's `amount`, `reason`, `caused_by` or `at` is then null, and does not permit. A reader of
//! such a policy reads entries (each judged on its own) and no balance of the account, which
//! keeps a balance from disclosing an entry the reader may not read (D-5011, LDG-025). Deriving a
//! balance from the readable entries (CT-288) is not built.
//!
//! The decision is `rules::authorize` for the action `read` on the resource `Ledger`, once for
//! the unit and once for every unit, so the checks, the owner's bypass and the evaluation of a
//! condition are the ones every other resource has.

use crate::schema::{Action, PolicyDef, Resource, TenantSchema};
use crate::state::{Principal, TenantState};
use crate::types::{
    FieldDef, FieldId, FieldType, LedgerAccount, LedgerEntry, LedgerOwner, LedgerUnit, Timestamp,
};
use std::collections::BTreeMap;

/// The fields a condition of a ledger policy may read, for the check of the schema.
pub fn fields() -> BTreeMap<FieldId, FieldDef> {
    {
        let field = |name: &str, ty: FieldType| {
            let id = FieldId::new(name).expect("a field name of the ledger is a valid id");
            (
                id.clone(),
                FieldDef {
                    id,
                    label: name.to_string(),
                    ty,
                    required: false,
                    unique: false,
                    default: None,
                    read: None,
                    personal: None,
                    normalise: None,
                    computed: None,
                },
            )
        };
        BTreeMap::from([
            field("owner", FieldType::Str),
            field("pool", FieldType::Str),
            field("unit", FieldType::Str),
            field("scope", FieldType::Str),
            field("amount", FieldType::Int),
            field("reason", FieldType::Str),
            field("caused_by", FieldType::Str),
            field("at", FieldType::Time),
        ])
    }
}

/// The problems of a policy over the ledger: it permits `read` and nothing else, and the unit it
/// names is declared. Called by the check of a schema for every policy.
pub fn policy_problems(
    schema: &TenantSchema,
    policy: &PolicyDef,
    at: &str,
    problems: &mut Vec<String>,
) {
    let Resource::Ledger { unit } = &policy.resource else {
        return;
    };
    for action in &policy.actions {
        if *action != Action::Read {
            problems.push(format!(
                "{at}: action {action:?} does not fit the ledger, which policies only let be read"
            ));
        }
    }
    if let Some(unit) = unit {
        let declared = schema
            .ledger
            .as_ref()
            .is_some_and(|ledger| ledger.units.contains_key(unit));
        if !declared {
            problems.push(format!("{at}: unknown ledger unit {unit}"));
        }
    }
}

/// Whether the policies of the roles of `principal` bound what it reads of the ledger: some
/// policy over the ledger that permits `read` names a role it holds.
pub fn bounded(tenant: &TenantState, principal: &Principal) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_ledger_policy__bounded(
            crate::nm_bridge::to(tenant),
            crate::nm_bridge::to(principal),
        )
    }))
}

/// Whether `principal` owns the account of `owner`.
pub fn owns(principal: &Principal, owner: Option<&LedgerOwner>) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_ledger_policy__owns(
            crate::nm_bridge::to(principal),
            crate::nm_bridge::to(&owner),
        )
    }))
}

/// Whether `principal` may read the account (its balance and its place in a ranking) under the
/// policies of its roles. An account with no owner (its owner was erased) is not read through a
/// policy, since there is no owner to show.
pub fn account_permitted(
    tenant: &TenantState,
    principal: &Principal,
    now: Timestamp,
    owner: Option<&LedgerOwner>,
    unit: &LedgerUnit,
    scope: &str,
) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_ledger_policy__account_permitted(
            crate::nm_bridge::to(tenant),
            crate::nm_bridge::to(principal),
            crate::nm_bridge::to(&now),
            crate::nm_bridge::to(&owner),
            crate::nm_bridge::to(unit),
            crate::nm_bridge::to(scope),
        )
    }))
}

/// Whether `principal` may read one entry of the account under the policies of its roles.
pub fn entry_permitted(
    tenant: &TenantState,
    principal: &Principal,
    now: Timestamp,
    account: &LedgerAccount,
    entry: &LedgerEntry,
) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_ledger_policy__entry_permitted(
            crate::nm_bridge::to(tenant),
            crate::nm_bridge::to(principal),
            crate::nm_bridge::to(&now),
            crate::nm_bridge::to(account),
            crate::nm_bridge::to(entry),
        )
    }))
}

/// Whether `principal` may read any entry of an account of `owner`, `unit` and `scope` that has
/// `entry`: the same as [`entry_permitted`] for an account that is named by its parts and not by
/// its header, as a read of entries is.
pub fn entry_permitted_for(
    tenant: &TenantState,
    principal: &Principal,
    now: Timestamp,
    owner: &LedgerOwner,
    unit: &LedgerUnit,
    scope: &str,
    entry: &LedgerEntry,
) -> bool {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_ledger_policy__entry_permitted_for(
            crate::nm_bridge::to(tenant),
            crate::nm_bridge::to(principal),
            crate::nm_bridge::to(&now),
            crate::nm_bridge::to(owner),
            crate::nm_bridge::to(unit),
            crate::nm_bridge::to(scope),
            crate::nm_bridge::to(entry),
        )
    }))
}
