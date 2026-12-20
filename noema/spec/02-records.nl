module strata.types.

type $RecTenant :: RecTenant(tenant_id: adt(strata.types.TenantId, []), state: adt(strata.types.TenantLifecycle, []), plan: adt(strata.types.PlanId, []), placement_id: adt(strata.types.PlacementId, []), database_created: option(bool), layout_applied: option(bool), template_installed: option(bool), activated: option(bool), flow_state: str, suspension_reason: option(adt(strata.types.TenantSuspensionReason, [])), provisioning_attempts: option(u64), expires_at: option(u64), forked_from: option(adt(strata.types.TenantId, [])), sandbox_starter_key: option(str)).
derive $RecTenant :: [eq, cmp].
type $RecTenantKey :: RecTenantKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecTenantKey :: [eq, cmp].
note $RecTenant :: doc("Record rec-tenant. Its specification facts are the typed value $spec_record_rec_tenant of 20-spec-sections.nl.").

type $RecPlacement :: RecPlacement(placement_id: adt(strata.types.PlacementId, []), cell: adt(strata.types.CellId, []), cluster: option(adt(strata.types.ClusterId, [])), region: adt(strata.types.RegionId, []), database: option(adt(strata.types.DatabaseId, [])), location: str, generation: option(str)).
derive $RecPlacement :: [eq, cmp].
type $RecPlacementKey :: RecPlacementKey(placement_id: adt(strata.types.PlacementId, [])).
derive $RecPlacementKey :: [eq, cmp].
note $RecPlacement :: doc("Record rec-placement. Its specification facts are the typed value $spec_record_rec_placement of 20-spec-sections.nl.").

type $RecDomainBinding :: RecDomainBinding(host: adt(strata.types.Host, []), tenant_id: adt(strata.types.TenantId, []), certificate_state: adt(strata.types.CertificateState, []), taken_down: option(bool), binding_state: adt(strata.types.DomainBindingState, []), proof_method: adt(strata.types.DomainProofMethod, []), proof_token_hash: adt(strata.types.Hash, []), proof_expires_at: option(adt(strata.types.Timestamp, [])), approved: bool, primary: bool, not_after: option(adt(strata.types.Timestamp, [])), last_verified_at: option(adt(strata.types.Timestamp, [])), failed_lookups: option(u32), removed_at: option(adt(strata.types.Timestamp, []))).
derive $RecDomainBinding :: [eq, cmp].
type $RecDomainBindingKey :: RecDomainBindingKey(host: adt(strata.types.Host, [])).
derive $RecDomainBindingKey :: [eq, cmp].
note $RecDomainBinding :: doc("Record rec-domain-binding. Its specification facts are the typed value $spec_record_rec_domain_binding of 20-spec-sections.nl.").

type $RecWakeEntry :: RecWakeEntry(tenant_id: adt(strata.types.TenantId, []), due_at: adt(strata.types.Timestamp, [])).
derive $RecWakeEntry :: [eq, cmp].
type $RecWakeEntryKey :: RecWakeEntryKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecWakeEntryKey :: [eq, cmp].
note $RecWakeEntry :: doc("Record rec-wake-entry. Its specification facts are the typed value $spec_record_rec_wake_entry of 20-spec-sections.nl.").

type $RecPrincipal :: RecPrincipal(principal_id: adt(strata.types.PrincipalId, []), kind: adt(strata.types.PrincipalKind, []), state: adt(strata.types.PrincipalState, []), display_name: adt(strata.types.DisplayName, []), email: adt(strata.types.EmailAddress, [])).
derive $RecPrincipal :: [eq, cmp].
type $RecPrincipalKey :: RecPrincipalKey(principal_id: adt(strata.types.PrincipalId, [])).
derive $RecPrincipalKey :: [eq, cmp].
note $RecPrincipal :: doc("Record rec-principal. Its specification facts are the typed value $spec_record_rec_principal of 20-spec-sections.nl.").

type $RecCredential :: RecCredential(credential_id: adt(strata.types.CredentialId, []), principal_id: adt(strata.types.PrincipalId, []), kind: adt(strata.types.CredentialKind, []), secret_hash: adt(strata.types.Hash, [])).
derive $RecCredential :: [eq, cmp].
type $RecCredentialKey :: RecCredentialKey(credential_id: adt(strata.types.CredentialId, [])).
derive $RecCredentialKey :: [eq, cmp].
note $RecCredential :: doc("Record rec-credential. Its specification facts are the typed value $spec_record_rec_credential of 20-spec-sections.nl.").

type $RecIdentityLink :: RecIdentityLink(link_id: adt(strata.types.LinkId, []), principal_id: adt(strata.types.PrincipalId, []), provider_id: adt(strata.types.ProviderId, []), external_subject: adt(strata.types.ExternalSubject, [])).
derive $RecIdentityLink :: [eq, cmp].
type $RecIdentityLinkKey :: RecIdentityLinkKey(link_id: adt(strata.types.LinkId, [])).
derive $RecIdentityLinkKey :: [eq, cmp].
note $RecIdentityLink :: doc("Record rec-identity-link. Its specification facts are the typed value $spec_record_rec_identity_link of 20-spec-sections.nl.").

type $RecProviderConfig :: RecProviderConfig(provider_id: adt(strata.types.ProviderId, []), protocol: adt(strata.types.ProviderProtocol, []), issuer: adt(strata.types.Url, []), email_domain: adt(strata.types.Domain, []), client_secret: adt(strata.types.WrappedSecret, [])).
type $RecProviderConfigKey :: RecProviderConfigKey(provider_id: adt(strata.types.ProviderId, [])).
derive $RecProviderConfigKey :: [eq, cmp].
note $RecProviderConfig :: doc("Record rec-provider-config. Its specification facts are the typed value $spec_record_rec_provider_config of 20-spec-sections.nl.").

type $RecSession :: RecSession(session_id: adt(strata.types.SessionId, []), principal_id: adt(strata.types.PrincipalId, []), secret_hash: adt(strata.types.Hash, []), authenticated_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), revoked_at: option(adt(strata.types.Timestamp, [])), revoked: option(bool), state: str).
derive $RecSession :: [eq, cmp].
type $RecSessionKey :: RecSessionKey(session_id: adt(strata.types.SessionId, [])).
derive $RecSessionKey :: [eq, cmp].
note $RecSession :: doc("Record rec-session. Its specification facts are the typed value $spec_record_rec_session of 20-spec-sections.nl.").

type $RecChallenge :: RecChallenge(challenge_id: adt(strata.types.ChallengeId, []), kind: adt(strata.types.ChallengeKind, []), token_hash: adt(strata.types.Hash, []), principal_id: adt(strata.types.PrincipalId, []), browser_binding: adt(strata.types.Hash, []), expires_at: adt(strata.types.Timestamp, []), consumed: bool, state: str, sessions: option(u32), expected_state: option(str), federated_sessions: option(u32)).
derive $RecChallenge :: [eq, cmp].
type $RecChallengeKey :: RecChallengeKey(challenge_id: adt(strata.types.ChallengeId, [])).
derive $RecChallengeKey :: [eq, cmp].
note $RecChallenge :: doc("Record rec-challenge. Its specification facts are the typed value $spec_record_rec_challenge of 20-spec-sections.nl.").

type $RecGrant :: RecGrant(grant_id: adt(strata.types.GrantId, []), principal_id: adt(strata.types.PrincipalId, []), delegator: option(adt(strata.types.PrincipalId, [])), scopes: array(str), revoked_at: option(adt(strata.types.Timestamp, [])), expires_at: adt(strata.types.Timestamp, [])).
derive $RecGrant :: [eq, cmp].
type $RecGrantKey :: RecGrantKey(grant_id: adt(strata.types.GrantId, [])).
derive $RecGrantKey :: [eq, cmp].
note $RecGrant :: doc("Record rec-grant. Its specification facts are the typed value $spec_record_rec_grant of 20-spec-sections.nl.").

type $RecEvent :: RecEvent(seq: u64, revision: u64, body: adt(strata.types.EventBody, []), actor: adt(strata.types.PrincipalId, []), correlation: adt(strata.types.CorrelationId, []), pending: option(bool), state: str, format_version: option(u32)).
type $RecEventKey :: RecEventKey(seq: u64).
derive $RecEventKey :: [eq, cmp].
note $RecEvent :: doc("Record rec-event. Its specification facts are the typed value $spec_record_rec_event of 20-spec-sections.nl.").

type $RecJob :: RecJob(job_id: adt(strata.types.JobId, []), due_at: adt(strata.types.Timestamp, []), state: adt(strata.types.JobState, []), attempt: u64, lease_token: u64, idempotency_key: str, completions: option(u32), accepted_token: option(u64), errors: option(u32), failed_at: option(adt(strata.types.Timestamp, [])), gap: option(i64), prev_gap: option(i64), offered_at: option(adt(strata.types.Timestamp, [])), cancelled: option(bool), attempts_at_cancel: option(u64), failed: option(bool), format_version: option(u32)).
derive $RecJob :: [eq, cmp].
type $RecJobKey :: RecJobKey(job_id: adt(strata.types.JobId, [])).
derive $RecJobKey :: [eq, cmp].
note $RecJob :: doc("Record rec-job. Its specification facts are the typed value $spec_record_rec_job of 20-spec-sections.nl.").

type $RecSchedule :: RecSchedule(schedule_id: adt(strata.types.ScheduleId, []), rule: adt(strata.types.Recurrence, []), paused: bool, next_due: adt(strata.types.Timestamp, []), created: option(u64), completions: option(u64), created_at_pause: option(u64)).
derive $RecSchedule :: [eq, cmp].
type $RecScheduleKey :: RecScheduleKey(schedule_id: adt(strata.types.ScheduleId, [])).
derive $RecScheduleKey :: [eq, cmp].
note $RecSchedule :: doc("Record rec-schedule. Its specification facts are the typed value $spec_record_rec_schedule of 20-spec-sections.nl.").

type $RecWorkflowRun :: RecWorkflowRun(run_id: adt(strata.types.RunId, []), workflow: adt(strata.types.WorkflowId, []), state: adt(strata.types.RunState, []), step: u64, executions: option(u64), completed: option(u64), compensated: option(u64), last_comp: option(u64), prev_comp: option(u64), permitted_approvals: option(u32), refused_approvals: option(u32), trigger: option(adt(strata.types.TriggerId, [])), event_seq: option(u64), definition_version: option(u64), hop: option(u64), current_step: option(adt(strata.types.StepName, [])), caused_by: option(adt(strata.types.PrincipalId, [])), on_behalf_of: option(adt(strata.types.PrincipalId, [])), started_at: option(adt(strata.types.Timestamp, [])), ended_at: option(adt(strata.types.Timestamp, [])), error: option(str)).
derive $RecWorkflowRun :: [eq, cmp].
type $RecWorkflowRunKey :: RecWorkflowRunKey(run_id: adt(strata.types.RunId, [])).
derive $RecWorkflowRunKey :: [eq, cmp].
note $RecWorkflowRun :: doc("Record rec-workflow-run. Its specification facts are the typed value $spec_record_rec_workflow_run of 20-spec-sections.nl.").

type $RecAuditEntry :: RecAuditEntry(seq: u64, actor: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), action: str, outcome: str, correlation: adt(strata.types.CorrelationId, []), previous_hash: option(adt(strata.types.Hash, [])), target: str, entry_hash: adt(strata.types.Hash, [])).
derive $RecAuditEntry :: [eq, cmp].
type $RecAuditEntryKey :: RecAuditEntryKey(seq: u64).
derive $RecAuditEntryKey :: [eq, cmp].
note $RecAuditEntry :: doc("Record rec-audit-entry. Its specification facts are the typed value $spec_record_rec_audit_entry of 20-spec-sections.nl.").

type $RecPlatformAuditEntry :: RecPlatformAuditEntry(seq: u64, actor: adt(strata.types.PrincipalId, []), action: str, outcome: str, correlation: adt(strata.types.CorrelationId, []), previous_hash: option(adt(strata.types.Hash, [])), tenant: option(adt(strata.types.TenantId, [])), target: str, entry_hash: adt(strata.types.Hash, [])).
derive $RecPlatformAuditEntry :: [eq, cmp].
type $RecPlatformAuditEntryKey :: RecPlatformAuditEntryKey(seq: u64).
derive $RecPlatformAuditEntryKey :: [eq, cmp].
note $RecPlatformAuditEntry :: doc("Record rec-platform-audit-entry. Its specification facts are the typed value $spec_record_rec_platform_audit_entry of 20-spec-sections.nl.").

type $RecProposal :: RecProposal(proposal_id: adt(strata.types.ProposalId, []), author: adt(strata.types.PrincipalId, []), approver: option(adt(strata.types.PrincipalId, [])), change: adt(strata.types.ChangeSetText, []), projected_at_revision: u64, state: adt(strata.types.ProposalState, []), risky: option(bool), projected: option(bool), cleared: option(bool), applied: option(bool), flow_state: str, approval_state: str).
derive $RecProposal :: [eq, cmp].
type $RecProposalKey :: RecProposalKey(proposal_id: adt(strata.types.ProposalId, [])).
derive $RecProposalKey :: [eq, cmp].
note $RecProposal :: doc("Record rec-proposal. Its specification facts are the typed value $spec_record_rec_proposal of 20-spec-sections.nl.").

type $RecCnvConversation :: RecCnvConversation(conversation_id: adt(strata.types.ConversationId, []), principal_id: adt(strata.types.PrincipalId, []), started_at: adt(strata.types.Timestamp, []), state: adt(strata.types.ConversationState, [])).
derive $RecCnvConversation :: [eq, cmp].
type $RecCnvConversationKey :: RecCnvConversationKey(conversation_id: adt(strata.types.ConversationId, [])).
derive $RecCnvConversationKey :: [eq, cmp].
note $RecCnvConversation :: doc("Record rec-cnv-conversation. Its specification facts are the typed value $spec_record_rec_cnv_conversation of 20-spec-sections.nl.").

type $RecCnvTurn :: RecCnvTurn(turn_id: adt(strata.types.TurnId, []), conversation_id: adt(strata.types.ConversationId, []), actor: adt(strata.types.PrincipalId, []), body: adt(strata.types.StructuredBlocks, []), state: adt(strata.types.TurnState, []), correlation: adt(strata.types.CorrelationId, [])).
derive $RecCnvTurn :: [eq, cmp].
type $RecCnvTurnKey :: RecCnvTurnKey(turn_id: adt(strata.types.TurnId, [])).
derive $RecCnvTurnKey :: [eq, cmp].
note $RecCnvTurn :: doc("Record rec-cnv-turn. Its specification facts are the typed value $spec_record_rec_cnv_turn of 20-spec-sections.nl.").

type $RecCnvPendingAction :: RecCnvPendingAction(pending_id: adt(strata.types.PendingId, []), conversation_id: adt(strata.types.ConversationId, []), person: adt(strata.types.PrincipalId, []), assistant: adt(strata.types.PrincipalId, []), change: adt(strata.types.ChangeSetText, []), projected_at_revision: u64, state: adt(strata.types.PendingActionState, []), proposal_id: option(adt(strata.types.ProposalId, [])), previewed: option(bool), confirmed: option(bool), applied: option(bool), flow_state: str).
derive $RecCnvPendingAction :: [eq, cmp].
type $RecCnvPendingActionKey :: RecCnvPendingActionKey(pending_id: adt(strata.types.PendingId, [])).
derive $RecCnvPendingActionKey :: [eq, cmp].
note $RecCnvPendingAction :: doc("Record rec-cnv-pending-action. Its specification facts are the typed value $spec_record_rec_cnv_pending_action of 20-spec-sections.nl.").

type $RecCnvOperation :: RecCnvOperation(operation_id: str, permitted: bool, applied: bool, state: str).
derive $RecCnvOperation :: [eq, cmp].
type $RecCnvOperationKey :: RecCnvOperationKey(operation_id: str).
derive $RecCnvOperationKey :: [eq, cmp].
note $RecCnvOperation :: doc("Record rec-cnv-operation. Its specification facts are the typed value $spec_record_rec_cnv_operation of 20-spec-sections.nl.").

type $RecConsentRecord :: RecConsentRecord(consent_id: adt(strata.types.ConsentId, []), subject: adt(strata.types.VisitorId, []), purpose: str, decision: adt(strata.types.ConsentDecision, []), text_shown: adt(strata.types.Text, []), decided_at: adt(strata.types.Timestamp, [])).
derive $RecConsentRecord :: [eq, cmp].
type $RecConsentRecordKey :: RecConsentRecordKey(consent_id: adt(strata.types.ConsentId, [])).
derive $RecConsentRecordKey :: [eq, cmp].
note $RecConsentRecord :: doc("Record rec-consent-record. Its specification facts are the typed value $spec_record_rec_consent_record of 20-spec-sections.nl.").

type $RecLogLine :: RecLogLine(log_id: adt(strata.types.LogId, []), signal: adt(strata.types.SignalKind, []), tenant_id: adt(strata.types.TenantId, []), correlation: adt(strata.types.CorrelationId, []), event_code: str, client_address: adt(strata.types.IpAddress, [])).
derive $RecLogLine :: [eq, cmp].
type $RecLogLineKey :: RecLogLineKey(log_id: adt(strata.types.LogId, [])).
derive $RecLogLineKey :: [eq, cmp].
note $RecLogLine :: doc("Record rec-log-line. Its specification facts are the typed value $spec_record_rec_log_line of 20-spec-sections.nl.").

