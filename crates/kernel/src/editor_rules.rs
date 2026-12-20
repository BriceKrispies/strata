//! What the kernel will check on a record, told to the editor that writes it, so the page can
//! refuse a draft before the round trip (WG-5143).
//!
//! The answer is for one reader. It carries, for the fields the reader may read: the field's
//! shape, required flag and size limits; the type's constraints as printed rule text; and, for a
//! workflow field, the transitions out of the record's current state with their guards as text.
//! It carries nothing about a field the reader may not read. It carries every input the kernel
//! uses to complete a record before it checks it (each readable field's default, CMS-2992), so the
//! page refuses a draft only where the kernel would. The decision which fields those are
//! is [`crate::read::redact`], the one a read makes: the stored record is trimmed by it with every
//! field that has a `read` rule present, and a field that did not survive is not described, not
//! named by a constraint or a guard, and has no `read` rule sent. A constraint or guard that
//! reads such a field, or that follows a reference, is not sent: the kernel still enforces it and
//! the page leaves that verdict to the server.
//!
//! A new record has no stored state to decide a `read` rule on, so a field with one is not sent
//! for it. The server's answer to a write always stands; this is advice to the page, never a
//! decision.

use crate::rules::Lookup;
use crate::schema::ObjectTypeDef;
use crate::state::{Principal, Record};
use crate::types::{FieldId, Timestamp};
use serde_json::Value as Json;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The fields of `object` the reader may read, decided by the kernel's redaction. `None` when
/// the decision needs a record the snapshot does not hold.
pub fn readable_fields(
    lookup: Lookup<'_>,
    principal: &Principal,
    now: Timestamp,
    object: &ObjectTypeDef,
    stored: Option<&Arc<Record>>,
) -> Option<BTreeSet<FieldId>> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_editor_rules__readable_fields(
            crate::nm_bridge::to(&lookup),
            crate::nm_bridge::to(principal),
            crate::nm_bridge::to(&now),
            crate::nm_bridge::to(object),
            crate::nm_bridge::to(&stored),
        )
    }))
}

/// The editor's metadata of one object type for one reader. `stored` is the record being edited,
/// as the snapshot holds it (not as it was redacted), or `None` for a new record. `None` when
/// the kernel cannot decide what the reader may read from this snapshot.
pub fn record_rules(
    lookup: Lookup<'_>,
    principal: &Principal,
    now: Timestamp,
    object: &ObjectTypeDef,
    stored: Option<&Arc<Record>>,
) -> Option<Json> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_editor_rules__record_rules(
            crate::nm_bridge::to(&lookup),
            crate::nm_bridge::to(principal),
            crate::nm_bridge::to(&now),
            crate::nm_bridge::to(object),
            crate::nm_bridge::to(&stored),
        )
    }))
}
