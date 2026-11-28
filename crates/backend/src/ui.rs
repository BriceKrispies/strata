//! The interface definition of the site's tenant, for the BFF (D-8250, INT-3253, INT-3254).
//!
//! The definition is computed from the tenant schema as it is now (`strata_substrate::ui`): the
//! manifest at `POST /internal/ui`, and one part by its hash at `POST /internal/ui/part`
//! (`{ "hash": "<hex>" }`). The tenant is the site the BFF resolved from the host name, and the
//! definition is narrowed to the caller the forwarded session names (D1 of
//! `docs/design/site-as-data.md` 1.2): an anonymous visitor or a member without a role is never
//! listed, or served, a screen, form, action or shape it may not have. A part is served only when
//! its hash is in that caller's own manifest, whichever definition once held it.

use crate::app::{ApiError, Shared};
use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use serde_json::{json, Value as Json_};
use strata_kernel::automation::automation_named;
use strata_kernel::Principal;
use strata_protocol::api::ErrorCode;
use strata_substrate::ui::{definition_for, Definition, Viewer};

/// An automation is not a viewer of the interface (`docs/design/site-as-data.md` section 4); no
/// session names one today, and none is served if one ever does.
fn refuse_automation(principal: &Principal) -> Result<(), ApiError> {
    match principal {
        Principal::User(id) if automation_named(id).is_some() => Err(ApiError::new(
            ErrorCode::Forbidden,
            "An automation is not served the interface definition.",
        )),
        _ => Ok(()),
    }
}

/// The definition of the tenant of the site the request names, as the caller may see it: an agent
/// acting for a person is served what both may have.
async fn of_caller(app: &Shared, headers: &HeaderMap) -> Result<Definition, ApiError> {
    let Json(definition) = crate::http::as_caller(app, headers, |app, identity| {
        refuse_automation(&identity.principal)?;
        let tenant = crate::ops::header(app, identity)?;
        Ok(definition_for(&Viewer {
            tenant: &tenant,
            principal: &identity.principal,
            signed_in: !identity.anonymous(),
            agent: identity.agent.as_ref().map(|call| &call.agent),
        }))
    })
    .await?;
    Ok(definition)
}

/// read-tenant-ui-manifest: the manifest of the definition of the site's tenant, narrowed to the
/// caller.
///
/// Implements: CT-1900
pub async fn manifest(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    let definition = of_caller(&app, &headers).await?;
    Ok(Json(json!(definition.manifest)))
}

/// read-tenant-ui-part: one part of the definition of the site's tenant, by its hash; not found
/// when the caller's own narrowed definition holds no part with that hash (INT-3254).
///
/// Implements: CT-1901
pub async fn part(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    let hash = body
        .get("hash")
        .and_then(Json_::as_str)
        .filter(|hash| hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()))
        .map(str::to_string)
        .ok_or_else(|| {
            ApiError::new(
                ErrorCode::Invalid,
                "A part is named by a hash of 64 hex digits.",
            )
        })?;
    let definition = of_caller(&app, &headers).await?;
    definition.part(&hash).cloned().map(Json).ok_or_else(|| {
        ApiError::new(
            ErrorCode::NotFound,
            "The interface definition of this site holds no part with that hash.",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_kernel::PrincipalId;

    #[test]
    fn an_automation_is_refused_and_a_person_is_not() {
        let automation = Principal::User(PrincipalId::new("automation:nightly").unwrap());
        assert!(refuse_automation(&automation).is_err());
        let person = Principal::User(PrincipalId::new("user:ines").unwrap());
        assert!(refuse_automation(&person).is_ok());
        assert!(refuse_automation(&Principal::Anonymous).is_ok());
    }
}
