//! Who is calling: service token, site, session, and the login and logout flows.
//!
//! Randomness and password hashing happen here, outside the kernel. The kernel only ever sees
//! the resulting `Principal` and the session's public id.

use crate::app::{ApiError, App, Shared};
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::http::HeaderMap;
use serde_json::{json, Map};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;
use strata_kernel::rules::{may_attempt, roles_of};
use strata_kernel::{
    canon, Action, Context, Principal, PrincipalId, Resource, SessionId, TenantId, TenantState,
};
use strata_model::telemetry;
use strata_protocol::api::{
    valid_correlation, valid_idempotency_key, ErrorCode, LoginReply, SessionView,
    HEADER_CORRELATION, HEADER_IDEMPOTENCY, HEADER_ORIGIN, HEADER_SERVICE, HEADER_SESSION,
    HEADER_SITE, HEADER_SOURCE,
};
use strata_protocol::ws::SessionState;
use strata_storage_api::{Account, SessionRecord, StoreError};

/// What the BFF asserted about a request.
#[derive(Clone, Debug)]
pub struct Caller {
    pub site: TenantId,
    pub token: Option<String>,
    pub correlation: String,
    /// The address of the browser as the BFF saw it, or `unknown` when it did not say.
    pub source: String,
    /// The origin the browser made the request from, as the BFF checked it, or `None` when the
    /// request did not come from one of the site's own pages.
    pub origin: Option<String>,
    /// The caller's key for the change this request makes, as the BFF passed it on, already checked
    /// by [`caller`]: a repeat with the same key changes the tenant once (OPS-318).
    pub idempotency_key: Option<String>,
    /// The id of the provisioning token an identity provider presented, once its request has been
    /// checked: the changes the request makes are attributed to the provider and this token
    /// (OBS-3127).
    pub provisioning_token: Option<String>,
}

impl Caller {
    /// The visitor's address as the BFF established it, for the limits on what one source may
    /// open or attempt; `None` when the BFF stated none, and such calls are limited together as
    /// one shared source.
    pub fn visitor_source(&self) -> Option<&str> {
        (self.source != "unknown").then_some(self.source.as_str())
    }
}

/// Who a request acts as, after the session has been checked.
#[derive(Clone, Debug)]
pub struct Identity {
    pub tenant: TenantId,
    pub principal: Principal,
    pub session: Option<SessionRecord>,
    /// Why there is no session, when a token was presented but did not hold.
    pub state: SessionState,
    pub correlation: String,
    /// The address the signed-in account has verified, from the store: never from a request.
    pub verified_address: Option<String>,
    /// The caller's idempotency key. [`Identity::context`] hands it to the store for a signed-in
    /// caller only.
    pub idempotency_key: Option<String>,
    /// The agent acting for the person of `principal`, when the request came with the access token
    /// of an agent (TOK-003): [`crate::service::tokens::agent_call`] makes it from the token. The
    /// kernel holds every call of an agent to its ceiling and its policy (D-8401).
    pub agent: Option<strata_kernel::AgentCall>,
}

impl Identity {
    /// This identity as an agent acting for it.
    pub fn acting_through(mut self, agent: strata_kernel::AgentCall) -> Self {
        self.agent = Some(agent);
        self
    }

    pub fn anonymous(&self) -> bool {
        self.session.is_none()
    }

    pub fn context(&self, app: &App) -> Context {
        Context {
            tenant: self.tenant.clone(),
            principal: self.principal.clone(),
            session: self.session.as_ref().map(|s| s.id.clone()),
            now: app.now(),
            correlation: self.correlation.clone(),
            verified_address: self.verified_address.clone(),
            // Only a signed-in caller's key reaches the store: every anonymous caller is the same
            // principal, so a key of theirs would be shared.
            idempotency_key: self.idempotency_key.clone().filter(|_| !self.anonymous()),
            language: None,
            hop: None,
            agent: self.agent.clone(),
        }
    }
}

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty())
}

/// Compare two secrets without stopping at the first difference.
pub use strata_runtime::routes::same_secret;

pub fn has_service_token(app: &App, headers: &HeaderMap) -> bool {
    header(headers, HEADER_SERVICE).is_some_and(|given| same_secret(given, &app.cfg.service_token))
}

