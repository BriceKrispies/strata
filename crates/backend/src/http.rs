//! The internal HTTP API: routes, the service-token gate and request logging.

use crate::app::{ApiError, App, Shared, LOG};
use crate::auth::{self, has_service_token, Caller, Identity};
use crate::service::{self, clients, keys, scim, tokens};
use crate::signin::{
    link, oidc, passkey, recover, recovery_codes, saml, second, stepup, totp, SignInOutcome,
};
use crate::{lab, ops, provision, ws};
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{Extension, Path, Request, State};
use axum::http::HeaderMap;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use serde_json::{json, Value as Json_};
use std::time::Instant;
use strata_protocol::api::{
    AggregateRunRequest, Empty, ErrorCode, IdRequest, MembersRequest, Mutation, SessionReply,
    ViewRequest, HEADER_CORRELATION, HEADER_OPERATOR, HEADER_SESSION,
};
use strata_protocol::ws::MAX_FRAME;

/// Run blocking work as the identified caller and wrap the result as JSON.
pub(crate) async fn as_caller<T, F>(
    app: &Shared,
    headers: &HeaderMap,
    work: F,
) -> Result<Json<T>, ApiError>
where
    T: Serialize + Send + 'static,
    F: FnOnce(&App, &Identity) -> Result<T, ApiError> + Send + 'static,
{
    let caller = auth::caller(headers)?;
    let correlation = caller.correlation.clone();
    let tenant = caller.site.as_str().to_string();
    app.blocking_for(&tenant, move |app| {
        let identity = auth::identify(app, &caller)?;
        work(app, &identity)
    })
    .await?
    .map(Json)
    .map_err(|error| error.with_correlation(&correlation))
}

/// Run blocking work as the identified caller, with what the caller asserted as well.
pub(crate) async fn as_caller_at<T, F>(
    app: &Shared,
    headers: &HeaderMap,
    work: F,
) -> Result<Json<T>, ApiError>
where
    T: Serialize + Send + 'static,
    F: FnOnce(&App, &Caller, &Identity) -> Result<T, ApiError> + Send + 'static,
{
    as_caller_at_hashing(app, headers, false, work).await
}

/// [`as_caller_at`] for work that may verify a secret with Argon2 (`hashes`): the request is
/// counted against the per-source sign-in rate and holds a place to hash for the work.
async fn as_caller_at_hashing<T, F>(
    app: &Shared,
    headers: &HeaderMap,
    hashes: bool,
    work: F,
) -> Result<Json<T>, ApiError>
where
    T: Serialize + Send + 'static,
    F: FnOnce(&App, &Caller, &Identity) -> Result<T, ApiError> + Send + 'static,
{
    let caller = auth::caller(headers)?;
    let place = if hashes {
        Some(hashing_place(app, &caller).await?)
    } else {
        None
    };
    as_caller_holding(app, caller, place, work).await
}

/// Run blocking work as the caller is identified, holding `place` (when given) for the work.
async fn as_caller_holding<T, F>(
    app: &Shared,
    caller: Caller,
    place: Option<crate::limits::HashingPlace>,
    work: F,
) -> Result<Json<T>, ApiError>
where
    T: Serialize + Send + 'static,
    F: FnOnce(&App, &Caller, &Identity) -> Result<T, ApiError> + Send + 'static,
{
    let correlation = caller.correlation.clone();
    let tenant = caller.site.as_str().to_string();
    app.blocking_for(&tenant, move |app| {
        let _place = place;
        let identity = auth::identify(app, &caller)?;
        work(app, &caller, &identity)
    })
    .await?
    .map(Json)
    .map_err(|error| error.with_correlation(&correlation))
}

/// The per-source rate for a client's credential call, then a place to hash only when the client's
/// secret is still an Argon2 hash (WG-6320). A digest is checked with no place, so routine
/// introspection by a service account never waits on the Argon2 pool. `None` is a call that
/// names no client: nothing is counted and nothing is held.
async fn credential_place(
    app: &Shared,
    caller: &Caller,
    client_id: Option<&str>,
) -> Result<Option<crate::limits::HashingPlace>, ApiError> {
    let refuse = |error: ApiError| error.with_correlation(&caller.correlation);
    let Some(client_id) = client_id else {
        return Ok(None);
    };
    app.admission
        .login_attempt(caller.visitor_source(), strata_protocol::log::now_ms())
        .map_err(refuse)?;
    let tenant = caller.site.as_str().to_string();
    let site = caller.site.clone();
    let id = client_id.to_string();
    let argon2 = app
        .blocking_for(&tenant, move |app| {
            clients::secret_needs_argon2(app, &site, &id)
        })
        .await
        .map_err(refuse)?
        .map_err(refuse)?;
    if !argon2 {
        return Ok(None);
    }
    app.admission
        .hashing(&tenant)
        .await
        .map(Some)
        .map_err(refuse)
}

/// Implements: CT-050
async fn health(State(app): State<Shared>) -> Result<Json<Json_>, ApiError> {
    // Liveness only: it opens no tenant file. The integrity check is in the platform
    // diagnostics, behind the service credential.
    app.blocking(|app| app.store.liveness()).await??;
    // The publisher moves committed events to the sockets; if its task has stopped, nothing is
    // published, so the backend is not well. Before it is started there is nothing to report.
    let publisher = app.hub.outbox.get().map(|outbox| outbox.status());
    let publisher_ok = publisher
        .as_ref()
        .is_none_or(|status| status["running"] == true);
    Ok(Json(json!({
        "ok": publisher_ok,
        "service": "backend",
        "kernel_version": strata_kernel::KERNEL_VERSION,
        "publisher": publisher,
    })))
}