type $RecCdnAccessLog :: RecCdnAccessLog(request_id: adt(strata.types.RequestId, []), host: adt(strata.types.Host, []), path: str, client_address: adt(strata.types.IpAddress, []), status: u16, at: adt(strata.types.Timestamp, [])).
derive $RecCdnAccessLog :: [eq, cmp].
type $RecCdnAccessLogKey :: RecCdnAccessLogKey(request_id: adt(strata.types.RequestId, [])).
derive $RecCdnAccessLogKey :: [eq, cmp].
note $RecCdnAccessLog :: doc("Record rec-cdn-access-log. Its specification facts are the typed value $spec_record_rec_cdn_access_log of 20-spec-sections.nl.").

type $RecJobAttempt :: RecJobAttempt(job_id: adt(strata.types.JobId, []), attempt: u64, started_at: adt(strata.types.Timestamp, []), outcome: adt(strata.types.JobAttemptOutcome, []), error_text: adt(strata.types.Text, [])).
derive $RecJobAttempt :: [eq, cmp].
type $RecJobAttemptKey :: RecJobAttemptKey(job_id: adt(strata.types.JobId, []), attempt: u64).
derive $RecJobAttemptKey :: [eq, cmp].
note $RecJobAttempt :: doc("Record rec-job-attempt. Its specification facts are the typed value $spec_record_rec_job_attempt of 20-spec-sections.nl.").

type $RecEffectRecord :: RecEffectRecord(idempotency_key: str, step: str, target: adt(strata.types.AddressText, []), outcome: str, sent_at: adt(strata.types.Timestamp, []), runs: option(u32), run_state: str, delivered_k1: option(u64), delivered_k2: option(u64)).
derive $RecEffectRecord :: [eq, cmp].
type $RecEffectRecordKey :: RecEffectRecordKey(idempotency_key: str).
derive $RecEffectRecordKey :: [eq, cmp].
note $RecEffectRecord :: doc("Record rec-effect-record. Its specification facts are the typed value $spec_record_rec_effect_record of 20-spec-sections.nl.").

type $RecSubjectKey :: RecSubjectKey(key_id: adt(strata.types.KeyId, []), subject: adt(strata.types.PrincipalId, []), wrapped_key: adt(strata.types.WrappedSecret, []), state: adt(strata.types.SubjectKeyState, []), destroyed_at: option(adt(strata.types.Timestamp, [])), key_state: option(str)).
type $RecSubjectKeyKey :: RecSubjectKeyKey(key_id: adt(strata.types.KeyId, [])).
derive $RecSubjectKeyKey :: [eq, cmp].
note $RecSubjectKey :: doc("Record rec-subject-key. Its specification facts are the typed value $spec_record_rec_subject_key of 20-spec-sections.nl.").

type $RecSubprocessor :: RecSubprocessor(subprocessor_id: adt(strata.types.SubprocessorId, []), name: adt(strata.types.Text, []), role: str, region: adt(strata.types.RegionId, []), data_categories: array(str), transfer_basis: adt(strata.types.Text, [])).
derive $RecSubprocessor :: [eq, cmp].
type $RecSubprocessorKey :: RecSubprocessorKey(subprocessor_id: adt(strata.types.SubprocessorId, [])).
derive $RecSubprocessorKey :: [eq, cmp].
note $RecSubprocessor :: doc("Record rec-subprocessor. Its specification facts are the typed value $spec_record_rec_subprocessor of 20-spec-sections.nl.").

type $RecRestriction :: RecRestriction(principal_id: adt(strata.types.PrincipalId, []), restricted_since: adt(strata.types.Timestamp, []), reason: adt(strata.types.Text, [])).
derive $RecRestriction :: [eq, cmp].
type $RecRestrictionKey :: RecRestrictionKey(principal_id: adt(strata.types.PrincipalId, [])).
derive $RecRestrictionKey :: [eq, cmp].
note $RecRestriction :: doc("Record rec-restriction. Its specification facts are the typed value $spec_record_rec_restriction of 20-spec-sections.nl.").

type $RecLegalHold :: RecLegalHold(hold_id: adt(strata.types.HoldId, []), subject: option(adt(strata.types.PrincipalId, [])), object: option(str), set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, []), reason: adt(strata.types.Text, []), released_at: option(adt(strata.types.Timestamp, [])), record: option(adt(strata.types.RecordId, [])), query: option(str)).
derive $RecLegalHold :: [eq, cmp].
type $RecLegalHoldKey :: RecLegalHoldKey(hold_id: adt(strata.types.HoldId, [])).
derive $RecLegalHoldKey :: [eq, cmp].
note $RecLegalHold :: doc("Record rec-legal-hold. Its specification facts are the typed value $spec_record_rec_legal_hold of 20-spec-sections.nl.").

type $RecAccessGrant :: RecAccessGrant(grant_id: adt(strata.types.GrantId, []), operator: adt(strata.types.PrincipalId, []), issued_by: adt(strata.types.PrincipalId, []), purpose: adt(strata.types.Text, []), expires_at: adt(strata.types.Timestamp, []), withdrawn_at: option(adt(strata.types.Timestamp, [])), shown_to_tenant: bool, scope: array(str)).
derive $RecAccessGrant :: [eq, cmp].
type $RecAccessGrantKey :: RecAccessGrantKey(grant_id: adt(strata.types.GrantId, [])).
derive $RecAccessGrantKey :: [eq, cmp].
note $RecAccessGrant :: doc("Record rec-access-grant. Its specification facts are the typed value $spec_record_rec_access_grant of 20-spec-sections.nl.").

type $RecFileBytes :: RecFileBytes(content_hash: adt(strata.types.Hash, []), public_bytes: bytes, private_bytes: bytes, uploaded_by: adt(strata.types.PrincipalId, [])).
type $RecFileBytesKey :: RecFileBytesKey(content_hash: adt(strata.types.Hash, [])).
derive $RecFileBytesKey :: [eq, cmp].
note $RecFileBytes :: doc("Record rec-file-bytes. Its specification facts are the typed value $spec_record_rec_file_bytes of 20-spec-sections.nl.").

type $RecContentToken :: RecContentToken(token_name: str, expression: adt(strata.types.Expression, []), fallback: adt(strata.types.Text, []), description: adt(strata.types.Text, [])).
derive $RecContentToken :: [eq, cmp].
type $RecContentTokenKey :: RecContentTokenKey(token_name: str).
derive $RecContentTokenKey :: [eq, cmp].
note $RecContentToken :: doc("Record rec-content-token. Its specification facts are the typed value $spec_record_rec_content_token of 20-spec-sections.nl.").

type $RecMailTemplate :: RecMailTemplate(template_id: adt(strata.types.TemplateId, []), subject: adt(strata.types.Text, []), blocks: adt(strata.types.StructuredBlocks, [])).
derive $RecMailTemplate :: [eq, cmp].
type $RecMailTemplateKey :: RecMailTemplateKey(template_id: adt(strata.types.TemplateId, [])).
derive $RecMailTemplateKey :: [eq, cmp].
note $RecMailTemplate :: doc("Record rec-mail-template. Its specification facts are the typed value $spec_record_rec_mail_template of 20-spec-sections.nl.").

type $RecMailMessage :: RecMailMessage(message_id: adt(strata.types.MessageId, []), idempotency_key: str, recipient: adt(strata.types.PrincipalId, []), address: adt(strata.types.EmailAddress, []), template_id: adt(strata.types.TemplateId, []), state: adt(strata.types.MessageState, []), attempts: u64, provider_reference: option(str), credential_reads: option(u64), fail_reason: option(str), attempts_at_fail: option(u64), category: option(adt(strata.types.MessageCategoryId, [])), allowance_class: option(adt(strata.types.AllowanceClass, [])), send_id: option(adt(strata.types.SendId, [])), reference: option(adt(strata.types.SendReference, []))).
derive $RecMailMessage :: [eq, cmp].
type $RecMailMessageKey :: RecMailMessageKey(message_id: adt(strata.types.MessageId, [])).
derive $RecMailMessageKey :: [eq, cmp].
note $RecMailMessage :: doc("Record rec-mail-message. Its specification facts are the typed value $spec_record_rec_mail_message of 20-spec-sections.nl.").

type $RecMailSuppression :: RecMailSuppression(address_hash: adt(strata.types.Hash, []), category: adt(strata.types.Text, []), reason: adt(strata.types.SuppressionReason, []), recorded_at: adt(strata.types.Timestamp, [])).
derive $RecMailSuppression :: [eq, cmp].
type $RecMailSuppressionKey :: RecMailSuppressionKey(address_hash: adt(strata.types.Hash, []), category: adt(strata.types.Text, [])).
derive $RecMailSuppressionKey :: [eq, cmp].
note $RecMailSuppression :: doc("Record rec-mail-suppression. Its specification facts are the typed value $spec_record_rec_mail_suppression of 20-spec-sections.nl.").

type $RecSenderDomain :: RecSenderDomain(domain: adt(strata.types.Domain, []), state: adt(strata.types.DomainState, []), proved_at: option(adt(strata.types.Timestamp, [])), signing_key: adt(strata.types.WrappedSecret, []), last_from: option(str), last_signed_by: option(str)).
type $RecSenderDomainKey :: RecSenderDomainKey(domain: adt(strata.types.Domain, [])).
derive $RecSenderDomainKey :: [eq, cmp].
note $RecSenderDomain :: doc("Record rec-sender-domain. Its specification facts are the typed value $spec_record_rec_sender_domain of 20-spec-sections.nl.").

type $RecReleaseRecord :: RecReleaseRecord(release_id: adt(strata.types.ReleaseId, []), environment: adt(strata.types.EnvironmentId, []), commit: str, image_digests: array(str), author: adt(strata.types.PrincipalId, []), approvers: array(adt(strata.types.PrincipalId, [])), gate_results: array(str), rollback_class: adt(strata.types.RollbackClass, []), live_colour: adt(strata.types.ColourId, []), state: adt(strata.types.ReleaseState, []), gated: option(bool), approval_count: option(u32), live: option(bool), approver: option(adt(strata.types.PrincipalId, []))).
derive $RecReleaseRecord :: [eq, cmp].
type $RecReleaseRecordKey :: RecReleaseRecordKey(release_id: adt(strata.types.ReleaseId, [])).
derive $RecReleaseRecordKey :: [eq, cmp].
note $RecReleaseRecord :: doc("Record rec-release-record. Its specification facts are the typed value $spec_record_rec_release_record of 20-spec-sections.nl.").

type $RecRollingChange :: RecRollingChange(release_id: adt(strata.types.ReleaseId, []), oldRunning: bool, newFormat: bool, state: str).
derive $RecRollingChange :: [eq, cmp].
type $RecRollingChangeKey :: RecRollingChangeKey(release_id: adt(strata.types.ReleaseId, [])).
derive $RecRollingChangeKey :: [eq, cmp].
note $RecRollingChange :: doc("Record rec-rolling-change. Its specification facts are the typed value $spec_record_rec_rolling_change of 20-spec-sections.nl.").

type $RecPlatformEnvironment :: RecPlatformEnvironment(environment_id: adt(strata.types.EnvironmentId, []), kind: adt(strata.types.EnvironmentKind, []), account: str, region: adt(strata.types.RegionId, []), definition_commit: str, live_colour: adt(strata.types.ColourId, []), green_verified: bool, green_withdrawn: bool, state: str).
derive $RecPlatformEnvironment :: [eq, cmp].
type $RecPlatformEnvironmentKey :: RecPlatformEnvironmentKey(environment_id: adt(strata.types.EnvironmentId, [])).
derive $RecPlatformEnvironmentKey :: [eq, cmp].
note $RecPlatformEnvironment :: doc("Record rec-platform-environment. Its specification facts are the typed value $spec_record_rec_platform_environment of 20-spec-sections.nl.").

type $RecMigrationRun :: RecMigrationRun(run_id: adt(strata.types.RunId, []), tenant_id: adt(strata.types.TenantId, []), change: adt(strata.types.MigrationId, []), cursor: u64, state: adt(strata.types.MigrationState, []), started_by: adt(strata.types.PrincipalId, [])).
derive $RecMigrationRun :: [eq, cmp].
type $RecMigrationRunKey :: RecMigrationRunKey(run_id: adt(strata.types.RunId, [])).
derive $RecMigrationRunKey :: [eq, cmp].
note $RecMigrationRun :: doc("Record rec-migration-run. Its specification facts are the typed value $spec_record_rec_migration_run of 20-spec-sections.nl.").

type $RecTenantMove :: RecTenantMove(move_id: adt(strata.types.MoveId, []), tenant_id: adt(strata.types.TenantId, []), source_placement: adt(strata.types.PlacementId, []), target_placement: adt(strata.types.PlacementId, []), state: adt(strata.types.MoveState, []), source_hash: adt(strata.types.Hash, []), target_hash: adt(strata.types.Hash, []), frozen_at: option(adt(strata.types.Timestamp, [])), frozen: option(bool), source_version: option(u64), target_version: option(u64), matched: option(bool), switched: option(bool)).
derive $RecTenantMove :: [eq, cmp].
type $RecTenantMoveKey :: RecTenantMoveKey(move_id: adt(strata.types.MoveId, [])).
derive $RecTenantMoveKey :: [eq, cmp].
note $RecTenantMove :: doc("Record rec-tenant-move. Its specification facts are the typed value $spec_record_rec_tenant_move of 20-spec-sections.nl.").

type $RecFile :: RecFile(content_hash: adt(strata.types.Hash, []), size: u64, media_type: str).
derive $RecFile :: [eq, cmp].
type $RecFileKey :: RecFileKey(content_hash: adt(strata.types.Hash, [])).
derive $RecFileKey :: [eq, cmp].
note $RecFile :: doc("Record rec-file. Its specification facts are the typed value $spec_record_rec_file of 20-spec-sections.nl.").

type $RecInboxItem :: RecInboxItem(item_id: adt(strata.types.Identifier, []), recipient: adt(strata.types.PrincipalId, []), record_ref: adt(strata.types.Reference, []), state: adt(strata.types.Text, []), created_at: adt(strata.types.Timestamp, []), body: adt(strata.types.Text, []), topic: adt(strata.types.Text, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, [])), read_at: option(adt(strata.types.Timestamp, []))).
derive $RecInboxItem :: [eq, cmp].
type $RecInboxItemKey :: RecInboxItemKey(item_id: adt(strata.types.Identifier, [])).
derive $RecInboxItemKey :: [eq, cmp].
note $RecInboxItem :: doc("Record rec-inbox-item. Its specification facts are the typed value $spec_record_rec_inbox_item of 20-spec-sections.nl.").

type $RecSubscription :: RecSubscription(subscription_id: adt(strata.types.Identifier, []), subscriber: adt(strata.types.PrincipalId, []), topic: adt(strata.types.Text, []), channel: adt(strata.types.Text, [])).
derive $RecSubscription :: [eq, cmp].
type $RecSubscriptionKey :: RecSubscriptionKey(subscription_id: adt(strata.types.Identifier, [])).
derive $RecSubscriptionKey :: [eq, cmp].
note $RecSubscription :: doc("Record rec-subscription. Its specification facts are the typed value $spec_record_rec_subscription of 20-spec-sections.nl.").

type $RecWebhookSubscription :: RecWebhookSubscription(subscription_id: adt(strata.types.Identifier, []), endpoint: adt(strata.types.Text, []), secret_sealed: adt(strata.types.Secret, []), state: adt(strata.types.Text, [])).
type $RecWebhookSubscriptionKey :: RecWebhookSubscriptionKey(subscription_id: adt(strata.types.Identifier, [])).
derive $RecWebhookSubscriptionKey :: [eq, cmp].
note $RecWebhookSubscription :: doc("Record rec-webhook-subscription. Its specification facts are the typed value $spec_record_rec_webhook_subscription of 20-spec-sections.nl.").

type $RecConnectorSecret :: RecConnectorSecret(secret_id: adt(strata.types.Identifier, []), sealed_value: adt(strata.types.Secret, []), connector: adt(strata.types.Text, [])).
type $RecConnectorSecretKey :: RecConnectorSecretKey(secret_id: adt(strata.types.Identifier, [])).
derive $RecConnectorSecretKey :: [eq, cmp].
note $RecConnectorSecret :: doc("Record rec-connector-secret. Its specification facts are the typed value $spec_record_rec_connector_secret of 20-spec-sections.nl.").

type $RecDeliveryKey :: RecDeliveryKey(key_id: adt(strata.types.Identifier, []), site: adt(strata.types.Text, []), audience_class: adt(strata.types.Text, []), secret_hash: adt(strata.types.Hash, []), revoked_at: option(adt(strata.types.Timestamp, []))).
derive $RecDeliveryKey :: [eq, cmp].
type $RecDeliveryKeyKey :: RecDeliveryKeyKey(key_id: adt(strata.types.Identifier, [])).
derive $RecDeliveryKeyKey :: [eq, cmp].
note $RecDeliveryKey :: doc("Record rec-delivery-key. Its specification facts are the typed value $spec_record_rec_delivery_key of 20-spec-sections.nl.").

type $RecForm :: RecForm(form_id: adt(strata.types.FormId, []), definition: adt(strata.types.Text, []), notice_subscriptions: adt(strata.types.Text, [])).
derive $RecForm :: [eq, cmp].
type $RecFormKey :: RecFormKey(form_id: adt(strata.types.FormId, [])).
derive $RecFormKey :: [eq, cmp].
note $RecForm :: doc("Record rec-form. Its specification facts are the typed value $spec_record_rec_form of 20-spec-sections.nl.").

