module strata.types.

type $DecideIntentRequest :: DecideIntentRequest(state: adt(strata.types.State, []), intent: adt(strata.types.Intent, []), context: adt(strata.types.Context, [])).
type $DecideIntentResponse :: DecideIntentResponse(result: adt(strata.types.TransitionResult, [])).
type $DecideIntentError :: TenantMismatch(v: adt(strata.types.DomainError, [])) | TenantExists(v: adt(strata.types.DomainError, [])) | TenantNotFound(v: adt(strata.types.DomainError, [])) | Unauthorized(v: adt(strata.types.DomainError, [])) | UnknownObject(v: adt(strata.types.DomainError, [])) | UnknownField(v: adt(strata.types.DomainError, [])) | UnknownRecord(v: adt(strata.types.DomainError, [])) | UnknownRole(v: adt(strata.types.DomainError, [])) | TypeMismatch(v: adt(strata.types.DomainError, [])) | MissingRequired(v: adt(strata.types.DomainError, [])) | ConstraintViolated(v: adt(strata.types.DomainError, [])) | UniqueViolated(v: adt(strata.types.DomainError, [])) | DanglingReference(v: adt(strata.types.DomainError, [])) | StillReferenced(v: adt(strata.types.DomainError, [])) | WorkflowViolation(v: adt(strata.types.DomainError, [])) | VersionConflict(v: adt(strata.types.DomainError, [])) | SchemaConflict(v: adt(strata.types.DomainError, [])) | InvalidSchema(v: adt(strata.types.DomainError, [])) | MigrationRejected(v: adt(strata.types.DomainError, [])) | InsufficientState(v: adt(strata.types.DomainError, [])) | Evaluation(v: adt(strata.types.DomainError, [])) | InvalidIntent(v: adt(strata.types.DomainError, [])) | Rejected(v: adt(strata.types.DomainError, [])) | Fault().

type $PlanIntentNeedsRequest :: PlanIntentNeedsRequest(schema: option(adt(strata.types.TenantSchema, [])), intent: adt(strata.types.Intent, [])).
type $PlanIntentNeedsResponse :: PlanIntentNeedsResponse(needs: array(adt(strata.types.StateNeed, []))).
type $PlanIntentNeedsError :: Fault().
derive $PlanIntentNeedsError :: [eq, cmp].

type $AnswerReadRequest :: AnswerReadRequest(state: adt(strata.types.State, []), request: adt(strata.types.ReadRequest, []), context: adt(strata.types.Context, [])).
type $AnswerReadResponse :: AnswerReadResponse(result: adt(strata.types.ReadResult, [])).
type $AnswerReadError :: TenantMismatch(v: adt(strata.types.DomainError, [])) | TenantNotFound(v: adt(strata.types.DomainError, [])) | UnknownObject(v: adt(strata.types.DomainError, [])) | InsufficientState(v: adt(strata.types.DomainError, [])) | Evaluation(v: adt(strata.types.DomainError, [])) | InvalidIntent(v: adt(strata.types.DomainError, [])) | Rejected(v: adt(strata.types.DomainError, [])) | Fault().

type $PlanReadNeedsRequest :: PlanReadNeedsRequest(schema: adt(strata.types.TenantSchema, []), request: adt(strata.types.ReadRequest, [])).
type $PlanReadNeedsResponse :: PlanReadNeedsResponse(needs: array(adt(strata.types.StateNeed, []))).
type $PlanReadNeedsError :: .

type $CheckRecordVisibilityRequest :: CheckRecordVisibilityRequest(tenant: adt(strata.types.TenantState, []), principal: adt(strata.types.Principal, []), record: adt(strata.types.Record, []), now: adt(strata.types.Timestamp, [])).
type $CheckRecordVisibilityResponse :: CheckRecordVisibilityResponse(visible: bool).
derive $CheckRecordVisibilityResponse :: [eq, cmp].
type $CheckRecordVisibilityError :: Fault().
derive $CheckRecordVisibilityError :: [eq, cmp].

type $ApplyStateDeltaRequest :: ApplyStateDeltaRequest(tenant: option(adt(strata.types.TenantState, [])), delta: adt(strata.types.StateDelta, [])).
type $ApplyStateDeltaResponse :: ApplyStateDeltaResponse(tenant: adt(strata.types.TenantState, [])).
type $ApplyStateDeltaError :: VersionConflict(v: adt(strata.types.DomainError, [])) | Rejected(v: adt(strata.types.DomainError, [])).

type $PlanSchemaMigrationRequest :: PlanSchemaMigrationRequest(tenant: adt(strata.types.TenantState, []), changes: array(adt(strata.types.SchemaChange, [])), now: adt(strata.types.Timestamp, [])).
type $PlanSchemaMigrationResponse :: PlanSchemaMigrationResponse(plan: adt(strata.types.MigrationPlan, [])).
type $PlanSchemaMigrationError :: InvalidSchema(v: adt(strata.types.DomainError, [])) | Rejected(v: adt(strata.types.DomainError, [])) | Fault().

type $StoreCapabilitiesRequest :: StoreCapabilitiesRequest().
derive $StoreCapabilitiesRequest :: [eq, cmp].
type $StoreCapabilitiesResponse :: StoreCapabilitiesResponse(capabilities: adt(strata.types.AdapterCapabilities, [])).
derive $StoreCapabilitiesResponse :: [eq, cmp].
type $StoreCapabilitiesError :: .

type $StoreHealthRequest :: StoreHealthRequest().
derive $StoreHealthRequest :: [eq, cmp].
type $StoreHealthResponse :: StoreHealthResponse(health: adt(strata.types.AdapterHealth, [])).
derive $StoreHealthResponse :: [eq, cmp].
type $StoreHealthError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $StoreHealthError :: [eq, cmp].

type $ListStorageMigrationsRequest :: ListStorageMigrationsRequest().
derive $ListStorageMigrationsRequest :: [eq, cmp].
type $ListStorageMigrationsResponse :: ListStorageMigrationsResponse(migrations: array(adt(strata.types.StorageMigration, []))).
derive $ListStorageMigrationsResponse :: [eq, cmp].
type $ListStorageMigrationsError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $ListStorageMigrationsError :: [eq, cmp].

type $ListStoreTenantsRequest :: ListStoreTenantsRequest().
derive $ListStoreTenantsRequest :: [eq, cmp].
type $ListStoreTenantsResponse :: ListStoreTenantsResponse(tenants: array(adt(strata.types.TenantSummary, []))).
derive $ListStoreTenantsResponse :: [eq, cmp].
type $ListStoreTenantsError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $ListStoreTenantsError :: [eq, cmp].

type $LoadTenantRequest :: LoadTenantRequest(tenant: adt(strata.types.TenantId, []), needs: array(adt(strata.types.StateNeed, []))).
type $LoadTenantResponse :: LoadTenantResponse(state: adt(strata.types.State, [])).
type $LoadTenantError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $LoadTenantError :: [eq, cmp].

type $LoadCompleteTenantRequest :: LoadCompleteTenantRequest(tenant: adt(strata.types.TenantId, [])).
derive $LoadCompleteTenantRequest :: [eq, cmp].
type $LoadCompleteTenantResponse :: LoadCompleteTenantResponse(state: adt(strata.types.State, [])).
type $LoadCompleteTenantError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $LoadCompleteTenantError :: [eq, cmp].

type $CommitTransitionRequest :: CommitTransitionRequest(commit: adt(strata.types.Commit, [])).
type $CommitTransitionResponse :: CommitTransitionResponse(receipt: adt(strata.types.Receipt, [])).
derive $CommitTransitionResponse :: [eq, cmp].
type $CommitTransitionError :: Conflict(v: adt(strata.types.StoreError, [])) | Invalid(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $CommitTransitionError :: [eq, cmp].

type $ListEventsAfterRequest :: ListEventsAfterRequest(tenant: adt(strata.types.TenantId, []), after: u64, limit: u32).
derive $ListEventsAfterRequest :: [eq, cmp].
type $ListEventsAfterResponse :: ListEventsAfterResponse(events: array(adt(strata.types.DomainEvent, []))).
type $ListEventsAfterError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $ListEventsAfterError :: [eq, cmp].

type $ListOutboxRequest :: ListOutboxRequest(limit: u32).
derive $ListOutboxRequest :: [eq, cmp].
type $ListOutboxResponse :: ListOutboxResponse(entries: array(adt(strata.types.OutboxEntry, []))).
type $ListOutboxError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $ListOutboxError :: [eq, cmp].

type $MarkOutboxPublishedRequest :: MarkOutboxPublishedRequest(position: u64).
derive $MarkOutboxPublishedRequest :: [eq, cmp].
type $MarkOutboxPublishedResponse :: MarkOutboxPublishedResponse().
derive $MarkOutboxPublishedResponse :: [eq, cmp].
type $MarkOutboxPublishedError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $MarkOutboxPublishedError :: [eq, cmp].

type $ListJournalAfterRequest :: ListJournalAfterRequest(tenant: adt(strata.types.TenantId, []), after: u64, limit: u32).
derive $ListJournalAfterRequest :: [eq, cmp].
type $ListJournalAfterResponse :: ListJournalAfterResponse(entries: array(adt(strata.types.JournalEntry, []))).
type $ListJournalAfterError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $ListJournalAfterError :: [eq, cmp].

type $PutSessionRequest :: PutSessionRequest(session: adt(strata.types.SessionRecord, [])).
type $PutSessionResponse :: PutSessionResponse().
derive $PutSessionResponse :: [eq, cmp].
type $PutSessionError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $PutSessionError :: [eq, cmp].

type $FindSessionByTokenRequest :: FindSessionByTokenRequest(token_hash: adt(strata.types.Hash, [])).
derive $FindSessionByTokenRequest :: [eq, cmp].
type $FindSessionByTokenResponse :: FindSessionByTokenResponse(session: option(adt(strata.types.SessionRecord, []))).
type $FindSessionByTokenError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $FindSessionByTokenError :: [eq, cmp].

type $FindSessionByIdRequest :: FindSessionByIdRequest(session_id: adt(strata.types.SessionId, [])).
derive $FindSessionByIdRequest :: [eq, cmp].
type $FindSessionByIdResponse :: FindSessionByIdResponse(session: option(adt(strata.types.SessionRecord, []))).
type $FindSessionByIdError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $FindSessionByIdError :: [eq, cmp].

type $ListLiveSessionsRequest :: ListLiveSessionsRequest(now: adt(strata.types.Timestamp, [])).
derive $ListLiveSessionsRequest :: [eq, cmp].
type $ListLiveSessionsResponse :: ListLiveSessionsResponse(sessions: array(adt(strata.types.SessionRecord, []))).
type $ListLiveSessionsError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $ListLiveSessionsError :: [eq, cmp].

type $PurgeEndedSessionsRequest :: PurgeEndedSessionsRequest(before: adt(strata.types.Timestamp, [])).
derive $PurgeEndedSessionsRequest :: [eq, cmp].
type $PurgeEndedSessionsResponse :: PurgeEndedSessionsResponse(removed: u64).
derive $PurgeEndedSessionsResponse :: [eq, cmp].
type $PurgeEndedSessionsError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $PurgeEndedSessionsError :: [eq, cmp].

type $PutAccountRequest :: PutAccountRequest(account: adt(strata.types.Account, [])).
derive $PutAccountRequest :: [eq, cmp].
type $PutAccountResponse :: PutAccountResponse().
derive $PutAccountResponse :: [eq, cmp].
type $PutAccountError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $PutAccountError :: [eq, cmp].

type $FindAccountRequest :: FindAccountRequest(tenant: adt(strata.types.TenantId, []), login: str).
derive $FindAccountRequest :: [eq, cmp].
type $FindAccountResponse :: FindAccountResponse(account: option(adt(strata.types.Account, []))).
derive $FindAccountResponse :: [eq, cmp].
type $FindAccountError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $FindAccountError :: [eq, cmp].

type $CreateSnapshotRequest :: CreateSnapshotRequest(tenant: adt(strata.types.TenantId, []), label: str, at: adt(strata.types.Timestamp, [])).
derive $CreateSnapshotRequest :: [eq, cmp].
type $CreateSnapshotResponse :: CreateSnapshotResponse(snapshot: adt(strata.types.SnapshotInfo, [])).
derive $CreateSnapshotResponse :: [eq, cmp].
type $CreateSnapshotError :: NotFound(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])).
derive $CreateSnapshotError :: [eq, cmp].

type $ListSnapshotsRequest :: ListSnapshotsRequest(tenant: adt(strata.types.TenantId, [])).
derive $ListSnapshotsRequest :: [eq, cmp].
type $ListSnapshotsResponse :: ListSnapshotsResponse(snapshots: array(adt(strata.types.SnapshotInfo, []))).
derive $ListSnapshotsResponse :: [eq, cmp].
type $ListSnapshotsError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $ListSnapshotsError :: [eq, cmp].

type $LoadSnapshotRequest :: LoadSnapshotRequest(tenant: adt(strata.types.TenantId, []), id: u64).
derive $LoadSnapshotRequest :: [eq, cmp].
type $LoadSnapshotResponse :: LoadSnapshotResponse(tenant: adt(strata.types.TenantState, [])).
type $LoadSnapshotError :: NotFound(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $LoadSnapshotError :: [eq, cmp].

type $RestoreSnapshotRequest :: RestoreSnapshotRequest(tenant: adt(strata.types.TenantId, []), id: u64).
derive $RestoreSnapshotRequest :: [eq, cmp].
type $RestoreSnapshotResponse :: RestoreSnapshotResponse().
derive $RestoreSnapshotResponse :: [eq, cmp].
type $RestoreSnapshotError :: NotFound(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])).
derive $RestoreSnapshotError :: [eq, cmp].

type $ResetStoreRequest :: ResetStoreRequest().
derive $ResetStoreRequest :: [eq, cmp].
type $ResetStoreResponse :: ResetStoreResponse().
derive $ResetStoreResponse :: [eq, cmp].
type $ResetStoreError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $ResetStoreError :: [eq, cmp].

type $ExecuteIntentRequest :: ExecuteIntentRequest(tenant: adt(strata.types.TenantId, []), intent: adt(strata.types.Intent, []), context: adt(strata.types.Context, [])).
type $ExecuteIntentResponse :: ExecuteIntentResponse(transition: adt(strata.types.TransitionResult, []), receipt: adt(strata.types.Receipt, [])).
type $ExecuteIntentError :: Domain(v: adt(strata.types.DomainError, [])) | Store(v: adt(strata.types.StoreError, [])) | InsufficientState(v: adt(strata.types.StateNeed, [])) | Conflict(v: adt(strata.types.StoreError, [])) | Invalid(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])) | Fault().

type $ExecuteReadRequest :: ExecuteReadRequest(tenant: adt(strata.types.TenantId, []), request: adt(strata.types.ReadRequest, []), context: adt(strata.types.Context, [])).
type $ExecuteReadResponse :: ExecuteReadResponse(result: adt(strata.types.ReadResult, [])).
type $ExecuteReadError :: Domain(v: adt(strata.types.DomainError, [])) | Store(v: adt(strata.types.StoreError, [])) | InsufficientState(v: adt(strata.types.StateNeed, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])) | Fault().

type $ProvisionTenantRequest :: ProvisionTenantRequest(name: str, template: adt(strata.types.TemplateId, []), plan: adt(strata.types.PlanId, []), region: option(adt(strata.types.RegionId, [])), owner_address: adt(strata.types.EmailAddress, [])).
derive $ProvisionTenantRequest :: [eq, cmp].
type $ProvisionTenantResponse :: ProvisionTenantResponse(tenant: adt(strata.types.TenantId, []), state: adt(strata.types.TenantLifecycle, [])).
derive $ProvisionTenantResponse :: [eq, cmp].
type $ProvisionTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ProvisionTenantError :: [eq, cmp].

type $GetTenantRequest :: GetTenantRequest(tenant: adt(strata.types.TenantId, [])).
derive $GetTenantRequest :: [eq, cmp].
type $GetTenantResponse :: GetTenantResponse(tenant: adt(strata.types.TenantDirectoryEntry, [])).
derive $GetTenantResponse :: [eq, cmp].
type $GetTenantError :: NotFound(v: adt(strata.types.ApiError, [])) | Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $GetTenantError :: [eq, cmp].

type $ResolveHostRequest :: ResolveHostRequest(host: adt(strata.types.Host, [])).
derive $ResolveHostRequest :: [eq, cmp].
type $ResolveHostResponse :: ResolveHostResponse(tenant: adt(strata.types.TenantId, []), placement: adt(strata.types.PlacementId, [])).
derive $ResolveHostResponse :: [eq, cmp].
type $ResolveHostError :: NotFound(v: adt(strata.types.ApiError, [])).
derive $ResolveHostError :: [eq, cmp].

type $SuspendTenantRequest :: SuspendTenantRequest(tenant: adt(strata.types.TenantId, []), reason: adt(strata.types.TenantSuspensionReason, [])).
derive $SuspendTenantRequest :: [eq, cmp].
type $SuspendTenantResponse :: SuspendTenantResponse(state: adt(strata.types.TenantLifecycle, [])).
derive $SuspendTenantResponse :: [eq, cmp].
type $SuspendTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $SuspendTenantError :: [eq, cmp].

type $ResumeTenantRequest :: ResumeTenantRequest(tenant: adt(strata.types.TenantId, [])).
derive $ResumeTenantRequest :: [eq, cmp].
type $ResumeTenantResponse :: ResumeTenantResponse(state: adt(strata.types.TenantLifecycle, [])).
derive $ResumeTenantResponse :: [eq, cmp].
type $ResumeTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $ResumeTenantError :: [eq, cmp].

type $ExportTenantRequest :: ExportTenantRequest(tenant: adt(strata.types.TenantId, [])).
derive $ExportTenantRequest :: [eq, cmp].
type $ExportTenantResponse :: ExportTenantResponse(archive: adt(strata.types.ArchiveRef, [])).
derive $ExportTenantResponse :: [eq, cmp].
type $ExportTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ExportTenantError :: [eq, cmp].

type $DeleteTenantRequest :: DeleteTenantRequest(tenant: adt(strata.types.TenantId, []), confirm_tenant: adt(strata.types.TenantId, [])).
derive $DeleteTenantRequest :: [eq, cmp].
type $DeleteTenantResponse :: DeleteTenantResponse(certificate: adt(strata.types.DeletionCertificate, [])).
derive $DeleteTenantResponse :: [eq, cmp].
type $DeleteTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DeleteTenantError :: [eq, cmp].

type $CancelTenantDeletionRequest :: CancelTenantDeletionRequest(tenant: adt(strata.types.TenantId, [])).
derive $CancelTenantDeletionRequest :: [eq, cmp].
type $CancelTenantDeletionResponse :: CancelTenantDeletionResponse(state: adt(strata.types.TenantLifecycle, [])).
derive $CancelTenantDeletionResponse :: [eq, cmp].
type $CancelTenantDeletionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $CancelTenantDeletionError :: [eq, cmp].

type $RestoreTenantRequest :: RestoreTenantRequest(tenant: adt(strata.types.TenantId, []), at: adt(strata.types.Timestamp, [])).
derive $RestoreTenantRequest :: [eq, cmp].
type $RestoreTenantResponse :: RestoreTenantResponse(revision: u64, first_lost_change: option(u64), last_lost_change: option(u64)).
derive $RestoreTenantResponse :: [eq, cmp].
type $RestoreTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RestoreTenantError :: [eq, cmp].

type $StartSandboxRequest :: StartSandboxRequest(template: adt(strata.types.TemplateId, []), owner_address: adt(strata.types.EmailAddress, []), verification_code: adt(strata.types.Secret, [])).
type $StartSandboxResponse :: StartSandboxResponse(tenant: adt(strata.types.TenantId, [])).
derive $StartSandboxResponse :: [eq, cmp].
type $StartSandboxError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $StartSandboxError :: [eq, cmp].

type $KeepSandboxRequest :: KeepSandboxRequest(tenant: adt(strata.types.TenantId, [])).
derive $KeepSandboxRequest :: [eq, cmp].
type $KeepSandboxResponse :: KeepSandboxResponse(kind: adt(strata.types.TenantKind, [])).
derive $KeepSandboxResponse :: [eq, cmp].
type $KeepSandboxError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $KeepSandboxError :: [eq, cmp].

type $BindDomainRequest :: BindDomainRequest(tenant: adt(strata.types.TenantId, []), host: adt(strata.types.Host, [])).
derive $BindDomainRequest :: [eq, cmp].
type $BindDomainResponse :: BindDomainResponse(binding: adt(strata.types.DomainBinding, [])).
derive $BindDomainResponse :: [eq, cmp].
type $BindDomainError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $BindDomainError :: [eq, cmp].

type $RemoveDomainBindingRequest :: RemoveDomainBindingRequest(tenant: adt(strata.types.TenantId, []), host: adt(strata.types.Host, [])).
derive $RemoveDomainBindingRequest :: [eq, cmp].
type $RemoveDomainBindingResponse :: RemoveDomainBindingResponse().
derive $RemoveDomainBindingResponse :: [eq, cmp].
type $RemoveDomainBindingError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveDomainBindingError :: [eq, cmp].

type $ChangePlanRequest :: ChangePlanRequest(tenant: adt(strata.types.TenantId, []), plan: adt(strata.types.PlanId, [])).
derive $ChangePlanRequest :: [eq, cmp].
type $ChangePlanResponse :: ChangePlanResponse(plan: adt(strata.types.PlanId, [])).
derive $ChangePlanResponse :: [eq, cmp].
type $ChangePlanError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | BillingStanding(v: adt(strata.types.ApiError, [])) | ContractRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ChangePlanError :: [eq, cmp].

type $FindDueTenantsRequest :: FindDueTenantsRequest(now: adt(strata.types.Timestamp, []), limit: u32).
derive $FindDueTenantsRequest :: [eq, cmp].
type $FindDueTenantsResponse :: FindDueTenantsResponse(tenants: array(adt(strata.types.WakeEntry, []))).
derive $FindDueTenantsResponse :: [eq, cmp].
type $FindDueTenantsError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $FindDueTenantsError :: [eq, cmp].

type $RecordNextDueRequest :: RecordNextDueRequest(tenant: adt(strata.types.TenantId, []), due_at: option(adt(strata.types.Timestamp, []))).
derive $RecordNextDueRequest :: [eq, cmp].
type $RecordNextDueResponse :: RecordNextDueResponse().
derive $RecordNextDueResponse :: [eq, cmp].
type $RecordNextDueError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $RecordNextDueError :: [eq, cmp].

type $ApplyLayoutChangeRequest :: ApplyLayoutChangeRequest(tenant: adt(strata.types.TenantId, []), layout_version: u32, phase: adt(strata.types.LayoutPhase, [])).
derive $ApplyLayoutChangeRequest :: [eq, cmp].
type $ApplyLayoutChangeResponse :: ApplyLayoutChangeResponse(outcome: adt(strata.types.LayoutOutcome, [])).
derive $ApplyLayoutChangeResponse :: [eq, cmp].
type $ApplyLayoutChangeError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $ApplyLayoutChangeError :: [eq, cmp].

type $HealthCheckRequest :: HealthCheckRequest().
derive $HealthCheckRequest :: [eq, cmp].
type $HealthCheckResponse :: HealthCheckResponse(ok: bool, detail: str).
derive $HealthCheckResponse :: [eq, cmp].
type $HealthCheckError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $HealthCheckError :: [eq, cmp].

type $SignInWithPasswordRequest :: SignInWithPasswordRequest(login: str, password: adt(strata.types.Secret, [])).
type $SignInWithPasswordResponse :: SignInWithPasswordResponse(token: adt(strata.types.Secret, []), session: adt(strata.types.SessionView, [])).
type $SignInWithPasswordError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SignInWithPasswordError :: [eq, cmp].

