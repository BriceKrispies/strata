//! The contention lab's command line. Every command writes its results to standard error as lines
//! starting `RESULT ` (a JSON object), so the backend's log lines on standard output can never be
//! spliced into them; a `progress:` line follows each trial.
//!
//! ```text
//! contention-lab real    --n N [--loop M] [--trials T]
//! contention-lab profile --n 2,4 [--trials T] --out FILE
//! contention-lab sim     --n N [--loop M] [--trials T] [--grant futex|fifo|random] [--cores C]
//!                        (--profile FILE | --live) [--wake-busy K]
//! contention-lab handoff [--samples S] [--busy K] [--out FILE]
//! ```
//!
//! `--n` is the number of concurrent workers. Each makes `--loop` requests one after another
//! (default 1: a burst of N requests released together); with `--loop`, N stays the number in
//! flight, as under the backend's admission limit of 16 per tenant.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Barrier};
use std::time::Instant;
use strata_contention_lab::sim::{self, Costs, Grant, Profile, Recorder, SimConfig};
use strata_contention_lab::*;

struct Args(BTreeMap<String, String>);

impl Args {
    fn parse(raw: &[String]) -> Args {
        let mut map = BTreeMap::new();
        let mut it = raw.iter();
        while let Some(flag) = it.next() {
            let key = flag
                .strip_prefix("--")
                .unwrap_or_else(|| panic!("unexpected {flag}"));
            if key == "live" {
                map.insert(key.to_string(), "true".to_string());
            } else {
                let value = it.next().unwrap_or_else(|| panic!("--{key} needs a value"));
                map.insert(key.to_string(), value.clone());
            }
        }
        Args(map)
    }
    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }
    fn num(&self, key: &str, default: usize) -> usize {
        self.get(key).map_or(default, |v| v.parse().expect(key))
    }
}

fn db_path(mode: &str, n: usize, trial: usize) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/contention-lab")
        .join(format!("{mode}-{n}-{trial}-{}.db", std::process::id()))
}

/// One worker: `m` requests one after another, each timed by `clock` around the request.
fn worker(
    app: &strata_backend::app::Shared,
    note: strata_kernel::RecordId,
    w: usize,
    m: usize,
    clock: fn() -> u64,
) -> Vec<(Outcome, u64)> {
    (0..m)
        .map(|j| {
            let started = clock();
            let outcome = update(app, note, w * m + j);
            let ended = sim::end_of_request().unwrap_or_else(clock);
            (outcome, ended - started)
        })
        .collect()
}

fn wall_ns() -> u64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

fn virtual_ns() -> u64 {
    sim::now_ns().expect("a simulated task")
}

/// `n` real threads released together; `recorder` records their costs when given.
fn real(n: usize, m: usize, trial: usize, recorder: Option<&'static Recorder>) -> Value {
    let store = fresh_store(&db_path("real", n, trial));
    // Recording needs the measuring layer; it changes no decision of the real code.
    let app = if recorder.is_some() {
        simulated_app(store)
    } else {
        real_app(store)
    };
    let note = install(&app);
    let before = revision(&app);
    let barrier = Arc::new(Barrier::new(n));
    let started = Instant::now();
    let threads: Vec<_> = (0..n)
        .map(|w| {
            let app = app.clone();
            let barrier = barrier.clone();
            std::thread::Builder::new()
                .stack_size(8 << 20)
                .spawn(move || {
                    if let Some(recorder) = recorder {
                        recorder.on_this_thread();
                    }
                    barrier.wait();
                    worker(&app, note, w, m, wall_ns)
                })
                .unwrap()
        })
        .collect();
    let all: Vec<(Outcome, u64)> = threads
        .into_iter()
        .flat_map(|t| t.join().unwrap())
        .collect();
    let elapsed = started.elapsed();
    let (outcomes, latencies): (Vec<_>, Vec<_>) = all.into_iter().unzip();
    let mut summary = summarise(&outcomes, &latencies);
    summary["commits_by_revision"] = json!(revision(&app) - before);
    summary["elapsed_ms"] = json!(elapsed.as_secs_f64() * 1e3);
    summary
}

fn simulated(n: usize, m: usize, trial: usize, config: SimConfig) -> Value {
    let app = simulated_app(fresh_store(&db_path("sim", n, trial)));
    // Installing runs outside the simulator (no task is current), as in the real run.
    let note = install(&app);
    let before = revision(&app);
    let worker_app = app.clone();
    let report = sim::run(&config, n, move |w| {
        worker(&worker_app, note, w, m, virtual_ns)
    });
    let all: Vec<(Outcome, u64)> = report.tasks.iter().flat_map(|t| t.output.clone()).collect();
    let (outcomes, latencies): (Vec<_>, Vec<_>) = all.into_iter().unzip();
    let mut summary = summarise(&outcomes, &latencies);
    summary["commits_by_revision"] = json!(revision(&app) - before);
    let mut calls = BTreeMap::<&str, u64>::new();
    for t in &report.tasks {
        for (name, count) in &t.calls {
            *calls.entry(name).or_default() += *count as u64;
        }
    }
    summary["store_calls"] = json!(calls);
    summary["elapsed_ms"] = json!(report.virtual_ns as f64 / 1e6);
    summary["lost_wakeups"] = json!(report.lost_wakeups);
    summary["unprofiled"] = json!(report.unprofiled);
    summary
}

