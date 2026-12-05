//! Contended writes to one tenant, run for real and under a simulator of the same code.
//!
//! The question it answers: when `n` requests update the same record at the same moment, how many
//! commit, how many retries do they take, how many give up after the last retry, and how long do
//! they take? The **real** run starts `n` OS threads on a barrier and has each call
//! `strata_backend::ops::run_intent` (the function every request handler calls once the caller is
//! authenticated) over the store stack a deployed backend builds: `SealedStore` over
//! `ResidentStore` over `SqliteStore` on a database file on disk. The **simulated** run is the same
//! code, under [`sim`]. Neither runs the HTTP layer, the per-tenant admission limit, the outbox or
//! sessions; see README.md.

pub mod sim;
pub mod sim_store;

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use strata_backend::app::{App, Config, Shared, RESIDENT_BUDGET_BYTES};
use strata_backend::ops;
use strata_kernel::testkit::{ctx, field, notes_schema, object, principal_id, tenant_id, text};
use strata_kernel::{ExistingData, Intent, Output, Principal, RecordId, Timestamp};
use strata_storage_api::{resident::ResidentStore, Store};
use strata_storage_sqlite::{default_tenants_dir, SqliteStore};

/// The configuration of the backend under test: the simulator's, with the defaults for limits.
pub fn config() -> Config {
    Config {
        addr: "127.0.0.1:0".parse().unwrap(),
        service_token: "contention-lab-service-token-0123456789".into(),
        dev: false,
        tenants_dir: PathBuf::new(),
        lean_dir: PathBuf::new(),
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

/// A fresh SQLite database file (and tenant directory) at `path`.
pub fn fresh_store(path: &Path) -> Arc<dyn Store> {
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    let _ = std::fs::remove_dir_all(default_tenants_dir(path));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    Arc::new(SqliteStore::open(path, Timestamp(1)).expect("the database opens"))
}

/// The process as deployed: [`App::new`].
pub fn real_app(store: Arc<dyn Store>) -> Shared {
    App::new(config(), store)
}

/// The process under the simulator (and while recording a profile): the same, with
/// [`sim_store::SimStore`] between the sealed store and the working set, and
/// [`sim_store::IoProbe`] directly around the adapter.
pub fn simulated_app(store: Arc<dyn Store>) -> Shared {
    let mut app = simulated_app_with_writer(store);
    // The simulator runs one task at a time and switches only at store gates and pauses; a
    // caller waiting for its tenant writer reaches neither, so it would hold the baton while the
    // leader waits for it. Under the simulator each intent is decided on its own (the optimistic
    // path, `STRATA_TENANT_WRITER=off`).
    Arc::get_mut(&mut app)
        .expect("a new app has no other owner")
        .writers = strata_backend::writer::Writers::new(false);
    app
}

fn simulated_app_with_writer(store: Arc<dyn Store>) -> Shared {
    App::new_over_working_set(
        config(),
        |store| {
            Arc::new(sim_store::SimStore {
                inner: Arc::new(ResidentStore::new(
                    Arc::new(sim_store::IoProbe { inner: store }),
                    RESIDENT_BUDGET_BYTES,
                )),
            })
        },
        store,
    )
}

fn owner() -> Principal {
    Principal::User(principal_id("alpha:owner"))
}

/// Create tenant `alpha` with the notes schema and one note; the id of the note.
pub fn install(app: &App) -> RecordId {
    let run = |intent: Intent, who: Principal, now: i64| {
        ops::run_intent(app, &ctx("alpha", who, now), &intent, false)
            .unwrap_or_else(|e| panic!("installing: {:?}", e.0))
    };
    run(
        Intent::CreateTenant {
            name: "alpha".into(),
            owner: principal_id("alpha:owner"),
        },
        Principal::System,
        10,
    );
    run(
        Intent::ChangeSchema {
            changes: notes_schema(),
            expected_version: None,
            existing: ExistingData::Reject,
        },
        owner(),
        11,
    );
    let created = run(
        strata_kernel::testkit::new_note("Contended", "contended"),
        owner(),
        12,
    );
    match created.transition.output {
        Output::Record { id, .. } => id,
        other => panic!("creating the note answered {other:?}"),
    }
}

/// What one request ended with.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// `ok`, or the error code of the refusal.
    pub result: String,
    /// Lost races that were decided again, when it committed.
    pub conflicts: Option<usize>,
}

/// Request `i`: the owner sets the note's title, with no expected version (so only the tenant's
/// revision guard can make two such requests conflict).
pub fn update(app: &App, note: RecordId, i: usize) -> Outcome {
    let intent = Intent::UpdateRecord {
        object: object("note"),
        id: note,
        fields: BTreeMap::from([(field("title"), text(&format!("title {i}")))]),
        expected_version: None,
    };
    let context = ctx("alpha", owner(), 1_000_000 + i as i64);
    match ops::run_intent(app, &context, &intent, false) {
        Ok(done) => Outcome {
            result: "ok".into(),
            conflicts: Some(done.conflicts),
        },
        Err(error) => Outcome {
            result: format!("{:?}", error.0.code),
            conflicts: None,
        },
    }
}

/// The tenant's revision after the run: one per committed change.
pub fn revision(app: &App) -> u64 {
    app.store
        .load(&tenant_id("alpha"), &[])
        .ok()
        .and_then(|s| s.tenant.map(|t| t.revision.0))
        .unwrap_or(0)
}

fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// The summary of one run: counts by result, the distribution of retries among commits, and
/// latency percentiles in milliseconds.
pub fn summarise(outcomes: &[Outcome], latencies_ns: &[u64]) -> Value {
    let mut results: BTreeMap<&str, usize> = BTreeMap::new();
    let mut retries: BTreeMap<usize, usize> = BTreeMap::new();
    for o in outcomes {
        *results.entry(o.result.as_str()).or_default() += 1;
        if let Some(c) = o.conflicts {
            *retries.entry(c).or_default() += 1;
        }
    }
    let mut sorted = latencies_ns.to_vec();
    sorted.sort_unstable();
    let ms = |ns: u64| (ns as f64 / 1e6 * 100.0).round() / 100.0;
    let failed = outcomes.iter().filter(|o| o.result != "ok").count();
    json!({
        "n": outcomes.len(),
        "results": results,
        "failed_fraction": failed as f64 / outcomes.len() as f64,
        "retries_of_commits": retries.iter().map(|(k, v)| (k.to_string(), *v)).collect::<BTreeMap<_,_>>(),
        "latency_ms": {
            "p50": ms(percentile(&sorted, 50.0)),
            "p90": ms(percentile(&sorted, 90.0)),
            "p99": ms(percentile(&sorted, 99.0)),
            "max": ms(*sorted.last().unwrap_or(&0)),
        },
    })
}