type $RecRedirect :: RecRedirect(from_address: adt(strata.types.Text, []), to_address: adt(strata.types.Text, []), created_by: adt(strata.types.PrincipalId, [])).
derive $RecRedirect :: [eq, cmp].
type $RecRedirectKey :: RecRedirectKey(from_address: adt(strata.types.Text, [])).
derive $RecRedirectKey :: [eq, cmp].
note $RecRedirect :: doc("Record rec-redirect. Its specification facts are the typed value $spec_record_rec_redirect of 20-spec-sections.nl.").

type $RecFeatureFlag :: RecFeatureFlag(flag_id: adt(strata.types.Identifier, []), tenant_id: adt(strata.types.TenantId, []), enabled: bool, release_id: adt(strata.types.Text, [])).
derive $RecFeatureFlag :: [eq, cmp].
type $RecFeatureFlagKey :: RecFeatureFlagKey(flag_id: adt(strata.types.Identifier, []), tenant_id: adt(strata.types.TenantId, [])).
derive $RecFeatureFlagKey :: [eq, cmp].
note $RecFeatureFlag :: doc("Record rec-feature-flag. Its specification facts are the typed value $spec_record_rec_feature_flag of 20-spec-sections.nl.").

type $RecPlan :: RecPlan(plan_id: adt(strata.types.Identifier, []), tenant_id: adt(strata.types.TenantId, []), quotas: adt(strata.types.Text, []), grace_period: adt(strata.types.Text, [])).
derive $RecPlan :: [eq, cmp].
type $RecPlanKey :: RecPlanKey(plan_id: adt(strata.types.Identifier, [])).
derive $RecPlanKey :: [eq, cmp].
note $RecPlan :: doc("Record rec-plan. Its specification facts are the typed value $spec_record_rec_plan of 20-spec-sections.nl.").

type $RecUsageMeter :: RecUsageMeter(tenant_id: adt(strata.types.TenantId, []), measure: adt(strata.types.Text, []), window: adt(strata.types.Text, []), value: u64).
derive $RecUsageMeter :: [eq, cmp].
type $RecUsageMeterKey :: RecUsageMeterKey(tenant_id: adt(strata.types.TenantId, []), measure: adt(strata.types.Text, []), window: adt(strata.types.Text, [])).
derive $RecUsageMeterKey :: [eq, cmp].
note $RecUsageMeter :: doc("Record rec-usage-meter. Its specification facts are the typed value $spec_record_rec_usage_meter of 20-spec-sections.nl.").

type $RecErasureReceipt :: RecErasureReceipt(request_id: adt(strata.types.Identifier, []), principal_id: adt(strata.types.PrincipalId, []), record_ref: adt(strata.types.Reference, []), copy_ref: adt(strata.types.Reference, []), erasure_point: adt(strata.types.Text, []), at: adt(strata.types.Timestamp, [])).
derive $RecErasureReceipt :: [eq, cmp].
type $RecErasureReceiptKey :: RecErasureReceiptKey(request_id: adt(strata.types.Identifier, [])).
derive $RecErasureReceiptKey :: [eq, cmp].
note $RecErasureReceipt :: doc("Record rec-erasure-receipt. Its specification facts are the typed value $spec_record_rec_erasure_receipt of 20-spec-sections.nl.").

type $RecLimitCounter :: RecLimitCounter(limit_key: str, failures: u64, closed_at: option(adt(strata.types.Timestamp, [])), throttle_state: str, failures_a: option(u64), failures_b: option(u64)).
derive $RecLimitCounter :: [eq, cmp].
type $RecLimitCounterKey :: RecLimitCounterKey(limit_key: str).
derive $RecLimitCounterKey :: [eq, cmp].
note $RecLimitCounter :: doc("Record rec-limit-counter. Its specification facts are the typed value $spec_record_rec_limit_counter of 20-spec-sections.nl.").

type $RecCopyEntry :: RecCopyEntry(copy_ref: adt(strata.types.Reference, []), erased: bool, erased_at: option(adt(strata.types.Timestamp, [])), held: bool, state: str).
derive $RecCopyEntry :: [eq, cmp].
type $RecCopyEntryKey :: RecCopyEntryKey(copy_ref: adt(strata.types.Reference, [])).
derive $RecCopyEntryKey :: [eq, cmp].
note $RecCopyEntry :: doc("Record rec-copy-entry. Its specification facts are the typed value $spec_record_rec_copy_entry of 20-spec-sections.nl.").

type $RecTriggerChain :: RecTriggerChain(correlation: adt(strata.types.CorrelationId, []), accepted: u64).
derive $RecTriggerChain :: [eq, cmp].
type $RecTriggerChainKey :: RecTriggerChainKey(correlation: adt(strata.types.CorrelationId, [])).
derive $RecTriggerChainKey :: [eq, cmp].
note $RecTriggerChain :: doc("Record rec-trigger-chain. Its specification facts are the typed value $spec_record_rec_trigger_chain of 20-spec-sections.nl.").

type $RecSessionCopy :: RecSessionCopy(session_id: adt(strata.types.SessionId, []), checked_at: adt(strata.types.Timestamp, []), valid: option(bool), session_state: str, checked: option(bool)).
derive $RecSessionCopy :: [eq, cmp].
type $RecSessionCopyKey :: RecSessionCopyKey(session_id: adt(strata.types.SessionId, [])).
derive $RecSessionCopyKey :: [eq, cmp].
note $RecSessionCopy :: doc("Record rec-session-copy. Its specification facts are the typed value $spec_record_rec_session_copy of 20-spec-sections.nl.").

type $RecPreviewLink :: RecPreviewLink(link_id: adt(strata.types.LinkId, []), expiresAt: adt(strata.types.Timestamp, []), shown: u32, state: str).
derive $RecPreviewLink :: [eq, cmp].
type $RecPreviewLinkKey :: RecPreviewLinkKey(link_id: adt(strata.types.LinkId, [])).
derive $RecPreviewLinkKey :: [eq, cmp].
note $RecPreviewLink :: doc("Record rec-preview-link. Its specification facts are the typed value $spec_record_rec_preview_link of 20-spec-sections.nl.").

type $RecAuditChain :: RecAuditChain(tenant_id: adt(strata.types.TenantId, []), head_seq: u64, sealed: u64, checkpoint_seq: option(u64), checkpoint_hash: option(adt(strata.types.Hash, []))).
derive $RecAuditChain :: [eq, cmp].
type $RecAuditChainKey :: RecAuditChainKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecAuditChainKey :: [eq, cmp].
note $RecAuditChain :: doc("Record rec-audit-chain. Its specification facts are the typed value $spec_record_rec_audit_chain of 20-spec-sections.nl.").

type $RecOutboxEntry :: RecOutboxEntry(correlation: adt(strata.types.CorrelationId, []), committed: bool, published: bool, state: str, format_version: option(u32)).
derive $RecOutboxEntry :: [eq, cmp].
type $RecOutboxEntryKey :: RecOutboxEntryKey(correlation: adt(strata.types.CorrelationId, [])).
derive $RecOutboxEntryKey :: [eq, cmp].
note $RecOutboxEntry :: doc("Record rec-outbox-entry. Its specification facts are the typed value $spec_record_rec_outbox_entry of 20-spec-sections.nl.").

type $RecNoticeSubscriber :: RecNoticeSubscriber(subscriber_id: str, applied: u64, effects: u32, state: str).
derive $RecNoticeSubscriber :: [eq, cmp].
type $RecNoticeSubscriberKey :: RecNoticeSubscriberKey(subscriber_id: str).
derive $RecNoticeSubscriberKey :: [eq, cmp].
note $RecNoticeSubscriber :: doc("Record rec-notice-subscriber. Its specification facts are the typed value $spec_record_rec_notice_subscriber of 20-spec-sections.nl.").

type $RecTriggerRun :: RecTriggerRun(correlation: adt(strata.types.CorrelationId, []), committed: option(u64), jobs: option(u64), subscribers: option(u64)).
derive $RecTriggerRun :: [eq, cmp].
type $RecTriggerRunKey :: RecTriggerRunKey(correlation: adt(strata.types.CorrelationId, [])).
derive $RecTriggerRunKey :: [eq, cmp].
note $RecTriggerRun :: doc("Record rec-trigger-run. Its specification facts are the typed value $spec_record_rec_trigger_run of 20-spec-sections.nl.").

type $RecLeaseAttempt :: RecLeaseAttempt(job_id: adt(strata.types.JobId, []), token: option(u64), reachable: option(bool)).
derive $RecLeaseAttempt :: [eq, cmp].
type $RecLeaseAttemptKey :: RecLeaseAttemptKey(job_id: adt(strata.types.JobId, [])).
derive $RecLeaseAttemptKey :: [eq, cmp].
note $RecLeaseAttempt :: doc("Record rec-lease-attempt. Its specification facts are the typed value $spec_record_rec_lease_attempt of 20-spec-sections.nl.").

type $RecJobAdmission :: RecJobAdmission(tenant_id: adt(strata.types.TenantId, []), backlog: option(u64), released: option(u64), batch: option(u64), rate: option(u64), ticking: option(bool), other_due_at: option(adt(strata.types.Timestamp, [])), other_started_at: option(adt(strata.types.Timestamp, [])), budget: option(adt(strata.types.DurationMs, []))).
derive $RecJobAdmission :: [eq, cmp].
type $RecJobAdmissionKey :: RecJobAdmissionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecJobAdmissionKey :: [eq, cmp].
note $RecJobAdmission :: doc("Record rec-job-admission. Its specification facts are the typed value $spec_record_rec_job_admission of 20-spec-sections.nl.").

type $RecWakeScan :: RecWakeScan(scan_id: adt(strata.types.Identifier, []), scans: option(u64), awake_scans: option(u64), queries: option(u64)).
derive $RecWakeScan :: [eq, cmp].
type $RecWakeScanKey :: RecWakeScanKey(scan_id: adt(strata.types.Identifier, [])).
derive $RecWakeScanKey :: [eq, cmp].
note $RecWakeScan :: doc("Record rec-wake-scan. Its specification facts are the typed value $spec_record_rec_wake_scan of 20-spec-sections.nl.").

type $RecBulkChange :: RecBulkChange(job_id: adt(strata.types.JobId, []), state: str, processed: option(u64), recorded: option(u64), failed: option(u64)).
derive $RecBulkChange :: [eq, cmp].
type $RecBulkChangeKey :: RecBulkChangeKey(job_id: adt(strata.types.JobId, [])).
derive $RecBulkChangeKey :: [eq, cmp].
note $RecBulkChange :: doc("Record rec-bulk-change. Its specification facts are the typed value $spec_record_rec_bulk_change of 20-spec-sections.nl.").

type $RecWorkflowDefinition :: RecWorkflowDefinition(workflow_id: adt(strata.types.WorkflowId, []), schema_now: option(u64), saved: option(bool), saved_under: option(u64)).
derive $RecWorkflowDefinition :: [eq, cmp].
type $RecWorkflowDefinitionKey :: RecWorkflowDefinitionKey(workflow_id: adt(strata.types.WorkflowId, [])).
derive $RecWorkflowDefinitionKey :: [eq, cmp].
note $RecWorkflowDefinition :: doc("Record rec-workflow-definition. Its specification facts are the typed value $spec_record_rec_workflow_definition of 20-spec-sections.nl.").

type $RecWorkflowActivation :: RecWorkflowActivation(workflow_id: adt(strata.types.WorkflowId, []), state: str, projections: option(u32), catalogued: option(bool)).
derive $RecWorkflowActivation :: [eq, cmp].
type $RecWorkflowActivationKey :: RecWorkflowActivationKey(workflow_id: adt(strata.types.WorkflowId, [])).
derive $RecWorkflowActivationKey :: [eq, cmp].
note $RecWorkflowActivation :: doc("Record rec-workflow-activation. Its specification facts are the typed value $spec_record_rec_workflow_activation of 20-spec-sections.nl.").

type $RecTemplateInstall :: RecTemplateInstall(install_id: adt(strata.types.Identifier, []), state: str, reviews: option(u32)).
derive $RecTemplateInstall :: [eq, cmp].
type $RecTemplateInstallKey :: RecTemplateInstallKey(install_id: adt(strata.types.Identifier, [])).
derive $RecTemplateInstallKey :: [eq, cmp].
note $RecTemplateInstall :: doc("Record rec-template-install. Its specification facts are the typed value $spec_record_rec_template_install of 20-spec-sections.nl.").

type $RecApprovalTask :: RecApprovalTask(task_id: adt(strata.types.Identifier, []), named_evaluated: option(u32), items_named: option(u32), items_other: option(u32)).
derive $RecApprovalTask :: [eq, cmp].
type $RecApprovalTaskKey :: RecApprovalTaskKey(task_id: adt(strata.types.Identifier, [])).
derive $RecApprovalTaskKey :: [eq, cmp].
note $RecApprovalTask :: doc("Record rec-approval-task. Its specification facts are the typed value $spec_record_rec_approval_task of 20-spec-sections.nl.").

type $RecCallStep :: RecCallStep(step_id: adt(strata.types.Identifier, []), state: str, calls: option(u32)).
derive $RecCallStep :: [eq, cmp].
type $RecCallStepKey :: RecCallStepKey(step_id: adt(strata.types.Identifier, [])).
derive $RecCallStepKey :: [eq, cmp].
note $RecCallStep :: doc("Record rec-call-step. Its specification facts are the typed value $spec_record_rec_call_step of 20-spec-sections.nl.").

type $RecOutboundCall :: RecOutboundCall(call_id: adt(strata.types.Identifier, []), state: str, connected_net: option(str), redirect_net: option(str), received: option(u64), limit: option(u64)).
derive $RecOutboundCall :: [eq, cmp].
type $RecOutboundCallKey :: RecOutboundCallKey(call_id: adt(strata.types.Identifier, [])).
derive $RecOutboundCallKey :: [eq, cmp].
note $RecOutboundCall :: doc("Record rec-outbound-call. Its specification facts are the typed value $spec_record_rec_outbound_call of 20-spec-sections.nl.").

type $RecWebhookDelivery :: RecWebhookDelivery(delivery_id: adt(strata.types.Identifier, []), target: option(str), signed_by: option(str), attempts: option(u32), log_attempts: option(u32), last_status: option(u32), log_status: option(u32)).
derive $RecWebhookDelivery :: [eq, cmp].
type $RecWebhookDeliveryKey :: RecWebhookDeliveryKey(delivery_id: adt(strata.types.Identifier, [])).
derive $RecWebhookDeliveryKey :: [eq, cmp].
note $RecWebhookDelivery :: doc("Record rec-webhook-delivery. Its specification facts are the typed value $spec_record_rec_webhook_delivery of 20-spec-sections.nl.").

type $RecScheduledPublication :: RecScheduledPublication(record_id: adt(strata.types.RecordId, []), state: str, publish_at: option(adt(strata.types.Timestamp, [])), job_runs: option(u32), published_at: option(adt(strata.types.Timestamp, []))).
derive $RecScheduledPublication :: [eq, cmp].
type $RecScheduledPublicationKey :: RecScheduledPublicationKey(record_id: adt(strata.types.RecordId, [])).
derive $RecScheduledPublicationKey :: [eq, cmp].
note $RecScheduledPublication :: doc("Record rec-scheduled-publication. Its specification facts are the typed value $spec_record_rec_scheduled_publication of 20-spec-sections.nl.").

type $RecInboundDelivery :: RecInboundDelivery(delivery_id: adt(strata.types.Identifier, []), runs: option(u32), rejected: option(u32), body_hash: option(adt(strata.types.Hash, []))).
derive $RecInboundDelivery :: [eq, cmp].
type $RecInboundDeliveryKey :: RecInboundDeliveryKey(delivery_id: adt(strata.types.Identifier, [])).
derive $RecInboundDeliveryKey :: [eq, cmp].
note $RecInboundDelivery :: doc("Record rec-inbound-delivery. Its specification facts are the typed value $spec_record_rec_inbound_delivery of 20-spec-sections.nl.").

type $RecMailRequest :: RecMailRequest(change_id: adt(strata.types.CorrelationId, []), committed: option(u64), jobs: option(u64)).
derive $RecMailRequest :: [eq, cmp].
type $RecMailRequestKey :: RecMailRequestKey(change_id: adt(strata.types.CorrelationId, [])).
derive $RecMailRequestKey :: [eq, cmp].
note $RecMailRequest :: doc("Record rec-mail-request. Its specification facts are the typed value $spec_record_rec_mail_request of 20-spec-sections.nl.").

type $RecMailQuota :: RecMailQuota(tenant_id: adt(strata.types.TenantId, []), quota: option(u32), used_a: option(u32), used_b: option(u32), held_a: option(u32), held_b: option(u32), signins: option(u32), signins_sent: option(u32)).
derive $RecMailQuota :: [eq, cmp].
type $RecMailQuotaKey :: RecMailQuotaKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecMailQuotaKey :: [eq, cmp].
note $RecMailQuota :: doc("Record rec-mail-quota. Its specification facts are the typed value $spec_record_rec_mail_quota of 20-spec-sections.nl.").

type $RecMailProviderUse :: RecMailProviderUse(use_id: adt(strata.types.Identifier, []), configured: option(str), startup_provider: option(str), used_provider: option(str), configured_at_send: option(str), sends: option(u32)).
derive $RecMailProviderUse :: [eq, cmp].
type $RecMailProviderUseKey :: RecMailProviderUseKey(use_id: adt(strata.types.Identifier, [])).
derive $RecMailProviderUseKey :: [eq, cmp].
note $RecMailProviderUse :: doc("Record rec-mail-provider-use. Its specification facts are the typed value $spec_record_rec_mail_provider_use of 20-spec-sections.nl.").

