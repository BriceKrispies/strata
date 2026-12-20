module strata.fn.

def $contract_decide_intent :: arrow(adt(strata.types.DecideIntentRequest, []), [], adt(strata.types.DecideIntentResponse, [])).
$contract_decide_intent(Request1) := hole(adt(strata.types.DecideIntentResponse, []), "contract-handler:derived-pure:kernel-transition").
note $contract_decide_intent :: doc("Contract decide-intent. Its specification facts are the typed value $spec_contract_decide_intent of 20-spec-sections.nl.").

def $contract_plan_intent_needs :: arrow(adt(strata.types.PlanIntentNeedsRequest, []), [], adt(strata.types.PlanIntentNeedsResponse, [])).
$contract_plan_intent_needs(Request1) := hole(adt(strata.types.PlanIntentNeedsResponse, []), "contract-handler:derived-pure:needs").
note $contract_plan_intent_needs :: doc("Contract plan-intent-needs. Its specification facts are the typed value $spec_contract_plan_intent_needs of 20-spec-sections.nl.").

def $contract_answer_read :: arrow(adt(strata.types.AnswerReadRequest, []), [], adt(strata.types.AnswerReadResponse, [])).
$contract_answer_read(Request1) := hole(adt(strata.types.AnswerReadResponse, []), "contract-handler:derived-pure:kernel-read").
note $contract_answer_read :: doc("Contract answer-read. Its specification facts are the typed value $spec_contract_answer_read of 20-spec-sections.nl.").

def $contract_plan_read_needs :: arrow(adt(strata.types.PlanReadNeedsRequest, []), [], adt(strata.types.PlanReadNeedsResponse, [])).
$contract_plan_read_needs(Request1) := hole(adt(strata.types.PlanReadNeedsResponse, []), "contract-handler:derived-pure:read-needs").
note $contract_plan_read_needs :: doc("Contract plan-read-needs. Its specification facts are the typed value $spec_contract_plan_read_needs of 20-spec-sections.nl.").

def $contract_check_record_visibility :: arrow(adt(strata.types.CheckRecordVisibilityRequest, []), [], adt(strata.types.CheckRecordVisibilityResponse, [])).
$contract_check_record_visibility(Request1) := hole(adt(strata.types.CheckRecordVisibilityResponse, []), "contract-handler:derived-pure:visible").
note $contract_check_record_visibility :: doc("Contract check-record-visibility. Its specification facts are the typed value $spec_contract_check_record_visibility of 20-spec-sections.nl.").

def $contract_apply_state_delta :: arrow(adt(strata.types.ApplyStateDeltaRequest, []), [], adt(strata.types.ApplyStateDeltaResponse, [])).
$contract_apply_state_delta(Request1) := hole(adt(strata.types.ApplyStateDeltaResponse, []), "contract-handler:derived-pure:apply-delta").
note $contract_apply_state_delta :: doc("Contract apply-state-delta. Its specification facts are the typed value $spec_contract_apply_state_delta of 20-spec-sections.nl.").

def $contract_plan_schema_migration :: arrow(adt(strata.types.PlanSchemaMigrationRequest, []), [], adt(strata.types.PlanSchemaMigrationResponse, [])).
$contract_plan_schema_migration(Request1) := hole(adt(strata.types.PlanSchemaMigrationResponse, []), "contract-handler:derived-pure:kernel-plan-migration").
note $contract_plan_schema_migration :: doc("Contract plan-schema-migration. Its specification facts are the typed value $spec_contract_plan_schema_migration of 20-spec-sections.nl.").

def $contract_store_capabilities :: arrow(adt(strata.types.StoreCapabilitiesRequest, []), [], adt(strata.types.StoreCapabilitiesResponse, [])).
$contract_store_capabilities(Request1) := hole(adt(strata.types.StoreCapabilitiesResponse, []), "contract-handler:by-store-contract").
note $contract_store_capabilities :: doc("Contract store-capabilities. Its specification facts are the typed value $spec_contract_store_capabilities of 20-spec-sections.nl.").

def $contract_store_health :: arrow(adt(strata.types.StoreHealthRequest, []), [], adt(strata.types.StoreHealthResponse, [])).
$contract_store_health(Request1) := hole(adt(strata.types.StoreHealthResponse, []), "contract-handler:by-store-contract").
note $contract_store_health :: doc("Contract store-health. Its specification facts are the typed value $spec_contract_store_health of 20-spec-sections.nl.").

def $contract_list_storage_migrations :: arrow(adt(strata.types.ListStorageMigrationsRequest, []), [], adt(strata.types.ListStorageMigrationsResponse, [])).
$contract_list_storage_migrations(Request1) := hole(adt(strata.types.ListStorageMigrationsResponse, []), "contract-handler:by-store-contract").
note $contract_list_storage_migrations :: doc("Contract list-storage-migrations. Its specification facts are the typed value $spec_contract_list_storage_migrations of 20-spec-sections.nl.").

def $contract_list_store_tenants :: arrow(adt(strata.types.ListStoreTenantsRequest, []), [], adt(strata.types.ListStoreTenantsResponse, [])).
$contract_list_store_tenants(Request1) := hole(adt(strata.types.ListStoreTenantsResponse, []), "contract-handler:by-store-contract").
note $contract_list_store_tenants :: doc("Contract list-store-tenants. Its specification facts are the typed value $spec_contract_list_store_tenants of 20-spec-sections.nl.").

def $contract_load_tenant :: arrow(adt(strata.types.LoadTenantRequest, []), [], adt(strata.types.LoadTenantResponse, [])).
$contract_load_tenant(Request1) := hole(adt(strata.types.LoadTenantResponse, []), "contract-handler:by-store-contract").
note $contract_load_tenant :: doc("Contract load-tenant. Its specification facts are the typed value $spec_contract_load_tenant of 20-spec-sections.nl.").

def $contract_load_complete_tenant :: arrow(adt(strata.types.LoadCompleteTenantRequest, []), [], adt(strata.types.LoadCompleteTenantResponse, [])).
$contract_load_complete_tenant(Request1) := hole(adt(strata.types.LoadCompleteTenantResponse, []), "contract-handler:by-store-contract").
note $contract_load_complete_tenant :: doc("Contract load-complete-tenant. Its specification facts are the typed value $spec_contract_load_complete_tenant of 20-spec-sections.nl.").

def $contract_commit_transition :: arrow(adt(strata.types.CommitTransitionRequest, []), [], adt(strata.types.CommitTransitionResponse, [])).
$contract_commit_transition(Request1) := hole(adt(strata.types.CommitTransitionResponse, []), "contract-handler:by-store-contract").
note $contract_commit_transition :: doc("Contract commit-transition. Its specification facts are the typed value $spec_contract_commit_transition of 20-spec-sections.nl.").

def $contract_list_events_after :: arrow(adt(strata.types.ListEventsAfterRequest, []), [], adt(strata.types.ListEventsAfterResponse, [])).
$contract_list_events_after(Request1) := hole(adt(strata.types.ListEventsAfterResponse, []), "contract-handler:by-store-contract").
note $contract_list_events_after :: doc("Contract list-events-after. Its specification facts are the typed value $spec_contract_list_events_after of 20-spec-sections.nl.").

def $contract_list_outbox :: arrow(adt(strata.types.ListOutboxRequest, []), [], adt(strata.types.ListOutboxResponse, [])).
$contract_list_outbox(Request1) := hole(adt(strata.types.ListOutboxResponse, []), "contract-handler:by-store-contract").
note $contract_list_outbox :: doc("Contract list-outbox. Its specification facts are the typed value $spec_contract_list_outbox of 20-spec-sections.nl.").

def $contract_mark_outbox_published :: arrow(adt(strata.types.MarkOutboxPublishedRequest, []), [], adt(strata.types.MarkOutboxPublishedResponse, [])).
$contract_mark_outbox_published(Request1) := hole(adt(strata.types.MarkOutboxPublishedResponse, []), "contract-handler:by-store-contract").
note $contract_mark_outbox_published :: doc("Contract mark-outbox-published. Its specification facts are the typed value $spec_contract_mark_outbox_published of 20-spec-sections.nl.").

def $contract_list_journal_after :: arrow(adt(strata.types.ListJournalAfterRequest, []), [], adt(strata.types.ListJournalAfterResponse, [])).
$contract_list_journal_after(Request1) := hole(adt(strata.types.ListJournalAfterResponse, []), "contract-handler:by-store-contract").
note $contract_list_journal_after :: doc("Contract list-journal-after. Its specification facts are the typed value $spec_contract_list_journal_after of 20-spec-sections.nl.").

def $contract_put_session :: arrow(adt(strata.types.PutSessionRequest, []), [], adt(strata.types.PutSessionResponse, [])).
$contract_put_session(Request1) := hole(adt(strata.types.PutSessionResponse, []), "contract-handler:by-store-contract").
note $contract_put_session :: doc("Contract put-session. Its specification facts are the typed value $spec_contract_put_session of 20-spec-sections.nl.").

def $contract_find_session_by_token :: arrow(adt(strata.types.FindSessionByTokenRequest, []), [], adt(strata.types.FindSessionByTokenResponse, [])).
$contract_find_session_by_token(Request1) := hole(adt(strata.types.FindSessionByTokenResponse, []), "contract-handler:by-store-contract").
note $contract_find_session_by_token :: doc("Contract find-session-by-token. Its specification facts are the typed value $spec_contract_find_session_by_token of 20-spec-sections.nl.").

def $contract_find_session_by_id :: arrow(adt(strata.types.FindSessionByIdRequest, []), [], adt(strata.types.FindSessionByIdResponse, [])).
$contract_find_session_by_id(Request1) := hole(adt(strata.types.FindSessionByIdResponse, []), "contract-handler:by-store-contract").
note $contract_find_session_by_id :: doc("Contract find-session-by-id. Its specification facts are the typed value $spec_contract_find_session_by_id of 20-spec-sections.nl.").

def $contract_list_live_sessions :: arrow(adt(strata.types.ListLiveSessionsRequest, []), [], adt(strata.types.ListLiveSessionsResponse, [])).
$contract_list_live_sessions(Request1) := hole(adt(strata.types.ListLiveSessionsResponse, []), "contract-handler:by-store-contract").
note $contract_list_live_sessions :: doc("Contract list-live-sessions. Its specification facts are the typed value $spec_contract_list_live_sessions of 20-spec-sections.nl.").

def $contract_purge_ended_sessions :: arrow(adt(strata.types.PurgeEndedSessionsRequest, []), [], adt(strata.types.PurgeEndedSessionsResponse, [])).
$contract_purge_ended_sessions(Request1) := hole(adt(strata.types.PurgeEndedSessionsResponse, []), "contract-handler:by-store-contract").
note $contract_purge_ended_sessions :: doc("Contract purge-ended-sessions. Its specification facts are the typed value $spec_contract_purge_ended_sessions of 20-spec-sections.nl.").

def $contract_put_account :: arrow(adt(strata.types.PutAccountRequest, []), [], adt(strata.types.PutAccountResponse, [])).
$contract_put_account(Request1) := hole(adt(strata.types.PutAccountResponse, []), "contract-handler:by-store-contract").
note $contract_put_account :: doc("Contract put-account. Its specification facts are the typed value $spec_contract_put_account of 20-spec-sections.nl.").

def $contract_find_account :: arrow(adt(strata.types.FindAccountRequest, []), [], adt(strata.types.FindAccountResponse, [])).
$contract_find_account(Request1) := hole(adt(strata.types.FindAccountResponse, []), "contract-handler:by-store-contract").
note $contract_find_account :: doc("Contract find-account. Its specification facts are the typed value $spec_contract_find_account of 20-spec-sections.nl.").

def $contract_create_snapshot :: arrow(adt(strata.types.CreateSnapshotRequest, []), [], adt(strata.types.CreateSnapshotResponse, [])).
$contract_create_snapshot(Request1) := hole(adt(strata.types.CreateSnapshotResponse, []), "contract-handler:by-store-contract").
note $contract_create_snapshot :: doc("Contract create-snapshot. Its specification facts are the typed value $spec_contract_create_snapshot of 20-spec-sections.nl.").

def $contract_list_snapshots :: arrow(adt(strata.types.ListSnapshotsRequest, []), [], adt(strata.types.ListSnapshotsResponse, [])).
$contract_list_snapshots(Request1) := hole(adt(strata.types.ListSnapshotsResponse, []), "contract-handler:by-store-contract").
note $contract_list_snapshots :: doc("Contract list-snapshots. Its specification facts are the typed value $spec_contract_list_snapshots of 20-spec-sections.nl.").

def $contract_load_snapshot :: arrow(adt(strata.types.LoadSnapshotRequest, []), [], adt(strata.types.LoadSnapshotResponse, [])).
$contract_load_snapshot(Request1) := hole(adt(strata.types.LoadSnapshotResponse, []), "contract-handler:by-store-contract").
note $contract_load_snapshot :: doc("Contract load-snapshot. Its specification facts are the typed value $spec_contract_load_snapshot of 20-spec-sections.nl.").

def $contract_restore_snapshot :: arrow(adt(strata.types.RestoreSnapshotRequest, []), [], adt(strata.types.RestoreSnapshotResponse, [])).
$contract_restore_snapshot(Request1) := hole(adt(strata.types.RestoreSnapshotResponse, []), "contract-handler:by-store-contract").
note $contract_restore_snapshot :: doc("Contract restore-snapshot. Its specification facts are the typed value $spec_contract_restore_snapshot of 20-spec-sections.nl.").

def $contract_reset_store :: arrow(adt(strata.types.ResetStoreRequest, []), [], adt(strata.types.ResetStoreResponse, [])).
$contract_reset_store(Request1) := hole(adt(strata.types.ResetStoreResponse, []), "contract-handler:by-store-contract").
note $contract_reset_store :: doc("Contract reset-store. Its specification facts are the typed value $spec_contract_reset_store of 20-spec-sections.nl.").

def $contract_execute_intent :: arrow(adt(strata.types.ExecuteIntentRequest, []), [], adt(strata.types.ExecuteIntentResponse, [])).
$contract_execute_intent(Request1) := hole(adt(strata.types.ExecuteIntentResponse, []), "contract-handler:derived-command").
note $contract_execute_intent :: doc("Contract execute-intent. Its specification facts are the typed value $spec_contract_execute_intent of 20-spec-sections.nl.").

def $contract_execute_read :: arrow(adt(strata.types.ExecuteReadRequest, []), [], adt(strata.types.ExecuteReadResponse, [])).
$contract_execute_read(Request1) := hole(adt(strata.types.ExecuteReadResponse, []), "contract-handler:derived-read").
note $contract_execute_read :: doc("Contract execute-read. Its specification facts are the typed value $spec_contract_execute_read of 20-spec-sections.nl.").

def $contract_provision_tenant :: arrow(adt(strata.types.ProvisionTenantRequest, []), [], adt(strata.types.ProvisionTenantResponse, [])).
$contract_provision_tenant(Request1) := hole(adt(strata.types.ProvisionTenantResponse, []), "contract-handler:by-control-plane").
note $contract_provision_tenant :: doc("Contract provision-tenant. Its specification facts are the typed value $spec_contract_provision_tenant of 20-spec-sections.nl.").

def $contract_get_tenant :: arrow(adt(strata.types.GetTenantRequest, []), [], adt(strata.types.GetTenantResponse, [])).
$contract_get_tenant(Request1) := hole(adt(strata.types.GetTenantResponse, []), "contract-handler:by-control-plane").
note $contract_get_tenant :: doc("Contract get-tenant. Its specification facts are the typed value $spec_contract_get_tenant of 20-spec-sections.nl.").

def $contract_resolve_host :: arrow(adt(strata.types.ResolveHostRequest, []), [], adt(strata.types.ResolveHostResponse, [])).
$contract_resolve_host(Request1) := hole(adt(strata.types.ResolveHostResponse, []), "contract-handler:by-control-plane").
note $contract_resolve_host :: doc("Contract resolve-host. Its specification facts are the typed value $spec_contract_resolve_host of 20-spec-sections.nl.").

def $contract_suspend_tenant :: arrow(adt(strata.types.SuspendTenantRequest, []), [], adt(strata.types.SuspendTenantResponse, [])).
$contract_suspend_tenant(Request1) := hole(adt(strata.types.SuspendTenantResponse, []), "contract-handler:by-control-plane").
note $contract_suspend_tenant :: doc("Contract suspend-tenant. Its specification facts are the typed value $spec_contract_suspend_tenant of 20-spec-sections.nl.").

def $contract_resume_tenant :: arrow(adt(strata.types.ResumeTenantRequest, []), [], adt(strata.types.ResumeTenantResponse, [])).
$contract_resume_tenant(Request1) := hole(adt(strata.types.ResumeTenantResponse, []), "contract-handler:by-control-plane").
note $contract_resume_tenant :: doc("Contract resume-tenant. Its specification facts are the typed value $spec_contract_resume_tenant of 20-spec-sections.nl.").

def $contract_export_tenant :: arrow(adt(strata.types.ExportTenantRequest, []), [], adt(strata.types.ExportTenantResponse, [])).
$contract_export_tenant(Request1) := hole(adt(strata.types.ExportTenantResponse, []), "contract-handler:by-control-plane").
note $contract_export_tenant :: doc("Contract export-tenant. Its specification facts are the typed value $spec_contract_export_tenant of 20-spec-sections.nl.").

def $contract_delete_tenant :: arrow(adt(strata.types.DeleteTenantRequest, []), [], adt(strata.types.DeleteTenantResponse, [])).
$contract_delete_tenant(Request1) := hole(adt(strata.types.DeleteTenantResponse, []), "contract-handler:by-control-plane").
note $contract_delete_tenant :: doc("Contract delete-tenant. Its specification facts are the typed value $spec_contract_delete_tenant of 20-spec-sections.nl.").

def $contract_cancel_tenant_deletion :: arrow(adt(strata.types.CancelTenantDeletionRequest, []), [], adt(strata.types.CancelTenantDeletionResponse, [])).
$contract_cancel_tenant_deletion(Request1) := hole(adt(strata.types.CancelTenantDeletionResponse, []), "contract-handler:by-control-plane").
note $contract_cancel_tenant_deletion :: doc("Contract cancel-tenant-deletion. Its specification facts are the typed value $spec_contract_cancel_tenant_deletion of 20-spec-sections.nl.").

def $contract_restore_tenant :: arrow(adt(strata.types.RestoreTenantRequest, []), [], adt(strata.types.RestoreTenantResponse, [])).
$contract_restore_tenant(Request1) := hole(adt(strata.types.RestoreTenantResponse, []), "contract-handler:by-control-plane").
note $contract_restore_tenant :: doc("Contract restore-tenant. Its specification facts are the typed value $spec_contract_restore_tenant of 20-spec-sections.nl.").

def $contract_start_sandbox :: arrow(adt(strata.types.StartSandboxRequest, []), [], adt(strata.types.StartSandboxResponse, [])).
$contract_start_sandbox(Request1) := hole(adt(strata.types.StartSandboxResponse, []), "contract-handler:by-control-plane").
note $contract_start_sandbox :: doc("Contract start-sandbox. Its specification facts are the typed value $spec_contract_start_sandbox of 20-spec-sections.nl.").

def $contract_keep_sandbox :: arrow(adt(strata.types.KeepSandboxRequest, []), [], adt(strata.types.KeepSandboxResponse, [])).
$contract_keep_sandbox(Request1) := hole(adt(strata.types.KeepSandboxResponse, []), "contract-handler:by-control-plane").
note $contract_keep_sandbox :: doc("Contract keep-sandbox. Its specification facts are the typed value $spec_contract_keep_sandbox of 20-spec-sections.nl.").

def $contract_bind_domain :: arrow(adt(strata.types.BindDomainRequest, []), [], adt(strata.types.BindDomainResponse, [])).
$contract_bind_domain(Request1) := hole(adt(strata.types.BindDomainResponse, []), "contract-handler:by-control-plane").
note $contract_bind_domain :: doc("Contract bind-domain. Its specification facts are the typed value $spec_contract_bind_domain of 20-spec-sections.nl.").

def $contract_remove_domain_binding :: arrow(adt(strata.types.RemoveDomainBindingRequest, []), [], adt(strata.types.RemoveDomainBindingResponse, [])).
$contract_remove_domain_binding(Request1) := hole(adt(strata.types.RemoveDomainBindingResponse, []), "contract-handler:by-control-plane").
note $contract_remove_domain_binding :: doc("Contract remove-domain-binding. Its specification facts are the typed value $spec_contract_remove_domain_binding of 20-spec-sections.nl.").

def $contract_change_plan :: arrow(adt(strata.types.ChangePlanRequest, []), [], adt(strata.types.ChangePlanResponse, [])).
$contract_change_plan(Request1) := hole(adt(strata.types.ChangePlanResponse, []), "contract-handler:by-control-plane").
note $contract_change_plan :: doc("Contract change-plan. Its specification facts are the typed value $spec_contract_change_plan of 20-spec-sections.nl.").

def $contract_find_due_tenants :: arrow(adt(strata.types.FindDueTenantsRequest, []), [], adt(strata.types.FindDueTenantsResponse, [])).
$contract_find_due_tenants(Request1) := hole(adt(strata.types.FindDueTenantsResponse, []), "contract-handler:by-control-plane").
note $contract_find_due_tenants :: doc("Contract find-due-tenants. Its specification facts are the typed value $spec_contract_find_due_tenants of 20-spec-sections.nl.").

def $contract_record_next_due :: arrow(adt(strata.types.RecordNextDueRequest, []), [], adt(strata.types.RecordNextDueResponse, [])).
$contract_record_next_due(Request1) := hole(adt(strata.types.RecordNextDueResponse, []), "contract-handler:by-control-plane").
note $contract_record_next_due :: doc("Contract record-next-due. Its specification facts are the typed value $spec_contract_record_next_due of 20-spec-sections.nl.").

def $contract_apply_layout_change :: arrow(adt(strata.types.ApplyLayoutChangeRequest, []), [], adt(strata.types.ApplyLayoutChangeResponse, [])).
$contract_apply_layout_change(Request1) := hole(adt(strata.types.ApplyLayoutChangeResponse, []), "contract-handler:by-control-plane").
note $contract_apply_layout_change :: doc("Contract apply-layout-change. Its specification facts are the typed value $spec_contract_apply_layout_change of 20-spec-sections.nl.").

def $contract_health_check :: arrow(adt(strata.types.HealthCheckRequest, []), [], adt(strata.types.HealthCheckResponse, [])).
$contract_health_check(Request1) := hole(adt(strata.types.HealthCheckResponse, []), "contract-handler:by-runtime").
note $contract_health_check :: doc("Contract health-check. Its specification facts are the typed value $spec_contract_health_check of 20-spec-sections.nl.").

def $contract_sign_in_with_password :: arrow(adt(strata.types.SignInWithPasswordRequest, []), [], adt(strata.types.SignInWithPasswordResponse, [])).
$contract_sign_in_with_password(Request1) := hole(adt(strata.types.SignInWithPasswordResponse, []), "contract-handler:by-identity-service").
note $contract_sign_in_with_password :: doc("Contract sign-in-with-password. Its specification facts are the typed value $spec_contract_sign_in_with_password of 20-spec-sections.nl.").

def $contract_request_sign_in_link :: arrow(adt(strata.types.RequestSignInLinkRequest, []), [], adt(strata.types.RequestSignInLinkResponse, [])).
$contract_request_sign_in_link(Request1) := hole(adt(strata.types.RequestSignInLinkResponse, []), "contract-handler:by-identity-service").
note $contract_request_sign_in_link :: doc("Contract request-sign-in-link. Its specification facts are the typed value $spec_contract_request_sign_in_link of 20-spec-sections.nl.").

def $contract_sign_in_with_link :: arrow(adt(strata.types.SignInWithLinkRequest, []), [], adt(strata.types.SignInWithLinkResponse, [])).
$contract_sign_in_with_link(Request1) := hole(adt(strata.types.SignInWithLinkResponse, []), "contract-handler:by-identity-service").
note $contract_sign_in_with_link :: doc("Contract sign-in-with-link. Its specification facts are the typed value $spec_contract_sign_in_with_link of 20-spec-sections.nl.").

def $contract_sign_in_with_passkey :: arrow(adt(strata.types.SignInWithPasskeyRequest, []), [], adt(strata.types.SignInWithPasskeyResponse, [])).
$contract_sign_in_with_passkey(Request1) := hole(adt(strata.types.SignInWithPasskeyResponse, []), "contract-handler:by-identity-service").
note $contract_sign_in_with_passkey :: doc("Contract sign-in-with-passkey. Its specification facts are the typed value $spec_contract_sign_in_with_passkey of 20-spec-sections.nl.").

def $contract_register_passkey :: arrow(adt(strata.types.RegisterPasskeyRequest, []), [], adt(strata.types.RegisterPasskeyResponse, [])).
$contract_register_passkey(Request1) := hole(adt(strata.types.RegisterPasskeyResponse, []), "contract-handler:by-identity-service").
note $contract_register_passkey :: doc("Contract register-passkey. Its specification facts are the typed value $spec_contract_register_passkey of 20-spec-sections.nl.").

def $contract_verify_second_factor :: arrow(adt(strata.types.VerifySecondFactorRequest, []), [], adt(strata.types.VerifySecondFactorResponse, [])).
$contract_verify_second_factor(Request1) := hole(adt(strata.types.VerifySecondFactorResponse, []), "contract-handler:by-identity-service").
note $contract_verify_second_factor :: doc("Contract verify-second-factor. Its specification facts are the typed value $spec_contract_verify_second_factor of 20-spec-sections.nl.").

