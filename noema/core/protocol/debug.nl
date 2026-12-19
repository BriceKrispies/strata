module strata.protocol.debug.

def $api.Empty :: arrow(adt(strata.protocol.api.Empty, []), [], str).
$api.Empty(Empty()) := lit(str("Empty")).

def $api.ErrorCode :: arrow(adt(strata.protocol.api.ErrorCode, []), [], str).
$api.ErrorCode(Unauthenticated()) := lit(str("Unauthenticated")).
$api.ErrorCode(Forbidden()) := lit(str("Forbidden")).
$api.ErrorCode(NotFound()) := lit(str("NotFound")).
$api.ErrorCode(Conflict()) := lit(str("Conflict")).
$api.ErrorCode(Invalid()) := lit(str("Invalid")).
$api.ErrorCode(Throttled()) := lit(str("Throttled")).
$api.ErrorCode(Unavailable()) := lit(str("Unavailable")).
$api.ErrorCode(Internal()) := lit(str("Internal")).

def $api.ErrorReply :: arrow(adt(strata.protocol.api.ErrorReply, []), [], str).
$api.ErrorReply(ErrorReply(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ErrorReply { ")), lit(str("code: "))]), app(ref(strata.protocol.debug.api.ErrorCode), F1)]), lit(str(", message: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", kind: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", failed: "))]), app(app(ref(strata.kernel.debug.array, [adt(strata.types.Check, [])]), ref(strata.kernel.debug.types.Check)), F4)]), lit(str(", correlation: "))]), app(ref(strata.kernel.debug.str), F5)]), lit(str(" }"))]).

def $api.HeldNotice :: arrow(adt(strata.protocol.api.HeldNotice, []), [], str).
$api.HeldNotice(HeldNotice(F1, F2, F3)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("HeldNotice { ")), lit(str("hold: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", approver: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", expires_at: "))]), app(ref(strata.kernel.debug.i64), F3)]), lit(str(" }"))]).

def $api.IdRequest :: arrow(adt(strata.protocol.api.IdRequest, []), [], str).
$api.IdRequest(IdRequest(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("IdRequest { ")), lit(str("id: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).

def $api.LoginReply :: arrow(adt(strata.protocol.api.LoginReply, []), [], str).
$api.LoginReply(LoginReply(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LoginReply { ")), lit(str("token: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", session: "))]), app(ref(strata.protocol.debug.api.SessionView), F2)]), lit(str(" }"))]).

def $api.LoginRequest :: arrow(adt(strata.protocol.api.LoginRequest, []), [], str).
$api.LoginRequest(LoginRequest(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("LoginRequest { ")), lit(str("login: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", password: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).

def $api.MembersReply :: arrow(adt(strata.protocol.api.MembersReply, []), [], str).
$api.MembersReply(MembersReply(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("MembersReply { ")), lit(str("revision: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(", event_seq: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", checks_passed: "))]), app(ref(strata.kernel.debug.int), F3)]), lit(str(", held: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.protocol.api.HeldNotice, [])]), ref(strata.protocol.debug.api.HeldNotice)), F4)]), lit(str(" }"))]).

def $api.OperationReply :: arrow(adt(strata.protocol.api.OperationReply, []), [], str).
$api.OperationReply(OperationReply(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("OperationReply { ")), lit(str("result: "))]), app(ref(strata.kernel.debug.types.TenantOperationResult), F1)]), lit(str(", event_seq: "))]), app(ref(strata.kernel.debug.u64), F2)]), lit(str(", checks_passed: "))]), app(ref(strata.kernel.debug.int), F3)]), lit(str(", dry_run: "))]), app(ref(strata.kernel.debug.bool), F4)]), lit(str(", held: "))]), app(app(ref(strata.kernel.debug.option, [adt(strata.protocol.api.HeldNotice, [])]), ref(strata.protocol.debug.api.HeldNotice)), F5)]), lit(str(" }"))]).