type $RecMailLogRead :: RecMailLogRead(read_id: adt(strata.types.Identifier, []), returned: option(u32), denied: option(u32)).
derive $RecMailLogRead :: [eq, cmp].
type $RecMailLogReadKey :: RecMailLogReadKey(read_id: adt(strata.types.Identifier, [])).
derive $RecMailLogReadKey :: [eq, cmp].
note $RecMailLogRead :: doc("Record rec-mail-log-read. Its specification facts are the typed value $spec_record_rec_mail_log_read of 20-spec-sections.nl.").

type $RecMailRender :: RecMailRender(render_id: adt(strata.types.Identifier, []), messages: option(u32), html_parts: option(u32), text_parts: option(u32), raw_markup: option(u32)).
derive $RecMailRender :: [eq, cmp].
type $RecMailRenderKey :: RecMailRenderKey(render_id: adt(strata.types.Identifier, [])).
derive $RecMailRenderKey :: [eq, cmp].
note $RecMailRender :: doc("Record rec-mail-render. Its specification facts are the typed value $spec_record_rec_mail_render of 20-spec-sections.nl.").

type $RecDeliveryReport :: RecDeliveryReport(report_id: adt(strata.types.Identifier, []), accepted: option(u32), must_suppress: option(u32), suppressed: option(u32), rejected: option(u32)).
derive $RecDeliveryReport :: [eq, cmp].
type $RecDeliveryReportKey :: RecDeliveryReportKey(report_id: adt(strata.types.Identifier, [])).
derive $RecDeliveryReportKey :: [eq, cmp].
note $RecDeliveryReport :: doc("Record rec-delivery-report. Its specification facts are the typed value $spec_record_rec_delivery_report of 20-spec-sections.nl.").

type $RecAudienceMail :: RecAudienceMail(campaign_id: adt(strata.types.Identifier, []), audience_sent: option(u32), with_unsubscribe: option(u32), unsubscribed: option(u32), clicks: option(u32)).
derive $RecAudienceMail :: [eq, cmp].
type $RecAudienceMailKey :: RecAudienceMailKey(campaign_id: adt(strata.types.Identifier, [])).
derive $RecAudienceMailKey :: [eq, cmp].
note $RecAudienceMail :: doc("Record rec-audience-mail. Its specification facts are the typed value $spec_record_rec_audience_mail of 20-spec-sections.nl.").

type $RecTenantSuspension :: RecTenantSuspension(tenant_id: adt(strata.types.TenantId, []), records: u64, suspended: bool, recordsAtSuspend: u64, planChosen: bool, state: str).
derive $RecTenantSuspension :: [eq, cmp].
type $RecTenantSuspensionKey :: RecTenantSuspensionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecTenantSuspensionKey :: [eq, cmp].
note $RecTenantSuspension :: doc("Record rec-tenant-suspension. Its specification facts are the typed value $spec_record_rec_tenant_suspension of 20-spec-sections.nl.").

type $RecWriteQuota :: RecWriteQuota(tenant_id: adt(strata.types.TenantId, []), recordsUsed: u64, filesUsed: u64, refusedFor: str, state: str).
derive $RecWriteQuota :: [eq, cmp].
type $RecWriteQuotaKey :: RecWriteQuotaKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecWriteQuotaKey :: [eq, cmp].
note $RecWriteQuota :: doc("Record rec-write-quota. Its specification facts are the typed value $spec_record_rec_write_quota of 20-spec-sections.nl.").

type $RecPlanChange :: RecPlanChange(tenant_id: adt(strata.types.TenantId, []), holdsRecords: u64, holdsFiles: u64, planRecords: u64, planFiles: u64, refusedFor: str, state: str).
derive $RecPlanChange :: [eq, cmp].
type $RecPlanChangeKey :: RecPlanChangeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecPlanChangeKey :: [eq, cmp].
note $RecPlanChange :: doc("Record rec-plan-change. Its specification facts are the typed value $spec_record_rec_plan_change of 20-spec-sections.nl.").

type $RecConnectionQuota :: RecConnectionQuota(scope: str, connsA: u64, connsB: u64, state: str).
derive $RecConnectionQuota :: [eq, cmp].
type $RecConnectionQuotaKey :: RecConnectionQuotaKey(scope: str).
derive $RecConnectionQuotaKey :: [eq, cmp].
note $RecConnectionQuota :: doc("Record rec-connection-quota. Its specification facts are the typed value $spec_record_rec_connection_quota of 20-spec-sections.nl.").

type $RecBootstrapCredential :: RecBootstrapCredential(tenant_id: adt(strata.types.TenantId, []), issued: u64, accepted: u64, expired: bool, state: str).
derive $RecBootstrapCredential :: [eq, cmp].
type $RecBootstrapCredentialKey :: RecBootstrapCredentialKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecBootstrapCredentialKey :: [eq, cmp].
note $RecBootstrapCredential :: doc("Record rec-bootstrap-credential. Its specification facts are the typed value $spec_record_rec_bootstrap_credential of 20-spec-sections.nl.").

type $RecPlacementChoice :: RecPlacementChoice(tenant_id: adt(strata.types.TenantId, []), requested: str, dbRegion: str, filesRegion: str, placed: bool, state: str).
derive $RecPlacementChoice :: [eq, cmp].
type $RecPlacementChoiceKey :: RecPlacementChoiceKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecPlacementChoiceKey :: [eq, cmp].
note $RecPlacementChoice :: doc("Record rec-placement-choice. Its specification facts are the typed value $spec_record_rec_placement_choice of 20-spec-sections.nl.").

type $RecTenantDeletion :: RecTenantDeletion(tenant_id: adt(strata.types.TenantId, []), database: bool, files: bool, key: bool, deleted: bool, state: str).
derive $RecTenantDeletion :: [eq, cmp].
type $RecTenantDeletionKey :: RecTenantDeletionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecTenantDeletionKey :: [eq, cmp].
note $RecTenantDeletion :: doc("Record rec-tenant-deletion. Its specification facts are the typed value $spec_record_rec_tenant_deletion of 20-spec-sections.nl.").

type $RecBackupKey :: RecBackupKey(tenant_id: adt(strata.types.TenantId, []), backupOwner: str, readsAccepted: u64, lastReadKeyOwner: str, state: str).
derive $RecBackupKey :: [eq, cmp].
type $RecBackupKeyKey :: RecBackupKeyKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecBackupKeyKey :: [eq, cmp].
note $RecBackupKey :: doc("Record rec-backup-key. Its specification facts are the typed value $spec_record_rec_backup_key of 20-spec-sections.nl.").

type $RecRuntimeCredential :: RecRuntimeCredential(tenant_id: adt(strata.types.TenantId, []), servedPlacement: str, credentialFor: str, state: str).
derive $RecRuntimeCredential :: [eq, cmp].
type $RecRuntimeCredentialKey :: RecRuntimeCredentialKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecRuntimeCredentialKey :: [eq, cmp].
note $RecRuntimeCredential :: doc("Record rec-runtime-credential. Its specification facts are the typed value $spec_record_rec_runtime_credential of 20-spec-sections.nl.").

type $RecExportRestore :: RecExportRestore(tenant_id: adt(strata.types.TenantId, []), version: u64, exportedVersion: u64, restoredVersion: u64, restored: bool, state: str).
derive $RecExportRestore :: [eq, cmp].
type $RecExportRestoreKey :: RecExportRestoreKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecExportRestoreKey :: [eq, cmp].
note $RecExportRestore :: doc("Record rec-export-restore. Its specification facts are the typed value $spec_record_rec_export_restore of 20-spec-sections.nl.").

type $RecPointInTime :: RecPointInTime(tenant_id: adt(strata.types.TenantId, []), version: u64, journalPoint: u64, pointMarked: bool, restoredTo: u64, restored: bool, state: str).
derive $RecPointInTime :: [eq, cmp].
type $RecPointInTimeKey :: RecPointInTimeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecPointInTimeKey :: [eq, cmp].
note $RecPointInTime :: doc("Record rec-point-in-time. Its specification facts are the typed value $spec_record_rec_point_in_time of 20-spec-sections.nl.").

type $RecKernelUpgrade :: RecKernelUpgrade(tenant_id: adt(strata.types.TenantId, []), journalHash: u64, replayed: bool, replayedHash: u64, servedByNew: bool, state: str).
derive $RecKernelUpgrade :: [eq, cmp].
type $RecKernelUpgradeKey :: RecKernelUpgradeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecKernelUpgradeKey :: [eq, cmp].
note $RecKernelUpgrade :: doc("Record rec-kernel-upgrade. Its specification facts are the typed value $spec_record_rec_kernel_upgrade of 20-spec-sections.nl.").

type $RecPlacementSwitch :: RecPlacementSwitch(tenant_id: adt(strata.types.TenantId, []), placement: str, addressTenant: str, r1On: str, r2On: str, r1DoneOn: str, r2DoneOn: str, resolvedTenant: str, state: str).
derive $RecPlacementSwitch :: [eq, cmp].
type $RecPlacementSwitchKey :: RecPlacementSwitchKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecPlacementSwitchKey :: [eq, cmp].
note $RecPlacementSwitch :: doc("Record rec-placement-switch. Its specification facts are the typed value $spec_record_rec_placement_switch of 20-spec-sections.nl.").

type $RecSchemaChange :: RecSchemaChange(tenant_id: adt(strata.types.TenantId, []), previewRef: str, startedBy: str, started: bool, batches: u64, layoutVersion: u64, priorVersion: u64, failure: str, stopped: bool, cursorRecorded: u64, serving: bool, state: str).
derive $RecSchemaChange :: [eq, cmp].
type $RecSchemaChangeKey :: RecSchemaChangeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecSchemaChangeKey :: [eq, cmp].
note $RecSchemaChange :: doc("Record rec-schema-change. Its specification facts are the typed value $spec_record_rec_schema_change of 20-spec-sections.nl.").

type $RecLayoutRollout :: RecLayoutRollout(scope: str, layoutA: u64, layoutB: u64, outcomeA: str, outcomeB: str, servingA: bool, servingB: bool, state: str).
derive $RecLayoutRollout :: [eq, cmp].
type $RecLayoutRolloutKey :: RecLayoutRolloutKey(scope: str).
derive $RecLayoutRolloutKey :: [eq, cmp].
note $RecLayoutRollout :: doc("Record rec-layout-rollout. Its specification facts are the typed value $spec_record_rec_layout_rollout of 20-spec-sections.nl.").

type $RecStagingPromotion :: RecStagingPromotion(tenant_id: adt(strata.types.TenantId, []), stagingApplied: bool, prodPreviewed: bool, prodRunStarted: bool, prodChanged: bool, state: str).
derive $RecStagingPromotion :: [eq, cmp].
type $RecStagingPromotionKey :: RecStagingPromotionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecStagingPromotionKey :: [eq, cmp].
note $RecStagingPromotion :: doc("Record rec-staging-promotion. Its specification facts are the typed value $spec_record_rec_staging_promotion of 20-spec-sections.nl.").

type $RecFieldChange :: RecFieldChange(tenant_id: adt(strata.types.TenantId, []), base1: u64, base2: u64, factor: u64, newField1: u64, newField2: u64, added: bool, oldName: str, fieldName: str, value: str, renamed: bool, lastServedName: str, lastServedValue: str, state: str).
derive $RecFieldChange :: [eq, cmp].
type $RecFieldChangeKey :: RecFieldChangeKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecFieldChangeKey :: [eq, cmp].
note $RecFieldChange :: doc("Record rec-field-change. Its specification facts are the typed value $spec_record_rec_field_change of 20-spec-sections.nl.").

type $RecDraftSave :: RecDraftSave(tenant_id: adt(strata.types.TenantId, []), schemaVersion: u64, saved: u64, lastSavedAgainst: u64, schemaAtSave: u64, refusedNamed: u64, draftText: str, state: str).
derive $RecDraftSave :: [eq, cmp].
type $RecDraftSaveKey :: RecDraftSaveKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecDraftSaveKey :: [eq, cmp].
note $RecDraftSave :: doc("Record rec-draft-save. Its specification facts are the typed value $spec_record_rec_draft_save of 20-spec-sections.nl.").

type $RecWorkflowVersion :: RecWorkflowVersion(tenant_id: adt(strata.types.TenantId, []), definitionVersion: u64, runVersion: u64, lastStepVersion: u64, steps: u64, stopped: bool, recordedSteps: u64, state: str).
derive $RecWorkflowVersion :: [eq, cmp].
type $RecWorkflowVersionKey :: RecWorkflowVersionKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecWorkflowVersionKey :: [eq, cmp].
note $RecWorkflowVersion :: doc("Record rec-workflow-version. Its specification facts are the typed value $spec_record_rec_workflow_version of 20-spec-sections.nl.").

type $RecScheduledJobCheck :: RecScheduledJobCheck(tenant_id: adt(strata.types.TenantId, []), schemaVersion: u64, jobDefinedAgainst: u64, changedField: str, runs: u64, lastRunSchema: u64, lastRunDefinedAgainst: u64, refusedNaming: str, state: str).
derive $RecScheduledJobCheck :: [eq, cmp].
type $RecScheduledJobCheckKey :: RecScheduledJobCheckKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecScheduledJobCheckKey :: [eq, cmp].
note $RecScheduledJobCheck :: doc("Record rec-scheduled-job-check. Its specification facts are the typed value $spec_record_rec_scheduled_job_check of 20-spec-sections.nl.").

type $RecTemplateProposal :: RecTemplateProposal(tenant_id: adt(strata.types.TenantId, []), projected: bool, approved: bool, applied: bool, state: str).
derive $RecTemplateProposal :: [eq, cmp].
type $RecTemplateProposalKey :: RecTemplateProposalKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecTemplateProposalKey :: [eq, cmp].
note $RecTemplateProposal :: doc("Record rec-template-proposal. Its specification facts are the typed value $spec_record_rec_template_proposal of 20-spec-sections.nl.").

type $RecImport :: RecImport(tenant_id: adt(strata.types.TenantId, []), holdsR1: bool, holdsR2: bool, held: u64, updates: u64, formerAddresses: u64, redirects: u64, state: str).
derive $RecImport :: [eq, cmp].
type $RecImportKey :: RecImportKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecImportKey :: [eq, cmp].
note $RecImport :: doc("Record rec-import. Its specification facts are the typed value $spec_record_rec_import of 20-spec-sections.nl.").

type $RecSessionLifetime :: RecSessionLifetime(session_id: adt(strata.types.SessionId, []), issued_at: adt(strata.types.Timestamp, []), last_used_at: adt(strata.types.Timestamp, []), state: str).
derive $RecSessionLifetime :: [eq, cmp].
type $RecSessionLifetimeKey :: RecSessionLifetimeKey(session_id: adt(strata.types.SessionId, [])).
derive $RecSessionLifetimeKey :: [eq, cmp].
note $RecSessionLifetime :: doc("Record rec-session-lifetime. Its specification facts are the typed value $spec_record_rec_session_lifetime of 20-spec-sections.nl.").

type $RecSignInAttempt :: RecSignInAttempt(attempt_id: adt(strata.types.ChallengeId, []), state: str).
derive $RecSignInAttempt :: [eq, cmp].
type $RecSignInAttemptKey :: RecSignInAttemptKey(attempt_id: adt(strata.types.ChallengeId, [])).
derive $RecSignInAttemptKey :: [eq, cmp].
note $RecSignInAttempt :: doc("Record rec-sign-in-attempt. Its specification facts are the typed value $spec_record_rec_sign_in_attempt of 20-spec-sections.nl.").

type $RecRecoveryRequest :: RecRecoveryRequest(recovery_id: adt(strata.types.RequestId, []), contacts: option(u64), notified: option(u64), requested_at: option(adt(strata.types.Timestamp, [])), second_factor: option(bool), state: str).
derive $RecRecoveryRequest :: [eq, cmp].
type $RecRecoveryRequestKey :: RecRecoveryRequestKey(recovery_id: adt(strata.types.RequestId, [])).
derive $RecRecoveryRequestKey :: [eq, cmp].
note $RecRecoveryRequest :: doc("Record rec-recovery-request. Its specification facts are the typed value $spec_record_rec_recovery_request of 20-spec-sections.nl.").

type $RecOneTimeCode :: RecOneTimeCode(code_id: adt(strata.types.ChallengeId, []), failures: u64, state: str).
derive $RecOneTimeCode :: [eq, cmp].
type $RecOneTimeCodeKey :: RecOneTimeCodeKey(code_id: adt(strata.types.ChallengeId, [])).
derive $RecOneTimeCodeKey :: [eq, cmp].
note $RecOneTimeCode :: doc("Record rec-one-time-code. Its specification facts are the typed value $spec_record_rec_one_time_code of 20-spec-sections.nl.").

type $RecIdentityLimit :: RecIdentityLimit(limit_key: str, count: option(u64), failures: option(u64), window_started_at: option(adt(strata.types.Timestamp, [])), limit: option(u64), window_open: option(bool)).
derive $RecIdentityLimit :: [eq, cmp].
type $RecIdentityLimitKey :: RecIdentityLimitKey(limit_key: str).
derive $RecIdentityLimitKey :: [eq, cmp].
note $RecIdentityLimit :: doc("Record rec-identity-limit. Its specification facts are the typed value $spec_record_rec_identity_limit of 20-spec-sections.nl.").

type $RecProviderHealth :: RecProviderHealth(provider_id: adt(strata.types.ProviderId, []), state: str).
derive $RecProviderHealth :: [eq, cmp].
type $RecProviderHealthKey :: RecProviderHealthKey(provider_id: adt(strata.types.ProviderId, [])).
derive $RecProviderHealthKey :: [eq, cmp].
note $RecProviderHealth :: doc("Record rec-provider-health. Its specification facts are the typed value $spec_record_rec_provider_health of 20-spec-sections.nl.").