type $RequestSignInLinkRequest :: RequestSignInLinkRequest(email: adt(strata.types.EmailAddress, [])).
derive $RequestSignInLinkRequest :: [eq, cmp].
type $RequestSignInLinkResponse :: RequestSignInLinkResponse().
derive $RequestSignInLinkResponse :: [eq, cmp].
type $RequestSignInLinkError :: Throttled(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $RequestSignInLinkError :: [eq, cmp].

type $SignInWithLinkRequest :: SignInWithLinkRequest(challenge: adt(strata.types.ChallengeId, []), token: adt(strata.types.Secret, [])).
type $SignInWithLinkResponse :: SignInWithLinkResponse(token: adt(strata.types.Secret, []), session: adt(strata.types.SessionView, [])).
type $SignInWithLinkError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $SignInWithLinkError :: [eq, cmp].

type $SignInWithPasskeyRequest :: SignInWithPasskeyRequest(challenge: adt(strata.types.ChallengeId, []), assertion: bytes).
type $SignInWithPasskeyResponse :: SignInWithPasskeyResponse(token: adt(strata.types.Secret, []), session: adt(strata.types.SessionView, [])).
type $SignInWithPasskeyError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $SignInWithPasskeyError :: [eq, cmp].

type $RegisterPasskeyRequest :: RegisterPasskeyRequest(challenge: adt(strata.types.ChallengeId, []), credential: adt(strata.types.Json, []), name: option(str)).
type $RegisterPasskeyResponse :: RegisterPasskeyResponse(passkey: adt(strata.types.Json, [])).
type $RegisterPasskeyError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $RegisterPasskeyError :: [eq, cmp].

type $VerifySecondFactorRequest :: VerifySecondFactorRequest(challenge: adt(strata.types.ChallengeId, []), code: adt(strata.types.Secret, [])).
type $VerifySecondFactorResponse :: VerifySecondFactorResponse(token: adt(strata.types.Secret, []), session: adt(strata.types.SessionView, [])).
type $VerifySecondFactorError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $VerifySecondFactorError :: [eq, cmp].

type $SignUpRequest :: SignUpRequest(email: adt(strata.types.EmailAddress, []), password: adt(strata.types.Secret, []), display_name: adt(strata.types.DisplayName, [])).
type $SignUpResponse :: SignUpResponse().
derive $SignUpResponse :: [eq, cmp].
type $SignUpError :: Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $SignUpError :: [eq, cmp].

type $SignOutRequest :: SignOutRequest(session_id: adt(strata.types.SessionId, [])).
derive $SignOutRequest :: [eq, cmp].
type $SignOutResponse :: SignOutResponse().
derive $SignOutResponse :: [eq, cmp].
type $SignOutError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $SignOutError :: [eq, cmp].

type $LookUpSessionRequest :: LookUpSessionRequest(token: adt(strata.types.Secret, []), host: adt(strata.types.Host, [])).
type $LookUpSessionResponse :: LookUpSessionResponse(assertion: adt(strata.types.IdentityAssertion, [])).
type $LookUpSessionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $LookUpSessionError :: [eq, cmp].

type $ListSessionsRequest :: ListSessionsRequest().
derive $ListSessionsRequest :: [eq, cmp].
type $ListSessionsResponse :: ListSessionsResponse(sessions: array(adt(strata.types.SessionSummary, []))).
derive $ListSessionsResponse :: [eq, cmp].
type $ListSessionsError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $ListSessionsError :: [eq, cmp].

type $RevokeSessionRequest :: RevokeSessionRequest(session_id: adt(strata.types.SessionId, [])).
derive $RevokeSessionRequest :: [eq, cmp].
type $RevokeSessionResponse :: RevokeSessionResponse().
derive $RevokeSessionResponse :: [eq, cmp].
type $RevokeSessionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $RevokeSessionError :: [eq, cmp].

type $ChangePasswordRequest :: ChangePasswordRequest(current: adt(strata.types.Secret, []), new: adt(strata.types.Secret, [])).
type $ChangePasswordResponse :: ChangePasswordResponse().
derive $ChangePasswordResponse :: [eq, cmp].
type $ChangePasswordError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])).
derive $ChangePasswordError :: [eq, cmp].

type $RecoverAccountRequest :: RecoverAccountRequest(email: adt(strata.types.EmailAddress, [])).
derive $RecoverAccountRequest :: [eq, cmp].
type $RecoverAccountResponse :: RecoverAccountResponse(requested: bool).
derive $RecoverAccountResponse :: [eq, cmp].
type $RecoverAccountError :: Forbidden(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $RecoverAccountError :: [eq, cmp].

type $AcceptInvitationRequest :: AcceptInvitationRequest(invitation: adt(strata.types.Secret, []), email: adt(strata.types.EmailAddress, [])).
type $AcceptInvitationResponse :: AcceptInvitationResponse(principal: adt(strata.types.PrincipalId, [])).
derive $AcceptInvitationResponse :: [eq, cmp].
type $AcceptInvitationError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $AcceptInvitationError :: [eq, cmp].

type $ConfigureRealmRequest :: ConfigureRealmRequest(tenant: adt(strata.types.TenantId, []), policy: adt(strata.types.RealmPolicy, []), dry_run: option(bool)).
derive $ConfigureRealmRequest :: [eq, cmp].
type $ConfigureRealmResponse :: ConfigureRealmResponse(projection: adt(strata.types.ProjectionSummary, [])).
derive $ConfigureRealmResponse :: [eq, cmp].
type $ConfigureRealmError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ConfigureRealmError :: [eq, cmp].

type $EndPrincipalSessionsRequest :: EndPrincipalSessionsRequest(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, [])).
derive $EndPrincipalSessionsRequest :: [eq, cmp].
type $EndPrincipalSessionsResponse :: EndPrincipalSessionsResponse(ended: u64).
derive $EndPrincipalSessionsResponse :: [eq, cmp].
type $EndPrincipalSessionsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $EndPrincipalSessionsError :: [eq, cmp].

type $StartOidcSignInRequest :: StartOidcSignInRequest(provider: adt(strata.types.ProviderId, []), return_to: option(str)).
derive $StartOidcSignInRequest :: [eq, cmp].
type $StartOidcSignInResponse :: StartOidcSignInResponse(redirect: adt(strata.types.Url, [])).
derive $StartOidcSignInResponse :: [eq, cmp].
type $StartOidcSignInError :: Invalid(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $StartOidcSignInError :: [eq, cmp].

type $CompleteOidcSignInRequest :: CompleteOidcSignInRequest(state: adt(strata.types.Secret, []), code: adt(strata.types.Secret, [])).
type $CompleteOidcSignInResponse :: CompleteOidcSignInResponse(token: adt(strata.types.Secret, []), return_to: str).
type $CompleteOidcSignInError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $CompleteOidcSignInError :: [eq, cmp].

type $ServeSamlMetadataRequest :: ServeSamlMetadataRequest(provider: str).
derive $ServeSamlMetadataRequest :: [eq, cmp].
type $ServeSamlMetadataResponse :: ServeSamlMetadataResponse(metadata: bytes).
type $ServeSamlMetadataError :: NotFound(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ServeSamlMetadataError :: [eq, cmp].

type $ConsumeSamlAssertionRequest :: ConsumeSamlAssertionRequest(response: bytes, relay_state: option(adt(strata.types.Secret, []))).
type $ConsumeSamlAssertionResponse :: ConsumeSamlAssertionResponse(token: adt(strata.types.Secret, []), return_to: str).
type $ConsumeSamlAssertionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $ConsumeSamlAssertionError :: [eq, cmp].

type $ProvisionUserRequest :: ProvisionUserRequest(user_name: str, external_id: option(str), display_name: option(str), active: option(bool)).
derive $ProvisionUserRequest :: [eq, cmp].
type $ProvisionUserResponse :: ProvisionUserResponse(principal: adt(strata.types.PrincipalId, [])).
derive $ProvisionUserResponse :: [eq, cmp].
type $ProvisionUserError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $ProvisionUserError :: [eq, cmp].

type $DeprovisionUserRequest :: DeprovisionUserRequest(principal: adt(strata.types.PrincipalId, [])).
derive $DeprovisionUserRequest :: [eq, cmp].
type $DeprovisionUserResponse :: DeprovisionUserResponse().
derive $DeprovisionUserResponse :: [eq, cmp].
type $DeprovisionUserError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $DeprovisionUserError :: [eq, cmp].

type $MapGroupRequest :: MapGroupRequest(group: str, members: array(adt(strata.types.PrincipalId, []))).
derive $MapGroupRequest :: [eq, cmp].
type $MapGroupResponse :: MapGroupResponse().
derive $MapGroupResponse :: [eq, cmp].
type $MapGroupError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $MapGroupError :: [eq, cmp].

type $IssueAccessTokenRequest :: IssueAccessTokenRequest(client: adt(strata.types.PrincipalId, []), secret: adt(strata.types.Secret, []), scope: option(array(str)), audience: str).
type $IssueAccessTokenResponse :: IssueAccessTokenResponse(access_token: adt(strata.types.Secret, []), expires_at: adt(strata.types.Timestamp, []), scope: array(str)).
type $IssueAccessTokenError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $IssueAccessTokenError :: [eq, cmp].

type $ExchangeTokenRequest :: ExchangeTokenRequest(subject_token: adt(strata.types.Secret, []), agent: adt(strata.types.PrincipalId, []), purpose: str, expires_at: adt(strata.types.Timestamp, [])).
type $ExchangeTokenResponse :: ExchangeTokenResponse(access_token: adt(strata.types.Secret, []), expires_at: adt(strata.types.Timestamp, [])).
type $ExchangeTokenError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $ExchangeTokenError :: [eq, cmp].

type $IntrospectTokenRequest :: IntrospectTokenRequest(token: adt(strata.types.Secret, [])).
type $IntrospectTokenResponse :: IntrospectTokenResponse(active: bool, scope: option(array(str)), subject: option(adt(strata.types.PrincipalId, [])), expires_at: option(adt(strata.types.Timestamp, []))).
derive $IntrospectTokenResponse :: [eq, cmp].
type $IntrospectTokenError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $IntrospectTokenError :: [eq, cmp].

type $ListSigningKeysRequest :: ListSigningKeysRequest().
derive $ListSigningKeysRequest :: [eq, cmp].
type $ListSigningKeysResponse :: ListSigningKeysResponse(keys: array(adt(strata.types.PublicKey, []))).
derive $ListSigningKeysResponse :: [eq, cmp].
type $ListSigningKeysError :: .

type $RevokeGrantRequest :: RevokeGrantRequest(grant: str).
derive $RevokeGrantRequest :: [eq, cmp].
type $RevokeGrantResponse :: RevokeGrantResponse(grant: str, revoked: bool).
derive $RevokeGrantResponse :: [eq, cmp].
type $RevokeGrantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $RevokeGrantError :: [eq, cmp].

type $CreateGrantRequest :: CreateGrantRequest(agent: str, scope: array(str), expires_at: option(adt(strata.types.Timestamp, [])), purpose: option(str)).
derive $CreateGrantRequest :: [eq, cmp].
type $CreateGrantResponse :: CreateGrantResponse(grant: str, expires_at: adt(strata.types.Timestamp, []), scopes: array(str)).
derive $CreateGrantResponse :: [eq, cmp].
type $CreateGrantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $CreateGrantError :: [eq, cmp].

type $RotateClientSecretRequest :: RotateClientSecretRequest(id: str).
derive $RotateClientSecretRequest :: [eq, cmp].
type $RotateClientSecretResponse :: RotateClientSecretResponse(secret: adt(strata.types.Secret, []), id: str, name: str, scopes: array(str), secret_set_at: adt(strata.types.Timestamp, [])).
type $RotateClientSecretError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $RotateClientSecretError :: [eq, cmp].

type $ScheduleJobRequest :: ScheduleJobRequest(tenant: adt(strata.types.TenantId, []), kind: str, due_at: adt(strata.types.Timestamp, []), idempotency_key: str, payload: adt(strata.types.ValueMap, [])).
derive $ScheduleJobRequest :: [eq, cmp].
type $ScheduleJobResponse :: ScheduleJobResponse(job: adt(strata.types.JobId, [])).
derive $ScheduleJobResponse :: [eq, cmp].
type $ScheduleJobError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $ScheduleJobError :: [eq, cmp].

type $LeaseJobRequest :: LeaseJobRequest(tenant: adt(strata.types.TenantId, []), worker: str).
derive $LeaseJobRequest :: [eq, cmp].
type $LeaseJobResponse :: LeaseJobResponse(job: option(adt(strata.types.JobId, [])), lease_token: option(u64), expires_at: option(adt(strata.types.Timestamp, []))).
derive $LeaseJobResponse :: [eq, cmp].
type $LeaseJobError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $LeaseJobError :: [eq, cmp].

type $ReportJobResultRequest :: ReportJobResultRequest(job: adt(strata.types.JobId, []), lease_token: u64, outcome: adt(strata.types.JobOutcome, []), error: option(str)).
derive $ReportJobResultRequest :: [eq, cmp].
type $ReportJobResultResponse :: ReportJobResultResponse(state: adt(strata.types.JobState, [])).
derive $ReportJobResultResponse :: [eq, cmp].
type $ReportJobResultError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $ReportJobResultError :: [eq, cmp].

type $CancelJobRequest :: CancelJobRequest(job: adt(strata.types.JobId, []), reason: str).
derive $CancelJobRequest :: [eq, cmp].
type $CancelJobResponse :: CancelJobResponse().
derive $CancelJobResponse :: [eq, cmp].
type $CancelJobError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $CancelJobError :: [eq, cmp].

type $RetryJobRequest :: RetryJobRequest(job: adt(strata.types.JobId, [])).
derive $RetryJobRequest :: [eq, cmp].
type $RetryJobResponse :: RetryJobResponse(attempt: u32).
derive $RetryJobResponse :: [eq, cmp].
type $RetryJobError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $RetryJobError :: [eq, cmp].

type $ListJobsRequest :: ListJobsRequest(tenant: adt(strata.types.TenantId, []), cursor: option(str), limit: option(u32)).
derive $ListJobsRequest :: [eq, cmp].
type $ListJobsResponse :: ListJobsResponse(jobs: array(adt(strata.types.JobSummary, [])), next: option(str), schedules: option(array(adt(strata.types.ScheduleSummary, [])))).
derive $ListJobsResponse :: [eq, cmp].
type $ListJobsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListJobsError :: [eq, cmp].

type $DefineScheduleRequest :: DefineScheduleRequest(tenant: adt(strata.types.TenantId, []), schedule: adt(strata.types.ScheduleId, []), rule: adt(strata.types.Recurrence, []), paused: option(bool)).
derive $DefineScheduleRequest :: [eq, cmp].
type $DefineScheduleResponse :: DefineScheduleResponse(next_due: adt(strata.types.Timestamp, [])).
derive $DefineScheduleResponse :: [eq, cmp].
type $DefineScheduleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DefineScheduleError :: [eq, cmp].

type $FireTriggerRequest :: FireTriggerRequest(tenant: adt(strata.types.TenantId, []), event: adt(strata.types.DomainEvent, []), hop: u32).
type $FireTriggerResponse :: FireTriggerResponse(jobs: array(adt(strata.types.JobId, []))).
derive $FireTriggerResponse :: [eq, cmp].
type $FireTriggerError :: .

type $ActivateWorkflowRequest :: ActivateWorkflowRequest(tenant: adt(strata.types.TenantId, []), workflow: adt(strata.types.WorkflowId, []), projection: adt(strata.types.ProjectionSummary, [])).
derive $ActivateWorkflowRequest :: [eq, cmp].
type $ActivateWorkflowResponse :: ActivateWorkflowResponse(version: u64).
derive $ActivateWorkflowResponse :: [eq, cmp].
type $ActivateWorkflowError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ActivateWorkflowError :: [eq, cmp].

type $StartWorkflowRunRequest :: StartWorkflowRunRequest(tenant: adt(strata.types.TenantId, []), workflow: adt(strata.types.WorkflowId, []), input: option(adt(strata.types.ValueMap, [])), idempotency_key: option(str)).
derive $StartWorkflowRunRequest :: [eq, cmp].
type $StartWorkflowRunResponse :: StartWorkflowRunResponse(run: adt(strata.types.RunId, []), replayed: bool).
derive $StartWorkflowRunResponse :: [eq, cmp].
type $StartWorkflowRunError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $StartWorkflowRunError :: [eq, cmp].

type $AdvanceWorkflowRunRequest :: AdvanceWorkflowRunRequest(tenant: adt(strata.types.TenantId, []), run: adt(strata.types.RunId, [])).
derive $AdvanceWorkflowRunRequest :: [eq, cmp].
type $AdvanceWorkflowRunResponse :: AdvanceWorkflowRunResponse(state: adt(strata.types.RunState, []), step: u32).
derive $AdvanceWorkflowRunResponse :: [eq, cmp].
type $AdvanceWorkflowRunError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $AdvanceWorkflowRunError :: [eq, cmp].

type $ApproveWorkflowStepRequest :: ApproveWorkflowStepRequest(tenant: adt(strata.types.TenantId, []), run: adt(strata.types.RunId, []), approved: bool, comment: option(str)).
derive $ApproveWorkflowStepRequest :: [eq, cmp].
type $ApproveWorkflowStepResponse :: ApproveWorkflowStepResponse(run: adt(strata.types.RunId, []), state: adt(strata.types.RunState, []), approved: bool).
derive $ApproveWorkflowStepResponse :: [eq, cmp].
type $ApproveWorkflowStepError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ApproveWorkflowStepError :: [eq, cmp].

type $DeliverViewRequest :: DeliverViewRequest(host: adt(strata.types.Host, []), path: str, request: option(adt(strata.types.ValueMap, [])), fields: option(array(str)), cursor: option(str), limit: option(u32), language: option(str)).
derive $DeliverViewRequest :: [eq, cmp].
type $DeliverViewResponse :: DeliverViewResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.Json, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, []), next: option(adt(strata.types.ValueMap, []))).
type $DeliverViewError :: NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $DeliverViewError :: [eq, cmp].

type $RunNamedQueryRequest :: RunNamedQueryRequest(host: adt(strata.types.Host, []), query: str, filter: option(adt(strata.types.ValueMap, [])), fields: option(array(str)), cursor: option(str), limit: option(u32)).
derive $RunNamedQueryRequest :: [eq, cmp].
type $RunNamedQueryResponse :: RunNamedQueryResponse(rows: array(adt(strata.types.ValueMap, [])), next: option(str)).
derive $RunNamedQueryResponse :: [eq, cmp].
type $RunNamedQueryError :: NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $RunNamedQueryError :: [eq, cmp].

type $ListRecordVersionsRequest :: ListRecordVersionsRequest(record: adt(strata.types.RecordId, [])).
derive $ListRecordVersionsRequest :: [eq, cmp].
type $ListRecordVersionsResponse :: ListRecordVersionsResponse(versions: array(adt(strata.types.RecordVersion, []))).
derive $ListRecordVersionsResponse :: [eq, cmp].
type $ListRecordVersionsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $ListRecordVersionsError :: [eq, cmp].

type $RestoreRecordVersionRequest :: RestoreRecordVersionRequest(record: adt(strata.types.RecordId, []), version: u64).
derive $RestoreRecordVersionRequest :: [eq, cmp].
type $RestoreRecordVersionResponse :: RestoreRecordVersionResponse(version: u64).
derive $RestoreRecordVersionResponse :: [eq, cmp].
type $RestoreRecordVersionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $RestoreRecordVersionError :: [eq, cmp].

type $ShowPreviewRequest :: ShowPreviewRequest(host: adt(strata.types.Host, []), path: str, preview_token: option(adt(strata.types.Secret, []))).
type $ShowPreviewResponse :: ShowPreviewResponse(view: adt(strata.types.ViewData, [])).
type $ShowPreviewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $ShowPreviewError :: [eq, cmp].

type $SubscribeEventsRequest :: SubscribeEventsRequest(selector: adt(strata.types.Selector, []), after: option(u64)).
derive $SubscribeEventsRequest :: [eq, cmp].
type $SubscribeEventsResponse :: SubscribeEventsResponse(stream: adt(strata.types.EventStream, [])).
derive $SubscribeEventsResponse :: [eq, cmp].
type $SubscribeEventsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $SubscribeEventsError :: [eq, cmp].

type $ServeSitemapRequest :: ServeSitemapRequest(host: adt(strata.types.Host, [])).
derive $ServeSitemapRequest :: [eq, cmp].
type $ServeSitemapResponse :: ServeSitemapResponse(sitemap: bytes).
type $ServeSitemapError :: NotFound(v: adt(strata.types.ApiError, [])).
derive $ServeSitemapError :: [eq, cmp].

type $ServeFeedRequest :: ServeFeedRequest(host: adt(strata.types.Host, []), collection: str).
derive $ServeFeedRequest :: [eq, cmp].
type $ServeFeedResponse :: ServeFeedResponse(feed: bytes).
type $ServeFeedError :: NotFound(v: adt(strata.types.ApiError, [])).
derive $ServeFeedError :: [eq, cmp].

type $RecordConsentRequest :: RecordConsentRequest(host: adt(strata.types.Host, []), visitor: adt(strata.types.VisitorId, []), purpose: str, decision: str, text: str).
derive $RecordConsentRequest :: [eq, cmp].
type $RecordConsentResponse :: RecordConsentResponse(consent: adt(strata.types.ConsentId, [])).
derive $RecordConsentResponse :: [eq, cmp].
type $RecordConsentError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $RecordConsentError :: [eq, cmp].

type $DescribeDeliveryRequest :: DescribeDeliveryRequest(version: option(str)).
derive $DescribeDeliveryRequest :: [eq, cmp].
type $DescribeDeliveryResponse :: DescribeDeliveryResponse(description: bytes).
type $DescribeDeliveryError :: .

type $PurgeBySurrogateKeyRequest :: PurgeBySurrogateKeyRequest(keys: array(str)).
derive $PurgeBySurrogateKeyRequest :: [eq, cmp].
type $PurgeBySurrogateKeyResponse :: PurgeBySurrogateKeyResponse().
derive $PurgeBySurrogateKeyResponse :: [eq, cmp].
type $PurgeBySurrogateKeyError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $PurgeBySurrogateKeyError :: [eq, cmp].

type $PurgeHostRequest :: PurgeHostRequest(host: adt(strata.types.Host, [])).
derive $PurgeHostRequest :: [eq, cmp].
type $PurgeHostResponse :: PurgeHostResponse().
derive $PurgeHostResponse :: [eq, cmp].
type $PurgeHostError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $PurgeHostError :: [eq, cmp].

type $RegisterEdgeDomainRequest :: RegisterEdgeDomainRequest(host: adt(strata.types.Host, []), action: str).
derive $RegisterEdgeDomainRequest :: [eq, cmp].
type $RegisterEdgeDomainResponse :: RegisterEdgeDomainResponse(certificate_state: adt(strata.types.CertificateState, [])).
derive $RegisterEdgeDomainResponse :: [eq, cmp].
type $RegisterEdgeDomainError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $RegisterEdgeDomainError :: [eq, cmp].

type $SignMediaAddressRequest :: SignMediaAddressRequest(tenant: adt(strata.types.TenantId, []), file: adt(strata.types.Hash, []), principal: adt(strata.types.PrincipalId, []), expires_at: adt(strata.types.Timestamp, []), record: option(adt(strata.types.RecordId, []))).
derive $SignMediaAddressRequest :: [eq, cmp].
type $SignMediaAddressResponse :: SignMediaAddressResponse(address: adt(strata.types.Url, [])).
derive $SignMediaAddressResponse :: [eq, cmp].
type $SignMediaAddressError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SignMediaAddressError :: [eq, cmp].

type $SetStorabilityDirectivesRequest :: SetStorabilityDirectivesRequest(principal_dependent: bool, record_keys: array(str)).
derive $SetStorabilityDirectivesRequest :: [eq, cmp].
type $SetStorabilityDirectivesResponse :: SetStorabilityDirectivesResponse(cache_control: str, surrogate_key: str, vary: str).
derive $SetStorabilityDirectivesResponse :: [eq, cmp].
type $SetStorabilityDirectivesError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $SetStorabilityDirectivesError :: [eq, cmp].

type $ListOperationsRequest :: ListOperationsRequest(tenant: adt(strata.types.TenantId, []), cursor: option(str), limit: option(u32)).
derive $ListOperationsRequest :: [eq, cmp].
type $ListOperationsResponse :: ListOperationsResponse(operations: array(adt(strata.types.OperationEntry, [])), next: option(str)).
derive $ListOperationsResponse :: [eq, cmp].
type $ListOperationsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListOperationsError :: [eq, cmp].

type $DescribeOperationRequest :: DescribeOperationRequest(name: str, version: option(str)).
derive $DescribeOperationRequest :: [eq, cmp].
type $DescribeOperationResponse :: DescribeOperationResponse(operation: adt(strata.types.OperationEntry, [])).
derive $DescribeOperationResponse :: [eq, cmp].
type $DescribeOperationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $DescribeOperationError :: [eq, cmp].

type $InvokeOperationRequest :: InvokeOperationRequest(name: str, input: adt(strata.types.ValueMap, []), idempotency_key: option(str), dry_run: option(bool), expected_version: option(u64)).
derive $InvokeOperationRequest :: [eq, cmp].
type $InvokeOperationResponse :: InvokeOperationResponse(result: adt(strata.types.OperationResult, [])).
derive $InvokeOperationResponse :: [eq, cmp].
type $InvokeOperationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $InvokeOperationError :: [eq, cmp].

type $GetOperationHandleRequest :: GetOperationHandleRequest(handle: str).
derive $GetOperationHandleRequest :: [eq, cmp].
type $GetOperationHandleResponse :: GetOperationHandleResponse(state: str, result: option(adt(strata.types.OperationResult, []))).
derive $GetOperationHandleResponse :: [eq, cmp].
type $GetOperationHandleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $GetOperationHandleError :: [eq, cmp].

type $ProposeChangeRequest :: ProposeChangeRequest(tenant: adt(strata.types.TenantId, []), change: adt(strata.types.ChangeSetText, [])).
derive $ProposeChangeRequest :: [eq, cmp].
type $ProposeChangeResponse :: ProposeChangeResponse(proposal: adt(strata.types.ProposalId, []), projection: adt(strata.types.ProjectionSummary, [])).
derive $ProposeChangeResponse :: [eq, cmp].
type $ProposeChangeError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ProposeChangeError :: [eq, cmp].

type $ApproveProposalRequest :: ApproveProposalRequest(proposal: adt(strata.types.ProposalId, [])).
derive $ApproveProposalRequest :: [eq, cmp].
type $ApproveProposalResponse :: ApproveProposalResponse(state: adt(strata.types.ProposalState, [])).
derive $ApproveProposalResponse :: [eq, cmp].
type $ApproveProposalError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $ApproveProposalError :: [eq, cmp].

type $SubscribeAgentEventsRequest :: SubscribeAgentEventsRequest(selector: adt(strata.types.Selector, []), after: option(u64)).
derive $SubscribeAgentEventsRequest :: [eq, cmp].
type $SubscribeAgentEventsResponse :: SubscribeAgentEventsResponse(stream: adt(strata.types.EventStream, [])).
derive $SubscribeAgentEventsResponse :: [eq, cmp].
type $SubscribeAgentEventsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $SubscribeAgentEventsError :: [eq, cmp].

