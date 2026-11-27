//! The Verify recount of a maintained summary (D-8707, SCL-022), computed apart from
//! [`crate::summary`]: its own group keys, calendar and per-group tallies, so a bug in how
//! `maintain` derives keys or counts is not repeated here and agreed with. What it compares is
//! what a reader is served: the answer of the summary ([`crate::summary::served_groups`]) against
//! the aggregate this computes from the records.

use crate::expr::{self, Env};
use crate::schema::TenantSchema;
use crate::state::{Principal, Record, RecordExt};
use crate::types::{
    AggregateDef, AggregateKind, FieldTypeExt, QueryDef, SummaryState, TimeBucket, TimeBucketUnit,
    Value, ValueExt,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const DAY_MS: i64 = 86_400_000;

/// A group: its first and second key, `None` for a record with no value.
pub type GroupKey = (Option<Value>, Option<Value>);

#[derive(Default)]
struct Tally {
    count: i128,
    valued: i128,
    sum: i128,
    least: Option<Value>,
    most: Option<Value>,
}

/// The value of one group, or `Err` when it does not fit 64 bits.
pub type Counted = Result<Option<Value>, ()>;

/// One group on which the summary and the records disagree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mismatch {
    pub key: GroupKey,
    pub served: Option<Option<Value>>,
    pub counted: Option<Counted>,
}

