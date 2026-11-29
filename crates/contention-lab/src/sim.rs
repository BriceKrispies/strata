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
//! - the end of the request.
//!
//! **What is modelled.** A store call needs its tenant (one exclusive resource per tenant: the
//! working set's per-tenant lock and the adapter's per-tenant connection, both held across the call
//! in the deployed process) and a CPU core. The code a request runs between two such points needs a
//! core. There are `cores` cores.
//!
//! **Where the durations come from.** Not from parameters: each is measured while the real code
//! runs, alone on its core, in this process. The time between two points is charged as the CPU time
//! the thread used (`CLOCK_THREAD_CPUTIME_ID`); a store call holds its core for the CPU time it used
//! and its tenant for its wall time (the difference is I/O, the fsync of a commit). The only choices
//! the simulator makes are the number of cores and the order in which a released tenant is granted
//! to its waiters ([`Grant`]).

use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use strata_kernel::TenantId;

/// Which waiter a released tenant goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grant {
    /// The one that has waited longest.
    Fifo,
    /// Any of them, drawn from the seeded generator (a lock that does not queue fairly).
    Random,
    /// As `std::sync::Mutex` on Linux behaves: a release frees the lock and wakes the waiter that
    /// has slept longest, which takes a wake-up delay (drawn from `SimConfig::wake_ns`, measured on
    /// this machine by [`measure_wake_ns`]) before it can try again. A task that is running and asks
    /// for the lock while it is free takes it at once, ahead of the one being woken; a woken waiter
    /// that finds the lock held goes back to sleep at the end of the queue.
    Futex,
}

#[derive(Clone, Debug)]
pub struct SimConfig {
    pub cores: usize,
    pub grant: Grant,
    pub seed: u64,
    /// Measured wake-up delays of a sleeping `std::sync::Mutex` waiter, in nanoseconds, for
    /// [`Grant::Futex`]; one is drawn per wake-up.
    pub wake_ns: Vec<u64>,
}