type $RecProviderKeys :: RecProviderKeys(provider_id: adt(strata.types.ProviderId, []), known_kid: option(str)).
derive $RecProviderKeys :: [eq, cmp].
type $RecProviderKeysKey :: RecProviderKeysKey(provider_id: adt(strata.types.ProviderId, [])).
derive $RecProviderKeysKey :: [eq, cmp].
note $RecProviderKeys :: doc("Record rec-provider-keys. Its specification facts are the typed value $spec_record_rec_provider_keys of 20-spec-sections.nl.").

type $RecFederatedSignup :: RecFederatedSignup(signup_id: adt(strata.types.RequestId, []), role: option(str), default_role: option(str)).
derive $RecFederatedSignup :: [eq, cmp].
type $RecFederatedSignupKey :: RecFederatedSignupKey(signup_id: adt(strata.types.RequestId, [])).
derive $RecFederatedSignupKey :: [eq, cmp].
note $RecFederatedSignup :: doc("Record rec-federated-signup. Its specification facts are the typed value $spec_record_rec_federated_signup of 20-spec-sections.nl.").

type $RecSignInPage :: RecSignInPage(page_id: adt(strata.types.RequestId, []), requested_realm: option(str), offered_realm: option(str)).
derive $RecSignInPage :: [eq, cmp].
type $RecSignInPageKey :: RecSignInPageKey(page_id: adt(strata.types.RequestId, [])).
derive $RecSignInPageKey :: [eq, cmp].
note $RecSignInPage :: doc("Record rec-sign-in-page. Its specification facts are the typed value $spec_record_rec_sign_in_page of 20-spec-sections.nl.").

type $RecGrantCopy :: RecGrantCopy(grant_id: adt(strata.types.GrantId, []), copy_revoked: option(bool), checked_at: option(adt(strata.types.Timestamp, [])), checked: option(bool)).
derive $RecGrantCopy :: [eq, cmp].
type $RecGrantCopyKey :: RecGrantCopyKey(grant_id: adt(strata.types.GrantId, [])).
derive $RecGrantCopyKey :: [eq, cmp].
note $RecGrantCopy :: doc("Record rec-grant-copy. Its specification facts are the typed value $spec_record_rec_grant_copy of 20-spec-sections.nl.").

type $RecSigningKeySet :: RecSigningKeySet(key_set_id: str, current_kid: option(str), previous_kid: option(str)).
derive $RecSigningKeySet :: [eq, cmp].
type $RecSigningKeySetKey :: RecSigningKeySetKey(key_set_id: str).
derive $RecSigningKeySetKey :: [eq, cmp].
note $RecSigningKeySet :: doc("Record rec-signing-key-set. Its specification facts are the typed value $spec_record_rec_signing_key_set of 20-spec-sections.nl.").

type $RecIdentityDecision :: RecIdentityDecision(decision_id: adt(strata.types.RequestId, [])).
derive $RecIdentityDecision :: [eq, cmp].
type $RecIdentityDecisionKey :: RecIdentityDecisionKey(decision_id: adt(strata.types.RequestId, [])).
derive $RecIdentityDecisionKey :: [eq, cmp].
note $RecIdentityDecision :: doc("Record rec-identity-decision. Its specification facts are the typed value $spec_record_rec_identity_decision of 20-spec-sections.nl.").

type $RecPublishedPage :: RecPublishedPage(record_id: adt(strata.types.RecordId, []), version: u64, changed_at: option(adt(strata.types.Timestamp, [])), held: option(u64), stored_at: option(adt(strata.types.Timestamp, [])), copy_state: str, stored: option(bool)).
derive $RecPublishedPage :: [eq, cmp].
type $RecPublishedPageKey :: RecPublishedPageKey(record_id: adt(strata.types.RecordId, [])).
derive $RecPublishedPageKey :: [eq, cmp].
note $RecPublishedPage :: doc("Record rec-published-page. Its specification facts are the typed value $spec_record_rec_published_page of 20-spec-sections.nl.").

type $TblTenantDirectory :: TblTenantDirectory(id: adt(strata.types.TenantId, []), state: adt(strata.types.TenantFileState, []), file: str, created_at: adt(strata.types.Timestamp, [])).
derive $TblTenantDirectory :: [eq, cmp].
type $TblTenantDirectoryKey :: TblTenantDirectoryKey(id: adt(strata.types.TenantId, [])).
derive $TblTenantDirectoryKey :: [eq, cmp].
note $TblTenantDirectory :: doc("Record tbl-tenant-directory. Its specification facts are the typed value $spec_record_tbl_tenant_directory of 20-spec-sections.nl.").

type $TblSessionDirectory :: TblSessionDirectory(id: adt(strata.types.SessionId, []), token_hash: adt(strata.types.Hash, []), tenant: adt(strata.types.TenantId, [])).
derive $TblSessionDirectory :: [eq, cmp].
type $TblSessionDirectoryKey :: TblSessionDirectoryKey(id: adt(strata.types.SessionId, [])).
derive $TblSessionDirectoryKey :: [eq, cmp].
note $TblSessionDirectory :: doc("Record tbl-session-directory. Its specification facts are the typed value $spec_record_tbl_session_directory of 20-spec-sections.nl.").

type $TblGeneration :: TblGeneration(id: i64, nonce: str, counter: i64, fence: i64).
derive $TblGeneration :: [eq, cmp].
type $TblGenerationKey :: TblGenerationKey(id: i64).
derive $TblGenerationKey :: [eq, cmp].
note $TblGeneration :: doc("Record tbl-generation. Its specification facts are the typed value $spec_record_tbl_generation of 20-spec-sections.nl.").

type $TblControlMigrations :: TblControlMigrations(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
derive $TblControlMigrations :: [eq, cmp].
type $TblControlMigrationsKey :: TblControlMigrationsKey(version: u32).
derive $TblControlMigrationsKey :: [eq, cmp].
note $TblControlMigrations :: doc("Record tbl-control-migrations. Its specification facts are the typed value $spec_record_tbl_control_migrations of 20-spec-sections.nl.").

type $TblTenantMigrations :: TblTenantMigrations(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
derive $TblTenantMigrations :: [eq, cmp].
type $TblTenantMigrationsKey :: TblTenantMigrationsKey(version: u32).
derive $TblTenantMigrationsKey :: [eq, cmp].
note $TblTenantMigrations :: doc("Record tbl-tenant-migrations. Its specification facts are the typed value $spec_record_tbl_tenant_migrations of 20-spec-sections.nl.").

type $TblRuntimeMigrations :: TblRuntimeMigrations(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
derive $TblRuntimeMigrations :: [eq, cmp].
type $TblRuntimeMigrationsKey :: TblRuntimeMigrationsKey(version: u32).
derive $TblRuntimeMigrationsKey :: [eq, cmp].
note $TblRuntimeMigrations :: doc("Record tbl-runtime-migrations. Its specification facts are the typed value $spec_record_tbl_runtime_migrations of 20-spec-sections.nl.").

type $TblTenantHeader :: TblTenantHeader(id: adt(strata.types.TenantId, []), name: str, revision: u64, next_record: u64, event_seq: u64, schema: adt(strata.types.TenantSchema, []), members: adt(strata.types.Json, [])).
type $TblTenantHeaderKey :: TblTenantHeaderKey(id: adt(strata.types.TenantId, [])).
derive $TblTenantHeaderKey :: [eq, cmp].
note $TblTenantHeader :: doc("Record tbl-tenant-header. Its specification facts are the typed value $spec_record_tbl_tenant_header of 20-spec-sections.nl.").

type $TblSchemaHistory :: TblSchemaHistory(version: u64, revision: u64, schema: adt(strata.types.TenantSchema, [])).
type $TblSchemaHistoryKey :: TblSchemaHistoryKey(version: u64).
derive $TblSchemaHistoryKey :: [eq, cmp].
note $TblSchemaHistory :: doc("Record tbl-schema-history. Its specification facts are the typed value $spec_record_tbl_schema_history of 20-spec-sections.nl.").

type $TblRecords :: TblRecords(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64, data: adt(strata.types.Record, [])).
type $TblRecordsKey :: TblRecordsKey(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])).
derive $TblRecordsKey :: [eq, cmp].
note $TblRecords :: doc("Record tbl-records. Its specification facts are the typed value $spec_record_tbl_records of 20-spec-sections.nl.").

type $TblRecordIndex :: TblRecordIndex(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: str, id: adt(strata.types.RecordId, []), kind: option(i64), ord: option(i64)).
derive $TblRecordIndex :: [eq, cmp].
type $TblRecordIndexKey :: TblRecordIndexKey(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: str, id: adt(strata.types.RecordId, [])).
derive $TblRecordIndexKey :: [eq, cmp].
note $TblRecordIndex :: doc("Record tbl-record-index. Its specification facts are the typed value $spec_record_tbl_record_index of 20-spec-sections.nl.").

type $TblEvents :: TblEvents(position: u64, seq: u64, revision: u64, data: adt(strata.types.DomainEvent, []), published: bool).
type $TblEventsKey :: TblEventsKey(position: u64).
derive $TblEventsKey :: [eq, cmp].
note $TblEvents :: doc("Record tbl-events. Its specification facts are the typed value $spec_record_tbl_events of 20-spec-sections.nl.").

type $TblJournal :: TblJournal(revision: u64, data: adt(strata.types.JournalEntry, [])).
type $TblJournalKey :: TblJournalKey(revision: u64).
derive $TblJournalKey :: [eq, cmp].
note $TblJournal :: doc("Record tbl-journal. Its specification facts are the typed value $spec_record_tbl_journal of 20-spec-sections.nl.").

type $TblSnapshots :: TblSnapshots(id: u64, label: str, revision: u64, hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, []), data: adt(strata.types.TenantState, [])).
type $TblSnapshotsKey :: TblSnapshotsKey(id: u64).
derive $TblSnapshotsKey :: [eq, cmp].
note $TblSnapshots :: doc("Record tbl-snapshots. Its specification facts are the typed value $spec_record_tbl_snapshots of 20-spec-sections.nl.").

type $TblSessions :: TblSessions(id: adt(strata.types.SessionId, []), token_hash: adt(strata.types.Hash, []), csrf_token: adt(strata.types.Secret, []), principal: adt(strata.types.PrincipalId, []), display_name: adt(strata.types.DisplayName, []), created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), revoked_at: option(adt(strata.types.Timestamp, []))).
type $TblSessionsKey :: TblSessionsKey(id: adt(strata.types.SessionId, [])).
derive $TblSessionsKey :: [eq, cmp].
note $TblSessions :: doc("Record tbl-sessions. Its specification facts are the typed value $spec_record_tbl_sessions of 20-spec-sections.nl.").

type $TblAccounts :: TblAccounts(login: str, principal: adt(strata.types.PrincipalId, []), display_name: adt(strata.types.DisplayName, []), password_hash: adt(strata.types.Hash, [])).
derive $TblAccounts :: [eq, cmp].
type $TblAccountsKey :: TblAccountsKey(login: str).
derive $TblAccountsKey :: [eq, cmp].
note $TblAccounts :: doc("Record tbl-accounts. Its specification facts are the typed value $spec_record_tbl_accounts of 20-spec-sections.nl.").

type $RecLedgerUnit :: RecLedgerUnit(unit: adt(strata.types.LedgerUnit, []), description: str, declared_at: adt(strata.types.Timestamp, []), expiry: option(adt(strata.types.LedgerExpiry, []))).
derive $RecLedgerUnit :: [eq, cmp].
type $RecLedgerUnitKey :: RecLedgerUnitKey(unit: adt(strata.types.LedgerUnit, [])).
derive $RecLedgerUnitKey :: [eq, cmp].
note $RecLedgerUnit :: doc("Record rec-ledger-unit. Its specification facts are the typed value $spec_record_rec_ledger_unit of 20-spec-sections.nl.").

type $RecLedgerPool :: RecLedgerPool(pool: adt(strata.types.LedgerPoolName, []), description: str, declared_at: adt(strata.types.Timestamp, [])).
derive $RecLedgerPool :: [eq, cmp].
type $RecLedgerPoolKey :: RecLedgerPoolKey(pool: adt(strata.types.LedgerPoolName, [])).
derive $RecLedgerPoolKey :: [eq, cmp].
note $RecLedgerPool :: doc("Record rec-ledger-pool. Its specification facts are the typed value $spec_record_rec_ledger_pool of 20-spec-sections.nl.").

type $RecLedgerAccount :: RecLedgerAccount(account_id: adt(strata.types.LedgerAccountId, []), owner_principal: option(adt(strata.types.PrincipalId, [])), owner_pool: option(adt(strata.types.LedgerPoolName, [])), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), opened_at: adt(strata.types.Timestamp, [])).
derive $RecLedgerAccount :: [eq, cmp].
type $RecLedgerAccountKey :: RecLedgerAccountKey(account_id: adt(strata.types.LedgerAccountId, [])).
derive $RecLedgerAccountKey :: [eq, cmp].
note $RecLedgerAccount :: doc("Record rec-ledger-account. Its specification facts are the typed value $spec_record_rec_ledger_account of 20-spec-sections.nl.").

type $RecLedgerEntry :: RecLedgerEntry(account_id: adt(strata.types.LedgerAccountId, []), sequence: u64, amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, caused_by: option(adt(strata.types.PrincipalId, [])), at: adt(strata.types.Timestamp, []), corrects: option(u64), revision: u64).
derive $RecLedgerEntry :: [eq, cmp].
type $RecLedgerEntryKey :: RecLedgerEntryKey(account_id: adt(strata.types.LedgerAccountId, []), sequence: u64).
derive $RecLedgerEntryKey :: [eq, cmp].
note $RecLedgerEntry :: doc("Record rec-ledger-entry. Its specification facts are the typed value $spec_record_rec_ledger_entry of 20-spec-sections.nl.").

type $RecLedgerBalance :: RecLedgerBalance(account_id: adt(strata.types.LedgerAccountId, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64, period_start: option(adt(strata.types.Timestamp, [])), period_credits: option(u64), revision: u64, unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), buckets: option(array(adt(strata.types.LedgerBucket, [])))).
derive $RecLedgerBalance :: [eq, cmp].
type $RecLedgerBalanceKey :: RecLedgerBalanceKey(account_id: adt(strata.types.LedgerAccountId, [])).
derive $RecLedgerBalanceKey :: [eq, cmp].
note $RecLedgerBalance :: doc("Record rec-ledger-balance. Its specification facts are the typed value $spec_record_rec_ledger_balance of 20-spec-sections.nl.").

type $RecLedgerLimit :: RecLedgerLimit(limit_id: str, unit: adt(strata.types.LedgerUnit, []), account_id: option(adt(strata.types.LedgerAccountId, [])), floor: option(adt(strata.types.LedgerAmount, [])), cap: option(adt(strata.types.LedgerAmount, [])), period_cap: option(u64), period: option(adt(strata.types.LedgerPeriod, [])), set_at: adt(strata.types.Timestamp, [])).
derive $RecLedgerLimit :: [eq, cmp].
type $RecLedgerLimitKey :: RecLedgerLimitKey(limit_id: str).
derive $RecLedgerLimitKey :: [eq, cmp].
note $RecLedgerLimit :: doc("Record rec-ledger-limit. Its specification facts are the typed value $spec_record_rec_ledger_limit of 20-spec-sections.nl.").

type $RecSegment :: RecSegment(segment_id: adt(strata.types.SegmentId, []), name: str, subject_type: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expression, []), version: u64, time_dependent: bool, refresh_seconds: option(u32), defined_by: option(adt(strata.types.PrincipalId, [])), principal_field: adt(strata.types.FieldId, []), visible_to_members: bool, indexable: bool, member_count: u64, refresh_skipped_at: option(adt(strata.types.Timestamp, [])), schema_version: adt(strata.types.SchemaVersion, [])).
derive $RecSegment :: [eq, cmp].
type $RecSegmentKey :: RecSegmentKey(segment_id: adt(strata.types.SegmentId, [])).
derive $RecSegmentKey :: [eq, cmp].
note $RecSegment :: doc("Record rec-segment. Its specification facts are the typed value $spec_record_rec_segment of 20-spec-sections.nl.").

type $RecSegmentMembership :: RecSegmentMembership(segment_id: adt(strata.types.SegmentId, []), principal_id: adt(strata.types.PrincipalId, []), version: u64, since: adt(strata.types.Timestamp, [])).
derive $RecSegmentMembership :: [eq, cmp].
type $RecSegmentMembershipKey :: RecSegmentMembershipKey(segment_id: adt(strata.types.SegmentId, []), principal_id: adt(strata.types.PrincipalId, [])).
derive $RecSegmentMembershipKey :: [eq, cmp].
note $RecSegmentMembership :: doc("Record rec-segment-membership. Its specification facts are the typed value $spec_record_rec_segment_membership of 20-spec-sections.nl.").

type $RecSegmentBatch :: RecSegmentBatch(segment_id: adt(strata.types.SegmentId, []), scope: str, version: u64, cursor: option(adt(strata.types.RecordId, [])), reason: adt(strata.types.SegmentReason, []), hop: u64, at: adt(strata.types.Timestamp, [])).
derive $RecSegmentBatch :: [eq, cmp].
type $RecSegmentBatchKey :: RecSegmentBatchKey(segment_id: adt(strata.types.SegmentId, []), scope: str).
derive $RecSegmentBatchKey :: [eq, cmp].
note $RecSegmentBatch :: doc("Record rec-segment-batch. Its specification facts are the typed value $spec_record_rec_segment_batch of 20-spec-sections.nl.").

