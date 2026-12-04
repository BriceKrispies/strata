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
    /// The aggregates that loaded more than their first Needs.
    pub followed: usize,
}

impl<'a> StoreEngine<'a> {
    pub fn new(make: &'a dyn Fn() -> Box<dyn Store>) -> Self {
        StoreEngine {
            make,
            reopen: None,
            store: None,
            followed: 0,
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
    /// As the backend serves one ([`crate::aggregate`]): the aggregate's Needs, then what it names as
    /// missing.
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
        let Some(tenant) = header.tenant.as_deref() else {
            return strata_kernel::aggregates::run(&header, request, ctx);
        };
        let run = crate::aggregate(store, &ctx.tenant, &tenant.schema, request, ctx)
            .expect("the store loads")
            .expect("an aggregate stops asking for more state");
        if run.rounds > 1 {
            self.followed += 1;
        }
        run.outcome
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

/// Panic with the first difference when the store does not print what the kernel prints. Returns how
/// many aggregates loaded more than their first Needs.
pub fn agree(name: &str, make: &dyn Fn() -> Box<dyn Store>, text: &str) -> usize {
    agree_with(name, StoreEngine::new(make), text)
}

/// [`agree`] for an engine built with options, such as [`StoreEngine::reopening`].
pub fn agree_with(name: &str, mut engine: StoreEngine<'_>, text: &str) -> usize {
    let want = records_output(&mut KernelRecords::new(), text);
    let got = records_output(&mut engine, text);
    if let Some(difference) = first_difference(&want, &got) {
        panic!("{name} differs from the kernel: {difference}");
    }
    engine.followed
}

/// The store answers `StateNeed::IndexPage`, `StateNeed::PairPage` and `StateNeed::ByField` exactly as the StateNeed states
/// it (KRN-2525, KRN-2921): the records of the fixture's items whose field lies between the bounds, or
/// whose name is the value, after the position, at most the limit, compared with the kernel's
/// [`strata_kernel::query_plan::index_page`] and [`strata_kernel::query_plan::pair_page`] over the
/// complete state. The read differential cannot see a store that loads too many, because the kernel
/// computes the page again over whatever the store loaded. The names include keys under, at and past
/// the index key limit, and the pages are checked after the creates and again after updates and
/// deletes, so an index row a change left behind shows.
pub fn index_pages_follow_the_need(make: &dyn Fn() -> Box<dyn Store>) {
    use strata_kernel::testkit::{object, tenant_id};
    let tenant = tenant_id("t1");
    let names = page_names();
    let mut creates = String::from("scenario index-pages\n");
    for i in 0..45usize {
        let name = &names[i % names.len()].0;
        let rank = if i % 9 == 4 {
            "n".to_string()
        } else {
            format!("i:{}", [5, 3, 1, 3, 0, 6, 5][i % 7])
        };
        creates.push_str(&format!("op 1 100 create 1={name} 2={rank}\n"));
    }
    let ids: Vec<u64> = {
        let mut engine = StoreEngine::new(make);
        records_output(&mut engine, &creates);
        let store = engine.store();
        let all = store.load_complete(&tenant).unwrap().tenant.unwrap();
        pages_follow_the_need(store, &all, "after the creates");
        all.records_of(&object("item")).map(|r| r.id.0).collect()
    };
    assert_eq!(ids.len(), 45, "the items were created");
    // Move records between values, across ranks and across the key limit, and delete some.
    let mut changes = creates;
    for (i, id) in ids.iter().enumerate() {
        let name = |k: usize| &names[(i * k) % names.len()].0;
        match i % 6 {
            0 => changes.push_str(&format!("op 1 100 patch {id} 2=i:{}\n", 7 - (i % 5) as i64)),
            1 => changes.push_str(&format!("op 1 100 patch {id} 1={}\n", name(7))),
            2 => changes.push_str(&format!("op 1 100 delete {id}\n")),
            3 => changes.push_str(&format!(
                "op 1 100 update {id} 1={} 2=i:{}\n",
                name(3),
                i % 4
            )),
            4 => changes.push_str(&format!("op 1 100 patch {id} 2=n\n")),
            _ => {}
        }
    }
    let mut engine = StoreEngine::new(make);
    let out = records_output(&mut engine, &changes);
    assert!(!out.contains("err"), "every change is accepted:\n{out}");
    let store = engine.store();
    let all = store.load_complete(&tenant).unwrap().tenant.unwrap();
    assert_eq!(
        all.records_of(&object("item")).count(),
        45 - 8,
        "the deletes went through"
    );
    pages_follow_the_need(store, &all, "after updates and deletes");
}

/// The names of [`index_pages_follow_the_need`]: four words, and keys of 230, 239, 240 and 241 bytes
/// (`{"Str":"k…"}` is ten bytes more than the name), as scenario tokens and values.
fn page_names() -> Vec<(String, Value)> {
    let words =
        ["elm", "oak", "ash", "elm", "fir"].map(|w| (format!("s:{w}"), Value::Str(w.to_string())));
    let long = [220, 229, 230, 231].map(|n| (format!("s*{n}:k"), Value::Str("k".repeat(n))));
    words.into_iter().chain(long).collect()
}

/// The pages of every probe of [`index_pages_follow_the_need`], loaded from `store`, against the
/// kernel's definition over `all`.
fn pages_follow_the_need(store: &dyn Store, all: &TenantState, when: &str) {
    use strata_kernel::query_plan::{
        index_page, order_value, pair_page, IndexBound, IndexPosition,
    };
    use strata_kernel::testkit::{field, object, tenant_id};
    let tenant = tenant_id("t1");
    let item = object("item");
    let sorted = |records: Vec<&Arc<Record>>| -> Vec<RecordId> {
        let mut ids: Vec<RecordId> = records.into_iter().map(|r| r.id).collect();
        ids.sort();
        ids
    };
    let loaded = |need: &StateNeed| -> Vec<RecordId> {
        store
            .load(&tenant, std::slice::from_ref(need))
            .unwrap()
            .tenant
            .unwrap()
            .records_of(&item)
            .map(|r| r.id)
            .collect()
    };
    // Every record's position in a page, between two records of a value, past the last of it, and
    // before the first.
    let positions = |whole: &[&Arc<Record>], key: &dyn Fn(&Record) -> Value, first: Value| {
        let mut positions: Vec<Option<IndexPosition>> = vec![None];
        for record in whole {
            let value = key(record);
            positions.push(Some(IndexPosition {
                value: value.clone(),
                id: record.id,
            }));
            positions.push(Some(IndexPosition {
                value,
                id: RecordId(record.id.0 + 1000),
            }));
        }
        positions.push(Some(IndexPosition {
            value: first,
            id: RecordId(0),
        }));
        positions
    };
    let bound = |value: Value, inclusive: bool| IndexBound { value, inclusive };
    let mut names: Vec<Value> = page_names().into_iter().map(|(_, v)| v).collect();
    names.push(Value::Str("yew".into()));
    let mut probes: Vec<(&str, IndexBound, IndexBound)> = Vec::new();
    for name in &names {
        probes.push(("f01", bound(name.clone(), true), bound(name.clone(), true)));
    }
    for rank in [0, 1, 3, 5, 6, 7, 9] {
        probes.push((
            "f02",
            bound(Value::Int(rank), true),
            bound(Value::Int(rank), true),
        ));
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
        let key = |r: &Record| r.get(&f).clone();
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
            for after in positions(&whole, &key, lower.value.clone()) {
                for limit in [1, 2, 3, 200] {
                    let expected = sorted(index_page(
                        all.records_of(&item),
                        &f,
                        &lower,
                        &upper,
                        descending,
                        after.as_ref(),
                        limit,
                    ));
                    let need = StateNeed::IndexPage {
                        object: item.clone(),
                        field: f.clone(),
                        lower: lower.clone(),
                        upper: upper.clone(),
                        descending,
                        after: after.clone(),
                        limit,
                    };
                    assert_eq!(loaded(&need), expected, "{when}: {need:?}");
                }
            }
        }
    }
    // A lookup of each name, and the pages of the pair (name, rank) the fixture's `q_pair` reads.
    let (by_name, rank) = (field("f01"), "f02");
    let key = |r: &Record| order_value(r, rank);
    for value in &names {
        let need = StateNeed::ByField {
            object: item.clone(),
            field: by_name.clone(),
            value: value.clone(),
        };
        let expected: Vec<RecordId> = all
            .records_of(&item)
            .filter(|r| r.get(&by_name) == value)
            .map(|r| r.id)
            .collect();
        assert_eq!(loaded(&need), expected, "{when}: {need:?}");
        for descending in [false, true] {
            let whole = pair_page(
                all.records_of(&item),
                &by_name,
                value,
                rank,
                descending,
                None,
                200,
            );
            for after in positions(&whole, &key, Value::Null) {
                for limit in [1, 2, 3, 200] {
                    let expected = sorted(pair_page(
                        all.records_of(&item),
                        &by_name,
                        value,
                        rank,
                        descending,
                        after.as_ref(),
                        limit,
                    ));
                    let need = StateNeed::PairPage {
                        object: item.clone(),
                        field: by_name.clone(),
                        value: value.clone(),
                        order: rank.to_string(),
                        descending,
                        after: after.clone(),
                        limit,
                    };
                    assert_eq!(loaded(&need), expected, "{when}: {need:?}");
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