type $GetPlatformDescriptionRequest :: GetPlatformDescriptionRequest().
derive $GetPlatformDescriptionRequest :: [eq, cmp].
type $GetPlatformDescriptionResponse :: GetPlatformDescriptionResponse(description: adt(strata.types.PlatformDescription, [])).
derive $GetPlatformDescriptionResponse :: [eq, cmp].
type $GetPlatformDescriptionError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $GetPlatformDescriptionError :: [eq, cmp].

type $ListRecordsRequest :: ListRecordsRequest(object: adt(strata.types.ObjectTypeId, []), cursor: option(str), limit: option(u32)).
derive $ListRecordsRequest :: [eq, cmp].
type $ListRecordsResponse :: ListRecordsResponse(rows: array(adt(strata.types.ValueMap, [])), next: option(str)).
derive $ListRecordsResponse :: [eq, cmp].
type $ListRecordsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $ListRecordsError :: [eq, cmp].

type $SetAgentStateRequest :: SetAgentStateRequest(agent: adt(strata.types.PrincipalId, []), state: str).
derive $SetAgentStateRequest :: [eq, cmp].
type $SetAgentStateResponse :: SetAgentStateResponse().
derive $SetAgentStateResponse :: [eq, cmp].
type $SetAgentStateError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $SetAgentStateError :: [eq, cmp].

type $UndoChangeRequest :: UndoChangeRequest(change: str).
derive $UndoChangeRequest :: [eq, cmp].
type $UndoChangeResponse :: UndoChangeResponse(result: adt(strata.types.OperationResult, [])).
derive $UndoChangeResponse :: [eq, cmp].
type $UndoChangeError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $UndoChangeError :: [eq, cmp].

type $ListAgentsRequest :: ListAgentsRequest(tenant: adt(strata.types.TenantId, [])).
derive $ListAgentsRequest :: [eq, cmp].
type $ListAgentsResponse :: ListAgentsResponse(agents: array(adt(strata.types.AgentEntry, []))).
derive $ListAgentsResponse :: [eq, cmp].
type $ListAgentsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListAgentsError :: [eq, cmp].

type $ReportAgentSpendRequest :: ReportAgentSpendRequest(period: str).
derive $ReportAgentSpendRequest :: [eq, cmp].
type $ReportAgentSpendResponse :: ReportAgentSpendResponse(spend: array(adt(strata.types.SpendEntry, []))).
derive $ReportAgentSpendResponse :: [eq, cmp].
type $ReportAgentSpendError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $ReportAgentSpendError :: [eq, cmp].

type $GetRequirementStatusRequest :: GetRequirementStatusRequest(ref: option(str)).
derive $GetRequirementStatusRequest :: [eq, cmp].
type $GetRequirementStatusResponse :: GetRequirementStatusResponse(statuses: array(adt(strata.types.RequirementStatus, []))).
derive $GetRequirementStatusResponse :: [eq, cmp].
type $GetRequirementStatusError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $GetRequirementStatusError :: [eq, cmp].

type $SetFeatureFlagRequest :: SetFeatureFlagRequest(tenant: adt(strata.types.TenantId, []), name: str, value: str).
derive $SetFeatureFlagRequest :: [eq, cmp].
type $SetFeatureFlagResponse :: SetFeatureFlagResponse().
derive $SetFeatureFlagResponse :: [eq, cmp].
type $SetFeatureFlagError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SetFeatureFlagError :: [eq, cmp].

type $RunDiagnosticRequest :: RunDiagnosticRequest(tenant: adt(strata.types.TenantId, []), name: str).
derive $RunDiagnosticRequest :: [eq, cmp].
type $RunDiagnosticResponse :: RunDiagnosticResponse(report: adt(strata.types.ValueMap, [])).
derive $RunDiagnosticResponse :: [eq, cmp].
type $RunDiagnosticError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | GrantRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RunDiagnosticError :: [eq, cmp].

type $ListReleasesRequest :: ListReleasesRequest().
derive $ListReleasesRequest :: [eq, cmp].
type $ListReleasesResponse :: ListReleasesResponse(releases: array(adt(strata.types.ReleaseId, []))).
derive $ListReleasesResponse :: [eq, cmp].
type $ListReleasesError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $ListReleasesError :: [eq, cmp].

type $AppendAuditEntryRequest :: AppendAuditEntryRequest(tenant: adt(strata.types.TenantId, []), on_behalf_of: option(adt(strata.types.PrincipalId, [])), target: str, action: str, outcome: str, correlation: adt(strata.types.CorrelationId, []), checks: array(adt(strata.types.Check, []))).
derive $AppendAuditEntryRequest :: [eq, cmp].
type $AppendAuditEntryResponse :: AppendAuditEntryResponse(seq: u64, hash: adt(strata.types.Hash, [])).
derive $AppendAuditEntryResponse :: [eq, cmp].
type $AppendAuditEntryError :: Unavailable(v: adt(strata.types.StoreError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $AppendAuditEntryError :: [eq, cmp].

type $QueryAuditLogRequest :: QueryAuditLogRequest(tenant: adt(strata.types.TenantId, []), cursor: option(str), limit: option(u32)).
derive $QueryAuditLogRequest :: [eq, cmp].
type $QueryAuditLogResponse :: QueryAuditLogResponse(entries: array(adt(strata.types.AuditEntry, [])), next: option(str), withheld: bool).
derive $QueryAuditLogResponse :: [eq, cmp].
type $QueryAuditLogError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $QueryAuditLogError :: [eq, cmp].

type $ExportAuditLogRequest :: ExportAuditLogRequest(tenant: adt(strata.types.TenantId, [])).
derive $ExportAuditLogRequest :: [eq, cmp].
type $ExportAuditLogResponse :: ExportAuditLogResponse(archive: adt(strata.types.ArchiveRef, [])).
derive $ExportAuditLogResponse :: [eq, cmp].
type $ExportAuditLogError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ExportAuditLogError :: [eq, cmp].

type $VerifyAuditChainRequest :: VerifyAuditChainRequest(tenant: adt(strata.types.TenantId, [])).
derive $VerifyAuditChainRequest :: [eq, cmp].
type $VerifyAuditChainResponse :: VerifyAuditChainResponse(intact: bool, first_break: option(u64), reason: option(str), entries: u64, verified: u64, unchained: u64).
derive $VerifyAuditChainResponse :: [eq, cmp].
type $VerifyAuditChainError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $VerifyAuditChainError :: [eq, cmp].

type $ExportTelemetryRequest :: ExportTelemetryRequest(tenant: adt(strata.types.TenantId, []), signal: str, batch: bytes).
type $ExportTelemetryResponse :: ExportTelemetryResponse().
derive $ExportTelemetryResponse :: [eq, cmp].
type $ExportTelemetryError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ExportTelemetryError :: [eq, cmp].

type $QueryTelemetryRequest :: QueryTelemetryRequest(query: str, tenant: option(adt(strata.types.TenantId, []))).
derive $QueryTelemetryRequest :: [eq, cmp].
type $QueryTelemetryResponse :: QueryTelemetryResponse(series: array(adt(strata.types.ValueMap, []))).
derive $QueryTelemetryResponse :: [eq, cmp].
type $QueryTelemetryError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $QueryTelemetryError :: [eq, cmp].

type $RaiseAlertRequest :: RaiseAlertRequest(name: str, surface: str, runbook: str).
derive $RaiseAlertRequest :: [eq, cmp].
type $RaiseAlertResponse :: RaiseAlertResponse(alert: adt(strata.types.LogId, [])).
derive $RaiseAlertResponse :: [eq, cmp].
type $RaiseAlertError :: .

type $GetAccessReportRequest :: GetAccessReportRequest(tenant: adt(strata.types.TenantId, [])).
derive $GetAccessReportRequest :: [eq, cmp].
type $GetAccessReportResponse :: GetAccessReportResponse(report: adt(strata.types.AccessReport, [])).
derive $GetAccessReportResponse :: [eq, cmp].
type $GetAccessReportError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $GetAccessReportError :: [eq, cmp].

type $GetRunTraceRequest :: GetRunTraceRequest(run: adt(strata.types.RequestId, [])).
derive $GetRunTraceRequest :: [eq, cmp].
type $GetRunTraceResponse :: GetRunTraceResponse(trace: adt(strata.types.RunTrace, [])).
derive $GetRunTraceResponse :: [eq, cmp].
type $GetRunTraceError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $GetRunTraceError :: [eq, cmp].

type $ReportFleetRequest :: ReportFleetRequest(report: str).
derive $ReportFleetRequest :: [eq, cmp].
type $ReportFleetResponse :: ReportFleetResponse(report: adt(strata.types.ValueMap, [])).
derive $ReportFleetResponse :: [eq, cmp].
type $ReportFleetError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $ReportFleetError :: [eq, cmp].

type $NotifyBreachRequest :: NotifyBreachRequest(tenant: adt(strata.types.TenantId, []), records: array(adt(strata.types.RecordId, []))).
derive $NotifyBreachRequest :: [eq, cmp].
type $NotifyBreachResponse :: NotifyBreachResponse().
derive $NotifyBreachResponse :: [eq, cmp].
type $NotifyBreachError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $NotifyBreachError :: [eq, cmp].

type $ShowSignInPageRequest :: ShowSignInPageRequest(host: adt(strata.types.Host, [])).
derive $ShowSignInPageRequest :: [eq, cmp].
type $ShowSignInPageResponse :: ShowSignInPageResponse(page: adt(strata.types.HtmlPage, [])).
derive $ShowSignInPageResponse :: [eq, cmp].
type $ShowSignInPageError :: NotFound(v: adt(strata.types.ApiError, [])).
derive $ShowSignInPageError :: [eq, cmp].

type $ShowAuthoringViewRequest :: ShowAuthoringViewRequest(view: str, selection: option(str)).
derive $ShowAuthoringViewRequest :: [eq, cmp].
type $ShowAuthoringViewResponse :: ShowAuthoringViewResponse(page: adt(strata.types.HtmlPage, [])).
derive $ShowAuthoringViewResponse :: [eq, cmp].
type $ShowAuthoringViewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $ShowAuthoringViewError :: [eq, cmp].

type $SaveDraftRequest :: SaveDraftRequest(record: adt(strata.types.RecordId, []), expected_version: u64, fields: adt(strata.types.ValueMap, []), schema_version: u64).
derive $SaveDraftRequest :: [eq, cmp].
type $SaveDraftResponse :: SaveDraftResponse(version: u64).
derive $SaveDraftResponse :: [eq, cmp].
type $SaveDraftError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $SaveDraftError :: [eq, cmp].

type $ShowReviewDiffRequest :: ShowReviewDiffRequest(record: adt(strata.types.RecordId, [])).
derive $ShowReviewDiffRequest :: [eq, cmp].
type $ShowReviewDiffResponse :: ShowReviewDiffResponse(diff: array(adt(strata.types.FieldDifference, []))).
derive $ShowReviewDiffResponse :: [eq, cmp].
type $ShowReviewDiffError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $ShowReviewDiffError :: [eq, cmp].

type $PreviewTokensRequest :: PreviewTokensRequest(record: adt(strata.types.RecordId, []), as_reader: adt(strata.types.PrincipalId, [])).
derive $PreviewTokensRequest :: [eq, cmp].
type $PreviewTokensResponse :: PreviewTokensResponse(values: adt(strata.types.ValueMap, [])).
derive $PreviewTokensResponse :: [eq, cmp].
type $PreviewTokensError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $PreviewTokensError :: [eq, cmp].

type $PutFileRequest :: PutFileRequest(tenant: adt(strata.types.TenantId, []), content: bytes, media_type: str).
type $PutFileResponse :: PutFileResponse(hash: adt(strata.types.Hash, [])).
derive $PutFileResponse :: [eq, cmp].
type $PutFileError :: Invalid(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])).
derive $PutFileError :: [eq, cmp].

type $GetFileRequest :: GetFileRequest(tenant: adt(strata.types.TenantId, []), hash: adt(strata.types.Hash, [])).
derive $GetFileRequest :: [eq, cmp].
type $GetFileResponse :: GetFileResponse(content: bytes, media_type: str).
type $GetFileError :: NotFound(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])).
derive $GetFileError :: [eq, cmp].

type $DeleteFileRequest :: DeleteFileRequest(tenant: adt(strata.types.TenantId, []), hash: adt(strata.types.Hash, [])).
derive $DeleteFileRequest :: [eq, cmp].
type $DeleteFileResponse :: DeleteFileResponse().
derive $DeleteFileResponse :: [eq, cmp].
type $DeleteFileError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $DeleteFileError :: [eq, cmp].

type $SignFileAddressRequest :: SignFileAddressRequest(tenant: adt(strata.types.TenantId, []), hash: adt(strata.types.Hash, []), expires_at: adt(strata.types.Timestamp, []), principal: option(adt(strata.types.PrincipalId, []))).
derive $SignFileAddressRequest :: [eq, cmp].
type $SignFileAddressResponse :: SignFileAddressResponse(address: adt(strata.types.Url, [])).
derive $SignFileAddressResponse :: [eq, cmp].
type $SignFileAddressError :: NotFound(v: adt(strata.types.StoreError, [])).
derive $SignFileAddressError :: [eq, cmp].

type $PutCopyRequest :: PutCopyRequest(key: adt(strata.types.CopyKey, []), body: bytes, tags: array(str), fresh_for: adt(strata.types.DurationMs, [])).
type $PutCopyResponse :: PutCopyResponse().
derive $PutCopyResponse :: [eq, cmp].
type $PutCopyError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $PutCopyError :: [eq, cmp].

type $GetCopyRequest :: GetCopyRequest(key: adt(strata.types.CopyKey, [])).
derive $GetCopyRequest :: [eq, cmp].
type $GetCopyResponse :: GetCopyResponse(body: option(bytes), age: adt(strata.types.DurationMs, [])).
type $GetCopyError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $GetCopyError :: [eq, cmp].

type $RemoveCopiesByTagRequest :: RemoveCopiesByTagRequest(tenant: adt(strata.types.TenantId, []), tag: str).
derive $RemoveCopiesByTagRequest :: [eq, cmp].
type $RemoveCopiesByTagResponse :: RemoveCopiesByTagResponse(removed: u64).
derive $RemoveCopiesByTagResponse :: [eq, cmp].
type $RemoveCopiesByTagError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $RemoveCopiesByTagError :: [eq, cmp].

type $PublishNoticeRequest :: PublishNoticeRequest(tenant: adt(strata.types.TenantId, []), kind: str, seq: option(u64)).
derive $PublishNoticeRequest :: [eq, cmp].
type $PublishNoticeResponse :: PublishNoticeResponse(notice: str).
derive $PublishNoticeResponse :: [eq, cmp].
type $PublishNoticeError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $PublishNoticeError :: [eq, cmp].

type $ReceiveNoticesRequest :: ReceiveNoticesRequest(subscriber: str, limit: u32).
derive $ReceiveNoticesRequest :: [eq, cmp].
type $ReceiveNoticesResponse :: ReceiveNoticesResponse(notices: array(adt(strata.types.Notice, []))).
derive $ReceiveNoticesResponse :: [eq, cmp].
type $ReceiveNoticesError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $ReceiveNoticesError :: [eq, cmp].

type $AcknowledgeNoticeRequest :: AcknowledgeNoticeRequest(subscriber: str, notice: str).
derive $AcknowledgeNoticeRequest :: [eq, cmp].
type $AcknowledgeNoticeResponse :: AcknowledgeNoticeResponse().
derive $AcknowledgeNoticeResponse :: [eq, cmp].
type $AcknowledgeNoticeError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $AcknowledgeNoticeError :: [eq, cmp].

type $CreateDataKeyRequest :: CreateDataKeyRequest(tenant: adt(strata.types.TenantId, [])).
derive $CreateDataKeyRequest :: [eq, cmp].
type $CreateDataKeyResponse :: CreateDataKeyResponse(key: adt(strata.types.KeyId, [])).
derive $CreateDataKeyResponse :: [eq, cmp].
type $CreateDataKeyError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $CreateDataKeyError :: [eq, cmp].

type $WrapKeyRequest :: WrapKeyRequest(tenant: adt(strata.types.TenantId, []), key: bytes).
type $WrapKeyResponse :: WrapKeyResponse(wrapped: adt(strata.types.WrappedSecret, [])).
type $WrapKeyError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $WrapKeyError :: [eq, cmp].

type $UnwrapKeyRequest :: UnwrapKeyRequest(tenant: adt(strata.types.TenantId, []), wrapped: adt(strata.types.WrappedSecret, [])).
type $UnwrapKeyResponse :: UnwrapKeyResponse(key: bytes).
type $UnwrapKeyError :: Unavailable(v: adt(strata.types.StoreError, [])) | Destroyed(v: adt(strata.types.StoreError, [])).
derive $UnwrapKeyError :: [eq, cmp].

type $RotateDataKeyRequest :: RotateDataKeyRequest(tenant: adt(strata.types.TenantId, [])).
derive $RotateDataKeyRequest :: [eq, cmp].
type $RotateDataKeyResponse :: RotateDataKeyResponse(key: adt(strata.types.KeyId, [])).
derive $RotateDataKeyResponse :: [eq, cmp].
type $RotateDataKeyError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $RotateDataKeyError :: [eq, cmp].

type $DestroyKeyRequest :: DestroyKeyRequest(key: adt(strata.types.KeyId, [])).
derive $DestroyKeyRequest :: [eq, cmp].
type $DestroyKeyResponse :: DestroyKeyResponse(destroyed_at: adt(strata.types.Timestamp, [])).
derive $DestroyKeyResponse :: [eq, cmp].
type $DestroyKeyError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $DestroyKeyError :: [eq, cmp].

type $SubmitMessageRequest :: SubmitMessageRequest(message: adt(strata.types.MessageId, []), idempotency_key: str, to: adt(strata.types.EmailAddress, []), from: adt(strata.types.EmailAddress, []), subject: str, html: str, text: str, category: option(adt(strata.types.MessageCategoryId, [])), allowance_class: option(adt(strata.types.AllowanceClass, [])), send: option(adt(strata.types.SendId, [])), reference: option(adt(strata.types.SendReference, []))).
derive $SubmitMessageRequest :: [eq, cmp].
type $SubmitMessageResponse :: SubmitMessageResponse(state: adt(strata.types.MessageState, [])).
derive $SubmitMessageResponse :: [eq, cmp].
type $SubmitMessageError :: TemporaryRefusal() | PermanentRefusal() | Suppressed() | Invalid(v: adt(strata.types.ApiError, [])) | Held(v: adt(strata.types.ApiError, [])).
derive $SubmitMessageError :: [eq, cmp].

type $ReceiveDeliveryReportRequest :: ReceiveDeliveryReportRequest(report: bytes, signature: bytes, timestamp: adt(strata.types.Timestamp, [])).
type $ReceiveDeliveryReportResponse :: ReceiveDeliveryReportResponse().
derive $ReceiveDeliveryReportResponse :: [eq, cmp].
type $ReceiveDeliveryReportError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | StaleReport(v: adt(strata.types.ApiError, [])) | Malformed(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $ReceiveDeliveryReportError :: [eq, cmp].

type $StartLocalStackRequest :: StartLocalStackRequest().
derive $StartLocalStackRequest :: [eq, cmp].
type $StartLocalStackResponse :: StartLocalStackResponse(components: array(str)).
derive $StartLocalStackResponse :: [eq, cmp].
type $StartLocalStackError :: StartFailed().
derive $StartLocalStackError :: [eq, cmp].

type $BuildComponentImageRequest :: BuildComponentImageRequest(commit: str, component: str).
derive $BuildComponentImageRequest :: [eq, cmp].
type $BuildComponentImageResponse :: BuildComponentImageResponse(digest: adt(strata.types.Hash, []), sbom: bytes, signature: bytes).
type $BuildComponentImageError :: VulnerableDependency() | GateFailed().
derive $BuildComponentImageError :: [eq, cmp].

type $ApplyDeploymentDescriptorRequest :: ApplyDeploymentDescriptorRequest(environment: adt(strata.types.EnvironmentId, []), descriptor: bytes, dry_run: option(bool)).
type $ApplyDeploymentDescriptorResponse :: ApplyDeploymentDescriptorResponse(drift: array(str)).
derive $ApplyDeploymentDescriptorResponse :: [eq, cmp].
type $ApplyDeploymentDescriptorError :: Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $ApplyDeploymentDescriptorError :: [eq, cmp].

type $DeclareChangeFreezeRequest :: DeclareChangeFreezeRequest(from: adt(strata.types.Timestamp, []), to: adt(strata.types.Timestamp, [])).
derive $DeclareChangeFreezeRequest :: [eq, cmp].
type $DeclareChangeFreezeResponse :: DeclareChangeFreezeResponse().
derive $DeclareChangeFreezeResponse :: [eq, cmp].
type $DeclareChangeFreezeError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $DeclareChangeFreezeError :: [eq, cmp].

type $InjectFaultRequest :: InjectFaultRequest(failure: str).
derive $InjectFaultRequest :: [eq, cmp].
type $InjectFaultResponse :: InjectFaultResponse().
derive $InjectFaultResponse :: [eq, cmp].
type $InjectFaultError :: UnknownFailure().
derive $InjectFaultError :: [eq, cmp].

type $RunScenarioRequest :: RunScenarioRequest(scenario: adt(strata.types.Scenario, [])).
derive $RunScenarioRequest :: [eq, cmp].
type $RunScenarioResponse :: RunScenarioResponse(trace: adt(strata.types.Trace, [])).
derive $RunScenarioResponse :: [eq, cmp].
type $RunScenarioError :: Cancelled().
derive $RunScenarioError :: [eq, cmp].

type $ProjectChangeRequest :: ProjectChangeRequest(scenario: adt(strata.types.Scenario, []), proposal: adt(strata.types.ProjectionProposal, [])).
type $ProjectChangeResponse :: ProjectChangeResponse(projection: adt(strata.types.Projection, [])).
type $ProjectChangeError :: Cancelled() | Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $ProjectChangeError :: [eq, cmp].

type $ReplayJournalRequest :: ReplayJournalRequest(tenant: adt(strata.types.TenantId, []), entries: array(adt(strata.types.JournalEntry, [])), live: option(adt(strata.types.TenantState, []))).
type $ReplayJournalResponse :: ReplayJournalResponse(replay: adt(strata.types.JournalReplay, [])).
derive $ReplayJournalResponse :: [eq, cmp].
type $ReplayJournalError :: TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ReplayJournalError :: [eq, cmp].

type $ForkTenantRequest :: ForkTenantRequest(tenant: adt(strata.types.TenantId, []), at_revision: option(u64)).
derive $ForkTenantRequest :: [eq, cmp].
type $ForkTenantResponse :: ForkTenantResponse(fork: adt(strata.types.TenantId, []), expires_at: u64).
derive $ForkTenantResponse :: [eq, cmp].
type $ForkTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ForkTenantError :: [eq, cmp].

type $CountRequestRequest :: CountRequestRequest(key: str, window: adt(strata.types.DurationMs, []), limit: u64).
derive $CountRequestRequest :: [eq, cmp].
type $CountRequestResponse :: CountRequestResponse(allowed: bool, remaining: u64, retry_after: option(adt(strata.types.DurationMs, []))).
derive $CountRequestResponse :: [eq, cmp].
type $CountRequestError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $CountRequestError :: [eq, cmp].

type $CountAgentOperationRequest :: CountAgentOperationRequest(agent: adt(strata.types.PrincipalId, []), kind: str, amount: u64).
derive $CountAgentOperationRequest :: [eq, cmp].
type $CountAgentOperationResponse :: CountAgentOperationResponse(allowed: bool).
derive $CountAgentOperationResponse :: [eq, cmp].
type $CountAgentOperationError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $CountAgentOperationError :: [eq, cmp].

type $WriteBackupRequest :: WriteBackupRequest(tenant: adt(strata.types.TenantId, []), at: adt(strata.types.Timestamp, [])).
derive $WriteBackupRequest :: [eq, cmp].
type $WriteBackupResponse :: WriteBackupResponse(image: adt(strata.types.Hash, [])).
derive $WriteBackupResponse :: [eq, cmp].
type $WriteBackupError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $WriteBackupError :: [eq, cmp].

type $ReadBackupRequest :: ReadBackupRequest(tenant: adt(strata.types.TenantId, []), image: adt(strata.types.Hash, [])).
derive $ReadBackupRequest :: [eq, cmp].
type $ReadBackupResponse :: ReadBackupResponse(content: bytes).
type $ReadBackupError :: NotFound(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])).
derive $ReadBackupError :: [eq, cmp].

type $RemoveExpiredBackupsRequest :: RemoveExpiredBackupsRequest(now: adt(strata.types.Timestamp, [])).
derive $RemoveExpiredBackupsRequest :: [eq, cmp].
type $RemoveExpiredBackupsResponse :: RemoveExpiredBackupsResponse(removed: u64).
derive $RemoveExpiredBackupsResponse :: [eq, cmp].
type $RemoveExpiredBackupsError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $RemoveExpiredBackupsError :: [eq, cmp].

