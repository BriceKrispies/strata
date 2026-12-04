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
/// of each scenario and reopened from its files before every read. Returns how many aggregates
/// each engine followed past their first Needs.
fn agree_everywhere(text: &str, name: &str) -> Vec<(&'static str, usize)> {
    let mut followed = vec![
        ("the memory store", agree("the memory store", &memory, text)),
        ("SQLite", agree("SQLite", &sqlite, text)),
        (
            "SQLite behind the resident cache",
            agree("SQLite behind the resident cache", &resident, text),
        ),
    ];
    let dir = disk_dir(name);
    let make = || {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the store directory is made");
        open_on_disk(&dir)
    };
    let reopen = || open_on_disk(&dir);
    let on_disk = agree_with(
        "SQLite on disk, reopened before every read",
        StoreEngine::new(&make).reopening(&reopen),
        text,
    );
    followed.push(("SQLite on disk", on_disk));
    let _ = std::fs::remove_dir_all(&dir);
    followed
}

/// The tenant files of the on-disk store in `dir`.
fn tenant_files(dir: &Path) -> Vec<PathBuf> {
    let tenants = strata_storage_sqlite::default_tenants_dir(&dir.join("strata.db"));
    let mut files: Vec<PathBuf> = std::fs::read_dir(tenants)
        .expect("the tenant directory lists")
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("db"))
        .collect();
    files.sort();
    files
}

/// Every row of the record index, the pair index, its pairs and the rebuild mark, per tenant file.
fn index_tables(dir: &Path) -> Vec<(PathBuf, Vec<String>)> {
    let tables = [
        "SELECT 'mark', quote(pending) FROM record_index_rebuild",
        "SELECT 'index', object || '|' || field || '|' || value || '|' || id || '|' || quote(kind)
             || '|' || quote(ord) FROM record_index ORDER BY object, field, value, id",
        "SELECT 'pairs', object || '|' || field || '|' || attr FROM record_pairs
             ORDER BY object, field, attr",
        "SELECT 'pair', object || '|' || field || '|' || attr || '|' || value || '|' || id || '|'
             || quote(kind) || '|' || quote(ord) FROM record_pair_index
             ORDER BY object, field, attr, value, id",
    ];
    tenant_files(dir)
        .into_iter()
        .map(|path| {
            let conn = rusqlite::Connection::open(&path).expect("the file opens");
            let mut rows = Vec::new();
            for sql in tables {
                let mut statement = conn.prepare(sql).expect("the index tables exist");
                let found = statement
                    .query_map([], |r| {
                        Ok(format!(
                            "{} {}",
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?
                        ))
                    })
                    .expect("the rows read");
                rows.extend(found.map(|row| row.expect("a row")));
            }
            (path, rows)
        })
        .collect()
}

/// Leave every tenant file of the store in `dir` as a crash can: before the open that rebuilds it
/// commits, the file holds what the migrations wrote and the mark. `kind` picks the state: the record
/// index as migration 16 leaves it (rows without their order keys, the mark set); the pair tables as
/// their migration leaves them, with queries already defined (no pair and no row); or both.
fn crash_mid_rebuild(dir: &Path, kind: usize) {
    let record_index = "UPDATE record_index SET kind = NULL, ord = NULL;
        DELETE FROM record_index_rebuild;
        INSERT INTO record_index_rebuild (pending) VALUES (1);";
    let pairs = "DELETE FROM record_pair_index; DELETE FROM record_pairs;";
    let sql = match kind % 3 {
        0 => record_index.to_string(),
        1 => pairs.to_string(),
        _ => format!("{record_index}{pairs}"),
    };
    for path in tenant_files(dir) {
        let conn = rusqlite::Connection::open(&path).expect("the file opens");
        conn.execute_batch(&sql).expect("the crash is staged");
    }
}

/// Reads after a crash mid-rebuild, staged before every reopen, print what the kernel prints, and
/// the open that follows rebuilds the record index and the pair index to exactly the rows the
/// commits wrote: what the pages are read from, which the reads alone cannot all see (a pair page
/// without its pair is answered by a scan).
#[test]
fn reads_after_a_crash_mid_rebuild_run_the_same() {
    use std::cell::Cell;
    let dir = disk_dir("crash");
    let make = || {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the store directory is made");
        open_on_disk(&dir)
    };
    let crashes = Cell::new(0usize);
    let reopen = || {
        let written = index_tables(&dir);
        crash_mid_rebuild(&dir, crashes.get());
        crashes.set(crashes.get() + 1);
        let store = open_on_disk(&dir);
        for (path, _) in &written {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .expect("a file name");
            let tenant = strata_kernel::TenantId::new(stem).expect("a tenant id");
            store.load(&tenant, &[]).expect("the tenant opens");
        }
        let rebuilt = index_tables(&dir);
        assert!(
            rebuilt == written,
            "the open after crash {} rebuilt other index rows",
            crashes.get()
        );
        store
    };
    let text = format!("{}{}", fixture(&lean_dir()), random(40));
    agree_with(
        "SQLite on disk, reopened after a crash mid-rebuild before every read",
        StoreEngine::new(&make).reopening(&reopen),
        &text,
    );
    assert!(
        crashes.get() > 100,
        "only {} crashes were staged",
        crashes.get()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The record index and the pair index hold a row for a name whose key is at the limit (240
/// bytes) and none for one a byte past it (KRN-2525, KRN-2921). A missing row the reads cannot
/// see when a scan answers in its place, so the rows are read from the file.
#[test]
fn index_rows_stop_at_the_key_limit() {
    let dir = disk_dir("key-limit");
    let make = || {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the store directory is made");
        open_on_disk(&dir)
    };
    // `{"Str":"k…"}` is ten bytes more than the name: keys of 239, 240 and 241 bytes.
    let text: String = [229, 230, 231]
        .iter()
        .map(|n| format!("op 1 100 create 1=s*{n}:k 2=i:{n}\n"))
        .collect();
    agree("SQLite on disk", &make, &text);
    let t1 = tenant_files(&dir)
        .into_iter()
        .find(|path| path.file_stem().and_then(|s| s.to_str()) == Some("t1"))
        .expect("tenant 1 has a file");
    let conn = rusqlite::Connection::open(&t1).expect("the file opens");
    for (table, pair) in [
        ("record_index", ""),
        ("record_pair_index", " AND attr = 'f02'"),
    ] {
        let sql = format!(
            "SELECT length(value) FROM {table} WHERE field = 'f01'{pair}
             AND value LIKE '{{\"Str\":\"kkkk%' ORDER BY length(value)"
        );
        let mut statement = conn.prepare(&sql).expect("the table exists");
        let lengths: Vec<i64> = statement
            .query_map([], |r| r.get(0))
            .expect("the rows read")
            .map(|row| row.expect("a row"))
            .collect();
        assert_eq!(lengths, vec![239, 240], "the keys {table} holds");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Verifies: SCL-004
#[test]
fn reads_run_the_same_on_the_kernel_the_memory_store_and_sqlite() {
    agree_everywhere(&fixture(&lean_dir()), "fixture");
}

/// Every store's index pages hold exactly what the StateNeed names, which the read differential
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
    // Every engine ran the follow-up round of the aggregate loop (`q_mine_agg`).
    for (engine, followed) in agree_everywhere(&random(cases), "random") {
        eprintln!("{engine}: {followed} aggregates loaded the records the kernel named as missing");
        assert!(
            followed > cases / 2,
            "{engine} followed only {followed} aggregates"
        );
    }
}
