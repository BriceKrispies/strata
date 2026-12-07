//! `strata-backend`: the backend process. Configuration comes from the environment.
//!
//! | Variable | Default | Meaning |
//! |---|---|---|
//! | `STRATA_BACKEND_ADDR` | `127.0.0.1:4101` | Listen address. Must be loopback. |
//! | `STRATA_SERVICE_TOKEN` | none, required | Shared secret the BFF presents. |
//! | `STRATA_OPERATOR_TOKEN` | unset | Secret the platform operator presents in `x-strata-operator` to read the platform diagnostics and create tenants (`strata-backend create-tenant`); at least 24 characters and not the service token. Unset: those diagnostics answer "not found" outside development. |
//! | `STRATA_STORE` | `sqlite` | `sqlite`, `postgres` or `memory`. |
//! | `STRATA_PG_URL` | none, required with `postgres` | The PostgreSQL control database (`postgres://user:password@host:5432/strata`); each tenant is a schema in it. |
//! | `STRATA_PG_CA_FILE` | unset | PEM certificates the PostgreSQL server's certificate is verified against, besides the Web PKI roots (the RDS bundle on AWS). A connection is TLS unless its URL says `sslmode=disable`; deployments set `sslmode=require`. |
//! | `STRATA_TENANT_WRITER` | `on` | `off` decides each intent on its own with optimistic retries instead of through its tenant's writer (D-PERF-1). |
//! | `STRATA_DB` | `var/strata.db` | SQLite control database (the tenant directory). |
//! | `STRATA_TENANT_FILES` | `<STRATA_DB stem>-tenants` beside it | Directory of the per-tenant SQLite files. |
//! | `STRATA_FILES` | `var/strata-files` | Directory of the bytes of uploaded files, one directory per tenant. Never inside the served frontend. |
//! | `STRATA_TENANTS` | `tenants` | Directory of tenant bundles to install. |
//! | `STRATA_DEV` | unset | `1` enables development logins and fixture endpoints. Refused unless built with `--features development`. |
//! | `STRATA_LEAN_DIR` | `lean` | The Lean project, for verification runs. |
//! | `STRATA_SESSION_TTL_MS` | 12 hours | Absolute session lifetime. |
//! | `STRATA_SESSION_IDLE_MS` | 2 hours | Idle session lifetime. |
//! | `STRATA_PASSKEY_CHALLENGE_TTL_MS` | 5 minutes | How long a passkey challenge can be answered. |
//! | `STRATA_LINK_TTL_MS` | 15 minutes | How long an emailed sign-in link is accepted. |
//! | `STRATA_SMTP_URL` | unset | An SMTP server (`smtps://user:password@host:465`). Unset: no mail is sent. |
//! | `STRATA_MAIL_FROM` | none | The sender address, required with `STRATA_SMTP_URL`. |
//! | `STRATA_MAIL_DIR` | `var/mail` | Where the development sink writes `.eml` files (development only). |
//! | `STRATA_OIDC_CONFIG` | unset | A JSON file of each tenant's OpenID Connect providers. Unset: no tenant has one. |
//! | `STRATA_SECOND_FACTOR_REALMS` | unset | Tenants whose realm policy requires a second factor (IDN-018), comma-separated. |
//! | `STRATA_STEP_UP_AGE_MS` | 15 minutes | How recent an authentication must be for a sensitive operation (IDN-019). |
//! | `STRATA_RECOVERY_DELAY_MS` | 24 hours | How long account recovery waits before it can complete (IDN-265). |
//! | `STRATA_FACTOR_KEY` | none, required outside development | The secret TOTP secrets and signing keys are sealed under: at least 32 characters, not the service token. |
//! | `STRATA_FACTOR_KEY_PREVIOUS` | unset | Earlier factor keys, comma-separated, that still open what they sealed, for a rotation. |
//! | `STRATA_SAML_CONFIG` | unset | A JSON file of each tenant's SAML providers. Unset: no tenant has one. |
//! | `STRATA_SOCKETS_PER_SESSION` | 8 | Open sockets one session may hold. |
//! | `STRATA_SOCKETS_PER_SOURCE` | 32 | Open sockets one source address may hold. |
//! | `STRATA_DIAG_PER_SOCKET` | 50 | Browser log lines a development socket may write. |
//! | `STRATA_DIAG_PER_SOURCE` | 200 | Browser log lines one source may write per minute. |
//! | `STRATA_LOGINS_PER_SOURCE` | 30 | Sign-in attempts one source may make per minute. |
//! | `STRATA_ARGON2_MEMORY_MIB` | 64 | Memory for concurrent password verifications, each taking its configured cost (19 MiB by default). Below one verification, the backend refuses to start. |
//! | `STRATA_ARGON2_WAIT_MS` | 3000 | How long a sign-in waits for a place to hash. |
//! | `STRATA_ARGON2_PER_TENANT` | 2 | Verifications one tenant may run at once, out of that pool. |
//! | `STRATA_ARGON2_COST_MEMORY_KIB` | 19456 | Memory, in KiB, one new password hash takes. Floor 19456 (19 MiB); below it the backend refuses to start. |
//! | `STRATA_ARGON2_COST_ITERATIONS` | 2 | Argon2 iterations of a new password hash. Floor 2. |
//! | `STRATA_ARGON2_COST_PARALLELISM` | 1 | Argon2 lanes of a new password hash. Floor 1. |
//! | `STRATA_BLOCKING_PER_TENANT` | 16 | Store calls one tenant may have running or waiting; over it, 429. |
//! | `STRATA_BLOCKING_QUEUE` | 256 | Store calls all tenants may have running or waiting; over it, 429. |
//! | `STRATA_LAB_WORKERS` | 2 | Threads running Impact Lab projections. |
//! | `STRATA_LAB_QUEUE` | 4 | Projections that may wait for a thread. |
//! | `STRATA_LAB_RUNS_PER_TENANT` | 2 | Projections one tenant may have running or waiting. |
//! | `STRATA_VERIFY_INTERVAL_MS` | 60000 | Least time between two verification runs of a tenant. |
//! | `STRATA_HEADER_TIMEOUT_SECS` | 10 | Time a client has to send its request headers. |
//! | `STRATA_REQUEST_TIMEOUT_SECS` | 30 | Time a request may take before it is answered `408`. |
//! | `STRATA_MAX_CONNECTIONS` | 2048 | Open connections. |
//! | `STRATA_WRITE_IDLE_TIMEOUT_SECS` | 30 | A connection whose client has not read for this long while there are bytes to send is dropped. |
//! | `STRATA_MAX_CONNECTIONS_PER_SOURCE` | 512 | Open connections from one peer address. |

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use strata_backend::app::{Config, FactorPolicy, SealKey};
use strata_backend::limits::Limits;
use strata_backend::mail::{DevSink, Mailer, Smtp};
use strata_backend::signin::oidc::{Federation, Http};
use strata_kernel::{TenantId, Timestamp};
use strata_protocol::log::now_ms;
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::Store;
use strata_storage_postgres::PostgresStore;
use strata_storage_sqlite::{default_tenants_dir, SqliteStore};