def $contract_sign_up :: arrow(adt(strata.types.SignUpRequest, []), [], adt(strata.types.SignUpResponse, [])).
$contract_sign_up(Request1) := hole(adt(strata.types.SignUpResponse, []), "contract-handler:by-identity-service").
note $contract_sign_up :: doc("Contract sign-up. Its specification facts are the typed value $spec_contract_sign_up of 20-spec-sections.nl.").

def $contract_sign_out :: arrow(adt(strata.types.SignOutRequest, []), [], adt(strata.types.SignOutResponse, [])).
$contract_sign_out(Request1) := hole(adt(strata.types.SignOutResponse, []), "contract-handler:by-identity-service").
note $contract_sign_out :: doc("Contract sign-out. Its specification facts are the typed value $spec_contract_sign_out of 20-spec-sections.nl.").

def $contract_look_up_session :: arrow(adt(strata.types.LookUpSessionRequest, []), [], adt(strata.types.LookUpSessionResponse, [])).
$contract_look_up_session(Request1) := hole(adt(strata.types.LookUpSessionResponse, []), "contract-handler:by-identity-service").
note $contract_look_up_session :: doc("Contract look-up-session. Its specification facts are the typed value $spec_contract_look_up_session of 20-spec-sections.nl.").

def $contract_list_sessions :: arrow(adt(strata.types.ListSessionsRequest, []), [], adt(strata.types.ListSessionsResponse, [])).
$contract_list_sessions(Request1) := hole(adt(strata.types.ListSessionsResponse, []), "contract-handler:by-identity-service").
note $contract_list_sessions :: doc("Contract list-sessions. Its specification facts are the typed value $spec_contract_list_sessions of 20-spec-sections.nl.").

def $contract_revoke_session :: arrow(adt(strata.types.RevokeSessionRequest, []), [], adt(strata.types.RevokeSessionResponse, [])).
$contract_revoke_session(Request1) := hole(adt(strata.types.RevokeSessionResponse, []), "contract-handler:by-identity-service").
note $contract_revoke_session :: doc("Contract revoke-session. Its specification facts are the typed value $spec_contract_revoke_session of 20-spec-sections.nl.").

def $contract_change_password :: arrow(adt(strata.types.ChangePasswordRequest, []), [], adt(strata.types.ChangePasswordResponse, [])).
$contract_change_password(Request1) := hole(adt(strata.types.ChangePasswordResponse, []), "contract-handler:by-identity-service").
note $contract_change_password :: doc("Contract change-password. Its specification facts are the typed value $spec_contract_change_password of 20-spec-sections.nl.").

def $contract_recover_account :: arrow(adt(strata.types.RecoverAccountRequest, []), [], adt(strata.types.RecoverAccountResponse, [])).
$contract_recover_account(Request1) := hole(adt(strata.types.RecoverAccountResponse, []), "contract-handler:by-identity-service").
note $contract_recover_account :: doc("Contract recover-account. Its specification facts are the typed value $spec_contract_recover_account of 20-spec-sections.nl.").

def $contract_accept_invitation :: arrow(adt(strata.types.AcceptInvitationRequest, []), [], adt(strata.types.AcceptInvitationResponse, [])).
$contract_accept_invitation(Request1) := hole(adt(strata.types.AcceptInvitationResponse, []), "contract-handler:by-identity-service").
note $contract_accept_invitation :: doc("Contract accept-invitation. Its specification facts are the typed value $spec_contract_accept_invitation of 20-spec-sections.nl.").

def $contract_configure_realm :: arrow(adt(strata.types.ConfigureRealmRequest, []), [], adt(strata.types.ConfigureRealmResponse, [])).
$contract_configure_realm(Request1) := hole(adt(strata.types.ConfigureRealmResponse, []), "contract-handler:by-identity-service").
note $contract_configure_realm :: doc("Contract configure-realm. Its specification facts are the typed value $spec_contract_configure_realm of 20-spec-sections.nl.").

def $contract_end_principal_sessions :: arrow(adt(strata.types.EndPrincipalSessionsRequest, []), [], adt(strata.types.EndPrincipalSessionsResponse, [])).
$contract_end_principal_sessions(Request1) := hole(adt(strata.types.EndPrincipalSessionsResponse, []), "contract-handler:by-identity-service").
note $contract_end_principal_sessions :: doc("Contract end-principal-sessions. Its specification facts are the typed value $spec_contract_end_principal_sessions of 20-spec-sections.nl.").

def $contract_start_oidc_sign_in :: arrow(adt(strata.types.StartOidcSignInRequest, []), [], adt(strata.types.StartOidcSignInResponse, [])).
$contract_start_oidc_sign_in(Request1) := hole(adt(strata.types.StartOidcSignInResponse, []), "contract-handler:by-identity-service").
note $contract_start_oidc_sign_in :: doc("Contract start-oidc-sign-in. Its specification facts are the typed value $spec_contract_start_oidc_sign_in of 20-spec-sections.nl.").

def $contract_complete_oidc_sign_in :: arrow(adt(strata.types.CompleteOidcSignInRequest, []), [], adt(strata.types.CompleteOidcSignInResponse, [])).
$contract_complete_oidc_sign_in(Request1) := hole(adt(strata.types.CompleteOidcSignInResponse, []), "contract-handler:by-identity-service").
note $contract_complete_oidc_sign_in :: doc("Contract complete-oidc-sign-in. Its specification facts are the typed value $spec_contract_complete_oidc_sign_in of 20-spec-sections.nl.").

def $contract_serve_saml_metadata :: arrow(adt(strata.types.ServeSamlMetadataRequest, []), [], adt(strata.types.ServeSamlMetadataResponse, [])).
$contract_serve_saml_metadata(Request1) := hole(adt(strata.types.ServeSamlMetadataResponse, []), "contract-handler:by-identity-service").
note $contract_serve_saml_metadata :: doc("Contract serve-saml-metadata. Its specification facts are the typed value $spec_contract_serve_saml_metadata of 20-spec-sections.nl.").

def $contract_consume_saml_assertion :: arrow(adt(strata.types.ConsumeSamlAssertionRequest, []), [], adt(strata.types.ConsumeSamlAssertionResponse, [])).
$contract_consume_saml_assertion(Request1) := hole(adt(strata.types.ConsumeSamlAssertionResponse, []), "contract-handler:by-identity-service").
note $contract_consume_saml_assertion :: doc("Contract consume-saml-assertion. Its specification facts are the typed value $spec_contract_consume_saml_assertion of 20-spec-sections.nl.").

def $contract_provision_user :: arrow(adt(strata.types.ProvisionUserRequest, []), [], adt(strata.types.ProvisionUserResponse, [])).
$contract_provision_user(Request1) := hole(adt(strata.types.ProvisionUserResponse, []), "contract-handler:by-identity-service").
note $contract_provision_user :: doc("Contract provision-user. Its specification facts are the typed value $spec_contract_provision_user of 20-spec-sections.nl.").

def $contract_deprovision_user :: arrow(adt(strata.types.DeprovisionUserRequest, []), [], adt(strata.types.DeprovisionUserResponse, [])).
$contract_deprovision_user(Request1) := hole(adt(strata.types.DeprovisionUserResponse, []), "contract-handler:by-identity-service").
note $contract_deprovision_user :: doc("Contract deprovision-user. Its specification facts are the typed value $spec_contract_deprovision_user of 20-spec-sections.nl.").

def $contract_map_group :: arrow(adt(strata.types.MapGroupRequest, []), [], adt(strata.types.MapGroupResponse, [])).
$contract_map_group(Request1) := hole(adt(strata.types.MapGroupResponse, []), "contract-handler:by-identity-service").
note $contract_map_group :: doc("Contract map-group. Its specification facts are the typed value $spec_contract_map_group of 20-spec-sections.nl.").

def $contract_issue_access_token :: arrow(adt(strata.types.IssueAccessTokenRequest, []), [], adt(strata.types.IssueAccessTokenResponse, [])).
$contract_issue_access_token(Request1) := hole(adt(strata.types.IssueAccessTokenResponse, []), "contract-handler:by-identity-service").
note $contract_issue_access_token :: doc("Contract issue-access-token. Its specification facts are the typed value $spec_contract_issue_access_token of 20-spec-sections.nl.").

def $contract_exchange_token :: arrow(adt(strata.types.ExchangeTokenRequest, []), [], adt(strata.types.ExchangeTokenResponse, [])).
$contract_exchange_token(Request1) := hole(adt(strata.types.ExchangeTokenResponse, []), "contract-handler:by-identity-service").
note $contract_exchange_token :: doc("Contract exchange-token. Its specification facts are the typed value $spec_contract_exchange_token of 20-spec-sections.nl.").

def $contract_introspect_token :: arrow(adt(strata.types.IntrospectTokenRequest, []), [], adt(strata.types.IntrospectTokenResponse, [])).
$contract_introspect_token(Request1) := hole(adt(strata.types.IntrospectTokenResponse, []), "contract-handler:by-identity-service").
note $contract_introspect_token :: doc("Contract introspect-token. Its specification facts are the typed value $spec_contract_introspect_token of 20-spec-sections.nl.").

def $contract_list_signing_keys :: arrow(adt(strata.types.ListSigningKeysRequest, []), [], adt(strata.types.ListSigningKeysResponse, [])).
$contract_list_signing_keys(Request1) := hole(adt(strata.types.ListSigningKeysResponse, []), "contract-handler:by-identity-service").
note $contract_list_signing_keys :: doc("Contract list-signing-keys. Its specification facts are the typed value $spec_contract_list_signing_keys of 20-spec-sections.nl.").

def $contract_revoke_grant :: arrow(adt(strata.types.RevokeGrantRequest, []), [], adt(strata.types.RevokeGrantResponse, [])).
$contract_revoke_grant(Request1) := hole(adt(strata.types.RevokeGrantResponse, []), "contract-handler:by-identity-service").
note $contract_revoke_grant :: doc("Contract revoke-grant. Its specification facts are the typed value $spec_contract_revoke_grant of 20-spec-sections.nl.").

def $contract_create_grant :: arrow(adt(strata.types.CreateGrantRequest, []), [], adt(strata.types.CreateGrantResponse, [])).
$contract_create_grant(Request1) := hole(adt(strata.types.CreateGrantResponse, []), "contract-handler:by-identity-service").
note $contract_create_grant :: doc("Contract create-grant. Its specification facts are the typed value $spec_contract_create_grant of 20-spec-sections.nl.").

def $contract_rotate_client_secret :: arrow(adt(strata.types.RotateClientSecretRequest, []), [], adt(strata.types.RotateClientSecretResponse, [])).
$contract_rotate_client_secret(Request1) := hole(adt(strata.types.RotateClientSecretResponse, []), "contract-handler:by-identity-service").
note $contract_rotate_client_secret :: doc("Contract rotate-client-secret. Its specification facts are the typed value $spec_contract_rotate_client_secret of 20-spec-sections.nl.").

def $contract_schedule_job :: arrow(adt(strata.types.ScheduleJobRequest, []), [], adt(strata.types.ScheduleJobResponse, [])).
$contract_schedule_job(Request1) := hole(adt(strata.types.ScheduleJobResponse, []), "contract-handler:by-automation-worker").
note $contract_schedule_job :: doc("Contract schedule-job. Its specification facts are the typed value $spec_contract_schedule_job of 20-spec-sections.nl.").

def $contract_lease_job :: arrow(adt(strata.types.LeaseJobRequest, []), [], adt(strata.types.LeaseJobResponse, [])).
$contract_lease_job(Request1) := hole(adt(strata.types.LeaseJobResponse, []), "contract-handler:by-automation-worker").
note $contract_lease_job :: doc("Contract lease-job. Its specification facts are the typed value $spec_contract_lease_job of 20-spec-sections.nl.").

def $contract_report_job_result :: arrow(adt(strata.types.ReportJobResultRequest, []), [], adt(strata.types.ReportJobResultResponse, [])).
$contract_report_job_result(Request1) := hole(adt(strata.types.ReportJobResultResponse, []), "contract-handler:by-automation-worker").
note $contract_report_job_result :: doc("Contract report-job-result. Its specification facts are the typed value $spec_contract_report_job_result of 20-spec-sections.nl.").

def $contract_cancel_job :: arrow(adt(strata.types.CancelJobRequest, []), [], adt(strata.types.CancelJobResponse, [])).
$contract_cancel_job(Request1) := hole(adt(strata.types.CancelJobResponse, []), "contract-handler:by-automation-worker").
note $contract_cancel_job :: doc("Contract cancel-job. Its specification facts are the typed value $spec_contract_cancel_job of 20-spec-sections.nl.").

def $contract_retry_job :: arrow(adt(strata.types.RetryJobRequest, []), [], adt(strata.types.RetryJobResponse, [])).
$contract_retry_job(Request1) := hole(adt(strata.types.RetryJobResponse, []), "contract-handler:by-automation-worker").
note $contract_retry_job :: doc("Contract retry-job. Its specification facts are the typed value $spec_contract_retry_job of 20-spec-sections.nl.").

def $contract_list_jobs :: arrow(adt(strata.types.ListJobsRequest, []), [], adt(strata.types.ListJobsResponse, [])).
$contract_list_jobs(Request1) := hole(adt(strata.types.ListJobsResponse, []), "contract-handler:by-automation-worker").
note $contract_list_jobs :: doc("Contract list-jobs. Its specification facts are the typed value $spec_contract_list_jobs of 20-spec-sections.nl.").

def $contract_define_schedule :: arrow(adt(strata.types.DefineScheduleRequest, []), [], adt(strata.types.DefineScheduleResponse, [])).
$contract_define_schedule(Request1) := hole(adt(strata.types.DefineScheduleResponse, []), "contract-handler:by-automation-worker").
note $contract_define_schedule :: doc("Contract define-schedule. Its specification facts are the typed value $spec_contract_define_schedule of 20-spec-sections.nl.").

def $contract_fire_trigger :: arrow(adt(strata.types.FireTriggerRequest, []), [], adt(strata.types.FireTriggerResponse, [])).
$contract_fire_trigger(Request1) := hole(adt(strata.types.FireTriggerResponse, []), "contract-handler:by-automation-worker").
note $contract_fire_trigger :: doc("Contract fire-trigger. Its specification facts are the typed value $spec_contract_fire_trigger of 20-spec-sections.nl.").

def $contract_activate_workflow :: arrow(adt(strata.types.ActivateWorkflowRequest, []), [], adt(strata.types.ActivateWorkflowResponse, [])).
$contract_activate_workflow(Request1) := hole(adt(strata.types.ActivateWorkflowResponse, []), "contract-handler:by-runtime").
note $contract_activate_workflow :: doc("Contract activate-workflow. Its specification facts are the typed value $spec_contract_activate_workflow of 20-spec-sections.nl.").

def $contract_start_workflow_run :: arrow(adt(strata.types.StartWorkflowRunRequest, []), [], adt(strata.types.StartWorkflowRunResponse, [])).
$contract_start_workflow_run(Request1) := hole(adt(strata.types.StartWorkflowRunResponse, []), "contract-handler:by-runtime").
note $contract_start_workflow_run :: doc("Contract start-workflow-run. Its specification facts are the typed value $spec_contract_start_workflow_run of 20-spec-sections.nl.").

def $contract_advance_workflow_run :: arrow(adt(strata.types.AdvanceWorkflowRunRequest, []), [], adt(strata.types.AdvanceWorkflowRunResponse, [])).
$contract_advance_workflow_run(Request1) := hole(adt(strata.types.AdvanceWorkflowRunResponse, []), "contract-handler:by-automation-worker").
note $contract_advance_workflow_run :: doc("Contract advance-workflow-run. Its specification facts are the typed value $spec_contract_advance_workflow_run of 20-spec-sections.nl.").

def $contract_approve_workflow_step :: arrow(adt(strata.types.ApproveWorkflowStepRequest, []), [], adt(strata.types.ApproveWorkflowStepResponse, [])).
$contract_approve_workflow_step(Request1) := hole(adt(strata.types.ApproveWorkflowStepResponse, []), "contract-handler:by-runtime").
note $contract_approve_workflow_step :: doc("Contract approve-workflow-step. Its specification facts are the typed value $spec_contract_approve_workflow_step of 20-spec-sections.nl.").

def $contract_deliver_view :: arrow(adt(strata.types.DeliverViewRequest, []), [], adt(strata.types.DeliverViewResponse, [])).
$contract_deliver_view(Request1) := hole(adt(strata.types.DeliverViewResponse, []), "contract-handler:facade").
note $contract_deliver_view :: doc("Contract deliver-view. Its specification facts are the typed value $spec_contract_deliver_view of 20-spec-sections.nl.").

def $contract_run_named_query :: arrow(adt(strata.types.RunNamedQueryRequest, []), [], adt(strata.types.RunNamedQueryResponse, [])).
$contract_run_named_query(Request1) := hole(adt(strata.types.RunNamedQueryResponse, []), "contract-handler:by-gateway").
note $contract_run_named_query :: doc("Contract run-named-query. Its specification facts are the typed value $spec_contract_run_named_query of 20-spec-sections.nl.").

def $contract_list_record_versions :: arrow(adt(strata.types.ListRecordVersionsRequest, []), [], adt(strata.types.ListRecordVersionsResponse, [])).
$contract_list_record_versions(Request1) := hole(adt(strata.types.ListRecordVersionsResponse, []), "contract-handler:by-gateway").
note $contract_list_record_versions :: doc("Contract list-record-versions. Its specification facts are the typed value $spec_contract_list_record_versions of 20-spec-sections.nl.").

def $contract_restore_record_version :: arrow(adt(strata.types.RestoreRecordVersionRequest, []), [], adt(strata.types.RestoreRecordVersionResponse, [])).
$contract_restore_record_version(Request1) := hole(adt(strata.types.RestoreRecordVersionResponse, []), "contract-handler:by-gateway").
note $contract_restore_record_version :: doc("Contract restore-record-version. Its specification facts are the typed value $spec_contract_restore_record_version of 20-spec-sections.nl.").

def $contract_show_preview :: arrow(adt(strata.types.ShowPreviewRequest, []), [], adt(strata.types.ShowPreviewResponse, [])).
$contract_show_preview(Request1) := hole(adt(strata.types.ShowPreviewResponse, []), "contract-handler:by-gateway").
note $contract_show_preview :: doc("Contract show-preview. Its specification facts are the typed value $spec_contract_show_preview of 20-spec-sections.nl.").

def $contract_subscribe_events :: arrow(adt(strata.types.SubscribeEventsRequest, []), [], adt(strata.types.SubscribeEventsResponse, [])).
$contract_subscribe_events(Request1) := hole(adt(strata.types.SubscribeEventsResponse, []), "contract-handler:by-gateway").
note $contract_subscribe_events :: doc("Contract subscribe-events. Its specification facts are the typed value $spec_contract_subscribe_events of 20-spec-sections.nl.").

def $contract_serve_sitemap :: arrow(adt(strata.types.ServeSitemapRequest, []), [], adt(strata.types.ServeSitemapResponse, [])).
$contract_serve_sitemap(Request1) := hole(adt(strata.types.ServeSitemapResponse, []), "contract-handler:by-gateway").
note $contract_serve_sitemap :: doc("Contract serve-sitemap. Its specification facts are the typed value $spec_contract_serve_sitemap of 20-spec-sections.nl.").

def $contract_serve_feed :: arrow(adt(strata.types.ServeFeedRequest, []), [], adt(strata.types.ServeFeedResponse, [])).
$contract_serve_feed(Request1) := hole(adt(strata.types.ServeFeedResponse, []), "contract-handler:by-gateway").
note $contract_serve_feed :: doc("Contract serve-feed. Its specification facts are the typed value $spec_contract_serve_feed of 20-spec-sections.nl.").

def $contract_record_consent :: arrow(adt(strata.types.RecordConsentRequest, []), [], adt(strata.types.RecordConsentResponse, [])).
$contract_record_consent(Request1) := hole(adt(strata.types.RecordConsentResponse, []), "contract-handler:by-gateway").
note $contract_record_consent :: doc("Contract record-consent. Its specification facts are the typed value $spec_contract_record_consent of 20-spec-sections.nl.").

def $contract_describe_delivery :: arrow(adt(strata.types.DescribeDeliveryRequest, []), [], adt(strata.types.DescribeDeliveryResponse, [])).
$contract_describe_delivery(Request1) := hole(adt(strata.types.DescribeDeliveryResponse, []), "contract-handler:by-gateway").
note $contract_describe_delivery :: doc("Contract describe-delivery. Its specification facts are the typed value $spec_contract_describe_delivery of 20-spec-sections.nl.").

def $contract_purge_by_surrogate_key :: arrow(adt(strata.types.PurgeBySurrogateKeyRequest, []), [], adt(strata.types.PurgeBySurrogateKeyResponse, [])).
$contract_purge_by_surrogate_key(Request1) := hole(adt(strata.types.PurgeBySurrogateKeyResponse, []), "contract-handler:by-delivery-network-control").
note $contract_purge_by_surrogate_key :: doc("Contract purge-by-surrogate-key. Its specification facts are the typed value $spec_contract_purge_by_surrogate_key of 20-spec-sections.nl.").

def $contract_purge_host :: arrow(adt(strata.types.PurgeHostRequest, []), [], adt(strata.types.PurgeHostResponse, [])).
$contract_purge_host(Request1) := hole(adt(strata.types.PurgeHostResponse, []), "contract-handler:by-delivery-network-control").
note $contract_purge_host :: doc("Contract purge-host. Its specification facts are the typed value $spec_contract_purge_host of 20-spec-sections.nl.").

def $contract_register_edge_domain :: arrow(adt(strata.types.RegisterEdgeDomainRequest, []), [], adt(strata.types.RegisterEdgeDomainResponse, [])).
$contract_register_edge_domain(Request1) := hole(adt(strata.types.RegisterEdgeDomainResponse, []), "contract-handler:by-delivery-network-control").
note $contract_register_edge_domain :: doc("Contract register-edge-domain. Its specification facts are the typed value $spec_contract_register_edge_domain of 20-spec-sections.nl.").

def $contract_sign_media_address :: arrow(adt(strata.types.SignMediaAddressRequest, []), [], adt(strata.types.SignMediaAddressResponse, [])).
$contract_sign_media_address(Request1) := hole(adt(strata.types.SignMediaAddressResponse, []), "contract-handler:by-gateway").
note $contract_sign_media_address :: doc("Contract sign-media-address. Its specification facts are the typed value $spec_contract_sign_media_address of 20-spec-sections.nl.").

def $contract_set_storability_directives :: arrow(adt(strata.types.SetStorabilityDirectivesRequest, []), [], adt(strata.types.SetStorabilityDirectivesResponse, [])).
$contract_set_storability_directives(Request1) := hole(adt(strata.types.SetStorabilityDirectivesResponse, []), "contract-handler:by-gateway").
note $contract_set_storability_directives :: doc("Contract set-storability-directives. Its specification facts are the typed value $spec_contract_set_storability_directives of 20-spec-sections.nl.").

def $contract_list_operations :: arrow(adt(strata.types.ListOperationsRequest, []), [], adt(strata.types.ListOperationsResponse, [])).
$contract_list_operations(Request1) := hole(adt(strata.types.ListOperationsResponse, []), "contract-handler:by-agent-gateway").
note $contract_list_operations :: doc("Contract list-operations. Its specification facts are the typed value $spec_contract_list_operations of 20-spec-sections.nl.").

def $contract_describe_operation :: arrow(adt(strata.types.DescribeOperationRequest, []), [], adt(strata.types.DescribeOperationResponse, [])).
$contract_describe_operation(Request1) := hole(adt(strata.types.DescribeOperationResponse, []), "contract-handler:by-agent-gateway").
note $contract_describe_operation :: doc("Contract describe-operation. Its specification facts are the typed value $spec_contract_describe_operation of 20-spec-sections.nl.").

def $contract_invoke_operation :: arrow(adt(strata.types.InvokeOperationRequest, []), [], adt(strata.types.InvokeOperationResponse, [])).
$contract_invoke_operation(Request1) := hole(adt(strata.types.InvokeOperationResponse, []), "contract-handler:by-agent-gateway").
note $contract_invoke_operation :: doc("Contract invoke-operation. Its specification facts are the typed value $spec_contract_invoke_operation of 20-spec-sections.nl.").

def $contract_get_operation_handle :: arrow(adt(strata.types.GetOperationHandleRequest, []), [], adt(strata.types.GetOperationHandleResponse, [])).
$contract_get_operation_handle(Request1) := hole(adt(strata.types.GetOperationHandleResponse, []), "contract-handler:by-agent-gateway").
note $contract_get_operation_handle :: doc("Contract get-operation-handle. Its specification facts are the typed value $spec_contract_get_operation_handle of 20-spec-sections.nl.").

def $contract_propose_change :: arrow(adt(strata.types.ProposeChangeRequest, []), [], adt(strata.types.ProposeChangeResponse, [])).
$contract_propose_change(Request1) := hole(adt(strata.types.ProposeChangeResponse, []), "contract-handler:by-agent-gateway").
note $contract_propose_change :: doc("Contract propose-change. Its specification facts are the typed value $spec_contract_propose_change of 20-spec-sections.nl.").

