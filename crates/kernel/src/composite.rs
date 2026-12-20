//! Composite index keys over folded strings (D-8706, ST-4 former ST-6).
//!
//! A composite index is over up to [`MAX_COMPOSITE_FIELDS`] fields. Its key is one byte string
//! that orders like the tuple of the fields' values: equality on the leading fields, then a range
//! or an order on the next, is a contiguous run of keys. Strings are folded first ([`fold`]), so a
//! case-insensitive equality, prefix or range is a run of keys too. Every store compares keys as
//! bytes, never by its own collation, so the memory store, SQLite (`BLOB`) and PostgreSQL
//! (`bytea`) order them identically (SCL-020).
//!
//! The key limit ([`crate::query_plan::INDEX_KEY_BYTES`]) applies after folding, because folding
//! can lengthen a string. A tuple whose key exceeds it has no key ([`key`] answers `None`): the
//! store keeps a marker row for the record, which every read of the index examines and answers
//! from the record itself (SCL-019). `Strata.Query.Plan.composite_sound` and `marker_candidate`
//! are the Lean statement.

use crate::intent::DomainError;
use crate::types::{FieldId, Value};

/// The most fields a composite index holds.
pub const MAX_COMPOSITE_FIELDS: usize = 4;

/// The folded form of a string: the Unicode 16.0 simple case fold of each character
/// ([`crate::case_fold`], statuses C and S of `CaseFolding.txt`), one character for one. So `ſ`
/// folds to `s`, `ς` and `Σ` to `σ`, `ẞ` to `ß` (never `ss`, a full fold), and `İ` stays `İ`:
/// its only folds are full (`i̇`) and Turkic (`i`), neither simple. Pinned to a table, not to the
/// platform's lowercase, so every store and every build fold alike.
pub fn fold(s: &str) -> String {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_composite__fold(crate::nm_bridge::to(s))
    }))
}

/// The simple case fold of one character.
pub fn fold_char(c: char) -> char {
    let table = crate::case_fold::SIMPLE_CASE_FOLD;
    match table.binary_search_by_key(&(c as u32), |(from, _)| *from) {
        Ok(at) => char::from_u32(table[at].1).unwrap_or(c),
        Err(_) => c,
    }
}

/// The key of a tuple of values, or `None` when it is longer than the key limit after folding:
/// such a record keeps a marker row and is answered from the record.
pub fn key(values: &[Value]) -> Option<Vec<u8>> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_composite__key(crate::nm_bridge::to(values))
    }))
}

/// A composite index declared by a query: its fields, leading equality fields first.
pub fn check_fields(fields: &[FieldId]) -> Result<(), DomainError> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_composite__check_fields(crate::nm_bridge::to(fields))
    }))
}

/// The keys from `lower` to just past every key that starts with `prefix`: the run a prefix of
/// the key (an equality on the leading fields, or a folded string prefix) is answered from.
pub fn prefix_end(prefix: &[u8]) -> Option<Vec<u8>> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_composite__prefix_end(crate::nm_bridge::to(prefix))
    }))
}

/// The key prefix of a folded string prefix in a component position: the kind byte and the
/// escaped bytes of the folded prefix, without the terminator.
pub fn string_prefix(leading: &[Value], prefix: &str) -> Option<Vec<u8>> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_composite__string_prefix(
            crate::nm_bridge::to(leading),
            crate::nm_bridge::to(prefix),
        )
    }))
}
