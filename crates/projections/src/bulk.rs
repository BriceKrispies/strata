//! The projections of a tenant as a structure a bulk job withdraws and rebuilds (D-8712): the
//! job's first step withdraws the ready build of every projection over its type, so reads refuse
//! rather than serve a table the batches are not kept in, and its last step builds each one again
//! from the records and switches it in with a ready commit.

use crate::projection::BuildProgress;
use crate::{Error, ProjectionDb};
use std::sync::{Arc, Mutex, MutexGuard};
use strata_kernel::{ObjectTypeId, TenantId};
use strata_storage_api::bulk::{standard_maintained, Maintained};
use strata_storage_api::{Store, StoreError, StoreResult};

/// The most build steps a rebuild takes before it gives up.
const MAX_ROUNDS: u32 = 100_000;

pub struct BulkProjections {
    db: Arc<Mutex<ProjectionDb>>,
}

impl BulkProjections {
    pub fn new(db: Arc<Mutex<ProjectionDb>>) -> Self {
        BulkProjections { db }
    }

    fn lock(&self) -> MutexGuard<'_, ProjectionDb> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// What a bulk job over a tenant with projections defers: [`standard_maintained`] and its
/// projections.
pub fn maintained(db: Arc<Mutex<ProjectionDb>>) -> Vec<Box<dyn Maintained>> {
    let mut all = standard_maintained();
    all.push(Box::new(BulkProjections::new(db)));
    all
}

fn store_error(error: Error) -> StoreError {
    match error {
        Error::Store(e) => e,
        other => StoreError::Unavailable(format!("projections: {other}")),
    }
}

/// The projections of `db` over `object`, when `db` is the tenant's.
fn over(db: &ProjectionDb, tenant: &TenantId, object: &ObjectTypeId) -> StoreResult<Vec<String>> {
    if db.tenant() != tenant {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for name in db.names().map_err(store_error)? {
        if db.def(&name).map_err(store_error)?.object == *object {
            names.push(name);
        }
    }
    Ok(names)
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

impl Maintained for BulkProjections {
    fn name(&self) -> &str {
        "projections"
    }

    fn withdraw(
        &self,
        _store: &dyn Store,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<()> {
        let db = self.lock();
        for name in over(&db, tenant, object)? {
            db.withdraw(&name, "bulk-job").map_err(store_error)?;
        }
        Ok(())
    }

    fn rebuild(
        &self,
        store: &dyn Store,
        tenant: &TenantId,
        object: &ObjectTypeId,
    ) -> StoreResult<()> {
        let db = self.lock();
        for name in over(&db, tenant, object)? {
            let now = now_ms();
            db.begin_build(store, &name, now).map_err(store_error)?;
            match db
                .build_to_ready(store, &name, now, MAX_ROUNDS)
                .map_err(store_error)?
            {
                BuildProgress::Ready { .. } => {}
                BuildProgress::Abandoned { reason } => {
                    return Err(StoreError::Unavailable(format!(
                        "the rebuild of projection {name} was abandoned: {reason}"
                    )))
                }
                other => {
                    return Err(StoreError::Unavailable(format!(
                        "the rebuild of projection {name} did not finish: {other:?}"
                    )))
                }
            }
        }
        Ok(())
    }
}
