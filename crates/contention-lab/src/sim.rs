//! A virtual-time simulator that runs the real request path.
//!
//! Each simulated request is a real OS thread running the real code (`strata_backend::ops::run_intent`
//! over the real store stack). Exactly one of them runs at a time: the scheduler hands it the baton,
//! the real code runs until it reaches a point where, in a deployed process, time passes or a shared
//! resource is taken, and there it hands the baton back. Those points are:
//!
//! - every store call ([`gate`], reached through [`crate::sim_store::SimStore`], which sits between
//!   the sealed store and the working set, so no lock of the process is held while it waits);
//! - the pause between two attempts of a commit that lost a race ([`strata_storage_api::pause`]);
//! - the end of the request ([`end_of_request`]).
//!
//! **What is modelled.** A store call needs its tenant (one exclusive resource per tenant: the
//! working set's per-tenant lock and the adapter's per-tenant connection, both held across the call
//! in the deployed process; calls that name no tenant share one "control" resource) and a CPU core.
//! The code a request runs between two such points needs a core. A thread must be on a core to take
//! a lock, and gives its core up while it sleeps waiting for one. There are `cores` cores.
//!
//! **Where the durations come from.** From a [`Profile`]: per-call CPU and wall times, by call and
//! by whether it failed (a commit that loses its race skips the write and the fsync), and the CPU
//! time of the code before each point, all recorded from *real* concurrent runs ([`Recorder`]),
//! which a calibration takes at small `n` and the simulator is then judged at other `n`. Measuring
//! them inside the simulator instead ([`Costs::Live`]) charges every call after a switch of OS thread,
//! with cold caches, and was found to overstate costs by 1.4 to 1.75 times; it is kept only to show
//! that.
//!
//! **Choices the simulator makes:** the number of cores, the [`Grant`] policy, and, for
//! [`Grant::Futex`], the wake-up delays it draws from (measured by [`measure_wake_ns`], under a
//! stated number of busy cores; results are reported as a band over those conditions).

use serde_json::{json, Value};
use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use strata_kernel::TenantId;

/// Which waiter a released tenant goes to, and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grant {
    /// Handed at once to the one that has waited longest.
    Fifo,
    /// Handed at once to any waiter, drawn from the seeded generator.
    Random,
    /// As `std::sync::Mutex` on Linux behaves: a release frees the lock and wakes the waiter that
    /// has slept longest (the kernel's futex queue), which needs a wake-up delay and a core before it
    /// can try again. A thread that is running and asks for the lock while it is free takes it at
    /// once, ahead of the one being woken; a woken waiter that finds it held sleeps again at the end
    /// of the queue.
    Futex,
}

/// Where the simulator takes durations from.
#[derive(Clone, Debug)]
pub enum Costs {
    /// Recorded from real concurrent runs.
    Profile(Arc<Profile>),
    /// Measured while the simulated code runs (overstates costs; see the module documentation).
    Live,
}

#[derive(Clone, Debug)]
pub struct SimConfig {
    pub cores: usize,
    pub grant: Grant,
    pub seed: u64,
    /// Wake-up delays of a sleeping `std::sync::Mutex` waiter, in nanoseconds, for [`Grant::Futex`].
    pub wake_ns: Vec<u64>,
    pub costs: Costs,
}

/// Durations recorded from real runs: for each store call and outcome, the CPU and wall time of
/// each call; for each point (a store call, `pause`, `end`), the CPU time of the code before it.
#[derive(Clone, Debug, Default)]
pub struct Profile {
    pub calls: BTreeMap<(String, bool), Vec<(u64, u64)>>,
    pub gaps: BTreeMap<String, Vec<u64>>,
}

impl Profile {
    pub fn to_json(&self) -> Value {
        json!({
            "calls": self.calls.iter().map(|((name, failed), v)| json!({
                "call": name, "failed": failed, "samples": v,
            })).collect::<Vec<_>>(),
            "gaps": self.gaps,
        })
    }

