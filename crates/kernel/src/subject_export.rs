//! The records of one data subject, read and not changed: the enumeration of the subject export
//! (CT-210, PRV-350, PRV-1586) and the question of whom a record concerns.
//!
//! The enumeration is the erasure's (`crate::erasure`): the same declarations (`declared`), the
//! same needs (`by-field` for the text fields that name the subject, pages by record id for the
//! types whose subject is the creator), the same test of whether a field belongs to the subject
//! (`is_subject_of`). The two read the same set, so an export can never lack a field an erasure
//! clears and an erasure can never clear a field an export did not hold.
//!
//! One call reads at most [`BATCH`] records and says where the next call continues, so a subject
//! with many records is exported in bounded steps (a job of the backend). The cursor has two
//! phases: first the records that name the subject through a text field, in object and record id
//! order; then, one object type at a time, pages of the types whose subject is the creator.
//! A record may come in both phases; the caller keeps one entry for each `(object, id)`.

use crate::intent::DomainError;
use crate::rules::Lookup;
use crate::state::{Record, StateNeed};
use crate::types::{
    FieldId, ObjectTypeDef, ObjectTypeId, PrincipalId, RecordId, TenantSchema, Timestamp, Value,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Where an export continues.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportCursor {
    /// 1: records that name the subject through a text field. 2: records the subject created.
    /// 0 is read as 1, so a default cursor is the start.
    #[serde(default)]
    pub phase: u8,
    /// Phase 1: continue after this `(object, after)` pair. Phase 2: the object type being paged.
    #[serde(default)]
    pub object: Option<ObjectTypeId>,
    #[serde(default)]
    pub after: Option<RecordId>,
}

/// One record of the subject, with the personal fields that belong to the subject and no other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedRecord {
    pub object: ObjectTypeId,
    pub id: RecordId,
    pub version: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// The principal that created the record, only when the subject is that principal and a
    /// field is declared personal to the creator (erasure clears the link with those fields).
    pub created_by: Option<PrincipalId>,
    /// Each personal field whose subject is the principal, with its value. A field of another
    /// subject or without a personal declaration is not here.
    pub fields: BTreeMap<FieldId, Value>,
}

/// One step of an export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportPage {
    pub records: Vec<ExportedRecord>,
    /// Where the next call continues; `None` when the enumeration is complete.
    pub next: Option<ExportCursor>,
}

/// The state one call of [`export_page`] needs: the same needs the erasure has.
pub fn export_needs(
    schema: &TenantSchema,
    subject: &PrincipalId,
    cursor: &ExportCursor,
) -> Vec<StateNeed> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_subject_export__export_needs(
            crate::nm_bridge::to(schema),
            crate::nm_bridge::to(subject),
            crate::nm_bridge::to(cursor),
        )
    }))
}

/// Read one step of the export of `subject`, from `cursor`. The snapshot must cover
/// [`export_needs`] of the same cursor.
pub fn export_page(
    lookup: Lookup<'_>,
    subject: &PrincipalId,
    cursor: &ExportCursor,
) -> Result<ExportPage, DomainError> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_subject_export__export_page(
            crate::nm_bridge::to(&lookup),
            crate::nm_bridge::to(subject),
            crate::nm_bridge::to(cursor),
        )
    }))
}

/// One archived record as the export holds it, or `None` when it holds nothing of the subject. For
/// the archive tier (D-8713), whose records no load returns, so [`export_page`] never sees them.
pub fn export_archived(
    object: &ObjectTypeDef,
    record: &Record,
    subject: &PrincipalId,
) -> Option<ExportedRecord> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_subject_export__export_archived(
            crate::nm_bridge::to(object),
            crate::nm_bridge::to(record),
            crate::nm_bridge::to(subject),
        )
    }))
}

/// Every principal some personal field of `record` names as its subject: the creator when a field
/// is declared personal to the creator, and each principal id held in a field that names the
/// subject of another. Retention and the restriction of processing use it to ask whether a
/// record concerns a restricted or held person.
pub fn subjects_of(object: &ObjectTypeDef, record: &Record) -> BTreeSet<PrincipalId> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_subject_export__subjects_of(
            crate::nm_bridge::to(object),
            crate::nm_bridge::to(record),
        )
    }))
}
