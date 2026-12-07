//! TWR-008: the cost of applying a delta to a tenant of 1,000,000 records (D-PERF-3).
//!
//! `cargo bench -p strata-kernel --bench apply_delta` prints one JSON line: the 50th and 99th
//! percentiles in microseconds over the samples, and whether the bound of TWR-008 (50 µs at the
//! 99th percentile) is met. `TWR008_RECORDS` changes the size of the tenant.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;
use strata_kernel::testkit::*;
use strata_kernel::{apply_delta, DeltaOp, Record, RecordId, StateDelta};

const BOUND_US: f64 = 50.0;
const SAMPLES: usize = 200;

fn main() {
    let records: u64 = std::env::var("TWR008_RECORDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(1_000_000);
    let world = notes_world();
    let tenant = tenant_id("alpha");
    let mut state = (*world.tenants[&tenant]).clone();
    let note = object("note");
    let record = |id: u64| Record {
        id: RecordId(id),
        object: note.clone(),
        version: 1,
        created_by: None,
        created_at: strata_kernel::Timestamp(1_000),
        updated_at: strata_kernel::Timestamp(1_000),
        fields: BTreeMap::from([
            (field("title"), text(&format!("title {id}"))),
            (field("slug"), text(&format!("slug-{id}"))),
        ]),
    };
    let built = Instant::now();
    let notes: BTreeMap<RecordId, Arc<Record>> = (1..=records)
        .map(|id| (RecordId(id), Arc::new(record(id))))
        .collect();
    state.records.insert(note.clone(), notes);
    state.next_record = records + 1;
    let built = built.elapsed();
    let mut times = Vec::with_capacity(SAMPLES);
    for i in 0..SAMPLES as u64 {
        let delta = StateDelta {
            tenant: tenant.clone(),
            base_revision: Some(state.revision),
            new_revision: strata_kernel::StateRevision(state.revision.0 + 1),
            next_record: state.next_record + 1,
            event_seq: state.event_seq + 1,
            ops: vec![DeltaOp::PutRecord(Arc::new(record(records + 1 + i)))],
        };
        let start = Instant::now();
        let next = apply_delta(Some(&state), &delta).expect("the delta applies");
        times.push(start.elapsed().as_secs_f64() * 1e6);
        state = next;
    }
    times.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f64| times[((times.len() as f64 * q) as usize).min(times.len() - 1)];
    let (p50, p99) = (at(0.50), at(0.99));
    println!(
        "{{\"bench\":\"twr-008\",\"records\":{records},\"samples\":{SAMPLES},\"p50_us\":{p50:.1},\"p99_us\":{p99:.1},\"bound_us\":{BOUND_US},\"met\":{},\"build_ms\":{}}}",
        p99 <= BOUND_US,
        built.as_millis()
    );
}