async fn session(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<SessionReply>, ApiError> {
    as_caller(&app, &headers, |app, identity| {
        let tenant = ops::header(app, identity)?;
        Ok(SessionReply {
            session: auth::session_view(&tenant, identity),
            state: identity.state,
        })
    })
    .await
}

/// The per-source sign-in rate, then a place to hash for the caller's tenant. The refusal carries
/// the caller's correlation id.
async fn hashing_place(
    app: &Shared,
    caller: &Caller,
) -> Result<crate::limits::HashingPlace, ApiError> {
    let refuse = |error: ApiError| error.with_correlation(&caller.correlation);
    app.admission
        .login_attempt(caller.visitor_source(), strata_protocol::log::now_ms())
        .map_err(refuse)?;
    app.admission
        .hashing(caller.site.as_str())
        .await
        .map_err(refuse)
}

/// Sign in with the named method. The request is the method's own: the backend does not look
/// inside it.
async fn sign_in(
    app: Shared,
    headers: HeaderMap,
    method: String,
    request: Json_,
) -> Result<impl IntoResponse, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    // The per-source limit comes first and costs nothing. Only the password method hashes, so
    // only it takes a place to hash; the methods that call an identity provider hold no place
    // while they wait on the network. The limits on failed attempts in `signin::sign_in` sit
    // behind both.
    let place = if method == "password" {
        Some(hashing_place(&app, &caller).await?)
    } else {
        app.admission
            .login_attempt(caller.visitor_source(), strata_protocol::log::now_ms())
            .map_err(|error| error.with_correlation(&correlation))?;
        None
    };
    let tenant = caller.site.as_str().to_string();
    app.blocking_for(&tenant, move |app| {
        let _place = place;
        auth::login(app, &caller, &method, &request)
    })
    .await?
    .map(Json)
    .map_err(|error| error.with_correlation(&correlation))
}

async fn login(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<impl IntoResponse, ApiError> {
    sign_in(app, headers, "password".into(), request).await
}

async fn login_with(
    State(app): State<Shared>,
    headers: HeaderMap,
    Path(method): Path<String>,
    Json(request): Json<Json_>,
) -> Result<impl IntoResponse, ApiError> {
    sign_in(app, headers, method, request).await
}

/// A challenge for signing in with a passkey at the address the caller is at.
async fn passkey_challenge(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| passkey::sign_in_challenge(app, &caller))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

/// Ask for an emailed sign-in link. The answer is the same whether or not the address has an
/// account.
async fn link_request(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| link::request(app, &caller, &body))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

/// The providers the sign-in page offers at the address it is served at.
async fn oidc_providers(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| oidc::providers(app, &caller))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

/// Begin a sign-in at an identity provider. Anyone may; to link a provider to the caller's own
/// account the caller is signed in.
async fn oidc_start(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        oidc::start(app, caller, identity, &body)
    })
    .await
}

/// The SAML providers the sign-in page offers at the address it is served at.
async fn saml_providers(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| saml::providers(app, &caller))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

/// Begin a sign-in at a SAML provider. Anyone may; to link a provider to the caller's own account
/// the caller is signed in.
async fn saml_start(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        saml::start(app, caller, identity, &body)
    })
    .await
}

/// This service's SAML metadata for a provider. Anyone may ask.
async fn saml_metadata(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| saml::metadata(app, &caller, &body))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

async fn passkey_register_start(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, |app, caller, identity| {
        passkey::register_start(app, caller, identity)
    })
    .await
}

async fn passkey_register_finish(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        passkey::register_finish(app, caller, identity, &request)
    })
    .await
}

/// The caller's own passkeys.
async fn passkeys(State(app): State<Shared>, headers: HeaderMap) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, |app, caller, identity| {
        passkey::list(app, caller, identity)
    })
    .await
}

async fn passkey_remove(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<IdRequest>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        passkey::remove(app, caller, identity, &request.id)
    })
    .await
}

/// The caller's own live sessions.
async fn sessions(State(app): State<Shared>, headers: HeaderMap) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, |app, identity| {
        Ok(json!({ "sessions": auth::list_sessions(app, identity)? }))
    })
    .await
}

async fn session_revoke(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<IdRequest>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        auth::revoke_own_session(app, identity, &request.id)?;
        Ok(json!({}))
    })
    .await
}

/// End every other session of the caller. A sensitive operation (IDN-019).
async fn sessions_revoke_others(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, |app, caller, identity| {
        if identity.session.is_some() {
            stepup::require_fresh(app, caller, identity)?;
        }
        Ok(json!({ "revoked": auth::revoke_other_sessions(app, identity)? }))
    })
    .await
}

/// Give the second factor of a waiting sign-in, and have the session.
async fn second_factor(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<SignInOutcome>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| second::verify(app, &caller, &request))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

/// The caller's own factors: what is set up, for the desk.
async fn factors(State(app): State<Shared>, headers: HeaderMap) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, |app, caller, identity| {
        second::summary(app, caller, identity)
    })
    .await
}

async fn totp_start(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, |app, caller, identity| {
        totp::enrol_start(app, caller, identity)
    })
    .await
}

async fn totp_confirm(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        totp::enrol_finish(app, caller, identity, &request)
    })
    .await
}

async fn totp_remove(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, |app, caller, identity| {
        totp::remove(app, caller, identity)
    })
    .await
}

async fn recovery_codes_new(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, |app, caller, identity| {
        recovery_codes::regenerate(app, caller, identity)
    })
    .await
}

