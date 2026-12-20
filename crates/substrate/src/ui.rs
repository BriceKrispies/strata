//! The interface definition of a tenant as it is served: parts named by their hashes, and a
//! manifest named by the hash of its list of parts (D-8250, INT-3253).
//!
//! The kernel holds the interface elements in the tenant schema (`strata_kernel::ui`). This module
//! groups them into the parts a client fetches:
//!
//! - one part for each screen: the screen, with the forms, actions and live bindings on it;
//! - one part holding every error message, when the tenant has any.
//!
//! A part is a JSON document named by the lower-case hex SHA-256 of its canonical encoding
//! ([`strata_kernel::canon::hash_of`]). The manifest lists every part, in the order of the ids of
//! the screens and then the error messages, each with its hash and, for a screen, the facts a
//! router and a page frame need before they fetch the part: its route, its view, its title, its
//! layout, who may open it and its query parameters. The manifest is named by the hash of that
//! list, so a change to one screen changes one part and the manifest, and a change elsewhere in
//! the schema that no screen reads (a policy, a record type no section or form reads) changes
//! neither: a client compares one hash to know whether
//! what it holds is current (WG-5332), and a part it holds stays valid for as long as its hash is
//! listed (WG-5307). The schema version the manifest was computed at is carried beside the hash,
//! not inside it.
//!
//! A screen part also carries the shape of what it binds: for each section of its view, the object
//! type and, for each field, its id, type and whether it is required (and its display type, when
//! one is declared); for each form and action, the operation and its inputs. Each shape has a
//! fingerprint, the SHA-256 of its canonical JSON, so a change to a field's type changes the
//! shape, the fingerprint and the part's hash, and a client that formats values by type redraws.
//!
//! Pure: the same schema gives the same definition, byte for byte.
//!
//! What a visitor is served is [`definition_for`], narrowed to that viewer before anything is
//! hashed (D1 of `docs/design/site-as-data.md` 1.2): screens whose `auth` the viewer does not meet,
//! forms and actions whose operation the viewer may not invoke, and section shapes of object types
//! the viewer may not read are left out, and so is a screen that keeps none of what it had. What is
//! kept never names what is not: an action opening a dropped form, a navigation to a dropped
//! screen, an error message for dropped forms or unreadable checks, and the object type behind a
//! reference the viewer may not read are all left out.

use serde::{Deserialize, Serialize};
#[cfg(test)]
use serde_json::json;
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet};
use strata_kernel::{
    ObjectTypeId, Principal, PrincipalId, QueryId, TenantSchema, TenantState, ViewId,
};

/// The kind of a part that holds one screen.
pub const SCREEN_PART: &str = "screen";
/// The kind of the part that holds the error messages.
pub const ERRORS_PART: &str = "errors";
/// The id of the part that holds the error messages.
pub const ERRORS_ID: &str = "errors";

/// One entry of the manifest: a part, its hash and, for a screen, what is needed to route to it
/// and to title it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    /// `screen` or `errors`.
    pub kind: String,
    /// The id of the screen, or `errors`.
    pub id: String,
    /// The hash of the part.
    pub hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    /// The view of the tenant schema the screen shows (the `view` of its view model).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    /// The title the screen states; `${path}` parts are read from the view model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// How the interpreter lays the screen out (`ui-screen-kind`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// Who may open it (`ui-auth`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<Vec<String>>,
}

/// The manifest of a definition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// The hash of `parts` (INT-3253).
    pub hash: String,
    /// The schema version the manifest was computed at; not part of the hash.
    pub schema_version: u64,
    pub parts: Vec<ManifestEntry>,
}

/// The definition of a tenant: its manifest and every part, by hash.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Definition {
    pub manifest: Manifest,
    pub parts: BTreeMap<String, Json>,
}

impl Definition {
    /// The part with this hash, when the definition holds one.
    pub fn part(&self, hash: &str) -> Option<&Json> {
        self.parts.get(hash)
    }
}