use strata_runtime::server::{self, env_number as number, env_var as var};

/// The configuration problems found at start, collected so that one start reports every one of
/// them (RUN-1395) instead of the first.
#[derive(Default)]
struct Problems(Vec<String>);

impl Problems {
    /// Keeps the value, or records its problem and gives `None`.
    fn check<T>(&mut self, result: Result<T, String>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(problem) => {
                self.0.push(problem);
                None
            }
        }
    }

    fn push(&mut self, problem: impl Into<String>) {
        self.0.push(problem.into());
    }

    /// Nothing when no problem was recorded; otherwise one message naming each of them.
    fn finish(self) -> Result<(), String> {
        if self.0.is_empty() {
            return Ok(());
        }
        let noun = if self.0.len() == 1 {
            "problem"
        } else {
            "problems"
        };
        Err(format!(
            "{} configuration {noun}; the backend does not start:\n  - {}",
            self.0.len(),
            self.0.join("\n  - ")
        ))
    }
}

/// A whole-number setting that takes `default` when unset; a value that is not a number is
/// recorded as a problem.
fn number_or(problems: &mut Problems, name: &str, default: i64) -> i64 {
    problems.check(number(name, default)).unwrap_or(default)
}

/// The mail transport. An SMTP server is used only when `STRATA_SMTP_URL` names one; otherwise
/// the development sink keeps the messages and nothing is sent. In development the sink also
/// writes each message to `var/mail/*.eml`; outside it, nothing is written to disk.
fn mailer(dev: bool) -> Result<Arc<dyn Mailer>, String> {
    let url = var("STRATA_SMTP_URL", "");
    if !url.is_empty() {
        let from = var("STRATA_MAIL_FROM", "");
        return Ok(Arc::new(Smtp::new(&url, &from)?));
    }
    if dev {
        let dir = PathBuf::from(var("STRATA_MAIL_DIR", "var/mail"));
        return Ok(Arc::new(DevSink::files(dir)));
    }
    Err(unconfigured_mail())
}

