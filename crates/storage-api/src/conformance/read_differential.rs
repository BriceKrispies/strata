//! The read differential through a store (D-8700, SCL-004): the record lines of the scenario files the
//! Lean model and the kernel run are run again through a store, by [`execute`] and [`query`], and must
//! print exactly what the kernel's world prints for them. The kernel is held to the Lean model by
//! `strata-verification`'s correspondence tests, so a store that agrees here agrees with the model.

use crate::{execute, query, ExecuteError, Store};
use std::sync::Arc;
use strata_kernel::*;
use strata_verification::lean::{
    hand_written, record_fixture, records_output, scenarios, KernelRecords, RecordEngine,
    FIXTURE_COUNT, FIXTURE_SEED,
};
use strata_verification::lean_diff;

/// A store behind the record runner. Every scenario starts from a fresh store, made when the
/// scenario first uses it. With `reopen`, the store is dropped and opened again before every
/// read, so reads are answered from what the store kept, not from what it holds in memory.
pub struct StoreEngine<'a> {
    make: &'a dyn Fn() -> Box<dyn Store>,
    reopen: Option<&'a dyn Fn() -> Box<dyn Store>>,
    store: Option<Box<dyn Store>>,
}

impl<'a> StoreEngine<'a> {
    pub fn new(make: &'a dyn Fn() -> Box<dyn Store>) -> Self {
        StoreEngine {
            make,
            reopen: None,
            store: None,
        }
    }

    /// Reopen the store with `reopen` before every read.
    pub fn reopening(mut self, reopen: &'a dyn Fn() -> Box<dyn Store>) -> Self {
        self.reopen = Some(reopen);
        self
    }

    fn store(&mut self) -> &dyn Store {
        let make = self.make;
        &**self.store.get_or_insert_with(|| {
            let store = make();
            for (ctx, intent) in record_fixture() {
                execute(&*store, &intent, &ctx).expect("the fixture world installs");
            }
            store
        })
    }
}

fn kind(error: ExecuteError) -> ErrorKind {
    match error {
        ExecuteError::Domain(e) => e.kind,
        ExecuteError::Store(e) => panic!("the store failed: {e}"),
    }
}

impl RecordEngine for StoreEngine<'_> {
    fn reset(&mut self) {
        self.store = None;
    }
    fn step(&mut self, intent: &Intent, ctx: &Context) -> Result<(), ErrorKind> {
        execute(self.store(), intent, ctx).map(|_| ()).map_err(kind)
    }
    fn read(&mut self, request: &ReadRequest, ctx: &Context) -> Result<ReadResult, DomainError> {
        if let (Some(reopen), Some(_)) = (self.reopen, &self.store) {
            self.store = None;
            self.store = Some(reopen());
        }
        query(self.store(), request, ctx).map_err(|error| match error {
            ExecuteError::Domain(e) => e,
            ExecuteError::Store(e) => panic!("the store failed: {e}"),
        })
    }
    fn tenant(&mut self, tenant: &TenantId) -> Option<Arc<TenantState>> {
        if let (Some(reopen), Some(_)) = (self.reopen, &self.store) {
            self.store = None;
            self.store = Some(reopen());
        }
        self.store()
            .load_complete(tenant)
            .expect("the store loads the tenant")
            .tenant
    }
}

/// The first line on which `got` differs from the kernel's `want`, with its scenario.
fn first_difference(want: &str, got: &str) -> Option<String> {
    let mut scenario = "";
    for (i, (a, b)) in want.lines().zip(got.lines()).enumerate() {
        if a.starts_with("scenario ") {
            scenario = a;
        }
        if a != b {
            return Some(format!(
                "{scenario}, line {}: kernel `{a}`, store `{b}`",
                i + 1
            ));
        }
    }
    (want.lines().count() != got.lines().count()).then(|| "the outputs differ in length".into())
}

/// Panic with the first difference when the store does not print what the kernel prints.
pub fn agree(name: &str, make: &dyn Fn() -> Box<dyn Store>, text: &str) {
    agree_with(name, StoreEngine::new(make), text);
}

/// [`agree`] for an engine built with options, such as [`StoreEngine::reopening`].
pub fn agree_with(name: &str, mut engine: StoreEngine<'_>, text: &str) {
    let want = records_output(&mut KernelRecords::new(), text);
    let got = records_output(&mut engine, text);
    if let Some(difference) = first_difference(&want, &got) {
        panic!("{name} differs from the kernel: {difference}");
    }
}

/// The committed fixture file under `lean_dir`: the generated scenarios, and the hand-written ones
/// that reach the window, page and candidate bounds.
pub fn fixture(lean_dir: &std::path::Path) -> String {
    let committed = std::fs::read_to_string(lean_dir.join("fixtures").join("scenarios.txt"))
        .expect("the committed fixture is readable")
        .replace("\r\n", "\n");
    format!(
        "{}{}",
        scenarios(FIXTURE_SEED, FIXTURE_COUNT),
        hand_written(&committed)
    )
}

/// `cases` random sequences of the Lean differential's generator, with its reads and fills, as one
/// scenario file.
pub fn random(cases: usize) -> String {
    let batch: Vec<lean_diff::Scenario> = (0..cases)
        .map(|i| lean_diff::generate_reads(lean_diff::case_seed(20_261_125, i)))
        .collect();
    lean_diff::render("s", &batch)
}
