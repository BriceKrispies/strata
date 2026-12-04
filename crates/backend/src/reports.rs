//! The Reports screen of the desk (Demo 1, D-8707): every maintained summary of the tenant beside the
//! aggregate it maintains, computed from the records (its twin `<aggregate>_live`, when the query
//! declares one); the answer of either through the ordinary aggregate path, a refusal included; the
//! recount of a summary from every record; and the plan each would take.
//!
//! Nothing here decides what a reader may count: `run` is `crate::aggregates::run`, and the kernel
//! serves a summary only to its audience. The state of a summary and its recount, which reads every
//! record of the type with no bound, are for the readers it is served to (`summary::may_see`).

use crate::app::{ApiError, App};
use crate::auth::Identity;
use crate::ops::header;
use serde::Deserialize;
use serde_json::{json, Value as Json};
use std::time::Instant;
use strata_kernel::summary;
use strata_kernel::{AggregateId, AggregateRequest, QueryId, StateNeed};
use strata_protocol::api::{AggregateRunRequest, ErrorCode};

/// The records one recount page reads.
const RECOUNT_PAGE: u32 = 5_000;

/// The groups of a recount shown at most.
const SHOWN_GROUPS: usize = 50;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub query: String,
    pub aggregate: String,
}

fn twin_of(def: &strata_kernel::QueryDef, aggregate: &str) -> Option<String> {
    let live = format!("{aggregate}_live");
    def.aggregates
        .as_deref()
        .unwrap_or_default()
        .iter()
        .any(|a| a.id.as_str() == live)
        .then_some(live)
}

/// The maintained summaries of the tenant, with their state and their twins.
pub fn overview(app: &App, identity: &Identity) -> Result<Json, ApiError> {
    let tenant = header(app, identity)?;
    let declared = summary::declared(&tenant.schema);
    let needs: Vec<StateNeed> = declared.keys().cloned().map(StateNeed::Summary).collect();
    let loaded = app.store.load(&identity.tenant, &needs)?;
    let held = loaded.tenant.and_then(|t| t.summaries.clone());
    let principal = &identity.principal;
    let rows: Vec<Json> = declared
        .values()
        .map(|d| {
            let key = d.key();
            let sees = summary::may_see(&tenant, &key, principal).is_ok();
            // A reader outside the audience learns the declaration and nothing of its state.
            let state = held
                .as_ref()
                .and_then(|s| s.get(&key))
                .filter(|_| sees);
            json!({
                "key": key,
                "query": d.query.id.as_str(),
                "object": d.query.object.as_str(),
                "aggregate": d.agg.id.as_str(),
                "kind": d.agg.kind.as_str(),
                "measure": d.agg.field.as_ref().map(|f| f.as_str()),
                "group_by": d.agg.group_by.as_ref().map(|f| f.as_str()),
                "group_by_second": d.agg.group_by_second.as_ref().map(|f| f.as_str()),
                "bucket": d.agg.bucket.as_ref().map(|b| format!("{:?}", b.unit).to_lowercase()),
                "audience": d.decl.audience.iter().map(|r| r.as_str()).collect::<Vec<_>>(),
                "eligible": summary::eligibility(&tenant.schema, d).err().map_or(Json::Null, Json::from),
                "live": twin_of(d.query, d.agg.id.as_str()),
                "sees": sees,
                "ready": state.map(|s| s.ready),
                "held": sees.then_some(state.is_some()),
                "groups": state.map(|s| s.groups.len()),
                "version": state.map(|s| s.version.0),
            })
        })
        .collect();
    Ok(json!({
        "tenant": identity.tenant.as_str(),
        "revision": tenant.revision.0,
        "schema_version": tenant.schema.version.0,
        "may_recount": rows.iter().any(|r| r["sees"] == true),
        "summaries": rows,
    }))
}

/// Run one aggregate through the ordinary path, and say how long it took and how it was answered.
/// A refusal is an answer here: its code, message and the rule it names.
pub fn run(app: &App, identity: &Identity, named: &Named) -> Result<Json, ApiError> {
    let started = Instant::now();
    let request = AggregateRunRequest {
        tenant: None,
        query: named.query.clone(),
        aggregate: named.aggregate.clone(),
        filter: Default::default(),
    };
    let answered = crate::aggregates::run(app, identity, &request);
    let millis = started.elapsed().as_secs_f64() * 1000.0;
    let plan = plan(app, identity, named)?;
    Ok(match answered {
        Ok(result) => json!({ "ok": true, "result": result, "millis": millis, "plan": plan }),
        Err(ApiError(reply, _)) => {
            let rule = reply.failed.first().map(|c| c.rule.clone());
            json!({
                "ok": false,
                "error": { "code": reply.code, "message": reply.message, "rule": rule },
                "millis": millis,
                "plan": plan,
            })
        }
    })
}

