//! Service accounts: a caller that is itself, with a client secret.
//!
//! A client's secret is shown once, when it is made or rotated, and only a hash of it is kept
//! (TOK-252). Credential requests are counted per client, per source and per realm, with the
//! same limits and the same giving back of a right attempt as sign-in (TOK-253, D-700). A client
//! that is revoked is refused at once, and so is every token issued to it.
//!
//! Implements: TOK-001, TOK-252, TOK-253

use super::tokens::valid_scope;
use super::{get, list, put, require_owner, text};
use crate::app::{ApiError, App};
use crate::auth::{
    client_secret_digest, client_secret_matches, is_argon2_secret, is_password, random_hex, Caller,
    Identity,
};
use crate::signin::{rules, throttled};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
use strata_kernel::TenantId;
use strata_protocol::api::ErrorCode;
use strata_storage_api::{ThrottleSettle, ThrottleVerdict};

pub const KIND: &str = "client";
/// The longest client identifier that is looked up.
const ID_CHARS: usize = 96;
/// The most scopes one client holds.
const MAX_SCOPES: usize = 32;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Client {
    pub id: String,
    pub name: String,
    /// What the client may be issued tokens for, at most.
    pub scopes: Vec<String>,
    /// The secret's digest, `sha256$` and its hex SHA-256 (H-060). A secret made before digests
    /// is an Argon2id hash here until its first successful check rewrites it. The secret itself
    /// is kept nowhere.
    pub secret_hash: String,
    pub secret_set_at: i64,
    pub created_at: i64,
    /// Set when the client was revoked: nothing issued to it is accepted from then on.
    pub disabled_at: Option<i64>,
}

/// A client secret: 32 random bytes (256 bits), so a fast digest is enough to store it (TOK-252).
fn fresh_secret() -> Result<String, ApiError> {
    Ok(format!("scs_{}", random_hex(32)?))
}

/// The client whose secret is still an Argon2 hash, so that checking it takes a place in the
/// Argon2 pool. A client that does not exist, or is revoked, needs none: its check is a digest
/// comparison (WG-6320).
pub fn secret_needs_argon2(app: &App, tenant: &TenantId, id: &str) -> Result<bool, ApiError> {
    Ok(live(app, tenant, id)?.is_some_and(|client| is_argon2_secret(&client.secret_hash)))
}

fn summary(client: &Client) -> Json {
    json!({
        "id": client.id,
        "name": client.name,
        "scopes": client.scopes,
        "created_at": client.created_at,
        "secret_set_at": client.secret_set_at,
        "revoked": client.disabled_at.is_some(),
    })
}