/// Give a fresh factor to the session, before a sensitive operation.
async fn step_up(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    // A password factor is checked with Argon2.
    let hashes = request.get("password").is_some();
    as_caller_at_hashing(&app, &headers, hashes, move |app, caller, identity| {
        stepup::confirm(app, caller, identity, &request)
    })
    .await
}

async fn recovery_request(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| recover::request(app, &caller, &request))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

async fn recovery_complete(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| recover::complete(app, &caller, &request))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

async fn recovery_cancel(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| recover::cancel(app, &caller, &request))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

async fn logout(State(app): State<Shared>, headers: HeaderMap) -> Result<Json<Empty>, ApiError> {
    let caller = auth::caller(&headers)?;
    app.blocking(move |app| match &caller.token {
        Some(token) => auth::end_session(app, token, &caller.correlation),
        None => Ok(()),
    })
    .await??;
    Ok(Json(Empty {}))
}

async fn view(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<ViewRequest>,
) -> Result<impl IntoResponse, ApiError> {
    // Published content needs no session (IDN-301): when sessions cannot be looked up, a reader
    // is served as a reader with none, and what that reader may not see is refused with the
    // outage named (IDN-300).
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    app.blocking(move |app| {
        let (identity, outage) = match auth::identify(app, &caller) {
            Err(error) if auth::is_identity_outage(&error) => {
                let anonymous = Caller {
                    token: None,
                    ..caller.clone()
                };
                (auth::identify(app, &anonymous)?, true)
            }
            other => (other?, false),
        };
        match ops::view(app, &identity, &request) {
            Err(error) if outage && matches!(error.0.code, ErrorCode::Unauthenticated) => {
                Err(auth::identity_outage())
            }
            other => other,
        }
    })
    .await?
    .map(Json)
    .map_err(|error| error.with_correlation(&correlation))
}

/// Run one aggregate of a named query as the caller: the public audience class when there is no
/// session (contract aggregate-run).
async fn aggregate(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<AggregateRunRequest>,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        crate::aggregates::run(app, identity, &request)
    })
    .await
}

/// Search the tenant as the caller: what the caller may read, whatever the audience (contract
/// search).
async fn search(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<strata_protocol::api::SearchRunRequest>,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        crate::search::run(app, identity, &request)
    })
    .await
}

async fn mutate(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(mutation): Json<Mutation>,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        ops::mutate(app, identity, &mutation)
    })
    .await
}

async fn members(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<MembersRequest>,
) -> Result<impl IntoResponse, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        // Giving someone a role, the owner's included, is a sensitive operation (IDN-019); so is
        // offering roles in an invitation and withdrawing the offer (contracts invite-person and
        // revoke-invitation).
        if matches!(
            request,
            MembersRequest::AssignRole { .. }
                | MembersRequest::AssignScopedRole { .. }
                | MembersRequest::AddTeamMember { .. }
                | MembersRequest::Invite { .. }
                | MembersRequest::RevokeInvitation { .. }
        ) && identity.session.is_some()
        {
            stepup::require_fresh(app, caller, identity)?;
        }
        ops::members(app, identity, &request)
    })
    .await
}

/// Erase one principal from the tenant, with a receipt (contract erase-subject).
///
/// Implements: CT-213
async fn erasure_erase(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        crate::erasure::erase(app, caller, identity, &request)
    })
    .await
}

/// The erasure receipts of the tenant, readable by an owner (contract list-erasure-receipts).
///
/// Implements: CT-1495
async fn erasure_receipts(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        crate::erasure::receipts(app, identity, &request)
    })
    .await
}

/// Operations for people who may change the schema: the Impact Lab and diagnostics.
fn require_schema_manager(app: &App, identity: &Identity) -> Result<(), ApiError> {
    let tenant = ops::header(app, identity)?;
    if auth::session_view(&tenant, identity).may_manage_schema {
        Ok(())
    } else if identity.anonymous() {
        Err(ApiError::new(
            ErrorCode::Unauthenticated,
            "Sign in to use this.",
        ))
    } else {
        Err(ApiError::new(
            ErrorCode::Forbidden,
            "Only someone who can change the schema may use this.",
        ))
    }
}

async fn diagnostics(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, |app, identity| {
        require_schema_manager(app, identity)?;
        ops::diagnostics(app, &identity.tenant)
    })
    .await
}

