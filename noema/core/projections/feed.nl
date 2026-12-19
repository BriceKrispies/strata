module strata.projections.feed.

type $FeedSeq :: FeedSeq(epoch: u64, revision: u64, index: u32).
derive $FeedSeq :: [eq, cmp].
note $FeedSeq :: doc("rust crates/projections/src/feed.rs:54 feed::FeedSeq -- The order of the feed: an epoch per restore, then the revision, then the place in the commit.").
type $FeedCell :: FeedCell(value: adt(strata.types.Value, []), subject: option(str)).
derive $FeedCell :: [eq].
note $FeedCell :: doc("rust crates/projections/src/feed.rs:62 feed::FeedCell -- One cell of a record row: its value and, for a personal field, the subject whose key seals it.").
type $FeedBody :: Upsert(object: adt(strata.types.ObjectTypeId, []), id: u64, version: u64, created_by: option(str), created_at: i64, updated_at: i64, cells: map(str, adt(strata.projections.feed.FeedCell, []))) | Delete(object: adt(strata.types.ObjectTypeId, []), id: u64) | Tombstone(subject: str) | Restore(restored: u64).
derive $FeedBody :: [eq].
note $FeedBody :: doc("rust crates/projections/src/feed.rs:70 feed::FeedBody").
type $FeedRow :: FeedRow(schema_version: u32, tenant: str, seq: adt(strata.projections.feed.FeedSeq, []), tenant_schema: u64, body: adt(strata.projections.feed.FeedBody, [])).
derive $FeedRow :: [eq].
note $FeedRow :: doc("rust crates/projections/src/feed.rs:94 feed::FeedRow").
type $MemorySink :: MemorySink(batches: array(array(adt(strata.projections.feed.FeedRow, [])))).
note $MemorySink :: doc("rust crates/projections/src/feed.rs:151 feed::MemorySink -- Rows kept in memory, for tests.").
type $FeedStatus :: FeedStatus(epoch: u64, revision: u64, head: u64, pending: u64).
derive $FeedStatus :: [eq].
note $FeedStatus :: doc("rust crates/projections/src/feed.rs:241 feed::FeedStatus -- Where the publisher is: the feed-status contract's answer.").
type $State :: State(epoch: u64, nonce: u128, revision: u64, seq: u64).
note $State :: doc("rust crates/projections/src/feed.rs:251 feed::State").
type $Consumer :: Consumer(cursor: option(adt(strata.projections.feed.FeedSeq, [])), rows: map(adt(strata.projections.feed.FeedSeq, []), adt(strata.projections.feed.FeedRow, [])), tombstones: map(str, adt(strata.projections.feed.FeedSeq, []))).
derive $Consumer :: [eq].
note $Consumer :: doc("rust crates/projections/src/feed.rs:799 feed::Consumer -- A consumer's copy of a tenant's feed: the rows it holds, its cursor and the tombstones seen.").

def $Consumer.current :: arrow(adt(strata.projections.feed.Consumer, []), [], map(tuple(adt(strata.types.ObjectTypeId, []), u64), adt(strata.types.Record, []))).
$Consumer.current(Self) := case(Self, [[_, Rows, _] => prim(arrFold(adt(strata.projections.feed.FeedRow, []), map(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, []))), [app(ref(std.map.values, [adt(strata.projections.feed.FeedSeq, []), adt(strata.projections.feed.FeedRow, [])]), Rows), ref(std.map.empty, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), fn(_, Acc34, map(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])), [], arrow(adt(strata.projections.feed.FeedRow, []), [], map(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, []))), fn(_, R35, adt(strata.projections.feed.FeedRow, []), [], map(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])), case(R35, [[_, _, _, _, Body] => case(Body, [[Obj, Id, _, _, _, _, _] => case(app(ref(strata.projections.feed.FeedRow.record), R35), [[] => app(ref(std.map.remove, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), cmp(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64])), Acc34, con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64], 'Mk', [Obj, Id])), [Rec] => app(ref(std.map.insert, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), cmp(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64])), Acc34, con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64], 'Mk', [Obj, Id]), Rec)]), [Obj, Id] => app(ref(std.map.remove, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), cmp(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64])), Acc34, con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64], 'Mk', [Obj, Id])), [_] => Acc34, [_] => Acc34])])))])]).
note $Consumer.current :: doc("rust crates/projections/src/feed.rs:880-896 feed::Consumer::current [rules: loop-as-recursion] [loops: L882 for carries out: map(tuple(adt(strata.types.ObjectTypeId, []), u64), option(adt(strata.types.Record, []))); exits exhausted] -- The current records: for each record the last surviving row, when it is not a delete.").

def $Consumer.typed_rows :: arrow(adt(strata.projections.feed.Consumer, []), [], arrow(adt(strata.projections.typed.Shape, []), [], array(array(adt(strata.projections.typed.Cell, []))))).
$Consumer.typed_rows(Self, Shape) := case(Shape, [[ShObj, _] => prim(arrFold(adt(std.Tuple2, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), array(array(adt(strata.projections.typed.Cell, [])))), [app(ref(std.map.entries, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), app(ref(strata.projections.feed.Consumer.current), Self)), prim(arrEmpty(array(adt(strata.projections.typed.Cell, []))), []), fn(_, Acc36, array(array(adt(strata.projections.typed.Cell, []))), [], arrow(adt(std.Tuple2, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), [], array(array(adt(strata.projections.typed.Cell, [])))), fn(_, E37, adt(std.Tuple2, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), [], array(array(adt(strata.projections.typed.Cell, []))), case(E37, [[Key38, Rec39] => case(Key38, [[O40, _] => ( app(eq(adt(strata.types.ObjectTypeId, [])), O40, ShObj) -> prim(arrPush(array(adt(strata.projections.typed.Cell, []))), [Acc36, app(ref(strata.projections.typed.Shape.row), Shape, Rec39)]) ; Acc36 )])])))])]).
note $Consumer.typed_rows :: doc("rust crates/projections/src/feed.rs:899-905 feed::Consumer::typed_rows [rules: alias-expanded] -- The typed rows of one type rebuilt from the feed: what the projection of the type holds.").

