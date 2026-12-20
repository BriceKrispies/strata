//! Deciding the approval of a waiting workflow step (contract approve-workflow-step, WFL-006,
//! WFL-2680 to WFL-2683, D-7680).
//!
//! A request-approval step stops its run until a principal the step's policy names decides. The
//! policy names a role (`PolicyDef::role`): the principals who hold that role may decide, and so
//! may the owner, who holds every power. The decision is made here, purely, from the schema and
//! members of the tenant, the approval as it was requested and the time:
//!
//! 1. The approver is a signed-in person. An automation principal never decides an approval: it
//!    would be approving its own work.
//! 2. The approver holds the capability workflow-approve, which every role that may approve
//!    holds (the owner holds it by being the owner).
//! 3. The approver holds a role the policy of the step names.
//! 4. The approver is not the person whose action started the run (WFL-2681): an approval is a
//!    second person's check, as AGS-409 states for a proposal. A run that no person started has
//!    no such person.
//! 5. The deadline has not passed. After it the step takes its refused branch and nothing else.
//!
//! What happens to the run afterwards, and recording the decision once, is the automation
//! worker's: the step record keeps the decision, so a second one finds the step decided.

use crate::schema::TenantSchema;
use crate::state::{Principal, TenantState};
use crate::types::{PolicyId, PrincipalId, RoleId, Timestamp};
use std::collections::BTreeSet;

/// The capability that approving a waiting step needs, besides the role the policy names.
pub const WORKFLOW_APPROVE: &str = "workflow-approve";

/// Why a decision on an approval is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The caller is not a signed-in person (anonymous, the system or an automation principal).
    NotAPerson,
    /// The caller does not hold workflow-approve.
    MissingCapability,
    /// The caller holds none of the roles the policy of the step names.
    NotNamedByPolicy { roles: BTreeSet<RoleId> },
    /// The caller is the person whose action started the run (WFL-2681).
    SeparationOfDuties,
    /// The deadline has passed: the step takes its refused branch (WFL-2682).
    PastDeadline,
}

impl Refusal {
    /// The refusal as a sentence for the caller.
    pub fn describe(&self) -> String {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nmk_app::nm_export_approvals__Refusal__describe(crate::nm_bridge::to(self))
        }))
    }

    /// Whether the caller is refused for what they are (forbidden) and not for the state of the
    /// approval (a conflict).
    pub fn forbidden(&self) -> bool {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nmk_app::nm_export_approvals__Refusal__forbidden(crate::nm_bridge::to(self))
        }))
    }
}

/// The roles whose holders the policy names, or `None` when the schema holds no such policy.
pub fn policy_roles(schema: &TenantSchema, policy: &PolicyId) -> Option<BTreeSet<RoleId>> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_approvals__policy_roles(
            crate::nm_bridge::to(schema),
            crate::nm_bridge::to(policy),
        )
    }))
}

/// Decide whether `approver` may decide an approval that names `roles`, was started by
/// `started_by` and is due at `deadline`, at time `now`. The approver's id is returned for the
/// record of the decision.
pub fn decide(
    tenant: &TenantState,
    approver: &Principal,
    roles: &BTreeSet<RoleId>,
    started_by: Option<&PrincipalId>,
    deadline: Timestamp,
    now: Timestamp,
) -> Result<PrincipalId, Refusal> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_approvals__decide(
            crate::nm_bridge::to(tenant),
            crate::nm_bridge::to(approver),
            crate::nm_bridge::to(roles),
            crate::nm_bridge::to(&started_by),
            crate::nm_bridge::to(&deadline),
            crate::nm_bridge::to(&now),
        )
    }))
}