/// Measure, `samples` times, how long a thread asleep on a `std::sync::Mutex` takes to hold it after
/// its holder releases it. Made apart from any contention run.
pub fn measure_wake_ns(samples: usize) -> Vec<u64> {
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
    ns.sort_unstable();
    ns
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
    /// Store calls, by name, this task made: what the simulated request did.
    calls: BTreeMap<&'static str, u32>,
    paused_ns: u64,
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
    /// Wake-ups of a sleeping waiter that found the lock taken by a running task.
    lost_wakeups: u64,
    /// Total wall time the real code ran, to report how much of the run was the code itself.
    real_ns: u64,
    /// Whether each task is a waiter being woken (for counting lost wake-ups).
    waking: Vec<bool>,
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
                Step::ReleaseCore => match self.core_waiters.pop_front() {
                    // The core passes straight to the next waiter, whose TakeCore is now done.
                    Some(next) => {
                        let now = self.now;
                        self.schedule(now, next)
                    }
                    None => self.cores_free += 1,
                },
                Step::Take(resource) => {
                    let woken = std::mem::take(&mut self.waking[task]);
                    let holder = self.resources.entry(resource).or_insert(Holder {
                        held: false,
                        waiters: VecDeque::new(),
                    });
                    if holder.held {
                        holder.waiters.push_back(task);
                        if woken {
                            self.lost_wakeups += 1;
                        }
                        return false;
                    }
                    holder.held = true;
                }
                Step::Release(resource) if self.grant == Grant::Futex => {
                    let holder = self.resources.get_mut(&resource).unwrap();
                    holder.held = false;
                    if let Some(next) = holder.waiters.pop_front() {
                        // The woken waiter tries again after the wake-up delay; until then the
                        // lock is free for whoever runs first.
                        let draw = self.next_random() as usize % self.wake_ns.len();
                        let at = self.now + self.wake_ns[draw];
                        self.tasks[next].steps.push_front(Step::Take(resource));
                        self.waking[next] = true;
                        self.schedule(at, next);
                    }
                }
                Step::Release(resource) => {
                    let pick = {
                        let waiting = self.resources[&resource].waiters.len();
                        match (waiting, self.grant) {
                            (0, _) => None,
                            (_, Grant::Fifo) => Some(0),
                            (n, Grant::Random) => Some((self.next_random() % n as u64) as usize),
                            (_, Grant::Futex) => unreachable!(),
                        }
                    };
                    let holder = self.resources.get_mut(&resource).unwrap();
                    match pick {
                        Some(at) => {
                            let next = holder.waiters.remove(at).unwrap();
                            let now = self.now;
                            self.schedule(now, next);
                        }
                        None => holder.held = false,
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
    /// Wall and CPU clocks when this thread last got the baton.
    static RESUMED: Cell<(Instant, u64)> = Cell::new((Instant::now(), 0));
}

fn cpu_ns() -> u64 {
    let t = rustix::time::clock_gettime(rustix::time::ClockId::ThreadCPUTime);
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

fn mark_resumed() {
    RESUMED.with(|r| r.set((Instant::now(), cpu_ns())));
}

/// CPU time this thread used since it last got the baton.
fn cpu_since_resumed() -> (u64, u64) {
    let (wall, cpu) = RESUMED.with(Cell::get);
    (cpu_ns().saturating_sub(cpu), wall.elapsed().as_nanos() as u64)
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

    /// The CPU the task used since it was resumed, charged as work on a core.
    fn charge_gap(&self, task: Task, steps: &mut Vec<Step>) {
        let (cpu, wall) = cpu_since_resumed();
        self.lock().real_ns += wall;
        let _ = task;
        steps.extend([Step::TakeCore, Step::Wait(cpu), Step::ReleaseCore]);
    }
}

/// Pass a store call through the simulator, when the calling thread is a simulated task; otherwise
/// just make it.
pub fn gate<T>(name: &'static str, tenant: Resource, call: impl FnOnce() -> T) -> T {
    let Some((sim, task)) = CURRENT.with(Cell::get) else {
        return call();
    };
    let mut steps = Vec::new();
    sim.charge_gap(task, &mut steps);
    steps.extend([Step::Take(tenant.clone()), Step::TakeCore, Step::Resume]);
    sim.yield_with(task, steps);
    let (wall0, cpu0) = (Instant::now(), cpu_ns());
    let out = call();
    let cpu = cpu_ns().saturating_sub(cpu0);
    let wall = (wall0.elapsed().as_nanos() as u64).max(cpu);
    {
        let mut state = sim.lock();
        state.real_ns += wall;
        *state.tasks[task].calls.entry(name).or_default() += 1;
    }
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

/// The pause of a lost race, in virtual time.
fn pause(duration: Duration) {
    let Some((sim, task)) = CURRENT.with(Cell::get) else {
        std::thread::sleep(duration);
        return;
    };
    let ns = duration.as_nanos() as u64;
    let mut steps = Vec::new();
    sim.charge_gap(task, &mut steps);
    steps.extend([Step::Wait(ns), Step::Resume]);
    sim.lock().tasks[task].paused_ns += ns;
    sim.yield_with(task, steps);
}

/// What one simulated task did.
#[derive(Clone, Debug)]
pub struct TaskReport<T> {
    pub output: T,
    /// Virtual nanoseconds from the start of the run to the end of the request.
    pub finished_ns: u64,
    pub calls: BTreeMap<&'static str, u32>,
    pub paused_ns: u64,
}

pub struct RunReport<T> {
    pub tasks: Vec<TaskReport<T>>,
    pub virtual_ns: u64,
    pub real_code_ns: u64,
    pub lost_wakeups: u64,
}

/// Run `n` tasks, all started at virtual time 0, each running `work(i)` on a thread of its own
/// under the simulator.
pub fn run<T: Send + 'static>(
    config: &SimConfig,
    n: usize,
    work: impl Fn(usize) -> T + Send + Sync + 'static,
) -> RunReport<T> {
    // The simulator lives for the run; tasks refer to it as 'static, so it is leaked (a few hundred
    // bytes per run of a measuring tool).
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
            lost_wakeups: 0,
            real_ns: 0,
            waking: vec![false; n],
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
                    let mut steps = Vec::new();
                    sim.charge_gap(task, &mut steps);
                    steps.push(Step::Finish);
                    let mut state = sim.lock();
                    state.tasks[task].steps.extend(steps);
                    state.baton = None;
                    sim.turn.notify_one();
                    output
                })
                .expect("a task thread"),
        );
    }
    // The scheduler: take the earliest event, advance its task, and run the task's real code when
    // it must be resumed.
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
            // The task queued its next steps; take them now, at the same virtual time.
            let now = state.now;
            state.schedule(now, task);
        }
    }
    let stuck: Vec<Task> = (0..n)
        .filter(|&t| state.tasks[t].finished_at.is_none())
        .collect();
    assert!(stuck.is_empty(), "the simulation ran out of events with tasks {stuck:?} unfinished");
    let virtual_ns = state.now;
    let real_code_ns = state.real_ns;
    let lost_wakeups = state.lost_wakeups;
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
        real_code_ns,
        lost_wakeups,
    }
}