type $RecSettingDefinition :: RecSettingDefinition(setting_id: adt(strata.types.SettingId, []), label: str, type: adt(strata.types.SettingType, []), default: adt(strata.types.Value, []), levels: array(adt(strata.types.SettingLevel, [])), locked_by: option(adt(strata.types.SettingLevel, [])), release_id: adt(strata.types.ReleaseId, [])).
derive $RecSettingDefinition :: [eq, cmp].
type $RecSettingDefinitionKey :: RecSettingDefinitionKey(setting_id: adt(strata.types.SettingId, [])).
derive $RecSettingDefinitionKey :: [eq, cmp].
note $RecSettingDefinition :: doc("Record rec-setting-definition. Its specification facts are the typed value $spec_record_rec_setting_definition of 20-spec-sections.nl.").

type $RecSettingPlatformValue :: RecSettingPlatformValue(setting_id: adt(strata.types.SettingId, []), value: adt(strata.types.Value, []), revision: u64, set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, [])).
derive $RecSettingPlatformValue :: [eq, cmp].
type $RecSettingPlatformValueKey :: RecSettingPlatformValueKey(setting_id: adt(strata.types.SettingId, [])).
derive $RecSettingPlatformValueKey :: [eq, cmp].
note $RecSettingPlatformValue :: doc("Record rec-setting-platform-value. Its specification facts are the typed value $spec_record_rec_setting_platform_value of 20-spec-sections.nl.").

type $RecSettingOverride :: RecSettingOverride(tenant_id: adt(strata.types.TenantId, []), setting_id: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: adt(strata.types.Text, []), value: adt(strata.types.Value, []), revision: u64, set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, [])).
derive $RecSettingOverride :: [eq, cmp].
type $RecSettingOverrideKey :: RecSettingOverrideKey(tenant_id: adt(strata.types.TenantId, []), setting_id: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: adt(strata.types.Text, [])).
derive $RecSettingOverrideKey :: [eq, cmp].
note $RecSettingOverride :: doc("Record rec-setting-override. Its specification facts are the typed value $spec_record_rec_setting_override of 20-spec-sections.nl.").

type $RecSettingRevision :: RecSettingRevision(tenant_id: adt(strata.types.TenantId, []), setting_id: adt(strata.types.SettingId, []), revision: u64).
derive $RecSettingRevision :: [eq, cmp].
type $RecSettingRevisionKey :: RecSettingRevisionKey(tenant_id: adt(strata.types.TenantId, []), setting_id: adt(strata.types.SettingId, [])).
derive $RecSettingRevisionKey :: [eq, cmp].
note $RecSettingRevision :: doc("Record rec-setting-revision. Its specification facts are the typed value $spec_record_rec_setting_revision of 20-spec-sections.nl.").

type $RecSettingChange :: RecSettingChange(seq: u64, setting_id: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: adt(strata.types.Text, []), previous: option(adt(strata.types.Value, [])), new: option(adt(strata.types.Value, [])), correlation: adt(strata.types.CorrelationId, [])).
derive $RecSettingChange :: [eq, cmp].
type $RecSettingChangeKey :: RecSettingChangeKey(seq: u64).
derive $RecSettingChangeKey :: [eq, cmp].
note $RecSettingChange :: doc("Record rec-setting-change. Its specification facts are the typed value $spec_record_rec_setting_change of 20-spec-sections.nl.").

type $TblLoginThrottle :: TblLoginThrottle(key: str, failures: u64, window_start: adt(strata.types.Timestamp, []), locked_until: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, [])).
derive $TblLoginThrottle :: [eq, cmp].
type $TblLoginThrottleKey :: TblLoginThrottleKey(key: str).
derive $TblLoginThrottleKey :: [eq, cmp].
note $TblLoginThrottle :: doc("Record tbl-login-throttle. Its specification facts are the typed value $spec_record_tbl_login_throttle of 20-spec-sections.nl.").

type $TblAuditAnchors :: TblAuditAnchors(tenant: adt(strata.types.TenantId, []), seq: u64, chain: str, at: adt(strata.types.Timestamp, [])).
derive $TblAuditAnchors :: [eq, cmp].
type $TblAuditAnchorsKey :: TblAuditAnchorsKey(tenant: adt(strata.types.TenantId, [])).
derive $TblAuditAnchorsKey :: [eq, cmp].
note $TblAuditAnchors :: doc("Record tbl-audit-anchors. Its specification facts are the typed value $spec_record_tbl_audit_anchors of 20-spec-sections.nl.").

type $TblPasskeys :: TblPasskeys(id: str, principal: adt(strata.types.PrincipalId, []), rp_id: str, label: str, credential: str, created_at: adt(strata.types.Timestamp, []), last_used_at: option(adt(strata.types.Timestamp, []))).
derive $TblPasskeys :: [eq, cmp].
type $TblPasskeysKey :: TblPasskeysKey(id: str).
derive $TblPasskeysKey :: [eq, cmp].
note $TblPasskeys :: doc("Record tbl-passkeys. Its specification facts are the typed value $spec_record_tbl_passkeys of 20-spec-sections.nl.").

type $TblPasskeyChallenges :: TblPasskeyChallenges(id_hash: adt(strata.types.Hash, []), ceremony: str, session: option(adt(strata.types.SessionId, [])), principal: option(adt(strata.types.PrincipalId, [])), origin: str, state: str, expires_at: adt(strata.types.Timestamp, [])).
derive $TblPasskeyChallenges :: [eq, cmp].
type $TblPasskeyChallengesKey :: TblPasskeyChallengesKey(id_hash: adt(strata.types.Hash, [])).
derive $TblPasskeyChallengesKey :: [eq, cmp].
note $TblPasskeyChallenges :: doc("Record tbl-passkey-challenges. Its specification facts are the typed value $spec_record_tbl_passkey_challenges of 20-spec-sections.nl.").

type $TblSignInLinks :: TblSignInLinks(id_hash: adt(strata.types.Hash, []), principal: adt(strata.types.PrincipalId, []), token_hash: adt(strata.types.Hash, []), binding_hash: adt(strata.types.Hash, []), origin: str, expires_at: adt(strata.types.Timestamp, [])).
derive $TblSignInLinks :: [eq, cmp].
type $TblSignInLinksKey :: TblSignInLinksKey(id_hash: adt(strata.types.Hash, [])).
derive $TblSignInLinksKey :: [eq, cmp].
note $TblSignInLinks :: doc("Record tbl-sign-in-links. Its specification facts are the typed value $spec_record_tbl_sign_in_links of 20-spec-sections.nl.").

type $TblOidcFlows :: TblOidcFlows(id_hash: adt(strata.types.Hash, []), provider: str, nonce: adt(strata.types.Secret, []), verifier: adt(strata.types.Secret, []), binding_hash: adt(strata.types.Hash, []), origin: str, principal: option(adt(strata.types.PrincipalId, [])), expires_at: adt(strata.types.Timestamp, [])).
type $TblOidcFlowsKey :: TblOidcFlowsKey(id_hash: adt(strata.types.Hash, [])).
derive $TblOidcFlowsKey :: [eq, cmp].
note $TblOidcFlows :: doc("Record tbl-oidc-flows. Its specification facts are the typed value $spec_record_tbl_oidc_flows of 20-spec-sections.nl.").

type $TblFederatedIdentities :: TblFederatedIdentities(provider: str, subject: adt(strata.types.ExternalSubject, []), principal: adt(strata.types.PrincipalId, []), created_at: adt(strata.types.Timestamp, [])).
derive $TblFederatedIdentities :: [eq, cmp].
type $TblFederatedIdentitiesKey :: TblFederatedIdentitiesKey(provider: str, subject: adt(strata.types.ExternalSubject, [])).
derive $TblFederatedIdentitiesKey :: [eq, cmp].
note $TblFederatedIdentities :: doc("Record tbl-federated-identities. Its specification facts are the typed value $spec_record_tbl_federated_identities of 20-spec-sections.nl.").

type $TblTotpFactors :: TblTotpFactors(principal: adt(strata.types.PrincipalId, []), secret: adt(strata.types.WrappedSecret, []), confirmed: bool, last_step: u64, created_at: adt(strata.types.Timestamp, [])).
type $TblTotpFactorsKey :: TblTotpFactorsKey(principal: adt(strata.types.PrincipalId, [])).
derive $TblTotpFactorsKey :: [eq, cmp].
note $TblTotpFactors :: doc("Record tbl-totp-factors. Its specification facts are the typed value $spec_record_tbl_totp_factors of 20-spec-sections.nl.").

type $TblRecoveryCodes :: TblRecoveryCodes(principal: adt(strata.types.PrincipalId, []), code_hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, [])).
derive $TblRecoveryCodes :: [eq, cmp].
type $TblRecoveryCodesKey :: TblRecoveryCodesKey(principal: adt(strata.types.PrincipalId, []), code_hash: adt(strata.types.Hash, [])).
derive $TblRecoveryCodesKey :: [eq, cmp].
note $TblRecoveryCodes :: doc("Record tbl-recovery-codes. Its specification facts are the typed value $spec_record_tbl_recovery_codes of 20-spec-sections.nl.").

type $TblPendingSignIns :: TblPendingSignIns(id_hash: adt(strata.types.Hash, []), principal: adt(strata.types.PrincipalId, []), method: str, factors: u64, attempts: u64, expires_at: adt(strata.types.Timestamp, [])).
derive $TblPendingSignIns :: [eq, cmp].
type $TblPendingSignInsKey :: TblPendingSignInsKey(id_hash: adt(strata.types.Hash, [])).
derive $TblPendingSignInsKey :: [eq, cmp].
note $TblPendingSignIns :: doc("Record tbl-pending-sign-ins. Its specification facts are the typed value $spec_record_tbl_pending_sign_ins of 20-spec-sections.nl.").

type $TblRecoveryRequests :: TblRecoveryRequests(id_hash: adt(strata.types.Hash, []), principal: adt(strata.types.PrincipalId, []), login: str, token_hash: adt(strata.types.Hash, []), cancel_hash: adt(strata.types.Hash, []), requested_at: adt(strata.types.Timestamp, []), completes_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, [])).
derive $TblRecoveryRequests :: [eq, cmp].
type $TblRecoveryRequestsKey :: TblRecoveryRequestsKey(id_hash: adt(strata.types.Hash, [])).
derive $TblRecoveryRequestsKey :: [eq, cmp].
note $TblRecoveryRequests :: doc("Record tbl-recovery-requests. Its specification facts are the typed value $spec_record_tbl_recovery_requests of 20-spec-sections.nl.").

type $TblSamlRequests :: TblSamlRequests(id_hash: adt(strata.types.Hash, []), provider: str, request_id: str, binding_hash: adt(strata.types.Hash, []), origin: str, principal: option(adt(strata.types.PrincipalId, [])), expires_at: adt(strata.types.Timestamp, [])).
derive $TblSamlRequests :: [eq, cmp].
type $TblSamlRequestsKey :: TblSamlRequestsKey(id_hash: adt(strata.types.Hash, [])).
derive $TblSamlRequestsKey :: [eq, cmp].
note $TblSamlRequests :: doc("Record tbl-saml-requests. Its specification facts are the typed value $spec_record_tbl_saml_requests of 20-spec-sections.nl.").

type $TblSamlAssertions :: TblSamlAssertions(provider: str, id_hash: adt(strata.types.Hash, []), expires_at: adt(strata.types.Timestamp, [])).
derive $TblSamlAssertions :: [eq, cmp].
type $TblSamlAssertionsKey :: TblSamlAssertionsKey(provider: str, id_hash: adt(strata.types.Hash, [])).
derive $TblSamlAssertionsKey :: [eq, cmp].
note $TblSamlAssertions :: doc("Record tbl-saml-assertions. Its specification facts are the typed value $spec_record_tbl_saml_assertions of 20-spec-sections.nl.").

type $TblIdentityDocs :: TblIdentityDocs(kind: str, key: str, value: str).
derive $TblIdentityDocs :: [eq, cmp].
type $TblIdentityDocsKey :: TblIdentityDocsKey(kind: str, key: str).
derive $TblIdentityDocsKey :: [eq, cmp].
note $TblIdentityDocs :: doc("Record tbl-identity-docs. Its specification facts are the typed value $spec_record_tbl_identity_docs of 20-spec-sections.nl.").

type $RecAuditAnchor :: RecAuditAnchor(tenant_id: adt(strata.types.TenantId, []), head_seq: u64, head_hash: adt(strata.types.Hash, []), anchored_at: adt(strata.types.Timestamp, [])).
derive $RecAuditAnchor :: [eq, cmp].
type $RecAuditAnchorKey :: RecAuditAnchorKey(tenant_id: adt(strata.types.TenantId, []), head_seq: u64).
derive $RecAuditAnchorKey :: [eq, cmp].
note $RecAuditAnchor :: doc("Record rec-audit-anchor. Its specification facts are the typed value $spec_record_rec_audit_anchor of 20-spec-sections.nl.").

type $RecDeletionRequest :: RecDeletionRequest(tenant_id: adt(strata.types.TenantId, []), requested_by: adt(strata.types.PrincipalId, []), requested_at: adt(strata.types.Timestamp, []), executes_at: adt(strata.types.Timestamp, []), cancelled_at: option(adt(strata.types.Timestamp, []))).
derive $RecDeletionRequest :: [eq, cmp].
type $RecDeletionRequestKey :: RecDeletionRequestKey(tenant_id: adt(strata.types.TenantId, [])).
derive $RecDeletionRequestKey :: [eq, cmp].
note $RecDeletionRequest :: doc("Record rec-deletion-request. Its specification facts are the typed value $spec_record_rec_deletion_request of 20-spec-sections.nl.").

type $RecMessageSend :: RecMessageSend(send_id: adt(strata.types.SendId, []), idempotency_key: str, request_hash: adt(strata.types.Hash, []), channel: adt(strata.types.SendChannel, []), category: adt(strata.types.MessageCategoryId, []), allowance_class: adt(strata.types.AllowanceClass, []), reference: option(adt(strata.types.SendReference, [])), state: adt(strata.types.SendState, []), batches: u32, cursor: option(adt(strata.types.Text, [])), sent: u32, held: u32, suppressed: u32, failed: u32, created_at: adt(strata.types.Timestamp, [])).
derive $RecMessageSend :: [eq, cmp].
type $RecMessageSendKey :: RecMessageSendKey(send_id: adt(strata.types.SendId, [])).
derive $RecMessageSendKey :: [eq, cmp].
note $RecMessageSend :: doc("Record rec-message-send. Its specification facts are the typed value $spec_record_rec_message_send of 20-spec-sections.nl.").

type $RecMessageCategory :: RecMessageCategory(category_id: adt(strata.types.MessageCategoryId, []), purpose: adt(strata.types.MessageCategoryPurpose, []), name: adt(strata.types.Text, [])).
derive $RecMessageCategory :: [eq, cmp].
type $RecMessageCategoryKey :: RecMessageCategoryKey(category_id: adt(strata.types.MessageCategoryId, [])).
derive $RecMessageCategoryKey :: [eq, cmp].
note $RecMessageCategory :: doc("Record rec-message-category. Its specification facts are the typed value $spec_record_rec_message_category of 20-spec-sections.nl.").

type $RecNoticeTemplate :: RecNoticeTemplate(template_id: adt(strata.types.TemplateId, []), title: adt(strata.types.Text, []), blocks: adt(strata.types.StructuredBlocks, [])).
derive $RecNoticeTemplate :: [eq, cmp].
type $RecNoticeTemplateKey :: RecNoticeTemplateKey(template_id: adt(strata.types.TemplateId, [])).
derive $RecNoticeTemplateKey :: [eq, cmp].
note $RecNoticeTemplate :: doc("Record rec-notice-template. Its specification facts are the typed value $spec_record_rec_notice_template of 20-spec-sections.nl.").

type $RecNotificationPreference :: RecNotificationPreference(preference_id: adt(strata.types.Identifier, []), person: adt(strata.types.PrincipalId, []), category: adt(strata.types.MessageCategoryId, []), channel: adt(strata.types.NotificationChannel, []), mode: adt(strata.types.NotificationMode, []), period: option(adt(strata.types.DigestPeriod, []))).
derive $RecNotificationPreference :: [eq, cmp].
type $RecNotificationPreferenceKey :: RecNotificationPreferenceKey(preference_id: adt(strata.types.Identifier, [])).
derive $RecNotificationPreferenceKey :: [eq, cmp].
note $RecNotificationPreference :: doc("Record rec-notification-preference. Its specification facts are the typed value $spec_record_rec_notification_preference of 20-spec-sections.nl.").

type $RecEventKind :: RecEventKind(kind: adt(strata.types.EventKind, []), fields: adt(strata.types.Text, []), readers: adt(strata.types.Text, [])).
derive $RecEventKind :: [eq, cmp].
type $RecEventKindKey :: RecEventKindKey(kind: adt(strata.types.EventKind, [])).
derive $RecEventKindKey :: [eq, cmp].
note $RecEventKind :: doc("Record rec-event-kind. Its specification facts are the typed value $spec_record_rec_event_kind of 20-spec-sections.nl.").

