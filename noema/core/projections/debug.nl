module strata.projections.debug.

def $Stamp :: arrow(adt(strata.projections.Stamp, []), [], str).
$Stamp(Stamp(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Stamp { ")), lit(str("nonce: "))]), app(ref(strata.kernel.debug.u128), F1)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.types.StateRevision), F2)]), lit(str(" }"))]).

def $feed.Consumer :: arrow(adt(strata.projections.feed.Consumer, []), [], str).
$feed.Consumer(Consumer(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Consumer { ")), lit(str("cursor: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.projections.feed.FeedSeq, [])]), ref(strata.projections.debug.feed.FeedSeq)), F1)]), lit(str(", rows: "))]), app(app(app(ref(strata.kernel.debug.map, [adt(strata.projections.feed.FeedSeq, []), adt(strata.projections.feed.FeedRow, [])]), ref(strata.projections.debug.feed.FeedSeq)), ref(strata.projections.debug.feed.FeedRow)), F2)]), lit(str(", tombstones: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.projections.feed.FeedSeq, [])]), ref(strata.kernel.debug.str)), ref(strata.projections.debug.feed.FeedSeq)), F3)]), lit(str(" }"))]).

def $feed.FeedBody :: arrow(adt(strata.projections.feed.FeedBody, []), [], str).
$feed.FeedBody(Upsert(F1, F2, F3, F4, F5, F6, F7)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Upsert { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", version: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", created_by: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", created_at: "))]), app(ref(strata.kernel.debug.i64), F5)]), lit(str(", updated_at: "))]), app(ref(strata.kernel.debug.i64), F6)]), lit(str(", cells: "))]), app(app(app(ref(strata.kernel.debug.map, [str, adt(strata.projections.feed.FeedCell, [])]), ref(strata.kernel.debug.str)), ref(strata.projections.debug.feed.FeedCell)), F7)]), lit(str(" }"))]).
$feed.FeedBody(Delete(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Delete { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).
$feed.FeedBody(Tombstone(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Tombstone { ")), lit(str("subject: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).
$feed.FeedBody(Restore(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Restore { ")), lit(str("restored: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(" }"))]).

def $feed.FeedCell :: arrow(adt(strata.projections.feed.FeedCell, []), [], str).
$feed.FeedCell(FeedCell(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FeedCell { ")), lit(str("value: "))]), app(ref(strata.kernel.debug.types.Value), F1)]), lit(str(", subject: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $feed.FeedRow :: arrow(adt(strata.projections.feed.FeedRow, []), [], str).
$feed.FeedRow(FeedRow(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FeedRow { ")), lit(str("schema_version: "))]), app(ref(strata.kernel.debug.u32), F1)]), lit(str(", tenant: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", seq: "))]), app(ref(strata.projections.debug.feed.FeedSeq), F3)]), lit(str(", tenant_schema: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(", body: "))]), app(ref(strata.projections.debug.feed.FeedBody), F5)]), lit(str(" }"))]).

def $feed.FeedSeq :: arrow(adt(strata.projections.feed.FeedSeq, []), [], str).
$feed.FeedSeq(FeedSeq(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FeedSeq { ")), lit(str("epoch: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", index: "))]), app(ref(strata.kernel.debug.u32), F3)]), lit(str(" }"))]).

def $feed.FeedStatus :: arrow(adt(strata.projections.feed.FeedStatus, []), [], str).
$feed.FeedStatus(FeedStatus(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FeedStatus { ")), lit(str("epoch: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", revision: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", head: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(", pending: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(" }"))]).

def $feed.MemorySink :: arrow(adt(strata.projections.feed.MemorySink, []), [], str).
$feed.MemorySink(MemorySink(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MemorySink { ")), lit(str("batches: "))]), app(app(ref(strata.kernel.debug.array, [array(adt(strata.projections.feed.FeedRow, []))]), app(ref(strata.kernel.debug.array, [adt(strata.projections.feed.FeedRow, [])]), ref(strata.projections.debug.feed.FeedRow))), F1)]), lit(str(" }"))]).

def $projection.Answer :: arrow(adt(strata.projections.projection.Answer, []), [], str).
$projection.Answer(Answer(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Answer { ")), lit(str("stamp: "))]), app(ref(strata.projections.debug.Stamp), F1)]), lit(str(", build: "))]), app(ref(strata.kernel.debug.i64), F2)]), lit(str(", rows: "))]), app(app(ref(strata.kernel.debug.array, [array(adt(strata.projections.typed.Cell, []))]), app(ref(strata.kernel.debug.array, [adt(strata.projections.typed.Cell, [])]), ref(strata.projections.debug.typed.Cell))), F3)]), lit(str(", next: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.projections.projection.Cursor, [])]), ref(strata.projections.debug.projection.Cursor)), F4)]), lit(str(" }"))]).