/// Every tenant's diagnostics and the audit entries, for the platform operator. The service
/// credential is shared with the gateway, so it is not an operator identity: the caller must
/// present the operator credential (`STRATA_OPERATOR_TOKEN`) in `x-strata-operator`. With none
/// configured the answer is "not found", except in development, where the service credential
/// stands for the operator. Each call, refused or served, is an audit entry.
async fn platform_diagnostics(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    let correlation = headers
        .get(HEADER_CORRELATION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    let presented = headers
        .get(HEADER_OPERATOR)
        .and_then(|value| value.to_str().ok());
    match (&app.operator_token, presented) {
        (Some(expected), Some(given)) if auth::same_secret(given, expected) => {}
        (Some(_), _) => {
            app.audit(
                "platform.diagnostics_refused",
                correlation,
                json!({ "scope": "every tenant" }),
            );
            return Err(ApiError::new(
                ErrorCode::Unauthenticated,
                "operator credential required",
            ));
        }
        (None, _) if app.cfg.dev => {}
        (None, _) => return Err(ApiError::new(ErrorCode::NotFound, "not available")),
    }
    app.audit(
        "platform.diagnostics_read",
        correlation,
        json!({ "scope": "every tenant" }),
    );
    app.blocking(ops::platform_diagnostics).await?.map(Json)
}

/// What explain-query asks: the tenant and its named query.
#[derive(serde::Deserialize)]
struct ExplainRequest {
    tenant: String,
    query: String,
}

/// explain-query (D-8703, SCL-011): for the platform operator only, as the platform diagnostics
/// are. Field statistics and plans are a copy of what tenants hold, so no session, tenant role or
/// the shared service credential alone reaches them; each call, refused or served, is an audit
/// entry.
async fn platform_explain_query(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<ExplainRequest>,
) -> Result<Json<Json_>, ApiError> {
    let correlation = headers
        .get(HEADER_CORRELATION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string();
    let presented = headers
        .get(HEADER_OPERATOR)
        .and_then(|value| value.to_str().ok());
    let scope = json!({ "tenant": request.tenant, "query": request.query });
    // A tenant session is never the operator, whatever else the request carries.
    let session = headers.contains_key(HEADER_SESSION);
    match (&app.operator_token, presented) {
        _ if session => {
            app.audit("platform.explain_refused", &correlation, scope);
            return Err(ApiError::new(
                ErrorCode::Forbidden,
                "explain-query is for the platform operator",
            ));
        }
        (Some(expected), Some(given)) if auth::same_secret(given, expected) => {}
        (Some(_), _) => {
            app.audit("platform.explain_refused", &correlation, scope);
            return Err(ApiError::new(
                ErrorCode::Unauthenticated,
                "operator credential required",
            ));
        }
        (None, _) if app.cfg.dev => {}
        (None, _) => return Err(ApiError::new(ErrorCode::NotFound, "not available")),
    }
    app.audit("platform.explain_read", &correlation, scope);
    app.blocking(move |app| ops::platform_explain_query(app, &request.tenant, &request.query))
        .await?
        .map(Json)
}

/// Create a tenant while the process runs: install its bundle and give its owner a first login.
/// It is for the operator's tools on the backend's own network (the BFF has no route to it), and
/// asks, as the platform diagnostics do, for the operator credential besides the service one: a
/// tenant session is never the operator, and with no operator credential configured it is
/// answered "not found" outside development.
async fn platform_create_tenant(
    State(app): State<Shared>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<Json<Json_>, ApiError> {
    let correlation = require_operator(
        &app,
        &headers,
        "platform.create_tenant_refused",
        "creating a tenant is for the platform operator",
    )?;
    // The body is read only once the caller is known to be the operator.
    let request: provision::CreateTenant = serde_json::from_slice(&body).map_err(|error| {
        ApiError::new(
            ErrorCode::Invalid,
            format!("the request is not a tenant to create: {error}"),
        )
    })?;
    let reply = app
        .blocking(move |app| provision::create_tenant(app, request, &correlation))
        .await??;
    app.hub.committed();
    Ok(Json(reply))
}

/// The check of every platform write route: the caller presents the operator credential
/// (`STRATA_OPERATOR_TOKEN`, in `x-strata-operator`) besides the service one, which the gateway
/// also holds and so is not an operator identity. A tenant session is never the operator. With no
/// operator credential configured the route is "not found", except in development, where the
/// service credential stands for the operator. A refusal is an audit entry named `refused`.
/// Answers the request's correlation id.
pub(crate) fn require_operator(
    app: &App,
    headers: &HeaderMap,
    refused: &str,
    forbidden: &str,
) -> Result<String, ApiError> {
    let correlation = headers
        .get(HEADER_CORRELATION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string();
    let presented = headers
        .get(HEADER_OPERATOR)
        .and_then(|value| value.to_str().ok());
    let session = headers.contains_key(HEADER_SESSION);
    match (&app.operator_token, presented) {
        _ if session => {
            app.audit(refused, &correlation, json!({}));
            Err(ApiError::new(ErrorCode::Forbidden, forbidden))
        }
        (Some(expected), Some(given)) if auth::same_secret(given, expected) => Ok(correlation),
        (Some(_), _) => {
            app.audit(refused, &correlation, json!({}));
            Err(ApiError::new(
                ErrorCode::Unauthenticated,
                "operator credential required",
            ))
        }
        (None, _) if app.cfg.dev => Ok(correlation),
        (None, _) => Err(ApiError::new(ErrorCode::NotFound, "not available")),
    }
}

async fn lab_overview(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, |app, identity| {
        require_schema_manager(app, identity)?;
        lab::overview(app, identity)
    })
    .await
}

async fn lab_run(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<lab::RunRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let shared = app.clone();
    as_caller(&app, &headers, move |app, identity| {
        require_schema_manager(app, identity)?;
        lab::start(&shared, app, identity, request)
    })
    .await
}

/// Apply the change a finished projection showed, if the site is still at the revision it was
/// taken at. An owner, with a fresh authentication.
///
/// Implements: AGT-2940
async fn lab_apply(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<impl IntoResponse, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        service::require_owner(app, identity)?;
        stepup::require_fresh(app, caller, identity)?;
        crate::lab_apply::apply(app, caller, identity, &body)
    })
    .await
}

async fn lab_result(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<IdRequest>,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        require_schema_manager(app, identity)?;
        app.lab
            .result(&request.id, identity)
            .ok_or_else(|| ApiError::new(ErrorCode::NotFound, "No such run. Results are held in this backend process only: a restart loses them, and a site keeps its last 12 runs."))
    })
    .await
}

async fn lab_replay(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, |app, identity| {
        require_schema_manager(app, identity)?;
        lab::replay(app, identity)
    })
    .await
}

/// The maintained summaries of the tenant (Demo 1): for a signed-in member.
async fn reports_overview(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, |app, identity| {
        require_member(identity)?;
        crate::reports::overview(app, identity)
    })
    .await
}

