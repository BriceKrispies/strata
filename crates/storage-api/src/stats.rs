//! Field statistics kept in the commit (D-8705, ST-4): every store maintains, per object type, the
//! record count and, per field, how many records hold a value, how many distinct values there are
//! and the count of each value, from the old and new record of every put and delete, in the
//! write transaction that makes them. The planner chooses among sound plans with them
//! ([`strata_kernel::query_plan::chosen_plan`]); they never change rows (SCL-018).
//!
//! The counting rule is the kernel's ([`stat_key`], [`stat_values`]), so the memory store, SQLite
//! and PostgreSQL keep the same statistics and choose the same plan (SCL-004).

use crate::StoreResult;
use std::collections::BTreeMap;
use strata_kernel::query_plan::{stat_key, stat_values, TypeStats};
use strata_kernel::{FieldId, ObjectTypeId, Record};

/// The field under which a type's record count is kept: no field id is empty.
pub const RECORDS: &str = "";

/// The rows a store keeps its statistics in.
pub trait StatRows {
    /// The count of one key of a field, 0 when none is kept.
    fn count(&mut self, object: &ObjectTypeId, field: &str, key: &str) -> StoreResult<u64>;
    /// Set the count of one key; 0 removes it.
    fn set_count(
        &mut self,
        object: &ObjectTypeId,
        field: &str,
        key: &str,
        n: u64,
    ) -> StoreResult<()>;
    /// Move a field's present and distinct counts (for [`RECORDS`], present is the record count).
    fn bump(
        &mut self,
        object: &ObjectTypeId,
        field: &str,
        present: i64,
        distinct: i64,
    ) -> StoreResult<()>;
}

/// What one record contributes: per field, whether it is present and the count of each key.
fn contribution(record: &Record) -> BTreeMap<FieldId, BTreeMap<String, i64>> {
    let mut out = BTreeMap::new();
    for (field, value) in &record.fields {
        if let Some(values) = stat_values(Some(value)) {
            let keys: &mut BTreeMap<String, i64> = out.entry(field.clone()).or_default();
            for key in values.into_iter().filter_map(stat_key) {
                *keys.entry(key).or_insert(0) += 1;
            }
        }
    }
    out
}

/// Replace `old` by `new` in the statistics (a put has both or only `new`, a delete only `old`).
pub fn apply(
    rows: &mut dyn StatRows,
    old: Option<&Record>,
    new: Option<&Record>,
) -> StoreResult<()> {
    let Some(object) = new.or(old).map(|r| r.object.clone()) else {
        return Ok(());
    };
    let records = i64::from(new.is_some()) - i64::from(old.is_some());
    if records != 0 {
        rows.bump(&object, RECORDS, records, 0)?;
    }
    let before = old.map(contribution).unwrap_or_default();
    let after = new.map(contribution).unwrap_or_default();
    let fields: std::collections::BTreeSet<&FieldId> = before.keys().chain(after.keys()).collect();
    for field in fields {
        let empty = BTreeMap::new();
        let was = before.get(field).unwrap_or(&empty);
        let is = after.get(field).unwrap_or(&empty);
        let present = i64::from(after.contains_key(field)) - i64::from(before.contains_key(field));
        let mut distinct = 0;
        let keys: std::collections::BTreeSet<&String> = was.keys().chain(is.keys()).collect();
        for key in keys {
            let change = is.get(key).unwrap_or(&0) - was.get(key).unwrap_or(&0);
            if change == 0 {
                continue;
            }
            let held = rows.count(&object, field.as_str(), key)? as i64;
            let next = (held + change).max(0);
            if held == 0 && next > 0 {
                distinct += 1;
            } else if held > 0 && next == 0 {
                distinct -= 1;
            }
            rows.set_count(&object, field.as_str(), key, next as u64)?;
        }
        if present != 0 || distinct != 0 {
            rows.bump(&object, field.as_str(), present, distinct)?;
        }
    }
    Ok(())
}

/// A type's statistics from what a store read back: the record count, and per field its present
/// and distinct counts and its most common keys.
pub fn assemble(
    records: u64,
    fields: impl IntoIterator<Item = (String, u64, u64, Vec<(String, u64)>)>,
) -> TypeStats {
    TypeStats {
        records,
        fields: fields
            .into_iter()
            .filter(|(_, present, _, _)| *present > 0)
            .filter_map(|(field, present, distinct, top)| {
                let field = FieldId::new(&field).ok()?;
                Some((
                    field,
                    strata_kernel::query_plan::field_stats_of(records, present, distinct, top),
                ))
            })
            .collect(),
    }
}

