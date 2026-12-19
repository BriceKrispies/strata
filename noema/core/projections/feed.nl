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
$Consumer.current(Self) := hole(map(tuple(adt(strata.types.ObjectTypeId, []), u64), adt(strata.types.Record, [])), "crates/projections/src/feed.rs:880").
note $Consumer.current :: doc("rust crates/projections/src/feed.rs:880-896 feed::Consumer::current [rules: loop-as-recursion] [loops: L882 for carries out: map(tuple(adt(strata.types.ObjectTypeId, []), u64), option(adt(strata.types.Record, []))); exits exhausted] -- The current records: for each record the last surviving row, when it is not a delete.").

def $Consumer.typed_rows :: arrow(adt(strata.projections.feed.Consumer, []), [], arrow(adt(strata.projections.typed.Shape, []), [], array(array(adt(strata.projections.typed.Cell, []))))).
$Consumer.typed_rows(Self, Shape) := hole(array(array(adt(strata.projections.typed.Cell, []))), "crates/projections/src/feed.rs:899").
note $Consumer.typed_rows :: doc("rust crates/projections/src/feed.rs:899-905 feed::Consumer::typed_rows [rules: alias-expanded] -- The typed rows of one type rebuilt from the feed: what the projection of the type holds.").

def $FEED_SCHEMA_VERSION :: arrow(unit, [], u32).
$FEED_SCHEMA_VERSION(Unit) := lit(u32(1)).
note $FEED_SCHEMA_VERSION :: doc("rust crates/projections/src/feed.rs:50-50 feed::FEED_SCHEMA_VERSION [rules: const-as-unit-arrow] -- The version of the row format. A consumer decodes a row under the version it carries.").

def $FeedRow.record :: arrow(adt(strata.projections.feed.FeedRow, []), [], option(adt(strata.types.Record, []))).
$FeedRow.record(Self) := hole(option(adt(strata.types.Record, [])), "crates/projections/src/feed.rs:116").
note $FeedRow.record :: doc("rust crates/projections/src/feed.rs:116-140 feed::FeedRow::record -- The record an upsert row carries.").

def $FeedRow.subjects :: arrow(adt(strata.projections.feed.FeedRow, []), [], array(str)).
$FeedRow.subjects(Self) := hole(array(str), "crates/projections/src/feed.rs:105").
note $FeedRow.subjects :: doc("rust crates/projections/src/feed.rs:105-113 feed::FeedRow::subjects -- The subjects named in the row's personal cells.").

def $digest :: arrow(map(tuple(adt(strata.types.ObjectTypeId, []), u64), adt(strata.types.Record, [])), [], str).
$digest(Records) := hole(str, "crates/projections/src/feed.rs:909").
note $digest :: doc("rust crates/projections/src/feed.rs:909-911 feed::digest -- A canonical text of a consumer's current records, for comparisons in tests and the demo.").

def $seal_scope :: arrow(adt(strata.types.ObjectTypeId, []), [], str).
$seal_scope(Object) := hole(str, "crates/projections/src/feed.rs:345").
note $seal_scope :: doc("rust crates/projections/src/feed.rs:345-347 feed::seal_scope -- The scope a feed cell is sealed under: its own, so a feed token never opens as a store one.").

