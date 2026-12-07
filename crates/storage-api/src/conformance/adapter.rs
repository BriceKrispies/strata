//! The whole adapter conformance suite behind one entry point, [`adapter_suite`].
//!
//! Every adapter (SQLite, PostgreSQL, whatever comes next) states how to make a fresh store and
//! gets every check, so no backend keeps a list of cases of its own that can fall behind the
//! others. A check added to the suite below runs on every backend the next time it is built;
//! an adapter test file never names an individual check.

use super::{read_differential, *};
use crate::ResidentStore;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::Arc;

/// How an adapter makes the stores the suite needs. Every store a closure returns must be empty
/// and isolated from every other one it returned (a fresh file or database), except the two a
/// [`Backend::pair`] returns, which are two handles on the same data.
pub struct Backend<'a> {
    /// What the report calls the backend.
    pub name: &'a str,
    /// The specification file, for the check that every row of its conformance table has a case.
    pub spec: &'a Path,
    /// The `lean` directory, for the read differential's recorded scenarios.
    pub lean: &'a Path,
    /// A fresh store.
    pub fresh: &'a dyn Fn() -> Box<dyn Store>,
    /// A fresh store that can be shared (the resident cache wraps one).
    pub fresh_shared: &'a dyn Fn() -> Arc<dyn Store>,
    /// A fresh store whose generation nonces are drawn from the seed.
    pub seeded: &'a dyn Fn(u64) -> Box<dyn Store>,
    /// Two handles on one fresh store: a second process's view of the same data.
    pub pair: &'a dyn Fn() -> (Arc<dyn Store>, Box<dyn Store>),
}

/// Run every check against the backend, each group on its own and all of them even when one fails.
/// Prints `conformance[<backend>] <group>: ok` or `FAILED` for each, then panics naming the groups
/// that failed. Returns the number of groups run.
pub fn adapter_suite(backend: &Backend<'_>) -> usize {
    let name = backend.name;
    let mut failed: Vec<&str> = Vec::new();
    let mut groups = 0;
    let mut group = |label: &'static str, body: &dyn Fn()| {
        groups += 1;
        eprintln!("conformance[{name}] {label}: running");
        match catch_unwind(AssertUnwindSafe(body)) {
            Ok(()) => eprintln!("conformance[{name}] {label}: ok"),
            Err(_) => {
                eprintln!("conformance[{name}] {label}: FAILED");
                failed.push(label);
            }
        }
    };
    let shared = || (backend.fresh_shared)();
    let boxed = || (backend.fresh)();

    group("table", &|| {
        let mut ran = run(backend.fresh);
        let spec = strata_spec_parts::read_spec_text(backend.spec).expect("the specification file");
        let mut rows = spec_cases(&spec);
        assert!(rows.len() >= 13, "the table was not read: {rows:?}");
        ran.sort();
        rows.sort();
        assert_eq!(
            ran, rows,
            "the checks that ran are not the rows of the conformance table"
        );
    });
    group("summaries", &|| summaries_conform(boxed().as_ref()));
    group("scoped commits and statistics", &|| {
        scoped_commits_conform(boxed().as_ref());
        archive_moves_mark_their_type(boxed().as_ref());
        statistics_follow_commits(boxed().as_ref());
        statistics_follow_multi_write_commits(boxed().as_ref());
        concurrent_commits_conform(boxed().as_ref());
    });
    group("generation", &|| {
        generation_follows_every_store_method(backend.fresh);
        a_commit_names_the_generation_it_was_decided_on(boxed().as_ref());
        interleaved_commits_and_loads_keep_each_revision_with_one_generation(boxed().as_ref());
        generations_are_reproducible_from_the_seed(backend.seeded);
    });
    group("header residency", &|| {
        let resident = || Box::new(ResidentStore::header_only(shared())) as Box<dyn Store>;
        assert!(
            run(&resident).len() >= 13,
            "the suite ran through the header cache"
        );
        generation_follows_every_store_method(&resident);
        resident_header_is_decoded_once_per_generation(backend.fresh_shared);
        a_commit_leaves_the_resident_header_current(backend.fresh_shared);
        let (first, second) = (backend.pair)();
        a_foreign_commit_refreshes_the_resident_header(first, second.as_ref());
    });
    group("record residency", &|| {
        let resident = || Box::new(ResidentStore::new(shared(), 1 << 22)) as Box<dyn Store>;
        assert!(
            run(&resident).len() >= 13,
            "the suite ran through the record cache"
        );
        resident_records_are_served_at_the_current_generation(backend.fresh_shared);
        a_commit_carries_the_resident_records_and_invalidates_what_it_writes(backend.fresh_shared);
        a_delete_that_clears_references_invalidates_the_referrers(backend.fresh_shared);
        interleaved_commits_between_loads_return_one_generation(backend.fresh_shared, 6);
        resident_bytes_never_exceed_the_budget(backend.fresh_shared, 3);
        let (first, second) = (backend.pair)();
        a_foreign_commit_refreshes_the_resident_records(first, second.as_ref());
    });
    group("ledger audit", &|| {
        a_ledger_transaction_is_audited_in_its_commit_and_a_restore_cannot_drop_it(
            boxed().as_ref(),
        );
    });
    group("read differential", &|| {
        read_differential::agree(
            name,
            backend.fresh,
            &read_differential::fixture(backend.lean),
        );
        read_differential::agree(name, backend.fresh, &read_differential::random(40));
        read_differential::index_pages_follow_the_need(backend.fresh);
    });
    group("bulk jobs", &|| {
        bulk_load_resumes_after_a_stop_at_every_point(backend.fresh);
        a_batch_is_committed_whole_or_not_at_all(boxed().as_ref());
        a_withdrawn_index_answers_from_the_records(boxed().as_ref());
        bulk_jobs_keep_maintained_summaries(backend.fresh);
        a_job_resumed_by_another_principal_commits_each_batch_once(backend.fresh);
        a_stopped_job_restores_what_it_withdrew(backend.fresh);
    });
    group("archive tier", &|| {
        archived_records_leave_every_synchronous_read(boxed().as_ref());
        let resident = ResidentStore::new(shared(), 1 << 22);
        archived_records_leave_every_synchronous_read(&resident);
        erasure_reaches_archived_records(boxed().as_ref());
        the_archive_follows_retention(boxed().as_ref());
        schema_changes_do_not_strand_archived_records(boxed().as_ref());
    });

    assert!(
        failed.is_empty(),
        "conformance[{name}]: {} of {groups} groups failed: {failed:?}",
        failed.len()
    );
    eprintln!("conformance[{name}]: all {groups} groups passed");
    groups
}