/// Why a start outside development with no mail transport is refused.
fn unconfigured_mail() -> String {
    "STRATA_SMTP_URL is not set: outside development the backend needs an SMTP server      (with STRATA_MAIL_FROM) to send sign-in links and recovery mail; it will not keep mail in memory"
        .to_string()
}

/// Whether development mode was asked for. A build without the `development` feature has no
/// development routes and refuses to start in it.
fn development() -> Result<bool, String> {
    let dev = var("STRATA_DEV", "") == "1";
    if dev && !cfg!(feature = "development") {
        return Err("STRATA_DEV=1 needs a backend built with the `development` cargo feature                     (cargo build -p strata-backend --features development)"
            .to_string());
    }
    Ok(dev)
}

/// Outside development the directory of tenant bundles must exist: a backend without it would
/// serve nothing, or install nothing, without saying why.
fn tenants_dir(dev: bool) -> Result<PathBuf, String> {
    let dir = PathBuf::from(var("STRATA_TENANTS", "tenants"));
    if !dev && !dir.is_dir() {
        return Err(format!(
            "STRATA_TENANTS: {} is not a directory; outside development the tenants directory must exist",
            dir.display()
        ));
    }
    Ok(dir)
}

/// The tenants' identity providers, from the platform configuration file when one is named. They
/// are fetched from through the outbound gate, with the development exception only in development
/// (FED-261, FED-2644).
fn federation(problems: &mut Problems, dev: bool) -> Federation {
    let path = var("STRATA_OIDC_CONFIG", "");
    let oidc = if path.is_empty() {
        Some(Federation::none())
    } else {
        problems.check(Federation::from_file(&PathBuf::from(path)))
    };
    let federation = oidc
        .unwrap_or_else(Federation::none)
        .with_fetch(Arc::new(Http::new(dev)));
    let saml = var("STRATA_SAML_CONFIG", "");
    if saml.is_empty() {
        return federation;
    }
    // A refused file leaves nothing to serve; the recorded problem stops the start.
    problems
        .check(federation.with_saml_file(&PathBuf::from(saml)))
        .unwrap_or_else(|| Federation::none().with_fetch(Arc::new(Http::new(dev))))
}

