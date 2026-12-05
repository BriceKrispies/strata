//! Per-tenant query budgets (D-8712, SCL-042): scan, time and plan cost per minute, as quotas of
//! the tenant's plan.
//!
//! A read is charged before any record is read, from the schema alone: the records its plans may
//! examine (scan) and their cost ([`CostModel`]). A read whose charge would take the tenant past
//! a quota of the current minute is refused with `throttled`, naming the quota spent and the time
//! the next read is permitted (the start of the next minute), and nothing is charged. A read whose
//! charge alone is past a quota is refused as `invalid` with no retry time, since no minute admits
//! it. The time a read took is added when it ends, so a minute's last read may take it past its
//! time quota; once a minute's time is spent, reads wait for the next.
//!
//! The charge depends only on the schema and the request, never on what the store holds, so a
//! refusal tells a reader nothing about records it may not read. The minute windows are counted
//! in the memory of the process, as the request quotas of a minute are ([`crate::quota`]).
//!
//! The cost of a plan comes from a [`CostModel`]. [`BoundCost`] charges the candidate and scan
//! bounds of the plans the kernel has today; the planner's statistics-based model replaces it
//! through the same seam.

use crate::app::ApiError;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
use strata_kernel::query_plan::{plan_query, QueryPlan, MAX_PLAN_CANDIDATES};
use strata_kernel::{limits, QueryDef, ReadRequest, TenantId, TenantSchema, Timestamp, ViewDef};
use strata_protocol::api::ErrorCode;

/// The length of a budget window.
pub const WINDOW_MS: i64 = 60_000;

/// The most tenants whose window is held at once; past it, windows of earlier minutes are dropped.
const MAX_TENANTS: usize = 20_000;

/// What a tenant may spend on reads in one minute. `None` in a field is no limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// Records the plans of its reads may examine.
    pub scan: Option<u64>,
    /// Milliseconds its reads may take.
    pub time_ms: Option<u64>,
    /// The cost of the plans of its reads.
    pub cost: Option<u64>,
}

/// The query budget of a plan (D-508): the allowance of the tenant's plan.
pub fn plan_budget(plan: &str) -> Budget {
    match plan {
        "enterprise" => Budget {
            scan: None,
            time_ms: None,
            cost: None,
        },
        "business" => Budget {
            scan: Some(STANDARD_SCAN * 10),
            time_ms: Some(300_000),
            cost: Some(STANDARD_COST * 10),
        },
        _ => Budget {
            scan: Some(STANDARD_SCAN),
            time_ms: Some(60_000),
            cost: Some(STANDARD_COST),
        },
    }
}

/// The scan allowance of a minute on the standard plan. A read is charged the bound of its plans
/// (a scan 10,000 records, whatever the tenant holds), so the allowance is set for the reads of a
/// busy publication charged at their bounds, about 5,000 scan reads a minute; what a minute's
/// reads really cost the process is held by the time allowance, which is charged as measured.
pub const STANDARD_SCAN: u64 = 50_000_000;

/// The cost allowance of a minute on the standard plan: a scan is charged twice its records.
pub const STANDARD_COST: u64 = 2 * STANDARD_SCAN;

/// What a read is charged before it runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Charge {
    pub scan: u64,
    pub cost: u64,
}

impl std::ops::Add for Charge {
    type Output = Charge;
    fn add(self, other: Charge) -> Charge {
        Charge {
            scan: self.scan + other.scan,
            cost: self.cost + other.cost,
        }
    }
}

/// The cost of serving a named query, from the schema alone.
pub trait CostModel: Send + Sync {
    fn charge(&self, schema: &TenantSchema, query: &QueryDef) -> Charge;
}

/// The bounds of the plans: a window examines at most a page, an index plan at most
/// [`MAX_PLAN_CANDIDATES`] candidates, a scan at most [`limits::MAX_SCAN_RECORDS`] records. The
/// cost of a plan is the records it may examine, a scan's counted twice for its sort in memory.
pub struct BoundCost;

impl CostModel for BoundCost {
    fn charge(&self, schema: &TenantSchema, query: &QueryDef) -> Charge {
        let scan = match plan_query(schema, query) {
            QueryPlan::Window => u64::from(limits::MAX_PAGE_SIZE),
            QueryPlan::Index(_) => u64::from(MAX_PLAN_CANDIDATES),
            QueryPlan::Scan(_) => u64::from(limits::MAX_SCAN_RECORDS),
        };
        let weight = if plan_query(schema, query).is_scan() {
            2
        } else {
            1
        };
        Charge {
            scan,
            cost: scan * weight,
        }
    }
}

/// The charge of one read request.
pub fn request_charge(
    schema: &TenantSchema,
    request: &ReadRequest,
    model: &dyn CostModel,
) -> Charge {
    match request {
        ReadRequest::Named { query, .. } => schema
            .queries
            .get(query)
            .map(|def| model.charge(schema, def))
            .unwrap_or_default(),
        ReadRequest::Records { ids, .. } => Charge {
            scan: ids.len() as u64,
            cost: ids.len() as u64,
        },
    }
}

/// The charge of a view: every query its sections, marks and joins read.
pub fn view_charge(schema: &TenantSchema, view: &ViewDef, model: &dyn CostModel) -> Charge {
    let mut total = Charge::default();
    for section in view.sections.values() {
        let lookups = section
            .marks
            .iter()
            .flatten()
            .map(|(_, mark)| &mark.query)
            .chain(section.joins.iter().flatten().map(|(_, join)| &join.query));
        for query in std::iter::once(&section.query).chain(lookups) {
            if let Some(def) = schema.queries.get(query) {
                total = total + model.charge(schema, def);
            }
        }
    }
    total
}

