//! `contention-lab real <n> [trials]` and `contention-lab sim <n> [trials] [fifo|random] [cores]`.
//!
//! Each trial uses a fresh database file under `target/contention-lab/` and prints one JSON line:
//! the mode, the trial, and the summary of [`strata_contention_lab::summarise`].

use serde_json::json;
use std::path::PathBuf;
use std::sync::{Arc, Barrier};
use std::time::Instant;
use strata_contention_lab::sim::{self, Grant, SimConfig};
use strata_contention_lab::*;

fn db_path(mode: &str, n: usize, trial: usize) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/contention-lab")
        .join(format!("{mode}-{n}-{trial}-{}.db", std::process::id()))
}

fn real(n: usize, trial: usize) -> serde_json::Value {
    let app = real_app(fresh_store(&db_path("real", n, trial)));
    let note = install(&app);
    let before = revision(&app);
    let barrier = Arc::new(Barrier::new(n));
    let threads: Vec<_> = (0..n)
        .map(|i| {
            let app = app.clone();
            let barrier = barrier.clone();
            std::thread::Builder::new()
                .stack_size(8 << 20)
                .spawn(move || {
                    barrier.wait();
                    let started = Instant::now();
                    let outcome = update(&app, note, i);
                    (outcome, started.elapsed().as_nanos() as u64)
                })
                .unwrap()
        })
        .collect();
    let (outcomes, latencies): (Vec<_>, Vec<_>) =
        threads.into_iter().map(|t| t.join().unwrap()).unzip();
    let mut summary = summarise(&outcomes, &latencies);
    summary["commits_by_revision"] = json!(revision(&app) - before);
    summary
}

fn simulated(n: usize, trial: usize, grant: Grant, cores: usize) -> serde_json::Value {
    let app = simulated_app(fresh_store(&db_path("sim", n, trial)));
    // Installing runs outside the simulator (no task is current), as in the real run.
    let note = install(&app);
    let before = revision(&app);
    let config = SimConfig {
        cores,
        grant,
        seed: 0x5EED ^ trial as u64,
    };
    let worker = app.clone();
    let report = sim::run(&config, n, move |i| update(&worker, note, i));
    let outcomes: Vec<Outcome> = report.tasks.iter().map(|t| t.output.clone()).collect();
    let latencies: Vec<u64> = report.tasks.iter().map(|t| t.finished_ns).collect();
    let mut summary = summarise(&outcomes, &latencies);
    summary["commits_by_revision"] = json!(revision(&app) - before);
    let mut calls = std::collections::BTreeMap::<&str, u64>::new();
    for t in &report.tasks {
        for (name, count) in &t.calls {
            *calls.entry(name).or_default() += *count as u64;
        }
    }
    summary["store_calls"] = json!(calls);
    summary["virtual_ms"] = json!(report.virtual_ns as f64 / 1e6);
    summary["real_code_ms"] = json!(report.real_code_ns as f64 / 1e6);
    summary
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let usage = "usage: contention-lab real <n> [trials] | sim <n> [trials] [fifo|random] [cores]";
    let mode = args.get(1).expect(usage).clone();
    let n: usize = args.get(2).expect(usage).parse().expect(usage);
    let trials: usize = args.get(3).map_or(1, |t| t.parse().expect(usage));
    let grant = match args.get(4).map(String::as_str) {
        None | Some("random") => Grant::Random,
        Some("fifo") => Grant::Fifo,
        Some(_) => panic!("{usage}"),
    };
    let cores: usize = args.get(5).map_or_else(
        || std::thread::available_parallelism().map_or(1, |c| c.get()),
        |c| c.parse().expect(usage),
    );
    for trial in 0..trials {
        let summary = match mode.as_str() {
            "real" => real(n, trial),
            "sim" => simulated(n, trial, grant, cores),
            _ => panic!("{usage}"),
        };
        let mut line = json!({ "mode": mode, "trial": trial });
        if mode == "sim" {
            line["grant"] = json!(format!("{grant:?}"));
            line["cores"] = json!(cores);
        }
        line["summary"] = summary;
        println!("{line}");
    }
}
