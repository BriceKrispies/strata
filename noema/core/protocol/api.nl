module strata.protocol.api.

type $ErrorCode :: Unauthenticated() | Forbidden() | NotFound() | Conflict() | Invalid() | Throttled() | Unavailable() | Internal().
derive $ErrorCode :: [eq].
note $ErrorCode :: doc("rust crates/protocol/src/api.rs:59 api::ErrorCode -- The machine-readable class of a failure. Maps one-to-one onto an HTTP status.").
type $ErrorReply :: ErrorReply(code: adt(strata.protocol.api.ErrorCode, []), message: str, kind: option(str), failed: array(adt(strata.types.Check, [])), correlation: str).
derive $ErrorReply :: [eq].
note $ErrorReply :: doc("rust crates/protocol/src/api.rs:87 api::ErrorReply -- The body of every non-success reply, from the backend and from the BFF.").
type $LoginRequest :: LoginRequest(login: str, password: str).
note $LoginRequest :: doc("rust crates/protocol/src/api.rs:100 api::LoginRequest").
type $SessionView :: SessionView(authenticated: bool, tenant: str, tenant_name: str, theme: option(str), session_id: option(str), principal: option(str), display_name: option(str), roles: array(str), csrf_token: option(str), expires_at: option(i64), may: map(str, array(str)), may_manage_schema: bool).
derive $SessionView :: [eq].
note $SessionView :: doc("rust crates/protocol/src/api.rs:107 api::SessionView -- What the BFF and the browser may know about the current session. Never the token.").
type $SessionReply :: SessionReply(session: adt(strata.protocol.api.SessionView, []), state: adt(strata.protocol.ws.SessionState, [])).
note $SessionReply :: doc("rust crates/protocol/src/api.rs:134 api::SessionReply -- The current session as the backend sees it, and why there is none if a token did not hold.").
type $LoginReply :: LoginReply(token: str, session: adt(strata.protocol.api.SessionView, [])).
note $LoginReply :: doc("rust crates/protocol/src/api.rs:140 api::LoginReply").
type $ViewRequest :: ViewRequest(path: str, request: map(str, str), fields: option(array(str)), cursor: option(str), limit: option(u32)).
note $ViewRequest :: doc("rust crates/protocol/src/api.rs:150 api::ViewRequest").
type $AggregateRunRequest :: AggregateRunRequest(tenant: option(str), query: str, aggregate: str, filter: map(str, adt(strata.types.Json, []))).
note $AggregateRunRequest :: doc("rust crates/protocol/src/api.rs:168 api::AggregateRunRequest -- A request for one aggregate of a named query (contract aggregate-run).").
type $SearchRunRequest :: SearchRunRequest(query: str, objects: array(str), cursor: option(str), limit: option(u32)).
note $SearchRunRequest :: doc("rust crates/protocol/src/api.rs:184 api::SearchRunRequest -- A search of the tenant for the caller (contract search): the words, the object types to search (all with a searchable field when empty), the cursor an earlier answer gave and the size of a page. The caller names no audience: the kernel decides what the caller may read.").
type $Mutation :: Create(object: str, fields: map(str, adt(strata.types.Json, []))) | Update(object: str, id: u64, fields: map(str, adt(strata.types.Json, [])), expected_version: option(u64)) | Delete(object: str, id: u64, expected_version: option(u64)).
note $Mutation :: doc("rust crates/protocol/src/api.rs:197 api::Mutation -- A record mutation with plain JSON field values; the backend coerces them by field type.").
type $MutationReply :: MutationReply(object: str, id: u64, version: option(u64), revision: u64, event_seq: u64, checks_passed: int, fields: option(map(str, adt(strata.types.Json, [])))).
derive $MutationReply :: [eq].
note $MutationReply :: doc("rust crates/protocol/src/api.rs:218 api::MutationReply").
type $MembersRequest :: AssignRole(principal: str, role: str) | RevokeRole(principal: str, role: str) | AssignScopedRole(principal: str, role: str, object: str, scope: adt(strata.types.Json, [])) | RevokeScopedRole(principal: str, role: str, object: str) | AddTeamMember(team: str, principal: str) | RemoveTeamMember(team: str, principal: str) | Invite(invitation: str, address: str, roles: array(str)) | Redeem(invitation: str) | RevokeInvitation(invitation: str).
derive $MembersRequest :: [eq].
note $MembersRequest :: doc("rust crates/protocol/src/api.rs:239 api::MembersRequest -- A change of who holds which role (ADM-150 to ADM-153), as plain strings the backend parses into kernel intents. There is no field for the address an invitation is redeemed with: the backend takes it from the signed-in account.").
type $MembersReply :: MembersReply(revision: u64, event_seq: u64, checks_passed: int, held: option(adt(strata.protocol.api.HeldNotice, []))).
derive $MembersReply :: [eq].
note $MembersReply :: doc("rust crates/protocol/src/api.rs:293 api::MembersReply -- What a members change reports: the revision it produced and the event sequence a client has seen once it has seen its own change.").
type $HeldNotice :: HeldNotice(hold: str, approver: str, expires_at: i64).
derive $HeldNotice :: [eq].
note $HeldNotice :: doc("rust crates/protocol/src/api.rs:305 api::HeldNotice -- The answer to a change that a hold rule held: the change waits as the held operation `hold` for a person who holds the capability `approver`, until `expires_at` (milliseconds).").
type $OperationRequest :: OperationRequest(operation: str, inputs: map(str, adt(strata.types.Json, [])), dry_run: bool).
derive $OperationRequest :: [eq].
note $OperationRequest :: doc("rust crates/protocol/src/api.rs:316 api::OperationRequest -- A request to invoke a tenant operation (contract invoke-tenant-operation, CT-805), with plain JSON input values the backend coerces by the operation's input types. The idempotency key, which the contract requires, travels in [`HEADER_IDEMPOTENCY`].").
type $OperationReply :: OperationReply(result: adt(strata.types.TenantOperationResult, []), event_seq: u64, checks_passed: int, dry_run: bool, held: option(adt(strata.protocol.api.HeldNotice, []))).
derive $OperationReply :: [eq].
note $OperationReply :: doc("rust crates/protocol/src/api.rs:329 api::OperationReply -- What an invocation reports: the operation's result, the event sequence a client has seen once it has seen its own change, and whether it was only a dry run.").
type $IdRequest :: IdRequest(id: str).
note $IdRequest :: doc("rust crates/protocol/src/api.rs:341 api::IdRequest").
type $Empty :: Empty().
note $Empty :: doc("rust crates/protocol/src/api.rs:346 api::Empty").

