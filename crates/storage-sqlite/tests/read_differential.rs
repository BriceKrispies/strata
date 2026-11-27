//! The read differential (SCL-004) through the memory store and SQLite: in memory, on disk and
//! reopened before every read, and behind the resident cache production uses; see
//! `strata_storage_api::conformance::read_differential`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use strata_kernel::Timestamp;
use strata_storage_api::conformance::read_differential::{
    agree, agree_with, fixture, index_pages_follow_the_need, random, StoreEngine,
};
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::resident::ResidentStore;
use strata_storage_api::Store;
use strata_storage_sqlite::SqliteStore;

fn memory() -> Box<dyn Store> {
    Box::new(MemoryStore::new())
}

fn sqlite() -> Box<dyn Store> {
    Box::new(SqliteStore::open_in_memory(Timestamp(0)).expect("an in-memory SQLite store opens"))
}

/// SQLite behind the resident cache, with a budget small enough that records are evicted.
fn resident() -> Box<dyn Store> {
    let inner: Arc<dyn Store> = Arc::new(SqliteStore::open_in_memory(Timestamp(0)).expect("opens"));
    Box::new(ResidentStore::new(inner, 64 * 1024))
}

fn lean_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lean")
}

/// A directory of this process for one test's on-disk store.
fn disk_dir(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("strata-read-diff-{}-{name}", std::process::id()))
}

fn open_on_disk(dir: &Path) -> Box<dyn Store> {
    Box::new(
        SqliteStore::open(&dir.join("strata.db"), Timestamp(0))
            .expect("an on-disk SQLite store opens"),
    )
}

/// Every engine of this crate on one scenario file. The on-disk store is made empty at the start
/// of each scenario and reopened from its files before every read.
fn agree_everywhere(text: &str, name: &str) {
    agree("the memory store", &memory, text);
    agree("SQLite", &sqlite, text);
    agree("SQLite behind the resident cache", &resident, text);
    let dir = disk_dir(name);
    let make = || {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the store directory is made");
        open_on_disk(&dir)
    };
    let reopen = || open_on_disk(&dir);
    agree_with(
        "SQLite on disk, reopened before every read",
        StoreEngine::new(&make).reopening(&reopen),
        text,
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Stage a crash in the middle of an index rebuild in every tenant file of the store in `dir`: the mark that asks
/// for one is set, half the record index is gone and the order keys are lost, and the pair index is
/// as a file whose queries were defined before it existed. The next open must rebuild both.
fn crash_mid_rebuild(dir: &Path) {
    let tenants = strata_storage_sqlite::default_tenants_dir(&dir.join("strata.db"));
    for entry in std::fs::read_dir(tenants).expect("the tenant directory lists") {
        let path = entry.expect("a directory entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("db") {
            continue;
        }
        let conn = rusqlite::Connection::open(&path).expect("the file opens");
        let tenant: bool = conn
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'record_index_rebuild')",
                [],
                |r| r.get(0),
            )
            .expect("the file's tables are listed");
        if tenant {
            conn.execute_batch(
                "DELETE FROM record_index WHERE id % 2 = 0;
                 UPDATE record_index SET ord = NULL, kind = NULL;
                 INSERT INTO record_index_rebuild (pending) VALUES (1);
                 DELETE FROM record_pair_index;
                 DELETE FROM record_pairs;",
            )
            .expect("the crash is staged");
        }
    }
}

/// Reads after a crash mid-rebuild, staged before every reopen, print what the kernel prints.
#[test]
fn reads_after_a_crash_mid_rebuild_run_the_same() {
    let dir = disk_dir("crash");
    let make = || {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the store directory is made");
        open_on_disk(&dir)
    };
    let reopen = || {
        crash_mid_rebuild(&dir);
        open_on_disk(&dir)
    };
    let text = format!("{}{}", fixture(&lean_dir()), random(40));
    agree_with(
        "SQLite on disk, reopened after a crash mid-rebuild before every read",
        StoreEngine::new(&make).reopening(&reopen),
        &text,
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Verifies: SCL-004
#[test]
fn reads_run_the_same_on_the_kernel_the_memory_store_and_sqlite() {
    agree_everywhere(&fixture(&lean_dir()), "fixture");
}

/// Every store's index pages hold exactly what the Need names, which the read differential
/// cannot see.
#[test]
fn index_pages_hold_exactly_what_the_need_names() {
    index_pages_follow_the_need(&memory);
    index_pages_follow_the_need(&sqlite);
    index_pages_follow_the_need(&resident);
    let dir = disk_dir("index-pages");
    let make = || {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the store directory is made");
        open_on_disk(&dir)
    };
    index_pages_follow_the_need(&make);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Random sequences of the Lean differential's generator through every store.
#[test]
fn random_reads_run_the_same_on_the_kernel_and_the_stores() {
    let cases = std::env::var("STRATA_STORE_DIFF_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(150);
    agree_everywhere(&random(cases), "random");
}