def $contract_approve_proposal :: arrow(adt(strata.types.ApproveProposalRequest, []), [], adt(strata.types.ApproveProposalResponse, [])).
$contract_approve_proposal(Request1) := hole(adt(strata.types.ApproveProposalResponse, []), "contract-handler:by-agent-gateway").
note $contract_approve_proposal :: doc("Contract approve-proposal. Its specification facts are the typed value $spec_contract_approve_proposal of 20-spec-sections.nl.").

def $contract_subscribe_agent_events :: arrow(adt(strata.types.SubscribeAgentEventsRequest, []), [], adt(strata.types.SubscribeAgentEventsResponse, [])).
$contract_subscribe_agent_events(Request1) := hole(adt(strata.types.SubscribeAgentEventsResponse, []), "contract-handler:by-agent-gateway").
note $contract_subscribe_agent_events :: doc("Contract subscribe-agent-events. Its specification facts are the typed value $spec_contract_subscribe_agent_events of 20-spec-sections.nl.").

def $contract_get_platform_description :: arrow(adt(strata.types.GetPlatformDescriptionRequest, []), [], adt(strata.types.GetPlatformDescriptionResponse, [])).
$contract_get_platform_description(Request1) := hole(adt(strata.types.GetPlatformDescriptionResponse, []), "contract-handler:by-agent-gateway").
note $contract_get_platform_description :: doc("Contract get-platform-description. Its specification facts are the typed value $spec_contract_get_platform_description of 20-spec-sections.nl.").

def $contract_list_records :: arrow(adt(strata.types.ListRecordsRequest, []), [], adt(strata.types.ListRecordsResponse, [])).
$contract_list_records(Request1) := hole(adt(strata.types.ListRecordsResponse, []), "contract-handler:by-agent-gateway").
note $contract_list_records :: doc("Contract list-records. Its specification facts are the typed value $spec_contract_list_records of 20-spec-sections.nl.").

def $contract_set_agent_state :: arrow(adt(strata.types.SetAgentStateRequest, []), [], adt(strata.types.SetAgentStateResponse, [])).
$contract_set_agent_state(Request1) := hole(adt(strata.types.SetAgentStateResponse, []), "contract-handler:by-agent-gateway").
note $contract_set_agent_state :: doc("Contract set-agent-state. Its specification facts are the typed value $spec_contract_set_agent_state of 20-spec-sections.nl.").

def $contract_undo_change :: arrow(adt(strata.types.UndoChangeRequest, []), [], adt(strata.types.UndoChangeResponse, [])).
$contract_undo_change(Request1) := hole(adt(strata.types.UndoChangeResponse, []), "contract-handler:by-agent-gateway").
note $contract_undo_change :: doc("Contract undo-change. Its specification facts are the typed value $spec_contract_undo_change of 20-spec-sections.nl.").

def $contract_list_agents :: arrow(adt(strata.types.ListAgentsRequest, []), [], adt(strata.types.ListAgentsResponse, [])).
$contract_list_agents(Request1) := hole(adt(strata.types.ListAgentsResponse, []), "contract-handler:by-agent-gateway").
note $contract_list_agents :: doc("Contract list-agents. Its specification facts are the typed value $spec_contract_list_agents of 20-spec-sections.nl.").

def $contract_report_agent_spend :: arrow(adt(strata.types.ReportAgentSpendRequest, []), [], adt(strata.types.ReportAgentSpendResponse, [])).
$contract_report_agent_spend(Request1) := hole(adt(strata.types.ReportAgentSpendResponse, []), "contract-handler:by-agent-gateway").
note $contract_report_agent_spend :: doc("Contract report-agent-spend. Its specification facts are the typed value $spec_contract_report_agent_spend of 20-spec-sections.nl.").

def $contract_get_requirement_status :: arrow(adt(strata.types.GetRequirementStatusRequest, []), [], adt(strata.types.GetRequirementStatusResponse, [])).
$contract_get_requirement_status(Request1) := hole(adt(strata.types.GetRequirementStatusResponse, []), "contract-handler:by-agent-gateway").
note $contract_get_requirement_status :: doc("Contract get-requirement-status. Its specification facts are the typed value $spec_contract_get_requirement_status of 20-spec-sections.nl.").

def $contract_set_feature_flag :: arrow(adt(strata.types.SetFeatureFlagRequest, []), [], adt(strata.types.SetFeatureFlagResponse, [])).
$contract_set_feature_flag(Request1) := hole(adt(strata.types.SetFeatureFlagResponse, []), "contract-handler:by-agent-gateway").
note $contract_set_feature_flag :: doc("Contract set-feature-flag. Its specification facts are the typed value $spec_contract_set_feature_flag of 20-spec-sections.nl.").

def $contract_run_diagnostic :: arrow(adt(strata.types.RunDiagnosticRequest, []), [], adt(strata.types.RunDiagnosticResponse, [])).
$contract_run_diagnostic(Request1) := hole(adt(strata.types.RunDiagnosticResponse, []), "contract-handler:by-agent-gateway").
note $contract_run_diagnostic :: doc("Contract run-diagnostic. Its specification facts are the typed value $spec_contract_run_diagnostic of 20-spec-sections.nl.").

def $contract_list_releases :: arrow(adt(strata.types.ListReleasesRequest, []), [], adt(strata.types.ListReleasesResponse, [])).
$contract_list_releases(Request1) := hole(adt(strata.types.ListReleasesResponse, []), "contract-handler:by-agent-gateway").
note $contract_list_releases :: doc("Contract list-releases. Its specification facts are the typed value $spec_contract_list_releases of 20-spec-sections.nl.").

def $contract_append_audit_entry :: arrow(adt(strata.types.AppendAuditEntryRequest, []), [], adt(strata.types.AppendAuditEntryResponse, [])).
$contract_append_audit_entry(Request1) := hole(adt(strata.types.AppendAuditEntryResponse, []), "contract-handler:by-audit-log").
note $contract_append_audit_entry :: doc("Contract append-audit-entry. Its specification facts are the typed value $spec_contract_append_audit_entry of 20-spec-sections.nl.").

def $contract_query_audit_log :: arrow(adt(strata.types.QueryAuditLogRequest, []), [], adt(strata.types.QueryAuditLogResponse, [])).
$contract_query_audit_log(Request1) := hole(adt(strata.types.QueryAuditLogResponse, []), "contract-handler:by-audit-log").
note $contract_query_audit_log :: doc("Contract query-audit-log. Its specification facts are the typed value $spec_contract_query_audit_log of 20-spec-sections.nl.").

def $contract_export_audit_log :: arrow(adt(strata.types.ExportAuditLogRequest, []), [], adt(strata.types.ExportAuditLogResponse, [])).
$contract_export_audit_log(Request1) := hole(adt(strata.types.ExportAuditLogResponse, []), "contract-handler:by-audit-log").
note $contract_export_audit_log :: doc("Contract export-audit-log. Its specification facts are the typed value $spec_contract_export_audit_log of 20-spec-sections.nl.").

def $contract_verify_audit_chain :: arrow(adt(strata.types.VerifyAuditChainRequest, []), [], adt(strata.types.VerifyAuditChainResponse, [])).
$contract_verify_audit_chain(Request1) := hole(adt(strata.types.VerifyAuditChainResponse, []), "contract-handler:by-audit-log").
note $contract_verify_audit_chain :: doc("Contract verify-audit-chain. Its specification facts are the typed value $spec_contract_verify_audit_chain of 20-spec-sections.nl.").

def $contract_export_telemetry :: arrow(adt(strata.types.ExportTelemetryRequest, []), [], adt(strata.types.ExportTelemetryResponse, [])).
$contract_export_telemetry(Request1) := hole(adt(strata.types.ExportTelemetryResponse, []), "contract-handler:by-telemetry-pipeline").
note $contract_export_telemetry :: doc("Contract export-telemetry. Its specification facts are the typed value $spec_contract_export_telemetry of 20-spec-sections.nl.").

def $contract_query_telemetry :: arrow(adt(strata.types.QueryTelemetryRequest, []), [], adt(strata.types.QueryTelemetryResponse, [])).
$contract_query_telemetry(Request1) := hole(adt(strata.types.QueryTelemetryResponse, []), "contract-handler:by-telemetry-pipeline").
note $contract_query_telemetry :: doc("Contract query-telemetry. Its specification facts are the typed value $spec_contract_query_telemetry of 20-spec-sections.nl.").

def $contract_raise_alert :: arrow(adt(strata.types.RaiseAlertRequest, []), [], adt(strata.types.RaiseAlertResponse, [])).
$contract_raise_alert(Request1) := hole(adt(strata.types.RaiseAlertResponse, []), "contract-handler:by-telemetry-pipeline").
note $contract_raise_alert :: doc("Contract raise-alert. Its specification facts are the typed value $spec_contract_raise_alert of 20-spec-sections.nl.").

def $contract_get_access_report :: arrow(adt(strata.types.GetAccessReportRequest, []), [], adt(strata.types.GetAccessReportResponse, [])).
$contract_get_access_report(Request1) := hole(adt(strata.types.GetAccessReportResponse, []), "contract-handler:by-audit-log").
note $contract_get_access_report :: doc("Contract get-access-report. Its specification facts are the typed value $spec_contract_get_access_report of 20-spec-sections.nl.").

def $contract_get_run_trace :: arrow(adt(strata.types.GetRunTraceRequest, []), [], adt(strata.types.GetRunTraceResponse, [])).
$contract_get_run_trace(Request1) := hole(adt(strata.types.GetRunTraceResponse, []), "contract-handler:by-audit-log").
note $contract_get_run_trace :: doc("Contract get-run-trace. Its specification facts are the typed value $spec_contract_get_run_trace of 20-spec-sections.nl.").

def $contract_report_fleet :: arrow(adt(strata.types.ReportFleetRequest, []), [], adt(strata.types.ReportFleetResponse, [])).
$contract_report_fleet(Request1) := hole(adt(strata.types.ReportFleetResponse, []), "contract-handler:by-fleet-reporting").
note $contract_report_fleet :: doc("Contract report-fleet. Its specification facts are the typed value $spec_contract_report_fleet of 20-spec-sections.nl.").

def $contract_notify_breach :: arrow(adt(strata.types.NotifyBreachRequest, []), [], adt(strata.types.NotifyBreachResponse, [])).
$contract_notify_breach(Request1) := hole(adt(strata.types.NotifyBreachResponse, []), "contract-handler:by-audit-log").
note $contract_notify_breach :: doc("Contract notify-breach. Its specification facts are the typed value $spec_contract_notify_breach of 20-spec-sections.nl.").

def $contract_show_sign_in_page :: arrow(adt(strata.types.ShowSignInPageRequest, []), [], adt(strata.types.ShowSignInPageResponse, [])).
$contract_show_sign_in_page(Request1) := hole(adt(strata.types.ShowSignInPageResponse, []), "contract-handler:by-web-application").
note $contract_show_sign_in_page :: doc("Contract show-sign-in-page. Its specification facts are the typed value $spec_contract_show_sign_in_page of 20-spec-sections.nl.").

def $contract_show_authoring_view :: arrow(adt(strata.types.ShowAuthoringViewRequest, []), [], adt(strata.types.ShowAuthoringViewResponse, [])).
$contract_show_authoring_view(Request1) := hole(adt(strata.types.ShowAuthoringViewResponse, []), "contract-handler:by-web-application").
note $contract_show_authoring_view :: doc("Contract show-authoring-view. Its specification facts are the typed value $spec_contract_show_authoring_view of 20-spec-sections.nl.").

def $contract_save_draft :: arrow(adt(strata.types.SaveDraftRequest, []), [], adt(strata.types.SaveDraftResponse, [])).
$contract_save_draft(Request1) := hole(adt(strata.types.SaveDraftResponse, []), "contract-handler:by-web-application").
note $contract_save_draft :: doc("Contract save-draft. Its specification facts are the typed value $spec_contract_save_draft of 20-spec-sections.nl.").

def $contract_show_review_diff :: arrow(adt(strata.types.ShowReviewDiffRequest, []), [], adt(strata.types.ShowReviewDiffResponse, [])).
$contract_show_review_diff(Request1) := hole(adt(strata.types.ShowReviewDiffResponse, []), "contract-handler:by-web-application").
note $contract_show_review_diff :: doc("Contract show-review-diff. Its specification facts are the typed value $spec_contract_show_review_diff of 20-spec-sections.nl.").

def $contract_preview_tokens :: arrow(adt(strata.types.PreviewTokensRequest, []), [], adt(strata.types.PreviewTokensResponse, [])).
$contract_preview_tokens(Request1) := hole(adt(strata.types.PreviewTokensResponse, []), "contract-handler:by-web-application").
note $contract_preview_tokens :: doc("Contract preview-tokens. Its specification facts are the typed value $spec_contract_preview_tokens of 20-spec-sections.nl.").

def $contract_put_file :: arrow(adt(strata.types.PutFileRequest, []), [], adt(strata.types.PutFileResponse, [])).
$contract_put_file(Request1) := hole(adt(strata.types.PutFileResponse, []), "contract-handler:by-file-store").
note $contract_put_file :: doc("Contract put-file. Its specification facts are the typed value $spec_contract_put_file of 20-spec-sections.nl.").

def $contract_get_file :: arrow(adt(strata.types.GetFileRequest, []), [], adt(strata.types.GetFileResponse, [])).
$contract_get_file(Request1) := hole(adt(strata.types.GetFileResponse, []), "contract-handler:by-file-store").
note $contract_get_file :: doc("Contract get-file. Its specification facts are the typed value $spec_contract_get_file of 20-spec-sections.nl.").

def $contract_delete_file :: arrow(adt(strata.types.DeleteFileRequest, []), [], adt(strata.types.DeleteFileResponse, [])).
$contract_delete_file(Request1) := hole(adt(strata.types.DeleteFileResponse, []), "contract-handler:by-file-store").
note $contract_delete_file :: doc("Contract delete-file. Its specification facts are the typed value $spec_contract_delete_file of 20-spec-sections.nl.").

def $contract_sign_file_address :: arrow(adt(strata.types.SignFileAddressRequest, []), [], adt(strata.types.SignFileAddressResponse, [])).
$contract_sign_file_address(Request1) := hole(adt(strata.types.SignFileAddressResponse, []), "contract-handler:by-file-store").
note $contract_sign_file_address :: doc("Contract sign-file-address. Its specification facts are the typed value $spec_contract_sign_file_address of 20-spec-sections.nl.").

def $contract_put_copy :: arrow(adt(strata.types.PutCopyRequest, []), [], adt(strata.types.PutCopyResponse, [])).
$contract_put_copy(Request1) := hole(adt(strata.types.PutCopyResponse, []), "contract-handler:by-copy-store").
note $contract_put_copy :: doc("Contract put-copy. Its specification facts are the typed value $spec_contract_put_copy of 20-spec-sections.nl.").

def $contract_get_copy :: arrow(adt(strata.types.GetCopyRequest, []), [], adt(strata.types.GetCopyResponse, [])).
$contract_get_copy(Request1) := hole(adt(strata.types.GetCopyResponse, []), "contract-handler:by-copy-store").
note $contract_get_copy :: doc("Contract get-copy. Its specification facts are the typed value $spec_contract_get_copy of 20-spec-sections.nl.").

def $contract_remove_copies_by_tag :: arrow(adt(strata.types.RemoveCopiesByTagRequest, []), [], adt(strata.types.RemoveCopiesByTagResponse, [])).
$contract_remove_copies_by_tag(Request1) := hole(adt(strata.types.RemoveCopiesByTagResponse, []), "contract-handler:by-copy-store").
note $contract_remove_copies_by_tag :: doc("Contract remove-copies-by-tag. Its specification facts are the typed value $spec_contract_remove_copies_by_tag of 20-spec-sections.nl.").

def $contract_publish_notice :: arrow(adt(strata.types.PublishNoticeRequest, []), [], adt(strata.types.PublishNoticeResponse, [])).
$contract_publish_notice(Request1) := hole(adt(strata.types.PublishNoticeResponse, []), "contract-handler:by-notice-queue").
note $contract_publish_notice :: doc("Contract publish-notice. Its specification facts are the typed value $spec_contract_publish_notice of 20-spec-sections.nl.").

def $contract_receive_notices :: arrow(adt(strata.types.ReceiveNoticesRequest, []), [], adt(strata.types.ReceiveNoticesResponse, [])).
$contract_receive_notices(Request1) := hole(adt(strata.types.ReceiveNoticesResponse, []), "contract-handler:by-notice-queue").
note $contract_receive_notices :: doc("Contract receive-notices. Its specification facts are the typed value $spec_contract_receive_notices of 20-spec-sections.nl.").

def $contract_acknowledge_notice :: arrow(adt(strata.types.AcknowledgeNoticeRequest, []), [], adt(strata.types.AcknowledgeNoticeResponse, [])).
$contract_acknowledge_notice(Request1) := hole(adt(strata.types.AcknowledgeNoticeResponse, []), "contract-handler:by-notice-queue").
note $contract_acknowledge_notice :: doc("Contract acknowledge-notice. Its specification facts are the typed value $spec_contract_acknowledge_notice of 20-spec-sections.nl.").

def $contract_create_data_key :: arrow(adt(strata.types.CreateDataKeyRequest, []), [], adt(strata.types.CreateDataKeyResponse, [])).
$contract_create_data_key(Request1) := hole(adt(strata.types.CreateDataKeyResponse, []), "contract-handler:by-key-service").
note $contract_create_data_key :: doc("Contract create-data-key. Its specification facts are the typed value $spec_contract_create_data_key of 20-spec-sections.nl.").

def $contract_wrap_key :: arrow(adt(strata.types.WrapKeyRequest, []), [], adt(strata.types.WrapKeyResponse, [])).
$contract_wrap_key(Request1) := hole(adt(strata.types.WrapKeyResponse, []), "contract-handler:by-key-service").
note $contract_wrap_key :: doc("Contract wrap-key. Its specification facts are the typed value $spec_contract_wrap_key of 20-spec-sections.nl.").

def $contract_unwrap_key :: arrow(adt(strata.types.UnwrapKeyRequest, []), [], adt(strata.types.UnwrapKeyResponse, [])).
$contract_unwrap_key(Request1) := hole(adt(strata.types.UnwrapKeyResponse, []), "contract-handler:by-key-service").
note $contract_unwrap_key :: doc("Contract unwrap-key. Its specification facts are the typed value $spec_contract_unwrap_key of 20-spec-sections.nl.").

def $contract_rotate_data_key :: arrow(adt(strata.types.RotateDataKeyRequest, []), [], adt(strata.types.RotateDataKeyResponse, [])).
$contract_rotate_data_key(Request1) := hole(adt(strata.types.RotateDataKeyResponse, []), "contract-handler:by-key-service").
note $contract_rotate_data_key :: doc("Contract rotate-data-key. Its specification facts are the typed value $spec_contract_rotate_data_key of 20-spec-sections.nl.").

def $contract_destroy_key :: arrow(adt(strata.types.DestroyKeyRequest, []), [], adt(strata.types.DestroyKeyResponse, [])).
$contract_destroy_key(Request1) := hole(adt(strata.types.DestroyKeyResponse, []), "contract-handler:by-key-service").
note $contract_destroy_key :: doc("Contract destroy-key. Its specification facts are the typed value $spec_contract_destroy_key of 20-spec-sections.nl.").

def $contract_submit_message :: arrow(adt(strata.types.SubmitMessageRequest, []), [], adt(strata.types.SubmitMessageResponse, [])).
$contract_submit_message(Request1) := hole(adt(strata.types.SubmitMessageResponse, []), "contract-handler:by-runtime").
note $contract_submit_message :: doc("Contract submit-message. Its specification facts are the typed value $spec_contract_submit_message of 20-spec-sections.nl.").

def $contract_receive_delivery_report :: arrow(adt(strata.types.ReceiveDeliveryReportRequest, []), [], adt(strata.types.ReceiveDeliveryReportResponse, [])).
$contract_receive_delivery_report(Request1) := hole(adt(strata.types.ReceiveDeliveryReportResponse, []), "contract-handler:by-mail-dispatcher").
note $contract_receive_delivery_report :: doc("Contract receive-delivery-report. Its specification facts are the typed value $spec_contract_receive_delivery_report of 20-spec-sections.nl.").

def $contract_start_local_stack :: arrow(adt(strata.types.StartLocalStackRequest, []), [], adt(strata.types.StartLocalStackResponse, [])).
$contract_start_local_stack(Request1) := hole(adt(strata.types.StartLocalStackResponse, []), "contract-handler:by-release-pipeline").
note $contract_start_local_stack :: doc("Contract start-local-stack. Its specification facts are the typed value $spec_contract_start_local_stack of 20-spec-sections.nl.").

def $contract_build_component_image :: arrow(adt(strata.types.BuildComponentImageRequest, []), [], adt(strata.types.BuildComponentImageResponse, [])).
$contract_build_component_image(Request1) := hole(adt(strata.types.BuildComponentImageResponse, []), "contract-handler:by-release-pipeline").
note $contract_build_component_image :: doc("Contract build-component-image. Its specification facts are the typed value $spec_contract_build_component_image of 20-spec-sections.nl.").

def $contract_apply_deployment_descriptor :: arrow(adt(strata.types.ApplyDeploymentDescriptorRequest, []), [], adt(strata.types.ApplyDeploymentDescriptorResponse, [])).
$contract_apply_deployment_descriptor(Request1) := hole(adt(strata.types.ApplyDeploymentDescriptorResponse, []), "contract-handler:by-release-controller").
note $contract_apply_deployment_descriptor :: doc("Contract apply-deployment-descriptor. Its specification facts are the typed value $spec_contract_apply_deployment_descriptor of 20-spec-sections.nl.").

def $contract_declare_change_freeze :: arrow(adt(strata.types.DeclareChangeFreezeRequest, []), [], adt(strata.types.DeclareChangeFreezeResponse, [])).
$contract_declare_change_freeze(Request1) := hole(adt(strata.types.DeclareChangeFreezeResponse, []), "contract-handler:by-release-controller").
note $contract_declare_change_freeze :: doc("Contract declare-change-freeze. Its specification facts are the typed value $spec_contract_declare_change_freeze of 20-spec-sections.nl.").

def $contract_inject_fault :: arrow(adt(strata.types.InjectFaultRequest, []), [], adt(strata.types.InjectFaultResponse, [])).
$contract_inject_fault(Request1) := hole(adt(strata.types.InjectFaultResponse, []), "contract-handler:by-release-pipeline").
note $contract_inject_fault :: doc("Contract inject-fault. Its specification facts are the typed value $spec_contract_inject_fault of 20-spec-sections.nl.").

def $contract_run_scenario :: arrow(adt(strata.types.RunScenarioRequest, []), [], adt(strata.types.RunScenarioResponse, [])).
$contract_run_scenario(Request1) := hole(adt(strata.types.RunScenarioResponse, []), "contract-handler:by-simulator").
note $contract_run_scenario :: doc("Contract run-scenario. Its specification facts are the typed value $spec_contract_run_scenario of 20-spec-sections.nl.").

def $contract_project_change :: arrow(adt(strata.types.ProjectChangeRequest, []), [], adt(strata.types.ProjectChangeResponse, [])).
$contract_project_change(Request1) := hole(adt(strata.types.ProjectChangeResponse, []), "contract-handler:by-simulator").
note $contract_project_change :: doc("Contract project-change. Its specification facts are the typed value $spec_contract_project_change of 20-spec-sections.nl.").

def $contract_replay_journal :: arrow(adt(strata.types.ReplayJournalRequest, []), [], adt(strata.types.ReplayJournalResponse, [])).
$contract_replay_journal(Request1) := hole(adt(strata.types.ReplayJournalResponse, []), "contract-handler:by-simulator").
note $contract_replay_journal :: doc("Contract replay-journal. Its specification facts are the typed value $spec_contract_replay_journal of 20-spec-sections.nl.").

def $contract_fork_tenant :: arrow(adt(strata.types.ForkTenantRequest, []), [], adt(strata.types.ForkTenantResponse, [])).
$contract_fork_tenant(Request1) := hole(adt(strata.types.ForkTenantResponse, []), "contract-handler:by-runtime").
note $contract_fork_tenant :: doc("Contract fork-tenant. Its specification facts are the typed value $spec_contract_fork_tenant of 20-spec-sections.nl.").

def $contract_count_request :: arrow(adt(strata.types.CountRequestRequest, []), [], adt(strata.types.CountRequestResponse, [])).
$contract_count_request(Request1) := hole(adt(strata.types.CountRequestResponse, []), "contract-handler:by-limit-store").
note $contract_count_request :: doc("Contract count-request. Its specification facts are the typed value $spec_contract_count_request of 20-spec-sections.nl.").

def $contract_count_agent_operation :: arrow(adt(strata.types.CountAgentOperationRequest, []), [], adt(strata.types.CountAgentOperationResponse, [])).
$contract_count_agent_operation(Request1) := hole(adt(strata.types.CountAgentOperationResponse, []), "contract-handler:by-limit-store").
note $contract_count_agent_operation :: doc("Contract count-agent-operation. Its specification facts are the typed value $spec_contract_count_agent_operation of 20-spec-sections.nl.").

def $contract_write_backup :: arrow(adt(strata.types.WriteBackupRequest, []), [], adt(strata.types.WriteBackupResponse, [])).
$contract_write_backup(Request1) := hole(adt(strata.types.WriteBackupResponse, []), "contract-handler:by-backup-archive").
note $contract_write_backup :: doc("Contract write-backup. Its specification facts are the typed value $spec_contract_write_backup of 20-spec-sections.nl.").