type $ReceiveInboundWebhookRequest :: ReceiveInboundWebhookRequest(tenant: adt(strata.types.TenantId, []), endpoint: str, body: bytes, signature: bytes, event_id: str, timestamp: adt(strata.types.Timestamp, [])).
type $ReceiveInboundWebhookResponse :: ReceiveInboundWebhookResponse(run: option(adt(strata.types.RunId, []))).
derive $ReceiveInboundWebhookResponse :: [eq, cmp].
type $ReceiveInboundWebhookError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | StaleDelivery(v: adt(strata.types.ApiError, [])) | TooLarge(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ReceiveInboundWebhookError :: [eq, cmp].

type $ListWebhookDeliveriesRequest :: ListWebhookDeliveriesRequest(tenant: adt(strata.types.TenantId, []), cursor: option(str), limit: option(u32)).
derive $ListWebhookDeliveriesRequest :: [eq, cmp].
type $ListWebhookDeliveriesResponse :: ListWebhookDeliveriesResponse(deliveries: array(adt(strata.types.WebhookDelivery, [])), next: option(str)).
derive $ListWebhookDeliveriesResponse :: [eq, cmp].
type $ListWebhookDeliveriesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListWebhookDeliveriesError :: [eq, cmp].

type $IndexRecordRequest :: IndexRecordRequest(tenant: adt(strata.types.TenantId, []), event: adt(strata.types.DomainEvent, [])).
type $IndexRecordResponse :: IndexRecordResponse().
derive $IndexRecordResponse :: [eq, cmp].
type $IndexRecordError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $IndexRecordError :: [eq, cmp].

type $SearchRequest :: SearchRequest(host: adt(strata.types.Host, []), query: str, objects: option(str), cursor: option(str), limit: option(u32)).
derive $SearchRequest :: [eq, cmp].
type $SearchResponse :: SearchResponse(hits: array(adt(strata.types.SearchFound, [])), next: option(str), examined: u32, revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, [])).
derive $SearchResponse :: [eq, cmp].
type $SearchError :: NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.StoreError, [])).
derive $SearchError :: [eq, cmp].

type $IssueSubmissionTokenRequest :: IssueSubmissionTokenRequest(host: adt(strata.types.Host, []), form: adt(strata.types.FormId, [])).
derive $IssueSubmissionTokenRequest :: [eq, cmp].
type $IssueSubmissionTokenResponse :: IssueSubmissionTokenResponse(token: adt(strata.types.Secret, [])).
type $IssueSubmissionTokenError :: NotFound(v: adt(strata.types.ApiError, [])).
derive $IssueSubmissionTokenError :: [eq, cmp].

type $SubmitFormRequest :: SubmitFormRequest(host: adt(strata.types.Host, []), form: adt(strata.types.FormId, []), token: adt(strata.types.Secret, []), values: adt(strata.types.ValueMap, [])).
type $SubmitFormResponse :: SubmitFormResponse(submission: adt(strata.types.SubmissionId, [])).
derive $SubmitFormResponse :: [eq, cmp].
type $SubmitFormError :: Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $SubmitFormError :: [eq, cmp].

type $ImportRecordsRequest :: ImportRecordsRequest(tenant: adt(strata.types.TenantId, []), archive: adt(strata.types.ArchiveRef, [])).
derive $ImportRecordsRequest :: [eq, cmp].
type $ImportRecordsResponse :: ImportRecordsResponse(report: adt(strata.types.MappingReport, [])).
derive $ImportRecordsResponse :: [eq, cmp].
type $ImportRecordsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ImportRecordsError :: [eq, cmp].

type $ExportFormSubmissionsRequest :: ExportFormSubmissionsRequest(tenant: adt(strata.types.TenantId, []), form: adt(strata.types.FormId, [])).
derive $ExportFormSubmissionsRequest :: [eq, cmp].
type $ExportFormSubmissionsResponse :: ExportFormSubmissionsResponse(document: bytes).
type $ExportFormSubmissionsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ExportFormSubmissionsError :: [eq, cmp].

type $BuildArchiveManifestRequest :: BuildArchiveManifestRequest(tenant: adt(strata.types.TenantId, [])).
derive $BuildArchiveManifestRequest :: [eq, cmp].
type $BuildArchiveManifestResponse :: BuildArchiveManifestResponse(manifest: adt(strata.types.ArchiveManifest, [])).
derive $BuildArchiveManifestResponse :: [eq, cmp].
type $BuildArchiveManifestError :: .

type $SubscribeNotificationsRequest :: SubscribeNotificationsRequest(tenant: adt(strata.types.TenantId, []), topic: str, delivery: str).
derive $SubscribeNotificationsRequest :: [eq, cmp].
type $SubscribeNotificationsResponse :: SubscribeNotificationsResponse(subscription: str).
derive $SubscribeNotificationsResponse :: [eq, cmp].
type $SubscribeNotificationsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SubscribeNotificationsError :: [eq, cmp].

type $ListInboxRequest :: ListInboxRequest(cursor: option(str), state: option(adt(strata.types.NoticeState, [])), topic: option(str), limit: option(u32)).
derive $ListInboxRequest :: [eq, cmp].
type $ListInboxResponse :: ListInboxResponse(notices: array(adt(strata.types.InboxNotice, [])), next: option(str), unread: u32).
derive $ListInboxResponse :: [eq, cmp].
type $ListInboxError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $ListInboxError :: [eq, cmp].

type $SendNoticeRequest :: SendNoticeRequest(tenant: adt(strata.types.TenantId, []), recipient: adt(strata.types.PrincipalId, []), topic: adt(strata.types.InboxTopic, []), category: adt(strata.types.MessageCategoryId, []), template: adt(strata.types.TemplateId, []), values: option(adt(strata.types.ValueMap, [])), idempotency_key: str, reference: option(adt(strata.types.SendReference, []))).
derive $SendNoticeRequest :: [eq, cmp].
type $SendNoticeResponse :: SendNoticeResponse().
derive $SendNoticeResponse :: [eq, cmp].
type $SendNoticeError :: .

type $CountUsageRequest :: CountUsageRequest(tenant: adt(strata.types.TenantId, []), period: str).
derive $CountUsageRequest :: [eq, cmp].
type $CountUsageResponse :: CountUsageResponse(usage: array(adt(strata.types.UsageCount, []))).
derive $CountUsageResponse :: [eq, cmp].
type $CountUsageError :: .

type $ExportUsageRequest :: ExportUsageRequest(tenant: adt(strata.types.TenantId, []), period: str).
derive $ExportUsageRequest :: [eq, cmp].
type $ExportUsageResponse :: ExportUsageResponse(document: bytes, signature: bytes).
type $ExportUsageError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ExportUsageError :: [eq, cmp].

type $ShowStatusRequest :: ShowStatusRequest().
derive $ShowStatusRequest :: [eq, cmp].
type $ShowStatusResponse :: ShowStatusResponse(page: adt(strata.types.HtmlPage, [])).
derive $ShowStatusResponse :: [eq, cmp].
type $ShowStatusError :: .

type $ShowChangelogRequest :: ShowChangelogRequest().
derive $ShowChangelogRequest :: [eq, cmp].
type $ShowChangelogResponse :: ShowChangelogResponse(entries: array(adt(strata.types.ChangelogEntry, []))).
derive $ShowChangelogResponse :: [eq, cmp].
type $ShowChangelogError :: .

type $ShowServiceObjectivesRequest :: ShowServiceObjectivesRequest(month: option(str)).
derive $ShowServiceObjectivesRequest :: [eq, cmp].
type $ShowServiceObjectivesResponse :: ShowServiceObjectivesResponse(objectives: array(adt(strata.types.ValueMap, []))).
derive $ShowServiceObjectivesResponse :: [eq, cmp].
type $ShowServiceObjectivesError :: .

type $PostTurnRequest :: PostTurnRequest(conversation: adt(strata.types.ConversationId, []), message: str, context: option(adt(strata.types.ValueMap, []))).
derive $PostTurnRequest :: [eq, cmp].
type $PostTurnResponse :: PostTurnResponse(turn: adt(strata.types.TurnId, [])).
derive $PostTurnResponse :: [eq, cmp].
type $PostTurnError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $PostTurnError :: [eq, cmp].

type $StreamReplyRequest :: StreamReplyRequest(conversation: adt(strata.types.ConversationId, []), after: option(u64)).
derive $StreamReplyRequest :: [eq, cmp].
type $StreamReplyResponse :: StreamReplyResponse(stream: adt(strata.types.EventStream, [])).
derive $StreamReplyResponse :: [eq, cmp].
type $StreamReplyError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $StreamReplyError :: [eq, cmp].

type $CancelTurnRequest :: CancelTurnRequest(turn: adt(strata.types.TurnId, [])).
derive $CancelTurnRequest :: [eq, cmp].
type $CancelTurnResponse :: CancelTurnResponse().
derive $CancelTurnResponse :: [eq, cmp].
type $CancelTurnError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $CancelTurnError :: [eq, cmp].

type $GetPendingActionRequest :: GetPendingActionRequest(pending: adt(strata.types.PendingId, [])).
derive $GetPendingActionRequest :: [eq, cmp].
type $GetPendingActionResponse :: GetPendingActionResponse(preview: adt(strata.types.ActionPreview, [])).
derive $GetPendingActionResponse :: [eq, cmp].
type $GetPendingActionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $GetPendingActionError :: [eq, cmp].

type $ConfirmPendingActionRequest :: ConfirmPendingActionRequest(pending: adt(strata.types.PendingId, []), preview_hash: adt(strata.types.Hash, [])).
derive $ConfirmPendingActionRequest :: [eq, cmp].
type $ConfirmPendingActionResponse :: ConfirmPendingActionResponse(result: adt(strata.types.OperationResult, [])).
derive $ConfirmPendingActionResponse :: [eq, cmp].
type $ConfirmPendingActionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $ConfirmPendingActionError :: [eq, cmp].

type $CancelPendingActionRequest :: CancelPendingActionRequest(pending: adt(strata.types.PendingId, [])).
derive $CancelPendingActionRequest :: [eq, cmp].
type $CancelPendingActionResponse :: CancelPendingActionResponse().
derive $CancelPendingActionResponse :: [eq, cmp].
type $CancelPendingActionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $CancelPendingActionError :: [eq, cmp].

type $UndoTurnRequest :: UndoTurnRequest(turn: adt(strata.types.TurnId, [])).
derive $UndoTurnRequest :: [eq, cmp].
type $UndoTurnResponse :: UndoTurnResponse(pending: adt(strata.types.PendingId, [])).
derive $UndoTurnResponse :: [eq, cmp].
type $UndoTurnError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $UndoTurnError :: [eq, cmp].

type $GetConversationRequest :: GetConversationRequest(conversation: adt(strata.types.ConversationId, [])).
derive $GetConversationRequest :: [eq, cmp].
type $GetConversationResponse :: GetConversationResponse(turns: array(adt(strata.types.TurnId, []))).
derive $GetConversationResponse :: [eq, cmp].
type $GetConversationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $GetConversationError :: [eq, cmp].

type $DeleteConversationRequest :: DeleteConversationRequest(conversation: adt(strata.types.ConversationId, [])).
derive $DeleteConversationRequest :: [eq, cmp].
type $DeleteConversationResponse :: DeleteConversationResponse().
derive $DeleteConversationResponse :: [eq, cmp].
type $DeleteConversationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $DeleteConversationError :: [eq, cmp].

type $GenerateReplyRequest :: GenerateReplyRequest(messages: array(str), operations: array(adt(strata.types.OperationEntry, [])), stream: bool).
derive $GenerateReplyRequest :: [eq, cmp].
type $GenerateReplyResponse :: GenerateReplyResponse(reply: str, usage: adt(strata.types.ModelUsage, [])).
derive $GenerateReplyResponse :: [eq, cmp].
type $GenerateReplyError :: ProviderUnavailable() | Refused().
derive $GenerateReplyError :: [eq, cmp].

type $ReportModelUsageRequest :: ReportModelUsageRequest(request: adt(strata.types.RequestId, [])).
derive $ReportModelUsageRequest :: [eq, cmp].
type $ReportModelUsageResponse :: ReportModelUsageResponse(usage: adt(strata.types.ModelUsage, [])).
derive $ReportModelUsageResponse :: [eq, cmp].
type $ReportModelUsageError :: UnknownRequest().
derive $ReportModelUsageError :: [eq, cmp].

type $SaveRecordEditRequest :: SaveRecordEditRequest(record: adt(strata.types.RecordId, []), expected_version: u64, fields: adt(strata.types.ValueMap, [])).
derive $SaveRecordEditRequest :: [eq, cmp].
type $SaveRecordEditResponse :: SaveRecordEditResponse(version: u64).
derive $SaveRecordEditResponse :: [eq, cmp].
type $SaveRecordEditError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $SaveRecordEditError :: [eq, cmp].

type $AnnouncePresenceRequest :: AnnouncePresenceRequest(record: adt(strata.types.RecordId, [])).
derive $AnnouncePresenceRequest :: [eq, cmp].
type $AnnouncePresenceResponse :: AnnouncePresenceResponse(others: array(adt(strata.types.DisplayName, []))).
derive $AnnouncePresenceResponse :: [eq, cmp].
type $AnnouncePresenceError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $AnnouncePresenceError :: [eq, cmp].

type $OpenOperatorConsoleRequest :: OpenOperatorConsoleRequest(tenant: adt(strata.types.TenantId, []), grant: adt(strata.types.GrantId, [])).
derive $OpenOperatorConsoleRequest :: [eq, cmp].
type $OpenOperatorConsoleResponse :: OpenOperatorConsoleResponse(session: adt(strata.types.SessionId, [])).
derive $OpenOperatorConsoleResponse :: [eq, cmp].
type $OpenOperatorConsoleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | GrantInvalid(v: adt(strata.types.ApiError, [])).
derive $OpenOperatorConsoleError :: [eq, cmp].

type $UploadFileRequest :: UploadFileRequest(tenant: adt(strata.types.TenantId, []), content: bytes, declared_type: str, name: str).
type $UploadFileResponse :: UploadFileResponse(file: adt(strata.types.Hash, []), state: str).
derive $UploadFileResponse :: [eq, cmp].
type $UploadFileError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TooLarge(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $UploadFileError :: [eq, cmp].

type $ScanUploadRequest :: ScanUploadRequest(tenant: adt(strata.types.TenantId, []), file: adt(strata.types.Hash, [])).
derive $ScanUploadRequest :: [eq, cmp].
type $ScanUploadResponse :: ScanUploadResponse(clean: bool, media_type: str, renditions: array(adt(strata.types.Hash, []))).
derive $ScanUploadResponse :: [eq, cmp].
type $ScanUploadError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ScanUploadError :: [eq, cmp].

type $DeliverFileRequest :: DeliverFileRequest(file_host: adt(strata.types.Host, []), file: str, expires: str, scope: str, signature: str).
derive $DeliverFileRequest :: [eq, cmp].
type $DeliverFileResponse :: DeliverFileResponse(content: bytes, media_type: str).
type $DeliverFileError :: NotFound(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $DeliverFileError :: [eq, cmp].

type $CallExternalAddressRequest :: CallExternalAddressRequest(tenant: adt(strata.types.TenantId, []), method: str, target: adt(strata.types.Url, []), headers: adt(strata.types.ValueMap, []), body: option(bytes), idempotency_key: option(str), max_bytes: u64).
type $CallExternalAddressResponse :: CallExternalAddressResponse(status: u16, headers: adt(strata.types.ValueMap, []), body: bytes).
type $CallExternalAddressError :: AddressRefused() | RedirectRefused() | TooLarge() | Unreachable().
derive $CallExternalAddressError :: [eq, cmp].

type $FetchProviderMetadataRequest :: FetchProviderMetadataRequest(provider: adt(strata.types.ProviderId, [])).
derive $FetchProviderMetadataRequest :: [eq, cmp].
type $FetchProviderMetadataResponse :: FetchProviderMetadataResponse(metadata: bytes).
type $FetchProviderMetadataError :: AddressRefused().
derive $FetchProviderMetadataError :: [eq, cmp].

type $IssueAccessGrantRequest :: IssueAccessGrantRequest(tenant: adt(strata.types.TenantId, []), grantee: adt(strata.types.PrincipalId, []), scope: array(str), expires_at: adt(strata.types.Timestamp, []), purpose: str).
derive $IssueAccessGrantRequest :: [eq, cmp].
type $IssueAccessGrantResponse :: IssueAccessGrantResponse(grant: adt(strata.types.GrantId, [])).
derive $IssueAccessGrantResponse :: [eq, cmp].
type $IssueAccessGrantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | ExpiryInvalid(v: adt(strata.types.ApiError, [])) | GranteeNotStaff(v: adt(strata.types.ApiError, [])) | PurposeMissing(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $IssueAccessGrantError :: [eq, cmp].

type $WithdrawAccessGrantRequest :: WithdrawAccessGrantRequest(tenant: adt(strata.types.TenantId, []), grant: adt(strata.types.GrantId, [])).
derive $WithdrawAccessGrantRequest :: [eq, cmp].
type $WithdrawAccessGrantResponse :: WithdrawAccessGrantResponse().
derive $WithdrawAccessGrantResponse :: [eq, cmp].
type $WithdrawAccessGrantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $WithdrawAccessGrantError :: [eq, cmp].

type $ExportSubjectDataRequest :: ExportSubjectDataRequest(tenant: adt(strata.types.TenantId, []), principal: option(adt(strata.types.PrincipalId, []))).
derive $ExportSubjectDataRequest :: [eq, cmp].
type $ExportSubjectDataResponse :: ExportSubjectDataResponse(export: adt(strata.types.ArchiveRef, []), state: str, expires_at: adt(strata.types.Timestamp, [])).
derive $ExportSubjectDataResponse :: [eq, cmp].
type $ExportSubjectDataError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ExportSubjectDataError :: [eq, cmp].

type $RectifySubjectFieldRequest :: RectifySubjectFieldRequest(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), record: adt(strata.types.RecordId, []), field: str, value: str).
derive $RectifySubjectFieldRequest :: [eq, cmp].
type $RectifySubjectFieldResponse :: RectifySubjectFieldResponse(version: u64).
derive $RectifySubjectFieldResponse :: [eq, cmp].
type $RectifySubjectFieldError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RectifySubjectFieldError :: [eq, cmp].

type $RestrictSubjectRequest :: RestrictSubjectRequest(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), reason: str).
derive $RestrictSubjectRequest :: [eq, cmp].
type $RestrictSubjectResponse :: RestrictSubjectResponse().
derive $RestrictSubjectResponse :: [eq, cmp].
type $RestrictSubjectError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RestrictSubjectError :: [eq, cmp].

type $EraseSubjectRequest :: EraseSubjectRequest(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, [])).
derive $EraseSubjectRequest :: [eq, cmp].
type $EraseSubjectResponse :: EraseSubjectResponse(receipt: adt(strata.types.ErasureReceipt, [])).
derive $EraseSubjectResponse :: [eq, cmp].
type $EraseSubjectError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $EraseSubjectError :: [eq, cmp].

type $GetProcessingRecordRequest :: GetProcessingRecordRequest(tenant: adt(strata.types.TenantId, [])).
derive $GetProcessingRecordRequest :: [eq, cmp].
type $GetProcessingRecordResponse :: GetProcessingRecordResponse(record: adt(strata.types.ValueMap, [])).
derive $GetProcessingRecordResponse :: [eq, cmp].
type $GetProcessingRecordError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $GetProcessingRecordError :: [eq, cmp].

type $PlaceLegalHoldRequest :: PlaceLegalHoldRequest(tenant: adt(strata.types.TenantId, []), subject: option(adt(strata.types.PrincipalId, [])), object: option(adt(strata.types.ObjectTypeId, [])), reason: str).
derive $PlaceLegalHoldRequest :: [eq, cmp].
type $PlaceLegalHoldResponse :: PlaceLegalHoldResponse(hold: adt(strata.types.HoldId, [])).
derive $PlaceLegalHoldResponse :: [eq, cmp].
type $PlaceLegalHoldError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $PlaceLegalHoldError :: [eq, cmp].

type $DefineTokenRequest :: DefineTokenRequest(tenant: adt(strata.types.TenantId, []), name: str, expression: adt(strata.types.Expression, []), fallback: str).
derive $DefineTokenRequest :: [eq, cmp].
type $DefineTokenResponse :: DefineTokenResponse(version: u64).
derive $DefineTokenResponse :: [eq, cmp].
type $DefineTokenError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DefineTokenError :: [eq, cmp].

type $RemoveTokenRequest :: RemoveTokenRequest(tenant: adt(strata.types.TenantId, []), name: str).
derive $RemoveTokenRequest :: [eq, cmp].
type $RemoveTokenResponse :: RemoveTokenResponse().
derive $RemoveTokenResponse :: [eq, cmp].
type $RemoveTokenError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveTokenError :: [eq, cmp].

type $EvaluateTokenRequest :: EvaluateTokenRequest(state: adt(strata.types.State, []), name: str, record: adt(strata.types.Record, []), context: adt(strata.types.Context, [])).
type $EvaluateTokenResponse :: EvaluateTokenResponse(value: str, reads: array(adt(strata.types.RecordId, []))).
derive $EvaluateTokenResponse :: [eq, cmp].
type $EvaluateTokenError :: .

type $DefineMailTemplateRequest :: DefineMailTemplateRequest(tenant: adt(strata.types.TenantId, []), template: adt(strata.types.TemplateId, []), subject: str, body: adt(strata.types.StructuredBlocks, [])).
derive $DefineMailTemplateRequest :: [eq, cmp].
type $DefineMailTemplateResponse :: DefineMailTemplateResponse(version: u64).
derive $DefineMailTemplateResponse :: [eq, cmp].
type $DefineMailTemplateError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DefineMailTemplateError :: [eq, cmp].

type $RenderMessageRequest :: RenderMessageRequest(tenant: adt(strata.types.TenantId, []), template: adt(strata.types.TemplateId, []), recipient: adt(strata.types.EmailAddress, [])).
derive $RenderMessageRequest :: [eq, cmp].
type $RenderMessageResponse :: RenderMessageResponse(html: str, text: str).
derive $RenderMessageResponse :: [eq, cmp].
type $RenderMessageError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $RenderMessageError :: [eq, cmp].

type $ProveSenderDomainRequest :: ProveSenderDomainRequest(tenant: adt(strata.types.TenantId, []), domain: adt(strata.types.Domain, [])).
derive $ProveSenderDomainRequest :: [eq, cmp].
type $ProveSenderDomainResponse :: ProveSenderDomainResponse(state: adt(strata.types.DomainState, [])).
derive $ProveSenderDomainResponse :: [eq, cmp].
type $ProveSenderDomainError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ProveSenderDomainError :: [eq, cmp].

type $ListMailMessagesRequest :: ListMailMessagesRequest(tenant: adt(strata.types.TenantId, []), cursor: option(str), limit: option(u32), state: option(adt(strata.types.MessageState, [])), category: option(adt(strata.types.MessageCategoryId, [])), template: option(adt(strata.types.TemplateId, [])), reference: option(adt(strata.types.SendReference, [])), from: option(adt(strata.types.Timestamp, [])), until: option(adt(strata.types.Timestamp, []))).
derive $ListMailMessagesRequest :: [eq, cmp].
type $ListMailMessagesResponse :: ListMailMessagesResponse(messages: array(adt(strata.types.MailLogEntry, [])), next: option(str)).
derive $ListMailMessagesResponse :: [eq, cmp].
type $ListMailMessagesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListMailMessagesError :: [eq, cmp].

type $ManageSuppressionListRequest :: ManageSuppressionListRequest(tenant: adt(strata.types.TenantId, []), address: adt(strata.types.EmailAddress, []), action: str, category: option(str)).
derive $ManageSuppressionListRequest :: [eq, cmp].
type $ManageSuppressionListResponse :: ManageSuppressionListResponse().
derive $ManageSuppressionListResponse :: [eq, cmp].
type $ManageSuppressionListError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ManageSuppressionListError :: [eq, cmp].

type $CreateReleaseRequest :: CreateReleaseRequest(commit: str, digests: array(adt(strata.types.Hash, [])), classification: str).
derive $CreateReleaseRequest :: [eq, cmp].
type $CreateReleaseResponse :: CreateReleaseResponse(release: adt(strata.types.ReleaseId, [])).
derive $CreateReleaseResponse :: [eq, cmp].
type $CreateReleaseError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $CreateReleaseError :: [eq, cmp].

type $PromoteReleaseRequest :: PromoteReleaseRequest(release: adt(strata.types.ReleaseId, []), to: adt(strata.types.EnvironmentId, [])).
derive $PromoteReleaseRequest :: [eq, cmp].
type $PromoteReleaseResponse :: PromoteReleaseResponse(state: adt(strata.types.ReleaseState, [])).
derive $PromoteReleaseResponse :: [eq, cmp].
type $PromoteReleaseError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])).
derive $PromoteReleaseError :: [eq, cmp].

type $SwitchColourRequest :: SwitchColourRequest(release: adt(strata.types.ReleaseId, []), component: str).
derive $SwitchColourRequest :: [eq, cmp].
type $SwitchColourResponse :: SwitchColourResponse(live: adt(strata.types.ColourId, [])).
derive $SwitchColourResponse :: [eq, cmp].
type $SwitchColourError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $SwitchColourError :: [eq, cmp].

type $SwitchBackRequest :: SwitchBackRequest(component: str).
derive $SwitchBackRequest :: [eq, cmp].
type $SwitchBackResponse :: SwitchBackResponse(live: adt(strata.types.ColourId, [])).
derive $SwitchBackResponse :: [eq, cmp].
type $SwitchBackError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $SwitchBackError :: [eq, cmp].

type $ReportDriftRequest :: ReportDriftRequest(environment: adt(strata.types.EnvironmentId, [])).
derive $ReportDriftRequest :: [eq, cmp].
type $ReportDriftResponse :: ReportDriftResponse(differences: array(str)).
derive $ReportDriftResponse :: [eq, cmp].
type $ReportDriftError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $ReportDriftError :: [eq, cmp].