fn emit(line: Value, what: &str, trial: usize, trials: usize, started: Instant) {
    eprintln!("RESULT {line}");
    eprintln!(
        "progress: {what} trial {}/{trials} done, {:.1}s since start",
        trial + 1,
        started.elapsed().as_secs_f64()
    );
}

fn main() {
    let raw: Vec<String> = std::env::args().collect();
    let command = raw.get(1).map(String::as_str).unwrap_or("");
    let args = Args::parse(&raw[2.min(raw.len())..]);
    let started = Instant::now();
    let trials = args.num("trials", 1);
    let m = args.num("loop", 1);
    match command {
        "real" => {
            let n = args.num("n", 1);
            for trial in 0..trials {
                let summary = real(n, m, trial, None);
                let line = json!({"mode": "real", "workers": n, "loop": m, "trial": trial, "summary": summary});
                emit(
                    line,
                    &format!("real n={n} loop={m}"),
                    trial,
                    trials,
                    started,
                );
            }
        }
        "profile" => {
            let recorder: &'static Recorder = Box::leak(Box::default());
            let ns: Vec<usize> = args
                .get("n")
                .unwrap_or("2,4")
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();
            for &n in &ns {
                for trial in 0..trials {
                    real(n, m, trial, Some(recorder));
                    eprintln!("progress: profile n={n} trial {}/{trials}", trial + 1);
                }
            }
            let profile = recorder.profile();
            let out = args.get("out").expect("--out FILE");
            std::fs::write(out, profile.to_json().to_string()).unwrap();
            eprintln!(
                "RESULT {}",
                json!({"mode": "profile", "from_n": ns, "trials": trials, "loop": m, "out": out, "summary": profile.summary()})
            );
        }
        "sim" => {
            let n = args.num("n", 1);
            let grant = match args.get("grant").unwrap_or("futex") {
                "futex" => Grant::Futex,
                "fifo" => Grant::Fifo,
                "random" => Grant::Random,
                other => panic!("unknown grant {other}"),
            };
            let cores = args.num(
                "cores",
                std::thread::available_parallelism().map_or(1, |c| c.get()),
            );
            let busy = args.num("wake-busy", 0);
            let (costs, costs_name) = match (args.get("profile"), args.get("live")) {
                (Some(path), None) => {
                    let text = std::fs::read_to_string(path).expect("the profile file");
                    let profile = Profile::from_json(&serde_json::from_str(&text).unwrap());
                    (Costs::Profile(Arc::new(profile)), path.to_string())
                }
                (None, Some(_)) => (Costs::Live, "live".to_string()),
                _ => panic!("give --profile FILE or --live"),
            };
            for trial in 0..trials {
                let wake_ns = if grant == Grant::Futex {
                    sim::measure_wake_ns(300, busy)
                } else {
                    Vec::new()
                };
                let wake_p50_us = wake_ns.get(wake_ns.len() / 2).map(|ns| *ns as f64 / 1e3);
                let config = SimConfig {
                    cores,
                    grant,
                    seed: 0x5EED ^ trial as u64,
                    wake_ns,
                    costs: costs.clone(),
                };
                let summary = simulated(n, m, trial, config);
                let line = json!({
                    "mode": "sim", "workers": n, "loop": m, "trial": trial,
                    "grant": format!("{grant:?}"), "cores": cores, "costs": costs_name,
                    "wake_busy": busy, "wake_p50_us": wake_p50_us, "summary": summary,
                });
                emit(line, &format!("sim n={n} loop={m}"), trial, trials, started);
            }
        }
        "handoff" => {
            let ns = sim::measure_wake_ns(args.num("samples", 2000), args.num("busy", 0));
            let at = |p: f64| ns[((p / 100.0) * (ns.len() - 1) as f64).round() as usize];
            // --out FILE: every sample, for a model that draws from them.
            if let Some(out) = args.get("out") {
                let line = json!({"mode": "handoff", "busy": args.num("busy", 0), "wake_ns": ns});
                std::fs::write(out, line.to_string()).unwrap();
            }
            eprintln!(
                "RESULT {}",
                json!({"mode": "handoff", "busy": args.num("busy", 0), "samples": ns.len(),
                       "ns": {"p10": at(10.0), "p50": at(50.0), "p90": at(90.0), "p99": at(99.0)}})
            );
        }
        _ => {
            eprintln!("usage: see the documentation at the top of src/main.rs");
            std::process::exit(2);
        }
    }
}