def $contract_read_backup :: arrow(adt(strata.types.ReadBackupRequest, []), [], adt(strata.types.ReadBackupResponse, [])).
$contract_read_backup(Request1) := hole(adt(strata.types.ReadBackupResponse, []), "contract-handler:by-backup-archive").
note $contract_read_backup :: doc("Contract read-backup. Its specification facts are the typed value $spec_contract_read_backup of 20-spec-sections.nl.").

def $contract_remove_expired_backups :: arrow(adt(strata.types.RemoveExpiredBackupsRequest, []), [], adt(strata.types.RemoveExpiredBackupsResponse, [])).
$contract_remove_expired_backups(Request1) := hole(adt(strata.types.RemoveExpiredBackupsResponse, []), "contract-handler:by-backup-archive").
note $contract_remove_expired_backups :: doc("Contract remove-expired-backups. Its specification facts are the typed value $spec_contract_remove_expired_backups of 20-spec-sections.nl.").

def $contract_receive_inbound_webhook :: arrow(adt(strata.types.ReceiveInboundWebhookRequest, []), [], adt(strata.types.ReceiveInboundWebhookResponse, [])).
$contract_receive_inbound_webhook(Request1) := hole(adt(strata.types.ReceiveInboundWebhookResponse, []), "contract-handler:by-runtime").
note $contract_receive_inbound_webhook :: doc("Contract receive-inbound-webhook. Its specification facts are the typed value $spec_contract_receive_inbound_webhook of 20-spec-sections.nl.").

def $contract_list_webhook_deliveries :: arrow(adt(strata.types.ListWebhookDeliveriesRequest, []), [], adt(strata.types.ListWebhookDeliveriesResponse, [])).
$contract_list_webhook_deliveries(Request1) := hole(adt(strata.types.ListWebhookDeliveriesResponse, []), "contract-handler:by-runtime").
note $contract_list_webhook_deliveries :: doc("Contract list-webhook-deliveries. Its specification facts are the typed value $spec_contract_list_webhook_deliveries of 20-spec-sections.nl.").

def $contract_index_record :: arrow(adt(strata.types.IndexRecordRequest, []), [], adt(strata.types.IndexRecordResponse, [])).
$contract_index_record(Request1) := hole(adt(strata.types.IndexRecordResponse, []), "contract-handler:by-search-index").
note $contract_index_record :: doc("Contract index-record. Its specification facts are the typed value $spec_contract_index_record of 20-spec-sections.nl.").

def $contract_search :: arrow(adt(strata.types.SearchRequest, []), [], adt(strata.types.SearchResponse, [])).
$contract_search(Request1) := hole(adt(strata.types.SearchResponse, []), "contract-handler:by-search-index").
note $contract_search :: doc("Contract search. Its specification facts are the typed value $spec_contract_search of 20-spec-sections.nl.").

def $contract_issue_submission_token :: arrow(adt(strata.types.IssueSubmissionTokenRequest, []), [], adt(strata.types.IssueSubmissionTokenResponse, [])).
$contract_issue_submission_token(Request1) := hole(adt(strata.types.IssueSubmissionTokenResponse, []), "contract-handler:by-runtime").
note $contract_issue_submission_token :: doc("Contract issue-submission-token. Its specification facts are the typed value $spec_contract_issue_submission_token of 20-spec-sections.nl.").

def $contract_submit_form :: arrow(adt(strata.types.SubmitFormRequest, []), [], adt(strata.types.SubmitFormResponse, [])).
$contract_submit_form(Request1) := hole(adt(strata.types.SubmitFormResponse, []), "contract-handler:by-runtime").
note $contract_submit_form :: doc("Contract submit-form. Its specification facts are the typed value $spec_contract_submit_form of 20-spec-sections.nl.").

def $contract_import_records :: arrow(adt(strata.types.ImportRecordsRequest, []), [], adt(strata.types.ImportRecordsResponse, [])).
$contract_import_records(Request1) := hole(adt(strata.types.ImportRecordsResponse, []), "contract-handler:by-migration-job").
note $contract_import_records :: doc("Contract import-records. Its specification facts are the typed value $spec_contract_import_records of 20-spec-sections.nl.").

def $contract_export_form_submissions :: arrow(adt(strata.types.ExportFormSubmissionsRequest, []), [], adt(strata.types.ExportFormSubmissionsResponse, [])).
$contract_export_form_submissions(Request1) := hole(adt(strata.types.ExportFormSubmissionsResponse, []), "contract-handler:by-runtime").
note $contract_export_form_submissions :: doc("Contract export-form-submissions. Its specification facts are the typed value $spec_contract_export_form_submissions of 20-spec-sections.nl.").

def $contract_build_archive_manifest :: arrow(adt(strata.types.BuildArchiveManifestRequest, []), [], adt(strata.types.BuildArchiveManifestResponse, [])).
$contract_build_archive_manifest(Request1) := hole(adt(strata.types.BuildArchiveManifestResponse, []), "contract-handler:by-control-plane").
note $contract_build_archive_manifest :: doc("Contract build-archive-manifest. Its specification facts are the typed value $spec_contract_build_archive_manifest of 20-spec-sections.nl.").

def $contract_subscribe_notifications :: arrow(adt(strata.types.SubscribeNotificationsRequest, []), [], adt(strata.types.SubscribeNotificationsResponse, [])).
$contract_subscribe_notifications(Request1) := hole(adt(strata.types.SubscribeNotificationsResponse, []), "contract-handler:by-notification-service").
note $contract_subscribe_notifications :: doc("Contract subscribe-notifications. Its specification facts are the typed value $spec_contract_subscribe_notifications of 20-spec-sections.nl.").

def $contract_list_inbox :: arrow(adt(strata.types.ListInboxRequest, []), [], adt(strata.types.ListInboxResponse, [])).
$contract_list_inbox(Request1) := hole(adt(strata.types.ListInboxResponse, []), "contract-handler:by-notification-service").
note $contract_list_inbox :: doc("Contract list-inbox. Its specification facts are the typed value $spec_contract_list_inbox of 20-spec-sections.nl.").

def $contract_send_notice :: arrow(adt(strata.types.SendNoticeRequest, []), [], adt(strata.types.SendNoticeResponse, [])).
$contract_send_notice(Request1) := hole(adt(strata.types.SendNoticeResponse, []), "contract-handler:by-notification-service").
note $contract_send_notice :: doc("Contract send-notice. Its specification facts are the typed value $spec_contract_send_notice of 20-spec-sections.nl.").

def $contract_count_usage :: arrow(adt(strata.types.CountUsageRequest, []), [], adt(strata.types.CountUsageResponse, [])).
$contract_count_usage(Request1) := hole(adt(strata.types.CountUsageResponse, []), "contract-handler:by-control-plane").
note $contract_count_usage :: doc("Contract count-usage. Its specification facts are the typed value $spec_contract_count_usage of 20-spec-sections.nl.").

def $contract_export_usage :: arrow(adt(strata.types.ExportUsageRequest, []), [], adt(strata.types.ExportUsageResponse, [])).
$contract_export_usage(Request1) := hole(adt(strata.types.ExportUsageResponse, []), "contract-handler:by-control-plane").
note $contract_export_usage :: doc("Contract export-usage. Its specification facts are the typed value $spec_contract_export_usage of 20-spec-sections.nl.").

def $contract_show_status :: arrow(adt(strata.types.ShowStatusRequest, []), [], adt(strata.types.ShowStatusResponse, [])).
$contract_show_status(Request1) := hole(adt(strata.types.ShowStatusResponse, []), "contract-handler:by-web-application").
note $contract_show_status :: doc("Contract show-status. Its specification facts are the typed value $spec_contract_show_status of 20-spec-sections.nl.").

def $contract_show_changelog :: arrow(adt(strata.types.ShowChangelogRequest, []), [], adt(strata.types.ShowChangelogResponse, [])).
$contract_show_changelog(Request1) := hole(adt(strata.types.ShowChangelogResponse, []), "contract-handler:by-web-application").
note $contract_show_changelog :: doc("Contract show-changelog. Its specification facts are the typed value $spec_contract_show_changelog of 20-spec-sections.nl.").

def $contract_show_service_objectives :: arrow(adt(strata.types.ShowServiceObjectivesRequest, []), [], adt(strata.types.ShowServiceObjectivesResponse, [])).
$contract_show_service_objectives(Request1) := hole(adt(strata.types.ShowServiceObjectivesResponse, []), "contract-handler:by-web-application").
note $contract_show_service_objectives :: doc("Contract show-service-objectives. Its specification facts are the typed value $spec_contract_show_service_objectives of 20-spec-sections.nl.").

def $contract_post_turn :: arrow(adt(strata.types.PostTurnRequest, []), [], adt(strata.types.PostTurnResponse, [])).
$contract_post_turn(Request1) := hole(adt(strata.types.PostTurnResponse, []), "contract-handler:by-conversation-service").
note $contract_post_turn :: doc("Contract post-turn. Its specification facts are the typed value $spec_contract_post_turn of 20-spec-sections.nl.").

def $contract_stream_reply :: arrow(adt(strata.types.StreamReplyRequest, []), [], adt(strata.types.StreamReplyResponse, [])).
$contract_stream_reply(Request1) := hole(adt(strata.types.StreamReplyResponse, []), "contract-handler:by-conversation-service").
note $contract_stream_reply :: doc("Contract stream-reply. Its specification facts are the typed value $spec_contract_stream_reply of 20-spec-sections.nl.").

def $contract_cancel_turn :: arrow(adt(strata.types.CancelTurnRequest, []), [], adt(strata.types.CancelTurnResponse, [])).
$contract_cancel_turn(Request1) := hole(adt(strata.types.CancelTurnResponse, []), "contract-handler:by-conversation-service").
note $contract_cancel_turn :: doc("Contract cancel-turn. Its specification facts are the typed value $spec_contract_cancel_turn of 20-spec-sections.nl.").

def $contract_get_pending_action :: arrow(adt(strata.types.GetPendingActionRequest, []), [], adt(strata.types.GetPendingActionResponse, [])).
$contract_get_pending_action(Request1) := hole(adt(strata.types.GetPendingActionResponse, []), "contract-handler:by-conversation-service").
note $contract_get_pending_action :: doc("Contract get-pending-action. Its specification facts are the typed value $spec_contract_get_pending_action of 20-spec-sections.nl.").

def $contract_confirm_pending_action :: arrow(adt(strata.types.ConfirmPendingActionRequest, []), [], adt(strata.types.ConfirmPendingActionResponse, [])).
$contract_confirm_pending_action(Request1) := hole(adt(strata.types.ConfirmPendingActionResponse, []), "contract-handler:by-conversation-service").
note $contract_confirm_pending_action :: doc("Contract confirm-pending-action. Its specification facts are the typed value $spec_contract_confirm_pending_action of 20-spec-sections.nl.").

def $contract_cancel_pending_action :: arrow(adt(strata.types.CancelPendingActionRequest, []), [], adt(strata.types.CancelPendingActionResponse, [])).
$contract_cancel_pending_action(Request1) := hole(adt(strata.types.CancelPendingActionResponse, []), "contract-handler:by-conversation-service").
note $contract_cancel_pending_action :: doc("Contract cancel-pending-action. Its specification facts are the typed value $spec_contract_cancel_pending_action of 20-spec-sections.nl.").

def $contract_undo_turn :: arrow(adt(strata.types.UndoTurnRequest, []), [], adt(strata.types.UndoTurnResponse, [])).
$contract_undo_turn(Request1) := hole(adt(strata.types.UndoTurnResponse, []), "contract-handler:by-conversation-service").
note $contract_undo_turn :: doc("Contract undo-turn. Its specification facts are the typed value $spec_contract_undo_turn of 20-spec-sections.nl.").

def $contract_get_conversation :: arrow(adt(strata.types.GetConversationRequest, []), [], adt(strata.types.GetConversationResponse, [])).
$contract_get_conversation(Request1) := hole(adt(strata.types.GetConversationResponse, []), "contract-handler:by-conversation-service").
note $contract_get_conversation :: doc("Contract get-conversation. Its specification facts are the typed value $spec_contract_get_conversation of 20-spec-sections.nl.").

def $contract_delete_conversation :: arrow(adt(strata.types.DeleteConversationRequest, []), [], adt(strata.types.DeleteConversationResponse, [])).
$contract_delete_conversation(Request1) := hole(adt(strata.types.DeleteConversationResponse, []), "contract-handler:by-conversation-service").
note $contract_delete_conversation :: doc("Contract delete-conversation. Its specification facts are the typed value $spec_contract_delete_conversation of 20-spec-sections.nl.").

def $contract_generate_reply :: arrow(adt(strata.types.GenerateReplyRequest, []), [], adt(strata.types.GenerateReplyResponse, [])).
$contract_generate_reply(Request1) := hole(adt(strata.types.GenerateReplyResponse, []), "contract-handler:by-model-provider").
note $contract_generate_reply :: doc("Contract generate-reply. Its specification facts are the typed value $spec_contract_generate_reply of 20-spec-sections.nl.").

def $contract_report_model_usage :: arrow(adt(strata.types.ReportModelUsageRequest, []), [], adt(strata.types.ReportModelUsageResponse, [])).
$contract_report_model_usage(Request1) := hole(adt(strata.types.ReportModelUsageResponse, []), "contract-handler:by-model-provider").
note $contract_report_model_usage :: doc("Contract report-model-usage. Its specification facts are the typed value $spec_contract_report_model_usage of 20-spec-sections.nl.").

def $contract_save_record_edit :: arrow(adt(strata.types.SaveRecordEditRequest, []), [], adt(strata.types.SaveRecordEditResponse, [])).
$contract_save_record_edit(Request1) := hole(adt(strata.types.SaveRecordEditResponse, []), "contract-handler:by-runtime").
note $contract_save_record_edit :: doc("Contract save-record-edit. Its specification facts are the typed value $spec_contract_save_record_edit of 20-spec-sections.nl.").

def $contract_announce_presence :: arrow(adt(strata.types.AnnouncePresenceRequest, []), [], adt(strata.types.AnnouncePresenceResponse, [])).
$contract_announce_presence(Request1) := hole(adt(strata.types.AnnouncePresenceResponse, []), "contract-handler:by-runtime").
note $contract_announce_presence :: doc("Contract announce-presence. Its specification facts are the typed value $spec_contract_announce_presence of 20-spec-sections.nl.").

def $contract_open_operator_console :: arrow(adt(strata.types.OpenOperatorConsoleRequest, []), [], adt(strata.types.OpenOperatorConsoleResponse, [])).
$contract_open_operator_console(Request1) := hole(adt(strata.types.OpenOperatorConsoleResponse, []), "contract-handler:by-operator-console").
note $contract_open_operator_console :: doc("Contract open-operator-console. Its specification facts are the typed value $spec_contract_open_operator_console of 20-spec-sections.nl.").

def $contract_upload_file :: arrow(adt(strata.types.UploadFileRequest, []), [], adt(strata.types.UploadFileResponse, [])).
$contract_upload_file(Request1) := hole(adt(strata.types.UploadFileResponse, []), "contract-handler:by-runtime").
note $contract_upload_file :: doc("Contract upload-file. Its specification facts are the typed value $spec_contract_upload_file of 20-spec-sections.nl.").

def $contract_scan_upload :: arrow(adt(strata.types.ScanUploadRequest, []), [], adt(strata.types.ScanUploadResponse, [])).
$contract_scan_upload(Request1) := hole(adt(strata.types.ScanUploadResponse, []), "contract-handler:by-upload-scanner").
note $contract_scan_upload :: doc("Contract scan-upload. Its specification facts are the typed value $spec_contract_scan_upload of 20-spec-sections.nl.").

def $contract_deliver_file :: arrow(adt(strata.types.DeliverFileRequest, []), [], adt(strata.types.DeliverFileResponse, [])).
$contract_deliver_file(Request1) := hole(adt(strata.types.DeliverFileResponse, []), "contract-handler:by-gateway").
note $contract_deliver_file :: doc("Contract deliver-file. Its specification facts are the typed value $spec_contract_deliver_file of 20-spec-sections.nl.").

def $contract_call_external_address :: arrow(adt(strata.types.CallExternalAddressRequest, []), [], adt(strata.types.CallExternalAddressResponse, [])).
$contract_call_external_address(Request1) := hole(adt(strata.types.CallExternalAddressResponse, []), "contract-handler:by-outbound-gate").
note $contract_call_external_address :: doc("Contract call-external-address. Its specification facts are the typed value $spec_contract_call_external_address of 20-spec-sections.nl.").

def $contract_fetch_provider_metadata :: arrow(adt(strata.types.FetchProviderMetadataRequest, []), [], adt(strata.types.FetchProviderMetadataResponse, [])).
$contract_fetch_provider_metadata(Request1) := hole(adt(strata.types.FetchProviderMetadataResponse, []), "contract-handler:by-outbound-gate").
note $contract_fetch_provider_metadata :: doc("Contract fetch-provider-metadata. Its specification facts are the typed value $spec_contract_fetch_provider_metadata of 20-spec-sections.nl.").

def $contract_issue_access_grant :: arrow(adt(strata.types.IssueAccessGrantRequest, []), [], adt(strata.types.IssueAccessGrantResponse, [])).
$contract_issue_access_grant(Request1) := hole(adt(strata.types.IssueAccessGrantResponse, []), "contract-handler:by-subject-rights-service").
note $contract_issue_access_grant :: doc("Contract issue-access-grant. Its specification facts are the typed value $spec_contract_issue_access_grant of 20-spec-sections.nl.").

def $contract_withdraw_access_grant :: arrow(adt(strata.types.WithdrawAccessGrantRequest, []), [], adt(strata.types.WithdrawAccessGrantResponse, [])).
$contract_withdraw_access_grant(Request1) := hole(adt(strata.types.WithdrawAccessGrantResponse, []), "contract-handler:by-subject-rights-service").
note $contract_withdraw_access_grant :: doc("Contract withdraw-access-grant. Its specification facts are the typed value $spec_contract_withdraw_access_grant of 20-spec-sections.nl.").

def $contract_export_subject_data :: arrow(adt(strata.types.ExportSubjectDataRequest, []), [], adt(strata.types.ExportSubjectDataResponse, [])).
$contract_export_subject_data(Request1) := hole(adt(strata.types.ExportSubjectDataResponse, []), "contract-handler:by-subject-rights-service").
note $contract_export_subject_data :: doc("Contract export-subject-data. Its specification facts are the typed value $spec_contract_export_subject_data of 20-spec-sections.nl.").

def $contract_rectify_subject_field :: arrow(adt(strata.types.RectifySubjectFieldRequest, []), [], adt(strata.types.RectifySubjectFieldResponse, [])).
$contract_rectify_subject_field(Request1) := hole(adt(strata.types.RectifySubjectFieldResponse, []), "contract-handler:by-subject-rights-service").
note $contract_rectify_subject_field :: doc("Contract rectify-subject-field. Its specification facts are the typed value $spec_contract_rectify_subject_field of 20-spec-sections.nl.").

def $contract_restrict_subject :: arrow(adt(strata.types.RestrictSubjectRequest, []), [], adt(strata.types.RestrictSubjectResponse, [])).
$contract_restrict_subject(Request1) := hole(adt(strata.types.RestrictSubjectResponse, []), "contract-handler:by-subject-rights-service").
note $contract_restrict_subject :: doc("Contract restrict-subject. Its specification facts are the typed value $spec_contract_restrict_subject of 20-spec-sections.nl.").

def $contract_erase_subject :: arrow(adt(strata.types.EraseSubjectRequest, []), [], adt(strata.types.EraseSubjectResponse, [])).
$contract_erase_subject(Request1) := hole(adt(strata.types.EraseSubjectResponse, []), "contract-handler:by-subject-rights-service").
note $contract_erase_subject :: doc("Contract erase-subject. Its specification facts are the typed value $spec_contract_erase_subject of 20-spec-sections.nl.").

def $contract_get_processing_record :: arrow(adt(strata.types.GetProcessingRecordRequest, []), [], adt(strata.types.GetProcessingRecordResponse, [])).
$contract_get_processing_record(Request1) := hole(adt(strata.types.GetProcessingRecordResponse, []), "contract-handler:by-subject-rights-service").
note $contract_get_processing_record :: doc("Contract get-processing-record. Its specification facts are the typed value $spec_contract_get_processing_record of 20-spec-sections.nl.").

def $contract_place_legal_hold :: arrow(adt(strata.types.PlaceLegalHoldRequest, []), [], adt(strata.types.PlaceLegalHoldResponse, [])).
$contract_place_legal_hold(Request1) := hole(adt(strata.types.PlaceLegalHoldResponse, []), "contract-handler:by-subject-rights-service").
note $contract_place_legal_hold :: doc("Contract place-legal-hold. Its specification facts are the typed value $spec_contract_place_legal_hold of 20-spec-sections.nl.").

def $contract_define_token :: arrow(adt(strata.types.DefineTokenRequest, []), [], adt(strata.types.DefineTokenResponse, [])).
$contract_define_token(Request1) := hole(adt(strata.types.DefineTokenResponse, []), "contract-handler:by-kernel").
note $contract_define_token :: doc("Contract define-token. Its specification facts are the typed value $spec_contract_define_token of 20-spec-sections.nl.").

def $contract_remove_token :: arrow(adt(strata.types.RemoveTokenRequest, []), [], adt(strata.types.RemoveTokenResponse, [])).
$contract_remove_token(Request1) := hole(adt(strata.types.RemoveTokenResponse, []), "contract-handler:by-kernel").
note $contract_remove_token :: doc("Contract remove-token. Its specification facts are the typed value $spec_contract_remove_token of 20-spec-sections.nl.").

def $contract_evaluate_token :: arrow(adt(strata.types.EvaluateTokenRequest, []), [], adt(strata.types.EvaluateTokenResponse, [])).
$contract_evaluate_token(Request1) := hole(adt(strata.types.EvaluateTokenResponse, []), "contract-handler:by-kernel").
note $contract_evaluate_token :: doc("Contract evaluate-token. Its specification facts are the typed value $spec_contract_evaluate_token of 20-spec-sections.nl.").

def $contract_define_mail_template :: arrow(adt(strata.types.DefineMailTemplateRequest, []), [], adt(strata.types.DefineMailTemplateResponse, [])).
$contract_define_mail_template(Request1) := hole(adt(strata.types.DefineMailTemplateResponse, []), "contract-handler:by-mail-dispatcher").
note $contract_define_mail_template :: doc("Contract define-mail-template. Its specification facts are the typed value $spec_contract_define_mail_template of 20-spec-sections.nl.").

def $contract_render_message :: arrow(adt(strata.types.RenderMessageRequest, []), [], adt(strata.types.RenderMessageResponse, [])).
$contract_render_message(Request1) := hole(adt(strata.types.RenderMessageResponse, []), "contract-handler:by-runtime").
note $contract_render_message :: doc("Contract render-message. Its specification facts are the typed value $spec_contract_render_message of 20-spec-sections.nl.").

def $contract_prove_sender_domain :: arrow(adt(strata.types.ProveSenderDomainRequest, []), [], adt(strata.types.ProveSenderDomainResponse, [])).
$contract_prove_sender_domain(Request1) := hole(adt(strata.types.ProveSenderDomainResponse, []), "contract-handler:by-mail-dispatcher").
note $contract_prove_sender_domain :: doc("Contract prove-sender-domain. Its specification facts are the typed value $spec_contract_prove_sender_domain of 20-spec-sections.nl.").

def $contract_list_mail_messages :: arrow(adt(strata.types.ListMailMessagesRequest, []), [], adt(strata.types.ListMailMessagesResponse, [])).
$contract_list_mail_messages(Request1) := hole(adt(strata.types.ListMailMessagesResponse, []), "contract-handler:by-runtime").
note $contract_list_mail_messages :: doc("Contract list-mail-messages. Its specification facts are the typed value $spec_contract_list_mail_messages of 20-spec-sections.nl.").

def $contract_manage_suppression_list :: arrow(adt(strata.types.ManageSuppressionListRequest, []), [], adt(strata.types.ManageSuppressionListResponse, [])).
$contract_manage_suppression_list(Request1) := hole(adt(strata.types.ManageSuppressionListResponse, []), "contract-handler:by-runtime").
note $contract_manage_suppression_list :: doc("Contract manage-suppression-list. Its specification facts are the typed value $spec_contract_manage_suppression_list of 20-spec-sections.nl.").

def $contract_create_release :: arrow(adt(strata.types.CreateReleaseRequest, []), [], adt(strata.types.CreateReleaseResponse, [])).
$contract_create_release(Request1) := hole(adt(strata.types.CreateReleaseResponse, []), "contract-handler:by-release-controller").
note $contract_create_release :: doc("Contract create-release. Its specification facts are the typed value $spec_contract_create_release of 20-spec-sections.nl.").

def $contract_promote_release :: arrow(adt(strata.types.PromoteReleaseRequest, []), [], adt(strata.types.PromoteReleaseResponse, [])).
$contract_promote_release(Request1) := hole(adt(strata.types.PromoteReleaseResponse, []), "contract-handler:by-release-controller").
note $contract_promote_release :: doc("Contract promote-release. Its specification facts are the typed value $spec_contract_promote_release of 20-spec-sections.nl.").

