//! Typed projections, reports and the warehouse feed of each tenant (`strata-projections`, D-8709,
//! D-8710, D-8711) in the backend: every commit of the kernel's path is applied to the tenant's
//! projections once the store accepts it ([`committed`]), the feed is pumped with the tenant's
//! subject keys ([`pump`]), and the report and feed-status contracts are served:
//! `POST /internal/reports/run` (H-057), `POST /internal/reports/fetch` (H-058) and
//! `POST /internal/feed/status` (H-059).
//!
//! The projection database is SQLite beside the store, not in its transaction. A commit not
//! applied here (a crash in between, or a commit made off the kernel's path) is applied from the
//! event log before the next answer, as the crate's in-commit mode does, and the feed publishes a
//! snapshot for a commit whose schema it did not see.

use crate::app::{ApiError, App, Shared, LOG};
use crate::auth::Identity;
use crate::http::as_caller;
use crate::ops::header;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use serde_json::{json, Value as Json_};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};
use strata_kernel::rules::holds_any;
use strata_kernel::settings::SETTING_READ;
use strata_kernel::{Context, Grant, Intent, TenantId};
use strata_projections::feed::{FeedRow, FeedSink};
use strata_projections::report::{csv, RunProgress};
use strata_projections::typed::Cell;
use strata_projections::{Error, ProjectionDb};
use strata_protocol::api::ErrorCode;
use strata_storage_api::sealed::FieldCipher;
use strata_storage_api::{Commit, Executed};

/// The projection databases of the tenants that have one, opened on first use.
#[derive(Default)]
pub struct Projections {
    tenants: Mutex<BTreeMap<TenantId, Arc<Mutex<ProjectionDb>>>>,
}

impl Projections {
    /// The database of `tenant`: a file under `STRATA_PROJECTIONS_DIR` when that is set, else
    /// in memory.
    pub fn of(&self, tenant: &TenantId) -> Result<Arc<Mutex<ProjectionDb>>, ApiError> {
        let mut open = self.tenants.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(db) = open.get(tenant) {
            return Ok(db.clone());
        }
        let dir = strata_runtime::server::env_var("STRATA_PROJECTIONS_DIR", "");
        let db = if dir.is_empty() {
            ProjectionDb::in_memory(tenant.clone())
        } else {
            std::fs::create_dir_all(&dir).map_err(|e| {
                ApiError::new(ErrorCode::Internal, format!("projections: {dir}: {e}"))
            })?;
            let path = std::path::Path::new(&dir).join(format!("{}.db", tenant.as_str()));
            ProjectionDb::open(&path, tenant.clone())
        }
        .map_err(refusal)?;
        let db = Arc::new(Mutex::new(db));
        open.insert(tenant.clone(), db.clone());
        Ok(db)
    }

    /// The database of `tenant` if it is open. A tenant that never defined a projection, a
    /// report or a feed has none, and its commits cost nothing here.
    fn opened(&self, tenant: &TenantId) -> Option<Arc<Mutex<ProjectionDb>>> {
        let open = self.tenants.lock().unwrap_or_else(|e| e.into_inner());
        open.get(tenant).cloned()
    }
}

fn lock(db: &Mutex<ProjectionDb>) -> MutexGuard<'_, ProjectionDb> {
    db.lock().unwrap_or_else(|e| e.into_inner())
}

/// Apply a commit the store accepted to the tenant's in-commit projections, and note its schema
/// for the feed. The change is made already: a failure here is logged, and the projections catch
/// up from the event log before they next answer.
pub fn committed(app: &App, ctx: &Context, intent: &Intent, done: &Executed) {
    if done.replayed {
        return;
    }
    let Some(db) = app.projections.opened(&ctx.tenant) else {
        return;
    };
    // Commits keep the generation's nonce, so the receipt's names the commit's base.
    let commit = Commit::of(intent, ctx, &done.transition, Some(done.receipt.generation));
    let applied = lock(&db).apply_commit(&commit, &done.receipt);
    if let Err(error) = applied {
        LOG.error(
            "projections.apply_failed",
            &ctx.correlation,
            json!({ "tenant": ctx.tenant.as_str(), "revision": done.receipt.revision.0, "error": error.to_string() }),
        );
    }
}

/// Publish up to `max_commits` commits of the tenant's feed to `sink`, personal cells sealed
/// under the tenant's subject keys.
pub fn pump(
    app: &App,
    tenant: &TenantId,
    sink: &mut dyn FeedSink,
    max_commits: usize,
) -> Result<Vec<FeedRow>, ApiError> {
    let db = app.projections.of(tenant)?;
    let stored = app.sealed.inner().as_ref();
    let mut keys = app.keys.session(stored, tenant);
    let rows =
        lock(&db).pump_feed_with(app.store.as_ref(), stored, keys.as_mut(), sink, max_commits);
    rows.map_err(refusal)
}