/// Implements: H-003
pub fn random_hex(bytes: usize) -> Result<String, ApiError> {
    let mut buffer = vec![0u8; bytes];
    strata_runtime::entropy::fill(&mut buffer)
        .map_err(|e| ApiError::new(ErrorCode::Unavailable, format!("no randomness: {e}")))?;
    Ok(buffer.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn caller(headers: &HeaderMap) -> Result<Caller, ApiError> {
    let correlation = header(headers, HEADER_CORRELATION)
        .filter(|id| valid_correlation(id))
        .map(str::to_string)
        .unwrap_or_else(|| format!("b-{}", random_hex(6).unwrap_or_default()));
    let site = header(headers, HEADER_SITE)
        .and_then(|site| TenantId::new(site).ok())
        .ok_or_else(|| {
            ApiError::new(ErrorCode::Invalid, "missing site").with_correlation(&correlation)
        })?;
    // The one place the key's format is checked: every route that changes state takes the key from
    // the caller, and a key that cannot be used is refused rather than ignored.
    let idempotency_key = match headers.get(HEADER_IDEMPOTENCY) {
        None => None,
        Some(value) => Some(
            value
                .to_str()
                .ok()
                .filter(|key| valid_idempotency_key(key))
                .map(str::to_string)
                .ok_or_else(|| {
                    ApiError::new(
                        ErrorCode::Invalid,
                        "An idempotency key is 1 to 128 visible ASCII characters.",
                    )
                    .with_correlation(&correlation)
                })?,
        ),
    };
    Ok(Caller {
        idempotency_key,
        site,
        token: header(headers, HEADER_SESSION).map(str::to_string),
        source: header(headers, HEADER_SOURCE)
            .filter(|source| valid_source(source))
            .unwrap_or("unknown")
            .to_string(),
        origin: header(headers, HEADER_ORIGIN)
            .filter(|origin| origin.len() <= 255)
            .map(str::to_string),
        correlation,
        provisioning_token: None,
    })
}

/// A source address as the BFF writes it: an IPv4 or IPv6 address, nothing else.
fn valid_source(source: &str) -> bool {
    source.len() <= 45
        && source
            .chars()
            .all(|c| c.is_ascii_hexdigit() || matches!(c, '.' | ':'))
}

pub fn token_hash(token: &str) -> String {
    canon::hash_bytes(token.as_bytes())
}

/// Whether a stored session is usable at `now`.
pub fn session_state(app: &App, session: &SessionRecord, now: i64) -> SessionState {
    session_state_at(app.cfg.session_idle_ms, session, now)
}

/// [`session_state`] given the idle lifetime, so that it can be traced against the generated
/// machine `session-authority-flow-impl` without an `App` (`tests/spec_agreement.rs`).
pub fn session_state_at(idle_ms: i64, session: &SessionRecord, now: i64) -> SessionState {
    if session.revoked_at.is_some() {
        SessionState::Revoked
    } else if now >= session.expires_at.0 || now - session.last_seen_at.0 >= idle_ms {
        SessionState::Expired
    } else {
        SessionState::Active
    }
}

/// Marks a session revoked at `now`; false when it was revoked already (its time is kept).
pub fn mark_revoked(session: &mut SessionRecord, now: strata_kernel::Timestamp) -> bool {
    if session.revoked_at.is_some() {
        return false;
    }
    session.revoked_at = Some(now);
    true
}

/// The refusal of a request that needs a session while sessions cannot be looked up. It names the
/// identity outage, so that the person is told why and not that something went wrong (IDN-300).
///
/// Implements: IDN-300
pub fn identity_outage() -> ApiError {
    let mut error = ApiError::new(
        ErrorCode::Unavailable,
        "Signing in and signed-in requests are not available right now: the identity service cannot be reached. Published pages are still served.",
    );
    error.0.kind = Some("identity_outage".into());
    error
}

/// Whether an error is the identity outage.
pub fn is_identity_outage(error: &ApiError) -> bool {
    error.0.kind.as_deref() == Some("identity_outage")
}

/// Resolve a caller to an identity. Blocking: reads the store.
///
/// A token that does not hold (unknown, ended, or issued for another tenant than the site being
/// served) yields the anonymous identity, never an error and never another tenant's identity.
pub fn identify(app: &App, caller: &Caller) -> Result<Identity, ApiError> {
    let anonymous = |state| Identity {
        tenant: caller.site.clone(),
        principal: Principal::Anonymous,
        session: None,
        state,
        correlation: caller.correlation.clone(),
        verified_address: None,
        idempotency_key: caller.idempotency_key.clone(),
        agent: None,
    };
    let Some(token) = &caller.token else {
        return Ok(anonymous(SessionState::Anonymous));
    };
    // A session that cannot be looked up cannot be checked, so it is not guessed at (IDN-300).
    if app.identity_outage.load(Ordering::Relaxed) {
        return Err(identity_outage());
    }
    let found = match app.store.session_by_token(&token_hash(token)) {
        Ok(found) => found,
        Err(StoreError::Unavailable(_)) => return Err(identity_outage()),
        Err(other) => return Err(other.into()),
    };
    let Some(mut session) = found else {
        return Ok(anonymous(SessionState::Expired));
    };
    let now = app.now().0;
    if session.tenant != caller.site {
        // A token is only ever sent to the site that issued it, so this is a token that was
        // taken somewhere and replayed: an audit entry, not just a log line.
        app.audit(
            "session.wrong_site",
            &caller.correlation,
            json!({
                "session": session.id.as_str(),
                "session_tenant": session.tenant.as_str(),
                "site": caller.site.as_str(),
            }),
        );
        return Ok(anonymous(SessionState::Anonymous));
    }
    match session_state(app, &session, now) {
        SessionState::Active => {}
        ended => return Ok(anonymous(ended)),
    }
    // Sliding idle timeout, written at most once a minute.
    if now - session.last_seen_at.0 > 60_000 {
        session.last_seen_at = app.now();
        app.store.session_seen(&session.id, session.last_seen_at)?;
    }
    let verified_address = app
        .store
        .verified_address(&session.tenant, &session.principal)?;
    Ok(Identity {
        tenant: session.tenant.clone(),
        principal: Principal::User(session.principal.clone()),
        session: Some(session),
        state: SessionState::Active,
        correlation: caller.correlation.clone(),
        verified_address,
        idempotency_key: caller.idempotency_key.clone(),
        agent: None,
    })
}

/// What the browser may know about an identity.
pub fn session_view(tenant: &TenantState, identity: &Identity) -> SessionView {
    let roles = roles_of(tenant, &identity.principal);
    let mut may = BTreeMap::new();
    for object in tenant.schema.objects.keys() {
        let resource = Resource::Object(object.clone());
        let actions: Vec<String> = [Action::Read, Action::Create, Action::Update, Action::Delete]
            .into_iter()
            .filter(|action| may_attempt(tenant, &identity.principal, *action, &resource))
            .map(|action| format!("{action:?}").to_lowercase())
            .collect();
        may.insert(object.as_str().to_string(), actions);
    }
    let session = identity.session.as_ref();
    SessionView {
        authenticated: session.is_some(),
        tenant: tenant.id.as_str().to_string(),
        tenant_name: tenant.name.clone(),
        theme: strata_substrate::theme::tenant_theme(tenant).map(str::to_string),
        session_id: session.map(|s| s.id.as_str().to_string()),
        principal: session.map(|s| s.principal.as_str().to_string()),
        display_name: session.map(|s| s.display_name.clone()),
        roles: roles.iter().map(|role| role.as_str().to_string()).collect(),
        csrf_token: session.map(|s| s.csrf_token.clone()),
        expires_at: session.map(|s| s.expires_at.0),
        may,
        may_manage_schema: may_attempt(
            tenant,
            &identity.principal,
            Action::Manage,
            &Resource::Schema,
        ),
    }
}

/// The Argon2id cost of a hash: memory in KiB, iterations and lanes (WG-6321).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Argon2Cost {
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

/// The least cost the backend starts with: OWASP's minimum for Argon2id (19 MiB, two iterations,
/// one lane). It is also the default, which is the cost every hash made before this was
/// configurable has.
pub const ARGON2_FLOOR: Argon2Cost = Argon2Cost {
    memory_kib: 19 * 1024,
    iterations: 2,
    parallelism: 1,
};

/// Whether `cost` is at or above the floor and is one Argon2 can run with. A cost that is not is
/// a refusal to start.
pub fn check_argon2_cost(cost: Argon2Cost) -> Result<(), String> {
    if cost.memory_kib < ARGON2_FLOOR.memory_kib {
        return Err(format!(
            "the Argon2 memory cost is {} KiB, below the floor of {} KiB (19 MiB)",
            cost.memory_kib, ARGON2_FLOOR.memory_kib
        ));
    }
    if cost.iterations < ARGON2_FLOOR.iterations {
        return Err(format!(
            "the Argon2 iterations are {}, below the floor of {}",
            cost.iterations, ARGON2_FLOOR.iterations
        ));
    }
    if cost.parallelism < ARGON2_FLOOR.parallelism {
        return Err(format!(
            "the Argon2 parallelism is {}, below the floor of {}",
            cost.parallelism, ARGON2_FLOOR.parallelism
        ));
    }
    argon2_at(cost).map(|_| ()).map_err(|e| e.to_string())
}

/// Argon2id, version 19, at `cost`.
fn argon2_at(cost: Argon2Cost) -> Result<Argon2<'static>, argon2::Error> {
    let params = argon2::Params::new(cost.memory_kib, cost.iterations, cost.parallelism, None)?;
    Ok(Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        params,
    ))
}

