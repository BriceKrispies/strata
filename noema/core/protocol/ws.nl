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
$parse_client(Frame) := ( prim(intLt, [app(ref(strata.protocol.ws.MAX_FRAME), lit(unit)), prim(strByteLen, [Frame])]) -> con(strata.types.Result, [adt(strata.protocol.ws.ClientMessage, []), str], 'Err', [prim(strAppend, [lit(str("frame of ")), prim(strAppend, [prim(strOfInt, [prim(strByteLen, [Frame])]), prim(strAppend, [lit(str(" bytes exceeds ")), prim(strOfInt, [app(ref(strata.protocol.ws.MAX_FRAME), lit(unit))])])])])]) ; case(app(ref(strata.kernel.json.from_str), Frame), [[Iq281] => case(app(ref(strata.protocol.json.de.ws.ClientMessage), Iq281), [[Iq282] => (case(Iq282, [[Iq284, Iq285, Iq286, Iq287, Iq288, Iq289, Iq290, _] => prim(boolAnd, [prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [Iq284])]), prim(intLe, [prim(strByteLen, [Iq284]), lit(int(64))])]), prim(boolAnd, [prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [Iq285])]), prim(intLe, [prim(strByteLen, [Iq285]), lit(int(64))])]), prim(boolAnd, [case(Iq286, [[] => lit(bool(true)), [NIq286] => prim(intLe, [prim(arrLen(str), [NIq286]), lit(int(32))])]), prim(boolAnd, [case(Iq287, [[] => lit(bool(true)), [NIq287] => prim(intLe, [prim(arrLen(str), [NIq287]), lit(int(32))])]), prim(boolAnd, [case(Iq288, [[] => lit(bool(true)), [NIq288] => prim(intLe, [prim(arrLen(str), [NIq288]), lit(int(32))])]), prim(boolAnd, [case(Iq289, [[] => lit(bool(true)), [NIq289] => prim(intLe, [prim(arrLen(str), [NIq289]), lit(int(32))])]), case(Iq290, [[] => lit(bool(true)), [NIq290] => prim(intLe, [prim(arrLen(str), [NIq290]), lit(int(32))])])])])])])])]), [Iq292, Iq293] => prim(boolAnd, [prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [Iq292])]), prim(intLe, [prim(strByteLen, [Iq292]), lit(int(64))])]), prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [Iq293])]), prim(intLe, [prim(strByteLen, [Iq293]), lit(int(64))])])]), [Iq294] => lit(bool(true)), [Iq295] => lit(bool(true)), [Iq296, Iq297] => prim(boolAnd, [prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [Iq296])]), prim(intLe, [prim(strByteLen, [Iq296]), lit(int(64))])]), prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [Iq297])]), prim(intLe, [prim(strByteLen, [Iq297]), lit(int(64))])])]), [Iq298, Iq299, Iq300, Iq301] => prim(boolAnd, [prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [Iq298])]), prim(intLe, [prim(strByteLen, [Iq298]), lit(int(64))])]), prim(boolAnd, [prim(boolAnd, [prim(intLt, [lit(int(0)), prim(strByteLen, [Iq299])]), prim(intLe, [prim(strByteLen, [Iq299]), lit(int(64))])]), prim(boolAnd, [prim(intLe, [prim(strByteLen, [Iq300]), lit(int(64))]), prim(intLe, [prim(strByteLen, [Iq301]), lit(int(2000))])])])])]) -> con(strata.types.Result, [adt(strata.protocol.ws.ClientMessage, []), str], 'Ok', [Iq282]) ; con(strata.types.Result, [adt(strata.protocol.ws.ClientMessage, []), str], 'Err', [lit(str("a field is empty or too long"))])), [_] => refused(adt(strata.types.Result, [adt(strata.protocol.ws.ClientMessage, []), str]), "serde-position")]), [Iq283] => con(strata.types.Result, [adt(strata.protocol.ws.ClientMessage, []), str], 'Err', [Iq283])]) ).
note $parse_client :: doc("rust crates/protocol/src/ws.rs:162-206 ws::parse_client -- Parse a client frame, refusing oversized or malformed ones.").

