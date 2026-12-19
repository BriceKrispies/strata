module strata.storage_api.summaries.

type $Recounted :: Recounted(key: str, examined: u64, revision: adt(strata.types.StateRevision, []), held: option(adt(strata.types.SummaryState, [])), recount: adt(strata.types.SummaryState, []), mismatches: array(adt(strata.kernel.summary_check.Mismatch, [])), millis: u128).
note $Recounted :: doc("rust crates/storage-api/src/summaries.rs:14 summaries::Recounted -- What a recount found.").

def $Recounted.differences :: arrow(adt(strata.storage_api.summaries.Recounted, []), [], array(str)).
$Recounted.differences(Self) := case(Self, [[_, _, _, Held, Rec, _, _] => case(Held, [[] => case(Rec, [[_, _, G] => app(ref(std.map.keys, [str, adt(strata.types.SummaryGroup, [])]), G)]), [H] => app(app(ref(strata.kernel.summary.differences), H), Rec)])]).
note $Recounted.differences :: doc("rust crates/storage-api/src/summaries.rs:42-47 summaries::Recounted::differences -- The group ids on which the two differ.").

def $Recounted.equal :: arrow(adt(strata.storage_api.summaries.Recounted, []), [], bool).
$Recounted.equal(Self) := case(Self, [[_, _, _, Held, Rec, Mm, _] => ( prim(intEq, [prim(arrLen(adt(strata.kernel.summary_check.Mismatch, [])), [Mm]), lit(int(0))]) -> case(Held, [[] => lit(bool(false)), [H] => case(H, [[_, Ready, _] => ( Ready -> app(app(ref(strata.kernel.summary.same_groups), H), Rec) ; lit(bool(false)) )])]) ; lit(bool(false)) )]).
note $Recounted.equal :: doc("rust crates/storage-api/src/summaries.rs:33-39 summaries::Recounted::equal -- The summary is ready, holds exactly the groups of the recount, and serves what the independent recount computes.").

