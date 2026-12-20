//! State invariants, evaluated on a complete tenant state.
//!
//! These are the properties an accepted transition is supposed to preserve. They are checked
//! after every step of the kernel's state-machine tests and at the end of every simulation run.
//! Each one is evaluated by the kernel's own validation code, not by a second implementation.

use crate::evidence::Class;
use serde::{Deserialize, Serialize};
use strata_kernel::{TenantState, World};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvariantResult {
    pub id: String,
    pub statement: String,
    pub holds: bool,
    /// Up to twenty counterexamples, in a deterministic order.
    pub violations: Vec<String>,
    /// How many counterexamples there are in all.
    pub violation_count: usize,
    pub class: Class,
}

/// Every invariant of one tenant's state.
pub fn check_tenant(tenant: &TenantState) -> Vec<InvariantResult> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmv_app::nm_export_invariants__check_tenant(crate::nm_bridge::to(tenant))
    }))
}

/// Every invariant of every tenant, plus the one that spans tenants.
pub fn check_world(world: &World) -> Vec<InvariantResult> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmv_app::nm_export_invariants__check_world(crate::nm_bridge::to(world))
    }))
}