/// Statistics held in memory: the memory store's, and a recount's.
#[derive(Clone, Debug, Default)]
pub struct Counts {
    /// (object, field) to (present, distinct).
    fields: BTreeMap<(ObjectTypeId, String), (u64, u64)>,
    values: BTreeMap<(ObjectTypeId, String, String), u64>,
}

impl Counts {
    /// The counts of every record of a set, as a rebuild after a restore makes them.
    pub fn of<'a>(records: impl IntoIterator<Item = &'a Record>) -> Counts {
        let mut counts = Counts::default();
        for record in records {
            // Counting into memory cannot fail.
            let _ = apply(&mut counts, None, Some(record));
        }
        counts
    }

    /// The statistics of one type.
    pub fn stats(&self, object: &ObjectTypeId) -> TypeStats {
        let records = self
            .fields
            .get(&(object.clone(), RECORDS.to_string()))
            .map_or(0, |c| c.0);
        let fields = self
            .fields
            .iter()
            .filter(|((o, f), _)| o == object && f != RECORDS)
            .map(|((_, field), (present, distinct))| {
                let top = self
                    .values
                    .range((object.clone(), field.clone(), String::new())..)
                    .take_while(|((o, f, _), _)| o == object && f == field)
                    .map(|((_, _, key), n)| (key.clone(), *n))
                    .collect();
                (field.clone(), *present, *distinct, top)
            });
        assemble(records, fields)
    }
}

impl StatRows for Counts {
    fn count(&mut self, object: &ObjectTypeId, field: &str, key: &str) -> StoreResult<u64> {
        Ok(self
            .values
            .get(&(object.clone(), field.to_string(), key.to_string()))
            .copied()
            .unwrap_or(0))
    }

    fn set_count(
        &mut self,
        object: &ObjectTypeId,
        field: &str,
        key: &str,
        n: u64,
    ) -> StoreResult<()> {
        let at = (object.clone(), field.to_string(), key.to_string());
        if n == 0 {
            self.values.remove(&at);
        } else {
            self.values.insert(at, n);
        }
        Ok(())
    }

    fn bump(
        &mut self,
        object: &ObjectTypeId,
        field: &str,
        present: i64,
        distinct: i64,
    ) -> StoreResult<()> {
        let at = (object.clone(), field.to_string());
        let held = self.fields.get(&at).copied().unwrap_or((0, 0));
        let next = (
            (held.0 as i64 + present).max(0) as u64,
            (held.1 as i64 + distinct).max(0) as u64,
        );
        if next == (0, 0) {
            self.fields.remove(&at);
        } else {
            self.fields.insert(at, next);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_kernel::testkit::*;
    use strata_kernel::{RecordId, Timestamp, Value};

    fn record(id: u64, fields: &[(&str, Value)]) -> Record {
        Record {
            id: RecordId(id),
            object: object("item"),
            version: 1,
            created_by: None,
            created_at: Timestamp(0),
            updated_at: Timestamp(0),
            fields: fields.iter().map(|(f, v)| (field(f), v.clone())).collect(),
        }
    }

    /// Statistics maintained through puts, updates and deletes equal a recount of what is left.
    #[test]
    fn maintained_counts_equal_a_recount() {
        let a = record(
            1,
            &[
                ("g", text("x")),
                ("tags", Value::List(vec![text("a"), text("a")])),
            ],
        );
        let b = record(2, &[("g", text("x"))]);
        let b2 = record(2, &[("g", text("y")), ("n", Value::Null)]);
        let c = record(3, &[("g", text(&"z".repeat(400)))]);
        let mut counts = Counts::default();
        apply(&mut counts, None, Some(&a)).unwrap();
        apply(&mut counts, None, Some(&b)).unwrap();
        apply(&mut counts, Some(&b), Some(&b2)).unwrap();
        apply(&mut counts, None, Some(&c)).unwrap();
        apply(&mut counts, Some(&a), None).unwrap();
        let left = [b2.clone(), c.clone()];
        let expected = strata_kernel::query_plan::type_stats(left.iter());
        assert_eq!(counts.stats(&object("item")), expected);
        assert_eq!(expected.records, 2);
        let g = &expected.fields[&field("g")];
        // The long value is present and counted under no key.
        assert_eq!((g.distinct, g.nulls), (1, 0));
        assert!(!expected.fields.contains_key(&field("tags")));
    }
}