impl Manifest {
    /// The screen whose view is `view`, if the definition has one.
    pub fn screen_of_view(&self, view: &str) -> Option<&ManifestEntry> {
        let r = crate::nm_bridge::call(|| {
            nms_app::nm_export_ui__Manifest__screen_of_view(
                crate::nm_bridge::to(self),
                crate::nm_bridge::to(view),
            )
        });
        let mut places =
            crate::nm_bridge::Places::new(vec![std::any::TypeId::of::<ManifestEntry>()], false);
        places.add(self);
        crate::nm_bridge::resolve::<Option<ManifestEntry>, _, _>(&mut places, &r)
    }
}

/// The viewer a definition is narrowed for: the tenant as it is now, the principal, whether the
/// request carried a live session, and the agent acting for the principal, if any (an agent is
/// served what both it and the person may have).
pub struct Viewer<'a> {
    pub tenant: &'a TenantState,
    pub principal: &'a Principal,
    pub signed_in: bool,
    pub agent: Option<&'a PrincipalId>,
}

impl Viewer<'_> {
    /// Whether some policy could let the viewer read records of `object`.
    pub fn may_read(&self, object: &ObjectTypeId) -> bool {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nms_app::nm_export_ui__Viewer__may_read(
                crate::nm_bridge::to(self),
                crate::nm_bridge::to(object),
            )
        }))
    }

    /// Whether the viewer may read what `query` reads.
    pub fn may_query(&self, query: &QueryId) -> bool {
        crate::nm_bridge::of(&crate::nm_bridge::call(|| {
            nms_app::nm_export_ui__Viewer__may_query(
                crate::nm_bridge::to(self),
                crate::nm_bridge::to(query),
            )
        }))
    }
}

/// The whole definition of a tenant, from its schema, for checks and tests. What a visitor is
/// served is [`definition_for`].
pub fn definition(schema: &TenantSchema) -> Definition {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nms_app::nm_export_ui__definition(crate::nm_bridge::to(schema))
    }))
}

/// The definition of a tenant narrowed to one viewer, so a part or shape the viewer may not have
/// is never listed in its manifest.
pub fn definition_for(viewer: &Viewer<'_>) -> Definition {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nms_app::nm_export_ui__definition_for(crate::nm_bridge::to(viewer))
    }))
}

/// Whether a viewer may read the view a tenant screen shows: `None` when no screen shows `view`,
/// otherwise the names of the sections the viewer may read, or `Some(None)` when the viewer is
/// served no screen of it. A view read through its address is narrowed the way its screen is.
pub fn screen_view_access(viewer: &Viewer<'_>, view: &ViewId) -> Option<Option<BTreeSet<String>>> {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nms_app::nm_export_ui__screen_view_access(
            crate::nm_bridge::to(viewer),
            crate::nm_bridge::to(view),
        )
    }))
}

/// A page title as a screen states it: the text, with each `${a.b.c}` replaced by the text or
/// number at that dotted path of the view model (nothing when there is none). An unclosed `${` is
/// kept as text.
pub fn title_text(template: &str, model: &Json) -> String {
    crate::nm_bridge::of(&crate::nm_bridge::call(|| {
        nms_app::nm_export_ui__title_text(
            crate::nm_bridge::to(template),
            crate::nm_bridge::to(model),
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_reads_its_paths_from_the_model() {
        let model = json!({ "data": { "ticket": { "fields": { "title": "Leak", "n": 3 } } } });
        assert_eq!(
            title_text(
                "Ticket ${data.ticket.fields.title} (${data.ticket.fields.n})",
                &model
            ),
            "Ticket Leak (3)"
        );
        assert_eq!(title_text("Tickets", &model), "Tickets");
        assert_eq!(title_text("${data.none}", &model), "");
        assert_eq!(title_text("open ${", &model), "open ${");
    }
}