def $projection.Build :: arrow(adt(strata.projections.projection.Build, []), [], str).
$projection.Build(Build(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Build { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", name: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", shape: "))]), app(ref(strata.projections.debug.typed.Shape), F3)]), lit(str(", shape_hash: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", status: "))]), app(ref(strata.projections.debug.projection.BuildStatus), F5)]), lit(str(", reason: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", base_nonce: "))]), app(ref(strata.kernel.debug.u128), F7)]), lit(str(", position: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F8)]), lit(str(", copied_all: "))]), app(ref(strata.kernel.debug.bool), F9)]), lit(str(", stamp: "))]), app(ref(strata.projections.debug.Stamp), F10)]), lit(str(", stamp_seq: "))]), app(ref(strata.kernel.debug.u64), F11)]), lit(str(", whole: "))]), app(ref(strata.kernel.debug.bool), F12)]), lit(str(", caught_up_at: "))]), app(app(ref(strata.kernel.debug.option, [i64]), ref(strata.kernel.debug.i64)), F13)]), lit(str(", started_at: "))]), app(ref(strata.kernel.debug.i64), F14)]), lit(str(", ready_at: "))]), app(app(ref(strata.kernel.debug.option, [i64]), ref(strata.kernel.debug.i64)), F15)]), lit(str(", pages: "))]), app(ref(strata.kernel.debug.u64), F16)]), lit(str(" }"))]).

def $projection.BuildProgress :: arrow(adt(strata.projections.projection.BuildProgress, []), [], str).
$projection.BuildProgress(Copying(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Copying { ")), lit(str("position: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F1)]), lit(str(", pages: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).
$projection.BuildProgress(CatchingUp(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("CatchingUp { ")), lit(str("stamp_seq: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", head_seq: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).
$projection.BuildProgress(Ready(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Ready { ")), lit(str("build: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", stamp: "))]), app(ref(strata.projections.debug.Stamp), F2)]), lit(str(" }"))]).
$projection.BuildProgress(Abandoned(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Abandoned { ")), lit(str("reason: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).

def $projection.BuildStatus :: arrow(adt(strata.projections.projection.BuildStatus, []), [], str).
$projection.BuildStatus(Building()) := lit(str("Building")).
$projection.BuildStatus(Ready()) := lit(str("Ready")).
$projection.BuildStatus(Stale()) := lit(str("Stale")).
$projection.BuildStatus(Retired()) := lit(str("Retired")).
$projection.BuildStatus(Abandoned()) := lit(str("Abandoned")).

def $projection.Cursor :: arrow(adt(strata.projections.projection.Cursor, []), [], str).
$projection.Cursor(Cursor(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Cursor { ")), lit(str("build: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", key: "))]), app(ref(strata.kernel.debug.i64), F2)]), lit(str(", id: "))]), app(ref(strata.kernel.debug.i64), F3)]), lit(str(" }"))]).

def $projection.Head :: arrow(adt(strata.projections.projection.Head, []), [], str).
$projection.Head(Head(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Head { ")), lit(str("stamp: "))]), app(ref(strata.projections.debug.Stamp), F1)]), lit(str(", seq: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(" }"))]).

