//! The read differential through a store (D-8700, SCL-004): the scenario files the Lean model and
//! the kernel run are run again through a store, by [`execute`] and [`query`], and must print
//! exactly what the kernel prints. The kernel's output is held to the Lean model by
//! `strata-verification`'s correspondence tests, so a store that agrees here agrees with the model.

use crate::{execute, query, ExecuteError, Store};
use strata_kernel::*;
use strata_verification::lean::{
    engine_output, fixture_setup, fixture_tenant, hand_written, item, kernel_output, scenarios,
    show_tenant, Engine, FIXTURE_COUNT, FIXTURE_SEED,
};
use strata_verification::lean_diff;

/// A store behind the scenario runner. Every scenario starts from a fresh store.
pub struct StoreEngine<'a> {
    make: &'a dyn Fn() -> Box<dyn Store>,
    store: Box<dyn Store>,
}

impl<'a> StoreEngine<'a> {
    pub fn new(make: &'a dyn Fn() -> Box<dyn Store>) -> Self {
        StoreEngine {
            make,
            store: make(),
        }
    }
}

fn kind(error: ExecuteError) -> ErrorKind {
    match error {
        ExecuteError::Domain(e) => e.kind,
        ExecuteError::Store(e) => panic!("the store failed: {e}"),
    }
}

impl Engine for StoreEngine<'_> {
    fn reset(&mut self) {
        self.store = (self.make)();
        for (ctx, intent) in fixture_setup() {
            execute(&*self.store, &intent, &ctx).expect("the fixture world installs");
        }
    }
    fn step(&mut self, intent: &Intent, ctx: &Context) -> Result<(), ErrorKind> {
        execute(&*self.store, intent, ctx).map(|_| ()).map_err(kind)
    }
    fn read(&mut self, request: &ReadRequest, ctx: &Context) -> Result<ReadResult, ErrorKind> {
        query(&*self.store, request, ctx).map_err(kind)
    }
    fn state(&mut self) -> Vec<String> {
        [1u64, 2]
            .iter()
            .flat_map(|n| {
                let state = self
                    .store
                    .load(&fixture_tenant(*n), &[Need::AllOf(item())])
                    .expect("the store loads the tenant");
                show_tenant(*n, state.tenant.as_deref())
            })
            .collect()
    }
    fn schema(&mut self, tenant: &TenantId) -> Option<TenantSchema> {
        let state = self
            .store
            .load(tenant, &[])
            .expect("the store loads the tenant");
        state.tenant.map(|t| TenantSchema::clone(&t.schema))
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
    let want = kernel_output(text);
    let got = engine_output(&mut StoreEngine::new(make), text);
    if let Some(difference) = first_difference(&want, &got) {
        panic!("{name} differs from the kernel: {difference}");
    }
}

/// The committed fixture file under `lean_dir`: the generated scenarios with reads, and the
/// hand-written ones that reach the window, page and candidate bounds.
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

/// `cases` random sequences of the Lean differential's generator, as one scenario file.
pub fn random(cases: usize) -> String {
    let batch: Vec<lean_diff::Scenario> = (0..cases)
        .map(|i| lean_diff::generate(lean_diff::case_seed(20_261_125, i)))
        .collect();
    lean_diff::render("s", &batch)
}