type $SetListenerRuleRequest :: SetListenerRuleRequest(component: str, live: adt(strata.types.ColourId, []), canary_share: u8).
derive $SetListenerRuleRequest :: [eq, cmp].
type $SetListenerRuleResponse :: SetListenerRuleResponse().
derive $SetListenerRuleResponse :: [eq, cmp].
type $SetListenerRuleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SetListenerRuleError :: [eq, cmp].

type $PreviewMigrationRequest :: PreviewMigrationRequest(tenant: adt(strata.types.TenantId, []), changes: array(adt(strata.types.SchemaChange, []))).
type $PreviewMigrationResponse :: PreviewMigrationResponse(plan: adt(strata.types.MigrationPlan, [])).
type $PreviewMigrationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $PreviewMigrationError :: [eq, cmp].

type $StartMigrationRunRequest :: StartMigrationRunRequest(tenant: adt(strata.types.TenantId, []), preview: adt(strata.types.Hash, [])).
derive $StartMigrationRunRequest :: [eq, cmp].
type $StartMigrationRunResponse :: StartMigrationRunResponse(run: adt(strata.types.MigrationId, [])).
derive $StartMigrationRunResponse :: [eq, cmp].
type $StartMigrationRunError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $StartMigrationRunError :: [eq, cmp].

type $RunMigrationBatchRequest :: RunMigrationBatchRequest(run: adt(strata.types.MigrationId, [])).
derive $RunMigrationBatchRequest :: [eq, cmp].
type $RunMigrationBatchResponse :: RunMigrationBatchResponse(cursor: str, state: adt(strata.types.MigrationState, [])).
derive $RunMigrationBatchResponse :: [eq, cmp].
type $RunMigrationBatchError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $RunMigrationBatchError :: [eq, cmp].

type $StopMigrationRunRequest :: StopMigrationRunRequest(run: adt(strata.types.MigrationId, [])).
derive $StopMigrationRunRequest :: [eq, cmp].
type $StopMigrationRunResponse :: StopMigrationRunResponse(cursor: str).
derive $StopMigrationRunResponse :: [eq, cmp].
type $StopMigrationRunError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $StopMigrationRunError :: [eq, cmp].

type $MoveTenantRequest :: MoveTenantRequest(tenant: adt(strata.types.TenantId, []), target: adt(strata.types.PlacementId, [])).
derive $MoveTenantRequest :: [eq, cmp].
type $MoveTenantResponse :: MoveTenantResponse(move: adt(strata.types.MoveId, [])).
derive $MoveTenantResponse :: [eq, cmp].
type $MoveTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $MoveTenantError :: [eq, cmp].

type $SwitchPlacementRequest :: SwitchPlacementRequest(move: adt(strata.types.MoveId, [])).
derive $SwitchPlacementRequest :: [eq, cmp].
type $SwitchPlacementResponse :: SwitchPlacementResponse(placement: adt(strata.types.PlacementId, [])).
derive $SwitchPlacementResponse :: [eq, cmp].
type $SwitchPlacementError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $SwitchPlacementError :: [eq, cmp].

type $InstallBundleRequest :: InstallBundleRequest(tenant: adt(strata.types.TenantId, []), bundle: adt(strata.types.TenantBundle, []), dry_run: option(bool), idempotency_key: option(str)).
type $InstallBundleResponse :: InstallBundleResponse(schema_version: u64, projection: option(adt(strata.types.ProjectionSummary, []))).
derive $InstallBundleResponse :: [eq, cmp].
type $InstallBundleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | InvalidBundle() | InstallRefused(v: adt(strata.types.DomainError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).

type $ParseBundleRequest :: ParseBundleRequest(document: str).
derive $ParseBundleRequest :: [eq, cmp].
type $ParseBundleResponse :: ParseBundleResponse(bundle: adt(strata.types.TenantBundle, [])).
type $ParseBundleError :: InvalidBundle().
derive $ParseBundleError :: [eq, cmp].

type $ProposeTemplateUpgradeRequest :: ProposeTemplateUpgradeRequest(tenant: adt(strata.types.TenantId, []), template: adt(strata.types.TemplateId, []), version: str).
derive $ProposeTemplateUpgradeRequest :: [eq, cmp].
type $ProposeTemplateUpgradeResponse :: ProposeTemplateUpgradeResponse(proposal: adt(strata.types.ProposalId, [])).
derive $ProposeTemplateUpgradeResponse :: [eq, cmp].
type $ProposeTemplateUpgradeError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $ProposeTemplateUpgradeError :: [eq, cmp].

type $HashPasswordRequest :: HashPasswordRequest(password: adt(strata.types.Secret, [])).
type $HashPasswordResponse :: HashPasswordResponse(hash: adt(strata.types.Hash, [])).
derive $HashPasswordResponse :: [eq, cmp].
type $HashPasswordError :: Unavailable(v: adt(strata.types.ApiError, [])) | Internal(v: adt(strata.types.ApiError, [])).
derive $HashPasswordError :: [eq, cmp].

type $VerifyPasswordRequest :: VerifyPasswordRequest(password: adt(strata.types.Secret, []), stored: adt(strata.types.Hash, [])).
type $VerifyPasswordResponse :: VerifyPasswordResponse(matches: bool).
derive $VerifyPasswordResponse :: [eq, cmp].
type $VerifyPasswordError :: .

type $DrawRandomSecretRequest :: DrawRandomSecretRequest(bytes: u32).
derive $DrawRandomSecretRequest :: [eq, cmp].
type $DrawRandomSecretResponse :: DrawRandomSecretResponse(secret: adt(strata.types.Secret, [])).
type $DrawRandomSecretError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $DrawRandomSecretError :: [eq, cmp].

type $DigestClientSecretRequest :: DigestClientSecretRequest(secret: adt(strata.types.Secret, [])).
type $DigestClientSecretResponse :: DigestClientSecretResponse(digest: adt(strata.types.Hash, [])).
derive $DigestClientSecretResponse :: [eq, cmp].
type $DigestClientSecretError :: .

type $VerifyClientSecretRequest :: VerifyClientSecretRequest(secret: adt(strata.types.Secret, []), stored: adt(strata.types.Hash, [])).
type $VerifyClientSecretResponse :: VerifyClientSecretResponse(matches: bool).
derive $VerifyClientSecretResponse :: [eq, cmp].
type $VerifyClientSecretError :: .

type $IssueRequestTokenRequest :: IssueRequestTokenRequest(site: str, now: adt(strata.types.Timestamp, [])).
derive $IssueRequestTokenRequest :: [eq, cmp].
type $IssueRequestTokenResponse :: IssueRequestTokenResponse(token: adt(strata.types.Secret, [])).
type $IssueRequestTokenError :: .

type $CheckRequestTokenRequest :: CheckRequestTokenRequest(site: str, token: adt(strata.types.Secret, []), now: adt(strata.types.Timestamp, [])).
type $CheckRequestTokenResponse :: CheckRequestTokenResponse(valid: bool).
derive $CheckRequestTokenResponse :: [eq, cmp].
type $CheckRequestTokenError :: .

type $SetSessionCookieRequest :: SetSessionCookieRequest(token: adt(strata.types.Secret, []), max_age: i64).
type $SetSessionCookieResponse :: SetSessionCookieResponse(header: str).
derive $SetSessionCookieResponse :: [eq, cmp].
type $SetSessionCookieError :: .

type $CallInternalServiceRequest :: CallInternalServiceRequest(path: str, body: adt(strata.types.ValueMap, []), site: adt(strata.types.TenantId, []), correlation: adt(strata.types.CorrelationId, []), session: option(adt(strata.types.Secret, []))).
type $CallInternalServiceResponse :: CallInternalServiceResponse(reply: adt(strata.types.ValueMap, [])).
derive $CallInternalServiceResponse :: [eq, cmp].
type $CallInternalServiceError :: Unavailable(v: adt(strata.types.ApiError, [])) | ServiceError(v: adt(strata.types.ApiError, [])).
derive $CallInternalServiceError :: [eq, cmp].

type $OpenSqliteStoreRequest :: OpenSqliteStoreRequest(path: str, now: adt(strata.types.Timestamp, [])).
derive $OpenSqliteStoreRequest :: [eq, cmp].
type $OpenSqliteStoreResponse :: OpenSqliteStoreResponse(store: adt(strata.types.StoreHandle, [])).
derive $OpenSqliteStoreResponse :: [eq, cmp].
type $OpenSqliteStoreError :: Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $OpenSqliteStoreError :: [eq, cmp].

type $ParseMarkdownRequest :: ParseMarkdownRequest(source: str).
derive $ParseMarkdownRequest :: [eq, cmp].
type $ParseMarkdownResponse :: ParseMarkdownResponse(blocks: adt(strata.types.StructuredBlocks, [])).
derive $ParseMarkdownResponse :: [eq, cmp].
type $ParseMarkdownError :: .

type $HashBytesRequest :: HashBytesRequest(bytes: bytes).
type $HashBytesResponse :: HashBytesResponse(hash: adt(strata.types.Hash, [])).
derive $HashBytesResponse :: [eq, cmp].
type $HashBytesError :: .

type $TerminateTlsRequest :: TerminateTlsRequest(connection: bytes).
type $TerminateTlsResponse :: TerminateTlsResponse(stream: bytes).
type $TerminateTlsError :: HandshakeFailed(v: adt(strata.types.ApiError, [])).
derive $TerminateTlsError :: [eq, cmp].

type $RenderPageRequest :: RenderPageRequest(view: adt(strata.types.ViewData, [])).
type $RenderPageResponse :: RenderPageResponse(page: adt(strata.types.HtmlPage, [])).
derive $RenderPageResponse :: [eq, cmp].
type $RenderPageError :: .

type $SignAccessTokenRequest :: SignAccessTokenRequest(claims: adt(strata.types.ValueMap, []), key: adt(strata.types.KeyId, [])).
derive $SignAccessTokenRequest :: [eq, cmp].
type $SignAccessTokenResponse :: SignAccessTokenResponse(token: adt(strata.types.Secret, [])).
type $SignAccessTokenError :: .

type $VerifyAccessTokenRequest :: VerifyAccessTokenRequest(token: adt(strata.types.Secret, []), audience: str, now: adt(strata.types.Timestamp, [])).
type $VerifyAccessTokenResponse :: VerifyAccessTokenResponse(claims: adt(strata.types.ValueMap, [])).
derive $VerifyAccessTokenResponse :: [eq, cmp].
type $VerifyAccessTokenError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $VerifyAccessTokenError :: [eq, cmp].

type $VerifyIdentityTokenRequest :: VerifyIdentityTokenRequest(token: adt(strata.types.Secret, []), provider: adt(strata.types.ProviderId, []), nonce: adt(strata.types.Secret, []), now: adt(strata.types.Timestamp, [])).
type $VerifyIdentityTokenResponse :: VerifyIdentityTokenResponse(subject: adt(strata.types.ExternalSubject, []), email: option(adt(strata.types.EmailAddress, [])), email_verified: bool).
derive $VerifyIdentityTokenResponse :: [eq, cmp].
type $VerifyIdentityTokenError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $VerifyIdentityTokenError :: [eq, cmp].

type $VerifySamlAssertionRequest :: VerifySamlAssertionRequest(response: bytes, provider: adt(strata.types.ProviderId, [])).
type $VerifySamlAssertionResponse :: VerifySamlAssertionResponse(subject: adt(strata.types.ExternalSubject, []), attributes: adt(strata.types.ValueMap, [])).
derive $VerifySamlAssertionResponse :: [eq, cmp].
type $VerifySamlAssertionError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $VerifySamlAssertionError :: [eq, cmp].

type $VerifyPasskeyAssertionRequest :: VerifyPasskeyAssertionRequest(assertion: bytes, challenge: adt(strata.types.ChallengeId, []), host: adt(strata.types.Host, [])).
type $VerifyPasskeyAssertionResponse :: VerifyPasskeyAssertionResponse(credential: adt(strata.types.CredentialId, [])).
derive $VerifyPasskeyAssertionResponse :: [eq, cmp].
type $VerifyPasskeyAssertionError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $VerifyPasskeyAssertionError :: [eq, cmp].

type $VerifyOneTimeCodeRequest :: VerifyOneTimeCodeRequest(code: adt(strata.types.Secret, []), credential: adt(strata.types.CredentialId, []), now: adt(strata.types.Timestamp, [])).
type $VerifyOneTimeCodeResponse :: VerifyOneTimeCodeResponse(matches: bool).
derive $VerifyOneTimeCodeResponse :: [eq, cmp].
type $VerifyOneTimeCodeError :: .

type $SealFieldRequest :: SealFieldRequest(plaintext: bytes, key: adt(strata.types.KeyId, [])).
type $SealFieldResponse :: SealFieldResponse(sealed: bytes).
type $SealFieldError :: KeyDestroyed(v: adt(strata.types.StoreError, [])).
derive $SealFieldError :: [eq, cmp].

type $OpenFieldRequest :: OpenFieldRequest(sealed: bytes, key: adt(strata.types.KeyId, [])).
type $OpenFieldResponse :: OpenFieldResponse(plaintext: bytes).
type $OpenFieldError :: KeyDestroyed(v: adt(strata.types.StoreError, [])) | Tampered(v: adt(strata.types.StoreError, [])).
derive $OpenFieldError :: [eq, cmp].

type $SignWebhookBodyRequest :: SignWebhookBodyRequest(body: bytes, secret: adt(strata.types.Secret, []), timestamp: adt(strata.types.Timestamp, [])).
type $SignWebhookBodyResponse :: SignWebhookBodyResponse(signature: bytes).
type $SignWebhookBodyError :: .

type $VerifyWebhookSignatureRequest :: VerifyWebhookSignatureRequest(body: bytes, signature: bytes, secret: adt(strata.types.Secret, [])).
type $VerifyWebhookSignatureResponse :: VerifyWebhookSignatureResponse(valid: bool).
derive $VerifyWebhookSignatureResponse :: [eq, cmp].
type $VerifyWebhookSignatureError :: .

type $SendThroughMailProviderRequest :: SendThroughMailProviderRequest(message: bytes, idempotency_key: str).
type $SendThroughMailProviderResponse :: SendThroughMailProviderResponse(accepted: bool).
derive $SendThroughMailProviderResponse :: [eq, cmp].
type $SendThroughMailProviderError :: TemporaryRefusal() | PermanentRefusal().
derive $SendThroughMailProviderError :: [eq, cmp].

type $SignMailDkimRequest :: SignMailDkimRequest(message: bytes, domain: adt(strata.types.Domain, [])).
type $SignMailDkimResponse :: SignMailDkimResponse(signed: bytes).
type $SignMailDkimError :: .

type $OpenPostgresStoreRequest :: OpenPostgresStoreRequest(placement: adt(strata.types.PlacementId, []), tenant: adt(strata.types.TenantId, [])).
derive $OpenPostgresStoreRequest :: [eq, cmp].
type $OpenPostgresStoreResponse :: OpenPostgresStoreResponse(store: adt(strata.types.StoreHandle, [])).
derive $OpenPostgresStoreResponse :: [eq, cmp].
type $OpenPostgresStoreError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $OpenPostgresStoreError :: [eq, cmp].

type $JudgeOutboundAddressRequest :: JudgeOutboundAddressRequest(target: adt(strata.types.Url, [])).
derive $JudgeOutboundAddressRequest :: [eq, cmp].
type $JudgeOutboundAddressResponse :: JudgeOutboundAddressResponse(address: adt(strata.types.IpAddress, [])).
derive $JudgeOutboundAddressResponse :: [eq, cmp].
type $JudgeOutboundAddressError :: Refused().
derive $JudgeOutboundAddressError :: [eq, cmp].

type $PerformOutboundHttpRequest :: PerformOutboundHttpRequest(address: adt(strata.types.IpAddress, []), request: bytes, max_bytes: u64, attempt_key: str).
type $PerformOutboundHttpResponse :: PerformOutboundHttpResponse(response: bytes).
type $PerformOutboundHttpError :: TooLarge() | Unreachable().
derive $PerformOutboundHttpError :: [eq, cmp].

type $ScanContentRequest :: ScanContentRequest(content: bytes).
type $ScanContentResponse :: ScanContentResponse(clean: bool, media_type: str).
derive $ScanContentResponse :: [eq, cmp].
type $ScanContentError :: .

type $ProduceRenditionRequest :: ProduceRenditionRequest(content: bytes, rendition: str).
type $ProduceRenditionResponse :: ProduceRenditionResponse(result: bytes).
type $ProduceRenditionError :: TooLarge().
derive $ProduceRenditionError :: [eq, cmp].

type $IssueDomainCertificateRequest :: IssueDomainCertificateRequest(host: adt(strata.types.Host, [])).
derive $IssueDomainCertificateRequest :: [eq, cmp].
type $IssueDomainCertificateResponse :: IssueDomainCertificateResponse(certificate_state: adt(strata.types.CertificateState, [])).
derive $IssueDomainCertificateResponse :: [eq, cmp].
type $IssueDomainCertificateError :: Refused().
derive $IssueDomainCertificateError :: [eq, cmp].

type $ReadFrontPageRequest :: ReadFrontPageRequest().
derive $ReadFrontPageRequest :: [eq, cmp].
type $ReadFrontPageResponse :: ReadFrontPageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.FrontPageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadFrontPageError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadFrontPageError :: [eq, cmp].

type $ReadArticlePageRequest :: ReadArticlePageRequest(slug: str).
derive $ReadArticlePageRequest :: [eq, cmp].
type $ReadArticlePageResponse :: ReadArticlePageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.ArticlePageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadArticlePageError :: NotFound(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadArticlePageError :: [eq, cmp].

type $ReadTopicsPageRequest :: ReadTopicsPageRequest().
derive $ReadTopicsPageRequest :: [eq, cmp].
type $ReadTopicsPageResponse :: ReadTopicsPageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.TopicsPageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadTopicsPageError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadTopicsPageError :: [eq, cmp].

type $ReadTopicPageRequest :: ReadTopicPageRequest(slug: str).
derive $ReadTopicPageRequest :: [eq, cmp].
type $ReadTopicPageResponse :: ReadTopicPageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.TopicPageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadTopicPageError :: NotFound(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadTopicPageError :: [eq, cmp].

type $ReadAuthorsPageRequest :: ReadAuthorsPageRequest().
derive $ReadAuthorsPageRequest :: [eq, cmp].
type $ReadAuthorsPageResponse :: ReadAuthorsPageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.AuthorsPageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadAuthorsPageError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadAuthorsPageError :: [eq, cmp].

type $ReadAuthorPageRequest :: ReadAuthorPageRequest(slug: str).
derive $ReadAuthorPageRequest :: [eq, cmp].
type $ReadAuthorPageResponse :: ReadAuthorPageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.AuthorPageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadAuthorPageError :: NotFound(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadAuthorPageError :: [eq, cmp].

type $ReadSearchPageRequest :: ReadSearchPageRequest(q: option(str)).
derive $ReadSearchPageRequest :: [eq, cmp].
type $ReadSearchPageResponse :: ReadSearchPageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.SearchPageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, []), q: option(str)).
type $ReadSearchPageError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadSearchPageError :: [eq, cmp].

type $ReadAboutPageRequest :: ReadAboutPageRequest().
derive $ReadAboutPageRequest :: [eq, cmp].
type $ReadAboutPageResponse :: ReadAboutPageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.AboutPageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadAboutPageError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadAboutPageError :: [eq, cmp].

type $ReadMissingPageRequest :: ReadMissingPageRequest(missing: str).
derive $ReadMissingPageRequest :: [eq, cmp].
type $ReadMissingPageResponse :: ReadMissingPageResponse(path: str).
derive $ReadMissingPageResponse :: [eq, cmp].
type $ReadMissingPageError :: NotFound(v: adt(strata.types.ApiError, [])).
derive $ReadMissingPageError :: [eq, cmp].

type $ReadSignInViewRequest :: ReadSignInViewRequest(next: option(str)).
derive $ReadSignInViewRequest :: [eq, cmp].
type $ReadSignInViewResponse :: ReadSignInViewResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.SitePageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadSignInViewError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadSignInViewError :: [eq, cmp].

type $ReadDeskViewRequest :: ReadDeskViewRequest().
derive $ReadDeskViewRequest :: [eq, cmp].
type $ReadDeskViewResponse :: ReadDeskViewResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.DeskPageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, []), articles: array(adt(strata.types.DeskArticle, []))).
type $ReadDeskViewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadDeskViewError :: [eq, cmp].

type $ReadNewArticleViewRequest :: ReadNewArticleViewRequest(rules: option(str)).
derive $ReadNewArticleViewRequest :: [eq, cmp].
type $ReadNewArticleViewResponse :: ReadNewArticleViewResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.NewArticlePageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, []), topics: array(adt(strata.types.OptionChoice, [])), authors: array(adt(strata.types.OptionChoice, [])), record_rules: option(map(str, adt(strata.types.EditorRecordRules, [])))).
type $ReadNewArticleViewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadNewArticleViewError :: [eq, cmp].

type $ReadEditArticleViewRequest :: ReadEditArticleViewRequest(slug: str, rules: option(str)).
derive $ReadEditArticleViewRequest :: [eq, cmp].
type $ReadEditArticleViewResponse :: ReadEditArticleViewResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.EditArticlePageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, []), article_id: adt(strata.types.RecordId, []), article_version: u64, topics: array(adt(strata.types.OptionChoice, [])), authors: array(adt(strata.types.OptionChoice, [])), record_rules: option(map(str, adt(strata.types.EditorRecordRules, [])))).
type $ReadEditArticleViewError :: NotFound(v: adt(strata.types.ApiError, [])) | Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadEditArticleViewError :: [eq, cmp].

type $ReadSettingsViewRequest :: ReadSettingsViewRequest().
derive $ReadSettingsViewRequest :: [eq, cmp].
type $ReadSettingsViewResponse :: ReadSettingsViewResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.SitePageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, []), publication_id: adt(strata.types.RecordId, []), publication_version: u64, accents: array(str), papers: array(str)).
type $ReadSettingsViewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadSettingsViewError :: [eq, cmp].

type $ReadSettingsPageRequest :: ReadSettingsPageRequest().
derive $ReadSettingsPageRequest :: [eq, cmp].
type $ReadSettingsPageResponse :: ReadSettingsPageResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.SitePageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadSettingsPageError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadSettingsPageError :: [eq, cmp].

type $ReadLabViewRequest :: ReadLabViewRequest().
derive $ReadLabViewRequest :: [eq, cmp].
type $ReadLabViewResponse :: ReadLabViewResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.SitePageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadLabViewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadLabViewError :: [eq, cmp].

type $ReadReportsViewRequest :: ReadReportsViewRequest().
derive $ReadReportsViewRequest :: [eq, cmp].
type $ReadReportsViewResponse :: ReadReportsViewResponse(view: str, title: str, path: str, params: adt(strata.types.Json, []), data: adt(strata.types.SitePageData, []), depends_on: array(str), people: option(map(str, adt(strata.types.PersonEntry, []))), revision: adt(strata.types.StateRevision, []), schema_version: adt(strata.types.SchemaVersion, []), theme: adt(strata.types.ViewTheme, [])).
type $ReadReportsViewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadReportsViewError :: [eq, cmp].

type $ReadReportSummariesRequest :: ReadReportSummariesRequest().
derive $ReadReportSummariesRequest :: [eq, cmp].
type $ReadReportSummariesResponse :: ReadReportSummariesResponse(tenant: str, revision: u64, schema_version: u64, summaries: adt(strata.types.Json, []), may_recount: bool).
type $ReadReportSummariesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadReportSummariesError :: [eq, cmp].

type $RunReportAggregateRequest :: RunReportAggregateRequest(query: str, aggregate: str).
derive $RunReportAggregateRequest :: [eq, cmp].
type $RunReportAggregateResponse :: RunReportAggregateResponse(ok: bool, result: option(adt(strata.types.Json, [])), error: option(adt(strata.types.Json, [])), millis: adt(strata.types.Json, []), plan: array(str)).
type $RunReportAggregateError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $RunReportAggregateError :: [eq, cmp].

type $RecountReportSummaryRequest :: RecountReportSummaryRequest(query: str, aggregate: str).
derive $RecountReportSummaryRequest :: [eq, cmp].
type $RecountReportSummaryResponse :: RecountReportSummaryResponse(key: str, equal: bool, ready: bool, examined: u64, revision: u64, millis: u64, groups: u64, differences: u64, independent: u64, shown: adt(strata.types.Json, [])).
type $RecountReportSummaryError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $RecountReportSummaryError :: [eq, cmp].

type $SignInAtSiteRequest :: SignInAtSiteRequest(login: str, password: str).
derive $SignInAtSiteRequest :: [eq, cmp].
type $SignInAtSiteResponse :: SignInAtSiteResponse(session: adt(strata.types.SessionView, []), state: adt(strata.types.SessionState, [])).
type $SignInAtSiteError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $SignInAtSiteError :: [eq, cmp].

type $SignOutOfSiteRequest :: SignOutOfSiteRequest().
derive $SignOutOfSiteRequest :: [eq, cmp].
type $SignOutOfSiteResponse :: SignOutOfSiteResponse(session: adt(strata.types.SessionView, []), state: adt(strata.types.SessionState, [])).
type $SignOutOfSiteError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $SignOutOfSiteError :: [eq, cmp].

type $ReadSessionViewRequest :: ReadSessionViewRequest().
derive $ReadSessionViewRequest :: [eq, cmp].
type $ReadSessionViewResponse :: ReadSessionViewResponse(session: adt(strata.types.SessionView, []), state: adt(strata.types.SessionState, [])).
type $ReadSessionViewError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadSessionViewError :: [eq, cmp].