/// What the realms ask of second factors. `STRATA_SECOND_FACTOR_REALMS` names the tenants whose
/// policy requires one, comma-separated. TOTP secrets and signing keys are sealed under a key
/// derived from `STRATA_FACTOR_KEY`, which outside development is required, at least
/// [`MIN_FACTOR_KEY`] characters, and not the service token the BFF also holds.
/// `STRATA_FACTOR_KEY_PREVIOUS` lists keys that still open what they sealed, for a rotation.
fn factors(problems: &mut Problems, service_token: &str, dev: bool) -> FactorPolicy {
    let mut policy = FactorPolicy::default();
    for name in var("STRATA_SECOND_FACTOR_REALMS", "")
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        match TenantId::new(name) {
            Ok(tenant) => {
                policy.realm_required.insert(tenant);
            }
            Err(e) => problems.push(format!("STRATA_SECOND_FACTOR_REALMS: {name}: {e}")),
        }
    }
    policy.step_up_age_ms = number_or(problems, "STRATA_STEP_UP_AGE_MS", policy.step_up_age_ms);
    policy.recovery_delay_ms = number_or(
        problems,
        "STRATA_RECOVERY_DELAY_MS",
        policy.recovery_delay_ms,
    );
    let key = var("STRATA_FACTOR_KEY", "");
    let previous = var("STRATA_FACTOR_KEY_PREVIOUS", "");
    seal_keys(&mut policy, problems, service_token, dev, &key, &previous);
    policy
}

/// The fewest characters a factor key may have.
const MIN_FACTOR_KEY: usize = 32;

/// Why `value` cannot be a factor key, when it cannot be one.
fn factor_key_problem(name: &str, value: &str, service_token: &str) -> Option<String> {
    if value.len() < MIN_FACTOR_KEY {
        Some(format!(
            "{name} must be at least {MIN_FACTOR_KEY} characters"
        ))
    } else if value == service_token {
        Some(format!("{name} must not be the service token"))
    } else {
        None
    }
}

/// Seals the current and the earlier factor keys into `policy`, recording every key that is
/// refused rather than stopping at the first.
fn seal_keys(
    policy: &mut FactorPolicy,
    problems: &mut Problems,
    service_token: &str,
    dev: bool,
    key: &str,
    previous: &str,
) {
    if key.is_empty() {
        if !dev {
            problems.push(format!(
                "STRATA_FACTOR_KEY must be set to at least {MIN_FACTOR_KEY} characters, and not the service token"
            ));
        }
        // Development keeps the built-in key.
    } else {
        match factor_key_problem("STRATA_FACTOR_KEY", key, service_token) {
            Some(problem) => problems.push(problem),
            None => policy.seal_key = SealKey::derive(key),
        }
    }
    for old in previous.split(',').map(str::trim).filter(|k| !k.is_empty()) {
        match factor_key_problem("STRATA_FACTOR_KEY_PREVIOUS", old, service_token) {
            Some(problem) => problems.push(problem),
            None => policy.previous_seal_keys.push(SealKey::derive(old)),
        }
    }
}

/// The operator credential, when one is configured: at least 24 characters and not the service
/// credential the gateway holds, or the platform diagnostics would be open to the gateway.
fn operator_token(service_token: &str) -> Result<(), String> {
    let token = var("STRATA_OPERATOR_TOKEN", "");
    if token.is_empty() {
        return Ok(());
    }
    if token.len() < 24 {
        return Err("STRATA_OPERATOR_TOKEN must be at least 24 characters".into());
    }
    if token == service_token {
        return Err("STRATA_OPERATOR_TOKEN must not be the service token".into());
    }
    Ok(())
}

/// A limit from the environment: a whole number, at least one.
fn limit(name: &str, default: i64) -> Result<i64, String> {
    let value = number(name, default)?;
    if value < 1 {
        return Err(format!("{name} must be at least 1"));
    }
    Ok(value)
}

