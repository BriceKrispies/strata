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
note $TenantId :: doc("type tenant-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: tenant-id; description: Lower-case name, [a-z][a-z0-9_]*, at most 64 bytes (kernel TenantId).").
derive $TenantId :: [eq, cmp].
type $PrincipalId :: PrincipalId(v: str).
note $PrincipalId :: doc("type principal-id; kind id; constraints pattern=^[A-Za-z0-9_:.-]+$ maxLength=96; name: principal-id; description: Assigned by the shell, opaque to the kernel (kernel PrincipalId).").
derive $PrincipalId :: [eq, cmp].
type $SessionId :: SessionId(v: str).
note $SessionId :: doc("type session-id; kind id; constraints pattern=^[A-Za-z0-9_:.-]+$ maxLength=96; name: session-id; description: The public identifier of a session, never the secret token (kernel SessionId).").
derive $SessionId :: [eq, cmp].
type $ObjectTypeId :: ObjectTypeId(v: str).
note $ObjectTypeId :: doc("type object-type-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: object-type-id; description: An object type within a tenant (kernel ObjectTypeId).").
derive $ObjectTypeId :: [eq, cmp].
type $WorkflowId :: WorkflowId(v: str).
note $WorkflowId :: doc("type workflow-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: workflow-id; description: A workflow of a tenant (kernel WorkflowId).").
derive $WorkflowId :: [eq, cmp].
type $RecordId :: RecordId(v: u64).
note $RecordId :: doc("type record-id; kind id; name: record-id; description: Allocated from the tenant counter (kernel RecordId).").
derive $RecordId :: [eq, cmp].
type $PlacementId :: PlacementId(v: adt(strata.types.Uuid, [])).
note $PlacementId :: doc("type placement-id; kind id; name: placement-id").
derive $PlacementId :: [eq, cmp].
type $CredentialId :: CredentialId(v: adt(strata.types.Uuid, [])).
note $CredentialId :: doc("type credential-id; kind id; name: credential-id").
derive $CredentialId :: [eq, cmp].
type $LinkId :: LinkId(v: adt(strata.types.Uuid, [])).
note $LinkId :: doc("type link-id; kind id; name: link-id").
derive $LinkId :: [eq, cmp].
type $ProviderId :: ProviderId(v: adt(strata.types.Uuid, [])).
note $ProviderId :: doc("type provider-id; kind id; name: provider-id").
derive $ProviderId :: [eq, cmp].
type $ChallengeId :: ChallengeId(v: adt(strata.types.Uuid, [])).
note $ChallengeId :: doc("type challenge-id; kind id; name: challenge-id").
derive $ChallengeId :: [eq, cmp].
type $GrantId :: GrantId(v: adt(strata.types.Uuid, [])).
note $GrantId :: doc("type grant-id; kind id; name: grant-id").
derive $GrantId :: [eq, cmp].
type $JobId :: JobId(v: adt(strata.types.Uuid, [])).
note $JobId :: doc("type job-id; kind id; name: job-id").
derive $JobId :: [eq, cmp].
type $ScheduleId :: ScheduleId(v: adt(strata.types.Uuid, [])).
note $ScheduleId :: doc("type schedule-id; kind id; name: schedule-id").
derive $ScheduleId :: [eq, cmp].
type $RunId :: RunId(v: adt(strata.types.Uuid, [])).
note $RunId :: doc("type run-id; kind id; name: run-id").
derive $RunId :: [eq, cmp].
type $ProposalId :: ProposalId(v: adt(strata.types.Uuid, [])).
note $ProposalId :: doc("type proposal-id; kind id; name: proposal-id").
derive $ProposalId :: [eq, cmp].
type $SubmissionId :: SubmissionId(v: adt(strata.types.Uuid, [])).
note $SubmissionId :: doc("type submission-id; kind id; name: submission-id").
derive $SubmissionId :: [eq, cmp].
type $ConversationId :: ConversationId(v: adt(strata.types.Uuid, [])).
note $ConversationId :: doc("type conversation-id; kind id; name: conversation-id").
derive $ConversationId :: [eq, cmp].
type $TurnId :: TurnId(v: adt(strata.types.Uuid, [])).
note $TurnId :: doc("type turn-id; kind id; name: turn-id").
derive $TurnId :: [eq, cmp].
type $PendingId :: PendingId(v: adt(strata.types.Uuid, [])).
note $PendingId :: doc("type pending-id; kind id; name: pending-id").
derive $PendingId :: [eq, cmp].
type $ConsentId :: ConsentId(v: adt(strata.types.Uuid, [])).
note $ConsentId :: doc("type consent-id; kind id; name: consent-id").
derive $ConsentId :: [eq, cmp].
type $VisitorId :: VisitorId(v: adt(strata.types.Uuid, [])).
note $VisitorId :: doc("type visitor-id; kind id; name: visitor-id").
derive $VisitorId :: [eq, cmp].
type $LogId :: LogId(v: adt(strata.types.Uuid, [])).
note $LogId :: doc("type log-id; kind id; name: log-id").
derive $LogId :: [eq, cmp].
type $RequestId :: RequestId(v: adt(strata.types.Uuid, [])).
note $RequestId :: doc("type request-id; kind id; name: request-id").
derive $RequestId :: [eq, cmp].
type $KeyId :: KeyId(v: adt(strata.types.Uuid, [])).
note $KeyId :: doc("type key-id; kind id; name: key-id").
derive $KeyId :: [eq, cmp].
type $SubprocessorId :: SubprocessorId(v: adt(strata.types.Uuid, [])).
note $SubprocessorId :: doc("type subprocessor-id; kind id; name: subprocessor-id").
derive $SubprocessorId :: [eq, cmp].
type $HoldId :: HoldId(v: adt(strata.types.Uuid, [])).
note $HoldId :: doc("type hold-id; kind id; name: hold-id").
derive $HoldId :: [eq, cmp].
type $MessageId :: MessageId(v: adt(strata.types.Uuid, [])).
note $MessageId :: doc("type message-id; kind id; name: message-id").
derive $MessageId :: [eq, cmp].
type $ReleaseId :: ReleaseId(v: adt(strata.types.Uuid, [])).
note $ReleaseId :: doc("type release-id; kind id; name: release-id").
derive $ReleaseId :: [eq, cmp].
type $MoveId :: MoveId(v: adt(strata.types.Uuid, [])).
note $MoveId :: doc("type move-id; kind id; name: move-id").
derive $MoveId :: [eq, cmp].
type $CorrelationId :: CorrelationId(v: adt(strata.types.Uuid, [])).
note $CorrelationId :: doc("type correlation-id; kind id; name: correlation-id").
derive $CorrelationId :: [eq, cmp].
type $Identifier :: Identifier(v: adt(strata.types.Uuid, [])).
note $Identifier :: doc("type identifier; kind id; name: identifier").
derive $Identifier :: [eq, cmp].
type $ClusterId :: ClusterId(v: str).
note $ClusterId :: doc("type cluster-id; kind id; name: cluster-id").
derive $ClusterId :: [eq, cmp].
type $CellId :: CellId(v: str).
note $CellId :: doc("type cell-id; kind id; name: cell-id").
derive $CellId :: [eq, cmp].
type $RegionId :: RegionId(v: str).
note $RegionId :: doc("type region-id; kind id; name: region-id").
derive $RegionId :: [eq, cmp].
type $DatabaseId :: DatabaseId(v: str).
note $DatabaseId :: doc("type database-id; kind id; name: database-id").
derive $DatabaseId :: [eq, cmp].
type $PlanId :: PlanId(v: str).
note $PlanId :: doc("type plan-id; kind id; name: plan-id").
derive $PlanId :: [eq, cmp].
type $FormId :: FormId(v: str).
note $FormId :: doc("type form-id; kind id; name: form-id").
derive $FormId :: [eq, cmp].
type $TemplateId :: TemplateId(v: str).
note $TemplateId :: doc("type template-id; kind id; name: template-id").
derive $TemplateId :: [eq, cmp].
type $EnvironmentId :: EnvironmentId(v: str).
note $EnvironmentId :: doc("type environment-id; kind id; name: environment-id").
derive $EnvironmentId :: [eq, cmp].
type $ColourId :: ColourId(v: str).
note $ColourId :: doc("type colour-id; kind id; name: colour-id").
derive $ColourId :: [eq, cmp].
type $MigrationId :: MigrationId(v: str).
note $MigrationId :: doc("type migration-id; kind id; name: migration-id").
derive $MigrationId :: [eq, cmp].
type $Host :: Host(v: str).
note $Host :: doc("type host; kind scalar; name: host").
derive $Host :: [eq, cmp].
type $DisplayName :: DisplayName(v: str).
note $DisplayName :: doc("type display-name; kind scalar; name: display-name").
derive $DisplayName :: [eq, cmp].
type $EmailAddress :: EmailAddress(v: str).
note $EmailAddress :: doc("type email-address; kind scalar; name: email-address").
derive $EmailAddress :: [eq, cmp].
type $Hash :: Hash(v: str).
note $Hash :: doc("type hash; kind scalar; name: hash; description: A hash in text form, as the storage layer holds token hashes.").
derive $Hash :: [eq, cmp].
type $ExternalSubject :: ExternalSubject(v: str).
note $ExternalSubject :: doc("type external-subject; kind scalar; name: external-subject").
derive $ExternalSubject :: [eq, cmp].
type $Url :: Url(v: str).
note $Url :: doc("type url; kind scalar; name: url").
derive $Url :: [eq, cmp].
type $Domain :: Domain(v: str).
note $Domain :: doc("type domain; kind scalar; name: domain").
derive $Domain :: [eq, cmp].
type $IpAddress :: IpAddress(v: str).
note $IpAddress :: doc("type ip-address; kind scalar; name: ip-address").
derive $IpAddress :: [eq, cmp].
type $AddressText :: AddressText(v: str).
note $AddressText :: doc("type address-text; kind scalar; name: address-text").
derive $AddressText :: [eq, cmp].
type $Text :: Text(v: str).
note $Text :: doc("type text; kind scalar; name: text; description: Free text.").
derive $Text :: [eq, cmp].
type $Reference :: Reference(v: str).
note $Reference :: doc("type reference; kind scalar; name: reference; description: A reference to a record or a copy, in text form.").
derive $Reference :: [eq, cmp].
type $WrappedSecret :: WrappedSecret(v: bytes).
note $WrappedSecret :: doc("type wrapped-secret; kind scalar; name: wrapped-secret; description: A secret wrapped by the key service.").
type $Secret :: Secret(v: bytes).
note $Secret :: doc("type secret; kind scalar; name: secret; description: A sealed secret.").
type $Expression :: Expression(v: str).
note $Expression :: doc("type expression; kind scalar; name: expression").
derive $Expression :: [eq, cmp].
type $ValueMap :: ValueMap(v: str).
note $ValueMap :: doc("type value-map; kind scalar; name: value-map; description: A map of field values as JSON text.").
derive $ValueMap :: [eq, cmp].
type $ChangeSetText :: ChangeSetText(v: str).
note $ChangeSetText :: doc("type change-set-text; kind scalar; name: change-set; description: A set of changes as JSON text.").
derive $ChangeSetText :: [eq, cmp].
type $StructuredBlocks :: StructuredBlocks(v: str).
note $StructuredBlocks :: doc("type structured-blocks; kind scalar; name: structured-blocks; description: Structured content blocks as JSON text: a list of template-block (D-7900), the blocks that constrained Markdown parses into, with the inline nodes token and value in a template.").
derive $StructuredBlocks :: [eq, cmp].
type $Recurrence :: Recurrence(v: str).
note $Recurrence :: doc("type recurrence; kind scalar; name: recurrence; description: A recurrence rule: the RRULE value of RFC 5545 section 3.3.10 in the subset of SCH-1574, with the added part TZID.").
derive $Recurrence :: [eq, cmp].
type $WorkflowState :: WorkflowState(v: str).
note $WorkflowState :: doc("type workflow-state; kind scalar; name: workflow-state; description: The state a tenant workflow gives a record; tenant-defined.").
derive $WorkflowState :: [eq, cmp].
type $TenantLifecycle :: Provisioning() | Active() | Suspended() | Moving() | Restoring() | Deleting().
note $TenantLifecycle :: doc("type tenant-lifecycle; kind enum; values provisioning,active,suspended,moving,restoring,deleting; name: tenant-state").
derive $TenantLifecycle :: [eq, cmp].
type $PrincipalState :: Active() | Suspended() | Erased().
note $PrincipalState :: doc("type principal-state; kind enum; values active,suspended,erased; name: principal-state").
derive $PrincipalState :: [eq, cmp].
type $CertificateState :: Pending() | Valid() | Renewing() | Expired() | Failed().
note $CertificateState :: doc("type certificate-state; kind enum; values pending,valid,renewing,expired,failed; name: certificate-state").
derive $CertificateState :: [eq, cmp].
type $DomainState :: Pending() | Proved().
note $DomainState :: doc("type domain-state; kind enum; values pending,proved; name: domain-state").
derive $DomainState :: [eq, cmp].
type $JobState :: Waiting() | Leased() | Completed() | Failed() | Cancelled() | Unscheduled().
note $JobState :: doc("type job-state; kind enum; values waiting,leased,completed,failed,cancelled,unscheduled; name: job-state").
derive $JobState :: [eq, cmp].
type $RunState :: Running() | Completed() | Failed() | Cancelled() | Compensating() | AwaitingApproval() | Waiting() | Suspended().
note $RunState :: doc("type run-state; kind enum; values running,completed,failed,cancelled,compensating,awaiting-approval,waiting,suspended; name: run-state").
derive $RunState :: [eq, cmp].
type $ProposalState :: Projecting() | AwaitingApproval() | Cleared() | Rejected() | Applied().
note $ProposalState :: doc("type proposal-state; kind enum; values projecting,awaiting-approval,cleared,rejected,applied; name: proposal-state").
derive $ProposalState :: [eq, cmp].
type $MessageState :: Queued() | Submitted() | Sent() | Failed() | Discarded() | Held() | Suppressed() | Delivered() | Bounced() | Complained().
note $MessageState :: doc("type message-state; kind enum; values queued,submitted,sent,failed,discarded,held,suppressed,delivered,bounced,complained; name: message-state; description: The state of a message. queued, submitted, sent, failed and discarded as before; held when the allowance or the complaint breaker holds it (EML-1563, EML-1564), suppressed when the suppression list stopped it (EML-018), and delivered, bounced and complained when a delivery report said so (EML-1567).").
derive $MessageState :: [eq, cmp].
type $ReleaseState :: Candidate() | Staged() | Live() | RolledBack().
note $ReleaseState :: doc("type release-state; kind enum; values candidate,staged,live,rolled-back; name: release-state").
derive $ReleaseState :: [eq, cmp].
type $MigrationState :: NotStarted() | Running() | Stopped() | Complete().
note $MigrationState :: doc("type migration-state; kind enum; values not-started,running,stopped,complete; name: migration-state").
derive $MigrationState :: [eq, cmp].
type $MoveState :: SourceServes() | Copying() | Frozen() | Verified() | TargetServes().
note $MoveState :: doc("type move-state; kind enum; values source-serves,copying,frozen,verified,target-serves; name: move-state").
derive $MoveState :: [eq, cmp].
type $PrincipalKind :: Person() | Service() | Agent().
note $PrincipalKind :: doc("type principal-kind; kind enum; values person,service,agent; name: principal-kind").
derive $PrincipalKind :: [eq, cmp].
type $CredentialKind :: Password() | Passkey() | Totp().
note $CredentialKind :: doc("type credential-kind; kind enum; values password,passkey,totp; name: credential-kind").
derive $CredentialKind :: [eq, cmp].
type $ProviderProtocol :: Oidc() | Saml().
note $ProviderProtocol :: doc("type provider-protocol; kind enum; values oidc,saml; name: provider-protocol").
derive $ProviderProtocol :: [eq, cmp].
type $IdentityProviderKind :: Oidc(issuer: adt(strata.types.Url, []), algorithms: option(array(str)), subject_claim: option(str), email_verification: option(adt(strata.types.EmailVerification, [])), domain_claim: option(str), response_mode: option(adt(strata.types.OidcResponseMode, [])), client_secret_jwt: option(adt(strata.types.ClientSecretJwt, [])), name_from_form_post: option(bool)) | OidcIssuerTemplate(issuer_template: str, metadata_url: adt(strata.types.Url, []), allowed_directories: array(str), directory_claim: option(str), subject_claim: option(str), algorithms: option(array(str)), email_verification: option(adt(strata.types.EmailVerification, []))) | Oauth2Userinfo(authorization_url: adt(strata.types.Url, []), token_url: adt(strata.types.Url, []), userinfo_url: adt(strata.types.Url, []), subject_claim: str, emails_url: option(adt(strata.types.Url, [])), email_claim: option(str), name_claim: option(str)) | Saml(idp_entity_id: str, sso_url: adt(strata.types.Url, []), certificates: option(array(str)), certificate_files: option(array(str)), sp_entity_id: option(str), email_attribute: option(str), name_attribute: option(str), email_verified: option(bool), skew_secs: option(u32)).
note $IdentityProviderKind :: doc("type identity-provider-kind; kind union; encoding tag=internal tagField=kind variantCase=kebab-case; wire kebab-case; shapes Oidc=struct:oidc,OidcIssuerTemplate=struct:oidc-issuer-template,Oauth2Userinfo=struct:oauth2-userinfo,Saml=struct:saml; fields Oidc.subject_claim=subject-claim,Oidc.email_verification=email-verification,Oidc.domain_claim=domain-claim,Oidc.response_mode=response-mode,Oidc.client_secret_jwt=client-secret-jwt,Oidc.name_from_form_post=name-from-form-post,OidcIssuerTemplate.issuer_template=issuer-template,OidcIssuerTemplate.metadata_url=metadata-url,OidcIssuerTemplate.allowed_directories=allowed-directories,OidcIssuerTemplate.directory_claim=directory-claim,OidcIssuerTemplate.subject_claim=subject-claim,OidcIssuerTemplate.email_verification=email-verification,Oauth2Userinfo.authorization_url=authorization-url,Oauth2Userinfo.token_url=token-url,Oauth2Userinfo.userinfo_url=userinfo-url,Oauth2Userinfo.subject_claim=subject-claim,Oauth2Userinfo.emails_url=emails-url,Oauth2Userinfo.email_claim=email-claim,Oauth2Userinfo.name_claim=name-claim,Saml.idp_entity_id=idp-entity-id,Saml.sso_url=sso-url,Saml.certificate_files=certificate-files,Saml.sp_entity_id=sp-entity-id,Saml.email_attribute=email-attribute,Saml.name_attribute=name-attribute,Saml.email_verified=email-verified,Saml.skew_secs=skew-secs; name: Identity provider kind; description: The kinds of identity provider behind the federation seam (D-8218, FED-2645), with the fields each kind requires and allows. The configuration file writes each field name with underscores for hyphens (issuer-template is issuer_template), and an entry of STRATA_OIDC_CONFIG that names no kind is oidc. Every entry also carries the fields common to all kinds: id, label, enabled, domains, create_on_first_sign_in, default_role and link_verified_email, and, for every kind but saml, client_id, client_secret_env and scopes. oidc: discovery at the issuer, which tokens must equal exactly; subject-claim defaults to sub (FED-2649); email-verification defaults to claim (FED-2654); domain-claim, when set, is the claim that must equal a bound domain (Google: hd, FED-2655); response-mode, client-secret-jwt and name-from-form-post are the options of Sign in with Apple (D-8219, FED-2656 to FED-2658), and client-secret-jwt excludes client_secret_env. oidc-issuer-template: issuer-template holds {tid} once; metadata-url is the discovery document, whose issuer is not compared; allowed-directories lists directory IDs or is exactly [\"any\"] (FED-2646); directory-claim defaults to tid and subject-claim to oid (FED-2648); email-verification defaults to never. oauth2-userinfo: there is no identity token; subject-claim names the field of the userinfo answer that is the stable subject (FED-2650); emails-url, when set, is the list whose primary verified entry is the verified address, and without it no address is verified (FED-2654); email-claim defaults to email and name-claim to name. saml: the fields of H-050.").
derive $IdentityProviderKind :: [eq, cmp].
type $ClientSecretJwt :: ClientSecretJwt(team_id: str, key_id: str, signing_key_env: str).
note $ClientSecretJwt :: doc("type client-secret-jwt; kind struct; wire kebab-case; fields team_id=team-id,key_id=key-id,signing_key_env=signing-key-env; name: Client secret JWT; description: How a provider that takes a signed client secret is authenticated (Sign in with Apple, D-8219, FED-2658). team-id is the iss of the secret and key-id its kid; signing-key-env names the environment variable that holds the ES256 private key in PEM, read when the process starts. A name that is not set stops the process from starting.").
derive $ClientSecretJwt :: [eq, cmp].
type $EmailVerification :: Claim() | Never().
note $EmailVerification :: doc("type email-verification; kind enum; values claim,never; name: email-verification").
derive $EmailVerification :: [eq, cmp].
type $OidcResponseMode :: Query() | Form_post().
note $OidcResponseMode :: doc("type oidc-response-mode; kind enum; values query,form_post; name: oidc-response-mode").
derive $OidcResponseMode :: [eq, cmp].
type $ChallengeKind :: Link() | Oidc() | Saml().
note $ChallengeKind :: doc("type challenge-kind; kind enum; values link,oidc,saml; name: challenge-kind").
derive $ChallengeKind :: [eq, cmp].
type $ConversationState :: Open() | Closed().
note $ConversationState :: doc("type conversation-state; kind enum; values open,closed; name: conversation-state").
derive $ConversationState :: [eq, cmp].
type $TurnState :: Streaming() | Complete() | Interrupted() | Failed().
note $TurnState :: doc("type turn-state; kind enum; values streaming,complete,interrupted,failed; name: turn-state").
derive $TurnState :: [eq, cmp].
type $PendingActionState :: Previewed() | Confirmed() | Applied() | Cancelled() | Refused().
note $PendingActionState :: doc("type pending-action-state; kind enum; values previewed,confirmed,applied,cancelled,refused; name: pending-action-state").
derive $PendingActionState :: [eq, cmp].
type $ConsentDecision :: Granted() | Refused() | Withdrawn().
note $ConsentDecision :: doc("type consent-decision; kind enum; values granted,refused,withdrawn; name: consent-decision").
derive $ConsentDecision :: [eq, cmp].
type $SignalKind :: Log() | Span() | Metric().
note $SignalKind :: doc("type signal-kind; kind enum; values log,span,metric; name: signal-kind").
derive $SignalKind :: [eq, cmp].
type $JobAttemptOutcome :: Completed() | Failed() | Cancelled().
note $JobAttemptOutcome :: doc("type job-attempt-outcome; kind enum; values completed,failed,cancelled; name: job-attempt-outcome").
derive $JobAttemptOutcome :: [eq, cmp].
type $SubjectKeyState :: Live() | Destroyed().
note $SubjectKeyState :: doc("type subject-key-state; kind enum; values live,destroyed; name: subject-key-state").
derive $SubjectKeyState :: [eq, cmp].
type $SuppressionReason :: Bounce() | Complaint() | Unsubscribe().
note $SuppressionReason :: doc("type suppression-reason; kind enum; values bounce,complaint,unsubscribe; name: suppression-reason").
derive $SuppressionReason :: [eq, cmp].
type $RollbackClass :: RollbackSafe() | RollForwardOnly().
note $RollbackClass :: doc("type rollback-class; kind enum; values rollback-safe,roll-forward-only; name: rollback-class").
derive $RollbackClass :: [eq, cmp].
type $EnvironmentKind :: Stage() | Production().
note $EnvironmentKind :: doc("type environment-kind; kind enum; values stage,production; name: environment-kind").
derive $EnvironmentKind :: [eq, cmp].
type $AccessReport :: AccessReport(tenant: adt(strata.types.TenantId, []), grants: array(adt(strata.types.GrantId, [])), generated_at: adt(strata.types.Timestamp, [])).
note $AccessReport :: doc("type access-report; kind struct; wire snake_case; fields generated_at=generated-at; name: Access Report; description: The grants made to the data of a tenant.").
derive $AccessReport :: [eq, cmp].
type $Account :: Account(tenant: adt(strata.types.TenantId, []), login: str, principal: adt(strata.types.PrincipalId, []), display_name: str, password_hash: adt(strata.types.Hash, [])).
note $Account :: doc("type account; kind struct; wire snake_case; fields display_name=display-name,password_hash=password-hash; name: Account; description: strata_storage_api::Account: a locally managed login.").
derive $Account :: [eq, cmp].
type $ActionPreview :: ActionPreview(pending: adt(strata.types.PendingId, []), creates: array(adt(strata.types.RecordId, [])), changes: array(adt(strata.types.RecordId, [])), removes: array(adt(strata.types.RecordId, [])), views: array(str), preview_hash: adt(strata.types.Hash, []), valid_until: adt(strata.types.Timestamp, [])).
note $ActionPreview :: doc("type action-preview; kind struct; wire snake_case; fields preview_hash=preview-hash,valid_until=valid-until; name: Action Preview; description: The preview of a pending action.").
derive $ActionPreview :: [eq, cmp].
type $AdapterCapabilities :: AdapterCapabilities(adapter: str, durable: bool, isolation: str, read_consistency: str, notes: array(str)).
note $AdapterCapabilities :: doc("type adapter-capabilities; kind struct; wire snake_case; fields read_consistency=read-consistency; name: Adapter Capabilities; description: strata_storage_api::Capabilities: what an adapter actually provides.").
derive $AdapterCapabilities :: [eq, cmp].
type $AdapterHealth :: AdapterHealth(ok: bool, detail: str, tenants: u64, outbox_pending: u64).
note $AdapterHealth :: doc("type adapter-health; kind struct; wire snake_case; fields outbox_pending=outbox-pending; name: Adapter Health; description: strata_storage_api::Health.").
derive $AdapterHealth :: [eq, cmp].
type $AgentEntry :: AgentEntry(agent: adt(strata.types.PrincipalId, []), owner: adt(strata.types.PrincipalId, []), purpose: str, scopes: array(str), tier: str).
note $AgentEntry :: doc("type agent-entry; kind struct; wire snake_case; name: Agent Entry; description: One agent of the registry.").
derive $AgentEntry :: [eq, cmp].
type $ApiError :: ApiError(code: adt(strata.types.ErrorCode, []), message: str, kind: option(str), failed: option(array(adt(strata.types.Check, []))), correlation: str).
note $ApiError :: doc("type api-error; kind struct; wire snake_case; name: Api Error; description: strata_protocol::api::ErrorReply: the error body of every HTTP operation (system.generation.errorBody). kind and failed are left out when absent, and the correlation is the request's correlation id as given.").
derive $ApiError :: [eq, cmp].
type $ArchiveManifest :: ArchiveManifest(files: array(str), hashes: array(adt(strata.types.Hash, [])), not_carried: array(str)).
note $ArchiveManifest :: doc("type archive-manifest; kind struct; wire snake_case; fields not_carried=not-carried; name: Archive Manifest; description: The manifest of an archive.").
derive $ArchiveManifest :: [eq, cmp].
type $ArchiveRef :: ArchiveRef(v: str).
note $ArchiveRef :: doc("type archive-ref; kind id; name: Archive Ref; description: A reference to an archive document produced by an export.").
derive $ArchiveRef :: [eq, cmp].
type $AuditEntry :: AuditEntry(seq: u64, actor: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), action: str, outcome: str, correlation: adt(strata.types.CorrelationId, []), previous_hash: adt(strata.types.Hash, [])).
note $AuditEntry :: doc("type audit-entry; kind struct; wire snake_case; fields on_behalf_of=on-behalf-of,previous_hash=previous-hash; name: Audit Entry; description: One entry of the hash-chained audit log.").
derive $AuditEntry :: [eq, cmp].
type $ChangelogEntry :: ChangelogEntry(version: str, description: str, at: adt(strata.types.Timestamp, [])).
note $ChangelogEntry :: doc("type changelog-entry; kind struct; wire snake_case; name: Changelog Entry; description: One entry of the changelog.").
derive $ChangelogEntry :: [eq, cmp].
type $Commit :: Commit(delta: adt(strata.types.StateDelta, []), events: array(adt(strata.types.DomainEvent, [])), journal: adt(strata.types.JournalEntry, []), revoke_sessions: array(adt(strata.types.PrincipalId, []))).
note $Commit :: doc("type commit; kind struct; wire snake_case; fields revoke_sessions=revoke-sessions; name: Commit; description: strata_storage_api::Commit: everything one accepted transition writes, applied atomically.").
derive $Commit :: [eq, cmp].
type $CopyKey :: CopyKey(v: str).
note $CopyKey :: doc("type copy-key; kind scalar; name: Copy Key; description: The key of a stored copy; it begins with the tenant identifier.").
derive $CopyKey :: [eq, cmp].
type $DeletionCertificate :: DeletionCertificate(tenant: adt(strata.types.TenantId, []), key_destroyed_at: adt(strata.types.Timestamp, []), images_removed: array(adt(strata.types.Timestamp, [])), exports_removed: array(adt(strata.types.Timestamp, [])), source_database_removed_at: option(adt(strata.types.Timestamp, [])), forks_removed: array(adt(strata.types.TenantId, [])), key_service_state_removed_at: adt(strata.types.Timestamp, [])).
note $DeletionCertificate :: doc("type deletion-certificate; kind struct; wire snake_case; fields key_destroyed_at=key-destroyed-at,images_removed=images-removed,exports_removed=exports-removed,source_database_removed_at=source-database-removed-at,forks_removed=forks-removed,key_service_state_removed_at=key-service-state-removed-at; name: Deletion Certificate; description: The certificate of a tenant deletion.").
derive $DeletionCertificate :: [eq, cmp].
type $DeskArticle :: DeskArticle(article_id: adt(strata.types.RecordId, []), version: u64, title: str, slug: str, body: str, status: str).
note $DeskArticle :: doc("type desk-article; kind struct; wire snake_case; fields article_id=article-id; name: Desk Article; description: One article as the writing desk lists it: the identifier and version a change names, the fields a save repeats, and whether it is a draft or published.").
derive $DeskArticle :: [eq, cmp].
type $PublicationFields :: PublicationFields(key: str, name: str, tagline: option(str), about: option(str), colophon: option(str), accent: str, paper: str).
note $PublicationFields :: doc("type publication-fields; kind struct; wire snake_case; name: Publication Fields; description: The fields of the publication record as the BFF projects them (object publication of the tenant template), under the names the JSON uses.").
derive $PublicationFields :: [eq, cmp].
type $AuthorFields :: AuthorFields(name: str, slug: str, title: option(str), bio: option(str), principal: option(str)).
note $AuthorFields :: doc("type author-fields; kind struct; wire snake_case; name: Author Fields; description: The fields of an author record as the BFF projects them (object author).").
derive $AuthorFields :: [eq, cmp].
type $CategoryFields :: CategoryFields(name: str, slug: str, description: option(str)).
note $CategoryFields :: doc("type category-fields; kind struct; wire snake_case; name: Category Fields; description: The fields of a topic record as the BFF projects them (object category).").
derive $CategoryFields :: [eq, cmp].
type $PostFields :: PostFields(title: str, slug: str, excerpt: option(str), body: str, author: adt(strata.types.RecordRef, []), category: option(adt(strata.types.RecordRef, [])), tags: option(array(str)), status: str, featured: option(bool), published_at: option(adt(strata.types.Timestamp, [])), cover: option(str), cover_alt: option(str)).
note $PostFields :: doc("type post-fields; kind struct; wire snake_case; fields published_at=published-at,cover_alt=cover-alt; name: Post Fields; description: The fields of an article record as the BFF projects them (object post). The specification names them in kebab-case like every other field; on the wire they are snake_case (published_at, cover_alt), as system.generation.wireCase says.").
derive $PostFields :: [eq, cmp].
type $PersonEntry :: PersonEntry(name: option(str), avatar: option(str), self: option(bool)).
note $PersonEntry :: doc("type person-entry; kind struct; wire snake_case; name: Person Entry; description: What a view reply says of one person it names, under the person's handle in the reply's people table: the display name and avatar the reader may know (null when not), and self on the reader's own entry (WG-5463).").
derive $PersonEntry :: [eq, cmp].
type $PersonRef :: PersonRef(person: str).
note $PersonRef :: doc("type person-ref; kind struct; wire snake_case; name: Person Ref; description: A person value of a view reply (the author of a record): an opaque handle, per reply, into the reply's people table. The principal itself is never sent (WG-5463).").
derive $PersonRef :: [eq, cmp].
type $RecordRefTarget :: RecordRefTarget(object: str, id: adt(strata.types.RecordId, []), title: option(str)).
note $RecordRefTarget :: doc("type record-ref-target; kind struct; wire snake_case; name: Record Ref Target; description: The target of a reference the reader may read: its object type, its id and its title (the title field of the object type), absent when the target has none.").
derive $RecordRefTarget :: [eq, cmp].
type $RecordRef :: RecordRef(ref: option(adt(strata.types.RecordRefTarget, []))).
note $RecordRef :: doc("type record-ref; kind struct; wire snake_case; name: Record Ref; description: A reference field of a view reply: its target, or no target when the reader may not read it (the reply sends no id then).").
derive $RecordRef :: [eq, cmp].
type $AuthorRecord :: AuthorRecord(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.AuthorFields, [])).
note $AuthorRecord :: doc("type author-record; kind struct; wire snake_case; fields created_at=created-at,updated_at=updated-at,created_by=created-by; name: Author Record; description: An author record included in an article row (refs.author): the projection of a record without refs or blocks of its own (substrate project_record).").
derive $AuthorRecord :: [eq, cmp].
type $CategoryRecord :: CategoryRecord(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.CategoryFields, [])).
note $CategoryRecord :: doc("type category-record; kind struct; wire snake_case; fields created_at=created-at,updated_at=updated-at,created_by=created-by; name: Category Record; description: A topic record included in an article row (refs.category).").
derive $CategoryRecord :: [eq, cmp].
type $PostRefs :: PostRefs(author: option(adt(strata.types.AuthorRecord, [])), category: option(adt(strata.types.CategoryRecord, []))).
note $PostRefs :: doc("type post-refs; kind struct; wire snake_case; name: Post Refs; description: The records an article row includes through its reference fields (the view definition includes author and category); each is absent when the reference is empty.").
derive $PostRefs :: [eq, cmp].
type $PublicationRow :: PublicationRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.PublicationFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
note $PublicationRow :: doc("type publication-row; kind struct; wire snake_case; fields created_at=created-at,updated_at=updated-at,created_by=created-by,reading_minutes=reading-minutes; name: Publication Row; description: One publication record as a view section holds it (substrate project_row): the record members, refs (an empty object here), blocks of its markdown fields and reading_minutes when it has any.").
derive $PublicationRow :: [eq, cmp].
type $AuthorRow :: AuthorRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.AuthorFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
note $AuthorRow :: doc("type author-row; kind struct; wire snake_case; fields created_at=created-at,updated_at=updated-at,created_by=created-by,reading_minutes=reading-minutes; name: Author Row; description: One author record as a view section holds it; the markdown field bio is in blocks.").
derive $AuthorRow :: [eq, cmp].
type $CategoryRow :: CategoryRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.CategoryFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
note $CategoryRow :: doc("type category-row; kind struct; wire snake_case; fields created_at=created-at,updated_at=updated-at,created_by=created-by,reading_minutes=reading-minutes; name: Category Row; description: One topic record as a view section holds it.").
derive $CategoryRow :: [eq, cmp].
type $PostRow :: PostRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.PostFields, []), refs: adt(strata.types.PostRefs, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
note $PostRow :: doc("type post-row; kind struct; wire snake_case; fields created_at=created-at,updated_at=updated-at,created_by=created-by,reading_minutes=reading-minutes; name: Post Row; description: One article record as a view section holds it: its fields, the author and the topic it refers to (refs), and the blocks of its body with the reading time.").
derive $PostRow :: [eq, cmp].
type $ViewTheme :: ViewTheme(accent: str, paper: str, theme: option(str)).
note $ViewTheme :: doc("type view-theme; kind struct; wire snake_case; name: View Theme; description: The resolved theme of a view: the accent and paper names the publication settings give, and the design-system preset (theme, left out while it is the default fieldnotes), or the defaults when a setting is not one of the theme tokens.").
derive $ViewTheme :: [eq, cmp].
type $OptionChoice :: OptionChoice(value: str, label: str).
note $OptionChoice :: doc("type option-choice; kind struct; wire snake_case; name: Option Choice; description: One entry of a choice control: the value the form submits and the label it shows.").
derive $OptionChoice :: [eq, cmp].
type $FrontPageData :: FrontPageData(site: option(adt(strata.types.PublicationRow, [])), featured: option(adt(strata.types.PostRow, [])), recent: array(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, []))).
note $FrontPageData :: doc("type front-page-data; kind struct; wire snake_case; name: Front Page Data; description: The sections of the front page view: the publication, the featured article, the recent articles and the topics.").
derive $FrontPageData :: [eq, cmp].
type $ArticlePageData :: ArticlePageData(site: option(adt(strata.types.PublicationRow, [])), post: option(adt(strata.types.PostRow, [])), recent: array(adt(strata.types.PostRow, []))).
note $ArticlePageData :: doc("type article-page-data; kind struct; wire snake_case; name: Article Page Data; description: The sections of an article view: the publication, the article with this address (null when none) and the recent articles.").
derive $ArticlePageData :: [eq, cmp].
type $TopicsPageData :: TopicsPageData(site: option(adt(strata.types.PublicationRow, [])), categories: array(adt(strata.types.CategoryRow, [])), recent: array(adt(strata.types.PostRow, []))).
note $TopicsPageData :: doc("type topics-page-data; kind struct; wire snake_case; name: Topics Page Data; description: The sections of the topic index view.").
derive $TopicsPageData :: [eq, cmp].
type $TopicPageData :: TopicPageData(site: option(adt(strata.types.PublicationRow, [])), category: option(adt(strata.types.CategoryRow, [])), posts: array(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, []))).
note $TopicPageData :: doc("type topic-page-data; kind struct; wire snake_case; name: Topic Page Data; description: The sections of a topic view.").
derive $TopicPageData :: [eq, cmp].
type $AuthorsPageData :: AuthorsPageData(site: option(adt(strata.types.PublicationRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
note $AuthorsPageData :: doc("type authors-page-data; kind struct; wire snake_case; name: Authors Page Data; description: The sections of the author index view.").
derive $AuthorsPageData :: [eq, cmp].
type $AuthorPageData :: AuthorPageData(site: option(adt(strata.types.PublicationRow, [])), author: option(adt(strata.types.AuthorRow, [])), posts: array(adt(strata.types.PostRow, []))).
note $AuthorPageData :: doc("type author-page-data; kind struct; wire snake_case; name: Author Page Data; description: The sections of an author view.").
derive $AuthorPageData :: [eq, cmp].
type $SearchPageData :: SearchPageData(site: option(adt(strata.types.PublicationRow, [])), results: array(adt(strata.types.PostRow, []))).
note $SearchPageData :: doc("type search-page-data; kind struct; wire snake_case; name: Search Page Data; description: The sections of the search view.").
derive $SearchPageData :: [eq, cmp].
type $AboutPageData :: AboutPageData(site: option(adt(strata.types.PublicationRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
note $AboutPageData :: doc("type about-page-data; kind struct; wire snake_case; name: About Page Data; description: The sections of the about view; the markdown fields about and colophon of the publication are in its blocks.").
derive $AboutPageData :: [eq, cmp].
type $SitePageData :: SitePageData(site: option(adt(strata.types.PublicationRow, []))).
note $SitePageData :: doc("type site-page-data; kind struct; wire snake_case; name: Site Page Data; description: The sections of a view that holds the publication alone (sign in, settings, the impact lab).").
derive $SitePageData :: [eq, cmp].
type $DeskPageData :: DeskPageData(site: option(adt(strata.types.PublicationRow, [])), posts: array(adt(strata.types.PostRow, []))).
note $DeskPageData :: doc("type desk-page-data; kind struct; wire snake_case; name: Desk Page Data; description: The sections of the writing desk view.").
derive $DeskPageData :: [eq, cmp].
type $NewArticlePageData :: NewArticlePageData(site: option(adt(strata.types.PublicationRow, [])), categories: array(adt(strata.types.CategoryRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
note $NewArticlePageData :: doc("type new-article-page-data; kind struct; wire snake_case; name: New Article Page Data; description: The sections of the view for a new article.").
derive $NewArticlePageData :: [eq, cmp].
type $EditArticlePageData :: EditArticlePageData(site: option(adt(strata.types.PublicationRow, [])), post: option(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
note $EditArticlePageData :: doc("type edit-article-page-data; kind struct; wire snake_case; name: Edit Article Page Data; description: The sections of the view for editing an article.").
derive $EditArticlePageData :: [eq, cmp].
type $DomainBinding :: DomainBinding(host: adt(strata.types.Host, []), tenant: adt(strata.types.TenantId, []), certificate_state: adt(strata.types.CertificateState, []), binding_state: adt(strata.types.DomainBindingState, []), proof_method: adt(strata.types.DomainProofMethod, []), proof_label: adt(strata.types.Text, []), proof_token: adt(strata.types.Text, []), edge_target: adt(strata.types.Text, []), primary: bool).
note $DomainBinding :: doc("type domain-binding; kind struct; wire snake_case; fields certificate_state=certificate-state,binding_state=binding-state,proof_method=proof-method,proof_label=proof-label,proof_token=proof-token,edge_target=edge-target; name: Domain Binding; description: A domain name bound to a tenant.").
derive $DomainBinding :: [eq, cmp].
type $ErasureReceipt :: ErasureReceipt(request: str, principal: adt(strata.types.PrincipalId, []), at: adt(strata.types.Timestamp, []), records: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.ErasedRecord, [])), reached: array(str), not_reached: array(str), complete: bool, batches: u32, batch_bound: u64).
note $ErasureReceipt :: doc("type erasure-receipt; kind struct; wire snake_case; fields not_reached=not-reached,batch_bound=batch-bound; name: Erasure Receipt; description: The receipt of an erasure (PRV-353). reached and not-reached are sentences that name a copy, what happened to it or why it was not reached, and the task that closes the gap; changed names each record changed and the fields cleared, never their values. complete is true only when no copy is left unreached, which is false until the subject key of D-350 is built. batches is the number of commits the erasure took and batch-bound the most records one commit changes. reached also states the restriction of processing that was in force on the principal and each legal hold that kept a record unchanged (PRV-2463); not-reached lists each record a hold kept.").
derive $ErasureReceipt :: [eq, cmp].
type $ErrorCode :: Unauthenticated() | Forbidden() | Not_found() | Conflict() | Invalid() | Throttled() | Unavailable() | Internal().
note $ErrorCode :: doc("type error-code; kind enum; values unauthenticated,forbidden,not_found,conflict,invalid,throttled,unavailable,internal; name: Error Code; description: strata_protocol::api::ErrorCode, as it is written on the wire (snake_case); each has one HTTP status, the one system.generation.errorKinds gives the error kind of the same name.").
derive $ErrorCode :: [eq, cmp].
type $EventStream :: EventStream(tenant: adt(strata.types.TenantId, []), position: u64).
note $EventStream :: doc("type event-stream; kind struct; wire snake_case; name: Event Stream; description: A stream of notices, resumable from a position; a notice never carries record contents.").
derive $EventStream :: [eq, cmp].
type $ExecutedIntent :: ExecutedIntent(transition: adt(strata.types.TransitionResult, []), receipt: adt(strata.types.Receipt, []), conflicts: u32).
note $ExecutedIntent :: doc("type executed-intent; kind struct; wire kebab-case; name: Executed Intent; description: strata_storage_api::Executed.").
derive $ExecutedIntent :: [eq, cmp].
type $FieldDifference :: FieldDifference(field: str, draft: str, published: str).
note $FieldDifference :: doc("type field-difference; kind struct; wire snake_case; name: Field Difference; description: One field that differs between a draft and its published version.").
derive $FieldDifference :: [eq, cmp].
type $HtmlPage :: HtmlPage(v: str).
note $HtmlPage :: doc("type html-page; kind scalar; name: Html Page; description: A complete HTML document.").
derive $HtmlPage :: [eq, cmp].
type $IdentityAssertion :: IdentityAssertion(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), session: adt(strata.types.SessionId, []), roles: array(str), authenticated_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), signature: bytes).
note $IdentityAssertion :: doc("type identity-assertion; kind struct; wire snake_case; fields authenticated_at=authenticated-at,expires_at=expires-at; name: Identity Assertion; description: An assertion signed by the identity service about one session.").
type $InboxNotice :: InboxNotice(id: str, kind: str, body: adt(strata.types.ValueMap, []), at: adt(strata.types.Timestamp, []), read: bool, topic: adt(strata.types.InboxTopic, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, [])), read_at: option(adt(strata.types.Timestamp, []))).
note $InboxNotice :: doc("type inbox-notice; kind struct; wire snake_case; fields read_at=read-at; name: Inbox Notice; description: One notice of an inbox. topic follows the grammar of NTF-1568; read is true from the moment the recipient marks the notice read until the recipient marks it unread (NTF-1569).").
derive $InboxNotice :: [eq, cmp].
type $JobOutcome :: Succeeded() | Failed().
note $JobOutcome :: doc("type job-outcome; kind enum; values succeeded,failed; name: Job Outcome; description: The outcome a worker reports for one attempt.").
derive $JobOutcome :: [eq, cmp].
type $JobSummary :: JobSummary(job: adt(strata.types.JobId, []), state: adt(strata.types.JobState, []), due_at: adt(strata.types.Timestamp, []), attempts: u32, errors: array(str)).
note $JobSummary :: doc("type job-summary; kind struct; wire snake_case; fields due_at=due-at; name: Job Summary; description: A job as the catalogue lists it.").
derive $JobSummary :: [eq, cmp].
type $JournalEntry :: JournalEntry(tenant: adt(strata.types.TenantId, []), base_revision: option(adt(strata.types.StateRevision, [])), revision: adt(strata.types.StateRevision, []), kernel_version: str, intent: adt(strata.types.Intent, []), context: adt(strata.types.Context, []), delta_hash: adt(strata.types.Hash, []), events_hash: adt(strata.types.Hash, [])).
note $JournalEntry :: doc("type journal-entry; kind struct; wire snake_case; fields base_revision=base-revision,kernel_version=kernel-version,delta_hash=delta-hash,events_hash=events-hash; name: Journal Entry; description: strata_storage_api::JournalEntry: one accepted transition as decided, enough to run it again.").
derive $JournalEntry :: [eq, cmp].
type $JournalReplay :: JournalReplay(tenant: adt(strata.types.TenantId, []), entries: u64, agreed: u64, first_mismatch: option(str), replayed_hash: adt(strata.types.Hash, []), live_hash: adt(strata.types.Hash, []), matches_live: bool, other_kernel_versions: array(str)).
note $JournalReplay :: doc("type journal-replay; kind struct; wire snake_case; fields first_mismatch=first-mismatch,replayed_hash=replayed-hash,live_hash=live-hash,matches_live=matches-live,other_kernel_versions=other-kernel-versions; name: Journal Replay; description: strata_simulation::journal::JournalReplay.").
derive $JournalReplay :: [eq, cmp].
type $LayoutOutcome :: LayoutOutcome(tenant: adt(strata.types.TenantId, []), applied: bool, error: option(str)).
note $LayoutOutcome :: doc("type layout-outcome; kind struct; wire snake_case; name: Layout Outcome; description: The outcome of a layout change for one tenant.").
derive $LayoutOutcome :: [eq, cmp].
type $LayoutPhase :: Expanding() | Contracting().
note $LayoutPhase :: doc("type layout-phase; kind enum; values expanding,contracting; name: Layout Phase; description: The phases of a storage layout change.").
derive $LayoutPhase :: [eq, cmp].
type $MailLogEntry :: MailLogEntry(message: adt(strata.types.MessageId, []), recipient: adt(strata.types.EmailAddress, []), state: adt(strata.types.MessageState, []), at: adt(strata.types.Timestamp, []), category: option(adt(strata.types.MessageCategoryId, [])), template: option(adt(strata.types.TemplateId, [])), send: option(adt(strata.types.SendId, [])), reference: option(adt(strata.types.SendReference, [])), allowance_class: option(adt(strata.types.AllowanceClass, []))).
note $MailLogEntry :: doc("type mail-log-entry; kind struct; wire snake_case; fields allowance_class=allowance-class; name: Mail Log Entry; description: One entry of the mail log. category, template, send, reference and allowance-class come from the request that made the message (EML-1565); the entry holds no body (EML-011).").
derive $MailLogEntry :: [eq, cmp].
type $MappingReport :: MappingReport(mappings: array(str), unmapped: array(str)).
note $MappingReport :: doc("type mapping-report; kind struct; wire snake_case; name: Mapping Report; description: What an import mapped and could not map.").
derive $MappingReport :: [eq, cmp].
type $MigrationPlan :: MigrationPlan(schema: adt(strata.types.TenantSchema, []), summary: array(str), rewritten: array(adt(strata.types.Record, [])), violations: array(adt(strata.types.Violation, []))).
note $MigrationPlan :: doc("type migration-plan; kind struct; wire snake_case; name: Migration Plan; description: strata_kernel::Migration: what schema changes would do.").
derive $MigrationPlan :: [eq, cmp].
type $ModelUsage :: ModelUsage(input_tokens: u64, output_tokens: u64).
note $ModelUsage :: doc("type model-usage; kind struct; wire snake_case; fields input_tokens=input-tokens,output_tokens=output-tokens; name: Model Usage; description: What a model request used.").
derive $ModelUsage :: [eq, cmp].
type $Notice :: Notice(tenant: adt(strata.types.TenantId, []), id: str, kind: str, seq: option(u64)).
note $Notice :: doc("type notice; kind struct; wire snake_case; name: Notice; description: A tenant-scoped notice: a reference to an event, a wake notice or a revocation.").
derive $Notice :: [eq, cmp].
type $OperationEntry :: OperationEntry(name: str, version: str, deprecation: str, requirements: array(str), permitted: bool, description: str).
note $OperationEntry :: doc("type operation-entry; kind struct; wire snake_case; name: Operation Entry; description: One entry of the operation catalogue.").
derive $OperationEntry :: [eq, cmp].
type $OperationResult :: OperationResult(state: str, output: adt(strata.types.ValueMap, []), changes: array(str), inverse: option(str), checks: array(adt(strata.types.Check, [])), handle: option(str)).
note $OperationResult :: doc("type operation-result; kind struct; wire snake_case; name: Operation Result; description: The result of invoking an operation.").
derive $OperationResult :: [eq, cmp].
type $OutboxEntry :: OutboxEntry(position: u64, event: adt(strata.types.DomainEvent, [])).
note $OutboxEntry :: doc("type outbox-entry; kind struct; wire snake_case; name: Outbox Entry; description: strata_storage_api::OutboxEntry: an event waiting to be handed to subscribers. position is per tenant (the tenant of the event), increasing in that tenant's commit order; the outboxes of different tenants are not ordered against each other.").
derive $OutboxEntry :: [eq, cmp].
type $PlatformDescription :: PlatformDescription(components: array(str), health: adt(strata.types.ValueMap, []), configuration: adt(strata.types.ValueMap, [])).
note $PlatformDescription :: doc("type platform-description; kind struct; wire snake_case; name: Platform Description; description: The topology, configuration and health of the platform.").
derive $PlatformDescription :: [eq, cmp].
type $Projection :: Projection(proposal: adt(strata.types.ProjectionProposal, []), baseline_hash: adt(strata.types.Hash, []), branch_hash: adt(strata.types.Hash, []), diverged: bool, counterexample: option(str), findings: array(str), unmodelled: array(str)).
note $Projection :: doc("type projection; kind struct; wire snake_case; fields baseline_hash=baseline-hash,branch_hash=branch-hash; name: Projection; description: strata_simulation::project::Projection.").
derive $Projection :: [eq, cmp].
type $ProjectionProposal :: ProjectionProposal(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.Principal, []), changes: array(adt(strata.types.SchemaChange, [])), existing_data: adt(strata.types.ExistingData, []), before_step: u64).
note $ProjectionProposal :: doc("type projection-proposal; kind struct; wire snake_case; fields existing_data=existing-data,before_step=before-step; name: Projection Proposal; description: strata_simulation::project::Proposal.").
derive $ProjectionProposal :: [eq, cmp].
type $ProjectionSummary :: ProjectionSummary(diverged: bool, summary: array(str), first_difference: option(str)).
note $ProjectionSummary :: doc("type projection-summary; kind struct; wire snake_case; fields first_difference=first-difference; name: Projection Summary; description: A projection as an operation reports it.").
derive $ProjectionSummary :: [eq, cmp].
type $PublicKey :: PublicKey(kid: str, kty: str, crv: str, alg: str, use: str, x: str, y: str).
note $PublicKey :: doc("type public-key; kind struct; wire snake_case; name: Public Key; description: A published signing key as a member of a JSON Web Key Set (RFC 7517): the key id, the key type and curve, the algorithm, the use (sig) and the coordinates of the public point; relying parties read the set at the well-known address.").
derive $PublicKey :: [eq, cmp].
type $RealmPolicy :: RealmPolicy(second_factor_required: bool, password_sign_in: bool, bound_domains: array(adt(strata.types.Domain, [])), create_on_first_sign_in: bool, default_role: option(str), forbid_platform_access: option(bool), settings: option(adt(strata.types.RealmSettings, []))).
note $RealmPolicy :: doc("type realm-policy; kind struct; wire snake_case; fields second_factor_required=second-factor-required,password_sign_in=password-sign-in,bound_domains=bound-domains,create_on_first_sign_in=create-on-first-sign-in,default_role=default-role,forbid_platform_access=forbid-platform-access; name: Realm Policy; description: The sign-in policy of a realm. settings holds the numbers and switches of the realm (D-6594).").
derive $RealmPolicy :: [eq, cmp].
type $Receipt :: Receipt(revision: adt(strata.types.StateRevision, []), last_position: option(u64)).
note $Receipt :: doc("type receipt; kind struct; wire snake_case; fields last_position=last-position; name: Receipt; description: strata_storage_api::Receipt. last-position is the outbox position, in the tenant's own outbox, of the last event written.").
derive $Receipt :: [eq, cmp].
type $RecordVersion :: RecordVersion(version: u64, at: adt(strata.types.Timestamp, []), author: adt(strata.types.PrincipalId, [])).
note $RecordVersion :: doc("type record-version; kind struct; wire snake_case; name: Record Version; description: One published version of a record.").
derive $RecordVersion :: [eq, cmp].
type $RequirementStatus :: RequirementStatus(ref: str, status: str, evidence: option(str)).
note $RequirementStatus :: doc("type requirement-status; kind struct; wire snake_case; name: Requirement Status; description: The verification status of one requirement.").
derive $RequirementStatus :: [eq, cmp].
type $RunTrace :: RunTrace(run: adt(strata.types.RequestId, []), agent: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), inputs: array(str), operations: array(str)).
note $RunTrace :: doc("type run-trace; kind struct; wire snake_case; fields on_behalf_of=on-behalf-of; name: Run Trace; description: The trace of one agent run.").
derive $RunTrace :: [eq, cmp].
type $Scenario :: Scenario(name: str, seed: u64, initial: adt(strata.types.ValueMap, []), schedule: array(adt(strata.types.ValueMap, [])), faults: adt(strata.types.ValueMap, [])).
note $Scenario :: doc("type scenario; kind struct; wire snake_case; name: Scenario; description: strata_simulation::engine::Scenario.").
derive $Scenario :: [eq, cmp].
type $SchemaVersion :: SchemaVersion(v: u64).
note $SchemaVersion :: doc("type schema-version; kind id; name: Schema Version; description: The version of a tenant schema.").
derive $SchemaVersion :: [eq, cmp].
type $ScimUser :: ScimUser(external_id: str, email: adt(strata.types.EmailAddress, []), display_name: adt(strata.types.DisplayName, []), active: bool).
note $ScimUser :: doc("type scim-user; kind struct; wire kebab-case; fields external_id=external-id,display_name=display-name; name: Scim User; description: A person as the provisioning endpoint exchanges it.").
derive $ScimUser :: [eq, cmp].
type $SearchHit :: SearchHit(record: adt(strata.types.RecordId, []), object: adt(strata.types.ObjectTypeId, []), title: str, status: option(str)).
note $SearchHit :: doc("type search-hit; kind struct; wire kebab-case; name: Search Hit; description: One hit of a search.").
derive $SearchHit :: [eq, cmp].
type $Selector :: Selector(objects: option(array(adt(strata.types.ObjectTypeId, []))), kinds: option(array(adt(strata.types.EventKind, []))), segments: option(array(adt(strata.types.SegmentId, []))), units: option(array(adt(strata.types.LedgerUnit, []))), transitions: option(array(str))).
note $Selector :: doc("type selector; kind struct; wire snake_case; name: Selector; description: What a subscriber wants to hear about. Every member is optional and an absent member matches everything. Members combine as AND, and the values of one member as OR (SCH-1575). objects limits record events to those object types; kinds to those event kinds; segments to the entry and exit events of those segments; units to the ledger events of those units; transitions to record updates that fired one of those named workflow transitions.").
derive $Selector :: [eq, cmp].
type $SessionRecord :: SessionRecord(id: adt(strata.types.SessionId, []), token_hash: adt(strata.types.Hash, []), csrf_token: adt(strata.types.Secret, []), tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), display_name: str, created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), revoked_at: option(adt(strata.types.Timestamp, []))).
note $SessionRecord :: doc("type session-record; kind struct; wire snake_case; fields token_hash=token-hash,csrf_token=csrf-token,display_name=display-name,created_at=created-at,last_seen_at=last-seen-at,expires_at=expires-at,revoked_at=revoked-at; name: Session Record; description: strata_storage_api::SessionRecord: a server-side session; only the hash of its token is stored.").
type $SessionSummary :: SessionSummary(id: adt(strata.types.SessionId, []), created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), current: bool).
note $SessionSummary :: doc("type session-summary; kind struct; wire snake_case; fields created_at=created-at,last_seen_at=last-seen-at,expires_at=expires-at; name: Session Summary; description: A session as its owner lists it.").
derive $SessionSummary :: [eq, cmp].
type $SessionView :: SessionView(authenticated: bool, tenant: adt(strata.types.TenantId, []), tenant_name: str, theme: option(str), session_id: option(adt(strata.types.SessionId, [])), principal: option(adt(strata.types.PrincipalId, [])), display_name: option(adt(strata.types.DisplayName, [])), roles: array(str), csrf_token: option(adt(strata.types.Secret, [])), expires_at: option(adt(strata.types.Timestamp, [])), may: map(str, array(str)), may_manage_schema: bool).
note $SessionView :: doc("type session-view; kind struct; wire snake_case; fields tenant_name=tenant-name,session_id=session-id,display_name=display-name,csrf_token=csrf-token,expires_at=expires-at,may_manage_schema=may-manage-schema; name: Session View; description: strata_protocol::api::SessionView: a session as the browser may see it. may holds the actions some policy could grant the principal, by object type: it decides what to offer, and the kernel decides each request for real.").
type $SessionState :: Anonymous() | Active() | Expired() | Revoked().
note $SessionState :: doc("type session-state; kind enum; values anonymous,active,expired,revoked; name: session-state").
derive $SessionState :: [eq, cmp].
type $SnapshotInfo :: SnapshotInfo(tenant: adt(strata.types.TenantId, []), id: u64, label: str, revision: adt(strata.types.StateRevision, []), hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, [])).
note $SnapshotInfo :: doc("type snapshot-info; kind struct; wire snake_case; fields created_at=created-at; name: Snapshot Info; description: strata_storage_api::SnapshotInfo.").
derive $SnapshotInfo :: [eq, cmp].
type $SpendEntry :: SpendEntry(agent: option(adt(strata.types.PrincipalId, [])), tenant: option(adt(strata.types.TenantId, [])), amount: f64).
note $SpendEntry :: doc("type spend-entry; kind struct; wire snake_case; name: Spend Entry; description: The spend of one agent or tenant.").
derive $SpendEntry :: [eq, cmp].
type $StateRevision :: StateRevision(v: u64).
note $StateRevision :: doc("type state-revision; kind id; name: State Revision; description: The revision of a tenant state; each accepted transition advances it by one.").
derive $StateRevision :: [eq, cmp].
type $StorageMigration :: StorageMigration(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
note $StorageMigration :: doc("type storage-migration; kind struct; wire snake_case; fields applied_at=applied-at; name: Storage Migration; description: strata_storage_api::StorageMigration: a step in the layout history of an adapter.").
derive $StorageMigration :: [eq, cmp].
type $StoreError :: StoreError(kind: adt(strata.types.StoreErrorKind, []), message: str, expected: option(adt(strata.types.StateRevision, [])), found: option(adt(strata.types.StateRevision, []))).
note $StoreError :: doc("type store-error; kind struct; wire snake_case; name: Store Error; description: strata_storage_api::StoreError.").
derive $StoreError :: [eq, cmp].
type $StoreErrorKind :: Conflict() | NotFound() | Invalid() | Unavailable() | Corrupt().
note $StoreErrorKind :: doc("type store-error-kind; kind enum; values conflict,not-found,invalid,unavailable,corrupt; name: Store Error Kind; description: strata_storage_api::StoreError variants.").
derive $StoreErrorKind :: [eq, cmp].
type $StoreHandle :: StoreHandle(v: str).
note $StoreHandle :: doc("type store-handle; kind scalar; name: Store Handle; description: An opened store of one adapter, held by the process that opened it; it implements the store contract.").
derive $StoreHandle :: [eq, cmp].
type $TenantBundle :: TenantBundle(name: str, version: str, product: option(adt(strata.types.ProductId, [])), platform: option(adt(strata.types.PlatformCompat, [])), content: adt(strata.types.BundleSections, [])).
note $TenantBundle :: doc("type tenant-bundle; kind struct; wire snake_case; name: Tenant Bundle; description: substrate::bundle::Bundle: a tenant or a template as one document. content is typed sections (D-6580); a product bundle names its product and the platform releases it supports. Fields. product: The product that owns what the bundle installs. A bundle of a platform template has none, and its entities belong to the tenant. platform: The platform releases the bundle supports; install refuses a platform outside them (D-6583).").
derive $TenantBundle :: [eq, cmp].
type $TenantDirectoryEntry :: TenantDirectoryEntry(tenant: adt(strata.types.TenantId, []), state: adt(strata.types.TenantLifecycle, []), suspension_reason: option(adt(strata.types.TenantSuspensionReason, [])), kind: adt(strata.types.TenantKind, []), plan: adt(strata.types.PlanId, []), placement: adt(strata.types.PlacementId, []), region: adt(strata.types.RegionId, []), fetched_at: adt(strata.types.Timestamp, [])).
note $TenantDirectoryEntry :: doc("type tenant-directory-entry; kind struct; wire snake_case; fields suspension_reason=suspension-reason,fetched_at=fetched-at; name: Tenant Directory Entry; description: A directory entry as the gateway holds it.").
derive $TenantDirectoryEntry :: [eq, cmp].
type $TenantKind :: Production() | Staging() | Sandbox() | Fork().
note $TenantKind :: doc("type tenant-kind; kind enum; values production,staging,sandbox,fork; name: Tenant Kind; description: Whether a tenant is production, staging, sandbox or a fork of another tenant.").
derive $TenantKind :: [eq, cmp].
type $TenantSummary :: TenantSummary(id: adt(strata.types.TenantId, []), name: str, revision: adt(strata.types.StateRevision, []), schema_version: u64, event_seq: u64, records: u64).
note $TenantSummary :: doc("type tenant-summary; kind struct; wire snake_case; fields schema_version=schema-version,event_seq=event-seq; name: Tenant Summary; description: strata_storage_api::TenantSummary.").
derive $TenantSummary :: [eq, cmp].
type $Trace :: Trace(kernel_version: str, scenario: str, seed: u64, final_hash: adt(strata.types.Hash, []), steps: u64, hash: adt(strata.types.Hash, [])).
note $Trace :: doc("type trace; kind struct; wire snake_case; fields kernel_version=kernel-version,final_hash=final-hash; name: Trace; description: strata_simulation::engine::Trace.").
derive $Trace :: [eq, cmp].
type $UsageCount :: UsageCount(quantity: str, count: u64).
note $UsageCount :: doc("type usage-count; kind struct; wire snake_case; name: Usage Count; description: A metered quantity counted for a period.").
derive $UsageCount :: [eq, cmp].
type $ViewData :: ViewData(view: adt(strata.types.ViewId, []), title: str, params: map(str, str), sections: map(str, adt(strata.types.SectionData, [])), people: option(map(str, adt(strata.types.PersonEntry, []))), depends_on: set(adt(strata.types.ObjectTypeId, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, [])).
note $ViewData :: doc("type view-data; kind struct; wire snake_case; fields depends_on=depends-on,schema_version=schema-version; name: View Data; description: strata_substrate::project::ViewData: the raw result of a view, what the backend hands the BFF (backend ops.rs view, contract read-view CT-264): the view, its title, the route parameters, each section's data, the object types whose changes can alter it, and the revision and schema version it was read at.").
derive $ViewData :: [eq, cmp].
type $Violation :: Violation(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), check: adt(strata.types.Check, []), kind: adt(strata.types.ErrorKind, [])).
note $Violation :: doc("type violation; kind struct; wire snake_case; name: Violation; description: strata_kernel::Violation: an existing record that does not conform to a proposed schema.").
derive $Violation :: [eq, cmp].
type $WakeEntry :: WakeEntry(tenant: adt(strata.types.TenantId, []), due_at: adt(strata.types.Timestamp, [])).
note $WakeEntry :: doc("type wake-entry; kind struct; wire snake_case; fields due_at=due-at; name: Wake Entry; description: A wake index entry: a tenant and its next due time, with no content of a job.").
derive $WakeEntry :: [eq, cmp].
type $WebhookDelivery :: WebhookDelivery(id: str, endpoint: str, subscription: str, status: u16, attempts: u32, at: adt(strata.types.Timestamp, []), state: str, outcome: option(str)).
note $WebhookDelivery :: doc("type webhook-delivery; kind struct; wire snake_case; name: Webhook Delivery; description: One outbound webhook delivery (INT-152). endpoint is the target without query, user name or password (WFL-254); status is the status of the last answer, 0 before one or when the last attempt had none; state is queued, retrying, delivered or failed; outcome is why the last attempt did not deliver: status <n>, or address-refused, redirect-refused, too-large, timed-out or unreachable.").
derive $WebhookDelivery :: [eq, cmp].
type $SessionToken :: SessionToken(v: str).
note $SessionToken :: doc("type session-token; kind scalar; name: session-token; description: The secret a session cookie carries; only its hash is stored, and it is never logged.").
derive $SessionToken :: [eq, cmp].
type $FieldId :: FieldId(v: str).
note $FieldId :: doc("type field-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: field-id; description: kernel FieldId: a field of an object type, [a-z][a-z0-9_]*, at most 64 bytes.").
derive $FieldId :: [eq, cmp].
type $RoleId :: RoleId(v: str).
note $RoleId :: doc("type role-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: role-id; description: kernel RoleId: a role of a tenant, [a-z][a-z0-9_]*, at most 64 bytes.").
derive $RoleId :: [eq, cmp].
type $PolicyId :: PolicyId(v: str).
note $PolicyId :: doc("type policy-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: policy-id; description: kernel PolicyId: a policy of a tenant, [a-z][a-z0-9_]*, at most 64 bytes.").
derive $PolicyId :: [eq, cmp].
type $ConstraintId :: ConstraintId(v: str).
note $ConstraintId :: doc("type constraint-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: constraint-id; description: kernel ConstraintId: a constraint of an object type, [a-z][a-z0-9_]*, at most 64 bytes.").
derive $ConstraintId :: [eq, cmp].
type $QueryId :: QueryId(v: str).
note $QueryId :: doc("type query-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: query-id; description: kernel QueryId: a named query of a tenant, [a-z][a-z0-9_]*, at most 64 bytes.").
derive $QueryId :: [eq, cmp].
type $ViewId :: ViewId(v: str).
note $ViewId :: doc("type view-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: view-id; description: kernel ViewId: a view of a tenant, [a-z][a-z0-9_]*, at most 64 bytes.").
derive $ViewId :: [eq, cmp].
type $OnDelete :: Restrict() | SetNull().
note $OnDelete :: doc("type on-delete; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Restrict=unit:restrict,SetNull=unit:set-null; name: On Delete; description: strata_kernel::OnDelete.").
derive $OnDelete :: [eq, cmp].
type $Value :: Null() | Bool(value: bool) | Int(value: i64) | Str(value: str) | Time(value: i64) | Ref(value: adt(strata.types.RecordId, [])) | List(value: array(adt(strata.types.Value, []))).
note $Value :: doc("type value; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Null=unit:null,Bool=newtype:bool,Int=newtype:int,Str=newtype:str,Time=newtype:time,Ref=newtype:ref,List=newtype:list; name: Value; description: strata_kernel::Value: the typed value algebra.").
derive $Value :: [eq, cmp].
type $FieldType :: Str() | Int() | Bool() | Time() | Ref(target: adt(strata.types.ObjectTypeId, []), on_delete: adt(strata.types.OnDelete, [])) | List(value: adt(strata.types.FieldType, [])) | File(media_types: array(str), max_bytes: u64, renditions: array(adt(strata.types.RenditionDef, []))) | Language().
note $FieldType :: doc("type field-type; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Str=unit:str,Int=unit:int,Bool=unit:bool,Time=unit:time,Ref=struct:ref,List=newtype:list,File=struct:file,Language=unit:language; fields Ref.on_delete=on-delete,File.media_types=media-types,File.max_bytes=max-bytes; name: Field Type; description: strata_kernel::FieldType. file holds the content hash of a stored file and declares the media types it accepts, its size cap and its renditions (D-6587, D-6589). language holds a language-tag (D-6593).").
derive $FieldType :: [eq, cmp].
type $Scope :: Record() | Old() | New().
note $Scope :: doc("type scope; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Record=unit:record,Old=unit:old,New=unit:new; name: Scope; description: strata_kernel::Scope.").
derive $Scope :: [eq, cmp].
type $Normalisation :: Nfc() | Emoji().
note $Normalisation :: doc("type normalisation; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Nfc=unit:nfc,Emoji=unit:emoji; name: Normalisation; description: strata_kernel::Normalisation: how a field stores a text value written to it. nfc stores the value in Unicode Normalization Form C. emoji stores an emoji value in its emoji form: a text-default emoji character (one with Emoji=Yes and Emoji_Presentation=No, such as U+2764) followed by U+FE0F (VS16) where the value is an emoji, so that the bare and the VS16 spellings store one value (WG-5597). A skin tone modifier sequence is fully qualified without VS16 (UTS #51): VS16 is not added before a skin tone modifier, and one written before it is dropped, so the sequence stores without VS16 whichever spelling was written.").
derive $Normalisation :: [eq, cmp].
type $CmpOp :: Eq() | Ne() | Lt() | Le() | Gt() | Ge().
note $CmpOp :: doc("type cmp-op; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Eq=unit:eq,Ne=unit:ne,Lt=unit:lt,Le=unit:le,Gt=unit:gt,Ge=unit:ge; name: Cmp Op; description: strata_kernel::CmpOp.").
derive $CmpOp :: [eq, cmp].
type $Expr :: Lit(value: adt(strata.types.Value, [])) | Var(scope: adt(strata.types.Scope, []), field: str) | Through(scope: adt(strata.types.Scope, []), reference: str, field: str) | Param(value: str) | Now() | Principal() | HasRole(value: adt(strata.types.RoleId, [])) | Not(value: adt(strata.types.Expr, [])) | And(value: array(adt(strata.types.Expr, []))) | Or(value: array(adt(strata.types.Expr, []))) | Cmp(op: adt(strata.types.CmpOp, []), left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | In(item: adt(strata.types.Expr, []), list: adt(strata.types.Expr, [])) | IsNull(value: adt(strata.types.Expr, [])) | Len(value: adt(strata.types.Expr, [])) | Lower(value: adt(strata.types.Expr, [])) | Contains(haystack: adt(strata.types.Expr, []), needle: adt(strata.types.Expr, [])) | StartsWith(text: adt(strata.types.Expr, []), prefix: adt(strata.types.Expr, [])) | IsSlug(value: adt(strata.types.Expr, [])) | Graphemes(value: adt(strata.types.Expr, [])) | IsEmoji(value: adt(strata.types.Expr, [])) | AncestorOf(x: adt(strata.types.Expr, []), y: adt(strata.types.Expr, []), object: adt(strata.types.Expr, []), via: adt(strata.types.Expr, [])) | If(condition: adt(strata.types.Expr, []), then: adt(strata.types.Expr, []), else: adt(strata.types.Expr, [])) | Arith(op: adt(strata.types.ArithOp, []), left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | MsBetween(from: adt(strata.types.Expr, []), to: adt(strata.types.Expr, [])) | Duration(unit: adt(strata.types.DurationUnit, []), amount: adt(strata.types.Expr, [])) | Concat(left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | Text(value: adt(strata.types.Expr, [])).
note $Expr :: doc("type expr; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Lit=newtype:lit,Var=tuple:var,Through=tuple:through,Param=newtype:param,Now=unit:now,Principal=unit:principal,HasRole=newtype:has-role,Not=newtype:not,And=newtype:and,Or=newtype:or,Cmp=tuple:cmp,In=tuple:in,IsNull=newtype:is-null,Len=newtype:len,Lower=newtype:lower,Contains=tuple:contains,StartsWith=tuple:starts-with,IsSlug=newtype:is-slug,Graphemes=newtype:graphemes,IsEmoji=newtype:is-emoji,AncestorOf=tuple:ancestor-of,If=tuple:if,Arith=tuple:arith,MsBetween=tuple:ms-between,Duration=tuple:duration,Concat=tuple:concat,Text=newtype:text; name: Expr; description: strata_kernel::Expr: the tenant expression language. Var(Scope, String), Through(Scope, String, String), Cmp(CmpOp, Box<Expr>, Box<Expr>), In, Contains, StartsWith (Box<Expr>, Box<Expr>), If(Box<Expr>, Box<Expr>, Box<Expr>), Arith(ArithOp, Box<Expr>, Box<Expr>), MsBetween and Concat (Box<Expr>, Box<Expr>) and Duration(DurationUnit, Box<Expr>) are tuple variants, written as serde writes them: {\"Cmp\": [\"Eq\", a, b]}.").
derive $Expr :: [eq, cmp].
type $FieldDef :: FieldDef(id: adt(strata.types.FieldId, []), label: str, ty: adt(strata.types.FieldType, []), required: bool, unique: bool, default: option(adt(strata.types.Expr, [])), read: option(adt(strata.types.Expr, [])), personal: option(adt(strata.types.PersonalDeclaration, [])), normalise: option(adt(strata.types.Normalisation, [])), computed: option(adt(strata.types.Expr, []))).
note $FieldDef :: doc("type field-def; kind struct; wire snake_case; optfields default=required; name: Field Def; description: strata_kernel::FieldDef. computed is a value the kernel derives from the record and the record it refers to through one reference (D-8307): recomputed in the commit of every write that changes one of its inputs, and on the clock when it reads now. It is refused with a default, a unique, or a write by an operation, workflow or automation step (krn-2924). read is a per-field read rule (D-6586); personal declares personal data (D-6584). Fields. read: When present, a principal may read the field only when the expression is true for that principal and the record. Absent: whoever may read the record may read the field. The kernel evaluates it on every read path (D-6586, KRN-1589). personal: The personal data of the field (D-6584). Present, the field is sealed under the key of its subject.").
derive $FieldDef :: [eq, cmp].
type $ConstraintDef :: ConstraintDef(id: adt(strata.types.ConstraintId, []), expr: adt(strata.types.Expr, []), message: str).
note $ConstraintDef :: doc("type constraint-def; kind struct; wire snake_case; name: Constraint Def; description: strata_kernel::ConstraintDef.").
derive $ConstraintDef :: [eq, cmp].
type $ObjectTypeDef :: ObjectTypeDef(id: adt(strata.types.ObjectTypeId, []), label: str, fields: map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), constraints: map(adt(strata.types.ConstraintId, []), adt(strata.types.ConstraintDef, [])), retention: option(adt(strata.types.RetentionRule, [])), publication: option(adt(strata.types.PublicationDef, [])), language_field: option(adt(strata.types.FieldId, [])), translation_group: option(adt(strata.types.FieldId, [])), unique: option(map(adt(strata.types.ConstraintId, []), adt(strata.types.UniqueDef, []))), searchable: option(array(adt(strata.types.FieldId, []))), append_only: option(bool)).
note $ObjectTypeDef :: doc("type object-type-def; kind struct; wire snake_case; fields language_field=language-field,translation_group=translation-group,append_only=append-only; name: Object Type Def; description: strata_kernel::ObjectTypeDef. A schema without retention, publication, language declarations or unique constraints reads and hashes as before. Fields. retention: Required when the type has a field with a personal declaration; otherwise the type takes the default rule of the tenant policy (PRV-356, D-6584). publication: The publication state and time of a content type (D-6592). language-field: The language field that holds the language of each record (D-6593). translation-group: Records of the type with the same value in this field are translations of one another (D-6593). unique: The composite unique constraints of the type (D-6558), changed by define-unique and remove-unique; left out while empty. searchable: The text fields of the type that the search index holds (D-7780); changed by set-searchable and clear-searchable, absent while none is declared, so a schema that declares none hashes as before. append-only: True once the type is declared append-only (D-8422): no update and no delete of a record of it is accepted by any path, and a declaration is never cleared; set by set-append-only, absent while false, so a schema that declares none hashes as before.").
derive $ObjectTypeDef :: [eq, cmp].
type $RoleDef :: RoleDef(id: adt(strata.types.RoleId, []), label: str).
note $RoleDef :: doc("type role-def; kind struct; wire snake_case; name: Role Def; description: strata_kernel::RoleDef.").
derive $RoleDef :: [eq, cmp].
type $Action :: Read() | Create() | Update() | Delete() | Manage().
note $Action :: doc("type action; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Read=unit:read,Create=unit:create,Update=unit:update,Delete=unit:delete,Manage=unit:manage; name: Action; description: strata_kernel::Action.").
derive $Action :: [eq, cmp].
type $Resource :: Object(value: adt(strata.types.ObjectTypeId, [])) | AnyObject() | Schema() | Members() | Ledger(unit: option(adt(strata.types.LedgerUnit, []))).
note $Resource :: doc("type resource; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Object=newtype:object,AnyObject=unit:any-object,Schema=unit:schema,Members=unit:members,Ledger=struct:ledger; name: Resource; description: strata_kernel::Resource. ledger is the ledger, or the ledger of one unit when unit is given: a policy over it permits read of accounts and entries, and its condition reads owner, pool, unit and scope of the account and amount, reason, caused_by and at of an entry (D-6550, LDG-1540).").
derive $Resource :: [eq, cmp].
type $PolicyDef :: PolicyDef(id: adt(strata.types.PolicyId, []), role: adt(strata.types.RoleId, []), resource: adt(strata.types.Resource, []), actions: set(adt(strata.types.Action, [])), condition: option(adt(strata.types.Expr, []))).
note $PolicyDef :: doc("type policy-def; kind struct; wire snake_case; optfields condition=required; name: Policy Def; description: strata_kernel::PolicyDef: actions is a BTreeSet<Action>.").
derive $PolicyDef :: [eq, cmp].
type $WorkflowTransition :: WorkflowTransition(name: str, from: str, to: str, guard: option(adt(strata.types.Expr, [])), set: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))).
note $WorkflowTransition :: doc("type workflow-transition; kind struct; wire snake_case; optfields guard=required; name: Workflow Transition; description: strata_kernel::WorkflowTransition.").
derive $WorkflowTransition :: [eq, cmp].
type $WorkflowDef :: WorkflowDef(id: adt(strata.types.WorkflowId, []), object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), initial: set(str), transitions: array(adt(strata.types.WorkflowTransition, []))).
note $WorkflowDef :: doc("type workflow-def; kind struct; wire snake_case; name: Workflow Def; description: strata_kernel::WorkflowDef: initial is a BTreeSet<String>.").
derive $WorkflowDef :: [eq, cmp].
type $OrderKey :: OrderKey(field: str, descending: bool).
note $OrderKey :: doc("type order-key; kind struct; wire snake_case; name: Order Key; description: strata_kernel::OrderKey.").
derive $OrderKey :: [eq, cmp].
type $QueryDef :: QueryDef(id: adt(strata.types.QueryId, []), object: adt(strata.types.ObjectTypeId, []), filter: option(adt(strata.types.Expr, [])), params: set(str), order: array(adt(strata.types.OrderKey, [])), limit: option(u32), aggregates: option(array(adt(strata.types.AggregateDef, []))), declared_fields: option(array(adt(strata.types.FieldId, []))), tree: option(adt(strata.types.TreeDef, []))).
note $QueryDef :: doc("type query-def; kind struct; wire snake_case; fields declared_fields=declared-fields; optfields filter=required,limit=required; name: Query Def; description: strata_kernel::QueryDef: params is a BTreeSet<String>. aggregates are the aggregates the query declares (AGG-001) and declared-fields the fields that a request filter or an aggregate may name (D-5060, CMS-165); both are absent in a query stored before aggregates and read as none. tree makes the query the descendants of a record (WG-5510), absent in a query stored before it.").
derive $QueryDef :: [eq, cmp].
type $TreeDef :: TreeDef(via: str, root: str, max_depth: u32).
note $TreeDef :: doc("type tree-def; kind struct; wire snake_case; fields max_depth=max-depth; name: Tree Def; description: strata_kernel::TreeDef (WG-5510): the descendants a named query reads. via is the single reference field of the query object type that names a record parent; root is the parameter whose value is the record the descendants are of; max-depth is the most levels below the root the query reads, at most 32 (MAX_TREE_DEPTH). The root is not returned. Each level is read by the pair index of via, ordered by $created_at, so a level costs one lookup per record of the level above. A record a reader may not read is not expanded, so the descendants of a hidden record are not returned. A tree deeper than max-depth, a cycle, or a record with more than 200 children is a refusal, never a silently shorter answer.").
derive $TreeDef :: [eq, cmp].
type $ArgSource :: Route(value: str) | Request(value: str) | Const(value: adt(strata.types.Value, [])) | Section(section: str, attribute: str) | Setting(value: adt(strata.types.SettingId, [])) | Principal().
note $ArgSource :: doc("type arg-source; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Route=newtype:route,Request=newtype:request,Const=newtype:const,Section=struct:section,Setting=newtype:setting,Principal=unit:principal; name: Arg Source; description: strata_kernel::ArgSource. principal: the argument is the reader's principal (null for the system and anonymous readers), and a view that holds one is individual to its reader (WG-5599). setting: the argument is the value of the setting resolved for the reader (SET-1540, D-6557); null when the tenant does not define it. The view that holds one depends on the revisions of the setting and on the class of the reader (SET-050, SET-053).").
derive $ArgSource :: [eq, cmp].
type $ViewSection :: ViewSection(query: adt(strata.types.QueryId, []), args: map(str, adt(strata.types.ArgSource, [])), include: array(adt(strata.types.FieldId, [])), markdown: array(adt(strata.types.FieldId, [])), single: bool, aggregate: option(adt(strata.types.AggregateId, [])), marks: option(map(str, adt(strata.types.RowMark, []))), joins: option(map(str, adt(strata.types.RowJoin, [])))).
note $ViewSection :: doc("type view-section; kind struct; wire snake_case; name: View Section; description: strata_kernel::ViewSection. aggregate names an aggregate of the query: the section then delivers its result for the reader in place of rows (D-5067, AGG-041). marks and joins decorate each row of a list section with reader-relative values, keyed by the row (WG-5599).").
derive $ViewSection :: [eq, cmp].
type $RowMark :: RowMark(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), key: str, args: option(map(str, adt(strata.types.ArgSource, [])))).
note $RowMark :: doc("type row-mark; kind struct; wire snake_case; name: Row Mark; description: strata_kernel::RowMark. A boolean per row of a section: true when the aggregate of the query, a count grouped by one reference field, holds a group for the row. The query takes the row ids as the list parameter named key, in batches of at most 16 (the bound of an in filter on an indexed field), and counts only the records the reader may read, so a mark of the reader is an exists over the reader's own records (WG-5599).").
derive $RowMark :: [eq, cmp].
type $RowJoin :: RowJoin(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), key: str, args: option(map(str, adt(strata.types.ArgSource, [])))).
note $RowJoin :: doc("type row-join; kind struct; wire snake_case; name: Row Join; description: strata_kernel::RowJoin. A grouped aggregate of another object type keyed by a reference to the section's rows: the aggregate groups by that reference field and by a second field, and each row receives its groups as a list of key and value, fetched in the same batches as a row mark and counting only the records the reader may read (WG-5599).").
derive $RowJoin :: [eq, cmp].
type $ViewDef :: ViewDef(id: adt(strata.types.ViewId, []), route: str, title: str, sections: map(str, adt(strata.types.ViewSection, []))).
note $ViewDef :: doc("type view-def; kind struct; wire snake_case; name: View Def; description: strata_kernel::ViewDef.").
derive $ViewDef :: [eq, cmp].
type $TenantSchema :: TenantSchema(version: adt(strata.types.SchemaVersion, []), objects: map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])), roles: map(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])), role_permissions: option(map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))), teams: option(map(adt(strata.types.TeamId, []), adt(strata.types.TeamDef, []))), invitations: option(map(adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, []))), policies: map(adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])), workflows: map(adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])), queries: map(adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])), views: map(adt(strata.types.ViewId, []), adt(strata.types.ViewDef, [])), triggers: option(map(adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, []))), automations: option(map(adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, []))), operations: option(map(adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, []))), settings: option(map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))), capabilities: option(map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))), ledger: option(adt(strata.types.LedgerDeclarations, [])), mail_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))), notice_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))), tokens: option(map(str, adt(strata.types.TokenDecl, []))), products: option(map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))), ui: option(map(str, adt(strata.types.UiElement, []))), scoped_roles: option(array(adt(strata.types.ScopedRole, []))), hold_rules: option(map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, []))), holds: option(map(adt(strata.types.HeldOperationId, []), adt(strata.types.HeldOperation, []))), separations: option(map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])))).
note $TenantSchema :: doc("type tenant-schema; kind struct; wire snake_case; fields role_permissions=role-permissions,mail_templates=mail-templates,notice_templates=notice-templates,scoped_roles=scoped-roles,hold_rules=hold-rules; name: Tenant Schema; description: strata_kernel::TenantSchema. separations holds the separations of duties the tenant declares beyond the platform's own (D-8482), changed by the schema changes define-separation and remove-separation, which raise the schema version; it is left out while empty. scoped-roles holds the role assignments narrowed by a scope predicate (D-8403); it changes through the intents assign-scoped-role, revoke-scoped-role and revoke-role, not through ChangeSchema, does not raise the schema version, and is left out while empty. hold-rules are the rules that hold a change for approval, changed by the schema changes define-hold-rule and remove-hold-rule (D-8400); holds are the held operations, which change through the intents file-hold and decide-hold and, like invitations, do not raise the schema version; both are left out while empty. ui holds the interface elements of the tenant by id (D-8250), changed by the schema changes define-ui-element and remove-ui-element; it is left out while empty. role-permissions, teams, invitations, triggers, automations and operations are left out while empty, so a schema without them reads and hashes as before, and a stored schema written before they existed decodes with none; a role without an entry in role-permissions grants none. Teams and invitations change through their own intents, not through ChangeSchema, and do not raise the schema version. Triggers, automations (D-6537) and tenant operations (D-6546) change through the schema changes define-trigger, remove-trigger, define-automation, remove-automation, define-operation and remove-operation, which raise the schema version; an automation id and a field workflow id never coincide (D-6521). ledger holds the units, pools and limits of the tenant ledger (ledger-declarations, D-5001, D-5005); it is left out while nothing is declared.").
derive $TenantSchema :: [eq, cmp].
type $Principal :: System() | Anonymous() | User(value: adt(strata.types.PrincipalId, [])).
note $Principal :: doc("type principal; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes System=unit:system,Anonymous=unit:anonymous,User=newtype:user; name: Principal; description: strata_kernel::Principal.").
derive $Principal :: [eq, cmp].
type $Record :: Record(id: adt(strata.types.RecordId, []), object: adt(strata.types.ObjectTypeId, []), version: u64, created_by: option(adt(strata.types.PrincipalId, [])), created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))).
note $Record :: doc("type record; kind struct; wire snake_case; fields created_by=created-by,created_at=created-at,updated_at=updated-at; optfields created_by=required; name: Record; description: strata_kernel::Record: one record of an object type.").
derive $Record :: [eq, cmp].
type $TenantState :: TenantState(id: adt(strata.types.TenantId, []), name: str, revision: adt(strata.types.StateRevision, []), next_record: u64, event_seq: u64, schema: adt(strata.types.TenantSchema, []), members: map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), records: map(adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))), setting_values: option(adt(strata.types.SettingValues, [])), ledger: option(adt(strata.types.LedgerState, [])), summaries: option(map(str, adt(strata.types.SummaryState, [])))).
note $TenantState :: doc("type tenant-state; kind struct; wire snake_case; fields next_record=next-record,event_seq=event-seq,setting_values=setting-values; shared schema=top,records=map_value.map_value,setting_values=option,summaries=option.map_value; name: Tenant State; description: strata_kernel::TenantState: summaries is the part of the maintained summaries the snapshot holds, by summary key (query.aggregate); it is left out while the tenant declares none (D-8707). members is BTreeMap<PrincipalId, BTreeSet<RoleId>>; the schema and every record are shared<T> (Arc<T>), so a new state shares what it did not change with the one before it. ledger is the part of the tenant ledger the snapshot holds (ledger-state); it is left out while the tenant has no account, so a state without one reads and hashes as before.").
derive $TenantState :: [eq, cmp].
type $StateNeed :: Record(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | ByField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: adt(strata.types.Value, [])) | AllOf(value: adt(strata.types.ObjectTypeId, [])) | PageOf(object: adt(strata.types.ObjectTypeId, []), after: option(adt(strata.types.RecordId, [])), limit: u32) | ByFields(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))) | Ledger(value: adt(strata.types.LedgerNeed, [])) | IndexPage(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), lower: adt(strata.types.IndexBound, []), upper: adt(strata.types.IndexBound, []), descending: bool, after: option(adt(strata.types.IndexPosition, [])), limit: u32) | PairPage(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: adt(strata.types.Value, []), order: str, descending: bool, after: option(adt(strata.types.IndexPosition, [])), limit: u32) | Summary(value: str).
note $StateNeed :: doc("type state-need; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Record=struct:record,ByField=struct:by-field,AllOf=newtype:all-of,PageOf=struct:page-of,ByFields=struct:by-fields,Ledger=newtype:ledger,IndexPage=struct:index-page,PairPage=struct:pair-page,Summary=newtype:summary; name: Need; description: strata_kernel::Need: summary is the state of one maintained summary, by its key query.aggregate (D-8707). A piece of state a decision or read needs. page-of is at most limit records of an object type with a record id above after, in id order (KRN-1286). by-fields is the records of an object type whose every named field holds its value: the one lookup of a composite unique constraint (D-6558, CMS-1557). index-page is at most limit records of an object type whose value of field is a single value (not null, not a list) between lower and upper, in the order of that value (reversed when descending) and then the record id ascending, after the position after: the candidates of a planned named query (KRN-2520, KRN-2525). pair-page is at most limit records of an object type whose value of field is the single value value, in the order of their value of the attribute order (a field, $created_at or $updated_at; a missing value is null, the least), reversed when descending, and then the record id ascending, after the position after: the candidates of a pair plan (KRN-2920, KRN-2921).").
derive $StateNeed :: [eq, cmp].
type $Coverage :: Complete() | Partial(value: set(adt(strata.types.StateNeed, []))).
note $Coverage :: doc("type coverage; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Complete=unit:complete,Partial=newtype:partial; name: Coverage; description: strata_kernel::Coverage: partial holds a BTreeSet<Need>.").
derive $Coverage :: [eq, cmp].
type $State :: State(tenant_id: adt(strata.types.TenantId, []), tenant: option(adt(strata.types.TenantState, [])), coverage: adt(strata.types.Coverage, [])).
note $State :: doc("type state; kind struct; wire snake_case; fields tenant_id=tenant-id; optfields tenant=required; shared tenant=option; name: State; description: strata_kernel::State: the snapshot a transition or read runs against.").
derive $State :: [eq, cmp].
type $AgentPolicy :: Direct() | Preview() | Approval() | Deny().
note $AgentPolicy :: doc("type agent-policy; kind enum; values direct,preview,approval,deny; name: agent-policy; description: What an operation does for an agent (D-8401, ADM-1606). direct: the call is decided as a person's call is, within the ceiling. preview: a dry run first, then the commit with the preview token the dry run returned; the kernel decides the commit as direct. approval: the call is filed as a held operation on behalf of the person the agent acts for, and applies only when a human approver decides it. deny: refused with agent-denied.").
derive $AgentPolicy :: [eq, cmp].
type $AgentCall :: AgentCall(agent: adt(strata.types.PrincipalId, []), scopes: array(str)).
note $AgentCall :: doc("type agent-call; kind struct; wire snake_case; name: Agent Call; description: strata_kernel::AgentCall (D-8401): the agent acting for the person of the context principal. agent is the principal id of the agent, agent:<client> for the client named by the act claim of its token, and scopes are the scopes of that token, each action:object or action:* with the action read, create, update or delete (TOK-003, TOK-004). A scope of any other action is an administration power and is refused with agent-admin-power (ADM-1607).").
derive $AgentCall :: [eq, cmp].
type $Context :: Context(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.Principal, []), session: option(adt(strata.types.SessionId, [])), now: adt(strata.types.Timestamp, []), correlation: str, verified_address: option(str), idempotency_key: option(str), language: option(adt(strata.types.LanguageTag, [])), hop: option(u32), agent: option(adt(strata.types.AgentCall, []))).
note $Context :: doc("type context; kind struct; wire snake_case; fields verified_address=verified-address,idempotency_key=idempotency-key; optfields session=required; name: Context; description: strata_kernel::Context: the explicit environment of a transition. verified-address is the address the shell has verified for the acting person (the signed-in account's verified address), filled by the shell and never by an intent or its caller; only the redemption of an invitation reads it (ADM-153). language is the language of the reader (D-6593). Fields. language: The language of the reader for this request, chosen by the gateway and never by an intent: the language the request names, else the setting of the person, else the Accept-Language header, else the default of the tenant (D-6593). hop is the hop count of the change (D-7202): absent or zero for a change of a person or a schedule, the hop of the run plus one for a change an automated step commits; the automation worker sets it, never an intent or its caller. Every event of the transition carries it, and a trigger declines a run past the hop limit (SCH-300). agent is present when an agent acts for the person the principal names: the gateway sets it from the act claim and the scope of the access token, never an intent or its caller (D-8401).").
derive $Context :: [eq, cmp].
type $ExistingData :: Reject() | Grandfather().
note $ExistingData :: doc("type existing-data; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Reject=unit:reject,Grandfather=unit:grandfather; name: Existing Data; description: strata_kernel::ExistingData: how a schema change treats records that do not conform.").
derive $ExistingData :: [eq, cmp].
type $SchemaChange :: DefineObject(id: adt(strata.types.ObjectTypeId, []), label: str) | DefineField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldDef, [])) | DefineRelationship(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), label: str, target: adt(strata.types.ObjectTypeId, []), on_delete: adt(strata.types.OnDelete, []), required: bool) | RemoveField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | DefineConstraint(object: adt(strata.types.ObjectTypeId, []), constraint: adt(strata.types.ConstraintDef, [])) | RemoveConstraint(object: adt(strata.types.ObjectTypeId, []), constraint: adt(strata.types.ConstraintId, [])) | DefineRole(value: adt(strata.types.RoleDef, [])) | DefineRolePermissions(role: adt(strata.types.RoleId, []), permissions: array(adt(strata.types.Permission, []))) | DefinePolicy(value: adt(strata.types.PolicyDef, [])) | RemovePolicy(value: adt(strata.types.PolicyId, [])) | DefineWorkflow(value: adt(strata.types.WorkflowDef, [])) | RemoveWorkflow(value: adt(strata.types.WorkflowId, [])) | DefineQuery(value: adt(strata.types.QueryDef, [])) | RemoveQuery(value: adt(strata.types.QueryId, [])) | DefineView(value: adt(strata.types.ViewDef, [])) | RemoveView(value: adt(strata.types.ViewId, [])) | DefineTrigger(value: adt(strata.types.TriggerDef, [])) | RemoveTrigger(value: adt(strata.types.TriggerId, [])) | DefineAutomation(value: adt(strata.types.AutomationDef, [])) | RemoveAutomation(value: adt(strata.types.WorkflowId, [])) | DefineOperation(value: adt(strata.types.TenantOperationDef, [])) | RemoveOperation(value: adt(strata.types.TenantOperationId, [])) | DefineUnique(object: adt(strata.types.ObjectTypeId, []), unique: adt(strata.types.UniqueDef, [])) | RemoveUnique(object: adt(strata.types.ObjectTypeId, []), unique: adt(strata.types.ConstraintId, [])) | DefineSetting(value: adt(strata.types.SettingDef, [])) | RemoveSetting(value: adt(strata.types.SettingId, [])) | DefineCapability(value: adt(strata.types.CapabilityDef, [])) | RemoveCapability(value: adt(strata.types.CapabilityName, [])) | DeclareLedgerUnit(value: adt(strata.types.LedgerUnitDecl, [])) | DeclareLedgerPool(value: adt(strata.types.LedgerPoolDecl, [])) | SetLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLedgerDefinition(value: adt(strata.types.LedgerDefinitionRef, [])) | SetRetention(object: adt(strata.types.ObjectTypeId, []), retention: adt(strata.types.RetentionRule, [])) | ClearRetention(object: adt(strata.types.ObjectTypeId, [])) | SetPublication(object: adt(strata.types.ObjectTypeId, []), publication: adt(strata.types.PublicationDef, [])) | ClearPublication(object: adt(strata.types.ObjectTypeId, [])) | SetLanguageField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | ClearLanguageField(object: adt(strata.types.ObjectTypeId, [])) | SetTranslationGroup(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | ClearTranslationGroup(object: adt(strata.types.ObjectTypeId, [])) | RemoveObject(id: adt(strata.types.ObjectTypeId, []), delete_records: bool) | RemoveRole(value: adt(strata.types.RoleId, [])) | DefineMailTemplate(value: adt(strata.types.MailTemplateDecl, [])) | RemoveMailTemplate(value: adt(strata.types.TemplateId, [])) | DefineNoticeTemplate(value: adt(strata.types.NoticeTemplateDecl, [])) | RemoveNoticeTemplate(value: adt(strata.types.TemplateId, [])) | DefineToken(value: adt(strata.types.TokenDecl, [])) | RemoveToken(value: str) | RecordProduct(value: adt(strata.types.InstalledProduct, [])) | RemoveProduct(value: adt(strata.types.ProductId, [])) | SetSearchable(object: adt(strata.types.ObjectTypeId, []), fields: array(adt(strata.types.FieldId, []))) | ClearSearchable(object: adt(strata.types.ObjectTypeId, [])) | SetAppendOnly(object: adt(strata.types.ObjectTypeId, [])) | RenameField(object: adt(strata.types.ObjectTypeId, []), from: adt(strata.types.FieldId, []), to: adt(strata.types.FieldId, [])) | MoveField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), via: adt(strata.types.FieldId, []), to_field: adt(strata.types.FieldId, [])) | RetypeField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), ty: adt(strata.types.FieldType, []), encode: adt(strata.types.Expr, []), decode: adt(strata.types.Expr, []), deprecation_ends: option(adt(strata.types.Timestamp, []))) | DefineUiElement(id: str, element: adt(strata.types.UiElement, [])) | RemoveUiElement(value: str) | DefineHoldRule(value: adt(strata.types.HoldRule, [])) | RemoveHoldRule(value: adt(strata.types.HoldRuleId, [])) | DefineSeparation(value: adt(strata.types.SeparationDef, [])) | RemoveSeparation(value: adt(strata.types.SeparationId, [])).
note $SchemaChange :: doc("type schema-change; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes DefineObject=struct:define-object,DefineField=struct:define-field,DefineRelationship=struct:define-relationship,RemoveField=struct:remove-field,DefineConstraint=struct:define-constraint,RemoveConstraint=struct:remove-constraint,DefineRole=newtype:define-role,DefineRolePermissions=struct:define-role-permissions,DefinePolicy=newtype:define-policy,RemovePolicy=newtype:remove-policy,DefineWorkflow=newtype:define-workflow,RemoveWorkflow=newtype:remove-workflow,DefineQuery=newtype:define-query,RemoveQuery=newtype:remove-query,DefineView=newtype:define-view,RemoveView=newtype:remove-view,DefineTrigger=newtype:define-trigger,RemoveTrigger=newtype:remove-trigger,DefineAutomation=newtype:define-automation,RemoveAutomation=newtype:remove-automation,DefineOperation=newtype:define-operation,RemoveOperation=newtype:remove-operation,DefineUnique=struct:define-unique,RemoveUnique=struct:remove-unique,DefineSetting=newtype:define-setting,RemoveSetting=newtype:remove-setting,DefineCapability=newtype:define-capability,RemoveCapability=newtype:remove-capability,DeclareLedgerUnit=newtype:declare-ledger-unit,DeclareLedgerPool=newtype:declare-ledger-pool,SetLedgerLimit=newtype:set-ledger-limit,RemoveLedgerDefinition=newtype:remove-ledger-definition,SetRetention=struct:set-retention,ClearRetention=struct:clear-retention,SetPublication=struct:set-publication,ClearPublication=struct:clear-publication,SetLanguageField=struct:set-language-field,ClearLanguageField=struct:clear-language-field,SetTranslationGroup=struct:set-translation-group,ClearTranslationGroup=struct:clear-translation-group,RemoveObject=struct:remove-object,RemoveRole=newtype:remove-role,DefineMailTemplate=newtype:define-mail-template,RemoveMailTemplate=newtype:remove-mail-template,DefineNoticeTemplate=newtype:define-notice-template,RemoveNoticeTemplate=newtype:remove-notice-template,DefineToken=newtype:define-token,RemoveToken=newtype:remove-token,RecordProduct=newtype:record-product,RemoveProduct=newtype:remove-product,SetSearchable=struct:set-searchable,ClearSearchable=struct:clear-searchable,SetAppendOnly=struct:set-append-only,RenameField=struct:rename-field,MoveField=struct:move-field,RetypeField=struct:retype-field,DefineUiElement=struct:define-ui-element,RemoveUiElement=newtype:remove-ui-element,DefineHoldRule=newtype:define-hold-rule,RemoveHoldRule=newtype:remove-hold-rule,DefineSeparation=newtype:define-separation,RemoveSeparation=newtype:remove-separation; fields DefineRelationship.on_delete=on-delete,RemoveObject.delete_records=delete-records,MoveField.to_field=to-field,RetypeField.deprecation_ends=deprecation-ends; name: Schema Change; description: strata_kernel::SchemaChange: one edit of a tenant schema. define-hold-rule and remove-hold-rule define (or replace) and remove a rule that holds a change for approval (D-8400); they raise the schema version. rename-field, move-field and retype-field are decided by the kernel alone (D-8212..D-8217): a rename and a move are adaptable and rewrite every dependent that reads the field (MIG-560, MIG-608), a retype is breaking and is accepted only where every dependent it reaches is pinned and decode undoes encode on the data (MIG-596, MIG-597). define-ui-element is define-or-replace of an interface element in tenant-schema.ui, and removing one that does not exist is refused (D-8250). define-trigger, define-automation and define-operation are define-or-replace; removing one that does not exist is refused, and an automation is not removed while a trigger names it (D-6539). define-unique and remove-unique add and remove a composite unique constraint of an object type (D-6558). declare-ledger-unit, declare-ledger-pool and set-ledger-limit are define-or-replace in tenant-schema.ledger and need the capability ledger-configure; remove-ledger-definition removes a unit or a pool that no account names, or a limit (LDG-1549, D-6554). define-separation and remove-separation define (or replace) and remove a separation of duties of the tenant; they need the capability separations-define and raise the schema version, and a definition that would give a principal both duties is refused with conflicting-roles (D-8482, ADM-1642).").
derive $SchemaChange :: [eq, cmp].
type $Intent :: CreateTenant(name: str, owner: adt(strata.types.PrincipalId, [])) | ChangeSchema(changes: array(adt(strata.types.SchemaChange, [])), expected_version: option(adt(strata.types.SchemaVersion, [])), existing: adt(strata.types.ExistingData, [])) | AssignRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | AssignScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, []), scope: adt(strata.types.Expr, [])) | RevokeRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | DefineTeam(team: adt(strata.types.TeamId, []), label: str) | AssignTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | RevokeTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | AddTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | RemoveTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | CreateInvitation(invitation: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, []))) | RedeemInvitation(invitation: adt(strata.types.InvitationId, [])) | RevokeInvitation(invitation: adt(strata.types.InvitationId, [])) | CreateRecord(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))) | UpdateRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), expected_version: option(u64)) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), expected_version: option(u64)) | EraseSubject(subject: adt(strata.types.PrincipalId, []), resume_object: option(adt(strata.types.ObjectTypeId, [])), resume_after: option(adt(strata.types.RecordId, [])), held_objects: array(adt(strata.types.ObjectTypeId, [])), addressed_invitations: array(adt(strata.types.InvitationId, []))) | WriteSetting(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), team: option(adt(strata.types.TeamId, [])), value: option(adt(strata.types.Value, [])), expected_revision: u64) | InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), idempotency_key: str) | PostLedger(postings: array(adt(strata.types.LedgerPostingRequest, []))) | PostLedgerTransaction(transaction: adt(strata.types.LedgerTransaction, [])) | ExpireLedger(unit: adt(strata.types.LedgerUnit, []), cutoff: adt(strata.types.Timestamp, [])) | ExpireRecords(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))) | RefreshComputed(object: adt(strata.types.ObjectTypeId, []), after: option(adt(strata.types.RecordId, []))) | FileHold(change: adt(strata.types.HeldChange, []), approver: adt(strata.types.CapabilityName, []), on_behalf_of: option(adt(strata.types.PrincipalId, []))) | DecideHold(hold: adt(strata.types.HeldOperationId, []), decision: adt(strata.types.HoldDecision, []), read_revision: u64, reason: option(str)) | RevokeScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, [])).
note $Intent :: doc("type intent; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes CreateTenant=struct:create-tenant,ChangeSchema=struct:change-schema,AssignRole=struct:assign-role,AssignScopedRole=struct:assign-scoped-role,RevokeRole=struct:revoke-role,DefineTeam=struct:define-team,AssignTeamRole=struct:assign-team-role,RevokeTeamRole=struct:revoke-team-role,AddTeamMember=struct:add-team-member,RemoveTeamMember=struct:remove-team-member,CreateInvitation=struct:create-invitation,RedeemInvitation=struct:redeem-invitation,RevokeInvitation=struct:revoke-invitation,CreateRecord=struct:create-record,UpdateRecord=struct:update-record,DeleteRecord=struct:delete-record,EraseSubject=struct:erase-subject,WriteSetting=struct:write-setting,InvokeOperation=struct:invoke-operation,PostLedger=struct:post-ledger,PostLedgerTransaction=struct:post-ledger-transaction,ExpireLedger=struct:expire-ledger,ExpireRecords=struct:expire-records,RefreshComputed=struct:refresh-computed,FileHold=struct:file-hold,DecideHold=struct:decide-hold,RevokeScopedRole=struct:revoke-scoped-role; fields ChangeSchema.expected_version=expected-version,UpdateRecord.expected_version=expected-version,DeleteRecord.expected_version=expected-version,EraseSubject.resume_object=resume-object,EraseSubject.resume_after=resume-after,EraseSubject.held_objects=held-objects,EraseSubject.addressed_invitations=addressed-invitations,WriteSetting.expected_revision=expected-revision,InvokeOperation.idempotency_key=idempotency-key,FileHold.on_behalf_of=on-behalf-of,DecideHold.read_revision=read-revision; optfields ChangeSchema.expected_version=required,UpdateRecord.expected_version=required,DeleteRecord.expected_version=required,EraseSubject.resume_object=required,EraseSubject.resume_after=required,WriteSetting.team=required,WriteSetting.value=required,RefreshComputed.after=required,FileHold.on_behalf_of=required,DecideHold.reason=required; name: Intent; description: strata_kernel::Intent: file-hold files a change as a held operation without a rule naming it, for a caller that holds a change for its own reason (an agent whose call needs approval, D-8400); the filer is its requester, and the change is filed only if it would be accepted now. decide-hold approves or rejects a held operation, naming the revision of the hold the decision read (D-8406). one request to change a tenant. write-setting sets (with a value) or removes (without one) the override of a setting at the tenant, a team or the person of the caller, against the revision the caller read it at (D-5044, D-5045). expire-ledger expires the credits of the buckets of a unit that started at or before cutoff, for at most one hundred accounts (D-6553, contract expire-ledger-credits); the system or a holder of ledger-configure decides it, and its answer lists the postings it made. strata_kernel::Intent: revoke-scoped-role takes away the one scoped assignment of a role that a principal holds on an object type, and refuses with invalid-intent when there is none (ADM-1643); revoke-role still takes the role with every scoped assignment of it.").
derive $Intent :: [eq, cmp].
type $Check :: Check(rule: str, passed: bool, detail: str).
note $Check :: doc("type check; kind struct; wire snake_case; name: Check; description: strata_kernel::Check: one evaluated rule.").
derive $Check :: [eq, cmp].
type $ErrorKind :: TenantMismatch() | TenantExists() | TenantNotFound() | Unauthorized() | UnknownObject() | UnknownField() | UnknownRecord() | UnknownRole() | UnknownQuery() | TypeMismatch() | MissingRequired() | ConstraintViolated() | UniqueViolated() | DanglingReference() | StillReferenced() | WorkflowViolation() | VersionConflict() | SchemaConflict() | InvalidSchema() | MigrationRejected() | InsufficientState() | Evaluation() | InvalidIntent() | LimitExceeded() | IdempotencyMismatch() | SelfAction() | LastOwner() | ConflictingRoles() | ScopeUnknownField() | ViewReadOnly() | AudienceNotPermitted() | ApproverPermission() | HoldExpired() | StaleHold() | AgentCeilingDenies() | AgentDenied() | AgentAdminPower() | AppendOnly().
note $ErrorKind :: doc("type error-kind; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes TenantMismatch=unit:tenant-mismatch,TenantExists=unit:tenant-exists,TenantNotFound=unit:tenant-not-found,Unauthorized=unit:unauthorized,UnknownObject=unit:unknown-object,UnknownField=unit:unknown-field,UnknownRecord=unit:unknown-record,UnknownRole=unit:unknown-role,UnknownQuery=unit:unknown-query,TypeMismatch=unit:type-mismatch,MissingRequired=unit:missing-required,ConstraintViolated=unit:constraint-violated,UniqueViolated=unit:unique-violated,DanglingReference=unit:dangling-reference,StillReferenced=unit:still-referenced,WorkflowViolation=unit:workflow-violation,VersionConflict=unit:version-conflict,SchemaConflict=unit:schema-conflict,InvalidSchema=unit:invalid-schema,MigrationRejected=unit:migration-rejected,InsufficientState=unit:insufficient-state,Evaluation=unit:evaluation,InvalidIntent=unit:invalid-intent,LimitExceeded=unit:limit-exceeded,IdempotencyMismatch=unit:idempotency-mismatch,SelfAction=unit:self-action,LastOwner=unit:last-owner,ConflictingRoles=unit:conflicting-roles,ScopeUnknownField=unit:scope-unknown-field,ViewReadOnly=unit:view-read-only,AudienceNotPermitted=unit:audience-not-permitted,ApproverPermission=unit:approver-permission,HoldExpired=unit:hold-expired,StaleHold=unit:stale-hold,AgentCeilingDenies=unit:agent-ceiling-denies,AgentDenied=unit:agent-denied,AgentAdminPower=unit:agent-admin-power,AppendOnly=unit:append-only; name: Error Kind; description: strata_kernel::ErrorKind. self-action refuses an invocation by a principal on a record that names that principal as its subject, and a posting of an adjustment or a reversal to the account of its own actor (ADM-1613, ADM-1629), and a decision on a held operation by its requester or by the person the change acts for (ADM-1602). last-owner refuses a change that would leave the tenant with no principal holding the owner role (ADM-1624). conflicting-roles refuses an assignment that would give one principal two duties the platform keeps apart (ADM-1630). scope-unknown-field refuses a scoped role assignment whose predicate names a field the object type does not declare (ADM-1611). view-read-only: a write that names a view (ADM-1612). audience-not-permitted: a subscription to events the subscriber has no audience for (ADM-1632). approver-permission: the decider of a held operation does not hold its approver capability, or is not a signed-in person (ADM-1602). hold-expired: the hold was not decided within seven days (ADM-1603). stale-hold: the frozen change no longer applies as it was read, or the requester no longer holds its authority (ADM-1604). A decision that lost a race is version-conflict (ADM-1614). agent-ceiling-denies: an agent call outside the intersection of its ceiling, the current grants of the person it acts for and the scope of its token (ADM-1605). agent-denied: an agent call to an operation whose agent policy is deny (ADM-1606). agent-admin-power: an agent holds, or would hold, an administration capability, in its ceiling or in its token scope (ADM-1607).").
derive $ErrorKind :: [eq, cmp].
type $DomainError :: DomainError(kind: adt(strata.types.ErrorKind, []), message: str, evidence: array(adt(strata.types.Check, [])), missing: option(adt(strata.types.StateNeed, []))).
note $DomainError :: doc("type domain-error; kind struct; wire snake_case; optfields missing=required; name: Domain Error; description: strata_kernel::DomainError: a rejection with the checks that led to it.").
derive $DomainError :: [eq, cmp].
type $DeltaOp :: CreateTenant(name: str) | PutSchema(value: adt(strata.types.TenantSchema, [])) | PutMember(principal: adt(strata.types.PrincipalId, []), roles: set(adt(strata.types.RoleId, []))) | PutRecord(value: adt(strata.types.Record, [])) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | PutSettingOverride(value: adt(strata.types.SettingOverride, [])) | DeleteSettingOverride(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str) | PutSettingRevision(setting: adt(strata.types.SettingId, []), revision: u64) | Ledger(value: adt(strata.types.LedgerDelta, [])) | Summary(value: adt(strata.types.SummaryDelta, [])).
note $DeltaOp :: doc("type delta-op; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes CreateTenant=struct:create-tenant,PutSchema=newtype:put-schema,PutMember=struct:put-member,PutRecord=newtype:put-record,DeleteRecord=struct:delete-record,PutSettingOverride=newtype:put-setting-override,DeleteSettingOverride=struct:delete-setting-override,PutSettingRevision=struct:put-setting-revision,Ledger=newtype:ledger,Summary=newtype:summary; shared PutSchema.value=top,PutRecord.value=top; name: Delta Op; description: strata_kernel::DeltaOp: one change to a tenant state; roles is a BTreeSet<RoleId>. ledger is a change to the tenant ledger (ledger-delta). summary is a change to a maintained summary (summary-delta, D-8707).").
derive $DeltaOp :: [eq, cmp].
type $StateDelta :: StateDelta(tenant: adt(strata.types.TenantId, []), base_revision: option(adt(strata.types.StateRevision, [])), new_revision: adt(strata.types.StateRevision, []), next_record: u64, event_seq: u64, ops: array(adt(strata.types.DeltaOp, []))).
note $StateDelta :: doc("type state-delta; kind struct; wire snake_case; fields base_revision=base-revision,new_revision=new-revision,next_record=next-record,event_seq=event-seq; optfields base_revision=required; name: State Delta; description: strata_kernel::StateDelta: the logical change of one accepted transition.").
derive $StateDelta :: [eq, cmp].
type $EventBody :: TenantCreated(name: str) | SchemaChanged(version: adt(strata.types.SchemaVersion, []), summary: array(str), grandfathered: u64) | MemberChanged(principal: adt(strata.types.PrincipalId, []), roles: set(adt(strata.types.RoleId, []))) | RecordCreated(record: adt(strata.types.Record, [])) | RecordUpdated(before: adt(strata.types.Record, []), after: adt(strata.types.Record, []), transitions: option(map(adt(strata.types.WorkflowId, []), str))) | RecordDeleted(before: adt(strata.types.Record, [])) | AutomationSuspended(automation: adt(strata.types.WorkflowId, []), definer: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | SettingChanged(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str) | LedgerEntryPosted(account: adt(strata.types.LedgerAccountId, []), owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), amount: adt(strata.types.LedgerAmount, []), balance: adt(strata.types.LedgerAmount, []), balance_before: adt(strata.types.LedgerAmount, []), entry_sequence: u64, reason: str).
note $EventBody :: doc("type event-body; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes TenantCreated=struct:tenant-created,SchemaChanged=struct:schema-changed,MemberChanged=struct:member-changed,RecordCreated=struct:record-created,RecordUpdated=struct:record-updated,RecordDeleted=struct:record-deleted,AutomationSuspended=struct:automation-suspended,SettingChanged=struct:setting-changed,LedgerEntryPosted=struct:ledger-entry-posted; fields LedgerEntryPosted.balance_before=balance-before,LedgerEntryPosted.entry_sequence=entry-sequence; shared RecordCreated.record=top,RecordUpdated.before=top,RecordUpdated.after=top,RecordDeleted.before=top; name: Event Body; description: strata_kernel::EventBody: the body of a domain event; roles is a BTreeSet<RoleId>. ledger-entry-posted is one entry recorded in an account (LDG-010, D-5008); owner is personal and is never logged.").
derive $EventBody :: [eq, cmp].
type $DomainEvent :: DomainEvent(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), at: adt(strata.types.Timestamp, []), principal: adt(strata.types.Principal, []), correlation: str, body: adt(strata.types.EventBody, [])).
note $DomainEvent :: doc("type domain-event; kind struct; wire snake_case; name: Domain Event; description: strata_kernel::DomainEvent: a fact about an accepted transition; its sequence is gapless per tenant.").
derive $DomainEvent :: [eq, cmp].
type $Effect :: Publish(seq: u64) | RevokeSessions(principal: adt(strata.types.PrincipalId, [])) | StartAutomation(value: adt(strata.types.AutomationStart, [])) | DeclineAutomation(value: adt(strata.types.AutomationDecline, [])).
note $Effect :: doc("type effect; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Publish=struct:publish,RevokeSessions=struct:revoke-sessions,StartAutomation=newtype:start-automation,DeclineAutomation=newtype:decline-automation; name: Effect; description: strata_kernel::Effect: something the adapters do after commit. start-automation and decline-automation are the outcome of a trigger that matched an event of the transition (D-7200): the automation worker creates the job of the run, or writes the declined exception record, in the commit of the transition (SCH-004, SCH-1532).").
derive $Effect :: [eq, cmp].
type $Output :: Tenant() | Schema(version: adt(strata.types.SchemaVersion, [])) | Member() | Record(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64) | Deleted(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | Erased(changed: array(adt(strata.types.ErasedRecord, [])), member_removed: bool, teams: array(adt(strata.types.TeamId, [])), invitations: array(adt(strata.types.InvitationId, [])), not_erased: array(str), more: bool, next_object: option(adt(strata.types.ObjectTypeId, [])), next_after: option(adt(strata.types.RecordId, []))) | Refreshed(changed: u64, more: bool, next_after: option(adt(strata.types.RecordId, []))) | Setting(setting: adt(strata.types.SettingId, []), revision: u64) | Operation(operation: adt(strata.types.TenantOperationId, []), created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, [])), entries: array(adt(strata.types.LedgerEntry, []))) | LedgerPosted(results: array(adt(strata.types.LedgerPostingResult, []))) | Expired(object: adt(strata.types.ObjectTypeId, []), deleted: array(adt(strata.types.RecordId, [])), kept: array(str)) | Held(hold: adt(strata.types.HeldOperationId, []), approver: adt(strata.types.CapabilityName, []), expires_at: adt(strata.types.Timestamp, [])) | HoldDecided(hold: adt(strata.types.HeldOperationId, []), state: adt(strata.types.HoldState, []), revision: u64).
note $Output :: doc("type output; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Tenant=unit:tenant,Schema=struct:schema,Member=unit:member,Record=struct:record,Deleted=struct:deleted,Erased=struct:erased,Refreshed=struct:refreshed,Setting=struct:setting,Operation=struct:operation,LedgerPosted=struct:ledger-posted,Expired=struct:expired,Held=struct:held,HoldDecided=struct:hold-decided; fields Erased.member_removed=member-removed,Erased.not_erased=not-erased,Erased.next_object=next-object,Erased.next_after=next-after,Refreshed.next_after=next-after,Held.expires_at=expires-at; optfields Erased.next_object=required,Erased.next_after=required,Refreshed.next_after=required; name: Output; description: strata_kernel::Output: what an accepted transition tells its caller. held is the answer of an intent that a hold rule holds, or of file-hold: nothing was changed, and the change waits for a decision by a holder of approver (D-8400). hold-decided is the answer of decide-hold: the state the hold is now in and its new revision. operation is the output of an accepted invocation of a tenant operation: the records its steps created, the other records they changed and the records they deleted, each once in step order, and the ledger entries its postings made (OPR-1541).").
derive $Output :: [eq, cmp].
type $TransitionResult :: TransitionResult(delta: adt(strata.types.StateDelta, []), events: array(adt(strata.types.DomainEvent, [])), effects: array(adt(strata.types.Effect, [])), evidence: array(adt(strata.types.Check, [])), output: adt(strata.types.Output, [])).
note $TransitionResult :: doc("type transition-result; kind struct; wire snake_case; name: Transition Result; description: strata_kernel::Transition: the result of an accepted transition.").
derive $TransitionResult :: [eq, cmp].
type $ReadRequest :: Named(query: adt(strata.types.QueryId, []), params: map(str, adt(strata.types.Value, [])), page_size: option(u32), cursor: option(adt(strata.types.PageCursor, []))) | Records(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))).
note $ReadRequest :: doc("type read-request; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Named=struct:named,Records=struct:records; fields Named.page_size=page-size; name: Read Request; description: strata_kernel::ReadRequest.").
derive $ReadRequest :: [eq, cmp].
type $ReadResult :: ReadResult(rows: array(adt(strata.types.Record, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), next: option(adt(strata.types.PageCursor, [])), depths: option(array(u32))).
note $ReadResult :: doc("type read-result; kind struct; wire snake_case; fields schema_version=schema-version; shared rows=list; name: Read Result; description: strata_kernel::ReadResult. depths is, for a descendants query (WG-5510), the level of each row below its root, in row order; absent for every other query.").
derive $ReadResult :: [eq, cmp].
type $Subject :: Subject(old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, []))).
note $Subject :: doc("type subject; kind struct; wire kebab-case; optfields old=required,new=required; name: Subject; description: strata_kernel::rules::Subject: the records a policy condition may read; record is old, else new.").
derive $Subject :: [eq, cmp].
type $PolicyOutcome :: Owner() | Unconditional() | Held() | IsFalse() | IsNull() | Failed() | NoPolicy() | HeldWithScope().
note $PolicyOutcome :: doc("type policy-outcome; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes Owner=unit:owner,Unconditional=unit:unconditional,Held=unit:held,IsFalse=unit:is-false,IsNull=unit:is-null,Failed=unit:failed,NoPolicy=unit:no-policy,HeldWithScope=unit:held-with-scope; name: Policy outcome; description: Why a policy check of rules.rs authorize passed or failed; it fixes the kernel check detail: owner and unconditional \"<what>\"; held \"<what> where <condition>\"; held-with-scope \"<what> where <condition> and <scope>\", the grant of a policy of a role held through a scope (D-8403); is-false and is-null \"<condition> is false\" / \"is null\"; failed \"<condition>: <evaluation error>\"; no-policy \"no policy grants <what>\".").
derive $PolicyOutcome :: [eq, cmp].
type $PolicyCheck :: PolicyCheck(rule: str, passed: bool, what: str, outcome: adt(strata.types.PolicyOutcome, []), condition: option(adt(strata.types.Expr, [])), scope: option(adt(strata.types.Expr, []))).
note $PolicyCheck :: doc("type policy-check; kind struct; wire kebab-case; optfields condition=required,scope=required; name: Policy check; description: One check of rules.rs authorize: the kernel Check (rule, passed) with the parts its detail is printed from (what, the outcome, the condition and, for a role held through a scope, the scope) instead of the printed detail; see policy-outcome.").
derive $PolicyCheck :: [eq, cmp].
type $PolicyProgress :: PolicyProgress(granted: option(adt(strata.types.PolicyCheck, [])), checks: array(adt(strata.types.PolicyCheck, [])), needed: option(adt(strata.types.StateNeed, []))).
note $PolicyProgress :: doc("type policy-progress; kind struct; wire kebab-case; optfields granted=required,needed=required; name: Policy progress; description: The state of the policy loop of rules.rs authorize: the check that granted, once one has, and the failed checks so far. needed is the first record a condition that failed to evaluate needs and the snapshot does not cover (rules.rs authorize_needing).").
derive $PolicyProgress :: [eq, cmp].
type $PolicyDecision :: PolicyDecision(allowed: bool, checks: array(adt(strata.types.PolicyCheck, [])), needed: option(adt(strata.types.StateNeed, []))).
note $PolicyDecision :: doc("type policy-decision; kind struct; wire kebab-case; optfields needed=required; name: Policy decision; description: The (bool, Vec<Check>, Option<Need>) that rules.rs authorize_needing returns: whether the action is allowed, the checks, and the record a failed condition needs that the snapshot does not cover; authorize drops the need.").
derive $PolicyDecision :: [eq, cmp].
type $TenantFileState :: Active() | Provisioning() | Deleting().
note $TenantFileState :: doc("type tenant-file-state; kind enum; values active,provisioning,deleting; name: Tenant file state; description: The state of a tenant in the SQLite control database: active; provisioning (an install has made its first commit and not its last: it loads as absent, and the next start of the backend or open of the tenant removes it); or deleting (its file is being removed; it loads as absent, and the next open finishes the removal).").
derive $TenantFileState :: [eq, cmp].
type $ValidationFailure :: ValidationFailure(check: adt(strata.types.Check, []), kind: adt(strata.types.ErrorKind, [])).
note $ValidationFailure :: doc("type validation-failure; kind struct; wire kebab-case; name: Validation failure; description: strata_kernel rules.rs Failure: a failed check together with the error it maps to.").
derive $ValidationFailure :: [eq, cmp].
type $ValidationOutcome :: ValidationOutcome(passed: array(adt(strata.types.Check, [])), failed: array(adt(strata.types.ValidationFailure, []))).
note $ValidationOutcome :: doc("type validation-outcome; kind struct; wire kebab-case; name: Validation outcome; description: strata_kernel rules.rs Validation: the outcome of validating one record against a schema.").
derive $ValidationOutcome :: [eq, cmp].
type $Rejection :: Rejected(error: adt(strata.types.DomainError, [])).
note $Rejection :: doc("type rejection; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes Rejected=newtype:rejected; name: Rejection; description: A kernel DomainError as the failure of a function (functions fail with a union): Result<_, DomainError> is a function that fails with rejection.rejected.").
derive $Rejection :: [eq, cmp].
type $ExprEnv :: ExprEnv(record: option(map(str, adt(strata.types.Value, []))), old: option(map(str, adt(strata.types.Value, []))), new: option(map(str, adt(strata.types.Value, []))), param: map(str, adt(strata.types.Value, [])), now: adt(strata.types.Value, []), principal: adt(strata.types.Value, []), has_role: array(str)).
note $ExprEnv :: doc("type expr-env; kind struct; wire kebab-case; optfields record=required,old=required,new=required; name: Expression environment; description: strata_kernel expr.rs Env as the environment of eval(tenant-rule-language, ...): one field per scope of the language. record, old and new are a record's fields and system attributes ($id, $version, $created_by, $created_at, $updated_at), null when there is no record; param the supplied parameters; now a time value; principal the acting user's id as a string, or null; has_role the roles held. The kernel's lookup (following a reference) has no field: see the report of WG-4937.").
derive $ExprEnv :: [eq, cmp].
type $ExprCheckEnv :: ExprCheckEnv(fields: map(str, str), params: array(str), roles: array(str)).
note $ExprCheckEnv :: doc("type expr-check-env; kind struct; wire kebab-case; name: Expression check environment; description: strata_kernel expr.rs TypeEnv as the environment of check(tenant-rule-language, ...): the shape of each field at the definition site (str, int, bool, time, ref, list), the declared parameters and roles. TypeEnv.objects (for checking a reference hop) has no field: check gives a hop the any shape.").
derive $ExprCheckEnv :: [eq, cmp].
type $DefaultsOutcome :: DefaultsOutcome(values: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), evidence: array(adt(strata.types.Check, []))).
note $DefaultsOutcome :: doc("type defaults-outcome; kind struct; wire kebab-case; name: Defaults outcome; description: The field values create_record goes on with after applying defaults (transition.rs), and the draft evidence with a default: check per applied default.").
derive $DefaultsOutcome :: [eq, cmp].
type $RouteScan :: RouteScan(problems: array(str), routes: array(str)).
note $RouteScan :: doc("type route-scan; kind struct; wire kebab-case; name: Route scan; description: schema.rs problems: the problems found so far over the views, and the routes already taken.").
derive $RouteScan :: [eq, cmp].
type $JsonNumber :: PosInt(value: u64) | NegInt(value: i64) | Float(value: f64).
note $JsonNumber :: doc("type json-number; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes PosInt=newtype:pos-int,NegInt=newtype:neg-int,Float=newtype:float; name: JSON number; description: serde_json::Number: a non-negative integer, a negative integer or a float, as serde_json holds it.").
derive $JsonNumber :: [eq, cmp].
type $PlainJson :: Null() | Bool(value: bool) | Number(value: adt(strata.types.JsonNumber, [])) | String(value: str) | Array(value: array(adt(strata.types.PlainJson, []))) | Object(value: map(str, adt(strata.types.PlainJson, []))).
note $PlainJson :: doc("type plain-json; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Null=unit:null,Bool=newtype:bool,Number=newtype:number,String=newtype:string,Array=newtype:array,Object=newtype:object; name: Plain JSON; description: serde_json::Value: the plain JSON clients send for field values (substrate plain.rs). An object is a BTreeMap, as serde_json without preserve_order holds it.").
derive $PlainJson :: [eq, cmp].
type $PlainError :: Message(text: str).
note $PlainError :: doc("type plain-error; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes Message=newtype:message; name: Plain conversion error; description: The Err(String) of substrate plain.rs coerce and coerce_fields.").
derive $PlainError :: [eq, cmp].
type $Draft :: Draft(tenant: adt(strata.types.TenantState, []), ctx: adt(strata.types.Context, []), coverage: adt(strata.types.Coverage, []), ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), effects: array(adt(strata.types.Effect, [])), evidence: array(adt(strata.types.Check, [])), next_record: u64).
note $Draft :: doc("type draft; kind struct; wire kebab-case; fields next_record=next-record; name: Draft; description: transition.rs Draft: what one transition has gathered so far. The kernel's Lookup is the tenant with the coverage.").
derive $Draft :: [eq, cmp].
type $Decided :: Decided(draft: adt(strata.types.Draft, []), output: adt(strata.types.Output, [])).
note $Decided :: doc("type decided; kind struct; wire kebab-case; name: Decided intent; description: What a per-intent function of transition.rs leaves: the draft it filled and the Output it answers.").
derive $Decided :: [eq, cmp].
type $ScopeProblem :: ScopeProblem(kind: adt(strata.types.ErrorKind, []), message: str).
note $ScopeProblem :: doc("type scope-problem; kind struct; wire kebab-case; name: Scope problem; description: scoped.rs predicate_problem: why a predicate is not one over the records of an object type, as the error kind and the message the refusal carries (D-8403).").
derive $ScopeProblem :: [eq, cmp].
type $DutyPair :: DutyPair(key: str, message: str).
note $DutyPair :: doc("type duty-pair; kind struct; wire kebab-case; name: Duty pair; description: duties.rs Pair: one principal who holds the two capabilities of one separation, named by key (the principal, the separation and its two capabilities) and by the sentence a refusal gives (D-8405, D-8482).").
derive $DutyPair :: [eq, cmp].
type $SchemaStep :: SchemaStep(schema: adt(strata.types.TenantSchema, []), line: str).
note $SchemaStep :: doc("type schema-step; kind struct; wire kebab-case; name: Schema step; description: transition.rs apply_change: the working copy after one change and the line that describes it.").
derive $SchemaStep :: [eq, cmp].
type $SchemaProblem :: Problem(text: str).
note $SchemaProblem :: doc("type schema-problem; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes Problem=newtype:problem; name: Schema change problem; description: The Err(String) of transition.rs apply_change.").
derive $SchemaProblem :: [eq, cmp].
type $MigrationProgress :: MigrationProgress(schema: adt(strata.types.TenantSchema, []), summary: array(str), evidence: array(adt(strata.types.Check, []))).
note $MigrationProgress :: doc("type migration-progress; kind struct; wire kebab-case; name: Migration progress; description: transition.rs plan_migration, the loop over the changes: the working copy, the summary and the evidence so far.").
derive $MigrationProgress :: [eq, cmp].
type $WorkflowSearch :: WorkflowSearch(fired: option(adt(strata.types.WorkflowTransition, [])), refused: array(str)).
note $WorkflowSearch :: doc("type workflow-search; kind struct; wire kebab-case; optfields fired=required; name: Workflow search; description: transition.rs update_record, the loop over a workflow's transitions: the one that fired, if any, and why the others were refused.").
derive $WorkflowSearch :: [eq, cmp].
type $WorkflowOutcome :: WorkflowOutcome(draft: adt(strata.types.Draft, []), candidate: adt(strata.types.Record, [])).
note $WorkflowOutcome :: doc("type workflow-outcome; kind struct; wire kebab-case; name: Workflow outcome; description: transition.rs update_record after one workflow: the draft and the candidate with the fired transition's assignments.").
derive $WorkflowOutcome :: [eq, cmp].
type $Referrer :: Referrer(object: adt(strata.types.ObjectTypeDef, []), field: adt(strata.types.FieldDef, []), is_list: bool, on_delete: adt(strata.types.OnDelete, [])).
note $Referrer :: doc("type referrer; kind struct; wire kebab-case; fields is_list=is-list,on_delete=on-delete; name: Referrer; description: schema.rs TenantSchema::referrers: a reference field that points at an object type, with whether it is a list and what deleting the target does.").
derive $Referrer :: [eq, cmp].
type $EventNumbering :: EventNumbering(events: array(adt(strata.types.DomainEvent, [])), next: u64).
note $EventNumbering :: doc("type event-numbering; kind struct; wire kebab-case; name: Event numbering; description: transition.rs Draft::finish: the events numbered so far and the next sequence number.").
derive $EventNumbering :: [eq, cmp].
type $Mutation :: Create(object: str, fields: map(str, adt(strata.types.PlainJson, []))) | Update(object: str, id: u64, fields: map(str, adt(strata.types.PlainJson, [])), expected_version: option(u64)) | Delete(object: str, id: u64, expected_version: option(u64)).
note $Mutation :: doc("type mutation; kind union; encoding tag=internal tagField=op variantCase=snake_case; wire snake_case; shapes Create=struct:create,Update=struct:update,Delete=struct:delete; fields Update.expected_version=expected-version,Delete.expected_version=expected-version; name: Mutation; description: strata_protocol::api::Mutation: a record mutation with plain JSON field values, the body of POST /api/records ({\"op\": \"create\" | \"update\" | \"delete\", object, id, fields, expected_version}); the backend coerces the fields by field type. The fields are plain-json, which the function language can take apart; on the wire they are raw JSON, which plain-json's external encoding is not (a gap of WG-4939: plain-json needs an untagged encoding).").
derive $Mutation :: [eq, cmp].
type $MutationReply :: MutationReply(object: str, id: u64, version: option(u64), revision: u64, event_seq: u64, checks_passed: u64).
note $MutationReply :: doc("type mutation-reply; kind struct; wire snake_case; fields event_seq=event-seq,checks_passed=checks-passed; name: Mutation Reply; description: strata_protocol::api::MutationReply: what an accepted record mutation answers. version is absent after a delete; event-seq is the tenant event sequence after the change; checks-passed counts the evidence of the transition.").
derive $MutationReply :: [eq, cmp].
type $AcceptedIntent :: AcceptedIntent(intent: adt(strata.types.Intent, []), transition: adt(strata.types.TransitionResult, []), reply: option(adt(strata.types.MutationReply, []))).
note $AcceptedIntent :: doc("type accepted-intent; kind struct; wire snake_case; name: Accepted Intent; description: What a decision of execute-intent and mutate-record hands its commit (commit-accepted, CT-262): the intent and the transition the kernel accepted, which storage-api Commit::of turns into the commit, and the record reply when the transition changed a record.").
derive $AcceptedIntent :: [eq, cmp].
type $ExecuteFailure :: Domain(value: adt(strata.types.DomainError, [])) | InsufficientState(value: adt(strata.types.StateNeed, [])).
note $ExecuteFailure :: doc("type execute-failure; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes Domain=newtype:domain,InsufficientState=newtype:insufficient-state; name: Execute Failure; description: Why a decision of execute-intent or execute-read did not go through: the kernel rejected it, or the snapshot lacked a need, which the derivation loads before deciding again (storage-api execute and query).").
derive $ExecuteFailure :: [eq, cmp].
type $ApiFailure :: Refused(value: adt(strata.types.ApiError, [])) | InsufficientState(value: adt(strata.types.StateNeed, [])).
note $ApiFailure :: doc("type api-failure; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes Refused=newtype:refused,InsufficientState=newtype:insufficient-state; name: Api Failure; description: Why a decision of mutate-record or read-view did not go through: a refusal answered with the error body (backend ApiError), or the snapshot lacked a need, which the derivation loads before deciding again.").
derive $ApiFailure :: [eq, cmp].
type $RouteSegment :: Literal(value: str) | Param(value: str).
note $RouteSegment :: doc("type route-segment; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Literal=newtype:literal,Param=newtype:param; name: Route Segment; description: One segment of a view route as substrate project.rs match_route reads it: a literal, or :name, a parameter. The stand-in of splitting a route at / and stripping the :, which the function language cannot do yet (WG-4957).").
derive $RouteSegment :: [eq, cmp].
type $RouteMatch :: RouteMatch(view: adt(strata.types.ViewDef, []), params: map(str, str)).
note $RouteMatch :: doc("type route-match; kind struct; wire kebab-case; name: Route Match; description: substrate project.rs match_route: the view whose route matched, and the values of its :name segments.").
derive $RouteMatch :: [eq, cmp].
type $RouteTry :: RouteTry(at: u64, ok: bool, literal: u64, params: map(str, str)).
note $RouteTry :: doc("type route-try; kind struct; wire kebab-case; name: Route Try; description: match_route over one view: the segment reached, whether every segment so far matched, the literal segments matched, and the parameters read.").
derive $RouteTry :: [eq, cmp].
type $RoutePick :: RoutePick(literal: u64, found: option(adt(strata.types.RouteMatch, []))).
note $RoutePick :: doc("type route-pick; kind struct; wire kebab-case; optfields found=required; name: Route Pick; description: match_route so far: the best view found and its number of literal segments.").
derive $RoutePick :: [eq, cmp].
type $IncludedTarget :: IncludedTarget(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))).
note $IncludedTarget :: doc("type included-target; kind struct; wire kebab-case; name: Included Target; description: substrate project.rs included_refs, one included field: the object type it refers to and the record ids the rows name, each once, in order.").
derive $IncludedTarget :: [eq, cmp].
type $SectionData :: SectionData(single: bool, rows: array(adt(strata.types.Record, [])), included: map(adt(strata.types.FieldId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))), markdown: array(adt(strata.types.FieldId, [])), aggregate: option(adt(strata.types.AggregateResult, []))).
note $SectionData :: doc("type section-data; kind struct; wire snake_case; name: Section Data; description: strata_substrate::project::SectionData: the raw result of one view section, before projection; included holds the referenced records the principal may read, by referencing field. aggregate is the result of the aggregate a section names, in place of rows (D-5067).").
derive $SectionData :: [eq, cmp].
type $ViewProgress :: ViewProgress(done: map(str, option(adt(strata.types.Record, []))), sections: map(str, adt(strata.types.SectionData, [])), revision: adt(strata.types.StateRevision, [])).
note $ViewProgress :: doc("type view-progress; kind struct; wire kebab-case; name: View Progress; description: backend ops.rs view so far: the single rows of the sections evaluated (for later sections), the section data, and the revision read at.").
derive $ViewProgress :: [eq, cmp].
type $MarkdownSummary :: MarkdownSummary(blocks: adt(strata.types.PlainJson, []), words: u64).
note $MarkdownSummary :: doc("type markdown-summary; kind struct; wire kebab-case; name: Markdown Summary; description: What substrate markdown.rs gives for one Markdown source: the parsed blocks as JSON and word_count of them. The stand-in of parsing Markdown, which the function language cannot do (WG-4957).").
derive $MarkdownSummary :: [eq, cmp].
type $MarkdownFold :: MarkdownFold(blocks: map(str, adt(strata.types.PlainJson, [])), words: u64).
note $MarkdownFold :: doc("type markdown-fold; kind struct; wire kebab-case; name: Markdown Fold; description: project.rs project_row over the markdown fields: the blocks by field and the words counted.").
derive $MarkdownFold :: [eq, cmp].
type $TeamId :: TeamId(v: str).
note $TeamId :: doc("type team-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: team-id; description: kernel TeamId: a team of a tenant, a named set of principals that holds roles together; [a-z][a-z0-9_]*, at most 64 bytes.").
derive $TeamId :: [eq, cmp].
type $InvitationId :: InvitationId(v: str).
note $InvitationId :: doc("type invitation-id; kind id; constraints pattern=^[A-Za-z0-9_:.-]+$ maxLength=96; name: invitation-id; description: kernel InvitationId: an invitation of a tenant, chosen by whoever issues it; [A-Za-z0-9_:.-]+, at most 96 bytes.").
derive $InvitationId :: [eq, cmp].
type $CapabilityName :: CapabilityName(v: str).
note $CapabilityName :: doc("type capability-name; kind id; name: capability-name; description: The id of one of the platform's capabilities (a capability of this specification).").
derive $CapabilityName :: [eq, cmp].
type $ObjectAction :: Read() | Create() | Update() | Delete().
note $ObjectAction :: doc("type object-action; kind enum; values read,create,update,delete; name: Object action; description: strata_kernel::ObjectAction: an action on the records of one object type that a role's permission can name (read, create, update, delete); the kernel maps it to the policy Action of the same name.").
derive $ObjectAction :: [eq, cmp].
type $TenantPermission :: TenantPermission(capability: option(adt(strata.types.CapabilityName, [])), object: option(adt(strata.types.ObjectTypeId, [])), actions: option(array(adt(strata.types.ObjectAction, [])))).
note $TenantPermission :: doc("type tenant-permission; kind struct; wire kebab-case; name: Tenant permission; description: One permission of a tenant role (ADM-150): a capability, or actions on the records of an object type of the tenant's schema; exactly one of capability and object, and actions with object (kernel Permission).").
derive $TenantPermission :: [eq, cmp].
type $TenantRole :: TenantRole(id: adt(strata.types.RoleId, []), label: str, permissions: array(adt(strata.types.TenantPermission, []))).
note $TenantRole :: doc("type tenant-role; kind struct; wire kebab-case; name: Tenant role; description: A role of a tenant, held as tenant data (ADM-150): a named set of permissions over the capabilities and the object types of the tenant's schema. The template's roles (the tenant roles of this specification) are where a tenant starts.").
derive $TenantRole :: [eq, cmp].
type $RoleAssignment :: RoleAssignment(role: adt(strata.types.RoleId, []), principal: option(adt(strata.types.PrincipalId, [])), team: option(adt(strata.types.TeamId, []))).
note $RoleAssignment :: doc("type role-assignment; kind struct; wire kebab-case; name: Role assignment; description: A tenant role assigned to a principal (a person, service or agent) or to a team; exactly one of principal and team (ADM-150). Refused unless the assigner holds a permission the role grants (ADM-152).").
derive $RoleAssignment :: [eq, cmp].
type $TenantTeam :: TenantTeam(id: adt(strata.types.TeamId, []), label: str, members: array(adt(strata.types.PrincipalId, [])), roles: array(adt(strata.types.RoleId, []))).
note $TenantTeam :: doc("type tenant-team; kind struct; wire kebab-case; name: Team; description: A team of a tenant, held as tenant data: its members hold its roles (ADM-151). A principal holds exactly the permissions of its own roles and of its teams' roles.").
derive $TenantTeam :: [eq, cmp].
type $TenantInvitation :: TenantInvitation(id: adt(strata.types.InvitationId, []), address: adt(strata.types.EmailAddress, []), roles: array(adt(strata.types.RoleId, [])), redeemed_by: option(adt(strata.types.PrincipalId, []))).
note $TenantInvitation :: doc("type tenant-invitation; kind struct; wire kebab-case; fields redeemed_by=redeemed-by; name: Invitation; description: An invitation of a tenant: grants its roles to the one person who redeems it with the address it names, once (ADM-153).").
derive $TenantInvitation :: [eq, cmp].
type $Permission :: Capability(value: str) | Object(object: adt(strata.types.ObjectTypeId, []), actions: set(adt(strata.types.ObjectAction, []))).
note $Permission :: doc("type permission; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Capability=newtype:capability,Object=struct:object; name: Permission; description: strata_kernel::Permission: one entry of a tenant role's permission set (ADM-150): the name of a platform capability, which the kernel treats as an opaque string, or actions on an object type. A bundle that specc writes from a product file writes it as this union does ({\"Capability\": \"<name>\"}); the bundle reader also accepts the untagged form of a whole-tenant bundle (a bare capability name, or {object, actions}) and converts it.").
derive $Permission :: [eq, cmp].
type $Grant :: Capability(value: str) | Object(object: adt(strata.types.ObjectTypeId, []), action: adt(strata.types.ObjectAction, [])).
note $Grant :: doc("type grant; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes Capability=newtype:capability,Object=tuple:object; name: Grant; description: strata_kernel::Grant: one indivisible permission; a Permission is the set of grants it expands to. Object(ObjectTypeId, ObjectAction) is a tuple variant.").
derive $Grant :: [eq, cmp].
type $TeamDef :: TeamDef(id: adt(strata.types.TeamId, []), label: str, members: set(adt(strata.types.PrincipalId, [])), roles: set(adt(strata.types.RoleId, []))).
note $TeamDef :: doc("type team-def; kind struct; wire snake_case; name: Team Def; description: strata_kernel::TeamDef: a named set of principals that holds roles together (ADM-151); every member holds the team's roles.").
derive $TeamDef :: [eq, cmp].
type $SeparationId :: SeparationId(v: str).
note $SeparationId :: doc("type separation-id; kind id; constraints pattern=^[a-z][a-z0-9_-]*$ maxLength=64; name: separation-id; description: A separation of duties of a tenant, [a-z][a-z0-9_-]*, at most 64 bytes (ADM-1642). A product's own separations are in its namespace (D-6582); the ids of the platform's separations are reserved.").
derive $SeparationId :: [eq, cmp].
type $SeparationDef :: SeparationDef(id: adt(strata.types.SeparationId, []), left: adt(strata.types.CapabilityName, []), left_duty: str, right: adt(strata.types.CapabilityName, []), right_duty: str).
note $SeparationDef :: doc("type separation-def; kind struct; wire snake_case; fields left_duty=left-duty,right_duty=right-duty; name: Separation Def; description: strata_kernel::SeparationDef (D-8482, ADM-1642): two capabilities that no principal holds together, whichever roles carry them, directly, through a team, narrowed by a scope or by a change of what a role grants. left-duty and right-duty say in a sentence what each capability lets a principal do, for the refusal and its audit entry. It is checked by the one rule that checks the platform's own separations (D-8405, ADM-1630), which is a default every tenant has: a declared separation adds to it and never replaces it, and the id of a platform separation is not declared again. The built-in owner role is not counted. A product declares its separations in the section separations of its bundle.").
derive $SeparationDef :: [eq, cmp].
type $ScopedRole :: ScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, []), scope: adt(strata.types.Expr, [])).
note $ScopedRole :: doc("type scoped-role; kind struct; wire snake_case; name: Scoped Role; description: strata_kernel::ScopedRole: the role assignment of a principal narrowed by a predicate over the target record (D-8403, ADM-1611). The principal holds the permissions and policies of the role only on records of object, and only where scope holds on the record, which the platform ANDs into the condition of every policy the role gives it. The assignment is not a direct assignment of the role: it adds nothing to the roles of the principal, so a narrower scope never confers more than the role itself, and a principal holding a scoped role confers none of it.").
derive $ScopedRole :: [eq, cmp].
type $HoldRuleId :: HoldRuleId(v: str).
note $HoldRuleId :: doc("type hold-rule-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: hold-rule-id; description: A hold rule of a tenant, [a-z][a-z0-9_]*, at most 64 bytes (D-8400).").
derive $HoldRuleId :: [eq, cmp].
type $HeldOperationId :: HeldOperationId(v: str).
note $HeldOperationId :: doc("type held-operation-id; kind id; constraints pattern=^[a-z][a-z0-9_-]*$ maxLength=64; name: held-operation-id; description: A held operation of a tenant, h-<n> for the n-th hold the tenant filed; holds are never removed, so an id is never reused (D-8400).").
derive $HeldOperationId :: [eq, cmp].
type $HoldTarget :: Operation(operation: adt(strata.types.TenantOperationId, [])) | Role(role: adt(strata.types.RoleId, [])) | Setting(setting: adt(strata.types.SettingId, [])).
note $HoldTarget :: doc("type hold-target; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Operation=struct:operation,Role=struct:role,Setting=struct:setting; name: Hold target; description: What a hold rule names (D-8400). operation: every invocation of the tenant operation. role: every grant or revocation of the role, to a person (assign-role, revoke-role) or to a team (assign-team-role, revoke-team-role). setting: every write of the setting at any level.").
derive $HoldTarget :: [eq, cmp].
type $HoldRule :: HoldRule(id: adt(strata.types.HoldRuleId, []), label: str, target: adt(strata.types.HoldTarget, []), when: option(adt(strata.types.Expr, [])), approver: adt(strata.types.CapabilityName, [])).
note $HoldRule :: doc("type hold-rule; kind struct; wire snake_case; name: Hold rule; description: strata_kernel::HoldRule (D-8400, ADM-1601): a change that the target names is not applied when it is submitted. It is filed as a held operation that a person who holds the capability approver, and who is neither the requester nor the person acted for, decides. when is read as a tenant expression over param (the inputs of an operation as declared; for a role change principal, team and action, which is assign or revoke; for a setting level, team and value), principal, roles and now; it holds the change only while it is not false, so a condition that is null or cannot be evaluated holds the change. A rule without when holds every change its target names. When more than one rule holds a change, the rule with the least id names the approver. A product declares its rules in the section holds of its bundle.").
derive $HoldRule :: [eq, cmp].
type $HeldChange :: InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), idempotency_key: str) | AssignRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | RevokeRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | AssignTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | RevokeTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | AddTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | RemoveTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | CreateInvitation(invitation: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, []))) | WriteSetting(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), team: option(adt(strata.types.TeamId, [])), value: option(adt(strata.types.Value, [])), expected_revision: u64).
note $HeldChange :: doc("type held-change; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes InvokeOperation=struct:invoke-operation,AssignRole=struct:assign-role,RevokeRole=struct:revoke-role,AssignTeamRole=struct:assign-team-role,RevokeTeamRole=struct:revoke-team-role,AddTeamMember=struct:add-team-member,RemoveTeamMember=struct:remove-team-member,CreateInvitation=struct:create-invitation,WriteSetting=struct:write-setting; fields InvokeOperation.idempotency_key=idempotency-key,WriteSetting.expected_revision=expected-revision; optfields WriteSetting.team=required,WriteSetting.value=required; name: Held change; description: The changes a hold can freeze (D-8400): each is the intent of the same name, with the same fields. A held change is applied only as the intent it names; a rule that names a role also holds the invitations that offer it and the additions to a team that holds it, since each is a way to confer the role, decided as the requester at the moment of approval.").
derive $HeldChange :: [eq, cmp].
type $HoldState :: Pending() | Applied() | Rejected().
note $HoldState :: doc("type hold-state; kind enum; values pending,applied,rejected; name: hold-state; description: Where a held operation is (D-8400). pending: filed and not decided; it is also expired once its expiry has passed, which changes nothing in the record (ADM-1603). applied: approved and applied in the same commit. rejected: refused by its approver.").
derive $HoldState :: [eq, cmp].
type $HoldDecision :: Approve() | Reject().
note $HoldDecision :: doc("type hold-decision; kind enum; values approve,reject; name: hold-decision; description: What an approver decides about a held operation (D-8400).").
derive $HoldDecision :: [eq, cmp].
type $HeldOperation :: HeldOperation(id: adt(strata.types.HeldOperationId, []), rule: option(adt(strata.types.HoldRuleId, [])), approver: adt(strata.types.CapabilityName, []), change: adt(strata.types.HeldChange, []), requester: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), filed_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), input_hash: str, revision: u64, state: adt(strata.types.HoldState, []), decided_by: option(adt(strata.types.PrincipalId, [])), decided_at: option(adt(strata.types.Timestamp, [])), reason: option(str), agent: option(adt(strata.types.PrincipalId, []))).
note $HeldOperation :: doc("type held-operation; kind struct; wire snake_case; fields on_behalf_of=on-behalf-of,filed_at=filed-at,expires_at=expires-at,input_hash=input-hash,decided_by=decided-by,decided_at=decided-at; name: Held operation; description: strata_kernel::HeldOperation (D-8400, D-8406): a change filed instead of applied. It records the requester, the person it acts for, the capability its approver needs, the rule that held it (none for a hold filed with file-hold), and input-hash, the SHA-256 of the canonical JSON of the frozen change together with the state it read: the roles of the person or the team it changes, the revision of the setting it writes, the version of the subject record of the operation and the definition of the operation. expires-at is seven days after filing. revision starts at 1 and is raised by every decision; a decision names the revision it read and commits only while the hold is still at it. Holds are kept in the schema after they are decided, as invitations are, and do not raise the schema version. agent names the agent whose call was filed as this hold (D-8401, ADM-1606): the requester and on-behalf-of are then the person it acts for, and an approval asks the agent's ceiling again.").
derive $HeldOperation :: [eq, cmp].
type $InvitationDef :: InvitationDef(id: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, [])), created_by: adt(strata.types.PrincipalId, []), redeemed_by: option(adt(strata.types.PrincipalId, [])), expires_at: option(adt(strata.types.Timestamp, [])), revoked_by: option(adt(strata.types.PrincipalId, []))).
note $InvitationDef :: doc("type invitation-def; kind struct; wire snake_case; fields created_by=created-by,redeemed_by=redeemed-by,expires_at=expires-at,revoked_by=revoked-by; optfields redeemed_by=required; name: Invitation Def; description: strata_kernel::InvitationDef: an offer of roles to the one person who redeems it with the address it names, once (ADM-153). The address is normalised: trimmed and lower-cased. expires-at is the time from which it cannot be redeemed, fourteen days after it was issued (ADM-1082); an invitation that records none cannot be redeemed. revoked-by is who withdrew it before it was redeemed (ADM-1083).").
derive $InvitationDef :: [eq, cmp].
type $LedgerUnit :: LedgerUnit(v: str).
note $LedgerUnit :: doc("type ledger-unit; kind id; constraints pattern=^[a-z][a-z0-9_-]*$ maxLength=64; name: Ledger unit; description: The name of a unit a tenant declares: lower case, [a-z][a-z0-9_-]*, at most 64 bytes.").
derive $LedgerUnit :: [eq, cmp].
type $LedgerPoolName :: LedgerPoolName(v: str).
note $LedgerPoolName :: doc("type ledger-pool-name; kind id; constraints pattern=^[a-z][a-z0-9_-]*$ maxLength=64; name: Ledger pool name; description: The name of a pool a tenant declares, such as a promotion budget: lower case, [a-z][a-z0-9_-]*, at most 64 bytes.").
derive $LedgerPoolName :: [eq, cmp].
type $LedgerAccountId :: LedgerAccountId(v: adt(strata.types.Uuid, [])).
note $LedgerAccountId :: doc("type ledger-account-id; kind id; name: Ledger account id; description: Derived from the tenant, the owner and the unit of the account (D-5001), not drawn at random.").
derive $LedgerAccountId :: [eq, cmp].
type $LedgerAmount :: LedgerAmount(v: i64).
note $LedgerAmount :: doc("type ledger-amount; kind scalar; name: Ledger amount; description: A signed whole number of the smallest step of a unit, from -(2^53-1) to 2^53-1 (D-5004).").
derive $LedgerAmount :: [eq, cmp].
type $LedgerPeriod :: Hour() | Day() | Week() | Month().
note $LedgerPeriod :: doc("type ledger-period; kind enum; values hour,day,week,month; name: Ledger period; description: The calendar period of a cap per period, in UTC; a week starts on Monday (D-5005).").
derive $LedgerPeriod :: [eq, cmp].
type $LedgerOwner :: Principal(principal: adt(strata.types.PrincipalId, [])) | Pool(pool: adt(strata.types.LedgerPoolName, [])).
note $LedgerOwner :: doc("type ledger-owner; kind union; encoding tag=external variantCase=snake_case; wire snake_case; shapes Principal=struct:principal,Pool=struct:pool; name: Ledger owner; description: Whose account it is: a principal of the tenant, or a named pool of the tenant.").
derive $LedgerOwner :: [eq, cmp].
type $LedgerEntry :: LedgerEntry(account: adt(strata.types.LedgerAccountId, []), sequence: u64, amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, caused_by: option(adt(strata.types.PrincipalId, [])), at: adt(strata.types.Timestamp, []), corrects: option(u64), transaction: option(str), previous_hash: option(str), hash: option(str)).
note $LedgerEntry :: doc("type ledger-entry; kind struct; wire snake_case; fields idempotency_key=idempotency-key,caused_by=caused-by,previous_hash=previous-hash; name: Ledger entry; description: One entry of the journal of an account. previous-hash is the hash of the entry before it in the journal of the account, or the genesis value of the account for the first (LDG-2921, D-8431), and hash is SHA-256 over its own content and previous-hash: the account, number, amount, key, reason, time, correction and transaction, never caused-by, which an erasure clears (LDG-027). Both are absent on an entry made before the chain existed. transaction is the id of the transaction whose commit posted the entry (LDG-2903, D-8430); absent for an entry of a single posting.").
derive $LedgerEntry :: [eq, cmp].
type $LedgerBalance :: LedgerBalance(account: adt(strata.types.LedgerAccountId, []), unit: adt(strata.types.LedgerUnit, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64, scope: option(adt(strata.types.LedgerScope, []))).
note $LedgerBalance :: doc("type ledger-balance; kind struct; wire snake_case; fields last_sequence=last-sequence; name: Ledger balance; description: The balance of an account as of the entry numbered last-sequence.").
derive $LedgerBalance :: [eq, cmp].
type $LedgerLimit :: LedgerLimit(unit: adt(strata.types.LedgerUnit, []), owner: option(adt(strata.types.LedgerOwner, [])), floor: option(adt(strata.types.LedgerAmount, [])), cap: option(adt(strata.types.LedgerAmount, [])), period_cap: option(u64), period: option(adt(strata.types.LedgerPeriod, [])), scope: option(adt(strata.types.LedgerScope, [])), additions_only: option(bool)).
note $LedgerLimit :: doc("type ledger-limit; kind struct; wire snake_case; fields period_cap=period-cap,additions_only=additions-only; name: Ledger limit; description: The limits declared for a unit, or for one account of it.").
derive $LedgerLimit :: [eq, cmp].
type $LedgerPostingRequest :: LedgerPostingRequest(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, corrects: option(u64), scope: option(adt(strata.types.LedgerScope, []))).
note $LedgerPostingRequest :: doc("type ledger-posting-request; kind struct; wire snake_case; fields idempotency_key=idempotency-key; name: Ledger posting request; description: What a posting asks of the kernel.").
derive $LedgerPostingRequest :: [eq, cmp].
type $LedgerPostingResult :: LedgerPostingResult(entry: adt(strata.types.LedgerEntry, []), balance: adt(strata.types.LedgerBalance, []), replayed: bool).
note $LedgerPostingResult :: doc("type ledger-posting-result; kind struct; wire snake_case; name: Ledger posting result; description: The entry a posting made or found, and the balance after it.").
derive $LedgerPostingResult :: [eq, cmp].
type $LedgerLeg :: LedgerLeg(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.LedgerAmount, []), scope: option(adt(strata.types.LedgerScope, []))).
note $LedgerLeg :: doc("type ledger-leg; kind struct; wire snake_case; name: Ledger leg; description: One entry a transaction asks for: the account it names by owner, unit and scope, and the signed amount posted to it (LDG-2903).").
derive $LedgerLeg :: [eq, cmp].
type $LedgerTransaction :: LedgerTransaction(operation: str, idempotency_key: str, reason: str, on_behalf_of: option(adt(strata.types.PrincipalId, [])), legs: array(adt(strata.types.LedgerLeg, []))).
note $LedgerTransaction :: doc("type ledger-transaction; kind struct; wire snake_case; fields idempotency_key=idempotency-key,on_behalf_of=on-behalf-of; name: Ledger transaction; description: What a transaction asks of the kernel (D-8430): its legs, which net to zero for each unit, and its header. The actor is the principal of the context and the time is the time of the context; operation, idempotency-key and reason are the rest of the header, and on-behalf-of the principal acted for when there is one (LDG-2906). The entry of leg n is keyed by idempotency-key, a colon and n, so a retried transaction replays its first result (D-8437). The reason adjust or reverse is refused when the actor owns an account a leg names (LDG-2908).").
derive $LedgerTransaction :: [eq, cmp].
type $LedgerJournalCheck :: LedgerJournalCheck(accounts: u64, entries: u64, ok: bool, first_break: option(adt(strata.types.LedgerJournalBreak, []))).
note $LedgerJournalCheck :: doc("type ledger-journal-check; kind struct; wire kebab-case; fields first_break=first-break; name: Ledger journal check; description: The result of verifying the journal of a tenant or of one account (LDG-2922, D-8431): the accounts and entries read, whether every chain and balance held, and the first entry found changed, removed or out of order, as the number of the entry in its account and the account, with the code chain-broken or balance-drift.").
derive $LedgerJournalCheck :: [eq, cmp].
type $LedgerJournalBreak :: LedgerJournalBreak(account: adt(strata.types.LedgerAccountId, []), sequence: u64, code: str).
note $LedgerJournalBreak :: doc("type ledger-journal-break; kind struct; wire kebab-case; name: Ledger journal break; description: The first place a journal fails its check (LDG-2922): the account, the number of the entry, and the code, chain-broken or balance-drift.").
derive $LedgerJournalBreak :: [eq, cmp].
type $SegmentId :: SegmentId(v: adt(strata.types.Uuid, [])).
note $SegmentId :: doc("type segment-id; kind id; name: segment-id").
derive $SegmentId :: [eq, cmp].
type $SegmentDirection :: Entered() | Exited().
note $SegmentDirection :: doc("type segment-direction; kind enum; values entered,exited; name: segment-direction; description: Which way a person crossed the predicate of a segment.").
derive $SegmentDirection :: [eq, cmp].
type $SegmentReason :: Change() | PredicateChange() | Refresh() | Erasure().
note $SegmentReason :: doc("type segment-reason; kind enum; values change,predicate-change,refresh,erasure; name: segment-reason; description: What made the membership change: a committed change to the person's records, a change of the predicate, a scheduled refresh, or the erasure of the person.").
derive $SegmentReason :: [eq, cmp].
type $SegmentMembershipEvent :: SegmentMembershipEvent(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), direction: adt(strata.types.SegmentDirection, []), reason: adt(strata.types.SegmentReason, []), version: u64, revision: adt(strata.types.StateRevision, []), hop: u64).
note $SegmentMembershipEvent :: doc("type segment-membership-event; kind struct; wire snake_case; name: Segment membership event; description: The body of an entry or exit event (D-5023): written in the transaction of the change, carrying the hop count of the change plus one (SEG-031). After an erasure the person is named in sealed form (SEG-038).").
derive $SegmentMembershipEvent :: [eq, cmp].
type $SegmentMember :: SegmentMember(person: adt(strata.types.PrincipalId, []), since: adt(strata.types.Timestamp, []), version: u64).
note $SegmentMember :: doc("type segment-member; kind struct; wire snake_case; name: Segment member; description: One member in the answer of list-segment-members: the person, when the person entered and the version of the predicate that decided it.").
derive $SegmentMember :: [eq, cmp].
type $SegmentTestResult :: SegmentTestResult(member: bool, reads: array(str)).
note $SegmentTestResult :: doc("type segment-test-result; kind struct; wire snake_case; name: Segment test result; description: The answer of test-segment-predicate: whether the person satisfies the predicate, and the names of the fields it read.").
derive $SegmentTestResult :: [eq, cmp].
type $SettingId :: SettingId(v: str).
note $SettingId :: doc("type setting-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: setting-id; description: A setting of the platform or of a tenant, [a-z][a-z0-9_]*, at most 64 bytes. A tenant setting never takes the name of a platform setting (SET-003).").
derive $SettingId :: [eq, cmp].
type $SettingLevel :: Platform() | Tenant() | Team() | Person().
note $SettingLevel :: doc("type setting-level; kind enum; values platform,tenant,team,person; name: setting-level; description: A level at which a setting can be overridden, from the least to the most specific (D-5040).").
derive $SettingLevel :: [eq, cmp].
type $SettingSource :: Default() | Platform() | Tenant() | Team() | Person().
note $SettingSource :: doc("type setting-source; kind enum; values default,platform,tenant,team,person; name: setting-source; description: Where the value of a read came from: the default of the definition or the override of a level (SET-012).").
derive $SettingSource :: [eq, cmp].
type $SettingType :: SettingType(v: str).
note $SettingType :: doc("type setting-type; kind scalar; constraints pattern=^[a-z][a-z0-9_-]*$ maxLength=64; name: setting-type; description: The type of a setting: bool, i64, string or timestamp, or the id of a declared type of kind id, scalar or enum that the kernel holds (SET-001, D-5046, D-7901). f64 is named by the specification and refused by the kernel, which holds no float. The characters of a ledger-unit: a type id may hold a hyphen.").
derive $SettingType :: [eq, cmp].
type $SettingDef :: SettingDef(id: adt(strata.types.SettingId, []), label: str, type: adt(strata.types.SettingType, []), default: adt(strata.types.Value, []), levels: set(adt(strata.types.SettingLevel, [])), locked_by: option(adt(strata.types.SettingLevel, [])), area: option(adt(strata.types.ProductId, [])), description: option(str), allowed: option(adt(strata.types.SettingAllowed, []))).
note $SettingDef :: doc("type setting-def; kind struct; wire snake_case; fields locked_by=locked-by; name: Setting Def; description: A definition of a setting (SET-001): its name, type, default and the levels that may override it. locked-by is platform or tenant and closes every level below it (SET-023). A definition is metadata: a tenant's definitions are part of its schema, and the platform's come with a release (D-5047). area is the product that owns the setting, which a product file's setting must name as itself (WG-5600). description says what the setting does, for the people who change it. allowed closes the values a write may take (WG-5600).").
derive $SettingDef :: [eq, cmp].
type $SettingAllowed :: Closed(values: array(adt(strata.types.Value, []))) | Range(min: i64, max: i64) | Reference(object: adt(strata.types.ObjectTypeId, [])).
note $SettingAllowed :: doc("type setting-allowed; kind union; wire snake_case; shapes Closed=struct:closed,Range=struct:range,Reference=struct:reference; name: Setting Allowed; description: The values a setting may take beyond its type (WG-5600): a closed list of values, an inclusive range of whole numbers, or the id of a record of an object type, which the value names by its id as a whole number. A write outside it is refused (SET-021).").
derive $SettingAllowed :: [eq, cmp].
type $SettingEntry :: SettingEntry(id: adt(strata.types.SettingId, []), label: str, description: option(str), area: option(adt(strata.types.ProductId, [])), type: adt(strata.types.SettingType, []), allowed: option(adt(strata.types.SettingAllowed, [])), value: adt(strata.types.Value, []), source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), locked: bool, writable_levels: array(adt(strata.types.SettingLevel, [])), tenant_revision: u64, person_revision: u64).
note $SettingEntry :: doc("type setting-entry; kind struct; wire snake_case; fields writable_levels=writable-levels,tenant_revision=tenant-revision,person_revision=person-revision; name: Setting Entry; description: A setting as the caller may see it (WG-5600): its definition, the value the caller reads, the level the value comes from, whether a lock closes the levels below it, and the levels the caller may write. The two revisions are the expected revisions a write names at the tenant level and at the caller's own person level (SET-051): zero where no override is held.").
derive $SettingEntry :: [eq, cmp].
type $SettingResolution :: SettingResolution(setting: adt(strata.types.SettingId, []), value: adt(strata.types.Value, []), source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), platform_revision: u64, tenant_revision: u64).
note $SettingResolution :: doc("type setting-resolution; kind struct; wire snake_case; fields platform_revision=platform-revision,tenant_revision=tenant-revision; name: Setting Resolution; description: The answer of a read of a setting for a principal: the value, the level it came from, the team when that level is team, and the two revisions a stored copy that depends on the setting is keyed by (SET-010, SET-012, SET-050).").
derive $SettingResolution :: [eq, cmp].
type $AggregateId :: AggregateId(v: str).
note $AggregateId :: doc("type aggregate-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: aggregate-id; description: An aggregate of a named query of a tenant, [a-z][a-z0-9_]*, at most 64 bytes, unique within its query.").
derive $AggregateId :: [eq, cmp].
type $AggregateKind :: Count() | Sum() | Average() | Minimum() | Maximum() | Top().
note $AggregateKind :: doc("type aggregate-kind; kind enum; values count,sum,average,minimum,maximum,top; name: aggregate-kind; description: What an aggregate computes (AGG-001): count counts records, sum adds the values of a field, average is the integer mean of the values of a field (AGG-011), minimum and maximum take the least and greatest value, top lists the records with the greatest or least value.").
derive $AggregateKind :: [eq, cmp].
type $AggregateDef :: AggregateDef(id: adt(strata.types.AggregateId, []), kind: adt(strata.types.AggregateKind, []), field: option(adt(strata.types.FieldId, [])), group_by: option(adt(strata.types.FieldId, [])), group_by_second: option(adt(strata.types.FieldId, [])), n: option(u32), descending: bool, scan_bound: u32, bucket: option(adt(strata.types.TimeBucket, [])), maintained: option(adt(strata.types.SummaryDecl, []))).
note $AggregateDef :: doc("type aggregate-def; kind struct; wire snake_case; fields group_by=group-by,group_by_second=group-by-second,scan_bound=scan-bound; name: Aggregate Def; description: The declaration of an aggregate in a named query (AGG-001). bucket groups a time group-by field by the day, week or month it falls in (D-8707). maintained declares the aggregate a maintained summary kept by the commits (summary-decl, D-8707, D-8708). field is the field a sum, average, minimum or maximum reads and the field a top list ranks by, and a count has none. group-by is a declared field, and group-by-second, when given, a second declared field the groups are made by, after group-by (AGG-005); it needs a group-by. n is the length of a top list, one to one hundred, and descending puts the greatest value first. scan-bound is the number of records the aggregate may examine, at most ten thousand (D-5062).").
derive $AggregateDef :: [eq, cmp].
type $AggregateGroup :: AggregateGroup(key: option(adt(strata.types.Value, [])), key_second: option(adt(strata.types.Value, [])), value: option(adt(strata.types.Value, [])), rows: array(adt(strata.types.ValueMap, []))).
note $AggregateGroup :: doc("type aggregate-group; kind struct; wire snake_case; fields key_second=key-second; name: Aggregate Group; description: One group of an aggregate result: the value of the group field and, for an aggregate grouped by two fields, the value of the second (each absent for the records that have no value in it, and both absent for an ungrouped aggregate), the count, sum, average, minimum or maximum, and for a top aggregate the records in rank order.").
derive $AggregateGroup :: [eq, cmp].
type $AggregateResult :: AggregateResult(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), groups: array(adt(strata.types.AggregateGroup, [])), scanned: u32, depends_on: set(adt(strata.types.ObjectTypeId, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), maintained: option(bool)).
note $AggregateResult :: doc("type aggregate-result; kind struct; wire snake_case; fields depends_on=depends-on,schema_version=schema-version; name: Aggregate Result; description: The result of an aggregate for one reader: maintained is true when it was answered from the maintained summary rather than from the records (D-8707); its groups in ascending order of the group value, the number of records examined, the object types the result depends on (AGG-042) and the revision and schema version it was computed at.").
derive $AggregateResult :: [eq, cmp].
type $TimeBucketUnit :: Day() | Week() | Month().
note $TimeBucketUnit :: doc("type time-bucket-unit; kind enum; values day,week,month; name: time-bucket-unit; description: The calendar unit a time bucket groups by (D-8707).").
derive $TimeBucketUnit :: [eq, cmp].
type $TimeBucket :: TimeBucket(unit: adt(strata.types.TimeBucketUnit, []), offset_minutes: option(i64), week_start: option(u32)).
note $TimeBucket :: doc("type time-bucket; kind struct; wire snake_case; fields offset_minutes=offset-minutes,week_start=week-start; name: Time Bucket; description: A time bucket of an aggregate's group-by field (D-8707): the start of the day, week or month the value falls in, at the offset from UTC of offset-minutes (default 0), with weeks starting on week-start (0 Monday to 6 Sunday, default 0). The group key is that start, in milliseconds.").
derive $TimeBucket :: [eq, cmp].
type $SummaryDecl :: SummaryDecl(audience: set(adt(strata.types.RoleId, [])), fan_out: option(u32)).
note $SummaryDecl :: doc("type summary-decl; kind struct; wire snake_case; fields fan_out=fan-out; name: Summary Decl; description: A maintained summary (D-8707, D-8708): the aggregate is kept by the deltas of every commit and served from them to a reader who holds a role of audience or the owner role. Each role of audience must read every record of the query's object type through read policies and field read rules free of conditions (SCL-049). fan-out, for a roll-up grouped by a list of references, caps the number of parents one record counts toward; a record over it is refused with summary-fan-out-exceeded (SCL-027).").
derive $SummaryDecl :: [eq, cmp].
type $SummaryCount :: SummaryCount(value: adt(strata.types.Value, []), count: i64).
note $SummaryCount :: doc("type summary-count; kind struct; wire snake_case; name: Summary Count; description: One value of a counted multiset of a maintained summary and the number of member records holding it (D-8707); in a delta the count is the change.").
derive $SummaryCount :: [eq, cmp].
type $SummaryGroup :: SummaryGroup(key: array(adt(strata.types.Value, [])), count: i64, valued: i64, sum: str, values: array(adt(strata.types.SummaryCount, []))).
note $SummaryGroup :: doc("type summary-group; kind struct; wire snake_case; name: Summary Group; description: One group of a maintained summary (D-8707): the group key (a null where a record has no value), the member records, those with a value in the measured field, the exact sum of those values in decimal (128 bits, narrowed when read) and, for a minimum or maximum, the counted multiset of the values in ascending order. In a delta every number is the change.").
derive $SummaryGroup :: [eq, cmp].
type $SummaryState :: SummaryState(version: adt(strata.types.SchemaVersion, []), ready: bool, groups: map(str, adt(strata.types.SummaryGroup, []))).
note $SummaryState :: doc("type summary-state; kind struct; wire snake_case; name: Summary State; description: A maintained summary as the store holds it (D-8707): the schema version its definition was made at, whether it has a ready commit (it is served only then, SCL-046), and its groups by the canonical JSON of their key.").
derive $SummaryState :: [eq, cmp].
type $SummaryChange :: Groups(value: array(adt(strata.types.SummaryGroup, []))) | Reset(ready: bool) | Drop() | Replace(value: adt(strata.types.SummaryState, [])).
note $SummaryChange :: doc("type summary-change; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Groups=newtype:groups,Reset=struct:reset,Drop=unit:drop,Replace=newtype:replace; shared Replace.value=top; name: Summary Change; description: A change to a maintained summary (D-8707): groups adds the changes of each group (commutative); reset empties it, ready or waiting for a rebuild; drop removes it; replace sets the state a rebuild computed.").
derive $SummaryChange :: [eq, cmp].
type $SummaryDelta :: SummaryDelta(summary: str, version: adt(strata.types.SchemaVersion, []), change: adt(strata.types.SummaryChange, [])).
note $SummaryDelta :: doc("type summary-delta; kind struct; wire snake_case; name: Summary Delta; description: One change to the maintained summary query.aggregate, computed under the schema version version (D-8707). A groups change under another version than the summary's leaves the summary not ready until it is rebuilt (SCL-024).").
derive $SummaryDelta :: [eq, cmp].
type $PageCursor :: After(value: adt(strata.types.RecordId, [])) | Offset(value: u32) | At(value: adt(strata.types.IndexPosition, [])).
note $PageCursor :: doc("type page-cursor; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes After=newtype:after,Offset=newtype:offset,At=newtype:at; name: Page Cursor; description: strata_kernel::PageCursor: where the next page of a named query read starts. after continues a window of the object type, or a query planned on an equality, in id order after a record id; offset continues a sorted scan after that many rows (KRN-1285); at continues a query planned on the index of the field it orders by after an index position (KRN-2521).").
derive $PageCursor :: [eq, cmp].
type $TenantSuspensionReason :: PaymentOverdue() | TrialEnded() | OwnerRequest() | Abuse() | LegalOrder() | SecurityIncident().
note $TenantSuspensionReason :: doc("type tenant-suspension-reason; kind enum; values payment-overdue,trial-ended,owner-request,abuse,legal-order,security-incident; name: tenant-suspension-reason; description: Why a tenant is suspended. The first three are commercial reasons and the last three are takedown reasons (TEN-1220).").
derive $TenantSuspensionReason :: [eq, cmp].
type $MessageCategoryId :: MessageCategoryId(v: str).
note $MessageCategoryId :: doc("type message-category-id; kind id; constraints pattern=^[a-z][a-z0-9-]*$ maxLength=48; name: message-category-id; description: The name of a message category a tenant declares: lower case letters, digits and hyphens, beginning with a letter, at most 48 bytes. The names all and promotional are reserved (EML-1562).").
derive $MessageCategoryId :: [eq, cmp].
type $MessageCategoryPurpose :: Required() | Transactional() | Promotional().
note $MessageCategoryPurpose :: doc("type message-category-purpose; kind enum; values required,transactional,promotional; name: message-category-purpose; description: What a category is for (D-6562). required: mail the person cannot turn off, such as a security or billing notice. transactional: mail that follows from something the person did. promotional: mail sent to an audience, which carries the unsubscribe of EML-020.").
derive $MessageCategoryPurpose :: [eq, cmp].
type $AllowanceClass :: SignIn() | Transactional() | Bulk().
note $AllowanceClass :: doc("type allowance-class; kind enum; values sign-in,transactional,bulk; name: allowance-class; description: The class of a message for the mail allowance of the tenant (EML-1563). Only the platform sets sign-in; a product chooses transactional or bulk.").
derive $AllowanceClass :: [eq, cmp].
type $SendChannel :: Mail() | Inbox() | Both().
note $SendChannel :: doc("type send-channel; kind enum; values mail,inbox,both; name: send-channel; description: Where a send delivers: an email, an inbox notice, or both.").
derive $SendChannel :: [eq, cmp].
type $SendState :: Accepted() | Sending() | Complete().
note $SendState :: doc("type send-state; kind enum; values accepted,sending,complete; name: send-state; description: The progress of a send: accepted when its first job is committed, sending while batches remain, complete when every batch has run.").
derive $SendState :: [eq, cmp].
type $NoticeState :: Unread() | Read().
note $NoticeState :: doc("type notice-state; kind enum; values unread,read; name: notice-state; description: The state of an inbox notice, used to filter a list (NTF-1569).").
derive $NoticeState :: [eq, cmp].
type $NotificationChannel :: Mail() | Inbox().
note $NotificationChannel :: doc("type notification-channel; kind enum; values mail,inbox; name: notification-channel; description: A channel a person sets a preference for.").
derive $NotificationChannel :: [eq, cmp].
type $NotificationMode :: On() | Off() | Digest().
note $NotificationMode :: doc("type notification-mode; kind enum; values on,off,digest; name: notification-mode; description: A preference for one category on one channel (NTF-1571, NTF-1572).").
derive $NotificationMode :: [eq, cmp].
type $DigestPeriod :: Daily() | Weekly().
note $DigestPeriod :: doc("type digest-period; kind enum; values daily,weekly; name: digest-period; description: How often a digest is delivered (NTF-1572).").
derive $DigestPeriod :: [eq, cmp].
type $EventFieldType :: String() | Number() | Bool() | Timestamp() | PrincipalId() | RecordId().
note $EventFieldType :: doc("type event-field-type; kind enum; values string,number,bool,timestamp,principal-id,record-id; name: event-field-type; description: The scalar types a field of a declared event kind may have (SCH-1576).").
derive $EventFieldType :: [eq, cmp].
type $SendZone :: Recipient() | Tenant().
note $SendZone :: doc("type send-zone; kind enum; values recipient,tenant; name: send-zone; description: Whose time zone a local time of a send is read in (SCH-1573).").
derive $SendZone :: [eq, cmp].
type $MailCountBy :: Reference() | Category() | Template().
note $MailCountBy :: doc("type mail-count-by; kind enum; values reference,category,template; name: mail-count-by; description: What count-mail-messages groups by (EML-1565).").
derive $MailCountBy :: [eq, cmp].
type $SendId :: SendId(v: adt(strata.types.Uuid, [])).
note $SendId :: doc("type send-id; kind id; name: send-id; description: The identifier of one send.").
derive $SendId :: [eq, cmp].
type $SendReference :: SendReference(v: str).
note $SendReference :: doc("type send-reference; kind id; constraints pattern=^[A-Za-z0-9][A-Za-z0-9._:-]*$ maxLength=64; name: send-reference; description: A campaign or correlation reference a sender attaches to a send: at most 64 bytes of letters, digits and . _ : -. It is carried on every message of the send and in the mail log (EML-1565). It is not an analytics key and no visitor is followed by it (NG-8).").
derive $SendReference :: [eq, cmp].
type $InboxTopic :: InboxTopic(v: str).
note $InboxTopic :: doc("type inbox-topic; kind id; constraints pattern=^[a-z][a-z0-9-]*(\\.[a-z][a-z0-9-]*){0,3}$ maxLength=96; name: inbox-topic; description: The topic of a notice: one to four labels of lower case letters, digits and hyphens joined by dots, each beginning with a letter, at most 96 bytes (NTF-1568).").
derive $InboxTopic :: [eq, cmp].
type $EventKind :: EventKind(v: str).
note $EventKind :: doc("type event-kind; kind id; constraints pattern=^[a-z][a-z0-9-]*(\\.[a-z][a-z0-9-]*){0,3}$ maxLength=96; name: event-kind; description: The kind of a domain event: a platform kind such as mail-bounced, or a kind a tenant declares, which begins with app. (SCH-1576).").
derive $EventKind :: [eq, cmp].
type $TimeZone :: TimeZone(v: str).
note $TimeZone :: doc("type time-zone; kind id; constraints pattern=^[A-Za-z][A-Za-z0-9_+-]*(/[A-Za-z0-9_+-]+){0,2}$ maxLength=64; name: time-zone; description: A name of the IANA time zone database, such as Europe/Paris or UTC (SCH-1573). The database version is the one the platform release carries (D-6567).").
derive $TimeZone :: [eq, cmp].
type $LocalTime :: LocalTime(v: str).
note $LocalTime :: doc("type local-time; kind id; constraints pattern=^([01][0-9]|2[0-3]):[0-5][0-9]$ maxLength=5; name: local-time; description: A wall-clock time of day, HH:MM on a 24 hour clock, read in a time zone (SCH-1573).").
derive $LocalTime :: [eq, cmp].
type $SendTime :: SendTime(at: option(adt(strata.types.Timestamp, [])), local_time: option(adt(strata.types.LocalTime, [])), zone: option(adt(strata.types.SendZone, []))).
note $SendTime :: doc("type send-time; kind struct; wire snake_case; fields local_time=local-time; name: Send Time; description: When a send delivers. at and local-time are alternatives; both absent means now. A send names at most one of them. at: An instant in UTC. The send does not begin before it. local-time: A wall-clock time of day. Each recipient receives the message at the next occurrence of this time in the zone named by zone, at or after the start of the send (SCH-1573). zone: Whose zone local-time is read in; recipient when absent.").
derive $SendTime :: [eq, cmp].
type $SendRecipient :: Principal(principal: adt(strata.types.PrincipalId, [])) | Address(address: adt(strata.types.EmailAddress, [])) | Segment(segment: adt(strata.types.SegmentId, [])).
note $SendRecipient :: doc("type send-recipient; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Principal=struct:principal,Address=struct:address,Segment=struct:segment; name: Send Recipient; description: Who a send is for: a principal of the tenant, a single email address, or every member of a segment (D-5020). An address has no inbox, so a send to an address delivers by mail only.").
derive $SendRecipient :: [eq, cmp].
type $SendMessageStep :: SendMessageStep(channel: adt(strata.types.SendChannel, []), template: adt(strata.types.TemplateId, []), recipient: adt(strata.types.SendRecipient, []), category: adt(strata.types.MessageCategoryId, []), allowance_class: option(adt(strata.types.AllowanceClass, [])), topic: option(adt(strata.types.InboxTopic, [])), values: option(adt(strata.types.ValueMap, [])), reference: option(adt(strata.types.SendReference, [])), deliver: option(adt(strata.types.SendTime, [])), idempotency_key: option(str)).
note $SendMessageStep :: doc("type send-message-step; kind struct; wire kebab-case; fields allowance_class=allowance-class,idempotency_key=idempotency-key; name: Send Message Step; description: The fields of the workflow step send-message: exactly the inputs of the contract send-message other than tenant. The step catalogue lists the step with these fields (INT-153). idempotency-key: When absent, the run identifier and the step identifier joined by a colon, so a replayed step sends once (EML-1560).").
derive $SendMessageStep :: [eq, cmp].
type $SendDigestStep :: SendDigestStep(category: adt(strata.types.MessageCategoryId, []), template: adt(strata.types.TemplateId, []), since: adt(strata.types.Timestamp, []), until: adt(strata.types.Timestamp, []), recipient: option(adt(strata.types.SendRecipient, [])), reference: option(adt(strata.types.SendReference, [])), idempotency_key: option(str)).
note $SendDigestStep :: doc("type send-digest-step; kind struct; wire kebab-case; fields idempotency_key=idempotency-key; name: Send Digest Step; description: The fields of the workflow step send-digest: exactly the inputs of the contract send-digest other than tenant (NTF-1572). recipient: Absent means every person who holds a notice of the category in the window.").
derive $SendDigestStep :: [eq, cmp].
type $EmitEventStep :: EmitEventStep(kind: adt(strata.types.EventKind, []), payload: adt(strata.types.ValueMap, []), idempotency_key: option(str)).
note $EmitEventStep :: doc("type emit-event-step; kind struct; wire kebab-case; fields idempotency_key=idempotency-key; name: Emit Event Step; description: The fields of the workflow step emit-event: exactly the inputs of the contract emit-event other than tenant (SCH-1576).").
derive $EmitEventStep :: [eq, cmp].
type $EventFieldDef :: EventFieldDef(name: str, type: adt(strata.types.EventFieldType, []), personal: option(bool)).
note $EventFieldDef :: doc("type event-field-def; kind struct; wire snake_case; name: Event Field Def; description: One field of a declared event kind. personal: True when the field holds personal data: it is never logged and is delivered only to readers of the kind.").
derive $EventFieldDef :: [eq, cmp].
type $MailCount :: MailCount(group: option(str), state: adt(strata.types.MessageState, []), count: u64).
note $MailCount :: doc("type mail-count; kind struct; wire snake_case; name: Mail Count; description: The number of messages in one state for one value of a grouping field (EML-1565). group: The value of the grouping field; absent for messages that have none.").
derive $MailCount :: [eq, cmp].
type $SendProgress :: SendProgress(send: adt(strata.types.SendId, []), state: adt(strata.types.SendState, []), batches: u32).
note $SendProgress :: doc("type send-progress; kind struct; wire snake_case; name: Send Progress; description: What a sender learns about the size of a send. batches: The number of batches the send was cut into when it was accepted: the recipients divided by one hundred, rounded up (EML-1561).").
derive $SendProgress :: [eq, cmp].
type $ProductId :: ProductId(v: str).
note $ProductId :: doc("type product-id; kind id; constraints pattern=^[a-z][a-z0-9-]*$ maxLength=64; name: product-id; description: The id of a product, the lower-case words of its product file joined by hyphens, at most 64 bytes. A tenant id derived from it replaces each hyphen by an underscore (D-6582).").
derive $ProductId :: [eq, cmp].
type $PlatformCompat :: PlatformCompat(min: str, below: option(str)).
note $PlatformCompat :: doc("type platform-compat; kind struct; wire snake_case; name: Platform Compat; description: The platform releases a bundle is written for: from min up to, and excluding, below (D-6583). Fields. below: The first platform release the bundle does not support; absent when no later release is excluded.").
derive $PlatformCompat :: [eq, cmp].
type $EntityKind :: Object() | Role() | Capability() | Policy() | Workflow() | Query() | View() | Segment() | Setting() | LedgerUnit() | LedgerPool() | LedgerLimit() | MailTemplate() | NoticeTemplate() | Token() | Trigger() | Automation() | Operation() | UiElement() | HoldRule() | Separation().
note $EntityKind :: doc("type entity-kind; kind enum; values object,role,capability,policy,workflow,query,view,segment,setting,ledger-unit,ledger-pool,ledger-limit,mail-template,notice-template,token,trigger,automation,operation,ui-element,hold-rule,separation; name: Entity Kind; description: The kinds of tenant-declared entity a product can own (D-6580). separation is a separation of duties (D-8482). hold-rule is a rule that holds a change for approval (D-8400). ui-element is an element of the interface definition (D-8250). trigger, automation and operation are filled by the triggers, automations and composite operations of WG-5031 and WG-5032.").
derive $EntityKind :: [eq, cmp].
type $EntityRef :: EntityRef(kind: adt(strata.types.EntityKind, []), id: str).
note $EntityRef :: doc("type entity-ref; kind struct; wire snake_case; name: Entity Ref; description: One tenant entity named by its kind and its id in the tenant.").
derive $EntityRef :: [eq, cmp].
type $InstalledProduct :: InstalledProduct(product: adt(strata.types.ProductId, []), version: str, platform: option(adt(strata.types.PlatformCompat, [])), owns: array(adt(strata.types.EntityRef, [])), schema_version: option(adt(strata.types.SchemaVersion, []))).
note $InstalledProduct :: doc("type installed-product; kind struct; wire snake_case; fields schema_version=schema-version; name: Installed Product; description: A product installed in a tenant: its bundle version, the platform releases it declared and every entity it owns, which is what a removal finds (D-6582). Fields. platform: Absent when the bundle declared no platform range. schema-version: The schema version the install produced, which an install of the same product and version again returns (D-6583, INT-1922).").
derive $InstalledProduct :: [eq, cmp].
type $UiElement :: Screen(value: adt(strata.types.UiScreen, [])) | Form(value: adt(strata.types.UiForm, [])) | Action(value: adt(strata.types.UiAction, [])) | LiveBinding(value: adt(strata.types.UiLiveBinding, [])) | ErrorMessage(value: adt(strata.types.UiErrorMessage, [])) | Presentation(value: adt(strata.types.UiPresentation, [])).
note $UiElement :: doc("type ui-element; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Screen=newtype:screen,Form=newtype:form,Action=newtype:action,LiveBinding=newtype:live-binding,ErrorMessage=newtype:error-message,Presentation=newtype:presentation; name: UI Element; description: One element of the interface definition of a tenant (D-8250): a screen, a form, an action, a live binding, an error message or a presentation, held in tenant-schema.ui by its id, which is in the namespace of the product that installs it. Every reference between elements and to the schema is checked when the schema that holds it is checked (strata_kernel::ui).").
derive $UiElement :: [eq, cmp].
type $UiScreen :: UiScreen(route: str, view: adt(strata.types.ViewId, []), title: str, kind: adt(strata.types.UiScreenKind, []), auth: adt(strata.types.UiAuth, []), query: array(str)).
note $UiScreen :: doc("type ui-screen; kind struct; wire snake_case; name: UI Screen; description: A screen of a tenant (D-8250). Fields. route: The path pattern it answers: /segment/... where a segment is a literal or :param; it is the route of its view. view: The view of the tenant schema whose data it shows. title: The page title; ${path} parts are read from the view model. kind: How the interpreter lays it out. query: The query parameters it passes to its view.").
derive $UiScreen :: [eq, cmp].
type $UiScreenKind :: List() | Detail() | Editor() | Settings().
note $UiScreenKind :: doc("type ui-screen-kind; kind enum; values list,detail,editor,settings; name: UI Screen Kind; description: How the interpreter of the web application lays out a tenant screen: list draws the rows of each section, detail the fields of one record, editor and settings put the forms first (D-8250).").
derive $UiScreenKind :: [eq, cmp].
type $UiAuth :: Anyone() | Session().
note $UiAuth :: doc("type ui-auth; kind enum; values anyone,session; name: UI Auth; description: Who may open a tenant screen: anyone, or a signed-in person (a visitor without a session is asked to sign in).").
derive $UiAuth :: [eq, cmp].
type $UiForm :: UiForm(screen: str, operation: adt(strata.types.TenantOperationId, []), fields: array(adt(strata.types.UiField, [])), submit_label: str, on_success: adt(strata.types.UiOutcome, []), on_error: adt(strata.types.UiErrorDisplay, []), prefill: option(map(str, str))).
note $UiForm :: doc("type ui-form; kind struct; wire snake_case; fields submit_label=submit-label,on_success=on-success,on_error=on-error; name: UI Form; description: A form on a tenant screen whose submission invokes a tenant operation with the values of its fields as the operation's inputs (D-8250). prefill: form field -> row.<field>, the field of the row a row action that names this form sits in; the typed text wins over a prefill that arrives later (D-FE-13).").
derive $UiForm :: [eq, cmp].
type $UiField :: UiField(name: str, input: str, label: str, control: adt(strata.types.UiControl, []), options: option(array(adt(strata.types.UiOption, []))), trim: option(bool)).
note $UiField :: doc("type ui-field; kind struct; wire snake_case; name: UI Field; description: One control of a form: the input of the operation it fills, its accessible name, its control and, for a select or radio, its choices. trim: the value is trimmed before it is sent.").
derive $UiField :: [eq, cmp].
type $UiControl :: Text() | Textarea() | Password() | Checkbox() | Select() | Radio() | Date() | Number().
note $UiControl :: doc("type ui-control; kind enum; values text,textarea,password,checkbox,select,radio,date,number; name: UI Control; description: The controls the interpreter of the web application draws.").
derive $UiControl :: [eq, cmp].
type $UiOption :: UiOption(value: str, label: str).
note $UiOption :: doc("type ui-option; kind struct; wire snake_case; name: UI Option; description: One choice of a select or radio control.").
derive $UiOption :: [eq, cmp].
type $UiOutcome :: UiOutcome(toast: option(str), navigate: option(str)).
note $UiOutcome :: doc("type ui-outcome; kind struct; wire snake_case; name: UI Outcome; description: What a page does when a form or an action succeeds: a message, a navigation to a screen of the same tenant (by its id), both, or neither (the view is read again).").
derive $UiOutcome :: [eq, cmp].
type $UiErrorDisplay :: Inline() | Toast().
note $UiErrorDisplay :: doc("type ui-error-display; kind enum; values inline,toast; name: UI Error Display; description: Where a refusal is shown: beside the form, or as a message.").
derive $UiErrorDisplay :: [eq, cmp].
type $UiWhenRefused :: Hide() | Disable().
note $UiWhenRefused :: doc("type ui-when-refused; kind enum; values hide,disable; name: UI When Refused; description: What a row action shows on a row where preflight refuses it (D-DS-32): hide removes it, disable draws it disabled beside the condition's wording. An unknown answer is drawn enabled for an ordinary action.").
derive $UiWhenRefused :: [eq, cmp].
type $UiAction :: UiAction(screen: str, label: str, operation: adt(strata.types.TenantOperationId, []), form: option(str), row: option(str), arguments: map(str, str), confirm: option(str), on_success: adt(strata.types.UiOutcome, []), on_error: adt(strata.types.UiErrorDisplay, []), when_refused: option(adt(strata.types.UiWhenRefused, []))).
note $UiAction :: doc("type ui-action; kind struct; wire snake_case; fields on_success=on-success,on_error=on-error,when_refused=when-refused; name: UI Action; description: A button on a tenant screen that invokes a tenant operation. arguments: operation input -> form.<field> of the form it names, route.<param>, or, when row is set, row.id or row.<field> of the row it sits in. row: the list section whose rows it sits in, making it a row action (D-DS-32): its operation is one the screen or a form already offers, its subject is that section's object, and its affordance on each row is answered by preflight. when-refused: what a row where preflight refuses it shows (default disable). confirm: the button asks for a second press with this text.").
derive $UiAction :: [eq, cmp].
type $UiLiveBinding :: UiLiveBinding(screen: str, event: adt(strata.types.UiLiveEvent, []), kinds: array(str), objects: bool).
note $UiLiveBinding :: doc("type ui-live-binding; kind struct; wire snake_case; name: UI Live Binding; description: When an open tenant screen reads its view again. event notice: a notice whose kind is in kinds (schema, membership), or, with objects, one about a record of an object type the view depends on. event session-ended: the session ended.").
derive $UiLiveBinding :: [eq, cmp].
type $UiLiveEvent :: Notice() | SessionEnded().
note $UiLiveEvent :: doc("type ui-live-event; kind enum; values notice,session-ended; name: UI Live Event; description: The events a live binding of a tenant screen listens to.").
derive $UiLiveEvent :: [eq, cmp].
type $UiDisplayType :: Text() | RichText() | Datetime() | Date() | Duration() | Count() | Number() | Money() | Percent() | Boolean() | Status() | Choice() | Person() | Reference() | References() | Tags() | Language() | Media() | Url() | Email() | Code().
note $UiDisplayType :: doc("type ui-display-type; kind enum; values text,rich-text,datetime,date,duration,count,number,money,percent,boolean,status,choice,person,reference,references,tags,language,media,url,email,code; name: UI Display Type; description: The display types of the design system (docs/design-system.md, Display types): how the interpreter draws the value of a field. Each applies to certain field types, which the kernel checks when a presentation is defined.").
derive $UiDisplayType :: [eq, cmp].
type $UiFieldDisplay :: UiFieldDisplay(display: adt(strata.types.UiDisplayType, []), props: option(map(str, str))).
note $UiFieldDisplay :: doc("type ui-field-display; kind struct; wire snake_case; name: UI Field Display; description: How one field of an object type is drawn: its display type and the props that display type takes (for example style=relative for a datetime), each a string.").
derive $UiFieldDisplay :: [eq, cmp].
type $UiPresentation :: UiPresentation(object: adt(strata.types.ObjectTypeId, []), title: option(adt(strata.types.FieldId, [])), fields: map(adt(strata.types.FieldId, []), adt(strata.types.UiFieldDisplay, []))).
note $UiPresentation :: doc("type ui-presentation; kind struct; wire snake_case; name: UI Presentation; description: The presentation of one object type (D-8250): the field whose text titles a record, and the display type of each field it declares. A field that names none is drawn by its type. The kernel checks that the object type and every named field exist and that each display type applies to the field type (ui.binding.unknown-object, ui.binding.unknown-field, ui.binding.display-type, ui.binding.title).").
derive $UiPresentation :: [eq, cmp].
type $UiErrorMessage :: UiErrorMessage(on: adt(strata.types.UiErrorOn, []), kinds: array(str), text: str, fallback: option(str), field: option(adt(strata.types.UiErrorField, [])), applies_to: array(str)).
note $UiErrorMessage :: doc("type ui-error-message; kind struct; wire snake_case; fields applies_to=applies-to; name: UI Error Message; description: The wording of a refusal of a tenant form or action: of a failed check of one of kinds (on check) or of an error code (on error); empty kinds words every other one. applies-to: the forms and actions it words, before the messages for all; empty: all of them.").
derive $UiErrorMessage :: [eq, cmp].
type $UiErrorOn :: Check() | Error().
note $UiErrorOn :: doc("type ui-error-on; kind enum; values check,error; name: UI Error On; description: What an error message words: a failed check of the reply, or its error code.").
derive $UiErrorOn :: [eq, cmp].
type $UiErrorField :: Name() | Prefix().
note $UiErrorField :: doc("type ui-error-field; kind enum; values name,prefix; name: UI Error Field; description: The field of a form an error message is shown on: the field the check names, or the field whose name starts the check's name.").
derive $UiErrorField :: [eq, cmp].
type $SegmentKey :: SegmentKey(v: str).
note $SegmentKey :: doc("type segment-key; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: segment-key; description: The id of a segment inside a bundle, [a-z][a-z0-9_]*, at most 64 bytes. The segment-id of an installed segment is derived from the tenant and this key (D-6583).").
derive $SegmentKey :: [eq, cmp].
type $SegmentDecl :: SegmentDecl(name: str, subject_type: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expression, []), refresh_seconds: option(u32), principal_field: option(adt(strata.types.FieldId, [])), visible_to_members: option(bool)).
note $SegmentDecl :: doc("type segment-decl; kind struct; wire snake_case; fields subject_type=subject-type,refresh_seconds=refresh-seconds,principal_field=principal-field,visible_to_members=visible-to-members; name: Segment Decl; description: A segment as a bundle declares it; the same inputs as define-segment, without the id, which is derived from the tenant and the key (D-6582). Fields. refresh-seconds: Required when the predicate reads the time: at least 60 and at most 86400 (define-segment). principal-field: The required unique string field of the subject type that holds the principal (SEG-1548); the field principal when absent. visible-to-members: Whether its members may list it; false when absent (SEG-1540).").
derive $SegmentDecl :: [eq, cmp].
type $LedgerUnitDecl :: LedgerUnitDecl(unit: adt(strata.types.LedgerUnit, []), description: str, expiry: option(adt(strata.types.LedgerExpiry, [])), transfer: option(adt(strata.types.LedgerTransferLimits, []))).
note $LedgerUnitDecl :: doc("type ledger-unit-decl; kind struct; wire snake_case; name: Ledger Unit Decl; description: A ledger unit as a bundle declares it; the inputs of declare-ledger-unit. expiry, when the unit has one, says how its credits expire (D-6553); an expiry is one to thirty-six periods. transfer, when the unit has it, is the programme's declaration of what one transfer of the unit may be (LDG-2916).").
derive $LedgerUnitDecl :: [eq, cmp].
type $LedgerTransferLimits :: LedgerTransferLimits(min: option(adt(strata.types.LedgerAmount, [])), max: option(adt(strata.types.LedgerAmount, []))).
note $LedgerTransferLimits :: doc("type ledger-transfer-limits; kind struct; wire snake_case; name: Ledger transfer limits; description: The amount a single transfer of a unit may move, which the programme declares (LDG-2916): at least min and at most max, either of them when set. A transfer is a transaction whose reason is transfer, of two entries, a debit of the sender and a credit of the recipient; its amount is that of the credit. The daily cap of transfers is the cap per period of the unit (LDG-014), not this.").
derive $LedgerTransferLimits :: [eq, cmp].
type $LedgerPoolDecl :: LedgerPoolDecl(pool: adt(strata.types.LedgerPoolName, []), description: str, parent: option(adt(strata.types.LedgerPoolName, []))).
note $LedgerPoolDecl :: doc("type ledger-pool-decl; kind struct; wire snake_case; name: Ledger Pool Decl; description: A ledger pool as a bundle declares it; the inputs of declare-ledger-pool. parent, when the pool has one, is the pool whose accounts it rolls up into (LDG-2909, LDG-2910): the account of the pool for a unit and scope is a child of the account of the parent for the same unit and scope. A parent is a declared pool, a pool is not its own ancestor (account-cycle), and a hierarchy is at most eight pools deep.").
derive $LedgerPoolDecl :: [eq, cmp].
type $MailTemplateDecl :: MailTemplateDecl(template: adt(strata.types.TemplateId, []), subject: str, body: adt(strata.types.StructuredBlocks, [])).
note $MailTemplateDecl :: doc("type mail-template-decl; kind struct; wire snake_case; name: Mail Template Decl; description: A mail template as a bundle declares it; the inputs of define-mail-template.").
derive $MailTemplateDecl :: [eq, cmp].
type $NoticeTemplateDecl :: NoticeTemplateDecl(template: adt(strata.types.TemplateId, []), title: str, body: adt(strata.types.StructuredBlocks, [])).
note $NoticeTemplateDecl :: doc("type notice-template-decl; kind struct; wire snake_case; name: Notice Template Decl; description: A notice template as a bundle declares it: the text of an inbox notice that names the template, with the token syntax of a mail template.").
derive $NoticeTemplateDecl :: [eq, cmp].
type $TokenDecl :: TokenDecl(name: str, expression: adt(strata.types.Expression, []), fallback: str).
note $TokenDecl :: doc("type token-decl; kind struct; wire snake_case; name: Token Decl; description: A token as a bundle declares it; the inputs of define-token.").
derive $TokenDecl :: [eq, cmp].
type $CapabilityDef :: CapabilityDef(id: adt(strata.types.CapabilityName, []), name: str, description: str).
note $CapabilityDef :: doc("type capability-def; kind struct; wire snake_case; name: Capability Def; description: A capability a product declares (D-6590). The id begins with the namespace of its product, and the capability guards only the operations of that product.").
derive $CapabilityDef :: [eq, cmp].
type $BundleSections :: BundleSections(objects: option(map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, []))), roles: option(map(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, []))), role_permissions: option(map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))), capabilities: option(array(adt(strata.types.CapabilityDef, []))), policies: option(map(adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, []))), queries: option(map(adt(strata.types.QueryId, []), adt(strata.types.QueryDef, []))), views: option(map(adt(strata.types.ViewId, []), adt(strata.types.ViewDef, []))), workflows: option(map(adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, []))), segments: option(map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))), settings: option(array(adt(strata.types.SettingDef, []))), ledger_units: option(array(adt(strata.types.LedgerUnitDecl, []))), ledger_pools: option(array(adt(strata.types.LedgerPoolDecl, []))), ledger_limits: option(array(adt(strata.types.LedgerLimit, []))), mail_templates: option(array(adt(strata.types.MailTemplateDecl, []))), notice_templates: option(array(adt(strata.types.NoticeTemplateDecl, []))), tokens: option(array(adt(strata.types.TokenDecl, []))), triggers: option(array(adt(strata.types.TriggerDef, []))), automations: option(array(adt(strata.types.AutomationDef, []))), operations: option(array(adt(strata.types.TenantOperationDef, []))), holds: option(array(adt(strata.types.HoldRule, []))), event_kinds: option(array(adt(strata.types.EventKindDecl, []))), ui: option(map(str, adt(strata.types.UiElement, []))), separations: option(array(adt(strata.types.SeparationDef, [])))).
note $BundleSections :: doc("type bundle-sections; kind struct; wire snake_case; fields role_permissions=role-permissions,ledger_units=ledger-units,ledger_pools=ledger-pools,ledger_limits=ledger-limits,mail_templates=mail-templates,notice_templates=notice-templates,event_kinds=event-kinds; name: Bundle Sections; description: separations: The separations of duties of the product (D-8482, ADM-1642). ui: The interface elements of the product, by id (D-8250, INT-3250). The sections of a tenant bundle, one for each kind of entity a tenant declares (D-6580). A section a bundle does not use is left out. Every entry is declared metadata, never code (INT-155), and every id in it is local to the product: install namespaces it (D-6582). Fields. objects: Record types, with their fields, constraints, retention, publication and language declarations. settings: Setting definitions of the product (SET-001); a definition with the name of a platform definition is refused (SET-003). ledger-limits: The pools and limits of the product, applied after its units and pools exist. triggers: The triggers of the product (D-6520, WFL-1520). automations: The automations of the product (D-6521). operations: The composite operations of the product (D-6546). holds: The hold rules of the product (D-8400). event-kinds: The event kinds the product declares, which a trigger may select (SCH-1576, INT-3203).").
derive $BundleSections :: [eq, cmp].
type $PersonalKind :: Name() | EmailAddress() | PhoneNumber() | PostalAddress() | Identifier() | DateOfBirth() | Location() | Financial() | SpecialCategory() | FreeText() | File() | Other().
note $PersonalKind :: doc("type personal-kind; kind enum; values name,email-address,phone-number,postal-address,identifier,date-of-birth,location,financial,special-category,free-text,file,other; name: Personal Kind; description: The kind of personal data a field holds (PRV-379). free-text is prose that a person wrote, rich text included; file is a file a person supplied; special-category is health, belief, biometric and the other categories that law names.").
derive $PersonalKind :: [eq, cmp].
type $DataSubject :: Creator() | Field(field: adt(strata.types.FieldId, [])).
note $DataSubject :: doc("type data-subject; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Creator=unit:creator,Field=struct:field; name: Data Subject; description: Whose data a field holds. creator: the principal that created the record. field: the principal named by another field of the same record, which holds a principal id or a reference to the record of a person (D-6584).").
derive $DataSubject :: [eq, cmp].
type $PersonalDeclaration :: PersonalDeclaration(kind: adt(strata.types.PersonalKind, []), subject: adt(strata.types.DataSubject, []), searchable: bool).
note $PersonalDeclaration :: doc("type personal-declaration; kind struct; wire snake_case; name: Personal Declaration; description: The personal data of a field of a tenant record type. The field is sealed under the key of its subject (PRV-358). Fields. searchable: True when the search index may hold the field. Default false: the index holds no value of a personal field that is not searchable (D-6585).").
derive $PersonalDeclaration :: [eq, cmp].
type $RetentionStart :: Created() | LastChanged() | Field(field: adt(strata.types.FieldId, [])).
note $RetentionStart :: doc("type retention-start; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Created=unit:created,LastChanged=unit:last-changed,Field=struct:field; name: Retention Start; description: What a retention period counts from: the creation of the record, its last change, or a timestamp field of the record.").
derive $RetentionStart :: [eq, cmp].
type $RetentionRule :: RetentionRule(days: u32, from: adt(strata.types.RetentionStart, [])).
note $RetentionRule :: doc("type retention-rule; kind struct; wire snake_case; name: Retention Rule; description: How long records of a type are kept; a record whose period has ended is deleted by a scheduled job (PRV-357), with the reach of an erasure (PRV-1586). Fields. days: The period the type asks for; the tenant policy sets it within the bounds of the platform (PRV-356).").
derive $RetentionRule :: [eq, cmp].
type $RenditionDef :: RenditionDef(name: str, width: u32, height: u32, format: str).
note $RenditionDef :: doc("type rendition-def; kind struct; wire snake_case; name: Rendition Def; description: A rendition a file field declares: a name, the largest width and height in pixels, and the output media type. Produced by a job of the upload scanner (CMS-009, D-6589).").
derive $RenditionDef :: [eq, cmp].
type $LanguageTag :: LanguageTag(v: str).
note $LanguageTag :: doc("type language-tag; kind id; constraints pattern=^[a-z]{2,3}(-[a-z0-9]{2,8})*$ maxLength=35; name: language-tag; description: A language by its BCP 47 tag in lower case for the language and the script or region as written: en, fr-ca, zh-hant.").
derive $LanguageTag :: [eq, cmp].
type $PublicationDef :: PublicationDef(state_field: adt(strata.types.FieldId, []), draft: str, published: str, withdrawn: str, in_review: option(str), approved: option(str), time_field: option(adt(strata.types.FieldId, [])), review_workflow: option(adt(strata.types.WorkflowId, [])), review_run_field: option(adt(strata.types.FieldId, []))).
note $PublicationDef :: doc("type publication-def; kind struct; wire snake_case; fields state_field=state-field,in_review=in-review,time_field=time-field,review_workflow=review-workflow,review_run_field=review-run-field; name: Publication Def; description: The publication state and time of a content type (D-6592). A type that declares it has the contracts publish-content, withdraw-content, submit-for-review and schedule-publication; every state named is a state of the workflow of state-field. Fields. state-field: The workflow field of the type that holds its publication state. in-review: The state of a record submitted for review; absent when the type is not marked for review. approved: The state of a record whose review ended in approval; absent when the type is not marked for review. time-field: A timestamp field that holds the publication time; a record with a value in it is published at that time (WFL-011). review-workflow: The workflow whose run is the review of a record (CMS-156). review-run-field: The field that holds the run-id of the review in progress.").
derive $PublicationDef :: [eq, cmp].
type $TenantCatalogue :: TenantCatalogue(products: option(map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))), capabilities: option(map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))), segments: option(map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))), settings: option(map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))), ledger_units: option(map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, []))), ledger_pools: option(map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, []))), ledger_limits: option(array(adt(strata.types.LedgerLimit, []))), mail_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))), notice_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))), tokens: option(map(str, adt(strata.types.TokenDecl, [])))).
note $TenantCatalogue :: doc("type tenant-catalogue; kind struct; wire kebab-case; fields ledger_units=ledger-units,ledger_pools=ledger-pools,ledger_limits=ledger-limits,mail_templates=mail-templates,notice_templates=notice-templates; name: Tenant Catalogue; description: What a tenant declares beyond its schema: the products installed with the entities each owns, the capabilities, segments, setting definitions, ledger units, pools and limits, mail and notice templates and tokens (D-6580, D-6582). It is held beside the tenant schema and changes in the same commit as the schema, so a product installs, upgrades or removes as one change (D-6581). The tenant schema and schema-change are unchanged, so no schema hash changes and no kernel function over a schema change has to. Fields. products: The products installed in the tenant, each with the entities it owns (D-6582). capabilities: Capabilities of installed products (D-6590). Superseded for products, mail templates, notice templates and tokens by D-7341: the kernel holds them as members of tenant-schema, changed by schema changes of one change-schema intent; this type states the sections of the catalogue that a product may fill.").
derive $TenantCatalogue :: [eq, cmp].
type $TenantConfigChange :: DefineCapability(value: adt(strata.types.CapabilityDef, [])) | RemoveCapability(value: adt(strata.types.CapabilityName, [])) | DefineSegment(key: adt(strata.types.SegmentKey, []), segment: adt(strata.types.SegmentDecl, [])) | RemoveSegment(value: adt(strata.types.SegmentKey, [])) | DefineSetting(value: adt(strata.types.SettingDef, [])) | RemoveSetting(value: adt(strata.types.SettingId, [])) | DeclareLedgerUnit(value: adt(strata.types.LedgerUnitDecl, [])) | DeclareLedgerPool(value: adt(strata.types.LedgerPoolDecl, [])) | SetLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | DefineMailTemplate(value: adt(strata.types.MailTemplateDecl, [])) | RemoveMailTemplate(value: adt(strata.types.TemplateId, [])) | DefineNoticeTemplate(value: adt(strata.types.NoticeTemplateDecl, [])) | RemoveNoticeTemplate(value: adt(strata.types.TemplateId, [])) | DefineToken(value: adt(strata.types.TokenDecl, [])) | RemoveToken(value: str).
note $TenantConfigChange :: doc("type tenant-config-change; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes DefineCapability=newtype:define-capability,RemoveCapability=newtype:remove-capability,DefineSegment=struct:define-segment,RemoveSegment=newtype:remove-segment,DefineSetting=newtype:define-setting,RemoveSetting=newtype:remove-setting,DeclareLedgerUnit=newtype:declare-ledger-unit,DeclareLedgerPool=newtype:declare-ledger-pool,SetLedgerLimit=newtype:set-ledger-limit,RemoveLedgerLimit=newtype:remove-ledger-limit,DefineMailTemplate=newtype:define-mail-template,RemoveMailTemplate=newtype:remove-mail-template,DefineNoticeTemplate=newtype:define-notice-template,RemoveNoticeTemplate=newtype:remove-notice-template,DefineToken=newtype:define-token,RemoveToken=newtype:remove-token; name: Tenant Config Change; description: The edits of the tenant catalogue that a bundle makes: capabilities, segments, settings, ledger units, pools and limits, mail and notice templates and tokens. They commit together with the schema-change edits of the same product change (D-6581). The platform session contracts define-segment, declare-ledger-unit, declare-ledger-pool, set-ledger-limit, setting-save-definition, define-mail-template and define-token stay and lower onto these edits.").
derive $TenantConfigChange :: [eq, cmp].
type $ProductChange :: Install(product: adt(strata.types.ProductId, []), version: str, platform: adt(strata.types.PlatformCompat, []), schema: array(adt(strata.types.SchemaChange, [])), config: array(adt(strata.types.TenantConfigChange, []))) | Upgrade(product: adt(strata.types.ProductId, []), from: str, to: str, platform: adt(strata.types.PlatformCompat, []), schema: array(adt(strata.types.SchemaChange, [])), config: array(adt(strata.types.TenantConfigChange, [])), removes: array(adt(strata.types.EntityRef, []))) | Remove(product: adt(strata.types.ProductId, []), delete_records: bool).
note $ProductChange :: doc("type product-change; kind union; encoding tag=external variantCase=PascalCase; wire kebab-case; shapes Install=struct:install,Upgrade=struct:upgrade,Remove=struct:remove; fields Remove.delete_records=delete-records; name: Product Change; description: The change that installs, upgrades or removes one product (D-6581). install and upgrade carry the schema edits and the catalogue edits of the bundle, with ids already namespaced; they are applied together or not at all, in one commit that raises the schema version once. upgrade names the entities of the earlier version that the new one drops. remove carries no edits: the kernel finds the entities the product owns in the catalogue (D-6582). Superseded for products, mail templates, notice templates and tokens by D-7341: the kernel holds them as members of tenant-schema, changed by schema changes of one change-schema intent; this type states the sections of the catalogue that a product may fill.").
derive $ProductChange :: [eq, cmp].
type $ConfigBound :: PlatformFixed() | Tightenable().
note $ConfigBound :: doc("type config-bound; kind enum; values platform-fixed,tightenable; name: Config Bound; description: Who may change a configuration value. platform-fixed: only a platform release changes it. tightenable: the platform holds a default as data, and a realm or a tenant may set a value only on the stricter side of it, never the looser (D-535, D-6594). Each value below states which it is.").
derive $ConfigBound :: [eq, cmp].
type $RegistrationMode :: Open() | Closed().
note $RegistrationMode :: doc("type registration-mode; kind enum; values open,closed; name: Registration Mode; description: Whether sign-up (CT-057) accepts a new address. closed refuses it with the invalid error; an invitation still creates an account.").
derive $RegistrationMode :: [eq, cmp].
type $PasswordPolicy :: PasswordPolicy(min_length: option(u32), breached_list: option(bool)).
note $PasswordPolicy :: doc("type password-policy; kind struct; wire snake_case; fields min_length=min-length,breached_list=breached-list; name: Password Policy; description: The password rules of a realm. Fields. min-length: tightenable: a realm may raise the minimum the platform holds, never lower it. breached-list: platform-fixed true: the breached-password check always applies (IDN-252).").
derive $PasswordPolicy :: [eq, cmp].
type $RealmSettings :: RealmSettings(lockout_failures: option(u32), lockout_seconds: option(u32), source_failures: option(u32), source_window_seconds: option(u32), realm_slowdown_failures: option(u32), session_idle_seconds: option(u32), session_absolute_seconds: option(u32), allowed_second_factors: option(array(adt(strata.types.CredentialKind, []))), second_factor_prompts_per_hour: option(u32), links_per_address_per_hour: option(u32), recovery_delay_seconds: option(u32), network_context_recheck: option(bool), password: option(adt(strata.types.PasswordPolicy, [])), registration: option(adt(strata.types.RegistrationMode, []))).
note $RealmSettings :: doc("type realm-settings; kind struct; wire snake_case; fields lockout_failures=lockout-failures,lockout_seconds=lockout-seconds,source_failures=source-failures,source_window_seconds=source-window-seconds,realm_slowdown_failures=realm-slowdown-failures,session_idle_seconds=session-idle-seconds,session_absolute_seconds=session-absolute-seconds,allowed_second_factors=allowed-second-factors,second_factor_prompts_per_hour=second-factor-prompts-per-hour,links_per_address_per_hour=links-per-address-per-hour,recovery_delay_seconds=recovery-delay-seconds,network_context_recheck=network-context-recheck; name: Realm Settings; description: The numbers and switches of a realm that the text names (D-535, D-700, D-6594). A value left out takes the platform default, which the platform holds as data and changes only by a release. The platform also holds a floor and a ceiling for each number; a value outside them is refused with the invalid error. Fields. lockout-failures: tightenable (lower only). Failed password attempts before an account is refused; the platform default is ten (D-700). lockout-seconds: tightenable (higher only). Seconds an account is refused after the failures; the platform default is thirty (D-700). source-failures: tightenable (lower only). Failed attempts from one source in its window before the source is refused; the platform default is one hundred (D-700). source-window-seconds: tightenable (higher only). The window of source-failures; the platform default is nine hundred (D-700). realm-slowdown-failures: tightenable (lower only). Failures across the realm in the window before attempts are slowed; the platform default is one thousand (D-700). session-idle-seconds: tightenable (lower only). Idle lifetime of a session; the platform default is twelve hours (IDN-259, D-700). session-absolute-seconds: tightenable (lower only). Absolute lifetime of a session; the platform default is fourteen days (IDN-259, D-700). allowed-second-factors: tightenable (a subset only): password is never a second factor. The platform default is passkey and totp (IDN-267, IDN-268). second-factor-prompts-per-hour: tightenable (lower only). Second-factor prompts to one account in an hour; the platform default is five (D-700). links-per-address-per-hour: tightenable (lower only). Sign-in links to one address in an hour; the platform default is five (D-700). recovery-delay-seconds: tightenable (higher only). Delay before account recovery completes; the platform default is twenty-four hours (IDN-265, D-700). network-context-recheck: tightenable (true only). A sensitive operation needs a fresh authentication when the session appears from another network context (IDN-260); the platform default is true. registration: tightenable (closed only). The platform default is open.").
derive $RealmSettings :: [eq, cmp].
type $FileLimits :: FileLimits(max_bytes: option(u64), max_decompressed_bytes: option(u64), address_max_seconds: option(u32)).
note $FileLimits :: doc("type file-limits; kind struct; wire snake_case; fields max_bytes=max-bytes,max_decompressed_bytes=max-decompressed-bytes,address_max_seconds=address-max-seconds; name: File Limits; description: The file limits of a tenant. Fields. max-bytes: tightenable (lower only). The largest file of the tenant; the platform maximum is 104857600 bytes (D-6589). max-decompressed-bytes: tightenable (lower only), at most the limit of the plan (CMS-263). address-max-seconds: tightenable (lower only). The longest expiry of a signed address; the platform maximum is 3600 seconds (D-6588).").
derive $FileLimits :: [eq, cmp].
type $TenantSettings :: TenantSettings(audit_retention_days: option(u32), outbound_allow_list: option(array(adt(strata.types.Domain, []))), webhook_max_body_bytes: option(u64), files: option(adt(strata.types.FileLimits, [])), default_language: option(adt(strata.types.LanguageTag, [])), fallback_languages: option(array(adt(strata.types.LanguageTag, []))), forbid_platform_access: option(bool), breach_notice_hours: option(u32), retention_default_days: option(u32)).
note $TenantSettings :: doc("type tenant-settings; kind struct; wire snake_case; fields audit_retention_days=audit-retention-days,outbound_allow_list=outbound-allow-list,webhook_max_body_bytes=webhook-max-body-bytes,default_language=default-language,fallback_languages=fallback-languages,forbid_platform_access=forbid-platform-access,breach_notice_hours=breach-notice-hours,retention_default_days=retention-default-days; name: Tenant Settings; description: The configuration of a tenant beyond its realm (D-6594). A value left out takes the platform default. Fields. audit-retention-days: tightenable (higher only, up to the platform maximum). How long the audit log of the tenant is kept; the platform minimum is held as data. outbound-allow-list: tightenable (a subset only). The addresses a connector, a webhook or an agent may call (AGS-429); the platform adds none by default. webhook-max-body-bytes: tightenable (lower only). The largest webhook body the tenant accepts. default-language: The language a reader gets when the request names none (D-6593). Set by the tenant. fallback-languages: The languages tried, in order, when a record lacks the language asked for (CMS-010). forbid-platform-access: tightenable (true only). A grant of platform access to the tenant is refused (PRV-369); the platform default is false. breach-notice-hours: tightenable (lower only). The period within which a breach is reported to the owner (PRV-380). retention-default-days: The retention a record type without its own rule takes (PRV-356), within the platform bounds.").
derive $TenantSettings :: [eq, cmp].
type $TenantOperationId :: TenantOperationId(v: str).
note $TenantOperationId :: doc("type tenant-operation-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: tenant-operation-id; description: A tenant operation, [a-z][a-z0-9_]*, at most 64 bytes, unique within its tenant; the operation catalogue lists it as tenant.<id> (D-6549).").
derive $TenantOperationId :: [eq, cmp].
type $TenantOperationInput :: TenantOperationInput(name: str, ty: adt(strata.types.FieldType, []), required: bool, label: option(str)).
note $TenantOperationInput :: doc("type tenant-operation-input; kind struct; wire snake_case; name: Tenant operation input; description: One typed input of a tenant operation. Its value is read in the operation's expressions as param.<name>, coerced by its field type; a missing required input refuses the invocation (OPR-1540).").
derive $TenantOperationInput :: [eq, cmp].
type $TenantOperationInvokers :: TenantOperationInvokers(signed_in: bool, roles: set(adt(strata.types.RoleId, []))).
note $TenantOperationInvokers :: doc("type tenant-operation-invokers; kind struct; wire snake_case; fields signed_in=signed-in; name: Tenant operation invokers; description: Who may invoke a tenant operation (D-6547): every signed-in person of the tenant when signed-in is true, and the holders of the named roles.").
derive $TenantOperationInvokers :: [eq, cmp].
type $TenantOperationSubject :: TenantOperationSubject(object: adt(strata.types.ObjectTypeId, []), input: str, self_action: option(adt(strata.types.FieldId, []))).
note $TenantOperationSubject :: doc("type tenant-operation-subject; kind struct; wire snake_case; fields self_action=self-action; name: Tenant operation subject; description: The record a tenant operation loads before its conditions: the record of the object type whose id is the named input, read as the record scope of its conditions and steps. An invocation whose subject does not exist, or that the invoker may not read, is refused with not-found. self-action names a field of the subject that holds the principal the record is about; the operation then refuses an invocation by that same principal with self-action, whatever roles the invoker holds, and the refusal is audited (D-8405, ADM-1613).").
derive $TenantOperationSubject :: [eq, cmp].
type $TenantOperationCondition :: TenantOperationCondition(id: str, expr: adt(strata.types.Expr, []), error: str, message: str).
note $TenantOperationCondition :: doc("type tenant-operation-condition; kind struct; wire snake_case; name: Tenant operation condition; description: A condition of a tenant operation, evaluated on the state before any step; false or null refuses the invocation with the code error and the message (OPR-1542).").
derive $TenantOperationCondition :: [eq, cmp].
type $TenantOperationLeg :: TenantOperationLeg(owner: adt(strata.types.TenantOperationPostingOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.Expr, [])), amount: adt(strata.types.Expr, [])).
note $TenantOperationLeg :: doc("type tenant-operation-leg; kind struct; wire snake_case; name: Tenant operation leg; description: One leg of a post-ledger-transaction step: the account it posts to, by owner, unit and scope as a post-ledger step names them, and the signed amount an expression gives. The amounts of the legs of a unit net to zero (LDG-2903).").
derive $TenantOperationLeg :: [eq, cmp].
type $TenantOperationPostingOwner :: Invoker() | Pool(pool: adt(strata.types.LedgerPoolName, [])) | Principal(principal: adt(strata.types.Expr, [])).
note $TenantOperationPostingOwner :: doc("type tenant-operation-posting-owner; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Invoker=unit:invoker,Pool=struct:pool,Principal=struct:principal; name: Tenant operation posting owner; description: Whose account a posting step posts to: the invoker's, a pool's, or the principal an expression names.").
derive $TenantOperationPostingOwner :: [eq, cmp].
type $TenantOperationStep :: CreateRecord(id: str, object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | UpdateRecord(id: str, object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | DeleteRecord(id: str, object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, [])) | PostLedger(id: str, owner: adt(strata.types.TenantOperationPostingOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.Expr, [])), amount: adt(strata.types.Expr, []), reason: str, reference: option(adt(strata.types.Expr, []))) | ReverseLedger(id: str, posting: str, reference: adt(strata.types.Expr, []), reason: str) | PostLedgerTransaction(id: str, legs: array(adt(strata.types.TenantOperationLeg, [])), reason: str, reference: option(adt(strata.types.Expr, []))) | ReverseLedgerTransaction(id: str, transaction: str, reference: adt(strata.types.Expr, []), reason: str) | FindRecord(id: str, object: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expr, []), error: str) | Branch(id: str, test: adt(strata.types.BranchTest, []), matched: array(adt(strata.types.TenantOperationStep, [])), unmatched: array(adt(strata.types.TenantOperationStep, []))) | WriteSetting(id: str, setting: adt(strata.types.SettingId, []), level: adt(strata.types.OperationSettingLevel, []), value: adt(strata.types.Expr, [])).
note $TenantOperationStep :: doc("type tenant-operation-step; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes CreateRecord=struct:create-record,UpdateRecord=struct:update-record,DeleteRecord=struct:delete-record,PostLedger=struct:post-ledger,ReverseLedger=struct:reverse-ledger,PostLedgerTransaction=struct:post-ledger-transaction,ReverseLedgerTransaction=struct:reverse-ledger-transaction,FindRecord=struct:find-record,Branch=struct:branch,WriteSetting=struct:write-setting; optfields PostLedger.scope=required,PostLedger.reference=required,PostLedgerTransaction.reference=required; name: Tenant operation step; description: One step of a tenant operation (D-6546). Expressions are in the tenant rule language over the inputs (param), the subject record (record), the invoker (principal, has_role), now, balance, in_segment and setting. A later step reads the id of the record an earlier create-record step made as param.<step id> (D-6548). find-record reads the records of object the invoker may read (a record the invoker may not read is not a candidate, so its existence is not revealed); its predicate is evaluated with record as the candidate; it binds param.<id> to the one record that matches, or to null when none does, and refuses with error when more than one matches. branch runs its matched steps when its test holds, otherwise its unmatched steps; a branch holds only record and posting steps, not a find or another branch; post-ledger with reference names the record a posting is for (WG-5598), and its idempotency key is derived from the operation, the reference and the step id, so that reverse-ledger finds it again in a later invocation; reverse-ledger names a post-ledger step of the same operation by its id (posting) and reverses the entry that step made for the reference, posting the negated amount and naming the entry it corrects, under a key derived from the same reference; a reversal of a posting that was never made, or that was already reversed, is refused; test found is true when the find-record step named by the binding bound a record, and test condition is true when its expression holds. post-ledger-transaction posts one balanced transaction (D-8430) of its legs, each a posting to an account of its owner, unit and scope, in one commit: its idempotency key is derived like that of post-ledger (from the reference when it has one), the entry of leg n is keyed by it, a colon and n, and a leg that is refused refuses the whole step; reverse-ledger-transaction names a post-ledger-transaction step of the same operation by its id (transaction) and reverses the whole transaction that step made for the reference (D-8437): one new transaction of the negated entries, each naming the entry it corrects, keyed by the reference of the reversed one, so that it happens once whatever step asks for it; a transaction that was never posted is refused as transaction-not-found, one already reversed as already-reversed, and a reversal that would take a balance below its floor as overdraft. A binding made inside a branch is visible only in that branch's steps. write-setting (WG-5606) writes the setting (setting, a setting of the product) at the level (person, which takes the invoker's own value, or tenant, which needs setting-write-tenant) to the value the expression gives, under the rules the settings route applies: the definition's type, its allowed values, the setting's revision and one setting-changed event for the write.").
derive $TenantOperationStep :: [eq, cmp].
type $BranchTest :: Found(binding: str) | Condition(expr: adt(strata.types.Expr, [])).
note $BranchTest :: doc("type branch-test; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Found=struct:found,Condition=struct:condition; name: Branch test; description: The test of a branch step of a tenant operation: found is true when the find-record step named by binding bound a record; condition is true when its expression holds, evaluated as the steps of the operation are (null or false is not true).").
derive $BranchTest :: [eq, cmp].
type $OperationSettingLevel :: Person() | Tenant().
note $OperationSettingLevel :: doc("type operation-setting-level; kind enum; values person,tenant; name: Operation setting level; description: The level a tenant operation writes a setting at (WG-5606): the invoker's own person value, or the tenant value, which needs setting-write-tenant. A step writes no platform or team value.").
derive $OperationSettingLevel :: [eq, cmp].
type $TenantOperationDef :: TenantOperationDef(id: adt(strata.types.TenantOperationId, []), label: str, inputs: array(adt(strata.types.TenantOperationInput, [])), invokers: adt(strata.types.TenantOperationInvokers, []), subject: option(adt(strata.types.TenantOperationSubject, [])), conditions: array(adt(strata.types.TenantOperationCondition, [])), steps: array(adt(strata.types.TenantOperationStep, [])), agent_policy: option(adt(strata.types.AgentPolicy, []))).
note $TenantOperationDef :: doc("type tenant-operation-def; kind struct; wire snake_case; fields agent_policy=agent-policy; optfields subject=required; name: Tenant Operation Def; description: A tenant operation as tenant metadata (D-6546): the value of tenant-schema.operations, written by the schema changes define-operation and remove-operation. At most sixteen steps, at most eight of them post-ledger, each condition at most two hundred nodes (OPR-1549). Defining one is refused unless the definer holds, without a condition, each action on an object type its record steps use and ledger-post when it posts (OPR-1547). agent-policy says what the operation does for an agent, direct, preview, approval or deny, and is deny when absent (D-8401, ADM-1606).").
derive $TenantOperationDef :: [eq, cmp].
type $TenantOperationInvocation :: TenantOperationInvocation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), dry_run: option(bool)).
note $TenantOperationInvocation :: doc("type tenant-operation-invocation; kind struct; wire snake_case; fields dry_run=dry-run; name: Tenant operation invocation; description: One request to run a tenant operation: the operation, its inputs and whether it is a dry run. The idempotency key is the input idempotency-key of the contracts invoke-tenant-operation and decide-tenant-operation, beside it (D-6595). The kernel intent invoke-operation carries the operation, the inputs and that key.").
derive $TenantOperationInvocation :: [eq, cmp].
type $TenantOperationResult :: TenantOperationResult(operation: adt(strata.types.TenantOperationId, []), replayed: bool, created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, [])), entries: array(adt(strata.types.LedgerEntry, [])), revision: adt(strata.types.StateRevision, [])).
note $TenantOperationResult :: doc("type tenant-operation-result; kind struct; wire snake_case; name: Tenant operation result; description: What an accepted invocation changed, in step order; replayed when it is the recorded result of an earlier invocation with the same key (OPR-1544).").
derive $TenantOperationResult :: [eq, cmp].
type $UniqueDef :: UniqueDef(id: adt(strata.types.ConstraintId, []), fields: array(adt(strata.types.FieldId, [])), message: str).
note $UniqueDef :: doc("type unique-def; kind struct; wire snake_case; name: Unique Def; description: A composite unique constraint of a tenant object type over two to four of its fields (D-6558), held in object-type-def.unique and changed by the schema changes define-unique and remove-unique. A create or update that gives two records of the type equal values in every field is refused naming the constraint (CMS-1554); a record with null in any of the fields is not constrained (CMS-1555).").
derive $UniqueDef :: [eq, cmp].
type $LedgerScope :: LedgerScope(v: str).
note $LedgerScope :: doc("type ledger-scope; kind scalar; constraints maxLength=128; name: Ledger scope; description: The scope of a ledger account that the poster chooses, such as the id of a promotion; empty by default (D-6551). It holds no personal data.").
derive $LedgerScope :: [eq, cmp].
type $LedgerExpiry :: LedgerExpiry(period: adt(strata.types.LedgerPeriod, []), periods: u32).
note $LedgerExpiry :: doc("type ledger-expiry; kind struct; wire snake_case; name: Ledger expiry; description: How credits of a unit expire (D-6553): a credit expires when the given number of periods, one to thirty-six, after the period that contains it have ended.").
derive $LedgerExpiry :: [eq, cmp].
type $LedgerBucket :: LedgerBucket(period_start: adt(strata.types.Timestamp, []), remaining: u64).
note $LedgerBucket :: doc("type ledger-bucket; kind struct; wire snake_case; fields period_start=period-start; name: Ledger bucket; description: The credit of one period that an account has not yet spent or expired (D-6553).").
derive $LedgerBucket :: [eq, cmp].
type $LedgerOrder :: GreatestFirst() | LeastFirst().
note $LedgerOrder :: doc("type ledger-order; kind enum; values greatest-first,least-first; name: ledger-order; description: The order of a ranked listing of accounts.").
derive $LedgerOrder :: [eq, cmp].
type $LedgerAccountRank :: LedgerAccountRank(owner: adt(strata.types.LedgerOwner, []), scope: adt(strata.types.LedgerScope, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64).
note $LedgerAccountRank :: doc("type ledger-account-rank; kind struct; wire snake_case; fields last_sequence=last-sequence; name: Ledger account rank; description: One account in a ranked listing (LDG-1543).").
derive $LedgerAccountRank :: [eq, cmp].
type $LedgerDefinitions :: LedgerDefinitions(units: array(adt(strata.types.LedgerUnit, [])), pools: array(adt(strata.types.LedgerPoolName, [])), limits: array(adt(strata.types.LedgerLimit, []))).
note $LedgerDefinitions :: doc("type ledger-definitions; kind struct; wire snake_case; name: Ledger definitions; description: The units, pools and limits a tenant has declared (LDG-1548).").
derive $LedgerDefinitions :: [eq, cmp].
type $LedgerDefinitionRef :: Unit(unit: adt(strata.types.LedgerUnit, [])) | Pool(pool: adt(strata.types.LedgerPoolName, [])) | Limit(unit: adt(strata.types.LedgerUnit, []), owner: option(adt(strata.types.LedgerOwner, [])), scope: option(adt(strata.types.LedgerScope, []))).
note $LedgerDefinitionRef :: doc("type ledger-definition-ref; kind union; encoding tag=external variantCase=snake_case; wire snake_case; shapes Unit=struct:unit,Pool=struct:pool,Limit=struct:limit; name: Ledger definition ref; description: A unit, a pool or a limit to remove (LDG-1549).").
derive $LedgerDefinitionRef :: [eq, cmp].
type $SegmentSummary :: SegmentSummary(segment: adt(strata.types.SegmentId, []), name: str, since: adt(strata.types.Timestamp, [])).
note $SegmentSummary :: doc("type segment-summary; kind struct; wire snake_case; name: Segment summary; description: A segment the caller belongs to, in the answer of list-my-segments (SEG-1540).").
derive $SegmentSummary :: [eq, cmp].
type $SegmentCount :: SegmentCount(segment: adt(strata.types.SegmentId, []), count: u64, examined: u32).
note $SegmentCount :: doc("type segment-count; kind struct; wire snake_case; name: Segment count; description: The answer of count-segment-members: the members the reader may read, and the memberships examined (0 when the kept count answered).").
derive $SegmentCount :: [eq, cmp].
type $SegmentPreview :: SegmentPreview(matched: u32, examined: u32).
note $SegmentPreview :: doc("type segment-preview; kind struct; wire snake_case; name: Segment preview; description: The counts in the answer of preview-segment-predicate (SEG-1542); the cursor of the next persons is its next output.").
derive $SegmentPreview :: [eq, cmp].
type $TriggerId :: TriggerId(v: str).
note $TriggerId :: doc("type trigger-id; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: trigger-id; description: A trigger of a tenant, [a-z][a-z0-9_]*, at most 64 bytes (D-6520).").
derive $TriggerId :: [eq, cmp].
type $StepName :: StepName(v: str).
note $StepName :: doc("type step-name; kind id; constraints pattern=^[a-z][a-z0-9_]*$ maxLength=64; name: step-name; description: The name of one step of an automation, [a-z][a-z0-9_]*, at most 64 bytes. The outputs of the step are bound in later steps as param.<step-name>_<output> (D-6523).").
derive $StepName :: [eq, cmp].
type $TriggerEvent :: RecordCreated(object: adt(strata.types.ObjectTypeId, [])) | RecordUpdated(object: adt(strata.types.ObjectTypeId, []), transition: option(str)) | RecordDeleted(object: adt(strata.types.ObjectTypeId, [])) | SegmentEntered(segment: adt(strata.types.SegmentId, [])) | SegmentExited(segment: adt(strata.types.SegmentId, [])) | LedgerPosted(unit: adt(strata.types.LedgerUnit, [])) | SettingChanged(setting: adt(strata.types.SettingId, [])) | ScheduleDue(schedule: adt(strata.types.ScheduleId, [])) | InboundWebhook(endpoint: str) | DeclaredEvent(kind: adt(strata.types.EventKind, [])).
note $TriggerEvent :: doc("type trigger-event; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes RecordCreated=struct:record-created,RecordUpdated=struct:record-updated,RecordDeleted=struct:record-deleted,SegmentEntered=struct:segment-entered,SegmentExited=struct:segment-exited,LedgerPosted=struct:ledger-posted,SettingChanged=struct:setting-changed,ScheduleDue=struct:schedule-due,InboundWebhook=struct:inbound-webhook,DeclaredEvent=struct:declared-event; name: Trigger event; description: The published catalogue of the events a trigger may subscribe to (INT-153, D-6522). Each variant names a domain event kind and what narrows it. The parameters each binds for the condition and the run are stated in D-6523: record events bind the scopes old and new; every event binds param.seq, param.at and param.hop. declared-event selects the events of a kind that a tenant declares (SCH-1576): the kind begins with app., and the event binds param.kind.").
derive $TriggerEvent :: [eq, cmp].
type $TriggerDef :: TriggerDef(id: adt(strata.types.TriggerId, []), on: adt(strata.types.TriggerEvent, []), condition: option(adt(strata.types.Expr, [])), automation: adt(strata.types.WorkflowId, []), paused: option(bool), defined_by: option(adt(strata.types.PrincipalId, [])), defined_at: option(adt(strata.types.Timestamp, []))).
note $TriggerDef :: doc("type trigger-def; kind struct; wire snake_case; fields defined_by=defined-by,defined_at=defined-at; name: Trigger definition; description: A trigger as tenant metadata (WFL-1520), held in tenant-schema.triggers and changed by define-trigger and remove-trigger: the event it subscribes to, a condition in the tenant rule language evaluated in the transaction of the event (D-6524), and the automation it starts. An automation is named by a workflow-id (D-6521). The kernel refuses a trigger whose automation, object type or transition does not exist, or whose condition does not check against the parameters its event binds (D-6523) as a truth value; a tenant holds at most one hundred. defined-by and defined-at are written by define-trigger from the context, never from the input (D-7204, WFL-2201).").
derive $TriggerDef :: [eq, cmp].
type $RunAs :: RunAs(roles: set(adt(strata.types.RoleId, []))).
note $RunAs :: doc("type run-as; kind struct; wire snake_case; name: Run-as authority; description: The authority of an automation (D-6525): the tenant roles its automation principal, automation:<workflow-id>, holds. Each role must be one the definer may confer under ADM-152 when the automation is defined, and is checked again whenever the definer's authority changes (WFL-1529).").
derive $RunAs :: [eq, cmp].
type $StepRetry :: StepRetry(attempts: u32, first_delay: option(adt(strata.types.DurationMs, [])), max_delay: option(adt(strata.types.DurationMs, []))).
note $StepRetry :: doc("type step-retry; kind struct; wire snake_case; fields first_delay=first-delay,max_delay=max-delay; name: Step retry policy; description: How a failed attempt of a step is retried (SCH-1525, D-6529): at most attempts attempts in all, from 1 to 10 (default 5); the delay before the second attempt is first-delay (default 10 seconds) and doubles for each later attempt up to max-delay (default one hour, at most one day). Durations are in milliseconds.").
derive $StepRetry :: [eq, cmp].
type $AutomationStep :: CreateRecord(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | UpdateRecord(object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, [])) | PostLedger(owner: adt(strata.types.Expr, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.Expr, []), reason: str) | SendMail(template: adt(strata.types.TemplateId, []), to: option(adt(strata.types.Expr, [])), address: option(adt(strata.types.Expr, [])), segment: option(adt(strata.types.SegmentId, [])), category: option(str)) | CreateNotice(template: adt(strata.types.TemplateId, []), to: option(adt(strata.types.Expr, [])), segment: option(adt(strata.types.SegmentId, [])), record: option(adt(strata.types.Expr, []))) | SendDigest(category: adt(strata.types.MessageCategoryId, []), template: adt(strata.types.TemplateId, []), since: adt(strata.types.Timestamp, []), until: adt(strata.types.Timestamp, []), recipient: option(adt(strata.types.SendRecipient, [])), reference: option(adt(strata.types.SendReference, [])), idempotency_key: option(str)) | CallWebhook(subscription: adt(strata.types.Identifier, []), body: map(str, adt(strata.types.Expr, []))) | WaitFor(duration: adt(strata.types.DurationMs, [])) | WaitUntil(at: adt(strata.types.Expr, [])) | Branch(condition: adt(strata.types.Expr, []), object: option(adt(strata.types.ObjectTypeId, [])), record: option(adt(strata.types.Expr, [])), then: adt(strata.types.StepName, []), else: adt(strata.types.StepName, [])) | FanOut(segment: adt(strata.types.SegmentId, []), batch: u32, each: adt(strata.types.StepName, [])) | RequestApproval(policy: adt(strata.types.PolicyId, []), timeout: adt(strata.types.DurationMs, []), approved: adt(strata.types.StepName, []), refused: adt(strata.types.StepName, [])) | End() | InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Expr, []))).
note $AutomationStep :: doc("type automation-step; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes CreateRecord=struct:create-record,UpdateRecord=struct:update-record,DeleteRecord=struct:delete-record,PostLedger=struct:post-ledger,SendMail=struct:send-mail,CreateNotice=struct:create-notice,SendDigest=struct:send-digest,CallWebhook=struct:call-webhook,WaitFor=struct:wait-for,WaitUntil=struct:wait-until,Branch=struct:branch,FanOut=struct:fan-out,RequestApproval=struct:request-approval,End=unit:end,InvokeOperation=struct:invoke-operation; fields SendDigest.idempotency_key=idempotency-key; name: Automation step; description: The published step catalogue (D-506, INT-153, D-6522): every kind of step an automation may name, with its typed inputs. An expression input is an expression of the tenant rule language (written as text in a product file), evaluated against the run's parameters (D-6523). The outputs of each kind are the variant of automation-step-result of the same name. post-ledger carries out a posting in the atomic operation form that WG-5032 specifies; send-mail and create-notice carry out the send that WG-5033 specifies; call-webhook is a signed delivery through the outbound gate (WFL-010, WFL-250). send-mail names exactly one target: to (an expression that gives a principal id, or an address when it holds an @), address (an expression that gives an address) or segment, and create-notice exactly one of to and segment, because an address has no inbox (NTF-3200). send-digest has the fields of send-digest-step (NTF-1572); its template is a mail template, and its recipient, when present, is a principal or a segment, never an address.").
derive $AutomationStep :: [eq, cmp].
type $AutomationStepResult :: CreateRecord(record: adt(strata.types.RecordId, []), version: u64) | UpdateRecord(version: u64) | DeleteRecord() | PostLedger(entry_sequence: u64, balance: adt(strata.types.LedgerAmount, [])) | SendMail(message: adt(strata.types.Identifier, [])) | CreateNotice(item: adt(strata.types.Identifier, [])) | SendDigest(messages: u32) | CallWebhook(delivery: adt(strata.types.Identifier, []), status: u32) | WaitFor() | WaitUntil() | Branch(taken: adt(strata.types.StepName, [])) | FanOut(members: u64, batches: u32) | RequestApproval(approved: bool, by: option(adt(strata.types.PrincipalId, []))) | End() | InvokeOperation(created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, []))).
note $AutomationStepResult :: doc("type automation-step-result; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes CreateRecord=struct:create-record,UpdateRecord=struct:update-record,DeleteRecord=unit:delete-record,PostLedger=struct:post-ledger,SendMail=struct:send-mail,CreateNotice=struct:create-notice,SendDigest=struct:send-digest,CallWebhook=struct:call-webhook,WaitFor=unit:wait-for,WaitUntil=unit:wait-until,Branch=struct:branch,FanOut=struct:fan-out,RequestApproval=struct:request-approval,End=unit:end,InvokeOperation=struct:invoke-operation; fields PostLedger.entry_sequence=entry-sequence; optfields RequestApproval.by=double; name: Automation step result; description: The typed outputs of a completed step, one variant for each variant of automation-step (WFL-1523). Each field is bound in later steps as param.<step-name>_<field>, with hyphens written as underscores.").
derive $AutomationStepResult :: [eq, cmp].
type $AutomationStepDef :: AutomationStepDef(action: adt(strata.types.AutomationStep, []), next: option(adt(strata.types.StepName, [])), retry: option(adt(strata.types.StepRetry, [])), timeout: option(adt(strata.types.DurationMs, [])), compensate: option(adt(strata.types.StepName, []))).
note $AutomationStepDef :: doc("type automation-step-def; kind struct; wire snake_case; name: Automation step definition; description: One named step of an automation: its action from the catalogue, the step that follows it (none for end, branch, fan-out's members and request-approval, which name their own), its retry policy, the time one attempt may take (default 60 seconds, at most 15 minutes; waits and approvals have no attempt time), and the step that undoes it when a later step fails (WFL-005).").
derive $AutomationStepDef :: [eq, cmp].
type $AutomationDef :: AutomationDef(id: adt(strata.types.WorkflowId, []), label: str, run_as: adt(strata.types.RunAs, []), run_key: option(adt(strata.types.Expr, [])), start: adt(strata.types.StepName, []), steps: map(adt(strata.types.StepName, []), adt(strata.types.AutomationStepDef, [])), defined_by: option(adt(strata.types.PrincipalId, [])), defined_at: option(adt(strata.types.Timestamp, [])), suspended_for: option(adt(strata.types.RoleId, [])), state: option(adt(strata.types.AutomationState, []))).
note $AutomationDef :: doc("type automation-def; kind struct; wire snake_case; fields run_as=run-as,run_key=run-key,defined_by=defined-by,defined_at=defined-at,suspended_for=suspended-for; name: Automation definition; description: An automation as tenant metadata (D-6520, D-6521): a workflow of declared steps that the automation worker runs, one job per step attempt (D-526). id shares the namespace of workflow-def ids: a tenant has no field workflow and automation with one id. run-key, when present, is evaluated on the starting event and an automation starts one run per distinct value for as long as it exists (SCH-1536). At most 50 steps. Held in tenant-schema.automations and changed by define-automation and remove-automation; its expressions read the parameters of D-6523, param.member in a fan-out and param.<step>_<output> for each output of each of its steps. defined-by and defined-at are written by define-automation from the context, never from the input: the acting person (none for the system) and the time (D-7204, WFL-2201). suspended-for, when present, is the role of the run-as the definer may no longer confer: the automation is suspended, its principal holds no run-as role and its triggers decline with run-as-suspended, until a principal who may confer every role defines it again (D-6526, WFL-1529). state, when present, is draft until activate-workflow activates the automation (WFL-2684, D-7681); an automation without a state is active.").
derive $AutomationDef :: [eq, cmp].
type $AutomationState :: Draft() | Active() | Suspended().
note $AutomationState :: doc("type automation-state; kind enum; values draft,active,suspended; name: automation-state; description: An automation is a draft until activate-workflow activates it (WFL-002), active while it may start runs, and suspended when its definer can no longer confer a role of its run-as (WFL-1529).").
derive $AutomationState :: [eq, cmp].
type $StepRunState :: Due() | Leased() | Waiting() | Completed() | Failed() | Compensated() | Cancelled().
note $StepRunState :: doc("type step-run-state; kind enum; values due,leased,waiting,completed,failed,compensated,cancelled; name: step-run-state; description: Where one step of a run is: due as a job, leased by a worker, waiting for its time or an approval, or ended.").
derive $StepRunState :: [eq, cmp].
type $AutomationExceptionKind :: Declined() | Held() | Parked() | DeadLettered().
note $AutomationExceptionKind :: doc("type automation-exception-kind; kind enum; values declined,held,parked,dead-lettered; name: automation-exception-kind; description: declined: a trigger created no job; held: a job was created due at the next day of the job quota (SCH-1535); parked: an event that kept failing was set aside (D-519); dead-lettered: a step exhausted its attempts (SCH-1525).").
derive $AutomationExceptionKind :: [eq, cmp].
type $AutomationExceptionReason :: HopLimit() | JobQuota() | RunAsSuspended() | AutomationInactive() | AutomationRemoved() | RunKeyRepeated() | ConditionFailed() | EventParked() | AttemptsExhausted() | DefinitionChanged().
note $AutomationExceptionReason :: doc("type automation-exception-reason; kind enum; values hop-limit,job-quota,run-as-suspended,automation-inactive,automation-removed,run-key-repeated,condition-failed,event-parked,attempts-exhausted,definition-changed; name: automation-exception-reason; description: Why an exception record was written (SCH-1532). condition-failed is a condition that could not be evaluated (a missing field, a type error); a condition that is false writes nothing (D-6530).").
derive $AutomationExceptionReason :: [eq, cmp].
type $ExceptionAction :: Release() | Drop().
note $ExceptionAction :: doc("type exception-action; kind enum; values release,drop; name: exception-action; description: What the tenant owner does with a parked or dead-lettered exception: release it (the event is offered again, or the step gets a new attempt) or drop it.").
derive $ExceptionAction :: [eq, cmp].
type $AutomationRunSummary :: AutomationRunSummary(run: adt(strata.types.RunId, []), automation: adt(strata.types.WorkflowId, []), trigger: option(adt(strata.types.TriggerId, [])), state: adt(strata.types.RunState, []), step: option(adt(strata.types.StepName, [])), hop: u64, caused_by: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), error: option(str), started_by: option(adt(strata.types.PrincipalId, []))).
note $AutomationRunSummary :: doc("type automation-run-summary; kind struct; wire snake_case; fields caused_by=caused-by,on_behalf_of=on-behalf-of,started_at=started-at,ended_at=ended-at,started_by=started-by; optfields trigger=double,step=double,on_behalf_of=double,ended_at=double,error=double,started_by=double; name: Automation run summary; description: A run as list-automation-runs answers it.").
derive $AutomationRunSummary :: [eq, cmp].
type $AutomationStepSummary :: AutomationStepSummary(sequence: u64, step: adt(strata.types.StepName, []), member: option(adt(strata.types.PrincipalId, [])), state: adt(strata.types.StepRunState, []), attempts: u32, result: option(adt(strata.types.AutomationStepResult, [])), errors: array(str), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), approval: option(adt(strata.types.AutomationApproval, []))).
note $AutomationStepSummary :: doc("type automation-step-summary; kind struct; wire snake_case; fields started_at=started-at,ended_at=ended-at; optfields member=double,result=double,ended_at=double,approval=double; name: Automation step summary; description: One step of a run as list-automation-steps answers it.").
derive $AutomationStepSummary :: [eq, cmp].
type $AutomationExceptionSummary :: AutomationExceptionSummary(exception: adt(strata.types.Identifier, []), kind: adt(strata.types.AutomationExceptionKind, []), reason: adt(strata.types.AutomationExceptionReason, []), trigger: option(adt(strata.types.TriggerId, [])), automation: option(adt(strata.types.WorkflowId, [])), run: option(adt(strata.types.RunId, [])), step: option(adt(strata.types.StepName, [])), event_seq: option(u64), hop: option(u64), at: adt(strata.types.Timestamp, []), detail: str, settled: bool).
note $AutomationExceptionSummary :: doc("type automation-exception-summary; kind struct; wire snake_case; fields event_seq=event-seq; optfields trigger=double,automation=double,run=double,step=double,event_seq=double,hop=double; name: Automation exception summary; description: One exception record as list-automation-exceptions answers it.").
derive $AutomationExceptionSummary :: [eq, cmp].
type $ArithOp :: Add() | Sub() | Mul().
note $ArithOp :: doc("type arith-op; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Add=unit:add,Sub=unit:sub,Mul=unit:mul; name: Arith Op; description: strata_kernel::ArithOp: the operator of checked integer and time arithmetic (D-6540, D-6541).").
derive $ArithOp :: [eq, cmp].
type $DurationUnit :: Days() | Hours() | Minutes().
note $DurationUnit :: doc("type duration-unit; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Days=unit:days,Hours=unit:hours,Minutes=unit:minutes; name: Duration Unit; description: strata_kernel::DurationUnit: the unit days, hours and minutes count in milliseconds (D-6541).").
derive $DurationUnit :: [eq, cmp].
type $OperationScan :: OperationScan(problems: array(str), params: array(str)).
note $OperationScan :: doc("type operation-scan; kind struct; wire kebab-case; name: Operation scan; description: definitions.rs operation_problems, the loop over the steps of a tenant operation: the problems found so far and the parameters the next step may read (the inputs and the ids of the create steps before it).").
derive $OperationScan :: [eq, cmp].
type $AggregateRequest :: AggregateRequest(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), params: map(str, adt(strata.types.Value, [])), filter: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))).
note $AggregateRequest :: doc("type aggregate-request; kind struct; wire kebab-case; name: aggregate-request; description: strata_kernel::aggregates::run: the request for one aggregate of a named query (AGG-003). params are the arguments of the query, and filter holds the fields the result is narrowed by, each to a value the field has: a field that the query does not declare is refused (AGG-004). It is a type of its own, not a variant of read-request, because the answer is an aggregate-result and not rows.").
derive $AggregateRequest :: [eq, cmp].
type $ErasedRecord :: ErasedRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), fields: array(adt(strata.types.FieldId, []))).
note $ErasedRecord :: doc("type erased-record; kind struct; wire snake_case; name: Erased Record; description: One record changed by the erasure of a subject: its object type, its id and the names of the fields cleared. It never holds a value.").
derive $ErasedRecord :: [eq, cmp].
type $AutomationStart :: AutomationStart(trigger: adt(strata.types.TriggerId, []), automation: adt(strata.types.WorkflowId, []), event_seq: u64, hop: u32, caused_by: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), definition_version: adt(strata.types.SchemaVersion, []), run_key: option(str), params: map(str, adt(strata.types.Value, []))).
note $AutomationStart :: doc("type automation-start; kind struct; wire snake_case; fields event_seq=event-seq,caused_by=caused-by,on_behalf_of=on-behalf-of,definition_version=definition-version,run_key=run-key; name: Automation start; description: What the kernel hands the automation worker for a trigger that starts a run (D-7200): the trigger and its automation, the sequence of the event that started it, the hop count of that event (D-6531), the automation principal its steps act as (caused-by, WFL-1530), the definer whose authority bounds it (on-behalf-of, none for an automation the system defined), the schema version the run starts on (MIG-562), the SHA-256 in hexadecimal of the canonical JSON of the run key value when the automation declares one (D-6534; the worker refuses a repeated key), and the parameters the event binds (D-6523: seq, at, hop and, for record-updated, transition). The record scopes of the event are read from the event by its sequence. Carried by the effect start-automation.").
derive $AutomationStart :: [eq, cmp].
type $AutomationDecline :: AutomationDecline(trigger: adt(strata.types.TriggerId, []), automation: adt(strata.types.WorkflowId, []), event_seq: u64, hop: u32, reason: adt(strata.types.AutomationExceptionReason, []), detail: str).
note $AutomationDecline :: doc("type automation-decline; kind struct; wire snake_case; fields event_seq=event-seq; name: Automation decline; description: What the kernel hands the automation worker for a trigger that matched an event and starts no run for a reason that is recorded (D-7200, SCH-1532): the trigger and its automation, the event sequence, its hop count, the reason (hop-limit, run-as-suspended, automation-removed or condition-failed) and a detail of at most 256 characters that names ids and limits only, never a field value. The worker writes it as a declined rec-automation-exception in the commit of the transition. Carried by the effect decline-automation.").
derive $AutomationDecline :: [eq, cmp].
type $SettingOverride :: SettingOverride(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str, value: adt(strata.types.Value, []), revision: u64, set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, [])).
note $SettingOverride :: doc("type setting-override; kind struct; wire snake_case; fields set_by=set-by,set_at=set-at; name: Setting Override; description: One override of a setting at the tenant, a team or a person (D-5040, D-5045): the value, the revision of the setting at the write that made it, and who set it and when. subject is the id of the tenant, of the team or of the person, by the level. The revision is the one a later write names (SET-025). The value is personal data at the person level and is never written to an event or a log (SET-1543). Held in tenant-state.setting-values.").
derive $SettingOverride :: [eq, cmp].
type $SettingValues :: SettingValues(overrides: map(str, adt(strata.types.SettingOverride, [])), revisions: map(adt(strata.types.SettingId, []), u64)).
note $SettingValues :: doc("type setting-values; kind struct; wire snake_case; name: Setting Values; description: The data of the settings of a tenant: the overrides by the key \"<setting>/<level>/<subject>\", and the revision of each setting at the tenant (SET-051). A revision rises by one at every change of the definition or of an override of its setting, never falls and is never reused, so a write that names the revision it read cannot overwrite a change made after it (SET-025, SET-2303).").
derive $SettingValues :: [eq, cmp].
type $LedgerPeriodTotal :: LedgerPeriodTotal(period: adt(strata.types.LedgerPeriod, []), start: adt(strata.types.Timestamp, []), credits: u64).
note $LedgerPeriodTotal :: doc("type ledger-period-total; kind struct; wire snake_case; name: Ledger period total; description: The credits posted to an account in the calendar period (UTC) that starts at start, kept for each of the four periods so that a cap per period set later counts the credits already posted in its period (LDG-014, LDG-015, LDG-016).").
derive $LedgerPeriodTotal :: [eq, cmp].
type $LedgerAccount :: LedgerAccount(account: adt(strata.types.LedgerAccountId, []), owner: option(adt(strata.types.LedgerOwner, [])), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64, opened_at: adt(strata.types.Timestamp, []), periods: array(adt(strata.types.LedgerPeriodTotal, [])), buckets: option(array(adt(strata.types.LedgerBucket, []))), head_hash: option(str)).
note $LedgerAccount :: doc("type ledger-account; kind struct; wire snake_case; fields last_sequence=last-sequence,opened_at=opened-at,head_hash=head-hash; name: Ledger account; description: kernel ledger.rs: the header of a ledger account (records rec-ledger-account and rec-ledger-balance as the kernel holds them): its derived id, owner, unit and scope, the balance and the number of its last entry, and the credits of the current periods. A decision loads it without loading the entries (D-5003, K-100). owner is absent once the principal that owned the account has been erased (LDG-027). buckets is the remaining credit of each period, oldest first, kept only for a unit that declares an expiry and absent when none remains (D-6553); the index of accounts due to expire orders by the start of the first. head-hash is the hash of the last entry of the account, the head of its journal (LDG-2921, D-8431); absent until an entry carries one.").
derive $LedgerAccount :: [eq, cmp].
type $LedgerState :: LedgerState(accounts: map(str, adt(strata.types.LedgerAccount, [])), entries: map(str, array(adt(strata.types.LedgerEntry, []))), limits: option(array(adt(strata.types.LedgerLimit, [])))).
note $LedgerState :: doc("type ledger-state; kind struct; wire snake_case; name: Ledger state; description: kernel ledger.rs: the part of the tenant ledger a snapshot holds (tenant-state.ledger): account headers keyed by the text of their id, and for each account (keyed the same way) the entries loaded, in the order of their numbers. A complete snapshot holds every account and every entry; a partial one holds what its ledger needs named. limits holds the limits of single accounts the snapshot holds (WG-5172, D-6554): they live in the ledger and not in the schema, and a snapshot holds the one a decision named by its need.").
derive $LedgerState :: [eq, cmp].
type $LedgerLimitWalk :: LedgerLimitWalk(evidence: array(adt(strata.types.Check, [])), held: option(array(adt(strata.types.LedgerLimit, [])))).
note $LedgerLimitWalk :: doc("type ledger-limit-walk; kind struct; wire kebab-case; name: Ledger limit walk; description: kernel ledger.rs check_limits: where the check of the account limits among a list of schema changes stands. evidence is the evidence of the draft and the checks written so far; held, once a change has needed them, the limits of single accounts the tenant holds as the changes before it leave them.").
derive $LedgerLimitWalk :: [eq, cmp].
type $LedgerDeclarations :: LedgerDeclarations(units: map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])), pools: map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])), limits: array(adt(strata.types.LedgerLimit, []))).
note $LedgerDeclarations :: doc("type ledger-declarations; kind struct; wire snake_case; name: Ledger declarations; description: kernel ledger.rs: the units, pools and limits of units a tenant has declared (tenant-schema.ledger), changed by the schema changes declare-ledger-unit, declare-ledger-pool, set-ledger-limit and remove-ledger-definition. At most 64 units and 64 pools (LDG-1550). A limit without an owner is the limit of its unit (LDG-011, LDG-012). The limit of one account is not held here: it is kept in the ledger (ledger-state.limits), at most 10,000 of them (LDG-1550, D-7881).").
derive $LedgerDeclarations :: [eq, cmp].
type $LedgerNeed :: Account(account: adt(strata.types.LedgerAccountId, [])) | EntryByKey(account: adt(strata.types.LedgerAccountId, []), key: str) | Entries(account: adt(strata.types.LedgerAccountId, []), after: option(u64), limit: u32) | Ranked(unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), order: adt(strata.types.LedgerOrder, []), offset: u32, limit: u32) | UnitUsed(unit: adt(strata.types.LedgerUnit, [])) | PoolUsed(pool: adt(strata.types.LedgerPoolName, [])) | Limit(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, [])) | Limits() | Expiring(unit: adt(strata.types.LedgerUnit, []), cutoff: i64, limit: u32).
note $LedgerNeed :: doc("type ledger-need; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes Account=struct:account,EntryByKey=struct:entry-by-key,Entries=struct:entries,Ranked=struct:ranked,UnitUsed=struct:unit-used,PoolUsed=struct:pool-used,Limit=struct:limit,Limits=unit:limits,Expiring=struct:expiring; name: Ledger need; description: kernel ledger.rs: a piece of the ledger a decision or read needs (need.ledger). account is the header of one account; entry-by-key the entry of an account with that idempotency key, when there is one; entries at most limit entries of an account numbered above after, in order; ranked the first offset + limit accounts of a unit and scope in order of balance, equal balances in ascending order of the owner (LDG-1543); unit-used and pool-used one account of the unit or of the pool, when there is one (LDG-1549). limit is the limit of the one account of that owner, unit and scope, when it has one (D-6554); limits every limit of single accounts, to count and to list them; expiring at most limit accounts of the unit whose oldest bucket starts at or before cutoff, in order of that start and then of the account id, found through an index (D-6553).").
derive $LedgerNeed :: [eq, cmp].
type $LedgerDelta :: PutAccount(value: adt(strata.types.LedgerAccount, [])) | AppendEntry(value: adt(strata.types.LedgerEntry, [])) | PutLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLimit(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, [])).
note $LedgerDelta :: doc("type ledger-delta; kind union; encoding tag=external variantCase=PascalCase; wire snake_case; shapes PutAccount=newtype:put-account,AppendEntry=newtype:append-entry,PutLimit=newtype:put-limit,RemoveLimit=struct:remove-limit; name: Ledger delta; description: kernel ledger.rs: one change to the ledger (delta-op.ledger). put-account writes the header of an account; append-entry adds an entry, numbered one above the last of its account. No change rewrites or removes an entry (LDG-022), and only the commit of a posting writes a header (LDG-021). put-limit writes the limit of one account and remove-limit removes it; the commit of a schema change that sets or removes such a limit writes them (WG-5172).").
derive $LedgerDelta :: [eq, cmp].
type $IndexBound :: IndexBound(value: adt(strata.types.Value, []), inclusive: bool).
note $IndexBound :: doc("type index-bound; kind struct; wire snake_case; name: Index Bound; description: strata_kernel::query_plan::IndexBound: one end of the values an index page holds, in the order of Value; inclusive says whether the value itself is held (KRN-2525).").
derive $IndexBound :: [eq, cmp].
type $IndexPosition :: IndexPosition(value: adt(strata.types.Value, []), id: adt(strata.types.RecordId, [])).
note $IndexPosition :: doc("type index-position; kind struct; wire snake_case; name: Index Position; description: strata_kernel::query_plan::IndexPosition: a place in the order of an index page, the value of the indexed field and the record id (KRN-2521, KRN-2525).").
derive $IndexPosition :: [eq, cmp].
type $ReferrerHit :: ReferrerHit(referrer: adt(strata.types.Referrer, []), record: adt(strata.types.Record, [])).
note $ReferrerHit :: doc("type referrer-hit; kind struct; wire kebab-case; name: Referrer hit; description: transition.rs delete_record: a record whose field refers to the record being deleted, with the referrer (field) that does.").
derive $ReferrerHit :: [eq, cmp].
type $DeleteScan :: DeleteScan(draft: adt(strata.types.Draft, []), hits: array(adt(strata.types.ReferrerHit, []))).
note $DeleteScan :: doc("type delete-scan; kind struct; wire kebab-case; name: Delete scan; description: transition.rs delete_record, the loop over the referrers of the deleted record: the draft with the evidence so far, and the records found that refer to it, one entry per referrer field and record.").
derive $DeleteScan :: [eq, cmp].
type $SearchFound :: SearchFound(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), status: option(str), matched: array(adt(strata.types.FieldId, [])), fields: adt(strata.types.ValueMap, [])).
note $SearchFound :: doc("type search-found; kind struct; wire snake_case; name: search-found; description: One hit of a search as the gateway answers it: the record as the reader may read it (fields holds only the fields the reader may read, as plain JSON), the fields in which the query matched, each one the reader may read (SRH-1590), and the publication state of the record when its type has one (SRH-151). The kernel type of a hit is strata_kernel::search::SearchHit.").
derive $SearchFound :: [eq, cmp].
type $SearchPage :: SearchPage(hits: array(adt(strata.types.SearchFound, [])), next: option(str), examined: u32, revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, [])).
note $SearchPage :: doc("type search-page; kind struct; wire kebab-case; fields schema_version=schema-version; name: search-page; description: One page of a search: the hits in ascending order of object type and record id, the cursor of the page after (absent when the candidates ended), the number of candidates the kernel examined to make the page (at most 1000, SRH-2787) and the revision and schema version it was decided at. strata_kernel::search::SearchResult.").
derive $SearchPage :: [eq, cmp].
type $ScheduleSummary :: ScheduleSummary(schedule: adt(strata.types.ScheduleId, []), rule: adt(strata.types.Recurrence, []), paused: bool, next_due: adt(strata.types.Timestamp, [])).
note $ScheduleSummary :: doc("type schedule-summary; kind struct; wire snake_case; fields next_due=next-due; name: Schedule Summary; description: A schedule as the catalogue lists it.").
derive $ScheduleSummary :: [eq, cmp].
type $AutomationApproval :: AutomationApproval(policy: adt(strata.types.PolicyId, []), roles: array(adt(strata.types.RoleId, [])), requested_at: adt(strata.types.Timestamp, []), deadline: adt(strata.types.Timestamp, []), started_by: option(adt(strata.types.PrincipalId, [])), decision: option(adt(strata.types.AutomationApprovalDecision, []))).
note $AutomationApproval :: doc("type automation-approval; kind struct; wire snake_case; fields requested_at=requested-at,started_by=started-by; optfields started_by=double,decision=double; name: Automation approval; description: The approval a request-approval step waits for (WFL-2680): the policy of the step, the roles it names (who may approve, besides holding workflow-approve), when it was requested and its deadline, the person whose action started the run (who may not approve, WFL-2681) and the decision once there is one.").
derive $AutomationApproval :: [eq, cmp].
type $AutomationApprovalDecision :: AutomationApprovalDecision(approved: bool, by: option(adt(strata.types.PrincipalId, [])), comment: option(str), at: adt(strata.types.Timestamp, []), timed_out: bool).
note $AutomationApprovalDecision :: doc("type automation-approval-decision; kind struct; wire snake_case; fields timed_out=timed-out; optfields by=double,comment=double; name: Automation approval decision; description: The one decision on an approval (WFL-2683): approved or refused, by whom (none when the deadline passed), the comment, when, and whether it is the deadline that decided (WFL-2682).").
derive $AutomationApprovalDecision :: [eq, cmp].
type $TemplateValueType :: Str() | Int() | Bool() | Time().
note $TemplateValueType :: doc("type template-value-type; kind enum; values str,int,bool,time; name: Template Value Type; description: The type a template declares for a value it places: the shape of the value that the sender supplies (D-7900).").
derive $TemplateValueType :: [eq, cmp].
type $TemplateInline :: Text(text: str) | Em(children: array(adt(strata.types.TemplateInline, []))) | Strong(children: array(adt(strata.types.TemplateInline, []))) | Code(text: str) | Link(href: str, children: array(adt(strata.types.TemplateInline, []))) | Token(name: str) | Value(name: str, value_type: adt(strata.types.TemplateValueType, [])).
note $TemplateInline :: doc("type template-inline; kind union; encoding tag=internal tagField=type variantCase=snake_case; wire kebab-case; shapes Text=struct:text,Em=struct:em,Strong=struct:strong,Code=struct:code,Link=struct:link,Token=struct:token,Value=struct:value; fields Value.value_type=value-type; name: Template Inline; description: An inline node of a template body (D-7900): the inlines of constrained Markdown, and token and value. text and code hold text; em, strong and link hold inlines, at most 8 deep. link: href is a web (http, https) or mail (mailto) address, a path of the site or a fragment, with no space or control character (CMS-250). token: name is the name of a content token the tenant defines (CTK-005); it is replaced when the template is rendered by a text node with the value of the token for the reader (CTK-015). value: name is a value the sender supplies, value-type its type; a name is placed with one type only. Checked by strata_kernel::blocks::analyse.").
derive $TemplateInline :: [eq, cmp].
type $TemplateBlock :: Heading(level: u8, inlines: array(adt(strata.types.TemplateInline, []))) | Paragraph(inlines: array(adt(strata.types.TemplateInline, []))) | Quote(blocks: array(adt(strata.types.TemplateBlock, []))) | List(ordered: bool, items: array(array(adt(strata.types.TemplateInline, [])))) | Code(lang: str, text: str) | Figure(src: str, alt: str, caption: str) | Rule().
note $TemplateBlock :: doc("type template-block; kind union; encoding tag=internal tagField=type variantCase=snake_case; wire kebab-case; shapes Heading=struct:heading,Paragraph=struct:paragraph,Quote=struct:quote,List=struct:list,Code=struct:code,Figure=struct:figure,Rule=unit:rule; name: Template Block; description: A block of a template body (D-7900): the blocks of constrained Markdown. A body is a JSON list of them, the text of structured-blocks. heading: level is 2, 3 or 4. quote: quotes nest at most 8 deep. code: lang holds letters and digits only. figure: src is a path under /media/. A body holds at most 5000 nodes. Checked by strata_kernel::blocks::analyse and rendered by strata_kernel::blocks::render.").
derive $TemplateBlock :: [eq, cmp].
type $RuleReach :: RuleReach(tenant: adt(strata.types.TenantState, []), coverage: adt(strata.types.Coverage, []), subject: adt(strata.types.Subject, [])).
note $RuleReach :: doc("type rule-reach; kind struct; wire kebab-case; name: Rule reach; description: What a rule may follow a reference into, as the kernel's Lookup gives it (crates/kernel/src/rules.rs Lookup): the tenant snapshot, its coverage, and the request's old and new records, whose single reference fields the rule follows.").
derive $RuleReach :: [eq, cmp].
type $TriggerScopes :: TriggerScopes(record: option(adt(strata.types.Record, [])), old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, []))).
note $TriggerScopes :: doc("type trigger-scopes; kind struct; wire kebab-case; optfields record=required,old=required,new=required; name: trigger-scopes; description: triggers.rs Scopes: the records an event binds for a condition and a run key (D-6523), as the automation principal may observe them: record-created binds record and new, record-updated old and new, record-deleted old.").
derive $TriggerScopes :: [eq, cmp].
type $LostAuthority :: LostAuthority(automation: adt(strata.types.WorkflowId, []), definer: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), detail: str).
note $LostAuthority :: doc("type lost-authority; kind struct; wire kebab-case; name: lost-authority; description: triggers.rs LostAuthority: an automation whose definer may no longer confer a role of its run-as, the first such role in id order, and what the conferral check says the definer lacks.").
derive $LostAuthority :: [eq, cmp].
type $TriggerSuspension :: TriggerSuspension(after: adt(strata.types.TenantState, []), result: adt(strata.types.TransitionResult, [])).
note $TriggerSuspension :: doc("type trigger-suspension; kind struct; wire kebab-case; name: trigger-suspension; description: triggers.rs suspend_lost: the state after the change with its automations suspended, and the transition with the PutSchema and the AutomationSuspended events added.").
derive $TriggerSuspension :: [eq, cmp].
type $LeadEffects :: LeadEffects(lead: array(adt(strata.types.Effect, [])), rest: array(adt(strata.types.Effect, [])), open: bool).
note $LeadEffects :: doc("type lead-effects; kind struct; wire kebab-case; name: lead-effects; description: The leading Publish effects of a list of effects and the others: where triggers.rs append_events places the Publish effect of an event it appends.").
derive $LeadEffects :: [eq, cmp].
type $SettingProblem :: SettingProblem(kind: adt(strata.types.ErrorKind, []), message: str).
note $SettingProblem :: doc("type setting-problem; kind struct; wire kebab-case; name: setting-problem; description: settings.rs type_problem: why a value is not a value of a setting type, with the kind of the refusal.").
derive $SettingProblem :: [eq, cmp].
type $SettingFound :: SettingFound(source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), value: adt(strata.types.Value, [])).
note $SettingFound :: doc("type setting-found; kind struct; wire kebab-case; optfields team=required; name: setting-found; description: settings.rs resolve_definition: the level a value of a setting came from, the team when that level is team, and the value.").
derive $SettingFound :: [eq, cmp].
type $SettingEffectsAcc :: SettingEffectsAcc(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), revisions: map(adt(strata.types.SettingId, []), u64), types: map(adt(strata.types.SettingId, []), str), emptied: array(adt(strata.types.SettingId, [])), problem: option(str)).
note $SettingEffectsAcc :: doc("type setting-effects-acc; kind struct; wire kebab-case; optfields problem=required; name: setting-effects-acc; description: settings.rs schema_change_effects, as a fold over the changes: the operations and events so far, the revision each setting reached, the type each setting has after the changes so far (the empty text for a removed one), the settings whose overrides a removal deleted, and the first problem.").
derive $SettingEffectsAcc :: [eq, cmp].
type $SettingEffects :: SettingEffects(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, []))).
note $SettingEffects :: doc("type setting-effects; kind struct; wire kebab-case; name: setting-effects; description: settings.rs SchemaEffects: what a change of setting definitions does to the overrides and the events, beyond the schema.").
derive $SettingEffects :: [eq, cmp].
type $CapabilitySplit :: CapabilitySplit(namespace: str, name: str).
note $CapabilitySplit :: doc("type capability-split; kind struct; wire kebab-case; name: capability-split; description: capabilities.rs split_once(\"__\"): the text before the first two underscores in a row and the text after them.").
derive $CapabilitySplit :: [eq, cmp].
type $SplitScan :: SplitScan(before: str, after: str, held: str, seen: bool).
note $SplitScan :: doc("type split-scan; kind struct; wire kebab-case; name: split-scan; description: The state of the scan of an id for its first two underscores in a row: the text before, the text after, a lone underscore not yet placed, and whether the separator was seen.").
derive $SplitScan :: [eq, cmp].
type $LedgerLimitsApplying :: LedgerLimitsApplying(floor: option(adt(strata.types.LedgerAmount, [])), cap: option(adt(strata.types.LedgerAmount, [])), period_cap: option(adt(strata.types.LedgerPeriodCap, []))).
note $LedgerLimitsApplying :: doc("type ledger-limits-applying; kind struct; wire kebab-case; fields period_cap=period-cap; optfields floor=required,cap=required,period_cap=required; name: ledger-limits-applying; description: ledger.rs Limits: the limits that apply to one account: each of the account's own limits and, for each one it does not set, the limit of its unit (LDG-012).").
derive $LedgerLimitsApplying :: [eq, cmp].
type $LedgerPeriodCap :: LedgerPeriodCap(cap: u64, period: adt(strata.types.LedgerPeriod, [])).
note $LedgerPeriodCap :: doc("type ledger-period-cap; kind struct; wire kebab-case; name: ledger-period-cap; description: ledger.rs Limits.period_cap: a cap per period and its period, which are one limit.").
derive $LedgerPeriodCap :: [eq, cmp].
type $CivilMonth :: CivilMonth(year: i64, month: i64).
note $CivilMonth :: doc("type civil-month; kind struct; wire kebab-case; name: civil-month; description: The civil year and month of a count of days since 1970-01-01 (proleptic Gregorian).").
derive $CivilMonth :: [eq, cmp].
type $EventKindDecl :: EventKindDecl(kind: adt(strata.types.EventKind, []), fields: array(adt(strata.types.EventFieldDef, [])), readers: array(adt(strata.types.RoleId, []))).
note $EventKindDecl :: doc("type event-kind-decl; kind struct; wire snake_case; name: Event Kind Decl; description: An event kind as a bundle declares it; the inputs of declare-event-kind other than tenant (SCH-1576, INT-3203). kind: Begins with app. and a name. fields: The payload, at most 16 fields of the scalar types. readers: The roles that may read an event of the kind.").
derive $EventKindDecl :: [eq, cmp].
type $EditorFieldRule :: EditorFieldRule(id: str, label: str, type: str, type_name: str, required: bool, unique: bool, default: option(str), default_server_decides: bool, normalise: option(str)).
note $EditorFieldRule :: doc("type editor-field-rule; kind struct; wire snake_case; fields type_name=type-name,default_server_decides=default-server-decides; name: Editor Field Rule; description: One field of an object type that the reader may read, as strata_kernel::editor_rules::record_rules describes it to the editor: its identifier, label, shape as the rule language checker names it (bool, int, str, time, ref or list), the name of its declared type, whether it is required and whether it is unique; and the default a create that leaves the field out gets, as printed rule text (absent when the field has none, or when the default follows a reference: default-server-decides); and the form its text is stored in (normalise: nfc or emoji, absent for none), so that the page completes a new record as the kernel does before it checks it (CMS-2992).").
derive $EditorFieldRule :: [eq, cmp].
type $EditorLimits :: EditorLimits(string_bytes: u64, list_items: u64, unique_bytes: u64, record_bytes: u64).
note $EditorLimits :: doc("type editor-limits; kind struct; wire snake_case; fields string_bytes=string-bytes,list_items=list-items,unique_bytes=unique-bytes,record_bytes=record-bytes; name: Editor Limits; description: The size limits the kernel holds every record to, in bytes or items: the longest string, the longest list, the longest unique value and the largest record.").
derive $EditorLimits :: [eq, cmp].
type $EditorConstraint :: EditorConstraint(id: str, rule: str, message: str).
note $EditorConstraint :: doc("type editor-constraint; kind struct; wire snake_case; name: Editor Constraint; description: A constraint of an object type that the editor may evaluate: its identifier, its rule as printed text of the tenant rule language, and the message the kernel answers when the rule does not hold. A constraint that reads a field the reader may not read, or follows a reference, is not sent.").
derive $EditorConstraint :: [eq, cmp].
type $EditorTransition :: EditorTransition(name: str, from: str, to: str, guard: option(str), server_decides: bool, sets: array(str)).
note $EditorTransition :: doc("type editor-transition; kind struct; wire snake_case; fields server_decides=server-decides; name: Editor Transition; description: A transition of a workflow that leaves the current state of the record: its name, the states it joins, its guard as printed text (absent when the server decides it: server-decides), and the readable fields it sets.").
derive $EditorTransition :: [eq, cmp].
type $EditorWorkflow :: EditorWorkflow(id: str, field: str, initial: str, state: option(str), transitions: array(adt(strata.types.EditorTransition, []))).
note $EditorWorkflow :: doc("type editor-workflow; kind struct; wire snake_case; name: Editor Workflow; description: A workflow on a readable field of the object type: its identifier, its field, its initial state, the state the edited record is in (absent for a new record) and the transitions out of that state.").
derive $EditorWorkflow :: [eq, cmp].
type $EditorRecordRules :: EditorRecordRules(object: str, fields: array(adt(strata.types.EditorFieldRule, [])), limits: adt(strata.types.EditorLimits, []), constraints: array(adt(strata.types.EditorConstraint, [])), workflows: array(adt(strata.types.EditorWorkflow, []))).
note $EditorRecordRules :: doc("type editor-record-rules; kind struct; wire snake_case; name: Editor Record Rules; description: What the kernel will check on a record of one object type, told to the editor for one reader (strata_kernel::editor_rules::record_rules, CMS-2960): the object type, its readable fields with their shapes, the size limits, the constraints with their rule text and messages, and the workflows. It names nothing of a field the reader may not read.").
derive $EditorRecordRules :: [eq, cmp].
type $OrgExampleMembership :: OrgExampleMembership(principal: adt(strata.types.PrincipalId, []), team: str).
note $OrgExampleMembership :: doc("type org-example-membership; kind struct; wire kebab-case; name: Org Example Membership; description: Model type (ST-127): a principal's membership of a runtime team. Not a kernel type.").
derive $OrgExampleMembership :: [eq, cmp].
type $OrgExampleGroupGrant :: OrgExampleGroupGrant(principal: adt(strata.types.PrincipalId, []), group: str).
note $OrgExampleGroupGrant :: doc("type org-example-group-grant; kind struct; wire kebab-case; name: Org Example Group Grant; description: Model type (ST-127): an identity-provider group a principal is in (ADM-3215). Not a kernel type.").
derive $OrgExampleGroupGrant :: [eq, cmp].
type $OrgExampleConflict :: OrgExampleConflict(id: str, roles: array(adt(strata.types.RoleId, []))).
note $OrgExampleConflict :: doc("type org-example-conflict; kind struct; wire kebab-case; name: Org Example Conflict; description: Model type (ST-127): two roles no principal may hold together (ADM-1626). Not a kernel type.").
derive $OrgExampleConflict :: [eq, cmp].
type $OrgExample :: OrgExample(roles: map(adt(strata.types.RoleId, []), set(adt(strata.types.RoleId, []))), teams: map(str, set(adt(strata.types.RoleId, []))), memberships: array(adt(strata.types.OrgExampleMembership, [])), groupMappings: map(str, set(adt(strata.types.RoleId, []))), groupGrants: array(adt(strata.types.OrgExampleGroupGrant, [])), members: map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), conflicts: array(adt(strata.types.OrgExampleConflict, []))).
note $OrgExample :: doc("type org-example; kind struct; wire kebab-case; name: Org Example; description: Model type (ST-127): the organisation part of a tenant as ADM-1626, ADM-3214 and ADM-3215 describe it: each role with the roles it implies, teams with their roles, memberships, identity-provider group mappings and the groups each principal is in, direct roles, and conflicting pairs. role-def has no implies field yet (strata_kernel::RoleDef), so this is the requirement's shape, not the kernel's.").
derive $OrgExample :: [eq, cmp].
type $AncestryExampleNode :: AncestryExampleNode(id: adt(strata.types.RecordId, []), parent: option(adt(strata.types.RecordId, []))).
note $AncestryExampleNode :: doc("type ancestry-example-node; kind struct; wire kebab-case; optfields parent=required; name: Ancestry Example Node; description: Model type (ST-137): a record and its single self-reference.").
derive $AncestryExampleNode :: [eq, cmp].
type $AncestryExampleManager :: AncestryExampleManager(id: str, root: adt(strata.types.RecordId, [])).
note $AncestryExampleManager :: doc("type ancestry-example-manager; kind struct; wire kebab-case; name: Ancestry Example Manager; description: Model type (ST-137): a principal granted read over the subtree of one record (KRN-5511).").
derive $AncestryExampleManager :: [eq, cmp].
type $AncestryExample :: AncestryExample(records: array(adt(strata.types.AncestryExampleNode, [])), managers: array(adt(strata.types.AncestryExampleManager, []))).
note $AncestryExample :: doc("type ancestry-example; kind struct; wire kebab-case; name: Ancestry Example; description: Model type (ST-137): records of one object type linked by a self-reference, and subtree grants over them.").
derive $AncestryExample :: [eq, cmp].
type $StorageBackend :: Sqlite() | Postgresql().
note $StorageBackend :: doc("type storage-backend; kind enum; values sqlite,postgresql; name: storage-backend").
derive $StorageBackend :: [eq, cmp].
type $CellState :: Open() | Draining() | Closed().
note $CellState :: doc("type cell-state; kind enum; values open,draining,closed; name: cell-state").
derive $CellState :: [eq, cmp].
type $ExportProfile :: Owner() | Transfer().
note $ExportProfile :: doc("type export-profile; kind enum; values owner,transfer; name: export-profile").
derive $ExportProfile :: [eq, cmp].
type $DomainBindingState :: Requested() | AwaitingApproval() | ProofPending() | ProofFailed() | Verified() | CaaBlocked() | Issuing() | IssueBackoff() | Activating() | Active() | Renewing() | Expired() | Removing() | Removed().
note $DomainBindingState :: doc("type domain-binding-state; kind enum; values requested,awaiting-approval,proof-pending,proof-failed,verified,caa-blocked,issuing,issue-backoff,activating,active,renewing,expired,removing,removed; name: domain-binding-state; description: The states of the domain-binding-flow machine, in its order.").
derive $DomainBindingState :: [eq, cmp].
type $DomainProofMethod :: Txt() | Cname().
note $DomainProofMethod :: doc("type domain-proof-method; kind enum; values txt,cname; name: domain-proof-method; description: How the owner proves control of a host: a TXT record at the proof label that holds the token, or a CNAME at the proof label that points at a name the platform controls.").
derive $DomainProofMethod :: [eq, cmp].
type $SigninMode :: TenantHost() | PlatformDomain().
note $SigninMode :: doc("type signin-mode; kind enum; values tenant-host,platform-domain; name: signin-mode; description: Where people sign in: on the tenant's own host, or on the one neutral sign-in domain of the platform (D-9401).").
derive $SigninMode :: [eq, cmp].
type $Shape :: Bool() | Int() | Str() | Time() | Ref() | List() | Any().
note $Shape :: doc("type shape; kind union; declared-by language tenant-rule-language; name: Shape; description: strata_model_core::tenant_rule_language::Shape, the statically known shape of a tenant-rule-language expression. Declared by the tenant rule language (language tenant-rule-language): specc writes it into the generated language module, and the kernel's evaluator and checker (crates/kernel/src/expr.rs, computed.rs, definitions.rs) take and return it. Constructor order is the Rust declaration order; Any is null and what the check cannot pin down.").
derive $Shape :: [eq].
type $EvalError :: EvalError(v: str).
note $EvalError :: doc("type eval-error; kind id; declared-by language tenant-rule-language; name: EvalError; description: strata_model_core::tenant_rule_language::EvalError, an evaluation error of the tenant rule language: a type error, or a read the environment refused, never a silent false. Its Display is the message. Declared by the tenant rule language (language tenant-rule-language) and returned by the kernel's evaluator (crates/kernel/src/expr.rs eval, attribute, holds).").
derive $EvalError :: [eq].