type $CreateArticleRequest :: CreateArticleRequest(title: str, slug: str, excerpt: option(str), body: str, category: option(str), author: option(str), tags: option(str), cover: option(str), cover_alt: option(str), featured: option(bool), status: option(str)).
derive $CreateArticleRequest :: [eq, cmp].
type $CreateArticleResponse :: CreateArticleResponse(article_id: adt(strata.types.RecordId, []), version: u64, slug: str).
derive $CreateArticleResponse :: [eq, cmp].
type $CreateArticleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $CreateArticleError :: [eq, cmp].

type $UpdateArticleRequest :: UpdateArticleRequest(article: adt(strata.types.RecordId, []), expected_version: u64, title: str, slug: str, excerpt: option(str), body: str, category: option(str), author: option(str), tags: option(str), cover: option(str), cover_alt: option(str), featured: option(bool), status: option(str)).
derive $UpdateArticleRequest :: [eq, cmp].
type $UpdateArticleResponse :: UpdateArticleResponse(article_id: adt(strata.types.RecordId, []), version: u64, slug: str).
derive $UpdateArticleResponse :: [eq, cmp].
type $UpdateArticleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $UpdateArticleError :: [eq, cmp].

type $DeleteArticleRequest :: DeleteArticleRequest(article: adt(strata.types.RecordId, []), expected_version: u64).
derive $DeleteArticleRequest :: [eq, cmp].
type $DeleteArticleResponse :: DeleteArticleResponse().
derive $DeleteArticleResponse :: [eq, cmp].
type $DeleteArticleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $DeleteArticleError :: [eq, cmp].

type $SaveSiteSettingsRequest :: SaveSiteSettingsRequest(publication: adt(strata.types.RecordId, []), expected_version: u64, name: str, tagline: option(str), accent: str, paper: str).
derive $SaveSiteSettingsRequest :: [eq, cmp].
type $SaveSiteSettingsResponse :: SaveSiteSettingsResponse(version: u64).
derive $SaveSiteSettingsResponse :: [eq, cmp].
type $SaveSiteSettingsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $SaveSiteSettingsError :: [eq, cmp].

type $PreviewMarkdownRequest :: PreviewMarkdownRequest(markdown: str).
derive $PreviewMarkdownRequest :: [eq, cmp].
type $PreviewMarkdownResponse :: PreviewMarkdownResponse(blocks: adt(strata.types.Json, [])).
type $PreviewMarkdownError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $PreviewMarkdownError :: [eq, cmp].

type $CommitAcceptedRequest :: CommitAcceptedRequest(context: adt(strata.types.Context, []), accepted: adt(strata.types.AcceptedIntent, [])).
type $CommitAcceptedResponse :: CommitAcceptedResponse(receipt: adt(strata.types.Receipt, [])).
derive $CommitAcceptedResponse :: [eq, cmp].
type $CommitAcceptedError :: Conflict(v: adt(strata.types.StoreError, [])) | Invalid(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])).
derive $CommitAcceptedError :: [eq, cmp].

type $MutateRecordRequest :: MutateRecordRequest(tenant: adt(strata.types.TenantId, []), context: adt(strata.types.Context, []), mutation: adt(strata.types.Mutation, []), times: map(str, i64)).
type $MutateRecordResponse :: MutateRecordResponse(reply: option(adt(strata.types.MutationReply, []))).
derive $MutateRecordResponse :: [eq, cmp].
type $MutateRecordError :: Unauthenticated() | Refused(v: adt(strata.types.ApiError, [])) | InsufficientState(v: adt(strata.types.StateNeed, [])) | Conflict(v: adt(strata.types.StoreError, [])) | Invalid(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])) | Fault() | TenantMismatch(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).

type $ReadViewRequest :: ReadViewRequest(tenant: adt(strata.types.TenantId, []), context: adt(strata.types.Context, []), path: str, request: map(str, str), segments: array(str), routes: map(adt(strata.types.ViewId, []), array(adt(strata.types.RouteSegment, [])))).
type $ReadViewResponse :: ReadViewResponse(view: adt(strata.types.ViewData, [])).
type $ReadViewError :: Refused(v: adt(strata.types.ApiError, [])) | InsufficientState(v: adt(strata.types.StateNeed, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | Corrupt(v: adt(strata.types.StoreError, [])) | Fault() | TenantMismatch(v: adt(strata.types.ApiError, [])).

type $IssuePasskeyChallengeRequest :: IssuePasskeyChallengeRequest().
derive $IssuePasskeyChallengeRequest :: [eq, cmp].
type $IssuePasskeyChallengeResponse :: IssuePasskeyChallengeResponse(challenge: adt(strata.types.ChallengeId, []), options: bytes).
type $IssuePasskeyChallengeError :: Throttled(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $IssuePasskeyChallengeError :: [eq, cmp].

type $ListPasskeysRequest :: ListPasskeysRequest().
derive $ListPasskeysRequest :: [eq, cmp].
type $ListPasskeysResponse :: ListPasskeysResponse(credentials: array(adt(strata.types.CredentialId, []))).
derive $ListPasskeysResponse :: [eq, cmp].
type $ListPasskeysError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $ListPasskeysError :: [eq, cmp].

type $RemovePasskeyRequest :: RemovePasskeyRequest(credential: adt(strata.types.CredentialId, [])).
derive $RemovePasskeyRequest :: [eq, cmp].
type $RemovePasskeyResponse :: RemovePasskeyResponse().
derive $RemovePasskeyResponse :: [eq, cmp].
type $RemovePasskeyError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $RemovePasskeyError :: [eq, cmp].

type $DeliverSignInMailRequest :: DeliverSignInMailRequest(to: adt(strata.types.EmailAddress, []), subject: str, text: str).
derive $DeliverSignInMailRequest :: [eq, cmp].
type $DeliverSignInMailResponse :: DeliverSignInMailResponse().
derive $DeliverSignInMailResponse :: [eq, cmp].
type $DeliverSignInMailError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $DeliverSignInMailError :: [eq, cmp].

type $CheckReturnAddressRequest :: CheckReturnAddressRequest(next: str).
derive $CheckReturnAddressRequest :: [eq, cmp].
type $CheckReturnAddressResponse :: CheckReturnAddressResponse(path: option(str)).
derive $CheckReturnAddressResponse :: [eq, cmp].
type $CheckReturnAddressError :: .

type $ConfigureIdentityProvidersRequest :: ConfigureIdentityProvidersRequest(tenant: str, provider: adt(strata.types.ProviderId, [])).
derive $ConfigureIdentityProvidersRequest :: [eq, cmp].
type $ConfigureIdentityProvidersResponse :: ConfigureIdentityProvidersResponse().
derive $ConfigureIdentityProvidersResponse :: [eq, cmp].
type $ConfigureIdentityProvidersError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $ConfigureIdentityProvidersError :: [eq, cmp].

type $RedeemOidcCodeRequest :: RedeemOidcCodeRequest(state: adt(strata.types.Secret, []), code: adt(strata.types.Secret, []), binding: adt(strata.types.Secret, [])).
type $RedeemOidcCodeResponse :: RedeemOidcCodeResponse(subject: adt(strata.types.ExternalSubject, [])).
derive $RedeemOidcCodeResponse :: [eq, cmp].
type $RedeemOidcCodeError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $RedeemOidcCodeError :: [eq, cmp].

type $RefuseBoundDomainSignInRequest :: RefuseBoundDomainSignInRequest(address: adt(strata.types.EmailAddress, [])).
derive $RefuseBoundDomainSignInRequest :: [eq, cmp].
type $RefuseBoundDomainSignInResponse :: RefuseBoundDomainSignInResponse(bound: bool).
derive $RefuseBoundDomainSignInResponse :: [eq, cmp].
type $RefuseBoundDomainSignInError :: .

type $ResolveFederatedIdentityRequest :: ResolveFederatedIdentityRequest(provider: adt(strata.types.ProviderId, []), subject: adt(strata.types.ExternalSubject, []), email: option(adt(strata.types.EmailAddress, [])), email_verified: bool).
derive $ResolveFederatedIdentityRequest :: [eq, cmp].
type $ResolveFederatedIdentityResponse :: ResolveFederatedIdentityResponse(principal: str).
derive $ResolveFederatedIdentityResponse :: [eq, cmp].
type $ResolveFederatedIdentityError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $ResolveFederatedIdentityError :: [eq, cmp].

type $ConfigureSamlProvidersRequest :: ConfigureSamlProvidersRequest(tenant: str, provider: adt(strata.types.ProviderId, [])).
derive $ConfigureSamlProvidersRequest :: [eq, cmp].
type $ConfigureSamlProvidersResponse :: ConfigureSamlProvidersResponse().
derive $ConfigureSamlProvidersResponse :: [eq, cmp].
type $ConfigureSamlProvidersError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $ConfigureSamlProvidersError :: [eq, cmp].

type $StartSamlSignInRequest :: StartSamlSignInRequest(provider: adt(strata.types.ProviderId, []), next: option(str), link: option(bool)).
derive $StartSamlSignInRequest :: [eq, cmp].
type $StartSamlSignInResponse :: StartSamlSignInResponse(redirect: str).
derive $StartSamlSignInResponse :: [eq, cmp].
type $StartSamlSignInError :: Invalid(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unauthenticated(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $StartSamlSignInError :: [eq, cmp].

type $CarrySamlResponseToSignInPageRequest :: CarrySamlResponseToSignInPageRequest(response: adt(strata.types.Secret, []), relay_state: adt(strata.types.Secret, [])).
type $CarrySamlResponseToSignInPageResponse :: CarrySamlResponseToSignInPageResponse(location: str).
derive $CarrySamlResponseToSignInPageResponse :: [eq, cmp].
type $CarrySamlResponseToSignInPageError :: NotFound(v: adt(strata.types.ApiError, [])).
derive $CarrySamlResponseToSignInPageError :: [eq, cmp].

type $ConsumeSamlResponseRequest :: ConsumeSamlResponseRequest(relay_state: adt(strata.types.Secret, []), response: adt(strata.types.Secret, []), binding: adt(strata.types.Secret, [])).
type $ConsumeSamlResponseResponse :: ConsumeSamlResponseResponse(subject: adt(strata.types.ExternalSubject, [])).
derive $ConsumeSamlResponseResponse :: [eq, cmp].
type $ConsumeSamlResponseError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $ConsumeSamlResponseError :: [eq, cmp].

type $AssignRoleRequest :: AssignRoleRequest(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), idempotency_key: option(str)).
derive $AssignRoleRequest :: [eq, cmp].
type $AssignRoleResponse :: AssignRoleResponse(revision: u64, event_seq: u64).
derive $AssignRoleResponse :: [eq, cmp].
type $AssignRoleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $AssignRoleError :: [eq, cmp].

type $RevokeRoleRequest :: RevokeRoleRequest(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), idempotency_key: option(str)).
derive $RevokeRoleRequest :: [eq, cmp].
type $RevokeRoleResponse :: RevokeRoleResponse(revision: u64, event_seq: u64).
derive $RevokeRoleResponse :: [eq, cmp].
type $RevokeRoleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $RevokeRoleError :: [eq, cmp].

type $AssignScopedRoleRequest :: AssignScopedRoleRequest(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, []), scope: adt(strata.types.Expr, []), idempotency_key: option(str)).
derive $AssignScopedRoleRequest :: [eq, cmp].
type $AssignScopedRoleResponse :: AssignScopedRoleResponse(revision: u64, event_seq: u64).
derive $AssignScopedRoleResponse :: [eq, cmp].
type $AssignScopedRoleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $AssignScopedRoleError :: [eq, cmp].

type $RevokeScopedRoleRequest :: RevokeScopedRoleRequest(principal: adt(strata.types.PrincipalId, []), role: adt(strata.types.RoleId, []), object: adt(strata.types.ObjectTypeId, []), idempotency_key: option(str)).
derive $RevokeScopedRoleRequest :: [eq, cmp].
type $RevokeScopedRoleResponse :: RevokeScopedRoleResponse(revision: u64, event_seq: u64).
derive $RevokeScopedRoleResponse :: [eq, cmp].
type $RevokeScopedRoleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $RevokeScopedRoleError :: [eq, cmp].

type $AddTeamMemberRequest :: AddTeamMemberRequest(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, []), idempotency_key: option(str)).
derive $AddTeamMemberRequest :: [eq, cmp].
type $AddTeamMemberResponse :: AddTeamMemberResponse(revision: u64, event_seq: u64).
derive $AddTeamMemberResponse :: [eq, cmp].
type $AddTeamMemberError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $AddTeamMemberError :: [eq, cmp].

type $RemoveTeamMemberRequest :: RemoveTeamMemberRequest(team: adt(strata.types.TeamId, []), principal: adt(strata.types.PrincipalId, []), idempotency_key: option(str)).
derive $RemoveTeamMemberRequest :: [eq, cmp].
type $RemoveTeamMemberResponse :: RemoveTeamMemberResponse(revision: u64, event_seq: u64).
derive $RemoveTeamMemberResponse :: [eq, cmp].
type $RemoveTeamMemberError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveTeamMemberError :: [eq, cmp].

type $InvitePersonRequest :: InvitePersonRequest(invitation: adt(strata.types.InvitationId, []), address: adt(strata.types.EmailAddress, []), roles: array(adt(strata.types.RoleId, [])), idempotency_key: option(str)).
derive $InvitePersonRequest :: [eq, cmp].
type $InvitePersonResponse :: InvitePersonResponse(revision: u64, event_seq: u64).
derive $InvitePersonResponse :: [eq, cmp].
type $InvitePersonError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $InvitePersonError :: [eq, cmp].

type $RedeemInvitationRequest :: RedeemInvitationRequest(invitation: adt(strata.types.InvitationId, []), idempotency_key: option(str)).
derive $RedeemInvitationRequest :: [eq, cmp].
type $RedeemInvitationResponse :: RedeemInvitationResponse(revision: u64, event_seq: u64).
derive $RedeemInvitationResponse :: [eq, cmp].
type $RedeemInvitationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $RedeemInvitationError :: [eq, cmp].

type $DecideLedgerPostingRequest :: DecideLedgerPostingRequest(state: adt(strata.types.State, []), posting: adt(strata.types.LedgerPostingRequest, []), context: adt(strata.types.Context, []), at: adt(strata.types.Timestamp, [])).
type $DecideLedgerPostingResponse :: DecideLedgerPostingResponse(result: adt(strata.types.LedgerPostingResult, [])).
derive $DecideLedgerPostingResponse :: [eq, cmp].
type $DecideLedgerPostingError :: UnknownUnit(v: adt(strata.types.DomainError, [])) | UnknownOwner(v: adt(strata.types.DomainError, [])) | InvalidAmount(v: adt(strata.types.DomainError, [])) | BelowFloor(v: adt(strata.types.DomainError, [])) | AboveCap(v: adt(strata.types.DomainError, [])) | AbovePeriodCap(v: adt(strata.types.DomainError, [])) | IdempotencyMismatch(v: adt(strata.types.DomainError, [])) | BadCorrection(v: adt(strata.types.DomainError, [])) | Fault().

type $PostLedgerEntryRequest :: PostLedgerEntryRequest(tenant: adt(strata.types.TenantId, []), owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.LedgerScope, [])), amount: adt(strata.types.LedgerAmount, []), idempotency_key: str, reason: str, corrects: option(u64)).
derive $PostLedgerEntryRequest :: [eq, cmp].
type $PostLedgerEntryResponse :: PostLedgerEntryResponse(result: adt(strata.types.LedgerPostingResult, [])).
derive $PostLedgerEntryResponse :: [eq, cmp].
type $PostLedgerEntryError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Refused(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $PostLedgerEntryError :: [eq, cmp].

type $ReadLedgerBalanceRequest :: ReadLedgerBalanceRequest(tenant: adt(strata.types.TenantId, []), owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.LedgerScope, []))).
derive $ReadLedgerBalanceRequest :: [eq, cmp].
type $ReadLedgerBalanceResponse :: ReadLedgerBalanceResponse(balance: adt(strata.types.LedgerBalance, [])).
derive $ReadLedgerBalanceResponse :: [eq, cmp].
type $ReadLedgerBalanceError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ReadLedgerBalanceError :: [eq, cmp].

type $ListLedgerEntriesRequest :: ListLedgerEntriesRequest(tenant: adt(strata.types.TenantId, []), owner: adt(strata.types.LedgerOwner, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.LedgerScope, [])), cursor: option(str), limit: option(u32)).
derive $ListLedgerEntriesRequest :: [eq, cmp].
type $ListLedgerEntriesResponse :: ListLedgerEntriesResponse(entries: array(adt(strata.types.LedgerEntry, [])), next: option(str)).
derive $ListLedgerEntriesResponse :: [eq, cmp].
type $ListLedgerEntriesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListLedgerEntriesError :: [eq, cmp].

type $DeclareLedgerUnitRequest :: DeclareLedgerUnitRequest(tenant: adt(strata.types.TenantId, []), unit: adt(strata.types.LedgerUnit, []), description: str, expiry: option(adt(strata.types.LedgerExpiry, [])), transfer: option(adt(strata.types.LedgerTransferLimits, []))).
derive $DeclareLedgerUnitRequest :: [eq, cmp].
type $DeclareLedgerUnitResponse :: DeclareLedgerUnitResponse(unit: adt(strata.types.LedgerUnit, [])).
derive $DeclareLedgerUnitResponse :: [eq, cmp].
type $DeclareLedgerUnitError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DeclareLedgerUnitError :: [eq, cmp].

type $DeclareLedgerPoolRequest :: DeclareLedgerPoolRequest(tenant: adt(strata.types.TenantId, []), pool: adt(strata.types.LedgerPoolName, []), description: str, parent: option(adt(strata.types.LedgerPoolName, []))).
derive $DeclareLedgerPoolRequest :: [eq, cmp].
type $DeclareLedgerPoolResponse :: DeclareLedgerPoolResponse(pool: adt(strata.types.LedgerPoolName, [])).
derive $DeclareLedgerPoolResponse :: [eq, cmp].
type $DeclareLedgerPoolError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DeclareLedgerPoolError :: [eq, cmp].

type $SetLedgerLimitRequest :: SetLedgerLimitRequest(tenant: adt(strata.types.TenantId, []), limit: adt(strata.types.LedgerLimit, [])).
derive $SetLedgerLimitRequest :: [eq, cmp].
type $SetLedgerLimitResponse :: SetLedgerLimitResponse(limit: adt(strata.types.LedgerLimit, [])).
derive $SetLedgerLimitResponse :: [eq, cmp].
type $SetLedgerLimitError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SetLedgerLimitError :: [eq, cmp].

type $VerifyLedgerBalanceRequest :: VerifyLedgerBalanceRequest(tenant: adt(strata.types.TenantId, []), account: adt(strata.types.LedgerAccountId, [])).
derive $VerifyLedgerBalanceRequest :: [eq, cmp].
type $VerifyLedgerBalanceResponse :: VerifyLedgerBalanceResponse(ok: bool, stored: adt(strata.types.LedgerAmount, []), replayed: adt(strata.types.LedgerAmount, [])).
derive $VerifyLedgerBalanceResponse :: [eq, cmp].
type $VerifyLedgerBalanceError :: Unavailable(v: adt(strata.types.StoreError, [])).
derive $VerifyLedgerBalanceError :: [eq, cmp].

type $DeriveLedgerBalanceRequest :: DeriveLedgerBalanceRequest(state: adt(strata.types.State, []), account: adt(strata.types.LedgerAccountId, []), context: adt(strata.types.Context, []), now: adt(strata.types.Timestamp, [])).
type $DeriveLedgerBalanceResponse :: DeriveLedgerBalanceResponse(balance: adt(strata.types.LedgerBalance, [])).
derive $DeriveLedgerBalanceResponse :: [eq, cmp].
type $DeriveLedgerBalanceError :: Fault().
derive $DeriveLedgerBalanceError :: [eq, cmp].

type $DefineSegmentRequest :: DefineSegmentRequest(tenant: adt(strata.types.TenantId, []), segment: adt(strata.types.SegmentId, []), name: str, subject_type: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expression, []), refresh_seconds: option(u32), principal_field: adt(strata.types.FieldId, []), visible_to_members: option(bool)).
derive $DefineSegmentRequest :: [eq, cmp].
type $DefineSegmentResponse :: DefineSegmentResponse(version: u64, batches: u32).
derive $DefineSegmentResponse :: [eq, cmp].
type $DefineSegmentError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | FieldForbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | LimitReached(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DefineSegmentError :: [eq, cmp].

type $RemoveSegmentRequest :: RemoveSegmentRequest(tenant: adt(strata.types.TenantId, []), segment: adt(strata.types.SegmentId, [])).
derive $RemoveSegmentRequest :: [eq, cmp].
type $RemoveSegmentResponse :: RemoveSegmentResponse().
derive $RemoveSegmentResponse :: [eq, cmp].
type $RemoveSegmentError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveSegmentError :: [eq, cmp].

type $ListSegmentMembersRequest :: ListSegmentMembersRequest(tenant: adt(strata.types.TenantId, []), segment: adt(strata.types.SegmentId, []), cursor: option(str), limit: option(u32)).
derive $ListSegmentMembersRequest :: [eq, cmp].
type $ListSegmentMembersResponse :: ListSegmentMembersResponse(members: array(adt(strata.types.SegmentMember, [])), next: option(str)).
derive $ListSegmentMembersResponse :: [eq, cmp].
type $ListSegmentMembersError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListSegmentMembersError :: [eq, cmp].

type $TestSegmentPredicateRequest :: TestSegmentPredicateRequest(tenant: adt(strata.types.TenantId, []), subject_type: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expression, []), principal_field: option(adt(strata.types.FieldId, [])), person: adt(strata.types.PrincipalId, [])).
derive $TestSegmentPredicateRequest :: [eq, cmp].
type $TestSegmentPredicateResponse :: TestSegmentPredicateResponse(result: adt(strata.types.SegmentTestResult, [])).
derive $TestSegmentPredicateResponse :: [eq, cmp].
type $TestSegmentPredicateError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $TestSegmentPredicateError :: [eq, cmp].

type $EvaluateSegmentPredicateRequest :: EvaluateSegmentPredicateRequest(state: adt(strata.types.State, []), segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), context: adt(strata.types.Context, [])).
type $EvaluateSegmentPredicateResponse :: EvaluateSegmentPredicateResponse(member: bool, reads: array(adt(strata.types.RecordId, []))).
derive $EvaluateSegmentPredicateResponse :: [eq, cmp].
type $EvaluateSegmentPredicateError :: .

type $PlanSegmentNeedsRequest :: PlanSegmentNeedsRequest(schema: option(adt(strata.types.TenantSchema, [])), segments: array(adt(strata.types.SegmentId, [])), persons: array(adt(strata.types.PrincipalId, []))).
type $PlanSegmentNeedsResponse :: PlanSegmentNeedsResponse(needs: array(adt(strata.types.StateNeed, []))).
type $PlanSegmentNeedsError :: .

type $DecideSegmentMembershipRequest :: DecideSegmentMembershipRequest(state: adt(strata.types.State, []), delta: adt(strata.types.StateDelta, []), context: adt(strata.types.Context, [])).
type $DecideSegmentMembershipResponse :: DecideSegmentMembershipResponse(events: array(adt(strata.types.SegmentMembershipEvent, [])), deferred: u64).
derive $DecideSegmentMembershipResponse :: [eq, cmp].
type $DecideSegmentMembershipError :: .

type $RunSegmentBatchRequest :: RunSegmentBatchRequest(tenant: adt(strata.types.TenantId, []), segment: adt(strata.types.SegmentId, []), version: u64, cursor: option(adt(strata.types.RecordId, [])), at: adt(strata.types.Timestamp, [])).
derive $RunSegmentBatchRequest :: [eq, cmp].
type $RunSegmentBatchResponse :: RunSegmentBatchResponse(next: option(adt(strata.types.RecordId, [])), written: u32).
derive $RunSegmentBatchResponse :: [eq, cmp].
type $RunSegmentBatchError :: .