def $projection.IndexSpec :: arrow(adt(strata.projections.projection.IndexSpec, []), [], str).
$projection.IndexSpec(IndexSpec(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("IndexSpec { ")), lit(str("fields: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F1)]), lit(str(" }"))]).

def $projection.Mode :: arrow(adt(strata.projections.projection.Mode, []), [], str).
$projection.Mode(InCommit()) := lit(str("InCommit")).
$projection.Mode(Fed(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Fed { ")), lit(str("lag_ms: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(" }"))]).

def $projection.ProjectionDef :: arrow(adt(strata.projections.projection.ProjectionDef, []), [], str).
$projection.ProjectionDef(ProjectionDef(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ProjectionDef { ")), lit(str("name: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F2)]), lit(str(", mode: "))]), app(ref(strata.projections.debug.projection.Mode), F3)]), lit(str(", indexes: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.projections.projection.IndexSpec, [])]), ref(strata.projections.debug.projection.IndexSpec)), F4)]), lit(str(" }"))]).

def $projection.ProjectionQuery :: arrow(adt(strata.projections.projection.ProjectionQuery, []), [], str).
$projection.ProjectionQuery(ProjectionQuery(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ProjectionQuery { ")), lit(str("eq: "))]), app(app(ref(strata.kernel.debug.option, [tuple(str, adt(strata.projections.typed.Cell, []))]), app(app(ref(strata.kernel.debug.tuple2, [str, adt(strata.projections.typed.Cell, [])]), ref(strata.kernel.debug.str)), ref(strata.projections.debug.typed.Cell))), F1)]), lit(str(", order: "))]), app(app(ref(strata.kernel.debug.option, [tuple(str, bool)]), app(app(ref(strata.kernel.debug.tuple2, [str, bool]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.bool))), F2)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.projections.projection.Cursor, [])]), ref(strata.projections.debug.projection.Cursor)), F3)]), lit(str(", limit: "))]), app(ref(strata.kernel.debug.u32), F4)]), lit(str(" }"))]).

def $report.Acc :: arrow(adt(strata.projections.report.Acc, []), [], str).
$report.Acc(Acc(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Acc { ")), lit(str("count: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", n: "))]), app(app(ref(strata.kernel.debug.array, [i64]), ref(strata.kernel.debug.i64)), F2)]), lit(str(", sum: "))]), app(app(ref(strata.kernel.debug.array, [i128]), ref(strata.kernel.debug.i128)), F3)]), lit(str(", min: "))]), app(app(ref(strata.kernel.debug.array, [option(i64)]), app(ref(strata.kernel.debug.option, [i64]), ref(strata.kernel.debug.i64))), F4)]), lit(str(", max: "))]), app(app(ref(strata.kernel.debug.array, [option(i64)]), app(ref(strata.kernel.debug.option, [i64]), ref(strata.kernel.debug.i64))), F5)]), lit(str(" }"))]).

def $report.Delivery :: arrow(adt(strata.projections.report.Delivery, []), [], str).
$report.Delivery(Delivery(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Delivery { ")), lit(str("digest: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", recipient: "))]), app(ref(strata.kernel.debug.types.Principal), F2)]), lit(str(", run: "))]), app(ref(strata.kernel.debug.i64), F3)]), lit(str(", csv: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).

def $report.FanOut :: arrow(adt(strata.projections.report.FanOut, []), [], str).
$report.FanOut(FanOut(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("FanOut { ")), lit(str("alias: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", projection: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", cap: "))]), app(ref(strata.kernel.debug.u32), F4)]), lit(str(" }"))]).

def $report.Filter :: arrow(adt(strata.projections.report.Filter, []), [], str).
$report.Filter(Filter(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Filter { ")), lit(str("column: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", op: "))]), app(ref(strata.projections.debug.report.Op), F2)]), lit(str(", value: "))]), app(ref(strata.projections.debug.typed.Cell), F3)]), lit(str(" }"))]).

def $report.Join :: arrow(adt(strata.projections.report.Join, []), [], str).
$report.Join(Join(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Join { ")), lit(str("alias: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", field: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", projection: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(" }"))]).

def $report.Measure :: arrow(adt(strata.projections.report.Measure, []), [], str).
$report.Measure(Measure(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Measure { ")), lit(str("kind: "))]), app(ref(strata.projections.debug.report.MeasureKind), F1)]), lit(str(", column: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(" }"))]).

def $report.MeasureKind :: arrow(adt(strata.projections.report.MeasureKind, []), [], str).
$report.MeasureKind(Count()) := lit(str("Count")).
$report.MeasureKind(Sum()) := lit(str("Sum")).
$report.MeasureKind(Avg()) := lit(str("Avg")).
$report.MeasureKind(Min()) := lit(str("Min")).
$report.MeasureKind(Max()) := lit(str("Max")).

def $report.Op :: arrow(adt(strata.projections.report.Op, []), [], str).
$report.Op(Eq()) := lit(str("Eq")).
$report.Op(Ne()) := lit(str("Ne")).
$report.Op(Lt()) := lit(str("Lt")).
$report.Op(Le()) := lit(str("Le")).
$report.Op(Gt()) := lit(str("Gt")).
$report.Op(Ge()) := lit(str("Ge")).

