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

use crate::intent::{DomainError, DomainErrorExt, ErrorKind};
use crate::query_plan::INDEX_KEY_BYTES;
use crate::types::{FieldId, Value};

/// The most fields a composite index holds.
pub const MAX_COMPOSITE_FIELDS: usize = 4;

/// The folded form of a string: the Unicode 16.0 simple case fold of each character
/// ([`crate::case_fold`], statuses C and S of `CaseFolding.txt`), one character for one. So `ſ`
/// folds to `s`, `ς` and `Σ` to `σ`, `ẞ` to `ß` (never `ss`, a full fold), and `İ` stays `İ`:
/// its only folds are full (`i̇`) and Turkic (`i`), neither simple. Pinned to a table, not to the
/// platform's lowercase, so every store and every build fold alike.
pub fn fold(s: &str) -> String {
    s.chars().map(fold_char).collect()
}

/// The simple case fold of one character.
pub fn fold_char(c: char) -> char {
    let table = crate::case_fold::SIMPLE_CASE_FOLD;
    match table.binary_search_by_key(&(c as u32), |(from, _)| *from) {
        Ok(at) => char::from_u32(table[at].1).unwrap_or(c),
        Err(_) => c,
    }
}

/// The order rank of a value's kind, as `Value`'s derived order ranks its variants.
fn rank(value: &Value) -> u8 {
    match value {
        Value::Null => 0,
        Value::Bool(_) => 1,
        Value::Int(_) => 2,
        Value::Str(_) => 3,
        Value::Time(_) => 4,
        Value::Ref(_) => 5,
        Value::List(_) => 6,
    }
}

/// Bytes with every 0x00 written as 0x00 0xFF and a 0x00 0x01 terminator, so that a shorter
/// string orders before every longer one that extends it.
fn escaped(bytes: &[u8], out: &mut Vec<u8>) {
    for b in bytes {
        out.push(*b);
        if *b == 0 {
            out.push(0xFF);
        }
    }
    out.extend_from_slice(&[0x00, 0x01]);
}

fn signed(n: i64, out: &mut Vec<u8>) {
    out.extend_from_slice(&((n as u64) ^ (1 << 63)).to_be_bytes());
}

fn component(value: &Value, out: &mut Vec<u8>) {
    out.push(rank(value));
    match value {
        Value::Null => {}
        Value::Bool(b) => out.push(u8::from(*b)),
        Value::Int(n) | Value::Time(n) => signed(*n, out),
        Value::Str(s) => escaped(fold(s).as_bytes(), out),
        Value::Ref(id) => out.extend_from_slice(&id.0.to_be_bytes()),
        Value::List(items) => {
            for item in items {
                out.push(1);
                component(item, out);
            }
            out.push(0);
        }
    }
}

/// The key of a tuple of values, or `None` when it is longer than the key limit after folding:
/// such a record keeps a marker row and is answered from the record.
pub fn key(values: &[Value]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for value in values {
        component(value, &mut out);
    }
    (out.len() <= INDEX_KEY_BYTES).then_some(out)
}

/// A composite index declared by a query: its fields, leading equality fields first.
pub fn check_fields(fields: &[FieldId]) -> Result<(), DomainError> {
    if fields.is_empty() {
        return Err(DomainError::new(
            ErrorKind::InvalidIntent,
            "a composite index names at least one field",
        ));
    }
    if fields.len() > MAX_COMPOSITE_FIELDS {
        return Err(DomainError::new(
            ErrorKind::LimitExceeded,
            format!(
                "a composite index of {} fields is more than the {MAX_COMPOSITE_FIELDS} allowed",
                fields.len()
            ),
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    if let Some(twice) = fields.iter().find(|f| !seen.insert(*f)) {
        return Err(DomainError::new(
            ErrorKind::InvalidIntent,
            format!("a composite index names {} twice", twice.as_str()),
        ));
    }
    Ok(())
}

/// The keys from `lower` to just past every key that starts with `prefix`: the run a prefix of
/// the key (an equality on the leading fields, or a folded string prefix) is answered from.
pub fn prefix_end(prefix: &[u8]) -> Option<Vec<u8>> {
    let mut end = prefix.to_vec();
    while let Some(last) = end.pop() {
        if last < 0xFF {
            end.push(last + 1);
            return Some(end);
        }
    }
    None
}

/// The key prefix of a folded string prefix in a component position: the kind byte and the
/// escaped bytes of the folded prefix, without the terminator.
pub fn string_prefix(leading: &[Value], prefix: &str) -> Option<Vec<u8>> {
    let mut out = key(leading)?;
    out.push(rank(&Value::Str(String::new())));
    for b in fold(prefix).as_bytes() {
        out.push(*b);
        if *b == 0 {
            out.push(0xFF);
        }
    }
    (out.len() <= INDEX_KEY_BYTES).then_some(out)
}