/// The cost new hashes are made with: the backend's configuration, set once as it starts
/// (`STRATA_ARGON2_COST_*`). Verification reads each hash's own parameters from its PHC string.
static COST: std::sync::RwLock<Argon2Cost> = std::sync::RwLock::new(ARGON2_FLOOR);

/// Make `cost` the cost of new hashes. The backend calls this as it starts.
pub fn set_argon2_cost(cost: Argon2Cost) {
    *COST
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = cost;
}

/// The cost new hashes are made with.
pub fn argon2_cost() -> Argon2Cost {
    *COST.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Implements: H-001
pub fn hash_password(password: &str) -> Result<String, ApiError> {
    hash_password_with(argon2_cost(), password)
}

/// A hash of `password` at `cost`, with a fresh salt (H-001).
pub fn hash_password_with(cost: Argon2Cost, password: &str) -> Result<String, ApiError> {
    let mut salt = [0u8; 16];
    getrandom::getrandom(&mut salt)
        .map_err(|e| ApiError::new(ErrorCode::Unavailable, e.to_string()))?;
    let salt = SaltString::encode_b64(&salt)
        .map_err(|e| ApiError::new(ErrorCode::Internal, e.to_string()))?;
    argon2_at(cost)
        .map_err(|e| ApiError::new(ErrorCode::Internal, e.to_string()))?
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| ApiError::new(ErrorCode::Internal, e.to_string()))
}