/// Every limit, each recorded as a problem when it is not a whole number of at least one. A
/// refused limit takes its default, which is never served, because the start stops. A cost below
/// the floor is a problem (WG-6321), and so is a budget that cannot hold one verification at that
/// cost (WG-6322).
fn limits(problems: &mut Problems) -> Limits {
    let d = Limits::default();
    let mut cap =
        |name: &str, default: i64| problems.check(limit(name, default)).unwrap_or(default);
    let limits = Limits {
        sockets_per_session: cap("STRATA_SOCKETS_PER_SESSION", d.sockets_per_session as i64)
            as usize,
        sockets_per_source: cap("STRATA_SOCKETS_PER_SOURCE", d.sockets_per_source as i64) as usize,
        diag_per_socket: cap("STRATA_DIAG_PER_SOCKET", i64::from(d.diag_per_socket)) as u32,
        diag_per_source_per_minute: cap(
            "STRATA_DIAG_PER_SOURCE",
            d.diag_per_source_per_minute as i64,
        ) as usize,
        logins_per_source_per_minute: cap(
            "STRATA_LOGINS_PER_SOURCE",
            d.logins_per_source_per_minute as i64,
        ) as usize,
        argon2_memory_mib: cap("STRATA_ARGON2_MEMORY_MIB", i64::from(d.argon2_memory_mib)) as u32,
        argon2_wait_ms: cap("STRATA_ARGON2_WAIT_MS", d.argon2_wait_ms as i64) as u64,
        argon2_per_tenant: cap("STRATA_ARGON2_PER_TENANT", d.argon2_per_tenant as i64) as usize,
        argon2_memory_kib: cap(
            "STRATA_ARGON2_COST_MEMORY_KIB",
            i64::from(d.argon2_memory_kib),
        ) as u32,
        argon2_iterations: cap(
            "STRATA_ARGON2_COST_ITERATIONS",
            i64::from(d.argon2_iterations),
        ) as u32,
        argon2_parallelism: cap(
            "STRATA_ARGON2_COST_PARALLELISM",
            i64::from(d.argon2_parallelism),
        ) as u32,
        blocking_per_tenant: cap("STRATA_BLOCKING_PER_TENANT", d.blocking_per_tenant as i64)
            as usize,
        blocking_queue: cap("STRATA_BLOCKING_QUEUE", d.blocking_queue as i64) as usize,
        lab_workers: cap("STRATA_LAB_WORKERS", d.lab_workers as i64) as usize,
        lab_queue: cap("STRATA_LAB_QUEUE", d.lab_queue as i64) as usize,
        lab_runs_per_tenant: cap("STRATA_LAB_RUNS_PER_TENANT", d.lab_runs_per_tenant as i64)
            as usize,
        verify_interval_ms: cap("STRATA_VERIFY_INTERVAL_MS", d.verify_interval_ms),
    };
    problems.check(limits.check_argon2_cost());
    problems.check(limits.check_argon2_budget());
    limits
}

/// The SQLite store named by `STRATA_DB` and `STRATA_TENANT_FILES`.
fn sqlite_store() -> Result<SqliteStore, String> {
    let path = PathBuf::from(var("STRATA_DB", "var/strata.db"));
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let tenant_files = match var("STRATA_TENANT_FILES", "").as_str() {
        "" => default_tenants_dir(&path),
        dir => PathBuf::from(dir),
    };
    SqliteStore::open_with(&path, &tenant_files, Timestamp(now_ms())).map_err(|e| e.to_string())
}

/// The PostgreSQL store named by `STRATA_PG_URL`. The client keeps a runtime of its own, which
/// cannot start inside this process's, so the connection is made on a plain thread.
fn postgres_store() -> Result<PostgresStore, String> {
    let url = var("STRATA_PG_URL", "");
    if url.is_empty() {
        return Err("STRATA_STORE=postgres needs STRATA_PG_URL".into());
    }
    std::thread::spawn(move || PostgresStore::connect(&url, Timestamp(now_ms())))
        .join()
        .map_err(|_| "the PostgreSQL connection thread panicked".to_string())?
        .map_err(|e| e.to_string())
}