def $report.ReportDef :: arrow(adt(strata.projections.report.ReportDef, []), [], str).
$report.ReportDef(ReportDef(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ReportDef { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", source: "))]), app(ref(strata.projections.debug.report.Source), F2)]), lit(str(", joins: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.projections.report.Join, [])]), ref(strata.projections.debug.report.Join)), F3)]), lit(str(", fan_out: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.projections.report.FanOut, [])]), ref(strata.projections.debug.report.FanOut)), F4)]), lit(str(", filters: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.projections.report.Filter, [])]), ref(strata.projections.debug.report.Filter)), F5)]), lit(str(", group_by: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", measures: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.projections.report.Measure, [])]), ref(strata.projections.debug.report.Measure)), F7)]), lit(str(", window: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.projections.report.Window, [])]), ref(strata.projections.debug.report.Window)), F8)]), lit(str(", readers: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.RoleId, [])]), ref(strata.kernel.debug.types.RoleId)), F9)]), lit(str(", retention_ms: "))]), app(ref(strata.kernel.debug.i64), F10)]), lit(str(", page_rows: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F11)]), lit(str(" }"))]).

def $report.ReportResult :: arrow(adt(strata.projections.report.ReportResult, []), [], str).
$report.ReportResult(ReportResult(F1, F2, F3, F4, F5, F6)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ReportResult { ")), lit(str("run: "))]), app(ref(strata.kernel.debug.i64), F1)]), lit(str(", report: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", pin: "))]), app(ref(strata.projections.debug.Stamp), F3)]), lit(str(", pages: "))]), app(ref(strata.kernel.debug.u64), F4)]), lit(str(", rows: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.projections.report.ResultRow, [])]), ref(strata.projections.debug.report.ResultRow)), F5)]), lit(str(", expires_at: "))]), app(ref(strata.kernel.debug.i64), F6)]), lit(str(" }"))]).

def $report.ResultRow :: arrow(adt(strata.projections.report.ResultRow, []), [], str).
$report.ResultRow(ResultRow(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ResultRow { ")), lit(str("group: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.projections.typed.Cell, [])]), ref(strata.projections.debug.typed.Cell)), F1)]), lit(str(", measures: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.projections.typed.Cell, [])]), ref(strata.projections.debug.typed.Cell)), F2)]), lit(str(" }"))]).

def $report.RunProgress :: arrow(adt(strata.projections.report.RunProgress, []), [], str).
$report.RunProgress(Running(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Running { ")), lit(str("pages: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", position: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", total: "))]), app(ref(strata.kernel.debug.u64), F3)]), lit(str(" }"))]).
$report.RunProgress(Done(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Done { ")), lit(str("pages: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", groups: "))]), app(ref(strata.kernel.debug.int), F2)]), lit(str(" }"))]).
$report.RunProgress(Abandoned(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Abandoned { ")), lit(str("reason: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).

def $report.Source :: arrow(adt(strata.projections.report.Source, []), [], str).
$report.Source(Projection(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Projection(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).
$report.Source(Records(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Records(")), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(")"))]).
$report.Source(Summary(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Summary(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $report.Window :: arrow(adt(strata.projections.report.Window, []), [], str).
$report.Window(Window(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Window { ")), lit(str("column: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", start: "))]), app(ref(strata.kernel.debug.i64), F2)]), lit(str(", end: "))]), app(ref(strata.kernel.debug.i64), F3)]), lit(str(" }"))]).

def $typed.Cell :: arrow(adt(strata.projections.typed.Cell, []), [], str).
$typed.Cell(Null()) := lit(str("Null")).
$typed.Cell(Int(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Int(")), app(ref(strata.kernel.debug.i64), F1)]), lit(str(")"))]).
$typed.Cell(Text(F1)) := prim(strAppend, [prim(strAppend, [lit(str("Text(")), app(ref(strata.kernel.debug.str), F1)]), lit(str(")"))]).

def $typed.Column :: arrow(adt(strata.projections.typed.Column, []), [], str).
$typed.Column(Column(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Column { ")), lit(str("field: "))]), app(ref(strata.kernel.debug.types.FieldId), F1)]), lit(str(", kind: "))]), app(ref(strata.projections.debug.typed.ColumnKind), F2)]), lit(str(", target: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.types.ObjectTypeId, [])]), ref(strata.kernel.debug.types.ObjectTypeId)), F3)]), lit(str(", time: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(" }"))]).

def $typed.ColumnKind :: arrow(adt(strata.projections.typed.ColumnKind, []), [], str).
$typed.ColumnKind(Int()) := lit(str("Int")).
$typed.ColumnKind(Text()) := lit(str("Text")).
$typed.ColumnKind(Json()) := lit(str("Json")).

def $typed.Shape :: arrow(adt(strata.projections.typed.Shape, []), [], str).
$typed.Shape(Shape(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Shape { ")), lit(str("object: "))]), app(ref(strata.kernel.debug.types.ObjectTypeId), F1)]), lit(str(", columns: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.projections.typed.Column, [])]), ref(strata.projections.debug.typed.Column)), F2)]), lit(str(" }"))]).

