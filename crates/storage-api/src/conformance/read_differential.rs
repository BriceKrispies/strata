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
    /// As the backend serves one: load what the aggregate needs, and what it then names as missing.
    fn aggregate(
        &mut self,
        request: &AggregateRequest,
        ctx: &Context,
    ) -> Result<AggregateResult, DomainError> {
        if let (Some(reopen), Some(_)) = (self.reopen, &self.store) {
            self.store = None;
            self.store = Some(reopen());
        }
        let store = self.store();
        let header = store.load(&ctx.tenant, &[]).expect("the store loads");
        let mut needs = match header.tenant.as_deref() {
            Some(tenant) => strata_kernel::aggregates::needs(&tenant.schema, request),
            None => Vec::new(),
        };
        for _ in 0..32 {
            let state = store.load(&ctx.tenant, &needs).expect("the store loads");
            match strata_kernel::aggregates::run(&state, request, ctx) {
                Err(error) if error.kind == ErrorKind::InsufficientState => {
                    match error.missing.clone() {
                        Some(more) if !needs.contains(&more) => needs.push(more),
                        _ => return Err(error),
                    }
                }
                result => return result,
            }
        }
        panic!("an aggregate kept asking for more state")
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

/// The store answers `Need::IndexPage` exactly as the Need states it (KRN-2525): the records of the
/// fixture's items whose field lies between the bounds, after the position, in the page's order,
/// at most the limit, compared with the kernel's [`strata_kernel::query_plan::index_page`] over the
/// complete state. The read
/// differential cannot see a store that loads too many, because the kernel applies `index_page`
/// again to whatever the store loaded.
pub fn index_pages_follow_the_need(make: &dyn Fn() -> Box<dyn Store>) {
    use strata_kernel::query_plan::{index_page, IndexBound, IndexPosition};
    use strata_kernel::testkit::{field, object, tenant_id};
    let mut text = String::from(
        "scenario index-pages
",
    );
    for i in 0..36u64 {
        let name = ["s:elm", "s:oak", "s:ash", "s:elm", "s:fir"][(i % 5) as usize];
        let rank = if i % 9 == 4 {
            "n".to_string()
        } else {
            format!("i:{}", [5, 3, 1, 3, 0, 6, 5][(i % 7) as usize])
        };
        text.push_str(&format!(
            "op 1 100 create 1={name} 2={rank}
"
        ));
    }
    let mut engine = StoreEngine::new(make);
    records_output(&mut engine, &text);
    let store = engine.store();
    let tenant = tenant_id("t1");
    let item = object("item");
    let all = store.load_complete(&tenant).unwrap().tenant.unwrap();
    assert_eq!(all.records_of(&item).count(), 36, "the items were created");
    let bound = |value: Value, inclusive: bool| IndexBound { value, inclusive };
    let exactly = |value: Value| (bound(value.clone(), true), bound(value, true));
    let mut probes: Vec<(&str, IndexBound, IndexBound)> = Vec::new();
    for name in ["elm", "oak", "ash", "yew"] {
        let (lower, upper) = exactly(Value::Str(name.into()));
        probes.push(("f01", lower, upper));
    }
    for rank in [0, 1, 3, 5, 6, 9] {
        let (lower, upper) = exactly(Value::Int(rank));
        probes.push(("f02", lower, upper));
    }
    for (lo, lo_in, hi, hi_in) in [
        (i64::MIN, true, i64::MAX, true),
        (0, false, 5, true),
        (3, true, 3, false),
        (1, true, 4, false),
        (6, false, i64::MAX, true),
    ] {
        probes.push((
            "f02",
            bound(Value::Int(lo), lo_in),
            bound(Value::Int(hi), hi_in),
        ));
    }
    for (name, lower, upper) in probes {
        let f = field(name);
        for descending in [false, true] {
            let whole = index_page(
                all.records_of(&item),
                &f,
                &lower,
                &upper,
                descending,
                None,
                200,
            );
            let mut positions: Vec<Option<IndexPosition>> = vec![None];
            for record in &whole {
                let value = record.get(&f).clone();
                positions.push(Some(IndexPosition {
                    value: value.clone(),
                    id: record.id,
                }));
                // Between two records of a value, and past the last of it.
                positions.push(Some(IndexPosition {
                    value,
                    id: RecordId(record.id.0 + 1000),
                }));
            }
            positions.push(Some(IndexPosition {
                value: lower.value.clone(),
                id: RecordId(0),
            }));
            for after in positions {
                for limit in [1, 2, 3, 200] {
                    let mut expected: Vec<RecordId> = index_page(
                        all.records_of(&item),
                        &f,
                        &lower,
                        &upper,
                        descending,
                        after.as_ref(),
                        limit,
                    )
                    .into_iter()
                    .map(|r| r.id)
                    .collect();
                    expected.sort();
                    let need = Need::IndexPage {
                        object: item.clone(),
                        field: f.clone(),
                        lower: lower.clone(),
                        upper: upper.clone(),
                        descending,
                        after: after.clone(),
                        limit,
                    };
                    let loaded: Vec<RecordId> = store
                        .load(&tenant, std::slice::from_ref(&need))
                        .unwrap()
                        .tenant
                        .unwrap()
                        .records_of(&item)
                        .map(|r| r.id)
                        .collect();
                    assert_eq!(loaded, expected, "{need:?}");
                }
            }
        }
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

/// `cases` random sequences of the Lean differential's generator, with its reads and fills, and the
/// query drops and definitions only the stores run (`lean_diff::generate_store_reads`), as one
/// scenario file.
pub fn random(cases: usize) -> String {
    let batch: Vec<lean_diff::Scenario> = (0..cases)
        .map(|i| lean_diff::generate_store_reads(lean_diff::case_seed(20_261_125, i)))
        .collect();
    lean_diff::render("s", &batch)
}