def $ErrorCode.status :: arrow(adt(strata.protocol.api.ErrorCode, []), [], u16).
$ErrorCode.status(Unauthenticated()) := lit(u16(401)).
$ErrorCode.status(Forbidden()) := lit(u16(403)).
$ErrorCode.status(NotFound()) := lit(u16(404)).
$ErrorCode.status(Conflict()) := lit(u16(409)).
$ErrorCode.status(Invalid()) := lit(u16(422)).
$ErrorCode.status(Throttled()) := lit(u16(429)).
$ErrorCode.status(Unavailable()) := lit(u16(503)).
$ErrorCode.status(Internal()) := lit(u16(500)).
note $ErrorCode.status :: doc("rust crates/protocol/src/api.rs:71-82 api::ErrorCode::status").

def $HEADER_CORRELATION :: arrow(unit, [], str).
$HEADER_CORRELATION(Unit) := lit(str("x-correlation-id")).
note $HEADER_CORRELATION :: doc("rust crates/protocol/src/api.rs:20-20 api::HEADER_CORRELATION [rules: const-as-unit-arrow]").

def $HEADER_IDEMPOTENCY :: arrow(unit, [], str).
$HEADER_IDEMPOTENCY(Unit) := lit(str("idempotency-key")).
note $HEADER_IDEMPOTENCY :: doc("rust crates/protocol/src/api.rs:32-32 api::HEADER_IDEMPOTENCY [rules: const-as-unit-arrow] -- The key a caller chooses for a change so that repeating the request changes the tenant once (OPS-318, AGT-403). The BFF passes the browser's header on unchanged; the backend scopes the key by tenant and signed-in principal.").

def $HEADER_OPERATOR :: arrow(unit, [], str).
$HEADER_OPERATOR(Unit) := lit(str("x-strata-operator")).
note $HEADER_OPERATOR :: doc("rust crates/protocol/src/api.rs:17-17 api::HEADER_OPERATOR [rules: const-as-unit-arrow] -- The operator credential, which the operator's own tools present to the backend and the gateway never holds: the platform diagnostics need it (GWY-1405).").

def $HEADER_ORIGIN :: arrow(unit, [], str).
$HEADER_ORIGIN(Unit) := lit(str("x-strata-origin")).
note $HEADER_ORIGIN :: doc("rust crates/protocol/src/api.rs:28-28 api::HEADER_ORIGIN [rules: const-as-unit-arrow] -- The origin the browser made the request from, once the BFF has checked it is one of the site's own. A passkey is made and used at that origin.").

