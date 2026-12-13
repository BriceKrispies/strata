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
derive $TenantId :: [eq, cmp].
type $PrincipalId :: PrincipalId(v: str).
derive $PrincipalId :: [eq, cmp].
type $SessionId :: SessionId(v: str).
derive $SessionId :: [eq, cmp].
type $ObjectTypeId :: ObjectTypeId(v: str).
derive $ObjectTypeId :: [eq, cmp].
type $WorkflowId :: WorkflowId(v: str).
derive $WorkflowId :: [eq, cmp].
type $RecordId :: RecordId(v: u64).
derive $RecordId :: [eq, cmp].
type $PlacementId :: PlacementId(v: adt(strata.types.Uuid, [])).
derive $PlacementId :: [eq, cmp].
type $CredentialId :: CredentialId(v: adt(strata.types.Uuid, [])).
derive $CredentialId :: [eq, cmp].
type $LinkId :: LinkId(v: adt(strata.types.Uuid, [])).
derive $LinkId :: [eq, cmp].
type $ProviderId :: ProviderId(v: adt(strata.types.Uuid, [])).
derive $ProviderId :: [eq, cmp].
type $ChallengeId :: ChallengeId(v: adt(strata.types.Uuid, [])).
derive $ChallengeId :: [eq, cmp].
type $GrantId :: GrantId(v: adt(strata.types.Uuid, [])).
derive $GrantId :: [eq, cmp].
type $JobId :: JobId(v: adt(strata.types.Uuid, [])).
derive $JobId :: [eq, cmp].
type $ScheduleId :: ScheduleId(v: adt(strata.types.Uuid, [])).
derive $ScheduleId :: [eq, cmp].
type $RunId :: RunId(v: adt(strata.types.Uuid, [])).
derive $RunId :: [eq, cmp].
type $ProposalId :: ProposalId(v: adt(strata.types.Uuid, [])).
derive $ProposalId :: [eq, cmp].
type $SubmissionId :: SubmissionId(v: adt(strata.types.Uuid, [])).
derive $SubmissionId :: [eq, cmp].
type $ConversationId :: ConversationId(v: adt(strata.types.Uuid, [])).
derive $ConversationId :: [eq, cmp].
type $TurnId :: TurnId(v: adt(strata.types.Uuid, [])).
derive $TurnId :: [eq, cmp].
type $PendingId :: PendingId(v: adt(strata.types.Uuid, [])).
derive $PendingId :: [eq, cmp].
type $ConsentId :: ConsentId(v: adt(strata.types.Uuid, [])).
derive $ConsentId :: [eq, cmp].
type $VisitorId :: VisitorId(v: adt(strata.types.Uuid, [])).
derive $VisitorId :: [eq, cmp].
type $LogId :: LogId(v: adt(strata.types.Uuid, [])).
derive $LogId :: [eq, cmp].
type $RequestId :: RequestId(v: adt(strata.types.Uuid, [])).
derive $RequestId :: [eq, cmp].
type $KeyId :: KeyId(v: adt(strata.types.Uuid, [])).
derive $KeyId :: [eq, cmp].
type $SubprocessorId :: SubprocessorId(v: adt(strata.types.Uuid, [])).
derive $SubprocessorId :: [eq, cmp].
type $HoldId :: HoldId(v: adt(strata.types.Uuid, [])).
derive $HoldId :: [eq, cmp].
type $MessageId :: MessageId(v: adt(strata.types.Uuid, [])).
derive $MessageId :: [eq, cmp].
type $ReleaseId :: ReleaseId(v: adt(strata.types.Uuid, [])).
derive $ReleaseId :: [eq, cmp].
type $MoveId :: MoveId(v: adt(strata.types.Uuid, [])).
derive $MoveId :: [eq, cmp].
type $CorrelationId :: CorrelationId(v: adt(strata.types.Uuid, [])).
derive $CorrelationId :: [eq, cmp].
type $Identifier :: Identifier(v: adt(strata.types.Uuid, [])).
derive $Identifier :: [eq, cmp].
type $ClusterId :: ClusterId(v: str).
derive $ClusterId :: [eq, cmp].
type $CellId :: CellId(v: str).
derive $CellId :: [eq, cmp].
type $RegionId :: RegionId(v: str).
derive $RegionId :: [eq, cmp].
type $DatabaseId :: DatabaseId(v: str).
derive $DatabaseId :: [eq, cmp].
type $PlanId :: PlanId(v: str).
derive $PlanId :: [eq, cmp].
type $FormId :: FormId(v: str).
derive $FormId :: [eq, cmp].
type $TemplateId :: TemplateId(v: str).
derive $TemplateId :: [eq, cmp].
type $EnvironmentId :: EnvironmentId(v: str).
derive $EnvironmentId :: [eq, cmp].
type $ColourId :: ColourId(v: str).
derive $ColourId :: [eq, cmp].
type $MigrationId :: MigrationId(v: str).
derive $MigrationId :: [eq, cmp].
type $Host :: Host(v: str).
derive $Host :: [eq, cmp].
type $DisplayName :: DisplayName(v: str).
derive $DisplayName :: [eq, cmp].
type $EmailAddress :: EmailAddress(v: str).
derive $EmailAddress :: [eq, cmp].
type $Hash :: Hash(v: str).
derive $Hash :: [eq, cmp].
type $ExternalSubject :: ExternalSubject(v: str).
derive $ExternalSubject :: [eq, cmp].
type $Url :: Url(v: str).
derive $Url :: [eq, cmp].
type $Domain :: Domain(v: str).
derive $Domain :: [eq, cmp].
type $IpAddress :: IpAddress(v: str).
derive $IpAddress :: [eq, cmp].
type $AddressText :: AddressText(v: str).
derive $AddressText :: [eq, cmp].
type $Text :: Text(v: str).
derive $Text :: [eq, cmp].
type $Reference :: Reference(v: str).
derive $Reference :: [eq, cmp].
type $WrappedSecret :: WrappedSecret(v: bytes).
type $Secret :: Secret(v: bytes).
type $Expression :: Expression(v: str).
derive $Expression :: [eq, cmp].
type $ValueMap :: ValueMap(v: str).
derive $ValueMap :: [eq, cmp].
type $ChangeSetText :: ChangeSetText(v: str).
derive $ChangeSetText :: [eq, cmp].
type $StructuredBlocks :: StructuredBlocks(v: str).
derive $StructuredBlocks :: [eq, cmp].
type $Recurrence :: Recurrence(v: str).
derive $Recurrence :: [eq, cmp].
type $WorkflowState :: WorkflowState(v: str).
derive $WorkflowState :: [eq, cmp].
type $TenantLifecycle :: Provisioning() | Active() | Suspended() | Moving() | Restoring() | Deleting().
derive $TenantLifecycle :: [eq, cmp].
type $PrincipalState :: Active() | Suspended() | Erased().
derive $PrincipalState :: [eq, cmp].
type $CertificateState :: Pending() | Valid() | Renewing() | Expired() | Failed().
derive $CertificateState :: [eq, cmp].
type $DomainState :: Pending() | Proved().
derive $DomainState :: [eq, cmp].
type $JobState :: Waiting() | Leased() | Completed() | Failed() | Cancelled() | Unscheduled().
derive $JobState :: [eq, cmp].
type $RunState :: Running() | Completed() | Failed() | Cancelled() | Compensating() | AwaitingApproval() | Waiting() | Suspended().
derive $RunState :: [eq, cmp].
type $ProposalState :: Projecting() | AwaitingApproval() | Cleared() | Rejected() | Applied().
derive $ProposalState :: [eq, cmp].
type $MessageState :: Queued() | Submitted() | Sent() | Failed() | Discarded() | Held() | Suppressed() | Delivered() | Bounced() | Complained().
derive $MessageState :: [eq, cmp].
type $ReleaseState :: Candidate() | Staged() | Live() | RolledBack().
derive $ReleaseState :: [eq, cmp].
type $MigrationState :: NotStarted() | Running() | Stopped() | Complete().
derive $MigrationState :: [eq, cmp].
type $MoveState :: SourceServes() | Copying() | Frozen() | Verified() | TargetServes().
derive $MoveState :: [eq, cmp].
type $PrincipalKind :: Person() | Service() | Agent().
derive $PrincipalKind :: [eq, cmp].
type $CredentialKind :: Password() | Passkey() | Totp().
derive $CredentialKind :: [eq, cmp].
type $ProviderProtocol :: Oidc() | Saml().
derive $ProviderProtocol :: [eq, cmp].
type $IdentityProviderKind :: Oidc(issuer: adt(strata.types.Url, []), algorithms: option(array(str)), subject_claim: option(str), email_verification: option(adt(strata.types.EmailVerification, [])), domain_claim: option(str), response_mode: option(adt(strata.types.OidcResponseMode, [])), client_secret_jwt: option(adt(strata.types.ClientSecretJwt, [])), name_from_form_post: option(bool)) | OidcIssuerTemplate(issuer_template: str, metadata_url: adt(strata.types.Url, []), allowed_directories: array(str), directory_claim: option(str), subject_claim: option(str), algorithms: option(array(str)), email_verification: option(adt(strata.types.EmailVerification, []))) | Oauth2Userinfo(authorization_url: adt(strata.types.Url, []), token_url: adt(strata.types.Url, []), userinfo_url: adt(strata.types.Url, []), subject_claim: str, emails_url: option(adt(strata.types.Url, [])), email_claim: option(str), name_claim: option(str)) | Saml(idp_entity_id: str, sso_url: adt(strata.types.Url, []), certificates: option(array(str)), certificate_files: option(array(str)), sp_entity_id: option(str), email_attribute: option(str), name_attribute: option(str), email_verified: option(bool), skew_secs: option(u32)).
derive $IdentityProviderKind :: [eq, cmp].
type $ClientSecretJwt :: ClientSecretJwt(team_id: str, key_id: str, signing_key_env: str).
derive $ClientSecretJwt :: [eq, cmp].
type $EmailVerification :: Claim() | Never().
derive $EmailVerification :: [eq, cmp].
type $OidcResponseMode :: Query() | Form_post().
derive $OidcResponseMode :: [eq, cmp].
type $ChallengeKind :: Link() | Oidc() | Saml().
derive $ChallengeKind :: [eq, cmp].
type $ConversationState :: Open() | Closed().
derive $ConversationState :: [eq, cmp].
type $TurnState :: Streaming() | Complete() | Interrupted() | Failed().
derive $TurnState :: [eq, cmp].
type $PendingActionState :: Previewed() | Confirmed() | Applied() | Cancelled() | Refused().
derive $PendingActionState :: [eq, cmp].
type $ConsentDecision :: Granted() | Refused() | Withdrawn().
derive $ConsentDecision :: [eq, cmp].
type $SignalKind :: Log() | Span() | Metric().
derive $SignalKind :: [eq, cmp].
type $JobAttemptOutcome :: Completed() | Failed() | Cancelled().
derive $JobAttemptOutcome :: [eq, cmp].
type $SubjectKeyState :: Live() | Destroyed().
derive $SubjectKeyState :: [eq, cmp].
type $SuppressionReason :: Bounce() | Complaint() | Unsubscribe().
derive $SuppressionReason :: [eq, cmp].
type $RollbackClass :: RollbackSafe() | RollForwardOnly().
derive $RollbackClass :: [eq, cmp].
type $EnvironmentKind :: Stage() | Production().
derive $EnvironmentKind :: [eq, cmp].
type $AccessReport :: AccessReport(tenant: adt(strata.types.TenantId, []), grants: array(adt(strata.types.GrantId, [])), generated_at: adt(strata.types.Timestamp, [])).
derive $AccessReport :: [eq, cmp].
type $Account :: Account(tenant: adt(strata.types.TenantId, []), login: str, principal: adt(strata.types.PrincipalId, []), display_name: str, password_hash: adt(strata.types.Hash, [])).
derive $Account :: [eq, cmp].
type $ActionPreview :: ActionPreview(pending: adt(strata.types.PendingId, []), creates: array(adt(strata.types.RecordId, [])), changes: array(adt(strata.types.RecordId, [])), removes: array(adt(strata.types.RecordId, [])), views: array(str), preview_hash: adt(strata.types.Hash, []), valid_until: adt(strata.types.Timestamp, [])).
derive $ActionPreview :: [eq, cmp].
type $AdapterCapabilities :: AdapterCapabilities(adapter: str, durable: bool, isolation: str, read_consistency: str, notes: array(str)).
derive $AdapterCapabilities :: [eq, cmp].
type $AdapterHealth :: AdapterHealth(ok: bool, detail: str, tenants: u64, outbox_pending: u64).
derive $AdapterHealth :: [eq, cmp].
type $AgentEntry :: AgentEntry(agent: adt(strata.types.PrincipalId, []), owner: adt(strata.types.PrincipalId, []), purpose: str, scopes: array(str), tier: str).
derive $AgentEntry :: [eq, cmp].
type $ApiError :: ApiError(code: adt(strata.types.ErrorCode, []), message: str, kind: option(str), failed: option(array(adt(strata.types.Check, []))), correlation: str).
derive $ApiError :: [eq, cmp].
type $ArchiveManifest :: ArchiveManifest(files: array(str), hashes: array(adt(strata.types.Hash, [])), not_carried: array(str)).
derive $ArchiveManifest :: [eq, cmp].
type $ArchiveRef :: ArchiveRef(v: str).
derive $ArchiveRef :: [eq, cmp].
type $AuditEntry :: AuditEntry(seq: u64, actor: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), action: str, outcome: str, correlation: adt(strata.types.CorrelationId, []), previous_hash: adt(strata.types.Hash, [])).
derive $AuditEntry :: [eq, cmp].
type $ChangelogEntry :: ChangelogEntry(version: str, description: str, at: adt(strata.types.Timestamp, [])).
derive $ChangelogEntry :: [eq, cmp].
type $Commit :: Commit(delta: adt(strata.types.StateDelta, []), events: array(adt(strata.types.DomainEvent, [])), journal: adt(strata.types.JournalEntry, []), revoke_sessions: array(adt(strata.types.PrincipalId, []))).
derive $Commit :: [eq, cmp].
type $CopyKey :: CopyKey(v: str).
derive $CopyKey :: [eq, cmp].
type $DeletionCertificate :: DeletionCertificate(tenant: adt(strata.types.TenantId, []), key_destroyed_at: adt(strata.types.Timestamp, []), images_removed: array(adt(strata.types.Timestamp, [])), exports_removed: array(adt(strata.types.Timestamp, [])), source_database_removed_at: option(adt(strata.types.Timestamp, [])), forks_removed: array(adt(strata.types.TenantId, [])), key_service_state_removed_at: adt(strata.types.Timestamp, [])).
derive $DeletionCertificate :: [eq, cmp].
type $DeskArticle :: DeskArticle(article_id: adt(strata.types.RecordId, []), version: u64, title: str, slug: str, body: str, status: str).
derive $DeskArticle :: [eq, cmp].
type $PublicationFields :: PublicationFields(key: str, name: str, tagline: option(str), about: option(str), colophon: option(str), accent: str, paper: str).
derive $PublicationFields :: [eq, cmp].
type $AuthorFields :: AuthorFields(name: str, slug: str, title: option(str), bio: option(str), principal: option(str)).
derive $AuthorFields :: [eq, cmp].
type $CategoryFields :: CategoryFields(name: str, slug: str, description: option(str)).
derive $CategoryFields :: [eq, cmp].
type $PostFields :: PostFields(title: str, slug: str, excerpt: option(str), body: str, author: adt(strata.types.RecordRef, []), category: option(adt(strata.types.RecordRef, [])), tags: option(array(str)), status: str, featured: option(bool), published_at: option(adt(strata.types.Timestamp, [])), cover: option(str), cover_alt: option(str)).
derive $PostFields :: [eq, cmp].
type $PersonEntry :: PersonEntry(name: option(str), avatar: option(str), self: option(bool)).
derive $PersonEntry :: [eq, cmp].
type $PersonRef :: PersonRef(person: str).
derive $PersonRef :: [eq, cmp].
type $RecordRefTarget :: RecordRefTarget(object: str, id: adt(strata.types.RecordId, []), title: option(str)).
derive $RecordRefTarget :: [eq, cmp].
type $RecordRef :: RecordRef(ref: option(adt(strata.types.RecordRefTarget, []))).
derive $RecordRef :: [eq, cmp].
type $AuthorRecord :: AuthorRecord(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.AuthorFields, [])).
derive $AuthorRecord :: [eq, cmp].
type $CategoryRecord :: CategoryRecord(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.CategoryFields, [])).
derive $CategoryRecord :: [eq, cmp].
type $PostRefs :: PostRefs(author: option(adt(strata.types.AuthorRecord, [])), category: option(adt(strata.types.CategoryRecord, []))).
derive $PostRefs :: [eq, cmp].
type $PublicationRow :: PublicationRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.PublicationFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
derive $PublicationRow :: [eq, cmp].
type $AuthorRow :: AuthorRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.AuthorFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
derive $AuthorRow :: [eq, cmp].
type $CategoryRow :: CategoryRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.CategoryFields, []), refs: adt(strata.types.Json, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
derive $CategoryRow :: [eq, cmp].
type $PostRow :: PostRow(id: adt(strata.types.RecordId, []), object: str, version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PersonRef, [])), fields: adt(strata.types.PostFields, []), refs: adt(strata.types.PostRefs, []), blocks: option(adt(strata.types.Json, [])), reading_minutes: option(u32)).
derive $PostRow :: [eq, cmp].
type $ViewTheme :: ViewTheme(accent: str, paper: str, theme: option(str)).
derive $ViewTheme :: [eq, cmp].
type $OptionChoice :: OptionChoice(value: str, label: str).
derive $OptionChoice :: [eq, cmp].
type $FrontPageData :: FrontPageData(site: option(adt(strata.types.PublicationRow, [])), featured: option(adt(strata.types.PostRow, [])), recent: array(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, []))).
derive $FrontPageData :: [eq, cmp].
type $ArticlePageData :: ArticlePageData(site: option(adt(strata.types.PublicationRow, [])), post: option(adt(strata.types.PostRow, [])), recent: array(adt(strata.types.PostRow, []))).
derive $ArticlePageData :: [eq, cmp].
type $TopicsPageData :: TopicsPageData(site: option(adt(strata.types.PublicationRow, [])), categories: array(adt(strata.types.CategoryRow, [])), recent: array(adt(strata.types.PostRow, []))).
derive $TopicsPageData :: [eq, cmp].
type $TopicPageData :: TopicPageData(site: option(adt(strata.types.PublicationRow, [])), category: option(adt(strata.types.CategoryRow, [])), posts: array(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, []))).
derive $TopicPageData :: [eq, cmp].
type $AuthorsPageData :: AuthorsPageData(site: option(adt(strata.types.PublicationRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
derive $AuthorsPageData :: [eq, cmp].
type $AuthorPageData :: AuthorPageData(site: option(adt(strata.types.PublicationRow, [])), author: option(adt(strata.types.AuthorRow, [])), posts: array(adt(strata.types.PostRow, []))).
derive $AuthorPageData :: [eq, cmp].
type $SearchPageData :: SearchPageData(site: option(adt(strata.types.PublicationRow, [])), results: array(adt(strata.types.PostRow, []))).
derive $SearchPageData :: [eq, cmp].
type $AboutPageData :: AboutPageData(site: option(adt(strata.types.PublicationRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
derive $AboutPageData :: [eq, cmp].
type $SitePageData :: SitePageData(site: option(adt(strata.types.PublicationRow, []))).
derive $SitePageData :: [eq, cmp].
type $DeskPageData :: DeskPageData(site: option(adt(strata.types.PublicationRow, [])), posts: array(adt(strata.types.PostRow, []))).
derive $DeskPageData :: [eq, cmp].
type $NewArticlePageData :: NewArticlePageData(site: option(adt(strata.types.PublicationRow, [])), categories: array(adt(strata.types.CategoryRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
derive $NewArticlePageData :: [eq, cmp].
type $EditArticlePageData :: EditArticlePageData(site: option(adt(strata.types.PublicationRow, [])), post: option(adt(strata.types.PostRow, [])), categories: array(adt(strata.types.CategoryRow, [])), authors: array(adt(strata.types.AuthorRow, []))).
derive $EditArticlePageData :: [eq, cmp].
type $DomainBinding :: DomainBinding(host: adt(strata.types.Host, []), tenant: adt(strata.types.TenantId, []), certificate_state: adt(strata.types.CertificateState, []), binding_state: adt(strata.types.DomainBindingState, []), proof_method: adt(strata.types.DomainProofMethod, []), proof_label: adt(strata.types.Text, []), proof_token: adt(strata.types.Text, []), edge_target: adt(strata.types.Text, []), primary: bool).
derive $DomainBinding :: [eq, cmp].
type $ErasureReceipt :: ErasureReceipt(request: str, principal: adt(strata.types.PrincipalId, []), at: adt(strata.types.Timestamp, []), records: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.ErasedRecord, [])), reached: array(str), not_reached: array(str), complete: bool, batches: u32, batch_bound: u64).
derive $ErasureReceipt :: [eq, cmp].
type $ErrorCode :: Unauthenticated() | Forbidden() | Not_found() | Conflict() | Invalid() | Throttled() | Unavailable() | Internal().
derive $ErrorCode :: [eq, cmp].
type $EventStream :: EventStream(tenant: adt(strata.types.TenantId, []), position: u64).
derive $EventStream :: [eq, cmp].
type $ExecutedIntent :: ExecutedIntent(transition: adt(strata.types.TransitionResult, []), receipt: adt(strata.types.Receipt, []), conflicts: u32).
derive $ExecutedIntent :: [eq, cmp].
type $FieldDifference :: FieldDifference(field: str, draft: str, published: str).
derive $FieldDifference :: [eq, cmp].
type $HtmlPage :: HtmlPage(v: str).
derive $HtmlPage :: [eq, cmp].
type $IdentityAssertion :: IdentityAssertion(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), session: adt(strata.types.SessionId, []), roles: array(str), authenticated_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), signature: bytes).
type $InboxNotice :: InboxNotice(id: str, kind: str, body: adt(strata.types.ValueMap, []), at: adt(strata.types.Timestamp, []), read: bool, topic: adt(strata.types.InboxTopic, []), category: option(adt(strata.types.MessageCategoryId, [])), reference: option(adt(strata.types.SendReference, [])), read_at: option(adt(strata.types.Timestamp, []))).
derive $InboxNotice :: [eq, cmp].
type $JobOutcome :: Succeeded() | Failed().
derive $JobOutcome :: [eq, cmp].
type $JobSummary :: JobSummary(job: adt(strata.types.JobId, []), state: adt(strata.types.JobState, []), due_at: adt(strata.types.Timestamp, []), attempts: u32, errors: array(str)).
derive $JobSummary :: [eq, cmp].
type $JournalEntry :: JournalEntry(tenant: adt(strata.types.TenantId, []), base_revision: option(adt(strata.types.StateRevision, [])), revision: adt(strata.types.StateRevision, []), kernel_version: str, intent: adt(strata.types.Intent, []), context: adt(strata.types.Context, []), delta_hash: adt(strata.types.Hash, []), events_hash: adt(strata.types.Hash, [])).
derive $JournalEntry :: [eq, cmp].
type $JournalReplay :: JournalReplay(tenant: adt(strata.types.TenantId, []), entries: u64, agreed: u64, first_mismatch: option(str), replayed_hash: adt(strata.types.Hash, []), live_hash: adt(strata.types.Hash, []), matches_live: bool, other_kernel_versions: array(str)).
derive $JournalReplay :: [eq, cmp].
type $LayoutOutcome :: LayoutOutcome(tenant: adt(strata.types.TenantId, []), applied: bool, error: option(str)).
derive $LayoutOutcome :: [eq, cmp].
type $LayoutPhase :: Expanding() | Contracting().
derive $LayoutPhase :: [eq, cmp].
type $MailLogEntry :: MailLogEntry(message: adt(strata.types.MessageId, []), recipient: adt(strata.types.EmailAddress, []), state: adt(strata.types.MessageState, []), at: adt(strata.types.Timestamp, []), category: option(adt(strata.types.MessageCategoryId, [])), template: option(adt(strata.types.TemplateId, [])), send: option(adt(strata.types.SendId, [])), reference: option(adt(strata.types.SendReference, [])), allowance_class: option(adt(strata.types.AllowanceClass, []))).
derive $MailLogEntry :: [eq, cmp].
type $MappingReport :: MappingReport(mappings: array(str), unmapped: array(str)).
derive $MappingReport :: [eq, cmp].
type $MigrationPlan :: MigrationPlan(schema: adt(strata.types.TenantSchema, []), summary: array(str), rewritten: array(adt(strata.types.Record, [])), violations: array(adt(strata.types.Violation, []))).
derive $MigrationPlan :: [eq, cmp].
type $ModelUsage :: ModelUsage(input_tokens: u64, output_tokens: u64).
derive $ModelUsage :: [eq, cmp].
type $Notice :: Notice(tenant: adt(strata.types.TenantId, []), id: str, kind: str, seq: option(u64)).
derive $Notice :: [eq, cmp].
type $OperationEntry :: OperationEntry(name: str, version: str, deprecation: str, requirements: array(str), permitted: bool, description: str).
derive $OperationEntry :: [eq, cmp].
type $OperationResult :: OperationResult(state: str, output: adt(strata.types.ValueMap, []), changes: array(str), inverse: option(str), checks: array(adt(strata.types.Check, [])), handle: option(str)).
derive $OperationResult :: [eq, cmp].
type $OutboxEntry :: OutboxEntry(position: u64, event: adt(strata.types.DomainEvent, [])).
derive $OutboxEntry :: [eq, cmp].
type $PlatformDescription :: PlatformDescription(components: array(str), health: adt(strata.types.ValueMap, []), configuration: adt(strata.types.ValueMap, [])).
derive $PlatformDescription :: [eq, cmp].
type $Projection :: Projection(proposal: adt(strata.types.ProjectionProposal, []), baseline_hash: adt(strata.types.Hash, []), branch_hash: adt(strata.types.Hash, []), diverged: bool, counterexample: option(str), findings: array(str), unmodelled: array(str)).
derive $Projection :: [eq, cmp].
type $ProjectionProposal :: ProjectionProposal(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.Principal, []), changes: array(adt(strata.types.SchemaChange, [])), existing_data: adt(strata.types.ExistingData, []), before_step: u64).
derive $ProjectionProposal :: [eq, cmp].
type $ProjectionSummary :: ProjectionSummary(diverged: bool, summary: array(str), first_difference: option(str)).
derive $ProjectionSummary :: [eq, cmp].
type $PublicKey :: PublicKey(kid: str, kty: str, crv: str, alg: str, use: str, x: str, y: str).
derive $PublicKey :: [eq, cmp].
type $RealmPolicy :: RealmPolicy(second_factor_required: bool, password_sign_in: bool, bound_domains: array(adt(strata.types.Domain, [])), create_on_first_sign_in: bool, default_role: option(str), forbid_platform_access: option(bool), settings: option(adt(strata.types.RealmSettings, []))).
derive $RealmPolicy :: [eq, cmp].
type $Receipt :: Receipt(revision: adt(strata.types.StateRevision, []), last_position: option(u64)).
derive $Receipt :: [eq, cmp].
type $RecordVersion :: RecordVersion(version: u64, at: adt(strata.types.Timestamp, []), author: adt(strata.types.PrincipalId, [])).
derive $RecordVersion :: [eq, cmp].
type $RequirementStatus :: RequirementStatus(ref: str, status: str, evidence: option(str)).
derive $RequirementStatus :: [eq, cmp].
type $RunTrace :: RunTrace(run: adt(strata.types.RequestId, []), agent: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), inputs: array(str), operations: array(str)).
derive $RunTrace :: [eq, cmp].
type $Scenario :: Scenario(name: str, seed: u64, initial: adt(strata.types.ValueMap, []), schedule: array(adt(strata.types.ValueMap, [])), faults: adt(strata.types.ValueMap, [])).
derive $Scenario :: [eq, cmp].
type $SchemaVersion :: SchemaVersion(v: u64).
derive $SchemaVersion :: [eq, cmp].
type $ScimUser :: ScimUser(external_id: str, email: adt(strata.types.EmailAddress, []), display_name: adt(strata.types.DisplayName, []), active: bool).
derive $ScimUser :: [eq, cmp].
type $SearchHit :: SearchHit(record: adt(strata.types.RecordId, []), object: adt(strata.types.ObjectTypeId, []), title: str, status: option(str)).
derive $SearchHit :: [eq, cmp].
type $Selector :: Selector(objects: option(array(adt(strata.types.ObjectTypeId, []))), kinds: option(array(adt(strata.types.EventKind, []))), segments: option(array(adt(strata.types.SegmentId, []))), units: option(array(adt(strata.types.LedgerUnit, []))), transitions: option(array(str))).
derive $Selector :: [eq, cmp].
type $SessionRecord :: SessionRecord(id: adt(strata.types.SessionId, []), token_hash: adt(strata.types.Hash, []), csrf_token: adt(strata.types.Secret, []), tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), display_name: str, created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), revoked_at: option(adt(strata.types.Timestamp, []))).
type $SessionSummary :: SessionSummary(id: adt(strata.types.SessionId, []), created_at: adt(strata.types.Timestamp, []), last_seen_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), current: bool).
derive $SessionSummary :: [eq, cmp].
type $SessionView :: SessionView(authenticated: bool, tenant: adt(strata.types.TenantId, []), tenant_name: str, theme: option(str), session_id: option(adt(strata.types.SessionId, [])), principal: option(adt(strata.types.PrincipalId, [])), display_name: option(adt(strata.types.DisplayName, [])), roles: array(str), csrf_token: option(adt(strata.types.Secret, [])), expires_at: option(adt(strata.types.Timestamp, [])), may: map(str, array(str)), may_manage_schema: bool).
type $SessionState :: Anonymous() | Active() | Expired() | Revoked().
derive $SessionState :: [eq, cmp].
type $SnapshotInfo :: SnapshotInfo(tenant: adt(strata.types.TenantId, []), id: u64, label: str, revision: adt(strata.types.StateRevision, []), hash: adt(strata.types.Hash, []), created_at: adt(strata.types.Timestamp, [])).
derive $SnapshotInfo :: [eq, cmp].
type $SpendEntry :: SpendEntry(agent: option(adt(strata.types.PrincipalId, [])), tenant: option(adt(strata.types.TenantId, [])), amount: f64).
derive $SpendEntry :: [eq, cmp].
type $StateRevision :: StateRevision(v: u64).
derive $StateRevision :: [eq, cmp].
type $StorageMigration :: StorageMigration(version: u32, name: str, applied_at: adt(strata.types.Timestamp, [])).
derive $StorageMigration :: [eq, cmp].
type $StoreError :: StoreError(kind: adt(strata.types.StoreErrorKind, []), message: str, expected: option(adt(strata.types.StateRevision, [])), found: option(adt(strata.types.StateRevision, []))).
derive $StoreError :: [eq, cmp].
type $StoreErrorKind :: Conflict() | NotFound() | Invalid() | Unavailable() | Corrupt().
derive $StoreErrorKind :: [eq, cmp].
type $StoreHandle :: StoreHandle(v: str).
derive $StoreHandle :: [eq, cmp].
type $TenantBundle :: TenantBundle(name: str, version: str, product: option(adt(strata.types.ProductId, [])), platform: option(adt(strata.types.PlatformCompat, [])), content: adt(strata.types.BundleSections, [])).
derive $TenantBundle :: [eq, cmp].
type $TenantDirectoryEntry :: TenantDirectoryEntry(tenant: adt(strata.types.TenantId, []), state: adt(strata.types.TenantLifecycle, []), suspension_reason: option(adt(strata.types.TenantSuspensionReason, [])), kind: adt(strata.types.TenantKind, []), plan: adt(strata.types.PlanId, []), placement: adt(strata.types.PlacementId, []), region: adt(strata.types.RegionId, []), fetched_at: adt(strata.types.Timestamp, [])).
derive $TenantDirectoryEntry :: [eq, cmp].
type $TenantKind :: Production() | Staging() | Sandbox() | Fork().
derive $TenantKind :: [eq, cmp].
type $TenantSummary :: TenantSummary(id: adt(strata.types.TenantId, []), name: str, revision: adt(strata.types.StateRevision, []), schema_version: u64, event_seq: u64, records: u64).
derive $TenantSummary :: [eq, cmp].
type $Trace :: Trace(kernel_version: str, scenario: str, seed: u64, final_hash: adt(strata.types.Hash, []), steps: u64, hash: adt(strata.types.Hash, [])).
derive $Trace :: [eq, cmp].
type $UsageCount :: UsageCount(quantity: str, count: u64).
derive $UsageCount :: [eq, cmp].
type $ViewData :: ViewData(view: adt(strata.types.ViewId, []), title: str, params: map(str, str), sections: map(str, adt(strata.types.SectionData, [])), people: option(map(str, adt(strata.types.PersonEntry, []))), depends_on: set(adt(strata.types.ObjectTypeId, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, [])).
derive $ViewData :: [eq, cmp].
type $Violation :: Violation(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), check: adt(strata.types.Check, []), kind: adt(strata.types.ErrorKind, [])).
derive $Violation :: [eq, cmp].
type $WakeEntry :: WakeEntry(tenant: adt(strata.types.TenantId, []), due_at: adt(strata.types.Timestamp, [])).
derive $WakeEntry :: [eq, cmp].
type $WebhookDelivery :: WebhookDelivery(id: str, endpoint: str, subscription: str, status: u16, attempts: u32, at: adt(strata.types.Timestamp, []), state: str, outcome: option(str)).
derive $WebhookDelivery :: [eq, cmp].
type $SessionToken :: SessionToken(v: str).
derive $SessionToken :: [eq, cmp].
type $FieldId :: FieldId(v: str).
derive $FieldId :: [eq, cmp].
type $RoleId :: RoleId(v: str).
derive $RoleId :: [eq, cmp].
type $PolicyId :: PolicyId(v: str).
derive $PolicyId :: [eq, cmp].
type $ConstraintId :: ConstraintId(v: str).
derive $ConstraintId :: [eq, cmp].
type $QueryId :: QueryId(v: str).
derive $QueryId :: [eq, cmp].
type $ViewId :: ViewId(v: str).
derive $ViewId :: [eq, cmp].
type $OnDelete :: Restrict() | SetNull().
derive $OnDelete :: [eq, cmp].
type $Value :: Null() | Bool(value: bool) | Int(value: i64) | Str(value: str) | Time(value: i64) | Ref(value: adt(strata.types.RecordId, [])) | List(value: array(adt(strata.types.Value, []))).
derive $Value :: [eq, cmp].
type $FieldType :: Str() | Int() | Bool() | Time() | Ref(target: adt(strata.types.ObjectTypeId, []), on_delete: adt(strata.types.OnDelete, [])) | List(value: adt(strata.types.FieldType, [])) | File(media_types: array(str), max_bytes: u64, renditions: array(adt(strata.types.RenditionDef, []))) | Language().
derive $FieldType :: [eq, cmp].
type $Scope :: Record() | Old() | New().
derive $Scope :: [eq, cmp].
type $Normalisation :: Nfc() | Emoji().
derive $Normalisation :: [eq, cmp].
type $CmpOp :: Eq() | Ne() | Lt() | Le() | Gt() | Ge().
derive $CmpOp :: [eq, cmp].
type $Expr :: Lit(value: adt(strata.types.Value, [])) | Var(scope: adt(strata.types.Scope, []), field: str) | Through(scope: adt(strata.types.Scope, []), reference: str, field: str) | Param(value: str) | Now() | Principal() | HasRole(value: adt(strata.types.RoleId, [])) | Not(value: adt(strata.types.Expr, [])) | And(value: array(adt(strata.types.Expr, []))) | Or(value: array(adt(strata.types.Expr, []))) | Cmp(op: adt(strata.types.CmpOp, []), left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | In(item: adt(strata.types.Expr, []), list: adt(strata.types.Expr, [])) | IsNull(value: adt(strata.types.Expr, [])) | Len(value: adt(strata.types.Expr, [])) | Lower(value: adt(strata.types.Expr, [])) | Contains(haystack: adt(strata.types.Expr, []), needle: adt(strata.types.Expr, [])) | StartsWith(text: adt(strata.types.Expr, []), prefix: adt(strata.types.Expr, [])) | IsSlug(value: adt(strata.types.Expr, [])) | Graphemes(value: adt(strata.types.Expr, [])) | IsEmoji(value: adt(strata.types.Expr, [])) | AncestorOf(x: adt(strata.types.Expr, []), y: adt(strata.types.Expr, []), object: adt(strata.types.Expr, []), via: adt(strata.types.Expr, [])) | If(condition: adt(strata.types.Expr, []), then: adt(strata.types.Expr, []), else: adt(strata.types.Expr, [])) | Arith(op: adt(strata.types.ArithOp, []), left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | MsBetween(from: adt(strata.types.Expr, []), to: adt(strata.types.Expr, [])) | Duration(unit: adt(strata.types.DurationUnit, []), amount: adt(strata.types.Expr, [])) | Concat(left: adt(strata.types.Expr, []), right: adt(strata.types.Expr, [])) | Text(value: adt(strata.types.Expr, [])).
derive $Expr :: [eq, cmp].
type $FieldDef :: FieldDef(id: adt(strata.types.FieldId, []), label: str, ty: adt(strata.types.FieldType, []), required: bool, unique: bool, default: option(adt(strata.types.Expr, [])), read: option(adt(strata.types.Expr, [])), personal: option(adt(strata.types.PersonalDeclaration, [])), normalise: option(adt(strata.types.Normalisation, [])), computed: option(adt(strata.types.Expr, []))).
derive $FieldDef :: [eq, cmp].
type $ConstraintDef :: ConstraintDef(id: adt(strata.types.ConstraintId, []), expr: adt(strata.types.Expr, []), message: str).
derive $ConstraintDef :: [eq, cmp].
type $ObjectTypeDef :: ObjectTypeDef(id: adt(strata.types.ObjectTypeId, []), label: str, fields: map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), constraints: map(adt(strata.types.ConstraintId, []), adt(strata.types.ConstraintDef, [])), retention: option(adt(strata.types.RetentionRule, [])), publication: option(adt(strata.types.PublicationDef, [])), language_field: option(adt(strata.types.FieldId, [])), translation_group: option(adt(strata.types.FieldId, [])), unique: option(map(adt(strata.types.ConstraintId, []), adt(strata.types.UniqueDef, []))), searchable: option(array(adt(strata.types.FieldId, []))), append_only: option(bool)).
derive $ObjectTypeDef :: [eq, cmp].
type $RoleDef :: RoleDef(id: adt(strata.types.RoleId, []), label: str).
derive $RoleDef :: [eq, cmp].
type $Action :: Read() | Create() | Update() | Delete() | Manage().
derive $Action :: [eq, cmp].
type $Resource :: Object(value: adt(strata.types.ObjectTypeId, [])) | AnyObject() | Schema() | Members() | Ledger(unit: option(adt(strata.types.LedgerUnit, []))).
derive $Resource :: [eq, cmp].
type $PolicyDef :: PolicyDef(id: adt(strata.types.PolicyId, []), role: adt(strata.types.RoleId, []), resource: adt(strata.types.Resource, []), actions: set(adt(strata.types.Action, [])), condition: option(adt(strata.types.Expr, []))).
derive $PolicyDef :: [eq, cmp].
type $WorkflowTransition :: WorkflowTransition(name: str, from: str, to: str, guard: option(adt(strata.types.Expr, [])), set: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))).
derive $WorkflowTransition :: [eq, cmp].
type $WorkflowDef :: WorkflowDef(id: adt(strata.types.WorkflowId, []), object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), initial: set(str), transitions: array(adt(strata.types.WorkflowTransition, []))).
derive $WorkflowDef :: [eq, cmp].
type $OrderKey :: OrderKey(field: str, descending: bool).
derive $OrderKey :: [eq, cmp].
type $QueryDef :: QueryDef(id: adt(strata.types.QueryId, []), object: adt(strata.types.ObjectTypeId, []), filter: option(adt(strata.types.Expr, [])), params: set(str), order: array(adt(strata.types.OrderKey, [])), limit: option(u32), aggregates: option(array(adt(strata.types.AggregateDef, []))), declared_fields: option(array(adt(strata.types.FieldId, []))), tree: option(adt(strata.types.TreeDef, []))).
derive $QueryDef :: [eq, cmp].
type $TreeDef :: TreeDef(via: str, root: str, max_depth: u32).
derive $TreeDef :: [eq, cmp].
type $ArgSource :: Route(value: str) | Request(value: str) | Const(value: adt(strata.types.Value, [])) | Section(section: str, attribute: str) | Setting(value: adt(strata.types.SettingId, [])) | Principal().
derive $ArgSource :: [eq, cmp].
type $ViewSection :: ViewSection(query: adt(strata.types.QueryId, []), args: map(str, adt(strata.types.ArgSource, [])), include: array(adt(strata.types.FieldId, [])), markdown: array(adt(strata.types.FieldId, [])), single: bool, aggregate: option(adt(strata.types.AggregateId, [])), marks: option(map(str, adt(strata.types.RowMark, []))), joins: option(map(str, adt(strata.types.RowJoin, [])))).
derive $ViewSection :: [eq, cmp].
type $RowMark :: RowMark(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), key: str, args: option(map(str, adt(strata.types.ArgSource, [])))).
derive $RowMark :: [eq, cmp].
type $RowJoin :: RowJoin(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), key: str, args: option(map(str, adt(strata.types.ArgSource, [])))).
derive $RowJoin :: [eq, cmp].
type $ViewDef :: ViewDef(id: adt(strata.types.ViewId, []), route: str, title: str, sections: map(str, adt(strata.types.ViewSection, []))).
derive $ViewDef :: [eq, cmp].
type $TenantSchema :: TenantSchema(version: adt(strata.types.SchemaVersion, []), objects: map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])), roles: map(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])), role_permissions: option(map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))), teams: option(map(adt(strata.types.TeamId, []), adt(strata.types.TeamDef, []))), invitations: option(map(adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, []))), policies: map(adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])), workflows: map(adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])), queries: map(adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])), views: map(adt(strata.types.ViewId, []), adt(strata.types.ViewDef, [])), triggers: option(map(adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, []))), automations: option(map(adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, []))), operations: option(map(adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, []))), settings: option(map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))), capabilities: option(map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))), ledger: option(adt(strata.types.LedgerDeclarations, [])), mail_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))), notice_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))), tokens: option(map(str, adt(strata.types.TokenDecl, []))), products: option(map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))), ui: option(map(str, adt(strata.types.UiElement, []))), scoped_roles: option(array(adt(strata.types.ScopedRole, []))), hold_rules: option(map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, []))), holds: option(map(adt(strata.types.HeldOperationId, []), adt(strata.types.HeldOperation, []))), separations: option(map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])))).
derive $TenantSchema :: [eq, cmp].
type $Principal :: System() | Anonymous() | User(value: adt(strata.types.PrincipalId, [])).
derive $Principal :: [eq, cmp].
type $Record :: Record(id: adt(strata.types.RecordId, []), object: adt(strata.types.ObjectTypeId, []), version: u64, created_by: option(adt(strata.types.PrincipalId, [])), created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))).
derive $Record :: [eq, cmp].
type $TenantState :: TenantState(id: adt(strata.types.TenantId, []), name: str, revision: adt(strata.types.StateRevision, []), next_record: u64, event_seq: u64, schema: adt(strata.types.TenantSchema, []), members: map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), records: map(adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))), setting_values: option(adt(strata.types.SettingValues, [])), ledger: option(adt(strata.types.LedgerState, [])), summaries: option(map(str, adt(strata.types.SummaryState, [])))).
derive $TenantState :: [eq, cmp].
type $StateNeed :: Record(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | ByField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: adt(strata.types.Value, [])) | AllOf(value: adt(strata.types.ObjectTypeId, [])) | PageOf(object: adt(strata.types.ObjectTypeId, []), after: option(adt(strata.types.RecordId, [])), limit: u32) | ByFields(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))) | Ledger(value: adt(strata.types.LedgerNeed, [])) | IndexPage(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), lower: adt(strata.types.IndexBound, []), upper: adt(strata.types.IndexBound, []), descending: bool, after: option(adt(strata.types.IndexPosition, [])), limit: u32) | PairPage(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), value: adt(strata.types.Value, []), order: str, descending: bool, after: option(adt(strata.types.IndexPosition, [])), limit: u32) | Summary(value: str).
derive $StateNeed :: [eq, cmp].
type $Coverage :: Complete() | Partial(value: set(adt(strata.types.StateNeed, []))).
derive $Coverage :: [eq, cmp].
type $State :: State(tenant_id: adt(strata.types.TenantId, []), tenant: option(adt(strata.types.TenantState, [])), coverage: adt(strata.types.Coverage, [])).
derive $State :: [eq, cmp].
type $AgentPolicy :: Direct() | Preview() | Approval() | Deny().
derive $AgentPolicy :: [eq, cmp].
type $AgentCall :: AgentCall(agent: adt(strata.types.PrincipalId, []), scopes: array(str)).
derive $AgentCall :: [eq, cmp].
type $Context :: Context(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.Principal, []), session: option(adt(strata.types.SessionId, [])), now: adt(strata.types.Timestamp, []), correlation: str, verified_address: option(str), idempotency_key: option(str), language: option(adt(strata.types.LanguageTag, [])), hop: option(u32), agent: option(adt(strata.types.AgentCall, []))).
derive $Context :: [eq, cmp].
type $ExistingData :: Reject() | Grandfather().
derive $ExistingData :: [eq, cmp].
type $SchemaChange :: DefineObject(id: adt(strata.types.ObjectTypeId, []), label: str) | DefineField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldDef, [])) | DefineRelationship(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), label: str, target: adt(strata.types.ObjectTypeId, []), on_delete: adt(strata.types.OnDelete, []), required: bool) | RemoveField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | DefineConstraint(object: adt(strata.types.ObjectTypeId, []), constraint: adt(strata.types.ConstraintDef, [])) | RemoveConstraint(object: adt(strata.types.ObjectTypeId, []), constraint: adt(strata.types.ConstraintId, [])) | DefineRole(value: adt(strata.types.RoleDef, [])) | DefineRolePermissions(role: adt(strata.types.RoleId, []), permissions: array(adt(strata.types.Permission, []))) | DefinePolicy(value: adt(strata.types.PolicyDef, [])) | RemovePolicy(value: adt(strata.types.PolicyId, [])) | DefineWorkflow(value: adt(strata.types.WorkflowDef, [])) | RemoveWorkflow(value: adt(strata.types.WorkflowId, [])) | DefineQuery(value: adt(strata.types.QueryDef, [])) | RemoveQuery(value: adt(strata.types.QueryId, [])) | DefineView(value: adt(strata.types.ViewDef, [])) | RemoveView(value: adt(strata.types.ViewId, [])) | DefineTrigger(value: adt(strata.types.TriggerDef, [])) | RemoveTrigger(value: adt(strata.types.TriggerId, [])) | DefineAutomation(value: adt(strata.types.AutomationDef, [])) | RemoveAutomation(value: adt(strata.types.WorkflowId, [])) | DefineOperation(value: adt(strata.types.TenantOperationDef, [])) | RemoveOperation(value: adt(strata.types.TenantOperationId, [])) | DefineUnique(object: adt(strata.types.ObjectTypeId, []), unique: adt(strata.types.UniqueDef, [])) | RemoveUnique(object: adt(strata.types.ObjectTypeId, []), unique: adt(strata.types.ConstraintId, [])) | DefineSetting(value: adt(strata.types.SettingDef, [])) | RemoveSetting(value: adt(strata.types.SettingId, [])) | DefineCapability(value: adt(strata.types.CapabilityDef, [])) | RemoveCapability(value: adt(strata.types.CapabilityName, [])) | DeclareLedgerUnit(value: adt(strata.types.LedgerUnitDecl, [])) | DeclareLedgerPool(value: adt(strata.types.LedgerPoolDecl, [])) | SetLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLedgerDefinition(value: adt(strata.types.LedgerDefinitionRef, [])) | SetRetention(object: adt(strata.types.ObjectTypeId, []), retention: adt(strata.types.RetentionRule, [])) | ClearRetention(object: adt(strata.types.ObjectTypeId, [])) | SetPublication(object: adt(strata.types.ObjectTypeId, []), publication: adt(strata.types.PublicationDef, [])) | ClearPublication(object: adt(strata.types.ObjectTypeId, [])) | SetLanguageField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | ClearLanguageField(object: adt(strata.types.ObjectTypeId, [])) | SetTranslationGroup(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, [])) | ClearTranslationGroup(object: adt(strata.types.ObjectTypeId, [])) | RemoveObject(id: adt(strata.types.ObjectTypeId, []), delete_records: bool) | RemoveRole(value: adt(strata.types.RoleId, [])) | DefineMailTemplate(value: adt(strata.types.MailTemplateDecl, [])) | RemoveMailTemplate(value: adt(strata.types.TemplateId, [])) | DefineNoticeTemplate(value: adt(strata.types.NoticeTemplateDecl, [])) | RemoveNoticeTemplate(value: adt(strata.types.TemplateId, [])) | DefineToken(value: adt(strata.types.TokenDecl, [])) | RemoveToken(value: str) | RecordProduct(value: adt(strata.types.InstalledProduct, [])) | RemoveProduct(value: adt(strata.types.ProductId, [])) | SetSearchable(object: adt(strata.types.ObjectTypeId, []), fields: array(adt(strata.types.FieldId, []))) | ClearSearchable(object: adt(strata.types.ObjectTypeId, [])) | SetAppendOnly(object: adt(strata.types.ObjectTypeId, [])) | RenameField(object: adt(strata.types.ObjectTypeId, []), from: adt(strata.types.FieldId, []), to: adt(strata.types.FieldId, [])) | MoveField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), via: adt(strata.types.FieldId, []), to_field: adt(strata.types.FieldId, [])) | RetypeField(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), ty: adt(strata.types.FieldType, []), encode: adt(strata.types.Expr, []), decode: adt(strata.types.Expr, []), deprecation_ends: option(adt(strata.types.Timestamp, []))) | DefineUiElement(id: str, element: adt(strata.types.UiElement, [])) | RemoveUiElement(value: str) | DefineHoldRule(value: adt(strata.types.HoldRule, [])) | RemoveHoldRule(value: adt(strata.types.HoldRuleId, [])) | DefineSeparation(value: adt(strata.types.SeparationDef, [])) | RemoveSeparation(value: adt(strata.types.SeparationId, [])).
derive $SchemaChange :: [eq, cmp].
type $Intent :: CreateTenant(name: str, owner: adt(strata.types.PrincipalId, [])) | ChangeSchema(changes: array(adt(strata.types.SchemaChange, [])), expected_version: option(adt(strata.types.SchemaVersion, [])), existing: adt(strata.types.ExistingData, [])) | AssignRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | AssignScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, []), scope: adt(strata.types.Expr, [])) | RevokeRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | DefineTeam(team: adt(strata.types.TeamId, []), label: str) | AssignTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | RevokeTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | AddTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | RemoveTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | CreateInvitation(invitation: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, []))) | RedeemInvitation(invitation: adt(strata.types.InvitationId, [])) | RevokeInvitation(invitation: adt(strata.types.InvitationId, [])) | CreateRecord(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))) | UpdateRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), expected_version: option(u64)) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), expected_version: option(u64)) | EraseSubject(subject: adt(strata.types.PrincipalId, []), resume_object: option(adt(strata.types.ObjectTypeId, [])), resume_after: option(adt(strata.types.RecordId, [])), held_objects: array(adt(strata.types.ObjectTypeId, [])), addressed_invitations: array(adt(strata.types.InvitationId, []))) | WriteSetting(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), team: option(adt(strata.types.TeamId, [])), value: option(adt(strata.types.Value, [])), expected_revision: u64) | InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), idempotency_key: str) | PostLedger(postings: array(adt(strata.types.LedgerPostingRequest, []))) | PostLedgerTransaction(transaction: adt(strata.types.LedgerTransaction, [])) | ExpireLedger(unit: adt(strata.types.LedgerUnit, []), cutoff: adt(strata.types.Timestamp, [])) | ExpireRecords(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))) | RefreshComputed(object: adt(strata.types.ObjectTypeId, []), after: option(adt(strata.types.RecordId, []))) | FileHold(change: adt(strata.types.HeldChange, []), approver: adt(strata.types.CapabilityName, []), on_behalf_of: option(adt(strata.types.PrincipalId, []))) | DecideHold(hold: adt(strata.types.HeldOperationId, []), decision: adt(strata.types.HoldDecision, []), read_revision: u64, reason: option(str)) | RevokeScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, [])).
derive $Intent :: [eq, cmp].
type $Check :: Check(rule: str, passed: bool, detail: str).
derive $Check :: [eq, cmp].
type $ErrorKind :: TenantMismatch() | TenantExists() | TenantNotFound() | Unauthorized() | UnknownObject() | UnknownField() | UnknownRecord() | UnknownRole() | UnknownQuery() | TypeMismatch() | MissingRequired() | ConstraintViolated() | UniqueViolated() | DanglingReference() | StillReferenced() | WorkflowViolation() | VersionConflict() | SchemaConflict() | InvalidSchema() | MigrationRejected() | InsufficientState() | Evaluation() | InvalidIntent() | LimitExceeded() | IdempotencyMismatch() | SelfAction() | LastOwner() | ConflictingRoles() | ScopeUnknownField() | ViewReadOnly() | AudienceNotPermitted() | ApproverPermission() | HoldExpired() | StaleHold() | AgentCeilingDenies() | AgentDenied() | AgentAdminPower() | AppendOnly().
derive $ErrorKind :: [eq, cmp].
type $DomainError :: DomainError(kind: adt(strata.types.ErrorKind, []), message: str, evidence: array(adt(strata.types.Check, [])), missing: option(adt(strata.types.StateNeed, []))).
derive $DomainError :: [eq, cmp].
type $DeltaOp :: CreateTenant(name: str) | PutSchema(value: adt(strata.types.TenantSchema, [])) | PutMember(principal: adt(strata.types.PrincipalId, []), roles: set(adt(strata.types.RoleId, []))) | PutRecord(value: adt(strata.types.Record, [])) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | PutSettingOverride(value: adt(strata.types.SettingOverride, [])) | DeleteSettingOverride(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str) | PutSettingRevision(setting: adt(strata.types.SettingId, []), revision: u64) | Ledger(value: adt(strata.types.LedgerDelta, [])) | Summary(value: adt(strata.types.SummaryDelta, [])).
derive $DeltaOp :: [eq, cmp].
type $StateDelta :: StateDelta(tenant: adt(strata.types.TenantId, []), base_revision: option(adt(strata.types.StateRevision, [])), new_revision: adt(strata.types.StateRevision, []), next_record: u64, event_seq: u64, ops: array(adt(strata.types.DeltaOp, []))).
derive $StateDelta :: [eq, cmp].
type $EventBody :: TenantCreated(name: str) | SchemaChanged(version: adt(strata.types.SchemaVersion, []), summary: array(str), grandfathered: u64) | MemberChanged(principal: adt(strata.types.PrincipalId, []), roles: set(adt(strata.types.RoleId, []))) | RecordCreated(record: adt(strata.types.Record, [])) | RecordUpdated(before: adt(strata.types.Record, []), after: adt(strata.types.Record, []), transitions: option(map(adt(strata.types.WorkflowId, []), str))) | RecordDeleted(before: adt(strata.types.Record, [])) | AutomationSuspended(automation: adt(strata.types.WorkflowId, []), definer: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | SettingChanged(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str) | LedgerEntryPosted(account: adt(strata.types.LedgerAccountId, []), owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), amount: adt(strata.types.LedgerAmount, []), balance: adt(strata.types.LedgerAmount, []), balance_before: adt(strata.types.LedgerAmount, []), entry_sequence: u64, reason: str).
derive $EventBody :: [eq, cmp].
type $DomainEvent :: DomainEvent(tenant: adt(strata.types.TenantId, []), seq: u64, revision: adt(strata.types.StateRevision, []), at: adt(strata.types.Timestamp, []), principal: adt(strata.types.Principal, []), correlation: str, body: adt(strata.types.EventBody, [])).
derive $DomainEvent :: [eq, cmp].
type $Effect :: Publish(seq: u64) | RevokeSessions(principal: adt(strata.types.PrincipalId, [])) | StartAutomation(value: adt(strata.types.AutomationStart, [])) | DeclineAutomation(value: adt(strata.types.AutomationDecline, [])).
derive $Effect :: [eq, cmp].
type $Output :: Tenant() | Schema(version: adt(strata.types.SchemaVersion, [])) | Member() | Record(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64) | Deleted(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, [])) | Erased(changed: array(adt(strata.types.ErasedRecord, [])), member_removed: bool, teams: array(adt(strata.types.TeamId, [])), invitations: array(adt(strata.types.InvitationId, [])), not_erased: array(str), more: bool, next_object: option(adt(strata.types.ObjectTypeId, [])), next_after: option(adt(strata.types.RecordId, []))) | Refreshed(changed: u64, more: bool, next_after: option(adt(strata.types.RecordId, []))) | Setting(setting: adt(strata.types.SettingId, []), revision: u64) | Operation(operation: adt(strata.types.TenantOperationId, []), created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, [])), entries: array(adt(strata.types.LedgerEntry, []))) | LedgerPosted(results: array(adt(strata.types.LedgerPostingResult, []))) | Expired(object: adt(strata.types.ObjectTypeId, []), deleted: array(adt(strata.types.RecordId, [])), kept: array(str)) | Held(hold: adt(strata.types.HeldOperationId, []), approver: adt(strata.types.CapabilityName, []), expires_at: adt(strata.types.Timestamp, [])) | HoldDecided(hold: adt(strata.types.HeldOperationId, []), state: adt(strata.types.HoldState, []), revision: u64).
derive $Output :: [eq, cmp].
type $TransitionResult :: TransitionResult(delta: adt(strata.types.StateDelta, []), events: array(adt(strata.types.DomainEvent, [])), effects: array(adt(strata.types.Effect, [])), evidence: array(adt(strata.types.Check, [])), output: adt(strata.types.Output, [])).
derive $TransitionResult :: [eq, cmp].
type $ReadRequest :: Named(query: adt(strata.types.QueryId, []), params: map(str, adt(strata.types.Value, [])), page_size: option(u32), cursor: option(adt(strata.types.PageCursor, []))) | Records(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))).
derive $ReadRequest :: [eq, cmp].
type $ReadResult :: ReadResult(rows: array(adt(strata.types.Record, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), next: option(adt(strata.types.PageCursor, [])), depths: option(array(u32))).
derive $ReadResult :: [eq, cmp].
type $Subject :: Subject(old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, []))).
derive $Subject :: [eq, cmp].
type $PolicyOutcome :: Owner() | Unconditional() | Held() | IsFalse() | IsNull() | Failed() | NoPolicy() | HeldWithScope().
derive $PolicyOutcome :: [eq, cmp].
type $PolicyCheck :: PolicyCheck(rule: str, passed: bool, what: str, outcome: adt(strata.types.PolicyOutcome, []), condition: option(adt(strata.types.Expr, [])), scope: option(adt(strata.types.Expr, []))).
derive $PolicyCheck :: [eq, cmp].
type $PolicyProgress :: PolicyProgress(granted: option(adt(strata.types.PolicyCheck, [])), checks: array(adt(strata.types.PolicyCheck, [])), needed: option(adt(strata.types.StateNeed, []))).
derive $PolicyProgress :: [eq, cmp].
type $PolicyDecision :: PolicyDecision(allowed: bool, checks: array(adt(strata.types.PolicyCheck, [])), needed: option(adt(strata.types.StateNeed, []))).
derive $PolicyDecision :: [eq, cmp].
type $TenantFileState :: Active() | Provisioning() | Deleting().
derive $TenantFileState :: [eq, cmp].
type $ValidationFailure :: ValidationFailure(check: adt(strata.types.Check, []), kind: adt(strata.types.ErrorKind, [])).
derive $ValidationFailure :: [eq, cmp].
type $ValidationOutcome :: ValidationOutcome(passed: array(adt(strata.types.Check, [])), failed: array(adt(strata.types.ValidationFailure, []))).
derive $ValidationOutcome :: [eq, cmp].
type $Rejection :: Rejected(error: adt(strata.types.DomainError, [])).
derive $Rejection :: [eq, cmp].
type $ExprEnv :: ExprEnv(record: option(map(str, adt(strata.types.Value, []))), old: option(map(str, adt(strata.types.Value, []))), new: option(map(str, adt(strata.types.Value, []))), param: map(str, adt(strata.types.Value, [])), now: adt(strata.types.Value, []), principal: adt(strata.types.Value, []), has_role: array(str)).
derive $ExprEnv :: [eq, cmp].
type $ExprCheckEnv :: ExprCheckEnv(fields: map(str, str), params: array(str), roles: array(str)).
derive $ExprCheckEnv :: [eq, cmp].
type $DefaultsOutcome :: DefaultsOutcome(values: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), evidence: array(adt(strata.types.Check, []))).
derive $DefaultsOutcome :: [eq, cmp].
type $RouteScan :: RouteScan(problems: array(str), routes: array(str)).
derive $RouteScan :: [eq, cmp].
type $JsonNumber :: PosInt(value: u64) | NegInt(value: i64) | Float(value: f64).
derive $JsonNumber :: [eq, cmp].
type $PlainJson :: Null() | Bool(value: bool) | Number(value: adt(strata.types.JsonNumber, [])) | String(value: str) | Array(value: array(adt(strata.types.PlainJson, []))) | Object(value: map(str, adt(strata.types.PlainJson, []))).
derive $PlainJson :: [eq, cmp].
type $PlainError :: Message(text: str).
derive $PlainError :: [eq, cmp].
type $Draft :: Draft(tenant: adt(strata.types.TenantState, []), ctx: adt(strata.types.Context, []), coverage: adt(strata.types.Coverage, []), ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), effects: array(adt(strata.types.Effect, [])), evidence: array(adt(strata.types.Check, [])), next_record: u64).
derive $Draft :: [eq, cmp].
type $Decided :: Decided(draft: adt(strata.types.Draft, []), output: adt(strata.types.Output, [])).
derive $Decided :: [eq, cmp].
type $ScopeProblem :: ScopeProblem(kind: adt(strata.types.ErrorKind, []), message: str).
derive $ScopeProblem :: [eq, cmp].
type $DutyPair :: DutyPair(key: str, message: str).
derive $DutyPair :: [eq, cmp].
type $SchemaStep :: SchemaStep(schema: adt(strata.types.TenantSchema, []), line: str).
derive $SchemaStep :: [eq, cmp].
type $SchemaProblem :: Problem(text: str).
derive $SchemaProblem :: [eq, cmp].
type $MigrationProgress :: MigrationProgress(schema: adt(strata.types.TenantSchema, []), summary: array(str), evidence: array(adt(strata.types.Check, []))).
derive $MigrationProgress :: [eq, cmp].
type $WorkflowSearch :: WorkflowSearch(fired: option(adt(strata.types.WorkflowTransition, [])), refused: array(str)).
derive $WorkflowSearch :: [eq, cmp].
type $WorkflowOutcome :: WorkflowOutcome(draft: adt(strata.types.Draft, []), candidate: adt(strata.types.Record, [])).
derive $WorkflowOutcome :: [eq, cmp].
type $Referrer :: Referrer(object: adt(strata.types.ObjectTypeDef, []), field: adt(strata.types.FieldDef, []), is_list: bool, on_delete: adt(strata.types.OnDelete, [])).
derive $Referrer :: [eq, cmp].
type $EventNumbering :: EventNumbering(events: array(adt(strata.types.DomainEvent, [])), next: u64).
derive $EventNumbering :: [eq, cmp].
type $Mutation :: Create(object: str, fields: map(str, adt(strata.types.PlainJson, []))) | Update(object: str, id: u64, fields: map(str, adt(strata.types.PlainJson, [])), expected_version: option(u64)) | Delete(object: str, id: u64, expected_version: option(u64)).
derive $Mutation :: [eq, cmp].
type $MutationReply :: MutationReply(object: str, id: u64, version: option(u64), revision: u64, event_seq: u64, checks_passed: u64).
derive $MutationReply :: [eq, cmp].
type $AcceptedIntent :: AcceptedIntent(intent: adt(strata.types.Intent, []), transition: adt(strata.types.TransitionResult, []), reply: option(adt(strata.types.MutationReply, []))).
derive $AcceptedIntent :: [eq, cmp].
type $ExecuteFailure :: Domain(value: adt(strata.types.DomainError, [])) | InsufficientState(value: adt(strata.types.StateNeed, [])).
derive $ExecuteFailure :: [eq, cmp].
type $ApiFailure :: Refused(value: adt(strata.types.ApiError, [])) | InsufficientState(value: adt(strata.types.StateNeed, [])).
derive $ApiFailure :: [eq, cmp].
type $RouteSegment :: Literal(value: str) | Param(value: str).
derive $RouteSegment :: [eq, cmp].
type $RouteMatch :: RouteMatch(view: adt(strata.types.ViewDef, []), params: map(str, str)).
derive $RouteMatch :: [eq, cmp].
type $RouteTry :: RouteTry(at: u64, ok: bool, literal: u64, params: map(str, str)).
derive $RouteTry :: [eq, cmp].
type $RoutePick :: RoutePick(literal: u64, found: option(adt(strata.types.RouteMatch, []))).
derive $RoutePick :: [eq, cmp].
type $IncludedTarget :: IncludedTarget(object: adt(strata.types.ObjectTypeId, []), ids: array(adt(strata.types.RecordId, []))).
derive $IncludedTarget :: [eq, cmp].
type $SectionData :: SectionData(single: bool, rows: array(adt(strata.types.Record, [])), included: map(adt(strata.types.FieldId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))), markdown: array(adt(strata.types.FieldId, [])), aggregate: option(adt(strata.types.AggregateResult, []))).
derive $SectionData :: [eq, cmp].
type $ViewProgress :: ViewProgress(done: map(str, option(adt(strata.types.Record, []))), sections: map(str, adt(strata.types.SectionData, [])), revision: adt(strata.types.StateRevision, [])).
derive $ViewProgress :: [eq, cmp].
type $MarkdownSummary :: MarkdownSummary(blocks: adt(strata.types.PlainJson, []), words: u64).
derive $MarkdownSummary :: [eq, cmp].
type $MarkdownFold :: MarkdownFold(blocks: map(str, adt(strata.types.PlainJson, [])), words: u64).
derive $MarkdownFold :: [eq, cmp].
type $TeamId :: TeamId(v: str).
derive $TeamId :: [eq, cmp].
type $InvitationId :: InvitationId(v: str).
derive $InvitationId :: [eq, cmp].
type $CapabilityName :: CapabilityName(v: str).
derive $CapabilityName :: [eq, cmp].
type $ObjectAction :: Read() | Create() | Update() | Delete().
derive $ObjectAction :: [eq, cmp].
type $TenantPermission :: TenantPermission(capability: option(adt(strata.types.CapabilityName, [])), object: option(adt(strata.types.ObjectTypeId, [])), actions: option(array(adt(strata.types.ObjectAction, [])))).
derive $TenantPermission :: [eq, cmp].
type $TenantRole :: TenantRole(id: adt(strata.types.RoleId, []), label: str, permissions: array(adt(strata.types.TenantPermission, []))).
derive $TenantRole :: [eq, cmp].
type $RoleAssignment :: RoleAssignment(role: adt(strata.types.RoleId, []), principal: option(adt(strata.types.PrincipalId, [])), team: option(adt(strata.types.TeamId, []))).
derive $RoleAssignment :: [eq, cmp].
type $TenantTeam :: TenantTeam(id: adt(strata.types.TeamId, []), label: str, members: array(adt(strata.types.PrincipalId, [])), roles: array(adt(strata.types.RoleId, []))).
derive $TenantTeam :: [eq, cmp].
type $TenantInvitation :: TenantInvitation(id: adt(strata.types.InvitationId, []), address: adt(strata.types.EmailAddress, []), roles: array(adt(strata.types.RoleId, [])), redeemed_by: option(adt(strata.types.PrincipalId, []))).
derive $TenantInvitation :: [eq, cmp].
type $Permission :: Capability(value: str) | Object(object: adt(strata.types.ObjectTypeId, []), actions: set(adt(strata.types.ObjectAction, []))).
derive $Permission :: [eq, cmp].
type $Grant :: Capability(value: str) | Object(object: adt(strata.types.ObjectTypeId, []), action: adt(strata.types.ObjectAction, [])).
derive $Grant :: [eq, cmp].
type $TeamDef :: TeamDef(id: adt(strata.types.TeamId, []), label: str, members: set(adt(strata.types.PrincipalId, [])), roles: set(adt(strata.types.RoleId, []))).
derive $TeamDef :: [eq, cmp].
type $SeparationId :: SeparationId(v: str).
derive $SeparationId :: [eq, cmp].
type $SeparationDef :: SeparationDef(id: adt(strata.types.SeparationId, []), left: adt(strata.types.CapabilityName, []), left_duty: str, right: adt(strata.types.CapabilityName, []), right_duty: str).
derive $SeparationDef :: [eq, cmp].
type $ScopedRole :: ScopedRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, []), scope: adt(strata.types.Expr, [])).
derive $ScopedRole :: [eq, cmp].
type $HoldRuleId :: HoldRuleId(v: str).
derive $HoldRuleId :: [eq, cmp].
type $HeldOperationId :: HeldOperationId(v: str).
derive $HeldOperationId :: [eq, cmp].
type $HoldTarget :: Operation(operation: adt(strata.types.TenantOperationId, [])) | Role(role: adt(strata.types.RoleId, [])) | Setting(setting: adt(strata.types.SettingId, [])).
derive $HoldTarget :: [eq, cmp].
type $HoldRule :: HoldRule(id: adt(strata.types.HoldRuleId, []), label: str, target: adt(strata.types.HoldTarget, []), when: option(adt(strata.types.Expr, [])), approver: adt(strata.types.CapabilityName, [])).
derive $HoldRule :: [eq, cmp].
type $HeldChange :: InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), idempotency_key: str) | AssignRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | RevokeRole(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, [])) | AssignTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | RevokeTeamRole(team: adt(strata.types.TeamId, []), role: adt(strata.types.RoleId, [])) | AddTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | RemoveTeamMember(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, [])) | CreateInvitation(invitation: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, []))) | WriteSetting(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), team: option(adt(strata.types.TeamId, [])), value: option(adt(strata.types.Value, [])), expected_revision: u64).
derive $HeldChange :: [eq, cmp].
type $HoldState :: Pending() | Applied() | Rejected().
derive $HoldState :: [eq, cmp].
type $HoldDecision :: Approve() | Reject().
derive $HoldDecision :: [eq, cmp].
type $HeldOperation :: HeldOperation(id: adt(strata.types.HeldOperationId, []), rule: option(adt(strata.types.HoldRuleId, [])), approver: adt(strata.types.CapabilityName, []), change: adt(strata.types.HeldChange, []), requester: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), filed_at: adt(strata.types.Timestamp, []), expires_at: adt(strata.types.Timestamp, []), input_hash: str, revision: u64, state: adt(strata.types.HoldState, []), decided_by: option(adt(strata.types.PrincipalId, [])), decided_at: option(adt(strata.types.Timestamp, [])), reason: option(str), agent: option(adt(strata.types.PrincipalId, []))).
derive $HeldOperation :: [eq, cmp].
type $InvitationDef :: InvitationDef(id: adt(strata.types.InvitationId, []), address: str, roles: set(adt(strata.types.RoleId, [])), created_by: adt(strata.types.PrincipalId, []), redeemed_by: option(adt(strata.types.PrincipalId, [])), expires_at: option(adt(strata.types.Timestamp, [])), revoked_by: option(adt(strata.types.PrincipalId, []))).
derive $InvitationDef :: [eq, cmp].
type $LedgerUnit :: LedgerUnit(v: str).
derive $LedgerUnit :: [eq, cmp].
type $LedgerPoolName :: LedgerPoolName(v: str).
derive $LedgerPoolName :: [eq, cmp].
type $LedgerAccountId :: LedgerAccountId(v: adt(strata.types.Uuid, [])).
derive $LedgerAccountId :: [eq, cmp].
type $LedgerAmount :: LedgerAmount(v: i64).
derive $LedgerAmount :: [eq, cmp].
type $LedgerPeriod :: Hour() | Day() | Week() | Month().
derive $LedgerPeriod :: [eq, cmp].
type $LedgerOwner :: Principal(principal: adt(strata.types.PrincipalId, [])) | Pool(pool: adt(strata.types.LedgerPoolName, [])).
derive $LedgerOwner :: [eq, cmp].
type $LedgerEntry :: LedgerEntry(account: adt(strata.types.LedgerAccountId, []), sequence: u64, amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, caused_by: option(adt(strata.types.PrincipalId, [])), at: adt(strata.types.Timestamp, []), corrects: option(u64), transaction: option(str), previous_hash: option(str), hash: option(str)).
derive $LedgerEntry :: [eq, cmp].
type $LedgerBalance :: LedgerBalance(account: adt(strata.types.LedgerAccountId, []), unit: adt(strata.types.LedgerUnit, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64, scope: option(adt(strata.types.LedgerScope, []))).
derive $LedgerBalance :: [eq, cmp].
type $LedgerLimit :: LedgerLimit(unit: adt(strata.types.LedgerUnit, []), owner: option(adt(strata.types.LedgerOwner, [])), floor: option(adt(strata.types.LedgerAmount, [])), cap: option(adt(strata.types.LedgerAmount, [])), period_cap: option(u64), period: option(adt(strata.types.LedgerPeriod, [])), scope: option(adt(strata.types.LedgerScope, [])), additions_only: option(bool)).
derive $LedgerLimit :: [eq, cmp].
type $LedgerPostingRequest :: LedgerPostingRequest(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, corrects: option(u64), scope: option(adt(strata.types.LedgerScope, []))).
derive $LedgerPostingRequest :: [eq, cmp].
type $LedgerPostingResult :: LedgerPostingResult(entry: adt(strata.types.LedgerEntry, []), balance: adt(strata.types.LedgerBalance, []), replayed: bool).
derive $LedgerPostingResult :: [eq, cmp].
type $LedgerLeg :: LedgerLeg(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.LedgerAmount, []), scope: option(adt(strata.types.LedgerScope, []))).
derive $LedgerLeg :: [eq, cmp].
type $LedgerTransaction :: LedgerTransaction(operation: str, idempotency_key: str, reason: str, on_behalf_of: option(adt(strata.types.PrincipalId, [])), legs: array(adt(strata.types.LedgerLeg, []))).
derive $LedgerTransaction :: [eq, cmp].
type $LedgerJournalCheck :: LedgerJournalCheck(accounts: u64, entries: u64, ok: bool, first_break: option(adt(strata.types.LedgerJournalBreak, []))).
derive $LedgerJournalCheck :: [eq, cmp].
type $LedgerJournalBreak :: LedgerJournalBreak(account: adt(strata.types.LedgerAccountId, []), sequence: u64, code: str).
derive $LedgerJournalBreak :: [eq, cmp].
type $SegmentId :: SegmentId(v: adt(strata.types.Uuid, [])).
derive $SegmentId :: [eq, cmp].
type $SegmentDirection :: Entered() | Exited().
derive $SegmentDirection :: [eq, cmp].
type $SegmentReason :: Change() | PredicateChange() | Refresh() | Erasure().
derive $SegmentReason :: [eq, cmp].
type $SegmentMembershipEvent :: SegmentMembershipEvent(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), direction: adt(strata.types.SegmentDirection, []), reason: adt(strata.types.SegmentReason, []), version: u64, revision: adt(strata.types.StateRevision, []), hop: u64).
derive $SegmentMembershipEvent :: [eq, cmp].
type $SegmentMember :: SegmentMember(person: adt(strata.types.PrincipalId, []), since: adt(strata.types.Timestamp, []), version: u64).
derive $SegmentMember :: [eq, cmp].
type $SegmentTestResult :: SegmentTestResult(member: bool, reads: array(str)).
derive $SegmentTestResult :: [eq, cmp].
type $SettingId :: SettingId(v: str).
derive $SettingId :: [eq, cmp].
type $SettingLevel :: Platform() | Tenant() | Team() | Person().
derive $SettingLevel :: [eq, cmp].
type $SettingSource :: Default() | Platform() | Tenant() | Team() | Person().
derive $SettingSource :: [eq, cmp].
type $SettingType :: SettingType(v: str).
derive $SettingType :: [eq, cmp].
type $SettingDef :: SettingDef(id: adt(strata.types.SettingId, []), label: str, type: adt(strata.types.SettingType, []), default: adt(strata.types.Value, []), levels: set(adt(strata.types.SettingLevel, [])), locked_by: option(adt(strata.types.SettingLevel, [])), area: option(adt(strata.types.ProductId, [])), description: option(str), allowed: option(adt(strata.types.SettingAllowed, []))).
derive $SettingDef :: [eq, cmp].
type $SettingAllowed :: Closed(values: array(adt(strata.types.Value, []))) | Range(min: i64, max: i64) | Reference(object: adt(strata.types.ObjectTypeId, [])).
derive $SettingAllowed :: [eq, cmp].
type $SettingEntry :: SettingEntry(id: adt(strata.types.SettingId, []), label: str, description: option(str), area: option(adt(strata.types.ProductId, [])), type: adt(strata.types.SettingType, []), allowed: option(adt(strata.types.SettingAllowed, [])), value: adt(strata.types.Value, []), source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), locked: bool, writable_levels: array(adt(strata.types.SettingLevel, [])), tenant_revision: u64, person_revision: u64).
derive $SettingEntry :: [eq, cmp].
type $SettingResolution :: SettingResolution(setting: adt(strata.types.SettingId, []), value: adt(strata.types.Value, []), source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), platform_revision: u64, tenant_revision: u64).
derive $SettingResolution :: [eq, cmp].
type $AggregateId :: AggregateId(v: str).
derive $AggregateId :: [eq, cmp].
type $AggregateKind :: Count() | Sum() | Average() | Minimum() | Maximum() | Top().
derive $AggregateKind :: [eq, cmp].
type $AggregateDef :: AggregateDef(id: adt(strata.types.AggregateId, []), kind: adt(strata.types.AggregateKind, []), field: option(adt(strata.types.FieldId, [])), group_by: option(adt(strata.types.FieldId, [])), group_by_second: option(adt(strata.types.FieldId, [])), n: option(u32), descending: bool, scan_bound: u32, bucket: option(adt(strata.types.TimeBucket, [])), maintained: option(adt(strata.types.SummaryDecl, []))).
derive $AggregateDef :: [eq, cmp].
type $AggregateGroup :: AggregateGroup(key: option(adt(strata.types.Value, [])), key_second: option(adt(strata.types.Value, [])), value: option(adt(strata.types.Value, [])), rows: array(adt(strata.types.ValueMap, []))).
derive $AggregateGroup :: [eq, cmp].
type $AggregateResult :: AggregateResult(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), groups: array(adt(strata.types.AggregateGroup, [])), scanned: u32, depends_on: set(adt(strata.types.ObjectTypeId, [])), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), maintained: option(bool)).
derive $AggregateResult :: [eq, cmp].
type $TimeBucketUnit :: Day() | Week() | Month().
derive $TimeBucketUnit :: [eq, cmp].
type $TimeBucket :: TimeBucket(unit: adt(strata.types.TimeBucketUnit, []), offset_minutes: option(i64), week_start: option(u32)).
derive $TimeBucket :: [eq, cmp].
type $SummaryDecl :: SummaryDecl(audience: set(adt(strata.types.RoleId, [])), fan_out: option(u32)).
derive $SummaryDecl :: [eq, cmp].
type $SummaryCount :: SummaryCount(value: adt(strata.types.Value, []), count: i64).
derive $SummaryCount :: [eq, cmp].
type $SummaryGroup :: SummaryGroup(key: array(adt(strata.types.Value, [])), count: i64, valued: i64, sum: str, values: array(adt(strata.types.SummaryCount, []))).
derive $SummaryGroup :: [eq, cmp].
type $SummaryState :: SummaryState(version: adt(strata.types.SchemaVersion, []), ready: bool, groups: map(str, adt(strata.types.SummaryGroup, []))).
derive $SummaryState :: [eq, cmp].
type $SummaryChange :: Groups(value: array(adt(strata.types.SummaryGroup, []))) | Reset(ready: bool) | Drop() | Replace(value: adt(strata.types.SummaryState, [])).
derive $SummaryChange :: [eq, cmp].
type $SummaryDelta :: SummaryDelta(summary: str, version: adt(strata.types.SchemaVersion, []), change: adt(strata.types.SummaryChange, [])).
derive $SummaryDelta :: [eq, cmp].
type $PageCursor :: After(value: adt(strata.types.RecordId, [])) | Offset(value: u32) | At(value: adt(strata.types.IndexPosition, [])).
derive $PageCursor :: [eq, cmp].
type $TenantSuspensionReason :: PaymentOverdue() | TrialEnded() | OwnerRequest() | Abuse() | LegalOrder() | SecurityIncident().
derive $TenantSuspensionReason :: [eq, cmp].
type $MessageCategoryId :: MessageCategoryId(v: str).
derive $MessageCategoryId :: [eq, cmp].
type $MessageCategoryPurpose :: Required() | Transactional() | Promotional().
derive $MessageCategoryPurpose :: [eq, cmp].
type $AllowanceClass :: SignIn() | Transactional() | Bulk().
derive $AllowanceClass :: [eq, cmp].
type $SendChannel :: Mail() | Inbox() | Both().
derive $SendChannel :: [eq, cmp].
type $SendState :: Accepted() | Sending() | Complete().
derive $SendState :: [eq, cmp].
type $NoticeState :: Unread() | Read().
derive $NoticeState :: [eq, cmp].
type $NotificationChannel :: Mail() | Inbox().
derive $NotificationChannel :: [eq, cmp].
type $NotificationMode :: On() | Off() | Digest().
derive $NotificationMode :: [eq, cmp].
type $DigestPeriod :: Daily() | Weekly().
derive $DigestPeriod :: [eq, cmp].
type $EventFieldType :: String() | Number() | Bool() | Timestamp() | PrincipalId() | RecordId().
derive $EventFieldType :: [eq, cmp].
type $SendZone :: Recipient() | Tenant().
derive $SendZone :: [eq, cmp].
type $MailCountBy :: Reference() | Category() | Template().
derive $MailCountBy :: [eq, cmp].
type $SendId :: SendId(v: adt(strata.types.Uuid, [])).
derive $SendId :: [eq, cmp].
type $SendReference :: SendReference(v: str).
derive $SendReference :: [eq, cmp].
type $InboxTopic :: InboxTopic(v: str).
derive $InboxTopic :: [eq, cmp].
type $EventKind :: EventKind(v: str).
derive $EventKind :: [eq, cmp].
type $TimeZone :: TimeZone(v: str).
derive $TimeZone :: [eq, cmp].
type $LocalTime :: LocalTime(v: str).
derive $LocalTime :: [eq, cmp].
type $SendTime :: SendTime(at: option(adt(strata.types.Timestamp, [])), local_time: option(adt(strata.types.LocalTime, [])), zone: option(adt(strata.types.SendZone, []))).
derive $SendTime :: [eq, cmp].
type $SendRecipient :: Principal(principal: adt(strata.types.PrincipalId, [])) | Address(address: adt(strata.types.EmailAddress, [])) | Segment(segment: adt(strata.types.SegmentId, [])).
derive $SendRecipient :: [eq, cmp].
type $SendMessageStep :: SendMessageStep(channel: adt(strata.types.SendChannel, []), template: adt(strata.types.TemplateId, []), recipient: adt(strata.types.SendRecipient, []), category: adt(strata.types.MessageCategoryId, []), allowance_class: option(adt(strata.types.AllowanceClass, [])), topic: option(adt(strata.types.InboxTopic, [])), values: option(adt(strata.types.ValueMap, [])), reference: option(adt(strata.types.SendReference, [])), deliver: option(adt(strata.types.SendTime, [])), idempotency_key: option(str)).
derive $SendMessageStep :: [eq, cmp].
type $SendDigestStep :: SendDigestStep(category: adt(strata.types.MessageCategoryId, []), template: adt(strata.types.TemplateId, []), since: adt(strata.types.Timestamp, []), until: adt(strata.types.Timestamp, []), recipient: option(adt(strata.types.SendRecipient, [])), reference: option(adt(strata.types.SendReference, [])), idempotency_key: option(str)).
derive $SendDigestStep :: [eq, cmp].
type $EmitEventStep :: EmitEventStep(kind: adt(strata.types.EventKind, []), payload: adt(strata.types.ValueMap, []), idempotency_key: option(str)).
derive $EmitEventStep :: [eq, cmp].
type $EventFieldDef :: EventFieldDef(name: str, type: adt(strata.types.EventFieldType, []), personal: option(bool)).
derive $EventFieldDef :: [eq, cmp].
type $MailCount :: MailCount(group: option(str), state: adt(strata.types.MessageState, []), count: u64).
derive $MailCount :: [eq, cmp].
type $SendProgress :: SendProgress(send: adt(strata.types.SendId, []), state: adt(strata.types.SendState, []), batches: u32).
derive $SendProgress :: [eq, cmp].
type $ProductId :: ProductId(v: str).
derive $ProductId :: [eq, cmp].
type $PlatformCompat :: PlatformCompat(min: str, below: option(str)).
derive $PlatformCompat :: [eq, cmp].
type $EntityKind :: Object() | Role() | Capability() | Policy() | Workflow() | Query() | View() | Segment() | Setting() | LedgerUnit() | LedgerPool() | LedgerLimit() | MailTemplate() | NoticeTemplate() | Token() | Trigger() | Automation() | Operation() | UiElement() | HoldRule() | Separation().
derive $EntityKind :: [eq, cmp].
type $EntityRef :: EntityRef(kind: adt(strata.types.EntityKind, []), id: str).
derive $EntityRef :: [eq, cmp].
type $InstalledProduct :: InstalledProduct(product: adt(strata.types.ProductId, []), version: str, platform: option(adt(strata.types.PlatformCompat, [])), owns: array(adt(strata.types.EntityRef, [])), schema_version: option(adt(strata.types.SchemaVersion, []))).
derive $InstalledProduct :: [eq, cmp].
type $UiElement :: Screen(value: adt(strata.types.UiScreen, [])) | Form(value: adt(strata.types.UiForm, [])) | Action(value: adt(strata.types.UiAction, [])) | LiveBinding(value: adt(strata.types.UiLiveBinding, [])) | ErrorMessage(value: adt(strata.types.UiErrorMessage, [])) | Presentation(value: adt(strata.types.UiPresentation, [])).
derive $UiElement :: [eq, cmp].
type $UiScreen :: UiScreen(route: str, view: adt(strata.types.ViewId, []), title: str, kind: adt(strata.types.UiScreenKind, []), auth: adt(strata.types.UiAuth, []), query: array(str)).
derive $UiScreen :: [eq, cmp].
type $UiScreenKind :: List() | Detail() | Editor() | Settings().
derive $UiScreenKind :: [eq, cmp].
type $UiAuth :: Anyone() | Session().
derive $UiAuth :: [eq, cmp].
type $UiForm :: UiForm(screen: str, operation: adt(strata.types.TenantOperationId, []), fields: array(adt(strata.types.UiField, [])), submit_label: str, on_success: adt(strata.types.UiOutcome, []), on_error: adt(strata.types.UiErrorDisplay, []), prefill: option(map(str, str))).
derive $UiForm :: [eq, cmp].
type $UiField :: UiField(name: str, input: str, label: str, control: adt(strata.types.UiControl, []), options: option(array(adt(strata.types.UiOption, []))), trim: option(bool)).
derive $UiField :: [eq, cmp].
type $UiControl :: Text() | Textarea() | Password() | Checkbox() | Select() | Radio() | Date() | Number().
derive $UiControl :: [eq, cmp].
type $UiOption :: UiOption(value: str, label: str).
derive $UiOption :: [eq, cmp].
type $UiOutcome :: UiOutcome(toast: option(str), navigate: option(str)).
derive $UiOutcome :: [eq, cmp].
type $UiErrorDisplay :: Inline() | Toast().
derive $UiErrorDisplay :: [eq, cmp].
type $UiWhenRefused :: Hide() | Disable().
derive $UiWhenRefused :: [eq, cmp].
type $UiAction :: UiAction(screen: str, label: str, operation: adt(strata.types.TenantOperationId, []), form: option(str), row: option(str), arguments: map(str, str), confirm: option(str), on_success: adt(strata.types.UiOutcome, []), on_error: adt(strata.types.UiErrorDisplay, []), when_refused: option(adt(strata.types.UiWhenRefused, []))).
derive $UiAction :: [eq, cmp].
type $UiLiveBinding :: UiLiveBinding(screen: str, event: adt(strata.types.UiLiveEvent, []), kinds: array(str), objects: bool).
derive $UiLiveBinding :: [eq, cmp].
type $UiLiveEvent :: Notice() | SessionEnded().
derive $UiLiveEvent :: [eq, cmp].
type $UiDisplayType :: Text() | RichText() | Datetime() | Date() | Duration() | Count() | Number() | Money() | Percent() | Boolean() | Status() | Choice() | Person() | Reference() | References() | Tags() | Language() | Media() | Url() | Email() | Code().
derive $UiDisplayType :: [eq, cmp].
type $UiFieldDisplay :: UiFieldDisplay(display: adt(strata.types.UiDisplayType, []), props: option(map(str, str))).
derive $UiFieldDisplay :: [eq, cmp].
type $UiPresentation :: UiPresentation(object: adt(strata.types.ObjectTypeId, []), title: option(adt(strata.types.FieldId, [])), fields: map(adt(strata.types.FieldId, []), adt(strata.types.UiFieldDisplay, []))).
derive $UiPresentation :: [eq, cmp].
type $UiErrorMessage :: UiErrorMessage(on: adt(strata.types.UiErrorOn, []), kinds: array(str), text: str, fallback: option(str), field: option(adt(strata.types.UiErrorField, [])), applies_to: array(str)).
derive $UiErrorMessage :: [eq, cmp].
type $UiErrorOn :: Check() | Error().
derive $UiErrorOn :: [eq, cmp].
type $UiErrorField :: Name() | Prefix().
derive $UiErrorField :: [eq, cmp].
type $SegmentKey :: SegmentKey(v: str).
derive $SegmentKey :: [eq, cmp].
type $SegmentDecl :: SegmentDecl(name: str, subject_type: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expression, []), refresh_seconds: option(u32), principal_field: option(adt(strata.types.FieldId, [])), visible_to_members: option(bool)).
derive $SegmentDecl :: [eq, cmp].
type $LedgerUnitDecl :: LedgerUnitDecl(unit: adt(strata.types.LedgerUnit, []), description: str, expiry: option(adt(strata.types.LedgerExpiry, [])), transfer: option(adt(strata.types.LedgerTransferLimits, []))).
derive $LedgerUnitDecl :: [eq, cmp].
type $LedgerTransferLimits :: LedgerTransferLimits(min: option(adt(strata.types.LedgerAmount, [])), max: option(adt(strata.types.LedgerAmount, []))).
derive $LedgerTransferLimits :: [eq, cmp].
type $LedgerPoolDecl :: LedgerPoolDecl(pool: adt(strata.types.LedgerPoolName, []), description: str, parent: option(adt(strata.types.LedgerPoolName, []))).
derive $LedgerPoolDecl :: [eq, cmp].
type $MailTemplateDecl :: MailTemplateDecl(template: adt(strata.types.TemplateId, []), subject: str, body: adt(strata.types.StructuredBlocks, [])).
derive $MailTemplateDecl :: [eq, cmp].
type $NoticeTemplateDecl :: NoticeTemplateDecl(template: adt(strata.types.TemplateId, []), title: str, body: adt(strata.types.StructuredBlocks, [])).
derive $NoticeTemplateDecl :: [eq, cmp].
type $TokenDecl :: TokenDecl(name: str, expression: adt(strata.types.Expression, []), fallback: str).
derive $TokenDecl :: [eq, cmp].
type $CapabilityDef :: CapabilityDef(id: adt(strata.types.CapabilityName, []), name: str, description: str).
derive $CapabilityDef :: [eq, cmp].
type $BundleSections :: BundleSections(objects: option(map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, []))), roles: option(map(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, []))), role_permissions: option(map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, [])))), capabilities: option(array(adt(strata.types.CapabilityDef, []))), policies: option(map(adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, []))), queries: option(map(adt(strata.types.QueryId, []), adt(strata.types.QueryDef, []))), views: option(map(adt(strata.types.ViewId, []), adt(strata.types.ViewDef, []))), workflows: option(map(adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, []))), segments: option(map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))), settings: option(array(adt(strata.types.SettingDef, []))), ledger_units: option(array(adt(strata.types.LedgerUnitDecl, []))), ledger_pools: option(array(adt(strata.types.LedgerPoolDecl, []))), ledger_limits: option(array(adt(strata.types.LedgerLimit, []))), mail_templates: option(array(adt(strata.types.MailTemplateDecl, []))), notice_templates: option(array(adt(strata.types.NoticeTemplateDecl, []))), tokens: option(array(adt(strata.types.TokenDecl, []))), triggers: option(array(adt(strata.types.TriggerDef, []))), automations: option(array(adt(strata.types.AutomationDef, []))), operations: option(array(adt(strata.types.TenantOperationDef, []))), holds: option(array(adt(strata.types.HoldRule, []))), event_kinds: option(array(adt(strata.types.EventKindDecl, []))), ui: option(map(str, adt(strata.types.UiElement, []))), separations: option(array(adt(strata.types.SeparationDef, [])))).
derive $BundleSections :: [eq, cmp].
type $PersonalKind :: Name() | EmailAddress() | PhoneNumber() | PostalAddress() | Identifier() | DateOfBirth() | Location() | Financial() | SpecialCategory() | FreeText() | File() | Other().
derive $PersonalKind :: [eq, cmp].
type $DataSubject :: Creator() | Field(field: adt(strata.types.FieldId, [])).
derive $DataSubject :: [eq, cmp].
type $PersonalDeclaration :: PersonalDeclaration(kind: adt(strata.types.PersonalKind, []), subject: adt(strata.types.DataSubject, []), searchable: bool).
derive $PersonalDeclaration :: [eq, cmp].
type $RetentionStart :: Created() | LastChanged() | Field(field: adt(strata.types.FieldId, [])).
derive $RetentionStart :: [eq, cmp].
type $RetentionRule :: RetentionRule(days: u32, from: adt(strata.types.RetentionStart, [])).
derive $RetentionRule :: [eq, cmp].
type $RenditionDef :: RenditionDef(name: str, width: u32, height: u32, format: str).
derive $RenditionDef :: [eq, cmp].
type $LanguageTag :: LanguageTag(v: str).
derive $LanguageTag :: [eq, cmp].
type $PublicationDef :: PublicationDef(state_field: adt(strata.types.FieldId, []), draft: str, published: str, withdrawn: str, in_review: option(str), approved: option(str), time_field: option(adt(strata.types.FieldId, [])), review_workflow: option(adt(strata.types.WorkflowId, [])), review_run_field: option(adt(strata.types.FieldId, []))).
derive $PublicationDef :: [eq, cmp].
type $TenantCatalogue :: TenantCatalogue(products: option(map(adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, []))), capabilities: option(map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, []))), segments: option(map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))), settings: option(map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, []))), ledger_units: option(map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, []))), ledger_pools: option(map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, []))), ledger_limits: option(array(adt(strata.types.LedgerLimit, []))), mail_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, []))), notice_templates: option(map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, []))), tokens: option(map(str, adt(strata.types.TokenDecl, [])))).
derive $TenantCatalogue :: [eq, cmp].
type $TenantConfigChange :: DefineCapability(value: adt(strata.types.CapabilityDef, [])) | RemoveCapability(value: adt(strata.types.CapabilityName, [])) | DefineSegment(key: adt(strata.types.SegmentKey, []), segment: adt(strata.types.SegmentDecl, [])) | RemoveSegment(value: adt(strata.types.SegmentKey, [])) | DefineSetting(value: adt(strata.types.SettingDef, [])) | RemoveSetting(value: adt(strata.types.SettingId, [])) | DeclareLedgerUnit(value: adt(strata.types.LedgerUnitDecl, [])) | DeclareLedgerPool(value: adt(strata.types.LedgerPoolDecl, [])) | SetLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLedgerLimit(value: adt(strata.types.LedgerLimit, [])) | DefineMailTemplate(value: adt(strata.types.MailTemplateDecl, [])) | RemoveMailTemplate(value: adt(strata.types.TemplateId, [])) | DefineNoticeTemplate(value: adt(strata.types.NoticeTemplateDecl, [])) | RemoveNoticeTemplate(value: adt(strata.types.TemplateId, [])) | DefineToken(value: adt(strata.types.TokenDecl, [])) | RemoveToken(value: str).
derive $TenantConfigChange :: [eq, cmp].
type $ProductChange :: Install(product: adt(strata.types.ProductId, []), version: str, platform: adt(strata.types.PlatformCompat, []), schema: array(adt(strata.types.SchemaChange, [])), config: array(adt(strata.types.TenantConfigChange, []))) | Upgrade(product: adt(strata.types.ProductId, []), from: str, to: str, platform: adt(strata.types.PlatformCompat, []), schema: array(adt(strata.types.SchemaChange, [])), config: array(adt(strata.types.TenantConfigChange, [])), removes: array(adt(strata.types.EntityRef, []))) | Remove(product: adt(strata.types.ProductId, []), delete_records: bool).
derive $ProductChange :: [eq, cmp].
type $ConfigBound :: PlatformFixed() | Tightenable().
derive $ConfigBound :: [eq, cmp].
type $RegistrationMode :: Open() | Closed().
derive $RegistrationMode :: [eq, cmp].
type $PasswordPolicy :: PasswordPolicy(min_length: option(u32), breached_list: option(bool)).
derive $PasswordPolicy :: [eq, cmp].
type $RealmSettings :: RealmSettings(lockout_failures: option(u32), lockout_seconds: option(u32), source_failures: option(u32), source_window_seconds: option(u32), realm_slowdown_failures: option(u32), session_idle_seconds: option(u32), session_absolute_seconds: option(u32), allowed_second_factors: option(array(adt(strata.types.CredentialKind, []))), second_factor_prompts_per_hour: option(u32), links_per_address_per_hour: option(u32), recovery_delay_seconds: option(u32), network_context_recheck: option(bool), password: option(adt(strata.types.PasswordPolicy, [])), registration: option(adt(strata.types.RegistrationMode, []))).
derive $RealmSettings :: [eq, cmp].
type $FileLimits :: FileLimits(max_bytes: option(u64), max_decompressed_bytes: option(u64), address_max_seconds: option(u32)).
derive $FileLimits :: [eq, cmp].
type $TenantSettings :: TenantSettings(audit_retention_days: option(u32), outbound_allow_list: option(array(adt(strata.types.Domain, []))), webhook_max_body_bytes: option(u64), files: option(adt(strata.types.FileLimits, [])), default_language: option(adt(strata.types.LanguageTag, [])), fallback_languages: option(array(adt(strata.types.LanguageTag, []))), forbid_platform_access: option(bool), breach_notice_hours: option(u32), retention_default_days: option(u32)).
derive $TenantSettings :: [eq, cmp].
type $TenantOperationId :: TenantOperationId(v: str).
derive $TenantOperationId :: [eq, cmp].
type $TenantOperationInput :: TenantOperationInput(name: str, ty: adt(strata.types.FieldType, []), required: bool, label: option(str)).
derive $TenantOperationInput :: [eq, cmp].
type $TenantOperationInvokers :: TenantOperationInvokers(signed_in: bool, roles: set(adt(strata.types.RoleId, []))).
derive $TenantOperationInvokers :: [eq, cmp].
type $TenantOperationSubject :: TenantOperationSubject(object: adt(strata.types.ObjectTypeId, []), input: str, self_action: option(adt(strata.types.FieldId, []))).
derive $TenantOperationSubject :: [eq, cmp].
type $TenantOperationCondition :: TenantOperationCondition(id: str, expr: adt(strata.types.Expr, []), error: str, message: str).
derive $TenantOperationCondition :: [eq, cmp].
type $TenantOperationLeg :: TenantOperationLeg(owner: adt(strata.types.TenantOperationPostingOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.Expr, [])), amount: adt(strata.types.Expr, [])).
derive $TenantOperationLeg :: [eq, cmp].
type $TenantOperationPostingOwner :: Invoker() | Pool(pool: adt(strata.types.LedgerPoolName, [])) | Principal(principal: adt(strata.types.Expr, [])).
derive $TenantOperationPostingOwner :: [eq, cmp].
type $TenantOperationStep :: CreateRecord(id: str, object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | UpdateRecord(id: str, object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | DeleteRecord(id: str, object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, [])) | PostLedger(id: str, owner: adt(strata.types.TenantOperationPostingOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.Expr, [])), amount: adt(strata.types.Expr, []), reason: str, reference: option(adt(strata.types.Expr, []))) | ReverseLedger(id: str, posting: str, reference: adt(strata.types.Expr, []), reason: str) | PostLedgerTransaction(id: str, legs: array(adt(strata.types.TenantOperationLeg, [])), reason: str, reference: option(adt(strata.types.Expr, []))) | ReverseLedgerTransaction(id: str, transaction: str, reference: adt(strata.types.Expr, []), reason: str) | FindRecord(id: str, object: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expr, []), error: str) | Branch(id: str, test: adt(strata.types.BranchTest, []), matched: array(adt(strata.types.TenantOperationStep, [])), unmatched: array(adt(strata.types.TenantOperationStep, []))) | WriteSetting(id: str, setting: adt(strata.types.SettingId, []), level: adt(strata.types.OperationSettingLevel, []), value: adt(strata.types.Expr, [])).
derive $TenantOperationStep :: [eq, cmp].
type $BranchTest :: Found(binding: str) | Condition(expr: adt(strata.types.Expr, [])).
derive $BranchTest :: [eq, cmp].
type $OperationSettingLevel :: Person() | Tenant().
derive $OperationSettingLevel :: [eq, cmp].
type $TenantOperationDef :: TenantOperationDef(id: adt(strata.types.TenantOperationId, []), label: str, inputs: array(adt(strata.types.TenantOperationInput, [])), invokers: adt(strata.types.TenantOperationInvokers, []), subject: option(adt(strata.types.TenantOperationSubject, [])), conditions: array(adt(strata.types.TenantOperationCondition, [])), steps: array(adt(strata.types.TenantOperationStep, [])), agent_policy: option(adt(strata.types.AgentPolicy, []))).
derive $TenantOperationDef :: [eq, cmp].
type $TenantOperationInvocation :: TenantOperationInvocation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Value, [])), dry_run: option(bool)).
derive $TenantOperationInvocation :: [eq, cmp].
type $TenantOperationResult :: TenantOperationResult(operation: adt(strata.types.TenantOperationId, []), replayed: bool, created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, [])), entries: array(adt(strata.types.LedgerEntry, [])), revision: adt(strata.types.StateRevision, [])).
derive $TenantOperationResult :: [eq, cmp].
type $UniqueDef :: UniqueDef(id: adt(strata.types.ConstraintId, []), fields: array(adt(strata.types.FieldId, [])), message: str).
derive $UniqueDef :: [eq, cmp].
type $LedgerScope :: LedgerScope(v: str).
derive $LedgerScope :: [eq, cmp].
type $LedgerExpiry :: LedgerExpiry(period: adt(strata.types.LedgerPeriod, []), periods: u32).
derive $LedgerExpiry :: [eq, cmp].
type $LedgerBucket :: LedgerBucket(period_start: adt(strata.types.Timestamp, []), remaining: u64).
derive $LedgerBucket :: [eq, cmp].
type $LedgerOrder :: GreatestFirst() | LeastFirst().
derive $LedgerOrder :: [eq, cmp].
type $LedgerAccountRank :: LedgerAccountRank(owner: adt(strata.types.LedgerOwner, []), scope: adt(strata.types.LedgerScope, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64).
derive $LedgerAccountRank :: [eq, cmp].
type $LedgerDefinitions :: LedgerDefinitions(units: array(adt(strata.types.LedgerUnit, [])), pools: array(adt(strata.types.LedgerPoolName, [])), limits: array(adt(strata.types.LedgerLimit, []))).
derive $LedgerDefinitions :: [eq, cmp].
type $LedgerDefinitionRef :: Unit(unit: adt(strata.types.LedgerUnit, [])) | Pool(pool: adt(strata.types.LedgerPoolName, [])) | Limit(unit: adt(strata.types.LedgerUnit, []), owner: option(adt(strata.types.LedgerOwner, [])), scope: option(adt(strata.types.LedgerScope, []))).
derive $LedgerDefinitionRef :: [eq, cmp].
type $SegmentSummary :: SegmentSummary(segment: adt(strata.types.SegmentId, []), name: str, since: adt(strata.types.Timestamp, [])).
derive $SegmentSummary :: [eq, cmp].
type $SegmentCount :: SegmentCount(segment: adt(strata.types.SegmentId, []), count: u64, examined: u32).
derive $SegmentCount :: [eq, cmp].
type $SegmentPreview :: SegmentPreview(matched: u32, examined: u32).
derive $SegmentPreview :: [eq, cmp].
type $TriggerId :: TriggerId(v: str).
derive $TriggerId :: [eq, cmp].
type $StepName :: StepName(v: str).
derive $StepName :: [eq, cmp].
type $TriggerEvent :: RecordCreated(object: adt(strata.types.ObjectTypeId, [])) | RecordUpdated(object: adt(strata.types.ObjectTypeId, []), transition: option(str)) | RecordDeleted(object: adt(strata.types.ObjectTypeId, [])) | SegmentEntered(segment: adt(strata.types.SegmentId, [])) | SegmentExited(segment: adt(strata.types.SegmentId, [])) | LedgerPosted(unit: adt(strata.types.LedgerUnit, [])) | SettingChanged(setting: adt(strata.types.SettingId, [])) | ScheduleDue(schedule: adt(strata.types.ScheduleId, [])) | InboundWebhook(endpoint: str) | DeclaredEvent(kind: adt(strata.types.EventKind, [])).
derive $TriggerEvent :: [eq, cmp].
type $TriggerDef :: TriggerDef(id: adt(strata.types.TriggerId, []), on: adt(strata.types.TriggerEvent, []), condition: option(adt(strata.types.Expr, [])), automation: adt(strata.types.WorkflowId, []), paused: option(bool), defined_by: option(adt(strata.types.PrincipalId, [])), defined_at: option(adt(strata.types.Timestamp, []))).
derive $TriggerDef :: [eq, cmp].
type $RunAs :: RunAs(roles: set(adt(strata.types.RoleId, []))).
derive $RunAs :: [eq, cmp].
type $StepRetry :: StepRetry(attempts: u32, first_delay: option(adt(strata.types.DurationMs, [])), max_delay: option(adt(strata.types.DurationMs, []))).
derive $StepRetry :: [eq, cmp].
type $AutomationStep :: CreateRecord(object: adt(strata.types.ObjectTypeId, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | UpdateRecord(object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, []), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Expr, []))) | DeleteRecord(object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.Expr, [])) | PostLedger(owner: adt(strata.types.Expr, []), unit: adt(strata.types.LedgerUnit, []), amount: adt(strata.types.Expr, []), reason: str) | SendMail(template: adt(strata.types.TemplateId, []), to: option(adt(strata.types.Expr, [])), address: option(adt(strata.types.Expr, [])), segment: option(adt(strata.types.SegmentId, [])), category: option(str)) | CreateNotice(template: adt(strata.types.TemplateId, []), to: option(adt(strata.types.Expr, [])), segment: option(adt(strata.types.SegmentId, [])), record: option(adt(strata.types.Expr, []))) | SendDigest(category: adt(strata.types.MessageCategoryId, []), template: adt(strata.types.TemplateId, []), since: adt(strata.types.Timestamp, []), until: adt(strata.types.Timestamp, []), recipient: option(adt(strata.types.SendRecipient, [])), reference: option(adt(strata.types.SendReference, [])), idempotency_key: option(str)) | CallWebhook(subscription: adt(strata.types.Identifier, []), body: map(str, adt(strata.types.Expr, []))) | WaitFor(duration: adt(strata.types.DurationMs, [])) | WaitUntil(at: adt(strata.types.Expr, [])) | Branch(condition: adt(strata.types.Expr, []), object: option(adt(strata.types.ObjectTypeId, [])), record: option(adt(strata.types.Expr, [])), then: adt(strata.types.StepName, []), else: adt(strata.types.StepName, [])) | FanOut(segment: adt(strata.types.SegmentId, []), batch: u32, each: adt(strata.types.StepName, [])) | RequestApproval(policy: adt(strata.types.PolicyId, []), timeout: adt(strata.types.DurationMs, []), approved: adt(strata.types.StepName, []), refused: adt(strata.types.StepName, [])) | End() | InvokeOperation(operation: adt(strata.types.TenantOperationId, []), inputs: map(str, adt(strata.types.Expr, []))).
derive $AutomationStep :: [eq, cmp].
type $AutomationStepResult :: CreateRecord(record: adt(strata.types.RecordId, []), version: u64) | UpdateRecord(version: u64) | DeleteRecord() | PostLedger(entry_sequence: u64, balance: adt(strata.types.LedgerAmount, [])) | SendMail(message: adt(strata.types.Identifier, [])) | CreateNotice(item: adt(strata.types.Identifier, [])) | SendDigest(messages: u32) | CallWebhook(delivery: adt(strata.types.Identifier, []), status: u32) | WaitFor() | WaitUntil() | Branch(taken: adt(strata.types.StepName, [])) | FanOut(members: u64, batches: u32) | RequestApproval(approved: bool, by: option(adt(strata.types.PrincipalId, []))) | End() | InvokeOperation(created: array(adt(strata.types.RecordId, [])), changed: array(adt(strata.types.RecordId, [])), deleted: array(adt(strata.types.RecordId, []))).
derive $AutomationStepResult :: [eq, cmp].
type $AutomationStepDef :: AutomationStepDef(action: adt(strata.types.AutomationStep, []), next: option(adt(strata.types.StepName, [])), retry: option(adt(strata.types.StepRetry, [])), timeout: option(adt(strata.types.DurationMs, [])), compensate: option(adt(strata.types.StepName, []))).
derive $AutomationStepDef :: [eq, cmp].
type $AutomationDef :: AutomationDef(id: adt(strata.types.WorkflowId, []), label: str, run_as: adt(strata.types.RunAs, []), run_key: option(adt(strata.types.Expr, [])), start: adt(strata.types.StepName, []), steps: map(adt(strata.types.StepName, []), adt(strata.types.AutomationStepDef, [])), defined_by: option(adt(strata.types.PrincipalId, [])), defined_at: option(adt(strata.types.Timestamp, [])), suspended_for: option(adt(strata.types.RoleId, [])), state: option(adt(strata.types.AutomationState, []))).
derive $AutomationDef :: [eq, cmp].
type $AutomationState :: Draft() | Active() | Suspended().
derive $AutomationState :: [eq, cmp].
type $StepRunState :: Due() | Leased() | Waiting() | Completed() | Failed() | Compensated() | Cancelled().
derive $StepRunState :: [eq, cmp].
type $AutomationExceptionKind :: Declined() | Held() | Parked() | DeadLettered().
derive $AutomationExceptionKind :: [eq, cmp].
type $AutomationExceptionReason :: HopLimit() | JobQuota() | RunAsSuspended() | AutomationInactive() | AutomationRemoved() | RunKeyRepeated() | ConditionFailed() | EventParked() | AttemptsExhausted() | DefinitionChanged().
derive $AutomationExceptionReason :: [eq, cmp].
type $ExceptionAction :: Release() | Drop().
derive $ExceptionAction :: [eq, cmp].
type $AutomationRunSummary :: AutomationRunSummary(run: adt(strata.types.RunId, []), automation: adt(strata.types.WorkflowId, []), trigger: option(adt(strata.types.TriggerId, [])), state: adt(strata.types.RunState, []), step: option(adt(strata.types.StepName, [])), hop: u64, caused_by: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), error: option(str), started_by: option(adt(strata.types.PrincipalId, []))).
derive $AutomationRunSummary :: [eq, cmp].
type $AutomationStepSummary :: AutomationStepSummary(sequence: u64, step: adt(strata.types.StepName, []), member: option(adt(strata.types.PrincipalId, [])), state: adt(strata.types.StepRunState, []), attempts: u32, result: option(adt(strata.types.AutomationStepResult, [])), errors: array(str), started_at: adt(strata.types.Timestamp, []), ended_at: option(adt(strata.types.Timestamp, [])), approval: option(adt(strata.types.AutomationApproval, []))).
derive $AutomationStepSummary :: [eq, cmp].
type $AutomationExceptionSummary :: AutomationExceptionSummary(exception: adt(strata.types.Identifier, []), kind: adt(strata.types.AutomationExceptionKind, []), reason: adt(strata.types.AutomationExceptionReason, []), trigger: option(adt(strata.types.TriggerId, [])), automation: option(adt(strata.types.WorkflowId, [])), run: option(adt(strata.types.RunId, [])), step: option(adt(strata.types.StepName, [])), event_seq: option(u64), hop: option(u64), at: adt(strata.types.Timestamp, []), detail: str, settled: bool).
derive $AutomationExceptionSummary :: [eq, cmp].
type $ArithOp :: Add() | Sub() | Mul().
derive $ArithOp :: [eq, cmp].
type $DurationUnit :: Days() | Hours() | Minutes().
derive $DurationUnit :: [eq, cmp].
type $OperationScan :: OperationScan(problems: array(str), params: array(str)).
derive $OperationScan :: [eq, cmp].
type $AggregateRequest :: AggregateRequest(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), params: map(str, adt(strata.types.Value, [])), filter: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))).
derive $AggregateRequest :: [eq, cmp].
type $ErasedRecord :: ErasedRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), fields: array(adt(strata.types.FieldId, []))).
derive $ErasedRecord :: [eq, cmp].
type $AutomationStart :: AutomationStart(trigger: adt(strata.types.TriggerId, []), automation: adt(strata.types.WorkflowId, []), event_seq: u64, hop: u32, caused_by: adt(strata.types.PrincipalId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), definition_version: adt(strata.types.SchemaVersion, []), run_key: option(str), params: map(str, adt(strata.types.Value, []))).
derive $AutomationStart :: [eq, cmp].
type $AutomationDecline :: AutomationDecline(trigger: adt(strata.types.TriggerId, []), automation: adt(strata.types.WorkflowId, []), event_seq: u64, hop: u32, reason: adt(strata.types.AutomationExceptionReason, []), detail: str).
derive $AutomationDecline :: [eq, cmp].
type $SettingOverride :: SettingOverride(setting: adt(strata.types.SettingId, []), level: adt(strata.types.SettingLevel, []), subject: str, value: adt(strata.types.Value, []), revision: u64, set_by: adt(strata.types.PrincipalId, []), set_at: adt(strata.types.Timestamp, [])).
derive $SettingOverride :: [eq, cmp].
type $SettingValues :: SettingValues(overrides: map(str, adt(strata.types.SettingOverride, [])), revisions: map(adt(strata.types.SettingId, []), u64)).
derive $SettingValues :: [eq, cmp].
type $LedgerPeriodTotal :: LedgerPeriodTotal(period: adt(strata.types.LedgerPeriod, []), start: adt(strata.types.Timestamp, []), credits: u64).
derive $LedgerPeriodTotal :: [eq, cmp].
type $LedgerAccount :: LedgerAccount(account: adt(strata.types.LedgerAccountId, []), owner: option(adt(strata.types.LedgerOwner, [])), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), balance: adt(strata.types.LedgerAmount, []), last_sequence: u64, opened_at: adt(strata.types.Timestamp, []), periods: array(adt(strata.types.LedgerPeriodTotal, [])), buckets: option(array(adt(strata.types.LedgerBucket, []))), head_hash: option(str)).
derive $LedgerAccount :: [eq, cmp].
type $LedgerState :: LedgerState(accounts: map(str, adt(strata.types.LedgerAccount, [])), entries: map(str, array(adt(strata.types.LedgerEntry, []))), limits: option(array(adt(strata.types.LedgerLimit, [])))).
derive $LedgerState :: [eq, cmp].
type $LedgerLimitWalk :: LedgerLimitWalk(evidence: array(adt(strata.types.Check, [])), held: option(array(adt(strata.types.LedgerLimit, [])))).
derive $LedgerLimitWalk :: [eq, cmp].
type $LedgerDeclarations :: LedgerDeclarations(units: map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])), pools: map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])), limits: array(adt(strata.types.LedgerLimit, []))).
derive $LedgerDeclarations :: [eq, cmp].
type $LedgerNeed :: Account(account: adt(strata.types.LedgerAccountId, [])) | EntryByKey(account: adt(strata.types.LedgerAccountId, []), key: str) | Entries(account: adt(strata.types.LedgerAccountId, []), after: option(u64), limit: u32) | Ranked(unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, []), order: adt(strata.types.LedgerOrder, []), offset: u32, limit: u32) | UnitUsed(unit: adt(strata.types.LedgerUnit, [])) | PoolUsed(pool: adt(strata.types.LedgerPoolName, [])) | Limit(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, [])) | Limits() | Expiring(unit: adt(strata.types.LedgerUnit, []), cutoff: i64, limit: u32).
derive $LedgerNeed :: [eq, cmp].
type $LedgerDelta :: PutAccount(value: adt(strata.types.LedgerAccount, [])) | AppendEntry(value: adt(strata.types.LedgerEntry, [])) | PutLimit(value: adt(strata.types.LedgerLimit, [])) | RemoveLimit(owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: adt(strata.types.LedgerScope, [])).
derive $LedgerDelta :: [eq, cmp].
type $IndexBound :: IndexBound(value: adt(strata.types.Value, []), inclusive: bool).
derive $IndexBound :: [eq, cmp].
type $IndexPosition :: IndexPosition(value: adt(strata.types.Value, []), id: adt(strata.types.RecordId, [])).
derive $IndexPosition :: [eq, cmp].
type $ReferrerHit :: ReferrerHit(referrer: adt(strata.types.Referrer, []), record: adt(strata.types.Record, [])).
derive $ReferrerHit :: [eq, cmp].
type $DeleteScan :: DeleteScan(draft: adt(strata.types.Draft, []), hits: array(adt(strata.types.ReferrerHit, []))).
derive $DeleteScan :: [eq, cmp].
type $SearchFound :: SearchFound(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), status: option(str), matched: array(adt(strata.types.FieldId, [])), fields: adt(strata.types.ValueMap, [])).
derive $SearchFound :: [eq, cmp].
type $SearchPage :: SearchPage(hits: array(adt(strata.types.SearchFound, [])), next: option(str), examined: u32, revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, [])).
derive $SearchPage :: [eq, cmp].
type $ScheduleSummary :: ScheduleSummary(schedule: adt(strata.types.ScheduleId, []), rule: adt(strata.types.Recurrence, []), paused: bool, next_due: adt(strata.types.Timestamp, [])).
derive $ScheduleSummary :: [eq, cmp].
type $AutomationApproval :: AutomationApproval(policy: adt(strata.types.PolicyId, []), roles: array(adt(strata.types.RoleId, [])), requested_at: adt(strata.types.Timestamp, []), deadline: adt(strata.types.Timestamp, []), started_by: option(adt(strata.types.PrincipalId, [])), decision: option(adt(strata.types.AutomationApprovalDecision, []))).
derive $AutomationApproval :: [eq, cmp].
type $AutomationApprovalDecision :: AutomationApprovalDecision(approved: bool, by: option(adt(strata.types.PrincipalId, [])), comment: option(str), at: adt(strata.types.Timestamp, []), timed_out: bool).
derive $AutomationApprovalDecision :: [eq, cmp].
type $TemplateValueType :: Str() | Int() | Bool() | Time().
derive $TemplateValueType :: [eq, cmp].
type $TemplateInline :: Text(text: str) | Em(children: array(adt(strata.types.TemplateInline, []))) | Strong(children: array(adt(strata.types.TemplateInline, []))) | Code(text: str) | Link(href: str, children: array(adt(strata.types.TemplateInline, []))) | Token(name: str) | Value(name: str, value_type: adt(strata.types.TemplateValueType, [])).
derive $TemplateInline :: [eq, cmp].
type $TemplateBlock :: Heading(level: u8, inlines: array(adt(strata.types.TemplateInline, []))) | Paragraph(inlines: array(adt(strata.types.TemplateInline, []))) | Quote(blocks: array(adt(strata.types.TemplateBlock, []))) | List(ordered: bool, items: array(array(adt(strata.types.TemplateInline, [])))) | Code(lang: str, text: str) | Figure(src: str, alt: str, caption: str) | Rule().
derive $TemplateBlock :: [eq, cmp].
type $RuleReach :: RuleReach(tenant: adt(strata.types.TenantState, []), coverage: adt(strata.types.Coverage, []), subject: adt(strata.types.Subject, [])).
derive $RuleReach :: [eq, cmp].
type $TriggerScopes :: TriggerScopes(record: option(adt(strata.types.Record, [])), old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, []))).
derive $TriggerScopes :: [eq, cmp].
type $LostAuthority :: LostAuthority(automation: adt(strata.types.WorkflowId, []), definer: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), detail: str).
derive $LostAuthority :: [eq, cmp].
type $TriggerSuspension :: TriggerSuspension(after: adt(strata.types.TenantState, []), result: adt(strata.types.TransitionResult, [])).
derive $TriggerSuspension :: [eq, cmp].
type $LeadEffects :: LeadEffects(lead: array(adt(strata.types.Effect, [])), rest: array(adt(strata.types.Effect, [])), open: bool).
derive $LeadEffects :: [eq, cmp].
type $SettingProblem :: SettingProblem(kind: adt(strata.types.ErrorKind, []), message: str).
derive $SettingProblem :: [eq, cmp].
type $SettingFound :: SettingFound(source: adt(strata.types.SettingSource, []), team: option(adt(strata.types.TeamId, [])), value: adt(strata.types.Value, [])).
derive $SettingFound :: [eq, cmp].
type $SettingEffectsAcc :: SettingEffectsAcc(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), revisions: map(adt(strata.types.SettingId, []), u64), types: map(adt(strata.types.SettingId, []), str), emptied: array(adt(strata.types.SettingId, [])), problem: option(str)).
derive $SettingEffectsAcc :: [eq, cmp].
type $SettingEffects :: SettingEffects(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, []))).
derive $SettingEffects :: [eq, cmp].
type $CapabilitySplit :: CapabilitySplit(namespace: str, name: str).
derive $CapabilitySplit :: [eq, cmp].
type $SplitScan :: SplitScan(before: str, after: str, held: str, seen: bool).
derive $SplitScan :: [eq, cmp].
type $LedgerLimitsApplying :: LedgerLimitsApplying(floor: option(adt(strata.types.LedgerAmount, [])), cap: option(adt(strata.types.LedgerAmount, [])), period_cap: option(adt(strata.types.LedgerPeriodCap, []))).
derive $LedgerLimitsApplying :: [eq, cmp].
type $LedgerPeriodCap :: LedgerPeriodCap(cap: u64, period: adt(strata.types.LedgerPeriod, [])).
derive $LedgerPeriodCap :: [eq, cmp].
type $CivilMonth :: CivilMonth(year: i64, month: i64).
derive $CivilMonth :: [eq, cmp].
type $EventKindDecl :: EventKindDecl(kind: adt(strata.types.EventKind, []), fields: array(adt(strata.types.EventFieldDef, [])), readers: array(adt(strata.types.RoleId, []))).
derive $EventKindDecl :: [eq, cmp].
type $EditorFieldRule :: EditorFieldRule(id: str, label: str, type: str, type_name: str, required: bool, unique: bool, default: option(str), default_server_decides: bool, normalise: option(str)).
derive $EditorFieldRule :: [eq, cmp].
type $EditorLimits :: EditorLimits(string_bytes: u64, list_items: u64, unique_bytes: u64, record_bytes: u64).
derive $EditorLimits :: [eq, cmp].
type $EditorConstraint :: EditorConstraint(id: str, rule: str, message: str).
derive $EditorConstraint :: [eq, cmp].
type $EditorTransition :: EditorTransition(name: str, from: str, to: str, guard: option(str), server_decides: bool, sets: array(str)).
derive $EditorTransition :: [eq, cmp].
type $EditorWorkflow :: EditorWorkflow(id: str, field: str, initial: str, state: option(str), transitions: array(adt(strata.types.EditorTransition, []))).
derive $EditorWorkflow :: [eq, cmp].
type $EditorRecordRules :: EditorRecordRules(object: str, fields: array(adt(strata.types.EditorFieldRule, [])), limits: adt(strata.types.EditorLimits, []), constraints: array(adt(strata.types.EditorConstraint, [])), workflows: array(adt(strata.types.EditorWorkflow, []))).
derive $EditorRecordRules :: [eq, cmp].
type $OrgExampleMembership :: OrgExampleMembership(principal: adt(strata.types.PrincipalId, []), team: str).
derive $OrgExampleMembership :: [eq, cmp].
type $OrgExampleGroupGrant :: OrgExampleGroupGrant(principal: adt(strata.types.PrincipalId, []), group: str).
derive $OrgExampleGroupGrant :: [eq, cmp].
type $OrgExampleConflict :: OrgExampleConflict(id: str, roles: array(adt(strata.types.RoleId, []))).
derive $OrgExampleConflict :: [eq, cmp].
type $OrgExample :: OrgExample(roles: map(adt(strata.types.RoleId, []), set(adt(strata.types.RoleId, []))), teams: map(str, set(adt(strata.types.RoleId, []))), memberships: array(adt(strata.types.OrgExampleMembership, [])), groupMappings: map(str, set(adt(strata.types.RoleId, []))), groupGrants: array(adt(strata.types.OrgExampleGroupGrant, [])), members: map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), conflicts: array(adt(strata.types.OrgExampleConflict, []))).
derive $OrgExample :: [eq, cmp].
type $AncestryExampleNode :: AncestryExampleNode(id: adt(strata.types.RecordId, []), parent: option(adt(strata.types.RecordId, []))).
derive $AncestryExampleNode :: [eq, cmp].
type $AncestryExampleManager :: AncestryExampleManager(id: str, root: adt(strata.types.RecordId, [])).
derive $AncestryExampleManager :: [eq, cmp].
type $AncestryExample :: AncestryExample(records: array(adt(strata.types.AncestryExampleNode, [])), managers: array(adt(strata.types.AncestryExampleManager, []))).
derive $AncestryExample :: [eq, cmp].
type $StorageBackend :: Sqlite() | Postgresql().
derive $StorageBackend :: [eq, cmp].
type $CellState :: Open() | Draining() | Closed().
derive $CellState :: [eq, cmp].
type $ExportProfile :: Owner() | Transfer().
derive $ExportProfile :: [eq, cmp].
type $DomainBindingState :: Requested() | AwaitingApproval() | ProofPending() | ProofFailed() | Verified() | CaaBlocked() | Issuing() | IssueBackoff() | Activating() | Active() | Renewing() | Expired() | Removing() | Removed().
derive $DomainBindingState :: [eq, cmp].
type $DomainProofMethod :: Txt() | Cname().
derive $DomainProofMethod :: [eq, cmp].
type $SigninMode :: TenantHost() | PlatformDomain().
derive $SigninMode :: [eq, cmp].
