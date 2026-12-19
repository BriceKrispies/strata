module strata.storage_api.covering.

type $Covered(TT) :: Covered(state: adt(strata.types.State, []), outcome: adt(strata.types.Result, [TT, adt(strata.types.DomainError, [])]), settled: bool, loads: int, records: int, wanted: set(adt(strata.types.StateNeed, []))).
note $Covered :: doc("rust crates/storage-api/src/covering.rs:26 covering::Covered -- What [`load_covering`] ended with.").

def $MAX_ROUNDS :: arrow(unit, [], int).
$MAX_ROUNDS(Unit) := lit(int(32)).
note $MAX_ROUNDS :: doc("rust crates/storage-api/src/covering.rs:22-22 covering::MAX_ROUNDS [rules: const-as-unit-arrow, usize-as-int] -- The most rounds of loading one attempt may take after the first, as in [`crate::query`].").

def $read_asking :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], arrow(array(adt(strata.types.StateNeed, [])), [], tuple(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), array(adt(strata.types.StateNeed, []))))))).
$read_asking(State, Request, Ctx, Asked) := hole(tuple(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), array(adt(strata.types.StateNeed, []))), "crates/storage-api/src/covering.rs:112").
note $read_asking :: doc("rust crates/storage-api/src/covering.rs:112-119 covering::read_asking [rules: mut-threading] -- Run a kernel read on `state` as an attempt of [`load_covering`]: when the snapshot lacks state, every need the kernel can name at once goes to `asked` ([`strata_kernel::query_plan::read_missing`]: each record the examined rows refer to, and the page of candidates the read stopped at), so one round answers every row (KRN-2922).").

def $read_asking_with_stats :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], arrow(option(adt(strata.kernel.query_plan.TypeStats, [])), [], arrow(array(adt(strata.types.StateNeed, [])), [], tuple(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), array(adt(strata.types.StateNeed, [])))))))).
$read_asking_with_stats(State, Request, Ctx, Stats, Asked) := hole(tuple(adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])]), array(adt(strata.types.StateNeed, []))), "crates/storage-api/src/covering.rs:122").
note $read_asking_with_stats :: doc("rust crates/storage-api/src/covering.rs:122-142 covering::read_asking_with_stats [rules: mut-threading] -- [`read_asking`] for a read planned with the store's statistics of the query's object type.").

