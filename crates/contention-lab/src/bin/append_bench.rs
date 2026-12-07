//! The cost of one append to a tenant's log in the one-writer design (D-PERF-1): a batch of `k`
//! entries written in one SQLite transaction and made durable by its commit, on a database opened as
//! the runtime opens its own (WAL, `synchronous = FULL`; crates/runtime/src/sqlite.rs).
//!
//! The design is not built, so this measures the storage step it rests on, not the design: one row per
//! entry (tenant, sequence number, an opaque entry of `size` bytes) in a table with a primary key. For
//! each batch size and entry size it prints one JSON line with every sample's wall and CPU time. The
//! batch sizes are measured in shuffled rounds on a table that already holds 20,000 entries.
//!
//! usage: append_bench <dir> [--reps N]
use rusqlite::{params, Connection};
use std::time::Instant;

#[cfg(unix)]
fn cpu_ns() -> u64 {
    let t = rustix::time::clock_gettime(rustix::time::ClockId::ThreadCPUTime);
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

/// STOPGAP (WG-6455): the lab measures I/O as wall time minus thread CPU time, and there is no
/// thread CPU clock here without unsafe code, which the workspace forbids. It refuses rather than
/// report a wrong split; the crate builds so the workspace tests run on this platform.
#[cfg(not(unix))]
fn cpu_ns() -> u64 {
    panic!("the contention lab needs a thread CPU clock, which it has only on Unix (WG-6455)")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).expect("usage: append_bench <dir> [--reps N]");
    let reps: usize = args
        .iter()
        .position(|a| a == "--reps")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.parse().unwrap())
        .unwrap_or(200);
    for &size in &[512usize, 2048, 8192] {
        let path = format!("{dir}/append-{size}.db");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(format!("{path}-wal"));
        let _ = std::fs::remove_file(format!("{path}-shm"));
        let conn = Connection::open(&path).unwrap();
        let mode: String = conn
            .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
            .unwrap();
        assert!(mode.eq_ignore_ascii_case("wal"));
        conn.pragma_update(None, "synchronous", "FULL").unwrap();
        conn.execute_batch("CREATE TABLE log (tenant TEXT NOT NULL, seq INTEGER NOT NULL, entry BLOB NOT NULL, PRIMARY KEY (tenant, seq)) WITHOUT ROWID").unwrap();
        let entry: Vec<u8> = (0..size).map(|i| (i * 31 % 251) as u8).collect();
        // A table that already holds entries (so the first batch size measured does not run on an empty
        // one), then rounds in which every batch size is measured once, in a shuffled order: no size is
        // measured all at once while the WAL is at one particular size.
        let mut seq: i64 = 0;
        {
            let tx = conn.unchecked_transaction().unwrap();
            {
                let mut st = tx
                    .prepare_cached("INSERT INTO log (tenant, seq, entry) VALUES ('t', ?1, ?2)")
                    .unwrap();
                for _ in 0..20_000 {
                    seq += 1;
                    st.execute(params![seq, entry]).unwrap();
                }
            }
            tx.commit().unwrap();
        }
        let ks = [1usize, 2, 4, 8, 16, 32, 64, 128, 256];
        let mut samples: Vec<Vec<[u64; 2]>> = vec![Vec::with_capacity(reps); ks.len()];
        let mut rng: u64 = 4741;
        for round in 0..reps + 10 {
            let mut order: Vec<usize> = (0..ks.len()).collect();
            for i in (1..order.len()).rev() {
                rng = rng
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                order.swap(i, (rng >> 33) as usize % (i + 1));
            }
            for &ix in &order {
                let k = ks[ix];
                let w0 = Instant::now();
                let c0 = cpu_ns();
                let tx = conn.unchecked_transaction().unwrap();
                {
                    let mut st = tx
                        .prepare_cached("INSERT INTO log (tenant, seq, entry) VALUES ('t', ?1, ?2)")
                        .unwrap();
                    for _ in 0..k {
                        seq += 1;
                        st.execute(params![seq, entry]).unwrap();
                    }
                }
                tx.commit().unwrap();
                let cpu = cpu_ns() - c0;
                let wall = w0.elapsed().as_nanos() as u64;
                if round >= 10 {
                    samples[ix].push([cpu, wall]); // the first ten rounds warm the cache and are left out
                }
            }
        }
        for (ix, &k) in ks.iter().enumerate() {
            println!(
                "{}",
                serde_json::json!({"entry_bytes": size, "batch": k, "reps": reps, "samples_cpu_wall_ns": samples[ix]})
            );
        }
    }
}
