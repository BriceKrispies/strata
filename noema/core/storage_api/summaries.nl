module strata.storage_api.summaries.

type $Recounted :: Recounted(key: str, examined: u64, revision: adt(strata.types.StateRevision, []), held: option(adt(strata.types.SummaryState, [])), recount: adt(strata.types.SummaryState, []), mismatches: array(adt(strata.kernel.summary_check.Mismatch, [])), millis: u128).
note $Recounted :: doc("rust crates/storage-api/src/summaries.rs:14 summaries::Recounted -- What a recount found.").

def $Recounted.differences :: arrow(adt(strata.storage_api.summaries.Recounted, []), [], array(str)).
$Recounted.differences(Self) := hole(array(str), "crates/storage-api/src/summaries.rs:42").
note $Recounted.differences :: doc("rust crates/storage-api/src/summaries.rs:42-47 summaries::Recounted::differences -- The group ids on which the two differ.").

def $Recounted.equal :: arrow(adt(strata.storage_api.summaries.Recounted, []), [], bool).
$Recounted.equal(Self) := hole(bool, "crates/storage-api/src/summaries.rs:33").
note $Recounted.equal :: doc("rust crates/storage-api/src/summaries.rs:33-39 summaries::Recounted::equal -- The summary is ready, holds exactly the groups of the recount, and serves what the independent recount computes.").

