//! The archive tier: cold records kept out of the tenant state (D-8713, SCL-043, SCL-044).
//!
//! An archive rule of an object type says after how many days, counted as a retention period is
//! counted ([`strata_kernel::retention`]), a record is cold. [`run`] finds the records past the rule
//! the way the retention job finds expired ones, and moves them to the archive in one transaction
//! ([`Store::archive_move`]). From then on no load returns them, so no synchronous read, plan or
//! decision can see them: they are read only through [`report_page`], the path of an asynchronous
//! report. Logically the record still exists (the journal still replays it); the archive is where it
//! is kept, not a deletion.
//!
//! **Tied to retention.** A rule is kept only for a type whose retention, when it counts from the
//! same start, is longer than the rule; [`expire`] applies the type's retention to its archived
//! records, so a record leaves the archive when its retention ends, as it would leave the state.
//!
//! **Erasure.** [`erase_subject`] erases a data subject from the archived records exactly as the
//! kernel's erasure erases stored ones ([`strata_kernel::erasure::erase_archived`]).
//!
//! **What may be archived.** A record nothing refers to, of a type without unique fields or unique
//! sets: the kernel checks references and uniqueness against the state it loads, and an archived
//! record is not in it. A rule for any other type is refused with the reason.

use crate::{Store, StoreError, StoreResult};
use std::sync::Arc;
use strata_kernel::query_plan::IndexPosition;
use strata_kernel::retention::{self, DuePage};
use strata_kernel::rules::Lookup;
use strata_kernel::{
    ObjectTypeDef, ObjectTypeId, PrincipalId, Record, RecordId, RetentionRule, TenantId,
    TenantSchema, Timestamp,
};

/// The document kind of the archive rules of a tenant, keyed by object type.
pub const RULE_KIND: &str = "archive-rule";

/// The most records one archive step moves, and one page of a report holds.
pub const ARCHIVE_BATCH: usize = 100;

/// After how long a record of a type is cold, counted as a retention period is.
pub type ArchiveRule = RetentionRule;

/// Why a type may not have an archive rule, or `None` when it may.
pub fn refusal(schema: &TenantSchema, object: &ObjectTypeId, rule: &ArchiveRule) -> Option<String> {
    let Some(def) = schema.objects.get(object) else {
        return Some(format!("{object} is not an object type"));
    };
    if rule.days == 0 {
        return Some("an archive rule counts at least one day".into());
    }
    if let Some(field) = def.fields.values().find(|field| field.unique) {
        return Some(format!(
            "{object}.{} is unique, and uniqueness is checked against the records a decision loads, \
             which an archived record is not among",
            field.id
        ));
    }
    if def.unique.as_ref().is_some_and(|sets| !sets.is_empty()) {
        return Some(format!(
            "{object} declares a unique set, checked against the records a decision loads"
        ));
    }
    if let Some((from, field, _)) =
        strata_kernel::TenantSchemaExt::referrers(schema, object).first()
    {
        return Some(format!(
            "{}.{} refers to {object}, and a reference must find its record in the state",
            from.id, field.id
        ));
    }
    if let Some(retention) = &def.retention {
        if retention.from == rule.from && retention.days <= rule.days {
            return Some(format!(
                "{object} is deleted after {} days, before the archive rule of {} days would move it",
                retention.days, rule.days
            ));
        }
    }
    None
}

/// Keep the archive rule of `object`, or refuse it with the reason ([`refusal`]).
pub fn set_rule(
    store: &dyn Store,
    tenant: &TenantId,
    object: &ObjectTypeId,
    rule: &ArchiveRule,
) -> StoreResult<()> {
    let loaded = store.load(tenant, &[])?;
    let Some(state) = loaded.tenant.as_deref() else {
        return Err(StoreError::NotFound(format!("tenant {tenant}")));
    };
    if let Some(why) = refusal(&state.schema, object, rule) {
        return Err(StoreError::Invalid(why));
    }
    let text = serde_json::to_string(rule).map_err(|e| StoreError::Invalid(e.to_string()))?;
    store
        .doc_put(tenant, RULE_KIND, object.as_str(), &text, false)
        .map(|_| ())
}

/// The archive rules of a tenant, by object type.
pub fn rules(
    store: &dyn Store,
    tenant: &TenantId,
) -> StoreResult<Vec<(ObjectTypeId, ArchiveRule)>> {
    let mut out = Vec::new();
    for (key, text) in store.doc_list(tenant, RULE_KIND)? {
        let object = ObjectTypeId::new(&key)
            .map_err(|_| StoreError::Corrupt(format!("archive rule key {key}")))?;
        let rule = serde_json::from_str(&text)
            .map_err(|e| StoreError::Corrupt(format!("archive rule {key}: {e}")))?;
        out.push((object, rule));
    }
    Ok(out)
}

/// What one [`run`] did for one type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Archived {
    pub moved: Vec<RecordId>,
}

/// The type as its archive rule sees it: the rule in place of its retention, so that the
/// retention job's own candidate search finds the records past the rule.
fn as_rule(def: &ObjectTypeDef, rule: &ArchiveRule) -> ObjectTypeDef {
    ObjectTypeDef {
        retention: Some(rule.clone()),
        ..def.clone()
    }
}