type $SettingSaveDefinitionRequest :: SettingSaveDefinitionRequest(definition: adt(strata.types.SettingDef, []), expected_version: adt(strata.types.SchemaVersion, [])).
type $SettingSaveDefinitionResponse :: SettingSaveDefinitionResponse(version: adt(strata.types.SchemaVersion, [])).
derive $SettingSaveDefinitionResponse :: [eq, cmp].
type $SettingSaveDefinitionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TypeLocked(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SettingSaveDefinitionError :: [eq, cmp].

type $SettingResolveRequest :: SettingResolveRequest(setting: adt(strata.types.SettingId, [])).
derive $SettingResolveRequest :: [eq, cmp].
type $SettingResolveResponse :: SettingResolveResponse(resolution: adt(strata.types.SettingResolution, [])).
derive $SettingResolveResponse :: [eq, cmp].
type $SettingResolveError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SettingResolveError :: [eq, cmp].

type $SettingResolveAllRequest :: SettingResolveAllRequest().
derive $SettingResolveAllRequest :: [eq, cmp].
type $SettingResolveAllResponse :: SettingResolveAllResponse(settings: array(adt(strata.types.SettingResolution, []))).
derive $SettingResolveAllResponse :: [eq, cmp].
type $SettingResolveAllError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SettingResolveAllError :: [eq, cmp].

type $SettingDefinitionsRequest :: SettingDefinitionsRequest().
derive $SettingDefinitionsRequest :: [eq, cmp].
type $SettingDefinitionsResponse :: SettingDefinitionsResponse(settings: array(adt(strata.types.SettingEntry, []))).
derive $SettingDefinitionsResponse :: [eq, cmp].
type $SettingDefinitionsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SettingDefinitionsError :: [eq, cmp].

type $SettingSetPlatformRequest :: SettingSetPlatformRequest(setting: adt(strata.types.SettingId, []), value: option(adt(strata.types.Json, [])), expected_version: u64).
type $SettingSetPlatformResponse :: SettingSetPlatformResponse(revision: u64).
derive $SettingSetPlatformResponse :: [eq, cmp].
type $SettingSetPlatformError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | LevelNotAllowed(v: adt(strata.types.ApiError, [])) | WrongType(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SettingSetPlatformError :: [eq, cmp].

type $SettingSetTenantRequest :: SettingSetTenantRequest(setting: adt(strata.types.SettingId, []), value: option(adt(strata.types.Json, [])), expected_version: u64).
type $SettingSetTenantResponse :: SettingSetTenantResponse(revision: u64, event_seq: u64).
derive $SettingSetTenantResponse :: [eq, cmp].
type $SettingSetTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | LevelNotAllowed(v: adt(strata.types.ApiError, [])) | WrongType(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SettingSetTenantError :: [eq, cmp].

type $SettingSetTeamRequest :: SettingSetTeamRequest(setting: adt(strata.types.SettingId, []), team: adt(strata.types.TeamId, []), value: option(adt(strata.types.Json, [])), expected_version: u64).
type $SettingSetTeamResponse :: SettingSetTeamResponse(revision: u64, event_seq: u64).
derive $SettingSetTeamResponse :: [eq, cmp].
type $SettingSetTeamError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | LevelNotAllowed(v: adt(strata.types.ApiError, [])) | WrongType(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SettingSetTeamError :: [eq, cmp].

type $SettingSetPersonRequest :: SettingSetPersonRequest(setting: adt(strata.types.SettingId, []), value: option(adt(strata.types.Json, [])), expected_version: u64).
type $SettingSetPersonResponse :: SettingSetPersonResponse(revision: u64, event_seq: u64).
derive $SettingSetPersonResponse :: [eq, cmp].
type $SettingSetPersonError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | LevelNotAllowed(v: adt(strata.types.ApiError, [])) | WrongType(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $SettingSetPersonError :: [eq, cmp].

type $AggregateRunRequest :: AggregateRunRequest(host: adt(strata.types.Host, []), query: str, aggregate: str, filter: option(adt(strata.types.ValueMap, []))).
derive $AggregateRunRequest :: [eq, cmp].
type $AggregateRunResponse :: AggregateRunResponse(result: adt(strata.types.AggregateResult, [])).
type $AggregateRunError :: NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | ScanBoundExceeded(v: adt(strata.types.ApiError, [])) | SumOverflow(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $AggregateRunError :: [eq, cmp].

type $RequestTenantDeletionRequest :: RequestTenantDeletionRequest(tenant: adt(strata.types.TenantId, []), confirm_tenant: adt(strata.types.TenantId, [])).
derive $RequestTenantDeletionRequest :: [eq, cmp].
type $RequestTenantDeletionResponse :: RequestTenantDeletionResponse(executes_at: adt(strata.types.Timestamp, [])).
derive $RequestTenantDeletionResponse :: [eq, cmp].
type $RequestTenantDeletionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RequestTenantDeletionError :: [eq, cmp].

type $RecordEnterpriseContractRequest :: RecordEnterpriseContractRequest(tenant: adt(strata.types.TenantId, []), contract_reference: str).
derive $RecordEnterpriseContractRequest :: [eq, cmp].
type $RecordEnterpriseContractResponse :: RecordEnterpriseContractResponse().
derive $RecordEnterpriseContractResponse :: [eq, cmp].
type $RecordEnterpriseContractError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])).
derive $RecordEnterpriseContractError :: [eq, cmp].

type $SetPlatformFlagRequest :: SetPlatformFlagRequest(tenant: adt(strata.types.TenantId, []), name: str, value: str).
derive $SetPlatformFlagRequest :: [eq, cmp].
type $SetPlatformFlagResponse :: SetPlatformFlagResponse().
derive $SetPlatformFlagResponse :: [eq, cmp].
type $SetPlatformFlagError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $SetPlatformFlagError :: [eq, cmp].

type $TakeDownTenantRequest :: TakeDownTenantRequest(tenant: adt(strata.types.TenantId, []), reason: adt(strata.types.TenantSuspensionReason, []), reference: str).
derive $TakeDownTenantRequest :: [eq, cmp].
type $TakeDownTenantResponse :: TakeDownTenantResponse(state: adt(strata.types.TenantLifecycle, []), effective_by: u64).
derive $TakeDownTenantResponse :: [eq, cmp].
type $TakeDownTenantError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $TakeDownTenantError :: [eq, cmp].

type $TakeDownHostRequest :: TakeDownHostRequest(host: adt(strata.types.Host, []), reason: adt(strata.types.TenantSuspensionReason, []), reference: str).
derive $TakeDownHostRequest :: [eq, cmp].
type $TakeDownHostResponse :: TakeDownHostResponse(effective_by: u64).
derive $TakeDownHostResponse :: [eq, cmp].
type $TakeDownHostError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $TakeDownHostError :: [eq, cmp].

type $ReleaseTakedownRequest :: ReleaseTakedownRequest(tenant: adt(strata.types.TenantId, []), host: option(adt(strata.types.Host, [])), reference: str).
derive $ReleaseTakedownRequest :: [eq, cmp].
type $ReleaseTakedownResponse :: ReleaseTakedownResponse(state: adt(strata.types.TenantLifecycle, [])).
derive $ReleaseTakedownResponse :: [eq, cmp].
type $ReleaseTakedownError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])).
derive $ReleaseTakedownError :: [eq, cmp].

type $SendMessageRequest :: SendMessageRequest(tenant: adt(strata.types.TenantId, []), channel: adt(strata.types.SendChannel, []), template: adt(strata.types.TemplateId, []), recipient: adt(strata.types.SendRecipient, []), category: adt(strata.types.MessageCategoryId, []), allowance_class: option(adt(strata.types.AllowanceClass, [])), idempotency_key: str, topic: option(adt(strata.types.InboxTopic, [])), values: option(adt(strata.types.ValueMap, [])), reference: option(adt(strata.types.SendReference, [])), deliver: option(adt(strata.types.SendTime, []))).
derive $SendMessageRequest :: [eq, cmp].
type $SendMessageResponse :: SendMessageResponse(progress: adt(strata.types.SendProgress, []), recipients: option(u32)).
derive $SendMessageResponse :: [eq, cmp].
type $SendMessageError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SendMessageError :: [eq, cmp].

type $SetNoticeReadRequest :: SetNoticeReadRequest(tenant: adt(strata.types.TenantId, []), notices: array(str), read: bool).
derive $SetNoticeReadRequest :: [eq, cmp].
type $SetNoticeReadResponse :: SetNoticeReadResponse(unread: u32).
derive $SetNoticeReadResponse :: [eq, cmp].
type $SetNoticeReadError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SetNoticeReadError :: [eq, cmp].

type $RemoveNoticesRequest :: RemoveNoticesRequest(tenant: adt(strata.types.TenantId, []), notices: array(str)).
derive $RemoveNoticesRequest :: [eq, cmp].
type $RemoveNoticesResponse :: RemoveNoticesResponse(unread: u32).
derive $RemoveNoticesResponse :: [eq, cmp].
type $RemoveNoticesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveNoticesError :: [eq, cmp].

type $CountUnreadNoticesRequest :: CountUnreadNoticesRequest(tenant: adt(strata.types.TenantId, []), topic: option(str)).
derive $CountUnreadNoticesRequest :: [eq, cmp].
type $CountUnreadNoticesResponse :: CountUnreadNoticesResponse(unread: u32).
derive $CountUnreadNoticesResponse :: [eq, cmp].
type $CountUnreadNoticesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $CountUnreadNoticesError :: [eq, cmp].

type $DefineNoticeTemplateRequest :: DefineNoticeTemplateRequest(tenant: adt(strata.types.TenantId, []), template: adt(strata.types.TemplateId, []), title: str, body: adt(strata.types.StructuredBlocks, [])).
derive $DefineNoticeTemplateRequest :: [eq, cmp].
type $DefineNoticeTemplateResponse :: DefineNoticeTemplateResponse(version: u64).
derive $DefineNoticeTemplateResponse :: [eq, cmp].
type $DefineNoticeTemplateError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DefineNoticeTemplateError :: [eq, cmp].