/// Make a service account. Its secret is in the reply and nowhere else, ever (TOK-252).
pub fn create(app: &App, identity: &Identity, body: &Json) -> Result<Json, ApiError> {
    require_owner(app, identity)?;
    let name = text(body, "name", 80)?.to_string();
    let scopes: Vec<String> = body
        .get("scopes")
        .and_then(Json::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|scope| scope.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if scopes.is_empty() || scopes.len() > MAX_SCOPES {
        return Err(ApiError::new(
            ErrorCode::Invalid,
            "Name between one and 32 scopes.",
        ));
    }
    let tenant = crate::ops::header(app, identity)?;
    if let Some(bad) = scopes.iter().find(|scope| !valid_scope(&tenant, scope)) {
        return Err(ApiError::new(
            ErrorCode::Invalid,
            format!("{bad:?} is not a scope of this site."),
        ));
    }
    let secret = fresh_secret()?;
    let now = app.now().0;
    let client = Client {
        id: format!("svc:{}", random_hex(8)?),
        name,
        scopes,
        secret_hash: client_secret_digest(&secret),
        secret_set_at: now,
        created_at: now,
        disabled_at: None,
    };
    put(app, &identity.tenant, KIND, &client.id, &client, true)?;
    app.audit(
        "client.created",
        &identity.correlation,
        json!({ "tenant": identity.tenant.as_str(), "client": client.id }),
    );
    let mut reply = summary(&client);
    reply["secret"] = json!(secret);
    Ok(reply)
}

/// The tenant's service accounts, without any secret.
pub fn all(app: &App, identity: &Identity) -> Result<Json, ApiError> {
    require_owner(app, identity)?;
    let clients: Vec<Client> = list(app, &identity.tenant, KIND)?;
    Ok(json!({ "clients": clients.iter().map(summary).collect::<Vec<_>>() }))
}

/// A new secret: the old one stops working at once. Tokens issued with the old one live out
/// their five minutes; a client whose old secret leaked is revoked instead.
pub fn rotate_secret(app: &App, identity: &Identity, body: &Json) -> Result<Json, ApiError> {
    require_owner(app, identity)?;
    let id = text(body, "id", ID_CHARS)?;
    let Some(mut client) = get::<Client>(app, &identity.tenant, KIND, id)? else {
        return Err(ApiError::new(
            ErrorCode::NotFound,
            "No such service account.",
        ));
    };
    if client.disabled_at.is_some() {
        return Err(ApiError::new(
            ErrorCode::Invalid,
            "That service account is revoked.",
        ));
    }
    let secret = fresh_secret()?;
    client.secret_hash = client_secret_digest(&secret);
    client.secret_set_at = app.now().0;
    put(app, &identity.tenant, KIND, id, &client, false)?;
    app.audit(
        "client.secret_rotated",
        &identity.correlation,
        json!({ "tenant": identity.tenant.as_str(), "client": id }),
    );
    let mut reply = summary(&client);
    reply["secret"] = json!(secret);
    Ok(reply)
}

/// Revoke a service account because it, or its secret, is compromised: it signs in no more, and
/// every token issued to it is refused from this moment, whatever its expiry.
///
/// Implements: TOK-007
pub fn revoke(app: &App, identity: &Identity, body: &Json) -> Result<Json, ApiError> {
    require_owner(app, identity)?;
    let id = text(body, "id", ID_CHARS)?;
    let Some(mut client) = get::<Client>(app, &identity.tenant, KIND, id)? else {
        return Err(ApiError::new(
            ErrorCode::NotFound,
            "No such service account.",
        ));
    };
    if client.disabled_at.is_none() {
        client.disabled_at = Some(app.now().0);
        put(app, &identity.tenant, KIND, id, &client, false)?;
    }
    app.audit(
        "client.revoked",
        &identity.correlation,
        json!({ "tenant": identity.tenant.as_str(), "client": id }),
    );
    Ok(summary(&client))
}

/// A client by identifier, if it is one of the tenant's and has not been revoked.
pub fn live(app: &App, tenant: &TenantId, id: &str) -> Result<Option<Client>, ApiError> {
    if id.is_empty() || id.len() > ID_CHARS {
        return Ok(None);
    }
    Ok(get::<Client>(app, tenant, KIND, id)?.filter(|client| client.disabled_at.is_none()))
}

/// Check a client's credentials. The attempt is counted first and a right one gives its slot
/// back, as at sign-in; a client that does not exist costs the same as a wrong secret
/// (TOK-253, IDN-255). `Ok(None)` is the one refusal.
pub fn authenticate(
    app: &App,
    caller: &Caller,
    client_id: &str,
    secret: &str,
) -> Result<Option<Client>, ApiError> {
    let limits = rules(app, "token", client_id, &caller.source);
    if let ThrottleVerdict::Refused { .. } =
        app.store
            .throttle_reserve(&caller.site, &limits, app.now())?
    {
        return Err(throttled());
    }
    let verified = match live(app, &caller.site, client_id)? {
        None => {
            // Costs the same as a wrong secret of a client that exists (IDN-255).
            client_secret_matches(secret, &client_secret_digest("unknown client"));
            None
        }
        Some(mut client) if is_argon2_secret(&client.secret_hash) => {
            if is_password(secret, &client.secret_hash) {
                // The first success rewrites the secret to its digest (WG-6320).
                client.secret_hash = client_secret_digest(secret);
                put(app, &caller.site, KIND, &client.id, &client, false)?;
                Some(client)
            } else {
                None
            }
        }
        Some(client) => client_secret_matches(secret, &client.secret_hash).then_some(client),
    };
    let Some(client) = verified else {
        return Ok(None);
    };
    let [account_rule, source_rule, realm_rule] = &limits;
    app.store.throttle_settle(
        &caller.site,
        &account_rule.key,
        account_rule.max,
        ThrottleSettle::Clear,
    )?;
    for rule in [source_rule, realm_rule] {
        app.store
            .throttle_settle(&caller.site, &rule.key, rule.max, ThrottleSettle::Refund)?;
    }
    Ok(Some(client))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Config, ThrottleLimits};
    use crate::auth::hash_password;
    use crate::mail::DevSink;
    use crate::signin::oidc::Federation;
    use std::path::PathBuf;
    use std::sync::Arc;
    use strata_storage_api::memory::MemoryStore;

    fn app() -> Arc<App> {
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
            limits: Default::default(),
        };
        // The tests write to the fieldnotes tenant, which must exist first.
        let app = App::new(cfg, Arc::new(MemoryStore::new()));
        crate::seed::seed(&app).expect("the configured tenants install");
        app
    }

    fn caller(site: &TenantId) -> Caller {
        Caller {
            site: site.clone(),
            token: None,
            correlation: "c-test".into(),
            source: "203.0.113.7".into(),
            origin: None,
            idempotency_key: None,
            provisioning_token: None,
        }
    }

    fn client(id: &str, secret_hash: String) -> Client {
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

    /// Verifies: TOK-252
    #[test]
    fn a_fresh_client_secret_carries_256_bits() {
        let secret = fresh_secret().unwrap();
        let hex = secret.strip_prefix("scs_").expect("the prefix");
        assert_eq!(hex.len(), 64, "32 bytes in lower-case hex");
        assert!(hex.chars().all(|c| c.is_ascii_hexdigit()));
    }

    /// Verifies: TOK-254, TOK-255, H-061
    #[test]
    fn a_digested_client_secret_verifies_and_a_wrong_one_is_refused() {
        let app = app();
        let tenant = TenantId::new("fieldnotes").unwrap();
        let secret = fresh_secret().unwrap();
        put(
            &app,
            &tenant,
            KIND,
            "svc:digest",
            &client("svc:digest", client_secret_digest(&secret)),
            true,
        )
        .unwrap();
        let caller = caller(&tenant);
        assert!(!secret_needs_argon2(&app, &tenant, "svc:digest").unwrap());
        assert!(authenticate(&app, &caller, "svc:digest", &secret)
            .unwrap()
            .is_some());
        assert!(authenticate(&app, &caller, "svc:digest", "scs_wrong")
            .unwrap()
            .is_none());
    }

    /// Verifies: TOK-257, TOK-258, H-001
    #[test]
    fn a_legacy_argon2_client_secret_verifies_then_is_rewritten_to_its_digest() {
        let app = app();
        let tenant = TenantId::new("fieldnotes").unwrap();
        let secret = "scs_legacy-secret";
        put(
            &app,
            &tenant,
            KIND,
            "svc:legacy",
            &client("svc:legacy", hash_password(secret).unwrap()),
            true,
        )
        .unwrap();
        let caller = caller(&tenant);
        assert!(secret_needs_argon2(&app, &tenant, "svc:legacy").unwrap());
        assert!(authenticate(&app, &caller, "svc:legacy", secret)
            .unwrap()
            .is_some());
        let stored: Client = get(&app, &tenant, KIND, "svc:legacy").unwrap().unwrap();
        assert_eq!(stored.secret_hash, client_secret_digest(secret));
        assert!(!secret_needs_argon2(&app, &tenant, "svc:legacy").unwrap());
        assert!(authenticate(&app, &caller, "svc:legacy", secret)
            .unwrap()
            .is_some());
        assert!(authenticate(&app, &caller, "svc:legacy", "scs_other")
            .unwrap()
            .is_none());
    }

    /// Verifies: TOK-255
    #[test]
    fn a_revoked_or_unknown_client_needs_no_argon2_place() {
        let app = app();
        let tenant = TenantId::new("fieldnotes").unwrap();
        let mut revoked = client("svc:old", hash_password("scs_x").unwrap());
        revoked.disabled_at = Some(1);
        put(&app, &tenant, KIND, "svc:old", &revoked, true).unwrap();
        assert!(!secret_needs_argon2(&app, &tenant, "svc:old").unwrap());
        assert!(!secret_needs_argon2(&app, &tenant, "svc:none").unwrap());
    }
}
