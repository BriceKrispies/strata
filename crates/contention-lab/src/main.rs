//! `contention-lab real <n> [trials]` and `contention-lab sim <n> [trials] [fifo|random|futex] [cores]`.
//!
//! Each trial uses a fresh database file under `target/contention-lab/` and writes one line to
//! standard error, `RESULT ` and a JSON object: the mode, the trial, and the summary of
//! [`strata_contention_lab::summarise`]. A `progress:` line follows each trial.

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
    let wake_ns = if grant == Grant::Futex {
        sim::measure_wake_ns(300)
    } else {
        Vec::new()
    };
    let wake_p50 = wake_ns.get(wake_ns.len() / 2).copied();
    let config = SimConfig {
        cores,
        grant,
        seed: 0x5EED ^ trial as u64,
        wake_ns,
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
    summary["lost_wakeups"] = json!(report.lost_wakeups);
    summary["wake_p50_us"] = json!(wake_p50.map(|ns| ns as f64 / 1e3));
    summary
}

/// `contention-lab handoff [samples]`: how long a thread asleep on a `std::sync::Mutex` takes to
/// hold it after the holder releases it, on this machine. A measurement of the lock alone, made
/// apart from any contention run: the simulator's `futex` grant uses it as the wake-up delay.
fn handoff(samples: usize) {
    use std::sync::Mutex;
    let mut ns = Vec::with_capacity(samples);
    for _ in 0..samples {
        let lock = Arc::new(Mutex::new(Instant::now()));
        let guard = lock.lock().unwrap();
        let waiter = {
            let lock = lock.clone();
            std::thread::spawn(move || {
                let released_at = *lock.lock().unwrap();
                released_at.elapsed().as_nanos() as u64
            })
        };
        // Long enough for the waiter to have stopped spinning and gone to sleep in the kernel.
        std::thread::sleep(std::time::Duration::from_millis(2));
        let mut guard = guard;
        *guard = Instant::now();
        drop(guard);
        ns.push(waiter.join().unwrap());
    }
    ns.sort_unstable();
    let at = |p: f64| ns[((p / 100.0) * (ns.len() - 1) as f64).round() as usize];
    eprintln!(
        "RESULT {}",
        json!({"mode": "handoff", "samples": samples,
               "ns": {"p10": at(10.0), "p50": at(50.0), "p90": at(90.0), "p99": at(99.0)}})
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("handoff") {
        handoff(args.get(2).map_or(2000, |s| s.parse().unwrap()));
        return;
    }
    let usage = "usage: contention-lab real <n> [trials] | sim <n> [trials] [fifo|random|futex] [cores]";
    let mode = args.get(1).expect(usage).clone();
    let n: usize = args.get(2).expect(usage).parse().expect(usage);
    let trials: usize = args.get(3).map_or(1, |t| t.parse().expect(usage));
    let grant = match args.get(4).map(String::as_str) {
        None | Some("random") => Grant::Random,
        Some("fifo") => Grant::Fifo,
        Some("futex") => Grant::Futex,
        Some(_) => panic!("{usage}"),
    };
    let cores: usize = args.get(5).map_or_else(
        || std::thread::available_parallelism().map_or(1, |c| c.get()),
        |c| c.parse().expect(usage),
    );
    let started = Instant::now();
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
        // Results go to standard error, prefixed, so that the backend's log lines on standard
        // output can never be spliced into them.
        eprintln!("RESULT {line}");
        eprintln!(
            "progress: {mode} n={n} trial {}/{trials} done, {:.1}s since start",
            trial + 1,
            started.elapsed().as_secs_f64()
        );
    }
}