type $RecWebhookEndpoint :: RecWebhookEndpoint(endpoint: adt(strata.types.Text, []), workflow: adt(strata.types.WorkflowId, []), secret_sealed: adt(strata.types.Secret, []), previous_secret_sealed: option(adt(strata.types.Secret, [])), previous_valid_until: option(adt(strata.types.Timestamp, [])), event_ids_seen: option(adt(strata.types.Text, []))).
type $RecWebhookEndpointKey :: RecWebhookEndpointKey(endpoint: adt(strata.types.Text, [])).
derive $RecWebhookEndpointKey :: [eq, cmp].
note $RecWebhookEndpoint :: doc("Record rec-webhook-endpoint. Its specification facts are the typed value $spec_record_rec_webhook_endpoint of 20-spec-sections.nl.").

type $RecSegmentWake :: RecSegmentWake(segment_id: adt(strata.types.SegmentId, []), principal_id: adt(strata.types.PrincipalId, []), wake_at: adt(strata.types.Timestamp, [])).
derive $RecSegmentWake :: [eq, cmp].
type $RecSegmentWakeKey :: RecSegmentWakeKey(segment_id: adt(strata.types.SegmentId, []), principal_id: adt(strata.types.PrincipalId, [])).
derive $RecSegmentWakeKey :: [eq, cmp].
note $RecSegmentWake :: doc("Record rec-segment-wake. Its specification facts are the typed value $spec_record_rec_segment_wake of 20-spec-sections.nl.").

type $RecTenantOperationRun :: RecTenantOperationRun(operation: adt(strata.types.TenantOperationId, []), invoker: adt(strata.types.PrincipalId, []), idempotency_key: str, input_hash: adt(strata.types.Hash, []), result: adt(strata.types.TenantOperationResult, []), at: adt(strata.types.Timestamp, [])).
derive $RecTenantOperationRun :: [eq, cmp].
type $RecTenantOperationRunKey :: RecTenantOperationRunKey(operation: adt(strata.types.TenantOperationId, []), invoker: adt(strata.types.PrincipalId, []), idempotency_key: str).
derive $RecTenantOperationRunKey :: [eq, cmp].
note $RecTenantOperationRun :: doc("Record rec-tenant-operation-run. Its specification facts are the typed value $spec_record_rec_tenant_operation_run of 20-spec-sections.nl.").

type $RecTrigger :: RecTrigger(trigger_id: adt(strata.types.TriggerId, []), on: adt(strata.types.TriggerEvent, []), condition: option(adt(strata.types.Expr, [])), automation: adt(strata.types.WorkflowId, []), paused: bool, version: u64, defined_by: option(adt(strata.types.PrincipalId, []))).
derive $RecTrigger :: [eq, cmp].
type $RecTriggerKey :: RecTriggerKey(trigger_id: adt(strata.types.TriggerId, [])).
derive $RecTriggerKey :: [eq, cmp].
note $RecTrigger :: doc("Record rec-trigger. Its specification facts are the typed value $spec_record_rec_trigger of 20-spec-sections.nl.").

type $RecAutomation :: RecAutomation(workflow_id: adt(strata.types.WorkflowId, []), definition: adt(strata.types.AutomationDef, []), state: adt(strata.types.AutomationState, []), version: u64, acting_as: adt(strata.types.PrincipalId, []), defined_by: option(adt(strata.types.PrincipalId, [])), suspended_for: option(str)).
type $RecAutomationKey :: RecAutomationKey(workflow_id: adt(strata.types.WorkflowId, [])).
derive $RecAutomationKey :: [eq, cmp].
note $RecAutomation :: doc("Record rec-automation. Its specification facts are the typed value $spec_record_rec_automation of 20-spec-sections.nl.").

type $RecAutomationRunKey :: RecAutomationRunKey(workflow_id: adt(strata.types.WorkflowId, []), key_hash: str, run_id: adt(strata.types.RunId, []), at: adt(strata.types.Timestamp, [])).
derive $RecAutomationRunKey :: [eq, cmp].
type $RecAutomationRunKeyKey :: RecAutomationRunKeyKey(workflow_id: adt(strata.types.WorkflowId, []), key_hash: str).
derive $RecAutomationRunKeyKey :: [eq, cmp].
note $RecAutomationRunKey :: doc("Record rec-automation-run-key. Its specification facts are the typed value $spec_record_rec_automation_run_key of 20-spec-sections.nl.").

type $RecWorkflowStepRun :: RecWorkflowStepRun(run_id: adt(strata.types.RunId, []), sequence: u64, step: adt(strata.types.StepName, []), member: option(adt(strata.types.PrincipalId, [])), state: adt(strata.types.StepRunState, []), attempts: u32, job: option(adt(strata.types.JobId, [])), idempotency_key: str, result: option(adt(strata.types.AutomationStepResult, [])), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), error_text: option(adt(strata.types.Text, []))).
derive $RecWorkflowStepRun :: [eq, cmp].
type $RecWorkflowStepRunKey :: RecWorkflowStepRunKey(run_id: adt(strata.types.RunId, []), sequence: u64).
derive $RecWorkflowStepRunKey :: [eq, cmp].
note $RecWorkflowStepRun :: doc("Record rec-workflow-step-run. Its specification facts are the typed value $spec_record_rec_workflow_step_run of 20-spec-sections.nl.").

type $RecAutomationException :: RecAutomationException(exception_id: adt(strata.types.Identifier, []), kind: adt(strata.types.AutomationExceptionKind, []), reason: adt(strata.types.AutomationExceptionReason, []), trigger: option(adt(strata.types.TriggerId, [])), workflow_id: option(adt(strata.types.WorkflowId, [])), run_id: option(adt(strata.types.RunId, [])), step: option(adt(strata.types.StepName, [])), event_seq: option(u64), job_id: option(adt(strata.types.JobId, [])), hop: option(u64), at: adt(strata.types.Timestamp, []), detail: str, settled: bool).
derive $RecAutomationException :: [eq, cmp].
type $RecAutomationExceptionKey :: RecAutomationExceptionKey(exception_id: adt(strata.types.Identifier, [])).
derive $RecAutomationExceptionKey :: [eq, cmp].
note $RecAutomationException :: doc("Record rec-automation-exception. Its specification facts are the typed value $spec_record_rec_automation_exception of 20-spec-sections.nl.").

type $TblRuntimeRecords :: TblRuntimeRecords(collection: str, key: str, version: u64, data: adt(strata.types.Json, []), updated_at: option(adt(strata.types.Timestamp, []))).
type $TblRuntimeRecordsKey :: TblRuntimeRecordsKey(collection: str, key: str).
derive $TblRuntimeRecordsKey :: [eq, cmp].
note $TblRuntimeRecords :: doc("Record tbl-runtime-records. Its specification facts are the typed value $spec_record_tbl_runtime_records of 20-spec-sections.nl.").

type $TblRuntimeOutbox :: TblRuntimeOutbox(id: u64, source: str, key: str, receiver: str, event: adt(strata.types.Json, []), created_at: adt(strata.types.Timestamp, []), attempts: u64, next_attempt_at: adt(strata.types.Timestamp, []), last_error: option(str), delivery: str, not_before: adt(strata.types.Timestamp, [])).
type $TblRuntimeOutboxKey :: TblRuntimeOutboxKey(id: u64).
derive $TblRuntimeOutboxKey :: [eq, cmp].
note $TblRuntimeOutbox :: doc("Record tbl-runtime-outbox. Its specification facts are the typed value $spec_record_tbl_runtime_outbox of 20-spec-sections.nl.").

type $TblRuntimeTimers :: TblRuntimeTimers(id: u64, machine: str, key: str, name: str, fire_at: adt(strata.types.Timestamp, []), event: adt(strata.types.Json, [])).
type $TblRuntimeTimersKey :: TblRuntimeTimersKey(id: u64).
derive $TblRuntimeTimersKey :: [eq, cmp].
note $TblRuntimeTimers :: doc("Record tbl-runtime-timers. Its specification facts are the typed value $spec_record_tbl_runtime_timers of 20-spec-sections.nl.").

type $TblRuntimeQueue :: TblRuntimeQueue(seq: u64, due: adt(strata.types.Timestamp, []), event: adt(strata.types.Json, []), target_machine: option(str), target_key: option(str), timer: option(str), source: str, source_key: str).
type $TblRuntimeQueueKey :: TblRuntimeQueueKey(seq: u64).
derive $TblRuntimeQueueKey :: [eq, cmp].
note $TblRuntimeQueue :: doc("Record tbl-runtime-queue. Its specification facts are the typed value $spec_record_tbl_runtime_queue of 20-spec-sections.nl.").

type $TblRuntimeDeadLetters :: TblRuntimeDeadLetters(id: u64, seq: u64, due: adt(strata.types.Timestamp, []), event: adt(strata.types.Json, []), target_machine: option(str), target_key: option(str), timer: option(str), source: str, source_key: str, error: str, at: adt(strata.types.Timestamp, [])).
type $TblRuntimeDeadLettersKey :: TblRuntimeDeadLettersKey(id: u64).
derive $TblRuntimeDeadLettersKey :: [eq, cmp].
note $TblRuntimeDeadLetters :: doc("Record tbl-runtime-dead-letters. Its specification facts are the typed value $spec_record_tbl_runtime_dead_letters of 20-spec-sections.nl.").

type $TblRuntimeTenant :: TblRuntimeTenant(only_row: u32, tenant: adt(strata.types.TenantId, [])).
derive $TblRuntimeTenant :: [eq, cmp].
type $TblRuntimeTenantKey :: TblRuntimeTenantKey(only_row: u32).
derive $TblRuntimeTenantKey :: [eq, cmp].
note $TblRuntimeTenant :: doc("Record tbl-runtime-tenant. Its specification facts are the typed value $spec_record_tbl_runtime_tenant of 20-spec-sections.nl.").

type $TblIdempotency :: TblIdempotency(principal: str, key: str, request_hash: adt(strata.types.Hash, []), recorded_at: adt(strata.types.Timestamp, []), revision: u64, last_position: option(u64), result: adt(strata.types.Json, []), expires_at: adt(strata.types.Timestamp, [])).
type $TblIdempotencyKey :: TblIdempotencyKey(principal: str, key: str).
derive $TblIdempotencyKey :: [eq, cmp].
note $TblIdempotency :: doc("Record tbl-idempotency. Its specification facts are the typed value $spec_record_tbl_idempotency of 20-spec-sections.nl.").

type $TblAuditLog :: TblAuditLog(seq: u64, at: adt(strata.types.Timestamp, []), kind: str, event: str, correlation: adt(strata.types.CorrelationId, []), data: adt(strata.types.Json, []), chain: option(adt(strata.types.Hash, []))).
type $TblAuditLogKey :: TblAuditLogKey(seq: u64).
derive $TblAuditLogKey :: [eq, cmp].
note $TblAuditLog :: doc("Record tbl-audit-log. Its specification facts are the typed value $spec_record_tbl_audit_log of 20-spec-sections.nl.").

type $TblJobs :: TblJobs(seq: u64, id: adt(strata.types.JobId, []), key: str, state: adt(strata.types.JobState, []), due_at: adt(strata.types.Timestamp, []), data: adt(strata.types.Json, [])).
type $TblJobsKey :: TblJobsKey(seq: u64).
derive $TblJobsKey :: [eq, cmp].
note $TblJobs :: doc("Record tbl-jobs. Its specification facts are the typed value $spec_record_tbl_jobs of 20-spec-sections.nl.").

type $TblAutomationRuns :: TblAutomationRuns(seq: u64, run: adt(strata.types.RunId, []), automation: adt(strata.types.WorkflowId, []), state: adt(strata.types.RunState, []), data: adt(strata.types.Json, [])).
type $TblAutomationRunsKey :: TblAutomationRunsKey(seq: u64).
derive $TblAutomationRunsKey :: [eq, cmp].
note $TblAutomationRuns :: doc("Record tbl-automation-runs. Its specification facts are the typed value $spec_record_tbl_automation_runs of 20-spec-sections.nl.").

type $TblAutomationSteps :: TblAutomationSteps(run: adt(strata.types.RunId, []), sequence: u64, data: adt(strata.types.Json, [])).
type $TblAutomationStepsKey :: TblAutomationStepsKey(run: adt(strata.types.RunId, []), sequence: u64).
derive $TblAutomationStepsKey :: [eq, cmp].
note $TblAutomationSteps :: doc("Record tbl-automation-steps. Its specification facts are the typed value $spec_record_tbl_automation_steps of 20-spec-sections.nl.").

type $TblAutomationExceptions :: TblAutomationExceptions(seq: u64, id: adt(strata.types.Identifier, []), kind: adt(strata.types.AutomationExceptionKind, []), settled: bool, data: adt(strata.types.Json, [])).
type $TblAutomationExceptionsKey :: TblAutomationExceptionsKey(seq: u64).
derive $TblAutomationExceptionsKey :: [eq, cmp].
note $TblAutomationExceptions :: doc("Record tbl-automation-exceptions. Its specification facts are the typed value $spec_record_tbl_automation_exceptions of 20-spec-sections.nl.").

type $TblJobWake :: TblJobWake(tenant: adt(strata.types.TenantId, []), due_at: adt(strata.types.Timestamp, []), touched: u64).
derive $TblJobWake :: [eq, cmp].
type $TblJobWakeKey :: TblJobWakeKey(tenant: adt(strata.types.TenantId, [])).
derive $TblJobWakeKey :: [eq, cmp].
note $TblJobWake :: doc("Record tbl-job-wake. Its specification facts are the typed value $spec_record_tbl_job_wake of 20-spec-sections.nl.").

type $RecSegmentEvent :: RecSegmentEvent(position: u64, event: adt(strata.types.SegmentMembershipEvent, []), at: adt(strata.types.Timestamp, []), correlation: str, published: bool).
derive $RecSegmentEvent :: [eq, cmp].
type $RecSegmentEventKey :: RecSegmentEventKey(position: u64).
derive $RecSegmentEventKey :: [eq, cmp].
note $RecSegmentEvent :: doc("Record rec-segment-event. Its specification facts are the typed value $spec_record_rec_segment_event of 20-spec-sections.nl.").

type $RecSegmentErased :: RecSegmentErased(principal_id: adt(strata.types.PrincipalId, [])).
derive $RecSegmentErased :: [eq, cmp].
type $RecSegmentErasedKey :: RecSegmentErasedKey(principal_id: adt(strata.types.PrincipalId, [])).
derive $RecSegmentErasedKey :: [eq, cmp].
note $RecSegmentErased :: doc("Record rec-segment-erased. Its specification facts are the typed value $spec_record_rec_segment_erased of 20-spec-sections.nl.").

type $TblSchedules :: TblSchedules(id: adt(strata.types.ScheduleId, []), data: adt(strata.types.Json, [])).
type $TblSchedulesKey :: TblSchedulesKey(id: adt(strata.types.ScheduleId, [])).
derive $TblSchedulesKey :: [eq, cmp].
note $TblSchedules :: doc("Record tbl-schedules. Its specification facts are the typed value $spec_record_tbl_schedules of 20-spec-sections.nl.").

type $TblAutomationRunKeys :: TblAutomationRunKeys(automation: adt(strata.types.WorkflowId, []), key: adt(strata.types.Hash, []), run: adt(strata.types.RunId, [])).
derive $TblAutomationRunKeys :: [eq, cmp].
type $TblAutomationRunKeysKey :: TblAutomationRunKeysKey(automation: adt(strata.types.WorkflowId, []), key: adt(strata.types.Hash, [])).
derive $TblAutomationRunKeysKey :: [eq, cmp].
note $TblAutomationRunKeys :: doc("Record tbl-automation-run-keys. Its specification facts are the typed value $spec_record_tbl_automation_run_keys of 20-spec-sections.nl.").

type $TblPlatformSettings :: TblPlatformSettings(setting: adt(strata.types.SettingId, []), value: option(adt(strata.types.Json, [])), revision: u64, updated_at: adt(strata.types.Timestamp, [])).
type $TblPlatformSettingsKey :: TblPlatformSettingsKey(setting: adt(strata.types.SettingId, [])).
derive $TblPlatformSettingsKey :: [eq, cmp].
note $TblPlatformSettings :: doc("Record tbl-platform-settings. Its specification facts are the typed value $spec_record_tbl_platform_settings of 20-spec-sections.nl.").

type $TblSettingOverrides :: TblSettingOverrides(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str, revision: u64, data: adt(strata.types.Json, [])).
type $TblSettingOverridesKey :: TblSettingOverridesKey(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str).
derive $TblSettingOverridesKey :: [eq, cmp].
note $TblSettingOverrides :: doc("Record tbl-setting-overrides. Its specification facts are the typed value $spec_record_tbl_setting_overrides of 20-spec-sections.nl.").

type $TblSettingRevisions :: TblSettingRevisions(setting: adt(strata.types.SettingId, []), revision: u64).
derive $TblSettingRevisions :: [eq, cmp].
type $TblSettingRevisionsKey :: TblSettingRevisionsKey(setting: adt(strata.types.SettingId, [])).
derive $TblSettingRevisionsKey :: [eq, cmp].
note $TblSettingRevisions :: doc("Record tbl-setting-revisions. Its specification facts are the typed value $spec_record_tbl_setting_revisions of 20-spec-sections.nl.").

type $TblSegments :: TblSegments(id: adt(strata.types.SegmentId, []), name: str, version: u64, member_count: u64, data: adt(strata.types.Json, [])).
type $TblSegmentsKey :: TblSegmentsKey(id: adt(strata.types.SegmentId, [])).
derive $TblSegmentsKey :: [eq, cmp].
note $TblSegments :: doc("Record tbl-segments. Its specification facts are the typed value $spec_record_tbl_segments of 20-spec-sections.nl.").