def $contract_switch_colour :: arrow(adt(strata.types.SwitchColourRequest, []), [], adt(strata.types.SwitchColourResponse, [])).
$contract_switch_colour(Request1) := hole(adt(strata.types.SwitchColourResponse, []), "contract-handler:by-release-controller").
note $contract_switch_colour :: doc("Contract switch-colour. Its specification facts are the typed value $spec_contract_switch_colour of 20-spec-sections.nl.").

def $contract_switch_back :: arrow(adt(strata.types.SwitchBackRequest, []), [], adt(strata.types.SwitchBackResponse, [])).
$contract_switch_back(Request1) := hole(adt(strata.types.SwitchBackResponse, []), "contract-handler:by-release-controller").
note $contract_switch_back :: doc("Contract switch-back. Its specification facts are the typed value $spec_contract_switch_back of 20-spec-sections.nl.").

def $contract_report_drift :: arrow(adt(strata.types.ReportDriftRequest, []), [], adt(strata.types.ReportDriftResponse, [])).
$contract_report_drift(Request1) := hole(adt(strata.types.ReportDriftResponse, []), "contract-handler:by-release-controller").
note $contract_report_drift :: doc("Contract report-drift. Its specification facts are the typed value $spec_contract_report_drift of 20-spec-sections.nl.").

def $contract_set_listener_rule :: arrow(adt(strata.types.SetListenerRuleRequest, []), [], adt(strata.types.SetListenerRuleResponse, [])).
$contract_set_listener_rule(Request1) := hole(adt(strata.types.SetListenerRuleResponse, []), "contract-handler:by-traffic-switch").
note $contract_set_listener_rule :: doc("Contract set-listener-rule. Its specification facts are the typed value $spec_contract_set_listener_rule of 20-spec-sections.nl.").

def $contract_preview_migration :: arrow(adt(strata.types.PreviewMigrationRequest, []), [], adt(strata.types.PreviewMigrationResponse, [])).
$contract_preview_migration(Request1) := hole(adt(strata.types.PreviewMigrationResponse, []), "contract-handler:by-migration-job").
note $contract_preview_migration :: doc("Contract preview-migration. Its specification facts are the typed value $spec_contract_preview_migration of 20-spec-sections.nl.").

def $contract_start_migration_run :: arrow(adt(strata.types.StartMigrationRunRequest, []), [], adt(strata.types.StartMigrationRunResponse, [])).
$contract_start_migration_run(Request1) := hole(adt(strata.types.StartMigrationRunResponse, []), "contract-handler:by-migration-job").
note $contract_start_migration_run :: doc("Contract start-migration-run. Its specification facts are the typed value $spec_contract_start_migration_run of 20-spec-sections.nl.").

def $contract_run_migration_batch :: arrow(adt(strata.types.RunMigrationBatchRequest, []), [], adt(strata.types.RunMigrationBatchResponse, [])).
$contract_run_migration_batch(Request1) := hole(adt(strata.types.RunMigrationBatchResponse, []), "contract-handler:by-migration-job").
note $contract_run_migration_batch :: doc("Contract run-migration-batch. Its specification facts are the typed value $spec_contract_run_migration_batch of 20-spec-sections.nl.").

def $contract_stop_migration_run :: arrow(adt(strata.types.StopMigrationRunRequest, []), [], adt(strata.types.StopMigrationRunResponse, [])).
$contract_stop_migration_run(Request1) := hole(adt(strata.types.StopMigrationRunResponse, []), "contract-handler:by-migration-job").
note $contract_stop_migration_run :: doc("Contract stop-migration-run. Its specification facts are the typed value $spec_contract_stop_migration_run of 20-spec-sections.nl.").

def $contract_move_tenant :: arrow(adt(strata.types.MoveTenantRequest, []), [], adt(strata.types.MoveTenantResponse, [])).
$contract_move_tenant(Request1) := hole(adt(strata.types.MoveTenantResponse, []), "contract-handler:by-control-plane").
note $contract_move_tenant :: doc("Contract move-tenant. Its specification facts are the typed value $spec_contract_move_tenant of 20-spec-sections.nl.").

def $contract_switch_placement :: arrow(adt(strata.types.SwitchPlacementRequest, []), [], adt(strata.types.SwitchPlacementResponse, [])).
$contract_switch_placement(Request1) := hole(adt(strata.types.SwitchPlacementResponse, []), "contract-handler:by-control-plane").
note $contract_switch_placement :: doc("Contract switch-placement. Its specification facts are the typed value $spec_contract_switch_placement of 20-spec-sections.nl.").

def $contract_install_bundle :: arrow(adt(strata.types.InstallBundleRequest, []), [], adt(strata.types.InstallBundleResponse, [])).
$contract_install_bundle(Request1) := hole(adt(strata.types.InstallBundleResponse, []), "contract-handler:by-substrate").
note $contract_install_bundle :: doc("Contract install-bundle. Its specification facts are the typed value $spec_contract_install_bundle of 20-spec-sections.nl.").

def $contract_parse_bundle :: arrow(adt(strata.types.ParseBundleRequest, []), [], adt(strata.types.ParseBundleResponse, [])).
$contract_parse_bundle(Request1) := hole(adt(strata.types.ParseBundleResponse, []), "contract-handler:by-substrate").
note $contract_parse_bundle :: doc("Contract parse-bundle. Its specification facts are the typed value $spec_contract_parse_bundle of 20-spec-sections.nl.").

def $contract_propose_template_upgrade :: arrow(adt(strata.types.ProposeTemplateUpgradeRequest, []), [], adt(strata.types.ProposeTemplateUpgradeResponse, [])).
$contract_propose_template_upgrade(Request1) := hole(adt(strata.types.ProposeTemplateUpgradeResponse, []), "contract-handler:by-substrate").
note $contract_propose_template_upgrade :: doc("Contract propose-template-upgrade. Its specification facts are the typed value $spec_contract_propose_template_upgrade of 20-spec-sections.nl.").

def $contract_hash_password :: arrow(adt(strata.types.HashPasswordRequest, []), [], adt(strata.types.HashPasswordResponse, [])).
$contract_hash_password(Request1) := hole(adt(strata.types.HashPasswordResponse, []), "contract-handler:by-identity-service").
note $contract_hash_password :: doc("Contract hash-password. Its specification facts are the typed value $spec_contract_hash_password of 20-spec-sections.nl.").

def $contract_verify_password :: arrow(adt(strata.types.VerifyPasswordRequest, []), [], adt(strata.types.VerifyPasswordResponse, [])).
$contract_verify_password(Request1) := hole(adt(strata.types.VerifyPasswordResponse, []), "contract-handler:by-identity-service").
note $contract_verify_password :: doc("Contract verify-password. Its specification facts are the typed value $spec_contract_verify_password of 20-spec-sections.nl.").

def $contract_draw_random_secret :: arrow(adt(strata.types.DrawRandomSecretRequest, []), [], adt(strata.types.DrawRandomSecretResponse, [])).
$contract_draw_random_secret(Request1) := hole(adt(strata.types.DrawRandomSecretResponse, []), "contract-handler:by-identity-service").
note $contract_draw_random_secret :: doc("Contract draw-random-secret. Its specification facts are the typed value $spec_contract_draw_random_secret of 20-spec-sections.nl.").

def $contract_digest_client_secret :: arrow(adt(strata.types.DigestClientSecretRequest, []), [], adt(strata.types.DigestClientSecretResponse, [])).
$contract_digest_client_secret(Request1) := hole(adt(strata.types.DigestClientSecretResponse, []), "contract-handler:by-identity-service").
note $contract_digest_client_secret :: doc("Contract digest-client-secret. Its specification facts are the typed value $spec_contract_digest_client_secret of 20-spec-sections.nl.").

def $contract_verify_client_secret :: arrow(adt(strata.types.VerifyClientSecretRequest, []), [], adt(strata.types.VerifyClientSecretResponse, [])).
$contract_verify_client_secret(Request1) := hole(adt(strata.types.VerifyClientSecretResponse, []), "contract-handler:by-identity-service").
note $contract_verify_client_secret :: doc("Contract verify-client-secret. Its specification facts are the typed value $spec_contract_verify_client_secret of 20-spec-sections.nl.").

def $contract_issue_request_token :: arrow(adt(strata.types.IssueRequestTokenRequest, []), [], adt(strata.types.IssueRequestTokenResponse, [])).
$contract_issue_request_token(Request1) := hole(adt(strata.types.IssueRequestTokenResponse, []), "contract-handler:by-gateway").
note $contract_issue_request_token :: doc("Contract issue-request-token. Its specification facts are the typed value $spec_contract_issue_request_token of 20-spec-sections.nl.").

def $contract_check_request_token :: arrow(adt(strata.types.CheckRequestTokenRequest, []), [], adt(strata.types.CheckRequestTokenResponse, [])).
$contract_check_request_token(Request1) := hole(adt(strata.types.CheckRequestTokenResponse, []), "contract-handler:by-gateway").
note $contract_check_request_token :: doc("Contract check-request-token. Its specification facts are the typed value $spec_contract_check_request_token of 20-spec-sections.nl.").

def $contract_set_session_cookie :: arrow(adt(strata.types.SetSessionCookieRequest, []), [], adt(strata.types.SetSessionCookieResponse, [])).
$contract_set_session_cookie(Request1) := hole(adt(strata.types.SetSessionCookieResponse, []), "contract-handler:by-gateway").
note $contract_set_session_cookie :: doc("Contract set-session-cookie. Its specification facts are the typed value $spec_contract_set_session_cookie of 20-spec-sections.nl.").

def $contract_call_internal_service :: arrow(adt(strata.types.CallInternalServiceRequest, []), [], adt(strata.types.CallInternalServiceResponse, [])).
$contract_call_internal_service(Request1) := hole(adt(strata.types.CallInternalServiceResponse, []), "contract-handler:by-gateway").
note $contract_call_internal_service :: doc("Contract call-internal-service. Its specification facts are the typed value $spec_contract_call_internal_service of 20-spec-sections.nl.").

def $contract_open_sqlite_store :: arrow(adt(strata.types.OpenSqliteStoreRequest, []), [], adt(strata.types.OpenSqliteStoreResponse, [])).
$contract_open_sqlite_store(Request1) := hole(adt(strata.types.OpenSqliteStoreResponse, []), "contract-handler:by-sqlite-adapter").
note $contract_open_sqlite_store :: doc("Contract open-sqlite-store. Its specification facts are the typed value $spec_contract_open_sqlite_store of 20-spec-sections.nl.").

def $contract_parse_markdown :: arrow(adt(strata.types.ParseMarkdownRequest, []), [], adt(strata.types.ParseMarkdownResponse, [])).
$contract_parse_markdown(Request1) := hole(adt(strata.types.ParseMarkdownResponse, []), "contract-handler:by-substrate").
note $contract_parse_markdown :: doc("Contract parse-markdown. Its specification facts are the typed value $spec_contract_parse_markdown of 20-spec-sections.nl.").

def $contract_hash_bytes :: arrow(adt(strata.types.HashBytesRequest, []), [], adt(strata.types.HashBytesResponse, [])).
$contract_hash_bytes(Request1) := hole(adt(strata.types.HashBytesResponse, []), "contract-handler:by-kernel").
note $contract_hash_bytes :: doc("Contract hash-bytes. Its specification facts are the typed value $spec_contract_hash_bytes of 20-spec-sections.nl.").

def $contract_terminate_tls :: arrow(adt(strata.types.TerminateTlsRequest, []), [], adt(strata.types.TerminateTlsResponse, [])).
$contract_terminate_tls(Request1) := hole(adt(strata.types.TerminateTlsResponse, []), "contract-handler:by-gateway").
note $contract_terminate_tls :: doc("Contract terminate-tls. Its specification facts are the typed value $spec_contract_terminate_tls of 20-spec-sections.nl.").

def $contract_render_page :: arrow(adt(strata.types.RenderPageRequest, []), [], adt(strata.types.RenderPageResponse, [])).
$contract_render_page(Request1) := hole(adt(strata.types.RenderPageResponse, []), "contract-handler:by-web-application").
note $contract_render_page :: doc("Contract render-page. Its specification facts are the typed value $spec_contract_render_page of 20-spec-sections.nl.").

def $contract_sign_access_token :: arrow(adt(strata.types.SignAccessTokenRequest, []), [], adt(strata.types.SignAccessTokenResponse, [])).
$contract_sign_access_token(Request1) := hole(adt(strata.types.SignAccessTokenResponse, []), "contract-handler:by-identity-service").
note $contract_sign_access_token :: doc("Contract sign-access-token. Its specification facts are the typed value $spec_contract_sign_access_token of 20-spec-sections.nl.").

def $contract_verify_access_token :: arrow(adt(strata.types.VerifyAccessTokenRequest, []), [], adt(strata.types.VerifyAccessTokenResponse, [])).
$contract_verify_access_token(Request1) := hole(adt(strata.types.VerifyAccessTokenResponse, []), "contract-handler:by-identity-service").
note $contract_verify_access_token :: doc("Contract verify-access-token. Its specification facts are the typed value $spec_contract_verify_access_token of 20-spec-sections.nl.").

def $contract_verify_identity_token :: arrow(adt(strata.types.VerifyIdentityTokenRequest, []), [], adt(strata.types.VerifyIdentityTokenResponse, [])).
$contract_verify_identity_token(Request1) := hole(adt(strata.types.VerifyIdentityTokenResponse, []), "contract-handler:by-identity-service").
note $contract_verify_identity_token :: doc("Contract verify-identity-token. Its specification facts are the typed value $spec_contract_verify_identity_token of 20-spec-sections.nl.").

def $contract_verify_saml_assertion :: arrow(adt(strata.types.VerifySamlAssertionRequest, []), [], adt(strata.types.VerifySamlAssertionResponse, [])).
$contract_verify_saml_assertion(Request1) := hole(adt(strata.types.VerifySamlAssertionResponse, []), "contract-handler:by-identity-service").
note $contract_verify_saml_assertion :: doc("Contract verify-saml-assertion. Its specification facts are the typed value $spec_contract_verify_saml_assertion of 20-spec-sections.nl.").

def $contract_verify_passkey_assertion :: arrow(adt(strata.types.VerifyPasskeyAssertionRequest, []), [], adt(strata.types.VerifyPasskeyAssertionResponse, [])).
$contract_verify_passkey_assertion(Request1) := hole(adt(strata.types.VerifyPasskeyAssertionResponse, []), "contract-handler:by-identity-service").
note $contract_verify_passkey_assertion :: doc("Contract verify-passkey-assertion. Its specification facts are the typed value $spec_contract_verify_passkey_assertion of 20-spec-sections.nl.").

def $contract_verify_one_time_code :: arrow(adt(strata.types.VerifyOneTimeCodeRequest, []), [], adt(strata.types.VerifyOneTimeCodeResponse, [])).
$contract_verify_one_time_code(Request1) := hole(adt(strata.types.VerifyOneTimeCodeResponse, []), "contract-handler:by-identity-service").
note $contract_verify_one_time_code :: doc("Contract verify-one-time-code. Its specification facts are the typed value $spec_contract_verify_one_time_code of 20-spec-sections.nl.").

def $contract_seal_field :: arrow(adt(strata.types.SealFieldRequest, []), [], adt(strata.types.SealFieldResponse, [])).
$contract_seal_field(Request1) := hole(adt(strata.types.SealFieldResponse, []), "contract-handler:by-key-service").
note $contract_seal_field :: doc("Contract seal-field. Its specification facts are the typed value $spec_contract_seal_field of 20-spec-sections.nl.").

def $contract_open_field :: arrow(adt(strata.types.OpenFieldRequest, []), [], adt(strata.types.OpenFieldResponse, [])).
$contract_open_field(Request1) := hole(adt(strata.types.OpenFieldResponse, []), "contract-handler:by-key-service").
note $contract_open_field :: doc("Contract open-field. Its specification facts are the typed value $spec_contract_open_field of 20-spec-sections.nl.").

def $contract_sign_webhook_body :: arrow(adt(strata.types.SignWebhookBodyRequest, []), [], adt(strata.types.SignWebhookBodyResponse, [])).
$contract_sign_webhook_body(Request1) := hole(adt(strata.types.SignWebhookBodyResponse, []), "contract-handler:by-connector-runner").
note $contract_sign_webhook_body :: doc("Contract sign-webhook-body. Its specification facts are the typed value $spec_contract_sign_webhook_body of 20-spec-sections.nl.").

def $contract_verify_webhook_signature :: arrow(adt(strata.types.VerifyWebhookSignatureRequest, []), [], adt(strata.types.VerifyWebhookSignatureResponse, [])).
$contract_verify_webhook_signature(Request1) := hole(adt(strata.types.VerifyWebhookSignatureResponse, []), "contract-handler:by-runtime").
note $contract_verify_webhook_signature :: doc("Contract verify-webhook-signature. Its specification facts are the typed value $spec_contract_verify_webhook_signature of 20-spec-sections.nl.").

def $contract_send_through_mail_provider :: arrow(adt(strata.types.SendThroughMailProviderRequest, []), [], adt(strata.types.SendThroughMailProviderResponse, [])).
$contract_send_through_mail_provider(Request1) := hole(adt(strata.types.SendThroughMailProviderResponse, []), "contract-handler:by-mail-dispatcher").
note $contract_send_through_mail_provider :: doc("Contract send-through-mail-provider. Its specification facts are the typed value $spec_contract_send_through_mail_provider of 20-spec-sections.nl.").

def $contract_sign_mail_dkim :: arrow(adt(strata.types.SignMailDkimRequest, []), [], adt(strata.types.SignMailDkimResponse, [])).
$contract_sign_mail_dkim(Request1) := hole(adt(strata.types.SignMailDkimResponse, []), "contract-handler:by-mail-dispatcher").
note $contract_sign_mail_dkim :: doc("Contract sign-mail-dkim. Its specification facts are the typed value $spec_contract_sign_mail_dkim of 20-spec-sections.nl.").

def $contract_open_postgres_store :: arrow(adt(strata.types.OpenPostgresStoreRequest, []), [], adt(strata.types.OpenPostgresStoreResponse, [])).
$contract_open_postgres_store(Request1) := hole(adt(strata.types.OpenPostgresStoreResponse, []), "contract-handler:by-postgres-adapter").
note $contract_open_postgres_store :: doc("Contract open-postgres-store. Its specification facts are the typed value $spec_contract_open_postgres_store of 20-spec-sections.nl.").

def $contract_judge_outbound_address :: arrow(adt(strata.types.JudgeOutboundAddressRequest, []), [], adt(strata.types.JudgeOutboundAddressResponse, [])).
$contract_judge_outbound_address(Request1) := hole(adt(strata.types.JudgeOutboundAddressResponse, []), "contract-handler:by-outbound-gate").
note $contract_judge_outbound_address :: doc("Contract judge-outbound-address. Its specification facts are the typed value $spec_contract_judge_outbound_address of 20-spec-sections.nl.").

def $contract_perform_outbound_http :: arrow(adt(strata.types.PerformOutboundHttpRequest, []), [], adt(strata.types.PerformOutboundHttpResponse, [])).
$contract_perform_outbound_http(Request1) := hole(adt(strata.types.PerformOutboundHttpResponse, []), "contract-handler:by-outbound-gate").
note $contract_perform_outbound_http :: doc("Contract perform-outbound-http. Its specification facts are the typed value $spec_contract_perform_outbound_http of 20-spec-sections.nl.").

def $contract_scan_content :: arrow(adt(strata.types.ScanContentRequest, []), [], adt(strata.types.ScanContentResponse, [])).
$contract_scan_content(Request1) := hole(adt(strata.types.ScanContentResponse, []), "contract-handler:by-upload-scanner").
note $contract_scan_content :: doc("Contract scan-content. Its specification facts are the typed value $spec_contract_scan_content of 20-spec-sections.nl.").

def $contract_produce_rendition :: arrow(adt(strata.types.ProduceRenditionRequest, []), [], adt(strata.types.ProduceRenditionResponse, [])).
$contract_produce_rendition(Request1) := hole(adt(strata.types.ProduceRenditionResponse, []), "contract-handler:by-upload-scanner").
note $contract_produce_rendition :: doc("Contract produce-rendition. Its specification facts are the typed value $spec_contract_produce_rendition of 20-spec-sections.nl.").

def $contract_issue_domain_certificate :: arrow(adt(strata.types.IssueDomainCertificateRequest, []), [], adt(strata.types.IssueDomainCertificateResponse, [])).
$contract_issue_domain_certificate(Request1) := hole(adt(strata.types.IssueDomainCertificateResponse, []), "contract-handler:by-delivery-network-control").
note $contract_issue_domain_certificate :: doc("Contract issue-domain-certificate. Its specification facts are the typed value $spec_contract_issue_domain_certificate of 20-spec-sections.nl.").

def $contract_read_front_page :: arrow(adt(strata.types.ReadFrontPageRequest, []), [], adt(strata.types.ReadFrontPageResponse, [])).
$contract_read_front_page(Request1) := hole(adt(strata.types.ReadFrontPageResponse, []), "contract-handler:facade").
note $contract_read_front_page :: doc("Contract read-front-page. Its specification facts are the typed value $spec_contract_read_front_page of 20-spec-sections.nl.").

def $contract_read_article_page :: arrow(adt(strata.types.ReadArticlePageRequest, []), [], adt(strata.types.ReadArticlePageResponse, [])).
$contract_read_article_page(Request1) := hole(adt(strata.types.ReadArticlePageResponse, []), "contract-handler:facade").
note $contract_read_article_page :: doc("Contract read-article-page. Its specification facts are the typed value $spec_contract_read_article_page of 20-spec-sections.nl.").

def $contract_read_topics_page :: arrow(adt(strata.types.ReadTopicsPageRequest, []), [], adt(strata.types.ReadTopicsPageResponse, [])).
$contract_read_topics_page(Request1) := hole(adt(strata.types.ReadTopicsPageResponse, []), "contract-handler:facade").
note $contract_read_topics_page :: doc("Contract read-topics-page. Its specification facts are the typed value $spec_contract_read_topics_page of 20-spec-sections.nl.").

def $contract_read_topic_page :: arrow(adt(strata.types.ReadTopicPageRequest, []), [], adt(strata.types.ReadTopicPageResponse, [])).
$contract_read_topic_page(Request1) := hole(adt(strata.types.ReadTopicPageResponse, []), "contract-handler:facade").
note $contract_read_topic_page :: doc("Contract read-topic-page. Its specification facts are the typed value $spec_contract_read_topic_page of 20-spec-sections.nl.").

def $contract_read_authors_page :: arrow(adt(strata.types.ReadAuthorsPageRequest, []), [], adt(strata.types.ReadAuthorsPageResponse, [])).
$contract_read_authors_page(Request1) := hole(adt(strata.types.ReadAuthorsPageResponse, []), "contract-handler:facade").
note $contract_read_authors_page :: doc("Contract read-authors-page. Its specification facts are the typed value $spec_contract_read_authors_page of 20-spec-sections.nl.").

def $contract_read_author_page :: arrow(adt(strata.types.ReadAuthorPageRequest, []), [], adt(strata.types.ReadAuthorPageResponse, [])).
$contract_read_author_page(Request1) := hole(adt(strata.types.ReadAuthorPageResponse, []), "contract-handler:facade").
note $contract_read_author_page :: doc("Contract read-author-page. Its specification facts are the typed value $spec_contract_read_author_page of 20-spec-sections.nl.").

def $contract_read_search_page :: arrow(adt(strata.types.ReadSearchPageRequest, []), [], adt(strata.types.ReadSearchPageResponse, [])).
$contract_read_search_page(Request1) := hole(adt(strata.types.ReadSearchPageResponse, []), "contract-handler:facade").
note $contract_read_search_page :: doc("Contract read-search-page. Its specification facts are the typed value $spec_contract_read_search_page of 20-spec-sections.nl.").

def $contract_read_about_page :: arrow(adt(strata.types.ReadAboutPageRequest, []), [], adt(strata.types.ReadAboutPageResponse, [])).
$contract_read_about_page(Request1) := hole(adt(strata.types.ReadAboutPageResponse, []), "contract-handler:facade").
note $contract_read_about_page :: doc("Contract read-about-page. Its specification facts are the typed value $spec_contract_read_about_page of 20-spec-sections.nl.").

def $contract_read_missing_page :: arrow(adt(strata.types.ReadMissingPageRequest, []), [], adt(strata.types.ReadMissingPageResponse, [])).
$contract_read_missing_page(Request1) := hole(adt(strata.types.ReadMissingPageResponse, []), "contract-handler:facade").
note $contract_read_missing_page :: doc("Contract read-missing-page. Its specification facts are the typed value $spec_contract_read_missing_page of 20-spec-sections.nl.").

def $contract_read_sign_in_view :: arrow(adt(strata.types.ReadSignInViewRequest, []), [], adt(strata.types.ReadSignInViewResponse, [])).
$contract_read_sign_in_view(Request1) := hole(adt(strata.types.ReadSignInViewResponse, []), "contract-handler:facade").
note $contract_read_sign_in_view :: doc("Contract read-sign-in-view. Its specification facts are the typed value $spec_contract_read_sign_in_view of 20-spec-sections.nl.").

def $contract_read_desk_view :: arrow(adt(strata.types.ReadDeskViewRequest, []), [], adt(strata.types.ReadDeskViewResponse, [])).
$contract_read_desk_view(Request1) := hole(adt(strata.types.ReadDeskViewResponse, []), "contract-handler:facade").
note $contract_read_desk_view :: doc("Contract read-desk-view. Its specification facts are the typed value $spec_contract_read_desk_view of 20-spec-sections.nl.").