/// `strata-backend migrate-fleet [--max-failure-percent N]`: bring every tenant file up to this
/// binary's layout, print each tenant's status, and stop once failures pass `N` percent of the
/// fleet (default 0: at the first). A failed or unattempted tenant is a failed command.
fn migrate_fleet(args: &[String]) -> Result<(), String> {
    let mut percent: u8 = 0;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--max-failure-percent" => {
                percent = rest
                    .next()
                    .and_then(|v| v.parse::<u8>().ok())
                    .filter(|v| *v <= 100)
                    .ok_or("--max-failure-percent needs a whole number from 0 to 100")?;
            }
            other => return Err(format!("migrate-fleet: unknown argument {other:?}")),
        }
    }
    let report = sqlite_store()?
        .migrate_fleet(percent)
        .map_err(|e| e.to_string())?;
    print!("{}", report.render());
    if report.complete() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} tenants are not migrated",
            report.tenants.len() - report.ready(),
            report.tenants.len()
        ))
    }
}

/// Every setting the backend reads at start, checked before anything is opened or bound. Each
/// problem is recorded, and a start with any problem stops with all of them in one message
/// (RUN-1395): the store is opened only when the settings are sound.
fn start() -> Result<(Config, Arc<dyn Store>), String> {
    let mut problems = Problems::default();
    let addr = problems.check(listen_address());
    let service_token = var("STRATA_SERVICE_TOKEN", "");
    if service_token.len() < 24 {
        problems.push("STRATA_SERVICE_TOKEN must be set to at least 24 characters");
    }
    let adapter = var("STRATA_STORE", "sqlite");
    match adapter.as_str() {
        "memory" | "sqlite" => {}
        "postgres" => {
            if var("STRATA_PG_URL", "").is_empty() {
                problems.push("STRATA_STORE=postgres needs STRATA_PG_URL");
            }
        }
        other => problems.push(format!("STRATA_STORE: unknown adapter {other:?}")),
    }
    let dev = problems.check(development()).unwrap_or(false);
    problems.check(operator_token(&service_token));
    let policy = factors(&mut problems, &service_token, dev);
    let tenants_dir = problems.check(tenants_dir(dev));
    let mail = problems.check(mailer(dev));
    let federation = federation(&mut problems, dev);
    let session_ttl_ms = number_or(
        &mut problems,
        "STRATA_SESSION_TTL_MS",
        strata_backend::app::DEFAULT_SESSION_TTL_MS,
    );
    let session_idle_ms = number_or(
        &mut problems,
        "STRATA_SESSION_IDLE_MS",
        strata_backend::app::DEFAULT_SESSION_IDLE_MS,
    );
    let passkey_challenge_ttl_ms =
        number_or(&mut problems, "STRATA_PASSKEY_CHALLENGE_TTL_MS", 300_000);
    let link_ttl_ms = number_or(&mut problems, "STRATA_LINK_TTL_MS", 15 * 60_000);
    let limits = limits(&mut problems);
    problems.finish()?;
    let (Some(addr), Some(tenants_dir), Some(mail)) = (addr, tenants_dir, mail) else {
        return Err("internal: a setting was refused without its problem being recorded".into());
    };
    let store: Arc<dyn Store> = match adapter.as_str() {
        "memory" => Arc::new(MemoryStore::new()),
        "postgres" => Arc::new(postgres_store()?),
        _ => Arc::new(sqlite_store()?),
    };
    let cfg = Config {
        addr,
        service_token,
        dev,
        tenants_dir,
        lean_dir: PathBuf::from(var("STRATA_LEAN_DIR", "lean")),
        session_ttl_ms,
        session_idle_ms,
        throttle: Default::default(),
        passkey_challenge_ttl_ms,
        link_ttl_ms,
        mail,
        federation: Arc::new(federation),
        factors: policy,
        limits,
    };
    Ok((cfg, store))
}