/// One aggregate of the report, through the ordinary aggregate path.
async fn reports_run(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<crate::reports::Named>,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        require_member(identity)?;
        crate::reports::run(app, identity, &request)
    })
    .await
}

/// The recount of a summary reads every record of its type: for the readers it is served to.
async fn reports_recount(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<crate::reports::Named>,
) -> Result<impl IntoResponse, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        require_member(identity)?;
        crate::reports::recount(app, identity, &request)
    })
    .await
}

fn require_member(identity: &Identity) -> Result<(), ApiError> {
    if identity.anonymous() {
        Err(ApiError::new(
            ErrorCode::Unauthenticated,
            "Sign in to use this.",
        ))
    } else {
        Ok(())
    }
}

/// Runs `lake` on the machine, so it exists only in development: a production backend never starts
/// a build tool.
async fn lab_verify(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    if !app.cfg.dev {
        return Err(ApiError::new(ErrorCode::NotFound, "not available"));
    }
    let shared = app.clone();
    as_caller(&app, &headers, move |app, identity| {
        require_schema_manager(app, identity)?;
        lab::verify(&shared, app, identity)
    })
    .await
}

/// Run blocking work for a request that is not a person's: nothing is looked up about who sent
/// it, and the work checks the credentials the request itself carries.
async fn as_public<T, F>(app: &Shared, headers: &HeaderMap, work: F) -> Result<Json<T>, ApiError>
where
    T: Serialize + Send + 'static,
    F: FnOnce(&App, &Caller) -> Result<T, ApiError> + Send + 'static,
{
    let caller = auth::caller(headers)?;
    let correlation = caller.correlation.clone();
    let tenant = caller.site.as_str().to_string();
    app.blocking_for(&tenant, move |app| work(app, &caller))
        .await?
        .map(Json)
        .map_err(|error| error.with_correlation(&correlation))
}

/// The token endpoint: client credentials, or the exchange of a delegation. The request takes the
/// per-source rate; it holds a place to hash only when the client's secret is still Argon2.
async fn token(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    let caller = auth::caller(&headers)?;
    let client_id = body
        .get("client_id")
        .and_then(Json_::as_str)
        .unwrap_or_default();
    let place = credential_place(&app, &caller, Some(client_id)).await?;
    let correlation = caller.correlation.clone();
    let tenant = caller.site.as_str().to_string();
    app.blocking_for(&tenant, move |app| {
        let _place = place;
        tokens::issue(app, &caller, &body)
    })
    .await?
    .map(Json)
    .map_err(|error| error.with_correlation(&correlation))
}

async fn token_verify(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_public(&app, &headers, move |app, caller| {
        tokens::verify_for_resource(app, caller, &body)
    })
    .await
}

async fn token_introspect(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    // With client credentials the client's secret is checked; a place to hash is taken only while
    // that secret is still an Argon2 hash (WG-6320).
    let caller = auth::caller(&headers)?;
    let place = match body.get("client_id") {
        Some(id) => credential_place(&app, &caller, Some(id.as_str().unwrap_or_default())).await?,
        None => None,
    };
    as_caller_holding(&app, caller, place, move |app, caller, identity| {
        tokens::introspect(app, caller, identity, &body)
    })
    .await
}

/// The public keys the tenant's tokens verify with.
async fn keys_published(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_public(&app, &headers, |app, caller| {
        keys::published(app, &caller.site)
    })
    .await
}

async fn keys_rotate(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, |app, caller, identity| {
        service::require_owner(app, identity)?;
        stepup::require_fresh(app, caller, identity)?;
        keys::rotate(app, &identity.tenant, &identity.correlation)
    })
    .await
}

async fn keys_compromise(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        service::require_owner(app, identity)?;
        stepup::require_fresh(app, caller, identity)?;
        let kid = service::text(&body, "kid", 64)?;
        keys::compromise(app, &identity.tenant, kid, &identity.correlation)
    })
    .await
}

async fn clients_list(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, clients::all).await
}

async fn clients_create(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        service::require_owner(app, identity)?;
        stepup::require_fresh(app, caller, identity)?;
        clients::create(app, identity, &body)
    })
    .await
}

async fn clients_rotate_secret(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        service::require_owner(app, identity)?;
        stepup::require_fresh(app, caller, identity)?;
        clients::rotate_secret(app, identity, &body)
    })
    .await
}

async fn clients_revoke(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        clients::revoke(app, identity, &body)
    })
    .await
}

async fn grants_create(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        tokens::create_grant(app, identity, &body)
    })
    .await
}

async fn grants_revoke(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        tokens::revoke_grant(app, identity, &body)
    })
    .await
}

async fn provisioning_token_create(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        service::require_owner(app, identity)?;
        stepup::require_fresh(app, caller, identity)?;
        scim::create_token(app, identity, &body)
    })
    .await
}

async fn provisioning_token_revoke(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        scim::revoke_token(app, identity, &body)
    })
    .await
}

async fn provisioning_groups(
    State(app): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, |app, identity| {
        scim::group_roles(app, identity)
    })
    .await
}

async fn provisioning_group_set(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller_at(&app, &headers, move |app, caller, identity| {
        service::require_owner(app, identity)?;
        stepup::require_fresh(app, caller, identity)?;
        scim::set_group_role(app, identity, &body)
    })
    .await
}

async fn provisioning_group_remove(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_caller(&app, &headers, move |app, identity| {
        scim::remove_group_role(app, identity, &body)
    })
    .await
}

