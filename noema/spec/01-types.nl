module strata.types.

type $Timestamp :: Timestamp(v: i64).
type $DurationMs :: DurationMs(v: u64).
type $Uuid :: Uuid(v: str).
type $Json :: JNull | JBool(v: bool) | JNum(v: str) | JStr(v: str) | JList(v: array(adt($Json, []))) | JObject(v: map(str, adt($Json, []))).
type $Result(A, E) :: Ok(value: A) | Err(error: E).
derive $Result :: [eq, cmp].
derive $Timestamp :: [eq, cmp].
derive $DurationMs :: [eq, cmp].
derive $Uuid :: [eq, cmp].
derive $Json :: [eq, cmp].
type $TenantId :: TenantId(v: str).
note $TenantId :: doc("Declared type tenant-id. Its specification facts are the typed value $spec_type_tenant_id of 26-types.nl.").
derive $TenantId :: [eq, cmp].
type $PrincipalId :: PrincipalId(v: str).
note $PrincipalId :: doc("Declared type principal-id. Its specification facts are the typed value $spec_type_principal_id of 26-types.nl.").
derive $PrincipalId :: [eq, cmp].
type $SessionId :: SessionId(v: str).
note $SessionId :: doc("Declared type session-id. Its specification facts are the typed value $spec_type_session_id of 26-types.nl.").
derive $SessionId :: [eq, cmp].
type $ObjectTypeId :: ObjectTypeId(v: str).
note $ObjectTypeId :: doc("Declared type object-type-id. Its specification facts are the typed value $spec_type_object_type_id of 26-types.nl.").
derive $ObjectTypeId :: [eq, cmp].
type $WorkflowId :: WorkflowId(v: str).
note $WorkflowId :: doc("Declared type workflow-id. Its specification facts are the typed value $spec_type_workflow_id of 26-types.nl.").
derive $WorkflowId :: [eq, cmp].
type $RecordId :: RecordId(v: u64).
note $RecordId :: doc("Declared type record-id. Its specification facts are the typed value $spec_type_record_id of 26-types.nl.").
derive $RecordId :: [eq, cmp].
type $PlacementId :: PlacementId(v: adt(strata.types.Uuid, [])).
note $PlacementId :: doc("Declared type placement-id. Its specification facts are the typed value $spec_type_placement_id of 26-types.nl.").
derive $PlacementId :: [eq, cmp].
type $CredentialId :: CredentialId(v: adt(strata.types.Uuid, [])).
note $CredentialId :: doc("Declared type credential-id. Its specification facts are the typed value $spec_type_credential_id of 26-types.nl.").
derive $CredentialId :: [eq, cmp].
type $LinkId :: LinkId(v: adt(strata.types.Uuid, [])).
note $LinkId :: doc("Declared type link-id. Its specification facts are the typed value $spec_type_link_id of 26-types.nl.").
derive $LinkId :: [eq, cmp].
type $ProviderId :: ProviderId(v: adt(strata.types.Uuid, [])).
note $ProviderId :: doc("Declared type provider-id. Its specification facts are the typed value $spec_type_provider_id of 26-types.nl.").
derive $ProviderId :: [eq, cmp].
type $ChallengeId :: ChallengeId(v: adt(strata.types.Uuid, [])).
note $ChallengeId :: doc("Declared type challenge-id. Its specification facts are the typed value $spec_type_challenge_id of 26-types.nl.").
derive $ChallengeId :: [eq, cmp].
type $GrantId :: GrantId(v: adt(strata.types.Uuid, [])).
note $GrantId :: doc("Declared type grant-id. Its specification facts are the typed value $spec_type_grant_id of 26-types.nl.").
derive $GrantId :: [eq, cmp].
type $JobId :: JobId(v: adt(strata.types.Uuid, [])).
note $JobId :: doc("Declared type job-id. Its specification facts are the typed value $spec_type_job_id of 26-types.nl.").
derive $JobId :: [eq, cmp].
type $ScheduleId :: ScheduleId(v: adt(strata.types.Uuid, [])).
note $ScheduleId :: doc("Declared type schedule-id. Its specification facts are the typed value $spec_type_schedule_id of 26-types.nl.").
derive $ScheduleId :: [eq, cmp].
type $RunId :: RunId(v: adt(strata.types.Uuid, [])).
note $RunId :: doc("Declared type run-id. Its specification facts are the typed value $spec_type_run_id of 26-types.nl.").
derive $RunId :: [eq, cmp].
type $ProposalId :: ProposalId(v: adt(strata.types.Uuid, [])).
note $ProposalId :: doc("Declared type proposal-id. Its specification facts are the typed value $spec_type_proposal_id of 26-types.nl.").
derive $ProposalId :: [eq, cmp].
type $SubmissionId :: SubmissionId(v: adt(strata.types.Uuid, [])).
note $SubmissionId :: doc("Declared type submission-id. Its specification facts are the typed value $spec_type_submission_id of 26-types.nl.").
derive $SubmissionId :: [eq, cmp].
type $ConversationId :: ConversationId(v: adt(strata.types.Uuid, [])).
note $ConversationId :: doc("Declared type conversation-id. Its specification facts are the typed value $spec_type_conversation_id of 26-types.nl.").
derive $ConversationId :: [eq, cmp].
type $TurnId :: TurnId(v: adt(strata.types.Uuid, [])).
note $TurnId :: doc("Declared type turn-id. Its specification facts are the typed value $spec_type_turn_id of 26-types.nl.").
derive $TurnId :: [eq, cmp].
type $PendingId :: PendingId(v: adt(strata.types.Uuid, [])).
note $PendingId :: doc("Declared type pending-id. Its specification facts are the typed value $spec_type_pending_id of 26-types.nl.").
derive $PendingId :: [eq, cmp].
type $ConsentId :: ConsentId(v: adt(strata.types.Uuid, [])).
note $ConsentId :: doc("Declared type consent-id. Its specification facts are the typed value $spec_type_consent_id of 26-types.nl.").
derive $ConsentId :: [eq, cmp].
type $VisitorId :: VisitorId(v: adt(strata.types.Uuid, [])).
note $VisitorId :: doc("Declared type visitor-id. Its specification facts are the typed value $spec_type_visitor_id of 26-types.nl.").
derive $VisitorId :: [eq, cmp].
type $LogId :: LogId(v: adt(strata.types.Uuid, [])).
note $LogId :: doc("Declared type log-id. Its specification facts are the typed value $spec_type_log_id of 26-types.nl.").
derive $LogId :: [eq, cmp].
type $RequestId :: RequestId(v: adt(strata.types.Uuid, [])).
note $RequestId :: doc("Declared type request-id. Its specification facts are the typed value $spec_type_request_id of 26-types.nl.").
derive $RequestId :: [eq, cmp].
type $KeyId :: KeyId(v: adt(strata.types.Uuid, [])).
note $KeyId :: doc("Declared type key-id. Its specification facts are the typed value $spec_type_key_id of 26-types.nl.").
derive $KeyId :: [eq, cmp].
type $SubprocessorId :: SubprocessorId(v: adt(strata.types.Uuid, [])).
note $SubprocessorId :: doc("Declared type subprocessor-id. Its specification facts are the typed value $spec_type_subprocessor_id of 26-types.nl.").
derive $SubprocessorId :: [eq, cmp].
type $HoldId :: HoldId(v: adt(strata.types.Uuid, [])).
note $HoldId :: doc("Declared type hold-id. Its specification facts are the typed value $spec_type_hold_id of 26-types.nl.").
derive $HoldId :: [eq, cmp].
type $MessageId :: MessageId(v: adt(strata.types.Uuid, [])).
note $MessageId :: doc("Declared type message-id. Its specification facts are the typed value $spec_type_message_id of 26-types.nl.").
derive $MessageId :: [eq, cmp].
type $ReleaseId :: ReleaseId(v: adt(strata.types.Uuid, [])).
note $ReleaseId :: doc("Declared type release-id. Its specification facts are the typed value $spec_type_release_id of 26-types.nl.").
derive $ReleaseId :: [eq, cmp].
type $MoveId :: MoveId(v: adt(strata.types.Uuid, [])).
note $MoveId :: doc("Declared type move-id. Its specification facts are the typed value $spec_type_move_id of 26-types.nl.").
derive $MoveId :: [eq, cmp].
type $CorrelationId :: CorrelationId(v: adt(strata.types.Uuid, [])).
note $CorrelationId :: doc("Declared type correlation-id. Its specification facts are the typed value $spec_type_correlation_id of 26-types.nl.").
derive $CorrelationId :: [eq, cmp].
type $Identifier :: Identifier(v: adt(strata.types.Uuid, [])).
note $Identifier :: doc("Declared type identifier. Its specification facts are the typed value $spec_type_identifier of 26-types.nl.").
derive $Identifier :: [eq, cmp].
type $ClusterId :: ClusterId(v: str).
note $ClusterId :: doc("Declared type cluster-id. Its specification facts are the typed value $spec_type_cluster_id of 26-types.nl.").
derive $ClusterId :: [eq, cmp].
type $CellId :: CellId(v: str).
note $CellId :: doc("Declared type cell-id. Its specification facts are the typed value $spec_type_cell_id of 26-types.nl.").
derive $CellId :: [eq, cmp].
type $RegionId :: RegionId(v: str).
note $RegionId :: doc("Declared type region-id. Its specification facts are the typed value $spec_type_region_id of 26-types.nl.").
derive $RegionId :: [eq, cmp].
type $DatabaseId :: DatabaseId(v: str).
note $DatabaseId :: doc("Declared type database-id. Its specification facts are the typed value $spec_type_database_id of 26-types.nl.").
derive $DatabaseId :: [eq, cmp].
type $PlanId :: PlanId(v: str).
note $PlanId :: doc("Declared type plan-id. Its specification facts are the typed value $spec_type_plan_id of 26-types.nl.").
derive $PlanId :: [eq, cmp].
type $FormId :: FormId(v: str).
note $FormId :: doc("Declared type form-id. Its specification facts are the typed value $spec_type_form_id of 26-types.nl.").
derive $FormId :: [eq, cmp].
type $TemplateId :: TemplateId(v: str).
note $TemplateId :: doc("Declared type template-id. Its specification facts are the typed value $spec_type_template_id of 26-types.nl.").
derive $TemplateId :: [eq, cmp].
type $EnvironmentId :: EnvironmentId(v: str).
note $EnvironmentId :: doc("Declared type environment-id. Its specification facts are the typed value $spec_type_environment_id of 26-types.nl.").
derive $EnvironmentId :: [eq, cmp].
type $ColourId :: ColourId(v: str).
note $ColourId :: doc("Declared type colour-id. Its specification facts are the typed value $spec_type_colour_id of 26-types.nl.").
derive $ColourId :: [eq, cmp].
type $MigrationId :: MigrationId(v: str).
note $MigrationId :: doc("Declared type migration-id. Its specification facts are the typed value $spec_type_migration_id of 26-types.nl.").
derive $MigrationId :: [eq, cmp].
type $Host :: Host(v: str).
note $Host :: doc("Declared type host. Its specification facts are the typed value $spec_type_host of 26-types.nl.").
derive $Host :: [eq, cmp].
type $DisplayName :: DisplayName(v: str).
note $DisplayName :: doc("Declared type display-name. Its specification facts are the typed value $spec_type_display_name of 26-types.nl.").
derive $DisplayName :: [eq, cmp].
type $EmailAddress :: EmailAddress(v: str).
note $EmailAddress :: doc("Declared type email-address. Its specification facts are the typed value $spec_type_email_address of 26-types.nl.").
derive $EmailAddress :: [eq, cmp].
type $Hash :: Hash(v: str).
note $Hash :: doc("Declared type hash. Its specification facts are the typed value $spec_type_hash of 26-types.nl.").
derive $Hash :: [eq, cmp].
type $ExternalSubject :: ExternalSubject(v: str).
note $ExternalSubject :: doc("Declared type external-subject. Its specification facts are the typed value $spec_type_external_subject of 26-types.nl.").
derive $ExternalSubject :: [eq, cmp].
type $Url :: Url(v: str).
note $Url :: doc("Declared type url. Its specification facts are the typed value $spec_type_url of 26-types.nl.").
derive $Url :: [eq, cmp].
type $Domain :: Domain(v: str).
note $Domain :: doc("Declared type domain. Its specification facts are the typed value $spec_type_domain of 26-types.nl.").
derive $Domain :: [eq, cmp].
type $IpAddress :: IpAddress(v: str).
note $IpAddress :: doc("Declared type ip-address. Its specification facts are the typed value $spec_type_ip_address of 26-types.nl.").
derive $IpAddress :: [eq, cmp].
type $AddressText :: AddressText(v: str).
note $AddressText :: doc("Declared type address-text. Its specification facts are the typed value $spec_type_address_text of 26-types.nl.").
derive $AddressText :: [eq, cmp].
type $Text :: Text(v: str).
note $Text :: doc("Declared type text. Its specification facts are the typed value $spec_type_text of 26-types.nl.").
derive $Text :: [eq, cmp].
type $Reference :: Reference(v: str).
note $Reference :: doc("Declared type reference. Its specification facts are the typed value $spec_type_reference of 26-types.nl.").
derive $Reference :: [eq, cmp].
type $WrappedSecret :: WrappedSecret(v: bytes).
note $WrappedSecret :: doc("Declared type wrapped-secret. Its specification facts are the typed value $spec_type_wrapped_secret of 26-types.nl.").
type $Secret :: Secret(v: bytes).
note $Secret :: doc("Declared type secret. Its specification facts are the typed value $spec_type_secret of 26-types.nl.").
type $Expression :: Expression(v: str).
note $Expression :: doc("Declared type expression. Its specification facts are the typed value $spec_type_expression of 26-types.nl.").
derive $Expression :: [eq, cmp].
type $ValueMap :: ValueMap(v: str).
note $ValueMap :: doc("Declared type value-map. Its specification facts are the typed value $spec_type_value_map of 26-types.nl.").
derive $ValueMap :: [eq, cmp].
type $ChangeSetText :: ChangeSetText(v: str).
note $ChangeSetText :: doc("Declared type change-set-text. Its specification facts are the typed value $spec_type_change_set_text of 26-types.nl.").
derive $ChangeSetText :: [eq, cmp].
type $StructuredBlocks :: StructuredBlocks(v: str).
note $StructuredBlocks :: doc("Declared type structured-blocks. Its specification facts are the typed value $spec_type_structured_blocks of 26-types.nl.").
derive $StructuredBlocks :: [eq, cmp].
type $Recurrence :: Recurrence(v: str).
note $Recurrence :: doc("Declared type recurrence. Its specification facts are the typed value $spec_type_recurrence of 26-types.nl.").
derive $Recurrence :: [eq, cmp].
type $WorkflowState :: WorkflowState(v: str).
note $WorkflowState :: doc("Declared type workflow-state. Its specification facts are the typed value $spec_type_workflow_state of 26-types.nl.").
derive $WorkflowState :: [eq, cmp].
type $TenantLifecycle :: Provisioning() | Active() | Suspended() | Moving() | Restoring() | Deleting().
note $TenantLifecycle :: doc("Declared type tenant-lifecycle. Its specification facts are the typed value $spec_type_tenant_lifecycle of 26-types.nl.").
derive $TenantLifecycle :: [eq, cmp].
type $PrincipalState :: Active() | Suspended() | Erased().
note $PrincipalState :: doc("Declared type principal-state. Its specification facts are the typed value $spec_type_principal_state of 26-types.nl.").
derive $PrincipalState :: [eq, cmp].
type $CertificateState :: Pending() | Valid() | Renewing() | Expired() | Failed().
note $CertificateState :: doc("Declared type certificate-state. Its specification facts are the typed value $spec_type_certificate_state of 26-types.nl.").
derive $CertificateState :: [eq, cmp].
type $DomainState :: Pending() | Proved().
note $DomainState :: doc("Declared type domain-state. Its specification facts are the typed value $spec_type_domain_state of 26-types.nl.").
derive $DomainState :: [eq, cmp].
type $JobState :: Waiting() | Leased() | Completed() | Failed() | Cancelled() | Unscheduled().
note $JobState :: doc("Declared type job-state. Its specification facts are the typed value $spec_type_job_state of 26-types.nl.").
derive $JobState :: [eq, cmp].
type $RunState :: Running() | Completed() | Failed() | Cancelled() | Compensating() | AwaitingApproval() | Waiting() | Suspended().
note $RunState :: doc("Declared type run-state. Its specification facts are the typed value $spec_type_run_state of 26-types.nl.").
derive $RunState :: [eq, cmp].
type $ProposalState :: Projecting() | AwaitingApproval() | Cleared() | Rejected() | Applied().
note $ProposalState :: doc("Declared type proposal-state. Its specification facts are the typed value $spec_type_proposal_state of 26-types.nl.").
derive $ProposalState :: [eq, cmp].
type $MessageState :: Queued() | Submitted() | Sent() | Failed() | Discarded() | Held() | Suppressed() | Delivered() | Bounced() | Complained().
note $MessageState :: doc("Declared type message-state. Its specification facts are the typed value $spec_type_message_state of 26-types.nl.").
derive $MessageState :: [eq, cmp].
type $ReleaseState :: Candidate() | Staged() | Live() | RolledBack().
note $ReleaseState :: doc("Declared type release-state. Its specification facts are the typed value $spec_type_release_state of 26-types.nl.").
derive $ReleaseState :: [eq, cmp].
type $MigrationState :: NotStarted() | Running() | Stopped() | Complete().
note $MigrationState :: doc("Declared type migration-state. Its specification facts are the typed value $spec_type_migration_state of 26-types.nl.").
derive $MigrationState :: [eq, cmp].
type $MoveState :: SourceServes() | Copying() | Frozen() | Verified() | TargetServes().
note $MoveState :: doc("Declared type move-state. Its specification facts are the typed value $spec_type_move_state of 26-types.nl.").
derive $MoveState :: [eq, cmp].
type $PrincipalKind :: Person() | Service() | Agent().
note $PrincipalKind :: doc("Declared type principal-kind. Its specification facts are the typed value $spec_type_principal_kind of 26-types.nl.").
derive $PrincipalKind :: [eq, cmp].
type $CredentialKind :: Password() | Passkey() | Totp().
note $CredentialKind :: doc("Declared type credential-kind. Its specification facts are the typed value $spec_type_credential_kind of 26-types.nl.").
derive $CredentialKind :: [eq, cmp].
type $ProviderProtocol :: Oidc() | Saml().
note $ProviderProtocol :: doc("Declared type provider-protocol. Its specification facts are the typed value $spec_type_provider_protocol of 26-types.nl.").
derive $ProviderProtocol :: [eq, cmp].
type $IdentityProviderKind :: Oidc(issuer: adt(strata.types.Url, []), algorithms: option(array(str)), subject_claim: option(str), email_verification: option(adt(strata.types.EmailVerification, [])), domain_claim: option(str), response_mode: option(adt(strata.types.OidcResponseMode, [])), client_secret_jwt: option(adt(strata.types.ClientSecretJwt, [])), name_from_form_post: option(bool)) | OidcIssuerTemplate(issuer_template: str, metadata_url: adt(strata.types.Url, []), allowed_directories: array(str), directory_claim: option(str), subject_claim: option(str), algorithms: option(array(str)), email_verification: option(adt(strata.types.EmailVerification, []))) | Oauth2Userinfo(authorization_url: adt(strata.types.Url, []), token_url: adt(strata.types.Url, []), userinfo_url: adt(strata.types.Url, []), subject_claim: str, emails_url: option(adt(strata.types.Url, [])), email_claim: option(str), name_claim: option(str)) | Saml(idp_entity_id: str, sso_url: adt(strata.types.Url, []), certificates: option(array(str)), certificate_files: option(array(str)), sp_entity_id: option(str), email_attribute: option(str), name_attribute: option(str), email_verified: option(bool), skew_secs: option(u32)).
note $IdentityProviderKind :: doc("Declared type identity-provider-kind. Its specification facts are the typed value $spec_type_identity_provider_kind of 26-types.nl.").
derive $IdentityProviderKind :: [eq, cmp].
type $ClientSecretJwt :: ClientSecretJwt(team_id: str, key_id: str, signing_key_env: str).
note $ClientSecretJwt :: doc("Declared type client-secret-jwt. Its specification facts are the typed value $spec_type_client_secret_jwt of 26-types.nl.").
derive $ClientSecretJwt :: [eq, cmp].
type $EmailVerification :: Claim() | Never().
note $EmailVerification :: doc("Declared type email-verification. Its specification facts are the typed value $spec_type_email_verification of 26-types.nl.").
derive $EmailVerification :: [eq, cmp].
type $OidcResponseMode :: Query() | Form_post().
note $OidcResponseMode :: doc("Declared type oidc-response-mode. Its specification facts are the typed value $spec_type_oidc_response_mode of 26-types.nl.").
derive $OidcResponseMode :: [eq, cmp].
type $ChallengeKind :: Link() | Oidc() | Saml().
note $ChallengeKind :: doc("Declared type challenge-kind. Its specification facts are the typed value $spec_type_challenge_kind of 26-types.nl.").
derive $ChallengeKind :: [eq, cmp].
type $ConversationState :: Open() | Closed().
note $ConversationState :: doc("Declared type conversation-state. Its specification facts are the typed value $spec_type_conversation_state of 26-types.nl.").
derive $ConversationState :: [eq, cmp].
type $TurnState :: Streaming() | Complete() | Interrupted() | Failed().
note $TurnState :: doc("Declared type turn-state. Its specification facts are the typed value $spec_type_turn_state of 26-types.nl.").
derive $TurnState :: [eq, cmp].
type $PendingActionState :: Previewed() | Confirmed() | Applied() | Cancelled() | Refused().
note $PendingActionState :: doc("Declared type pending-action-state. Its specification facts are the typed value $spec_type_pending_action_state of 26-types.nl.").
derive $PendingActionState :: [eq, cmp].
type $ConsentDecision :: Granted() | Refused() | Withdrawn().
note $ConsentDecision :: doc("Declared type consent-decision. Its specification facts are the typed value $spec_type_consent_decision of 26-types.nl.").
derive $ConsentDecision :: [eq, cmp].
type $SignalKind :: Log() | Span() | Metric().
note $SignalKind :: doc("Declared type signal-kind. Its specification facts are the typed value $spec_type_signal_kind of 26-types.nl.").
derive $SignalKind :: [eq, cmp].
type $JobAttemptOutcome :: Completed() | Failed() | Cancelled().
note $JobAttemptOutcome :: doc("Declared type job-attempt-outcome. Its specification facts are the typed value $spec_type_job_attempt_outcome of 26-types.nl.").
derive $JobAttemptOutcome :: [eq, cmp].
type $SubjectKeyState :: Live() | Destroyed().
note $SubjectKeyState :: doc("Declared type subject-key-state. Its specification facts are the typed value $spec_type_subject_key_state of 26-types.nl.").
derive $SubjectKeyState :: [eq, cmp].
type $SuppressionReason :: Bounce() | Complaint() | Unsubscribe().
note $SuppressionReason :: doc("Declared type suppression-reason. Its specification facts are the typed value $spec_type_suppression_reason of 26-types.nl.").
derive $SuppressionReason :: [eq, cmp].
type $RollbackClass :: RollbackSafe() | RollForwardOnly().
note $RollbackClass :: doc("Declared type rollback-class. Its specification facts are the typed value $spec_type_rollback_class of 26-types.nl.").
derive $RollbackClass :: [eq, cmp].
type $EnvironmentKind :: Stage() | Production().
note $EnvironmentKind :: doc("Declared type environment-kind. Its specification facts are the typed value $spec_type_environment_kind of 26-types.nl.").
derive $EnvironmentKind :: [eq, cmp].
type $AccessReport :: AccessReport(tenant: adt(strata.types.TenantId, []), grants: array(adt(strata.types.GrantId, [])), generated_at: adt(strata.types.Timestamp, [])).
note $AccessReport :: doc("Declared type access-report. Its specification facts are the typed value $spec_type_access_report of 26-types.nl.").
derive $AccessReport :: [eq, cmp].
type $Account :: Account(tenant: adt(strata.types.TenantId, []), login: str, principal: adt(strata.types.PrincipalId, []), display_name: str, password_hash: adt(strata.types.Hash, [])).
note $Account :: doc("Declared type account. Its specification facts are the typed value $spec_type_account of 26-types.nl.").
derive $Account :: [eq, cmp].
type $ActionPreview :: ActionPreview(pending: adt(strata.types.PendingId, []), creates: array(adt(strata.types.RecordId, [])), changes: array(adt(strata.types.RecordId, [])), removes: array(adt(strata.types.RecordId, [])), views: array(str), preview_hash: adt(strata.types.Hash, []), valid_until: adt(strata.types.Timestamp, [])).
note $ActionPreview :: doc("Declared type action-preview. Its specification facts are the typed value $spec_type_action_preview of 26-types.nl.").
derive $ActionPreview :: [eq, cmp].
type $AdapterCapabilities :: AdapterCapabilities(adapter: str, durable: bool, isolation: str, read_consistency: str, notes: array(str)).
note $AdapterCapabilities :: doc("Declared type adapter-capabilities. Its specification facts are the typed value $spec_type_adapter_capabilities of 26-types.nl.").
derive $AdapterCapabilities :: [eq, cmp].
type $AdapterHealth :: AdapterHealth(ok: bool, detail: str, tenants: u64, outbox_pending: u64).
note $AdapterHealth :: doc("Declared type adapter-health. Its specification facts are the typed value $spec_type_adapter_health of 26-types.nl.").
derive $AdapterHealth :: [eq, cmp].
type $AgentEntry :: AgentEntry(agent: adt(strata.types.PrincipalId, []), owner: adt(strata.types.PrincipalId, []), purpose: str, scopes: array(str), tier: str).
note $AgentEntry :: doc("Declared type agent-entry. Its specification facts are the typed value $spec_type_agent_entry of 26-types.nl.").
derive $AgentEntry :: [eq, cmp].
type $ApiError :: ApiError(code: adt(strata.types.ErrorCode, []), message: str, kind: option(str), failed: option(array(adt(strata.types.Check, []))), correlation: str).
note $ApiError :: doc("Declared type api-error. Its specification facts are the typed value $spec_type_api_error of 26-types.nl.").
derive $ApiError :: [eq, cmp].
type $ArchiveManifest :: ArchiveManifest(files: array(str), hashes: array(adt(strata.types.Hash, [])), not_carried: array(str)).
note $ArchiveManifest :: doc("Declared type archive-manifest. Its specification facts are the typed value $spec_type_archive_manifest of 26-types.nl.").
derive $ArchiveManifest :: [eq, cmp].
type $ArchiveRef :: ArchiveRef(v: str).
note $ArchiveRef :: doc("Declared type archive-ref. Its specification facts are the typed value $spec_type_archive_ref of 26-types.nl.").
derive $ArchiveRef :: [eq, cmp].
type $AuditEntry :: AuditEntry(seq: u64, actor: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), action: str, outcome: str, correlation: adt(strata.types.CorrelationId, []), previous_hash: adt(strata.types.Hash, [])).
note $AuditEntry :: doc("Declared type audit-entry. Its specification facts are the typed value $spec_type_audit_entry of 26-types.nl.").
derive $AuditEntry :: [eq, cmp].
type $ChangelogEntry :: ChangelogEntry(version: str, description: str, at: adt(strata.types.Timestamp, [])).
note $ChangelogEntry :: doc("Declared type changelog-entry. Its specification facts are the typed value $spec_type_changelog_entry of 26-types.nl.").
derive $ChangelogEntry :: [eq, cmp].
type $Commit :: Commit(delta: adt(strata.types.StateDelta, []), events: array(adt(strata.types.DomainEvent, [])), journal: adt(strata.types.JournalEntry, []), revoke_sessions: array(adt(strata.types.PrincipalId, []))).
note $Commit :: doc("Declared type commit. Its specification facts are the typed value $spec_type_commit of 26-types.nl.").
derive $Commit :: [eq, cmp].
type $CopyKey :: CopyKey(v: str).
note $CopyKey :: doc("Declared type copy-key. Its specification facts are the typed value $spec_type_copy_key of 26-types.nl.").
derive $CopyKey :: [eq, cmp].
type $DeletionCertificate :: DeletionCertificate(tenant: adt(strata.types.TenantId, []), key_destroyed_at: adt(strata.types.Timestamp, []), images_removed: array(adt(strata.types.Timestamp, [])), exports_removed: array(adt(strata.types.Timestamp, [])), source_database_removed_at: option(adt(strata.types.Timestamp, [])), forks_removed: array(adt(strata.types.TenantId, [])), key_service_state_removed_at: adt(strata.types.Timestamp, [])).
note $DeletionCertificate :: doc("Declared type deletion-certificate. Its specification facts are the typed value $spec_type_deletion_certificate of 26-types.nl.").
derive $DeletionCertificate :: [eq, cmp].
type $DeskArticle :: DeskArticle(article_id: adt(strata.types.RecordId, []), version: u64, title: str, slug: str, body: str, status: str).
note $DeskArticle :: doc("Declared type desk-article. Its specification facts are the typed value $spec_type_desk_article of 26-types.nl.").
derive $DeskArticle :: [eq, cmp].
type $PublicationFields :: PublicationFields(key: str, name: str, tagline: option(str), about: option(str), colophon: option(str), accent: str, paper: str).
note $PublicationFields :: doc("Declared type publication-fields. Its specification facts are the typed value $spec_type_publication_fields of 26-types.nl.").
derive $PublicationFields :: [eq, cmp].
type $AuthorFields :: AuthorFields(name: str, slug: str, title: option(str), bio: option(str), principal: option(str)).
note $AuthorFields :: doc("Declared type author-fields. Its specification facts are the typed value $spec_type_author_fields of 26-types.nl.").
derive $AuthorFields :: [eq, cmp].
type $CategoryFields :: CategoryFields(name: str, slug: str, description: option(str)).
note $CategoryFields :: doc("Declared type category-fields. Its specification facts are the typed value $spec_type_category_fields of 26-types.nl.").
derive $CategoryFields :: [eq, cmp].
type $PostFields :: PostFields(title: str, slug: str, excerpt: option(str), body: str, author: adt(strata.types.RecordRef, []), category: option(adt(strata.types.RecordRef, [])), tags: option(array(str)), status: str, featured: option(bool), published_at: option(adt(strata.types.Timestamp, [])), cover: option(str), cover_alt: option(str)).
note $PostFields :: doc("Declared type post-fields. Its specification facts are the typed value $spec_type_post_fields of 26-types.nl.").
derive $PostFields :: [eq, cmp].
type $PersonEntry :: PersonEntry(name: option(str), avatar: option(str), self: option(bool)).
note $PersonEntry :: doc("Declared type person-entry. Its specification facts are the typed value $spec_type_person_entry of 26-types.nl.").
derive $PersonEntry :: [eq, cmp].
type $PersonRef :: PersonRef(person: str).
note $PersonRef :: doc("Declared type person-ref. Its specification facts are the typed value $spec_type_person_ref of 26-types.nl.").
derive $PersonRef :: [eq, cmp].
type $RecordRefTarget :: RecordRefTarget(object: str, id: adt(strata.types.RecordId, []), title: option(str)).
note $RecordRefTarget :: doc("Declared type record-ref-target. Its specification facts are the typed value $spec_type_record_ref_target of 26-types.nl.").
derive $RecordRefTarget :: [eq, cmp].
type $RecordRef :: RecordRef(ref: option(adt(strata.types.RecordRefTarget, []))).
note $RecordRef :: doc("Declared type record-ref. Its specification facts are the typed value $spec_type_record_ref of 26-types.nl.").
derive $RecordRef :: [eq, cmp].
type $AuthorRecord :: AuthorRecord(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.AuthorFields, [])).
note $AuthorRecord :: doc("Declared type author-record. Its specification facts are the typed value $spec_type_author_record of 26-types.nl.").
derive $AuthorRecord :: [eq, cmp].
type $CategoryRecord :: CategoryRecord(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.CategoryFields, [])).
note $CategoryRecord :: doc("Declared type category-record. Its specification facts are the typed value $spec_type_category_record of 26-types.nl.").
derive $CategoryRecord :: [eq, cmp].
type $PostRefs :: PostRefs(author: option(adt(strata.types.AuthorRecord, [])), category: option(adt(strata.types.CategoryRecord, []))).
note $PostRefs :: doc("Declared type post-refs. Its specification facts are the typed value $spec_type_post_refs of 26-types.nl.").
derive $PostRefs :: [eq, cmp].
type $PublicationRow :: PublicationRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.PublicationFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
note $PublicationRow :: doc("Declared type publication-row. Its specification facts are the typed value $spec_type_publication_row of 26-types.nl.").
derive $PublicationRow :: [eq, cmp].
type $AuthorRow :: AuthorRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.AuthorFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
note $AuthorRow :: doc("Declared type author-row. Its specification facts are the typed value $spec_type_author_row of 26-types.nl.").
derive $AuthorRow :: [eq, cmp].
type $CategoryRow :: CategoryRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.CategoryFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
note $CategoryRow :: doc("Declared type category-row. Its specification facts are the typed value $spec_type_category_row of 26-types.nl.").
derive $CategoryRow :: [eq, cmp].
type $PostRow :: PostRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.PostFields, []), refs: adt(strata.types.PostRefs, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
note $PostRow :: doc("Declared type post-row. Its specification facts are the typed value $spec_type_post_row of 26-types.nl.").
derive $PostRow :: [eq, cmp].
type $ViewTheme :: ViewTheme(accent: str, paper: str, theme: option(str)).
note $ViewTheme :: doc("Declared type view-theme. Its specification facts are the typed value $spec_type_view_theme of 26-types.nl.").
derive $ViewTheme :: [eq, cmp].
type $OptionChoice :: OptionChoice(value: str, label: str).
note $OptionChoice :: doc("Declared type option-choice. Its specification facts are the typed value $spec_type_option_choice of 26-types.nl.").
derive $OptionChoice :: [eq, cmp].
type $FrontPageData :: FrontPageData(site: option(adt(strata.types.PublicationRow, [])), featured: option(adt(strata.types.PostRow, [])), recent: array(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, []))).
note $FrontPageData :: doc("Declared type front-page-data. Its specification facts are the typed value $spec_type_front_page_data of 26-types.nl.").
derive $FrontPageData :: [eq, cmp].
type $ArticlePageData :: ArticlePageData(site: option(adt(strata.types.PublicationRow, [])), post: option(adt(strata.types.PostRow, [])), recent: array(adt(strata.types.PostRow, []))).
note $ArticlePageData :: doc("Declared type article-page-data. Its specification facts are the typed value $spec_type_article_page_data of 26-types.nl.").
derive $ArticlePageData :: [eq, cmp].
type $TopicsPageData :: TopicsPageData(site: option(adt(strata.types.PublicationRow, [])), categories: array(adt(strata.types.CategoryRow, [])), recent: array(adt(strata.types.PostRow, []))).
note $TopicsPageData :: doc("Declared type topics-page-data. Its specification facts are the typed value $spec_type_topics_page_data of 26-types.nl.").
derive $TopicsPageData :: [eq, cmp].
type $TopicPageData :: TopicPageData(site: option(adt(strata.types.PublicationRow, [])), category: option(adt(strata.types.CategoryRow, [])), posts: array(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, []))).
note $TopicPageData :: doc("Declared type topic-page-data. Its specification facts are the typed value $spec_type_topic_page_data of 26-types.nl.").
derive $TopicPageData :: [eq, cmp].
type $AuthorsPageData :: AuthorsPageData(site: option(adt(strata.types.PublicationRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
note $AuthorsPageData :: doc("Declared type authors-page-data. Its specification facts are the typed value $spec_type_authors_page_data of 26-types.nl.").
derive $AuthorsPageData :: [eq, cmp].
type $AuthorPageData :: AuthorPageData(site: option(adt(strata.types.PublicationRow, [])), author: option(adt(strata.types.AuthorRow, [])), posts: array(adt(strata.types.PostRow, []))).
note $AuthorPageData :: doc("Declared type author-page-data. Its specification facts are the typed value $spec_type_author_page_data of 26-types.nl.").
derive $AuthorPageData :: [eq, cmp].
type $SearchPageData :: SearchPageData(site: option(adt(strata.types.PublicationRow, [])), results: array(adt(strata.types.PostRow, []))).
note $SearchPageData :: doc("Declared type search-page-data. Its specification facts are the typed value $spec_type_search_page_data of 26-types.nl.").
derive $SearchPageData :: [eq, cmp].
type $AboutPageData :: AboutPageData(site: option(adt(strata.types.PublicationRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
note $AboutPageData :: doc("Declared type about-page-data. Its specification facts are the typed value $spec_type_about_page_data of 26-types.nl.").
derive $AboutPageData :: [eq, cmp].
type $SitePageData :: SitePageData(site: option(adt(strata.types.PublicationRow, []))).
note $SitePageData :: doc("Declared type site-page-data. Its specification facts are the typed value $spec_type_site_page_data of 26-types.nl.").
derive $SitePageData :: [eq, cmp].
type $DeskPageData :: DeskPageData(site: option(adt(strata.types.PublicationRow, [])), posts: array(adt(strata.types.PostRow, []))).
note $DeskPageData :: doc("Declared type desk-page-data. Its specification facts are the typed value $spec_type_desk_page_data of 26-types.nl.").
derive $DeskPageData :: [eq, cmp].
type $NewArticlePageData :: NewArticlePageData(site: option(adt(strata.types.PublicationRow, [])), categories: array(adt(strata.types.CategoryRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
note $NewArticlePageData :: doc("Declared type new-article-page-data. Its specification facts are the typed value $spec_type_new_article_page_data of 26-types.nl.").
derive $NewArticlePageData :: [eq, cmp].
type $EditArticlePageData :: EditArticlePageData(site: option(adt(strata.types.PublicationRow, [])), post: option(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
note $EditArticlePageData :: doc("Declared type edit-article-page-data. Its specification facts are the typed value $spec_type_edit_article_page_data of 26-types.nl.").
derive $EditArticlePageData :: [eq, cmp].
type $DomainBinding :: DomainBinding(host: adt(strata.types.Host, []), tenant: adt(strata.types.TenantId, []), certificate_state: adt(strata.types.CertificateState, []), binding_state: adt(strata.types.DomainBindingState, []), proof_method: adt(strata.types.DomainProofMethod, []), proof_label: adt(strata.types.Text, []), proof_token: adt(strata.types.Text, []), edge_target: adt(strata.types.Text, []), primary: bool).
note $DomainBinding :: doc("Declared type domain-binding. Its specification facts are the typed value $spec_type_domain_binding of 26-types.nl.").
derive $DomainBinding :: [eq, cmp].
type $ErasureReceipt :: ErasureReceipt(request: str, principal: adt(strata.types.PrincipalId, []), at: adt(strata.types.Timestamp, []), records: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.ErasedRecord, [])), reached: array(str), not_reached: array(str), complete: bool, batches: u32, batch_bound: u64).
note $ErasureReceipt :: doc("Declared type erasure-receipt. Its specification facts are the typed value $spec_type_erasure_receipt of 26-types.nl.").
derive $ErasureReceipt :: [eq, cmp].
type $ErrorCode :: Unauthenticated() | Forbidden() | Not_found() | Conflict() | Invalid() | Throttled() | Unavailable() | Internal().
note $ErrorCode :: doc("Declared type error-code. Its specification facts are the typed value $spec_type_error_code of 26-types.nl.").
derive $ErrorCode :: [eq, cmp].
type $EventStream :: EventStream(tenant: adt(strata.types.TenantId, []), position: u64).
note $EventStream :: doc("Declared type event-stream. Its specification facts are the typed value $spec_type_event_stream of 26-types.nl.").
derive $EventStream :: [eq, cmp].
type $ExecutedIntent :: ExecutedIntent(transition: adt(strata.types.TransitionResult, []), receipt: adt(strata.types.Receipt, []), conflicts: u32).
note $ExecutedIntent :: doc("Declared type executed-intent. Its specification facts are the typed value $spec_type_executed_intent of 26-types.nl.").
derive $ExecutedIntent :: [eq, cmp].
type $FieldDifference :: FieldDifference(field: str, draft: str, published: str).
note $FieldDifference :: doc("Declared type field-difference. Its specification facts are the typed value $spec_type_field_difference of 26-types.nl.").
derive $FieldDifference :: [eq, cmp].
type $HtmlPage :: HtmlPage(v: str).
note $HtmlPage :: doc("Declared type html-page. Its specification facts are the typed value $spec_type_html_page of 26-types.nl.").
derive $HtmlPage :: [eq, cmp].
type $IdentityAssertion :: IdentityAssertion(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), session: adt(strata.types.SessionId, []), roles: array(str), authenticated_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), signature: bytes).
note $IdentityAssertion :: doc("Declared type identity-assertion. Its specification facts are the typed value $spec_type_identity_assertion of 26-types.nl.").
type $InboxNotice :: InboxNotice(id: str, kind: str, body: adt(strata.types.ValueMap, []), at: adt(strata.types.Timestamp, []), read: bool, topic: adt(strata.types.InboxTopic, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, [])), read_at: option(adt(strata.types.Timestamp, []))).
note $InboxNotice :: doc("Declared type inbox-notice. Its specification facts are the typed value $spec_type_inbox_notice of 26-types.nl.").
derive $InboxNotice :: [eq, cmp].
type $JobOutcome :: Succeeded() | Failed().
note $JobOutcome :: doc("Declared type job-outcome. Its specification facts are the typed value $spec_type_job_outcome of 26-types.nl.").
derive $JobOutcome :: [eq, cmp].
type $JobSummary :: JobSummary(job: adt(strata.types.JobId, []), state: adt(strata.types.JobState, []), due_at: adt(strata.types.Timestamp, []), attempts: u32, errors: array(str)).
note $JobSummary :: doc("Declared type job-summary. Its specification facts are the typed value $spec_type_job_summary of 26-types.nl.").
derive $JobSummary :: [eq, cmp].
type $JournalEntry :: JournalEntry(tenant: adt(strata.types.TenantId, []), base_revision: option(adt(strata.types.StateRevision, [])), revision: adt(strata.types.StateRevision, []), kernel_version: str, intent: adt(strata.types.Intent, []), context: adt(strata.types.Context, []), delta_hash: adt(strata.types.Hash, []), events_hash: adt(strata.types.Hash, [])).
note $JournalEntry :: doc("Declared type journal-entry. Its specification facts are the typed value $spec_type_journal_entry of 26-types.nl.").
derive $JournalEntry :: [eq, cmp].
type $JournalReplay :: JournalReplay(tenant: adt(strata.types.TenantId, []), entries: u64, agreed: u64, first_mismatch: option(str), replayed_hash: adt(strata.types.Hash, []), live_hash: adt(strata.types.Hash, []), matches_live: bool, other_kernel_versions: array(str)).
note $JournalReplay :: doc("Declared type journal-replay. Its specification facts are the typed value $spec_type_journal_replay of 26-types.nl.").
derive $JournalReplay :: [eq, cmp].
type $LayoutOutcome :: LayoutOutcome(tenant: adt(strata.types.TenantId, []), applied: bool, error: option(str)).
note $LayoutOutcome :: doc("Declared type layout-outcome. Its specification facts are the typed value $spec_type_layout_outcome of 26-types.nl.").
derive $LayoutOutcome :: [eq, cmp].
type $LayoutPhase :: Expanding() | Contracting().
note $LayoutPhase :: doc("Declared type layout-phase. Its specification facts are the typed value $spec_type_layout_phase of 26-types.nl.").
derive $LayoutPhase :: [eq, cmp].
type $MailLogEntry :: MailLogEntry(message: adt(strata.types.MessageId, []), recipient: adt(strata.types.EmailAddress, []), state: adt(strata.types.MessageState, []), at: adt(strata.types.Timestamp, []), category: option(adt(strata.types.MessageCategoryId, [])), template: option(adt(strata.types.TemplateId, [])), send: option(adt(strata.types.SendId, [])), reference: option(adt(strata.types.SendReference, [])), allowance_class: option(adt(strata.types.AllowanceClass, []))).
note $MailLogEntry :: doc("Declared type mail-log-entry. Its specification facts are the typed value $spec_type_mail_log_entry of 26-types.nl.").
derive $MailLogEntry :: [eq, cmp].
type $MappingReport :: MappingReport(mappings: array(str), unmapped: array(str)).
note $MappingReport :: doc("Declared type mapping-report. Its specification facts are the typed value $spec_type_mapping_report of 26-types.nl.").
derive $MappingReport :: [eq, cmp].
type $MigrationPlan :: MigrationPlan(schema: adt(strata.types.TenantSchema, []), summary: array(str), rewritten: array(adt(strata.types.Record, [])), violations: array(adt(strata.types.Violation, []))).
note $MigrationPlan :: doc("Declared type migration-plan. Its specification facts are the typed value $spec_type_migration_plan of 26-types.nl.").
derive $MigrationPlan :: [eq, cmp].
type $ModelUsage :: ModelUsage(input_tokens: u64, output_tokens: u64).
note $ModelUsage :: doc("Declared type model-usage. Its specification facts are the typed value $spec_type_model_usage of 26-types.nl.").
derive $ModelUsage :: [eq, cmp].
type $Notice :: Notice(tenant: adt(strata.types.TenantId, []), id: str, kind: str, seq: option(u64)).
note $Notice :: doc("Declared type notice. Its specification facts are the typed value $spec_type_notice of 26-types.nl.").
derive $Notice :: [eq, cmp].
type $OperationEntry :: OperationEntry(name: str, version: str, deprecation: str, requirements: array(str), permitted: bool, description: str).
note $OperationEntry :: doc("Declared type operation-entry. Its specification facts are the typed value $spec_type_operation_entry of 26-types.nl.").
derive $OperationEntry :: [eq, cmp].
type $OperationResult :: OperationResult(state: str, output: adt(strata.types.ValueMap, []), changes: array(str), inverse: option(str), checks: array(adt(strata.types.Check, [])), handle: option(str)).
note $OperationResult :: doc("Declared type operation-result. Its specification facts are the typed value $spec_type_operation_result of 26-types.nl.").
derive $OperationResult :: [eq, cmp].
type $OutboxEntry :: OutboxEntry(position: u64, event: adt(strata.types.DomainEvent, [])).
note $OutboxEntry :: doc("Declared type outbox-entry. Its specification facts are the typed value $spec_type_outbox_entry of 26-types.nl.").
derive $OutboxEntry :: [eq, cmp].
type $PlatformDescription :: PlatformDescription(components: array(str), health: adt(strata.types.ValueMap, []), configuration: adt(strata.types.ValueMap, [])).
note $PlatformDescription :: doc("Declared type platform-description. Its specification facts are the typed value $spec_type_platform_description of 26-types.nl.").
derive $PlatformDescription :: [eq, cmp].
type $Projection :: Projection(proposal: adt(strata.types.ProjectionProposal, []), baseline_hash: adt(strata.types.Hash, []), branch_hash: adt(strata.types.Hash, []), diverged: bool, counterexample: option(str), findings: array(str), unmodelled: array(str)).
note $Projection :: doc("Declared type projection. Its specification facts are the typed value $spec_type_projection of 26-types.nl.").
derive $Projection :: [eq, cmp].
type $ProjectionProposal :: ProjectionProposal(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.Principal, []), changes: array(adt(strata.types.SchemaChange, [])), existing_data: adt(strata.types.ExistingData, []), before_step: u64).
note $ProjectionProposal :: doc("Declared type projection-proposal. Its specification facts are the typed value $spec_type_projection_proposal of 26-types.nl.").
derive $ProjectionProposal :: [eq, cmp].
type $ProjectionSummary :: ProjectionSummary(diverged: bool, summary: array(str), first_difference: option(str)).
note $ProjectionSummary :: doc("Declared type projection-summary. Its specification facts are the typed value $spec_type_projection_summary of 26-types.nl.").
derive $ProjectionSummary :: [eq, cmp].
type $PublicKey :: PublicKey(kid: str, kty: str, crv: str, alg: str, use: str, x: str, y: str).
note $PublicKey :: doc("Declared type public-key. Its specification facts are the typed value $spec_type_public_key of 26-types.nl.").
derive $PublicKey :: [eq, cmp].
type $RealmPolicy :: RealmPolicy(second_factor_required: bool, password_sign_in: bool, bound_domains: array(adt(strata.types.Domain, [])), create_on_first_sign_in: bool, default_role: option(str), forbid_platform_access: option(bool), settings: option(adt(strata.types.RealmSettings, []))).
note $RealmPolicy :: doc("Declared type realm-policy. Its specification facts are the typed value $spec_type_realm_policy of 26-types.nl.").
derive $RealmPolicy :: [eq, cmp].
type $Receipt :: Receipt(revision: adt(strata.types.StateRevision, []), last_position: option(u64)).
note $Receipt :: doc("Declared type receipt. Its specification facts are the typed value $spec_type_receipt of 26-types.nl.").
derive $Receipt :: [eq, cmp].
type $RecordVersion :: RecordVersion(version: u64, at: adt(strata.types.Timestamp, []), author: adt(strata.types.PrincipalId, [])).
note $RecordVersion :: doc("Declared type record-version. Its specification facts are the typed value $spec_type_record_version of 26-types.nl.").
derive $RecordVersion :: [eq, cmp].
type $RequirementStatus :: RequirementStatus(ref: str, status: str, evidence: option(str)).
note $RequirementStatus :: doc("Declared type requirement-status. Its specification facts are the typed value $spec_type_requirement_status of 26-types.nl.").
derive $RequirementStatus :: [eq, cmp].
type $RunTrace :: RunTrace(run: adt(strata.types.RequestId, []), agent: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), inputs: array(str), operations: array(str)).
note $RunTrace :: doc("Declared type run-trace. Its specification facts are the typed value $spec_type_run_trace of 26-types.nl.").
derive $RunTrace :: [eq, cmp].
type $Scenario :: Scenario(name: str, seed: u64, initial: adt(strata.types.ValueMap, []), schedule: array(adt(strata.types.ValueMap, [])), faults: adt(strata.types.ValueMap, [])).
note $Scenario :: doc("Declared type scenario. Its specification facts are the typed value $spec_type_scenario of 26-types.nl.").
derive $Scenario :: [eq, cmp].
type $SchemaVersion :: SchemaVersion(v: u64).
note $SchemaVersion :: doc("Declared type schema-version. Its specification facts are the typed value $spec_type_schema_version of 26-types.nl.").
derive $SchemaVersion :: [eq, cmp].
type $ScimUser :: ScimUser(external_id: str, email: adt(strata.types.EmailAddress, []), display_name: adt(strata.types.DisplayName, []), active: bool).
note $ScimUser :: doc("Declared type scim-user. Its specification facts are the typed value $spec_type_scim_user of 26-types.nl.").
derive $ScimUser :: [eq, cmp].
type $SearchHit :: SearchHit(record: adt(strata.types.RecordId, []), object: adt(strata.types.ObjectTypeId, []), title: str, status: option(str)).
note $SearchHit :: doc("Declared type search-hit. Its specification facts are the typed value $spec_type_search_hit of 26-types.nl.").
derive $SearchHit :: [eq, cmp].
type $Selector :: Selector(objects: option(array(adt(strata.types.ObjectTypeId, []))), kinds: option(array(adt(strata.types.EventKind, []))), segments: option(array(adt(strata.types.SegmentId, []))), units: option(array(adt(strata.types.LedgerUnit, []))), transitions: option(array(str))).
note $Selector :: doc("Declared type selector. Its specification facts are the typed value $spec_type_selector of 26-types.nl.").
derive $Selector :: [eq, cmp].
type $SessionRecord :: SessionRecord(id: adt(strata.types.SessionId, []), token_hash: adt(strata.types.Hash, []), csrf_token: adt(strata.types.Secret, []), tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), display_name: str, created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), revoked_at: option(adt(strata.types.Timestamp, []))).
note $SessionRecord :: doc("Declared type session-record. Its specification facts are the typed value $spec_type_session_record of 26-types.nl.").
type $SessionSummary :: SessionSummary(id: adt(strata.types.SessionId, []), created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), current: bool).
note $SessionSummary :: doc("Declared type session-summary. Its specification facts are the typed value $spec_type_session_summary of 26-types.nl.").
derive $SessionSummary :: [eq, cmp].
type $SessionView :: SessionView(authenticated: bool, tenant: adt(strata.types.TenantId, []), tenant_name: str, theme: option(str), session_id: option(adt(strata.types.SessionId, [])), principal: option(adt(strata.types.PrincipalId, [])), display_name: option(adt(strata.types.DisplayName, [])), roles: array(str), csrf_token: option(adt(strata.types.Secret, [])), expires_at: option(adt(strata.types.Timestamp, [])), may: map(str, array(str)), may_manage_schema: bool).
note $SessionView :: doc("Declared type session-view. Its specification facts are the typed value $spec_type_session_view of 26-types.nl.").
type $SessionState :: Anonymous() | Active() | Expired() | Revoked().
note $SessionState :: doc("Declared type session-state. Its specification facts are the typed value $spec_type_session_state of 26-types.nl.").
derive $SessionState :: [eq, cmp].
type $SnapshotInfo :: SnapshotInfo(tenant: adt(strata.types.TenantId, []), id: u64, label: str, revision: adt(strata.types.StateRevision, []), hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, [])).
note $SnapshotInfo :: doc("Declared type snapshot-info. Its specification facts are the typed value $spec_type_snapshot_info of 26-types.nl.").
derive $SnapshotInfo :: [eq, cmp].
type $SpendEntry :: SpendEntry(agent: option(adt(strata.types.PrincipalId, [])), tenant: option(adt(strata.types.TenantId, [])), amount: f64).
note $SpendEntry :: doc("Declared type spend-entry. Its specification facts are the typed value $spec_type_spend_entry of 26-types.nl.").
derive $SpendEntry :: [eq, cmp].
type $StateRevision :: StateRevision(v: u64).
note $StateRevision :: doc("Declared type state-revision. Its specification facts are the typed value $spec_type_state_revision of 26-types.nl.").
derive $StateRevision :: [eq, cmp].
type $StorageMigration :: StorageMigration(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
note $StorageMigration :: doc("Declared type storage-migration. Its specification facts are the typed value $spec_type_storage_migration of 26-types.nl.").
derive $StorageMigration :: [eq, cmp].
type $StoreError :: StoreError(kind: adt(strata.types.StoreErrorKind, []), message: str, expected: option(adt(strata.types.StateRevision, [])), found: option(adt(strata.types.StateRevision, []))).
note $StoreError :: doc("Declared type store-error. Its specification facts are the typed value $spec_type_store_error of 26-types.nl.").
derive $StoreError :: [eq, cmp].
type $StoreErrorKind :: Conflict() | NotFound() | Invalid() | Unavailable() | Corrupt().
note $StoreErrorKind :: doc("Declared type store-error-kind. Its specification facts are the typed value $spec_type_store_error_kind of 26-types.nl.").
derive $StoreErrorKind :: [eq, cmp].
type $StoreHandle :: StoreHandle(v: str).
note $StoreHandle :: doc("Declared type store-handle. Its specification facts are the typed value $spec_type_store_handle of 26-types.nl.").
derive $StoreHandle :: [eq, cmp].
type $TenantBundle :: TenantBundle(name: str, version: str, product: option(adt(strata.types.ProductId, [])), platform: option(adt(strata.types.PlatformCompat, [])), content: adt(strata.types.BundleSections, [])).
note $TenantBundle :: doc("Declared type tenant-bundle. Its specification facts are the typed value $spec_type_tenant_bundle of 26-types.nl.").
derive $TenantBundle :: [eq, cmp].
type $TenantDirectoryEntry :: TenantDirectoryEntry(tenant: adt(strata.types.TenantId, []), state: adt(strata.types.TenantLifecycle, []), suspension_reason: option(adt(strata.types.TenantSuspensionReason, [])), kind: adt(strata.types.TenantKind, []), plan: adt(strata.types.PlanId, []), placement: adt(strata.types.PlacementId, []), region: adt(strata.types.RegionId, []), fetched_at: adt(strata.types.Timestamp, [])).
note $TenantDirectoryEntry :: doc("Declared type tenant-directory-entry. Its specification facts are the typed value $spec_type_tenant_directory_entry of 26-types.nl.").
derive $TenantDirectoryEntry :: [eq, cmp].
type $TenantKind :: Production() | Staging() | Sandbox() | Fork().
note $TenantKind :: doc("Declared type tenant-kind. Its specification facts are the typed value $spec_type_tenant_kind of 26-types.nl.").
derive $TenantKind :: [eq, cmp].
type $TenantSummary :: TenantSummary(id: adt(strata.types.TenantId, []), name: str, revision: adt(strata.types.StateRevision, []), schema_version: u64, event_seq: u64, records: u64).
note $TenantSummary :: doc("Declared type tenant-summary. Its specification facts are the typed value $spec_type_tenant_summary of 26-types.nl.").
derive $TenantSummary :: [eq, cmp].
type $Trace :: Trace(kernel_version: str, scenario: str, seed: u64, final_hash: adt(strata.types.Hash, []), steps: u64, hash: adt(strata.types.Hash, [])).
note $Trace :: doc("Declared type trace. Its specification facts are the typed value $spec_type_trace of 26-types.nl.").
derive $Trace :: [eq, cmp].
type $UsageCount :: UsageCount(quantity: str, count: u64).
note $UsageCount :: doc("Declared type usage-count. Its specification facts are the typed value $spec_type_usage_count of 26-types.nl.").
derive $UsageCount :: [eq, cmp].
type $ViewData :: ViewData(view: adt(strata.types.ViewId, []), title: str, params: map(str, str), sections: map(str, adt(strata.types.SectionData, [])), people: option(map(str, adt(strata.types.PersonEntry, []))), depends_on: set(adt(strata.types.ObjectTypeId, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, [])).
note $ViewData :: doc("Declared type view-data. Its specification facts are the typed value $spec_type_view_data of 26-types.nl.").
derive $ViewData :: [eq, cmp].
type $Violation :: Violation(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), check: adt(strata.types.Check, []), kind: adt(strata.types.ErrorKind, [])).
note $Violation :: doc("Declared type violation. Its specification facts are the typed value $spec_type_violation of 26-types.nl.").
derive $Violation :: [eq, cmp].
type $WakeEntry :: WakeEntry(tenant: adt(strata.types.TenantId, []), due_at: adt(strata.types.Timestamp, [])).
note $WakeEntry :: doc("Declared type wake-entry. Its specification facts are the typed value $spec_type_wake_entry of 26-types.nl.").
derive $WakeEntry :: [eq, cmp].
type $WebhookDelivery :: WebhookDelivery(id: str, endpoint: str, subscription: str, status: u16, attempts: u32, at: adt(strata.types.Timestamp, []), state: str, outcome: option(str)).
note $WebhookDelivery :: doc("Declared type webhook-delivery. Its specification facts are the typed value $spec_type_webhook_delivery of 26-types.nl.").
derive $WebhookDelivery :: [eq, cmp].
type $SessionToken :: SessionToken(v: str).
note $SessionToken :: doc("Declared type session-token. Its specification facts are the typed value $spec_type_session_token of 26-types.nl.").
derive $SessionToken :: [eq, cmp].
type $FieldId :: FieldId(v: str).
note $FieldId :: doc("Declared type field-id. Its specification facts are the typed value $spec_type_field_id of 26-types.nl.").
derive $FieldId :: [eq, cmp].
type $RoleId :: RoleId(v: str).
note $RoleId :: doc("Declared type role-id. Its specification facts are the typed value $spec_type_role_id of 26-types.nl.").
derive $RoleId :: [eq, cmp].
type $PolicyId :: PolicyId(v: str).
note $PolicyId :: doc("Declared type policy-id. Its specification facts are the typed value $spec_type_policy_id of 26-types.nl.").
derive $PolicyId :: [eq, cmp].
type $ConstraintId :: ConstraintId(v: str).
note $ConstraintId :: doc("Declared type constraint-id. Its specification facts are the typed value $spec_type_constraint_id of 26-types.nl.").
derive $ConstraintId :: [eq, cmp].
type $QueryId :: QueryId(v: str).
note $QueryId :: doc("Declared type query-id. Its specification facts are the typed value $spec_type_query_id of 26-types.nl.").
derive $QueryId :: [eq, cmp].
type $ViewId :: ViewId(v: str).
note $ViewId :: doc("Declared type view-id. Its specification facts are the typed value $spec_type_view_id of 26-types.nl.").
derive $ViewId :: [eq, cmp].
type $OnDelete :: Restrict() | SetNull().
note $OnDelete :: doc("Declared type on-delete. Its specification facts are the typed value $spec_type_on_delete of 26-types.nl.").
derive $OnDelete :: [eq, cmp].
type $Value :: Null() | Bool(value: bool) | Int(value: i64) | Str(value: str) | Time(value: i64) | Ref(value: adt(strata.types.RecordId, [])) | List(value: array(adt(strata.types.Value, []))).
note $Value :: doc("Declared type value. Its specification facts are the typed value $spec_type_value of 26-types.nl.").
derive $Value :: [eq, cmp].
type $FieldType :: Str() | Int() | Bool() | Time() | Ref(target: adt(strata.types.ObjectTypeId, []), on_delete: adt(strata.types.OnDelete, [])) | List(value: adt(strata.types.FieldType, [])) | File(media_types: array(str), max_bytes: u64, renditions: array(adt(strata.types.RenditionDef, []))) | Language().
note $FieldType :: doc("Declared type field-type. Its specification facts are the typed value $spec_type_field_type of 26-types.nl.").
derive $FieldType :: [eq, cmp].
type $Scope :: Record() | Old() | New().
note $Scope :: doc("Declared type scope. Its specification facts are the typed value $spec_type_scope of 26-types.nl.").
derive $Scope :: [eq, cmp].
type $Normalisation :: Nfc() | Emoji().
note $Normalisation :: doc("Declared type normalisation. Its specification facts are the typed value $spec_type_normalisation of 26-types.nl.").
derive $Normalisation :: [eq, cmp].
type $CmpOp :: Eq() | Ne() | Lt() | Le() | Gt() | Ge().
note $CmpOp :: doc("Declared type cmp-op. Its specification facts are the typed value $spec_type_cmp_op of 26-types.nl.").
derive $CmpOp :: [eq, cmp].
type $Expr :: Lit(value: adt(strata.types.Value, [])) | Var(scope: adt(strata.types.Scope, []), field: str) | Through(scope: adt(strata.types.Scope, []), reference: str, field: str) | Param(value: str) | Now() | Principal() | HasRole(value: adt(strata.types.RoleId, [])) | Not(value: adt(strata.types.Expr, [])) | And(value: array(adt(strata.types.Expr, []))) | Or(value: array(adt(strata.types.Expr, []))) | Cmp(op: adt(strata.types.CmpOp, []), left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | In(item: adt(strata.types.Expr, []), list: adt(strata.types.Expr, [])) | IsNull(value: adt(strata.types.Expr, [])) | Len(value: adt(strata.types.Expr, [])) | Lower(value: adt(strata.types.Expr, [])) | Contains(haystack: adt(strata.types.Expr, []), needle: adt(strata.types.Expr, [])) | StartsWith(text: adt(strata.types.Expr, []), prefix: adt(strata.types.Expr, [])) | IsSlug(value: adt(strata.types.Expr, [])) | Graphemes(value: adt(strata.types.Expr, [])) | IsEmoji(value: adt(strata.types.Expr, [])) | AncestorOf(x: adt(strata.types.Expr, []), y: adt(strata.types.Expr, []), object: adt(strata.types.Expr, []), via: adt(strata.types.Expr, [])) | If(condition: adt(strata.types.Expr, []), then: adt(strata.types.Expr, []), else: adt(strata.types.Expr, [])) | Arith(op: adt(strata.types.ArithOp, []), left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | MsBetween(from: adt(strata.types.Expr, []), to: adt(strata.types.Expr, [])) | Duration(unit: adt(strata.types.DurationUnit, []), amount: adt(strata.types.Expr, [])) | Concat(left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | Text(value: adt(strata.types.Expr, [])).
note $Expr :: doc("Declared type expr. Its specification facts are the typed value $spec_type_expr of 26-types.nl.").
derive $Expr :: [eq, cmp].
type $FieldDef :: FieldDef(id: adt(strata.types.FieldId, []), label: str, ty: adt(strata.types.FieldType, []), required: bool, unique: bool, default: option(adt(strata.types.Expr, [])), read: option(adt(strata.types.Expr, [])), personal: option(adt(strata.types.PersonalDeclaration, [])), normalise: option(adt(strata.types.Normalisation, [])), computed: option(adt(strata.types.Expr, []))).
note $FieldDef :: doc("Declared type field-def. Its specification facts are the typed value $spec_type_field_def of 26-types.nl.").
derive $FieldDef :: [eq, cmp].
type $ConstraintDef :: ConstraintDef(id: adt(strata.types.ConstraintId, []), expr: adt(strata.types.Expr, []), message: str).
note $ConstraintDef :: doc("Declared type constraint-def. Its specification facts are the typed value $spec_type_constraint_def of 26-types.nl.").
derive $ConstraintDef :: [eq, cmp].
type $ObjectTypeDef :: ObjectTypeDef(id: adt(strata.types.ObjectTypeId, []), label: str, fields: map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), constraints: map(adt(strata.types.ConstraintId, []), adt(strata.types.ConstraintDef, [])), retention: option(adt(strata.types.RetentionRule, [])), publication: option(adt(strata.types.PublicationDef, [])), language_field: option(adt(strata.types.FieldId, [])), translation_group: option(adt(strata.types.FieldId, [])), unique: option(map(adt(strata.types.ConstraintId, []), adt(strata.types.UniqueDef, []))), searchable: option(array(adt(strata.types.FieldId, []))), append_only: option(bool)).
note $ObjectTypeDef :: doc("Declared type object-type-def. Its specification facts are the typed value $spec_type_object_type_def of 26-types.nl.").
derive $ObjectTypeDef :: [eq, cmp].
type $RoleDef :: RoleDef(id: adt(strata.types.RoleId, []), label: str).
note $RoleDef :: doc("Declared type role-def. Its specification facts are the typed value $spec_type_role_def of 26-types.nl.").
derive $RoleDef :: [eq, cmp].
type $Action :: Read() | Create() | Update() | Delete() | Manage().
note $Action :: doc("Declared type action. Its specification facts are the typed value $spec_type_action of 26-types.nl.").
derive $Action :: [eq, cmp].
type $Resource :: Object(value: adt(strata.types.ObjectTypeId, [])) | AnyObject() | Schema() | Members() | Ledger(unit: option(adt(strata.types.LedgerUnit, []))).
note $Resource :: doc("Declared type resource. Its specification facts are the typed value $spec_type_resource of 26-types.nl.").
derive $Resource :: [eq, cmp].
type $PolicyDef :: PolicyDef(id: adt(strata.types.PolicyId, []), role: adt(strata.types.RoleId, []), resource: adt(strata.types.Resource, []), actions: set(adt(strata.types.Action, [])), condition: option(adt(strata.types.Expr, []))).
note $PolicyDef :: doc("Declared type policy-def. Its specification facts are the typed value $spec_type_policy_def of 26-types.nl.").
derive $PolicyDef :: [eq, cmp].
type $WorkflowTransition :: WorkflowTransition(name: str, from: str, to: str, guard: option(adt(strata.types.Expr, [])), set: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))).
note $WorkflowTransition :: doc("Declared type workflow-transition. Its specification facts are the typed value $spec_type_workflow_transition of 26-types.nl.").
derive $WorkflowTransition :: [eq, cmp].
type $WorkflowDef :: WorkflowDef(id: adt(strata.types.WorkflowId, []), object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), initial: set(str), transitions: array(adt(strata.types.WorkflowTransition, []))).
note $WorkflowDef :: doc("Declared type workflow-def. Its specification facts are the typed value $spec_type_workflow_def of 26-types.nl.").
derive $WorkflowDef :: [eq, cmp].
type $OrderKey :: OrderKey(field: str, descending: bool).
note $OrderKey :: doc("Declared type order-key. Its specification facts are the typed value $spec_type_order_key of 26-types.nl.").
derive $OrderKey :: [eq, cmp].
type $QueryDef :: QueryDef(id: adt(strata.types.QueryId, []), object: adt(strata.types.ObjectTypeId, []), filter: option(adt(strata.types.Expr, [])), params: set(str), order: array(adt(strata.types.OrderKey, [])), limit: option(u32), aggregates: option(array(adt(strata.types.AggregateDef, []))), declared_fields: option(array(adt(strata.types.FieldId, []))), tree: option(adt(strata.types.TreeDef, []))).
note $QueryDef :: doc("Declared type query-def. Its specification facts are the typed value $spec_type_query_def of 26-types.nl.").
derive $QueryDef :: [eq, cmp].
type $TreeDef :: TreeDef(via: str, root: str, max_depth: u32).
note $TreeDef :: doc("Declared type tree-def. Its specification facts are the typed value $spec_type_tree_def of 26-types.nl.").
derive $TreeDef :: [eq, cmp].
type $ArgSource :: Route(value: str) | Request(value: str) | Const(value: adt(strata.types.Value, [])) | Section(section: str, attribute: str) | Setting(value: adt(strata.types.SettingId, [])) | Principal().
note $ArgSource :: doc("Declared type arg-source. Its specification facts are the typed value $spec_type_arg_source of 26-types.nl.").
derive $ArgSource :: [eq, cmp].
type $ViewSection :: ViewSection(query: adt(strata.types.QueryId, []), args: map(str, adt(strata.types.ArgSource, [])), include: array(adt(strata.types.FieldId, [])), markdown: array(adt(strata.types.FieldId, [])), single: bool, aggregate: option(adt(strata.types.AggregateId, [])), marks: option(map(str, adt(strata.types.RowMark, []))), joins: option(map(str, adt(strata.types.RowJoin, [])))).
note $ViewSection :: doc("Declared type view-section. Its specification facts are the typed value $spec_type_view_section of 26-types.nl.").
derive $ViewSection :: [eq, cmp].
type $RowMark :: RowMark(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), key: str, args: option(map(str, adt(strata.types.ArgSource, [])))).
note $RowMark :: doc("Declared type row-mark. Its specification facts are the typed value $spec_type_row_mark of 26-types.nl.").
derive $RowMark :: [eq, cmp].
type $RowJoin :: RowJoin(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), key: str, args: option(map(str, adt(strata.types.ArgSource, [])))).
note $RowJoin :: doc("Declared type row-join. Its specification facts are the typed value $spec_type_row_join of 26-types.nl.").
derive $RowJoin :: [eq, cmp].
type $ViewDef :: ViewDef(id: adt(strata.types.ViewId, []), route: str, title: str, sections: map(str, adt(strata.types.ViewSection, []))).
note $ViewDef :: doc("Declared type view-def. Its specification facts are the typed value $spec_type_view_def of 26-types.nl.").
derive $ViewDef :: [eq, cmp].
type $TenantSchema :: TenantSchema(version: adt(strata.types.SchemaVersion, []), objects: map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])), roles: map(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])), role_permissions: option(map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))), teams: option(map(adt(strata.types.TeamId, []), adt(strata.types.TeamDef, []))), invitations: option(map(adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, []))), policies: map(adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])), workflows: map(adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])), queries: map(adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])), views: map(adt(strata.types.ViewId, []), adt(strata.types.ViewDef, [])), triggers: option(map(adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, []))), automations: option(map(adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, []))), operations: option(map(adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, []))), settings: option(map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))), capabilities: option(map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))), ledger: option(adt(strata.types.LedgerDeclarations, [])), mail_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))), notice_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))), tokens: option(map(str, adt(strata.types.TokenDecl, []))), products: option(map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))), ui: option(map(str, adt(strata.types.UiElement, []))), scoped_roles: option(array(adt(strata.types.ScopedRole, []))), hold_rules: option(map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, []))), holds: option(map(adt(strata.types.HeldOperationId, []), adt(strata.types.HeldOperation, []))), separations: option(map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])))).
note $TenantSchema :: doc("Declared type tenant-schema. Its specification facts are the typed value $spec_type_tenant_schema of 26-types.nl.").
derive $TenantSchema :: [eq, cmp].
type $Principal :: System() | Anonymous() | User(value: adt(strata.types.PrincipalId, [])).
note $Principal :: doc("Declared type principal. Its specification facts are the typed value $spec_type_principal of 26-types.nl.").
derive $Principal :: [eq, cmp].
type $Record :: Record(id: adt(strata.types.RecordId, []), object: adt(strata.types.ObjectTypeId, []), version: u64, created_by: option(adt(strata.types.PrincipalId, [])), created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))).
note $Record :: doc("Declared type record. Its specification facts are the typed value $spec_type_record of 26-types.nl.").
derive $Record :: [eq, cmp].
type $TenantState :: TenantState(id: adt(strata.types.TenantId, []), name: str, revision: adt(strata.types.StateRevision, []), next_record: u64, event_seq: u64, schema: adt(strata.types.TenantSchema, []), members: map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), records: map(adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))), setting_values: option(adt(strata.types.SettingValues, [])), ledger: option(adt(strata.types.LedgerState, [])), summaries: option(map(str, adt(strata.types.SummaryState, [])))).
note $TenantState :: doc("Declared type tenant-state. Its specification facts are the typed value $spec_type_tenant_state of 26-types.nl.").
derive $TenantState :: [eq, cmp].
type $StateNeed :: Record(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | ByField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: adt(strata.types.Value, [])) | AllOf(value: adt(strata.types.ObjectTypeId, [])) | PageOf(object: adt(strata.types.ObjectTypeId, []), after: option(adt(strata.types.RecordId, [])), limit: u32) | ByFields(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))) | Ledger(value: adt(strata.types.LedgerNeed, [])) | IndexPage(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), lower: adt(strata.types.IndexBound, []), upper: adt(strata.types.IndexBound, []), descending: bool, after: option(adt(strata.types.IndexPosition, [])), limit: u32) | PairPage(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: adt(strata.types.Value, []), order: str, descending: bool, after: option(adt(strata.types.IndexPosition, [])), limit: u32) | Summary(value: str).
note $StateNeed :: doc("Declared type state-need. Its specification facts are the typed value $spec_type_state_need of 26-types.nl.").
derive $StateNeed :: [eq, cmp].
type $Coverage :: Complete() | Partial(value: set(adt(strata.types.StateNeed, []))).
note $Coverage :: doc("Declared type coverage. Its specification facts are the typed value $spec_type_coverage of 26-types.nl.").
derive $Coverage :: [eq, cmp].
type $State :: State(tenant_id: adt(strata.types.TenantId, []), tenant: option(adt(strata.types.TenantState, [])), coverage: adt(strata.types.Coverage, [])).
note $State :: doc("Declared type state. Its specification facts are the typed value $spec_type_state of 26-types.nl.").
derive $State :: [eq, cmp].
type $AgentPolicy :: Direct() | Preview() | Approval() | Deny().
note $AgentPolicy :: doc("Declared type agent-policy. Its specification facts are the typed value $spec_type_agent_policy of 26-types.nl.").
derive $AgentPolicy :: [eq, cmp].
type $AgentCall :: AgentCall(agent: adt(strata.types.PrincipalId, []), scopes: array(str)).
note $AgentCall :: doc("Declared type agent-call. Its specification facts are the typed value $spec_type_agent_call of 26-types.nl.").
derive $AgentCall :: [eq, cmp].
type $Context :: Context(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.Principal, []), session: option(adt(strata.types.SessionId, [])), now: adt(strata.types.Timestamp, []), correlation: str, verified_address: option(str), idempotency_key: option(str), language: option(adt(strata.types.LanguageTag, [])), hop: option(u32), agent: option(adt(strata.types.AgentCall, []))).
note $Context :: doc("Declared type context. Its specification facts are the typed value $spec_type_context of 26-types.nl.").
derive $Context :: [eq, cmp].
type $ExistingData :: Reject() | Grandfather().
note $ExistingData :: doc("Declared type existing-data. Its specification facts are the typed value $spec_type_existing_data of 26-types.nl.").
derive $ExistingData :: [eq, cmp].
type $SchemaChange :: DefineObject(id: adt(strata.types.ObjectTypeId, []), label: str) | DefineField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldDef, [])) | DefineRelationship(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), label: str, target: adt(strata.types.ObjectTypeId, []), on_delete: adt(strata.types.OnDelete, []), required: bool) | RemoveField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | DefineConstraint(object: adt(strata.types.ObjectTypeId, []), constraint: adt(strata.types.ConstraintDef, [])) | RemoveConstraint(object: adt(strata.types.ObjectTypeId, []), constraint: adt(strata.types.ConstraintId, [])) | DefineRole(value: adt(strata.types.RoleDef, [])) | DefineRolePermissions(role: adt(strata.types.RoleId, []), permissions: array(adt(strata.types.Permission, []))) | DefinePolicy(value: adt(strata.types.PolicyDef, [])) | RemovePolicy(value: adt(strata.types.PolicyId, [])) | DefineWorkflow(value: adt(strata.types.WorkflowDef, [])) | RemoveWorkflow(value: adt(strata.types.WorkflowId, [])) | DefineQuery(value: adt(strata.types.QueryDef, [])) | RemoveQuery(value: adt(strata.types.QueryId, [])) | DefineView(value: adt(strata.types.ViewDef, [])) | RemoveView(value: adt(strata.types.ViewId, [])) | DefineTrigger(value: adt(strata.types.TriggerDef, [])) | RemoveTrigger(value: adt(strata.types.TriggerId, [])) | DefineAutomation(value: adt(strata.types.AutomationDef, [])) | RemoveAutomation(value: adt(strata.types.WorkflowId, [])) | DefineOperation(value: adt(strata.types.TenantOperationDef, [])) | RemoveOperation(value: adt(strata.types.TenantOperationId, [])) | DefineUnique(object: adt(strata.types.ObjectTypeId, []), unique: adt(strata.types.UniqueDef, [])) | RemoveUnique(object: adt(strata.types.ObjectTypeId, []), unique: adt(strata.types.ConstraintId, [])) | DefineSetting(value: adt(strata.types.SettingDef, [])) | RemoveSetting(value: adt(strata.types.SettingId, [])) | DefineCapability(value: adt(strata.types.CapabilityDef, [])) | RemoveCapability(value: adt(strata.types.CapabilityName, [])) | DeclareLedgerUnit(value: adt(strata.types.LedgerUnitDecl, [])) | DeclareLedgerPool(value: adt(strata.types.LedgerPoolDecl, [])) | SetLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLedgerDefinition(value: adt(strata.types.LedgerDefinitionRef, [])) | SetRetention(object: adt(strata.types.ObjectTypeId, []), retention: adt(strata.types.RetentionRule, [])) | ClearRetention(object: adt(strata.types.ObjectTypeId, [])) | SetPublication(object: adt(strata.types.ObjectTypeId, []), publication: adt(strata.types.PublicationDef, [])) | ClearPublication(object: adt(strata.types.ObjectTypeId, [])) | SetLanguageField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | ClearLanguageField(object: adt(strata.types.ObjectTypeId, [])) | SetTranslationGroup(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | ClearTranslationGroup(object: adt(strata.types.ObjectTypeId, [])) | RemoveObject(id: adt(strata.types.ObjectTypeId, []), delete_records: bool) | RemoveRole(value: adt(strata.types.RoleId, [])) | DefineMailTemplate(value: adt(strata.types.MailTemplateDecl, [])) | RemoveMailTemplate(value: adt(strata.types.TemplateId, [])) | DefineNoticeTemplate(value: adt(strata.types.NoticeTemplateDecl, [])) | RemoveNoticeTemplate(value: adt(strata.types.TemplateId, [])) | DefineToken(value: adt(strata.types.TokenDecl, [])) | RemoveToken(value: str) | RecordProduct(value: adt(strata.types.InstalledProduct, [])) | RemoveProduct(value: adt(strata.types.ProductId, [])) | SetSearchable(object: adt(strata.types.ObjectTypeId, []), fields: array(adt(strata.types.FieldId, []))) | ClearSearchable(object: adt(strata.types.ObjectTypeId, [])) | SetAppendOnly(object: adt(strata.types.ObjectTypeId, [])) | RenameField(object: adt(strata.types.ObjectTypeId, []), from: adt(strata.types.FieldId, []), to: adt(strata.types.FieldId, [])) | MoveField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), via: adt(strata.types.FieldId, []), to_field: adt(strata.types.FieldId, [])) | RetypeField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), ty: adt(strata.types.FieldType, []), encode: adt(strata.types.Expr, []), decode: adt(strata.types.Expr, []), deprecation_ends: option(adt(strata.types.Timestamp, []))) | DefineUiElement(id: str, element: adt(strata.types.UiElement, [])) | RemoveUiElement(value: str) | DefineHoldRule(value: adt(strata.types.HoldRule, [])) | RemoveHoldRule(value: adt(strata.types.HoldRuleId, [])) | DefineSeparation(value: adt(strata.types.SeparationDef, [])) | RemoveSeparation(value: adt(strata.types.SeparationId, [])).
note $SchemaChange :: doc("Declared type schema-change. Its specification facts are the typed value $spec_type_schema_change of 26-types.nl.").
derive $SchemaChange :: [eq, cmp].
type $Intent :: CreateTenant(name: str, owner: adt(strata.types.PrincipalId, [])) | ChangeSchema(changes: array(adt(strata.types.SchemaChange, [])), expected_version: option(adt(strata.types.SchemaVersion, [])), existing: adt(strata.types.ExistingData, [])) | AssignRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | AssignScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, []), scope: adt(strata.types.Expr, [])) | RevokeRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | DefineTeam(team: adt(strata.types.TeamId, []), label: str) | AssignTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | RevokeTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | AddTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | RemoveTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | CreateInvitation(invitation: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, []))) | RedeemInvitation(invitation: adt(strata.types.InvitationId, [])) | RevokeInvitation(invitation: adt(strata.types.InvitationId, [])) | CreateRecord(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))) | UpdateRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), expected_version: option(u64)) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), expected_version: option(u64)) | EraseSubject(subject: adt(strata.types.PrincipalId, []), resume_object: option(adt(strata.types.ObjectTypeId, [])), resume_after: option(adt(strata.types.RecordId, [])), held_objects: array(adt(strata.types.ObjectTypeId, [])), addressed_invitations: array(adt(strata.types.InvitationId, []))) | WriteSetting(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), team: option(adt(strata.types.TeamId, [])), value: option(adt(strata.types.Value, [])), expected_revision: u64) | InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), idempotency_key: str) | PostLedger(postings: array(adt(strata.types.LedgerPostingRequest, []))) | PostLedgerTransaction(transaction: adt(strata.types.LedgerTransaction, [])) | ExpireLedger(unit: adt(strata.types.LedgerUnit, []), cutoff: adt(strata.types.Timestamp, [])) | ExpireRecords(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))) | RefreshComputed(object: adt(strata.types.ObjectTypeId, []), after: option(adt(strata.types.RecordId, []))) | FileHold(change: adt(strata.types.HeldChange, []), approver: adt(strata.types.CapabilityName, []), on_behalf_of: option(adt(strata.types.PrincipalId, []))) | DecideHold(hold: adt(strata.types.HeldOperationId, []), decision: adt(strata.types.HoldDecision, []), read_revision: u64, reason: option(str)) | RevokeScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, [])).
note $Intent :: doc("Declared type intent. Its specification facts are the typed value $spec_type_intent of 26-types.nl.").
derive $Intent :: [eq, cmp].
type $Check :: Check(rule: str, passed: bool, detail: str).
note $Check :: doc("Declared type check. Its specification facts are the typed value $spec_type_check of 26-types.nl.").
derive $Check :: [eq, cmp].
type $ErrorKind :: TenantMismatch() | TenantExists() | TenantNotFound() | Unauthorized() | UnknownObject() | UnknownField() | UnknownRecord() | UnknownRole() | UnknownQuery() | TypeMismatch() | MissingRequired() | ConstraintViolated() | UniqueViolated() | DanglingReference() | StillReferenced() | WorkflowViolation() | VersionConflict() | SchemaConflict() | InvalidSchema() | MigrationRejected() | InsufficientState() | Evaluation() | InvalidIntent() | LimitExceeded() | IdempotencyMismatch() | SelfAction() | LastOwner() | ConflictingRoles() | ScopeUnknownField() | ViewReadOnly() | AudienceNotPermitted() | ApproverPermission() | HoldExpired() | StaleHold() | AgentCeilingDenies() | AgentDenied() | AgentAdminPower() | AppendOnly().
note $ErrorKind :: doc("Declared type error-kind. Its specification facts are the typed value $spec_type_error_kind of 26-types.nl.").
derive $ErrorKind :: [eq, cmp].
type $DomainError :: DomainError(kind: adt(strata.types.ErrorKind, []), message: str, evidence: array(adt(strata.types.Check, [])), missing: option(adt(strata.types.StateNeed, []))).
note $DomainError :: doc("Declared type domain-error. Its specification facts are the typed value $spec_type_domain_error of 26-types.nl.").
derive $DomainError :: [eq, cmp].
type $DeltaOp :: CreateTenant(name: str) | PutSchema(value: adt(strata.types.TenantSchema, [])) | PutMember(principal: adt(strata.types.PrincipalId, []), roles: set(adt(strata.types.RoleId, []))) | PutRecord(value: adt(strata.types.Record, [])) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | PutSettingOverride(value: adt(strata.types.SettingOverride, [])) | DeleteSettingOverride(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str) | PutSettingRevision(setting: adt(strata.types.SettingId, []), revision: u64) | Ledger(value: adt(strata.types.LedgerDelta, [])) | Summary(value: adt(strata.types.SummaryDelta, [])).
note $DeltaOp :: doc("Declared type delta-op. Its specification facts are the typed value $spec_type_delta_op of 26-types.nl.").
derive $DeltaOp :: [eq, cmp].
type $StateDelta :: StateDelta(tenant: adt(strata.types.TenantId, []), base_revision: option(adt(strata.types.StateRevision, [])), new_revision: adt(strata.types.StateRevision, []), next_record: u64, event_seq: u64, ops: array(adt(strata.types.DeltaOp, []))).
note $StateDelta :: doc("Declared type state-delta. Its specification facts are the typed value $spec_type_state_delta of 26-types.nl.").
derive $StateDelta :: [eq, cmp].
type $EventBody :: TenantCreated(name: str) | SchemaChanged(version: adt(strata.types.SchemaVersion, []), summary: array(str), grandfathered: u64) | MemberChanged(principal: adt(strata.types.PrincipalId, []), roles: set(adt(strata.types.RoleId, []))) | RecordCreated(record: adt(strata.types.Record, [])) | RecordUpdated(before: adt(strata.types.Record, []), after: adt(strata.types.Record, []), transitions: option(map(adt(strata.types.WorkflowId, []), str))) | RecordDeleted(before: adt(strata.types.Record, [])) | AutomationSuspended(automation: adt(strata.types.WorkflowId, []), definer: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | SettingChanged(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str) | LedgerEntryPosted(account: adt(strata.types.LedgerAccountId, []), owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), amount: adt(strata.types.LedgerAmount, []), balance: adt(strata.types.LedgerAmount, []), balance_before: adt(strata.types.LedgerAmount, []), entry_sequence: u64, reason: str).
note $EventBody :: doc("Declared type event-body. Its specification facts are the typed value $spec_type_event_body of 26-types.nl.").
derive $EventBody :: [eq, cmp].
type $DomainEvent :: DomainEvent(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), at: adt(strata.types.Timestamp, []), principal: adt(strata.types.Principal, []), correlation: str, body: adt(strata.types.EventBody, [])).
note $DomainEvent :: doc("Declared type domain-event. Its specification facts are the typed value $spec_type_domain_event of 26-types.nl.").
derive $DomainEvent :: [eq, cmp].
type $Effect :: Publish(seq: u64) | RevokeSessions(principal: adt(strata.types.PrincipalId, [])) | StartAutomation(value: adt(strata.types.AutomationStart, [])) | DeclineAutomation(value: adt(strata.types.AutomationDecline, [])).
note $Effect :: doc("Declared type effect. Its specification facts are the typed value $spec_type_effect of 26-types.nl.").
derive $Effect :: [eq, cmp].
type $Output :: Tenant() | Schema(version: adt(strata.types.SchemaVersion, [])) | Member() | Record(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64) | Deleted(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | Erased(changed: array(adt(strata.types.ErasedRecord, [])), member_removed: bool, teams: array(adt(strata.types.TeamId, [])), invitations: array(adt(strata.types.InvitationId, [])), not_erased: array(str), more: bool, next_object: option(adt(strata.types.ObjectTypeId, [])), next_after: option(adt(strata.types.RecordId, []))) | Refreshed(changed: u64, more: bool, next_after: option(adt(strata.types.RecordId, []))) | Setting(setting: adt(strata.types.SettingId, []), revision: u64) | Operation(operation: adt(strata.types.TenantOperationId, []), created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, [])), entries: array(adt(strata.types.LedgerEntry, []))) | LedgerPosted(results: array(adt(strata.types.LedgerPostingResult, []))) | Expired(object: adt(strata.types.ObjectTypeId, []), deleted: array(adt(strata.types.RecordId, [])), kept: array(str)) | Held(hold: adt(strata.types.HeldOperationId, []), approver: adt(strata.types.CapabilityName, []), expires_at: adt(strata.types.Timestamp, [])) | HoldDecided(hold: adt(strata.types.HeldOperationId, []), state: adt(strata.types.HoldState, []), revision: u64).
note $Output :: doc("Declared type output. Its specification facts are the typed value $spec_type_output of 26-types.nl.").
derive $Output :: [eq, cmp].
type $TransitionResult :: TransitionResult(delta: adt(strata.types.StateDelta, []), events: array(adt(strata.types.DomainEvent, [])), effects: array(adt(strata.types.Effect, [])), evidence: array(adt(strata.types.Check, [])), output: adt(strata.types.Output, [])).
note $TransitionResult :: doc("Declared type transition-result. Its specification facts are the typed value $spec_type_transition_result of 26-types.nl.").
derive $TransitionResult :: [eq, cmp].
type $ReadRequest :: Named(query: adt(strata.types.QueryId, []), params: map(str, adt(strata.types.Value, [])), page_size: option(u32), cursor: option(adt(strata.types.PageCursor, []))) | Records(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))).
note $ReadRequest :: doc("Declared type read-request. Its specification facts are the typed value $spec_type_read_request of 26-types.nl.").
derive $ReadRequest :: [eq, cmp].
type $ReadResult :: ReadResult(rows: array(adt(strata.types.Record, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), next: option(adt(strata.types.PageCursor, [])), depths: option(array(u32))).
note $ReadResult :: doc("Declared type read-result. Its specification facts are the typed value $spec_type_read_result of 26-types.nl.").
derive $ReadResult :: [eq, cmp].
type $Subject :: Subject(old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, []))).
note $Subject :: doc("Declared type subject. Its specification facts are the typed value $spec_type_subject of 26-types.nl.").
derive $Subject :: [eq, cmp].
type $PolicyOutcome :: Owner() | Unconditional() | Held() | IsFalse() | IsNull() | Failed() | NoPolicy() | HeldWithScope().
note $PolicyOutcome :: doc("Declared type policy-outcome. Its specification facts are the typed value $spec_type_policy_outcome of 26-types.nl.").
derive $PolicyOutcome :: [eq, cmp].
type $PolicyCheck :: PolicyCheck(rule: str, passed: bool, what: str, outcome: adt(strata.types.PolicyOutcome, []), condition: option(adt(strata.types.Expr, [])), scope: option(adt(strata.types.Expr, []))).
note $PolicyCheck :: doc("Declared type policy-check. Its specification facts are the typed value $spec_type_policy_check of 26-types.nl.").
derive $PolicyCheck :: [eq, cmp].
type $PolicyProgress :: PolicyProgress(granted: option(adt(strata.types.PolicyCheck, [])), checks: array(adt(strata.types.PolicyCheck, [])), needed: option(adt(strata.types.StateNeed, []))).
note $PolicyProgress :: doc("Declared type policy-progress. Its specification facts are the typed value $spec_type_policy_progress of 26-types.nl.").
derive $PolicyProgress :: [eq, cmp].
type $PolicyDecision :: PolicyDecision(allowed: bool, checks: array(adt(strata.types.PolicyCheck, [])), needed: option(adt(strata.types.StateNeed, []))).
note $PolicyDecision :: doc("Declared type policy-decision. Its specification facts are the typed value $spec_type_policy_decision of 26-types.nl.").
derive $PolicyDecision :: [eq, cmp].
type $TenantFileState :: Active() | Provisioning() | Deleting().
note $TenantFileState :: doc("Declared type tenant-file-state. Its specification facts are the typed value $spec_type_tenant_file_state of 26-types.nl.").
derive $TenantFileState :: [eq, cmp].
type $ValidationFailure :: ValidationFailure(check: adt(strata.types.Check, []), kind: adt(strata.types.ErrorKind, [])).
note $ValidationFailure :: doc("Declared type validation-failure. Its specification facts are the typed value $spec_type_validation_failure of 26-types.nl.").
derive $ValidationFailure :: [eq, cmp].
type $ValidationOutcome :: ValidationOutcome(passed: array(adt(strata.types.Check, [])), failed: array(adt(strata.types.ValidationFailure, []))).
note $ValidationOutcome :: doc("Declared type validation-outcome. Its specification facts are the typed value $spec_type_validation_outcome of 26-types.nl.").
derive $ValidationOutcome :: [eq, cmp].
type $Rejection :: Rejected(error: adt(strata.types.DomainError, [])).
note $Rejection :: doc("Declared type rejection. Its specification facts are the typed value $spec_type_rejection of 26-types.nl.").
derive $Rejection :: [eq, cmp].
type $ExprEnv :: ExprEnv(record: option(map(str, adt(strata.types.Value, []))), old: option(map(str, adt(strata.types.Value, []))), new: option(map(str, adt(strata.types.Value, []))), param: map(str, adt(strata.types.Value, [])), now: adt(strata.types.Value, []), principal: adt(strata.types.Value, []), has_role: array(str)).
note $ExprEnv :: doc("Declared type expr-env. Its specification facts are the typed value $spec_type_expr_env of 26-types.nl.").
derive $ExprEnv :: [eq, cmp].
type $ExprCheckEnv :: ExprCheckEnv(fields: map(str, str), params: array(str), roles: array(str)).
note $ExprCheckEnv :: doc("Declared type expr-check-env. Its specification facts are the typed value $spec_type_expr_check_env of 26-types.nl.").
derive $ExprCheckEnv :: [eq, cmp].
type $DefaultsOutcome :: DefaultsOutcome(values: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), evidence: array(adt(strata.types.Check, []))).
note $DefaultsOutcome :: doc("Declared type defaults-outcome. Its specification facts are the typed value $spec_type_defaults_outcome of 26-types.nl.").
derive $DefaultsOutcome :: [eq, cmp].
type $RouteScan :: RouteScan(problems: array(str), routes: array(str)).
note $RouteScan :: doc("Declared type route-scan. Its specification facts are the typed value $spec_type_route_scan of 26-types.nl.").
derive $RouteScan :: [eq, cmp].
type $JsonNumber :: PosInt(value: u64) | NegInt(value: i64) | Float(value: f64).
note $JsonNumber :: doc("Declared type json-number. Its specification facts are the typed value $spec_type_json_number of 26-types.nl.").
derive $JsonNumber :: [eq, cmp].
type $PlainJson :: Null() | Bool(value: bool) | Number(value: adt(strata.types.JsonNumber, [])) | String(value: str) | Array(value: array(adt(strata.types.PlainJson, []))) | Object(value: map(str, adt(strata.types.PlainJson, []))).
note $PlainJson :: doc("Declared type plain-json. Its specification facts are the typed value $spec_type_plain_json of 26-types.nl.").
derive $PlainJson :: [eq, cmp].
type $PlainError :: Message(text: str).
note $PlainError :: doc("Declared type plain-error. Its specification facts are the typed value $spec_type_plain_error of 26-types.nl.").
derive $PlainError :: [eq, cmp].
type $Draft :: Draft(tenant: adt(strata.types.TenantState, []), ctx: adt(strata.types.Context, []), coverage: adt(strata.types.Coverage, []), ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), effects: array(adt(strata.types.Effect, [])), evidence: array(adt(strata.types.Check, [])), next_record: u64).
note $Draft :: doc("Declared type draft. Its specification facts are the typed value $spec_type_draft of 26-types.nl.").
derive $Draft :: [eq, cmp].
type $Decided :: Decided(draft: adt(strata.types.Draft, []), output: adt(strata.types.Output, [])).
note $Decided :: doc("Declared type decided. Its specification facts are the typed value $spec_type_decided of 26-types.nl.").
derive $Decided :: [eq, cmp].
type $ScopeProblem :: ScopeProblem(kind: adt(strata.types.ErrorKind, []), message: str).
note $ScopeProblem :: doc("Declared type scope-problem. Its specification facts are the typed value $spec_type_scope_problem of 26-types.nl.").
derive $ScopeProblem :: [eq, cmp].
type $DutyPair :: DutyPair(key: str, message: str).
note $DutyPair :: doc("Declared type duty-pair. Its specification facts are the typed value $spec_type_duty_pair of 26-types.nl.").
derive $DutyPair :: [eq, cmp].
type $SchemaStep :: SchemaStep(schema: adt(strata.types.TenantSchema, []), line: str).
note $SchemaStep :: doc("Declared type schema-step. Its specification facts are the typed value $spec_type_schema_step of 26-types.nl.").
derive $SchemaStep :: [eq, cmp].
type $SchemaProblem :: Problem(text: str).
note $SchemaProblem :: doc("Declared type schema-problem. Its specification facts are the typed value $spec_type_schema_problem of 26-types.nl.").
derive $SchemaProblem :: [eq, cmp].
type $MigrationProgress :: MigrationProgress(schema: adt(strata.types.TenantSchema, []), summary: array(str), evidence: array(adt(strata.types.Check, []))).
note $MigrationProgress :: doc("Declared type migration-progress. Its specification facts are the typed value $spec_type_migration_progress of 26-types.nl.").
derive $MigrationProgress :: [eq, cmp].
type $WorkflowSearch :: WorkflowSearch(fired: option(adt(strata.types.WorkflowTransition, [])), refused: array(str)).
note $WorkflowSearch :: doc("Declared type workflow-search. Its specification facts are the typed value $spec_type_workflow_search of 26-types.nl.").
derive $WorkflowSearch :: [eq, cmp].
type $WorkflowOutcome :: WorkflowOutcome(draft: adt(strata.types.Draft, []), candidate: adt(strata.types.Record, [])).
note $WorkflowOutcome :: doc("Declared type workflow-outcome. Its specification facts are the typed value $spec_type_workflow_outcome of 26-types.nl.").
derive $WorkflowOutcome :: [eq, cmp].
type $Referrer :: Referrer(object: adt(strata.types.ObjectTypeDef, []), field: adt(strata.types.FieldDef, []), is_list: bool, on_delete: adt(strata.types.OnDelete, [])).
note $Referrer :: doc("Declared type referrer. Its specification facts are the typed value $spec_type_referrer of 26-types.nl.").
derive $Referrer :: [eq, cmp].
type $EventNumbering :: EventNumbering(events: array(adt(strata.types.DomainEvent, [])), next: u64).
note $EventNumbering :: doc("Declared type event-numbering. Its specification facts are the typed value $spec_type_event_numbering of 26-types.nl.").
derive $EventNumbering :: [eq, cmp].
type $Mutation :: Create(object: str, fields: map(str, adt(strata.types.PlainJson, []))) | Update(object: str, id: u64, fields: map(str, adt(strata.types.PlainJson, [])), expected_version: option(u64)) | Delete(object: str, id: u64, expected_version: option(u64)).
note $Mutation :: doc("Declared type mutation. Its specification facts are the typed value $spec_type_mutation of 26-types.nl.").
derive $Mutation :: [eq, cmp].
type $MutationReply :: MutationReply(object: str, id: u64, version: option(u64), revision: u64, event_seq: u64, checks_passed: u64).
note $MutationReply :: doc("Declared type mutation-reply. Its specification facts are the typed value $spec_type_mutation_reply of 26-types.nl.").
derive $MutationReply :: [eq, cmp].
type $AcceptedIntent :: AcceptedIntent(intent: adt(strata.types.Intent, []), transition: adt(strata.types.TransitionResult, []), reply: option(adt(strata.types.MutationReply, []))).
note $AcceptedIntent :: doc("Declared type accepted-intent. Its specification facts are the typed value $spec_type_accepted_intent of 26-types.nl.").
derive $AcceptedIntent :: [eq, cmp].
type $ExecuteFailure :: Domain(value: adt(strata.types.DomainError, [])) | InsufficientState(value: adt(strata.types.StateNeed, [])).
note $ExecuteFailure :: doc("Declared type execute-failure. Its specification facts are the typed value $spec_type_execute_failure of 26-types.nl.").
derive $ExecuteFailure :: [eq, cmp].
type $ApiFailure :: Refused(value: adt(strata.types.ApiError, [])) | InsufficientState(value: adt(strata.types.StateNeed, [])).
note $ApiFailure :: doc("Declared type api-failure. Its specification facts are the typed value $spec_type_api_failure of 26-types.nl.").
derive $ApiFailure :: [eq, cmp].
type $RouteSegment :: Literal(value: str) | Param(value: str).
note $RouteSegment :: doc("Declared type route-segment. Its specification facts are the typed value $spec_type_route_segment of 26-types.nl.").
derive $RouteSegment :: [eq, cmp].
type $RouteMatch :: RouteMatch(view: adt(strata.types.ViewDef, []), params: map(str, str)).
note $RouteMatch :: doc("Declared type route-match. Its specification facts are the typed value $spec_type_route_match of 26-types.nl.").
derive $RouteMatch :: [eq, cmp].
type $RouteTry :: RouteTry(at: u64, ok: bool, literal: u64, params: map(str, str)).
note $RouteTry :: doc("Declared type route-try. Its specification facts are the typed value $spec_type_route_try of 26-types.nl.").
derive $RouteTry :: [eq, cmp].
type $RoutePick :: RoutePick(literal: u64, found: option(adt(strata.types.RouteMatch, []))).
note $RoutePick :: doc("Declared type route-pick. Its specification facts are the typed value $spec_type_route_pick of 26-types.nl.").
derive $RoutePick :: [eq, cmp].
type $IncludedTarget :: IncludedTarget(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))).
note $IncludedTarget :: doc("Declared type included-target. Its specification facts are the typed value $spec_type_included_target of 26-types.nl.").
derive $IncludedTarget :: [eq, cmp].
type $SectionData :: SectionData(single: bool, rows: array(adt(strata.types.Record, [])), included: map(adt(strata.types.FieldId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))), markdown: array(adt(strata.types.FieldId, [])), aggregate: option(adt(strata.types.AggregateResult, []))).
note $SectionData :: doc("Declared type section-data. Its specification facts are the typed value $spec_type_section_data of 26-types.nl.").
derive $SectionData :: [eq, cmp].
type $ViewProgress :: ViewProgress(done: map(str, option(adt(strata.types.Record, []))), sections: map(str, adt(strata.types.SectionData, [])), revision: adt(strata.types.StateRevision, [])).
note $ViewProgress :: doc("Declared type view-progress. Its specification facts are the typed value $spec_type_view_progress of 26-types.nl.").
derive $ViewProgress :: [eq, cmp].
type $MarkdownSummary :: MarkdownSummary(blocks: adt(strata.types.PlainJson, []), words: u64).
note $MarkdownSummary :: doc("Declared type markdown-summary. Its specification facts are the typed value $spec_type_markdown_summary of 26-types.nl.").
derive $MarkdownSummary :: [eq, cmp].
type $MarkdownFold :: MarkdownFold(blocks: map(str, adt(strata.types.PlainJson, [])), words: u64).
note $MarkdownFold :: doc("Declared type markdown-fold. Its specification facts are the typed value $spec_type_markdown_fold of 26-types.nl.").
derive $MarkdownFold :: [eq, cmp].
type $TeamId :: TeamId(v: str).
note $TeamId :: doc("Declared type team-id. Its specification facts are the typed value $spec_type_team_id of 26-types.nl.").
derive $TeamId :: [eq, cmp].
type $InvitationId :: InvitationId(v: str).
note $InvitationId :: doc("Declared type invitation-id. Its specification facts are the typed value $spec_type_invitation_id of 26-types.nl.").
derive $InvitationId :: [eq, cmp].
type $CapabilityName :: CapabilityName(v: str).
note $CapabilityName :: doc("Declared type capability-name. Its specification facts are the typed value $spec_type_capability_name of 26-types.nl.").
derive $CapabilityName :: [eq, cmp].
type $ObjectAction :: Read() | Create() | Update() | Delete().
note $ObjectAction :: doc("Declared type object-action. Its specification facts are the typed value $spec_type_object_action of 26-types.nl.").
derive $ObjectAction :: [eq, cmp].
type $TenantPermission :: TenantPermission(capability: option(adt(strata.types.CapabilityName, [])), object: option(adt(strata.types.ObjectTypeId, [])), actions: option(array(adt(strata.types.ObjectAction, [])))).
note $TenantPermission :: doc("Declared type tenant-permission. Its specification facts are the typed value $spec_type_tenant_permission of 26-types.nl.").
derive $TenantPermission :: [eq, cmp].
type $TenantRole :: TenantRole(id: adt(strata.types.RoleId, []), label: str, permissions: array(adt(strata.types.TenantPermission, []))).
note $TenantRole :: doc("Declared type tenant-role. Its specification facts are the typed value $spec_type_tenant_role of 26-types.nl.").
derive $TenantRole :: [eq, cmp].
type $RoleAssignment :: RoleAssignment(role: adt(strata.types.RoleId, []), principal: option(adt(strata.types.PrincipalId, [])), team: option(adt(strata.types.TeamId, []))).
note $RoleAssignment :: doc("Declared type role-assignment. Its specification facts are the typed value $spec_type_role_assignment of 26-types.nl.").
derive $RoleAssignment :: [eq, cmp].
type $TenantTeam :: TenantTeam(id: adt(strata.types.TeamId, []), label: str, members: array(adt(strata.types.PrincipalId, [])), roles: array(adt(strata.types.RoleId, []))).
note $TenantTeam :: doc("Declared type tenant-team. Its specification facts are the typed value $spec_type_tenant_team of 26-types.nl.").
derive $TenantTeam :: [eq, cmp].
type $TenantInvitation :: TenantInvitation(id: adt(strata.types.InvitationId, []), address: adt(strata.types.EmailAddress, []), roles: array(adt(strata.types.RoleId, [])), redeemed_by: option(adt(strata.types.PrincipalId, []))).
note $TenantInvitation :: doc("Declared type tenant-invitation. Its specification facts are the typed value $spec_type_tenant_invitation of 26-types.nl.").
derive $TenantInvitation :: [eq, cmp].
type $Permission :: Capability(value: str) | Object(object: adt(strata.types.ObjectTypeId, []), actions: set(adt(strata.types.ObjectAction, []))).
note $Permission :: doc("Declared type permission. Its specification facts are the typed value $spec_type_permission of 26-types.nl.").
derive $Permission :: [eq, cmp].
type $Grant :: Capability(value: str) | Object(object: adt(strata.types.ObjectTypeId, []), action: adt(strata.types.ObjectAction, [])).
note $Grant :: doc("Declared type grant. Its specification facts are the typed value $spec_type_grant of 26-types.nl.").
derive $Grant :: [eq, cmp].
type $TeamDef :: TeamDef(id: adt(strata.types.TeamId, []), label: str, members: set(adt(strata.types.PrincipalId, [])), roles: set(adt(strata.types.RoleId, []))).
note $TeamDef :: doc("Declared type team-def. Its specification facts are the typed value $spec_type_team_def of 26-types.nl.").
derive $TeamDef :: [eq, cmp].
type $SeparationId :: SeparationId(v: str).
note $SeparationId :: doc("Declared type separation-id. Its specification facts are the typed value $spec_type_separation_id of 26-types.nl.").
derive $SeparationId :: [eq, cmp].
type $SeparationDef :: SeparationDef(id: adt(strata.types.SeparationId, []), left: adt(strata.types.CapabilityName, []), left_duty: str, right: adt(strata.types.CapabilityName, []), right_duty: str).
note $SeparationDef :: doc("Declared type separation-def. Its specification facts are the typed value $spec_type_separation_def of 26-types.nl.").
derive $SeparationDef :: [eq, cmp].
type $ScopedRole :: ScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, []), scope: adt(strata.types.Expr, [])).
note $ScopedRole :: doc("Declared type scoped-role. Its specification facts are the typed value $spec_type_scoped_role of 26-types.nl.").
derive $ScopedRole :: [eq, cmp].
type $HoldRuleId :: HoldRuleId(v: str).
note $HoldRuleId :: doc("Declared type hold-rule-id. Its specification facts are the typed value $spec_type_hold_rule_id of 26-types.nl.").
derive $HoldRuleId :: [eq, cmp].
type $HeldOperationId :: HeldOperationId(v: str).
note $HeldOperationId :: doc("Declared type held-operation-id. Its specification facts are the typed value $spec_type_held_operation_id of 26-types.nl.").
derive $HeldOperationId :: [eq, cmp].
type $HoldTarget :: Operation(operation: adt(strata.types.TenantOperationId, [])) | Role(role: adt(strata.types.RoleId, [])) | Setting(setting: adt(strata.types.SettingId, [])).
note $HoldTarget :: doc("Declared type hold-target. Its specification facts are the typed value $spec_type_hold_target of 26-types.nl.").
derive $HoldTarget :: [eq, cmp].
type $HoldRule :: HoldRule(id: adt(strata.types.HoldRuleId, []), label: str, target: adt(strata.types.HoldTarget, []), when: option(adt(strata.types.Expr, [])), approver: adt(strata.types.CapabilityName, [])).
note $HoldRule :: doc("Declared type hold-rule. Its specification facts are the typed value $spec_type_hold_rule of 26-types.nl.").
derive $HoldRule :: [eq, cmp].
type $HeldChange :: InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), idempotency_key: str) | AssignRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | RevokeRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | AssignTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | RevokeTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | AddTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | RemoveTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | CreateInvitation(invitation: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, []))) | WriteSetting(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), team: option(adt(strata.types.TeamId, [])), value: option(adt(strata.types.Value, [])), expected_revision: u64).
note $HeldChange :: doc("Declared type held-change. Its specification facts are the typed value $spec_type_held_change of 26-types.nl.").
derive $HeldChange :: [eq, cmp].
type $HoldState :: Pending() | Applied() | Rejected().
note $HoldState :: doc("Declared type hold-state. Its specification facts are the typed value $spec_type_hold_state of 26-types.nl.").
derive $HoldState :: [eq, cmp].
type $HoldDecision :: Approve() | Reject().
note $HoldDecision :: doc("Declared type hold-decision. Its specification facts are the typed value $spec_type_hold_decision of 26-types.nl.").
derive $HoldDecision :: [eq, cmp].
type $HeldOperation :: HeldOperation(id: adt(strata.types.HeldOperationId, []), rule: option(adt(strata.types.HoldRuleId, [])), approver: adt(strata.types.CapabilityName, []), change: adt(strata.types.HeldChange, []), requester: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), filed_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), input_hash: str, revision: u64, state: adt(strata.types.HoldState, []), decided_by: option(adt(strata.types.PrincipalId, [])), decided_at: option(adt(strata.types.Timestamp, [])), reason: option(str), agent: option(adt(strata.types.PrincipalId, []))).
note $HeldOperation :: doc("Declared type held-operation. Its specification facts are the typed value $spec_type_held_operation of 26-types.nl.").
derive $HeldOperation :: [eq, cmp].
type $InvitationDef :: InvitationDef(id: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, [])), created_by: adt(strata.types.PrincipalId, []), redeemed_by: option(adt(strata.types.PrincipalId, [])), expires_at: option(adt(strata.types.Timestamp, [])), revoked_by: option(adt(strata.types.PrincipalId, []))).
note $InvitationDef :: doc("Declared type invitation-def. Its specification facts are the typed value $spec_type_invitation_def of 26-types.nl.").
derive $InvitationDef :: [eq, cmp].
type $LedgerUnit :: LedgerUnit(v: str).
note $LedgerUnit :: doc("Declared type ledger-unit. Its specification facts are the typed value $spec_type_ledger_unit of 26-types.nl.").
derive $LedgerUnit :: [eq, cmp].
type $LedgerPoolName :: LedgerPoolName(v: str).
note $LedgerPoolName :: doc("Declared type ledger-pool-name. Its specification facts are the typed value $spec_type_ledger_pool_name of 26-types.nl.").
derive $LedgerPoolName :: [eq, cmp].
type $LedgerAccountId :: LedgerAccountId(v: adt(strata.types.Uuid, [])).
note $LedgerAccountId :: doc("Declared type ledger-account-id. Its specification facts are the typed value $spec_type_ledger_account_id of 26-types.nl.").
derive $LedgerAccountId :: [eq, cmp].
type $LedgerAmount :: LedgerAmount(v: i64).
note $LedgerAmount :: doc("Declared type ledger-amount. Its specification facts are the typed value $spec_type_ledger_amount of 26-types.nl.").
derive $LedgerAmount :: [eq, cmp].
type $LedgerPeriod :: Hour() | Day() | Week() | Month().
note $LedgerPeriod :: doc("Declared type ledger-period. Its specification facts are the typed value $spec_type_ledger_period of 26-types.nl.").
derive $LedgerPeriod :: [eq, cmp].
type $LedgerOwner :: Principal(principal: adt(strata.types.PrincipalId, [])) | Pool(pool: adt(strata.types.LedgerPoolName, [])).
note $LedgerOwner :: doc("Declared type ledger-owner. Its specification facts are the typed value $spec_type_ledger_owner of 26-types.nl.").
derive $LedgerOwner :: [eq, cmp].
type $LedgerEntry :: LedgerEntry(account: adt(strata.types.LedgerAccountId, []), sequence: u64, amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, caused_by: option(adt(strata.types.PrincipalId, [])), at: adt(strata.types.Timestamp, []), corrects: option(u64), transaction: option(str), previous_hash: option(str), hash: option(str)).
note $LedgerEntry :: doc("Declared type ledger-entry. Its specification facts are the typed value $spec_type_ledger_entry of 26-types.nl.").
derive $LedgerEntry :: [eq, cmp].
type $LedgerBalance :: LedgerBalance(account: adt(strata.types.LedgerAccountId, []), unit: adt(strata.types.LedgerUnit, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64, scope: option(adt(strata.types.LedgerScope, []))).
note $LedgerBalance :: doc("Declared type ledger-balance. Its specification facts are the typed value $spec_type_ledger_balance of 26-types.nl.").
derive $LedgerBalance :: [eq, cmp].
type $LedgerLimit :: LedgerLimit(unit: adt(strata.types.LedgerUnit, []), owner: option(adt(strata.types.LedgerOwner, [])), floor: option(adt(strata.types.LedgerAmount, [])), cap: option(adt(strata.types.LedgerAmount, [])), period_cap: option(u64), period: option(adt(strata.types.LedgerPeriod, [])), scope: option(adt(strata.types.LedgerScope, [])), additions_only: option(bool)).
note $LedgerLimit :: doc("Declared type ledger-limit. Its specification facts are the typed value $spec_type_ledger_limit of 26-types.nl.").
derive $LedgerLimit :: [eq, cmp].
type $LedgerPostingRequest :: LedgerPostingRequest(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, corrects: option(u64), scope: option(adt(strata.types.LedgerScope, []))).
note $LedgerPostingRequest :: doc("Declared type ledger-posting-request. Its specification facts are the typed value $spec_type_ledger_posting_request of 26-types.nl.").
derive $LedgerPostingRequest :: [eq, cmp].
type $LedgerPostingResult :: LedgerPostingResult(entry: adt(strata.types.LedgerEntry, []), balance: adt(strata.types.LedgerBalance, []), replayed: bool).
note $LedgerPostingResult :: doc("Declared type ledger-posting-result. Its specification facts are the typed value $spec_type_ledger_posting_result of 26-types.nl.").
derive $LedgerPostingResult :: [eq, cmp].
type $LedgerLeg :: LedgerLeg(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.LedgerAmount, []), scope: option(adt(strata.types.LedgerScope, []))).
note $LedgerLeg :: doc("Declared type ledger-leg. Its specification facts are the typed value $spec_type_ledger_leg of 26-types.nl.").
derive $LedgerLeg :: [eq, cmp].
type $LedgerTransaction :: LedgerTransaction(operation: str, idempotency_key: str, reason: str, on_behalf_of: option(adt(strata.types.PrincipalId, [])), legs: array(adt(strata.types.LedgerLeg, []))).
note $LedgerTransaction :: doc("Declared type ledger-transaction. Its specification facts are the typed value $spec_type_ledger_transaction of 26-types.nl.").
derive $LedgerTransaction :: [eq, cmp].
type $LedgerJournalCheck :: LedgerJournalCheck(accounts: u64, entries: u64, ok: bool, first_break: option(adt(strata.types.LedgerJournalBreak, []))).
note $LedgerJournalCheck :: doc("Declared type ledger-journal-check. Its specification facts are the typed value $spec_type_ledger_journal_check of 26-types.nl.").
derive $LedgerJournalCheck :: [eq, cmp].
type $LedgerJournalBreak :: LedgerJournalBreak(account: adt(strata.types.LedgerAccountId, []), sequence: u64, code: str).
note $LedgerJournalBreak :: doc("Declared type ledger-journal-break. Its specification facts are the typed value $spec_type_ledger_journal_break of 26-types.nl.").
derive $LedgerJournalBreak :: [eq, cmp].
type $SegmentId :: SegmentId(v: adt(strata.types.Uuid, [])).
note $SegmentId :: doc("Declared type segment-id. Its specification facts are the typed value $spec_type_segment_id of 26-types.nl.").
derive $SegmentId :: [eq, cmp].
type $SegmentDirection :: Entered() | Exited().
note $SegmentDirection :: doc("Declared type segment-direction. Its specification facts are the typed value $spec_type_segment_direction of 26-types.nl.").
derive $SegmentDirection :: [eq, cmp].
type $SegmentReason :: Change() | PredicateChange() | Refresh() | Erasure().
note $SegmentReason :: doc("Declared type segment-reason. Its specification facts are the typed value $spec_type_segment_reason of 26-types.nl.").
derive $SegmentReason :: [eq, cmp].
type $SegmentMembershipEvent :: SegmentMembershipEvent(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), direction: adt(strata.types.SegmentDirection, []), reason: adt(strata.types.SegmentReason, []), version: u64, revision: adt(strata.types.StateRevision, []), hop: u64).
note $SegmentMembershipEvent :: doc("Declared type segment-membership-event. Its specification facts are the typed value $spec_type_segment_membership_event of 26-types.nl.").
derive $SegmentMembershipEvent :: [eq, cmp].
type $SegmentMember :: SegmentMember(person: adt(strata.types.PrincipalId, []), since: adt(strata.types.Timestamp, []), version: u64).
note $SegmentMember :: doc("Declared type segment-member. Its specification facts are the typed value $spec_type_segment_member of 26-types.nl.").
derive $SegmentMember :: [eq, cmp].
type $SegmentTestResult :: SegmentTestResult(member: bool, reads: array(str)).
note $SegmentTestResult :: doc("Declared type segment-test-result. Its specification facts are the typed value $spec_type_segment_test_result of 26-types.nl.").
derive $SegmentTestResult :: [eq, cmp].
type $SettingId :: SettingId(v: str).
note $SettingId :: doc("Declared type setting-id. Its specification facts are the typed value $spec_type_setting_id of 26-types.nl.").
derive $SettingId :: [eq, cmp].
type $SettingLevel :: Platform() | Tenant() | Team() | Person().
note $SettingLevel :: doc("Declared type setting-level. Its specification facts are the typed value $spec_type_setting_level of 26-types.nl.").
derive $SettingLevel :: [eq, cmp].
type $SettingSource :: Default() | Platform() | Tenant() | Team() | Person().
note $SettingSource :: doc("Declared type setting-source. Its specification facts are the typed value $spec_type_setting_source of 26-types.nl.").
derive $SettingSource :: [eq, cmp].
type $SettingType :: SettingType(v: str).
note $SettingType :: doc("Declared type setting-type. Its specification facts are the typed value $spec_type_setting_type of 26-types.nl.").
derive $SettingType :: [eq, cmp].
type $SettingDef :: SettingDef(id: adt(strata.types.SettingId, []), label: str, type: adt(strata.types.SettingType, []), default: adt(strata.types.Value, []), levels: set(adt(strata.types.SettingLevel, [])), locked_by: option(adt(strata.types.SettingLevel, [])), area: option(adt(strata.types.ProductId, [])), description: option(str), allowed: option(adt(strata.types.SettingAllowed, []))).
note $SettingDef :: doc("Declared type setting-def. Its specification facts are the typed value $spec_type_setting_def of 26-types.nl.").
derive $SettingDef :: [eq, cmp].
type $SettingAllowed :: Closed(values: array(adt(strata.types.Value, []))) | Range(min: i64, max: i64) | Reference(object: adt(strata.types.ObjectTypeId, [])).
note $SettingAllowed :: doc("Declared type setting-allowed. Its specification facts are the typed value $spec_type_setting_allowed of 26-types.nl.").
derive $SettingAllowed :: [eq, cmp].
type $SettingEntry :: SettingEntry(id: adt(strata.types.SettingId, []), label: str, description: option(str), area: option(adt(strata.types.ProductId, [])), type: adt(strata.types.SettingType, []), allowed: option(adt(strata.types.SettingAllowed, [])), value: adt(strata.types.Value, []), source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), locked: bool, writable_levels: array(adt(strata.types.SettingLevel, [])), tenant_revision: u64, person_revision: u64).
note $SettingEntry :: doc("Declared type setting-entry. Its specification facts are the typed value $spec_type_setting_entry of 26-types.nl.").
derive $SettingEntry :: [eq, cmp].
type $SettingResolution :: SettingResolution(setting: adt(strata.types.SettingId, []), value: adt(strata.types.Value, []), source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), platform_revision: u64, tenant_revision: u64).
note $SettingResolution :: doc("Declared type setting-resolution. Its specification facts are the typed value $spec_type_setting_resolution of 26-types.nl.").
derive $SettingResolution :: [eq, cmp].
type $AggregateId :: AggregateId(v: str).
note $AggregateId :: doc("Declared type aggregate-id. Its specification facts are the typed value $spec_type_aggregate_id of 26-types.nl.").
derive $AggregateId :: [eq, cmp].
type $AggregateKind :: Count() | Sum() | Average() | Minimum() | Maximum() | Top().
note $AggregateKind :: doc("Declared type aggregate-kind. Its specification facts are the typed value $spec_type_aggregate_kind of 26-types.nl.").
derive $AggregateKind :: [eq, cmp].
type $AggregateDef :: AggregateDef(id: adt(strata.types.AggregateId, []), kind: adt(strata.types.AggregateKind, []), field: option(adt(strata.types.FieldId, [])), group_by: option(adt(strata.types.FieldId, [])), group_by_second: option(adt(strata.types.FieldId, [])), n: option(u32), descending: bool, scan_bound: u32, bucket: option(adt(strata.types.TimeBucket, [])), maintained: option(adt(strata.types.SummaryDecl, []))).
note $AggregateDef :: doc("Declared type aggregate-def. Its specification facts are the typed value $spec_type_aggregate_def of 26-types.nl.").
derive $AggregateDef :: [eq, cmp].
type $AggregateGroup :: AggregateGroup(key: option(adt(strata.types.Value, [])), key_second: option(adt(strata.types.Value, [])), value: option(adt(strata.types.Value, [])), rows: array(adt(strata.types.ValueMap, []))).
note $AggregateGroup :: doc("Declared type aggregate-group. Its specification facts are the typed value $spec_type_aggregate_group of 26-types.nl.").
derive $AggregateGroup :: [eq, cmp].
type $AggregateResult :: AggregateResult(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), groups: array(adt(strata.types.AggregateGroup, [])), scanned: u32, depends_on: set(adt(strata.types.ObjectTypeId, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), maintained: option(bool)).
note $AggregateResult :: doc("Declared type aggregate-result. Its specification facts are the typed value $spec_type_aggregate_result of 26-types.nl.").
derive $AggregateResult :: [eq, cmp].
type $TimeBucketUnit :: Day() | Week() | Month().
note $TimeBucketUnit :: doc("Declared type time-bucket-unit. Its specification facts are the typed value $spec_type_time_bucket_unit of 26-types.nl.").
derive $TimeBucketUnit :: [eq, cmp].
type $TimeBucket :: TimeBucket(unit: adt(strata.types.TimeBucketUnit, []), offset_minutes: option(i64), week_start: option(u32)).
note $TimeBucket :: doc("Declared type time-bucket. Its specification facts are the typed value $spec_type_time_bucket of 26-types.nl.").
derive $TimeBucket :: [eq, cmp].
type $SummaryDecl :: SummaryDecl(audience: set(adt(strata.types.RoleId, [])), fan_out: option(u32)).
note $SummaryDecl :: doc("Declared type summary-decl. Its specification facts are the typed value $spec_type_summary_decl of 26-types.nl.").
derive $SummaryDecl :: [eq, cmp].
type $SummaryCount :: SummaryCount(value: adt(strata.types.Value, []), count: i64).
note $SummaryCount :: doc("Declared type summary-count. Its specification facts are the typed value $spec_type_summary_count of 26-types.nl.").
derive $SummaryCount :: [eq, cmp].
type $SummaryGroup :: SummaryGroup(key: array(adt(strata.types.Value, [])), count: i64, valued: i64, sum: str, values: array(adt(strata.types.SummaryCount, []))).
note $SummaryGroup :: doc("Declared type summary-group. Its specification facts are the typed value $spec_type_summary_group of 26-types.nl.").
derive $SummaryGroup :: [eq, cmp].
type $SummaryState :: SummaryState(version: adt(strata.types.SchemaVersion, []), ready: bool, groups: map(str, adt(strata.types.SummaryGroup, []))).
note $SummaryState :: doc("Declared type summary-state. Its specification facts are the typed value $spec_type_summary_state of 26-types.nl.").
derive $SummaryState :: [eq, cmp].
type $SummaryChange :: Groups(value: array(adt(strata.types.SummaryGroup, []))) | Reset(ready: bool) | Drop() | Replace(value: adt(strata.types.SummaryState, [])).
note $SummaryChange :: doc("Declared type summary-change. Its specification facts are the typed value $spec_type_summary_change of 26-types.nl.").
derive $SummaryChange :: [eq, cmp].
type $SummaryDelta :: SummaryDelta(summary: str, version: adt(strata.types.SchemaVersion, []), change: adt(strata.types.SummaryChange, [])).
note $SummaryDelta :: doc("Declared type summary-delta. Its specification facts are the typed value $spec_type_summary_delta of 26-types.nl.").
derive $SummaryDelta :: [eq, cmp].
type $PageCursor :: After(value: adt(strata.types.RecordId, [])) | Offset(value: u32) | At(value: adt(strata.types.IndexPosition, [])).
note $PageCursor :: doc("Declared type page-cursor. Its specification facts are the typed value $spec_type_page_cursor of 26-types.nl.").
derive $PageCursor :: [eq, cmp].
type $TenantSuspensionReason :: PaymentOverdue() | TrialEnded() | OwnerRequest() | Abuse() | LegalOrder() | SecurityIncident().
note $TenantSuspensionReason :: doc("Declared type tenant-suspension-reason. Its specification facts are the typed value $spec_type_tenant_suspension_reason of 26-types.nl.").
derive $TenantSuspensionReason :: [eq, cmp].
type $MessageCategoryId :: MessageCategoryId(v: str).
note $MessageCategoryId :: doc("Declared type message-category-id. Its specification facts are the typed value $spec_type_message_category_id of 26-types.nl.").
derive $MessageCategoryId :: [eq, cmp].
type $MessageCategoryPurpose :: Required() | Transactional() | Promotional().
note $MessageCategoryPurpose :: doc("Declared type message-category-purpose. Its specification facts are the typed value $spec_type_message_category_purpose of 26-types.nl.").
derive $MessageCategoryPurpose :: [eq, cmp].
type $AllowanceClass :: SignIn() | Transactional() | Bulk().
note $AllowanceClass :: doc("Declared type allowance-class. Its specification facts are the typed value $spec_type_allowance_class of 26-types.nl.").
derive $AllowanceClass :: [eq, cmp].
type $SendChannel :: Mail() | Inbox() | Both().
note $SendChannel :: doc("Declared type send-channel. Its specification facts are the typed value $spec_type_send_channel of 26-types.nl.").
derive $SendChannel :: [eq, cmp].
type $SendState :: Accepted() | Sending() | Complete().
note $SendState :: doc("Declared type send-state. Its specification facts are the typed value $spec_type_send_state of 26-types.nl.").
derive $SendState :: [eq, cmp].
type $NoticeState :: Unread() | Read().
note $NoticeState :: doc("Declared type notice-state. Its specification facts are the typed value $spec_type_notice_state of 26-types.nl.").
derive $NoticeState :: [eq, cmp].
type $NotificationChannel :: Mail() | Inbox().
note $NotificationChannel :: doc("Declared type notification-channel. Its specification facts are the typed value $spec_type_notification_channel of 26-types.nl.").
derive $NotificationChannel :: [eq, cmp].
type $NotificationMode :: On() | Off() | Digest().
note $NotificationMode :: doc("Declared type notification-mode. Its specification facts are the typed value $spec_type_notification_mode of 26-types.nl.").
derive $NotificationMode :: [eq, cmp].
type $DigestPeriod :: Daily() | Weekly().
note $DigestPeriod :: doc("Declared type digest-period. Its specification facts are the typed value $spec_type_digest_period of 26-types.nl.").
derive $DigestPeriod :: [eq, cmp].
type $EventFieldType :: String() | Number() | Bool() | Timestamp() | PrincipalId() | RecordId().
note $EventFieldType :: doc("Declared type event-field-type. Its specification facts are the typed value $spec_type_event_field_type of 26-types.nl.").
derive $EventFieldType :: [eq, cmp].
type $SendZone :: Recipient() | Tenant().
note $SendZone :: doc("Declared type send-zone. Its specification facts are the typed value $spec_type_send_zone of 26-types.nl.").
derive $SendZone :: [eq, cmp].
type $MailCountBy :: Reference() | Category() | Template().
note $MailCountBy :: doc("Declared type mail-count-by. Its specification facts are the typed value $spec_type_mail_count_by of 26-types.nl.").
derive $MailCountBy :: [eq, cmp].
type $SendId :: SendId(v: adt(strata.types.Uuid, [])).
note $SendId :: doc("Declared type send-id. Its specification facts are the typed value $spec_type_send_id of 26-types.nl.").
derive $SendId :: [eq, cmp].
type $SendReference :: SendReference(v: str).
note $SendReference :: doc("Declared type send-reference. Its specification facts are the typed value $spec_type_send_reference of 26-types.nl.").
derive $SendReference :: [eq, cmp].
type $InboxTopic :: InboxTopic(v: str).
note $InboxTopic :: doc("Declared type inbox-topic. Its specification facts are the typed value $spec_type_inbox_topic of 26-types.nl.").
derive $InboxTopic :: [eq, cmp].
type $EventKind :: EventKind(v: str).
note $EventKind :: doc("Declared type event-kind. Its specification facts are the typed value $spec_type_event_kind of 26-types.nl.").
derive $EventKind :: [eq, cmp].
type $TimeZone :: TimeZone(v: str).
note $TimeZone :: doc("Declared type time-zone. Its specification facts are the typed value $spec_type_time_zone of 26-types.nl.").
derive $TimeZone :: [eq, cmp].
type $LocalTime :: LocalTime(v: str).
note $LocalTime :: doc("Declared type local-time. Its specification facts are the typed value $spec_type_local_time of 26-types.nl.").
derive $LocalTime :: [eq, cmp].
type $SendTime :: SendTime(at: option(adt(strata.types.Timestamp, [])), local_time: option(adt(strata.types.LocalTime, [])), zone: option(adt(strata.types.SendZone, []))).
note $SendTime :: doc("Declared type send-time. Its specification facts are the typed value $spec_type_send_time of 26-types.nl.").
derive $SendTime :: [eq, cmp].
type $SendRecipient :: Principal(principal: adt(strata.types.PrincipalId, [])) | Address(address: adt(strata.types.EmailAddress, [])) | Segment(segment: adt(strata.types.SegmentId, [])).
note $SendRecipient :: doc("Declared type send-recipient. Its specification facts are the typed value $spec_type_send_recipient of 26-types.nl.").
derive $SendRecipient :: [eq, cmp].
type $SendMessageStep :: SendMessageStep(channel: adt(strata.types.SendChannel, []), template: adt(strata.types.TemplateId, []), recipient: adt(strata.types.SendRecipient, []), category: adt(strata.types.MessageCategoryId, []), allowance_class: option(adt(strata.types.AllowanceClass, [])), topic: option(adt(strata.types.InboxTopic, [])), values: option(adt(strata.types.ValueMap, [])), reference: option(adt(strata.types.SendReference, [])), deliver: option(adt(strata.types.SendTime, [])), idempotency_key: option(str)).
note $SendMessageStep :: doc("Declared type send-message-step. Its specification facts are the typed value $spec_type_send_message_step of 26-types.nl.").
derive $SendMessageStep :: [eq, cmp].
type $SendDigestStep :: SendDigestStep(category: adt(strata.types.MessageCategoryId, []), template: adt(strata.types.TemplateId, []), since: adt(strata.types.Timestamp, []), until: adt(strata.types.Timestamp, []), recipient: option(adt(strata.types.SendRecipient, [])), reference: option(adt(strata.types.SendReference, [])), idempotency_key: option(str)).
note $SendDigestStep :: doc("Declared type send-digest-step. Its specification facts are the typed value $spec_type_send_digest_step of 26-types.nl.").
derive $SendDigestStep :: [eq, cmp].
type $EmitEventStep :: EmitEventStep(kind: adt(strata.types.EventKind, []), payload: adt(strata.types.ValueMap, []), idempotency_key: option(str)).
note $EmitEventStep :: doc("Declared type emit-event-step. Its specification facts are the typed value $spec_type_emit_event_step of 26-types.nl.").
derive $EmitEventStep :: [eq, cmp].
type $EventFieldDef :: EventFieldDef(name: str, type: adt(strata.types.EventFieldType, []), personal: option(bool)).
note $EventFieldDef :: doc("Declared type event-field-def. Its specification facts are the typed value $spec_type_event_field_def of 26-types.nl.").
derive $EventFieldDef :: [eq, cmp].
type $MailCount :: MailCount(group: option(str), state: adt(strata.types.MessageState, []), count: u64).
note $MailCount :: doc("Declared type mail-count. Its specification facts are the typed value $spec_type_mail_count of 26-types.nl.").
derive $MailCount :: [eq, cmp].
type $SendProgress :: SendProgress(send: adt(strata.types.SendId, []), state: adt(strata.types.SendState, []), batches: u32).
note $SendProgress :: doc("Declared type send-progress. Its specification facts are the typed value $spec_type_send_progress of 26-types.nl.").
derive $SendProgress :: [eq, cmp].
type $ProductId :: ProductId(v: str).
note $ProductId :: doc("Declared type product-id. Its specification facts are the typed value $spec_type_product_id of 26-types.nl.").
derive $ProductId :: [eq, cmp].
type $PlatformCompat :: PlatformCompat(min: str, below: option(str)).
note $PlatformCompat :: doc("Declared type platform-compat. Its specification facts are the typed value $spec_type_platform_compat of 26-types.nl.").
derive $PlatformCompat :: [eq, cmp].
type $EntityKind :: Object() | Role() | Capability() | Policy() | Workflow() | Query() | View() | Segment() | Setting() | LedgerUnit() | LedgerPool() | LedgerLimit() | MailTemplate() | NoticeTemplate() | Token() | Trigger() | Automation() | Operation() | UiElement() | HoldRule() | Separation().
note $EntityKind :: doc("Declared type entity-kind. Its specification facts are the typed value $spec_type_entity_kind of 26-types.nl.").
derive $EntityKind :: [eq, cmp].
type $EntityRef :: EntityRef(kind: adt(strata.types.EntityKind, []), id: str).
note $EntityRef :: doc("Declared type entity-ref. Its specification facts are the typed value $spec_type_entity_ref of 26-types.nl.").
derive $EntityRef :: [eq, cmp].
type $InstalledProduct :: InstalledProduct(product: adt(strata.types.ProductId, []), version: str, platform: option(adt(strata.types.PlatformCompat, [])), owns: array(adt(strata.types.EntityRef, [])), schema_version: option(adt(strata.types.SchemaVersion, []))).
note $InstalledProduct :: doc("Declared type installed-product. Its specification facts are the typed value $spec_type_installed_product of 26-types.nl.").
derive $InstalledProduct :: [eq, cmp].
type $UiElement :: Screen(value: adt(strata.types.UiScreen, [])) | Form(value: adt(strata.types.UiForm, [])) | Action(value: adt(strata.types.UiAction, [])) | LiveBinding(value: adt(strata.types.UiLiveBinding, [])) | ErrorMessage(value: adt(strata.types.UiErrorMessage, [])) | Presentation(value: adt(strata.types.UiPresentation, [])).
note $UiElement :: doc("Declared type ui-element. Its specification facts are the typed value $spec_type_ui_element of 26-types.nl.").
derive $UiElement :: [eq, cmp].
type $UiScreen :: UiScreen(route: str, view: adt(strata.types.ViewId, []), title: str, kind: adt(strata.types.UiScreenKind, []), auth: adt(strata.types.UiAuth, []), query: array(str)).
note $UiScreen :: doc("Declared type ui-screen. Its specification facts are the typed value $spec_type_ui_screen of 26-types.nl.").
derive $UiScreen :: [eq, cmp].
type $UiScreenKind :: List() | Detail() | Editor() | Settings().
note $UiScreenKind :: doc("Declared type ui-screen-kind. Its specification facts are the typed value $spec_type_ui_screen_kind of 26-types.nl.").
derive $UiScreenKind :: [eq, cmp].
type $UiAuth :: Anyone() | Session().
note $UiAuth :: doc("Declared type ui-auth. Its specification facts are the typed value $spec_type_ui_auth of 26-types.nl.").
derive $UiAuth :: [eq, cmp].
type $UiForm :: UiForm(screen: str, operation: adt(strata.types.TenantOperationId, []), fields: array(adt(strata.types.UiField, [])), submit_label: str, on_success: adt(strata.types.UiOutcome, []), on_error: adt(strata.types.UiErrorDisplay, []), prefill: option(map(str, str))).
note $UiForm :: doc("Declared type ui-form. Its specification facts are the typed value $spec_type_ui_form of 26-types.nl.").
derive $UiForm :: [eq, cmp].
type $UiField :: UiField(name: str, input: str, label: str, control: adt(strata.types.UiControl, []), options: option(array(adt(strata.types.UiOption, []))), trim: option(bool)).
note $UiField :: doc("Declared type ui-field. Its specification facts are the typed value $spec_type_ui_field of 26-types.nl.").
derive $UiField :: [eq, cmp].
type $UiControl :: Text() | Textarea() | Password() | Checkbox() | Select() | Radio() | Date() | Number().
note $UiControl :: doc("Declared type ui-control. Its specification facts are the typed value $spec_type_ui_control of 26-types.nl.").
derive $UiControl :: [eq, cmp].
type $UiOption :: UiOption(value: str, label: str).
note $UiOption :: doc("Declared type ui-option. Its specification facts are the typed value $spec_type_ui_option of 26-types.nl.").
derive $UiOption :: [eq, cmp].
type $UiOutcome :: UiOutcome(toast: option(str), navigate: option(str)).
note $UiOutcome :: doc("Declared type ui-outcome. Its specification facts are the typed value $spec_type_ui_outcome of 26-types.nl.").
derive $UiOutcome :: [eq, cmp].
type $UiErrorDisplay :: Inline() | Toast().
note $UiErrorDisplay :: doc("Declared type ui-error-display. Its specification facts are the typed value $spec_type_ui_error_display of 26-types.nl.").
derive $UiErrorDisplay :: [eq, cmp].
type $UiWhenRefused :: Hide() | Disable().
note $UiWhenRefused :: doc("Declared type ui-when-refused. Its specification facts are the typed value $spec_type_ui_when_refused of 26-types.nl.").
derive $UiWhenRefused :: [eq, cmp].
type $UiAction :: UiAction(screen: str, label: str, operation: adt(strata.types.TenantOperationId, []), form: option(str), row: option(str), arguments: map(str, str), confirm: option(str), on_success: adt(strata.types.UiOutcome, []), on_error: adt(strata.types.UiErrorDisplay, []), when_refused: option(adt(strata.types.UiWhenRefused, []))).
note $UiAction :: doc("Declared type ui-action. Its specification facts are the typed value $spec_type_ui_action of 26-types.nl.").
derive $UiAction :: [eq, cmp].
type $UiLiveBinding :: UiLiveBinding(screen: str, event: adt(strata.types.UiLiveEvent, []), kinds: array(str), objects: bool).
note $UiLiveBinding :: doc("Declared type ui-live-binding. Its specification facts are the typed value $spec_type_ui_live_binding of 26-types.nl.").
derive $UiLiveBinding :: [eq, cmp].
type $UiLiveEvent :: Notice() | SessionEnded().
note $UiLiveEvent :: doc("Declared type ui-live-event. Its specification facts are the typed value $spec_type_ui_live_event of 26-types.nl.").
derive $UiLiveEvent :: [eq, cmp].
type $UiDisplayType :: Text() | RichText() | Datetime() | Date() | Duration() | Count() | Number() | Money() | Percent() | Boolean() | Status() | Choice() | Person() | Reference() | References() | Tags() | Language() | Media() | Url() | Email() | Code().
note $UiDisplayType :: doc("Declared type ui-display-type. Its specification facts are the typed value $spec_type_ui_display_type of 26-types.nl.").
derive $UiDisplayType :: [eq, cmp].
type $UiFieldDisplay :: UiFieldDisplay(display: adt(strata.types.UiDisplayType, []), props: option(map(str, str))).
note $UiFieldDisplay :: doc("Declared type ui-field-display. Its specification facts are the typed value $spec_type_ui_field_display of 26-types.nl.").
derive $UiFieldDisplay :: [eq, cmp].
type $UiPresentation :: UiPresentation(object: adt(strata.types.ObjectTypeId, []), title: option(adt(strata.types.FieldId, [])), fields: map(adt(strata.types.FieldId, []), adt(strata.types.UiFieldDisplay, []))).
note $UiPresentation :: doc("Declared type ui-presentation. Its specification facts are the typed value $spec_type_ui_presentation of 26-types.nl.").
derive $UiPresentation :: [eq, cmp].
type $UiErrorMessage :: UiErrorMessage(on: adt(strata.types.UiErrorOn, []), kinds: array(str), text: str, fallback: option(str), field: option(adt(strata.types.UiErrorField, [])), applies_to: array(str)).
note $UiErrorMessage :: doc("Declared type ui-error-message. Its specification facts are the typed value $spec_type_ui_error_message of 26-types.nl.").
derive $UiErrorMessage :: [eq, cmp].
type $UiErrorOn :: Check() | Error().
note $UiErrorOn :: doc("Declared type ui-error-on. Its specification facts are the typed value $spec_type_ui_error_on of 26-types.nl.").
derive $UiErrorOn :: [eq, cmp].
type $UiErrorField :: Name() | Prefix().
note $UiErrorField :: doc("Declared type ui-error-field. Its specification facts are the typed value $spec_type_ui_error_field of 26-types.nl.").
derive $UiErrorField :: [eq, cmp].
type $SegmentKey :: SegmentKey(v: str).
note $SegmentKey :: doc("Declared type segment-key. Its specification facts are the typed value $spec_type_segment_key of 26-types.nl.").
derive $SegmentKey :: [eq, cmp].
type $SegmentDecl :: SegmentDecl(name: str, subject_type: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expression, []), refresh_seconds: option(u32), principal_field: option(adt(strata.types.FieldId, [])), visible_to_members: option(bool)).
note $SegmentDecl :: doc("Declared type segment-decl. Its specification facts are the typed value $spec_type_segment_decl of 26-types.nl.").
derive $SegmentDecl :: [eq, cmp].
type $LedgerUnitDecl :: LedgerUnitDecl(unit: adt(strata.types.LedgerUnit, []), description: str, expiry: option(adt(strata.types.LedgerExpiry, [])), transfer: option(adt(strata.types.LedgerTransferLimits, []))).
note $LedgerUnitDecl :: doc("Declared type ledger-unit-decl. Its specification facts are the typed value $spec_type_ledger_unit_decl of 26-types.nl.").
derive $LedgerUnitDecl :: [eq, cmp].
type $LedgerTransferLimits :: LedgerTransferLimits(min: option(adt(strata.types.LedgerAmount, [])), max: option(adt(strata.types.LedgerAmount, []))).
note $LedgerTransferLimits :: doc("Declared type ledger-transfer-limits. Its specification facts are the typed value $spec_type_ledger_transfer_limits of 26-types.nl.").
derive $LedgerTransferLimits :: [eq, cmp].
type $LedgerPoolDecl :: LedgerPoolDecl(pool: adt(strata.types.LedgerPoolName, []), description: str, parent: option(adt(strata.types.LedgerPoolName, []))).
note $LedgerPoolDecl :: doc("Declared type ledger-pool-decl. Its specification facts are the typed value $spec_type_ledger_pool_decl of 26-types.nl.").
derive $LedgerPoolDecl :: [eq, cmp].
type $MailTemplateDecl :: MailTemplateDecl(template: adt(strata.types.TemplateId, []), subject: str, body: adt(strata.types.StructuredBlocks, [])).
note $MailTemplateDecl :: doc("Declared type mail-template-decl. Its specification facts are the typed value $spec_type_mail_template_decl of 26-types.nl.").
derive $MailTemplateDecl :: [eq, cmp].
type $NoticeTemplateDecl :: NoticeTemplateDecl(template: adt(strata.types.TemplateId, []), title: str, body: adt(strata.types.StructuredBlocks, [])).
note $NoticeTemplateDecl :: doc("Declared type notice-template-decl. Its specification facts are the typed value $spec_type_notice_template_decl of 26-types.nl.").
derive $NoticeTemplateDecl :: [eq, cmp].
type $TokenDecl :: TokenDecl(name: str, expression: adt(strata.types.Expression, []), fallback: str).
note $TokenDecl :: doc("Declared type token-decl. Its specification facts are the typed value $spec_type_token_decl of 26-types.nl.").
derive $TokenDecl :: [eq, cmp].
type $CapabilityDef :: CapabilityDef(id: adt(strata.types.CapabilityName, []), name: str, description: str).
note $CapabilityDef :: doc("Declared type capability-def. Its specification facts are the typed value $spec_type_capability_def of 26-types.nl.").
derive $CapabilityDef :: [eq, cmp].
type $BundleSections :: BundleSections(objects: option(map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, []))), roles: option(map(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, []))), role_permissions: option(map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))), capabilities: option(array(adt(strata.types.CapabilityDef, []))), policies: option(map(adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, []))), queries: option(map(adt(strata.types.QueryId, []), adt(strata.types.QueryDef, []))), views: option(map(adt(strata.types.ViewId, []), adt(strata.types.ViewDef, []))), workflows: option(map(adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, []))), segments: option(map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))), settings: option(array(adt(strata.types.SettingDef, []))), ledger_units: option(array(adt(strata.types.LedgerUnitDecl, []))), ledger_pools: option(array(adt(strata.types.LedgerPoolDecl, []))), ledger_limits: option(array(adt(strata.types.LedgerLimit, []))), mail_templates: option(array(adt(strata.types.MailTemplateDecl, []))), notice_templates: option(array(adt(strata.types.NoticeTemplateDecl, []))), tokens: option(array(adt(strata.types.TokenDecl, []))), triggers: option(array(adt(strata.types.TriggerDef, []))), automations: option(array(adt(strata.types.AutomationDef, []))), operations: option(array(adt(strata.types.TenantOperationDef, []))), holds: option(array(adt(strata.types.HoldRule, []))), event_kinds: option(array(adt(strata.types.EventKindDecl, []))), ui: option(map(str, adt(strata.types.UiElement, []))), separations: option(array(adt(strata.types.SeparationDef, [])))).
note $BundleSections :: doc("Declared type bundle-sections. Its specification facts are the typed value $spec_type_bundle_sections of 26-types.nl.").
derive $BundleSections :: [eq, cmp].
type $PersonalKind :: Name() | EmailAddress() | PhoneNumber() | PostalAddress() | Identifier() | DateOfBirth() | Location() | Financial() | SpecialCategory() | FreeText() | File() | Other().
note $PersonalKind :: doc("Declared type personal-kind. Its specification facts are the typed value $spec_type_personal_kind of 26-types.nl.").
derive $PersonalKind :: [eq, cmp].
type $DataSubject :: Creator() | Field(field: adt(strata.types.FieldId, [])).
note $DataSubject :: doc("Declared type data-subject. Its specification facts are the typed value $spec_type_data_subject of 26-types.nl.").
derive $DataSubject :: [eq, cmp].
type $PersonalDeclaration :: PersonalDeclaration(kind: adt(strata.types.PersonalKind, []), subject: adt(strata.types.DataSubject, []), searchable: bool).
note $PersonalDeclaration :: doc("Declared type personal-declaration. Its specification facts are the typed value $spec_type_personal_declaration of 26-types.nl.").
derive $PersonalDeclaration :: [eq, cmp].
type $RetentionStart :: Created() | LastChanged() | Field(field: adt(strata.types.FieldId, [])).
note $RetentionStart :: doc("Declared type retention-start. Its specification facts are the typed value $spec_type_retention_start of 26-types.nl.").
derive $RetentionStart :: [eq, cmp].
type $RetentionRule :: RetentionRule(days: u32, from: adt(strata.types.RetentionStart, [])).
note $RetentionRule :: doc("Declared type retention-rule. Its specification facts are the typed value $spec_type_retention_rule of 26-types.nl.").
derive $RetentionRule :: [eq, cmp].
type $RenditionDef :: RenditionDef(name: str, width: u32, height: u32, format: str).
note $RenditionDef :: doc("Declared type rendition-def. Its specification facts are the typed value $spec_type_rendition_def of 26-types.nl.").
derive $RenditionDef :: [eq, cmp].
type $LanguageTag :: LanguageTag(v: str).
note $LanguageTag :: doc("Declared type language-tag. Its specification facts are the typed value $spec_type_language_tag of 26-types.nl.").
derive $LanguageTag :: [eq, cmp].
type $PublicationDef :: PublicationDef(state_field: adt(strata.types.FieldId, []), draft: str, published: str, withdrawn: str, in_review: option(str), approved: option(str), time_field: option(adt(strata.types.FieldId, [])), review_workflow: option(adt(strata.types.WorkflowId, [])), review_run_field: option(adt(strata.types.FieldId, []))).
note $PublicationDef :: doc("Declared type publication-def. Its specification facts are the typed value $spec_type_publication_def of 26-types.nl.").
derive $PublicationDef :: [eq, cmp].
type $TenantCatalogue :: TenantCatalogue(products: option(map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))), capabilities: option(map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))), segments: option(map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))), settings: option(map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))), ledger_units: option(map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, []))), ledger_pools: option(map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, []))), ledger_limits: option(array(adt(strata.types.LedgerLimit, []))), mail_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))), notice_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))), tokens: option(map(str, adt(strata.types.TokenDecl, [])))).
note $TenantCatalogue :: doc("Declared type tenant-catalogue. Its specification facts are the typed value $spec_type_tenant_catalogue of 26-types.nl.").
derive $TenantCatalogue :: [eq, cmp].
type $TenantConfigChange :: DefineCapability(value: adt(strata.types.CapabilityDef, [])) | RemoveCapability(value: adt(strata.types.CapabilityName, [])) | DefineSegment(key: adt(strata.types.SegmentKey, []), segment: adt(strata.types.SegmentDecl, [])) | RemoveSegment(value: adt(strata.types.SegmentKey, [])) | DefineSetting(value: adt(strata.types.SettingDef, [])) | RemoveSetting(value: adt(strata.types.SettingId, [])) | DeclareLedgerUnit(value: adt(strata.types.LedgerUnitDecl, [])) | DeclareLedgerPool(value: adt(strata.types.LedgerPoolDecl, [])) | SetLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | DefineMailTemplate(value: adt(strata.types.MailTemplateDecl, [])) | RemoveMailTemplate(value: adt(strata.types.TemplateId, [])) | DefineNoticeTemplate(value: adt(strata.types.NoticeTemplateDecl, [])) | RemoveNoticeTemplate(value: adt(strata.types.TemplateId, [])) | DefineToken(value: adt(strata.types.TokenDecl, [])) | RemoveToken(value: str).
note $TenantConfigChange :: doc("Declared type tenant-config-change. Its specification facts are the typed value $spec_type_tenant_config_change of 26-types.nl.").
derive $TenantConfigChange :: [eq, cmp].
type $ProductChange :: Install(product: adt(strata.types.ProductId, []), version: str, platform: adt(strata.types.PlatformCompat, []), schema: array(adt(strata.types.SchemaChange, [])), config: array(adt(strata.types.TenantConfigChange, []))) | Upgrade(product: adt(strata.types.ProductId, []), from: str, to: str, platform: adt(strata.types.PlatformCompat, []), schema: array(adt(strata.types.SchemaChange, [])), config: array(adt(strata.types.TenantConfigChange, [])), removes: array(adt(strata.types.EntityRef, []))) | Remove(product: adt(strata.types.ProductId, []), delete_records: bool).
note $ProductChange :: doc("Declared type product-change. Its specification facts are the typed value $spec_type_product_change of 26-types.nl.").
derive $ProductChange :: [eq, cmp].
type $ConfigBound :: PlatformFixed() | Tightenable().
note $ConfigBound :: doc("Declared type config-bound. Its specification facts are the typed value $spec_type_config_bound of 26-types.nl.").
derive $ConfigBound :: [eq, cmp].
type $RegistrationMode :: Open() | Closed().
note $RegistrationMode :: doc("Declared type registration-mode. Its specification facts are the typed value $spec_type_registration_mode of 26-types.nl.").
derive $RegistrationMode :: [eq, cmp].
type $PasswordPolicy :: PasswordPolicy(min_length: option(u32), breached_list: option(bool)).
note $PasswordPolicy :: doc("Declared type password-policy. Its specification facts are the typed value $spec_type_password_policy of 26-types.nl.").
derive $PasswordPolicy :: [eq, cmp].
type $RealmSettings :: RealmSettings(lockout_failures: option(u32), lockout_seconds: option(u32), source_failures: option(u32), source_window_seconds: option(u32), realm_slowdown_failures: option(u32), session_idle_seconds: option(u32), session_absolute_seconds: option(u32), allowed_second_factors: option(array(adt(strata.types.CredentialKind, []))), second_factor_prompts_per_hour: option(u32), links_per_address_per_hour: option(u32), recovery_delay_seconds: option(u32), network_context_recheck: option(bool), password: option(adt(strata.types.PasswordPolicy, [])), registration: option(adt(strata.types.RegistrationMode, []))).
note $RealmSettings :: doc("Declared type realm-settings. Its specification facts are the typed value $spec_type_realm_settings of 26-types.nl.").
derive $RealmSettings :: [eq, cmp].
type $FileLimits :: FileLimits(max_bytes: option(u64), max_decompressed_bytes: option(u64), address_max_seconds: option(u32)).
note $FileLimits :: doc("Declared type file-limits. Its specification facts are the typed value $spec_type_file_limits of 26-types.nl.").
derive $FileLimits :: [eq, cmp].
type $TenantSettings :: TenantSettings(audit_retention_days: option(u32), outbound_allow_list: option(array(adt(strata.types.Domain, []))), webhook_max_body_bytes: option(u64), files: option(adt(strata.types.FileLimits, [])), default_language: option(adt(strata.types.LanguageTag, [])), fallback_languages: option(array(adt(strata.types.LanguageTag, []))), forbid_platform_access: option(bool), breach_notice_hours: option(u32), retention_default_days: option(u32)).
note $TenantSettings :: doc("Declared type tenant-settings. Its specification facts are the typed value $spec_type_tenant_settings of 26-types.nl.").
derive $TenantSettings :: [eq, cmp].
type $TenantOperationId :: TenantOperationId(v: str).
note $TenantOperationId :: doc("Declared type tenant-operation-id. Its specification facts are the typed value $spec_type_tenant_operation_id of 26-types.nl.").
derive $TenantOperationId :: [eq, cmp].
type $TenantOperationInput :: TenantOperationInput(name: str, ty: adt(strata.types.FieldType, []), required: bool, label: option(str)).
note $TenantOperationInput :: doc("Declared type tenant-operation-input. Its specification facts are the typed value $spec_type_tenant_operation_input of 26-types.nl.").
derive $TenantOperationInput :: [eq, cmp].
type $TenantOperationInvokers :: TenantOperationInvokers(signed_in: bool, roles: set(adt(strata.types.RoleId, []))).
note $TenantOperationInvokers :: doc("Declared type tenant-operation-invokers. Its specification facts are the typed value $spec_type_tenant_operation_invokers of 26-types.nl.").
derive $TenantOperationInvokers :: [eq, cmp].
type $TenantOperationSubject :: TenantOperationSubject(object: adt(strata.types.ObjectTypeId, []), input: str, self_action: option(adt(strata.types.FieldId, []))).
note $TenantOperationSubject :: doc("Declared type tenant-operation-subject. Its specification facts are the typed value $spec_type_tenant_operation_subject of 26-types.nl.").
derive $TenantOperationSubject :: [eq, cmp].
type $TenantOperationCondition :: TenantOperationCondition(id: str, expr: adt(strata.types.Expr, []), error: str, message: str).
note $TenantOperationCondition :: doc("Declared type tenant-operation-condition. Its specification facts are the typed value $spec_type_tenant_operation_condition of 26-types.nl.").
derive $TenantOperationCondition :: [eq, cmp].
type $TenantOperationLeg :: TenantOperationLeg(owner: adt(strata.types.TenantOperationPostingOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.Expr, [])), amount: adt(strata.types.Expr, [])).
note $TenantOperationLeg :: doc("Declared type tenant-operation-leg. Its specification facts are the typed value $spec_type_tenant_operation_leg of 26-types.nl.").
derive $TenantOperationLeg :: [eq, cmp].
type $TenantOperationPostingOwner :: Invoker() | Pool(pool: adt(strata.types.LedgerPoolName, [])) | Principal(principal: adt(strata.types.Expr, [])).
note $TenantOperationPostingOwner :: doc("Declared type tenant-operation-posting-owner. Its specification facts are the typed value $spec_type_tenant_operation_posting_owner of 26-types.nl.").
derive $TenantOperationPostingOwner :: [eq, cmp].
type $TenantOperationStep :: CreateRecord(id: str, object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | UpdateRecord(id: str, object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | DeleteRecord(id: str, object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, [])) | PostLedger(id: str, owner: adt(strata.types.TenantOperationPostingOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.Expr, [])), amount: adt(strata.types.Expr, []), reason: str, reference: option(adt(strata.types.Expr, []))) | ReverseLedger(id: str, posting: str, reference: adt(strata.types.Expr, []), reason: str) | PostLedgerTransaction(id: str, legs: array(adt(strata.types.TenantOperationLeg, [])), reason: str, reference: option(adt(strata.types.Expr, []))) | ReverseLedgerTransaction(id: str, transaction: str, reference: adt(strata.types.Expr, []), reason: str) | FindRecord(id: str, object: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expr, []), error: str) | Branch(id: str, test: adt(strata.types.BranchTest, []), matched: array(adt(strata.types.TenantOperationStep, [])), unmatched: array(adt(strata.types.TenantOperationStep, []))) | WriteSetting(id: str, setting: adt(strata.types.SettingId, []), level: adt(strata.types.OperationSettingLevel, []), value: adt(strata.types.Expr, [])).
note $TenantOperationStep :: doc("Declared type tenant-operation-step. Its specification facts are the typed value $spec_type_tenant_operation_step of 26-types.nl.").
derive $TenantOperationStep :: [eq, cmp].
type $BranchTest :: Found(binding: str) | Condition(expr: adt(strata.types.Expr, [])).
note $BranchTest :: doc("Declared type branch-test. Its specification facts are the typed value $spec_type_branch_test of 26-types.nl.").
derive $BranchTest :: [eq, cmp].
type $OperationSettingLevel :: Person() | Tenant().
note $OperationSettingLevel :: doc("Declared type operation-setting-level. Its specification facts are the typed value $spec_type_operation_setting_level of 26-types.nl.").
derive $OperationSettingLevel :: [eq, cmp].
type $TenantOperationDef :: TenantOperationDef(id: adt(strata.types.TenantOperationId, []), label: str, inputs: array(adt(strata.types.TenantOperationInput, [])), invokers: adt(strata.types.TenantOperationInvokers, []), subject: option(adt(strata.types.TenantOperationSubject, [])), conditions: array(adt(strata.types.TenantOperationCondition, [])), steps: array(adt(strata.types.TenantOperationStep, [])), agent_policy: option(adt(strata.types.AgentPolicy, []))).
note $TenantOperationDef :: doc("Declared type tenant-operation-def. Its specification facts are the typed value $spec_type_tenant_operation_def of 26-types.nl.").
derive $TenantOperationDef :: [eq, cmp].
type $TenantOperationInvocation :: TenantOperationInvocation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), dry_run: option(bool)).
note $TenantOperationInvocation :: doc("Declared type tenant-operation-invocation. Its specification facts are the typed value $spec_type_tenant_operation_invocation of 26-types.nl.").
derive $TenantOperationInvocation :: [eq, cmp].
type $TenantOperationResult :: TenantOperationResult(operation: adt(strata.types.TenantOperationId, []), replayed: bool, created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, [])), entries: array(adt(strata.types.LedgerEntry, [])), revision: adt(strata.types.StateRevision, [])).
note $TenantOperationResult :: doc("Declared type tenant-operation-result. Its specification facts are the typed value $spec_type_tenant_operation_result of 26-types.nl.").
derive $TenantOperationResult :: [eq, cmp].
type $UniqueDef :: UniqueDef(id: adt(strata.types.ConstraintId, []), fields: array(adt(strata.types.FieldId, [])), message: str).
note $UniqueDef :: doc("Declared type unique-def. Its specification facts are the typed value $spec_type_unique_def of 26-types.nl.").
derive $UniqueDef :: [eq, cmp].
type $LedgerScope :: LedgerScope(v: str).
note $LedgerScope :: doc("Declared type ledger-scope. Its specification facts are the typed value $spec_type_ledger_scope of 26-types.nl.").
derive $LedgerScope :: [eq, cmp].
type $LedgerExpiry :: LedgerExpiry(period: adt(strata.types.LedgerPeriod, []), periods: u32).
note $LedgerExpiry :: doc("Declared type ledger-expiry. Its specification facts are the typed value $spec_type_ledger_expiry of 26-types.nl.").
derive $LedgerExpiry :: [eq, cmp].
type $LedgerBucket :: LedgerBucket(period_start: adt(strata.types.Timestamp, []), remaining: u64).
note $LedgerBucket :: doc("Declared type ledger-bucket. Its specification facts are the typed value $spec_type_ledger_bucket of 26-types.nl.").
derive $LedgerBucket :: [eq, cmp].
type $LedgerOrder :: GreatestFirst() | LeastFirst().
note $LedgerOrder :: doc("Declared type ledger-order. Its specification facts are the typed value $spec_type_ledger_order of 26-types.nl.").
derive $LedgerOrder :: [eq, cmp].
type $LedgerAccountRank :: LedgerAccountRank(owner: adt(strata.types.LedgerOwner, []), scope: adt(strata.types.LedgerScope, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64).
note $LedgerAccountRank :: doc("Declared type ledger-account-rank. Its specification facts are the typed value $spec_type_ledger_account_rank of 26-types.nl.").
derive $LedgerAccountRank :: [eq, cmp].
type $LedgerDefinitions :: LedgerDefinitions(units: array(adt(strata.types.LedgerUnit, [])), pools: array(adt(strata.types.LedgerPoolName, [])), limits: array(adt(strata.types.LedgerLimit, []))).
note $LedgerDefinitions :: doc("Declared type ledger-definitions. Its specification facts are the typed value $spec_type_ledger_definitions of 26-types.nl.").
derive $LedgerDefinitions :: [eq, cmp].
type $LedgerDefinitionRef :: Unit(unit: adt(strata.types.LedgerUnit, [])) | Pool(pool: adt(strata.types.LedgerPoolName, [])) | Limit(unit: adt(strata.types.LedgerUnit, []), owner: option(adt(strata.types.LedgerOwner, [])), scope: option(adt(strata.types.LedgerScope, []))).
note $LedgerDefinitionRef :: doc("Declared type ledger-definition-ref. Its specification facts are the typed value $spec_type_ledger_definition_ref of 26-types.nl.").
derive $LedgerDefinitionRef :: [eq, cmp].
type $SegmentSummary :: SegmentSummary(segment: adt(strata.types.SegmentId, []), name: str, since: adt(strata.types.Timestamp, [])).
note $SegmentSummary :: doc("Declared type segment-summary. Its specification facts are the typed value $spec_type_segment_summary of 26-types.nl.").
derive $SegmentSummary :: [eq, cmp].
type $SegmentCount :: SegmentCount(segment: adt(strata.types.SegmentId, []), count: u64, examined: u32).
note $SegmentCount :: doc("Declared type segment-count. Its specification facts are the typed value $spec_type_segment_count of 26-types.nl.").
derive $SegmentCount :: [eq, cmp].
type $SegmentPreview :: SegmentPreview(matched: u32, examined: u32).
note $SegmentPreview :: doc("Declared type segment-preview. Its specification facts are the typed value $spec_type_segment_preview of 26-types.nl.").
derive $SegmentPreview :: [eq, cmp].
type $TriggerId :: TriggerId(v: str).
note $TriggerId :: doc("Declared type trigger-id. Its specification facts are the typed value $spec_type_trigger_id of 26-types.nl.").
derive $TriggerId :: [eq, cmp].
type $StepName :: StepName(v: str).
note $StepName :: doc("Declared type step-name. Its specification facts are the typed value $spec_type_step_name of 26-types.nl.").
derive $StepName :: [eq, cmp].
type $TriggerEvent :: RecordCreated(object: adt(strata.types.ObjectTypeId, [])) | RecordUpdated(object: adt(strata.types.ObjectTypeId, []), transition: option(str)) | RecordDeleted(object: adt(strata.types.ObjectTypeId, [])) | SegmentEntered(segment: adt(strata.types.SegmentId, [])) | SegmentExited(segment: adt(strata.types.SegmentId, [])) | LedgerPosted(unit: adt(strata.types.LedgerUnit, [])) | SettingChanged(setting: adt(strata.types.SettingId, [])) | ScheduleDue(schedule: adt(strata.types.ScheduleId, [])) | InboundWebhook(endpoint: str) | DeclaredEvent(kind: adt(strata.types.EventKind, [])).
note $TriggerEvent :: doc("Declared type trigger-event. Its specification facts are the typed value $spec_type_trigger_event of 26-types.nl.").
derive $TriggerEvent :: [eq, cmp].
type $TriggerDef :: TriggerDef(id: adt(strata.types.TriggerId, []), on: adt(strata.types.TriggerEvent, []), condition: option(adt(strata.types.Expr, [])), automation: adt(strata.types.WorkflowId, []), paused: option(bool), defined_by: option(adt(strata.types.PrincipalId, [])), defined_at: option(adt(strata.types.Timestamp, []))).
note $TriggerDef :: doc("Declared type trigger-def. Its specification facts are the typed value $spec_type_trigger_def of 26-types.nl.").
derive $TriggerDef :: [eq, cmp].
type $RunAs :: RunAs(roles: set(adt(strata.types.RoleId, []))).
note $RunAs :: doc("Declared type run-as. Its specification facts are the typed value $spec_type_run_as of 26-types.nl.").
derive $RunAs :: [eq, cmp].
type $StepRetry :: StepRetry(attempts: u32, first_delay: option(adt(strata.types.DurationMs, [])), max_delay: option(adt(strata.types.DurationMs, []))).
note $StepRetry :: doc("Declared type step-retry. Its specification facts are the typed value $spec_type_step_retry of 26-types.nl.").
derive $StepRetry :: [eq, cmp].
type $AutomationStep :: CreateRecord(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | UpdateRecord(object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, [])) | PostLedger(owner: adt(strata.types.Expr, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.Expr, []), reason: str) | SendMail(template: adt(strata.types.TemplateId, []), to: option(adt(strata.types.Expr, [])), address: option(adt(strata.types.Expr, [])), segment: option(adt(strata.types.SegmentId, [])), category: option(str)) | CreateNotice(template: adt(strata.types.TemplateId, []), to: option(adt(strata.types.Expr, [])), segment: option(adt(strata.types.SegmentId, [])), record: option(adt(strata.types.Expr, []))) | SendDigest(category: adt(strata.types.MessageCategoryId, []), template: adt(strata.types.TemplateId, []), since: adt(strata.types.Timestamp, []), until: adt(strata.types.Timestamp, []), recipient: option(adt(strata.types.SendRecipient, [])), reference: option(adt(strata.types.SendReference, [])), idempotency_key: option(str)) | CallWebhook(subscription: adt(strata.types.Identifier, []), body: map(str, adt(strata.types.Expr, []))) | WaitFor(duration: adt(strata.types.DurationMs, [])) | WaitUntil(at: adt(strata.types.Expr, [])) | Branch(condition: adt(strata.types.Expr, []), object: option(adt(strata.types.ObjectTypeId, [])), record: option(adt(strata.types.Expr, [])), then: adt(strata.types.StepName, []), else: adt(strata.types.StepName, [])) | FanOut(segment: adt(strata.types.SegmentId, []), batch: u32, each: adt(strata.types.StepName, [])) | RequestApproval(policy: adt(strata.types.PolicyId, []), timeout: adt(strata.types.DurationMs, []), approved: adt(strata.types.StepName, []), refused: adt(strata.types.StepName, [])) | End() | InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Expr, []))).
note $AutomationStep :: doc("Declared type automation-step. Its specification facts are the typed value $spec_type_automation_step of 26-types.nl.").
derive $AutomationStep :: [eq, cmp].
type $AutomationStepResult :: CreateRecord(record: adt(strata.types.RecordId, []), version: u64) | UpdateRecord(version: u64) | DeleteRecord() | PostLedger(entry_sequence: u64, balance: adt(strata.types.LedgerAmount, [])) | SendMail(message: adt(strata.types.Identifier, [])) | CreateNotice(item: adt(strata.types.Identifier, [])) | SendDigest(messages: u32) | CallWebhook(delivery: adt(strata.types.Identifier, []), status: u32) | WaitFor() | WaitUntil() | Branch(taken: adt(strata.types.StepName, [])) | FanOut(members: u64, batches: u32) | RequestApproval(approved: bool, by: option(adt(strata.types.PrincipalId, []))) | End() | InvokeOperation(created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, []))).
note $AutomationStepResult :: doc("Declared type automation-step-result. Its specification facts are the typed value $spec_type_automation_step_result of 26-types.nl.").
derive $AutomationStepResult :: [eq, cmp].
type $AutomationStepDef :: AutomationStepDef(action: adt(strata.types.AutomationStep, []), next: option(adt(strata.types.StepName, [])), retry: option(adt(strata.types.StepRetry, [])), timeout: option(adt(strata.types.DurationMs, [])), compensate: option(adt(strata.types.StepName, []))).
note $AutomationStepDef :: doc("Declared type automation-step-def. Its specification facts are the typed value $spec_type_automation_step_def of 26-types.nl.").
derive $AutomationStepDef :: [eq, cmp].
type $AutomationDef :: AutomationDef(id: adt(strata.types.WorkflowId, []), label: str, run_as: adt(strata.types.RunAs, []), run_key: option(adt(strata.types.Expr, [])), start: adt(strata.types.StepName, []), steps: map(adt(strata.types.StepName, []), adt(strata.types.AutomationStepDef, [])), defined_by: option(adt(strata.types.PrincipalId, [])), defined_at: option(adt(strata.types.Timestamp, [])), suspended_for: option(adt(strata.types.RoleId, [])), state: option(adt(strata.types.AutomationState, []))).
note $AutomationDef :: doc("Declared type automation-def. Its specification facts are the typed value $spec_type_automation_def of 26-types.nl.").
derive $AutomationDef :: [eq, cmp].
type $AutomationState :: Draft() | Active() | Suspended().
note $AutomationState :: doc("Declared type automation-state. Its specification facts are the typed value $spec_type_automation_state of 26-types.nl.").
derive $AutomationState :: [eq, cmp].
type $StepRunState :: Due() | Leased() | Waiting() | Completed() | Failed() | Compensated() | Cancelled().
note $StepRunState :: doc("Declared type step-run-state. Its specification facts are the typed value $spec_type_step_run_state of 26-types.nl.").
derive $StepRunState :: [eq, cmp].
type $AutomationExceptionKind :: Declined() | Held() | Parked() | DeadLettered().
note $AutomationExceptionKind :: doc("Declared type automation-exception-kind. Its specification facts are the typed value $spec_type_automation_exception_kind of 26-types.nl.").
derive $AutomationExceptionKind :: [eq, cmp].
type $AutomationExceptionReason :: HopLimit() | JobQuota() | RunAsSuspended() | AutomationInactive() | AutomationRemoved() | RunKeyRepeated() | ConditionFailed() | EventParked() | AttemptsExhausted() | DefinitionChanged().
note $AutomationExceptionReason :: doc("Declared type automation-exception-reason. Its specification facts are the typed value $spec_type_automation_exception_reason of 26-types.nl.").
derive $AutomationExceptionReason :: [eq, cmp].
type $ExceptionAction :: Release() | Drop().
note $ExceptionAction :: doc("Declared type exception-action. Its specification facts are the typed value $spec_type_exception_action of 26-types.nl.").
derive $ExceptionAction :: [eq, cmp].
type $AutomationRunSummary :: AutomationRunSummary(run: adt(strata.types.RunId, []), automation: adt(strata.types.WorkflowId, []), trigger: option(adt(strata.types.TriggerId, [])), state: adt(strata.types.RunState, []), step: option(adt(strata.types.StepName, [])), hop: u64, caused_by: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), error: option(str), started_by: option(adt(strata.types.PrincipalId, []))).
note $AutomationRunSummary :: doc("Declared type automation-run-summary. Its specification facts are the typed value $spec_type_automation_run_summary of 26-types.nl.").
derive $AutomationRunSummary :: [eq, cmp].
type $AutomationStepSummary :: AutomationStepSummary(sequence: u64, step: adt(strata.types.StepName, []), member: option(adt(strata.types.PrincipalId, [])), state: adt(strata.types.StepRunState, []), attempts: u32, result: option(adt(strata.types.AutomationStepResult, [])), errors: array(str), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), approval: option(adt(strata.types.AutomationApproval, []))).
note $AutomationStepSummary :: doc("Declared type automation-step-summary. Its specification facts are the typed value $spec_type_automation_step_summary of 26-types.nl.").
derive $AutomationStepSummary :: [eq, cmp].
type $AutomationExceptionSummary :: AutomationExceptionSummary(exception: adt(strata.types.Identifier, []), kind: adt(strata.types.AutomationExceptionKind, []), reason: adt(strata.types.AutomationExceptionReason, []), trigger: option(adt(strata.types.TriggerId, [])), automation: option(adt(strata.types.WorkflowId, [])), run: option(adt(strata.types.RunId, [])), step: option(adt(strata.types.StepName, [])), event_seq: option(u64), hop: option(u64), at: adt(strata.types.Timestamp, []), detail: str, settled: bool).
note $AutomationExceptionSummary :: doc("Declared type automation-exception-summary. Its specification facts are the typed value $spec_type_automation_exception_summary of 26-types.nl.").
derive $AutomationExceptionSummary :: [eq, cmp].
type $ArithOp :: Add() | Sub() | Mul().
note $ArithOp :: doc("Declared type arith-op. Its specification facts are the typed value $spec_type_arith_op of 26-types.nl.").
derive $ArithOp :: [eq, cmp].
type $DurationUnit :: Days() | Hours() | Minutes().
note $DurationUnit :: doc("Declared type duration-unit. Its specification facts are the typed value $spec_type_duration_unit of 26-types.nl.").
derive $DurationUnit :: [eq, cmp].
type $OperationScan :: OperationScan(problems: array(str), params: array(str)).
note $OperationScan :: doc("Declared type operation-scan. Its specification facts are the typed value $spec_type_operation_scan of 26-types.nl.").
derive $OperationScan :: [eq, cmp].
type $AggregateRequest :: AggregateRequest(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), params: map(str, adt(strata.types.Value, [])), filter: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))).
note $AggregateRequest :: doc("Declared type aggregate-request. Its specification facts are the typed value $spec_type_aggregate_request of 26-types.nl.").
derive $AggregateRequest :: [eq, cmp].
type $ErasedRecord :: ErasedRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), fields: array(adt(strata.types.FieldId, []))).
note $ErasedRecord :: doc("Declared type erased-record. Its specification facts are the typed value $spec_type_erased_record of 26-types.nl.").
derive $ErasedRecord :: [eq, cmp].
type $AutomationStart :: AutomationStart(trigger: adt(strata.types.TriggerId, []), automation: adt(strata.types.WorkflowId, []), event_seq: u64, hop: u32, caused_by: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), definition_version: adt(strata.types.SchemaVersion, []), run_key: option(str), params: map(str, adt(strata.types.Value, []))).
note $AutomationStart :: doc("Declared type automation-start. Its specification facts are the typed value $spec_type_automation_start of 26-types.nl.").
derive $AutomationStart :: [eq, cmp].
type $AutomationDecline :: AutomationDecline(trigger: adt(strata.types.TriggerId, []), automation: adt(strata.types.WorkflowId, []), event_seq: u64, hop: u32, reason: adt(strata.types.AutomationExceptionReason, []), detail: str).
note $AutomationDecline :: doc("Declared type automation-decline. Its specification facts are the typed value $spec_type_automation_decline of 26-types.nl.").
derive $AutomationDecline :: [eq, cmp].
type $SettingOverride :: SettingOverride(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str, value: adt(strata.types.Value, []), revision: u64, set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, [])).
note $SettingOverride :: doc("Declared type setting-override. Its specification facts are the typed value $spec_type_setting_override of 26-types.nl.").
derive $SettingOverride :: [eq, cmp].
type $SettingValues :: SettingValues(overrides: map(str, adt(strata.types.SettingOverride, [])), revisions: map(adt(strata.types.SettingId, []), u64)).
note $SettingValues :: doc("Declared type setting-values. Its specification facts are the typed value $spec_type_setting_values of 26-types.nl.").
derive $SettingValues :: [eq, cmp].
type $LedgerPeriodTotal :: LedgerPeriodTotal(period: adt(strata.types.LedgerPeriod, []), start: adt(strata.types.Timestamp, []), credits: u64).
note $LedgerPeriodTotal :: doc("Declared type ledger-period-total. Its specification facts are the typed value $spec_type_ledger_period_total of 26-types.nl.").
derive $LedgerPeriodTotal :: [eq, cmp].
type $LedgerAccount :: LedgerAccount(account: adt(strata.types.LedgerAccountId, []), owner: option(adt(strata.types.LedgerOwner, [])), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64, opened_at: adt(strata.types.Timestamp, []), periods: array(adt(strata.types.LedgerPeriodTotal, [])), buckets: option(array(adt(strata.types.LedgerBucket, []))), head_hash: option(str)).
note $LedgerAccount :: doc("Declared type ledger-account. Its specification facts are the typed value $spec_type_ledger_account of 26-types.nl.").
derive $LedgerAccount :: [eq, cmp].
type $LedgerState :: LedgerState(accounts: map(str, adt(strata.types.LedgerAccount, [])), entries: map(str, array(adt(strata.types.LedgerEntry, []))), limits: option(array(adt(strata.types.LedgerLimit, [])))).
note $LedgerState :: doc("Declared type ledger-state. Its specification facts are the typed value $spec_type_ledger_state of 26-types.nl.").
derive $LedgerState :: [eq, cmp].
type $LedgerLimitWalk :: LedgerLimitWalk(evidence: array(adt(strata.types.Check, [])), held: option(array(adt(strata.types.LedgerLimit, [])))).
note $LedgerLimitWalk :: doc("Declared type ledger-limit-walk. Its specification facts are the typed value $spec_type_ledger_limit_walk of 26-types.nl.").
derive $LedgerLimitWalk :: [eq, cmp].
type $LedgerDeclarations :: LedgerDeclarations(units: map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])), pools: map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])), limits: array(adt(strata.types.LedgerLimit, []))).
note $LedgerDeclarations :: doc("Declared type ledger-declarations. Its specification facts are the typed value $spec_type_ledger_declarations of 26-types.nl.").
derive $LedgerDeclarations :: [eq, cmp].
type $LedgerNeed :: Account(account: adt(strata.types.LedgerAccountId, [])) | EntryByKey(account: adt(strata.types.LedgerAccountId, []), key: str) | Entries(account: adt(strata.types.LedgerAccountId, []), after: option(u64), limit: u32) | Ranked(unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), order: adt(strata.types.LedgerOrder, []), offset: u32, limit: u32) | UnitUsed(unit: adt(strata.types.LedgerUnit, [])) | PoolUsed(pool: adt(strata.types.LedgerPoolName, [])) | Limit(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, [])) | Limits() | Expiring(unit: adt(strata.types.LedgerUnit, []), cutoff: i64, limit: u32).
note $LedgerNeed :: doc("Declared type ledger-need. Its specification facts are the typed value $spec_type_ledger_need of 26-types.nl.").
derive $LedgerNeed :: [eq, cmp].
type $LedgerDelta :: PutAccount(value: adt(strata.types.LedgerAccount, [])) | AppendEntry(value: adt(strata.types.LedgerEntry, [])) | PutLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLimit(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, [])).
note $LedgerDelta :: doc("Declared type ledger-delta. Its specification facts are the typed value $spec_type_ledger_delta of 26-types.nl.").
derive $LedgerDelta :: [eq, cmp].
type $IndexBound :: IndexBound(value: adt(strata.types.Value, []), inclusive: bool).
note $IndexBound :: doc("Declared type index-bound. Its specification facts are the typed value $spec_type_index_bound of 26-types.nl.").
derive $IndexBound :: [eq, cmp].
type $IndexPosition :: IndexPosition(value: adt(strata.types.Value, []), id: adt(strata.types.RecordId, [])).
note $IndexPosition :: doc("Declared type index-position. Its specification facts are the typed value $spec_type_index_position of 26-types.nl.").
derive $IndexPosition :: [eq, cmp].
type $ReferrerHit :: ReferrerHit(referrer: adt(strata.types.Referrer, []), record: adt(strata.types.Record, [])).
note $ReferrerHit :: doc("Declared type referrer-hit. Its specification facts are the typed value $spec_type_referrer_hit of 26-types.nl.").
derive $ReferrerHit :: [eq, cmp].
type $DeleteScan :: DeleteScan(draft: adt(strata.types.Draft, []), hits: array(adt(strata.types.ReferrerHit, []))).
note $DeleteScan :: doc("Declared type delete-scan. Its specification facts are the typed value $spec_type_delete_scan of 26-types.nl.").
derive $DeleteScan :: [eq, cmp].
type $SearchFound :: SearchFound(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), status: option(str), matched: array(adt(strata.types.FieldId, [])), fields: adt(strata.types.ValueMap, [])).
note $SearchFound :: doc("Declared type search-found. Its specification facts are the typed value $spec_type_search_found of 26-types.nl.").
derive $SearchFound :: [eq, cmp].
type $SearchPage :: SearchPage(hits: array(adt(strata.types.SearchFound, [])), next: option(str), examined: u32, revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, [])).
note $SearchPage :: doc("Declared type search-page. Its specification facts are the typed value $spec_type_search_page of 26-types.nl.").
derive $SearchPage :: [eq, cmp].
type $ScheduleSummary :: ScheduleSummary(schedule: adt(strata.types.ScheduleId, []), rule: adt(strata.types.Recurrence, []), paused: bool, next_due: adt(strata.types.Timestamp, [])).
note $ScheduleSummary :: doc("Declared type schedule-summary. Its specification facts are the typed value $spec_type_schedule_summary of 26-types.nl.").
derive $ScheduleSummary :: [eq, cmp].
type $AutomationApproval :: AutomationApproval(policy: adt(strata.types.PolicyId, []), roles: array(adt(strata.types.RoleId, [])), requested_at: adt(strata.types.Timestamp, []), deadline: adt(strata.types.Timestamp, []), started_by: option(adt(strata.types.PrincipalId, [])), decision: option(adt(strata.types.AutomationApprovalDecision, []))).
note $AutomationApproval :: doc("Declared type automation-approval. Its specification facts are the typed value $spec_type_automation_approval of 26-types.nl.").
derive $AutomationApproval :: [eq, cmp].
type $AutomationApprovalDecision :: AutomationApprovalDecision(approved: bool, by: option(adt(strata.types.PrincipalId, [])), comment: option(str), at: adt(strata.types.Timestamp, []), timed_out: bool).
note $AutomationApprovalDecision :: doc("Declared type automation-approval-decision. Its specification facts are the typed value $spec_type_automation_approval_decision of 26-types.nl.").
derive $AutomationApprovalDecision :: [eq, cmp].
type $TemplateValueType :: Str() | Int() | Bool() | Time().
note $TemplateValueType :: doc("Declared type template-value-type. Its specification facts are the typed value $spec_type_template_value_type of 26-types.nl.").
derive $TemplateValueType :: [eq, cmp].
type $TemplateInline :: Text(text: str) | Em(children: array(adt(strata.types.TemplateInline, []))) | Strong(children: array(adt(strata.types.TemplateInline, []))) | Code(text: str) | Link(href: str, children: array(adt(strata.types.TemplateInline, []))) | Token(name: str) | Value(name: str, value_type: adt(strata.types.TemplateValueType, [])).
note $TemplateInline :: doc("Declared type template-inline. Its specification facts are the typed value $spec_type_template_inline of 26-types.nl.").
derive $TemplateInline :: [eq, cmp].
type $TemplateBlock :: Heading(level: u8, inlines: array(adt(strata.types.TemplateInline, []))) | Paragraph(inlines: array(adt(strata.types.TemplateInline, []))) | Quote(blocks: array(adt(strata.types.TemplateBlock, []))) | List(ordered: bool, items: array(array(adt(strata.types.TemplateInline, [])))) | Code(lang: str, text: str) | Figure(src: str, alt: str, caption: str) | Rule().
note $TemplateBlock :: doc("Declared type template-block. Its specification facts are the typed value $spec_type_template_block of 26-types.nl.").
derive $TemplateBlock :: [eq, cmp].
type $RuleReach :: RuleReach(tenant: adt(strata.types.TenantState, []), coverage: adt(strata.types.Coverage, []), subject: adt(strata.types.Subject, [])).
note $RuleReach :: doc("Declared type rule-reach. Its specification facts are the typed value $spec_type_rule_reach of 26-types.nl.").
derive $RuleReach :: [eq, cmp].
type $TriggerScopes :: TriggerScopes(record: option(adt(strata.types.Record, [])), old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, []))).
note $TriggerScopes :: doc("Declared type trigger-scopes. Its specification facts are the typed value $spec_type_trigger_scopes of 26-types.nl.").
derive $TriggerScopes :: [eq, cmp].
type $LostAuthority :: LostAuthority(automation: adt(strata.types.WorkflowId, []), definer: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), detail: str).
note $LostAuthority :: doc("Declared type lost-authority. Its specification facts are the typed value $spec_type_lost_authority of 26-types.nl.").
derive $LostAuthority :: [eq, cmp].
type $TriggerSuspension :: TriggerSuspension(after: adt(strata.types.TenantState, []), result: adt(strata.types.TransitionResult, [])).
note $TriggerSuspension :: doc("Declared type trigger-suspension. Its specification facts are the typed value $spec_type_trigger_suspension of 26-types.nl.").
derive $TriggerSuspension :: [eq, cmp].
type $LeadEffects :: LeadEffects(lead: array(adt(strata.types.Effect, [])), rest: array(adt(strata.types.Effect, [])), open: bool).
note $LeadEffects :: doc("Declared type lead-effects. Its specification facts are the typed value $spec_type_lead_effects of 26-types.nl.").
derive $LeadEffects :: [eq, cmp].
type $SettingProblem :: SettingProblem(kind: adt(strata.types.ErrorKind, []), message: str).
note $SettingProblem :: doc("Declared type setting-problem. Its specification facts are the typed value $spec_type_setting_problem of 26-types.nl.").
derive $SettingProblem :: [eq, cmp].
type $SettingFound :: SettingFound(source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), value: adt(strata.types.Value, [])).
note $SettingFound :: doc("Declared type setting-found. Its specification facts are the typed value $spec_type_setting_found of 26-types.nl.").
derive $SettingFound :: [eq, cmp].
type $SettingEffectsAcc :: SettingEffectsAcc(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), revisions: map(adt(strata.types.SettingId, []), u64), types: map(adt(strata.types.SettingId, []), str), emptied: array(adt(strata.types.SettingId, [])), problem: option(str)).
note $SettingEffectsAcc :: doc("Declared type setting-effects-acc. Its specification facts are the typed value $spec_type_setting_effects_acc of 26-types.nl.").
derive $SettingEffectsAcc :: [eq, cmp].
type $SettingEffects :: SettingEffects(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, []))).
note $SettingEffects :: doc("Declared type setting-effects. Its specification facts are the typed value $spec_type_setting_effects of 26-types.nl.").
derive $SettingEffects :: [eq, cmp].
type $CapabilitySplit :: CapabilitySplit(namespace: str, name: str).
note $CapabilitySplit :: doc("Declared type capability-split. Its specification facts are the typed value $spec_type_capability_split of 26-types.nl.").
derive $CapabilitySplit :: [eq, cmp].
type $SplitScan :: SplitScan(before: str, after: str, held: str, seen: bool).
note $SplitScan :: doc("Declared type split-scan. Its specification facts are the typed value $spec_type_split_scan of 26-types.nl.").
derive $SplitScan :: [eq, cmp].
type $LedgerLimitsApplying :: LedgerLimitsApplying(floor: option(adt(strata.types.LedgerAmount, [])), cap: option(adt(strata.types.LedgerAmount, [])), period_cap: option(adt(strata.types.LedgerPeriodCap, []))).
note $LedgerLimitsApplying :: doc("Declared type ledger-limits-applying. Its specification facts are the typed value $spec_type_ledger_limits_applying of 26-types.nl.").
derive $LedgerLimitsApplying :: [eq, cmp].
type $LedgerPeriodCap :: LedgerPeriodCap(cap: u64, period: adt(strata.types.LedgerPeriod, [])).
note $LedgerPeriodCap :: doc("Declared type ledger-period-cap. Its specification facts are the typed value $spec_type_ledger_period_cap of 26-types.nl.").
derive $LedgerPeriodCap :: [eq, cmp].
type $CivilMonth :: CivilMonth(year: i64, month: i64).
note $CivilMonth :: doc("Declared type civil-month. Its specification facts are the typed value $spec_type_civil_month of 26-types.nl.").
derive $CivilMonth :: [eq, cmp].
type $EventKindDecl :: EventKindDecl(kind: adt(strata.types.EventKind, []), fields: array(adt(strata.types.EventFieldDef, [])), readers: array(adt(strata.types.RoleId, []))).
note $EventKindDecl :: doc("Declared type event-kind-decl. Its specification facts are the typed value $spec_type_event_kind_decl of 26-types.nl.").
derive $EventKindDecl :: [eq, cmp].
type $EditorFieldRule :: EditorFieldRule(id: str, label: str, type: str, type_name: str, required: bool, unique: bool, default: option(str), default_server_decides: bool, normalise: option(str)).
note $EditorFieldRule :: doc("Declared type editor-field-rule. Its specification facts are the typed value $spec_type_editor_field_rule of 26-types.nl.").
derive $EditorFieldRule :: [eq, cmp].
type $EditorLimits :: EditorLimits(string_bytes: u64, list_items: u64, unique_bytes: u64, record_bytes: u64).
note $EditorLimits :: doc("Declared type editor-limits. Its specification facts are the typed value $spec_type_editor_limits of 26-types.nl.").
derive $EditorLimits :: [eq, cmp].
type $EditorConstraint :: EditorConstraint(id: str, rule: str, message: str).
note $EditorConstraint :: doc("Declared type editor-constraint. Its specification facts are the typed value $spec_type_editor_constraint of 26-types.nl.").
derive $EditorConstraint :: [eq, cmp].
type $EditorTransition :: EditorTransition(name: str, from: str, to: str, guard: option(str), server_decides: bool, sets: array(str)).
note $EditorTransition :: doc("Declared type editor-transition. Its specification facts are the typed value $spec_type_editor_transition of 26-types.nl.").
derive $EditorTransition :: [eq, cmp].
type $EditorWorkflow :: EditorWorkflow(id: str, field: str, initial: str, state: option(str), transitions: array(adt(strata.types.EditorTransition, []))).
note $EditorWorkflow :: doc("Declared type editor-workflow. Its specification facts are the typed value $spec_type_editor_workflow of 26-types.nl.").
derive $EditorWorkflow :: [eq, cmp].
type $EditorRecordRules :: EditorRecordRules(object: str, fields: array(adt(strata.types.EditorFieldRule, [])), limits: adt(strata.types.EditorLimits, []), constraints: array(adt(strata.types.EditorConstraint, [])), workflows: array(adt(strata.types.EditorWorkflow, []))).
note $EditorRecordRules :: doc("Declared type editor-record-rules. Its specification facts are the typed value $spec_type_editor_record_rules of 26-types.nl.").
derive $EditorRecordRules :: [eq, cmp].
type $OrgExampleMembership :: OrgExampleMembership(principal: adt(strata.types.PrincipalId, []), team: str).
note $OrgExampleMembership :: doc("Declared type org-example-membership. Its specification facts are the typed value $spec_type_org_example_membership of 26-types.nl.").
derive $OrgExampleMembership :: [eq, cmp].
type $OrgExampleGroupGrant :: OrgExampleGroupGrant(principal: adt(strata.types.PrincipalId, []), group: str).
note $OrgExampleGroupGrant :: doc("Declared type org-example-group-grant. Its specification facts are the typed value $spec_type_org_example_group_grant of 26-types.nl.").
derive $OrgExampleGroupGrant :: [eq, cmp].
type $OrgExampleConflict :: OrgExampleConflict(id: str, roles: array(adt(strata.types.RoleId, []))).
note $OrgExampleConflict :: doc("Declared type org-example-conflict. Its specification facts are the typed value $spec_type_org_example_conflict of 26-types.nl.").
derive $OrgExampleConflict :: [eq, cmp].
type $OrgExample :: OrgExample(roles: map(adt(strata.types.RoleId, []), set(adt(strata.types.RoleId, []))), teams: map(str, set(adt(strata.types.RoleId, []))), memberships: array(adt(strata.types.OrgExampleMembership, [])), groupMappings: map(str, set(adt(strata.types.RoleId, []))), groupGrants: array(adt(strata.types.OrgExampleGroupGrant, [])), members: map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), conflicts: array(adt(strata.types.OrgExampleConflict, []))).
note $OrgExample :: doc("Declared type org-example. Its specification facts are the typed value $spec_type_org_example of 26-types.nl.").
derive $OrgExample :: [eq, cmp].
type $AncestryExampleNode :: AncestryExampleNode(id: adt(strata.types.RecordId, []), parent: option(adt(strata.types.RecordId, []))).
note $AncestryExampleNode :: doc("Declared type ancestry-example-node. Its specification facts are the typed value $spec_type_ancestry_example_node of 26-types.nl.").
derive $AncestryExampleNode :: [eq, cmp].
type $AncestryExampleManager :: AncestryExampleManager(id: str, root: adt(strata.types.RecordId, [])).
note $AncestryExampleManager :: doc("Declared type ancestry-example-manager. Its specification facts are the typed value $spec_type_ancestry_example_manager of 26-types.nl.").
derive $AncestryExampleManager :: [eq, cmp].
type $AncestryExample :: AncestryExample(records: array(adt(strata.types.AncestryExampleNode, [])), managers: array(adt(strata.types.AncestryExampleManager, []))).
note $AncestryExample :: doc("Declared type ancestry-example. Its specification facts are the typed value $spec_type_ancestry_example of 26-types.nl.").
derive $AncestryExample :: [eq, cmp].
type $StorageBackend :: Sqlite() | Postgresql().
note $StorageBackend :: doc("Declared type storage-backend. Its specification facts are the typed value $spec_type_storage_backend of 26-types.nl.").
derive $StorageBackend :: [eq, cmp].
type $CellState :: Open() | Draining() | Closed().
note $CellState :: doc("Declared type cell-state. Its specification facts are the typed value $spec_type_cell_state of 26-types.nl.").
derive $CellState :: [eq, cmp].
type $ExportProfile :: Owner() | Transfer().
note $ExportProfile :: doc("Declared type export-profile. Its specification facts are the typed value $spec_type_export_profile of 26-types.nl.").
derive $ExportProfile :: [eq, cmp].
type $DomainBindingState :: Requested() | AwaitingApproval() | ProofPending() | ProofFailed() | Verified() | CaaBlocked() | Issuing() | IssueBackoff() | Activating() | Active() | Renewing() | Expired() | Removing() | Removed().
note $DomainBindingState :: doc("Declared type domain-binding-state. Its specification facts are the typed value $spec_type_domain_binding_state of 26-types.nl.").
derive $DomainBindingState :: [eq, cmp].
type $DomainProofMethod :: Txt() | Cname().
note $DomainProofMethod :: doc("Declared type domain-proof-method. Its specification facts are the typed value $spec_type_domain_proof_method of 26-types.nl.").
derive $DomainProofMethod :: [eq, cmp].
type $SigninMode :: TenantHost() | PlatformDomain().
note $SigninMode :: doc("Declared type signin-mode. Its specification facts are the typed value $spec_type_signin_mode of 26-types.nl.").
derive $SigninMode :: [eq, cmp].
type $Shape :: Bool() | Int() | Str() | Time() | Ref() | List() | Any().
note $Shape :: doc("Declared type shape. Its specification facts are the typed value $spec_type_shape of 26-types.nl.").
derive $Shape :: [eq].
type $EvalError :: EvalError(v: str).
note $EvalError :: doc("Declared type eval-error. Its specification facts are the typed value $spec_type_eval_error of 26-types.nl.").
derive $EvalError :: [eq].