/// The independent recount of one summary, fed one page of records at a time.
pub struct Verify<'a> {
    query: &'a QueryDef,
    agg: &'a AggregateDef,
    schema: &'a TenantSchema,
    key: String,
    tallies: BTreeMap<GroupKey, Tally>,
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn month_days(y: i64, m: usize) -> i64 {
    const DAYS: [i64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if m == 1 && is_leap(y) {
        29
    } else {
        DAYS[m]
    }
}

/// Leap days in the years `1970..y` (negative before 1970).
fn leaps_before(y: i64) -> i64 {
    let upto = |n: i64| n.div_euclid(4) - n.div_euclid(100) + n.div_euclid(400);
    upto(y - 1) - upto(1969)
}

/// The day number of the first of the month a day falls in, by walking the calendar.
fn month_start(day: i64) -> i64 {
    let mut year = 1970 + day.div_euclid(366);
    loop {
        let start = 365 * (year - 1970) + leaps_before(year);
        let len = if is_leap(year) { 366 } else { 365 };
        if day < start {
            year -= 1;
        } else if day >= start + len {
            year += 1;
        } else {
            let mut first = start;
            for m in 0..12 {
                let len = month_days(year, m);
                if day < first + len {
                    return first;
                }
                first += len;
            }
            unreachable!("a day falls in a month of its year");
        }
    }
}

/// The start in UTC of the bucket a time falls in.
fn bucket_of(bucket: &TimeBucket, at: i64) -> i64 {
    let offset = bucket.offset_minutes.unwrap_or(0).clamp(-1440, 1440) * 60_000;
    let day = (at.saturating_add(offset)).div_euclid(DAY_MS);
    let first = match bucket.unit {
        TimeBucketUnit::Day => day,
        TimeBucketUnit::Week => {
            // Day 0 (1970-01-01) was a Thursday; count back to the week's first day.
            let monday_based = (day + 3).rem_euclid(7);
            let start = i64::from(bucket.week_start.unwrap_or(0).min(6));
            day - (monday_based - start).rem_euclid(7)
        }
        TimeBucketUnit::Month => month_start(day),
    };
    first.saturating_mul(DAY_MS).saturating_sub(offset)
}

impl<'a> Verify<'a> {
    /// `None` when the schema declares no such maintained summary.
    pub fn new(schema: &'a TenantSchema, key: &str) -> Option<Verify<'a>> {
        for query in schema.queries.values() {
            for agg in query.aggregates.as_deref().unwrap_or_default() {
                if agg.maintained.is_some() && format!("{}.{}", query.id, agg.id) == key {
                    return Some(Verify {
                        query,
                        agg,
                        schema,
                        key: key.to_string(),
                        tallies: BTreeMap::new(),
                    });
                }
            }
        }
        None
    }

    fn value(&self, record: &Record, field: &crate::types::FieldId) -> Option<Value> {
        let ty = &self
            .schema
            .objects
            .get(&self.query.object)?
            .fields
            .get(field)?
            .ty;
        let value = record.get(field);
        (!value.is_null() && ty.admits(value)).then(|| value.clone())
    }

    fn keys_of(&self, record: &Record) -> Vec<GroupKey> {
        let first: Vec<Option<Value>> = match &self.agg.group_by {
            None => vec![None],
            Some(field) => match self.value(record, field) {
                Some(Value::List(items)) => {
                    let set: BTreeSet<Value> = items.into_iter().filter(|v| !v.is_null()).collect();
                    if set.is_empty() {
                        vec![None]
                    } else {
                        set.into_iter().map(Some).collect()
                    }
                }
                Some(Value::Time(t)) if self.agg.bucket.is_some() => {
                    vec![Some(Value::Time(bucket_of(
                        self.agg.bucket.as_ref().expect("checked"),
                        t,
                    )))]
                }
                other => vec![other],
            },
        };
        let second = self
            .agg
            .group_by_second
            .as_ref()
            .and_then(|f| self.value(record, f));
        first.into_iter().map(|k| (k, second.clone())).collect()
    }

    fn selects(&self, record: &Record) -> bool {
        let Some(filter) = &self.query.filter else {
            return true;
        };
        let params = BTreeMap::new();
        let roles = BTreeSet::new();
        let env = Env {
            record: Some(record),
            old: Some(record),
            new: Some(record),
            params: &params,
            now: crate::types::Timestamp(0),
            principal: &Principal::System,
            roles: &roles,
            lookup: None,
        };
        expr::holds(filter, &env).unwrap_or(false)
    }

    /// Count one page of records.
    pub fn add<'r>(&mut self, records: impl IntoIterator<Item = &'r Arc<Record>>) {
        for record in records {
            if !self.selects(record) {
                continue;
            }
            let measured = self.agg.field.as_ref().and_then(|f| self.value(record, f));
            for key in self.keys_of(record) {
                let tally = self.tallies.entry(key).or_default();
                tally.count += 1;
                let Some(v) = &measured else { continue };
                tally.valued += 1;
                if let Value::Int(n) = v {
                    tally.sum += i128::from(*n);
                }
                if tally.least.as_ref().is_none_or(|l| v < l) {
                    tally.least = Some(v.clone());
                }
                if tally.most.as_ref().is_none_or(|m| v > m) {
                    tally.most = Some(v.clone());
                }
            }
        }
    }

    fn values(&self) -> BTreeMap<GroupKey, Counted> {
        let narrow = |n: i128| {
            i64::try_from(n)
                .map(|n| Some(Value::Int(n)))
                .map_err(|_| ())
        };
        let mut out: BTreeMap<GroupKey, Counted> = self
            .tallies
            .iter()
            .map(|(key, t)| {
                let value = match self.agg.kind {
                    AggregateKind::Count => narrow(t.count),
                    AggregateKind::Sum => narrow(t.sum),
                    AggregateKind::Average if t.valued == 0 => Ok(None),
                    AggregateKind::Average => narrow(t.sum / t.valued),
                    AggregateKind::Minimum => Ok(t.least.clone()),
                    AggregateKind::Maximum => Ok(t.most.clone()),
                    AggregateKind::Top => Ok(None),
                };
                (key.clone(), value)
            })
            .collect();
        // An ungrouped aggregate is one group, there when no record is.
        if self.agg.group_by.is_none() && out.is_empty() {
            let none = match self.agg.kind {
                AggregateKind::Count | AggregateKind::Sum => Some(Value::Int(0)),
                _ => None,
            };
            out.insert((None, None), Ok(none));
        }
        out
    }

    /// The groups on which what the summary serves differs from the records; every group when
    /// the summary is not ready. A refusal (a value that does not fit, too many groups) agrees
    /// with a recount that cannot be answered either.
    pub fn compare(&self, held: Option<&SummaryState>) -> Vec<Mismatch> {
        let counted = self.values();
        let refused = counted.values().any(Result::is_err)
            || counted.len() > crate::limits::MAX_AGGREGATE_GROUPS;
        let answer = held
            .filter(|h| h.ready)
            .and_then(|h| crate::summary::served_groups(self.schema, &self.key, h));
        if refused && matches!(answer, Some(Err(_))) {
            return Vec::new();
        }
        let served: BTreeMap<GroupKey, Option<Value>> = answer
            .and_then(Result::ok)
            .map(|groups| {
                groups
                    .into_iter()
                    .map(|g| ((g.key, g.key_second), g.value))
                    .collect()
            })
            .unwrap_or_default();
        let keys: BTreeSet<&GroupKey> = counted.keys().chain(served.keys()).collect();
        keys.into_iter()
            .filter(|k| {
                counted.get(*k).cloned().map(|c| c.ok()) != served.get(*k).cloned().map(Some)
            })
            .map(|k| Mismatch {
                key: k.clone(),
                served: served.get(k).cloned(),
                counted: counted.get(k).cloned(),
            })
            .collect()
    }
}