/// A SCIM request from the gateway, as an envelope: the token it carried is the credential.
async fn scim_request(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<Json_>,
) -> Result<Json<Json_>, ApiError> {
    as_public(&app, &headers, move |app, caller| {
        scim::handle(app, caller, &body)
    })
    .await
}

async fn socket(
    State(app): State<Shared>,
    headers: HeaderMap,
    stop: Option<Extension<strata_runtime::server::Shutdown>>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    let caller = auth::caller(&headers)?;
    let correlation = caller.correlation.clone();
    let source = caller.visitor_source().map(str::to_string);
    let identity = auth::identify_async(&app, caller).await?;
    let session = identity.session.as_ref().map(|s| s.id.as_str().to_string());
    let places = app
        .admission
        .socket(session.as_deref(), source.as_deref())
        .map_err(|error| {
            app.audit(
                "socket.refused",
                &correlation,
                json!({ "tenant": identity.tenant.as_str(), "session": session, "source": source }),
            );
            error.with_correlation(&correlation)
        })?;
    // Registered with the server's drain, so that a stop waits for the socket to close.
    let stop = stop.map(|Extension(stop)| stop);
    let held = match &stop {
        Some(stop) => Some(stop.hold().ok_or_else(|| {
            ApiError::new(ErrorCode::Unavailable, "The service is stopping.")
                .with_correlation(&correlation)
        })?),
        None => None,
    };
    Ok(upgrade
        .max_message_size(MAX_FRAME)
        .on_upgrade(move |socket| async move {
            ws::serve(app, identity, places, socket, stop).await;
            drop(held);
        }))
}

/// The refusal of an input that does not fit, in the error body type. axum's extractors answer a
/// body that lacks a member or has one of the wrong type with a plain-text 4xx, which the gateway
/// cannot read as an error; it is answered here as `invalid`.
async fn as_error_body(response: Response, correlation: &str) -> Response {
    let plain = response
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|kind| kind.starts_with("text/plain"));
    let rejection = matches!(response.status().as_u16(), 400 | 415 | 422);
    if !(plain && rejection) {
        return response;
    }
    let bytes = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap_or_default();
    let why = String::from_utf8_lossy(&bytes);
    ApiError::new(
        ErrorCode::Invalid,
        format!(
            "The request body does not fit: {}.",
            why.trim_end_matches('.')
        ),
    )
    .with_correlation(correlation)
    .into_response()
}

