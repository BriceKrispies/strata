//! The PostgreSQL adapter passes the conformance suite against a real server.
//!
//! The server is named by `STRATA_PG_URL`, such as
//! `postgres://strata:strata@127.0.0.1:55432/strata`; the role must be allowed to create
//! databases. The test is ignored by default and runs with `--ignored`; without the variable that
//! run fails and says so: it never passes silently.
//!
//! Each store a test makes gets a database of its own, `strata_conf_<process>_<n>`, created for it,
//! so that no case sees another's data. The databases a previous run left are dropped before the
//! first one of this run is created.

use postgres::{Client, NoTls};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::sync::{Mutex, OnceLock};
use strata_kernel::testkit::*;
use strata_kernel::{ExistingData, Intent, Principal, Timestamp};
use strata_storage_api::{conformance, execute, SeededNonces, Store};
use strata_storage_postgres::PostgresStore;

/// The variable that names the server.
const URL_VARIABLE: &str = "STRATA_PG_URL";

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// Held while a database is created or dropped, so that this run's statements do not race.
static ADMIN: Mutex<()> = Mutex::new(());

/// The old databases are dropped once per run, before the first is created.
static CLEARED: OnceLock<()> = OnceLock::new();

/// The server's connection string, or a failure that names the variable.
fn server_url() -> String {
    match std::env::var(URL_VARIABLE) {
        Ok(url) if !url.trim().is_empty() => url,
        _ => panic!(
            "{URL_VARIABLE} is not set: these tests need a PostgreSQL server, named by a \
             connection string such as postgres://strata:strata@127.0.0.1:55432/strata"
        ),
    }
}

/// The connection string of `database` on the same server as `url`.
fn url_of_database(url: &str, database: &str) -> String {
    match url.find("://") {
        Some(scheme) => {
            let rest = &url[scheme + 3..];
            let (base, query) = match rest.find('?') {
                Some(q) => (&rest[..q], &rest[q..]),
                None => (rest, ""),
            };
            let host = match base.find('/') {
                Some(slash) => &base[..slash],
                None => base,
            };
            format!("{}{host}/{database}{query}", &url[..scheme + 3])
        }
        // A key=value string: a later key wins.
        None => format!("{url} dbname={database}"),
    }
}

fn admin(url: &str) -> Client {
    Client::connect(url, NoTls)
        .unwrap_or_else(|e| panic!("could not connect to the server named by {URL_VARIABLE}: {e}"))
}

/// Drop every `strata_conf_*` database a previous run left behind.
fn clear_old_databases(url: &str) {
    let mut client = admin(url);
    let names: Vec<String> = client
        .query(
            "SELECT datname::text FROM pg_database WHERE datname::text LIKE 'strata\\_conf\\_%'",
            &[],
        )
        .expect("the list of databases")
        .iter()
        .map(|row| row.get::<_, String>(0))
        .collect();
    for name in names {
        // The names are ours: lower-case letters, digits and `_`.
        if name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            if let Err(error) = client.batch_execute(&format!("DROP DATABASE IF EXISTS \"{name}\""))
            {
                eprintln!("could not drop {name}: {error}");
            }
        }
    }
}

/// A fresh database on the server, and a store connected to it.
fn fresh_store() -> PostgresStore {
    let url = fresh_database();
    PostgresStore::connect(&url, Timestamp(1))
        .unwrap_or_else(|e| panic!("could not connect a store to {url}: {e}"))
}

/// A fresh database on the server: its connection string.
fn fresh_database() -> String {
    let url = server_url();
    let name = {
        let _turn = ADMIN
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        CLEARED.get_or_init(|| clear_old_databases(&url));
        let name = format!(
            "strata_conf_{}_{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        );
        admin(&url)
            .batch_execute(&format!("CREATE DATABASE \"{name}\""))
            .unwrap_or_else(|e| panic!("could not create the database {name}: {e}"));
        name
    };
    url_of_database(&url, &name)
}

/// Verifies: STO-001, STO-002, STO-004, STO-020
///
/// The whole shared adapter suite (`conformance::adapter_suite`) on PostgreSQL: the same groups,
/// from the same code, that run on SQLite (`storage-sqlite/tests/sqlite.rs`). Each store it asks
/// for is a database of its own.
#[test]
#[ignore = "needs PostgreSQL: set STRATA_PG_URL and run with --ignored"]
fn postgres_passes_the_adapter_suite() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let spec = root.join("specifications/spec.jsonc");
    let lean = root.join("lean");
    let fresh = || Box::new(fresh_store()) as Box<dyn Store>;
    let shared = || Arc::new(fresh_store()) as Arc<dyn Store>;
    let seeded =
        |seed| Box::new(fresh_store().with_nonces(SeededNonces::shared(seed))) as Box<dyn Store>;
    let pair = || {
        let url = fresh_database();
        let connect = |at: i64| {
            PostgresStore::connect(&url, Timestamp(at))
                .unwrap_or_else(|e| panic!("could not connect a store to {url}: {e}"))
        };
        (
            Arc::new(connect(1)) as Arc<dyn Store>,
            Box::new(connect(2)) as Box<dyn Store>,
        )
    };
    conformance::adapter_suite(&conformance::Backend {
        name: "PostgreSQL",
        spec: &spec,
        lean: &lean,
        fresh: &fresh,
        fresh_shared: &shared,
        seeded: &seeded,
        pair: &pair,
    });
}

/// Verifies: STO-002
///
/// The generation is one small row: it is read from a tenant whose schema document cannot be read.
#[test]
#[ignore = "needs PostgreSQL: set STRATA_PG_URL and run with --ignored"]
fn the_generation_is_read_from_a_tenant_with_an_unreadable_schema() {
    let url = fresh_database();
    let store = PostgresStore::connect(&url, Timestamp(1)).expect("a store");
    let alpha = tenant_id("alpha");
    execute(
        &store,
        &Intent::CreateTenant {
            name: "alpha".into(),
            owner: principal_id("alpha:owner"),
        },
        &ctx("alpha", Principal::System, 10),
    )
    .unwrap();
    execute(
        &store,
        &Intent::ChangeSchema {
            changes: notes_schema(),
            expected_version: None,
            existing: ExistingData::Reject,
        },
        &ctx("alpha", Principal::User(principal_id("alpha:owner")), 11),
    )
    .unwrap();
    let held = store.generation(&alpha).unwrap().expect("alpha has one");
    let schema = store
        .tenant_schema_of(&alpha)
        .unwrap()
        .expect("the tenant has a schema");
    admin(&url)
        .batch_execute(&format!(
            "UPDATE \"{schema}\".tenant SET schema = 'not json'"
        ))
        .expect("the schema document is damaged");
    assert!(
        store.load(&alpha, &[]).is_err(),
        "the schema document is unreadable"
    );
    assert_eq!(store.generation(&alpha).unwrap(), Some(held));
}