/// A refusal of the crate as the contracts' errors: `forbidden`, `not-found`, `invalid` or
/// `unavailable`, with the crate's code as the kind.
pub fn refusal(error: Error) -> ApiError {
    let error = match error {
        Error::Store(e) => return ApiError::from(e),
        other => other,
    };
    let code = match &error {
        Error::Store(_) | Error::Sql(_) | Error::Corrupt(_) => ErrorCode::Internal,
        Error::Refused { code, .. } => match *code {
            "report-not-permitted" => ErrorCode::Forbidden,
            "unknown-report" | "unknown-run" | "unknown-tenant" | "result-not-ready"
            | "result-expired" | "result-removed" => ErrorCode::NotFound,
            "projection-not-ready"
            | "projection-stale"
            | "projection-behind"
            | "projection-lagging"
            | "sources-disagree"
            | "source-busy"
            | "summary-source-unavailable"
            | "unknown-projection" => ErrorCode::Unavailable,
            _ => ErrorCode::Invalid,
        },
    };
    let mut api = ApiError::new(code, error.to_string());
    api.0.kind = error.code().map(str::to_string);
    api
}

fn signed_in(identity: &Identity) -> Result<(), ApiError> {
    if identity.anonymous() {
        return Err(ApiError::new(
            ErrorCode::Unauthenticated,
            "Sign in to use this.",
        ));
    }
    Ok(())
}

fn cell(c: &Cell) -> Json_ {
    match c {
        Cell::Null => Json_::Null,
        Cell::Int(i) => json!(i),
        Cell::Text(t) => json!(t),
    }
}

/// Run a report as the caller, cut to what the caller may read, and page it to its end. The
/// answer names the run and the revision it is pinned to.
/// Implements: H-057
pub fn run_report(app: &App, identity: &Identity, body: &Json_) -> Result<Json_, ApiError> {
    signed_in(identity)?;
    let report = body
        .get("report")
        .and_then(Json_::as_str)
        .ok_or_else(|| ApiError::new(ErrorCode::Invalid, "report: the id of a report"))?;
    let db = app.projections.of(&identity.tenant)?;
    let db = lock(&db);
    let store = app.store.as_ref();
    let (run, progress) = db
        .run_report(store, report, &identity.principal, app.now().0)
        .map_err(refusal)?;
    if let RunProgress::Abandoned { reason } = progress {
        let code = if reason == "too-many-groups" {
            ErrorCode::Invalid
        } else {
            ErrorCode::Unavailable
        };
        let mut error = ApiError::new(code, format!("the run was abandoned: {reason}"));
        error.0.kind = Some(reason);
        return Err(error);
    }
    let pin = db.run_pin(run).map_err(refusal)?;
    Ok(json!({ "run": run, "pin-revision": pin.revision.0 }))
}

/// The stored result of a run, for the principal it was cut for while that principal may read
/// the report.
/// Implements: H-058
pub fn fetch_report(app: &App, identity: &Identity, body: &Json_) -> Result<Json_, ApiError> {
    signed_in(identity)?;
    let run = body
        .get("run")
        .and_then(Json_::as_i64)
        .ok_or_else(|| ApiError::new(ErrorCode::Invalid, "run: the number of a run"))?;
    let db = app.projections.of(&identity.tenant)?;
    let db = lock(&db);
    let result = db
        .fetch_result(app.store.as_ref(), run, &identity.principal, app.now().0)
        .map_err(refusal)?;
    let def = db.report(&result.report).map_err(refusal)?;
    let rows: Vec<Json_> = result
        .rows
        .iter()
        .map(|r| {
            json!({
                "group": r.group.iter().map(cell).collect::<Vec<_>>(),
                "measures": r.measures.iter().map(cell).collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok(json!({
        "rows": rows,
        "csv": csv(&def, &result),
        "pin-revision": result.pin.revision.0,
        "expires-at": result.expires_at,
    }))
}

/// Where the tenant's feed is against its store, for a caller who may read the tenant's settings.
/// Implements: H-059
pub fn feed_status(app: &App, identity: &Identity) -> Result<Json_, ApiError> {
    signed_in(identity)?;
    let tenant = header(app, identity)?;
    let wanted = BTreeSet::from([Grant::Capability(SETTING_READ.to_string())]);
    if !holds_any(&tenant, &identity.principal, &wanted) {
        return Err(ApiError::new(
            ErrorCode::Forbidden,
            format!("This needs the permission {SETTING_READ}."),
        ));
    }
    let db = app.projections.of(&identity.tenant)?;
    let status = lock(&db).feed_status(app.store.as_ref()).map_err(refusal)?;
    Ok(json!({
        "epoch": status.epoch,
        "revision": status.revision,
        "head": status.head,
        "pending": status.pending,
    }))
}

/// `POST /internal/reports/run`.
pub async fn run_route(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        run_report(app, identity, &body)
    })
    .await
}

/// `POST /internal/reports/fetch`.
pub async fn fetch_route(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        fetch_report(app, identity, &body)
    })
    .await
}

/// `POST /internal/feed/status`.
pub async fn feed_status_route(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, feed_status).await
}