/// The hash to store in place of `stored` after `password` opened it: `None` when `stored` already
/// has `cost`, else `password` hashed at `cost` (WG-6321).
pub(crate) fn upgraded_password_hash_with(
    cost: Argon2Cost,
    password: &str,
    stored: &str,
) -> Result<Option<String>, ApiError> {
    if hash_is_at(cost, stored) {
        Ok(None)
    } else {
        hash_password_with(cost, password).map(Some)
    }
}

/// [`upgraded_password_hash_with`] at the configured cost.
pub(crate) fn upgraded_password_hash(
    password: &str,
    stored: &str,
) -> Result<Option<String>, ApiError> {
    upgraded_password_hash_with(argon2_cost(), password, stored)
}

/// Whether a stored PHC string is Argon2id version 19 with the parameters of `cost`.
fn hash_is_at(cost: Argon2Cost, stored: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored) else {
        return false;
    };
    let Ok(params) = argon2::Params::try_from(&parsed) else {
        return false;
    };
    parsed.algorithm == argon2::ARGON2ID_IDENT
        && parsed.version == Some(19)
        && params.m_cost() == cost.memory_kib
        && params.t_cost() == cost.iterations
        && params.p_cost() == cost.parallelism
}

/// Implements: H-002
fn verify_password(password: &str, stored: &str) -> bool {
    PasswordHash::new(stored)
        .map(|hash| {
            Argon2::default()
                .verify_password(password.as_bytes(), &hash)
                .is_ok()
        })
        .unwrap_or(false)
}

/// Whether `password` opens the stored hash.
pub(crate) fn is_password(password: &str, stored: &str) -> bool {
    if PasswordHash::new(stored).is_err() {
        // An account no password opens (empty or unreadable hash) costs the same work as a wrong
        // password, so that the time does not say which accounts have no password.
        verify_password(password, decoy_hash());
        return false;
    }
    verify_password(password, stored)
}

/// A hash to verify against when the login does not exist, so that a miss costs the same as a
/// wrong password (IDN-255). It is made at the configured cost, the first time it is needed.
pub(crate) fn decoy_hash() -> &'static str {
    static DECOY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    DECOY.get_or_init(|| hash_password("decoy-password").unwrap_or_default())
}

/// The scheme prefix of a stored client secret digest.
const CLIENT_DIGEST_PREFIX: &str = "sha256$";

/// The stored form of a client secret: `sha256$` and the lower-case hex SHA-256 of the secret. A
/// client secret carries at least 256 random bits, so no guessing makes a slow hash worth its
/// cost, and checking one takes no place in the Argon2 pool (TOK-252).
///
/// Implements: H-060
pub fn client_secret_digest(secret: &str) -> String {
    format!(
        "{CLIENT_DIGEST_PREFIX}{}",
        canon::hash_bytes(secret.as_bytes())
    )
}