def $HEADER_SERVICE :: arrow(unit, [], str).
$HEADER_SERVICE(Unit) := lit(str("x-strata-service")).
note $HEADER_SERVICE :: doc("rust crates/protocol/src/api.rs:14-14 api::HEADER_SERVICE [rules: const-as-unit-arrow]").

def $HEADER_SESSION :: arrow(unit, [], str).
$HEADER_SESSION(Unit) := lit(str("x-strata-session")).
note $HEADER_SESSION :: doc("rust crates/protocol/src/api.rs:19-19 api::HEADER_SESSION [rules: const-as-unit-arrow]").

def $HEADER_SITE :: arrow(unit, [], str).
$HEADER_SITE(Unit) := lit(str("x-strata-site")).
note $HEADER_SITE :: doc("rust crates/protocol/src/api.rs:18-18 api::HEADER_SITE [rules: const-as-unit-arrow]").

def $HEADER_SOURCE :: arrow(unit, [], str).
$HEADER_SOURCE(Unit) := lit(str("x-strata-source")).
note $HEADER_SOURCE :: doc("rust crates/protocol/src/api.rs:25-25 api::HEADER_SOURCE [rules: const-as-unit-arrow] -- The address the BFF established for the visitor: the connection's peer, or the client behind a trusted proxy. Set by the BFF only (anything a browser sends under this name is discarded) and used by the backend to limit a source: what it may open, and how many sign-in attempts it may make. Absent on calls that did not come from a visitor, which are then not limited per source.").

def $MAX_IDEMPOTENCY_KEY :: arrow(unit, [], int).
$MAX_IDEMPOTENCY_KEY(Unit) := lit(int(128)).
note $MAX_IDEMPOTENCY_KEY :: doc("rust crates/protocol/src/api.rs:36-36 api::MAX_IDEMPOTENCY_KEY [rules: const-as-unit-arrow, usize-as-int] -- The longest idempotency key, in bytes (D-6595). The storage layer accepts longer ones; the gateway and the backend refuse them.").

def $MAX_VIEW_LIMIT :: arrow(unit, [], u32).
$MAX_VIEW_LIMIT(Unit) := lit(u32(100)).
note $MAX_VIEW_LIMIT :: doc("rust crates/protocol/src/api.rs:147-147 api::MAX_VIEW_LIMIT [rules: const-as-unit-arrow] -- The most rows one page of a view may hold (D-6595).").

def $valid_correlation :: arrow(str, [], bool).
$valid_correlation(Id) := ( prim(intEq, [prim(strByteLen, [Id]), lit(int(0))]) -> (lit(bool(false))) ; (( prim(intLe, [prim(strByteLen, [Id]), lit(int(64))]) -> (app(app(ref(std.str.all_chars), Id), fn(_, C, char, [], bool, (( app(ref(std.char.is_ascii_alnum), C) -> (lit(bool(true))) ; (( prim(intEq, [app(ref(std.char.code), C), lit(int(95))]) -> (lit(bool(true))) ; (( prim(intEq, [app(ref(std.char.code), C), lit(int(46))]) -> (lit(bool(true))) ; (( prim(intEq, [app(ref(std.char.code), C), lit(int(58))]) -> (lit(bool(true))) ; (( prim(intEq, [app(ref(std.char.code), C), lit(int(45))]) -> (lit(bool(true))) ; (lit(bool(false))) )) )) )) )) ))))) ; (lit(bool(false))) )) ).
note $valid_correlation :: doc("rust crates/protocol/src/api.rs:48-54 api::valid_correlation -- A correlation id is generated by whoever starts an operation and must look like this to be passed on: 1 to 64 characters of `[A-Za-z0-9_.:-]`.").

def $valid_idempotency_key :: arrow(str, [], bool).
$valid_idempotency_key(Key) := ( prim(intEq, [prim(strByteLen, [Key]), lit(int(0))]) -> (lit(bool(false))) ; (( prim(intLe, [prim(strByteLen, [Key]), lit(int(128))]) -> (app(app(ref(std.array.all, [u8]), fn(_, B, u8, [], bool, (( prim(iCmp(ge, u8), [B, lit(u8(33))]) -> (prim(iCmp(le, u8), [B, lit(u8(126))])) ; (lit(bool(false))) )))), app(ref(std.str.bytes), Key))) ; (lit(bool(false))) )) ).
note $valid_idempotency_key :: doc("rust crates/protocol/src/api.rs:40-44 api::valid_idempotency_key -- An idempotency key is 1 to 128 visible ASCII characters (D-6595). The one check of the format: the BFF applies it to the browser's header, and the backend to the header the BFF passes on.").