/// Move every record of `object` past its archive rule at `now` to the archive, a batch at a time.
/// A rule the schema no longer allows moves nothing and says why.
pub fn run(
    store: &dyn Store,
    tenant: &TenantId,
    object: &ObjectTypeId,
    rule: &ArchiveRule,
    now: Timestamp,
) -> StoreResult<Archived> {
    let mut out = Archived::default();
    let mut after: Option<IndexPosition> = None;
    let mut races = 0;
    loop {
        let header = store.load_at(tenant, &[])?;
        let Some(schema) = header.state.tenant.as_deref().map(|t| t.schema.clone()) else {
            return Ok(out);
        };
        if let Some(why) = refusal(&schema, object, rule) {
            return Err(StoreError::Invalid(why));
        }
        let def = as_rule(&schema.objects[object], rule);
        let Some(need) = retention::due_need(&def, now, after.as_ref()) else {
            return Ok(out);
        };
        let loaded = store.load_at(tenant, &[need])?;
        let (Some(state), Some(generation)) = (loaded.state.tenant.as_deref(), loaded.generation)
        else {
            return Ok(out);
        };
        let page: DuePage = retention::due_page(
            Lookup {
                tenant: state,
                coverage: &loaded.state.coverage,
            },
            &def,
            now,
            after.as_ref(),
        )
        .map_err(|e| StoreError::Invalid(e.message))?;
        let ids: Vec<RecordId> = page.due.iter().map(|record| record.id).collect();
        if !ids.is_empty() {
            match store.archive_move(tenant, object, &ids, generation) {
                Ok(moved) => out.moved.extend(moved),
                Err(StoreError::Conflict { .. }) if races < 16 => {
                    races += 1;
                    continue;
                }
                Err(error) => return Err(error),
            }
        }
        if !page.full {
            return Ok(out);
        }
        // A rule counted from a field walks that field's index, in which moved records are gone;
        // a rule counted from creation or change walks ids, after the last one examined.
        after = page.last;
    }
}

/// Run every archive rule of the tenant.
pub fn run_all(
    store: &dyn Store,
    tenant: &TenantId,
    now: Timestamp,
) -> StoreResult<Vec<(ObjectTypeId, Archived)>> {
    let mut out = Vec::new();
    for (object, rule) in rules(store, tenant)? {
        let done = run(store, tenant, &object, &rule, now)?;
        out.push((object, done));
    }
    Ok(out)
}

/// One page of archived records for an asynchronous report, and where the next page starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportPage {
    pub records: Vec<Arc<Record>>,
    pub next: Option<RecordId>,
}

/// The read path of an asynchronous report over archived records of `object`: a page in id order
/// after `after`. The records are as they were archived; a report job applies the reader's
/// authorization and redaction to each, as it does to the records it loads.
pub fn report_page(
    store: &dyn Store,
    tenant: &TenantId,
    object: &ObjectTypeId,
    after: Option<RecordId>,
    limit: usize,
) -> StoreResult<ReportPage> {
    let limit = limit.clamp(1, ARCHIVE_BATCH);
    let records = store.archived(tenant, object, after, limit)?;
    let next = (records.len() == limit)
        .then(|| records.last().map(|record| record.id))
        .flatten();
    Ok(ReportPage { records, next })
}

/// Erase `subject` from every archived record of the tenant, as the kernel's erasure erases a
/// stored record, except those of the types in `held` (a legal hold, as the kernel's erasure takes
/// `held-objects`). Returns the number of records changed. Idempotent: a second run changes nothing.
pub fn erase_subject(
    store: &dyn Store,
    tenant: &TenantId,
    subject: &PrincipalId,
    held: &[ObjectTypeId],
    now: Timestamp,
) -> StoreResult<u64> {
    let header = store.load(tenant, &[])?;
    let Some(schema) = header.tenant.as_deref().map(|t| t.schema.clone()) else {
        return Ok(0);
    };
    let mut changed = 0;
    for (object, _) in store.archive_counts(tenant)? {
        // A type the schema no longer has: nothing of it is declared personal any more.
        let Some(def) = schema
            .objects
            .get(&object)
            .filter(|_| !held.contains(&object))
        else {
            continue;
        };
        let mut after = None;
        loop {
            let page = store.archived(tenant, &object, after, ARCHIVE_BATCH)?;
            let erased: Vec<Arc<Record>> = page
                .iter()
                .filter_map(|record| {
                    strata_kernel::erasure::erase_archived(def, record, subject, now)
                })
                .map(Arc::new)
                .collect();
            if !erased.is_empty() {
                store.archive_replace(tenant, &erased)?;
                changed += erased.len() as u64;
            }
            if page.len() < ARCHIVE_BATCH {
                break;
            }
            after = page.last().map(|record| record.id);
        }
    }
    Ok(changed)
}

/// Delete the archived records whose retention has ended at `now`, but those `kept` keeps (a legal
/// hold or a restriction of processing). Returns how many.
pub fn expire(
    store: &dyn Store,
    tenant: &TenantId,
    now: Timestamp,
    kept: &dyn Fn(&ObjectTypeDef, &Record) -> bool,
) -> StoreResult<u64> {
    let header = store.load(tenant, &[])?;
    let Some(schema) = header.tenant.as_deref().map(|t| t.schema.clone()) else {
        return Ok(0);
    };
    let mut deleted = 0;
    for (object, _) in store.archive_counts(tenant)? {
        let Some(def) = schema.objects.get(&object) else {
            continue;
        };
        if def.retention.is_none() {
            continue;
        }
        let mut after = None;
        loop {
            let page = store.archived(tenant, &object, after, ARCHIVE_BATCH)?;
            let ended: Vec<RecordId> = page
                .iter()
                .filter(|record| retention::ended(def, record, now) && !kept(def, record))
                .map(|record| record.id)
                .collect();
            if !ended.is_empty() {
                deleted += store.archive_delete(tenant, &object, &ended)?;
            }
            if page.len() < ARCHIVE_BATCH {
                break;
            }
            after = page.last().map(|record| record.id);
        }
    }
    Ok(deleted)
}