/// Whether a stored client secret is an Argon2 PHC string, a secret made before digests. Such a
/// secret is checked with [`is_password`] through the Argon2 pool and rewritten on success.
pub fn is_argon2_secret(stored: &str) -> bool {
    !stored.starts_with(CLIENT_DIGEST_PREFIX) && PasswordHash::new(stored).is_ok()
}

/// Whether `secret` is the one a stored digest was made from, compared in constant time. Only a
/// `sha256$` digest is accepted here; an Argon2 hash is checked with [`is_password`].
///
/// Implements: H-061
pub fn client_secret_matches(secret: &str, stored: &str) -> bool {
    stored.starts_with(CLIENT_DIGEST_PREFIX) && same_secret(&client_secret_digest(secret), stored)
}

/// Check a login for a method and start a session. Any session the caller already holds is
/// ended, so the session identifier and its token change on every authentication (IDN-011).
pub fn login(
    app: &App,
    caller: &Caller,
    method: &str,
    request: &serde_json::Value,
) -> Result<crate::signin::SignInOutcome, ApiError> {
    crate::signin::sign_in(app, caller, method, request)
}

/// The network context a request comes from, as a keyed hash: the key is the service token, so a
/// copy of a session record holds no address and cannot be matched to one without it (D-704,
/// PRV-364). `None` when the gateway did not say where the request came from.
pub fn network_hash(app: &App, caller: &Caller) -> Option<String> {
    (caller.source != "unknown").then(|| {
        canon::hash_bytes(
            format!("network\0{}\0{}", app.cfg.service_token, caller.source).as_bytes(),
        )
    })
}

/// Refuse a principal id that starts with a reserved prefix (`team:`, `automation:`) where a
/// person's id enters the tenant: no person holds one, so no session, account, provisioned user,
/// identity from a provider or invitation is made for one (WFL-1527).
pub(crate) fn refuse_reserved(principal: &PrincipalId) -> Result<(), ApiError> {
    match strata_kernel::automation::reserved_prefix(principal) {
        Some(prefix) => Err(ApiError::new(
            ErrorCode::Forbidden,
            format!("A person's id may not start with {prefix}."),
        )),
        None => Ok(()),
    }
}

/// Start the session of an account that a sign-in method has accepted. An account whose principal
/// id starts with a reserved prefix gets no session, whatever method accepted it.
pub(crate) fn start_session(
    app: &App,
    caller: &Caller,
    tenant: &TenantState,
    account: Account,
    method: &str,
) -> Result<LoginReply, ApiError> {
    refuse_reserved(&account.principal)?;
    let now = app.now();
    if let Some(previous) = &caller.token {
        end_session_for(app, previous, &caller.correlation, "replaced")?;
    }
    let token = random_hex(32)?;
    let session = SessionRecord {
        id: SessionId::new(format!("s_{}", random_hex(8)?))
            .map_err(|e| ApiError::new(ErrorCode::Internal, e.to_string()))?,
        token_hash: token_hash(&token),
        csrf_token: random_hex(24)?,
        tenant: caller.site.clone(),
        principal: account.principal.clone(),
        display_name: account.display_name.clone(),
        created_at: now,
        last_seen_at: now,
        expires_at: strata_kernel::Timestamp(now.0 + app.cfg.session_ttl_ms),
        revoked_at: None,
        authenticated_at: now,
        network: network_hash(app, caller),
    };
    app.store.put_session(&session)?;
    crate::authz_audit::session_started(app, &session, method, &caller.correlation);
    telemetry::session_started(
        &telemetry::BACKEND,
        &telemetry::SessionStarted {
            correlation: &caller.correlation,
            tenant: caller.site.as_str(),
            session: session.id.as_str(),
            principal: session.principal.as_str(),
            method,
        },
    );
    let identity = Identity {
        tenant: caller.site.clone(),
        principal: Principal::User(account.principal),
        session: Some(session),
        state: SessionState::Active,
        correlation: caller.correlation.clone(),
        verified_address: account.verified_email,
        idempotency_key: None,
        agent: None,
    };
    Ok(LoginReply {
        token,
        session: session_view(tenant, &identity),
    })
}

/// End one session: mark it revoked, log it, and tell the connections it has open, which close.
/// When it had ended already, only the notice is sent again. The end is an audit entry with no
/// actor named (`revoked`); [`revoke_by`] names why and who.
pub fn revoke(app: &App, session: SessionRecord, correlation: &str) -> Result<(), ApiError> {
    revoke_by(app, session, correlation, "revoked", Map::new())
}

