//! What a principal may receive of projected rows: the kernel's own read decision per record and
//! its field redaction, so a projection or a report shows a reader no more than a read of the
//! records would (SCL-008, SCL-051).

use crate::typed::{Cell, Row, Shape, FIXED};
use crate::{Error, Result};
use strata_kernel::editor_rules::readable_fields;
use strata_kernel::rules::{roles_of, Lookup};
use std::collections::BTreeMap;
use std::sync::Arc;
use strata_kernel::{
    visible_in, ObjectTypeId, Principal, Record, RecordId, RoleId, State, TenantId, Timestamp,
};
use strata_storage_api::{archive, Store};

/// The readers a set of rows is cut to: a row is kept only when every one of them may read its
/// record, and a field only when every one of them may read it.
pub(crate) struct Access {
    state: State,
    /// The archived records of the tenant (D-8713): a records source reads them, and the
    /// readers are decided on them as on the live ones.
    archived: BTreeMap<ObjectTypeId, BTreeMap<RecordId, Arc<Record>>>,
    readers: Vec<Principal>,
    now: Timestamp,
}

impl Access {
    /// `None` when every reader is the system principal, which reads everything.
    pub(crate) fn load(
        store: &dyn Store,
        tenant: &TenantId,
        readers: &[Principal],
        now: i64,
    ) -> Result<Option<Access>> {
        let readers: Vec<Principal> = readers
            .iter()
            .filter(|p| !matches!(p, Principal::System))
            .cloned()
            .collect();
        if readers.is_empty() {
            return Ok(None);
        }
        let state = store.load_complete(tenant)?;
        if state.tenant.is_none() {
            return Err(Error::refused("unknown-tenant", tenant.as_str()));
        }
        let mut archived: BTreeMap<ObjectTypeId, BTreeMap<RecordId, Arc<Record>>> = BTreeMap::new();
        for (object, _) in store.archive_counts(tenant)? {
            let mut after = None;
            loop {
                let page =
                    archive::report_page(store, tenant, &object, after, archive::ARCHIVE_BATCH)?;
                let held = archived.entry(object.clone()).or_default();
                held.extend(page.records.into_iter().map(|r| (r.id, r)));
                match page.next {
                    Some(id) => after = Some(id),
                    None => break,
                }
            }
        }
        Ok(Some(Access {
            state,
            archived,
            readers,
            now: Timestamp(now),
        }))
    }

    /// A field a filter or an order may name: one without a read rule, since a rule is decided
    /// per record and a filter on a hidden value would tell the reader about it.
    pub(crate) fn may_filter(&self, shape: &Shape, column: &str) -> bool {
        let Some(p) = shape.position(column) else {
            return false;
        };
        if p < FIXED.len() {
            return true;
        }
        let field = &shape.columns[p - FIXED.len()].field;
        self.state
            .tenant
            .as_ref()
            .and_then(|t| t.schema.objects.get(&shape.object))
            .and_then(|o| o.fields.get(field))
            .is_some_and(|f| f.read.is_none())
    }

    /// The row as the readers may receive it, or `None` when one of them may not read its record.
    /// The decision is made on the store's record now, so a row is shown only while the record
    /// is still at the row's version: a row of an older version is withheld, never judged on
    /// values the reader is not shown.
    pub(crate) fn row(&self, shape: &Shape, mut row: Row) -> Result<Option<Row>> {
        let tenant = self.state.tenant.as_ref().expect("checked at load");
        let (Some(id), Some(version)) = (row[0].as_int(), row[1].as_int()) else {
            return Ok(None);
        };
        let id = RecordId(id as u64);
        let Some(record) = tenant
            .records
            .get(&shape.object)
            .and_then(|m| m.get(&id))
            .or_else(|| self.archived.get(&shape.object).and_then(|m| m.get(&id)))
        else {
            return Ok(None);
        };
        if record.version as i64 != version {
            return Ok(None);
        }
        let Some(def) = tenant.schema.objects.get(&shape.object) else {
            return Ok(None);
        };
        let lookup = Lookup {
            tenant,
            coverage: &self.state.coverage,
        };
        for reader in &self.readers {
            // A decision that needs a record the snapshot lacks hides the row.
            if !visible_in(lookup, reader, record, self.now).unwrap_or(false) {
                return Ok(None);
            }
            let Some(readable) = readable_fields(lookup, reader, self.now, def, Some(record))
            else {
                return Ok(None);
            };
            for (i, c) in shape.columns.iter().enumerate() {
                if !readable.contains(&c.field) {
                    row[FIXED.len() + i] = Cell::Null;
                }
            }
        }
        Ok(Some(row))
    }
}

/// The roles a principal holds now, directly or through a team, as the kernel decides them.
pub(crate) fn roles(store: &dyn Store, tenant: &TenantId, who: &Principal) -> Result<Vec<RoleId>> {
    let loaded = store.load_at(tenant, &[])?;
    Ok(loaded
        .state
        .tenant
        .map(|t| roles_of(&t, who).into_iter().collect())
        .unwrap_or_default())
}