fn ids(named: &Named) -> Result<(QueryId, AggregateId), ApiError> {
    let missing = |what: &str| ApiError::new(ErrorCode::NotFound, format!("no {what}"));
    Ok((
        QueryId::new(named.query.as_str()).map_err(|_| missing("query"))?,
        AggregateId::new(named.aggregate.as_str()).map_err(|_| missing("aggregate"))?,
    ))
}

/// The plan of an aggregate for the caller: how the kernel answers it (from the summary or the
/// records), then, for a reader the summary is served to, the planner's own statement of the
/// query's plan from explain-query ([`planner`]).
fn plan(app: &App, identity: &Identity, named: &Named) -> Result<Vec<String>, ApiError> {
    let (query, aggregate) = ids(named)?;
    let key = summary::key(query.as_str(), aggregate.as_str());
    let state = app
        .store
        .load(&identity.tenant, &[StateNeed::Summary(key.clone())])?;
    let request = AggregateRequest {
        query: query.clone(),
        aggregate,
        params: Default::default(),
        filter: Default::default(),
    };
    let mut lines = summary::plan(&state, &request, &identity.context(app));
    lines.extend(planner(app, identity, &state, &key, &query)?);
    Ok(lines)
}

/// explain-query's chosen plan and every sound plan with its estimate (D-8703), with the statistics
/// the store keeps. Shown only to a reader the summary is served to, who may read every record of
/// the type, and never the field statistics themselves, which stay with the operator (SCL-011).
pub fn planner(
    app: &App,
    identity: &Identity,
    state: &strata_kernel::State,
    key: &str,
    query: &QueryId,
) -> Result<Vec<String>, ApiError> {
    let Some(tenant) = state.tenant.as_deref() else {
        return Ok(Vec::new());
    };
    if summary::may_see(tenant, key, &identity.principal).is_err() {
        return Ok(Vec::new());
    }
    let Some(def) = tenant.schema.queries.get(query) else {
        return Ok(Vec::new());
    };
    let Some(kept) = app.store.field_stats(&identity.tenant, &def.object)? else {
        return Ok(vec![format!(
            "planner: the store keeps no statistics of {}",
            def.object
        )]);
    };
    let explained = strata_kernel::query_plan::explain_query(
        state,
        query,
        &strata_kernel::Principal::System,
        Some(&kept),
    )
    .map_err(|error| ApiError::domain(error, false))?;
    let mut lines = vec![format!(
        "planner: {} (estimate {} of {} records)",
        explained.chosen.plan, explained.chosen.estimate, kept.records
    )];
    lines.extend(
        explained
            .sound
            .iter()
            .map(|p| format!("sound plan: {} (estimate {})", p.plan, p.estimate)),
    );
    Ok(lines)
}

/// Recount a summary from every record of its type and compare it with the summary held. Only a
/// reader the summary is served to may: they may read every record the recount reads.
pub fn recount(app: &App, identity: &Identity, named: &Named) -> Result<Json, ApiError> {
    let (query, aggregate) = ids(named)?;
    let key = summary::key(query.as_str(), aggregate.as_str());
    let tenant = header(app, identity)?;
    summary::may_see(&tenant, &key, &identity.principal)
        .map_err(|why| ApiError::new(ErrorCode::Forbidden, why))?;
    let found =
        strata_storage_api::summaries::recount(&*app.store, &identity.tenant, &key, RECOUNT_PAGE)?
            .ok_or_else(|| {
                ApiError::new(
                    ErrorCode::NotFound,
                    format!("{key} is not a maintained summary"),
                )
            })?;
    let differences = found.differences();
    let groups: Vec<Json> = found
        .recount
        .groups
        .iter()
        .take(SHOWN_GROUPS)
        .map(|(id, recounted)| {
            let held = found.held.as_ref().and_then(|h| h.groups.get(id));
            json!({
                "key": recounted.key,
                "recount": { "count": recounted.count, "valued": recounted.valued, "sum": recounted.sum },
                "summary": held.map(|g| json!({ "count": g.count, "valued": g.valued, "sum": g.sum })),
                "same": held == Some(recounted),
            })
        })
        .collect();
    Ok(json!({
        "key": key,
        "equal": found.equal(),
        "ready": found.held.as_ref().is_some_and(|h| h.ready),
        "examined": found.examined,
        "revision": found.revision.0,
        "millis": found.millis,
        "groups": found.recount.groups.len(),
        "differences": differences.len(),
        "independent": found.mismatches.len(),
        "shown": groups,
    }))
}