/// [`revoke`] with the reason the session ended and the members that name who ended it
/// ([`crate::authz_audit::actor_fields`], [`crate::authz_audit::Attribution::fields`]): the end
/// of a session is an audit entry of the tenant (OBS-3126), not a telemetry line only.
pub fn revoke_by(
    app: &App,
    mut session: SessionRecord,
    correlation: &str,
    reason: &str,
    by: Map<String, serde_json::Value>,
) -> Result<(), ApiError> {
    if mark_revoked(&mut session, app.now()) {
        app.store.put_session(&session)?;
        crate::authz_audit::session_ended(app, &session, correlation, reason, by);
        log_end(&session, correlation);
    }
    let _ = app.hub.sessions.send((session.id, SessionState::Revoked));
    Ok(())
}

/// The log line of a session that ended.
fn log_end(session: &SessionRecord, correlation: &str) {
    telemetry::session_ended(
        &telemetry::BACKEND,
        &telemetry::SessionEnded {
            correlation,
            tenant: session.tenant.as_str(),
            session: session.id.as_str(),
        },
    );
}

/// End the session behind a token, if there is one, and tell its connections (IDN-263).
pub fn end_session(app: &App, token: &str, correlation: &str) -> Result<(), ApiError> {
    end_session_for(app, token, correlation, "sign_out")
}

/// [`end_session`] for `reason`: the person whose session it is ended it.
fn end_session_for(
    app: &App,
    token: &str,
    correlation: &str,
    reason: &str,
) -> Result<(), ApiError> {
    if let Some(session) = app.store.session_by_token(&token_hash(token))? {
        let by = Map::from_iter([("actor".to_string(), json!(session.principal.as_str()))]);
        revoke_by(app, session, correlation, reason, by)?;
    }
    Ok(())
}

fn sign_in_needed() -> ApiError {
    ApiError::new(ErrorCode::Unauthenticated, "Sign in to do this.")
}

/// Every live session of the person a session belongs to, in the same site.
fn own_live_sessions(app: &App, current: &SessionRecord) -> Result<Vec<SessionRecord>, ApiError> {
    let now = app.now().0;
    Ok(app
        .store
        .live_sessions_of(&current.tenant, Some(&current.principal), app.now())?
        .into_iter()
        .filter(|s| session_state(app, s, now) == SessionState::Active)
        .collect())
}

/// The sessions of the caller that are still live, newest first, the caller's own marked
/// (IDN-012). Nothing of a session's token is in the answer.
pub fn list_sessions(
    app: &App,
    identity: &Identity,
) -> Result<Vec<strata_model::types::SessionSummary>, ApiError> {
    let Some(current) = &identity.session else {
        return Err(sign_in_needed());
    };
    let mut own = own_live_sessions(app, current)?;
    own.sort_by_key(|s| std::cmp::Reverse(s.created_at.0));
    Ok(own
        .into_iter()
        .map(|s| strata_model::types::SessionSummary {
            current: s.id == current.id,
            id: strata_model::types::SessionId(s.id.as_str().to_string()),
            created_at: strata_model::prelude::Timestamp(s.created_at.0),
            last_seen_at: strata_model::prelude::Timestamp(s.last_seen_at.0),
            expires_at: strata_model::prelude::Timestamp(s.expires_at.0),
        })
        .collect())
}

/// Revoke one of the caller's own sessions by its public id. A session that is not the caller's,
/// or does not exist, is answered as not found: the answer does not say which.
pub fn revoke_own_session(app: &App, identity: &Identity, id: &str) -> Result<(), ApiError> {
    let Some(current) = &identity.session else {
        return Err(sign_in_needed());
    };
    let not_found = || ApiError::new(ErrorCode::NotFound, "No such session.");
    let id = SessionId::new(id).map_err(|_| not_found())?;
    let target = app.store.session(&id)?.ok_or_else(not_found)?;
    if target.tenant != current.tenant || target.principal != current.principal {
        return Err(not_found());
    }
    let by = crate::authz_audit::actor_fields(&identity.principal);
    revoke_by(app, target, &identity.correlation, "revoked", by)
}

/// End every live session of a person in a tenant. Returns how many (IDN-020).
pub fn revoke_all_of(
    app: &App,
    tenant: &TenantId,
    principal: &PrincipalId,
    correlation: &str,
) -> Result<usize, ApiError> {
    let by = Map::from_iter([("actor".to_string(), json!(principal.as_str()))]);
    revoke_all_for(app, tenant, principal, correlation, "recovery", by)
}

