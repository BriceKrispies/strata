//! The read differential (SCL-004) through the memory store and SQLite; see
//! `strata_storage_api::conformance::read_differential`.

use std::path::Path;
use strata_kernel::Timestamp;
use strata_storage_api::conformance::read_differential::{agree, fixture, random};
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::Store;
use strata_storage_sqlite::SqliteStore;

fn memory() -> Box<dyn Store> {
    Box::new(MemoryStore::new())
}

fn sqlite() -> Box<dyn Store> {
    Box::new(SqliteStore::open_in_memory(Timestamp(0)).expect("an in-memory SQLite store opens"))
}

fn lean_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lean")
}

/// Verifies: SCL-004
#[test]
fn reads_run_the_same_on_the_kernel_the_memory_store_and_sqlite() {
    let text = fixture(&lean_dir());
    agree("the memory store", &memory, &text);
    agree("SQLite", &sqlite, &text);
}

/// Random sequences of the Lean differential's generator through both stores.
#[test]
fn random_reads_run_the_same_on_the_kernel_and_the_stores() {
    let cases = std::env::var("STRATA_STORE_DIFF_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(150);
    let text = random(cases);
    agree("the memory store", &memory, &text);
    agree("SQLite", &sqlite, &text);
}