    pub fn from_json(value: &Value) -> Profile {
        let mut profile = Profile::default();
        for entry in value["calls"].as_array().expect("calls") {
            let samples = entry["samples"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| (s[0].as_u64().unwrap(), s[1].as_u64().unwrap()))
                .collect();
            profile.calls.insert(
                (
                    entry["call"].as_str().unwrap().to_string(),
                    entry["failed"].as_bool().unwrap(),
                ),
                samples,
            );
        }
        for (point, samples) in value["gaps"].as_object().expect("gaps") {
            profile.gaps.insert(
                point.clone(),
                samples
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| s.as_u64().unwrap())
                    .collect(),
            );
        }
        profile
    }

    /// Median of each call's wall time, for a readable summary.
    pub fn summary(&self) -> Value {
        let median = |mut v: Vec<u64>| {
            v.sort_unstable();
            v.get(v.len() / 2).copied().unwrap_or(0)
        };
        json!({
            "calls": self.calls.iter().map(|((name, failed), v)| (
                format!("{name}{}", if *failed { " (failed)" } else { "" }),
                json!({"n": v.len(),
                       "cpu_us_p50": median(v.iter().map(|s| s.0).collect()) as f64 / 1e3,
                       "wall_us_p50": median(v.iter().map(|s| s.1).collect()) as f64 / 1e3}),
            )).collect::<BTreeMap<_, _>>(),
            "gaps": self.gaps.iter().map(|(point, v)| (
                point.clone(),
                json!({"n": v.len(), "cpu_us_p50": median(v.clone()) as f64 / 1e3}),
            )).collect::<BTreeMap<_, _>>(),
        })
    }
}

/// Records a [`Profile`] from real runs: threads that call [`Recorder::on_this_thread`] measure
/// every store call and the code before it, with no simulator involved.
#[derive(Default)]
pub struct Recorder {
    profile: Mutex<Profile>,
}

impl Recorder {
    /// Record what this thread does from now on.
    pub fn on_this_thread(&'static self) {
        RECORDING.with(|r| r.set(Some(self)));
        strata_storage_api::pause::install_on_this_thread(pause);
        mark_resumed();
    }

    pub fn profile(&self) -> Profile {
        self.profile.lock().unwrap().clone()
    }

    fn gap(&self, point: &str) {
        let (cpu, _) = cpu_since_resumed();
        self.profile
            .lock()
            .unwrap()
            .gaps
            .entry(point.to_string())
            .or_default()
            .push(cpu);
    }
}

type Task = usize;
type Resource = Option<TenantId>;

#[derive(Debug)]
enum Step {
    TakeCore,
    ReleaseCore,
    Take(Resource),
    Release(Resource),
    Wait(u64),
    Resume,
    Finish,
}

#[derive(Default)]
struct TaskState {
    steps: VecDeque<Step>,
    finished_at: Option<u64>,
    calls: BTreeMap<&'static str, u32>,
    paused_ns: u64,
    /// Whether the task is a waiter being woken, which counts a lost wake-up if it finds the lock
    /// taken.
    waking: bool,
}

struct Holder {
    held: bool,
    waiters: VecDeque<Task>,
}

struct State {
    now: u64,
    seq: u64,
    events: BinaryHeap<Reverse<(u64, u64, Task)>>,
    baton: Option<Task>,
    tasks: Vec<TaskState>,
    cores_free: usize,
    core_waiters: VecDeque<Task>,
    resources: BTreeMap<Resource, Holder>,
    rng: u64,
    grant: Grant,
    wake_ns: Vec<u64>,
    costs: Costs,
    lost_wakeups: u64,
    /// Points for which the profile held no sample, so a live measurement was charged.
    unprofiled: BTreeMap<String, u64>,
}

impl State {
    fn schedule(&mut self, at: u64, task: Task) {
        self.seq += 1;
        self.events.push(Reverse((at, self.seq, task)));
    }