/// Refuse anything that does not carry the service token. The backend listens on loopback, and
/// this keeps other local processes and stray browser requests out as well.
async fn gate(State(app): State<Shared>, request: Request, next: Next) -> Response {
    let started = Instant::now();
    let path = request.uri().path().to_string();
    let correlation = request
        .headers()
        .get(HEADER_CORRELATION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string();
    let open = path == "/internal/health";
    let response = if open || has_service_token(&app, request.headers()) {
        // What the operation asks of its caller comes first, before its input is read and before
        // the call is counted: a call the operation refuses spends no quota.
        match crate::precheck::admit(&app, &path, request.headers()).await {
            // The one enforcement point of the quotas of the specification (EDG-013).
            Ok(()) => match crate::quota::admit(&app, &path, request.headers()).await {
                Ok(()) => as_error_body(next.run(request).await, &correlation).await,
                Err(refused) => refused,
            },
            Err(refused) => refused.with_correlation(&correlation).into_response(),
        }
    } else {
        ApiError::new(ErrorCode::Unauthenticated, "service token required").into_response()
    };
    if !open {
        LOG.info(
            "api.request",
            &correlation,
            json!({ "path": path, "status": response.status().as_u16(), "ms": started.elapsed().as_millis() as u64 }),
        );
    }
    response
}

pub fn router(app: Shared) -> Router {
    let router = Router::new()
        .route("/internal/health", get(health))
        .route("/internal/platform/hosts", post(crate::hosts::route))
        .route(
            "/internal/sign-in/invite/accept",
            post(crate::signin::invite::route),
        )
        .route("/internal/session", post(session))
        .route("/internal/session/login", post(login))
        .route("/internal/session/sign-in/:method", post(login_with))
        .route("/internal/sign-in/link/request", post(link_request))
        .route("/internal/sign-in/oidc/providers", post(oidc_providers))
        .route("/internal/sign-in/oidc/start", post(oidc_start))
        .route("/internal/sign-in/saml/providers", post(saml_providers))
        .route("/internal/sign-in/saml/start", post(saml_start))
        .route("/internal/sign-in/saml/metadata", post(saml_metadata))
        .route("/internal/passkeys", post(passkeys))
        .route("/internal/passkeys/challenge", post(passkey_challenge))
        .route(
            "/internal/passkeys/register/start",
            post(passkey_register_start),
        )
        .route(
            "/internal/passkeys/register/finish",
            post(passkey_register_finish),
        )
        .route("/internal/passkeys/remove", post(passkey_remove))
        .route("/internal/sessions", post(sessions))
        .route("/internal/sessions/revoke", post(session_revoke))
        .route(
            "/internal/sessions/revoke-others",
            post(sessions_revoke_others),
        )
        .route("/internal/session/second-factor", post(second_factor))
        .route("/internal/session/step-up", post(step_up))
        .route("/internal/factors", post(factors))
        .route("/internal/factors/totp/start", post(totp_start))
        .route("/internal/factors/totp/confirm", post(totp_confirm))
        .route("/internal/factors/totp/remove", post(totp_remove))
        .route("/internal/factors/recovery-codes", post(recovery_codes_new))
        .route("/internal/recovery/request", post(recovery_request))
        .route("/internal/recovery/complete", post(recovery_complete))
        .route("/internal/recovery/cancel", post(recovery_cancel))
        .route("/internal/session/logout", post(logout))
        .route("/internal/products", post(crate::products::list))
        .route("/internal/products/install", post(crate::products::install))
        .route("/internal/products/upgrade", post(crate::products::upgrade))
        .route("/internal/products/remove", post(crate::products::remove))
        .route("/internal/view", post(view))
        .route("/internal/ui", post(crate::ui::manifest))
        .route("/internal/ui/part", post(crate::ui::part))
        .route("/internal/aggregate", post(aggregate))
        .route("/internal/search", post(search))
        .route("/internal/mutate", post(mutate))
        .route("/internal/admit", post(crate::precheck::route))
        .route("/internal/members", post(members))
        .route("/internal/erasure/erase", post(erasure_erase))
        .route("/internal/erasure/receipts", post(erasure_receipts))
        .route("/internal/audit/verify", post(crate::audit_log::route))
        .route(
            "/internal/subject-rights/:op",
            post(crate::subject_rights::route),
        )
        .route(
            "/internal/settings/save-definition",
            post(crate::settings::save_definition),
        )
        .route("/internal/settings/resolve", post(crate::settings::resolve))
        .route(
            "/internal/settings/definitions",
            post(crate::settings::definitions),
        )
        .route(
            "/internal/settings/resolve-all",
            post(crate::settings::resolve_all),
        )
        .route(
            "/internal/settings/set-tenant",
            post(crate::settings::set_tenant),
        )
        .route(
            "/internal/settings/set-team",
            post(crate::settings::set_team),
        )
        .route(
            "/internal/settings/set-person",
            post(crate::settings::set_person),
        )
        .route(
            "/internal/settings/resolve-for",
            post(crate::settings::resolve_for),
        )
        .route(
            "/internal/operations/invoke",
            post(crate::operations::route),
        )
        .route("/internal/holds/decide", post(crate::holds::decide_route))
        .route("/internal/holds/list", post(crate::holds::list_route))
        .route("/internal/ledger/:op", post(crate::ledger::route))
        .route(
            "/internal/platform/quota",
            post(crate::quota::platform_set_route),
        )
        .route("/internal/usage", post(crate::quota::usage_route))
        .route("/internal/flags", post(crate::quota::flags_route))
        .route("/internal/flags/set", post(crate::quota::flags_set_route))
        .route("/internal/inbox/list", post(crate::inbox::list))
        .route("/internal/inbox/count", post(crate::inbox::count))
        .route("/internal/inbox/read", post(crate::inbox::set_read))
        .route("/internal/inbox/remove", post(crate::inbox::remove))
        .route("/internal/inbox/send", post(crate::inbox::send))
        .route(
            "/internal/inbox/preferences",
            post(crate::inbox::set_preference),
        )
        .route(
            "/internal/inbox/templates",
            post(crate::inbox::define_template),
        )
        .route("/internal/segments/define", post(crate::segments::define))
        .route("/internal/segments/remove", post(crate::segments::remove))
        .route("/internal/segments/members", post(crate::segments::members))
        .route("/internal/segments/test", post(crate::segments::test))
        .route("/internal/segments/mine", post(crate::segments::mine))
        .route("/internal/segments/count", post(crate::segments::count))
        .route("/internal/segments/preview", post(crate::segments::preview))
        .route("/internal/reports/run", post(crate::projections::run_route))
        .route(
            "/internal/reports/fetch",
            post(crate::projections::fetch_route),
        )
        .route(
            "/internal/feed/status",
            post(crate::projections::feed_status_route),
        )
        .route("/internal/diagnostics", post(diagnostics))
        .route("/internal/platform/diagnostics", post(platform_diagnostics))
        .route(
            "/internal/platform/explain-query",
            post(platform_explain_query),
        )
        .route("/internal/platform/tenants", post(platform_create_tenant))
        .route(
            "/internal/platform/settings/set",
            post(crate::settings::set_platform),
        )
        .route("/internal/lab/overview", post(lab_overview))
        .route("/internal/lab/run", post(lab_run))
        .route("/internal/lab/result", post(lab_result))
        .route("/internal/lab/apply", post(lab_apply))
        .route("/internal/lab/replay", post(lab_replay))
        .route("/internal/lab/verify", post(lab_verify))
        .route("/internal/summaries/overview", post(reports_overview))
        .route("/internal/summaries/run", post(reports_run))
        .route("/internal/summaries/recount", post(reports_recount))
        .route("/internal/token", post(token))
        .route("/internal/token/verify", post(token_verify))
        .route("/internal/token/introspect", post(token_introspect))
        .route("/internal/keys", post(keys_published))
        .route("/internal/keys/rotate", post(keys_rotate))
        .route("/internal/keys/compromise", post(keys_compromise))
        .route("/internal/clients", post(clients_list))
        .route("/internal/clients/create", post(clients_create))
        .route(
            "/internal/clients/rotate-secret",
            post(clients_rotate_secret),
        )
        .route("/internal/clients/revoke", post(clients_revoke))
        .route("/internal/grants/create", post(grants_create))
        .route("/internal/grants/revoke", post(grants_revoke))
        .route(
            "/internal/provisioning/tokens/create",
            post(provisioning_token_create),
        )
        .route(
            "/internal/provisioning/tokens/revoke",
            post(provisioning_token_revoke),
        )
        .route("/internal/provisioning/groups", post(provisioning_groups))
        .route(
            "/internal/provisioning/groups/set",
            post(provisioning_group_set),
        )
        .route(
            "/internal/provisioning/groups/remove",
            post(provisioning_group_remove),
        )
        .route("/internal/scim", post(scim_request))
        .route(
            "/internal/automation/runs",
            post(crate::worker::routes::runs_route),
        )
        .route(
            "/internal/automation/steps",
            post(crate::worker::routes::steps_route),
        )
        .route(
            "/internal/automation/exceptions",
            post(crate::worker::routes::exceptions_route),
        )
        .route(
            "/internal/automation/exceptions/settle",
            post(crate::worker::routes::settle_route),
        )
        .route(
            "/internal/mail/send",
            post(crate::dispatch::routes::send_route),
        )
        .route(
            "/internal/mail/messages",
            post(crate::dispatch::routes::messages_route),
        )
        .route(
            "/internal/mail/counts",
            post(crate::dispatch::routes::counts_route),
        )
        .route(
            "/internal/mail/categories",
            post(crate::dispatch::routes::categories_route),
        )
        .route(
            "/internal/mail/suppressions",
            post(crate::dispatch::routes::suppressions_route),
        )
        .route(
            "/internal/mail/subscription",
            post(crate::dispatch::routes::subscription_route),
        )
        .route(
            "/internal/jobs/list",
            post(crate::worker::routes::jobs_list_route),
        )
        .route(
            "/internal/jobs/schedule",
            post(crate::worker::routes::jobs_schedule_route),
        )
        .route(
            "/internal/jobs/cancel",
            post(crate::worker::routes::jobs_cancel_route),
        )
        .route(
            "/internal/jobs/retry",
            post(crate::worker::routes::jobs_retry_route),
        )
        .route(
            "/internal/schedules/define",
            post(crate::worker::schedules::define_route),
        )
        .route(
            "/internal/automation/start",
            post(crate::worker::commands::start_route),
        )
        .route(
            "/internal/automation/approve",
            post(crate::worker::commands::approve_route),
        )
        .route(
            "/internal/automation/activate",
            post(crate::worker::commands::activate_route),
        )
        .route("/internal/ws", get(socket))
        .merge(crate::outbound::routes::router())
        .merge(crate::files::routes::router());
    // The development routes are compiled only with the `development` feature, and mounted only
    // when the process was started in development mode.
    #[cfg(feature = "development")]
    let router = if app.cfg.dev {
        crate::dev::mount(router)
    } else {
        router
    };
    router
        .layer(middleware::from_fn_with_state(app.clone(), gate))
        .with_state(app)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Config, ThrottleLimits};
    use crate::auth::hash_password;
    use crate::limits::Limits;
    use crate::mail::DevSink;
    use crate::service::clients::{Client, KIND};
    use crate::signin::oidc::Federation;
    use std::path::PathBuf;
    use std::sync::Arc;
    use strata_kernel::TenantId;
    use strata_storage_api::memory::MemoryStore;

    fn app_with_one_argon2_place() -> Shared {
        let cfg = Config {
            addr: "127.0.0.1:0".parse().unwrap(),
            service_token: "test-service-token-0123456789abcdef".into(),
            dev: true,
            tenants_dir: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tenants")),
            lean_dir: PathBuf::from("lean"),
            session_ttl_ms: 3_600_000,
            session_idle_ms: 3_600_000,
            throttle: ThrottleLimits::default(),
            passkey_challenge_ttl_ms: 300_000,
            link_ttl_ms: 900_000,
            mail: Arc::new(DevSink::memory()),
            federation: Arc::new(Federation::none()),
            factors: Default::default(),
            limits: Limits {
                argon2_memory_mib: 19,
                ..Limits::default()
            },
        };
        // The tests write to the fieldnotes tenant, which must exist first.
        let app = App::new(cfg, Arc::new(MemoryStore::new()));
        crate::seed::seed(&app).expect("the configured tenants install");
        app
    }

    fn stored_client(id: &str, secret_hash: String) -> Client {
        Client {
            id: id.into(),
            name: "Feed reader".into(),
            scopes: vec!["read".into()],
            secret_hash,
            secret_set_at: 0,
            created_at: 0,
            disabled_at: None,
        }
    }

    /// Verifies: TOK-255, TOK-257, H-061
    #[tokio::test]
    async fn introspection_takes_an_argon2_place_only_for_a_legacy_client_secret() {
        let app = app_with_one_argon2_place();
        let tenant = TenantId::new("fieldnotes").unwrap();
        let digest = stored_client(
            "svc:digest",
            crate::auth::client_secret_digest("scs_digest-secret"),
        );
        crate::service::put(&app, &tenant, KIND, &digest.id, &digest, true).unwrap();
        let legacy = stored_client("svc:legacy", hash_password("scs_legacy").unwrap());
        crate::service::put(&app, &tenant, KIND, &legacy.id, &legacy, true).unwrap();
        let caller = Caller {
            site: tenant.clone(),
            token: None,
            correlation: "c-test".into(),
            source: "203.0.113.7".into(),
            origin: None,
            idempotency_key: None,
            provisioning_token: None,
        };
        let free = app.admission.hashing_available();
        assert!(credential_place(&app, &caller, Some("svc:digest"))
            .await
            .unwrap()
            .is_none());
        assert_eq!(app.admission.hashing_available(), free, "no place taken");
        let place = credential_place(&app, &caller, Some("svc:legacy"))
            .await
            .unwrap();
        assert!(place.is_some(), "the legacy secret holds a place");
        assert_eq!(app.admission.hashing_available(), 0);
        drop(place);
        assert!(credential_place(&app, &caller, None)
            .await
            .unwrap()
            .is_none());
    }
}