type $DefineMessageCategoryRequest :: DefineMessageCategoryRequest(tenant: adt(strata.types.TenantId, []), category: adt(strata.types.MessageCategoryId, []), purpose: adt(strata.types.MessageCategoryPurpose, []), name: str).
derive $DefineMessageCategoryRequest :: [eq, cmp].
type $DefineMessageCategoryResponse :: DefineMessageCategoryResponse(version: u64).
derive $DefineMessageCategoryResponse :: [eq, cmp].
type $DefineMessageCategoryError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | LimitReached(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DefineMessageCategoryError :: [eq, cmp].

type $SetNotificationPreferenceRequest :: SetNotificationPreferenceRequest(tenant: adt(strata.types.TenantId, []), category: adt(strata.types.MessageCategoryId, []), channel: adt(strata.types.NotificationChannel, []), mode: adt(strata.types.NotificationMode, []), period: option(adt(strata.types.DigestPeriod, []))).
derive $SetNotificationPreferenceRequest :: [eq, cmp].
type $SetNotificationPreferenceResponse :: SetNotificationPreferenceResponse().
derive $SetNotificationPreferenceResponse :: [eq, cmp].
type $SetNotificationPreferenceError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SetNotificationPreferenceError :: [eq, cmp].

type $ChangeSubscriptionByLinkRequest :: ChangeSubscriptionByLinkRequest(host: adt(strata.types.Host, []), address: adt(strata.types.Url, [])).
derive $ChangeSubscriptionByLinkRequest :: [eq, cmp].
type $ChangeSubscriptionByLinkResponse :: ChangeSubscriptionByLinkResponse(category: str, state: str).
derive $ChangeSubscriptionByLinkResponse :: [eq, cmp].
type $ChangeSubscriptionByLinkError :: NotFound(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $ChangeSubscriptionByLinkError :: [eq, cmp].

type $SendDigestRequest :: SendDigestRequest(tenant: adt(strata.types.TenantId, []), category: adt(strata.types.MessageCategoryId, []), template: adt(strata.types.TemplateId, []), since: adt(strata.types.Timestamp, []), until: adt(strata.types.Timestamp, []), recipient: option(adt(strata.types.SendRecipient, [])), reference: option(adt(strata.types.SendReference, [])), idempotency_key: str).
derive $SendDigestRequest :: [eq, cmp].
type $SendDigestResponse :: SendDigestResponse(progress: adt(strata.types.SendProgress, [])).
derive $SendDigestResponse :: [eq, cmp].
type $SendDigestError :: Invalid(v: adt(strata.types.ApiError, [])).
derive $SendDigestError :: [eq, cmp].

type $ResolveRecipientSettingRequest :: ResolveRecipientSettingRequest(tenant: adt(strata.types.TenantId, []), recipient: adt(strata.types.PrincipalId, []), setting: adt(strata.types.SettingId, [])).
derive $ResolveRecipientSettingRequest :: [eq, cmp].
type $ResolveRecipientSettingResponse :: ResolveRecipientSettingResponse(value: adt(strata.types.Value, []), level: adt(strata.types.SettingLevel, [])).
derive $ResolveRecipientSettingResponse :: [eq, cmp].
type $ResolveRecipientSettingError :: Forbidden(v: adt(strata.types.ApiError, [])).
derive $ResolveRecipientSettingError :: [eq, cmp].

type $DeclareEventKindRequest :: DeclareEventKindRequest(tenant: adt(strata.types.TenantId, []), kind: adt(strata.types.EventKind, []), fields: array(adt(strata.types.EventFieldDef, [])), readers: array(adt(strata.types.RoleId, []))).
derive $DeclareEventKindRequest :: [eq, cmp].
type $DeclareEventKindResponse :: DeclareEventKindResponse(version: u64).
derive $DeclareEventKindResponse :: [eq, cmp].
type $DeclareEventKindError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | LimitReached(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DeclareEventKindError :: [eq, cmp].

type $EmitEventRequest :: EmitEventRequest(tenant: adt(strata.types.TenantId, []), kind: adt(strata.types.EventKind, []), payload: adt(strata.types.ValueMap, []), idempotency_key: option(str)).
derive $EmitEventRequest :: [eq, cmp].
type $EmitEventResponse :: EmitEventResponse(seq: u64).
derive $EmitEventResponse :: [eq, cmp].
type $EmitEventError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $EmitEventError :: [eq, cmp].

type $CreateWebhookEndpointRequest :: CreateWebhookEndpointRequest(tenant: adt(strata.types.TenantId, []), endpoint: str, workflow: adt(strata.types.WorkflowId, [])).
derive $CreateWebhookEndpointRequest :: [eq, cmp].
type $CreateWebhookEndpointResponse :: CreateWebhookEndpointResponse(secret: adt(strata.types.Secret, []), version: u64).
type $CreateWebhookEndpointError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $CreateWebhookEndpointError :: [eq, cmp].

type $RotateWebhookSecretRequest :: RotateWebhookSecretRequest(tenant: adt(strata.types.TenantId, []), endpoint: str).
derive $RotateWebhookSecretRequest :: [eq, cmp].
type $RotateWebhookSecretResponse :: RotateWebhookSecretResponse(secret: adt(strata.types.Secret, []), previous_valid_until: adt(strata.types.Timestamp, [])).
type $RotateWebhookSecretError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RotateWebhookSecretError :: [eq, cmp].

type $CountMailMessagesRequest :: CountMailMessagesRequest(tenant: adt(strata.types.TenantId, []), group_by: adt(strata.types.MailCountBy, []), reference: option(adt(strata.types.SendReference, [])), category: option(adt(strata.types.MessageCategoryId, [])), template: option(adt(strata.types.TemplateId, [])), from: option(adt(strata.types.Timestamp, [])), until: option(adt(strata.types.Timestamp, []))).
derive $CountMailMessagesRequest :: [eq, cmp].
type $CountMailMessagesResponse :: CountMailMessagesResponse(counts: array(adt(strata.types.MailCount, []))).
derive $CountMailMessagesResponse :: [eq, cmp].
type $CountMailMessagesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $CountMailMessagesError :: [eq, cmp].

type $UpgradeBundleRequest :: UpgradeBundleRequest(tenant: adt(strata.types.TenantId, []), bundle: adt(strata.types.TenantBundle, []), expected_version: option(adt(strata.types.SchemaVersion, [])), dry_run: option(bool), idempotency_key: option(str)).
type $UpgradeBundleResponse :: UpgradeBundleResponse(schema_version: u64, projection: option(adt(strata.types.ProjectionSummary, []))).
derive $UpgradeBundleResponse :: [eq, cmp].
type $UpgradeBundleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $UpgradeBundleError :: [eq, cmp].

type $RemoveBundleRequest :: RemoveBundleRequest(tenant: adt(strata.types.TenantId, []), product: adt(strata.types.ProductId, []), delete_records: bool, expected_version: option(adt(strata.types.SchemaVersion, [])), dry_run: option(bool), idempotency_key: option(str)).
derive $RemoveBundleRequest :: [eq, cmp].
type $RemoveBundleResponse :: RemoveBundleResponse(schema_version: u64, projection: option(adt(strata.types.ProjectionSummary, []))).
derive $RemoveBundleResponse :: [eq, cmp].
type $RemoveBundleError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveBundleError :: [eq, cmp].

type $ReadTenantUiManifestRequest :: ReadTenantUiManifestRequest().
derive $ReadTenantUiManifestRequest :: [eq, cmp].
type $ReadTenantUiManifestResponse :: ReadTenantUiManifestResponse(hash: str, schema_version: adt(strata.types.SchemaVersion, []), parts: adt(strata.types.Json, [])).
type $ReadTenantUiManifestError :: Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadTenantUiManifestError :: [eq, cmp].

type $ReadTenantUiPartRequest :: ReadTenantUiPartRequest(hash: str).
derive $ReadTenantUiPartRequest :: [eq, cmp].
type $ReadTenantUiPartResponse :: ReadTenantUiPartResponse(part: adt(strata.types.Json, [])).
type $ReadTenantUiPartError :: NotFound(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadTenantUiPartError :: [eq, cmp].

type $RunReportRequest :: RunReportRequest(report: str).
derive $RunReportRequest :: [eq, cmp].
type $RunReportResponse :: RunReportResponse(run: u64, pin_revision: u64).
derive $RunReportResponse :: [eq, cmp].
type $RunReportError :: Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $RunReportError :: [eq, cmp].

type $FetchReportRequest :: FetchReportRequest(run: u64).
derive $FetchReportRequest :: [eq, cmp].
type $FetchReportResponse :: FetchReportResponse(rows: adt(strata.types.Json, []), csv: str, pin_revision: u64, expires_at: i64).
type $FetchReportError :: Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $FetchReportError :: [eq, cmp].

type $FeedStatusRequest :: FeedStatusRequest().
derive $FeedStatusRequest :: [eq, cmp].
type $FeedStatusResponse :: FeedStatusResponse(epoch: u64, revision: u64, head: u64, pending: u64).
derive $FeedStatusResponse :: [eq, cmp].
type $FeedStatusError :: NotFound(v: adt(strata.types.ApiError, [])).
derive $FeedStatusError :: [eq, cmp].

type $ListInstalledProductsRequest :: ListInstalledProductsRequest(tenant: adt(strata.types.TenantId, []), cursor: option(str), limit: option(u32)).
derive $ListInstalledProductsRequest :: [eq, cmp].
type $ListInstalledProductsResponse :: ListInstalledProductsResponse(products: array(adt(strata.types.InstalledProduct, [])), next: option(str)).
derive $ListInstalledProductsResponse :: [eq, cmp].
type $ListInstalledProductsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListInstalledProductsError :: [eq, cmp].

type $StartUploadRequest :: StartUploadRequest(tenant: adt(strata.types.TenantId, []), declared_type: str, name: str, size: u64, object: option(adt(strata.types.ObjectTypeId, [])), field: option(adt(strata.types.FieldId, [])), idempotency_key: option(str)).
derive $StartUploadRequest :: [eq, cmp].
type $StartUploadResponse :: StartUploadResponse(upload: str, chunk_bytes: u32).
derive $StartUploadResponse :: [eq, cmp].
type $StartUploadError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TooLarge(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $StartUploadError :: [eq, cmp].

type $PutUploadChunkRequest :: PutUploadChunkRequest(tenant: adt(strata.types.TenantId, []), upload: str, index: u32, content: bytes).
type $PutUploadChunkResponse :: PutUploadChunkResponse(received: u64).
derive $PutUploadChunkResponse :: [eq, cmp].
type $PutUploadChunkError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TooLarge(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $PutUploadChunkError :: [eq, cmp].

type $FinishUploadRequest :: FinishUploadRequest(tenant: adt(strata.types.TenantId, []), upload: str).
derive $FinishUploadRequest :: [eq, cmp].
type $FinishUploadResponse :: FinishUploadResponse(file: adt(strata.types.Hash, []), state: str).
derive $FinishUploadResponse :: [eq, cmp].
type $FinishUploadError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $FinishUploadError :: [eq, cmp].

type $PublishContentRequest :: PublishContentRequest(tenant: adt(strata.types.TenantId, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), expected_version: option(u64), idempotency_key: option(str)).
derive $PublishContentRequest :: [eq, cmp].
type $PublishContentResponse :: PublishContentResponse(version: u64, state: str).
derive $PublishContentResponse :: [eq, cmp].
type $PublishContentError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $PublishContentError :: [eq, cmp].

type $WithdrawContentRequest :: WithdrawContentRequest(tenant: adt(strata.types.TenantId, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), expected_version: option(u64), idempotency_key: option(str)).
derive $WithdrawContentRequest :: [eq, cmp].
type $WithdrawContentResponse :: WithdrawContentResponse(version: u64, state: str).
derive $WithdrawContentResponse :: [eq, cmp].
type $WithdrawContentError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $WithdrawContentError :: [eq, cmp].

type $SubmitForReviewRequest :: SubmitForReviewRequest(tenant: adt(strata.types.TenantId, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), expected_version: option(u64), idempotency_key: option(str)).
derive $SubmitForReviewRequest :: [eq, cmp].
type $SubmitForReviewResponse :: SubmitForReviewResponse(version: u64, state: str, run: adt(strata.types.RunId, [])).
derive $SubmitForReviewResponse :: [eq, cmp].
type $SubmitForReviewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SubmitForReviewError :: [eq, cmp].

type $SchedulePublicationRequest :: SchedulePublicationRequest(tenant: adt(strata.types.TenantId, []), object: adt(strata.types.ObjectTypeId, []), record: adt(strata.types.RecordId, []), expected_version: option(u64), publish_at: option(adt(strata.types.Timestamp, [])), idempotency_key: option(str)).
derive $SchedulePublicationRequest :: [eq, cmp].
type $SchedulePublicationResponse :: SchedulePublicationResponse(version: u64, publish_at: option(adt(strata.types.Timestamp, []))).
derive $SchedulePublicationResponse :: [eq, cmp].
type $SchedulePublicationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SchedulePublicationError :: [eq, cmp].

type $ConfigureTenantSettingsRequest :: ConfigureTenantSettingsRequest(tenant: adt(strata.types.TenantId, []), settings: adt(strata.types.TenantSettings, []), expected_version: option(u64), dry_run: option(bool), idempotency_key: option(str)).
derive $ConfigureTenantSettingsRequest :: [eq, cmp].
type $ConfigureTenantSettingsResponse :: ConfigureTenantSettingsResponse(version: u64, projection: option(adt(strata.types.ProjectionSummary, []))).
derive $ConfigureTenantSettingsResponse :: [eq, cmp].
type $ConfigureTenantSettingsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ConfigureTenantSettingsError :: [eq, cmp].

type $ReadTenantSettingsRequest :: ReadTenantSettingsRequest(tenant: adt(strata.types.TenantId, [])).
derive $ReadTenantSettingsRequest :: [eq, cmp].
type $ReadTenantSettingsResponse :: ReadTenantSettingsResponse(settings: adt(strata.types.TenantSettings, []), realm: adt(strata.types.RealmSettings, []), version: u64).
derive $ReadTenantSettingsResponse :: [eq, cmp].
type $ReadTenantSettingsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ReadTenantSettingsError :: [eq, cmp].

type $InvokeTenantOperationRequest :: InvokeTenantOperationRequest(tenant: adt(strata.types.TenantId, []), context: adt(strata.types.Context, []), invocation: adt(strata.types.TenantOperationInvocation, []), idempotency_key: str).
type $InvokeTenantOperationResponse :: InvokeTenantOperationResponse(result: adt(strata.types.TenantOperationResult, [])).
derive $InvokeTenantOperationResponse :: [eq, cmp].
type $InvokeTenantOperationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Refused(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.StoreError, [])) | Unavailable(v: adt(strata.types.StoreError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $InvokeTenantOperationError :: [eq, cmp].

type $DecideTenantOperationRequest :: DecideTenantOperationRequest(state: adt(strata.types.State, []), invocation: adt(strata.types.TenantOperationInvocation, []), idempotency_key: str, context: adt(strata.types.Context, []), at: adt(strata.types.Timestamp, [])).
type $DecideTenantOperationResponse :: DecideTenantOperationResponse(result: adt(strata.types.TenantOperationResult, [])).
derive $DecideTenantOperationResponse :: [eq, cmp].
type $DecideTenantOperationError :: UnknownOperation(v: adt(strata.types.DomainError, [])) | ConditionFailed(v: adt(strata.types.DomainError, [])) | StepRefused(v: adt(strata.types.DomainError, [])) | IdempotencyMismatch(v: adt(strata.types.DomainError, [])) | Fault().

type $ReadMyLedgerBalanceRequest :: ReadMyLedgerBalanceRequest(tenant: adt(strata.types.TenantId, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.LedgerScope, []))).
derive $ReadMyLedgerBalanceRequest :: [eq, cmp].
type $ReadMyLedgerBalanceResponse :: ReadMyLedgerBalanceResponse(balance: adt(strata.types.LedgerBalance, [])).
derive $ReadMyLedgerBalanceResponse :: [eq, cmp].
type $ReadMyLedgerBalanceError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ReadMyLedgerBalanceError :: [eq, cmp].

type $ListMyLedgerEntriesRequest :: ListMyLedgerEntriesRequest(tenant: adt(strata.types.TenantId, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.LedgerScope, [])), cursor: option(str), limit: option(u32)).
derive $ListMyLedgerEntriesRequest :: [eq, cmp].
type $ListMyLedgerEntriesResponse :: ListMyLedgerEntriesResponse(entries: array(adt(strata.types.LedgerEntry, [])), next: option(str)).
derive $ListMyLedgerEntriesResponse :: [eq, cmp].
type $ListMyLedgerEntriesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListMyLedgerEntriesError :: [eq, cmp].

type $ListLedgerAccountsRequest :: ListLedgerAccountsRequest(tenant: adt(strata.types.TenantId, []), unit: adt(strata.types.LedgerUnit, []), scope: option(adt(strata.types.LedgerScope, [])), order: adt(strata.types.LedgerOrder, []), cursor: option(str), limit: option(u32)).
derive $ListLedgerAccountsRequest :: [eq, cmp].
type $ListLedgerAccountsResponse :: ListLedgerAccountsResponse(accounts: array(adt(strata.types.LedgerAccountRank, [])), next: option(str)).
derive $ListLedgerAccountsResponse :: [eq, cmp].
type $ListLedgerAccountsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | ScanBoundExceeded(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListLedgerAccountsError :: [eq, cmp].

type $ListLedgerDefinitionsRequest :: ListLedgerDefinitionsRequest(tenant: adt(strata.types.TenantId, [])).
derive $ListLedgerDefinitionsRequest :: [eq, cmp].
type $ListLedgerDefinitionsResponse :: ListLedgerDefinitionsResponse(definitions: adt(strata.types.LedgerDefinitions, [])).
derive $ListLedgerDefinitionsResponse :: [eq, cmp].
type $ListLedgerDefinitionsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListLedgerDefinitionsError :: [eq, cmp].

type $RemoveLedgerDefinitionRequest :: RemoveLedgerDefinitionRequest(tenant: adt(strata.types.TenantId, []), definition: adt(strata.types.LedgerDefinitionRef, [])).
derive $RemoveLedgerDefinitionRequest :: [eq, cmp].
type $RemoveLedgerDefinitionResponse :: RemoveLedgerDefinitionResponse().
derive $RemoveLedgerDefinitionResponse :: [eq, cmp].
type $RemoveLedgerDefinitionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | InUse(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveLedgerDefinitionError :: [eq, cmp].

type $ExpireLedgerCreditsRequest :: ExpireLedgerCreditsRequest(tenant: adt(strata.types.TenantId, []), unit: adt(strata.types.LedgerUnit, []), bucket: adt(strata.types.Timestamp, []), cursor: option(adt(strata.types.LedgerAccountId, [])), at: adt(strata.types.Timestamp, [])).
derive $ExpireLedgerCreditsRequest :: [eq, cmp].
type $ExpireLedgerCreditsResponse :: ExpireLedgerCreditsResponse(next: option(adt(strata.types.LedgerAccountId, [])), posted: u32).
derive $ExpireLedgerCreditsResponse :: [eq, cmp].
type $ExpireLedgerCreditsError :: .

type $ListMySegmentsRequest :: ListMySegmentsRequest(tenant: adt(strata.types.TenantId, [])).
derive $ListMySegmentsRequest :: [eq, cmp].
type $ListMySegmentsResponse :: ListMySegmentsResponse(segments: array(adt(strata.types.SegmentSummary, []))).
derive $ListMySegmentsResponse :: [eq, cmp].
type $ListMySegmentsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListMySegmentsError :: [eq, cmp].

type $CountSegmentMembersRequest :: CountSegmentMembersRequest(tenant: adt(strata.types.TenantId, []), segment: adt(strata.types.SegmentId, [])).
derive $CountSegmentMembersRequest :: [eq, cmp].
type $CountSegmentMembersResponse :: CountSegmentMembersResponse(count: adt(strata.types.SegmentCount, [])).
derive $CountSegmentMembersResponse :: [eq, cmp].
type $CountSegmentMembersError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | ScanBoundExceeded(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $CountSegmentMembersError :: [eq, cmp].

type $PreviewSegmentPredicateRequest :: PreviewSegmentPredicateRequest(tenant: adt(strata.types.TenantId, []), subject_type: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expression, []), principal_field: option(adt(strata.types.FieldId, [])), cursor: option(str), limit: option(u32)).
derive $PreviewSegmentPredicateRequest :: [eq, cmp].
type $PreviewSegmentPredicateResponse :: PreviewSegmentPredicateResponse(preview: adt(strata.types.SegmentPreview, []), next: option(str)).
derive $PreviewSegmentPredicateResponse :: [eq, cmp].
type $PreviewSegmentPredicateError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $PreviewSegmentPredicateError :: [eq, cmp].

type $ResolveSettingForRequest :: ResolveSettingForRequest(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, []), setting: adt(strata.types.SettingId, [])).
derive $ResolveSettingForRequest :: [eq, cmp].
type $ResolveSettingForResponse :: ResolveSettingForResponse(resolution: adt(strata.types.SettingResolution, [])).
derive $ResolveSettingForResponse :: [eq, cmp].
type $ResolveSettingForError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $ResolveSettingForError :: [eq, cmp].

type $DefineTriggerRequest :: DefineTriggerRequest(tenant: adt(strata.types.TenantId, []), trigger: adt(strata.types.TriggerDef, [])).
derive $DefineTriggerRequest :: [eq, cmp].
type $DefineTriggerResponse :: DefineTriggerResponse(version: u64).
derive $DefineTriggerResponse :: [eq, cmp].
type $DefineTriggerError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | FieldForbidden(v: adt(strata.types.ApiError, [])) | OutsideCatalogue(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | LimitReached(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DefineTriggerError :: [eq, cmp].

type $RemoveTriggerRequest :: RemoveTriggerRequest(tenant: adt(strata.types.TenantId, []), trigger: adt(strata.types.TriggerId, [])).
derive $RemoveTriggerRequest :: [eq, cmp].
type $RemoveTriggerResponse :: RemoveTriggerResponse().
derive $RemoveTriggerResponse :: [eq, cmp].
type $RemoveTriggerError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveTriggerError :: [eq, cmp].

type $DefineAutomationRequest :: DefineAutomationRequest(tenant: adt(strata.types.TenantId, []), automation: adt(strata.types.AutomationDef, [])).
type $DefineAutomationResponse :: DefineAutomationResponse(version: u64, acting_as: adt(strata.types.PrincipalId, [])).
derive $DefineAutomationResponse :: [eq, cmp].
type $DefineAutomationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | OutsideCatalogue(v: adt(strata.types.ApiError, [])) | RunAsExceeds(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $DefineAutomationError :: [eq, cmp].

type $RemoveAutomationRequest :: RemoveAutomationRequest(tenant: adt(strata.types.TenantId, []), automation: adt(strata.types.WorkflowId, [])).
derive $RemoveAutomationRequest :: [eq, cmp].
type $RemoveAutomationResponse :: RemoveAutomationResponse(cancelled: u32).
derive $RemoveAutomationResponse :: [eq, cmp].
type $RemoveAutomationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RemoveAutomationError :: [eq, cmp].

type $ListAutomationRunsRequest :: ListAutomationRunsRequest(tenant: adt(strata.types.TenantId, []), automation: option(adt(strata.types.WorkflowId, [])), state: option(adt(strata.types.RunState, [])), cursor: option(str), limit: option(u32)).
derive $ListAutomationRunsRequest :: [eq, cmp].
type $ListAutomationRunsResponse :: ListAutomationRunsResponse(runs: array(adt(strata.types.AutomationRunSummary, [])), next: option(str)).
derive $ListAutomationRunsResponse :: [eq, cmp].
type $ListAutomationRunsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListAutomationRunsError :: [eq, cmp].

type $ListAutomationStepsRequest :: ListAutomationStepsRequest(tenant: adt(strata.types.TenantId, []), run: adt(strata.types.RunId, []), cursor: option(str), limit: option(u32)).
derive $ListAutomationStepsRequest :: [eq, cmp].
type $ListAutomationStepsResponse :: ListAutomationStepsResponse(steps: array(adt(strata.types.AutomationStepSummary, [])), next: option(str)).
derive $ListAutomationStepsResponse :: [eq, cmp].
type $ListAutomationStepsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListAutomationStepsError :: [eq, cmp].

type $ListAutomationExceptionsRequest :: ListAutomationExceptionsRequest(tenant: adt(strata.types.TenantId, []), kind: option(adt(strata.types.AutomationExceptionKind, [])), unsettled: option(bool), cursor: option(str), limit: option(u32)).
derive $ListAutomationExceptionsRequest :: [eq, cmp].
type $ListAutomationExceptionsResponse :: ListAutomationExceptionsResponse(exceptions: array(adt(strata.types.AutomationExceptionSummary, [])), next: option(str)).
derive $ListAutomationExceptionsResponse :: [eq, cmp].
type $ListAutomationExceptionsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListAutomationExceptionsError :: [eq, cmp].

type $SettleAutomationExceptionRequest :: SettleAutomationExceptionRequest(tenant: adt(strata.types.TenantId, []), exception: adt(strata.types.Identifier, []), action: adt(strata.types.ExceptionAction, [])).
derive $SettleAutomationExceptionRequest :: [eq, cmp].
type $SettleAutomationExceptionResponse :: SettleAutomationExceptionResponse(job: option(adt(strata.types.JobId, []))).
derive $SettleAutomationExceptionResponse :: [eq, cmp].
type $SettleAutomationExceptionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $SettleAutomationExceptionError :: [eq, cmp].

type $RecheckAutomationAuthorityRequest :: RecheckAutomationAuthorityRequest(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, [])).
derive $RecheckAutomationAuthorityRequest :: [eq, cmp].
type $RecheckAutomationAuthorityResponse :: RecheckAutomationAuthorityResponse(suspended: array(adt(strata.types.WorkflowId, []))).
derive $RecheckAutomationAuthorityResponse :: [eq, cmp].
type $RecheckAutomationAuthorityError :: .

type $ListSignInProvidersRequest :: ListSignInProvidersRequest().
derive $ListSignInProvidersRequest :: [eq, cmp].
type $ListSignInProvidersResponse :: ListSignInProvidersResponse(providers: adt(strata.types.Json, [])).
type $ListSignInProvidersError :: Unavailable(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $ListSignInProvidersError :: [eq, cmp].

type $StartPasskeyRegistrationRequest :: StartPasskeyRegistrationRequest().
derive $StartPasskeyRegistrationRequest :: [eq, cmp].
type $StartPasskeyRegistrationResponse :: StartPasskeyRegistrationResponse(challenge: adt(strata.types.ChallengeId, []), options: adt(strata.types.Json, [])).
type $StartPasskeyRegistrationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $StartPasskeyRegistrationError :: [eq, cmp].

type $StepUpSessionRequest :: StepUpSessionRequest(password: option(adt(strata.types.Secret, [])), code: option(adt(strata.types.Secret, [])), challenge: option(adt(strata.types.ChallengeId, [])), assertion: option(bytes)).
type $StepUpSessionResponse :: StepUpSessionResponse(authenticated_at: adt(strata.types.Timestamp, [])).
derive $StepUpSessionResponse :: [eq, cmp].
type $StepUpSessionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $StepUpSessionError :: [eq, cmp].

type $ListFactorsRequest :: ListFactorsRequest().
derive $ListFactorsRequest :: [eq, cmp].
type $ListFactorsResponse :: ListFactorsResponse(totp: bool, passkeys: u64, recovery_codes: u64, realm_requires: bool, step_up_age: u64, authenticated_at: adt(strata.types.Timestamp, [])).
derive $ListFactorsResponse :: [eq, cmp].
type $ListFactorsError :: Unauthenticated(v: adt(strata.types.ApiError, [])).
derive $ListFactorsError :: [eq, cmp].

type $StartTotpEnrolmentRequest :: StartTotpEnrolmentRequest().
derive $StartTotpEnrolmentRequest :: [eq, cmp].
type $StartTotpEnrolmentResponse :: StartTotpEnrolmentResponse(secret: adt(strata.types.Secret, []), uri: adt(strata.types.Secret, []), digits: u64, period: u64).
type $StartTotpEnrolmentError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $StartTotpEnrolmentError :: [eq, cmp].

type $ConfirmTotpEnrolmentRequest :: ConfirmTotpEnrolmentRequest(code: adt(strata.types.Secret, [])).
type $ConfirmTotpEnrolmentResponse :: ConfirmTotpEnrolmentResponse(enabled: bool).
derive $ConfirmTotpEnrolmentResponse :: [eq, cmp].
type $ConfirmTotpEnrolmentError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $ConfirmTotpEnrolmentError :: [eq, cmp].

type $RemoveTotpFactorRequest :: RemoveTotpFactorRequest().
derive $RemoveTotpFactorRequest :: [eq, cmp].
type $RemoveTotpFactorResponse :: RemoveTotpFactorResponse(enabled: bool).
derive $RemoveTotpFactorResponse :: [eq, cmp].
type $RemoveTotpFactorError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $RemoveTotpFactorError :: [eq, cmp].

type $RegenerateRecoveryCodesRequest :: RegenerateRecoveryCodesRequest().
derive $RegenerateRecoveryCodesRequest :: [eq, cmp].
type $RegenerateRecoveryCodesResponse :: RegenerateRecoveryCodesResponse(codes: array(adt(strata.types.Secret, [])), left: u64).
type $RegenerateRecoveryCodesError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $RegenerateRecoveryCodesError :: [eq, cmp].

type $CompleteRecoveryRequest :: CompleteRecoveryRequest(challenge: adt(strata.types.ChallengeId, []), token: adt(strata.types.Secret, []), password: adt(strata.types.Secret, [])).
type $CompleteRecoveryResponse :: CompleteRecoveryResponse(recovered: bool, second_factor: bool).
derive $CompleteRecoveryResponse :: [eq, cmp].
type $CompleteRecoveryError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $CompleteRecoveryError :: [eq, cmp].

type $CancelRecoveryRequest :: CancelRecoveryRequest(challenge: adt(strata.types.ChallengeId, []), cancel: adt(strata.types.Secret, [])).
type $CancelRecoveryResponse :: CancelRecoveryResponse(cancelled: bool).
derive $CancelRecoveryResponse :: [eq, cmp].
type $CancelRecoveryError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $CancelRecoveryError :: [eq, cmp].

type $RevokeOtherSessionsRequest :: RevokeOtherSessionsRequest().
derive $RevokeOtherSessionsRequest :: [eq, cmp].
type $RevokeOtherSessionsResponse :: RevokeOtherSessionsResponse(revoked: u64).
derive $RevokeOtherSessionsResponse :: [eq, cmp].
type $RevokeOtherSessionsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $RevokeOtherSessionsError :: [eq, cmp].

type $ListIdentityClientsRequest :: ListIdentityClientsRequest().
derive $ListIdentityClientsRequest :: [eq, cmp].
type $ListIdentityClientsResponse :: ListIdentityClientsResponse(clients: adt(strata.types.Json, [])).
type $ListIdentityClientsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $ListIdentityClientsError :: [eq, cmp].

type $IntrospectTokenOverHttpRequest :: IntrospectTokenOverHttpRequest(token: adt(strata.types.Secret, [])).
type $IntrospectTokenOverHttpResponse :: IntrospectTokenOverHttpResponse(active: bool, scope: option(array(str)), subject: option(adt(strata.types.PrincipalId, [])), expires_at: option(adt(strata.types.Timestamp, []))).
derive $IntrospectTokenOverHttpResponse :: [eq, cmp].
type $IntrospectTokenOverHttpError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $IntrospectTokenOverHttpError :: [eq, cmp].

type $ServeJwksDocumentRequest :: ServeJwksDocumentRequest().
derive $ServeJwksDocumentRequest :: [eq, cmp].
type $ServeJwksDocumentResponse :: ServeJwksDocumentResponse(keys: array(adt(strata.types.PublicKey, []))).
derive $ServeJwksDocumentResponse :: [eq, cmp].
type $ServeJwksDocumentError :: Throttled(v: adt(strata.types.ApiError, [])).
derive $ServeJwksDocumentError :: [eq, cmp].

type $AcceptSiteInvitationRequest :: AcceptSiteInvitationRequest(challenge: adt(strata.types.ChallengeId, []), token: adt(strata.types.Secret, []), password: adt(strata.types.Secret, [])).
type $AcceptSiteInvitationResponse :: AcceptSiteInvitationResponse(accepted: bool, login: str).
derive $AcceptSiteInvitationResponse :: [eq, cmp].
type $AcceptSiteInvitationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $AcceptSiteInvitationError :: [eq, cmp].

type $ReadLabOverviewRequest :: ReadLabOverviewRequest().
derive $ReadLabOverviewRequest :: [eq, cmp].
type $ReadLabOverviewResponse :: ReadLabOverviewResponse(tenant: adt(strata.types.Json, []), kernel_version: str, objects: adt(strata.types.Json, []), workflows: adt(strata.types.Json, []), policies: adt(strata.types.Json, []), roles: adt(strata.types.Json, []), queries: adt(strata.types.Json, []), views: adt(strata.types.Json, []), members: adt(strata.types.Json, []), snapshots: adt(strata.types.Json, []), presets: adt(strata.types.Json, []), classes: adt(strata.types.Json, []), verification: adt(strata.types.Json, []), recent_runs: adt(strata.types.Json, []), runs_kept: adt(strata.types.Json, [])).
type $ReadLabOverviewError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadLabOverviewError :: [eq, cmp].

type $RunLabProjectionRequest :: RunLabProjectionRequest(change: str, existing: str, source: str, steps: option(u64), seed: option(u64), faults: option(bool), apply_at: option(u64), revision: option(u64), require_current: option(bool), idempotency_key: option(str)).
derive $RunLabProjectionRequest :: [eq, cmp].
type $RunLabProjectionResponse :: RunLabProjectionResponse(run: str, revision: u64, current_revision: u64).
derive $RunLabProjectionResponse :: [eq, cmp].
type $RunLabProjectionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $RunLabProjectionError :: [eq, cmp].

type $ReadLabRunRequest :: ReadLabRunRequest(id: str).
derive $ReadLabRunRequest :: [eq, cmp].
type $ReadLabRunResponse :: ReadLabRunResponse(id: str, status: str, summary: adt(strata.types.Json, []), result: adt(strata.types.Json, []), retention: str).
type $ReadLabRunError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $ReadLabRunError :: [eq, cmp].

type $ReplayLabJournalRequest :: ReplayLabJournalRequest().
derive $ReplayLabJournalRequest :: [eq, cmp].
type $ReplayLabJournalResponse :: ReplayLabJournalResponse(report: adt(strata.types.Json, []), live_revision: u64, class: str, establishes: str, does_not_establish: array(str)).
type $ReplayLabJournalError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReplayLabJournalError :: [eq, cmp].

type $VerifyLabProofsRequest :: VerifyLabProofsRequest().
derive $VerifyLabProofsRequest :: [eq, cmp].
type $VerifyLabProofsResponse :: VerifyLabProofsResponse(run: str).
derive $VerifyLabProofsResponse :: [eq, cmp].
type $VerifyLabProofsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $VerifyLabProofsError :: [eq, cmp].

type $ReadDiagnosticsRequest :: ReadDiagnosticsRequest().
derive $ReadDiagnosticsRequest :: [eq, cmp].
type $ReadDiagnosticsResponse :: ReadDiagnosticsResponse(backend: adt(strata.types.Json, [])).
type $ReadDiagnosticsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])).
derive $ReadDiagnosticsError :: [eq, cmp].

type $RunDevelopmentActionRequest :: RunDevelopmentActionRequest(action: str).
derive $RunDevelopmentActionRequest :: [eq, cmp].
type $RunDevelopmentActionResponse :: RunDevelopmentActionResponse(reset: option(bool), tenant: option(str), messages: option(array(adt(strata.types.Json, []))), aged: option(bool), expired: option(bool)).
type $RunDevelopmentActionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])).
derive $RunDevelopmentActionError :: [eq, cmp].

type $AcceptOwnerInvitationRequest :: AcceptOwnerInvitationRequest(challenge: str, token: str, password: str).
derive $AcceptOwnerInvitationRequest :: [eq, cmp].
type $AcceptOwnerInvitationResponse :: AcceptOwnerInvitationResponse(accepted: bool, login: str).
derive $AcceptOwnerInvitationResponse :: [eq, cmp].
type $AcceptOwnerInvitationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])).
derive $AcceptOwnerInvitationError :: [eq, cmp].

type $WithdrawInvitationRequest :: WithdrawInvitationRequest(invitation: adt(strata.types.InvitationId, []), idempotency_key: option(str)).
derive $WithdrawInvitationRequest :: [eq, cmp].
type $WithdrawInvitationResponse :: WithdrawInvitationResponse(revision: u64, event_seq: u64).
derive $WithdrawInvitationResponse :: [eq, cmp].
type $WithdrawInvitationError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | Unavailable(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | IdempotencyMismatch(v: adt(strata.types.ApiError, [])).
derive $WithdrawInvitationError :: [eq, cmp].

type $ListErasureReceiptsRequest :: ListErasureReceiptsRequest(tenant: adt(strata.types.TenantId, [])).
derive $ListErasureReceiptsRequest :: [eq, cmp].
type $ListErasureReceiptsResponse :: ListErasureReceiptsResponse(receipts: array(adt(strata.types.ErasureReceipt, []))).
derive $ListErasureReceiptsResponse :: [eq, cmp].
type $ListErasureReceiptsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListErasureReceiptsError :: [eq, cmp].

type $CreateWebhookSubscriptionRequest :: CreateWebhookSubscriptionRequest(tenant: adt(strata.types.TenantId, []), target: adt(strata.types.Url, [])).
derive $CreateWebhookSubscriptionRequest :: [eq, cmp].
type $CreateWebhookSubscriptionResponse :: CreateWebhookSubscriptionResponse(subscription: adt(strata.types.Identifier, []), secret: adt(strata.types.Secret, [])).
type $CreateWebhookSubscriptionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $CreateWebhookSubscriptionError :: [eq, cmp].

type $RotateWebhookSubscriptionSecretRequest :: RotateWebhookSubscriptionSecretRequest(tenant: adt(strata.types.TenantId, []), subscription: adt(strata.types.Identifier, [])).
derive $RotateWebhookSubscriptionSecretRequest :: [eq, cmp].
type $RotateWebhookSubscriptionSecretResponse :: RotateWebhookSubscriptionSecretResponse(secret: adt(strata.types.Secret, []), previous_valid_until: adt(strata.types.Timestamp, [])).
type $RotateWebhookSubscriptionSecretError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $RotateWebhookSubscriptionSecretError :: [eq, cmp].

type $FetchSubjectExportRequest :: FetchSubjectExportRequest(tenant: adt(strata.types.TenantId, []), export: adt(strata.types.ArchiveRef, [])).
derive $FetchSubjectExportRequest :: [eq, cmp].
type $FetchSubjectExportResponse :: FetchSubjectExportResponse(state: str, expires_at: adt(strata.types.Timestamp, []), document: option(adt(strata.types.ValueMap, []))).
derive $FetchSubjectExportResponse :: [eq, cmp].
type $FetchSubjectExportError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $FetchSubjectExportError :: [eq, cmp].

type $LiftSubjectRestrictionRequest :: LiftSubjectRestrictionRequest(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.PrincipalId, [])).
derive $LiftSubjectRestrictionRequest :: [eq, cmp].
type $LiftSubjectRestrictionResponse :: LiftSubjectRestrictionResponse(lifted: bool).
derive $LiftSubjectRestrictionResponse :: [eq, cmp].
type $LiftSubjectRestrictionError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $LiftSubjectRestrictionError :: [eq, cmp].

type $ReleaseLegalHoldRequest :: ReleaseLegalHoldRequest(tenant: adt(strata.types.TenantId, []), hold: adt(strata.types.HoldId, [])).
derive $ReleaseLegalHoldRequest :: [eq, cmp].
type $ReleaseLegalHoldResponse :: ReleaseLegalHoldResponse(released_at: adt(strata.types.Timestamp, [])).
derive $ReleaseLegalHoldResponse :: [eq, cmp].
type $ReleaseLegalHoldError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ReleaseLegalHoldError :: [eq, cmp].

type $ListLegalHoldsRequest :: ListLegalHoldsRequest(tenant: adt(strata.types.TenantId, [])).
derive $ListLegalHoldsRequest :: [eq, cmp].
type $ListLegalHoldsResponse :: ListLegalHoldsResponse(holds: array(adt(strata.types.Json, []))).
type $ListLegalHoldsError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ListLegalHoldsError :: [eq, cmp].

type $ApplyLabChangeRequest :: ApplyLabChangeRequest(run: option(str), change: option(str), existing: option(str), revision: option(u64), schema_version: option(adt(strata.types.SchemaVersion, []))).
derive $ApplyLabChangeRequest :: [eq, cmp].
type $ApplyLabChangeResponse :: ApplyLabChangeResponse(version: adt(strata.types.SchemaVersion, []), revision: u64).
derive $ApplyLabChangeResponse :: [eq, cmp].
type $ApplyLabChangeError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | Invalid(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | Conflict(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])).
derive $ApplyLabChangeError :: [eq, cmp].

type $CheckDomainBindingRequest :: CheckDomainBindingRequest(tenant: adt(strata.types.TenantId, []), host: adt(strata.types.Host, [])).
derive $CheckDomainBindingRequest :: [eq, cmp].
type $CheckDomainBindingResponse :: CheckDomainBindingResponse(binding: adt(strata.types.DomainBinding, [])).
derive $CheckDomainBindingResponse :: [eq, cmp].
type $CheckDomainBindingError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $CheckDomainBindingError :: [eq, cmp].

type $SetPrimaryDomainRequest :: SetPrimaryDomainRequest(tenant: adt(strata.types.TenantId, []), host: adt(strata.types.Host, [])).
derive $SetPrimaryDomainRequest :: [eq, cmp].
type $SetPrimaryDomainResponse :: SetPrimaryDomainResponse(binding: adt(strata.types.DomainBinding, [])).
derive $SetPrimaryDomainResponse :: [eq, cmp].
type $SetPrimaryDomainError :: Unauthenticated(v: adt(strata.types.ApiError, [])) | Forbidden(v: adt(strata.types.ApiError, [])) | NotFound(v: adt(strata.types.ApiError, [])) | StepUpRequired(v: adt(strata.types.ApiError, [])) | TenantMismatch(v: adt(strata.types.ApiError, [])) | Throttled(v: adt(strata.types.ApiError, [])).
derive $SetPrimaryDomainError :: [eq, cmp].