    fn next_random(&mut self) -> u64 {
        // SplitMix64.
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn draw<T: Copy>(&mut self, samples: &[T]) -> T {
        let at = self.next_random() as usize % samples.len();
        samples[at]
    }

    /// Give up a core: to the next task waiting for one, else back to the pool.
    fn release_core(&mut self) {
        match self.core_waiters.pop_front() {
            Some(next) => {
                let now = self.now;
                self.schedule(now, next);
            }
            None => self.cores_free += 1,
        }
    }

    /// The CPU time to charge for the code before `point`: from the profile, else `live`.
    fn gap_cost(&mut self, point: &str, live: u64) -> u64 {
        let samples = match &self.costs {
            Costs::Profile(p) => p.gaps.get(point).cloned(),
            Costs::Live => return live,
        };
        match samples {
            Some(s) if !s.is_empty() => self.draw(&s),
            _ => {
                *self
                    .unprofiled
                    .entry(format!("gap before {point}"))
                    .or_default() += 1;
                live
            }
        }
    }

    /// The CPU and wall time to charge for a store call: from the profile (its outcome, else the
    /// other outcome), else `live`.
    fn call_cost(&mut self, name: &str, failed: bool, live: (u64, u64)) -> (u64, u64) {
        let samples = match &self.costs {
            Costs::Profile(p) => p
                .calls
                .get(&(name.to_string(), failed))
                .filter(|s| !s.is_empty())
                .cloned()
                .ok_or(())
                .or_else(|_| {
                    *self
                        .unprofiled
                        .entry(format!("{name} {}", if failed { "failed" } else { "ok" }))
                        .or_default() += 1;
                    p.calls
                        .get(&(name.to_string(), !failed))
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .ok_or(())
                }),
            Costs::Live => return live,
        };
        match samples {
            Ok(s) => self.draw(&s),
            Err(()) => live,
        }
    }

    /// Run the task's steps until it blocks, waits or must be resumed. Returns true when the task's
    /// thread must be handed the baton.
    fn advance(&mut self, task: Task) -> bool {
        loop {
            let Some(step) = self.tasks[task].steps.pop_front() else {
                panic!("task {task} has no step to take");
            };
            match step {
                Step::TakeCore => {
                    if self.cores_free > 0 {
                        self.cores_free -= 1;
                    } else {
                        self.core_waiters.push_back(task);
                        return false;
                    }
                }
                Step::ReleaseCore => self.release_core(),
                Step::Take(resource) => {
                    let woken = std::mem::take(&mut self.tasks[task].waking);
                    let holder = self.resources.entry(resource).or_insert(Holder {
                        held: false,
                        waiters: VecDeque::new(),
                    });
                    if holder.held {
                        holder.waiters.push_back(task);
                        if woken {
                            self.lost_wakeups += 1;
                        }
                        // A thread waiting for a lock sleeps: its core goes to someone else.
                        self.release_core();
                        return false;
                    }
                    holder.held = true;
                }
                Step::Release(resource) => {
                    let grant = self.grant;
                    let waiting = self.resources[&resource].waiters.len();
                    if waiting == 0 {
                        self.resources.get_mut(&resource).unwrap().held = false;
                        continue;
                    }
                    match grant {
                        Grant::Futex => {
                            let next = self
                                .resources
                                .get_mut(&resource)
                                .unwrap()
                                .waiters
                                .pop_front()
                                .unwrap();
                            self.resources.get_mut(&resource).unwrap().held = false;
                            // Woken after the delay, it needs a core, then tries the lock again.
                            let wake = self.wake_ns.clone();
                            let at = self.now + self.draw(&wake);
                            let steps = &mut self.tasks[next].steps;
                            steps.push_front(Step::Take(resource));
                            steps.push_front(Step::TakeCore);
                            self.tasks[next].waking = true;
                            self.schedule(at, next);
                        }
                        Grant::Fifo | Grant::Random => {
                            let at = if grant == Grant::Fifo {
                                0
                            } else {
                                (self.next_random() % waiting as u64) as usize
                            };
                            let next = self
                                .resources
                                .get_mut(&resource)
                                .unwrap()
                                .waiters
                                .remove(at)
                                .unwrap();
                            // The lock passes to it (still held); it needs a core to run.
                            self.tasks[next].steps.push_front(Step::TakeCore);
                            let now = self.now;
                            self.schedule(now, next);
                        }
                    }
                }
                Step::Wait(ns) => {
                    let at = self.now + ns;
                    self.schedule(at, task);
                    return false;
                }
                Step::Resume => return true,
                Step::Finish => {
                    self.tasks[task].finished_at = Some(self.now);
                    return false;
                }
            }
        }
    }
}

pub struct Sim {
    state: Mutex<State>,
    /// The scheduler waits on this for the running task to hand the baton back.
    turn: Condvar,
    /// Task `t` waits on `task_turn[t]` for the baton, so a handoff wakes one thread, not all.
    task_turn: Vec<Condvar>,
}

thread_local! {
    static CURRENT: Cell<Option<(&'static Sim, Task)>> = const { Cell::new(None) };
    static RECORDING: Cell<Option<&'static Recorder>> = const { Cell::new(None) };
    /// Wall and CPU clocks when this thread last got the baton (or, recording, last left a call).
    static RESUMED: Cell<(Instant, u64)> = Cell::new((Instant::now(), 0));
    /// While recording: the I/O time of adapter calls made inside the store call being recorded.
    static INNER_IO: Cell<u64> = const { Cell::new(0) };
}

/// An adapter call, made beneath the working set's lock: while recording, its I/O time (wall minus
/// CPU) is added to the store call being recorded.
pub fn probe<T>(call: impl FnOnce() -> T) -> T {
    if RECORDING.with(Cell::get).is_none() {
        return call();
    }
    let (wall0, cpu0) = (Instant::now(), cpu_ns());
    let out = call();
    let cpu = cpu_ns().saturating_sub(cpu0);
    let wall = wall0.elapsed().as_nanos() as u64;
    INNER_IO.with(|io| io.set(io.get() + wall.saturating_sub(cpu)));
    out
}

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

fn mark_resumed() {
    RESUMED.with(|r| r.set((Instant::now(), cpu_ns())));
}

/// CPU and wall time this thread used since it was last marked.
fn cpu_since_resumed() -> (u64, u64) {
    let (wall, cpu) = RESUMED.with(Cell::get);
    (
        cpu_ns().saturating_sub(cpu),
        wall.elapsed().as_nanos() as u64,
    )
}

impl Sim {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Called on a task's thread: queue `steps`, hand the baton back and wait for it again.
    fn yield_with(&self, task: Task, steps: Vec<Step>) {
        let mut state = self.lock();
        state.tasks[task].steps.extend(steps);
        state.baton = None;
        self.turn.notify_one();
        while state.baton != Some(task) {
            state = self.task_turn[task]
                .wait(state)
                .unwrap_or_else(|p| p.into_inner());
        }
        drop(state);
        mark_resumed();
    }
}

/// Pass a store call through the simulator when the calling thread is a simulated task; record it
/// when the thread is recording; otherwise just make it. `failed` says whether its result is a
/// failure, so that costs are kept by outcome.
pub fn gate<T>(
    name: &'static str,
    tenant: Resource,
    call: impl FnOnce() -> T,
    failed: impl Fn(&T) -> bool,
) -> T {
    if let Some(recorder) = RECORDING.with(Cell::get) {
        recorder.gap(name);
        if std::env::var_os("CONTENTION_CALLS").is_some() {
            eprintln!(
                "CALL {:?} {name} {}",
                std::thread::current().id(),
                tenant.is_some()
            );
        }
        INNER_IO.with(|io| io.set(0));
        let cpu0 = cpu_ns();
        let out = call();
        let cpu = cpu_ns().saturating_sub(cpu0);
        // Its wall time is its CPU time and the I/O of the adapter calls beneath the lock; time it
        // spent waiting for the lock is the simulator's to model, not the profile's.
        let wall = cpu + INNER_IO.with(Cell::get);
        recorder
            .profile
            .lock()
            .unwrap()
            .calls
            .entry((name.to_string(), failed(&out)))
            .or_default()
            .push((cpu, wall));
        mark_resumed();
        return out;
    }
    let Some((sim, task)) = CURRENT.with(Cell::get) else {
        return call();
    };
    let (live_gap, _) = cpu_since_resumed();
    let gap = sim.lock().gap_cost(name, live_gap);
    // The code before the call runs on a core; the thread keeps it to take the tenant.
    sim.yield_with(
        task,
        vec![
            Step::TakeCore,
            Step::Wait(gap),
            Step::Take(tenant.clone()),
            Step::Resume,
        ],
    );
    let (wall0, cpu0) = (Instant::now(), cpu_ns());
    let out = call();
    let live_cpu = cpu_ns().saturating_sub(cpu0);
    let live_wall = (wall0.elapsed().as_nanos() as u64).max(live_cpu);
    let (cpu, wall) = {
        let mut state = sim.lock();
        *state.tasks[task].calls.entry(name).or_default() += 1;
        let (cpu, wall) = state.call_cost(name, failed(&out), (live_cpu, live_wall));
        (cpu, wall.max(cpu))
    };
    sim.yield_with(
        task,
        vec![
            Step::Wait(cpu),
            Step::ReleaseCore,
            Step::Wait(wall - cpu),
            Step::Release(tenant),
            Step::Resume,
        ],
    );
    out
}

/// The pause of a lost race: in virtual time under the simulator, recorded and slept when
/// recording.
fn pause(duration: Duration) {
    if let Some(recorder) = RECORDING.with(Cell::get) {
        recorder.gap("pause");
        if std::env::var_os("CONTENTION_CALLS").is_some() {
            eprintln!(
                "CALL {:?} pause {}",
                std::thread::current().id(),
                duration.as_millis()
            );
        }
        std::thread::sleep(duration);
        mark_resumed();
        return;
    }
    let Some((sim, task)) = CURRENT.with(Cell::get) else {
        std::thread::sleep(duration);
        return;
    };
    let ns = duration.as_nanos() as u64;
    let (live_gap, _) = cpu_since_resumed();
    let gap = {
        let mut state = sim.lock();
        state.tasks[task].paused_ns += ns;
        state.gap_cost("pause", live_gap)
    };
    sim.yield_with(
        task,
        vec![
            Step::TakeCore,
            Step::Wait(gap),
            Step::ReleaseCore,
            Step::Wait(ns),
            Step::Resume,
        ],
    );
}

/// Mark the end of a request: the code after its last store call is charged (simulated) or
/// recorded (recording). Returns the virtual time when simulated.
pub fn end_of_request() -> Option<u64> {
    if let Some(recorder) = RECORDING.with(Cell::get) {
        recorder.gap("end");
        if std::env::var_os("CONTENTION_CALLS").is_some() {
            eprintln!("CALL {:?} end", std::thread::current().id());
        }
        mark_resumed();
        return None;
    }
    let (sim, task) = CURRENT.with(Cell::get)?;
    let (live_gap, _) = cpu_since_resumed();
    let gap = sim.lock().gap_cost("end", live_gap);
    sim.yield_with(
        task,
        vec![
            Step::TakeCore,
            Step::Wait(gap),
            Step::ReleaseCore,
            Step::Resume,
        ],
    );
    Some(sim.lock().now)
}

/// The virtual time, when the calling thread is a simulated task.
pub fn now_ns() -> Option<u64> {
    let (sim, _) = CURRENT.with(Cell::get)?;
    Some(sim.lock().now)
}

/// Measure, `samples` times, how long a thread asleep on a `std::sync::Mutex` takes to hold it after
/// its holder releases it, with `busy` other threads spinning on cores meanwhile.
pub fn measure_wake_ns(samples: usize, busy: usize) -> Vec<u64> {
    let stop = Arc::new(AtomicBool::new(false));
    let spinners: Vec<_> = (0..busy)
        .map(|_| {
            let stop = stop.clone();
            std::thread::spawn(move || {
                let mut x = 0u64;
                while !stop.load(Ordering::Relaxed) {
                    x = std::hint::black_box(x.wrapping_add(1));
                }
            })
        })
        .collect();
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
        std::thread::sleep(Duration::from_millis(2));
        let mut guard = guard;
        *guard = Instant::now();
        drop(guard);
        ns.push(waiter.join().unwrap());
    }
    stop.store(true, Ordering::Relaxed);
    for s in spinners {
        let _ = s.join();
    }
    ns.sort_unstable();
    ns
}

/// What one simulated task did.
#[derive(Clone, Debug)]
pub struct TaskReport<T> {
    pub output: T,
    pub finished_ns: u64,
    pub calls: BTreeMap<&'static str, u32>,
    pub paused_ns: u64,
}

pub struct RunReport<T> {
    pub tasks: Vec<TaskReport<T>>,
    pub virtual_ns: u64,
    pub lost_wakeups: u64,
    pub unprofiled: BTreeMap<String, u64>,
}

/// Run `n` tasks, all started at virtual time 0, each running `work(i)` on a thread of its own
/// under the simulator.
pub fn run<T: Send + 'static>(
    config: &SimConfig,
    n: usize,
    work: impl Fn(usize) -> T + Send + Sync + 'static,
) -> RunReport<T> {
    // Tasks refer to the simulator as 'static, so it is leaked: a few kilobytes per run of a
    // measuring tool.
    let sim: &'static Sim = Box::leak(Box::new(Sim {
        state: Mutex::new(State {
            now: 0,
            seq: 0,
            events: BinaryHeap::new(),
            baton: None,
            tasks: (0..n).map(|_| TaskState::default()).collect(),
            cores_free: config.cores,
            core_waiters: VecDeque::new(),
            resources: BTreeMap::new(),
            rng: config.seed,
            grant: config.grant,
            wake_ns: config.wake_ns.clone(),
            costs: config.costs.clone(),
            lost_wakeups: 0,
            unprofiled: BTreeMap::new(),
        }),
        turn: Condvar::new(),
        task_turn: (0..n).map(|_| Condvar::new()).collect(),
    }));
    let work = Arc::new(work);
    let mut threads = Vec::new();
    for task in 0..n {
        {
            let mut state = sim.lock();
            state.tasks[task].steps.push_back(Step::Resume);
            state.schedule(0, task);
        }
        let work = work.clone();
        threads.push(
            std::thread::Builder::new()
                .stack_size(8 << 20)
                .spawn(move || {
                    CURRENT.with(|c| c.set(Some((sim, task))));
                    strata_storage_api::pause::install_on_this_thread(pause);
                    {
                        let mut state = sim.lock();
                        while state.baton != Some(task) {
                            state = sim.task_turn[task]
                                .wait(state)
                                .unwrap_or_else(|p| p.into_inner());
                        }
                    }
                    mark_resumed();
                    let output = work(task);
                    let mut state = sim.lock();
                    state.tasks[task].steps.push_back(Step::Finish);
                    state.baton = None;
                    sim.turn.notify_one();
                    output
                })
                .expect("a task thread"),
        );
    }
    let mut state = sim.lock();
    loop {
        let Some(Reverse((at, _, task))) = state.events.pop() else {
            break;
        };
        state.now = at;
        if state.advance(task) {
            state.baton = Some(task);
            sim.task_turn[task].notify_one();
            while state.baton.is_some() {
                state = sim.turn.wait(state).unwrap_or_else(|p| p.into_inner());
            }
            let now = state.now;
            state.schedule(now, task);
        }
    }
    let stuck: Vec<Task> = (0..n)
        .filter(|&t| state.tasks[t].finished_at.is_none())
        .collect();
    assert!(
        stuck.is_empty(),
        "the simulation ran out of events with tasks {stuck:?} unfinished"
    );
    let virtual_ns = state.now;
    let lost_wakeups = state.lost_wakeups;
    let unprofiled = state.unprofiled.clone();
    let meta: Vec<(u64, BTreeMap<&'static str, u32>, u64)> = state
        .tasks
        .iter()
        .map(|t| (t.finished_at.unwrap(), t.calls.clone(), t.paused_ns))
        .collect();
    drop(state);
    let tasks = threads
        .into_iter()
        .zip(meta)
        .map(|(thread, (finished_ns, calls, paused_ns))| TaskReport {
            output: thread.join().expect("a task thread finished"),
            finished_ns,
            calls,
            paused_ns,
        })
        .collect();
    RunReport {
        tasks,
        virtual_ns,
        lost_wakeups,
        unprofiled,
    }
}
