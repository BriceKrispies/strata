module strata.projections.projection.

type $Mode :: InCommit() | Fed(lag_ms: i64).
derive $Mode :: [eq].
note $Mode :: doc("rust crates/projections/src/projection.rs:45 projection::Mode -- How a projection is kept.").
type $IndexSpec :: IndexSpec(fields: array(str)).
derive $IndexSpec :: [eq].
note $IndexSpec :: doc("rust crates/projections/src/projection.rs:56 projection::IndexSpec -- An index of a projection: an equality field and an optional order field, the pair index of KRN-2920. More fields are refused here; the n-field composite (D-8706) plugs in at [`ProjectionDb::index_sql`].").
type $ProjectionDef :: ProjectionDef(name: str, object: adt(strata.types.ObjectTypeId, []), mode: adt(strata.projections.projection.Mode, []), indexes: array(adt(strata.projections.projection.IndexSpec, []))).
derive $ProjectionDef :: [eq].
note $ProjectionDef :: doc("rust crates/projections/src/projection.rs:64 projection::ProjectionDef").
type $BuildStatus :: Building() | Ready() | Stale() | Retired() | Abandoned().
derive $BuildStatus :: [eq].
note $BuildStatus :: doc("rust crates/projections/src/projection.rs:73 projection::BuildStatus -- Where a build is.").
type $Build :: Build(id: i64, name: str, shape: adt(strata.projections.typed.Shape, []), shape_hash: str, status: adt(strata.projections.projection.BuildStatus, []), reason: option(str), base_nonce: u128, position: option(u64), copied_all: bool, stamp: adt(strata.projections.Stamp, []), stamp_seq: u64, whole: bool, caught_up_at: option(i64), started_at: i64, ready_at: option(i64), pages: u64).
note $Build :: doc("rust crates/projections/src/projection.rs:106 projection::Build -- One build of a projection, as recorded.").
type $BuildProgress :: Copying(position: option(u64), pages: u64) | CatchingUp(stamp_seq: u64, head_seq: u64) | Ready(build: i64, stamp: adt(strata.projections.Stamp, [])) | Abandoned(reason: str).
derive $BuildProgress :: [eq].
note $BuildProgress :: doc("rust crates/projections/src/projection.rs:138 projection::BuildProgress -- What a call to [`ProjectionDb::build_step`] did.").
type $ProjectionQuery :: ProjectionQuery(eq: option(tuple(str, adt(strata.projections.typed.Cell, []))), order: option(tuple(str, bool)), after: option(adt(strata.projections.projection.Cursor, [])), limit: u32).
note $ProjectionQuery :: doc("rust crates/projections/src/projection.rs:151 projection::ProjectionQuery -- A read of a projection: an optional equality, an optional order, a cursor and a limit.").
type $Cursor :: Cursor(build: i64, key: i64, id: i64).
derive $Cursor :: [eq].
note $Cursor :: doc("rust crates/projections/src/projection.rs:161 projection::Cursor -- A position in one build. A cursor of a build no longer in service is refused.").
type $Answer :: Answer(stamp: adt(strata.projections.Stamp, []), build: i64, rows: array(array(adt(strata.projections.typed.Cell, []))), next: option(adt(strata.projections.projection.Cursor, []))).
derive $Answer :: [eq].
note $Answer :: doc("rust crates/projections/src/projection.rs:169 projection::Answer -- A stamped answer.").
type $Head :: Head(stamp: adt(strata.projections.Stamp, []), seq: u64).
note $Head :: doc("rust crates/projections/src/projection.rs:178 projection::Head -- The state of the store a build is compared with.").

def $BUILD_PAGE :: arrow(unit, [], u32).
$BUILD_PAGE(Unit) := lit(u32(200)).
note $BUILD_PAGE :: doc("rust crates/projections/src/projection.rs:38-38 projection::BUILD_PAGE [rules: const-as-unit-arrow] -- Records per page of a build, the store's page bound.").

def $Build.table :: arrow(adt(strata.projections.projection.Build, []), [], str).
$Build.table(Self) := hole(str, "crates/projections/src/projection.rs:131").
note $Build.table :: doc("rust crates/projections/src/projection.rs:131-133 projection::Build::table").

def $BuildStatus.as_str :: arrow(adt(strata.projections.projection.BuildStatus, []), [], str).
$BuildStatus.as_str(Building()) := hole(str, "crates/projections/src/projection.rs:85 Building").
$BuildStatus.as_str(Ready()) := hole(str, "crates/projections/src/projection.rs:86 Ready").
$BuildStatus.as_str(Stale()) := hole(str, "crates/projections/src/projection.rs:87 Stale").
$BuildStatus.as_str(Retired()) := hole(str, "crates/projections/src/projection.rs:88 Retired").
$BuildStatus.as_str(Abandoned()) := hole(str, "crates/projections/src/projection.rs:89 Abandoned").
note $BuildStatus.as_str :: doc("rust crates/projections/src/projection.rs:83-91 projection::BuildStatus::as_str").

def $CATCH_UP_BATCH :: arrow(unit, [], int).
$CATCH_UP_BATCH(Unit) := lit(int(1000)).
note $CATCH_UP_BATCH :: doc("rust crates/projections/src/projection.rs:41-41 projection::CATCH_UP_BATCH [rules: const-as-unit-arrow, usize-as-int] -- Events applied per catch-up round.").

def $LAYOUT :: arrow(unit, [], str).
$LAYOUT(Unit) := lit(str("\nCREATE TABLE IF NOT EXISTS proj_def (\n    name TEXT PRIMARY KEY, object TEXT NOT NULL, mode TEXT NOT NULL, indexes TEXT NOT NULL,\n    active INTEGER\n);\nCREATE TABLE IF NOT EXISTS proj_build (\n    id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, shape TEXT NOT NULL,\n    shape_hash TEXT NOT NULL, status TEXT NOT NULL, reason TEXT, base_nonce TEXT NOT NULL,\n    position INTEGER, copied_all INTEGER NOT NULL DEFAULT 0, stamp_nonce TEXT NOT NULL,\n    stamp_revision INTEGER NOT NULL, stamp_seq INTEGER NOT NULL, caught_up_at INTEGER,\n    started_at INTEGER NOT NULL, ready_at INTEGER, pages INTEGER NOT NULL DEFAULT 0,\n    whole INTEGER NOT NULL DEFAULT 1\n);\n")).
note $LAYOUT :: doc("rust crates/projections/src/projection.rs:189-202 projection::LAYOUT [rules: const-as-unit-arrow]").

def $MAX_INDEX_FIELDS :: arrow(unit, [], int).
$MAX_INDEX_FIELDS(Unit) := lit(int(2)).
note $MAX_INDEX_FIELDS :: doc("rust crates/projections/src/projection.rs:61-61 projection::MAX_INDEX_FIELDS [rules: const-as-unit-arrow, usize-as-int] -- The most fields an index of a projection has until composite indexes land.").

def $NULL_KEY :: arrow(unit, [], i64).
$NULL_KEY(Unit) := hole(i64, "crates/projections/src/projection.rs:205").
note $NULL_KEY :: doc("rust crates/projections/src/projection.rs:205-205 projection::NULL_KEY [rules: const-as-unit-arrow] -- The key an order column sorts by: `null` first, as the pair index orders it.").

def $fixed_columns :: arrow(unit, [], array(str)).
$fixed_columns(Unit) := hole(array(str), "crates/projections/src/projection.rs:1196").
note $fixed_columns :: doc("rust crates/projections/src/projection.rs:1196-1198 projection::fixed_columns -- The fixed column names, for callers that print rows.").