def $contract_read_new_article_view :: arrow(adt(strata.types.ReadNewArticleViewRequest, []), [], adt(strata.types.ReadNewArticleViewResponse, [])).
$contract_read_new_article_view(Request1) := hole(adt(strata.types.ReadNewArticleViewResponse, []), "contract-handler:facade").
note $contract_read_new_article_view :: doc("Contract read-new-article-view. Its specification facts are the typed value $spec_contract_read_new_article_view of 20-spec-sections.nl.").

def $contract_read_edit_article_view :: arrow(adt(strata.types.ReadEditArticleViewRequest, []), [], adt(strata.types.ReadEditArticleViewResponse, [])).
$contract_read_edit_article_view(Request1) := hole(adt(strata.types.ReadEditArticleViewResponse, []), "contract-handler:facade").
note $contract_read_edit_article_view :: doc("Contract read-edit-article-view. Its specification facts are the typed value $spec_contract_read_edit_article_view of 20-spec-sections.nl.").

def $contract_read_settings_view :: arrow(adt(strata.types.ReadSettingsViewRequest, []), [], adt(strata.types.ReadSettingsViewResponse, [])).
$contract_read_settings_view(Request1) := hole(adt(strata.types.ReadSettingsViewResponse, []), "contract-handler:facade").
note $contract_read_settings_view :: doc("Contract read-settings-view. Its specification facts are the typed value $spec_contract_read_settings_view of 20-spec-sections.nl.").

def $contract_read_settings_page :: arrow(adt(strata.types.ReadSettingsPageRequest, []), [], adt(strata.types.ReadSettingsPageResponse, [])).
$contract_read_settings_page(Request1) := hole(adt(strata.types.ReadSettingsPageResponse, []), "contract-handler:facade").
note $contract_read_settings_page :: doc("Contract read-settings-page. Its specification facts are the typed value $spec_contract_read_settings_page of 20-spec-sections.nl.").

def $contract_read_lab_view :: arrow(adt(strata.types.ReadLabViewRequest, []), [], adt(strata.types.ReadLabViewResponse, [])).
$contract_read_lab_view(Request1) := hole(adt(strata.types.ReadLabViewResponse, []), "contract-handler:facade").
note $contract_read_lab_view :: doc("Contract read-lab-view. Its specification facts are the typed value $spec_contract_read_lab_view of 20-spec-sections.nl.").

def $contract_read_reports_view :: arrow(adt(strata.types.ReadReportsViewRequest, []), [], adt(strata.types.ReadReportsViewResponse, [])).
$contract_read_reports_view(Request1) := hole(adt(strata.types.ReadReportsViewResponse, []), "contract-handler:facade").
note $contract_read_reports_view :: doc("Contract read-reports-view. Its specification facts are the typed value $spec_contract_read_reports_view of 20-spec-sections.nl.").

def $contract_read_report_summaries :: arrow(adt(strata.types.ReadReportSummariesRequest, []), [], adt(strata.types.ReadReportSummariesResponse, [])).
$contract_read_report_summaries(Request1) := hole(adt(strata.types.ReadReportSummariesResponse, []), "contract-handler:by-runtime").
note $contract_read_report_summaries :: doc("Contract read-report-summaries. Its specification facts are the typed value $spec_contract_read_report_summaries of 20-spec-sections.nl.").

def $contract_run_report_aggregate :: arrow(adt(strata.types.RunReportAggregateRequest, []), [], adt(strata.types.RunReportAggregateResponse, [])).
$contract_run_report_aggregate(Request1) := hole(adt(strata.types.RunReportAggregateResponse, []), "contract-handler:by-runtime").
note $contract_run_report_aggregate :: doc("Contract run-report-aggregate. Its specification facts are the typed value $spec_contract_run_report_aggregate of 20-spec-sections.nl.").

def $contract_recount_report_summary :: arrow(adt(strata.types.RecountReportSummaryRequest, []), [], adt(strata.types.RecountReportSummaryResponse, [])).
$contract_recount_report_summary(Request1) := hole(adt(strata.types.RecountReportSummaryResponse, []), "contract-handler:by-runtime").
note $contract_recount_report_summary :: doc("Contract recount-report-summary. Its specification facts are the typed value $spec_contract_recount_report_summary of 20-spec-sections.nl.").

def $contract_sign_in_at_site :: arrow(adt(strata.types.SignInAtSiteRequest, []), [], adt(strata.types.SignInAtSiteResponse, [])).
$contract_sign_in_at_site(Request1) := hole(adt(strata.types.SignInAtSiteResponse, []), "contract-handler:by-gateway").
note $contract_sign_in_at_site :: doc("Contract sign-in-at-site. Its specification facts are the typed value $spec_contract_sign_in_at_site of 20-spec-sections.nl.").

def $contract_sign_out_of_site :: arrow(adt(strata.types.SignOutOfSiteRequest, []), [], adt(strata.types.SignOutOfSiteResponse, [])).
$contract_sign_out_of_site(Request1) := hole(adt(strata.types.SignOutOfSiteResponse, []), "contract-handler:by-gateway").
note $contract_sign_out_of_site :: doc("Contract sign-out-of-site. Its specification facts are the typed value $spec_contract_sign_out_of_site of 20-spec-sections.nl.").

def $contract_read_session_view :: arrow(adt(strata.types.ReadSessionViewRequest, []), [], adt(strata.types.ReadSessionViewResponse, [])).
$contract_read_session_view(Request1) := hole(adt(strata.types.ReadSessionViewResponse, []), "contract-handler:by-gateway").
note $contract_read_session_view :: doc("Contract read-session-view. Its specification facts are the typed value $spec_contract_read_session_view of 20-spec-sections.nl.").

def $contract_create_article :: arrow(adt(strata.types.CreateArticleRequest, []), [], adt(strata.types.CreateArticleResponse, [])).
$contract_create_article(Request1) := hole(adt(strata.types.CreateArticleResponse, []), "contract-handler:facade").
note $contract_create_article :: doc("Contract create-article. Its specification facts are the typed value $spec_contract_create_article of 20-spec-sections.nl.").

def $contract_update_article :: arrow(adt(strata.types.UpdateArticleRequest, []), [], adt(strata.types.UpdateArticleResponse, [])).
$contract_update_article(Request1) := hole(adt(strata.types.UpdateArticleResponse, []), "contract-handler:facade").
note $contract_update_article :: doc("Contract update-article. Its specification facts are the typed value $spec_contract_update_article of 20-spec-sections.nl.").

def $contract_delete_article :: arrow(adt(strata.types.DeleteArticleRequest, []), [], adt(strata.types.DeleteArticleResponse, [])).
$contract_delete_article(Request1) := hole(adt(strata.types.DeleteArticleResponse, []), "contract-handler:facade").
note $contract_delete_article :: doc("Contract delete-article. Its specification facts are the typed value $spec_contract_delete_article of 20-spec-sections.nl.").

def $contract_save_site_settings :: arrow(adt(strata.types.SaveSiteSettingsRequest, []), [], adt(strata.types.SaveSiteSettingsResponse, [])).
$contract_save_site_settings(Request1) := hole(adt(strata.types.SaveSiteSettingsResponse, []), "contract-handler:facade").
note $contract_save_site_settings :: doc("Contract save-site-settings. Its specification facts are the typed value $spec_contract_save_site_settings of 20-spec-sections.nl.").

def $contract_preview_markdown :: arrow(adt(strata.types.PreviewMarkdownRequest, []), [], adt(strata.types.PreviewMarkdownResponse, [])).
$contract_preview_markdown(Request1) := hole(adt(strata.types.PreviewMarkdownResponse, []), "contract-handler:by-gateway").
note $contract_preview_markdown :: doc("Contract preview-markdown. Its specification facts are the typed value $spec_contract_preview_markdown of 20-spec-sections.nl.").

def $contract_commit_accepted :: arrow(adt(strata.types.CommitAcceptedRequest, []), [], adt(strata.types.CommitAcceptedResponse, [])).
$contract_commit_accepted(Request1) := hole(adt(strata.types.CommitAcceptedResponse, []), "contract-handler:by-store-contract").
note $contract_commit_accepted :: doc("Contract commit-accepted. Its specification facts are the typed value $spec_contract_commit_accepted of 20-spec-sections.nl.").

def $contract_mutate_record :: arrow(adt(strata.types.MutateRecordRequest, []), [], adt(strata.types.MutateRecordResponse, [])).
$contract_mutate_record(Request1) := hole(adt(strata.types.MutateRecordResponse, []), "contract-handler:derived-command").
note $contract_mutate_record :: doc("Contract mutate-record. Its specification facts are the typed value $spec_contract_mutate_record of 20-spec-sections.nl.").

def $contract_read_view :: arrow(adt(strata.types.ReadViewRequest, []), [], adt(strata.types.ReadViewResponse, [])).
$contract_read_view(Request1) := hole(adt(strata.types.ReadViewResponse, []), "contract-handler:derived-read").
note $contract_read_view :: doc("Contract read-view. Its specification facts are the typed value $spec_contract_read_view of 20-spec-sections.nl.").

def $contract_issue_passkey_challenge :: arrow(adt(strata.types.IssuePasskeyChallengeRequest, []), [], adt(strata.types.IssuePasskeyChallengeResponse, [])).
$contract_issue_passkey_challenge(Request1) := hole(adt(strata.types.IssuePasskeyChallengeResponse, []), "contract-handler:by-identity-service").
note $contract_issue_passkey_challenge :: doc("Contract issue-passkey-challenge. Its specification facts are the typed value $spec_contract_issue_passkey_challenge of 20-spec-sections.nl.").

def $contract_list_passkeys :: arrow(adt(strata.types.ListPasskeysRequest, []), [], adt(strata.types.ListPasskeysResponse, [])).
$contract_list_passkeys(Request1) := hole(adt(strata.types.ListPasskeysResponse, []), "contract-handler:by-identity-service").
note $contract_list_passkeys :: doc("Contract list-passkeys. Its specification facts are the typed value $spec_contract_list_passkeys of 20-spec-sections.nl.").

def $contract_remove_passkey :: arrow(adt(strata.types.RemovePasskeyRequest, []), [], adt(strata.types.RemovePasskeyResponse, [])).
$contract_remove_passkey(Request1) := hole(adt(strata.types.RemovePasskeyResponse, []), "contract-handler:by-identity-service").
note $contract_remove_passkey :: doc("Contract remove-passkey. Its specification facts are the typed value $spec_contract_remove_passkey of 20-spec-sections.nl.").

def $contract_deliver_sign_in_mail :: arrow(adt(strata.types.DeliverSignInMailRequest, []), [], adt(strata.types.DeliverSignInMailResponse, [])).
$contract_deliver_sign_in_mail(Request1) := hole(adt(strata.types.DeliverSignInMailResponse, []), "contract-handler:by-identity-service").
note $contract_deliver_sign_in_mail :: doc("Contract deliver-sign-in-mail. Its specification facts are the typed value $spec_contract_deliver_sign_in_mail of 20-spec-sections.nl.").

def $contract_check_return_address :: arrow(adt(strata.types.CheckReturnAddressRequest, []), [], adt(strata.types.CheckReturnAddressResponse, [])).
$contract_check_return_address(Request1) := hole(adt(strata.types.CheckReturnAddressResponse, []), "contract-handler:by-identity-service").
note $contract_check_return_address :: doc("Contract check-return-address. Its specification facts are the typed value $spec_contract_check_return_address of 20-spec-sections.nl.").

def $contract_configure_identity_providers :: arrow(adt(strata.types.ConfigureIdentityProvidersRequest, []), [], adt(strata.types.ConfigureIdentityProvidersResponse, [])).
$contract_configure_identity_providers(Request1) := hole(adt(strata.types.ConfigureIdentityProvidersResponse, []), "contract-handler:by-identity-service").
note $contract_configure_identity_providers :: doc("Contract configure-identity-providers. Its specification facts are the typed value $spec_contract_configure_identity_providers of 20-spec-sections.nl.").

def $contract_redeem_oidc_code :: arrow(adt(strata.types.RedeemOidcCodeRequest, []), [], adt(strata.types.RedeemOidcCodeResponse, [])).
$contract_redeem_oidc_code(Request1) := hole(adt(strata.types.RedeemOidcCodeResponse, []), "contract-handler:by-identity-service").
note $contract_redeem_oidc_code :: doc("Contract redeem-oidc-code. Its specification facts are the typed value $spec_contract_redeem_oidc_code of 20-spec-sections.nl.").

def $contract_refuse_bound_domain_sign_in :: arrow(adt(strata.types.RefuseBoundDomainSignInRequest, []), [], adt(strata.types.RefuseBoundDomainSignInResponse, [])).
$contract_refuse_bound_domain_sign_in(Request1) := hole(adt(strata.types.RefuseBoundDomainSignInResponse, []), "contract-handler:by-identity-service").
note $contract_refuse_bound_domain_sign_in :: doc("Contract refuse-bound-domain-sign-in. Its specification facts are the typed value $spec_contract_refuse_bound_domain_sign_in of 20-spec-sections.nl.").

def $contract_resolve_federated_identity :: arrow(adt(strata.types.ResolveFederatedIdentityRequest, []), [], adt(strata.types.ResolveFederatedIdentityResponse, [])).
$contract_resolve_federated_identity(Request1) := hole(adt(strata.types.ResolveFederatedIdentityResponse, []), "contract-handler:by-identity-service").
note $contract_resolve_federated_identity :: doc("Contract resolve-federated-identity. Its specification facts are the typed value $spec_contract_resolve_federated_identity of 20-spec-sections.nl.").

def $contract_configure_saml_providers :: arrow(adt(strata.types.ConfigureSamlProvidersRequest, []), [], adt(strata.types.ConfigureSamlProvidersResponse, [])).
$contract_configure_saml_providers(Request1) := hole(adt(strata.types.ConfigureSamlProvidersResponse, []), "contract-handler:by-identity-service").
note $contract_configure_saml_providers :: doc("Contract configure-saml-providers. Its specification facts are the typed value $spec_contract_configure_saml_providers of 20-spec-sections.nl.").

def $contract_start_saml_sign_in :: arrow(adt(strata.types.StartSamlSignInRequest, []), [], adt(strata.types.StartSamlSignInResponse, [])).
$contract_start_saml_sign_in(Request1) := hole(adt(strata.types.StartSamlSignInResponse, []), "contract-handler:by-identity-service").
note $contract_start_saml_sign_in :: doc("Contract start-saml-sign-in. Its specification facts are the typed value $spec_contract_start_saml_sign_in of 20-spec-sections.nl.").

def $contract_carry_saml_response_to_sign_in_page :: arrow(adt(strata.types.CarrySamlResponseToSignInPageRequest, []), [], adt(strata.types.CarrySamlResponseToSignInPageResponse, [])).
$contract_carry_saml_response_to_sign_in_page(Request1) := hole(adt(strata.types.CarrySamlResponseToSignInPageResponse, []), "contract-handler:by-identity-service").
note $contract_carry_saml_response_to_sign_in_page :: doc("Contract carry-saml-response-to-sign-in-page. Its specification facts are the typed value $spec_contract_carry_saml_response_to_sign_in_page of 20-spec-sections.nl.").

def $contract_consume_saml_response :: arrow(adt(strata.types.ConsumeSamlResponseRequest, []), [], adt(strata.types.ConsumeSamlResponseResponse, [])).
$contract_consume_saml_response(Request1) := hole(adt(strata.types.ConsumeSamlResponseResponse, []), "contract-handler:by-identity-service").
note $contract_consume_saml_response :: doc("Contract consume-saml-response. Its specification facts are the typed value $spec_contract_consume_saml_response of 20-spec-sections.nl.").

def $contract_assign_role :: arrow(adt(strata.types.AssignRoleRequest, []), [], adt(strata.types.AssignRoleResponse, [])).
$contract_assign_role(Request1) := hole(adt(strata.types.AssignRoleResponse, []), "contract-handler:by-gateway").
note $contract_assign_role :: doc("Contract assign-role. Its specification facts are the typed value $spec_contract_assign_role of 20-spec-sections.nl.").

def $contract_revoke_role :: arrow(adt(strata.types.RevokeRoleRequest, []), [], adt(strata.types.RevokeRoleResponse, [])).
$contract_revoke_role(Request1) := hole(adt(strata.types.RevokeRoleResponse, []), "contract-handler:by-gateway").
note $contract_revoke_role :: doc("Contract revoke-role. Its specification facts are the typed value $spec_contract_revoke_role of 20-spec-sections.nl.").

def $contract_assign_scoped_role :: arrow(adt(strata.types.AssignScopedRoleRequest, []), [], adt(strata.types.AssignScopedRoleResponse, [])).
$contract_assign_scoped_role(Request1) := hole(adt(strata.types.AssignScopedRoleResponse, []), "contract-handler:by-gateway").
note $contract_assign_scoped_role :: doc("Contract assign-scoped-role. Its specification facts are the typed value $spec_contract_assign_scoped_role of 20-spec-sections.nl.").

def $contract_revoke_scoped_role :: arrow(adt(strata.types.RevokeScopedRoleRequest, []), [], adt(strata.types.RevokeScopedRoleResponse, [])).
$contract_revoke_scoped_role(Request1) := hole(adt(strata.types.RevokeScopedRoleResponse, []), "contract-handler:by-gateway").
note $contract_revoke_scoped_role :: doc("Contract revoke-scoped-role. Its specification facts are the typed value $spec_contract_revoke_scoped_role of 20-spec-sections.nl.").

def $contract_add_team_member :: arrow(adt(strata.types.AddTeamMemberRequest, []), [], adt(strata.types.AddTeamMemberResponse, [])).
$contract_add_team_member(Request1) := hole(adt(strata.types.AddTeamMemberResponse, []), "contract-handler:by-gateway").
note $contract_add_team_member :: doc("Contract add-team-member. Its specification facts are the typed value $spec_contract_add_team_member of 20-spec-sections.nl.").

def $contract_remove_team_member :: arrow(adt(strata.types.RemoveTeamMemberRequest, []), [], adt(strata.types.RemoveTeamMemberResponse, [])).
$contract_remove_team_member(Request1) := hole(adt(strata.types.RemoveTeamMemberResponse, []), "contract-handler:by-gateway").
note $contract_remove_team_member :: doc("Contract remove-team-member. Its specification facts are the typed value $spec_contract_remove_team_member of 20-spec-sections.nl.").

def $contract_invite_person :: arrow(adt(strata.types.InvitePersonRequest, []), [], adt(strata.types.InvitePersonResponse, [])).
$contract_invite_person(Request1) := hole(adt(strata.types.InvitePersonResponse, []), "contract-handler:by-gateway").
note $contract_invite_person :: doc("Contract invite-person. Its specification facts are the typed value $spec_contract_invite_person of 20-spec-sections.nl.").

def $contract_redeem_invitation :: arrow(adt(strata.types.RedeemInvitationRequest, []), [], adt(strata.types.RedeemInvitationResponse, [])).
$contract_redeem_invitation(Request1) := hole(adt(strata.types.RedeemInvitationResponse, []), "contract-handler:by-gateway").
note $contract_redeem_invitation :: doc("Contract redeem-invitation. Its specification facts are the typed value $spec_contract_redeem_invitation of 20-spec-sections.nl.").

def $contract_decide_ledger_posting :: arrow(adt(strata.types.DecideLedgerPostingRequest, []), [], adt(strata.types.DecideLedgerPostingResponse, [])).
$contract_decide_ledger_posting(Request1) := hole(adt(strata.types.DecideLedgerPostingResponse, []), "contract-handler:by-kernel").
note $contract_decide_ledger_posting :: doc("Contract decide-ledger-posting. Its specification facts are the typed value $spec_contract_decide_ledger_posting of 20-spec-sections.nl.").

def $contract_post_ledger_entry :: arrow(adt(strata.types.PostLedgerEntryRequest, []), [], adt(strata.types.PostLedgerEntryResponse, [])).
$contract_post_ledger_entry(Request1) := hole(adt(strata.types.PostLedgerEntryResponse, []), "contract-handler:by-runtime").
note $contract_post_ledger_entry :: doc("Contract post-ledger-entry. Its specification facts are the typed value $spec_contract_post_ledger_entry of 20-spec-sections.nl.").

def $contract_read_ledger_balance :: arrow(adt(strata.types.ReadLedgerBalanceRequest, []), [], adt(strata.types.ReadLedgerBalanceResponse, [])).
$contract_read_ledger_balance(Request1) := hole(adt(strata.types.ReadLedgerBalanceResponse, []), "contract-handler:by-runtime").
note $contract_read_ledger_balance :: doc("Contract read-ledger-balance. Its specification facts are the typed value $spec_contract_read_ledger_balance of 20-spec-sections.nl.").

def $contract_list_ledger_entries :: arrow(adt(strata.types.ListLedgerEntriesRequest, []), [], adt(strata.types.ListLedgerEntriesResponse, [])).
$contract_list_ledger_entries(Request1) := hole(adt(strata.types.ListLedgerEntriesResponse, []), "contract-handler:by-runtime").
note $contract_list_ledger_entries :: doc("Contract list-ledger-entries. Its specification facts are the typed value $spec_contract_list_ledger_entries of 20-spec-sections.nl.").

def $contract_declare_ledger_unit :: arrow(adt(strata.types.DeclareLedgerUnitRequest, []), [], adt(strata.types.DeclareLedgerUnitResponse, [])).
$contract_declare_ledger_unit(Request1) := hole(adt(strata.types.DeclareLedgerUnitResponse, []), "contract-handler:by-runtime").
note $contract_declare_ledger_unit :: doc("Contract declare-ledger-unit. Its specification facts are the typed value $spec_contract_declare_ledger_unit of 20-spec-sections.nl.").

def $contract_declare_ledger_pool :: arrow(adt(strata.types.DeclareLedgerPoolRequest, []), [], adt(strata.types.DeclareLedgerPoolResponse, [])).
$contract_declare_ledger_pool(Request1) := hole(adt(strata.types.DeclareLedgerPoolResponse, []), "contract-handler:by-runtime").
note $contract_declare_ledger_pool :: doc("Contract declare-ledger-pool. Its specification facts are the typed value $spec_contract_declare_ledger_pool of 20-spec-sections.nl.").

def $contract_set_ledger_limit :: arrow(adt(strata.types.SetLedgerLimitRequest, []), [], adt(strata.types.SetLedgerLimitResponse, [])).
$contract_set_ledger_limit(Request1) := hole(adt(strata.types.SetLedgerLimitResponse, []), "contract-handler:by-runtime").
note $contract_set_ledger_limit :: doc("Contract set-ledger-limit. Its specification facts are the typed value $spec_contract_set_ledger_limit of 20-spec-sections.nl.").

def $contract_verify_ledger_balance :: arrow(adt(strata.types.VerifyLedgerBalanceRequest, []), [], adt(strata.types.VerifyLedgerBalanceResponse, [])).
$contract_verify_ledger_balance(Request1) := hole(adt(strata.types.VerifyLedgerBalanceResponse, []), "contract-handler:by-runtime").
note $contract_verify_ledger_balance :: doc("Contract verify-ledger-balance. Its specification facts are the typed value $spec_contract_verify_ledger_balance of 20-spec-sections.nl.").

def $contract_derive_ledger_balance :: arrow(adt(strata.types.DeriveLedgerBalanceRequest, []), [], adt(strata.types.DeriveLedgerBalanceResponse, [])).
$contract_derive_ledger_balance(Request1) := hole(adt(strata.types.DeriveLedgerBalanceResponse, []), "contract-handler:by-kernel").
note $contract_derive_ledger_balance :: doc("Contract derive-ledger-balance. Its specification facts are the typed value $spec_contract_derive_ledger_balance of 20-spec-sections.nl.").

def $contract_define_segment :: arrow(adt(strata.types.DefineSegmentRequest, []), [], adt(strata.types.DefineSegmentResponse, [])).
$contract_define_segment(Request1) := hole(adt(strata.types.DefineSegmentResponse, []), "contract-handler:by-gateway").
note $contract_define_segment :: doc("Contract define-segment. Its specification facts are the typed value $spec_contract_define_segment of 20-spec-sections.nl.").

def $contract_remove_segment :: arrow(adt(strata.types.RemoveSegmentRequest, []), [], adt(strata.types.RemoveSegmentResponse, [])).
$contract_remove_segment(Request1) := hole(adt(strata.types.RemoveSegmentResponse, []), "contract-handler:by-gateway").
note $contract_remove_segment :: doc("Contract remove-segment. Its specification facts are the typed value $spec_contract_remove_segment of 20-spec-sections.nl.").

def $contract_list_segment_members :: arrow(adt(strata.types.ListSegmentMembersRequest, []), [], adt(strata.types.ListSegmentMembersResponse, [])).
$contract_list_segment_members(Request1) := hole(adt(strata.types.ListSegmentMembersResponse, []), "contract-handler:by-gateway").
note $contract_list_segment_members :: doc("Contract list-segment-members. Its specification facts are the typed value $spec_contract_list_segment_members of 20-spec-sections.nl.").

def $contract_test_segment_predicate :: arrow(adt(strata.types.TestSegmentPredicateRequest, []), [], adt(strata.types.TestSegmentPredicateResponse, [])).
$contract_test_segment_predicate(Request1) := hole(adt(strata.types.TestSegmentPredicateResponse, []), "contract-handler:by-gateway").
note $contract_test_segment_predicate :: doc("Contract test-segment-predicate. Its specification facts are the typed value $spec_contract_test_segment_predicate of 20-spec-sections.nl.").