/// `STRATA_BACKEND_ADDR`: a loopback address to listen on.
fn listen_address() -> Result<SocketAddr, String> {
    let addr: SocketAddr = var("STRATA_BACKEND_ADDR", "127.0.0.1:4101")
        .parse()
        .map_err(|e| format!("STRATA_BACKEND_ADDR: {e}"))?;
    if !addr.ip().is_loopback() {
        return Err(format!("the backend only listens on loopback, not {addr}"));
    }
    Ok(addr)
}

/// `strata-backend create-tenant --bundle <tenant.json> --owner <email> --origin <url> [--name
/// <owner name>]`: create a tenant on the backend running on this host, as the platform operator
/// (the first tenant of a deployment, for one). It posts to `/internal/platform/tenants` at
/// `STRATA_BACKEND_ADDR` with `STRATA_SERVICE_TOKEN` and `STRATA_OPERATOR_TOKEN`, and prints the
/// reply: the owner's login, and the first sign-in link when no message could be sent to them.
async fn create_tenant(args: &[String]) -> Result<(), String> {
    let mut bundle = None;
    let mut owner = None;
    let mut origin = None;
    let mut name = None;
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let value = || format!("{flag} needs a value");
        match flag.as_str() {
            "--bundle" => bundle = Some(rest.next().ok_or_else(value)?.clone()),
            "--owner" => owner = Some(rest.next().ok_or_else(value)?.clone()),
            "--origin" => origin = Some(rest.next().ok_or_else(value)?.clone()),
            "--name" => name = Some(rest.next().ok_or_else(value)?.clone()),
            other => return Err(format!("create-tenant: unknown argument {other:?}")),
        }
    }
    let usage = "usage: strata-backend create-tenant --bundle <tenant.json> --owner <email> --origin <https://host> [--name <owner name>]";
    let (Some(bundle), Some(owner), Some(origin)) = (bundle, owner, origin) else {
        return Err(usage.into());
    };
    let text = std::fs::read_to_string(&bundle).map_err(|e| format!("{bundle}: {e}"))?;
    let bundle: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{bundle}: {e}"))?;
    let addr = var("STRATA_BACKEND_ADDR", "127.0.0.1:4101");
    let service = var("STRATA_SERVICE_TOKEN", "");
    let operator = var("STRATA_OPERATOR_TOKEN", "");
    if service.is_empty() || operator.is_empty() {
        return Err("create-tenant needs STRATA_SERVICE_TOKEN and STRATA_OPERATOR_TOKEN".into());
    }
    let mut body = serde_json::json!({ "bundle": bundle, "owner_email": owner, "origin": origin });
    if let Some(name) = name {
        body["owner_name"] = serde_json::json!(name);
    }
    let reply = reqwest::Client::new()
        .post(format!("http://{addr}/internal/platform/tenants"))
        .header(strata_protocol::api::HEADER_SERVICE, service)
        .header(strata_protocol::api::HEADER_OPERATOR, operator)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("the backend at {addr} could not be reached: {e}"))?;
    let status = reply.status();
    let text = reply.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("the backend refused ({status}): {text}"));
    }
    println!("{text}");
    Ok(())
}

