module strata.protocol.ws.

type $ClientMessage :: Subscribe(req: str, sub: str, objects: option(array(str)), kinds: option(array(str)), segments: option(array(str)), units: option(array(str)), transitions: option(array(str)), after: option(u64)) | Unsubscribe(req: str, sub: str) | Ack(n: u64) | Ping(nonce: u64) | Cancel(req: str, run: str) | Diag(level: str, event: str, correlation: str, detail: str).
derive $ClientMessage :: [eq].
note $ClientMessage :: doc("rust crates/protocol/src/ws.rs:45 ws::ClientMessage").
type $SessionState :: Anonymous() | Active() | Expired() | Revoked().
derive $SessionState :: [eq].
note $SessionState :: doc("rust crates/protocol/src/ws.rs:95 ws::SessionState").
type $ServerMessage :: Welcome(v: u32, conn: str, head: u64, session: adt(strata.protocol.ws.SessionState, []), heartbeat_ms: u64) | Ok(req: str) | Error(req: option(str), code: str, message: str) | Event(sub: str, n: u64, seq: u64, correlation: str, notice: adt(strata.substrate.subscribe.Notice, [])) | Resync(reason: str, head: u64) | Pong(nonce: u64, head: u64) | Session(state: adt(strata.protocol.ws.SessionState, [])) | Run(run: str, kind: str, payload: adt(strata.types.Json, [])) | Inbox(kind: str, notice: str, topic: str, category: option(str), at: i64, unread: u32).
derive $ServerMessage :: [eq].
note $ServerMessage :: doc("rust crates/protocol/src/ws.rs:104 ws::ServerMessage").

def $HEARTBEAT_MS :: arrow(unit, [], u64).
$HEARTBEAT_MS(Unit) := lit(u64(10000)).
note $HEARTBEAT_MS :: doc("rust crates/protocol/src/ws.rs:41-41 ws::HEARTBEAT_MS [rules: const-as-unit-arrow] -- How often the client pings.").

def $MAX_FRAME :: arrow(unit, [], int).
$MAX_FRAME(Unit) := lit(int(16384)).
note $MAX_FRAME :: doc("rust crates/protocol/src/ws.rs:35-35 ws::MAX_FRAME [rules: const-as-unit-arrow, usize-as-int] -- The largest frame either side accepts, in bytes.").

def $MAX_REPLAY :: arrow(unit, [], int).
$MAX_REPLAY(Unit) := lit(int(500)).
note $MAX_REPLAY :: doc("rust crates/protocol/src/ws.rs:37-37 ws::MAX_REPLAY [rules: const-as-unit-arrow, usize-as-int] -- The most events replayed for one `subscribe`. Beyond this the client is told to resync.").

def $MAX_UNACKED :: arrow(unit, [], u64).
$MAX_UNACKED(Unit) := lit(u64(512)).
note $MAX_UNACKED :: doc("rust crates/protocol/src/ws.rs:39-39 ws::MAX_UNACKED [rules: const-as-unit-arrow] -- Unacknowledged events allowed on one connection before it is told to resync.").

def $VERSION :: arrow(unit, [], u32).
$VERSION(Unit) := lit(u32(1)).
note $VERSION :: doc("rust crates/protocol/src/ws.rs:32-32 ws::VERSION [rules: const-as-unit-arrow]").

def $parse_client :: arrow(str, [], adt(strata.types.Result, [adt(strata.protocol.ws.ClientMessage, []), str])).
$parse_client(Frame) := hole(adt(strata.types.Result, [adt(strata.protocol.ws.ClientMessage, []), str]), "crates/protocol/src/ws.rs:162").
note $parse_client :: doc("rust crates/protocol/src/ws.rs:162-206 ws::parse_client -- Parse a client frame, refusing oversized or malformed ones.").

