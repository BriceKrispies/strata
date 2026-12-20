//! Audience classes (D-15, CPY-005, CPY-006, AGG-033, D-5065): which readers are indistinguishable
//! for a result, derived from the policies of a tenant.
//!
//! # What a class is
//!
//! The audience class of a reader for a result is a function of the schema, of what is read (a
//! named query, a view or an aggregate) and of the reader's roles. Two readers have the same class
//! only when the kernel can show that everything either of them may read of the result is the same
//! for both. The class says nothing about what the result holds; it says who may be given the same
//! copy of it.
//!
//! What a reader may read of a result is decided by exactly these things, and the derivation looks
//! at nothing else:
//!
//! 1. the Read policies of every object type whose records the result carries: the policies of the
//!    roles the reader holds that name Read on the object type or on every object type, and their
//!    conditions;
//! 2. the role permissions that grant Read on those object types, and the built-in owner, which
//!    reads everything the policies of its tenant allow;
//! 3. the read rule of every field the result can carry: for a named query or a view every field of
//!    every object type it carries, for an aggregate the field it reads, the field it groups by
//!    and every field its query declares (a request filter can name no other);
//! 4. the filter of the query, which is evaluated for the reader;
//! 5. the roles the reader holds through a scope on a carried object type (D-8403), which each
//!    decide on the records where their predicate holds.
//!
//! The class of a reader is then:
//!
//! - [`AudienceClass::System`] for the system, which reads everything;
//! - [`AudienceClass::Roles`] with the reader's roles that matter to the result, when no condition
//!   that applies to the reader mentions the reader or the clock: the roles that hold a Read
//!   permission on a carried object type, the roles of a Read policy of one, the roles a condition
//!   tests with `has_role`, and the owner. A reader's other roles are left out, because nothing in
//!   the result depends on them, so two readers who differ only in such a role share one class;
//! - [`AudienceClass::Individual`], the reader alone, in every other case: the reader holds a role
//!   through a scope on a carried object type; a condition that applies
//!   to the reader (a policy of a role the reader holds, a field read rule, the query filter)
//!   mentions `principal`, which includes comparing a record's author with the reader, or `now`,
//!   which makes the answer depend on the moment; and anything the derivation cannot resolve (a
//!   query, view or aggregate or an object type or field that the schema does not have).
//!
//! The derivation is conservative by construction: a finer class is always sound, a coarser one
//! never is, so every doubt makes a reader individual. An individual class is never shared and
//! nothing is stored for it ([`AudienceClass::key`] is `None`).
//!
//! It is a pure function: it reads no record, no clock and no state apart from its arguments.
//! Roles come from [`roles_of`], which already includes the roles of the reader's teams and the
//! run-as roles of an automation principal.

use crate::schema::TenantSchema;
use crate::state::{Principal, TenantState};
use crate::types::{AggregateId, QueryId, RoleId, ViewId};
use std::collections::BTreeSet;

/// The reader's class for one result; see the module documentation.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AudienceClass {
    /// The system principal, which reads everything.
    System,
    /// Every reader whose roles that matter to the result are these: they may read the same of it.
    Roles(BTreeSet<RoleId>),
    /// The result depends on who or when the reader is, or the kernel cannot show otherwise. The
    /// class holds the reader and is shared with nobody.
    Individual(Principal),
}

impl AudienceClass {
    /// Whether a result may be shared between the readers of the class and stored for them.
    pub fn is_shareable(&self) -> bool {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nmk_app::nm_export_audience__AudienceClass__is_shareable(crate::nm_bridge::to(self))
        }))
    }

    /// The class as the part of a copy key that names it, or `None` for a class that is not
    /// shared: nothing is stored under it. Two classes have the same key exactly when they are
    /// equal.
    pub fn key(&self) -> Option<String> {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nmk_app::nm_export_audience__AudienceClass__key(crate::nm_bridge::to(self))
        }))
    }
}

/// What a reader reads.
#[derive(Clone, Copy, Debug)]
pub enum Reading<'a> {
    /// The rows of a named query.
    Query(&'a QueryId),
    /// A view: every section's rows, the records it includes and its aggregates.
    View(&'a ViewId),
    /// One aggregate of a named query.
    Aggregate {
        query: &'a QueryId,
        aggregate: &'a AggregateId,
    },
}

/// The audience class of `principal`, who holds `roles`, for `reading` under `schema`.
///
/// `roles` is what [`roles_of`] gives for the principal in the tenant; [`class_of`] takes it from
/// the tenant.
pub fn audience_class(
    schema: &TenantSchema,
    reading: Reading<'_>,
    principal: &Principal,
    roles: &BTreeSet<RoleId>,
) -> AudienceClass {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_audience__audience_class(
            crate::nm_bridge::to(schema),
            crate::nm_bridge::to(&reading),
            crate::nm_bridge::to(principal),
            crate::nm_bridge::to(roles),
        )
    }))
}

/// The audience class of `principal` in `tenant` for `reading`.
pub fn class_of(
    tenant: &TenantState,
    reading: Reading<'_>,
    principal: &Principal,
) -> AudienceClass {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nmk_app::nm_export_audience__class_of(
            crate::nm_bridge::to(tenant),
            crate::nm_bridge::to(&reading),
            crate::nm_bridge::to(principal),
        )
    }))
}