#[tokio::main]
async fn main() {
    strata_protocol::log::use_stdout();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("migrate-fleet") {
        server::exit_on_error("strata-backend", migrate_fleet(&args[1..]));
        return;
    }
    if args.first().map(String::as_str) == Some("create-tenant") {
        server::exit_on_error("strata-backend", create_tenant(&args[1..]).await);
        return;
    }
    let result = async {
        let (cfg, store) = start()?;
        let listener = server::bind(cfg.addr).await?;
        strata_backend::run(cfg, store, listener, server::interrupted()).await
    }
    .await;
    server::exit_on_error("strata-backend", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "service-token-0123456789abcdefghij";
    const KEY: &str = "factor-key-0123456789abcdefghijklmnop";

    fn run(dev: bool, key: &str, previous: &str) -> Result<FactorPolicy, String> {
        let mut policy = FactorPolicy::default();
        let mut problems = Problems::default();
        seal_keys(&mut policy, &mut problems, TOKEN, dev, key, previous);
        problems.finish().map(|()| policy)
    }

    #[test]
    fn several_missing_or_invalid_settings_are_reported_in_one_error() {
        let mut policy = FactorPolicy::default();
        let mut problems = Problems::default();
        problems.check::<()>(Err(unconfigured_mail()));
        seal_keys(&mut policy, &mut problems, TOKEN, false, "", "short");
        let err = problems.finish().unwrap_err();
        assert!(err.starts_with("3 configuration problems"), "{err}");
        assert!(err.contains("STRATA_SMTP_URL"), "{err}");
        assert!(err.contains("STRATA_FACTOR_KEY must be set"), "{err}");
        assert!(
            err.contains("STRATA_FACTOR_KEY_PREVIOUS must be at least"),
            "{err}"
        );
    }

    #[test]
    fn a_sound_configuration_produces_no_problem() {
        let mut problems = Problems::default();
        assert_eq!(problems.check(Ok::<u8, String>(1)), Some(1));
        assert!(problems.finish().is_ok());
    }

    #[test]
    fn outside_development_a_separate_long_factor_key_is_required() {
        assert!(run(false, "", "").is_err());
        assert!(run(false, TOKEN, "").is_err());
        assert!(run(false, "short", "").is_err());
        assert!(run(true, "", "").is_ok());
        assert!(run(false, KEY, "").is_ok());
    }

    #[test]
    fn an_operator_credential_must_be_long_and_must_not_be_the_service_token() {
        std::env::remove_var("STRATA_OPERATOR_TOKEN");
        assert!(operator_token(TOKEN).is_ok(), "none configured is allowed");
        std::env::set_var("STRATA_OPERATOR_TOKEN", "short");
        let short = operator_token(TOKEN).unwrap_err();
        assert!(short.contains("STRATA_OPERATOR_TOKEN"), "{short}");
        std::env::set_var("STRATA_OPERATOR_TOKEN", TOKEN);
        let same = operator_token(TOKEN).unwrap_err();
        assert!(same.contains("service token"), "{same}");
        std::env::set_var("STRATA_OPERATOR_TOKEN", KEY);
        assert!(operator_token(TOKEN).is_ok());
        std::env::remove_var("STRATA_OPERATOR_TOKEN");
    }

    #[test]
    fn previous_keys_are_kept_and_held_to_the_same_rules() {
        let policy = run(false, KEY, &format!("{KEY}-old, {KEY}-older")).unwrap();
        assert_eq!(policy.previous_seal_keys.len(), 2);
        assert_eq!(policy.seal_key, SealKey::derive(KEY));
        assert!(run(false, KEY, "short").is_err());
        assert!(run(false, KEY, TOKEN).is_err());
    }

    #[test]
    fn a_start_outside_development_without_mail_or_tenants_is_refused_with_a_named_reason() {
        let mail = unconfigured_mail();
        assert!(mail.contains("STRATA_SMTP_URL"), "{mail}");
        let missing = std::env::temp_dir().join("strata-no-such-tenants-directory");
        std::env::set_var("STRATA_TENANTS", &missing);
        let refused = tenants_dir(false).unwrap_err();
        assert!(refused.contains("STRATA_TENANTS"), "{refused}");
        assert!(
            tenants_dir(true).is_ok(),
            "development does not insist on it"
        );
        std::env::remove_var("STRATA_TENANTS");
    }

    #[cfg(not(feature = "development"))]
    #[test]
    fn development_mode_is_refused_by_a_build_without_the_feature() {
        std::env::set_var("STRATA_DEV", "1");
        let refused = development().unwrap_err();
        std::env::remove_var("STRATA_DEV");
        assert!(refused.contains("development"), "{refused}");
    }
}
