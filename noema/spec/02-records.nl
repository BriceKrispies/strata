module strata.types.

type $RecTenant :: RecTenant(tenant_id: adt(strata.types.TenantId, []), state: adt(strata.types.TenantLifecycle, []), plan: adt(strata.types.PlanId, []), placement_id: adt(strata.types.PlacementId, []), database_created: option(bool), layout_applied: option(bool), template_installed: option(bool), activated: option(bool), flow_state: str, suspension_reason: option(adt(strata.types.TenantSuspensionReason, [])), provisioning_attempts: option(u64), expires_at: option(u64), forked_from: option(adt(strata.types.TenantId, [])), sandbox_starter_key: option(str)).
derive $RecTenant :: [eq, cmp].
type $RecTenantKey :: RecTenantKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecTenantKey :: [eq, cmp].
note $RecTenant :: doc("record rec-tenant (Tenant); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011), with the certificate of PRV-354.; fields: tenant-id: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | placement-id: refersTo rec-placement; onDelete restrict | forked-from: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecPlacement :: RecPlacement(placement_id: adt(strata.types.PlacementId, []), cell: adt(strata.types.CellId, []), cluster: option(adt(strata.types.ClusterId, [])), region: adt(strata.types.RegionId, []), database: option(adt(strata.types.DatabaseId, [])), location: str, generation: option(str)).
derive $RecPlacement :: [eq, cmp].
type $RecPlacementKey :: RecPlacementKey(placement_id: adt(strata.types.PlacementId, [])).
derive $RecPlacementKey :: [eq, cmp].
note $RecPlacement :: doc("record rec-placement (Placement); owner control-plane; key [placement-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted or moved.; fields: location: description: Where the storage of the tenant is in its cell, recorded when the tenant is placed and changed only by a move or a restore: the path of the tenant file relative to the volume of a SQLite cell, or the database and schema of a PostgreSQL cell. No adapter computes it from the tenant id (STO-024). | generation: description: The writer generation the directory granted the cell for the tenant; a move or a restore changes it before another cell or file may commit (MIG-609).").

type $RecDomainBinding :: RecDomainBinding(host: adt(strata.types.Host, []), tenant_id: adt(strata.types.TenantId, []), certificate_state: adt(strata.types.CertificateState, []), taken_down: option(bool), binding_state: adt(strata.types.DomainBindingState, []), proof_method: adt(strata.types.DomainProofMethod, []), proof_token_hash: adt(strata.types.Hash, []), proof_expires_at: option(adt(strata.types.Timestamp, [])), approved: bool, primary: bool, not_after: option(adt(strata.types.Timestamp, [])), last_verified_at: option(adt(strata.types.Timestamp, [])), failed_lookups: option(u32), removed_at: option(adt(strata.types.Timestamp, []))).
derive $RecDomainBinding :: [eq, cmp].
type $RecDomainBindingKey :: RecDomainBindingKey(host: adt(strata.types.Host, [])).
derive $RecDomainBindingKey :: [eq, cmp].
note $RecDomainBinding :: doc("record rec-domain-binding (Domain binding); owner control-plane; key [host]; schemaVersion 1; scope platform; retention: Until the binding is removed (EDG-008).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | proof-token-hash: description: The hash of the token the owner publishes; the token itself is shown once. | not-after: description: The last day of the certificate the edge holds; the expiry monitor reads it (EDG-306). | failed-lookups: description: Daily lookups of the proof that failed in a row (EDG-307).").

type $RecWakeEntry :: RecWakeEntry(tenant_id: adt(strata.types.TenantId, []), due_at: adt(strata.types.Timestamp, [])).
derive $RecWakeEntry :: [eq, cmp].
type $RecWakeEntryKey :: RecWakeEntryKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecWakeEntryKey :: [eq, cmp].
note $RecWakeEntry :: doc("record rec-wake-entry (Wake entry); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Replaced on every change of the tenant's next due time.; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecPrincipal :: RecPrincipal(principal_id: adt(strata.types.PrincipalId, []), kind: adt(strata.types.PrincipalKind, []), state: adt(strata.types.PrincipalState, []), display_name: adt(strata.types.DisplayName, []), email: adt(strata.types.EmailAddress, [])).
derive $RecPrincipal :: [eq, cmp].
type $RecPrincipalKey :: RecPrincipalKey(principal_id: adt(strata.types.PrincipalId, [])).
derive $RecPrincipalKey :: [eq, cmp].
note $RecPrincipal :: doc("record rec-principal (Principal); owner identity-service; key [principal-id]; schemaVersion 1; scope platform; retention: Until the principal is erased (PRV-353), with the tenant at the latest.; erasure {point=the erasure of the principal (PRV-353), or the removal of the tenant if that comes first}; fields: principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | display-name: personal | email: personal").

type $RecCredential :: RecCredential(credential_id: adt(strata.types.CredentialId, []), principal_id: adt(strata.types.PrincipalId, []), kind: adt(strata.types.CredentialKind, []), secret_hash: adt(strata.types.Hash, [])).
derive $RecCredential :: [eq, cmp].
type $RecCredentialKey :: RecCredentialKey(credential_id: adt(strata.types.CredentialId, [])).
derive $RecCredentialKey :: [eq, cmp].
note $RecCredential :: doc("record rec-credential (Credential); owner identity-service; key [credential-id]; schemaVersion 1; scope platform; retention: Until replaced or the principal is erased.; erasure {point=its replacement, or the erasure of the principal}; fields: principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | secret-hash: personal").

type $RecIdentityLink :: RecIdentityLink(link_id: adt(strata.types.LinkId, []), principal_id: adt(strata.types.PrincipalId, []), provider_id: adt(strata.types.ProviderId, []), external_subject: adt(strata.types.ExternalSubject, [])).
derive $RecIdentityLink :: [eq, cmp].
type $RecIdentityLinkKey :: RecIdentityLinkKey(link_id: adt(strata.types.LinkId, [])).
derive $RecIdentityLinkKey :: [eq, cmp].
note $RecIdentityLink :: doc("record rec-identity-link (Identity link); owner identity-service; key [link-id]; schemaVersion 1; scope platform; retention: Until unlinked or the principal is erased.; erasure {point=its unlinking, or the erasure of the principal}; fields: principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | provider-id: refersTo rec-provider-config; onDelete restrict | external-subject: personal").

type $RecProviderConfig :: RecProviderConfig(provider_id: adt(strata.types.ProviderId, []), protocol: adt(strata.types.ProviderProtocol, []), issuer: adt(strata.types.Url, []), email_domain: adt(strata.types.Domain, []), client_secret: adt(strata.types.WrappedSecret, [])).
type $RecProviderConfigKey :: RecProviderConfigKey(provider_id: adt(strata.types.ProviderId, [])).
derive $RecProviderConfigKey :: [eq, cmp].
note $RecProviderConfig :: doc("record rec-provider-config (Identity provider configuration); owner identity-service; key [provider-id]; schemaVersion 1; scope platform; retention: Until the tenant removes the provider.").

type $RecSession :: RecSession(session_id: adt(strata.types.SessionId, []), principal_id: adt(strata.types.PrincipalId, []), secret_hash: adt(strata.types.Hash, []), authenticated_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), revoked_at: option(adt(strata.types.Timestamp, [])), revoked: option(bool), state: str).
derive $RecSession :: [eq, cmp].
type $RecSessionKey :: RecSessionKey(session_id: adt(strata.types.SessionId, [])).
derive $RecSessionKey :: [eq, cmp].
note $RecSession :: doc("record rec-session (Sign-in session); owner identity-service; key [session-id]; schemaVersion 1; scope platform; retention: A day after it ends, so that a revocation can be explained. It holds no network address in clear form and no user agent (PRV-364).; erasure {bound=1, point=the session ends, unit=day}; unique [[secret-hash]]; indexes: sessions_principal(principal-id); fields: session-id: constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | secret-hash: personal").

type $RecChallenge :: RecChallenge(challenge_id: adt(strata.types.ChallengeId, []), kind: adt(strata.types.ChallengeKind, []), token_hash: adt(strata.types.Hash, []), principal_id: adt(strata.types.PrincipalId, []), browser_binding: adt(strata.types.Hash, []), expires_at: adt(strata.types.Timestamp, []), consumed: bool, state: str, sessions: option(u32), expected_state: option(str), federated_sessions: option(u32)).
derive $RecChallenge :: [eq, cmp].
type $RecChallengeKey :: RecChallengeKey(challenge_id: adt(strata.types.ChallengeId, [])).
derive $RecChallengeKey :: [eq, cmp].
note $RecChallenge :: doc("record rec-challenge (Sign-in challenge); owner identity-service; key [challenge-id]; schemaVersion 1; scope platform; retention: Removed at its expiry or at its consumption, whichever comes first. The principal is named only when the address has an account (PRV-365).; erasure {point=its expiry or its consumption, whichever comes first}; fields: token-hash: personal | principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecGrant :: RecGrant(grant_id: adt(strata.types.GrantId, []), principal_id: adt(strata.types.PrincipalId, []), delegator: option(adt(strata.types.PrincipalId, [])), scopes: array(str), revoked_at: option(adt(strata.types.Timestamp, [])), expires_at: adt(strata.types.Timestamp, [])).
derive $RecGrant :: [eq, cmp].
type $RecGrantKey :: RecGrantKey(grant_id: adt(strata.types.GrantId, [])).
derive $RecGrantKey :: [eq, cmp].
note $RecGrant :: doc("record rec-grant (Grant); owner identity-service; key [grant-id]; schemaVersion 1; scope platform; retention: Until revoked or its expiry passes, then removed with its last token.; fields: principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | delegator: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecEvent :: RecEvent(seq: u64, revision: u64, body: adt(strata.types.EventBody, []), actor: adt(strata.types.PrincipalId, []), correlation: adt(strata.types.CorrelationId, []), pending: option(bool), state: str, format_version: option(u32)).
type $RecEventKey :: RecEventKey(seq: u64).
derive $RecEventKey :: [eq, cmp].
note $RecEvent :: doc("record rec-event (Domain event); owner runtime; key [seq]; schemaVersion 1; scope platform; retention: Within the restore window the tenant chooses (D-522), then truncated after a snapshot that carries the state hash at its start.; erasure {point=truncation after the snapshot that closes the restore window the tenant chose (D-522)}; fields: body: personal | actor: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | format-version: description: The version of the format the value was written in (ARC-6330, D-6332); absent on values written before versioning, read as version 1.").

type $RecJob :: RecJob(job_id: adt(strata.types.JobId, []), due_at: adt(strata.types.Timestamp, []), state: adt(strata.types.JobState, []), attempt: u64, lease_token: u64, idempotency_key: str, completions: option(u32), accepted_token: option(u64), errors: option(u32), failed_at: option(adt(strata.types.Timestamp, [])), gap: option(i64), prev_gap: option(i64), offered_at: option(adt(strata.types.Timestamp, [])), cancelled: option(bool), attempts_at_cancel: option(u64), failed: option(bool), format_version: option(u32)).
derive $RecJob :: [eq, cmp].
type $RecJobKey :: RecJobKey(job_id: adt(strata.types.JobId, [])).
derive $RecJobKey :: [eq, cmp].
note $RecJob :: doc("record rec-job (Job); owner automation-worker; key [job-id]; schemaVersion 1; scope platform; retention: Thirty days after its outcome.; fields: format-version: description: The version of the format the value was written in (ARC-6330, D-6332); absent on values written before versioning, read as version 1.").

type $RecSchedule :: RecSchedule(schedule_id: adt(strata.types.ScheduleId, []), rule: adt(strata.types.Recurrence, []), paused: bool, next_due: adt(strata.types.Timestamp, []), created: option(u64), completions: option(u64), created_at_pause: option(u64)).
derive $RecSchedule :: [eq, cmp].
type $RecScheduleKey :: RecScheduleKey(schedule_id: adt(strata.types.ScheduleId, [])).
derive $RecScheduleKey :: [eq, cmp].
note $RecSchedule :: doc("record rec-schedule (Schedule); owner automation-worker; key [schedule-id]; schemaVersion 1; scope platform; description: A recurring schedule of a tenant. Realised by a row of tbl-schedules.; retention: Until removed by the tenant.").

type $RecWorkflowRun :: RecWorkflowRun(run_id: adt(strata.types.RunId, []), workflow: adt(strata.types.WorkflowId, []), state: adt(strata.types.RunState, []), step: u64, executions: option(u64), completed: option(u64), compensated: option(u64), last_comp: option(u64), prev_comp: option(u64), permitted_approvals: option(u32), refused_approvals: option(u32), trigger: option(adt(strata.types.TriggerId, [])), event_seq: option(u64), definition_version: option(u64), hop: option(u64), current_step: option(adt(strata.types.StepName, [])), caused_by: option(adt(strata.types.PrincipalId, [])), on_behalf_of: option(adt(strata.types.PrincipalId, [])), started_at: option(adt(strata.types.Timestamp, [])), ended_at: option(adt(strata.types.Timestamp, [])), error: option(str)).
derive $RecWorkflowRun :: [eq, cmp].
type $RecWorkflowRunKey :: RecWorkflowRunKey(run_id: adt(strata.types.RunId, [])).
derive $RecWorkflowRunKey :: [eq, cmp].
note $RecWorkflowRun :: doc("record rec-workflow-run (Workflow run); owner automation-worker; key [run-id]; schemaVersion 1; scope platform; retention: Ninety days after it ends.; fields: workflow: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | trigger: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | current-step: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | caused-by: constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}; description: The automation principal its steps act as (WFL-1530). | on-behalf-of: refersTo principal; onDelete set-null; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}; description: The definer whose authority bounds the run (WFL-1530). | error: constraints {maxLength=256}").

type $RecAuditEntry :: RecAuditEntry(seq: u64, actor: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), action: str, outcome: str, correlation: adt(strata.types.CorrelationId, []), previous_hash: option(adt(strata.types.Hash, [])), target: str, entry_hash: adt(strata.types.Hash, [])).
derive $RecAuditEntry :: [eq, cmp].
type $RecAuditEntryKey :: RecAuditEntryKey(seq: u64).
derive $RecAuditEntryKey :: [eq, cmp].
note $RecAuditEntry :: doc("record rec-audit-entry (Audit entry); owner audit-log; key [seq]; schemaVersion 1; scope platform; retention: At least one year, as the audit retention of the tenant policy, which the platform defaults to one year and a tenant can lengthen and cannot shorten (D-539, D-6208). Principal identifiers are sealed (PRV-358), and the chain is kept over the sealed form (PRV-360).; fields: actor: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | on-behalf-of: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecPlatformAuditEntry :: RecPlatformAuditEntry(seq: u64, actor: adt(strata.types.PrincipalId, []), action: str, outcome: str, correlation: adt(strata.types.CorrelationId, []), previous_hash: option(adt(strata.types.Hash, [])), tenant: option(adt(strata.types.TenantId, [])), target: str, entry_hash: adt(strata.types.Hash, [])).
derive $RecPlatformAuditEntry :: [eq, cmp].
type $RecPlatformAuditEntryKey :: RecPlatformAuditEntryKey(seq: u64).
derive $RecPlatformAuditEntryKey :: [eq, cmp].
note $RecPlatformAuditEntry :: doc("record rec-platform-audit-entry (Platform audit entry); owner platform-audit-store; key [seq]; schemaVersion 1; scope platform; retention: Seven years after the entry (D-707), then removed. An entry names a platform operator or a service and no tenant content.; fields: actor: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | tenant: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecProposal :: RecProposal(proposal_id: adt(strata.types.ProposalId, []), author: adt(strata.types.PrincipalId, []), approver: option(adt(strata.types.PrincipalId, [])), change: adt(strata.types.ChangeSetText, []), projected_at_revision: u64, state: adt(strata.types.ProposalState, []), risky: option(bool), projected: option(bool), cleared: option(bool), applied: option(bool), flow_state: str, approval_state: str).
derive $RecProposal :: [eq, cmp].
type $RecProposalKey :: RecProposalKey(proposal_id: adt(strata.types.ProposalId, [])).
derive $RecProposalKey :: [eq, cmp].
note $RecProposal :: doc("record rec-proposal (Change proposal); owner agent-gateway; key [proposal-id]; schemaVersion 1; scope platform; retention: A year after it is closed.; erasure {bound=365, point=the proposal is closed, unit=day}; fields: author: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | approver: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | change: personal").

type $RecCnvConversation :: RecCnvConversation(conversation_id: adt(strata.types.ConversationId, []), principal_id: adt(strata.types.PrincipalId, []), started_at: adt(strata.types.Timestamp, []), state: adt(strata.types.ConversationState, [])).
derive $RecCnvConversation :: [eq, cmp].
type $RecCnvConversationKey :: RecCnvConversationKey(conversation_id: adt(strata.types.ConversationId, [])).
derive $RecCnvConversationKey :: [eq, cmp].
note $RecCnvConversation :: doc("record rec-cnv-conversation (Conversation); owner conversation-service; key [conversation-id]; schemaVersion 1; scope platform; retention: Until the person or the tenant deletes it, and with the tenant at the latest (CNV-229).; fields: principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecCnvTurn :: RecCnvTurn(turn_id: adt(strata.types.TurnId, []), conversation_id: adt(strata.types.ConversationId, []), actor: adt(strata.types.PrincipalId, []), body: adt(strata.types.StructuredBlocks, []), state: adt(strata.types.TurnState, []), correlation: adt(strata.types.CorrelationId, [])).
derive $RecCnvTurn :: [eq, cmp].
type $RecCnvTurnKey :: RecCnvTurnKey(turn_id: adt(strata.types.TurnId, [])).
derive $RecCnvTurnKey :: [eq, cmp].
note $RecCnvTurn :: doc("record rec-cnv-turn (Turn); owner conversation-service; key [turn-id]; schemaVersion 1; scope platform; retention: Until its conversation is deleted (CNV-229).; erasure {point=the deletion of its conversation (CNV-229)}; fields: conversation-id: refersTo rec-cnv-conversation; onDelete restrict | actor: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | body: personal").

type $RecCnvPendingAction :: RecCnvPendingAction(pending_id: adt(strata.types.PendingId, []), conversation_id: adt(strata.types.ConversationId, []), person: adt(strata.types.PrincipalId, []), assistant: adt(strata.types.PrincipalId, []), change: adt(strata.types.ChangeSetText, []), projected_at_revision: u64, state: adt(strata.types.PendingActionState, []), proposal_id: option(adt(strata.types.ProposalId, [])), previewed: option(bool), confirmed: option(bool), applied: option(bool), flow_state: str).
derive $RecCnvPendingAction :: [eq, cmp].
type $RecCnvPendingActionKey :: RecCnvPendingActionKey(pending_id: adt(strata.types.PendingId, [])).
derive $RecCnvPendingActionKey :: [eq, cmp].
note $RecCnvPendingAction :: doc("record rec-cnv-pending-action (Pending action); owner conversation-service; key [pending-id]; schemaVersion 1; scope platform; retention: Ninety days after it is closed.; fields: conversation-id: refersTo rec-cnv-conversation; onDelete restrict | person: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | assistant: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | proposal-id: refersTo rec-proposal; onDelete restrict").

type $RecCnvOperation :: RecCnvOperation(operation_id: str, permitted: bool, applied: bool, state: str).
derive $RecCnvOperation :: [eq, cmp].
type $RecCnvOperationKey :: RecCnvOperationKey(operation_id: str).
derive $RecCnvOperationKey :: [eq, cmp].
note $RecCnvOperation :: doc("record rec-cnv-operation (Assistant operation); owner conversation-service; key [operation-id]; schemaVersion 1; scope platform; retention: As long as the operation it tracks exists.").

type $RecConsentRecord :: RecConsentRecord(consent_id: adt(strata.types.ConsentId, []), subject: adt(strata.types.VisitorId, []), purpose: str, decision: adt(strata.types.ConsentDecision, []), text_shown: adt(strata.types.Text, []), decided_at: adt(strata.types.Timestamp, [])).
derive $RecConsentRecord :: [eq, cmp].
type $RecConsentRecordKey :: RecConsentRecordKey(consent_id: adt(strata.types.ConsentId, [])).
derive $RecConsentRecordKey :: [eq, cmp].
note $RecConsentRecord :: doc("record rec-consent-record (Consent record); owner runtime; key [consent-id]; schemaVersion 1; scope platform; retention: Kept while the consent holds, then one year after it is withdrawn, as evidence of the decision (PRV-375).; erasure {bound=365, point=the consent is withdrawn (PRV-375), unit=day}; fields: subject: personal").

type $RecLogLine :: RecLogLine(log_id: adt(strata.types.LogId, []), signal: adt(strata.types.SignalKind, []), tenant_id: adt(strata.types.TenantId, []), correlation: adt(strata.types.CorrelationId, []), event_code: str, client_address: adt(strata.types.IpAddress, [])).
derive $RecLogLine :: [eq, cmp].
type $RecLogLineKey :: RecLogLineKey(log_id: adt(strata.types.LogId, [])).
derive $RecLogLineKey :: [eq, cmp].
note $RecLogLine :: doc("record rec-log-line (Log line); owner telemetry-pipeline; key [log-id]; schemaVersion 1; scope platform; retention: Fourteen days, then removed by the pipeline. The client address has its host part removed (PRV-363).; erasure {bound=14, point=the line is written, unit=day}; fields: tenant-id: refersTo rec-tenant; onDelete restrict; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | client-address: personal").

type $RecCdnAccessLog :: RecCdnAccessLog(request_id: adt(strata.types.RequestId, []), host: adt(strata.types.Host, []), path: str, client_address: adt(strata.types.IpAddress, []), status: u16, at: adt(strata.types.Timestamp, [])).
derive $RecCdnAccessLog :: [eq, cmp].
type $RecCdnAccessLogKey :: RecCdnAccessLogKey(request_id: adt(strata.types.RequestId, [])).
derive $RecCdnAccessLogKey :: [eq, cmp].
note $RecCdnAccessLog :: doc("record rec-cdn-access-log (Access log of the content delivery network); owner delivery-network; key [request-id]; schemaVersion 1; scope platform; retention: Seven days, then removed by the network. The client address has its host part removed (PRV-363).; erasure {bound=7, point=the line is written, unit=day}; fields: path: personal | client-address: personal").

type $RecJobAttempt :: RecJobAttempt(job_id: adt(strata.types.JobId, []), attempt: u64, started_at: adt(strata.types.Timestamp, []), outcome: adt(strata.types.JobAttemptOutcome, []), error_text: adt(strata.types.Text, [])).
derive $RecJobAttempt :: [eq, cmp].
type $RecJobAttemptKey :: RecJobAttemptKey(job_id: adt(strata.types.JobId, []), attempt: u64).
derive $RecJobAttemptKey :: [eq, cmp].
note $RecJobAttempt :: doc("record rec-job-attempt (Job attempt); owner automation-worker; key [job-id, attempt]; schemaVersion 1; scope platform; retention: Thirty days after the outcome of the job, with the job (SCH-014).; erasure {bound=30, point=the outcome of the job (SCH-014), unit=day}; fields: error-text: personal").

type $RecEffectRecord :: RecEffectRecord(idempotency_key: str, step: str, target: adt(strata.types.AddressText, []), outcome: str, sent_at: adt(strata.types.Timestamp, []), runs: option(u32), run_state: str, delivered_k1: option(u64), delivered_k2: option(u64)).
derive $RecEffectRecord :: [eq, cmp].
type $RecEffectRecordKey :: RecEffectRecordKey(idempotency_key: str).
derive $RecEffectRecordKey :: [eq, cmp].
note $RecEffectRecord :: doc("record rec-effect-record (Effect record); owner automation-worker; key [idempotency-key]; schemaVersion 1; scope platform; retention: Ninety days after the outcome, or until the retry window of its job closes if that is later. No body is kept (PRV-366).; erasure {point=ninety days after the outcome, or the close of the retry window of its job if that is later}; fields: target: personal").

type $RecSubjectKey :: RecSubjectKey(key_id: adt(strata.types.KeyId, []), subject: adt(strata.types.PrincipalId, []), wrapped_key: adt(strata.types.WrappedSecret, []), state: adt(strata.types.SubjectKeyState, []), destroyed_at: option(adt(strata.types.Timestamp, [])), key_state: option(str)).
type $RecSubjectKeyKey :: RecSubjectKeyKey(key_id: adt(strata.types.KeyId, [])).
derive $RecSubjectKeyKey :: [eq, cmp].
note $RecSubjectKey :: doc("record rec-subject-key (Subject key); owner key-service; key [key-id]; schemaVersion 1; scope platform; description: Held today in the tenant database as identity documents (kind subject-key by key id, kind subject-key-of from the principal to its live key), wrapped under the tenant key, which the key service wraps (D-7722, crates/backend/src/subject_keys.rs).; retention: Until destroyed. Destruction removes the wrapped key and the subject, and keeps the key identifier and the time (PRV-358, PRV-362).; fields: subject: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecSubprocessor :: RecSubprocessor(subprocessor_id: adt(strata.types.SubprocessorId, []), name: adt(strata.types.Text, []), role: str, region: adt(strata.types.RegionId, []), data_categories: array(str), transfer_basis: adt(strata.types.Text, [])).
derive $RecSubprocessor :: [eq, cmp].
type $RecSubprocessorKey :: RecSubprocessorKey(subprocessor_id: adt(strata.types.SubprocessorId, [])).
derive $RecSubprocessorKey :: [eq, cmp].
note $RecSubprocessor :: doc("record rec-subprocessor (Subprocessor); owner control-plane; key [subprocessor-id]; schemaVersion 1; scope platform; retention: Kept while the subprocessor is used, and one year after it is removed, as the record of processing (PRV-373).").

type $RecRestriction :: RecRestriction(principal_id: adt(strata.types.PrincipalId, []), restricted_since: adt(strata.types.Timestamp, []), reason: adt(strata.types.Text, [])).
derive $RecRestriction :: [eq, cmp].
type $RecRestrictionKey :: RecRestrictionKey(principal_id: adt(strata.types.PrincipalId, [])).
derive $RecRestrictionKey :: [eq, cmp].
note $RecRestriction :: doc("record rec-restriction (Restriction); owner subject-rights-service; key [principal-id]; schemaVersion 1; scope platform; retention: Until lifted or the principal is erased (PRV-352). Kept as a document of the kind restriction in tbl-identity-docs, under the principal.; fields: principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecLegalHold :: RecLegalHold(hold_id: adt(strata.types.HoldId, []), subject: option(adt(strata.types.PrincipalId, [])), object: option(str), set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, []), reason: adt(strata.types.Text, []), released_at: option(adt(strata.types.Timestamp, [])), record: option(adt(strata.types.RecordId, [])), query: option(str)).
derive $RecLegalHold :: [eq, cmp].
type $RecLegalHoldKey :: RecLegalHoldKey(hold_id: adt(strata.types.HoldId, [])).
derive $RecLegalHoldKey :: [eq, cmp].
note $RecLegalHold :: doc("record rec-legal-hold (Legal hold); owner runtime; key [hold-id]; schemaVersion 1; scope platform; retention: Until released by the tenant owner, then kept as the record of the hold until the tenant file is deleted (PRV-355). Kept as a document of the kind legal-hold in tbl-identity-docs.; fields: subject: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}; description: The person the hold covers, or absent when it covers a record type. | object: description: The record type the hold covers, or absent when it covers something else. | set-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | record: description: The one record the hold covers (PRV-3173, D-8954 proposed), or absent. | query: description: The named query whose matches the hold covers, evaluated when the sweep or an erasure acts (PRV-3173, D-8954 proposed), or absent. Exactly one of subject, object, record and query is present.").

type $RecAccessGrant :: RecAccessGrant(grant_id: adt(strata.types.GrantId, []), operator: adt(strata.types.PrincipalId, []), issued_by: adt(strata.types.PrincipalId, []), purpose: adt(strata.types.Text, []), expires_at: adt(strata.types.Timestamp, []), withdrawn_at: option(adt(strata.types.Timestamp, [])), shown_to_tenant: bool, scope: array(str)).
derive $RecAccessGrant :: [eq, cmp].
type $RecAccessGrantKey :: RecAccessGrantKey(grant_id: adt(strata.types.GrantId, [])).
derive $RecAccessGrantKey :: [eq, cmp].
note $RecAccessGrant :: doc("record rec-access-grant (Access grant); owner identity-service; key [grant-id]; schemaVersion 1; scope platform; retention: Kept in the tenant database for the life of the tenant, as the record of who read its data (PRV-370). It stops authorising anything when it expires or is withdrawn.; fields: operator: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | issued-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecFileBytes :: RecFileBytes(content_hash: adt(strata.types.Hash, []), public_bytes: bytes, private_bytes: bytes, uploaded_by: adt(strata.types.PrincipalId, [])).
type $RecFileBytesKey :: RecFileBytesKey(content_hash: adt(strata.types.Hash, [])).
derive $RecFileBytesKey :: [eq, cmp].
note $RecFileBytes :: doc("record rec-file-bytes (Stored file content); owner file-store; key [content-hash]; schemaVersion 1; scope platform; retention: Until no record refers to it. Private bytes are removed when the uploader is erased (PRV-353).; erasure {point=the removal of the last record that refers to it; private bytes at the erasure of the uploader (PRV-353)}; fields: private-bytes: personal | uploaded-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecContentToken :: RecContentToken(token_name: str, expression: adt(strata.types.Expression, []), fallback: adt(strata.types.Text, []), description: adt(strata.types.Text, [])).
derive $RecContentToken :: [eq, cmp].
type $RecContentTokenKey :: RecContentTokenKey(token_name: str).
derive $RecContentTokenKey :: [eq, cmp].
note $RecContentToken :: doc("record rec-content-token (Content token); owner runtime; key [token-name]; schemaVersion 1; scope platform; retention: Every version is kept in the schema history.").

type $RecMailTemplate :: RecMailTemplate(template_id: adt(strata.types.TemplateId, []), subject: adt(strata.types.Text, []), blocks: adt(strata.types.StructuredBlocks, [])).
derive $RecMailTemplate :: [eq, cmp].
type $RecMailTemplateKey :: RecMailTemplateKey(template_id: adt(strata.types.TemplateId, [])).
derive $RecMailTemplateKey :: [eq, cmp].
note $RecMailTemplate :: doc("record rec-mail-template (Mail template); owner runtime; key [template-id]; schemaVersion 1; scope platform; retention: Every version is kept in the schema history.").

type $RecMailMessage :: RecMailMessage(message_id: adt(strata.types.MessageId, []), idempotency_key: str, recipient: adt(strata.types.PrincipalId, []), address: adt(strata.types.EmailAddress, []), template_id: adt(strata.types.TemplateId, []), state: adt(strata.types.MessageState, []), attempts: u64, provider_reference: option(str), credential_reads: option(u64), fail_reason: option(str), attempts_at_fail: option(u64), category: option(adt(strata.types.MessageCategoryId, [])), allowance_class: option(adt(strata.types.AllowanceClass, [])), send_id: option(adt(strata.types.SendId, [])), reference: option(adt(strata.types.SendReference, []))).
derive $RecMailMessage :: [eq, cmp].
type $RecMailMessageKey :: RecMailMessageKey(message_id: adt(strata.types.MessageId, [])).
derive $RecMailMessageKey :: [eq, cmp].
note $RecMailMessage :: doc("record rec-mail-message (Mail message); owner mail-dispatcher; key [message-id]; schemaVersion 1; scope platform; description: Kept by the mail dispatcher as documents of kind mail-message in the tenant's small-document table (crates/backend/src/dispatch/store.rs); a table of its own is WG-5216. Each document also holds the hash of the address, the period it was counted in, and its created and final times; it never holds a body.; retention: Thirty days after its final state. The body is dropped when the provider accepts the message (EML-011).; erasure {bound=30, point=its final state (EML-011), unit=day}; fields: recipient: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | address: personal | template-id: refersTo rec-mail-template; onDelete restrict").

type $RecMailSuppression :: RecMailSuppression(address_hash: adt(strata.types.Hash, []), category: adt(strata.types.Text, []), reason: adt(strata.types.SuppressionReason, []), recorded_at: adt(strata.types.Timestamp, [])).
derive $RecMailSuppression :: [eq, cmp].
type $RecMailSuppressionKey :: RecMailSuppressionKey(address_hash: adt(strata.types.Hash, []), category: adt(strata.types.Text, [])).
derive $RecMailSuppressionKey :: [eq, cmp].
note $RecMailSuppression :: doc("record rec-mail-suppression (Suppressed address); owner mail-dispatcher; key [address-hash, category]; schemaVersion 1; scope platform; description: Kept by the mail dispatcher as documents of kind mail-suppression in the tenant's small-document table (crates/backend/src/dispatch/store.rs); a table of its own is WG-5216.; retention: Until the tenant removes the entry. Held as a hash, so the list does not disclose the addresses on it.; erasure {point=the removal of the entry by the tenant}; fields: address-hash: personal | category: description: A category name, * for the whole address, or *promotional for every promotional category (D-6562).").

type $RecSenderDomain :: RecSenderDomain(domain: adt(strata.types.Domain, []), state: adt(strata.types.DomainState, []), proved_at: option(adt(strata.types.Timestamp, [])), signing_key: adt(strata.types.WrappedSecret, []), last_from: option(str), last_signed_by: option(str)).
type $RecSenderDomainKey :: RecSenderDomainKey(domain: adt(strata.types.Domain, [])).
derive $RecSenderDomainKey :: [eq, cmp].
note $RecSenderDomain :: doc("record rec-sender-domain (Sender domain); owner mail-dispatcher; key [domain]; schemaVersion 1; scope platform; retention: Until the tenant removes the domain.").

type $RecReleaseRecord :: RecReleaseRecord(release_id: adt(strata.types.ReleaseId, []), environment: adt(strata.types.EnvironmentId, []), commit: str, image_digests: array(str), author: adt(strata.types.PrincipalId, []), approvers: array(adt(strata.types.PrincipalId, [])), gate_results: array(str), rollback_class: adt(strata.types.RollbackClass, []), live_colour: adt(strata.types.ColourId, []), state: adt(strata.types.ReleaseState, []), gated: option(bool), approval_count: option(u32), live: option(bool), approver: option(adt(strata.types.PrincipalId, []))).
derive $RecReleaseRecord :: [eq, cmp].
type $RecReleaseRecordKey :: RecReleaseRecordKey(release_id: adt(strata.types.ReleaseId, [])).
derive $RecReleaseRecordKey :: [eq, cmp].
note $RecReleaseRecord :: doc("record rec-release-record (Release record); owner release-controller; key [release-id]; schemaVersion 1; scope platform; retention: Three years after the release is superseded, as the record of change to the platform (REL-581).; fields: environment: refersTo rec-platform-environment; onDelete restrict | author: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | approvers: refersTo principal; onDelete restrict").

type $RecRollingChange :: RecRollingChange(release_id: adt(strata.types.ReleaseId, []), oldRunning: bool, newFormat: bool, state: str).
derive $RecRollingChange :: [eq, cmp].
type $RecRollingChangeKey :: RecRollingChangeKey(release_id: adt(strata.types.ReleaseId, [])).
derive $RecRollingChangeKey :: [eq, cmp].
note $RecRollingChange :: doc("record rec-rolling-change (Rolling change); owner runtime; key [release-id]; schemaVersion 1; scope platform; retention: As long as the release it tracks exists.").

type $RecPlatformEnvironment :: RecPlatformEnvironment(environment_id: adt(strata.types.EnvironmentId, []), kind: adt(strata.types.EnvironmentKind, []), account: str, region: adt(strata.types.RegionId, []), definition_commit: str, live_colour: adt(strata.types.ColourId, []), green_verified: bool, green_withdrawn: bool, state: str).
derive $RecPlatformEnvironment :: [eq, cmp].
type $RecPlatformEnvironmentKey :: RecPlatformEnvironmentKey(environment_id: adt(strata.types.EnvironmentId, [])).
derive $RecPlatformEnvironmentKey :: [eq, cmp].
note $RecPlatformEnvironment :: doc("record rec-platform-environment (Platform environment); owner release-controller; key [environment-id]; schemaVersion 1; scope platform; retention: For the life of the environment.").

type $RecMigrationRun :: RecMigrationRun(run_id: adt(strata.types.RunId, []), tenant_id: adt(strata.types.TenantId, []), change: adt(strata.types.MigrationId, []), cursor: u64, state: adt(strata.types.MigrationState, []), started_by: adt(strata.types.PrincipalId, [])).
derive $RecMigrationRun :: [eq, cmp].
type $RecMigrationRunKey :: RecMigrationRunKey(run_id: adt(strata.types.RunId, [])).
derive $RecMigrationRunKey :: [eq, cmp].
note $RecMigrationRun :: doc("record rec-migration-run (Migration run); owner migration-job; key [run-id]; schemaVersion 1; scope platform; retention: Kept with the schema history of the tenant (MIG-556).; fields: tenant-id: refersTo rec-tenant; onDelete restrict; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | started-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecTenantMove :: RecTenantMove(move_id: adt(strata.types.MoveId, []), tenant_id: adt(strata.types.TenantId, []), source_placement: adt(strata.types.PlacementId, []), target_placement: adt(strata.types.PlacementId, []), state: adt(strata.types.MoveState, []), source_hash: adt(strata.types.Hash, []), target_hash: adt(strata.types.Hash, []), frozen_at: option(adt(strata.types.Timestamp, [])), frozen: option(bool), source_version: option(u64), target_version: option(u64), matched: option(bool), switched: option(bool)).
derive $RecTenantMove :: [eq, cmp].
type $RecTenantMoveKey :: RecTenantMoveKey(move_id: adt(strata.types.MoveId, [])).
derive $RecTenantMoveKey :: [eq, cmp].
note $RecTenantMove :: doc("record rec-tenant-move (Tenant move); owner control-plane; key [move-id]; schemaVersion 1; scope platform; retention: For the life of the tenant, as the record of its placement (MIG-570).; fields: tenant-id: refersTo rec-tenant; onDelete restrict; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | source-placement: refersTo rec-placement; onDelete restrict | target-placement: refersTo rec-placement; onDelete restrict").

type $RecFile :: RecFile(content_hash: adt(strata.types.Hash, []), size: u64, media_type: str).
derive $RecFile :: [eq, cmp].
type $RecFileKey :: RecFileKey(content_hash: adt(strata.types.Hash, [])).
derive $RecFileKey :: [eq, cmp].
note $RecFile :: doc("record rec-file (Stored file); owner file-store; key [content-hash]; schemaVersion 1; scope platform; retention: Until no record refers to it.").

type $RecInboxItem :: RecInboxItem(item_id: adt(strata.types.Identifier, []), recipient: adt(strata.types.PrincipalId, []), record_ref: adt(strata.types.Reference, []), state: adt(strata.types.Text, []), created_at: adt(strata.types.Timestamp, []), body: adt(strata.types.Text, []), topic: adt(strata.types.Text, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, [])), read_at: option(adt(strata.types.Timestamp, []))).
derive $RecInboxItem :: [eq, cmp].
type $RecInboxItemKey :: RecInboxItemKey(item_id: adt(strata.types.Identifier, [])).
derive $RecInboxItemKey :: [eq, cmp].
note $RecInboxItem :: doc("record rec-inbox-item (inbox item); owner notification-service; key [item-id]; schemaVersion 1; scope platform; retention: Until its recipient removes it or the record it names is erased (NTF-151).; erasure {point=its removal by the recipient, or the erasure of the record it names (NTF-151)}; fields: recipient: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | body: personal").

type $RecSubscription :: RecSubscription(subscription_id: adt(strata.types.Identifier, []), subscriber: adt(strata.types.PrincipalId, []), topic: adt(strata.types.Text, []), channel: adt(strata.types.Text, [])).
derive $RecSubscription :: [eq, cmp].
type $RecSubscriptionKey :: RecSubscriptionKey(subscription_id: adt(strata.types.Identifier, [])).
derive $RecSubscriptionKey :: [eq, cmp].
note $RecSubscription :: doc("record rec-subscription (subscription); owner notification-service; key [subscription-id]; schemaVersion 1; scope platform; retention: Until the subscriber removes it or the subscriber is erased (NTF-151).; fields: subscriber: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecWebhookSubscription :: RecWebhookSubscription(subscription_id: adt(strata.types.Identifier, []), endpoint: adt(strata.types.Text, []), secret_sealed: adt(strata.types.Secret, []), state: adt(strata.types.Text, [])).
type $RecWebhookSubscriptionKey :: RecWebhookSubscriptionKey(subscription_id: adt(strata.types.Identifier, [])).
derive $RecWebhookSubscriptionKey :: [eq, cmp].
note $RecWebhookSubscription :: doc("record rec-webhook-subscription (webhook subscription); owner automation-worker; key [subscription-id]; schemaVersion 1; scope platform; retention: Until the owner removes it; the secret is sealed under the key of the tenant (SEC-003, WFL-010).; erasure {point=its removal by the owner}; fields: secret-sealed: personal").

type $RecConnectorSecret :: RecConnectorSecret(secret_id: adt(strata.types.Identifier, []), sealed_value: adt(strata.types.Secret, []), connector: adt(strata.types.Text, [])).
type $RecConnectorSecretKey :: RecConnectorSecretKey(secret_id: adt(strata.types.Identifier, [])).
derive $RecConnectorSecretKey :: [eq, cmp].
note $RecConnectorSecret :: doc("record rec-connector-secret (connector secret); owner automation-worker; key [secret-id]; schemaVersion 1; scope platform; retention: Until the owner removes it; stored only encrypted, under a wrapping key held by the key service (SEC-003).; erasure {point=its removal by the owner}; fields: sealed-value: personal").

type $RecDeliveryKey :: RecDeliveryKey(key_id: adt(strata.types.Identifier, []), site: adt(strata.types.Text, []), audience_class: adt(strata.types.Text, []), secret_hash: adt(strata.types.Hash, []), revoked_at: option(adt(strata.types.Timestamp, []))).
derive $RecDeliveryKey :: [eq, cmp].
type $RecDeliveryKeyKey :: RecDeliveryKeyKey(key_id: adt(strata.types.Identifier, [])).
derive $RecDeliveryKeyKey :: [eq, cmp].
note $RecDeliveryKey :: doc("record rec-delivery-key (delivery key); owner runtime; key [key-id]; schemaVersion 1; scope platform; retention: Until its owner removes it; a revoked key is refused on the terms of a revoked session (CMS-166, CMS-167).; erasure {point=its removal by the owner}; fields: secret-hash: personal").

type $RecForm :: RecForm(form_id: adt(strata.types.FormId, []), definition: adt(strata.types.Text, []), notice_subscriptions: adt(strata.types.Text, [])).
derive $RecForm :: [eq, cmp].
type $RecFormKey :: RecFormKey(form_id: adt(strata.types.FormId, [])).
derive $RecFormKey :: [eq, cmp].
note $RecForm :: doc("record rec-form (form); owner runtime; key [form-id]; schemaVersion 1; scope platform; retention: Until the form is removed.").

type $RecRedirect :: RecRedirect(from_address: adt(strata.types.Text, []), to_address: adt(strata.types.Text, []), created_by: adt(strata.types.PrincipalId, [])).
derive $RecRedirect :: [eq, cmp].
type $RecRedirectKey :: RecRedirectKey(from_address: adt(strata.types.Text, [])).
derive $RecRedirectKey :: [eq, cmp].
note $RecRedirect :: doc("record rec-redirect (redirect); owner runtime; key [from-address]; schemaVersion 1; scope platform; retention: Until the site is removed (CMS-161, CMS-162, MIG-577).; fields: created-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecFeatureFlag :: RecFeatureFlag(flag_id: adt(strata.types.Identifier, []), tenant_id: adt(strata.types.TenantId, []), enabled: bool, release_id: adt(strata.types.Text, [])).
derive $RecFeatureFlag :: [eq, cmp].
type $RecFeatureFlagKey :: RecFeatureFlagKey(flag_id: adt(strata.types.Identifier, []), tenant_id: adt(strata.types.TenantId, [])).
derive $RecFeatureFlagKey :: [eq, cmp].
note $RecFeatureFlag :: doc("record rec-feature-flag (feature flag); owner release-controller; key [flag-id, tenant-id]; schemaVersion 1; scope platform; retention: Until the release that set it is removed from the release records (OPS-328, AGT-420).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecPlan :: RecPlan(plan_id: adt(strata.types.Identifier, []), tenant_id: adt(strata.types.TenantId, []), quotas: adt(strata.types.Text, []), grace_period: adt(strata.types.Text, [])).
derive $RecPlan :: [eq, cmp].
type $RecPlanKey :: RecPlanKey(plan_id: adt(strata.types.Identifier, [])).
derive $RecPlanKey :: [eq, cmp].
note $RecPlan :: doc("record rec-plan (plan); owner control-plane; key [plan-id]; schemaVersion 1; scope platform; retention: The tenant lifecycle; the plan is kept for the grace period it states (BIL-150, ADM-160).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecUsageMeter :: RecUsageMeter(tenant_id: adt(strata.types.TenantId, []), measure: adt(strata.types.Text, []), window: adt(strata.types.Text, []), value: u64).
derive $RecUsageMeter :: [eq, cmp].
type $RecUsageMeterKey :: RecUsageMeterKey(tenant_id: adt(strata.types.TenantId, []), measure: adt(strata.types.Text, []), window: adt(strata.types.Text, [])).
derive $RecUsageMeterKey :: [eq, cmp].
note $RecUsageMeter :: doc("record rec-usage-meter (usage meter); owner limit-store; key [tenant-id, measure, window]; schemaVersion 1; scope platform; retention: Kept for the billing and reporting window the plan states (OPS-345).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecErasureReceipt :: RecErasureReceipt(request_id: adt(strata.types.Identifier, []), principal_id: adt(strata.types.PrincipalId, []), record_ref: adt(strata.types.Reference, []), copy_ref: adt(strata.types.Reference, []), erasure_point: adt(strata.types.Text, []), at: adt(strata.types.Timestamp, [])).
derive $RecErasureReceipt :: [eq, cmp].
type $RecErasureReceiptKey :: RecErasureReceiptKey(request_id: adt(strata.types.Identifier, [])).
derive $RecErasureReceiptKey :: [eq, cmp].
note $RecErasureReceipt :: doc("record rec-erasure-receipt (erasure receipt); owner subject-rights-service; key [request-id]; schemaVersion 1; scope platform; retention: Kept as the receipt of the erasure it records (PRV-353).; fields: principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecLimitCounter :: RecLimitCounter(limit_key: str, failures: u64, closed_at: option(adt(strata.types.Timestamp, [])), throttle_state: str, failures_a: option(u64), failures_b: option(u64)).
derive $RecLimitCounter :: [eq, cmp].
type $RecLimitCounterKey :: RecLimitCounterKey(limit_key: str).
derive $RecLimitCounterKey :: [eq, cmp].
note $RecLimitCounter :: doc("record rec-limit-counter (limit counter); owner limit-store; key [limit-key]; schemaVersion 1; scope platform; retention: Kept while the window of the limit is open and dropped when it expires.; fields: limit-key: constraints {maxLength=128}").

type $RecCopyEntry :: RecCopyEntry(copy_ref: adt(strata.types.Reference, []), erased: bool, erased_at: option(adt(strata.types.Timestamp, [])), held: bool, state: str).
derive $RecCopyEntry :: [eq, cmp].
type $RecCopyEntryKey :: RecCopyEntryKey(copy_ref: adt(strata.types.Reference, [])).
derive $RecCopyEntryKey :: [eq, cmp].
note $RecCopyEntry :: doc("record rec-copy-entry (copy entry); owner copy-store; key [copy-ref]; schemaVersion 1; scope platform; retention: Held until the copy is dropped by a purge or by its lifetime.").

type $RecTriggerChain :: RecTriggerChain(correlation: adt(strata.types.CorrelationId, []), accepted: u64).
derive $RecTriggerChain :: [eq, cmp].
type $RecTriggerChainKey :: RecTriggerChainKey(correlation: adt(strata.types.CorrelationId, [])).
derive $RecTriggerChainKey :: [eq, cmp].
note $RecTriggerChain :: doc("record rec-trigger-chain (trigger chain); owner automation-worker; key [correlation]; schemaVersion 1; scope platform; retention: Kept as long as the jobs the chain created.").

type $RecSessionCopy :: RecSessionCopy(session_id: adt(strata.types.SessionId, []), checked_at: adt(strata.types.Timestamp, []), valid: option(bool), session_state: str, checked: option(bool)).
derive $RecSessionCopy :: [eq, cmp].
type $RecSessionCopyKey :: RecSessionCopyKey(session_id: adt(strata.types.SessionId, [])).
derive $RecSessionCopyKey :: [eq, cmp].
note $RecSessionCopy :: doc("record rec-session-copy (session copy); owner gateway; key [session-id]; schemaVersion 1; scope platform; retention: Held while the session is in use at the gateway and dropped with it.; fields: session-id: refersTo rec-session; onDelete cascade").

type $RecPreviewLink :: RecPreviewLink(link_id: adt(strata.types.LinkId, []), expiresAt: adt(strata.types.Timestamp, []), shown: u32, state: str).
derive $RecPreviewLink :: [eq, cmp].
type $RecPreviewLinkKey :: RecPreviewLinkKey(link_id: adt(strata.types.LinkId, [])).
derive $RecPreviewLinkKey :: [eq, cmp].
note $RecPreviewLink :: doc("record rec-preview-link (Preview link); owner gateway; key [link-id]; schemaVersion 1; scope platform; retention: As long as the preview link it tracks exists.").

type $RecAuditChain :: RecAuditChain(tenant_id: adt(strata.types.TenantId, []), head_seq: u64, sealed: u64, checkpoint_seq: option(u64), checkpoint_hash: option(adt(strata.types.Hash, []))).
derive $RecAuditChain :: [eq, cmp].
type $RecAuditChainKey :: RecAuditChainKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecAuditChainKey :: [eq, cmp].
note $RecAuditChain :: doc("record rec-audit-chain (audit chain); owner audit-log; key [tenant-id]; schemaVersion 1; scope platform; retention: Kept as long as the audit entries of the tenant. The checkpoint survives the expiry of the entries that it stands for (D-6208).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecOutboxEntry :: RecOutboxEntry(correlation: adt(strata.types.CorrelationId, []), committed: bool, published: bool, state: str, format_version: option(u32)).
derive $RecOutboxEntry :: [eq, cmp].
type $RecOutboxEntryKey :: RecOutboxEntryKey(correlation: adt(strata.types.CorrelationId, [])).
derive $RecOutboxEntryKey :: [eq, cmp].
note $RecOutboxEntry :: doc("record rec-outbox-entry (outbox entry); owner runtime; key [correlation]; schemaVersion 1; scope platform; retention: Dropped once the event is published.; fields: format-version: description: The version of the format the value was written in (ARC-6330, D-6332); absent on values written before versioning, read as version 1.").

type $RecNoticeSubscriber :: RecNoticeSubscriber(subscriber_id: str, applied: u64, effects: u32, state: str).
derive $RecNoticeSubscriber :: [eq, cmp].
type $RecNoticeSubscriberKey :: RecNoticeSubscriberKey(subscriber_id: str).
derive $RecNoticeSubscriberKey :: [eq, cmp].
note $RecNoticeSubscriber :: doc("record rec-notice-subscriber (Notice subscriber); owner connector-runner; key [subscriber-id]; schemaVersion 1; scope platform; retention: As long as the subscriber it tracks exists.").

type $RecTriggerRun :: RecTriggerRun(correlation: adt(strata.types.CorrelationId, []), committed: option(u64), jobs: option(u64), subscribers: option(u64)).
derive $RecTriggerRun :: [eq, cmp].
type $RecTriggerRunKey :: RecTriggerRunKey(correlation: adt(strata.types.CorrelationId, [])).
derive $RecTriggerRunKey :: [eq, cmp].
note $RecTriggerRun :: doc("record rec-trigger-run (Trigger evaluation); owner automation-worker; key [correlation]; schemaVersion 1; scope platform; retention: Kept as long as the jobs it created.").

type $RecLeaseAttempt :: RecLeaseAttempt(job_id: adt(strata.types.JobId, []), token: option(u64), reachable: option(bool)).
derive $RecLeaseAttempt :: [eq, cmp].
type $RecLeaseAttemptKey :: RecLeaseAttemptKey(job_id: adt(strata.types.JobId, [])).
derive $RecLeaseAttemptKey :: [eq, cmp].
note $RecLeaseAttempt :: doc("record rec-lease-attempt (Lease attempt); owner automation-worker; key [job-id]; schemaVersion 1; scope platform; retention: Kept with the job it belongs to.").

type $RecJobAdmission :: RecJobAdmission(tenant_id: adt(strata.types.TenantId, []), backlog: option(u64), released: option(u64), batch: option(u64), rate: option(u64), ticking: option(bool), other_due_at: option(adt(strata.types.Timestamp, [])), other_started_at: option(adt(strata.types.Timestamp, [])), budget: option(adt(strata.types.DurationMs, []))).
derive $RecJobAdmission :: [eq, cmp].
type $RecJobAdmissionKey :: RecJobAdmissionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecJobAdmissionKey :: [eq, cmp].
note $RecJobAdmission :: doc("record rec-job-admission (Job admission); owner automation-worker; key [tenant-id]; schemaVersion 1; scope platform; retention: Kept while the tenant has due jobs.").

type $RecWakeScan :: RecWakeScan(scan_id: adt(strata.types.Identifier, []), scans: option(u64), awake_scans: option(u64), queries: option(u64)).
derive $RecWakeScan :: [eq, cmp].
type $RecWakeScanKey :: RecWakeScanKey(scan_id: adt(strata.types.Identifier, [])).
derive $RecWakeScanKey :: [eq, cmp].
note $RecWakeScan :: doc("record rec-wake-scan (Wake scan); owner automation-worker; key [scan-id]; schemaVersion 1; scope platform; retention: Kept for one scan interval.").

type $RecBulkChange :: RecBulkChange(job_id: adt(strata.types.JobId, []), state: str, processed: option(u64), recorded: option(u64), failed: option(u64)).
derive $RecBulkChange :: [eq, cmp].
type $RecBulkChangeKey :: RecBulkChangeKey(job_id: adt(strata.types.JobId, [])).
derive $RecBulkChangeKey :: [eq, cmp].
note $RecBulkChange :: doc("record rec-bulk-change (Bulk change); owner automation-worker; key [job-id]; schemaVersion 1; scope platform; retention: Kept with the job it belongs to.").

type $RecWorkflowDefinition :: RecWorkflowDefinition(workflow_id: adt(strata.types.WorkflowId, []), schema_now: option(u64), saved: option(bool), saved_under: option(u64)).
derive $RecWorkflowDefinition :: [eq, cmp].
type $RecWorkflowDefinitionKey :: RecWorkflowDefinitionKey(workflow_id: adt(strata.types.WorkflowId, [])).
derive $RecWorkflowDefinitionKey :: [eq, cmp].
note $RecWorkflowDefinition :: doc("record rec-workflow-definition (Workflow definition); owner automation-worker; key [workflow-id]; schemaVersion 1; scope platform; retention: Every version is kept in the schema history of the tenant.").

type $RecWorkflowActivation :: RecWorkflowActivation(workflow_id: adt(strata.types.WorkflowId, []), state: str, projections: option(u32), catalogued: option(bool)).
derive $RecWorkflowActivation :: [eq, cmp].
type $RecWorkflowActivationKey :: RecWorkflowActivationKey(workflow_id: adt(strata.types.WorkflowId, [])).
derive $RecWorkflowActivationKey :: [eq, cmp].
note $RecWorkflowActivation :: doc("record rec-workflow-activation (Workflow activation); owner automation-worker; key [workflow-id]; schemaVersion 1; scope platform; retention: Kept as long as the definition.").

type $RecTemplateInstall :: RecTemplateInstall(install_id: adt(strata.types.Identifier, []), state: str, reviews: option(u32)).
derive $RecTemplateInstall :: [eq, cmp].
type $RecTemplateInstallKey :: RecTemplateInstallKey(install_id: adt(strata.types.Identifier, [])).
derive $RecTemplateInstallKey :: [eq, cmp].
note $RecTemplateInstall :: doc("record rec-template-install (Template install); owner runtime; key [install-id]; schemaVersion 1; scope platform; retention: Kept with the change it recorded.").

type $RecApprovalTask :: RecApprovalTask(task_id: adt(strata.types.Identifier, []), named_evaluated: option(u32), items_named: option(u32), items_other: option(u32)).
derive $RecApprovalTask :: [eq, cmp].
type $RecApprovalTaskKey :: RecApprovalTaskKey(task_id: adt(strata.types.Identifier, [])).
derive $RecApprovalTaskKey :: [eq, cmp].
note $RecApprovalTask :: doc("record rec-approval-task (Approval task); owner notification-service; key [task-id]; schemaVersion 1; scope platform; retention: Until its recipients have acted on it or removed it.").

type $RecCallStep :: RecCallStep(step_id: adt(strata.types.Identifier, []), state: str, calls: option(u32)).
derive $RecCallStep :: [eq, cmp].
type $RecCallStepKey :: RecCallStepKey(step_id: adt(strata.types.Identifier, [])).
derive $RecCallStepKey :: [eq, cmp].
note $RecCallStep :: doc("record rec-call-step (Call step); owner connector-runner; key [step-id]; schemaVersion 1; scope platform; retention: Ninety days after the run it belongs to ends.").

type $RecOutboundCall :: RecOutboundCall(call_id: adt(strata.types.Identifier, []), state: str, connected_net: option(str), redirect_net: option(str), received: option(u64), limit: option(u64)).
derive $RecOutboundCall :: [eq, cmp].
type $RecOutboundCallKey :: RecOutboundCallKey(call_id: adt(strata.types.Identifier, [])).
derive $RecOutboundCallKey :: [eq, cmp].
note $RecOutboundCall :: doc("record rec-outbound-call (Outbound call); owner outbound-gate; key [call-id]; schemaVersion 1; scope platform; retention: Thirty days after the call ends.").

type $RecWebhookDelivery :: RecWebhookDelivery(delivery_id: adt(strata.types.Identifier, []), target: option(str), signed_by: option(str), attempts: option(u32), log_attempts: option(u32), last_status: option(u32), log_status: option(u32)).
derive $RecWebhookDelivery :: [eq, cmp].
type $RecWebhookDeliveryKey :: RecWebhookDeliveryKey(delivery_id: adt(strata.types.Identifier, [])).
derive $RecWebhookDeliveryKey :: [eq, cmp].
note $RecWebhookDelivery :: doc("record rec-webhook-delivery (Webhook delivery); owner automation-worker; key [delivery-id]; schemaVersion 1; scope platform; retention: Thirty days after the last attempt.").

type $RecScheduledPublication :: RecScheduledPublication(record_id: adt(strata.types.RecordId, []), state: str, publish_at: option(adt(strata.types.Timestamp, [])), job_runs: option(u32), published_at: option(adt(strata.types.Timestamp, []))).
derive $RecScheduledPublication :: [eq, cmp].
type $RecScheduledPublicationKey :: RecScheduledPublicationKey(record_id: adt(strata.types.RecordId, [])).
derive $RecScheduledPublicationKey :: [eq, cmp].
note $RecScheduledPublication :: doc("record rec-scheduled-publication (Scheduled publication); owner automation-worker; key [record-id]; schemaVersion 1; scope platform; retention: Until the record is published or its publication time is removed.").

type $RecInboundDelivery :: RecInboundDelivery(delivery_id: adt(strata.types.Identifier, []), runs: option(u32), rejected: option(u32), body_hash: option(adt(strata.types.Hash, []))).
derive $RecInboundDelivery :: [eq, cmp].
type $RecInboundDeliveryKey :: RecInboundDeliveryKey(delivery_id: adt(strata.types.Identifier, [])).
derive $RecInboundDeliveryKey :: [eq, cmp].
note $RecInboundDelivery :: doc("record rec-inbound-delivery (Inbound delivery); owner automation-worker; key [delivery-id]; schemaVersion 1; scope platform; retention: Ninety days after the delivery.").

type $RecMailRequest :: RecMailRequest(change_id: adt(strata.types.CorrelationId, []), committed: option(u64), jobs: option(u64)).
derive $RecMailRequest :: [eq, cmp].
type $RecMailRequestKey :: RecMailRequestKey(change_id: adt(strata.types.CorrelationId, [])).
derive $RecMailRequestKey :: [eq, cmp].
note $RecMailRequest :: doc("record rec-mail-request (Mail request); owner mail-dispatcher; key [change-id]; schemaVersion 1; scope platform; retention: Kept as long as the mail job it created.").

type $RecMailQuota :: RecMailQuota(tenant_id: adt(strata.types.TenantId, []), quota: option(u32), used_a: option(u32), used_b: option(u32), held_a: option(u32), held_b: option(u32), signins: option(u32), signins_sent: option(u32)).
derive $RecMailQuota :: [eq, cmp].
type $RecMailQuotaKey :: RecMailQuotaKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecMailQuotaKey :: [eq, cmp].
note $RecMailQuota :: doc("record rec-mail-quota (Mail quota); owner mail-dispatcher; key [tenant-id]; schemaVersion 1; scope platform; description: Kept by the mail dispatcher as documents of kind mail-allowance in the tenant's small-document table (crates/backend/src/dispatch/store.rs); a table of its own is WG-5216. The counters are by month and class; the monthly allowance is 5,000 (D-508) unless an operator set another.; retention: Kept for the quota window.").

type $RecMailProviderUse :: RecMailProviderUse(use_id: adt(strata.types.Identifier, []), configured: option(str), startup_provider: option(str), used_provider: option(str), configured_at_send: option(str), sends: option(u32)).
derive $RecMailProviderUse :: [eq, cmp].
type $RecMailProviderUseKey :: RecMailProviderUseKey(use_id: adt(strata.types.Identifier, [])).
derive $RecMailProviderUseKey :: [eq, cmp].
note $RecMailProviderUse :: doc("record rec-mail-provider-use (Mail provider use); owner mail-dispatcher; key [use-id]; schemaVersion 1; scope platform; retention: Thirty days after the send.").

type $RecMailLogRead :: RecMailLogRead(read_id: adt(strata.types.Identifier, []), returned: option(u32), denied: option(u32)).
derive $RecMailLogRead :: [eq, cmp].
type $RecMailLogReadKey :: RecMailLogReadKey(read_id: adt(strata.types.Identifier, [])).
derive $RecMailLogReadKey :: [eq, cmp].
note $RecMailLogRead :: doc("record rec-mail-log-read (Mail log read); owner mail-dispatcher; key [read-id]; schemaVersion 1; scope platform; retention: Thirty days after the read.").

type $RecMailRender :: RecMailRender(render_id: adt(strata.types.Identifier, []), messages: option(u32), html_parts: option(u32), text_parts: option(u32), raw_markup: option(u32)).
derive $RecMailRender :: [eq, cmp].
type $RecMailRenderKey :: RecMailRenderKey(render_id: adt(strata.types.Identifier, [])).
derive $RecMailRenderKey :: [eq, cmp].
note $RecMailRender :: doc("record rec-mail-render (Mail render); owner runtime; key [render-id]; schemaVersion 1; scope platform; retention: Thirty days after the render.").

type $RecDeliveryReport :: RecDeliveryReport(report_id: adt(strata.types.Identifier, []), accepted: option(u32), must_suppress: option(u32), suppressed: option(u32), rejected: option(u32)).
derive $RecDeliveryReport :: [eq, cmp].
type $RecDeliveryReportKey :: RecDeliveryReportKey(report_id: adt(strata.types.Identifier, [])).
derive $RecDeliveryReportKey :: [eq, cmp].
note $RecDeliveryReport :: doc("record rec-delivery-report (Delivery report); owner mail-dispatcher; key [report-id]; schemaVersion 1; scope platform; retention: Thirty days after the report.").

type $RecAudienceMail :: RecAudienceMail(campaign_id: adt(strata.types.Identifier, []), audience_sent: option(u32), with_unsubscribe: option(u32), unsubscribed: option(u32), clicks: option(u32)).
derive $RecAudienceMail :: [eq, cmp].
type $RecAudienceMailKey :: RecAudienceMailKey(campaign_id: adt(strata.types.Identifier, [])).
derive $RecAudienceMailKey :: [eq, cmp].
note $RecAudienceMail :: doc("record rec-audience-mail (Audience mail); owner mail-dispatcher; key [campaign-id]; schemaVersion 1; scope platform; retention: Ninety days after the campaign.").

type $RecTenantSuspension :: RecTenantSuspension(tenant_id: adt(strata.types.TenantId, []), records: u64, suspended: bool, recordsAtSuspend: u64, planChosen: bool, state: str).
derive $RecTenantSuspension :: [eq, cmp].
type $RecTenantSuspensionKey :: RecTenantSuspensionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecTenantSuspensionKey :: [eq, cmp].
note $RecTenantSuspension :: doc("record rec-tenant-suspension (Tenant suspension); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecWriteQuota :: RecWriteQuota(tenant_id: adt(strata.types.TenantId, []), recordsUsed: u64, filesUsed: u64, refusedFor: str, state: str).
derive $RecWriteQuota :: [eq, cmp].
type $RecWriteQuotaKey :: RecWriteQuotaKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecWriteQuotaKey :: [eq, cmp].
note $RecWriteQuota :: doc("record rec-write-quota (Write quota check); owner limit-store; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecPlanChange :: RecPlanChange(tenant_id: adt(strata.types.TenantId, []), holdsRecords: u64, holdsFiles: u64, planRecords: u64, planFiles: u64, refusedFor: str, state: str).
derive $RecPlanChange :: [eq, cmp].
type $RecPlanChangeKey :: RecPlanChangeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecPlanChangeKey :: [eq, cmp].
note $RecPlanChange :: doc("record rec-plan-change (Plan change); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecConnectionQuota :: RecConnectionQuota(scope: str, connsA: u64, connsB: u64, state: str).
derive $RecConnectionQuota :: [eq, cmp].
type $RecConnectionQuotaKey :: RecConnectionQuotaKey(scope: str).
derive $RecConnectionQuotaKey :: [eq, cmp].
note $RecConnectionQuota :: doc("record rec-connection-quota (Connection quota); owner limit-store; key [scope]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).").

type $RecBootstrapCredential :: RecBootstrapCredential(tenant_id: adt(strata.types.TenantId, []), issued: u64, accepted: u64, expired: bool, state: str).
derive $RecBootstrapCredential :: [eq, cmp].
type $RecBootstrapCredentialKey :: RecBootstrapCredentialKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecBootstrapCredentialKey :: [eq, cmp].
note $RecBootstrapCredential :: doc("record rec-bootstrap-credential (Bootstrap credential); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecPlacementChoice :: RecPlacementChoice(tenant_id: adt(strata.types.TenantId, []), requested: str, dbRegion: str, filesRegion: str, placed: bool, state: str).
derive $RecPlacementChoice :: [eq, cmp].
type $RecPlacementChoiceKey :: RecPlacementChoiceKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecPlacementChoiceKey :: [eq, cmp].
note $RecPlacementChoice :: doc("record rec-placement-choice (Placement by region); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecTenantDeletion :: RecTenantDeletion(tenant_id: adt(strata.types.TenantId, []), database: bool, files: bool, key: bool, deleted: bool, state: str).
derive $RecTenantDeletion :: [eq, cmp].
type $RecTenantDeletionKey :: RecTenantDeletionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecTenantDeletionKey :: [eq, cmp].
note $RecTenantDeletion :: doc("record rec-tenant-deletion (Tenant deletion); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecBackupKey :: RecBackupKey(tenant_id: adt(strata.types.TenantId, []), backupOwner: str, readsAccepted: u64, lastReadKeyOwner: str, state: str).
derive $RecBackupKey :: [eq, cmp].
type $RecBackupKeyKey :: RecBackupKeyKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecBackupKeyKey :: [eq, cmp].
note $RecBackupKey :: doc("record rec-backup-key (Backup reads); owner backup-archive; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecRuntimeCredential :: RecRuntimeCredential(tenant_id: adt(strata.types.TenantId, []), servedPlacement: str, credentialFor: str, state: str).
derive $RecRuntimeCredential :: [eq, cmp].
type $RecRuntimeCredentialKey :: RecRuntimeCredentialKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecRuntimeCredentialKey :: [eq, cmp].
note $RecRuntimeCredential :: doc("record rec-runtime-credential (Runtime credentials); owner runtime; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecExportRestore :: RecExportRestore(tenant_id: adt(strata.types.TenantId, []), version: u64, exportedVersion: u64, restoredVersion: u64, restored: bool, state: str).
derive $RecExportRestore :: [eq, cmp].
type $RecExportRestoreKey :: RecExportRestoreKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecExportRestoreKey :: [eq, cmp].
note $RecExportRestore :: doc("record rec-export-restore (Export and restore); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecPointInTime :: RecPointInTime(tenant_id: adt(strata.types.TenantId, []), version: u64, journalPoint: u64, pointMarked: bool, restoredTo: u64, restored: bool, state: str).
derive $RecPointInTime :: [eq, cmp].
type $RecPointInTimeKey :: RecPointInTimeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecPointInTimeKey :: [eq, cmp].
note $RecPointInTime :: doc("record rec-point-in-time (Point-in-time restore); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecKernelUpgrade :: RecKernelUpgrade(tenant_id: adt(strata.types.TenantId, []), journalHash: u64, replayed: bool, replayedHash: u64, servedByNew: bool, state: str).
derive $RecKernelUpgrade :: [eq, cmp].
type $RecKernelUpgradeKey :: RecKernelUpgradeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecKernelUpgradeKey :: [eq, cmp].
note $RecKernelUpgrade :: doc("record rec-kernel-upgrade (Kernel upgrade); owner runtime; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecPlacementSwitch :: RecPlacementSwitch(tenant_id: adt(strata.types.TenantId, []), placement: str, addressTenant: str, r1On: str, r2On: str, r1DoneOn: str, r2DoneOn: str, resolvedTenant: str, state: str).
derive $RecPlacementSwitch :: [eq, cmp].
type $RecPlacementSwitchKey :: RecPlacementSwitchKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecPlacementSwitchKey :: [eq, cmp].
note $RecPlacementSwitch :: doc("record rec-placement-switch (Placement switch); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecSchemaChange :: RecSchemaChange(tenant_id: adt(strata.types.TenantId, []), previewRef: str, startedBy: str, started: bool, batches: u64, layoutVersion: u64, priorVersion: u64, failure: str, stopped: bool, cursorRecorded: u64, serving: bool, state: str).
derive $RecSchemaChange :: [eq, cmp].
type $RecSchemaChangeKey :: RecSchemaChangeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecSchemaChangeKey :: [eq, cmp].
note $RecSchemaChange :: doc("record rec-schema-change (Schema change run); owner migration-job; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecLayoutRollout :: RecLayoutRollout(scope: str, layoutA: u64, layoutB: u64, outcomeA: str, outcomeB: str, servingA: bool, servingB: bool, state: str).
derive $RecLayoutRollout :: [eq, cmp].
type $RecLayoutRolloutKey :: RecLayoutRolloutKey(scope: str).
derive $RecLayoutRolloutKey :: [eq, cmp].
note $RecLayoutRollout :: doc("record rec-layout-rollout (Layout change per tenant); owner migration-job; key [scope]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).").

type $RecStagingPromotion :: RecStagingPromotion(tenant_id: adt(strata.types.TenantId, []), stagingApplied: bool, prodPreviewed: bool, prodRunStarted: bool, prodChanged: bool, state: str).
derive $RecStagingPromotion :: [eq, cmp].
type $RecStagingPromotionKey :: RecStagingPromotionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecStagingPromotionKey :: [eq, cmp].
note $RecStagingPromotion :: doc("record rec-staging-promotion (Promotion of a staging migration); owner migration-job; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecFieldChange :: RecFieldChange(tenant_id: adt(strata.types.TenantId, []), base1: u64, base2: u64, factor: u64, newField1: u64, newField2: u64, added: bool, oldName: str, fieldName: str, value: str, renamed: bool, lastServedName: str, lastServedValue: str, state: str).
derive $RecFieldChange :: [eq, cmp].
type $RecFieldChangeKey :: RecFieldChangeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecFieldChangeKey :: [eq, cmp].
note $RecFieldChange :: doc("record rec-field-change (Field changes); owner migration-job; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecDraftSave :: RecDraftSave(tenant_id: adt(strata.types.TenantId, []), schemaVersion: u64, saved: u64, lastSavedAgainst: u64, schemaAtSave: u64, refusedNamed: u64, draftText: str, state: str).
derive $RecDraftSave :: [eq, cmp].
type $RecDraftSaveKey :: RecDraftSaveKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecDraftSaveKey :: [eq, cmp].
note $RecDraftSave :: doc("record rec-draft-save (Draft save); owner runtime; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecWorkflowVersion :: RecWorkflowVersion(tenant_id: adt(strata.types.TenantId, []), definitionVersion: u64, runVersion: u64, lastStepVersion: u64, steps: u64, stopped: bool, recordedSteps: u64, state: str).
derive $RecWorkflowVersion :: [eq, cmp].
type $RecWorkflowVersionKey :: RecWorkflowVersionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecWorkflowVersionKey :: [eq, cmp].
note $RecWorkflowVersion :: doc("record rec-workflow-version (Workflow run versions); owner automation-worker; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecScheduledJobCheck :: RecScheduledJobCheck(tenant_id: adt(strata.types.TenantId, []), schemaVersion: u64, jobDefinedAgainst: u64, changedField: str, runs: u64, lastRunSchema: u64, lastRunDefinedAgainst: u64, refusedNaming: str, state: str).
derive $RecScheduledJobCheck :: [eq, cmp].
type $RecScheduledJobCheckKey :: RecScheduledJobCheckKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecScheduledJobCheckKey :: [eq, cmp].
note $RecScheduledJobCheck :: doc("record rec-scheduled-job-check (Scheduled job check); owner automation-worker; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecTemplateProposal :: RecTemplateProposal(tenant_id: adt(strata.types.TenantId, []), projected: bool, approved: bool, applied: bool, state: str).
derive $RecTemplateProposal :: [eq, cmp].
type $RecTemplateProposalKey :: RecTemplateProposalKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecTemplateProposalKey :: [eq, cmp].
note $RecTemplateProposal :: doc("record rec-template-proposal (Template proposal); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecImport :: RecImport(tenant_id: adt(strata.types.TenantId, []), holdsR1: bool, holdsR2: bool, held: u64, updates: u64, formerAddresses: u64, redirects: u64, state: str).
derive $RecImport :: [eq, cmp].
type $RecImportKey :: RecImportKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecImportKey :: [eq, cmp].
note $RecImport :: doc("record rec-import (Import); owner migration-job; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecSessionLifetime :: RecSessionLifetime(session_id: adt(strata.types.SessionId, []), issued_at: adt(strata.types.Timestamp, []), last_used_at: adt(strata.types.Timestamp, []), state: str).
derive $RecSessionLifetime :: [eq, cmp].
type $RecSessionLifetimeKey :: RecSessionLifetimeKey(session_id: adt(strata.types.SessionId, [])).
derive $RecSessionLifetimeKey :: [eq, cmp].
note $RecSessionLifetime :: doc("record rec-session-lifetime (Session lifetime); owner identity-service; key [session-id]; schemaVersion 1; scope platform; retention: Held with the session it belongs to and dropped with it.; fields: session-id: refersTo rec-session; onDelete cascade").

type $RecSignInAttempt :: RecSignInAttempt(attempt_id: adt(strata.types.ChallengeId, []), state: str).
derive $RecSignInAttempt :: [eq, cmp].
type $RecSignInAttemptKey :: RecSignInAttemptKey(attempt_id: adt(strata.types.ChallengeId, [])).
derive $RecSignInAttemptKey :: [eq, cmp].
note $RecSignInAttempt :: doc("record rec-sign-in-attempt (Sign-in attempt); owner identity-service; key [attempt-id]; schemaVersion 1; scope platform; retention: Removed when the attempt ends, at the latest when its challenge expires.").

type $RecRecoveryRequest :: RecRecoveryRequest(recovery_id: adt(strata.types.RequestId, []), contacts: option(u64), notified: option(u64), requested_at: option(adt(strata.types.Timestamp, [])), second_factor: option(bool), state: str).
derive $RecRecoveryRequest :: [eq, cmp].
type $RecRecoveryRequestKey :: RecRecoveryRequestKey(recovery_id: adt(strata.types.RequestId, [])).
derive $RecRecoveryRequestKey :: [eq, cmp].
note $RecRecoveryRequest :: doc("record rec-recovery-request (Recovery request); owner identity-service; key [recovery-id]; schemaVersion 1; scope platform; retention: Kept until the recovery completes or is cancelled.").

type $RecOneTimeCode :: RecOneTimeCode(code_id: adt(strata.types.ChallengeId, []), failures: u64, state: str).
derive $RecOneTimeCode :: [eq, cmp].
type $RecOneTimeCodeKey :: RecOneTimeCodeKey(code_id: adt(strata.types.ChallengeId, [])).
derive $RecOneTimeCodeKey :: [eq, cmp].
note $RecOneTimeCode :: doc("record rec-one-time-code (One-time code); owner identity-service; key [code-id]; schemaVersion 1; scope platform; retention: Removed when the code is spent or expires.").

type $RecIdentityLimit :: RecIdentityLimit(limit_key: str, count: option(u64), failures: option(u64), window_started_at: option(adt(strata.types.Timestamp, [])), limit: option(u64), window_open: option(bool)).
derive $RecIdentityLimit :: [eq, cmp].
type $RecIdentityLimitKey :: RecIdentityLimitKey(limit_key: str).
derive $RecIdentityLimitKey :: [eq, cmp].
note $RecIdentityLimit :: doc("record rec-identity-limit (Identity limit counter); owner limit-store; key [limit-key]; schemaVersion 1; scope platform; retention: Kept while the window of the limit is open and dropped when it ends.; fields: limit-key: constraints {maxLength=128}").

type $RecProviderHealth :: RecProviderHealth(provider_id: adt(strata.types.ProviderId, []), state: str).
derive $RecProviderHealth :: [eq, cmp].
type $RecProviderHealthKey :: RecProviderHealthKey(provider_id: adt(strata.types.ProviderId, [])).
derive $RecProviderHealthKey :: [eq, cmp].
note $RecProviderHealth :: doc("record rec-provider-health (Identity provider health); owner identity-service; key [provider-id]; schemaVersion 1; scope platform; retention: Held while the provider is configured.; fields: provider-id: refersTo rec-provider-config; onDelete cascade").

type $RecProviderKeys :: RecProviderKeys(provider_id: adt(strata.types.ProviderId, []), known_kid: option(str)).
derive $RecProviderKeys :: [eq, cmp].
type $RecProviderKeysKey :: RecProviderKeysKey(provider_id: adt(strata.types.ProviderId, [])).
derive $RecProviderKeysKey :: [eq, cmp].
note $RecProviderKeys :: doc("record rec-provider-keys (Identity provider keys); owner identity-service; key [provider-id]; schemaVersion 1; scope platform; retention: Held while the provider is configured.; fields: provider-id: refersTo rec-provider-config; onDelete cascade").

type $RecFederatedSignup :: RecFederatedSignup(signup_id: adt(strata.types.RequestId, []), role: option(str), default_role: option(str)).
derive $RecFederatedSignup :: [eq, cmp].
type $RecFederatedSignupKey :: RecFederatedSignupKey(signup_id: adt(strata.types.RequestId, [])).
derive $RecFederatedSignupKey :: [eq, cmp].
note $RecFederatedSignup :: doc("record rec-federated-signup (Federated first sign-in); owner identity-service; key [signup-id]; schemaVersion 1; scope platform; retention: Removed when the first sign-in completes.").

type $RecSignInPage :: RecSignInPage(page_id: adt(strata.types.RequestId, []), requested_realm: option(str), offered_realm: option(str)).
derive $RecSignInPage :: [eq, cmp].
type $RecSignInPageKey :: RecSignInPageKey(page_id: adt(strata.types.RequestId, [])).
derive $RecSignInPageKey :: [eq, cmp].
note $RecSignInPage :: doc("record rec-sign-in-page (Sign-in page request); owner identity-service; key [page-id]; schemaVersion 1; scope platform; retention: Removed when the page has been served.").

type $RecGrantCopy :: RecGrantCopy(grant_id: adt(strata.types.GrantId, []), copy_revoked: option(bool), checked_at: option(adt(strata.types.Timestamp, [])), checked: option(bool)).
derive $RecGrantCopy :: [eq, cmp].
type $RecGrantCopyKey :: RecGrantCopyKey(grant_id: adt(strata.types.GrantId, [])).
derive $RecGrantCopyKey :: [eq, cmp].
note $RecGrantCopy :: doc("record rec-grant-copy (Grant copy); owner gateway; key [grant-id]; schemaVersion 1; scope platform; retention: Held while tokens of the grant are in use at the gateway and dropped with the grant.; fields: grant-id: refersTo rec-grant; onDelete cascade").

type $RecSigningKeySet :: RecSigningKeySet(key_set_id: str, current_kid: option(str), previous_kid: option(str)).
derive $RecSigningKeySet :: [eq, cmp].
type $RecSigningKeySetKey :: RecSigningKeySetKey(key_set_id: str).
derive $RecSigningKeySetKey :: [eq, cmp].
note $RecSigningKeySet :: doc("record rec-signing-key-set (Signing key set); owner identity-service; key [key-set-id]; schemaVersion 1; scope platform; retention: Held for as long as tokens signed by its keys can be presented.; fields: key-set-id: constraints {maxLength=96}").

type $RecIdentityDecision :: RecIdentityDecision(decision_id: adt(strata.types.RequestId, [])).
derive $RecIdentityDecision :: [eq, cmp].
type $RecIdentityDecisionKey :: RecIdentityDecisionKey(decision_id: adt(strata.types.RequestId, [])).
derive $RecIdentityDecisionKey :: [eq, cmp].
note $RecIdentityDecision :: doc("record rec-identity-decision (Identity decision); owner identity-service; key [decision-id]; schemaVersion 1; scope platform; retention: Nothing is kept: a decision is taken from its inputs and its row stands for the request only while it is answered.").

type $RecPublishedPage :: RecPublishedPage(record_id: adt(strata.types.RecordId, []), version: u64, changed_at: option(adt(strata.types.Timestamp, [])), held: option(u64), stored_at: option(adt(strata.types.Timestamp, [])), copy_state: str, stored: option(bool)).
derive $RecPublishedPage :: [eq, cmp].
type $RecPublishedPageKey :: RecPublishedPageKey(record_id: adt(strata.types.RecordId, [])).
derive $RecPublishedPageKey :: [eq, cmp].
note $RecPublishedPage :: doc("record rec-published-page (Published page (delivery model)); owner runtime; key [record-id]; schemaVersion 1; scope platform; description: What the target delivery machines (origin-content-flow-impl, edge-copy-flow-impl) hold about one published page: its version and the state of its edge copy. The page content itself is a tenant record in tbl-records, described by the tenant schema.; retention: Held by the origin and the edge for as long as the page is published.").

type $TblTenantDirectory :: TblTenantDirectory(id: adt(strata.types.TenantId, []), state: adt(strata.types.TenantFileState, []), file: str, created_at: adt(strata.types.Timestamp, [])).
derive $TblTenantDirectory :: [eq, cmp].
type $TblTenantDirectoryKey :: TblTenantDirectoryKey(id: adt(strata.types.TenantId, [])).
derive $TblTenantDirectoryKey :: [eq, cmp].
note $TblTenantDirectory :: doc("record tbl-tenant-directory (Tenant directory (control database)); owner sqlite-adapter; key [id]; schemaVersion 1; scope platform; description: Table tenant_directory of the control database: one row per tenant naming the file that holds everything the tenant owns (TEN-001), with its state: active, provisioning while an install is under way, or deleting while its file is being removed. A tenant in either of the last two states loads as absent. It holds no tenant content.; retention: Until the tenant is deleted; the row goes after its file. A row in the state provisioning, left by an install that did not finish, is removed with its file by the next start of the backend or the next open of that tenant.; fields: file: description: The tenant database file, relative to the tenants directory.").

type $TblSessionDirectory :: TblSessionDirectory(id: adt(strata.types.SessionId, []), token_hash: adt(strata.types.Hash, []), tenant: adt(strata.types.TenantId, [])).
derive $TblSessionDirectory :: [eq, cmp].
type $TblSessionDirectoryKey :: TblSessionDirectoryKey(id: adt(strata.types.SessionId, [])).
derive $TblSessionDirectoryKey :: [eq, cmp].
note $TblSessionDirectory :: doc("record tbl-session-directory (Session directory (control database)); owner sqlite-adapter; key [id]; schemaVersion 1; scope platform; description: Table session_directory of the control database: which tenant file holds a session, so that a session is found by its token hash or id without opening every tenant file. Token hashes are unique across tenants.; retention: As long as the session it points at.; erasure {point=the session is purged, or its tenant is deleted}; unique [[token-hash]]; fields: token-hash: classification credential").

type $TblGeneration :: TblGeneration(id: i64, nonce: str, counter: i64, fence: i64).
derive $TblGeneration :: [eq, cmp].
type $TblGenerationKey :: TblGenerationKey(id: i64).
derive $TblGenerationKey :: [eq, cmp].
note $TblGeneration :: doc("record tbl-generation (Tenant generation (tenant file)); owner sqlite-adapter; key [id]; schemaVersion 1; scope platform; description: Table generation of a tenant file: the tenant's generation, a nonce and a counter, which a load returns in its own read transaction and a commit compares in its own write transaction (docs/working-set.md, item 1). It holds no tenant content.; retention: As long as the tenant file; it goes with the file.; fields: id: description: Always 1: the table holds one row. | nonce: description: 128 bits as 32 hex digits, drawn at create, restore, import and lease acquisition. | counter: description: Raised by every write transaction that changes what a load returns for the tenant. | fence: description: The lease's fence token; compared on counter-raising writes made under a lease (WG-5401).").

type $TblControlMigrations :: TblControlMigrations(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
derive $TblControlMigrations :: [eq, cmp].
type $TblControlMigrationsKey :: TblControlMigrationsKey(version: u32).
derive $TblControlMigrationsKey :: [eq, cmp].
note $TblControlMigrations :: doc("record tbl-control-migrations (Control migrations (control database)); owner sqlite-adapter; key [version]; schemaVersion 1; scope platform; description: Table control_migrations of the control database: the layout steps applied to it, each once. A file that has the old table storage_migrations or tenants is the old single-file layout and is refused with a message to delete it.").

type $TblTenantMigrations :: TblTenantMigrations(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
derive $TblTenantMigrations :: [eq, cmp].
type $TblTenantMigrationsKey :: TblTenantMigrationsKey(version: u32).
derive $TblTenantMigrationsKey :: [eq, cmp].
note $TblTenantMigrations :: doc("record tbl-tenant-migrations (Tenant migrations (tenant file)); owner sqlite-adapter; key [version]; schemaVersion 1; scope platform; description: Table tenant_migrations of a tenant file: the layout steps applied to that file, each once.").

type $TblRuntimeMigrations :: TblRuntimeMigrations(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
derive $TblRuntimeMigrations :: [eq, cmp].
type $TblRuntimeMigrationsKey :: TblRuntimeMigrationsKey(version: u32).
derive $TblRuntimeMigrationsKey :: [eq, cmp].
note $TblRuntimeMigrations :: doc("record tbl-runtime-migrations (Runtime migrations (runtime database)); owner runtime; key [version]; schemaVersion 1; scope platform; description: Table runtime_migrations of a runtime database: the layout steps applied to the machine tables, each once.").

type $TblTenantHeader :: TblTenantHeader(id: adt(strata.types.TenantId, []), name: str, revision: u64, next_record: u64, event_seq: u64, schema: adt(strata.types.TenantSchema, []), members: adt(strata.types.Json, [])).
type $TblTenantHeaderKey :: TblTenantHeaderKey(id: adt(strata.types.TenantId, [])).
derive $TblTenantHeaderKey :: [eq, cmp].
note $TblTenantHeader :: doc("record tbl-tenant-header (Tenant header (tenant file)); owner sqlite-adapter; key [id]; schemaVersion 1; scope tenant-meta; description: Table tenant of a tenant file: its single row holds the tenant header, with the current tenant schema as data. The row exists once the tenant is created.; fields: members: description: Principal ids with their role sets.").

type $TblSchemaHistory :: TblSchemaHistory(version: u64, revision: u64, schema: adt(strata.types.TenantSchema, [])).
type $TblSchemaHistoryKey :: TblSchemaHistoryKey(version: u64).
derive $TblSchemaHistoryKey :: [eq, cmp].
note $TblSchemaHistory :: doc("record tbl-schema-history (Schema history (tenant file)); owner sqlite-adapter; key [version]; schemaVersion 1; scope tenant-meta; description: Table schema_history of a tenant file: every version of the tenant schema, with the revision that introduced it.; retention: Every version is kept in the schema history, without its teams and invitations, which name people (D-7726); a tenant migration removed them from the rows written before.").

type $TblRecords :: TblRecords(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64, data: adt(strata.types.Record, [])).
type $TblRecordsKey :: TblRecordsKey(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])).
derive $TblRecordsKey :: [eq, cmp].
note $TblRecords :: doc("record tbl-records (Records (tenant file)); owner sqlite-adapter; key [object, id]; schemaVersion 1; scope tenant-meta; description: Table records of a tenant file: every record of every tenant object type, generically. Which object types exist and what fields they have is tenant data (the tenant schema), never a table of its own.; retention: Until deleted by the tenant or removed by its retention rule (PRV-356), with every version (CMS-006). Every value of a declared personal field is stored sealed under the key of its subject (D-7720). Erasing a subject (the contract erase-subject) clears the fields the subject owns by a personal declaration, in batches of at most 100 records, rewrites their index rows in the same commit, and then destroys the subject key; a record past its retention is not deleted by it (WG-5116).; erasure {point=its deletion by the tenant, the end of its retention rule (PRV-356), or the deletion of the tenant file}; fields: data: description: The canonical JSON of the record; its fields are those the tenant schema gives its object type.").

type $TblRecordIndex :: TblRecordIndex(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: str, id: adt(strata.types.RecordId, []), kind: option(i64), ord: option(i64)).
derive $TblRecordIndex :: [eq, cmp].
type $TblRecordIndexKey :: TblRecordIndexKey(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: str, id: adt(strata.types.RecordId, [])).
derive $TblRecordIndexKey :: [eq, cmp].
note $TblRecordIndex :: doc("record tbl-record-index (Record index (tenant file)); owner sqlite-adapter; key [object, field, value, id]; schemaVersion 1; scope tenant-meta; description: Table record_index of a tenant file: one row per scalar field value and list element, so that uniqueness and reference lookups do not scan, with the order key of integers and times so that a planned named query reads a range of the index (KRN-2525). Tenant migration 16 added kind and ord and rebuilds the rows from the records. A sealed personal field has a row for each blind hash its token carries when it is searchable, without kind or ord, and none when it is not (D-7723, PRV-1588).; indexes: record_index_ord(object, field, kind, ord, id); record_index_ord_desc(object, field, kind, ord, id); fields: value: description: The canonical JSON of one scalar field value or list element, up to 240 bytes. | id: refersTo tbl-records; onDelete cascade | kind: description: The variant of a single value in the order of Value (0 null, 1 bool, 2 int, 3 str, 4 time, 5 ref); absent for a list element (KRN-2525). | ord: description: The number of an integer or a time value, its order key; absent for every other value (KRN-2525).").

type $TblEvents :: TblEvents(position: u64, seq: u64, revision: u64, data: adt(strata.types.DomainEvent, []), published: bool).
type $TblEventsKey :: TblEventsKey(position: u64).
derive $TblEventsKey :: [eq, cmp].
note $TblEvents :: doc("record tbl-events (Events and outbox (tenant file)); owner sqlite-adapter; key [position]; schemaVersion 1; scope platform; description: Table events of a tenant file: the event log, doubling as the tenant outbox through published, written in the same transaction as the state it describes.; retention: Until the tenant file is deleted, or a snapshot restore discards the events after it. Every value of a declared personal field in a record image is stored sealed under the key of its subject (D-7720), so the erasure of the subject, which destroys the key, makes it unreadable in every event and in the outbox without rewriting one; events written before the tenant was first sealed keep plain values (D-7724).; erasure {point=the destruction of the subject key, for each sealed personal value (D-350, D-7722); the deletion of the tenant file, or a snapshot restore that discards it, for the rest}; unique [[seq]]; fields: position: description: The outbox position in this tenant file, increasing in commit order and never reused. | data: personal").

type $TblJournal :: TblJournal(revision: u64, data: adt(strata.types.JournalEntry, [])).
type $TblJournalKey :: TblJournalKey(revision: u64).
derive $TblJournalKey :: [eq, cmp].
note $TblJournal :: doc("record tbl-journal (Journal (tenant file)); owner sqlite-adapter; key [revision]; schemaVersion 1; scope platform; description: Table journal of a tenant file: every accepted transition as decided, enough to run it again.; retention: Until the tenant file is deleted, or a snapshot restore discards the entries after it. The field values of create-record and update-record intents of declared personal fields are stored sealed, and the delta and events hashes are over the sealed form (D-7720, D-7721); the erasure of the subject destroys the key, and a replay reports the entries it can no longer decide as redacted (PRV-361). The inputs of invoke-operation, the address of create-invitation and the entries written before the tenant was first sealed keep plain values (WG-5245, D-7724).; erasure {point=the destruction of the subject key, for each sealed personal value (D-350, D-7722); the deletion of the tenant file, or a snapshot restore that discards it, for the rest}; fields: data: personal").

type $TblSnapshots :: TblSnapshots(id: u64, label: str, revision: u64, hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, []), data: adt(strata.types.TenantState, [])).
type $TblSnapshotsKey :: TblSnapshotsKey(id: u64).
derive $TblSnapshotsKey :: [eq, cmp].
note $TblSnapshots :: doc("record tbl-snapshots (Snapshots (tenant file)); owner sqlite-adapter; key [id]; schemaVersion 1; scope platform; description: Table snapshots of a tenant file: copies of the complete tenant state.; retention: Until the tenant file is deleted. Each snapshot holds the stored rows, so its declared personal fields are sealed and the destruction of a subject key makes them unreadable, also after a restore (D-7727). The members, teams and invitations of its time are kept plain, and a restore is to re-apply the later erasures (WG-5246).; erasure {point=the destruction of the subject key, for each sealed personal value (D-350); the deletion of the tenant file for the rest}; fields: data: personal").

type $TblSessions :: TblSessions(id: adt(strata.types.SessionId, []), token_hash: adt(strata.types.Hash, []), csrf_token: adt(strata.types.Secret, []), principal: adt(strata.types.PrincipalId, []), display_name: adt(strata.types.DisplayName, []), created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), revoked_at: option(adt(strata.types.Timestamp, []))).
type $TblSessionsKey :: TblSessionsKey(id: adt(strata.types.SessionId, [])).
derive $TblSessionsKey :: [eq, cmp].
note $TblSessions :: doc("record tbl-sessions (Sessions (tenant file)); owner sqlite-adapter; key [id]; schemaVersion 1; scope platform; description: Table sessions of a tenant file: server-side sessions of the tenant; only the hash of the token is stored.; retention: Until purged after it ends, or the tenant file is deleted. Erasing a subject (the contract erase-subject) ends the sessions of the person in the commit that removes their roles; the rows are purged a day after they end.; erasure {point=the purge after the session ends, or the deletion of the tenant file}; unique [[token-hash]]; indexes: sessions_principal(principal); fields: token-hash: classification credential | csrf-token: classification credential | principal: refersTo principal; onDelete restrict | display-name: personal").

type $TblAccounts :: TblAccounts(login: str, principal: adt(strata.types.PrincipalId, []), display_name: adt(strata.types.DisplayName, []), password_hash: adt(strata.types.Hash, [])).
derive $TblAccounts :: [eq, cmp].
type $TblAccountsKey :: TblAccountsKey(login: str).
derive $TblAccountsKey :: [eq, cmp].
note $TblAccounts :: doc("record tbl-accounts (Accounts (tenant file)); owner sqlite-adapter; key [login]; schemaVersion 1; scope platform; description: Table accounts of a tenant file: locally managed logins with their Argon2id password hash.; retention: Until the login is removed or the tenant file is deleted. Erasing a subject (the contract erase-subject) removes the logins of the person through Store::remove_principal.; erasure {point=the removal of the login, or the deletion of the tenant file}; fields: login: personal | principal: refersTo principal; onDelete restrict | display-name: personal | password-hash: classification credential").

type $RecLedgerUnit :: RecLedgerUnit(unit: adt(strata.types.LedgerUnit, []), description: str, declared_at: adt(strata.types.Timestamp, []), expiry: option(adt(strata.types.LedgerExpiry, []))).
derive $RecLedgerUnit :: [eq, cmp].
type $RecLedgerUnitKey :: RecLedgerUnitKey(unit: adt(strata.types.LedgerUnit, [])).
derive $RecLedgerUnitKey :: [eq, cmp].
note $RecLedgerUnit :: doc("record rec-ledger-unit (Ledger unit); owner runtime; key [unit]; schemaVersion 1; scope platform; description: A unit the tenant has declared as metadata, such as points or stamps.; retention: Kept for the life of the tenant. A unit that has an account is never removed, so that the entries of its accounts keep a unit to be read in (LDG-002).; fields: expiry: description: How the credits of the unit expire, when they do (D-6553).").

type $RecLedgerPool :: RecLedgerPool(pool: adt(strata.types.LedgerPoolName, []), description: str, declared_at: adt(strata.types.Timestamp, [])).
derive $RecLedgerPool :: [eq, cmp].
type $RecLedgerPoolKey :: RecLedgerPoolKey(pool: adt(strata.types.LedgerPoolName, [])).
derive $RecLedgerPoolKey :: [eq, cmp].
note $RecLedgerPool :: doc("record rec-ledger-pool (Ledger pool); owner runtime; key [pool]; schemaVersion 1; scope platform; description: A named tenant-level owner of accounts, such as a promotion budget.; retention: Kept for the life of the tenant. A pool that has an account is never removed.").

type $RecLedgerAccount :: RecLedgerAccount(account_id: adt(strata.types.LedgerAccountId, []), owner_principal: option(adt(strata.types.PrincipalId, [])), owner_pool: option(adt(strata.types.LedgerPoolName, [])), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), opened_at: adt(strata.types.Timestamp, [])).
derive $RecLedgerAccount :: [eq, cmp].
type $RecLedgerAccountKey :: RecLedgerAccountKey(account_id: adt(strata.types.LedgerAccountId, [])).
derive $RecLedgerAccountKey :: [eq, cmp].
note $RecLedgerAccount :: doc("record rec-ledger-account (Ledger account); owner runtime; key [account-id]; schemaVersion 1; scope platform; description: An owner and a unit. Exactly one of owner-principal and owner-pool is set until the principal is erased.; retention: Kept for the life of the tenant. The principal of an account is cleared when the principal is erased and the account stays with its entries (LDG-027).; erasure {point=the erasure of the principal that owns the account clears the principal from the account; the account and its entries stay (LDG-027)}; unique [[owner-principal, owner-pool, unit, scope]]; fields: owner-principal: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}; description: The principal that owns the account; absent for a pool, and cleared when the principal is erased (LDG-027). | owner-pool: refersTo rec-ledger-pool; onDelete restrict; description: The pool that owns the account; absent for a principal. | unit: refersTo rec-ledger-unit; onDelete restrict | scope: description: Chosen by the poster, empty by default (D-6551).").

type $RecLedgerEntry :: RecLedgerEntry(account_id: adt(strata.types.LedgerAccountId, []), sequence: u64, amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, caused_by: option(adt(strata.types.PrincipalId, [])), at: adt(strata.types.Timestamp, []), corrects: option(u64), revision: u64).
derive $RecLedgerEntry :: [eq, cmp].
type $RecLedgerEntryKey :: RecLedgerEntryKey(account_id: adt(strata.types.LedgerAccountId, []), sequence: u64).
derive $RecLedgerEntryKey :: [eq, cmp].
note $RecLedgerEntry :: doc("record rec-ledger-entry (Ledger entry); owner runtime; key [account-id, sequence]; schemaVersion 1; scope platform; description: One entry of the journal of an account. Append-only.; retention: Kept for the life of the tenant. An entry is never changed or removed (LDG-022); the erasure of a principal clears that principal from it and keeps the rest (LDG-027, LDG-028).; erasure {point=the erasure of the principal that caused the entry clears caused-by; the amount, key, reason, number and time stay (LDG-027)}; unique [[account-id, idempotency-key]]; indexes: by-key(account-id, idempotency-key); fields: account-id: refersTo rec-ledger-account; onDelete restrict | sequence: description: The number of the entry in its account: 1, 2, 3, with no gap, in commit order (LDG-019). | amount: constraints {max=9007199254740991, min=-9007199254740991} | idempotency-key: constraints {maxLength=128} | reason: constraints {maxLength=256}; description: A short reason the poster names; free text of a person does not belong in it. | caused-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}; description: The principal that caused the posting; absent only after that principal was erased (LDG-027). | at: description: The time given to the decision as an input (D-5010). | corrects: description: The number of the entry of the same account that this entry corrects (LDG-023). | revision: description: The tenant revision of the commit that recorded the entry.").

type $RecLedgerBalance :: RecLedgerBalance(account_id: adt(strata.types.LedgerAccountId, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64, period_start: option(adt(strata.types.Timestamp, [])), period_credits: option(u64), revision: u64, unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), buckets: option(array(adt(strata.types.LedgerBucket, [])))).
derive $RecLedgerBalance :: [eq, cmp].
type $RecLedgerBalanceKey :: RecLedgerBalanceKey(account_id: adt(strata.types.LedgerAccountId, [])).
derive $RecLedgerBalanceKey :: [eq, cmp].
note $RecLedgerBalance :: doc("record rec-ledger-balance (Ledger balance); owner runtime; key [account-id]; schemaVersion 1; scope platform; description: The sum of the entries of an account, kept so that a decision loads one record and not the whole journal (K-100).; retention: Derived from the entries of its account and rebuilt from them, so it is kept as long as the account is. Only the commit of a posting writes it, in the commit that records the entry; no contract sets it (LDG-021).; indexes: ledger_balance_rank(unit, scope, balance); fields: account-id: refersTo rec-ledger-account; onDelete cascade | balance: constraints {max=9007199254740991, min=-9007199254740991} | period-start: description: The start of the period whose credits period-credits counts. | period-credits: description: The credits posted in the period that starts at period-start. | unit: description: The unit of the account, kept for the ranked listing (LDG-1543). | scope: description: The scope of the account, kept for the ranked listing. | buckets: description: For a unit with an expiry, the remaining credit of each period, oldest first, at most thirty-six (D-6553).").

type $RecLedgerLimit :: RecLedgerLimit(limit_id: str, unit: adt(strata.types.LedgerUnit, []), account_id: option(adt(strata.types.LedgerAccountId, [])), floor: option(adt(strata.types.LedgerAmount, [])), cap: option(adt(strata.types.LedgerAmount, [])), period_cap: option(u64), period: option(adt(strata.types.LedgerPeriod, [])), set_at: adt(strata.types.Timestamp, [])).
derive $RecLedgerLimit :: [eq, cmp].
type $RecLedgerLimitKey :: RecLedgerLimitKey(limit_id: str).
derive $RecLedgerLimitKey :: [eq, cmp].
note $RecLedgerLimit :: doc("record rec-ledger-limit (Ledger limit); owner runtime; key [limit-id]; schemaVersion 1; scope platform; description: The floor, the cap and the cap per period a tenant declares for a unit or for one account of it.; retention: Kept for the life of the tenant; a new declaration replaces the previous one for the postings after it and rewrites no entry (LDG-016).; unique [[unit, account-id]]; fields: limit-id: constraints {maxLength=160}; description: The unit, and the account when the limit is the limit of one account. | unit: refersTo rec-ledger-unit; onDelete restrict | account-id: refersTo rec-ledger-account; onDelete restrict; description: Set when the limit is that of one account and not of the whole unit. | period: description: Required when period-cap is set.").

type $RecSegment :: RecSegment(segment_id: adt(strata.types.SegmentId, []), name: str, subject_type: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expression, []), version: u64, time_dependent: bool, refresh_seconds: option(u32), defined_by: option(adt(strata.types.PrincipalId, [])), principal_field: adt(strata.types.FieldId, []), visible_to_members: bool, indexable: bool, member_count: u64, refresh_skipped_at: option(adt(strata.types.Timestamp, [])), schema_version: adt(strata.types.SchemaVersion, [])).
derive $RecSegment :: [eq, cmp].
type $RecSegmentKey :: RecSegmentKey(segment_id: adt(strata.types.SegmentId, [])).
derive $RecSegmentKey :: [eq, cmp].
note $RecSegment :: doc("record rec-segment (Segment); owner runtime; key [segment-id]; schemaVersion 1; scope tenant-meta; retention: Until removed by the tenant; every version is kept in the schema history.; unique [[name]]; fields: defined-by: refersTo principal; onDelete set-null | principal-field: description: The required unique string field of the subject type that holds the principal of the person (SEG-1548). | visible-to-members: description: Whether list-my-segments shows the segment to its members (SEG-1540). | indexable: description: Whether the time-dependent predicate is refreshed through wake records (SEG-1545). | member-count: description: The number of memberships, kept by the commits that change them (SEG-1541). | refresh-skipped-at: description: The time of the last refresh skipped for want of job quota (SEG-1544). | schema-version: description: The schema version the definition was checked against (SEG-001).").

type $RecSegmentMembership :: RecSegmentMembership(segment_id: adt(strata.types.SegmentId, []), principal_id: adt(strata.types.PrincipalId, []), version: u64, since: adt(strata.types.Timestamp, [])).
derive $RecSegmentMembership :: [eq, cmp].
type $RecSegmentMembershipKey :: RecSegmentMembershipKey(segment_id: adt(strata.types.SegmentId, []), principal_id: adt(strata.types.PrincipalId, [])).
derive $RecSegmentMembershipKey :: [eq, cmp].
note $RecSegmentMembership :: doc("record rec-segment-membership (Segment membership); owner runtime; key [segment-id, principal-id]; schemaVersion 1; scope platform; retention: While the person is a member: removed when the person exits, when the segment is removed and when the person is erased.; erasure {point=the transaction that records the erasure of the principal (SEG-036)}; fields: segment-id: refersTo rec-segment; onDelete cascade | principal-id: refersTo principal; onDelete cascade; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecSegmentBatch :: RecSegmentBatch(segment_id: adt(strata.types.SegmentId, []), scope: str, version: u64, cursor: option(adt(strata.types.RecordId, [])), reason: adt(strata.types.SegmentReason, []), hop: u64, at: adt(strata.types.Timestamp, [])).
derive $RecSegmentBatch :: [eq, cmp].
type $RecSegmentBatchKey :: RecSegmentBatchKey(segment_id: adt(strata.types.SegmentId, []), scope: str).
derive $RecSegmentBatchKey :: [eq, cmp].
note $RecSegmentBatch :: doc("record rec-segment-batch (Segment batch); owner automation-worker; key [segment-id, scope]; schemaVersion 1; scope platform; retention: Until the batches of the version end or a newer version supersedes it.; fields: segment-id: refersTo rec-segment; onDelete cascade | scope: description: all, ref:<field>:<record> or due: which persons the continuation evaluates (d-7282). | hop: description: The hop count of the change that caused it (SEG-031).").

type $RecSettingDefinition :: RecSettingDefinition(setting_id: adt(strata.types.SettingId, []), label: str, type: adt(strata.types.SettingType, []), default: adt(strata.types.Value, []), levels: array(adt(strata.types.SettingLevel, [])), locked_by: option(adt(strata.types.SettingLevel, [])), release_id: adt(strata.types.ReleaseId, [])).
derive $RecSettingDefinition :: [eq, cmp].
type $RecSettingDefinitionKey :: RecSettingDefinitionKey(setting_id: adt(strata.types.SettingId, [])).
derive $RecSettingDefinitionKey :: [eq, cmp].
note $RecSettingDefinition :: doc("record rec-setting-definition (setting definition); owner release-controller; key [setting-id]; schemaVersion 1; scope platform; retention: Until the release that defined it is removed from the release records (SET-005, D-5047).").

type $RecSettingPlatformValue :: RecSettingPlatformValue(setting_id: adt(strata.types.SettingId, []), value: adt(strata.types.Value, []), revision: u64, set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, [])).
derive $RecSettingPlatformValue :: [eq, cmp].
type $RecSettingPlatformValueKey :: RecSettingPlatformValueKey(setting_id: adt(strata.types.SettingId, [])).
derive $RecSettingPlatformValueKey :: [eq, cmp].
note $RecSettingPlatformValue :: doc("record rec-setting-platform-value (platform setting value); owner control-plane; key [setting-id]; schemaVersion 1; scope platform; retention: Until the platform override is removed; the revision stays with the definition (SET-030, SET-051).; fields: set-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecSettingOverride :: RecSettingOverride(tenant_id: adt(strata.types.TenantId, []), setting_id: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: adt(strata.types.Text, []), value: adt(strata.types.Value, []), revision: u64, set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, [])).
derive $RecSettingOverride :: [eq, cmp].
type $RecSettingOverrideKey :: RecSettingOverrideKey(tenant_id: adt(strata.types.TenantId, []), setting_id: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: adt(strata.types.Text, [])).
derive $RecSettingOverrideKey :: [eq, cmp].
note $RecSettingOverride :: doc("record rec-setting-override (setting override); owner runtime; key [tenant-id, setting-id, level, subject]; schemaVersion 1; scope platform; retention: Until the override is removed, with the team or the person it belongs to at the latest, and with the tenant (SET-022, SET-034).; erasure {point=the removal of the override, the deletion of its team, or the erasure of the person it belongs to (PRV-353)}; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | value: personal | set-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecSettingRevision :: RecSettingRevision(tenant_id: adt(strata.types.TenantId, []), setting_id: adt(strata.types.SettingId, []), revision: u64).
derive $RecSettingRevision :: [eq, cmp].
type $RecSettingRevisionKey :: RecSettingRevisionKey(tenant_id: adt(strata.types.TenantId, []), setting_id: adt(strata.types.SettingId, [])).
derive $RecSettingRevisionKey :: [eq, cmp].
note $RecSettingRevision :: doc("record rec-setting-revision (setting revision); owner runtime; key [tenant-id, setting-id]; schemaVersion 1; scope platform; retention: Until the setting is removed from the tenant schema and no override of it remains (SET-051).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecSettingChange :: RecSettingChange(seq: u64, setting_id: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: adt(strata.types.Text, []), previous: option(adt(strata.types.Value, [])), new: option(adt(strata.types.Value, [])), correlation: adt(strata.types.CorrelationId, [])).
derive $RecSettingChange :: [eq, cmp].
type $RecSettingChangeKey :: RecSettingChangeKey(seq: u64).
derive $RecSettingChangeKey :: [eq, cmp].
note $RecSettingChange :: doc("record rec-setting-change (setting change); owner audit-log; key [seq]; schemaVersion 1; scope platform; retention: Under the audit retention of the tenant policy, which the platform defaults to one year (SET-042, OPS-329). Personal values are sealed (PRV-358).; erasure {point=sealed with the other personal fields of the audit chain (PRV-358), and removed at the end of the audit retention}; fields: seq: refersTo rec-audit-entry; onDelete restrict | previous: personal | new: personal").

type $TblLoginThrottle :: TblLoginThrottle(key: str, failures: u64, window_start: adt(strata.types.Timestamp, []), locked_until: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, [])).
derive $TblLoginThrottle :: [eq, cmp].
type $TblLoginThrottleKey :: TblLoginThrottleKey(key: str).
derive $TblLoginThrottleKey :: [eq, cmp].
note $TblLoginThrottle :: doc("record tbl-login-throttle (Sign-in throttle counters (tenant file)); owner sqlite-adapter; key [key]; schemaVersion 1; scope platform; description: Table login_throttle of a tenant file: counters of failed sign-ins per account, per source address and per realm, with the time until which each is locked (IDN-008).; retention: Until the window runs out: the sweep every ten minutes removes rows whose expires-at has passed, and a successful sign-in clears its own row.; erasure {point=the sweep after expires-at, the clearing by a successful sign-in, or the deletion of the tenant file}; indexes: login_throttle_expiry(expires-at); fields: key: description: account:<method>:<hash of the login>, source:<method>:<source address> or realm:<method>.; personal").

type $TblAuditAnchors :: TblAuditAnchors(tenant: adt(strata.types.TenantId, []), seq: u64, chain: str, at: adt(strata.types.Timestamp, [])).
derive $TblAuditAnchors :: [eq, cmp].
type $TblAuditAnchorsKey :: TblAuditAnchorsKey(tenant: adt(strata.types.TenantId, [])).
derive $TblAuditAnchorsKey :: [eq, cmp].
note $TblAuditAnchors :: doc("record tbl-audit-anchors (Audit chain anchors (control database)); owner sqlite-adapter; key [tenant]; schemaVersion 1; scope platform; description: Table audit_anchors of the control database: for each tenant, the newest chained audit line's number and chain value at the last anchor, kept outside the tenant's file so a rewrite of the file cannot rewrite it (OBS-3129, D-8423).; retention: As long as the tenant exists: the anchor only moves forward, and the deletion of the tenant removes its row.; erasure {point=the deletion of the tenant}").

type $TblPasskeys :: TblPasskeys(id: str, principal: adt(strata.types.PrincipalId, []), rp_id: str, label: str, credential: str, created_at: adt(strata.types.Timestamp, []), last_used_at: option(adt(strata.types.Timestamp, []))).
derive $TblPasskeys :: [eq, cmp].
type $TblPasskeysKey :: TblPasskeysKey(id: str).
derive $TblPasskeysKey :: [eq, cmp].
note $TblPasskeys :: doc("record tbl-passkeys (Passkeys (tenant file)); owner sqlite-adapter; key [id]; schemaVersion 1; scope platform; description: Table passkeys of a tenant file: the public credentials registered by a person (IDN-007).; retention: Until the person removes the passkey, the account of the person is removed, or the tenant file is deleted. Removing or deprovisioning the account removes them in the same operation (the SCIM delete and Store::remove_principal); a deactivated account keeps them, and no sign-in method accepts them for it. Erasing a subject (the contract erase-subject) removes them through Store::remove_principal, in the same erasure as the records of the subject.; erasure {point=the removal of the passkey by its owner, the removal of the account, or the deletion of the tenant file}; indexes: passkeys_principal(principal, created-at); fields: principal: refersTo principal; onDelete restrict | label: description: The name the person gave the passkey.; personal | credential: description: The credential record: public key and signature counter, no private key.; classification internal").

type $TblPasskeyChallenges :: TblPasskeyChallenges(id_hash: adt(strata.types.Hash, []), ceremony: str, session: option(adt(strata.types.SessionId, [])), principal: option(adt(strata.types.PrincipalId, [])), origin: str, state: str, expires_at: adt(strata.types.Timestamp, [])).
derive $TblPasskeyChallenges :: [eq, cmp].
type $TblPasskeyChallengesKey :: TblPasskeyChallengesKey(id_hash: adt(strata.types.Hash, [])).
derive $TblPasskeyChallengesKey :: [eq, cmp].
note $TblPasskeyChallenges :: doc("record tbl-passkey-challenges (Passkey challenges (tenant file)); owner sqlite-adapter; key [id-hash]; schemaVersion 1; scope platform; description: Table passkey_challenges of a tenant file: the pending registration and sign-in ceremonies of passkeys; only the hash of the challenge identifier is stored.; retention: Until the challenge is used, which deletes it, the account it was issued to is removed, or expires-at passes and the sweep every ten minutes removes it.; erasure {point=the use of the challenge, the removal of the account, the sweep after expires-at, or the deletion of the tenant file}; indexes: passkey_challenges_expiry(expires-at); fields: id-hash: classification credential | principal: refersTo principal; onDelete set-null | state: classification internal").

type $TblSignInLinks :: TblSignInLinks(id_hash: adt(strata.types.Hash, []), principal: adt(strata.types.PrincipalId, []), token_hash: adt(strata.types.Hash, []), binding_hash: adt(strata.types.Hash, []), origin: str, expires_at: adt(strata.types.Timestamp, [])).
derive $TblSignInLinks :: [eq, cmp].
type $TblSignInLinksKey :: TblSignInLinksKey(id_hash: adt(strata.types.Hash, [])).
derive $TblSignInLinksKey :: [eq, cmp].
note $TblSignInLinks :: doc("record tbl-sign-in-links (Emailed sign-in links (tenant file)); owner sqlite-adapter; key [id-hash]; schemaVersion 1; scope platform; description: Table sign_in_links of a tenant file: the emailed sign-in links that have been issued and not used; only hashes of the link and of its browser binding are stored (IDN-003 to IDN-005).; retention: Until the link is used, which deletes it, the account it was sent for is removed, or expires-at passes and the sweep every ten minutes removes it.; erasure {point=the use of the link, the removal of the account, the sweep after expires-at, or the deletion of the tenant file}; indexes: sign_in_links_expiry(expires-at); fields: id-hash: classification credential | principal: refersTo principal; onDelete restrict | token-hash: classification credential | binding-hash: classification credential").

type $TblOidcFlows :: TblOidcFlows(id_hash: adt(strata.types.Hash, []), provider: str, nonce: adt(strata.types.Secret, []), verifier: adt(strata.types.Secret, []), binding_hash: adt(strata.types.Hash, []), origin: str, principal: option(adt(strata.types.PrincipalId, [])), expires_at: adt(strata.types.Timestamp, [])).
type $TblOidcFlowsKey :: TblOidcFlowsKey(id_hash: adt(strata.types.Hash, [])).
derive $TblOidcFlowsKey :: [eq, cmp].
note $TblOidcFlows :: doc("record tbl-oidc-flows (OpenID Connect sign-in flows (tenant file)); owner sqlite-adapter; key [id-hash]; schemaVersion 1; scope platform; description: Table oidc_flows of a tenant file: sign-ins started at an OpenID Connect provider and not yet completed, with the nonce and the PKCE verifier.; retention: Until the callback uses the flow, which deletes it, or expires-at passes and the sweep every ten minutes removes it.; erasure {point=the use of the flow, the sweep after expires-at, or the deletion of the tenant file}; indexes: oidc_flows_expiry(expires-at); fields: id-hash: classification credential | nonce: classification credential | verifier: classification credential | binding-hash: classification credential | principal: refersTo principal; onDelete set-null").

type $TblFederatedIdentities :: TblFederatedIdentities(provider: str, subject: adt(strata.types.ExternalSubject, []), principal: adt(strata.types.PrincipalId, []), created_at: adt(strata.types.Timestamp, [])).
derive $TblFederatedIdentities :: [eq, cmp].
type $TblFederatedIdentitiesKey :: TblFederatedIdentitiesKey(provider: str, subject: adt(strata.types.ExternalSubject, [])).
derive $TblFederatedIdentitiesKey :: [eq, cmp].
note $TblFederatedIdentities :: doc("record tbl-federated-identities (Federated identities (tenant file)); owner sqlite-adapter; key [provider, subject]; schemaVersion 1; scope platform; description: Table federated_identities of a tenant file: which person an identity at an external provider is (FED-011).; retention: Until the account of the person is removed or the tenant file is deleted. Removing the account, through the SCIM delete or any other removal of every login of a person, removes the rows of that person in the same operation (Store::remove_principal); a deactivated account keeps them, and no sign-in method accepts them for it. Erasing a subject (the contract erase-subject) removes them through Store::remove_principal, in the same erasure as the records of the subject.; erasure {point=the removal of the account, or the deletion of the tenant file}; indexes: federated_identities_principal(principal); fields: subject: personal | principal: refersTo principal; onDelete restrict").

type $TblTotpFactors :: TblTotpFactors(principal: adt(strata.types.PrincipalId, []), secret: adt(strata.types.WrappedSecret, []), confirmed: bool, last_step: u64, created_at: adt(strata.types.Timestamp, [])).
type $TblTotpFactorsKey :: TblTotpFactorsKey(principal: adt(strata.types.PrincipalId, [])).
derive $TblTotpFactorsKey :: [eq, cmp].
note $TblTotpFactors :: doc("record tbl-totp-factors (Time-based one-time password factors (tenant file)); owner sqlite-adapter; key [principal]; schemaVersion 1; scope platform; description: Table totp_factors of a tenant file: the secret of a person's authenticator application, sealed with AES-256-GCM (IDN-018).; retention: Until the person removes the factor, the account of the person is removed, or the tenant file is deleted. Removing or deprovisioning the account removes it in the same operation (the SCIM delete and Store::remove_principal); a deactivated account keeps them, and no sign-in method accepts them for it. Erasing a subject (the contract erase-subject) removes them through Store::remove_principal, in the same erasure as the records of the subject.; erasure {point=the removal of the factor by its owner, the removal of the account, or the deletion of the tenant file}; fields: principal: refersTo principal; onDelete restrict | secret: classification credential | last-step: description: The latest time step accepted; a code of that step or an earlier one is refused.").

type $TblRecoveryCodes :: TblRecoveryCodes(principal: adt(strata.types.PrincipalId, []), code_hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, [])).
derive $TblRecoveryCodes :: [eq, cmp].
type $TblRecoveryCodesKey :: TblRecoveryCodesKey(principal: adt(strata.types.PrincipalId, []), code_hash: adt(strata.types.Hash, [])).
derive $TblRecoveryCodesKey :: [eq, cmp].
note $TblRecoveryCodes :: doc("record tbl-recovery-codes (Recovery codes (tenant file)); owner sqlite-adapter; key [principal, code-hash]; schemaVersion 1; scope platform; description: Table recovery_codes of a tenant file: the hashes of the single-use recovery codes of a person (IDN-018).; retention: Until the code is spent, a new set replaces the set, the person removes their second factor, or the account of the person is removed; otherwise until the tenant file is deleted. Removing or deprovisioning the account removes them in the same operation (the SCIM delete and Store::remove_principal); a deactivated account keeps them, and no sign-in method accepts them for it. Erasing a subject (the contract erase-subject) removes them through Store::remove_principal, in the same erasure as the records of the subject.; erasure {point=the spending of the code, its replacement or removal with the factor, the removal of the account, or the deletion of the tenant file}; fields: principal: refersTo principal; onDelete restrict | code-hash: classification credential").

type $TblPendingSignIns :: TblPendingSignIns(id_hash: adt(strata.types.Hash, []), principal: adt(strata.types.PrincipalId, []), method: str, factors: u64, attempts: u64, expires_at: adt(strata.types.Timestamp, [])).
derive $TblPendingSignIns :: [eq, cmp].
type $TblPendingSignInsKey :: TblPendingSignInsKey(id_hash: adt(strata.types.Hash, [])).
derive $TblPendingSignInsKey :: [eq, cmp].
note $TblPendingSignIns :: doc("record tbl-pending-sign-ins (Pending sign-ins (tenant file)); owner sqlite-adapter; key [id-hash]; schemaVersion 1; scope platform; description: Table pending_sign_ins of a tenant file: sign-ins that proved a first factor and wait for a second (IDN-018, IDN-267).; retention: Until the second factor completes or ends the sign-in, which deletes the row, the account is removed, or expires-at passes and the sweep every ten minutes removes it.; erasure {point=the completion of the sign-in, the removal of the account, the sweep after expires-at, or the deletion of the tenant file}; indexes: pending_sign_ins_expiry(expires-at); fields: id-hash: classification credential | principal: refersTo principal; onDelete restrict").

type $TblRecoveryRequests :: TblRecoveryRequests(id_hash: adt(strata.types.Hash, []), principal: adt(strata.types.PrincipalId, []), login: str, token_hash: adt(strata.types.Hash, []), cancel_hash: adt(strata.types.Hash, []), requested_at: adt(strata.types.Timestamp, []), completes_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, [])).
derive $TblRecoveryRequests :: [eq, cmp].
type $TblRecoveryRequestsKey :: TblRecoveryRequestsKey(id_hash: adt(strata.types.Hash, [])).
derive $TblRecoveryRequestsKey :: [eq, cmp].
note $TblRecoveryRequests :: doc("record tbl-recovery-requests (Recovery requests (tenant file)); owner sqlite-adapter; key [id-hash]; schemaVersion 1; scope platform; description: Table recovery_requests of a tenant file: account recoveries that wait out their delay (IDN-020, IDN-265).; retention: Until the recovery completes or is cancelled, a newer request for the same person replaces it, the account is removed, or expires-at passes and the sweep every ten minutes removes it.; erasure {point=the completion, the cancellation or the replacement of the request, the removal of the account, the sweep after expires-at, or the deletion of the tenant file}; indexes: recovery_requests_principal(principal); recovery_requests_expiry(expires-at); fields: id-hash: classification credential | principal: refersTo principal; onDelete restrict | login: personal | token-hash: classification credential | cancel-hash: classification credential").

type $TblSamlRequests :: TblSamlRequests(id_hash: adt(strata.types.Hash, []), provider: str, request_id: str, binding_hash: adt(strata.types.Hash, []), origin: str, principal: option(adt(strata.types.PrincipalId, [])), expires_at: adt(strata.types.Timestamp, [])).
derive $TblSamlRequests :: [eq, cmp].
type $TblSamlRequestsKey :: TblSamlRequestsKey(id_hash: adt(strata.types.Hash, [])).
derive $TblSamlRequestsKey :: [eq, cmp].
note $TblSamlRequests :: doc("record tbl-saml-requests (SAML sign-in requests (tenant file)); owner sqlite-adapter; key [id-hash]; schemaVersion 1; scope platform; description: Table saml_requests of a tenant file: authentication requests sent to a SAML provider and not yet answered (FED-005).; retention: Until the response answers the request, which deletes it, or expires-at passes and the sweep every ten minutes removes it.; erasure {point=the answer to the request, the sweep after expires-at, or the deletion of the tenant file}; indexes: saml_requests_expiry(expires-at); fields: id-hash: classification credential | binding-hash: classification credential | principal: refersTo principal; onDelete set-null").

type $TblSamlAssertions :: TblSamlAssertions(provider: str, id_hash: adt(strata.types.Hash, []), expires_at: adt(strata.types.Timestamp, [])).
derive $TblSamlAssertions :: [eq, cmp].
type $TblSamlAssertionsKey :: TblSamlAssertionsKey(provider: str, id_hash: adt(strata.types.Hash, [])).
derive $TblSamlAssertionsKey :: [eq, cmp].
note $TblSamlAssertions :: doc("record tbl-saml-assertions (Accepted SAML assertions (tenant file)); owner sqlite-adapter; key [provider, id-hash]; schemaVersion 1; scope platform; description: Table saml_assertions of a tenant file: the hashes of assertions already accepted, so that one assertion signs in once (FED-252).; retention: Until the assertion could no longer be valid: the sweep every ten minutes removes rows whose expires-at has passed, or the tenant file is deleted.; erasure {point=the sweep after expires-at, or the deletion of the tenant file}; indexes: saml_assertions_expiry(expires-at); fields: id-hash: classification credential").

type $TblIdentityDocs :: TblIdentityDocs(kind: str, key: str, value: str).
derive $TblIdentityDocs :: [eq, cmp].
type $TblIdentityDocsKey :: TblIdentityDocsKey(kind: str, key: str).
derive $TblIdentityDocsKey :: [eq, cmp].
note $TblIdentityDocs :: doc("record tbl-identity-docs (Identity service documents (tenant file)); owner sqlite-adapter; key [kind, key]; schemaVersion 1; scope platform; description: Table identity_docs of a tenant file: the identity service's keyed documents (TOK-001 to TOK-009, FED-014).; retention: Until the code that owns the kind removes it: SCIM user documents, group mappings, memberships and provisioning tokens are removed by the SCIM operations that retire them; signing keys, clients and grants stay until the tenant file is deleted. Not otherwise specified. Erasing a subject (the contract erase-subject) removes the SCIM user document, the deactivation flag and the place in each provisioned group of the person, and revokes the delegations to agents of the person and clears their purpose. The receipts of erasures are kept here under the kind erasure-receipt, as the receipt of each erasure (PRV-353), until the tenant file is deleted. The tenant key (kind tenant-key) and the subject keys (kinds subject-key and subject-key-of) are kept here wrapped (D-7722): a subject key is destroyed by the erasure of its subject, which removes its wrapped key and its principal and keeps its id and the time. It also holds the restrictions (kind restriction, removed when lifted or with the erasure of the principal), the legal holds (kind legal-hold, kept after release), and the export requests, their parts while the export is built and their results (kinds subject-export-request, subject-export-part and subject-export), removed when the export expires seven days after the request (PRV-2741).; erasure {point=the removal of the document by its owning operation, or the deletion of the tenant file}; fields: kind: description: signing-key, client, grant, provisioning token, SCIM user, group role, group members or disabled. | value: description: The document as JSON text; a SCIM user document holds the person's attributes, a signing key its private key.; personal").

type $RecAuditAnchor :: RecAuditAnchor(tenant_id: adt(strata.types.TenantId, []), head_seq: u64, head_hash: adt(strata.types.Hash, []), anchored_at: adt(strata.types.Timestamp, [])).
derive $RecAuditAnchor :: [eq, cmp].
type $RecAuditAnchorKey :: RecAuditAnchorKey(tenant_id: adt(strata.types.TenantId, []), head_seq: u64).
derive $RecAuditAnchorKey :: [eq, cmp].
note $RecAuditAnchor :: doc("record rec-audit-anchor (Audit anchor); owner platform-audit-store; key [tenant-id, head-seq]; schemaVersion 1; scope platform; retention: Seven years (D-707), and not removed with the tenant. It holds a sequence number and a hash and no tenant content (D-6208).; fields: tenant-id: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}").

type $RecDeletionRequest :: RecDeletionRequest(tenant_id: adt(strata.types.TenantId, []), requested_by: adt(strata.types.PrincipalId, []), requested_at: adt(strata.types.Timestamp, []), executes_at: adt(strata.types.Timestamp, []), cancelled_at: option(adt(strata.types.Timestamp, []))).
derive $RecDeletionRequest :: [eq, cmp].
type $RecDeletionRequestKey :: RecDeletionRequestKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecDeletionRequestKey :: [eq, cmp].
note $RecDeletionRequest :: doc("record rec-deletion-request (Tenant deletion request); owner control-plane; key [tenant-id]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011), with the certificate of PRV-354 (D-6207).; fields: tenant-id: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | requested-by: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecMessageSend :: RecMessageSend(send_id: adt(strata.types.SendId, []), idempotency_key: str, request_hash: adt(strata.types.Hash, []), channel: adt(strata.types.SendChannel, []), category: adt(strata.types.MessageCategoryId, []), allowance_class: adt(strata.types.AllowanceClass, []), reference: option(adt(strata.types.SendReference, [])), state: adt(strata.types.SendState, []), batches: u32, cursor: option(adt(strata.types.Text, [])), sent: u32, held: u32, suppressed: u32, failed: u32, created_at: adt(strata.types.Timestamp, [])).
derive $RecMessageSend :: [eq, cmp].
type $RecMessageSendKey :: RecMessageSendKey(send_id: adt(strata.types.SendId, [])).
derive $RecMessageSendKey :: [eq, cmp].
note $RecMessageSend :: doc("record rec-message-send (Message send); owner notification-service; key [send-id]; schemaVersion 1; scope platform; retention: Thirty days after the send is complete. The idempotency key is matched for seven days after created-at only (EML-1560).").

type $RecMessageCategory :: RecMessageCategory(category_id: adt(strata.types.MessageCategoryId, []), purpose: adt(strata.types.MessageCategoryPurpose, []), name: adt(strata.types.Text, [])).
derive $RecMessageCategory :: [eq, cmp].
type $RecMessageCategoryKey :: RecMessageCategoryKey(category_id: adt(strata.types.MessageCategoryId, [])).
derive $RecMessageCategoryKey :: [eq, cmp].
note $RecMessageCategory :: doc("record rec-message-category (Message category); owner mail-dispatcher; key [category-id]; schemaVersion 1; scope platform; description: Kept by the mail dispatcher as documents of kind mail-category in the tenant's small-document table (crates/backend/src/dispatch/store.rs); a table of its own is WG-5217.; retention: Every version is kept in the schema history.").

type $RecNoticeTemplate :: RecNoticeTemplate(template_id: adt(strata.types.TemplateId, []), title: adt(strata.types.Text, []), blocks: adt(strata.types.StructuredBlocks, [])).
derive $RecNoticeTemplate :: [eq, cmp].
type $RecNoticeTemplateKey :: RecNoticeTemplateKey(template_id: adt(strata.types.TemplateId, [])).
derive $RecNoticeTemplateKey :: [eq, cmp].
note $RecNoticeTemplate :: doc("record rec-notice-template (Notice template); owner notification-service; key [template-id]; schemaVersion 1; scope platform; retention: Every version is kept in the schema history.").

type $RecNotificationPreference :: RecNotificationPreference(preference_id: adt(strata.types.Identifier, []), person: adt(strata.types.PrincipalId, []), category: adt(strata.types.MessageCategoryId, []), channel: adt(strata.types.NotificationChannel, []), mode: adt(strata.types.NotificationMode, []), period: option(adt(strata.types.DigestPeriod, []))).
derive $RecNotificationPreference :: [eq, cmp].
type $RecNotificationPreferenceKey :: RecNotificationPreferenceKey(preference_id: adt(strata.types.Identifier, [])).
derive $RecNotificationPreferenceKey :: [eq, cmp].
note $RecNotificationPreference :: doc("record rec-notification-preference (Notification preference); owner notification-service; key [preference-id]; schemaVersion 1; scope platform; description: Kept by the notification service as documents of kind notice-preference in the tenant's small-document table (crates/backend/src/inbox.rs), under the key person|category|channel; the person's preferences are removed when the person is erased (crates/backend/src/inbox/digest.rs).; retention: Until the person changes it or the person is erased (NTF-1571).; erasure {point=the erasure of the person (NTF-1571)}; fields: person: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | period: description: For the mode digest: daily when absent (NTF-3100).").

type $RecEventKind :: RecEventKind(kind: adt(strata.types.EventKind, []), fields: adt(strata.types.Text, []), readers: adt(strata.types.Text, [])).
derive $RecEventKind :: [eq, cmp].
type $RecEventKindKey :: RecEventKindKey(kind: adt(strata.types.EventKind, [])).
derive $RecEventKindKey :: [eq, cmp].
note $RecEventKind :: doc("record rec-event-kind (Declared event kind); owner kernel; key [kind]; schemaVersion 1; scope platform; retention: Every version is kept in the schema history.").

type $RecWebhookEndpoint :: RecWebhookEndpoint(endpoint: adt(strata.types.Text, []), workflow: adt(strata.types.WorkflowId, []), secret_sealed: adt(strata.types.Secret, []), previous_secret_sealed: option(adt(strata.types.Secret, [])), previous_valid_until: option(adt(strata.types.Timestamp, [])), event_ids_seen: option(adt(strata.types.Text, []))).
type $RecWebhookEndpointKey :: RecWebhookEndpointKey(endpoint: adt(strata.types.Text, [])).
derive $RecWebhookEndpointKey :: [eq, cmp].
note $RecWebhookEndpoint :: doc("record rec-webhook-endpoint (Inbound webhook endpoint); owner runtime; key [endpoint]; schemaVersion 1; scope platform; retention: Until the owner removes it; both secrets are sealed under the key of the tenant (INT-1578, SEC-003). An event identifier is kept for seven days (INT-1577).; erasure {point=its removal by the owner}; fields: secret-sealed: personal | previous-secret-sealed: personal").

type $RecSegmentWake :: RecSegmentWake(segment_id: adt(strata.types.SegmentId, []), principal_id: adt(strata.types.PrincipalId, []), wake_at: adt(strata.types.Timestamp, [])).
derive $RecSegmentWake :: [eq, cmp].
type $RecSegmentWakeKey :: RecSegmentWakeKey(segment_id: adt(strata.types.SegmentId, []), principal_id: adt(strata.types.PrincipalId, [])).
derive $RecSegmentWakeKey :: [eq, cmp].
note $RecSegmentWake :: doc("record rec-segment-wake (Segment wake); owner runtime; key [segment-id, principal-id]; schemaVersion 1; scope platform; description: When a person must next be evaluated for an indexable time-dependent segment.; retention: While the value of an indexable time-dependent predicate for the person can still change; removed when it cannot, with the segment, and at the erasure of the person.; erasure {point=the transaction that records the erasure of the principal (SEG-036)}; indexes: segment_wake_due(segment-id, wake-at); fields: segment-id: refersTo rec-segment; onDelete cascade | principal-id: refersTo principal; onDelete cascade; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | wake-at: description: The next instant at which the value of the predicate for the person can change (SEG-1545).").

type $RecTenantOperationRun :: RecTenantOperationRun(operation: adt(strata.types.TenantOperationId, []), invoker: adt(strata.types.PrincipalId, []), idempotency_key: str, input_hash: adt(strata.types.Hash, []), result: adt(strata.types.TenantOperationResult, []), at: adt(strata.types.Timestamp, [])).
derive $RecTenantOperationRun :: [eq, cmp].
type $RecTenantOperationRunKey :: RecTenantOperationRunKey(operation: adt(strata.types.TenantOperationId, []), invoker: adt(strata.types.PrincipalId, []), idempotency_key: str).
derive $RecTenantOperationRunKey :: [eq, cmp].
note $RecTenantOperationRun :: doc("record rec-tenant-operation-run (Tenant operation run); owner runtime; key [operation, invoker, idempotency-key]; schemaVersion 1; scope platform; description: An accepted invocation of a tenant operation, so a repeat with the same key answers with its result (OPR-1544). Realised by a row of tbl-idempotency: the invoker and the operation form its scope and the key is its key, the hash of the inputs is its request hash, and it is kept seven days (D-7701, SCH-2702). Erasing the invoker does not remove its rows yet.; retention: Seven days after the invocation (D-6548); removed earlier at the erasure of the invoker.; erasure {point=the erasure of the invoker removes the run records of the invoker}; fields: invoker: refersTo principal; onDelete cascade; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | idempotency-key: constraints {maxLength=128}").

type $RecTrigger :: RecTrigger(trigger_id: adt(strata.types.TriggerId, []), on: adt(strata.types.TriggerEvent, []), condition: option(adt(strata.types.Expr, [])), automation: adt(strata.types.WorkflowId, []), paused: bool, version: u64, defined_by: option(adt(strata.types.PrincipalId, []))).
derive $RecTrigger :: [eq, cmp].
type $RecTriggerKey :: RecTriggerKey(trigger_id: adt(strata.types.TriggerId, [])).
derive $RecTriggerKey :: [eq, cmp].
note $RecTrigger :: doc("record rec-trigger (Trigger); owner automation-worker; key [trigger-id]; schemaVersion 1; scope tenant-meta; retention: Until removed by the tenant; every version is kept in the schema history.; fields: defined-by: refersTo principal; onDelete set-null; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $RecAutomation :: RecAutomation(workflow_id: adt(strata.types.WorkflowId, []), definition: adt(strata.types.AutomationDef, []), state: adt(strata.types.AutomationState, []), version: u64, acting_as: adt(strata.types.PrincipalId, []), defined_by: option(adt(strata.types.PrincipalId, [])), suspended_for: option(str)).
type $RecAutomationKey :: RecAutomationKey(workflow_id: adt(strata.types.WorkflowId, [])).
derive $RecAutomationKey :: [eq, cmp].
note $RecAutomation :: doc("record rec-automation (Automation); owner automation-worker; key [workflow-id]; schemaVersion 1; scope tenant-meta; retention: Until removed by the tenant; every version is kept in the schema history.; fields: acting-as: constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}; description: The automation principal, automation:<workflow-id> (WFL-1527). | defined-by: refersTo principal; onDelete set-null; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}; description: The principal whose authority bounds the run-as (WFL-1528); cleared when that principal is erased, which suspends the automation. | suspended-for: constraints {maxLength=256}; description: The role of the run-as that the definer can no longer confer.").

type $RecAutomationRunKey :: RecAutomationRunKey(workflow_id: adt(strata.types.WorkflowId, []), key_hash: str, run_id: adt(strata.types.RunId, []), at: adt(strata.types.Timestamp, [])).
derive $RecAutomationRunKey :: [eq, cmp].
type $RecAutomationRunKeyKey :: RecAutomationRunKeyKey(workflow_id: adt(strata.types.WorkflowId, []), key_hash: str).
derive $RecAutomationRunKeyKey :: [eq, cmp].
note $RecAutomationRunKey :: doc("record rec-automation-run-key (Automation run key); owner automation-worker; key [workflow-id, key-hash]; schemaVersion 1; scope platform; description: The run keys an automation has started a run for. Realised by rows of tbl-automation-run-keys.; retention: As long as the automation exists (SCH-1536).; fields: workflow-id: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | key-hash: constraints {maxLength=64}; description: The SHA-256 of the run key in hexadecimal, so that no personal value is kept.").

type $RecWorkflowStepRun :: RecWorkflowStepRun(run_id: adt(strata.types.RunId, []), sequence: u64, step: adt(strata.types.StepName, []), member: option(adt(strata.types.PrincipalId, [])), state: adt(strata.types.StepRunState, []), attempts: u32, job: option(adt(strata.types.JobId, [])), idempotency_key: str, result: option(adt(strata.types.AutomationStepResult, [])), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), error_text: option(adt(strata.types.Text, []))).
derive $RecWorkflowStepRun :: [eq, cmp].
type $RecWorkflowStepRunKey :: RecWorkflowStepRunKey(run_id: adt(strata.types.RunId, []), sequence: u64).
derive $RecWorkflowStepRunKey :: [eq, cmp].
note $RecWorkflowStepRun :: doc("record rec-workflow-step-run (Workflow step run); owner automation-worker; key [run-id, sequence]; schemaVersion 1; scope platform; retention: Ninety days after the run it belongs to ends, with the run.; erasure {bound=90, point=the end of the run it belongs to, unit=day}; fields: run-id: refersTo rec-workflow-run; onDelete cascade | step: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | member: refersTo principal; onDelete set-null; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}; description: The member of the segment a fan-out step runs this step for. | idempotency-key: constraints {maxLength=128}; description: Derived as SCH-1524 states; the same on every attempt. | error-text: personal").

type $RecAutomationException :: RecAutomationException(exception_id: adt(strata.types.Identifier, []), kind: adt(strata.types.AutomationExceptionKind, []), reason: adt(strata.types.AutomationExceptionReason, []), trigger: option(adt(strata.types.TriggerId, [])), workflow_id: option(adt(strata.types.WorkflowId, [])), run_id: option(adt(strata.types.RunId, [])), step: option(adt(strata.types.StepName, [])), event_seq: option(u64), job_id: option(adt(strata.types.JobId, [])), hop: option(u64), at: adt(strata.types.Timestamp, []), detail: str, settled: bool).
derive $RecAutomationException :: [eq, cmp].
type $RecAutomationExceptionKey :: RecAutomationExceptionKey(exception_id: adt(strata.types.Identifier, [])).
derive $RecAutomationExceptionKey :: [eq, cmp].
note $RecAutomationException :: doc("record rec-automation-exception (Automation exception); owner automation-worker; key [exception-id]; schemaVersion 1; scope platform; retention: A parked or dead-lettered entry until the tenant owner releases or drops it (OPS-348); a declined or held entry ninety days.; fields: trigger: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | workflow-id: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | step: constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | detail: constraints {maxLength=256}; description: Names ids and limits only, never a field value. | settled: description: Set when the owner releases or drops a parked or dead-lettered entry; a declined or held entry is settled when written.").

type $TblRuntimeRecords :: TblRuntimeRecords(collection: str, key: str, version: u64, data: adt(strata.types.Json, []), updated_at: option(adt(strata.types.Timestamp, []))).
type $TblRuntimeRecordsKey :: TblRuntimeRecordsKey(collection: str, key: str).
derive $TblRuntimeRecordsKey :: [eq, cmp].
note $TblRuntimeRecords :: doc("record tbl-runtime-records (Machine records (runtime database)); owner runtime; key [collection, key]; schemaVersion 1; scope platform; description: Table runtime_records of a runtime database: the state of every instance of every machine, one row per machine and key, written in the transaction of the transition that changed it. The runtime keeps its machine tables in the database file the host gives it (Database::open), which belongs to one tenant (runtime_tenant).; retention: A save replaces the row of its collection and key in place. The purge of the runtime (System::purge) deletes the row of an instance that is in a terminal state of its machine once 90 days have passed since its updated-at, and deletes no other row: the row of an instance that has not finished, and the row of the one instance of an unkeyed machine that creates its records, stay until the database file that holds them is deleted. The backend janitor calls the purge every 600 seconds.; erasure {point=the purge of a finished instance, 90 days after its last save, or the deletion of the database file}; indexes: runtime_records_updated(collection, updated-at); fields: collection: description: The machine the record belongs to. | key: description: The key of the instance of the machine, as JSON text.; personal | version: description: Raised by one on each save of the instance. | data: description: The state and variables of the instance, as JSON text.; personal | updated-at: description: The time of the step that last saved the instance. A row written before this column existed takes the time of the first open of the database that sees it. The retention of a finished instance counts from it.").

type $TblRuntimeOutbox :: TblRuntimeOutbox(id: u64, source: str, key: str, receiver: str, event: adt(strata.types.Json, []), created_at: adt(strata.types.Timestamp, []), attempts: u64, next_attempt_at: adt(strata.types.Timestamp, []), last_error: option(str), delivery: str, not_before: adt(strata.types.Timestamp, [])).
type $TblRuntimeOutboxKey :: TblRuntimeOutboxKey(id: u64).
derive $TblRuntimeOutboxKey :: [eq, cmp].
note $TblRuntimeOutbox :: doc("record tbl-runtime-outbox (Machine outbox (runtime database)); owner runtime; key [id]; schemaVersion 1; scope platform; description: Table runtime_outbox of a runtime database: events a machine emitted, written in the transaction of the transition that emitted them and dispatched after it commits, so that an at-least-once emit survives a stop and a delayed emit waits for its time. The runtime keeps its machine tables in the database file the host gives it (Database::open), which belongs to one tenant (runtime_tenant).; retention: Until dispatched or spent: a row is deleted when its dispatch succeeds (at-least-once) or when a host claims it to dispatch it once (at-most-once). A row whose dispatch fails keeps attempts, next-attempt-at and last-error up to date after each failure; the dispatch that fails for the tenth time (RetryPolicy::max_attempts) deletes the row and writes it to runtime_dead_letters with its receiver, the number of attempts and the last error. With the default retry policy the ten attempts are spread over 511 seconds.; erasure {point=the successful dispatch, the claim or the dead-lettering of the row, or the deletion of the database file}; indexes: runtime_outbox_due(source, next-attempt-at); runtime_outbox_not_before(source, not-before, id); fields: id: description: Assigned on insert and never reused. | source: description: The emitting machine. | key: description: The emitting instance, as JSON text.; personal | event: description: The event, as JSON text.; personal | created-at: description: When the transition committed. | attempts: description: Failed dispatches so far. | next-attempt-at: description: When the outbox may next hand the row out for dispatch. | last-error: description: Why the last dispatch failed. | delivery: description: at-least-once or at-most-once. | not-before: description: The earliest time it may be dispatched; later than created-at for a delayed emit.").

type $TblRuntimeTimers :: TblRuntimeTimers(id: u64, machine: str, key: str, name: str, fire_at: adt(strata.types.Timestamp, []), event: adt(strata.types.Json, [])).
type $TblRuntimeTimersKey :: TblRuntimeTimersKey(id: u64).
derive $TblRuntimeTimersKey :: [eq, cmp].
note $TblRuntimeTimers :: doc("record tbl-runtime-timers (Machine timers (runtime database)); owner runtime; key [id]; schemaVersion 1; scope platform; description: Table runtime_timers of a runtime database: the timers machines have set, one row per machine, key and name. The runtime keeps its machine tables in the database file the host gives it (Database::open), which belongs to one tenant (runtime_tenant).; retention: Until the timer fires, is cancelled or is replaced: a fired timer is deleted when the host takes it, cancel-timer deletes it, and a new timer of the same machine, key and name deletes the earlier row first.; erasure {point=the firing, the cancellation or the replacement of the timer, or the deletion of the database file}; unique [[machine, key, name]]; indexes: runtime_timers_due(machine, fire-at); fields: key: description: The instance, as JSON text.; personal | name: description: The timer name; setting a timer of the same machine, key and name replaces the earlier one. | event: description: The event the timer delivers when it fires, as JSON text.; personal").

type $TblRuntimeQueue :: TblRuntimeQueue(seq: u64, due: adt(strata.types.Timestamp, []), event: adt(strata.types.Json, []), target_machine: option(str), target_key: option(str), timer: option(str), source: str, source_key: str).
type $TblRuntimeQueueKey :: TblRuntimeQueueKey(seq: u64).
derive $TblRuntimeQueueKey :: [eq, cmp].
note $TblRuntimeQueue :: doc("record tbl-runtime-queue (System queue (runtime database)); owner runtime; key [seq]; schemaVersion 1; scope platform; description: Table runtime_queue of a runtime database: the system queue of events waiting to be delivered in order of due time. The runtime keeps its machine tables in the database file the host gives it (Database::open), which belongs to one tenant (runtime_tenant).; retention: Until the entry is taken: the host deletes the row in the transaction that handles it or moves it to runtime_dead_letters, and the cancellation of a timer deletes the entry that timer put on the queue.; erasure {point=the handling of the entry, its move to the dead letters, the cancellation of its timer, or the deletion of the database file}; indexes: runtime_queue_order(due, seq); runtime_queue_timer(target-machine, target-key, timer); fields: seq: description: Assigned on insert; entries due at the same time are taken in this order. | event: description: The event, as JSON text.; personal | target-key: personal | timer: description: The timer that put the entry on the queue, when one did. | source-key: personal").

type $TblRuntimeDeadLetters :: TblRuntimeDeadLetters(id: u64, seq: u64, due: adt(strata.types.Timestamp, []), event: adt(strata.types.Json, []), target_machine: option(str), target_key: option(str), timer: option(str), source: str, source_key: str, error: str, at: adt(strata.types.Timestamp, [])).
type $TblRuntimeDeadLettersKey :: TblRuntimeDeadLettersKey(id: u64).
derive $TblRuntimeDeadLettersKey :: [eq, cmp].
note $TblRuntimeDeadLetters :: doc("record tbl-runtime-dead-letters (Dead letters (runtime database)); owner runtime; key [id]; schemaVersion 1; scope platform; description: Table runtime_dead_letters of a runtime database: queue entries that failed, moved out of runtime_queue with the reason, kept so that someone can read why. The runtime keeps its machine tables in the database file the host gives it (Database::open), which belongs to one tenant (runtime_tenant).; retention: Ninety days after the row was moved here (at). Every write that moves a row here (a queue entry that failed, an outbox message that spent its attempts) deletes, in the same transaction, each row whose at is more than 90 days before that write; the purge of the runtime (System::purge) deletes the rows past the same bound in one transaction, and the backend janitor calls it every 600 seconds, so a row goes when nothing further fails as well. A row stays until then so that someone can read why a queue entry failed or why an outbox message was given up; nothing else removes a row. These rows are platform operating data of the runtime, with no list for a tenant owner to release or drop them from (OPS-348 and D-519 concern the domain events and automation exceptions a tenant owner sees), so the retention rule of PRV-356 applies.; erasure {point=the next write that moves a row here after the row is 90 days old, the purge, or the deletion of the database file}; indexes: runtime_dead_letters_at(at); fields: seq: description: The seq the entry had in runtime_queue; for an outbox message that spent its attempts, the id it had in runtime_outbox. | due: description: When the entry was due; for an outbox message, its not-before time. | event: description: The event, as JSON text.; personal | target-key: personal | timer: description: The timer that put the entry on the queue, when one did. | source-key: personal | error: description: Why the entry could not be handled. For an outbox message: its receiver, the number of attempts made and the error of the last one. | at: description: When it was moved here.").

type $TblRuntimeTenant :: TblRuntimeTenant(only_row: u32, tenant: adt(strata.types.TenantId, [])).
derive $TblRuntimeTenant :: [eq, cmp].
type $TblRuntimeTenantKey :: TblRuntimeTenantKey(only_row: u32).
derive $TblRuntimeTenantKey :: [eq, cmp].
note $TblRuntimeTenant :: doc("record tbl-runtime-tenant (Owner of the machine tables (runtime database)); owner runtime; key [only-row]; schemaVersion 1; scope platform; description: Table runtime_tenant of a runtime database: the one tenant that owns the machine tables of the file, so that two tenants cannot share them.; retention: Written by the first open of the database for a tenant and kept until the database file is deleted; an open for another tenant is refused and writes nothing.; erasure {point=the deletion of the database file}; fields: only-row: description: Always 1: the table holds at most one row. | tenant: description: The tenant the machine tables of this database belong to.").

type $TblIdempotency :: TblIdempotency(principal: str, key: str, request_hash: adt(strata.types.Hash, []), recorded_at: adt(strata.types.Timestamp, []), revision: u64, last_position: option(u64), result: adt(strata.types.Json, []), expires_at: adt(strata.types.Timestamp, [])).
type $TblIdempotencyKey :: TblIdempotencyKey(principal: str, key: str).
derive $TblIdempotencyKey :: [eq, cmp].
note $TblIdempotency :: doc("record tbl-idempotency (Idempotency keys (tenant file)); owner sqlite-adapter; key [principal, key]; schemaVersion 1; scope platform; description: Table idempotency of a tenant file: the first result recorded under each idempotency key of a principal, in the transaction of the commit it describes, so that a repeat of the same request inside the retention returns that result and changes nothing (D-6595).; retention: Stated by each entry in expires-at (D-7701): twenty-four hours from recorded-at for a request of a person or service, seven days for an invocation of a tenant operation (its run record, rec-tenant-operation-run), and for the record change of an automation step the longest the step can retry plus ninety days. A lookup ignores a row past it, and every commit of the tenant deletes the rows past it in its own transaction, so a row of a tenant that does not commit again stays until its next commit or the deletion of the tenant file.; erasure {point=the first commit of the tenant after the retention has passed, or the deletion of the tenant file}; indexes: idempotency_recorded(recorded-at); idempotency_expires(expires-at); fields: principal: description: The principal that chose the key, as canonical JSON.; personal | key: description: The idempotency key the caller chose. | request-hash: description: The canonical hash of the intent the key was first used with. | recorded-at: description: The time of the commit that recorded the key; the retention counts from here. | revision: description: The state revision the commit made. | last-position: description: The outbox position of the last event the commit wrote, when it wrote any. | result: description: The first result of the request, as JSON text, without the delta operations, the events and the effects.; personal | expires-at: description: When the entry is past its retention: recorded-at and the retention its request stated (D-7701): twenty-four hours, seven days for an invocation of a tenant operation, and for an automation step the longest retry of the step and ninety days.").

type $TblAuditLog :: TblAuditLog(seq: u64, at: adt(strata.types.Timestamp, []), kind: str, event: str, correlation: adt(strata.types.CorrelationId, []), data: adt(strata.types.Json, []), chain: option(adt(strata.types.Hash, []))).
type $TblAuditLogKey :: TblAuditLogKey(seq: u64).
derive $TblAuditLogKey :: [eq, cmp].
note $TblAuditLog :: doc("record tbl-audit-log (Security audit trail (tenant file)); owner sqlite-adapter; key [seq]; schemaVersion 1; scope platform; description: Table audit_log of a tenant file: every authentication decision and security audit event of the tenant, written before the request that caused it is answered, so that it survives a restart (RUN-1380).; retention: Until the tenant file is deleted: the store only appends entries and reads them back newest first, and nothing removes or shortens them, so the trail outlasts the audit retention of one year (RUN-1380). An entry is never rewritten; the members that name a person are sealed under that person's key, so the erasure of the person makes them unreadable and the chain over the sealed form still verifies (D-7725, PRV-359).; erasure {point=the deletion of the tenant file}; indexes: audit_log_kind(kind, seq); fields: seq: description: Assigned on insert, in the order the entries were written. | kind: description: decision for an authentication decision, audit for any other security event. | event: description: The event name, such as auth.decision or signing_key.compromised. | data: description: What the entry records, as JSON text the store does not read; the members that name a person are sealed under that person's key (D-7725).; personal | chain: description: The hash of the chain value of the line before and of this line as stored (strata_storage_api::audit_chain); absent on a line written before the chain existed (D-7725, PRV-360).").

type $TblJobs :: TblJobs(seq: u64, id: adt(strata.types.JobId, []), key: str, state: adt(strata.types.JobState, []), due_at: adt(strata.types.Timestamp, []), data: adt(strata.types.Json, [])).
type $TblJobsKey :: TblJobsKey(seq: u64).
derive $TblJobsKey :: [eq, cmp].
note $TblJobs :: doc("record tbl-jobs (Automation worker jobs (tenant file)); owner sqlite-adapter; key [seq]; schemaVersion 1; scope platform; description: Table jobs of a tenant file: the due work of the automation worker (rec-job, SCH-001 to SCH-015). A job is created once for its key, in the commit that causes it or alone; it is leased with a fencing token and an expiry, reported once, retried after a growing delay up to the attempts of its policy, and failed, completed or cancelled for good.; retention: Thirty days after the job ended (rec-job): the janitor removes an ended job past it (D-7703). A job that has not ended stays until the tenant file is deleted.; erasure {point=the deletion of the tenant file}; unique [[id], [key]]; indexes: jobs_due(due-at); fields: seq: description: Assigned on insert, in the order the jobs were created: the cursor of a listing. | id: description: Derived from the tenant and the key, so that a repeat of a key names the same job. | key: description: The job is created once for its key within the tenant (SCH-004). | due-at: description: When a waiting job is due; for a leased job, when its lease expires (SCH-010). | data: description: The whole job as canonical JSON: what it does, its attempts, its retry policy, its fencing token and the error of each failed attempt (SCH-014).; personal").

type $TblAutomationRuns :: TblAutomationRuns(seq: u64, run: adt(strata.types.RunId, []), automation: adt(strata.types.WorkflowId, []), state: adt(strata.types.RunState, []), data: adt(strata.types.Json, [])).
type $TblAutomationRunsKey :: TblAutomationRunsKey(seq: u64).
derive $TblAutomationRunsKey :: [eq, cmp].
note $TblAutomationRuns :: doc("record tbl-automation-runs (Automation runs (tenant file)); owner sqlite-adapter; key [seq]; schemaVersion 1; scope platform; description: Table automation_runs of a tenant file: one row per run of an automation (rec-workflow-run, WFL-1531), replaced as the run moves.; retention: Ninety days after the run ended (rec-workflow-run): the janitor removes an ended run past it (D-7703). A run that has not ended stays until the tenant file is deleted.; erasure {point=the deletion of the tenant file}; unique [[run]]; fields: seq: description: Assigned when the run is first written: the cursor of list-automation-runs. | data: description: The whole run as canonical JSON: its trigger, hop, current step, the automation principal its steps act as, the parameters of its event and the outputs of its steps (WFL-1530, WFL-1531).; personal").

type $TblAutomationSteps :: TblAutomationSteps(run: adt(strata.types.RunId, []), sequence: u64, data: adt(strata.types.Json, [])).
type $TblAutomationStepsKey :: TblAutomationStepsKey(run: adt(strata.types.RunId, []), sequence: u64).
derive $TblAutomationStepsKey :: [eq, cmp].
note $TblAutomationSteps :: doc("record tbl-automation-steps (Automation run steps (tenant file)); owner sqlite-adapter; key [run, sequence]; schemaVersion 1; scope platform; description: Table automation_steps of a tenant file: one row per step a run ran (rec-workflow-step-run, WFL-1531), replaced at each attempt.; retention: Ninety days after the run they belong to ended (rec-workflow-step-run): the janitor removes them with the run (D-7703).; erasure {point=the deletion of the tenant file}; fields: sequence: description: The position of the step in its run, from one. | data: description: The whole step as canonical JSON: its state, attempts, step key, typed result and the error of each failed attempt (WFL-1531, SCH-1524).; personal").

type $TblAutomationExceptions :: TblAutomationExceptions(seq: u64, id: adt(strata.types.Identifier, []), kind: adt(strata.types.AutomationExceptionKind, []), settled: bool, data: adt(strata.types.Json, [])).
type $TblAutomationExceptionsKey :: TblAutomationExceptionsKey(seq: u64).
derive $TblAutomationExceptionsKey :: [eq, cmp].
note $TblAutomationExceptions :: doc("record tbl-automation-exceptions (Automation exceptions (tenant file)); owner sqlite-adapter; key [seq]; schemaVersion 1; scope platform; description: Table automation_exceptions of a tenant file: every declined, held, parked or dead-lettered piece of automation work with its reason (rec-automation-exception, SCH-1532), written once in the transaction that decides it.; retention: A declined or held row ninety days after it was written; a parked or dead-lettered row until the tenant owner settles it (OPS-348) and then ninety days after it was written; the janitor removes the rows past it (D-7703). An unsettled parked or dead-lettered row is never removed.; erasure {point=the deletion of the tenant file}; unique [[id]]; fields: seq: description: Assigned on insert: the cursor of list-automation-exceptions. | data: description: The whole record as canonical JSON: its reason, trigger, automation, run, step, event, job, hop and a detail that names ids and limits only (SCH-1532).; personal").

type $TblJobWake :: TblJobWake(tenant: adt(strata.types.TenantId, []), due_at: adt(strata.types.Timestamp, []), touched: u64).
derive $TblJobWake :: [eq, cmp].
type $TblJobWakeKey :: TblJobWakeKey(tenant: adt(strata.types.TenantId, [])).
derive $TblJobWakeKey :: [eq, cmp].
note $TblJobWake :: doc("record tbl-job-wake (Job wake index (control database)); owner sqlite-adapter; key [tenant]; schemaVersion 1; scope platform; description: Table job_wake of the control database: the wake index of the automation worker (SCH-007, SCH-008). It holds a tenant id and a due time per tenant with open jobs and nothing of a job, so that due work is found without opening the file of a tenant that has none.; retention: As long as the tenant has an open job: the row is removed when the tenant has none, and with the tenant directory row by cascade.; erasure {point=the tenant has no open job, or its directory row is deleted}; indexes: job_wake_due(due-at); fields: due-at: description: The earliest time a job of the tenant is due or a lease of it expires. | touched: description: Raised by every write, so that a refresh never overwrites a time another writer lowered after the refresh read it.").

type $RecSegmentEvent :: RecSegmentEvent(position: u64, event: adt(strata.types.SegmentMembershipEvent, []), at: adt(strata.types.Timestamp, []), correlation: str, published: bool).
derive $RecSegmentEvent :: [eq, cmp].
type $RecSegmentEventKey :: RecSegmentEventKey(position: u64).
derive $RecSegmentEventKey :: [eq, cmp].
note $RecSegmentEvent :: doc("record rec-segment-event (Segment event); owner runtime; key [position]; schemaVersion 1; scope platform; description: An entry or exit event, written in the transaction that changes the membership, in the ordered log of the segment block that the job worker reads as its outbox (d-7280).; retention: Until the job worker has handed the event on and the retention of the event log has passed.; fields: position: description: The place of the event in the ordered log of its tenant.").

type $RecSegmentErased :: RecSegmentErased(principal_id: adt(strata.types.PrincipalId, [])).
derive $RecSegmentErased :: [eq, cmp].
type $RecSegmentErasedKey :: RecSegmentErasedKey(principal_id: adt(strata.types.PrincipalId, [])).
derive $RecSegmentErasedKey :: [eq, cmp].
note $RecSegmentErased :: doc("record rec-segment-erased (Segment erased person); owner runtime; key [principal-id]; schemaVersion 1; scope platform; description: A person whose erasure removed them from every segment, so that no later change or refresh enters them again (SEG-037).; retention: For as long as the tenant exists: no later decision enters an erased person into a segment (SEG-037).; fields: principal-id: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $TblSchedules :: TblSchedules(id: adt(strata.types.ScheduleId, []), data: adt(strata.types.Json, [])).
type $TblSchedulesKey :: TblSchedulesKey(id: adt(strata.types.ScheduleId, [])).
derive $TblSchedulesKey :: [eq, cmp].
note $TblSchedules :: doc("record tbl-schedules (Schedules (tenant file)); owner sqlite-adapter; key [id]; schemaVersion 1; scope platform; description: Table schedules of a tenant file: the recurring schedules of the automation worker (rec-schedule, SCH-1574), written by define-schedule and by the report that completes the job of a schedule, in the transaction that creates its next job.; retention: Until the tenant file is deleted: a schedule is held until the tenant owner changes it; no operation removes one yet.; erasure {point=the deletion of the tenant file}; fields: data: description: The whole schedule as canonical JSON: its rule, its anchor, whether it is paused, the due time of its next job and the counters created, completions and created-at-pause of schedule-flow-impl (SCH-003, SCH-005).; personal").

type $TblAutomationRunKeys :: TblAutomationRunKeys(automation: adt(strata.types.WorkflowId, []), key: adt(strata.types.Hash, []), run: adt(strata.types.RunId, [])).
derive $TblAutomationRunKeys :: [eq, cmp].
type $TblAutomationRunKeysKey :: TblAutomationRunKeysKey(automation: adt(strata.types.WorkflowId, []), key: adt(strata.types.Hash, [])).
derive $TblAutomationRunKeysKey :: [eq, cmp].
note $TblAutomationRunKeys :: doc("record tbl-automation-run-keys (Automation run keys (tenant file)); owner sqlite-adapter; key [automation, key]; schemaVersion 1; scope platform; description: Table automation_run_keys of a tenant file: the run keys an automation has started a run for (rec-automation-run-key, SCH-1536), so that a repeated key starts no run and writes a declined exception record.; retention: For as long as the automation exists (SCH-1536): the rows of an automation are removed when the automation is removed (D-6539).; erasure {point=the removal of the automation, or the deletion of the tenant file}; fields: key: description: The hash of the value the run key expression of the automation gave for the event (D-6534). | run: description: The run that started for the key, claimed in the transaction that records the run.").

type $TblPlatformSettings :: TblPlatformSettings(setting: adt(strata.types.SettingId, []), value: option(adt(strata.types.Json, [])), revision: u64, updated_at: adt(strata.types.Timestamp, [])).
type $TblPlatformSettingsKey :: TblPlatformSettingsKey(setting: adt(strata.types.SettingId, [])).
derive $TblPlatformSettingsKey :: [eq, cmp].
note $TblPlatformSettings :: doc("record tbl-platform-settings (Platform settings (control database)); owner sqlite-adapter; key [setting]; schemaVersion 1; scope platform; description: Table platform_settings of the control database: the platform level of each setting (rec-setting-platform-value), the value, its revision and the time of its last change.; retention: Until the platform override is removed; the revision stays with the definition (SET-030, SET-051).; erasure {point=the deletion of the control database}; fields: value: description: The platform value as JSON text; null once removed.; personal | revision: description: Rises at every change and is never reused.").

type $TblSettingOverrides :: TblSettingOverrides(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str, revision: u64, data: adt(strata.types.Json, [])).
type $TblSettingOverridesKey :: TblSettingOverridesKey(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str).
derive $TblSettingOverridesKey :: [eq, cmp].
note $TblSettingOverrides :: doc("record tbl-setting-overrides (Setting overrides (tenant file)); owner sqlite-adapter; key [setting, level, subject]; schemaVersion 1; scope platform; description: Table setting_overrides of a tenant file: the value a tenant, team or person gives a setting (rec-setting-override).; retention: Until the override is removed, with the team or the person it belongs to at the latest, and with the tenant (SET-022, SET-034).; erasure {point=the removal of the override, the deletion of its team, the erasure of the person it belongs to (PRV-353), or the deletion of the tenant file}; fields: data: description: The override as canonical JSON: its value and who set it, and when.; personal").

type $TblSettingRevisions :: TblSettingRevisions(setting: adt(strata.types.SettingId, []), revision: u64).
derive $TblSettingRevisions :: [eq, cmp].
type $TblSettingRevisionsKey :: TblSettingRevisionsKey(setting: adt(strata.types.SettingId, [])).
derive $TblSettingRevisionsKey :: [eq, cmp].
note $TblSettingRevisions :: doc("record tbl-setting-revisions (Setting revisions (tenant file)); owner sqlite-adapter; key [setting]; schemaVersion 1; scope platform; description: Table setting_revisions of a tenant file: the revision counter of each setting of the tenant (rec-setting-revision).; retention: Until the setting is removed from the tenant schema and no override of it remains (SET-051).; erasure {point=the deletion of the tenant file}").

type $TblSegments :: TblSegments(id: adt(strata.types.SegmentId, []), name: str, version: u64, member_count: u64, data: adt(strata.types.Json, [])).
type $TblSegmentsKey :: TblSegmentsKey(id: adt(strata.types.SegmentId, [])).
derive $TblSegmentsKey :: [eq, cmp].
note $TblSegments :: doc("record tbl-segments (Segments (tenant file)); owner sqlite-adapter; key [id]; schemaVersion 1; scope platform; description: Table segments of a tenant file: the definition of each segment with its version and kept member count (rec-segment, SEG-001 to SEG-038).; retention: Until removed by the tenant; every version is kept in the schema history. The rows of a segment go with it (SEG-026).; erasure {point=the deletion of the tenant file}; fields: data: description: The definition as canonical JSON (rec-segment).; personal").

type $TblSegmentMemberships :: TblSegmentMemberships(segment: adt(strata.types.SegmentId, []), principal: adt(strata.types.PrincipalId, []), version: u64, since: adt(strata.types.Timestamp, [])).
derive $TblSegmentMemberships :: [eq, cmp].
type $TblSegmentMembershipsKey :: TblSegmentMembershipsKey(segment: adt(strata.types.SegmentId, []), principal: adt(strata.types.PrincipalId, [])).
derive $TblSegmentMembershipsKey :: [eq, cmp].
note $TblSegmentMemberships :: doc("record tbl-segment-memberships (Segment memberships (tenant file)); owner sqlite-adapter; key [segment, principal]; schemaVersion 1; scope platform; description: Table segment_memberships of a tenant file: the segment, the person, the version and the time of entry, and no field of the person (rec-segment-membership, SEG-034).; retention: While the person is a member: removed when the person exits, when the segment is removed and when the person is erased.; erasure {point=the transaction that records the erasure of the principal (SEG-036)}").

type $TblSegmentWakes :: TblSegmentWakes(segment: adt(strata.types.SegmentId, []), principal: adt(strata.types.PrincipalId, []), wake_at: adt(strata.types.Timestamp, [])).
derive $TblSegmentWakes :: [eq, cmp].
type $TblSegmentWakesKey :: TblSegmentWakesKey(segment: adt(strata.types.SegmentId, []), principal: adt(strata.types.PrincipalId, [])).
derive $TblSegmentWakesKey :: [eq, cmp].
note $TblSegmentWakes :: doc("record tbl-segment-wakes (Segment wakes (tenant file)); owner sqlite-adapter; key [segment, principal]; schemaVersion 1; scope platform; description: Table segment_wakes of a tenant file: when a person must next be evaluated for an indexable time-dependent segment (rec-segment-wake).; retention: While the value of an indexable time-dependent predicate for the person can still change; removed when it cannot, with the segment, and at the erasure of the person.; erasure {point=the transaction that records the erasure of the principal (SEG-036)}").

type $TblSegmentBatches :: TblSegmentBatches(segment: adt(strata.types.SegmentId, []), scope: str, data: adt(strata.types.Json, [])).
type $TblSegmentBatchesKey :: TblSegmentBatchesKey(segment: adt(strata.types.SegmentId, []), scope: str).
derive $TblSegmentBatchesKey :: [eq, cmp].
note $TblSegmentBatches :: doc("record tbl-segment-batches (Segment batches (tenant file)); owner sqlite-adapter; key [segment, scope]; schemaVersion 1; scope platform; description: Table segment_batches of a tenant file: the progress of the evaluation of a segment in a scope (rec-segment-batch).; retention: Until the batches of the version end or a newer version supersedes it.; erasure {point=the deletion of the tenant file}; fields: data: description: The batch as canonical JSON: its version, cursor, reason, hop and time (rec-segment-batch).; personal").

type $TblSegmentErased :: TblSegmentErased(principal: adt(strata.types.PrincipalId, [])).
derive $TblSegmentErased :: [eq, cmp].
type $TblSegmentErasedKey :: TblSegmentErasedKey(principal: adt(strata.types.PrincipalId, [])).
derive $TblSegmentErasedKey :: [eq, cmp].
note $TblSegmentErased :: doc("record tbl-segment-erased (Segment erased persons (tenant file)); owner sqlite-adapter; key [principal]; schemaVersion 1; scope platform; description: Table segment_erased of a tenant file: a person whose erasure removed them from every segment (rec-segment-erased, SEG-037).; retention: For as long as the tenant exists: no later decision enters an erased person into a segment (SEG-037).; erasure {point=the deletion of the tenant file}").

type $TblSegmentEvents :: TblSegmentEvents(position: u64, data: adt(strata.types.Json, []), published: bool).
type $TblSegmentEventsKey :: TblSegmentEventsKey(position: u64).
derive $TblSegmentEventsKey :: [eq, cmp].
note $TblSegmentEvents :: doc("record tbl-segment-events (Segment events (tenant file)); owner sqlite-adapter; key [position]; schemaVersion 1; scope platform; description: Table segment_events of a tenant file: the entry and exit events, written in the transaction that changes the membership, that the job worker reads as its outbox (rec-segment-event, d-7280).; retention: Until the job worker has handed the event on and the retention of the event log has passed.; erasure {point=the deletion of the tenant file}; fields: position: description: The place of the event in the ordered log of the tenant. | data: description: The entry or exit event as canonical JSON (rec-segment-event).; personal").

type $TblObjectRevisions :: TblObjectRevisions(object: adt(strata.types.ObjectTypeId, []), revision: u64).
derive $TblObjectRevisions :: [eq, cmp].
type $TblObjectRevisionsKey :: TblObjectRevisionsKey(object: adt(strata.types.ObjectTypeId, [])).
derive $TblObjectRevisionsKey :: [eq, cmp].
note $TblObjectRevisions :: doc("record tbl-object-revisions (Object revisions (tenant file)); owner sqlite-adapter; key [object]; schemaVersion 1; scope tenant-meta; description: Table object_revisions of a tenant file: the change counter of each object type, raised in the commit that writes or deletes a record of the type.; retention: Until the tenant file is deleted: the counter only rises.; erasure {point=the deletion of the tenant file}; fields: object: description: The object type; the empty string counts toward every type.").

type $RecNotificationDigest :: RecNotificationDigest(digest_id: adt(strata.types.Identifier, []), person: adt(strata.types.PrincipalId, []), category: adt(strata.types.MessageCategoryId, []), channel: adt(strata.types.NotificationChannel, []), period_start: adt(strata.types.Timestamp, []), made_at: adt(strata.types.Timestamp, [])).
derive $RecNotificationDigest :: [eq, cmp].
type $RecNotificationDigestKey :: RecNotificationDigestKey(digest_id: adt(strata.types.Identifier, [])).
derive $RecNotificationDigestKey :: [eq, cmp].
note $RecNotificationDigest :: doc("record rec-notification-digest (Notification digest); owner notification-service; key [digest-id]; schemaVersion 1; scope platform; description: The marker that a digest was made for a period (NTF-3101), kept as documents of kind notice-digest (crates/backend/src/inbox/digest.rs); its id is the id of the inbox item of the digest and the idempotency key of the mail of it.; retention: Until the tenant file is deleted; no sweep removes a marker yet.; erasure {point=the deletion of the tenant file}; fields: digest-id: description: Derived from the tenant, the person, the category, the channel and the start of the period. | person: refersTo principal; onDelete cascade; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$}").

type $TblSummaries :: TblSummaries(summary_id: str, group_key: str, schema_version: u64, count: u64, sums: adt(strata.types.ValueMap, []), extremes: adt(strata.types.ValueMap, []), stamp: u64).
derive $TblSummaries :: [eq, cmp].
type $TblSummariesKey :: TblSummariesKey(summary_id: str, group_key: str).
derive $TblSummariesKey :: [eq, cmp].
note $TblSummaries :: doc("record tbl-summaries (Maintained summaries (tenant file)); owner sqlite-adapter; key [summary-id, group-key]; schemaVersion 1; scope tenant-meta; retention: As long as the summary is declared; dropped with it.").

type $TblFieldStats :: TblFieldStats(object_type: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), records: u64, distinct: u64, nulls: u64, common: adt(strata.types.ValueMap, [])).
derive $TblFieldStats :: [eq, cmp].
type $TblFieldStatsKey :: TblFieldStatsKey(object_type: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])).
derive $TblFieldStatsKey :: [eq, cmp].
note $TblFieldStats :: doc("record tbl-field-stats (Field statistics (tenant file)); owner sqlite-adapter; key [object-type, field]; schemaVersion 1; scope tenant-meta; retention: As long as the field is indexed.").

type $RecBuild :: RecBuild(build_id: str, target: str, schema_version: u64, state: str, position: option(str), ready_revision: option(u64)).
derive $RecBuild :: [eq, cmp].
type $RecBuildKey :: RecBuildKey(build_id: str).
derive $RecBuildKey :: [eq, cmp].
note $RecBuild :: doc("record rec-build (Build of an index, summary or projection); owner runtime; key [build-id]; schemaVersion 1; scope platform; retention: Thirty days after it is ready or abandoned.").

type $RecFeedCursor :: RecFeedCursor(sink_id: str, generation: str, sequence: u64).
derive $RecFeedCursor :: [eq, cmp].
type $RecFeedCursorKey :: RecFeedCursorKey(sink_id: str).
derive $RecFeedCursorKey :: [eq, cmp].
note $RecFeedCursor :: doc("record rec-feed-cursor (Warehouse feed cursor); owner runtime; key [sink-id]; schemaVersion 1; scope platform; retention: As long as the sink is configured.").

type $RecReportRun :: RecReportRun(run_id: str, report: str, pinned_revision: u64, checkpoint: option(str), state: str).
derive $RecReportRun :: [eq, cmp].
type $RecReportRunKey :: RecReportRunKey(run_id: str).
derive $RecReportRunKey :: [eq, cmp].
note $RecReportRun :: doc("record rec-report-run (Report run); owner runtime; key [run-id]; schemaVersion 1; scope platform; retention: Until the result expires.").

type $RecBulkRun :: RecBulkRun(run_id: str, kind: str, batches_done: u64, idempotency_key: str, state: str).
derive $RecBulkRun :: [eq, cmp].
type $RecBulkRunKey :: RecBulkRunKey(run_id: str).
derive $RecBulkRunKey :: [eq, cmp].
note $RecBulkRun :: doc("record rec-bulk-run (Bulk run); owner runtime; key [run-id]; schemaVersion 1; scope platform; retention: Thirty days after its outcome.").

type $RecWorkflowBranch :: RecWorkflowBranch(run_id: adt(strata.types.Identifier, []), branch_id: adt(strata.types.Identifier, []), cursor_step: adt(strata.types.Identifier, []), state: adt(strata.types.Identifier, [])).
derive $RecWorkflowBranch :: [eq, cmp].
type $RecWorkflowBranchKey :: RecWorkflowBranchKey(run_id: adt(strata.types.Identifier, []), branch_id: adt(strata.types.Identifier, [])).
derive $RecWorkflowBranchKey :: [eq, cmp].
note $RecWorkflowBranch :: doc("record rec-workflow-branch (Workflow branch); owner automation-worker; key [run-id, branch-id]; schemaVersion 1; scope platform; retention: As the run it belongs to.").

type $RecRunSignal :: RecRunSignal(signal_id: adt(strata.types.Identifier, []), correlation: adt(strata.types.Identifier, []), payload_hash: adt(strata.types.Hash, []), outcome: adt(strata.types.Identifier, [])).
derive $RecRunSignal :: [eq, cmp].
type $RecRunSignalKey :: RecRunSignalKey(signal_id: adt(strata.types.Identifier, [])).
derive $RecRunSignalKey :: [eq, cmp].
note $RecRunSignal :: doc("record rec-run-signal (Run signal); owner automation-worker; key [signal-id]; schemaVersion 1; scope platform; retention: Ninety days after the signal.").

type $RecBusinessCalendar :: RecBusinessCalendar(calendar_id: adt(strata.types.Identifier, []), version: u32, zone: adt(strata.types.Identifier, []), working_days: adt(strata.types.Identifier, []), holidays: adt(strata.types.Identifier, []), working_hours: adt(strata.types.Identifier, [])).
derive $RecBusinessCalendar :: [eq, cmp].
type $RecBusinessCalendarKey :: RecBusinessCalendarKey(calendar_id: adt(strata.types.Identifier, []), version: u32).
derive $RecBusinessCalendarKey :: [eq, cmp].
note $RecBusinessCalendar :: doc("record rec-business-calendar (Business calendar); owner automation-worker; key [calendar-id, version]; schemaVersion 1; scope platform; retention: While the tenant exists; superseded versions while a deadline refers to them.").

type $RecSlaClock :: RecSlaClock(clock_id: adt(strata.types.Identifier, []), calendar_id: adt(strata.types.Identifier, []), target: u64, accrued: u64, state: adt(strata.types.Identifier, []), due_at: u64).
derive $RecSlaClock :: [eq, cmp].
type $RecSlaClockKey :: RecSlaClockKey(clock_id: adt(strata.types.Identifier, [])).
derive $RecSlaClockKey :: [eq, cmp].
note $RecSlaClock :: doc("record rec-sla-clock (SLA clock); owner automation-worker; key [clock-id]; schemaVersion 1; scope platform; retention: As the run it belongs to.").

type $RecEventSubscription :: RecEventSubscription(subscription_id: adt(strata.types.Identifier, []), selector: adt(strata.types.Identifier, []), acked_offset: u64, owner_principal: adt(strata.types.Identifier, [])).
derive $RecEventSubscription :: [eq, cmp].
type $RecEventSubscriptionKey :: RecEventSubscriptionKey(subscription_id: adt(strata.types.Identifier, [])).
derive $RecEventSubscriptionKey :: [eq, cmp].
note $RecEventSubscription :: doc("record rec-event-subscription (Event subscription); owner runtime; key [subscription-id]; schemaVersion 1; scope platform; retention: While the subscription exists.").

type $TblRecordRevisions :: TblRecordRevisions(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), revision: u64, tx_time: u64, valid_from: u64, valid_to: option(u64), actor: str, data: adt(strata.types.Record, [])).
type $TblRecordRevisionsKey :: TblRecordRevisionsKey(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), revision: u64).
derive $TblRecordRevisionsKey :: [eq, cmp].
note $TblRecordRevisions :: doc("record tbl-record-revisions (Record revisions (tenant file)); owner sqlite-adapter; key [object, id, revision]; schemaVersion 1; scope tenant-meta; description: Every revision of a tenant record with its transaction time and valid time (D-5503).; retention: As the record it belongs to (PRV-356); an erasure of a subject redacts its personal fields in every revision (D-5503).; erasure {point=the erasure of the subject, which redacts its personal fields in every revision, or the deletion of the record or the tenant file}; fields: data: description: The canonical JSON of the record as of this revision; personal fields sealed under their subject's key.").

type $RecSequenceCounter :: RecSequenceCounter(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), period: adt(strata.types.Identifier, []), next: u64).
derive $RecSequenceCounter :: [eq, cmp].
type $RecSequenceCounterKey :: RecSequenceCounterKey(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), period: adt(strata.types.Identifier, [])).
derive $RecSequenceCounterKey :: [eq, cmp].
note $RecSequenceCounter :: doc("record rec-sequence-counter (Sequence counter); owner kernel; key [object, field, period]; schemaVersion 1; scope tenant-meta; description: The last number a sequence field of an object type allocated in one period; updated under the revision guard in the commit of the create that uses it (D-8448).; retention: While the object type declares the sequence field.").

type $RecReadEvent :: RecReadEvent(seq: u64, principal: adt(strata.types.PrincipalId, []), target: str, contract: str, at: u64).
derive $RecReadEvent :: [eq, cmp].
type $RecReadEventKey :: RecReadEventKey(seq: u64).
derive $RecReadEventKey :: [eq, cmp].
note $RecReadEvent :: doc("record rec-read-event (Read event); owner audit-log; key [seq]; schemaVersion 1; scope platform; description: One read of a record of an object type that declares read auditing (OBS-3140).; retention: As the audit retention of the tenant policy, at least one year (D-539); append-only.; erasure {point=the erasure of the principal: its identifier is sealed under its subject key, which the erasure destroys (PRV-358)}; fields: principal: refersTo principal; onDelete restrict; constraints {maxLength=96, pattern=^[A-Za-z0-9_:.-]+$} | target: description: The object type and record id read, as the audit entry target names them.").

type $RecDocumentTemplate :: RecDocumentTemplate(template_id: adt(strata.types.Identifier, []), version: u32, object: adt(strata.types.ObjectTypeId, []), layout: str).
derive $RecDocumentTemplate :: [eq, cmp].
type $RecDocumentTemplateKey :: RecDocumentTemplateKey(template_id: adt(strata.types.Identifier, []), version: u32).
derive $RecDocumentTemplateKey :: [eq, cmp].
note $RecDocumentTemplate :: doc("record rec-document-template (Document template); owner runtime; key [template-id, version]; schemaVersion 1; scope tenant-meta; description: A versioned layout bound to an object type, from which documents of its records are rendered (D-8955).; retention: While the tenant exists; superseded versions while a generated document refers to them.").

type $RecTemplateAuthor :: RecTemplateAuthor(author_key: str, name: str, slug: str, title: option(str), bio: option(adt(strata.types.Text, [])), principal: option(adt(strata.types.PrincipalId, []))).
derive $RecTemplateAuthor :: [eq, cmp].
type $RecTemplateAuthorKey :: RecTemplateAuthorKey(author_key: str).
derive $RecTemplateAuthorKey :: [eq, cmp].
note $RecTemplateAuthor :: doc("record rec-template-author (Author (publication template)); owner sqlite-adapter; key [author-key]; schemaVersion 1; scope tenant-meta; description: Object type author of the publication template (tenants/_templates/publication.json), a tenant record in tbl-records: anyone reads an author (policy public_reads_authors), and the field principal carries its own read expression. The template declares no field personal, so the kernel's erasure does not clear principal today; onDelete set-null and erasedForm null state what erasing it as an optional personal field leaves (ST-193).; retention: As every tenant record (tbl-records, PRV-356).; unique [[slug], [principal]]; fields: principal: refersTo principal; onDelete set-null; description: The author's login identity. Readable by an editor, the owner and the author it names; the system principal holds no role (KRN-3679), so no read of it reaches this field either.").

type $RecRegulatedRecord :: RecRegulatedRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64, data: adt(strata.types.Record, [])).
type $RecRegulatedRecordKey :: RecRegulatedRecordKey(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])).
derive $RecRegulatedRecordKey :: [eq, cmp].
note $RecRegulatedRecord :: doc("record rec-regulated-record (Record of a regulated type); owner sqlite-adapter; key [object, id]; schemaVersion 1; scope tenant-meta; description: A record of an object type the tenant declares regulated, held in tbl-records like every tenant record; such a type may keep its records beyond ten years or permanently (D-8954, proposed).; retention: Permanent: never deleted by retention, archived (PRV-3172, D-8954 proposed). No structured retention yet: specc generates keepFor only as a duration, so keepFor permanent waits on the retention table gaining a permanent period.; erasure {point=an erasure clears its personal fields as for every tenant record; the record itself stays}").

type $RecCell :: RecCell(cell_id: adt(strata.types.CellId, []), backend: adt(strata.types.StorageBackend, []), region: adt(strata.types.RegionId, []), zone: str, state: adt(strata.types.CellState, []), capacity_tenants: u64, capacity_bytes: u64, dedicated_to: option(adt(strata.types.TenantId, []))).
derive $RecCell :: [eq, cmp].
type $RecCellKey :: RecCellKey(cell_id: adt(strata.types.CellId, [])).
derive $RecCellKey :: [eq, cmp].
note $RecCell :: doc("record rec-cell (Cell); owner control-plane; key [cell-id]; schemaVersion 1; scope platform; description: A cell of the control directory (D-8301, STO-021): the unit that serves a subset of the tenants with one storage backend. The tenant directory names a cell for every tenant through its placement.; retention: Until the cell is closed and its retention of backups has passed.; fields: backend: description: The storage backend of the cell, set by its configuration (STO-008). Not changed while the cell holds a tenant (DEP-014). | zone: description: The availability zone of the volume of a SQLite cell, or of the primary of a PostgreSQL cell. | state: description: open: takes new tenants and moves in; draining: serves its tenants and takes none; closed: holds none. | capacity-tenants: description: The most tenants the cell may hold. | capacity-bytes: description: The storage the cell may hold for its tenants, below the size of its volume or database. | dedicated-to: refersTo rec-tenant; onDelete restrict; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$}; description: The one tenant a dedicated cell serves (STO-016).").

type $RecTenantExportManifest :: RecTenantExportManifest(export_id: adt(strata.types.Identifier, []), tenant_id: adt(strata.types.TenantId, []), profile: adt(strata.types.ExportProfile, []), format_version: u32, layout_version: u32, kernel_version: str, source_backend: adt(strata.types.StorageBackend, []), source_cell: adt(strata.types.CellId, []), generation: str, from_position: u64, journal_position: u64, state_hash: adt(strata.types.Hash, []), parts_hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, [])).
derive $RecTenantExportManifest :: [eq, cmp].
type $RecTenantExportManifestKey :: RecTenantExportManifestKey(export_id: adt(strata.types.Identifier, [])).
derive $RecTenantExportManifestKey :: [eq, cmp].
note $RecTenantExportManifest :: doc("record rec-tenant-export-manifest (Tenant export manifest); owner control-plane; key [export-id]; schemaVersion 1; scope platform; description: The manifest that opens every tenant export (D-8310, STO-023). The export is written and read through the store contract, never as a database dump, so either backend reads what either wrote.; retention: With the export it describes: a transfer image for the retention of the source of a move (MIG-572) or for the restore window; an owner archive for its download window (D-351).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | profile: description: owner: the archive a tenant owner receives, without credential material (D-6200); transfer: the complete image a move or a restore uses, which never leaves the platform (D-8310). | format-version: description: The version of the export format; an import refuses a version it does not know (the hook for the versioning design of WG-6333). | layout-version: description: The last storage layout step applied to the source when it was exported. | generation: description: The writer generation of the tenant at the export (nonce and counter). | from-position: description: The journal position after which the export holds entries: 0 for a full export, the position already copied for a catch-up. | journal-position: description: The journal position the export is consistent at. | state-hash: description: The canonical hash of the tenant state at journal-position. | parts-hash: description: The hash over the content hashes of every part of the export (state, journal, events, file manifest, wrapped keys).").

type $RecFormatWriteVersion :: RecFormatWriteVersion(kind: str, write_version: u32, newest_known: u32, raised_by: option(adt(strata.types.ReleaseId, []))).
derive $RecFormatWriteVersion :: [eq, cmp].
type $RecFormatWriteVersionKey :: RecFormatWriteVersionKey(kind: str).
derive $RecFormatWriteVersionKey :: [eq, cmp].
note $RecFormatWriteVersion :: doc("record rec-format-write-version (Write version of a stored kind); owner control-plane; key [kind]; schemaVersion 1; scope platform; retention: For the life of the deployment.; fields: kind: description: The stored kind: record, event, outbox entry, journal entry, job, schedule, workflow run, export manifest. | write-version: description: The format version every binary writes for the kind (ARC-6332). | newest-known: description: The newest version the newest live release reads.").

type $RecWriterSwitch :: RecWriterSwitch(tenant_id: adt(strata.types.TenantId, []), release_id: adt(strata.types.ReleaseId, []), from_colour: adt(strata.types.ColourId, []), to_colour: adt(strata.types.ColourId, []), generation: str, wave: u32, state: str).
derive $RecWriterSwitch :: [eq, cmp].
type $RecWriterSwitchKey :: RecWriterSwitchKey(tenant_id: adt(strata.types.TenantId, []), release_id: adt(strata.types.ReleaseId, [])).
derive $RecWriterSwitchKey :: [eq, cmp].
note $RecWriterSwitch :: doc("record rec-writer-switch (Writer switch of a tenant); owner control-plane; key [tenant-id, release-id]; schemaVersion 1; scope platform; retention: As long as the release record it belongs to.; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | generation: description: The writer generation granted to the new colour at the fence. | wave: description: 0 for the canary set. | state: description: fenced, activated or abandoned; a restarted controller resumes a fenced switch (REL-6335).").

type $RecLayoutStep :: RecLayoutStep(tenant_id: adt(strata.types.TenantId, []), version: u32, name: str, phase: str, readable_by: str, applied_by: adt(strata.types.ReleaseId, []), applied_at: adt(strata.types.Timestamp, [])).
derive $RecLayoutStep :: [eq, cmp].
type $RecLayoutStepKey :: RecLayoutStepKey(tenant_id: adt(strata.types.TenantId, []), version: u32).
derive $RecLayoutStepKey :: [eq, cmp].
note $RecLayoutStep :: doc("record rec-layout-step (Layout step applied to a tenant); owner migration-job; key [tenant-id, version]; schemaVersion 1; scope platform; retention: Until the tenant is deleted (TEN-011).; fields: tenant-id: refersTo rec-tenant; onDelete cascade; constraints {maxLength=64, pattern=^[a-z][a-z0-9_]*$} | phase: description: expand, migrate or contract (MIG-6332). | readable-by: description: The oldest release that can still serve the tenant after this step (MIG-6332, MIG-6333).").

type $RecQuarantinedJob :: RecQuarantinedJob(job_id: adt(strata.types.JobId, []), raw: str, claimed_format_version: option(u32), error: str, quarantined_at: adt(strata.types.Timestamp, []), released_at: option(adt(strata.types.Timestamp, [])), discarded_by: option(adt(strata.types.PrincipalId, []))).
derive $RecQuarantinedJob :: [eq, cmp].
type $RecQuarantinedJobKey :: RecQuarantinedJobKey(job_id: adt(strata.types.JobId, [])).
derive $RecQuarantinedJobKey :: [eq, cmp].
note $RecQuarantinedJob :: doc("record rec-quarantined-job (Quarantined job); owner automation-worker; key [job-id]; schemaVersion 1; scope platform; retention: Until released, or for the retention of the job it held once discarded.; fields: raw: description: The stored bytes of the row, base64, as found.").