type $TblSegmentMemberships :: TblSegmentMemberships(segment: adt(strata.types.SegmentId, []), principal: adt(strata.types.PrincipalId, []), version: u64, since: adt(strata.types.Timestamp, [])).
derive $TblSegmentMemberships :: [eq, cmp].
type $TblSegmentMembershipsKey :: TblSegmentMembershipsKey(segment: adt(strata.types.SegmentId, []), principal: adt(strata.types.PrincipalId, [])).
derive $TblSegmentMembershipsKey :: [eq, cmp].
note $TblSegmentMemberships :: doc("Record tbl-segment-memberships. Its specification facts are the typed value $spec_record_tbl_segment_memberships of 20-spec-sections.nl.").

type $TblSegmentWakes :: TblSegmentWakes(segment: adt(strata.types.SegmentId, []), principal: adt(strata.types.PrincipalId, []), wake_at: adt(strata.types.Timestamp, [])).
derive $TblSegmentWakes :: [eq, cmp].
type $TblSegmentWakesKey :: TblSegmentWakesKey(segment: adt(strata.types.SegmentId, []), principal: adt(strata.types.PrincipalId, [])).
derive $TblSegmentWakesKey :: [eq, cmp].
note $TblSegmentWakes :: doc("Record tbl-segment-wakes. Its specification facts are the typed value $spec_record_tbl_segment_wakes of 20-spec-sections.nl.").

type $TblSegmentBatches :: TblSegmentBatches(segment: adt(strata.types.SegmentId, []), scope: str, data: adt(strata.types.Json, [])).
type $TblSegmentBatchesKey :: TblSegmentBatchesKey(segment: adt(strata.types.SegmentId, []), scope: str).
derive $TblSegmentBatchesKey :: [eq, cmp].
note $TblSegmentBatches :: doc("Record tbl-segment-batches. Its specification facts are the typed value $spec_record_tbl_segment_batches of 20-spec-sections.nl.").

type $TblSegmentErased :: TblSegmentErased(principal: adt(strata.types.PrincipalId, [])).
derive $TblSegmentErased :: [eq, cmp].
type $TblSegmentErasedKey :: TblSegmentErasedKey(principal: adt(strata.types.PrincipalId, [])).
derive $TblSegmentErasedKey :: [eq, cmp].
note $TblSegmentErased :: doc("Record tbl-segment-erased. Its specification facts are the typed value $spec_record_tbl_segment_erased of 20-spec-sections.nl.").

type $TblSegmentEvents :: TblSegmentEvents(position: u64, data: adt(strata.types.Json, []), published: bool).
type $TblSegmentEventsKey :: TblSegmentEventsKey(position: u64).
derive $TblSegmentEventsKey :: [eq, cmp].
note $TblSegmentEvents :: doc("Record tbl-segment-events. Its specification facts are the typed value $spec_record_tbl_segment_events of 20-spec-sections.nl.").

type $TblObjectRevisions :: TblObjectRevisions(object: adt(strata.types.ObjectTypeId, []), revision: u64).
derive $TblObjectRevisions :: [eq, cmp].
type $TblObjectRevisionsKey :: TblObjectRevisionsKey(object: adt(strata.types.ObjectTypeId, [])).
derive $TblObjectRevisionsKey :: [eq, cmp].
note $TblObjectRevisions :: doc("Record tbl-object-revisions. Its specification facts are the typed value $spec_record_tbl_object_revisions of 20-spec-sections.nl.").

type $RecNotificationDigest :: RecNotificationDigest(digest_id: adt(strata.types.Identifier, []), person: adt(strata.types.PrincipalId, []), category: adt(strata.types.MessageCategoryId, []), channel: adt(strata.types.NotificationChannel, []), period_start: adt(strata.types.Timestamp, []), made_at: adt(strata.types.Timestamp, [])).
derive $RecNotificationDigest :: [eq, cmp].
type $RecNotificationDigestKey :: RecNotificationDigestKey(digest_id: adt(strata.types.Identifier, [])).
derive $RecNotificationDigestKey :: [eq, cmp].
note $RecNotificationDigest :: doc("Record rec-notification-digest. Its specification facts are the typed value $spec_record_rec_notification_digest of 20-spec-sections.nl.").

type $TblSummaries :: TblSummaries(summary_id: str, group_key: str, schema_version: u64, count: u64, sums: adt(strata.types.ValueMap, []), extremes: adt(strata.types.ValueMap, []), stamp: u64).
derive $TblSummaries :: [eq, cmp].
type $TblSummariesKey :: TblSummariesKey(summary_id: str, group_key: str).
derive $TblSummariesKey :: [eq, cmp].
note $TblSummaries :: doc("Record tbl-summaries. Its specification facts are the typed value $spec_record_tbl_summaries of 20-spec-sections.nl.").

type $TblFieldStats :: TblFieldStats(object_type: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), records: u64, distinct: u64, nulls: u64, common: adt(strata.types.ValueMap, [])).
derive $TblFieldStats :: [eq, cmp].
type $TblFieldStatsKey :: TblFieldStatsKey(object_type: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])).
derive $TblFieldStatsKey :: [eq, cmp].
note $TblFieldStats :: doc("Record tbl-field-stats. Its specification facts are the typed value $spec_record_tbl_field_stats of 20-spec-sections.nl.").

type $RecBuild :: RecBuild(build_id: str, target: str, schema_version: u64, state: str, position: option(str), ready_revision: option(u64)).
derive $RecBuild :: [eq, cmp].
type $RecBuildKey :: RecBuildKey(build_id: str).
derive $RecBuildKey :: [eq, cmp].
note $RecBuild :: doc("Record rec-build. Its specification facts are the typed value $spec_record_rec_build of 20-spec-sections.nl.").

type $RecFeedCursor :: RecFeedCursor(sink_id: str, generation: str, sequence: u64).
derive $RecFeedCursor :: [eq, cmp].
type $RecFeedCursorKey :: RecFeedCursorKey(sink_id: str).
derive $RecFeedCursorKey :: [eq, cmp].
note $RecFeedCursor :: doc("Record rec-feed-cursor. Its specification facts are the typed value $spec_record_rec_feed_cursor of 20-spec-sections.nl.").

type $RecReportRun :: RecReportRun(run_id: str, report: str, pinned_revision: u64, checkpoint: option(str), state: str).
derive $RecReportRun :: [eq, cmp].
type $RecReportRunKey :: RecReportRunKey(run_id: str).
derive $RecReportRunKey :: [eq, cmp].
note $RecReportRun :: doc("Record rec-report-run. Its specification facts are the typed value $spec_record_rec_report_run of 20-spec-sections.nl.").

type $RecBulkRun :: RecBulkRun(run_id: str, kind: str, batches_done: u64, idempotency_key: str, state: str).
derive $RecBulkRun :: [eq, cmp].
type $RecBulkRunKey :: RecBulkRunKey(run_id: str).
derive $RecBulkRunKey :: [eq, cmp].
note $RecBulkRun :: doc("Record rec-bulk-run. Its specification facts are the typed value $spec_record_rec_bulk_run of 20-spec-sections.nl.").

type $RecWorkflowBranch :: RecWorkflowBranch(run_id: adt(strata.types.Identifier, []), branch_id: adt(strata.types.Identifier, []), cursor_step: adt(strata.types.Identifier, []), state: adt(strata.types.Identifier, [])).
derive $RecWorkflowBranch :: [eq, cmp].
type $RecWorkflowBranchKey :: RecWorkflowBranchKey(run_id: adt(strata.types.Identifier, []), branch_id: adt(strata.types.Identifier, [])).
derive $RecWorkflowBranchKey :: [eq, cmp].
note $RecWorkflowBranch :: doc("Record rec-workflow-branch. Its specification facts are the typed value $spec_record_rec_workflow_branch of 20-spec-sections.nl.").

type $RecRunSignal :: RecRunSignal(signal_id: adt(strata.types.Identifier, []), correlation: adt(strata.types.Identifier, []), payload_hash: adt(strata.types.Hash, []), outcome: adt(strata.types.Identifier, [])).
derive $RecRunSignal :: [eq, cmp].
type $RecRunSignalKey :: RecRunSignalKey(signal_id: adt(strata.types.Identifier, [])).
derive $RecRunSignalKey :: [eq, cmp].
note $RecRunSignal :: doc("Record rec-run-signal. Its specification facts are the typed value $spec_record_rec_run_signal of 20-spec-sections.nl.").

type $RecBusinessCalendar :: RecBusinessCalendar(calendar_id: adt(strata.types.Identifier, []), version: u32, zone: adt(strata.types.Identifier, []), working_days: adt(strata.types.Identifier, []), holidays: adt(strata.types.Identifier, []), working_hours: adt(strata.types.Identifier, [])).
derive $RecBusinessCalendar :: [eq, cmp].
type $RecBusinessCalendarKey :: RecBusinessCalendarKey(calendar_id: adt(strata.types.Identifier, []), version: u32).
derive $RecBusinessCalendarKey :: [eq, cmp].
note $RecBusinessCalendar :: doc("Record rec-business-calendar. Its specification facts are the typed value $spec_record_rec_business_calendar of 20-spec-sections.nl.").

type $RecSlaClock :: RecSlaClock(clock_id: adt(strata.types.Identifier, []), calendar_id: adt(strata.types.Identifier, []), target: u64, accrued: u64, state: adt(strata.types.Identifier, []), due_at: u64).
derive $RecSlaClock :: [eq, cmp].
type $RecSlaClockKey :: RecSlaClockKey(clock_id: adt(strata.types.Identifier, [])).
derive $RecSlaClockKey :: [eq, cmp].
note $RecSlaClock :: doc("Record rec-sla-clock. Its specification facts are the typed value $spec_record_rec_sla_clock of 20-spec-sections.nl.").

type $RecEventSubscription :: RecEventSubscription(subscription_id: adt(strata.types.Identifier, []), selector: adt(strata.types.Identifier, []), acked_offset: u64, owner_principal: adt(strata.types.Identifier, [])).
derive $RecEventSubscription :: [eq, cmp].
type $RecEventSubscriptionKey :: RecEventSubscriptionKey(subscription_id: adt(strata.types.Identifier, [])).
derive $RecEventSubscriptionKey :: [eq, cmp].
note $RecEventSubscription :: doc("Record rec-event-subscription. Its specification facts are the typed value $spec_record_rec_event_subscription of 20-spec-sections.nl.").

type $TblRecordRevisions :: TblRecordRevisions(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), revision: u64, tx_time: u64, valid_from: u64, valid_to: option(u64), actor: str, data: adt(strata.types.Record, [])).
type $TblRecordRevisionsKey :: TblRecordRevisionsKey(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), revision: u64).
derive $TblRecordRevisionsKey :: [eq, cmp].
note $TblRecordRevisions :: doc("Record tbl-record-revisions. Its specification facts are the typed value $spec_record_tbl_record_revisions of 20-spec-sections.nl.").

type $RecSequenceCounter :: RecSequenceCounter(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), period: adt(strata.types.Identifier, []), next: u64).
derive $RecSequenceCounter :: [eq, cmp].
type $RecSequenceCounterKey :: RecSequenceCounterKey(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), period: adt(strata.types.Identifier, [])).
derive $RecSequenceCounterKey :: [eq, cmp].
note $RecSequenceCounter :: doc("Record rec-sequence-counter. Its specification facts are the typed value $spec_record_rec_sequence_counter of 20-spec-sections.nl.").

type $RecReadEvent :: RecReadEvent(seq: u64, principal: adt(strata.types.PrincipalId, []), target: str, contract: str, at: u64).
derive $RecReadEvent :: [eq, cmp].
type $RecReadEventKey :: RecReadEventKey(seq: u64).
derive $RecReadEventKey :: [eq, cmp].
note $RecReadEvent :: doc("Record rec-read-event. Its specification facts are the typed value $spec_record_rec_read_event of 20-spec-sections.nl.").

type $RecDocumentTemplate :: RecDocumentTemplate(template_id: adt(strata.types.Identifier, []), version: u32, object: adt(strata.types.ObjectTypeId, []), layout: str).
derive $RecDocumentTemplate :: [eq, cmp].
type $RecDocumentTemplateKey :: RecDocumentTemplateKey(template_id: adt(strata.types.Identifier, []), version: u32).
derive $RecDocumentTemplateKey :: [eq, cmp].
note $RecDocumentTemplate :: doc("Record rec-document-template. Its specification facts are the typed value $spec_record_rec_document_template of 20-spec-sections.nl.").

type $RecTemplateAuthor :: RecTemplateAuthor(author_key: str, name: str, slug: str, title: option(str), bio: option(adt(strata.types.Text, [])), principal: option(adt(strata.types.PrincipalId, []))).
derive $RecTemplateAuthor :: [eq, cmp].
type $RecTemplateAuthorKey :: RecTemplateAuthorKey(author_key: str).
derive $RecTemplateAuthorKey :: [eq, cmp].
note $RecTemplateAuthor :: doc("Record rec-template-author. Its specification facts are the typed value $spec_record_rec_template_author of 20-spec-sections.nl.").

type $RecRegulatedRecord :: RecRegulatedRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64, data: adt(strata.types.Record, [])).
type $RecRegulatedRecordKey :: RecRegulatedRecordKey(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])).
derive $RecRegulatedRecordKey :: [eq, cmp].
note $RecRegulatedRecord :: doc("Record rec-regulated-record. Its specification facts are the typed value $spec_record_rec_regulated_record of 20-spec-sections.nl.").

type $RecCell :: RecCell(cell_id: adt(strata.types.CellId, []), backend: adt(strata.types.StorageBackend, []), region: adt(strata.types.RegionId, []), zone: str, state: adt(strata.types.CellState, []), capacity_tenants: u64, capacity_bytes: u64, dedicated_to: option(adt(strata.types.TenantId, []))).
derive $RecCell :: [eq, cmp].
type $RecCellKey :: RecCellKey(cell_id: adt(strata.types.CellId, [])).
derive $RecCellKey :: [eq, cmp].
note $RecCell :: doc("Record rec-cell. Its specification facts are the typed value $spec_record_rec_cell of 20-spec-sections.nl.").

type $RecTenantExportManifest :: RecTenantExportManifest(export_id: adt(strata.types.Identifier, []), tenant_id: adt(strata.types.TenantId, []), profile: adt(strata.types.ExportProfile, []), format_version: u32, layout_version: u32, kernel_version: str, source_backend: adt(strata.types.StorageBackend, []), source_cell: adt(strata.types.CellId, []), generation: str, from_position: u64, journal_position: u64, state_hash: adt(strata.types.Hash, []), parts_hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, [])).
derive $RecTenantExportManifest :: [eq, cmp].
type $RecTenantExportManifestKey :: RecTenantExportManifestKey(export_id: adt(strata.types.Identifier, [])).
derive $RecTenantExportManifestKey :: [eq, cmp].
note $RecTenantExportManifest :: doc("Record rec-tenant-export-manifest. Its specification facts are the typed value $spec_record_rec_tenant_export_manifest of 20-spec-sections.nl.").

type $RecFormatWriteVersion :: RecFormatWriteVersion(kind: str, write_version: u32, newest_known: u32, raised_by: option(adt(strata.types.ReleaseId, []))).
derive $RecFormatWriteVersion :: [eq, cmp].
type $RecFormatWriteVersionKey :: RecFormatWriteVersionKey(kind: str).
derive $RecFormatWriteVersionKey :: [eq, cmp].
note $RecFormatWriteVersion :: doc("Record rec-format-write-version. Its specification facts are the typed value $spec_record_rec_format_write_version of 20-spec-sections.nl.").

type $RecWriterSwitch :: RecWriterSwitch(tenant_id: adt(strata.types.TenantId, []), release_id: adt(strata.types.ReleaseId, []), from_colour: adt(strata.types.ColourId, []), to_colour: adt(strata.types.ColourId, []), generation: str, wave: u32, state: str).
derive $RecWriterSwitch :: [eq, cmp].
type $RecWriterSwitchKey :: RecWriterSwitchKey(tenant_id: adt(strata.types.TenantId, []), release_id: adt(strata.types.ReleaseId, [])).
derive $RecWriterSwitchKey :: [eq, cmp].
note $RecWriterSwitch :: doc("Record rec-writer-switch. Its specification facts are the typed value $spec_record_rec_writer_switch of 20-spec-sections.nl.").

type $RecLayoutStep :: RecLayoutStep(tenant_id: adt(strata.types.TenantId, []), version: u32, name: str, phase: str, readable_by: str, applied_by: adt(strata.types.ReleaseId, []), applied_at: adt(strata.types.Timestamp, [])).
derive $RecLayoutStep :: [eq, cmp].
type $RecLayoutStepKey :: RecLayoutStepKey(tenant_id: adt(strata.types.TenantId, []), version: u32).
derive $RecLayoutStepKey :: [eq, cmp].
note $RecLayoutStep :: doc("Record rec-layout-step. Its specification facts are the typed value $spec_record_rec_layout_step of 20-spec-sections.nl.").

type $RecQuarantinedJob :: RecQuarantinedJob(job_id: adt(strata.types.JobId, []), raw: str, claimed_format_version: option(u32), error: str, quarantined_at: adt(strata.types.Timestamp, []), released_at: option(adt(strata.types.Timestamp, [])), discarded_by: option(adt(strata.types.PrincipalId, []))).
derive $RecQuarantinedJob :: [eq, cmp].
type $RecQuarantinedJobKey :: RecQuarantinedJobKey(job_id: adt(strata.types.JobId, [])).
derive $RecQuarantinedJobKey :: [eq, cmp].
note $RecQuarantinedJob :: doc("Record rec-quarantined-job. Its specification facts are the typed value $spec_record_rec_quarantined_job of 20-spec-sections.nl.").
