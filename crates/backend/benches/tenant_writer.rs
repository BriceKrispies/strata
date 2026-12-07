//! TWR-009: the writes one tenant sustains through its writer (D-PERF-1), and the latency of a
//! confirmed commit.
//!
//! `cargo bench -p strata-backend --features development --bench tenant_writer` runs, on the
//! in-memory store, `TWR009_THREADS` callers (default 64) that create notes in one tenant for
//! `TWR009_SECONDS` (default 5), through the tenant writer and then with it off, and prints one
//! JSON line per mode: writes per second, the 50th and 99th percentile of the latency in
//! milliseconds, the write transactions taken, and whether the bound of TWR-009 (5,000 writes per
//! second with p99 within 50 ms) is met. The in-memory store has no durable write, so this
//! measures the writer and the kernel, not a database: run it against Postgres for the bound.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use strata_backend::app::{App, Config};
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_storage_api::execute;
use strata_storage_api::memory::MemoryStore;

const TENANT: &str = "alpha";

fn config() -> Config {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        service_token: "bench-service-token-0123456789abcdef".into(),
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

fn store() -> Arc<MemoryStore> {
    let store = Arc::new(MemoryStore::new());
    let owner = principal_id("alpha:owner");
    let steps = [
        (
            Principal::System,
            Intent::CreateTenant {
                name: TENANT.into(),
                owner: owner.clone(),
            },
        ),
        (
            Principal::User(owner.clone()),
            Intent::ChangeSchema {
                changes: notes_schema(),
                expected_version: None,
                existing: ExistingData::Reject,
            },
        ),
        (
            Principal::User(owner),
            Intent::AssignRole {
                principal: principal_id("alpha:writer1"),
                role: role("writer"),
            },
        ),
    ];
    for (i, (principal, intent)) in steps.into_iter().enumerate() {
        execute(
            store.as_ref(),
            &intent,
            &ctx(TENANT, principal, 1_000 + i as i64),
        )
        .unwrap();
    }
    store
}

fn run(writer: bool, threads: usize, seconds: u64) {
    let mut app = App::new(config(), store());
    Arc::get_mut(&mut app).expect("only handle").writers =
        strata_backend::writer::Writers::new(writer);
    let stop = Arc::new(AtomicBool::new(false));
    let failed = Arc::new(AtomicU64::new(0));
    let latencies = Arc::new(Mutex::new(Vec::<f64>::new()));
    let handles: Vec<_> = (0..threads)
        .map(|t| {
            let (app, stop, failed, latencies) =
                (app.clone(), stop.clone(), failed.clone(), latencies.clone());
            std::thread::spawn(move || {
                let mut mine = Vec::new();
                let mut i = 0u64;
                while !stop.load(Ordering::Relaxed) {
                    let intent = new_note(&format!("t{t}-{i}"), &format!("s{t}-{i}"));
                    let c = ctx(TENANT, user("alpha:writer1"), 10_000 + i as i64);
                    let start = Instant::now();
                    if strata_backend::ops::run_intent_unaudited(&app, &c, &intent, false).is_err()
                    {
                        failed.fetch_add(1, Ordering::Relaxed);
                    }
                    mine.push(start.elapsed().as_secs_f64() * 1e3);
                    i += 1;
                }
                latencies.lock().unwrap().extend(mine);
            })
        })
        .collect();
    std::thread::sleep(Duration::from_secs(seconds));
    stop.store(true, Ordering::Relaxed);
    for h in handles {
        h.join().unwrap();
    }
    let mut times = latencies.lock().unwrap().clone();
    times.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f64| times[((times.len() as f64 * q) as usize).min(times.len() - 1)];
    let failed = failed.load(Ordering::Relaxed);
    let rate = (times.len() as u64 - failed) as f64 / seconds as f64;
    let stats = app.writers.stats();
    println!(
        "{{\"bench\":\"twr-009\",\"writer\":{writer},\"threads\":{threads},\"writes_per_s\":{rate:.0},\"failed\":{failed},\"p50_ms\":{:.2},\"p99_ms\":{:.2},\"transactions\":{},\"met\":{}}}",
        at(0.5),
        at(0.99),
        stats.transactions,
        rate >= 5_000.0 && at(0.99) <= 50.0
    );
}

fn main() {
    let env = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let threads = env("TWR009_THREADS", 64) as usize;
    let seconds = env("TWR009_SECONDS", 5);
    run(true, threads, seconds);
    run(false, threads, seconds);
}