def $FEED_SCHEMA_VERSION :: arrow(unit, [], u32).
$FEED_SCHEMA_VERSION(Unit) := lit(u32(1)).
note $FEED_SCHEMA_VERSION :: doc("rust crates/projections/src/feed.rs:50-50 feed::FEED_SCHEMA_VERSION [rules: const-as-unit-arrow] -- The version of the row format. A consumer decodes a row under the version it carries.").

def $FeedRow.record :: arrow(adt(strata.projections.feed.FeedRow, []), [], option(adt(strata.types.Record, []))).
$FeedRow.record(Self) := case(Self, [[_, _, _, _, Body] => case(Body, [[Obj, Id, Ver, CB, CA, UA, Cells] => con(std.Option, [adt(strata.types.Record, [])], 'Some', [con(strata.types.Record, [], 'Record', [con(strata.types.RecordId, [], 'RecordId', [Id]), Obj, Ver, case(CB, [[] => con(std.Option, [adt(strata.types.PrincipalId, [])], 'None', []), [P] => case(app(ref(strata.kernel.model.PrincipalId.new), P), [[PV] => con(std.Option, [adt(strata.types.PrincipalId, [])], 'Some', [PV]), [_] => con(std.Option, [adt(strata.types.PrincipalId, [])], 'None', [])])]), con(strata.types.Timestamp, [], 'Timestamp', [CA]), con(strata.types.Timestamp, [], 'Timestamp', [UA]), prim(arrFold(adt(std.Tuple2, [str, adt(strata.projections.feed.FeedCell, [])]), map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))), [app(ref(std.map.entries, [str, adt(strata.projections.feed.FeedCell, [])]), Cells), ref(std.map.empty, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), fn(_, Acc30, map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], arrow(adt(std.Tuple2, [str, adt(strata.projections.feed.FeedCell, [])]), [], map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))), fn(_, E31, adt(std.Tuple2, [str, adt(strata.projections.feed.FeedCell, [])]), [], map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), case(E31, [[F, C33] => case(app(ref(strata.kernel.model.FieldId.new), F), [[Fid32] => app(ref(std.map.insert, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), cmp(adt(strata.types.FieldId, [])), Acc30, Fid32, case(C33, [[V, _] => V])), [_] => Acc30])])))])])]), [_, _] => con(std.Option, [adt(strata.types.Record, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Record, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.Record, [])], 'None', [])])]).
note $FeedRow.record :: doc("rust crates/projections/src/feed.rs:116-140 feed::FeedRow::record -- The record an upsert row carries.").

def $FeedRow.subjects :: arrow(adt(strata.projections.feed.FeedRow, []), [], array(str)).
$FeedRow.subjects(Self) := case(Self, [[_, _, _, _, Body] => case(Body, [[_, _, _, _, _, _, Cells] => prim(arrFold(adt(strata.projections.feed.FeedCell, []), array(str)), [app(ref(std.map.values, [str, adt(strata.projections.feed.FeedCell, [])]), Cells), prim(arrEmpty(str), []), fn(_, Acc26, array(str), [], arrow(adt(strata.projections.feed.FeedCell, []), [], array(str)), fn(_, C27, adt(strata.projections.feed.FeedCell, []), [], array(str), case(C27, [[_, Sub28] => case(Sub28, [[] => Acc26, [S29] => prim(arrPush(str), [Acc26, S29])])])))]), [_, _] => prim(arrEmpty(str), []), [_] => prim(arrEmpty(str), []), [_] => prim(arrEmpty(str), [])])]).
note $FeedRow.subjects :: doc("rust crates/projections/src/feed.rs:105-113 feed::FeedRow::subjects -- The subjects named in the row's personal cells.").

def $digest :: arrow(map(tuple(adt(strata.types.ObjectTypeId, []), u64), adt(strata.types.Record, [])), [], str).
$digest(Records) := app(ref(strata.kernel.canon.hash_of), app(app(ref(strata.kernel.json.array, [adt(strata.types.Record, [])]), ref(strata.kernel.json.types.Record)), app(ref(std.map.values, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), u64]), adt(strata.types.Record, [])]), Records))).
note $digest :: doc("rust crates/projections/src/feed.rs:909-911 feed::digest -- A canonical text of a consumer's current records, for comparisons in tests and the demo.").

def $seal_scope :: arrow(adt(strata.types.ObjectTypeId, []), [], str).
$seal_scope(Object) := prim(strAppend, [lit(str("feed/")), case(Object, [[S] => S])]).
note $seal_scope :: doc("rust crates/projections/src/feed.rs:345-347 feed::seal_scope -- The scope a feed cell is sealed under: its own, so a feed token never opens as a store one.").