def $api.SearchRunRequest :: arrow(adt(strata.protocol.api.SearchRunRequest, []), [], str).
$api.SearchRunRequest(SearchRunRequest(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SearchRunRequest { ")), lit(str("query: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", objects: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F2)]), lit(str(", cursor: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F3)]), lit(str(", limit: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F4)]), lit(str(" }"))]).

def $api.SessionReply :: arrow(adt(strata.protocol.api.SessionReply, []), [], str).
$api.SessionReply(SessionReply(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SessionReply { ")), lit(str("session: "))]), app(ref(strata.protocol.debug.api.SessionView), F1)]), lit(str(", state: "))]), app(ref(strata.protocol.debug.ws.SessionState), F2)]), lit(str(" }"))]).

def $api.SessionView :: arrow(adt(strata.protocol.api.SessionView, []), [], str).
$api.SessionView(SessionView(F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("SessionView { ")), lit(str("authenticated: "))]), app(ref(strata.kernel.debug.bool), F1)]), lit(str(", tenant: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", tenant_name: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", theme: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", session_id: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(", principal: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F6)]), lit(str(", display_name: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F7)]), lit(str(", roles: "))]), app(app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str)), F8)]), lit(str(", csrf_token: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F9)]), lit(str(", expires_at: "))]), app(app(ref(strata.kernel.debug.option, [i64]), ref(strata.kernel.debug.i64)), F10)]), lit(str(", may: "))]), app(app(app(ref(strata.kernel.debug.map, [str, array(str)]), ref(strata.kernel.debug.str)), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F11)]), lit(str(", may_manage_schema: "))]), app(ref(strata.kernel.debug.bool), F12)]), lit(str(" }"))]).

def $api.ViewRequest :: arrow(adt(strata.protocol.api.ViewRequest, []), [], str).
$api.ViewRequest(ViewRequest(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ViewRequest { ")), lit(str("path: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", request: "))]), app(app(app(ref(strata.kernel.debug.map, [str, str]), ref(strata.kernel.debug.str)), ref(strata.kernel.debug.str)), F2)]), lit(str(", fields: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F3)]), lit(str(", cursor: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F4)]), lit(str(", limit: "))]), app(app(ref(strata.kernel.debug.option, [u32]), ref(strata.kernel.debug.u32)), F5)]), lit(str(" }"))]).

def $log.Level :: arrow(adt(strata.protocol.log.Level, []), [], str).
$log.Level(Debug()) := lit(str("Debug")).
$log.Level(Info()) := lit(str("Info")).
$log.Level(Warn()) := lit(str("Warn")).
$log.Level(Error()) := lit(str("Error")).

def $log.Logger :: arrow(adt(strata.protocol.log.Logger, []), [], str).
$log.Logger(Logger(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Logger { ")), lit(str("service: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(" }"))]).

def $tenants.DevAccount :: arrow(adt(strata.protocol.tenants.DevAccount, []), [], str).
$tenants.DevAccount(DevAccount(F1, F2, F3, F4, F5)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("DevAccount { ")), lit(str("login: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", password: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", principal: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", display_name: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(", email: "))]), app(app(ref(strata.kernel.debug.option, [str]), ref(strata.kernel.debug.str)), F5)]), lit(str(" }"))]).

def $ws.ClientMessage :: arrow(adt(strata.protocol.ws.ClientMessage, []), [], str).
$ws.ClientMessage(Subscribe(F1, F2, F3, F4, F5, F6, F7, F8)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Subscribe { ")), lit(str("req: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", sub: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", objects: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F3)]), lit(str(", kinds: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F4)]), lit(str(", segments: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F5)]), lit(str(", units: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F6)]), lit(str(", transitions: "))]), app(app(ref(strata.kernel.debug.option, [array(str)]), app(ref(strata.kernel.debug.array, [str]), ref(strata.kernel.debug.str))), F7)]), lit(str(", after: "))]), app(app(ref(strata.kernel.debug.option, [u64]), ref(strata.kernel.debug.u64)), F8)]), lit(str(" }"))]).
$ws.ClientMessage(Unsubscribe(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Unsubscribe { ")), lit(str("req: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", sub: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).
$ws.ClientMessage(Ack(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Ack { ")), lit(str("n: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(" }"))]).
$ws.ClientMessage(Ping(F1)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Ping { ")), lit(str("nonce: "))]), app(ref(strata.kernel.debug.u64), F1)]), lit(str(" }"))]).
$ws.ClientMessage(Cancel(F1, F2)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Cancel { ")), lit(str("req: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", run: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(" }"))]).
$ws.ClientMessage(Diag(F1, F2, F3, F4)) := prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("Diag { ")), lit(str("level: "))]), app(ref(strata.kernel.debug.str), F1)]), lit(str(", event: "))]), app(ref(strata.kernel.debug.str), F2)]), lit(str(", correlation: "))]), app(ref(strata.kernel.debug.str), F3)]), lit(str(", detail: "))]), app(ref(strata.kernel.debug.str), F4)]), lit(str(" }"))]).

def $ws.SessionState :: arrow(adt(strata.protocol.ws.SessionState, []), [], str).
$ws.SessionState(Anonymous()) := lit(str("Anonymous")).
$ws.SessionState(Active()) := lit(str("Active")).
$ws.SessionState(Expired()) := lit(str("Expired")).
$ws.SessionState(Revoked()) := lit(str("Revoked")).

