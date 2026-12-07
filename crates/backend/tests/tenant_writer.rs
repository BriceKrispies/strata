//! The tenant writers (D-PERF-1) in a running app: concurrent requests of one tenant are decided
//! one after another and committed in shared write transactions, and two apps over one store take
//! the tenant from each other without losing or doubling a write.

use std::path::PathBuf;
use std::sync::Arc;
use strata_backend::app::{App, Config, Shared};
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::{execute, Store};

const TENANT: &str = "alpha";

fn config() -> Config {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        service_token: "test-service-token-0123456789abcdef".into(),
        dev: true,
        tenants_dir: root.join("tenants"),
        lean_dir: root.join("lean"),
        session_ttl_ms: 3_600_000,
        session_idle_ms: 3_600_000,
        throttle: Default::default(),
        passkey_challenge_ttl_ms: 300_000,
        link_ttl_ms: 900_000,
        mail: Arc::new(strata_backend::mail::DevSink::memory()),
        federation: Arc::new(strata_backend::signin::oidc::Federation::none()),
        factors: Default::default(),
        limits: Default::default(),
    }
}

/// A memory store with the notes tenant of the kernel's fixture world.
fn notes_store() -> Arc<MemoryStore> {
    let store = Arc::new(MemoryStore::new());
    let owner = principal_id("alpha:owner");
    let mut now = 1_000;
    let mut run = |principal: Principal, intent: Intent| {
        now += 1;
        execute(store.as_ref(), &intent, &ctx(TENANT, principal, now)).expect("fixture intent");
    };
    run(
        Principal::System,
        Intent::CreateTenant {
            name: TENANT.into(),
            owner: owner.clone(),
        },
    );
    let owner = Principal::User(owner);
    run(
        owner.clone(),
        Intent::ChangeSchema {
            changes: notes_schema(),
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    run(
        owner,
        Intent::AssignRole {
            principal: principal_id("alpha:writer1"),
            role: role("writer"),
        },
    );
    store
}

fn notes(store: &dyn Store) -> usize {
    let loaded = store.load_complete_at(&tenant_id(TENANT)).expect("loads");
    serde_json::to_value(&loaded.state.tenant)
        .unwrap()
        .to_string()
        .matches("\"slug\"")
        .count()
}

/// Each of `threads` threads creates `each` notes through one of `apps`, in turn.
fn burst(apps: &[Shared], threads: usize, each: usize) -> Vec<String> {
    let handles: Vec<_> = (0..threads)
        .map(|t| {
            let app = apps[t % apps.len()].clone();
            std::thread::spawn(move || {
                (0..each)
                    .filter_map(|i| {
                        let intent = new_note(&format!("t{t}-{i}"), &format!("s{t}-{i}"));
                        let c = ctx(
                            TENANT,
                            user("alpha:writer1"),
                            10_000 + (t * each + i) as i64,
                        );
                        strata_backend::ops::run_intent_unaudited(&app, &c, &intent, false)
                            .err()
                            .map(|e| format!("{e:?}"))
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect()
}

/// Verifies: TWR-002, TWR-012
#[test]
fn concurrent_requests_of_a_tenant_share_write_transactions() {
    let store = notes_store();
    let before = notes(store.as_ref());
    let app = App::new(config(), store.clone());
    assert!(app.writers.enabled());
    let failures = burst(&[app.clone()], 16, 20);
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(notes(store.as_ref()), before + 320);
    let stats = app.writers.stats();
    assert_eq!(stats.intents, 320);
    assert!(stats.transactions <= stats.intents, "{stats:?}");
    assert_eq!(stats.takeovers, 1, "{stats:?}");
    eprintln!("tenant writer: {stats:?}");
}

/// Verifies: TWR-012
///
/// Two processes serving one tenant (a routing fault): every intent is answered once, committed
/// or refused as a conflict, and neither is lost nor doubled. The fence at commit time itself is
/// checked in crates/ws-bench/tests/writer_faults.rs.
#[test]
fn two_apps_over_one_store_take_the_tenant_from_each_other_safely() {
    let store = notes_store();
    let before = notes(store.as_ref());
    let apps = [
        App::new(config(), store.clone()),
        App::new(config(), store.clone()),
    ];
    let failures = burst(&apps, 8, 15);
    // Every intent is committed once or answered as not committed, never lost or doubled. A
    // writer fenced off by the other decides its intents again and then leaves the tenant to it
    // for a while, committing optimistically: an intent can then only be refused as a conflict
    // (the optimistic guard's retries ran out), which the caller may send again.
    let committed = notes(store.as_ref()) - before;
    assert_eq!(committed + failures.len(), 120, "{failures:?}");
    assert!(
        failures.iter().all(|f| f.contains("Conflict")),
        "{failures:?}"
    );
    assert!(failures.len() <= 12, "too many conflicts: {failures:?}");
    let fenced: u64 = apps.iter().map(|a| a.writers.stats().fenced).sum();
    let takeovers: u64 = apps.iter().map(|a| a.writers.stats().takeovers).sum();
    eprintln!(
        "two writers: {fenced} fenced batches, {takeovers} takeovers, {} conflicts",
        failures.len()
    );
    assert!(
        takeovers <= 4,
        "the writers fenced each other off in turn: {takeovers} takeovers"
    );
}