/// [`revoke_all_of`] for `reason`, by the actor `by` names (OBS-3126).
pub fn revoke_all_for(
    app: &App,
    tenant: &TenantId,
    principal: &PrincipalId,
    correlation: &str,
    reason: &str,
    by: Map<String, serde_json::Value>,
) -> Result<usize, ApiError> {
    let now = app.now().0;
    let live: Vec<SessionRecord> = app
        .store
        .live_sessions_of(tenant, Some(principal), app.now())?
        .into_iter()
        .filter(|s| session_state(app, s, now) == SessionState::Active)
        .collect();
    let count = live.len();
    for session in live {
        revoke_by(app, session, correlation, reason, by.clone())?;
    }
    Ok(count)
}

/// Revoke every live session of the caller but the one making the request. Returns how many.
pub fn revoke_other_sessions(app: &App, identity: &Identity) -> Result<usize, ApiError> {
    let Some(current) = &identity.session else {
        return Err(sign_in_needed());
    };
    let others: Vec<SessionRecord> = own_live_sessions(app, current)?
        .into_iter()
        .filter(|s| s.id != current.id)
        .collect();
    let count = others.len();
    for session in others {
        let by = crate::authz_audit::actor_fields(&identity.principal);
        revoke_by(app, session, &identity.correlation, "revoked_others", by)?;
    }
    Ok(count)
}

/// Tell the world about sessions that a commit ended in the store, such as those of a person
/// whose roles changed: log each, and close its connections. `sessions` were live before the
/// commit.
pub fn announce_ended(
    app: &App,
    sessions: Vec<SessionRecord>,
    correlation: &str,
    by: &Map<String, serde_json::Value>,
) {
    for session in sessions {
        match app.store.session(&session.id) {
            Ok(Some(now)) if now.revoked_at.is_none() => {
                let _ = revoke_by(app, now, correlation, "roles_changed", by.clone());
            }
            _ => {
                crate::authz_audit::session_ended(
                    app,
                    &session,
                    correlation,
                    "roles_changed",
                    by.clone(),
                );
                log_end(&session, correlation);
                let _ = app.hub.sessions.send((session.id, SessionState::Revoked));
            }
        }
    }
}

pub async fn identify_async(app: &Shared, caller: Caller) -> Result<Identity, ApiError> {
    let correlation = caller.correlation.clone();
    app.blocking(move |app| identify(app, &caller))
        .await?
        .map_err(|e| e.with_correlation(&correlation))
}