/// The quota a refused read found spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spent {
    Scan,
    Time,
    Cost,
}

impl Spent {
    pub fn name(self) -> &'static str {
        match self {
            Spent::Scan => "scan",
            Spent::Time => "time",
            Spent::Cost => "plan cost",
        }
    }
}

/// A read refused for its budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub spent: Spent,
    /// The next read is permitted from this time: the start of the next window. `None` when the
    /// read's charge alone is past the quota, so no window admits it.
    pub retry_at: Option<Timestamp>,
}

impl Refusal {
    pub fn into_api(self, now: Timestamp) -> ApiError {
        let Some(retry_at) = self.retry_at else {
            return ApiError::new(
                ErrorCode::Invalid,
                format!(
                    "The read costs more than the tenant's whole {} budget for a minute, so it is \
                     refused in every minute; read less in one request.",
                    self.spent.name()
                ),
            );
        };
        let seconds = ((retry_at.0 - now.0).max(0) + 999) / 1000;
        ApiError::new(
            ErrorCode::Throttled,
            format!(
                "The tenant has spent its {} budget of reads for this minute. The next read is \
                 permitted at {} ms since the epoch, in {seconds} s.",
                self.spent.name(),
                retry_at.0
            ),
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Window {
    start: i64,
    scan: u64,
    time_ms: u64,
    cost: u64,
}

/// The windows of the tenants of this process.
#[derive(Default)]
pub struct Meter {
    windows: Mutex<BTreeMap<TenantId, Window>>,
}

fn window_start(now: Timestamp) -> i64 {
    now.0 - now.0.rem_euclid(WINDOW_MS)
}

impl Meter {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<TenantId, Window>> {
        self.windows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn current(
        windows: &mut BTreeMap<TenantId, Window>,
        tenant: &TenantId,
        now: Timestamp,
    ) -> Window {
        let start = window_start(now);
        if windows.len() >= MAX_TENANTS && !windows.contains_key(tenant) {
            windows.retain(|_, held| held.start == start);
        }
        let held = windows.entry(tenant.clone()).or_default();
        if held.start != start {
            *held = Window {
                start,
                ..Window::default()
            };
        }
        *held
    }

    /// Charge a read, or refuse it with nothing charged. A charge that brings a quota to exactly
    /// its limit is admitted; one more is refused until the next window, and a charge past the
    /// limit by itself is refused with no retry time.
    pub fn admit(
        &self,
        tenant: &TenantId,
        budget: &Budget,
        charge: Charge,
        now: Timestamp,
    ) -> Result<(), Refusal> {
        let mut windows = self.lock();
        let held = Self::current(&mut windows, tenant, now);
        let refuse = |spent| Refusal {
            spent,
            retry_at: Some(Timestamp(held.start + WINDOW_MS)),
        };
        let never = |spent| Refusal {
            spent,
            retry_at: None,
        };
        if budget.scan.is_some_and(|limit| charge.scan > limit) {
            return Err(never(Spent::Scan));
        }
        if budget.cost.is_some_and(|limit| charge.cost > limit) {
            return Err(never(Spent::Cost));
        }
        if budget.time_ms.is_some_and(|limit| held.time_ms >= limit) {
            return Err(refuse(Spent::Time));
        }
        if budget
            .scan
            .is_some_and(|limit| held.scan + charge.scan > limit)
        {
            return Err(refuse(Spent::Scan));
        }
        if budget
            .cost
            .is_some_and(|limit| held.cost + charge.cost > limit)
        {
            return Err(refuse(Spent::Cost));
        }
        let entry = windows.entry(tenant.clone()).or_default();
        entry.scan += charge.scan;
        entry.cost += charge.cost;
        Ok(())
    }

    /// Add the time a read took to the window of `now`.
    pub fn spend_time(&self, tenant: &TenantId, elapsed_ms: u64, now: Timestamp) {
        let mut windows = self.lock();
        Self::current(&mut windows, tenant, now);
        if let Some(entry) = windows.get_mut(tenant) {
            entry.time_ms += elapsed_ms;
        }
    }
}

/// An admitted read: the time it takes is spent when it is dropped.
pub struct Spending<'a> {
    meter: &'a Meter,
    tenant: TenantId,
    started: std::time::Instant,
    clock: Box<dyn Fn() -> Timestamp + 'a>,
}

impl Drop for Spending<'_> {
    fn drop(&mut self) {
        let elapsed = self.started.elapsed().as_millis() as u64;
        self.meter.spend_time(&self.tenant, elapsed, (self.clock)());
    }
}

/// Admit a read of `tenant` charged `charge` at the tenant's budget, or refuse it as `throttled`.
pub fn admit<'a>(
    app: &'a crate::app::App,
    tenant: &TenantId,
    charge: Charge,
) -> Result<Spending<'a>, ApiError> {
    let plan = crate::quota::plan_of(app, tenant)?;
    let now = app.now();
    app.query_budget
        .admit(tenant, &plan_budget(&plan), charge, now)
        .map_err(|refusal| refusal.into_api(now))?;
    Ok(Spending {
        meter: &app.query_budget,
        tenant: tenant.clone(),
        started: std::time::Instant::now(),
        clock: Box::new(move || app.now()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_kernel::testkit::*;

    /// Non-vacuity: a charge within the budget is admitted and counted.
    #[test]
    fn a_charge_within_the_budget_is_admitted() {
        let meter = Meter::default();
        let budget = plan_budget("standard");
        let charge = Charge { scan: 1, cost: 1 };
        assert!(meter
            .admit(&tenant_id("alpha"), &budget, charge, Timestamp(5))
            .is_ok());
    }
}