def $contract_evaluate_segment_predicate :: arrow(adt(strata.types.EvaluateSegmentPredicateRequest, []), [], adt(strata.types.EvaluateSegmentPredicateResponse, [])).
$contract_evaluate_segment_predicate(Request1) := hole(adt(strata.types.EvaluateSegmentPredicateResponse, []), "contract-handler:by-kernel").
note $contract_evaluate_segment_predicate :: doc("Contract evaluate-segment-predicate. Its specification facts are the typed value $spec_contract_evaluate_segment_predicate of 20-spec-sections.nl.").

def $contract_plan_segment_needs :: arrow(adt(strata.types.PlanSegmentNeedsRequest, []), [], adt(strata.types.PlanSegmentNeedsResponse, [])).
$contract_plan_segment_needs(Request1) := hole(adt(strata.types.PlanSegmentNeedsResponse, []), "contract-handler:by-kernel").
note $contract_plan_segment_needs :: doc("Contract plan-segment-needs. Its specification facts are the typed value $spec_contract_plan_segment_needs of 20-spec-sections.nl.").

def $contract_decide_segment_membership :: arrow(adt(strata.types.DecideSegmentMembershipRequest, []), [], adt(strata.types.DecideSegmentMembershipResponse, [])).
$contract_decide_segment_membership(Request1) := hole(adt(strata.types.DecideSegmentMembershipResponse, []), "contract-handler:by-kernel").
note $contract_decide_segment_membership :: doc("Contract decide-segment-membership. Its specification facts are the typed value $spec_contract_decide_segment_membership of 20-spec-sections.nl.").

def $contract_run_segment_batch :: arrow(adt(strata.types.RunSegmentBatchRequest, []), [], adt(strata.types.RunSegmentBatchResponse, [])).
$contract_run_segment_batch(Request1) := hole(adt(strata.types.RunSegmentBatchResponse, []), "contract-handler:by-automation-worker").
note $contract_run_segment_batch :: doc("Contract run-segment-batch. Its specification facts are the typed value $spec_contract_run_segment_batch of 20-spec-sections.nl.").

def $contract_setting_save_definition :: arrow(adt(strata.types.SettingSaveDefinitionRequest, []), [], adt(strata.types.SettingSaveDefinitionResponse, [])).
$contract_setting_save_definition(Request1) := hole(adt(strata.types.SettingSaveDefinitionResponse, []), "contract-handler:by-gateway").
note $contract_setting_save_definition :: doc("Contract setting-save-definition. Its specification facts are the typed value $spec_contract_setting_save_definition of 20-spec-sections.nl.").

def $contract_setting_resolve :: arrow(adt(strata.types.SettingResolveRequest, []), [], adt(strata.types.SettingResolveResponse, [])).
$contract_setting_resolve(Request1) := hole(adt(strata.types.SettingResolveResponse, []), "contract-handler:by-gateway").
note $contract_setting_resolve :: doc("Contract setting-resolve. Its specification facts are the typed value $spec_contract_setting_resolve of 20-spec-sections.nl.").

def $contract_setting_resolve_all :: arrow(adt(strata.types.SettingResolveAllRequest, []), [], adt(strata.types.SettingResolveAllResponse, [])).
$contract_setting_resolve_all(Request1) := hole(adt(strata.types.SettingResolveAllResponse, []), "contract-handler:by-gateway").
note $contract_setting_resolve_all :: doc("Contract setting-resolve-all. Its specification facts are the typed value $spec_contract_setting_resolve_all of 20-spec-sections.nl.").

def $contract_setting_definitions :: arrow(adt(strata.types.SettingDefinitionsRequest, []), [], adt(strata.types.SettingDefinitionsResponse, [])).
$contract_setting_definitions(Request1) := hole(adt(strata.types.SettingDefinitionsResponse, []), "contract-handler:by-gateway").
note $contract_setting_definitions :: doc("Contract setting-definitions. Its specification facts are the typed value $spec_contract_setting_definitions of 20-spec-sections.nl.").

def $contract_setting_set_platform :: arrow(adt(strata.types.SettingSetPlatformRequest, []), [], adt(strata.types.SettingSetPlatformResponse, [])).
$contract_setting_set_platform(Request1) := hole(adt(strata.types.SettingSetPlatformResponse, []), "contract-handler:by-control-plane").
note $contract_setting_set_platform :: doc("Contract setting-set-platform. Its specification facts are the typed value $spec_contract_setting_set_platform of 20-spec-sections.nl.").

def $contract_setting_set_tenant :: arrow(adt(strata.types.SettingSetTenantRequest, []), [], adt(strata.types.SettingSetTenantResponse, [])).
$contract_setting_set_tenant(Request1) := hole(adt(strata.types.SettingSetTenantResponse, []), "contract-handler:by-gateway").
note $contract_setting_set_tenant :: doc("Contract setting-set-tenant. Its specification facts are the typed value $spec_contract_setting_set_tenant of 20-spec-sections.nl.").

def $contract_setting_set_team :: arrow(adt(strata.types.SettingSetTeamRequest, []), [], adt(strata.types.SettingSetTeamResponse, [])).
$contract_setting_set_team(Request1) := hole(adt(strata.types.SettingSetTeamResponse, []), "contract-handler:by-gateway").
note $contract_setting_set_team :: doc("Contract setting-set-team. Its specification facts are the typed value $spec_contract_setting_set_team of 20-spec-sections.nl.").

def $contract_setting_set_person :: arrow(adt(strata.types.SettingSetPersonRequest, []), [], adt(strata.types.SettingSetPersonResponse, [])).
$contract_setting_set_person(Request1) := hole(adt(strata.types.SettingSetPersonResponse, []), "contract-handler:by-gateway").
note $contract_setting_set_person :: doc("Contract setting-set-person. Its specification facts are the typed value $spec_contract_setting_set_person of 20-spec-sections.nl.").

def $contract_aggregate_run :: arrow(adt(strata.types.AggregateRunRequest, []), [], adt(strata.types.AggregateRunResponse, [])).
$contract_aggregate_run(Request1) := hole(adt(strata.types.AggregateRunResponse, []), "contract-handler:by-gateway").
note $contract_aggregate_run :: doc("Contract aggregate-run. Its specification facts are the typed value $spec_contract_aggregate_run of 20-spec-sections.nl.").

def $contract_request_tenant_deletion :: arrow(adt(strata.types.RequestTenantDeletionRequest, []), [], adt(strata.types.RequestTenantDeletionResponse, [])).
$contract_request_tenant_deletion(Request1) := hole(adt(strata.types.RequestTenantDeletionResponse, []), "contract-handler:by-control-plane").
note $contract_request_tenant_deletion :: doc("Contract request-tenant-deletion. Its specification facts are the typed value $spec_contract_request_tenant_deletion of 20-spec-sections.nl.").

def $contract_record_enterprise_contract :: arrow(adt(strata.types.RecordEnterpriseContractRequest, []), [], adt(strata.types.RecordEnterpriseContractResponse, [])).
$contract_record_enterprise_contract(Request1) := hole(adt(strata.types.RecordEnterpriseContractResponse, []), "contract-handler:by-control-plane").
note $contract_record_enterprise_contract :: doc("Contract record-enterprise-contract. Its specification facts are the typed value $spec_contract_record_enterprise_contract of 20-spec-sections.nl.").

def $contract_set_platform_flag :: arrow(adt(strata.types.SetPlatformFlagRequest, []), [], adt(strata.types.SetPlatformFlagResponse, [])).
$contract_set_platform_flag(Request1) := hole(adt(strata.types.SetPlatformFlagResponse, []), "contract-handler:by-control-plane").
note $contract_set_platform_flag :: doc("Contract set-platform-flag. Its specification facts are the typed value $spec_contract_set_platform_flag of 20-spec-sections.nl.").

def $contract_take_down_tenant :: arrow(adt(strata.types.TakeDownTenantRequest, []), [], adt(strata.types.TakeDownTenantResponse, [])).
$contract_take_down_tenant(Request1) := hole(adt(strata.types.TakeDownTenantResponse, []), "contract-handler:by-control-plane").
note $contract_take_down_tenant :: doc("Contract take-down-tenant. Its specification facts are the typed value $spec_contract_take_down_tenant of 20-spec-sections.nl.").

def $contract_take_down_host :: arrow(adt(strata.types.TakeDownHostRequest, []), [], adt(strata.types.TakeDownHostResponse, [])).
$contract_take_down_host(Request1) := hole(adt(strata.types.TakeDownHostResponse, []), "contract-handler:by-control-plane").
note $contract_take_down_host :: doc("Contract take-down-host. Its specification facts are the typed value $spec_contract_take_down_host of 20-spec-sections.nl.").

def $contract_release_takedown :: arrow(adt(strata.types.ReleaseTakedownRequest, []), [], adt(strata.types.ReleaseTakedownResponse, [])).
$contract_release_takedown(Request1) := hole(adt(strata.types.ReleaseTakedownResponse, []), "contract-handler:by-control-plane").
note $contract_release_takedown :: doc("Contract release-takedown. Its specification facts are the typed value $spec_contract_release_takedown of 20-spec-sections.nl.").

def $contract_send_message :: arrow(adt(strata.types.SendMessageRequest, []), [], adt(strata.types.SendMessageResponse, [])).
$contract_send_message(Request1) := hole(adt(strata.types.SendMessageResponse, []), "contract-handler:by-runtime").
note $contract_send_message :: doc("Contract send-message. Its specification facts are the typed value $spec_contract_send_message of 20-spec-sections.nl.").

def $contract_set_notice_read :: arrow(adt(strata.types.SetNoticeReadRequest, []), [], adt(strata.types.SetNoticeReadResponse, [])).
$contract_set_notice_read(Request1) := hole(adt(strata.types.SetNoticeReadResponse, []), "contract-handler:by-notification-service").
note $contract_set_notice_read :: doc("Contract set-notice-read. Its specification facts are the typed value $spec_contract_set_notice_read of 20-spec-sections.nl.").

def $contract_remove_notices :: arrow(adt(strata.types.RemoveNoticesRequest, []), [], adt(strata.types.RemoveNoticesResponse, [])).
$contract_remove_notices(Request1) := hole(adt(strata.types.RemoveNoticesResponse, []), "contract-handler:by-notification-service").
note $contract_remove_notices :: doc("Contract remove-notices. Its specification facts are the typed value $spec_contract_remove_notices of 20-spec-sections.nl.").

def $contract_count_unread_notices :: arrow(adt(strata.types.CountUnreadNoticesRequest, []), [], adt(strata.types.CountUnreadNoticesResponse, [])).
$contract_count_unread_notices(Request1) := hole(adt(strata.types.CountUnreadNoticesResponse, []), "contract-handler:by-notification-service").
note $contract_count_unread_notices :: doc("Contract count-unread-notices. Its specification facts are the typed value $spec_contract_count_unread_notices of 20-spec-sections.nl.").

def $contract_define_notice_template :: arrow(adt(strata.types.DefineNoticeTemplateRequest, []), [], adt(strata.types.DefineNoticeTemplateResponse, [])).
$contract_define_notice_template(Request1) := hole(adt(strata.types.DefineNoticeTemplateResponse, []), "contract-handler:by-notification-service").
note $contract_define_notice_template :: doc("Contract define-notice-template. Its specification facts are the typed value $spec_contract_define_notice_template of 20-spec-sections.nl.").

def $contract_define_message_category :: arrow(adt(strata.types.DefineMessageCategoryRequest, []), [], adt(strata.types.DefineMessageCategoryResponse, [])).
$contract_define_message_category(Request1) := hole(adt(strata.types.DefineMessageCategoryResponse, []), "contract-handler:by-runtime").
note $contract_define_message_category :: doc("Contract define-message-category. Its specification facts are the typed value $spec_contract_define_message_category of 20-spec-sections.nl.").

def $contract_set_notification_preference :: arrow(adt(strata.types.SetNotificationPreferenceRequest, []), [], adt(strata.types.SetNotificationPreferenceResponse, [])).
$contract_set_notification_preference(Request1) := hole(adt(strata.types.SetNotificationPreferenceResponse, []), "contract-handler:by-notification-service").
note $contract_set_notification_preference :: doc("Contract set-notification-preference. Its specification facts are the typed value $spec_contract_set_notification_preference of 20-spec-sections.nl.").

def $contract_change_subscription_by_link :: arrow(adt(strata.types.ChangeSubscriptionByLinkRequest, []), [], adt(strata.types.ChangeSubscriptionByLinkResponse, [])).
$contract_change_subscription_by_link(Request1) := hole(adt(strata.types.ChangeSubscriptionByLinkResponse, []), "contract-handler:by-runtime").
note $contract_change_subscription_by_link :: doc("Contract change-subscription-by-link. Its specification facts are the typed value $spec_contract_change_subscription_by_link of 20-spec-sections.nl.").

def $contract_send_digest :: arrow(adt(strata.types.SendDigestRequest, []), [], adt(strata.types.SendDigestResponse, [])).
$contract_send_digest(Request1) := hole(adt(strata.types.SendDigestResponse, []), "contract-handler:by-notification-service").
note $contract_send_digest :: doc("Contract send-digest. Its specification facts are the typed value $spec_contract_send_digest of 20-spec-sections.nl.").

def $contract_resolve_recipient_setting :: arrow(adt(strata.types.ResolveRecipientSettingRequest, []), [], adt(strata.types.ResolveRecipientSettingResponse, [])).
$contract_resolve_recipient_setting(Request1) := hole(adt(strata.types.ResolveRecipientSettingResponse, []), "contract-handler:by-gateway").
note $contract_resolve_recipient_setting :: doc("Contract resolve-recipient-setting. Its specification facts are the typed value $spec_contract_resolve_recipient_setting of 20-spec-sections.nl.").

def $contract_declare_event_kind :: arrow(adt(strata.types.DeclareEventKindRequest, []), [], adt(strata.types.DeclareEventKindResponse, [])).
$contract_declare_event_kind(Request1) := hole(adt(strata.types.DeclareEventKindResponse, []), "contract-handler:by-kernel").
note $contract_declare_event_kind :: doc("Contract declare-event-kind. Its specification facts are the typed value $spec_contract_declare_event_kind of 20-spec-sections.nl.").

def $contract_emit_event :: arrow(adt(strata.types.EmitEventRequest, []), [], adt(strata.types.EmitEventResponse, [])).
$contract_emit_event(Request1) := hole(adt(strata.types.EmitEventResponse, []), "contract-handler:by-kernel").
note $contract_emit_event :: doc("Contract emit-event. Its specification facts are the typed value $spec_contract_emit_event of 20-spec-sections.nl.").

def $contract_create_webhook_endpoint :: arrow(adt(strata.types.CreateWebhookEndpointRequest, []), [], adt(strata.types.CreateWebhookEndpointResponse, [])).
$contract_create_webhook_endpoint(Request1) := hole(adt(strata.types.CreateWebhookEndpointResponse, []), "contract-handler:by-runtime").
note $contract_create_webhook_endpoint :: doc("Contract create-webhook-endpoint. Its specification facts are the typed value $spec_contract_create_webhook_endpoint of 20-spec-sections.nl.").

def $contract_rotate_webhook_secret :: arrow(adt(strata.types.RotateWebhookSecretRequest, []), [], adt(strata.types.RotateWebhookSecretResponse, [])).
$contract_rotate_webhook_secret(Request1) := hole(adt(strata.types.RotateWebhookSecretResponse, []), "contract-handler:by-runtime").
note $contract_rotate_webhook_secret :: doc("Contract rotate-webhook-secret. Its specification facts are the typed value $spec_contract_rotate_webhook_secret of 20-spec-sections.nl.").

def $contract_count_mail_messages :: arrow(adt(strata.types.CountMailMessagesRequest, []), [], adt(strata.types.CountMailMessagesResponse, [])).
$contract_count_mail_messages(Request1) := hole(adt(strata.types.CountMailMessagesResponse, []), "contract-handler:by-runtime").
note $contract_count_mail_messages :: doc("Contract count-mail-messages. Its specification facts are the typed value $spec_contract_count_mail_messages of 20-spec-sections.nl.").

def $contract_upgrade_bundle :: arrow(adt(strata.types.UpgradeBundleRequest, []), [], adt(strata.types.UpgradeBundleResponse, [])).
$contract_upgrade_bundle(Request1) := hole(adt(strata.types.UpgradeBundleResponse, []), "contract-handler:by-substrate").
note $contract_upgrade_bundle :: doc("Contract upgrade-bundle. Its specification facts are the typed value $spec_contract_upgrade_bundle of 20-spec-sections.nl.").

def $contract_remove_bundle :: arrow(adt(strata.types.RemoveBundleRequest, []), [], adt(strata.types.RemoveBundleResponse, [])).
$contract_remove_bundle(Request1) := hole(adt(strata.types.RemoveBundleResponse, []), "contract-handler:by-substrate").
note $contract_remove_bundle :: doc("Contract remove-bundle. Its specification facts are the typed value $spec_contract_remove_bundle of 20-spec-sections.nl.").

def $contract_read_tenant_ui_manifest :: arrow(adt(strata.types.ReadTenantUiManifestRequest, []), [], adt(strata.types.ReadTenantUiManifestResponse, [])).
$contract_read_tenant_ui_manifest(Request1) := hole(adt(strata.types.ReadTenantUiManifestResponse, []), "contract-handler:by-gateway").
note $contract_read_tenant_ui_manifest :: doc("Contract read-tenant-ui-manifest. Its specification facts are the typed value $spec_contract_read_tenant_ui_manifest of 20-spec-sections.nl.").

def $contract_read_tenant_ui_part :: arrow(adt(strata.types.ReadTenantUiPartRequest, []), [], adt(strata.types.ReadTenantUiPartResponse, [])).
$contract_read_tenant_ui_part(Request1) := hole(adt(strata.types.ReadTenantUiPartResponse, []), "contract-handler:by-gateway").
note $contract_read_tenant_ui_part :: doc("Contract read-tenant-ui-part. Its specification facts are the typed value $spec_contract_read_tenant_ui_part of 20-spec-sections.nl.").

def $contract_run_report :: arrow(adt(strata.types.RunReportRequest, []), [], adt(strata.types.RunReportResponse, [])).
$contract_run_report(Request1) := hole(adt(strata.types.RunReportResponse, []), "contract-handler:by-runtime").
note $contract_run_report :: doc("Contract run-report. Its specification facts are the typed value $spec_contract_run_report of 20-spec-sections.nl.").

def $contract_fetch_report :: arrow(adt(strata.types.FetchReportRequest, []), [], adt(strata.types.FetchReportResponse, [])).
$contract_fetch_report(Request1) := hole(adt(strata.types.FetchReportResponse, []), "contract-handler:by-runtime").
note $contract_fetch_report :: doc("Contract fetch-report. Its specification facts are the typed value $spec_contract_fetch_report of 20-spec-sections.nl.").

def $contract_feed_status :: arrow(adt(strata.types.FeedStatusRequest, []), [], adt(strata.types.FeedStatusResponse, [])).
$contract_feed_status(Request1) := hole(adt(strata.types.FeedStatusResponse, []), "contract-handler:by-runtime").
note $contract_feed_status :: doc("Contract feed-status. Its specification facts are the typed value $spec_contract_feed_status of 20-spec-sections.nl.").

def $contract_list_installed_products :: arrow(adt(strata.types.ListInstalledProductsRequest, []), [], adt(strata.types.ListInstalledProductsResponse, [])).
$contract_list_installed_products(Request1) := hole(adt(strata.types.ListInstalledProductsResponse, []), "contract-handler:by-substrate").
note $contract_list_installed_products :: doc("Contract list-installed-products. Its specification facts are the typed value $spec_contract_list_installed_products of 20-spec-sections.nl.").

def $contract_start_upload :: arrow(adt(strata.types.StartUploadRequest, []), [], adt(strata.types.StartUploadResponse, [])).
$contract_start_upload(Request1) := hole(adt(strata.types.StartUploadResponse, []), "contract-handler:by-runtime").
note $contract_start_upload :: doc("Contract start-upload. Its specification facts are the typed value $spec_contract_start_upload of 20-spec-sections.nl.").

def $contract_put_upload_chunk :: arrow(adt(strata.types.PutUploadChunkRequest, []), [], adt(strata.types.PutUploadChunkResponse, [])).
$contract_put_upload_chunk(Request1) := hole(adt(strata.types.PutUploadChunkResponse, []), "contract-handler:by-runtime").
note $contract_put_upload_chunk :: doc("Contract put-upload-chunk. Its specification facts are the typed value $spec_contract_put_upload_chunk of 20-spec-sections.nl.").

def $contract_finish_upload :: arrow(adt(strata.types.FinishUploadRequest, []), [], adt(strata.types.FinishUploadResponse, [])).
$contract_finish_upload(Request1) := hole(adt(strata.types.FinishUploadResponse, []), "contract-handler:by-runtime").
note $contract_finish_upload :: doc("Contract finish-upload. Its specification facts are the typed value $spec_contract_finish_upload of 20-spec-sections.nl.").

def $contract_publish_content :: arrow(adt(strata.types.PublishContentRequest, []), [], adt(strata.types.PublishContentResponse, [])).
$contract_publish_content(Request1) := hole(adt(strata.types.PublishContentResponse, []), "contract-handler:by-runtime").
note $contract_publish_content :: doc("Contract publish-content. Its specification facts are the typed value $spec_contract_publish_content of 20-spec-sections.nl.").

def $contract_withdraw_content :: arrow(adt(strata.types.WithdrawContentRequest, []), [], adt(strata.types.WithdrawContentResponse, [])).
$contract_withdraw_content(Request1) := hole(adt(strata.types.WithdrawContentResponse, []), "contract-handler:by-runtime").
note $contract_withdraw_content :: doc("Contract withdraw-content. Its specification facts are the typed value $spec_contract_withdraw_content of 20-spec-sections.nl.").

def $contract_submit_for_review :: arrow(adt(strata.types.SubmitForReviewRequest, []), [], adt(strata.types.SubmitForReviewResponse, [])).
$contract_submit_for_review(Request1) := hole(adt(strata.types.SubmitForReviewResponse, []), "contract-handler:by-runtime").
note $contract_submit_for_review :: doc("Contract submit-for-review. Its specification facts are the typed value $spec_contract_submit_for_review of 20-spec-sections.nl.").

def $contract_schedule_publication :: arrow(adt(strata.types.SchedulePublicationRequest, []), [], adt(strata.types.SchedulePublicationResponse, [])).
$contract_schedule_publication(Request1) := hole(adt(strata.types.SchedulePublicationResponse, []), "contract-handler:by-runtime").
note $contract_schedule_publication :: doc("Contract schedule-publication. Its specification facts are the typed value $spec_contract_schedule_publication of 20-spec-sections.nl.").

def $contract_configure_tenant_settings :: arrow(adt(strata.types.ConfigureTenantSettingsRequest, []), [], adt(strata.types.ConfigureTenantSettingsResponse, [])).
$contract_configure_tenant_settings(Request1) := hole(adt(strata.types.ConfigureTenantSettingsResponse, []), "contract-handler:by-runtime").
note $contract_configure_tenant_settings :: doc("Contract configure-tenant-settings. Its specification facts are the typed value $spec_contract_configure_tenant_settings of 20-spec-sections.nl.").

def $contract_read_tenant_settings :: arrow(adt(strata.types.ReadTenantSettingsRequest, []), [], adt(strata.types.ReadTenantSettingsResponse, [])).
$contract_read_tenant_settings(Request1) := hole(adt(strata.types.ReadTenantSettingsResponse, []), "contract-handler:by-runtime").
note $contract_read_tenant_settings :: doc("Contract read-tenant-settings. Its specification facts are the typed value $spec_contract_read_tenant_settings of 20-spec-sections.nl.").

def $contract_invoke_tenant_operation :: arrow(adt(strata.types.InvokeTenantOperationRequest, []), [], adt(strata.types.InvokeTenantOperationResponse, [])).
$contract_invoke_tenant_operation(Request1) := hole(adt(strata.types.InvokeTenantOperationResponse, []), "contract-handler:by-runtime").
note $contract_invoke_tenant_operation :: doc("Contract invoke-tenant-operation. Its specification facts are the typed value $spec_contract_invoke_tenant_operation of 20-spec-sections.nl.").

def $contract_decide_tenant_operation :: arrow(adt(strata.types.DecideTenantOperationRequest, []), [], adt(strata.types.DecideTenantOperationResponse, [])).
$contract_decide_tenant_operation(Request1) := hole(adt(strata.types.DecideTenantOperationResponse, []), "contract-handler:by-kernel").
note $contract_decide_tenant_operation :: doc("Contract decide-tenant-operation. Its specification facts are the typed value $spec_contract_decide_tenant_operation of 20-spec-sections.nl.").

def $contract_read_my_ledger_balance :: arrow(adt(strata.types.ReadMyLedgerBalanceRequest, []), [], adt(strata.types.ReadMyLedgerBalanceResponse, [])).
$contract_read_my_ledger_balance(Request1) := hole(adt(strata.types.ReadMyLedgerBalanceResponse, []), "contract-handler:by-runtime").
note $contract_read_my_ledger_balance :: doc("Contract read-my-ledger-balance. Its specification facts are the typed value $spec_contract_read_my_ledger_balance of 20-spec-sections.nl.").