/// Create or replace a development login. Used by seeding only.
pub fn put_dev_account(
    app: &App,
    tenant: &TenantId,
    login: &str,
    password: &str,
    principal: PrincipalId,
    display_name: &str,
    verified_email: Option<&str>,
) -> Result<(), ApiError> {
    app.store.put_account(&Account {
        tenant: tenant.clone(),
        login: crate::signin::normalise_login(login),
        principal,
        display_name: display_name.to_string(),
        password_hash: hash_password(password)?,
        verified_email: verified_email.map(str::to_string),
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies: H-001
    #[test]
    fn a_password_hash_is_argon2id_with_a_fresh_salt_each_time() {
        let first = hash_password("correct horse").unwrap();
        let second = hash_password("correct horse").unwrap();
        assert!(first.starts_with("$argon2id$"), "{first}");
        assert_ne!(first, second, "two hashes of one password differ");
        let parsed = PasswordHash::new(&first).expect("PHC string form");
        assert!(parsed.salt.is_some());
    }

    /// Verifies: H-002
    #[test]
    fn a_password_matches_exactly_its_own_hash_and_a_bad_hash_is_no_match() {
        let stored = hash_password("correct horse").unwrap();
        assert!(verify_password("correct horse", &stored));
        assert!(!verify_password("correct horse ", &stored));
        assert!(!verify_password("Correct horse", &stored));
        assert!(!verify_password(
            "correct horse",
            &hash_password("other").unwrap()
        ));
        for junk in [
            "",
            "plain text",
            "$argon2id$broken",
            "$argon2id$v=19$m=1,t=1,p=1$$",
        ] {
            assert!(!verify_password("correct horse", junk), "{junk:?}");
        }
    }

    /// IDN-255: an account that no password opens costs the work of a wrong one, and is never
    /// opened, not even by the password the decoy hash was made from.
    #[test]
    fn an_account_with_no_usable_hash_is_checked_against_the_decoy_and_never_opens() {
        assert!(
            PasswordHash::new(decoy_hash()).is_ok(),
            "the decoy is a real hash"
        );
        for stored in ["", "plain text", "$argon2id$broken"] {
            assert!(!is_password("decoy-password", stored), "{stored:?}");
            assert!(!is_password("", stored), "{stored:?}");
        }
    }

    /// Verifies: H-003
    #[test]
    fn a_random_secret_is_lower_case_hex_of_the_requested_length_and_never_repeats() {
        for bytes in [0usize, 1, 6, 32] {
            let secret = random_hex(bytes).unwrap();
            assert_eq!(secret.len(), bytes * 2);
            assert!(secret
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
        }
        let drawn: std::collections::BTreeSet<String> =
            (0..50).map(|_| random_hex(16).unwrap()).collect();
        assert_eq!(
            drawn.len(),
            50,
            "a secret drawn for one challenge opens no other"
        );
    }

    /// Verifies: H-060, H-061
    #[test]
    fn a_client_secret_digest_verifies_its_own_secret_and_refuses_any_other() {
        let secret = "scs_0123456789abcdef";
        let stored = client_secret_digest(secret);
        assert!(stored.starts_with("sha256$"), "{stored}");
        assert_eq!(stored.len(), "sha256$".len() + 64);
        assert!(!is_argon2_secret(&stored));
        assert!(client_secret_matches(secret, &stored));
        assert!(!client_secret_matches("scs_0123456789abcdeg", &stored));
        assert!(!client_secret_matches("", &stored));
        assert!(
            !client_secret_matches(secret, "sha256$"),
            "a truncated digest"
        );
    }

    /// Verifies: H-061
    #[test]
    fn a_legacy_argon2_client_secret_is_told_apart_and_never_matches_as_a_digest() {
        let stored = hash_password("scs_legacy").unwrap();
        assert!(is_argon2_secret(&stored));
        assert!(!client_secret_matches("scs_legacy", &stored));
        assert!(is_password("scs_legacy", &stored));
        assert!(!is_password("scs_other", &stored));
        assert!(!is_argon2_secret("sha256$00"), "a digest is not Argon2");
    }

    /// Verifies: H-001 (WG-6321): a new hash has the configured parameters and verifies.
    #[test]
    fn a_new_hash_takes_the_configured_cost() {
        let cost = Argon2Cost {
            memory_kib: 32 * 1024,
            iterations: 3,
            parallelism: 2,
        };
        let stored = hash_password_with(cost, "correct horse").unwrap();
        assert!(
            stored.starts_with("$argon2id$v=19$m=32768,t=3,p=2$"),
            "{stored}"
        );
        assert!(verify_password("correct horse", &stored));
        let default = hash_password_with(ARGON2_FLOOR, "correct horse").unwrap();
        assert!(
            default.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"),
            "{default}"
        );
    }

    /// Verifies: H-002 (WG-6321): a hash made with other parameters verifies, and is upgraded
    /// after the check to the configured parameters, and is left alone once they match.
    #[test]
    fn a_hash_with_old_parameters_verifies_and_is_upgraded_once() {
        let old = hash_password_with(ARGON2_FLOOR, "correct horse").unwrap();
        let cost = Argon2Cost {
            memory_kib: 32 * 1024,
            iterations: 3,
            parallelism: 1,
        };
        assert!(verify_password("correct horse", &old));
        let upgraded = upgraded_password_hash_with(cost, "correct horse", &old)
            .unwrap()
            .expect("the parameters differ, so it is upgraded");
        assert!(
            upgraded.starts_with("$argon2id$v=19$m=32768,t=3,p=1$"),
            "{upgraded}"
        );
        assert!(verify_password("correct horse", &upgraded));
        assert!(
            upgraded_password_hash_with(cost, "correct horse", &upgraded)
                .unwrap()
                .is_none()
        );
    }

    /// Verifies: H-001 (WG-6321): a cost below the floor, or one Argon2 cannot run, is refused.
    #[test]
    fn a_cost_below_the_floor_is_refused() {
        assert!(check_argon2_cost(ARGON2_FLOOR).is_ok());
        let at = |memory_kib, iterations, parallelism| Argon2Cost {
            memory_kib,
            iterations,
            parallelism,
        };
        assert!(check_argon2_cost(at(18 * 1024, 2, 1)).is_err(), "memory");
        assert!(
            check_argon2_cost(at(19 * 1024, 1, 1)).is_err(),
            "iterations"
        );
        assert!(
            check_argon2_cost(at(19 * 1024, 2, 0)).is_err(),
            "parallelism"
        );
        assert!(
            check_argon2_cost(at(19 * 1024, 2, 1)).is_ok(),
            "the floor itself"
        );
    }
}
