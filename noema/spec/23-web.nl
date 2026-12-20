module strata.types.

type $SpecBehaviorDoc :: SpecBehaviorDoc(behavior: str, description: str).
derive $SpecBehaviorDoc :: [eq, cmp].
note $SpecBehaviorDoc :: doc("The description of an implementation-level client machine (a behavior of level implementation whose subject is a client component): the sentence specc writes into the header of the machine's generated module. The step notes of fragment 05 carry the machine's name, states, variables and transitions but not this text.").

def $spec_behavior_doc_client_session_flow_impl :: adt(strata.types.SpecBehaviorDoc, []).
$spec_behavior_doc_client_session_flow_impl() := con(strata.types.SpecBehaviorDoc, [], 'SpecBehaviorDoc', [lit(str("client-session-flow-impl")), lit(str("The session in the kernel state of the web application (state.session, with its csrf_token). A session frame that says the session ended sets authenticated to false and drops the token in the same transition, then reads the session and the page again. The state is kept in memory for the life of the tab."))]).
note $spec_behavior_doc_client_session_flow_impl :: doc("description of behavior client-session-flow-impl (typed value of SpecBehaviorDoc).").
def $spec_behavior_doc_client_live_flow_impl :: adt(strata.types.SpecBehaviorDoc, []).
$spec_behavior_doc_client_live_flow_impl() := con(strata.types.SpecBehaviorDoc, [], 'SpecBehaviorDoc', [lit(str("client-live-flow-impl")), lit(str("The ws state of the kernel (status, attempts, lastSeq, lastN, missedPongs). A heartbeat timer whose interval the welcome frame announces (heartbeatMs; 10 seconds until the first welcome) pings and gives up after two pings without a pong. A closed socket waits 0.5, 1, 2, 4 seconds and then 8 seconds, the cap of the back-off (a reconnect after the fifth failure waits 8 seconds; the wait is exact, with no random jitter in the specification or in the browser). The state is kept in memory for the life of the tab."))]).
note $spec_behavior_doc_client_live_flow_impl :: doc("description of behavior client-live-flow-impl (typed value of SpecBehaviorDoc).").
def $spec_behavior_doc_client_submit_flow_impl :: adt(strata.types.SpecBehaviorDoc, []).
$spec_behavior_doc_client_submit_flow_impl() := con(strata.types.SpecBehaviorDoc, [], 'SpecBehaviorDoc', [lit(str("client-submit-flow-impl")), lit(str("The busy and error fields of one form of the kernel state (forms.login, forms.editor, forms.settings). The login form checks its two fields itself; the editor and the settings form leave every check to the gateway and ignore a submit while busy. The state is kept in memory for the life of the tab."))]).
note $spec_behavior_doc_client_submit_flow_impl :: doc("description of behavior client-submit-flow-impl (typed value of SpecBehaviorDoc).").