def $contract_list_my_ledger_entries :: arrow(adt(strata.types.ListMyLedgerEntriesRequest, []), [], adt(strata.types.ListMyLedgerEntriesResponse, [])).
$contract_list_my_ledger_entries(Request1) := hole(adt(strata.types.ListMyLedgerEntriesResponse, []), "contract-handler:by-runtime").
note $contract_list_my_ledger_entries :: doc("Contract list-my-ledger-entries. Its specification facts are the typed value $spec_contract_list_my_ledger_entries of 20-spec-sections.nl.").

def $contract_list_ledger_accounts :: arrow(adt(strata.types.ListLedgerAccountsRequest, []), [], adt(strata.types.ListLedgerAccountsResponse, [])).
$contract_list_ledger_accounts(Request1) := hole(adt(strata.types.ListLedgerAccountsResponse, []), "contract-handler:by-runtime").
note $contract_list_ledger_accounts :: doc("Contract list-ledger-accounts. Its specification facts are the typed value $spec_contract_list_ledger_accounts of 20-spec-sections.nl.").

def $contract_list_ledger_definitions :: arrow(adt(strata.types.ListLedgerDefinitionsRequest, []), [], adt(strata.types.ListLedgerDefinitionsResponse, [])).
$contract_list_ledger_definitions(Request1) := hole(adt(strata.types.ListLedgerDefinitionsResponse, []), "contract-handler:by-runtime").
note $contract_list_ledger_definitions :: doc("Contract list-ledger-definitions. Its specification facts are the typed value $spec_contract_list_ledger_definitions of 20-spec-sections.nl.").

def $contract_remove_ledger_definition :: arrow(adt(strata.types.RemoveLedgerDefinitionRequest, []), [], adt(strata.types.RemoveLedgerDefinitionResponse, [])).
$contract_remove_ledger_definition(Request1) := hole(adt(strata.types.RemoveLedgerDefinitionResponse, []), "contract-handler:by-runtime").
note $contract_remove_ledger_definition :: doc("Contract remove-ledger-definition. Its specification facts are the typed value $spec_contract_remove_ledger_definition of 20-spec-sections.nl.").

def $contract_expire_ledger_credits :: arrow(adt(strata.types.ExpireLedgerCreditsRequest, []), [], adt(strata.types.ExpireLedgerCreditsResponse, [])).
$contract_expire_ledger_credits(Request1) := hole(adt(strata.types.ExpireLedgerCreditsResponse, []), "contract-handler:by-automation-worker").
note $contract_expire_ledger_credits :: doc("Contract expire-ledger-credits. Its specification facts are the typed value $spec_contract_expire_ledger_credits of 20-spec-sections.nl.").

def $contract_list_my_segments :: arrow(adt(strata.types.ListMySegmentsRequest, []), [], adt(strata.types.ListMySegmentsResponse, [])).
$contract_list_my_segments(Request1) := hole(adt(strata.types.ListMySegmentsResponse, []), "contract-handler:by-gateway").
note $contract_list_my_segments :: doc("Contract list-my-segments. Its specification facts are the typed value $spec_contract_list_my_segments of 20-spec-sections.nl.").

def $contract_count_segment_members :: arrow(adt(strata.types.CountSegmentMembersRequest, []), [], adt(strata.types.CountSegmentMembersResponse, [])).
$contract_count_segment_members(Request1) := hole(adt(strata.types.CountSegmentMembersResponse, []), "contract-handler:by-gateway").
note $contract_count_segment_members :: doc("Contract count-segment-members. Its specification facts are the typed value $spec_contract_count_segment_members of 20-spec-sections.nl.").

def $contract_preview_segment_predicate :: arrow(adt(strata.types.PreviewSegmentPredicateRequest, []), [], adt(strata.types.PreviewSegmentPredicateResponse, [])).
$contract_preview_segment_predicate(Request1) := hole(adt(strata.types.PreviewSegmentPredicateResponse, []), "contract-handler:by-gateway").
note $contract_preview_segment_predicate :: doc("Contract preview-segment-predicate. Its specification facts are the typed value $spec_contract_preview_segment_predicate of 20-spec-sections.nl.").

def $contract_resolve_setting_for :: arrow(adt(strata.types.ResolveSettingForRequest, []), [], adt(strata.types.ResolveSettingForResponse, [])).
$contract_resolve_setting_for(Request1) := hole(adt(strata.types.ResolveSettingForResponse, []), "contract-handler:by-runtime").
note $contract_resolve_setting_for :: doc("Contract resolve-setting-for. Its specification facts are the typed value $spec_contract_resolve_setting_for of 20-spec-sections.nl.").

def $contract_define_trigger :: arrow(adt(strata.types.DefineTriggerRequest, []), [], adt(strata.types.DefineTriggerResponse, [])).
$contract_define_trigger(Request1) := hole(adt(strata.types.DefineTriggerResponse, []), "contract-handler:by-kernel").
note $contract_define_trigger :: doc("Contract define-trigger. Its specification facts are the typed value $spec_contract_define_trigger of 20-spec-sections.nl.").

def $contract_remove_trigger :: arrow(adt(strata.types.RemoveTriggerRequest, []), [], adt(strata.types.RemoveTriggerResponse, [])).
$contract_remove_trigger(Request1) := hole(adt(strata.types.RemoveTriggerResponse, []), "contract-handler:by-kernel").
note $contract_remove_trigger :: doc("Contract remove-trigger. Its specification facts are the typed value $spec_contract_remove_trigger of 20-spec-sections.nl.").

def $contract_define_automation :: arrow(adt(strata.types.DefineAutomationRequest, []), [], adt(strata.types.DefineAutomationResponse, [])).
$contract_define_automation(Request1) := hole(adt(strata.types.DefineAutomationResponse, []), "contract-handler:by-kernel").
note $contract_define_automation :: doc("Contract define-automation. Its specification facts are the typed value $spec_contract_define_automation of 20-spec-sections.nl.").

def $contract_remove_automation :: arrow(adt(strata.types.RemoveAutomationRequest, []), [], adt(strata.types.RemoveAutomationResponse, [])).
$contract_remove_automation(Request1) := hole(adt(strata.types.RemoveAutomationResponse, []), "contract-handler:by-kernel").
note $contract_remove_automation :: doc("Contract remove-automation. Its specification facts are the typed value $spec_contract_remove_automation of 20-spec-sections.nl.").

def $contract_list_automation_runs :: arrow(adt(strata.types.ListAutomationRunsRequest, []), [], adt(strata.types.ListAutomationRunsResponse, [])).
$contract_list_automation_runs(Request1) := hole(adt(strata.types.ListAutomationRunsResponse, []), "contract-handler:by-automation-worker").
note $contract_list_automation_runs :: doc("Contract list-automation-runs. Its specification facts are the typed value $spec_contract_list_automation_runs of 20-spec-sections.nl.").

def $contract_list_automation_steps :: arrow(adt(strata.types.ListAutomationStepsRequest, []), [], adt(strata.types.ListAutomationStepsResponse, [])).
$contract_list_automation_steps(Request1) := hole(adt(strata.types.ListAutomationStepsResponse, []), "contract-handler:by-automation-worker").
note $contract_list_automation_steps :: doc("Contract list-automation-steps. Its specification facts are the typed value $spec_contract_list_automation_steps of 20-spec-sections.nl.").

def $contract_list_automation_exceptions :: arrow(adt(strata.types.ListAutomationExceptionsRequest, []), [], adt(strata.types.ListAutomationExceptionsResponse, [])).
$contract_list_automation_exceptions(Request1) := hole(adt(strata.types.ListAutomationExceptionsResponse, []), "contract-handler:by-automation-worker").
note $contract_list_automation_exceptions :: doc("Contract list-automation-exceptions. Its specification facts are the typed value $spec_contract_list_automation_exceptions of 20-spec-sections.nl.").

def $contract_settle_automation_exception :: arrow(adt(strata.types.SettleAutomationExceptionRequest, []), [], adt(strata.types.SettleAutomationExceptionResponse, [])).
$contract_settle_automation_exception(Request1) := hole(adt(strata.types.SettleAutomationExceptionResponse, []), "contract-handler:by-automation-worker").
note $contract_settle_automation_exception :: doc("Contract settle-automation-exception. Its specification facts are the typed value $spec_contract_settle_automation_exception of 20-spec-sections.nl.").

def $contract_recheck_automation_authority :: arrow(adt(strata.types.RecheckAutomationAuthorityRequest, []), [], adt(strata.types.RecheckAutomationAuthorityResponse, [])).
$contract_recheck_automation_authority(Request1) := hole(adt(strata.types.RecheckAutomationAuthorityResponse, []), "contract-handler:by-kernel").
note $contract_recheck_automation_authority :: doc("Contract recheck-automation-authority. Its specification facts are the typed value $spec_contract_recheck_automation_authority of 20-spec-sections.nl.").

def $contract_list_sign_in_providers :: arrow(adt(strata.types.ListSignInProvidersRequest, []), [], adt(strata.types.ListSignInProvidersResponse, [])).
$contract_list_sign_in_providers(Request1) := hole(adt(strata.types.ListSignInProvidersResponse, []), "contract-handler:by-identity-service").
note $contract_list_sign_in_providers :: doc("Contract list-sign-in-providers. Its specification facts are the typed value $spec_contract_list_sign_in_providers of 20-spec-sections.nl.").

def $contract_start_passkey_registration :: arrow(adt(strata.types.StartPasskeyRegistrationRequest, []), [], adt(strata.types.StartPasskeyRegistrationResponse, [])).
$contract_start_passkey_registration(Request1) := hole(adt(strata.types.StartPasskeyRegistrationResponse, []), "contract-handler:by-identity-service").
note $contract_start_passkey_registration :: doc("Contract start-passkey-registration. Its specification facts are the typed value $spec_contract_start_passkey_registration of 20-spec-sections.nl.").

def $contract_step_up_session :: arrow(adt(strata.types.StepUpSessionRequest, []), [], adt(strata.types.StepUpSessionResponse, [])).
$contract_step_up_session(Request1) := hole(adt(strata.types.StepUpSessionResponse, []), "contract-handler:by-identity-service").
note $contract_step_up_session :: doc("Contract step-up-session. Its specification facts are the typed value $spec_contract_step_up_session of 20-spec-sections.nl.").

def $contract_list_factors :: arrow(adt(strata.types.ListFactorsRequest, []), [], adt(strata.types.ListFactorsResponse, [])).
$contract_list_factors(Request1) := hole(adt(strata.types.ListFactorsResponse, []), "contract-handler:by-identity-service").
note $contract_list_factors :: doc("Contract list-factors. Its specification facts are the typed value $spec_contract_list_factors of 20-spec-sections.nl.").

def $contract_start_totp_enrolment :: arrow(adt(strata.types.StartTotpEnrolmentRequest, []), [], adt(strata.types.StartTotpEnrolmentResponse, [])).
$contract_start_totp_enrolment(Request1) := hole(adt(strata.types.StartTotpEnrolmentResponse, []), "contract-handler:by-identity-service").
note $contract_start_totp_enrolment :: doc("Contract start-totp-enrolment. Its specification facts are the typed value $spec_contract_start_totp_enrolment of 20-spec-sections.nl.").

def $contract_confirm_totp_enrolment :: arrow(adt(strata.types.ConfirmTotpEnrolmentRequest, []), [], adt(strata.types.ConfirmTotpEnrolmentResponse, [])).
$contract_confirm_totp_enrolment(Request1) := hole(adt(strata.types.ConfirmTotpEnrolmentResponse, []), "contract-handler:by-identity-service").
note $contract_confirm_totp_enrolment :: doc("Contract confirm-totp-enrolment. Its specification facts are the typed value $spec_contract_confirm_totp_enrolment of 20-spec-sections.nl.").

def $contract_remove_totp_factor :: arrow(adt(strata.types.RemoveTotpFactorRequest, []), [], adt(strata.types.RemoveTotpFactorResponse, [])).
$contract_remove_totp_factor(Request1) := hole(adt(strata.types.RemoveTotpFactorResponse, []), "contract-handler:by-identity-service").
note $contract_remove_totp_factor :: doc("Contract remove-totp-factor. Its specification facts are the typed value $spec_contract_remove_totp_factor of 20-spec-sections.nl.").

def $contract_regenerate_recovery_codes :: arrow(adt(strata.types.RegenerateRecoveryCodesRequest, []), [], adt(strata.types.RegenerateRecoveryCodesResponse, [])).
$contract_regenerate_recovery_codes(Request1) := hole(adt(strata.types.RegenerateRecoveryCodesResponse, []), "contract-handler:by-identity-service").
note $contract_regenerate_recovery_codes :: doc("Contract regenerate-recovery-codes. Its specification facts are the typed value $spec_contract_regenerate_recovery_codes of 20-spec-sections.nl.").

def $contract_complete_recovery :: arrow(adt(strata.types.CompleteRecoveryRequest, []), [], adt(strata.types.CompleteRecoveryResponse, [])).
$contract_complete_recovery(Request1) := hole(adt(strata.types.CompleteRecoveryResponse, []), "contract-handler:by-identity-service").
note $contract_complete_recovery :: doc("Contract complete-recovery. Its specification facts are the typed value $spec_contract_complete_recovery of 20-spec-sections.nl.").

def $contract_cancel_recovery :: arrow(adt(strata.types.CancelRecoveryRequest, []), [], adt(strata.types.CancelRecoveryResponse, [])).
$contract_cancel_recovery(Request1) := hole(adt(strata.types.CancelRecoveryResponse, []), "contract-handler:by-identity-service").
note $contract_cancel_recovery :: doc("Contract cancel-recovery. Its specification facts are the typed value $spec_contract_cancel_recovery of 20-spec-sections.nl.").

def $contract_revoke_other_sessions :: arrow(adt(strata.types.RevokeOtherSessionsRequest, []), [], adt(strata.types.RevokeOtherSessionsResponse, [])).
$contract_revoke_other_sessions(Request1) := hole(adt(strata.types.RevokeOtherSessionsResponse, []), "contract-handler:by-identity-service").
note $contract_revoke_other_sessions :: doc("Contract revoke-other-sessions. Its specification facts are the typed value $spec_contract_revoke_other_sessions of 20-spec-sections.nl.").

def $contract_list_identity_clients :: arrow(adt(strata.types.ListIdentityClientsRequest, []), [], adt(strata.types.ListIdentityClientsResponse, [])).
$contract_list_identity_clients(Request1) := hole(adt(strata.types.ListIdentityClientsResponse, []), "contract-handler:by-identity-service").
note $contract_list_identity_clients :: doc("Contract list-identity-clients. Its specification facts are the typed value $spec_contract_list_identity_clients of 20-spec-sections.nl.").

def $contract_introspect_token_over_http :: arrow(adt(strata.types.IntrospectTokenOverHttpRequest, []), [], adt(strata.types.IntrospectTokenOverHttpResponse, [])).
$contract_introspect_token_over_http(Request1) := hole(adt(strata.types.IntrospectTokenOverHttpResponse, []), "contract-handler:by-identity-service").
note $contract_introspect_token_over_http :: doc("Contract introspect-token-over-http. Its specification facts are the typed value $spec_contract_introspect_token_over_http of 20-spec-sections.nl.").

def $contract_serve_jwks_document :: arrow(adt(strata.types.ServeJwksDocumentRequest, []), [], adt(strata.types.ServeJwksDocumentResponse, [])).
$contract_serve_jwks_document(Request1) := hole(adt(strata.types.ServeJwksDocumentResponse, []), "contract-handler:by-identity-service").
note $contract_serve_jwks_document :: doc("Contract serve-jwks-document. Its specification facts are the typed value $spec_contract_serve_jwks_document of 20-spec-sections.nl.").

def $contract_accept_site_invitation :: arrow(adt(strata.types.AcceptSiteInvitationRequest, []), [], adt(strata.types.AcceptSiteInvitationResponse, [])).
$contract_accept_site_invitation(Request1) := hole(adt(strata.types.AcceptSiteInvitationResponse, []), "contract-handler:by-identity-service").
note $contract_accept_site_invitation :: doc("Contract accept-site-invitation. Its specification facts are the typed value $spec_contract_accept_site_invitation of 20-spec-sections.nl.").

def $contract_read_lab_overview :: arrow(adt(strata.types.ReadLabOverviewRequest, []), [], adt(strata.types.ReadLabOverviewResponse, [])).
$contract_read_lab_overview(Request1) := hole(adt(strata.types.ReadLabOverviewResponse, []), "contract-handler:by-simulator").
note $contract_read_lab_overview :: doc("Contract read-lab-overview. Its specification facts are the typed value $spec_contract_read_lab_overview of 20-spec-sections.nl.").

def $contract_run_lab_projection :: arrow(adt(strata.types.RunLabProjectionRequest, []), [], adt(strata.types.RunLabProjectionResponse, [])).
$contract_run_lab_projection(Request1) := hole(adt(strata.types.RunLabProjectionResponse, []), "contract-handler:by-simulator").
note $contract_run_lab_projection :: doc("Contract run-lab-projection. Its specification facts are the typed value $spec_contract_run_lab_projection of 20-spec-sections.nl.").

def $contract_read_lab_run :: arrow(adt(strata.types.ReadLabRunRequest, []), [], adt(strata.types.ReadLabRunResponse, [])).
$contract_read_lab_run(Request1) := hole(adt(strata.types.ReadLabRunResponse, []), "contract-handler:by-simulator").
note $contract_read_lab_run :: doc("Contract read-lab-run. Its specification facts are the typed value $spec_contract_read_lab_run of 20-spec-sections.nl.").

def $contract_replay_lab_journal :: arrow(adt(strata.types.ReplayLabJournalRequest, []), [], adt(strata.types.ReplayLabJournalResponse, [])).
$contract_replay_lab_journal(Request1) := hole(adt(strata.types.ReplayLabJournalResponse, []), "contract-handler:by-simulator").
note $contract_replay_lab_journal :: doc("Contract replay-lab-journal. Its specification facts are the typed value $spec_contract_replay_lab_journal of 20-spec-sections.nl.").

def $contract_verify_lab_proofs :: arrow(adt(strata.types.VerifyLabProofsRequest, []), [], adt(strata.types.VerifyLabProofsResponse, [])).
$contract_verify_lab_proofs(Request1) := hole(adt(strata.types.VerifyLabProofsResponse, []), "contract-handler:by-simulator").
note $contract_verify_lab_proofs :: doc("Contract verify-lab-proofs. Its specification facts are the typed value $spec_contract_verify_lab_proofs of 20-spec-sections.nl.").

def $contract_read_diagnostics :: arrow(adt(strata.types.ReadDiagnosticsRequest, []), [], adt(strata.types.ReadDiagnosticsResponse, [])).
$contract_read_diagnostics(Request1) := hole(adt(strata.types.ReadDiagnosticsResponse, []), "contract-handler:by-gateway").
note $contract_read_diagnostics :: doc("Contract read-diagnostics. Its specification facts are the typed value $spec_contract_read_diagnostics of 20-spec-sections.nl.").

def $contract_run_development_action :: arrow(adt(strata.types.RunDevelopmentActionRequest, []), [], adt(strata.types.RunDevelopmentActionResponse, [])).
$contract_run_development_action(Request1) := hole(adt(strata.types.RunDevelopmentActionResponse, []), "contract-handler:by-gateway").
note $contract_run_development_action :: doc("Contract run-development-action. Its specification facts are the typed value $spec_contract_run_development_action of 20-spec-sections.nl.").

def $contract_accept_owner_invitation :: arrow(adt(strata.types.AcceptOwnerInvitationRequest, []), [], adt(strata.types.AcceptOwnerInvitationResponse, [])).
$contract_accept_owner_invitation(Request1) := hole(adt(strata.types.AcceptOwnerInvitationResponse, []), "contract-handler:by-identity-service").
note $contract_accept_owner_invitation :: doc("Contract accept-owner-invitation. Its specification facts are the typed value $spec_contract_accept_owner_invitation of 20-spec-sections.nl.").

def $contract_withdraw_invitation :: arrow(adt(strata.types.WithdrawInvitationRequest, []), [], adt(strata.types.WithdrawInvitationResponse, [])).
$contract_withdraw_invitation(Request1) := hole(adt(strata.types.WithdrawInvitationResponse, []), "contract-handler:by-gateway").
note $contract_withdraw_invitation :: doc("Contract withdraw-invitation. Its specification facts are the typed value $spec_contract_withdraw_invitation of 20-spec-sections.nl.").

def $contract_list_erasure_receipts :: arrow(adt(strata.types.ListErasureReceiptsRequest, []), [], adt(strata.types.ListErasureReceiptsResponse, [])).
$contract_list_erasure_receipts(Request1) := hole(adt(strata.types.ListErasureReceiptsResponse, []), "contract-handler:by-subject-rights-service").
note $contract_list_erasure_receipts :: doc("Contract list-erasure-receipts. Its specification facts are the typed value $spec_contract_list_erasure_receipts of 20-spec-sections.nl.").

def $contract_create_webhook_subscription :: arrow(adt(strata.types.CreateWebhookSubscriptionRequest, []), [], adt(strata.types.CreateWebhookSubscriptionResponse, [])).
$contract_create_webhook_subscription(Request1) := hole(adt(strata.types.CreateWebhookSubscriptionResponse, []), "contract-handler:by-runtime").
note $contract_create_webhook_subscription :: doc("Contract create-webhook-subscription. Its specification facts are the typed value $spec_contract_create_webhook_subscription of 20-spec-sections.nl.").

def $contract_rotate_webhook_subscription_secret :: arrow(adt(strata.types.RotateWebhookSubscriptionSecretRequest, []), [], adt(strata.types.RotateWebhookSubscriptionSecretResponse, [])).
$contract_rotate_webhook_subscription_secret(Request1) := hole(adt(strata.types.RotateWebhookSubscriptionSecretResponse, []), "contract-handler:by-runtime").
note $contract_rotate_webhook_subscription_secret :: doc("Contract rotate-webhook-subscription-secret. Its specification facts are the typed value $spec_contract_rotate_webhook_subscription_secret of 20-spec-sections.nl.").

def $contract_fetch_subject_export :: arrow(adt(strata.types.FetchSubjectExportRequest, []), [], adt(strata.types.FetchSubjectExportResponse, [])).
$contract_fetch_subject_export(Request1) := hole(adt(strata.types.FetchSubjectExportResponse, []), "contract-handler:by-subject-rights-service").
note $contract_fetch_subject_export :: doc("Contract fetch-subject-export. Its specification facts are the typed value $spec_contract_fetch_subject_export of 20-spec-sections.nl.").

def $contract_lift_subject_restriction :: arrow(adt(strata.types.LiftSubjectRestrictionRequest, []), [], adt(strata.types.LiftSubjectRestrictionResponse, [])).
$contract_lift_subject_restriction(Request1) := hole(adt(strata.types.LiftSubjectRestrictionResponse, []), "contract-handler:by-subject-rights-service").
note $contract_lift_subject_restriction :: doc("Contract lift-subject-restriction. Its specification facts are the typed value $spec_contract_lift_subject_restriction of 20-spec-sections.nl.").

def $contract_release_legal_hold :: arrow(adt(strata.types.ReleaseLegalHoldRequest, []), [], adt(strata.types.ReleaseLegalHoldResponse, [])).
$contract_release_legal_hold(Request1) := hole(adt(strata.types.ReleaseLegalHoldResponse, []), "contract-handler:by-subject-rights-service").
note $contract_release_legal_hold :: doc("Contract release-legal-hold. Its specification facts are the typed value $spec_contract_release_legal_hold of 20-spec-sections.nl.").

def $contract_list_legal_holds :: arrow(adt(strata.types.ListLegalHoldsRequest, []), [], adt(strata.types.ListLegalHoldsResponse, [])).
$contract_list_legal_holds(Request1) := hole(adt(strata.types.ListLegalHoldsResponse, []), "contract-handler:by-subject-rights-service").
note $contract_list_legal_holds :: doc("Contract list-legal-holds. Its specification facts are the typed value $spec_contract_list_legal_holds of 20-spec-sections.nl.").

def $contract_apply_lab_change :: arrow(adt(strata.types.ApplyLabChangeRequest, []), [], adt(strata.types.ApplyLabChangeResponse, [])).
$contract_apply_lab_change(Request1) := hole(adt(strata.types.ApplyLabChangeResponse, []), "contract-handler:by-simulator").
note $contract_apply_lab_change :: doc("Contract apply-lab-change. Its specification facts are the typed value $spec_contract_apply_lab_change of 20-spec-sections.nl.").

def $contract_check_domain_binding :: arrow(adt(strata.types.CheckDomainBindingRequest, []), [], adt(strata.types.CheckDomainBindingResponse, [])).
$contract_check_domain_binding(Request1) := hole(adt(strata.types.CheckDomainBindingResponse, []), "contract-handler:by-control-plane").
note $contract_check_domain_binding :: doc("Contract check-domain-binding. Its specification facts are the typed value $spec_contract_check_domain_binding of 20-spec-sections.nl.").

def $contract_set_primary_domain :: arrow(adt(strata.types.SetPrimaryDomainRequest, []), [], adt(strata.types.SetPrimaryDomainResponse, [])).
$contract_set_primary_domain(Request1) := hole(adt(strata.types.SetPrimaryDomainResponse, []), "contract-handler:by-control-plane").
note $contract_set_primary_domain :: doc("Contract set-primary-domain. Its specification facts are the typed value $spec_contract_set_primary_domain of 20-spec-sections.nl.").
